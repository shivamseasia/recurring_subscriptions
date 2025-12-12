use anchor_lang::prelude::*;

#[account]
pub struct SubscriptionState {
    pub subscriber: Pubkey,
    pub plan: Pubkey,
    /// unix timestamp last paid
    pub last_paid_ts: i64,
    /// unix timestamp next due
    pub next_due_ts: i64,
    /// active flag
    pub active: u8,
    pub bump: u8,
}
