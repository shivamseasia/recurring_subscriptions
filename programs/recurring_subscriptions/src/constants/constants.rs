use anchor_lang::prelude::*;

#[constant]
/// Seeds
pub const PLAN_SEED: &[u8] = b"plan";
pub const SUBSCRIPTION_SEED: &[u8] = b"subscription";
pub const VAULT_SEED: &[u8] = b"vault";

/// Sizes
pub const PLAN_SIZE: usize = 32 // owner
    + 1 // bump
    + 8 // price_raw
    + 8 // interval_days
    + 8 // grace_days
    + 8 // total_subscribers
    + 1; // active flag

pub const SUBSCRIPTION_SIZE: usize = 32 // subscriber
    + 32 // plan pubkey
    + 8 // last_paid_ts
    + 8 // next_due_ts
    + 1 // active
    + 1; // bump

pub const VAULT_SIZE: usize = 8; // no data - account exists

pub const USER_SUB_SIZE: usize = SUBSCRIPTION_SIZE;

/// Token decimals and lamports helper (kept for parity)
pub const TOKEN_DECIMALS: u8 = 6; // typical for USDC
pub const TOKEN_BASE: u128 = 1_000_000u128; // 10^6

pub const LAMPORTS_PER_SOL: u128 = 1_000_000_000u128;
