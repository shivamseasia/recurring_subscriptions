use anchor_lang::prelude::*;
use crate::constants::*;
use crate::events::*;
use crate::state::PlanState;

pub fn create_plan(
    ctx: Context<CreatePlan>,
    price_raw: u64,
    interval_days: i64,
    grace_days: i64,
) -> Result<()> {
    let plan = &mut ctx.accounts.plan_state;
    plan.owner = ctx.accounts.owner.key();
    plan.bump = ctx.bumps.plan_state;
    plan.price_raw = price_raw;
    plan.interval_days = interval_days;
    plan.grace_days = grace_days;
    plan.total_subscribers = 0;
    plan.active = 1;

    // Create vault ATA for plan owner - done by client via `create_associated_token_account` or
    // using init associated in account constraint below. We simply emit event.
    emit!(PlanCreated {
        owner: plan.owner,
        plan: plan.key(),
        price_raw,
        interval_days,
    });

    Ok(())
}

#[derive(Accounts)]
#[instruction(price_raw: u64, interval_days: i64, grace_days: i64)]
pub struct CreatePlan<'info> {
    /// Plan owner (merchant)
    #[account(mut)]
    pub owner: Signer<'info>,

    /// Plan PDA
    #[account(
        init,
        payer = owner,
        seeds = [PLAN_SEED, owner.key().as_ref()],
        bump,
        space = 8 + PLAN_SIZE
    )]
    pub plan_state: Account<'info, PlanState>,

    /// Vault token account (associated token account of plan vault PDA) will be created by client or can be created here as init_if_needed using associated_token
    /// We'll provide seed for vault PDA for signer later
    /// For simplicity, do not init vault here; clients should create associated token account for vault PDA:
    /// associated_token::authority = vault_pda
    /// Keep constraints light here.

    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
    pub token_program: Program<'info, anchor_spl::token::Token>,
}
