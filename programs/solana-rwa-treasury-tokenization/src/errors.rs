use anchor_lang::prelude::*;

#[error_code]
pub enum RwaError {
    #[msg("Unauthorized: caller is not authorized to perform this action")]
    Unauthorized,
    
    #[msg("Insufficient balance: not enough tokens for this operation")]
    InsufficientBalance,
    
    #[msg("Oracle stale: price/yield oracle data is too old")]
    OracleStale,
    
    #[msg("Oracle invalid: oracle data is invalid or missing")]
    OracleInvalid,
    
    #[msg("Compliance violation: transfer blocked by compliance rules")]
    ComplianceViolation,
    
    #[msg("Program paused: operations are currently paused")]
    ProgramPaused,
    
    #[msg("Invalid mint amount: mint amount must be greater than zero")]
    InvalidMintAmount,
    
    #[msg("Invalid redeem amount: redeem amount must be greater than zero")]
    InvalidRedeemAmount,
    
    #[msg("Invalid yield rate: yield rate must be within valid range")]
    InvalidYieldRate,
    
    #[msg("Math overflow: arithmetic operation overflowed")]
    MathOverflow,
    
    #[msg("Invalid attestation: off-chain attestation is invalid or missing")]
    InvalidAttestation,
    
    #[msg("Redemption not allowed: redemption is currently disabled")]
    RedemptionNotAllowed,
    
    #[msg("Minting not allowed: minting is currently disabled")]
    MintingNotAllowed,
    
    #[msg("Invalid NAV: Net Asset Value calculation failed")]
    InvalidNav,
    
    #[msg("Account not whitelisted: account is not on the whitelist")]
    AccountNotWhitelisted,
    
    #[msg("Account blacklisted: account is on the blacklist")]
    AccountBlacklisted,
    
    #[msg("Invalid timestamp: timestamp is invalid or out of range")]
    InvalidTimestamp,
    
    #[msg("Invalid fee: fee percentage is out of valid range")]
    InvalidFee,
}
