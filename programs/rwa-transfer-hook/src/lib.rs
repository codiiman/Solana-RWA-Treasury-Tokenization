use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, Token2022};

declare_id!("RWATransferHook111111111111111111111111");

/// Transfer hook program for Token-2022 compliance
/// 
/// This program is called by the Token-2022 program on every transfer
/// to enforce compliance rules (whitelist/blacklist checks).
/// 
/// Note: In production, this would use CPI to call the main program
/// or read compliance state directly. This is a simplified version.
#[program]
pub mod rwa_transfer_hook {
    use super::*;

    /// Transfer hook instruction called by Token-2022
    /// 
    /// This is invoked automatically by Token-2022 on every transfer.
    /// It checks compliance rules and blocks transfers if necessary.
    /// 
    /// The main program's compliance state is passed as remaining_accounts
    /// and checked via CPI or direct account reading.
    pub fn on_transfer(ctx: Context<OnTransfer>, _amount: u64) -> Result<()> {
        // For now, this is a stub that allows all transfers
        // In production, this would:
        // 1. Read compliance state from remaining_accounts
        // 2. Check whitelist/blacklist
        // 3. Block transfers if needed
        
        // Extract source and destination from the transfer context
        // These are passed by Token-2022 program
        msg!("Transfer hook called - allowing transfer");
        
        // TODO: Implement compliance checks via CPI to main program
        // or by reading compliance state accounts directly
        
        Ok(())
    }
}

#[derive(Accounts)]
pub struct OnTransfer<'info> {
    /// CHECK: Source authority (from transfer)
    pub source_authority: AccountInfo<'info>,
    
    /// CHECK: Destination authority (from transfer)
    pub destination_authority: AccountInfo<'info>,
    
    /// CHECK: Token account (from transfer)
    pub token_account: AccountInfo<'info>,
    
    /// CHECK: Mint (from transfer)
    pub mint: AccountInfo<'info>,
    
    /// Remaining accounts would include:
    /// - Compliance state account
    /// - Whitelist/blacklist accounts
    /// These are passed by the caller and can be validated here
}
