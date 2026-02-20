use anchor_lang::prelude::*;

use crate::errors::RwaError;
use crate::events::*;
use crate::state::*;

/// Add an account to the whitelist or blacklist
#[derive(Accounts)]
pub struct AddToList<'info> {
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
        init_if_needed,
        payer = admin,
        space = AccountList::LEN,
        seeds = [
            b"account_list",
            if is_whitelist { b"whitelist" } else { b"blacklist" }.as_ref()
        ],
        bump
    )]
    pub account_list: Account<'info, AccountList>,
    
    /// The account to add to the list
    /// CHECK: Account to whitelist/blacklist
    pub account_to_add: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<AddToList>, is_whitelist: bool) -> Result<()> {
    let account_list = &mut ctx.accounts.account_list;
    
    // Initialize if needed
    if account_list.count == 0 {
        account_list.is_whitelist = is_whitelist;
        account_list.bump = *ctx.bumps.get("account_list").unwrap();
    }
    
    // Verify list type matches
    require!(
        account_list.is_whitelist == is_whitelist,
        RwaError::Unauthorized
    );
    
    // Add account
    account_list.add_account(ctx.accounts.account_to_add.key())?;
    
    // Update compliance state counts
    let compliance_state = &mut ctx.accounts.compliance_state;
    if is_whitelist {
        compliance_state.whitelist_count = account_list.count;
    } else {
        compliance_state.blacklist_count = account_list.count;
    }
    
    // Emit event
    emit!(ComplianceEvent {
        action: "add_to_list".to_string(),
        account: ctx.accounts.account_to_add.key(),
        reason: if is_whitelist { "whitelist" } else { "blacklist" }.to_string(),
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    msg!(
        "Added {} to {} (count: {})",
        ctx.accounts.account_to_add.key(),
        if is_whitelist { "whitelist" } else { "blacklist" },
        account_list.count
    );
    
    Ok(())
}
