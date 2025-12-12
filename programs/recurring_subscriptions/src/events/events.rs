use anchor_lang::prelude::*;

#[event]
pub struct ProgramInitialized {
    pub admin: Pubkey,
}

#[event]
pub struct PlanCreated {
    pub owner: Pubkey,
    pub plan: Pubkey,
    pub price_raw: u64,
    pub interval_days: i64,
}

#[event]
pub struct PlanUpdated {
    pub plan: Pubkey,
}

#[event]
pub struct Subscribed {
    pub subscriber: Pubkey,
    pub plan: Pubkey,
}

#[event]
pub struct SubscriptionCancelled {
    pub subscriber: Pubkey,
    pub plan: Pubkey,
}

#[event]
pub struct Charged {
    pub subscriber: Pubkey,
    pub plan: Pubkey,
    pub amount: u64,
    pub paid_at: i64,
}

#[event]
pub struct Withdrawn {
    pub owner: Pubkey,
    pub amount: u64,
}

#[event]
pub struct SolWithdrawn {
    pub owner: Pubkey,
    pub amount: u64,
}
