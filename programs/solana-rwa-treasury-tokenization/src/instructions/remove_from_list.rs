use anchor_lang::prelude::*;

use crate::errors::RwaError;
use crate::events::*;
use crate::state::*;

/// Remove an account from the whitelist or blacklist
#[derive(Accounts)]
pub struct RemoveFromList<'info> {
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
    
    #[account(
        mut,
        seeds = [
            b"account_list",
            if is_whitelist { b"whitelist" } else { b"blacklist" }.as_ref()
        ],
        bump = account_list.bump
    )]
    pub account_list: Account<'info, AccountList>,
    
    /// The account to remove from the list
    /// CHECK: Account to remove
    pub account_to_remove: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<RemoveFromList>, is_whitelist: bool) -> Result<()> {
    let account_list = &mut ctx.accounts.account_list;
    
    // Verify list type matches
    require!(
        account_list.is_whitelist == is_whitelist,
        RwaError::Unauthorized
    );
    
    // Remove account
    account_list.remove_account(ctx.accounts.account_to_remove.key())?;
    
    // Update compliance state counts
    let compliance_state = &mut ctx.accounts.compliance_state;
    if is_whitelist {
        compliance_state.whitelist_count = account_list.count;
    } else {
        compliance_state.blacklist_count = account_list.count;
    }
    
    // Emit event
    emit!(ComplianceEvent {
        action: "remove_from_list".to_string(),
        account: ctx.accounts.account_to_remove.key(),
        reason: if is_whitelist { "whitelist" } else { "blacklist" }.to_string(),
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    msg!(
        "Removed {} from {} (count: {})",
        ctx.accounts.account_to_remove.key(),
        if is_whitelist { "whitelist" } else { "blacklist" },
        account_list.count
    );
    
    Ok(())
}
