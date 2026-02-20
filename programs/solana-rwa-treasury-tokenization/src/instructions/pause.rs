use anchor_lang::prelude::*;

use crate::errors::RwaError;
use crate::events::*;
use crate::state::*;

/// Pause or unpause the protocol
/// 
/// When paused:
/// - All mint and redeem operations are blocked
/// - Admin operations still work
/// - Useful for emergency situations or maintenance
#[derive(Accounts)]
pub struct Pause<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    #[account(
        mut,
        seeds = [b"global_config"],
        bump = global_config.bump,
        constraint = global_config.admin == admin.key() @ RwaError::Unauthorized
    )]
    pub global_config: Account<'info, GlobalConfig>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Pause>, paused: bool) -> Result<()> {
    let global_config = &mut ctx.accounts.global_config;
    
    global_config.paused = paused;
    
    // Emit event
    emit!(PauseEvent {
        paused,
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    msg!("Protocol {} by admin", if paused { "paused" } else { "unpaused" });
    
    Ok(())
}
