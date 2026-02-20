use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, TokenAccount};

/// Global configuration account storing protocol-wide settings
/// This account is initialized once and controls the entire protocol
#[account]
#[derive(Default)]
pub struct GlobalConfig {
    /// Authority that can update config, pause program, etc.
    pub admin: Pubkey,
    
    /// PDA bump seed for this account
    pub bump: u8,
    
    /// Whether the program is currently paused
    pub paused: bool,
    
    /// Treasury wallet for collecting fees
    pub treasury: Pubkey,
    
    /// Protocol fee in basis points (10000 = 100%)
    pub protocol_fee_bps: u16,
    
    /// Minimum mint amount in base units
    pub min_mint_amount: u64,
    
    /// Minimum redeem amount in base units
    pub min_redeem_amount: u64,
    
    /// Oracle staleness threshold in seconds
    pub oracle_staleness_threshold: u64,
    
    /// Whether minting is currently enabled
    pub minting_enabled: bool,
    
    /// Whether redemption is currently enabled
    pub redemption_enabled: bool,
    
    /// Reserved space for future upgrades
    pub _reserved: [u8; 64],
}

impl GlobalConfig {
    pub const LEN: usize = 8 + // discriminator
        32 + // admin
        1 + // bump
        1 + // paused
        32 + // treasury
        2 + // protocol_fee_bps
        8 + // min_mint_amount
        8 + // min_redeem_amount
        8 + // oracle_staleness_threshold
        1 + // minting_enabled
        1 + // redemption_enabled
        64; // _reserved
}

/// Token vault state tracking the tokenized treasury position
/// This account stores the current state of the tokenized assets
#[account]
#[derive(Default)]
pub struct TokenVaultState {
    /// The mint of the RWA token (Token-2022)
    pub mint: Pubkey,
    
    /// PDA bump seed
    pub bump: u8,
    
    /// Current total supply of RWA tokens
    pub total_supply: u64,
    
    /// Total underlying assets (in base units, e.g., USD cents)
    /// This represents the total value of tokenized treasuries
    pub total_underlying_assets: u64,
    
    /// Net Asset Value per token (scaled by 1e9 for precision)
    /// NAV = total_underlying_assets / total_supply
    pub nav_per_token: u64,
    
    /// Current annual yield rate in basis points (scaled by 1e6)
    /// Example: 5.25% APY = 52500000 (5.25 * 1e6)
    pub current_yield_rate: u64,
    
    /// Last time yield was accrued (Unix timestamp)
    pub last_yield_accrual: i64,
    
    /// Last time NAV was updated (Unix timestamp)
    pub last_nav_update: i64,
    
    /// Pyth oracle account for yield rate
    pub yield_oracle: Pubkey,
    
    /// Pyth oracle account for NAV/price feed
    pub nav_oracle: Option<Pubkey>,
    
    /// Attester authority that can authorize mints/redemptions
    pub attester: Pubkey,
    
    /// Reserved space for future upgrades
    pub _reserved: [u8; 32],
}

impl TokenVaultState {
    pub const LEN: usize = 8 + // discriminator
        32 + // mint
        1 + // bump
        8 + // total_supply
        8 + // total_underlying_assets
        8 + // nav_per_token
        8 + // current_yield_rate
        8 + // last_yield_accrual
        8 + // last_nav_update
        32 + // yield_oracle
        1 + 32 + // nav_oracle (Option<Pubkey>)
        32 + // attester
        32; // _reserved
}

/// Compliance state for managing whitelists, blacklists, and transfer restrictions
#[account]
#[derive(Default)]
pub struct ComplianceState {
    /// PDA bump seed
    pub bump: u8,
    
    /// Whether compliance checks are enabled
    pub enabled: bool,
    
    /// Whether to use whitelist (true) or blacklist (false) mode
    pub whitelist_mode: bool,
    
    /// Number of whitelisted accounts
    pub whitelist_count: u32,
    
    /// Number of blacklisted accounts
    pub blacklist_count: u32,
    
    /// Reserved space for future compliance features
    pub _reserved: [u8; 128],
}

impl ComplianceState {
    pub const LEN: usize = 8 + // discriminator
        1 + // bump
        1 + // enabled
        1 + // whitelist_mode
        4 + // whitelist_count
        4 + // blacklist_count
        128; // _reserved
}

/// Account list for storing whitelisted or blacklisted addresses
/// Uses a simple account-based approach (can be extended with Merkle trees)
#[account]
pub struct AccountList {
    /// PDA bump seed
    pub bump: u8,
    
    /// List type: true for whitelist, false for blacklist
    pub is_whitelist: bool,
    
    /// Number of accounts in this list
    pub count: u32,
    
    /// Array of account public keys (max 100 accounts per list)
    pub accounts: [Pubkey; 100],
}

impl AccountList {
    pub const LEN: usize = 8 + // discriminator
        1 + // bump
        1 + // is_whitelist
        4 + // count
        (32 * 100); // accounts array
    
    pub fn add_account(&mut self, account: Pubkey) -> Result<()> {
        if self.count >= 100 {
            return Err(anchor_lang::error!(crate::errors::RwaError::MathOverflow));
        }
        if self.contains(account) {
            return Ok(()); // Already exists
        }
        self.accounts[self.count as usize] = account;
        self.count += 1;
        Ok(())
    }
    
    pub fn remove_account(&mut self, account: Pubkey) -> Result<()> {
        for i in 0..self.count as usize {
            if self.accounts[i] == account {
                // Move last element to this position
                self.accounts[i] = self.accounts[(self.count - 1) as usize];
                self.count -= 1;
                return Ok(());
            }
        }
        Ok(()) // Not found, but that's okay
    }
    
    pub fn contains(&self, account: Pubkey) -> bool {
        for i in 0..self.count as usize {
            if self.accounts[i] == account {
                return true;
            }
        }
        false
    }
}
