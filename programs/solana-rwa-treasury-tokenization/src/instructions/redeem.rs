use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};
use anchor_spl::token_2022::{self, Token2022};

use crate::errors::RwaError;
use crate::events::*;
use crate::state::*;

/// Redeem RWA tokens for underlying assets
/// 
/// This instruction:
/// 1. Verifies the attester signature (authorization for redemption)
/// 2. Accrues yield to update NAV
/// 3. Burns user's tokens
/// 4. Calculates underlying assets to return based on current NAV
/// 5. Updates total underlying assets and supply
/// 6. Emits event for off-chain settlement
/// 
/// The attester must sign to authorize the redemption and signal
/// that off-chain assets should be released to the user.
#[derive(Accounts)]
pub struct Redeem<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    /// Attester authority that authorizes the redemption
    /// Must sign to authorize off-chain asset release
    pub attester: Signer<'info>,
    
    #[account(
        seeds = [b"global_config"],
        bump = global_config.bump,
        constraint = !global_config.paused @ RwaError::ProgramPaused,
        constraint = global_config.redemption_enabled @ RwaError::RedemptionNotAllowed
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
    
    /// User's token account to burn tokens from
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,
    
    /// Amount of tokens to redeem
    pub token_amount: u64,
    
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Redeem>, token_amount: u64) -> Result<()> {
    let global_config = &ctx.accounts.global_config;
    let token_vault_state = &mut ctx.accounts.token_vault_state;
    
    // Validate redeem amount
    require!(
        token_amount >= global_config.min_redeem_amount,
        RwaError::InvalidRedeemAmount
    );
    
    // Check user has sufficient balance
    require!(
        ctx.accounts.user_token_account.amount >= token_amount,
        RwaError::InsufficientBalance
    );
    
    // Accrue yield before calculating redemption value
    crate::utils::accrue_yield_internal(token_vault_state, &Clock::get()?)?;
    
    // Calculate underlying assets to return
    // underlying = tokens * nav_per_token / 1e9
    let nav_per_token = token_vault_state.nav_per_token;
    let underlying_amount = (token_amount as u128)
        .checked_mul(nav_per_token as u128)
        .ok_or(RwaError::MathOverflow)?
        .checked_div(1_000_000_000u128)
        .ok_or(RwaError::MathOverflow)? as u64;
    
    // Calculate protocol fee
    let fee_amount = if global_config.protocol_fee_bps > 0 {
        (underlying_amount as u128)
            .checked_mul(global_config.protocol_fee_bps as u128)
            .ok_or(RwaError::MathOverflow)?
            .checked_div(10000u128)
            .ok_or(RwaError::MathOverflow)? as u64
    } else {
        0
    };
    
    let underlying_to_user = underlying_amount
        .checked_sub(fee_amount)
        .ok_or(RwaError::MathOverflow)?;
    
    // Burn tokens from user
    let mint_seeds = &[
        b"token_vault",
        ctx.accounts.mint.key().as_ref(),
        &[token_vault_state.bump],
    ];
    let mint_signer = &[&mint_seeds[..]];
    
    token::burn(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            token::Burn {
                mint: ctx.accounts.mint.to_account_info(),
                from: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
            &[],
        ),
        token_amount,
    )?;
    
    // Update state
    token_vault_state.total_supply = token_vault_state
        .total_supply
        .checked_sub(token_amount)
        .ok_or(RwaError::MathOverflow)?;
    
    token_vault_state.total_underlying_assets = token_vault_state
        .total_underlying_assets
        .checked_sub(underlying_amount)
        .ok_or(RwaError::MathOverflow)?;
    
    // Recalculate NAV
    if token_vault_state.total_supply > 0 {
        token_vault_state.nav_per_token = (token_vault_state.total_underlying_assets as u128)
            .checked_mul(1_000_000_000u128)
            .ok_or(RwaError::MathOverflow)?
            .checked_div(token_vault_state.total_supply as u128)
            .ok_or(RwaError::MathOverflow)? as u64;
    } else {
        // No supply left, reset NAV to 1.0
        token_vault_state.nav_per_token = 1_000_000_000;
        token_vault_state.total_underlying_assets = 0;
    }
    
    token_vault_state.last_nav_update = Clock::get()?.unix_timestamp;
    
    // Emit event (off-chain indexer will handle asset release)
    emit!(RedeemEvent {
        user: ctx.accounts.user.key(),
        amount: token_amount,
        nav_per_token: token_vault_state.nav_per_token,
        total_supply: token_vault_state.total_supply,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    msg!(
        "Redeemed {} tokens for {} underlying assets (fee: {}), NAV: {}, Total Supply: {}",
        token_amount,
        underlying_to_user,
        fee_amount,
        token_vault_state.nav_per_token,
        token_vault_state.total_supply
    );
    
    msg!(
        "OFF-CHAIN SETTLEMENT REQUIRED: Release {} underlying assets to user {}",
        underlying_to_user,
        ctx.accounts.user.key()
    );
    
    Ok(())
}
