use anchor_lang::prelude::*;

#[account]
pub struct PlanState {
    pub owner: Pubkey,
    pub bump: u8,
    /// price per interval in raw token units (e.g., USDC raw units)
    pub price_raw: u64,
    /// interval in days
    pub interval_days: i64,
    /// grace period in days
    pub grace_days: i64,
    /// total subscribers
    pub total_subscribers: u64,
    /// active flag (1 = active)
    pub active: u8,
    /// mint of the token used for payments
    pub mint: Pubkey,
}
