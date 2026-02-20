use anchor_lang::prelude::*;

pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;
pub mod utils;

use instructions::*;

declare_id!("RWA1Tokenization1111111111111111111111");

#[program]
pub mod solana_rwa_treasury_tokenization {
    use super::*;

    /// Initialize the RWA treasury tokenization protocol
    pub fn initialize(
        ctx: Context<Initialize>,
        protocol_fee_bps: u16,
        min_mint_amount: u64,
        min_redeem_amount: u64,
        oracle_staleness_threshold: u64,
    ) -> Result<()> {
        instructions::initialize::handler(
            ctx,
            protocol_fee_bps,
            min_mint_amount,
            min_redeem_amount,
            oracle_staleness_threshold,
        )
    }

    /// Mint new RWA tokens when underlying assets are deposited
    pub fn mint(ctx: Context<Mint>, underlying_amount: u64) -> Result<()> {
        instructions::mint::handler(ctx, underlying_amount)
    }

    /// Redeem RWA tokens for underlying assets
    pub fn redeem(ctx: Context<Redeem>, token_amount: u64) -> Result<()> {
        instructions::redeem::handler(ctx, token_amount)
    }

    /// Update yield rate from oracle
    pub fn update_yield_oracle(
        ctx: Context<UpdateYieldOracle>,
        yield_rate: u64,
        accrue_now: bool,
    ) -> Result<()> {
        instructions::update_yield_oracle::handler(ctx, yield_rate, accrue_now)
    }

    /// Pause or unpause the protocol
    pub fn pause(ctx: Context<Pause>, paused: bool) -> Result<()> {
        instructions::pause::handler(ctx, paused)
    }

    /// Update compliance settings
    pub fn update_compliance(
        ctx: Context<UpdateCompliance>,
        enabled: bool,
        whitelist_mode: bool,
    ) -> Result<()> {
        instructions::update_compliance::handler(ctx, enabled, whitelist_mode)
    }

    /// Add account to whitelist or blacklist
    pub fn add_to_list(ctx: Context<AddToList>, is_whitelist: bool) -> Result<()> {
        instructions::add_to_list::handler(ctx, is_whitelist)
    }

    /// Remove account from whitelist or blacklist
    pub fn remove_from_list(ctx: Context<RemoveFromList>, is_whitelist: bool) -> Result<()> {
        instructions::remove_from_list::handler(ctx, is_whitelist)
    }

    /// Manually trigger yield accrual
    pub fn accrue_yield(ctx: Context<AccrueYield>) -> Result<()> {
        instructions::accrue_yield::handler(ctx)
    }
}
