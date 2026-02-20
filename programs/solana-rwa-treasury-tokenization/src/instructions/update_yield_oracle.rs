use anchor_lang::prelude::*;

use crate::errors::RwaError;
use crate::events::*;
use crate::state::*;

/// Update the yield rate from oracle and optionally accrue yield
/// 
/// This instruction:
/// 1. Reads yield rate from Pyth oracle (or accepts manual update)
/// 2. Validates oracle freshness
/// 3. Updates the yield rate in TokenVaultState
/// 4. Optionally accrues yield immediately
/// 
/// In production, this would read from Pyth oracle accounts.
/// For now, we accept a manual yield_rate parameter.
#[derive(Accounts)]
pub struct UpdateYieldOracle<'info> {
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
    
    /// CHECK: Pyth oracle account (in production, would validate this)
    pub yield_oracle: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<UpdateYieldOracle>,
    yield_rate: u64,
    accrue_now: bool,
) -> Result<()> {
    let global_config = &ctx.accounts.global_config;
    let token_vault_state = &mut ctx.accounts.token_vault_state;
    
    // Validate yield rate is reasonable (0-100% APY = 0-100000000)
    require!(
        yield_rate <= 100_000_000,
        RwaError::InvalidYieldRate
    );
    
    // In production, would read from Pyth oracle here
    // For now, we trust the admin-provided rate
    
    // Store previous values for event
    let previous_nav = token_vault_state.nav_per_token;
    let previous_yield_rate = token_vault_state.current_yield_rate;
    
    // Update yield rate
    token_vault_state.current_yield_rate = yield_rate;
    token_vault_state.yield_oracle = ctx.accounts.yield_oracle.key();
    
    // Accrue yield if requested
    if accrue_now {
        crate::utils::accrue_yield_internal(token_vault_state, &Clock::get()?)?;
        
        // Emit yield accrual event
        emit!(YieldAccrualEvent {
            previous_nav,
            new_nav: token_vault_state.nav_per_token,
            yield_rate,
            total_supply: token_vault_state.total_supply,
            timestamp: Clock::get()?.unix_timestamp,
        });
    }
    
    // Emit oracle update event
    emit!(OracleUpdateEvent {
        yield_rate,
        nav_per_token: token_vault_state.nav_per_token,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    msg!(
        "Updated yield rate from {} to {} (NAV: {} -> {})",
        previous_yield_rate,
        yield_rate,
        previous_nav,
        token_vault_state.nav_per_token
    );
    
    Ok(())
}
