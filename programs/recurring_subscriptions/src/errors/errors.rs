use anchor_lang::prelude::*;

#[error_code]
pub enum SubscriptionError {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Plan not active")]
    PlanNotActive,
    #[msg("Subscription already exists")]
    AlreadySubscribed,
    #[msg("Subscription not active")]
    SubscriptionNotActive,
    #[msg("Not subscription owner")]
    NotSubscriptionOwner,
    #[msg("Charge not due yet")]
    NotDue,
    #[msg("Insufficient vault funds")]
    InsufficientVaultFunds,
    #[msg("Math overflow")]
    MathOverflow,
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Invalid seeds")]
    InvalidSeeds,
}
