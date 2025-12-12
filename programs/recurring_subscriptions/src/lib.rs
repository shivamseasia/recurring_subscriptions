use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("ASEYN6F7wEJDswGZZKxpZRpPVqaPY4DcM6D5rBGbtFx3");

#[program]
pub mod recurring_subscriptions {
    use super::*;

    /// Initialize program (store global config if needed)
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize::initialize(ctx)
    }

    /// Admin creates a plan
    pub fn create_plan(
        ctx: Context<CreatePlan>,
        price_raw: u64,
        interval_days: i64,
        grace_days: i64,
    ) -> Result<()> {
        instructions::create_plan::create_plan(ctx, price_raw, interval_days, grace_days)
    }

    /// Admin updates plan
    pub fn update_plan(
        ctx: Context<UpdatePlan>,
        price_raw: Option<u64>,
        interval_days: Option<i64>,
        grace_days: Option<i64>,
    ) -> Result<()> {
        instructions::update_plan::update_plan(ctx, price_raw, interval_days, grace_days)
    }

    /// User subscribes to a plan (approve delegate on their ATA in this call)
    pub fn subscribe(
        ctx: Context<Subscribe>,
        max_approve_amount: u64, // amount user approves the subscription PDA to pull (u64::MAX ok)
    ) -> Result<()> {
        instructions::subscribe::subscribe(ctx, max_approve_amount)
    }

    /// Admin / operator triggers a charge for a subscription if due
    pub fn charge_subscription(ctx: Context<ChargeSubscription>) -> Result<()> {
        instructions::charge_subscription::charge_subscription(ctx)
    }

    /// User cancels their subscription (revokes approve should be done off-chain or via revoke instruction)
    pub fn cancel_subscription(ctx: Context<CancelSubscription>) -> Result<()> {
        instructions::cancel_subscription::cancel_subscription(ctx)
    }

    /// Admin withdraws tokens from plan vault to owner's ATA
    pub fn withdraw_tokens(ctx: Context<WithdrawTokens>, amount: u64) -> Result<()> {
        instructions::withdraw_tokens::withdraw_tokens(ctx, amount)
    }

    /// Admin withdraws SOL from vault (if we accept SOL payments — included for parity)
    pub fn withdraw_sol(ctx: Context<WithdrawSol>, amount: u64) -> Result<()> {
        instructions::withdraw_sol::withdraw_sol(ctx, amount)
    }
}
