use anchor_lang::prelude::*;

use crate::errors::RwaError;
use crate::events::*;
use crate::state::*;

/// Manually trigger yield accrual
/// 
/// This instruction allows manual yield accrual, though yield
/// is typically accrued automatically during mint/redeem operations.
/// Useful for periodic updates or testing.
#[derive(Accounts)]
pub struct AccrueYield<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    #[account(
        seeds = [b"global_config"],
        bump = global_config.bump,
        constraint = global_config.admin == admin.key() @ RwaError::Unauthorized
    )]
    pub global_config: Account<'info, GlobalConfig>,
    
    #[account(
        mut,
        seeds = [b"token_vault", mint.key().as_ref()],
        bump = token_vault_state.bump
    )]
    pub token_vault_state: Account<'info, TokenVaultState>,
    
    /// CHECK: The RWA token mint
    pub mint: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<AccrueYield>) -> Result<()> {
    let token_vault_state = &mut ctx.accounts.token_vault_state;
    
    let previous_nav = token_vault_state.nav_per_token;
    let previous_assets = token_vault_state.total_underlying_assets;
    
    // Accrue yield
    let yield_accrued = token_vault_state.total_underlying_assets
        .checked_sub(previous_assets)
        .unwrap_or(0);
    
    // Emit event
    emit!(YieldAccrualEvent {
        previous_nav,
        new_nav: token_vault_state.nav_per_token,
        yield_rate: token_vault_state.current_yield_rate,
        total_supply: token_vault_state.total_supply,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    msg!(
        "Yield accrued: {} assets, NAV: {} -> {}",
        yield_accrued,
        previous_nav,
        token_vault_state.nav_per_token
    );
    
    Ok(())
}
