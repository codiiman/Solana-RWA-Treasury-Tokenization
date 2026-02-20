use anchor_lang::prelude::*;
use crate::errors::RwaError;
use crate::state::TokenVaultState;

/// Internal utility function to accrue yield
/// 
/// This function calculates and applies yield accrual based on:
/// - Current yield rate (annual percentage yield)
/// - Time elapsed since last accrual
/// - Total underlying assets
/// 
/// Formula:
/// yield_factor = yield_rate * time_elapsed / (1e8 * seconds_per_year)
/// new_assets = old_assets * (1 + yield_factor)
/// new_nav = new_assets / total_supply
pub fn accrue_yield_internal(
    token_vault_state: &mut TokenVaultState,
    clock: &Clock,
) -> Result<()> {
    if token_vault_state.total_supply == 0 {
        return Ok(());
    }
    
    let current_time = clock.unix_timestamp;
    let last_accrual = token_vault_state.last_yield_accrual;
    
    if current_time <= last_accrual {
        return Ok(());
    }
    
    let time_elapsed = (current_time - last_accrual) as u64;
    let seconds_per_year = 31_536_000u64; // 365 * 24 * 60 * 60
    let yield_rate = token_vault_state.current_yield_rate;
    
    if yield_rate == 0 {
        token_vault_state.last_yield_accrual = current_time;
        return Ok(());
    }
    
    // Calculate yield factor
    // yield_rate is in basis points scaled by 1e6 (e.g., 5.25% = 52500000)
    // We want: yield_rate / 1e8 * time_elapsed / seconds_per_year
    let yield_factor_numerator = (yield_rate as u128)
        .checked_mul(time_elapsed as u128)
        .ok_or(RwaError::MathOverflow)?;
    
    let yield_factor_denominator = 100_000_000u128
        .checked_mul(seconds_per_year as u128)
        .ok_or(RwaError::MathOverflow)?;
    
    let yield_factor = yield_factor_numerator
        .checked_div(yield_factor_denominator)
        .ok_or(RwaError::MathOverflow)?;
    
    // Apply yield to total underlying assets
    let yield_accrued = (token_vault_state.total_underlying_assets as u128)
        .checked_mul(yield_factor)
        .ok_or(RwaError::MathOverflow)?
        .checked_div(1_000_000_000u128)
        .ok_or(RwaError::MathOverflow)? as u64;
    
    token_vault_state.total_underlying_assets = token_vault_state
        .total_underlying_assets
        .checked_add(yield_accrued)
        .ok_or(RwaError::MathOverflow)?;
    
    // Recalculate NAV
    token_vault_state.nav_per_token = (token_vault_state.total_underlying_assets as u128)
        .checked_mul(1_000_000_000u128)
        .ok_or(RwaError::MathOverflow)?
        .checked_div(token_vault_state.total_supply as u128)
        .ok_or(RwaError::MathOverflow)? as u64;
    
    token_vault_state.last_yield_accrual = current_time;
    token_vault_state.last_nav_update = current_time;
    
    Ok(())
}
