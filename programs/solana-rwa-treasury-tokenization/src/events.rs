use anchor_lang::prelude::*;

/// Event emitted when new tokens are minted
#[event]
pub struct MintEvent {
    pub user: Pubkey,
    pub amount: u64,
    pub nav_per_token: u64,
    pub total_supply: u64,
    pub timestamp: i64,
}

/// Event emitted when tokens are redeemed/burned
#[event]
pub struct RedeemEvent {
    pub user: Pubkey,
    pub amount: u64,
    pub nav_per_token: u64,
    pub total_supply: u64,
    pub timestamp: i64,
}

/// Event emitted when yield is accrued
#[event]
pub struct YieldAccrualEvent {
    pub previous_nav: u64,
    pub new_nav: u64,
    pub yield_rate: u64,
    pub total_supply: u64,
    pub timestamp: i64,
}

/// Event emitted when oracle is updated
#[event]
pub struct OracleUpdateEvent {
    pub yield_rate: u64,
    pub nav_per_token: u64,
    pub timestamp: i64,
}

/// Event emitted when compliance action occurs
#[event]
pub struct ComplianceEvent {
    pub action: String,
    pub account: Pubkey,
    pub reason: String,
    pub timestamp: i64,
}

/// Event emitted when program is paused/unpaused
#[event]
pub struct PauseEvent {
    pub paused: bool,
    pub timestamp: i64,
}
