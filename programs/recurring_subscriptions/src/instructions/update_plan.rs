use anchor_lang::prelude::*;
use crate::state::PlanState;
use crate::events::*;
use crate::constants::*;
use crate::errors::SubscriptionError;

pub fn update_plan(
    ctx: Context<UpdatePlan>,
    price_raw: Option<u64>,
    interval_days: Option<i64>,
    grace_days: Option<i64>,
) -> Result<()> {
    let plan = &mut ctx.accounts.plan_state;
    require!(ctx.accounts.owner.key() == plan.owner, SubscriptionError::Unauthorized);

    if let Some(p) = price_raw {
        plan.price_raw = p;
    }
    if let Some(i) = interval_days {
        plan.interval_days = i;
    }
    if let Some(g) = grace_days {
        plan.grace_days = g;
    }

    emit!(PlanUpdated { plan: plan.key() });
    Ok(())
}

#[derive(Accounts)]
pub struct UpdatePlan<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(mut, seeds = [PLAN_SEED, owner.key().as_ref()], bump = plan_state.bump)]
    pub plan_state: Account<'info, PlanState>,
}
