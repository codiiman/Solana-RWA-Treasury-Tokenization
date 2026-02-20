use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};
use anchor_spl::token_2022::{self, Token2022};

use crate::errors::RwaError;
use crate::events::*;
use crate::state::*;

/// Initialize the RWA treasury tokenization protocol
/// 
/// This instruction sets up:
/// - GlobalConfig: Protocol-wide settings and admin controls
/// - TokenVaultState: State tracking for the tokenized treasury
/// - ComplianceState: Compliance and access control settings
/// 
/// The RWA token mint should already be created as a Token-2022 mint with:
/// - Metadata Pointer extension
/// - Transfer Hook extension (if using separate hook program)
/// - Token Metadata extension
#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    /// CHECK: The RWA token mint (Token-2022) - must be created beforehand
    pub mint: AccountInfo<'info>,
    
    #[account(
        init,
        payer = admin,
        space = GlobalConfig::LEN,
        seeds = [b"global_config"],
        bump
    )]
    pub global_config: Account<'info, GlobalConfig>,
    
    #[account(
        init,
        payer = admin,
        space = TokenVaultState::LEN,
        seeds = [b"token_vault", mint.key().as_ref()],
        bump
    )]
    pub token_vault_state: Account<'info, TokenVaultState>,
    
    #[account(
        init,
        payer = admin,
        space = ComplianceState::LEN,
        seeds = [b"compliance"],
        bump
    )]
    pub compliance_state: Account<'info, ComplianceState>,
    
    /// CHECK: Pyth oracle account for yield rates
    pub yield_oracle: AccountInfo<'info>,
    
    /// CHECK: Optional Pyth oracle for NAV/price
    /// If None, NAV will be calculated on-chain
    pub nav_oracle: Option<AccountInfo<'info>>,
    
    /// Treasury wallet for collecting protocol fees
    /// CHECK: Should be a token account or wallet
    pub treasury: AccountInfo<'info>,
    
    /// Attester authority that can authorize mints/redemptions
    /// This represents the off-chain custodian/attester
    pub attester: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(
    ctx: Context<Initialize>,
    protocol_fee_bps: u16,
    min_mint_amount: u64,
    min_redeem_amount: u64,
    oracle_staleness_threshold: u64,
) -> Result<()> {
    let global_config = &mut ctx.accounts.global_config;
    let token_vault_state = &mut ctx.accounts.token_vault_state;
    let compliance_state = &mut ctx.accounts.compliance_state;
    
    // Validate fee is within reasonable range (0-1000 bps = 0-10%)
    require!(
        protocol_fee_bps <= 1000,
        RwaError::InvalidFee
    );
    
    // Initialize GlobalConfig
    global_config.admin = ctx.accounts.admin.key();
    global_config.bump = ctx.bumps.get("global_config").unwrap().clone();
    global_config.paused = false;
    global_config.treasury = ctx.accounts.treasury.key();
    global_config.protocol_fee_bps = protocol_fee_bps;
    global_config.min_mint_amount = min_mint_amount;
    global_config.min_redeem_amount = min_redeem_amount;
    global_config.oracle_staleness_threshold = oracle_staleness_threshold;
    global_config.minting_enabled = true;
    global_config.redemption_enabled = true;
    
    // Initialize TokenVaultState
    token_vault_state.mint = ctx.accounts.mint.key();
    token_vault_state.bump = ctx.bumps.get("token_vault_state").unwrap().clone();
    token_vault_state.total_supply = 0;
    token_vault_state.total_underlying_assets = 0;
    token_vault_state.nav_per_token = 1_000_000_000; // 1.0 scaled by 1e9
    token_vault_state.current_yield_rate = 0;
    token_vault_state.last_yield_accrual = Clock::get()?.unix_timestamp;
    token_vault_state.last_nav_update = Clock::get()?.unix_timestamp;
    token_vault_state.yield_oracle = ctx.accounts.yield_oracle.key();
    token_vault_state.nav_oracle = ctx.accounts.nav_oracle.as_ref().map(|o| o.key());
    token_vault_state.attester = ctx.accounts.attester.key();
    
    // Initialize ComplianceState
    compliance_state.bump = ctx.bumps.get("compliance_state").unwrap().clone();
    compliance_state.enabled = false; // Disabled by default
    compliance_state.whitelist_mode = true;
    compliance_state.whitelist_count = 0;
    compliance_state.blacklist_count = 0;
    
    msg!("RWA Treasury Tokenization initialized");
    msg!("Admin: {}", global_config.admin);
    msg!("Mint: {}", token_vault_state.mint);
    msg!("Protocol Fee: {} bps", protocol_fee_bps);
    
    Ok(())
}
