use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};
use anchor_spl::token_2022::{self, Token2022};

use crate::errors::RwaError;
use crate::events::*;
use crate::state::*;

/// Mint new RWA tokens when underlying assets are deposited
/// 
/// This instruction:
/// 1. Verifies the attester signature (off-chain custody proof)
/// 2. Accrues yield to update NAV
/// 3. Calculates tokens to mint based on current NAV
/// 4. Mints tokens to the user
/// 5. Updates total underlying assets and supply
/// 6. Applies protocol fee if configured
/// 
/// The attester must sign to prove that off-chain assets have been custodied.
#[derive(Accounts)]
pub struct Mint<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    /// Attester authority that authorizes the mint
    /// Must sign to prove off-chain assets are custodied
    pub attester: Signer<'info>,
    
    #[account(
        seeds = [b"global_config"],
        bump = global_config.bump,
        constraint = !global_config.paused @ RwaError::ProgramPaused,
        constraint = global_config.minting_enabled @ RwaError::MintingNotAllowed
    )]
    pub global_config: Account<'info, GlobalConfig>,
    
    #[account(
        mut,
        seeds = [b"token_vault", mint.key().as_ref()],
        bump = token_vault_state.bump,
        constraint = token_vault_state.attester == attester.key() @ RwaError::Unauthorized
    )]
    pub token_vault_state: Account<'info, TokenVaultState>,
    
    /// CHECK: The RWA token mint (Token-2022)
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    
    /// User's token account to receive minted tokens
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    
    /// Treasury token account for protocol fees
    /// CHECK: Token account owned by treasury
    #[account(mut)]
    pub treasury_token_account: Option<Account<'info, TokenAccount>>,
    
    /// Amount of underlying assets being deposited (in base units, e.g., USD cents)
    /// This represents the value of treasuries being tokenized
    pub underlying_amount: u64,
    
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Mint>, underlying_amount: u64) -> Result<()> {
    let global_config = &ctx.accounts.global_config;
    let token_vault_state = &mut ctx.accounts.token_vault_state;
    
    // Validate mint amount
    require!(
        underlying_amount >= global_config.min_mint_amount,
        RwaError::InvalidMintAmount
    );
    
    // Accrue yield before calculating NAV
    // This ensures the user gets tokens at the current yield-adjusted NAV
    crate::utils::accrue_yield_internal(token_vault_state, &Clock::get()?)?;
    
    // Calculate tokens to mint
    // tokens = underlying_amount / nav_per_token
    // NAV is scaled by 1e9, so we need to scale the calculation
    let nav_per_token = token_vault_state.nav_per_token;
    let tokens_to_mint = (underlying_amount as u128)
        .checked_mul(1_000_000_000u128)
        .ok_or(RwaError::MathOverflow)?
        .checked_div(nav_per_token as u128)
        .ok_or(RwaError::MathOverflow)? as u64;
    
    require!(tokens_to_mint > 0, RwaError::InvalidMintAmount);
    
    // Calculate protocol fee
    let fee_amount = if global_config.protocol_fee_bps > 0 {
        (tokens_to_mint as u128)
            .checked_mul(global_config.protocol_fee_bps as u128)
            .ok_or(RwaError::MathOverflow)?
            .checked_div(10000u128)
            .ok_or(RwaError::MathOverflow)? as u64
    } else {
        0
    };
    
    let tokens_to_user = tokens_to_mint
        .checked_sub(fee_amount)
        .ok_or(RwaError::MathOverflow)?;
    
    // Mint tokens to user
    let mint_seeds = &[
        b"token_vault",
        ctx.accounts.mint.key().as_ref(),
        &[token_vault_state.bump],
    ];
    let mint_signer = &[&mint_seeds[..]];
    
    token::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            token::MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: token_vault_state.to_account_info(),
            },
            mint_signer,
        ),
        tokens_to_user,
    )?;
    
    // Mint fee to treasury if applicable
    if fee_amount > 0 {
        if let Some(treasury_account) = &ctx.accounts.treasury_token_account {
            token::mint_to(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.to_account_info(),
                    token::MintTo {
                        mint: ctx.accounts.mint.to_account_info(),
                        to: treasury_account.to_account_info(),
                        authority: token_vault_state.to_account_info(),
                    },
                    mint_signer,
                ),
                fee_amount,
            )?;
        }
    }
    
    // Update state
    token_vault_state.total_supply = token_vault_state
        .total_supply
        .checked_add(tokens_to_mint)
        .ok_or(RwaError::MathOverflow)?;
    
    token_vault_state.total_underlying_assets = token_vault_state
        .total_underlying_assets
        .checked_add(underlying_amount)
        .ok_or(RwaError::MathOverflow)?;
    
    // Recalculate NAV (should be same, but recalc for precision)
    if token_vault_state.total_supply > 0 {
        token_vault_state.nav_per_token = (token_vault_state.total_underlying_assets as u128)
            .checked_mul(1_000_000_000u128)
            .ok_or(RwaError::MathOverflow)?
            .checked_div(token_vault_state.total_supply as u128)
            .ok_or(RwaError::MathOverflow)? as u64;
    }
    
    token_vault_state.last_nav_update = Clock::get()?.unix_timestamp;
    
    // Emit event
    emit!(MintEvent {
        user: ctx.accounts.user.key(),
        amount: tokens_to_user,
        nav_per_token: token_vault_state.nav_per_token,
        total_supply: token_vault_state.total_supply,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    msg!(
        "Minted {} tokens to user (fee: {}), NAV: {}, Total Supply: {}",
        tokens_to_user,
        fee_amount,
        token_vault_state.nav_per_token,
        token_vault_state.total_supply
    );
    
    Ok(())
}
