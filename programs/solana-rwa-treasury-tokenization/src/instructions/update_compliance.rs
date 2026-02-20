use anchor_lang::prelude::*;

use crate::errors::RwaError;
use crate::state::*;

/// Update compliance settings
/// 
/// This allows enabling/disabling compliance checks and
/// switching between whitelist and blacklist modes.
#[derive(Accounts)]
pub struct UpdateCompliance<'info> {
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
        seeds = [b"compliance"],
        bump = compliance_state.bump
    )]
    pub compliance_state: Account<'info, ComplianceState>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<UpdateCompliance>,
    enabled: bool,
    whitelist_mode: bool,
) -> Result<()> {
    let compliance_state = &mut ctx.accounts.compliance_state;
    
    compliance_state.enabled = enabled;
    compliance_state.whitelist_mode = whitelist_mode;
    
    msg!(
        "Compliance {} (mode: {})",
        if enabled { "enabled" } else { "disabled" },
        if whitelist_mode { "whitelist" } else { "blacklist" }
    );
    
    Ok(())
}
