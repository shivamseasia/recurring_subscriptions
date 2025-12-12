use anchor_lang::prelude::*;
use crate::constants::*;
use crate::state::{PlanState, SubscriptionState};
use crate::errors::SubscriptionError;
use crate::events::*;
use anchor_spl::token::{self, Token, Approve};
use anchor_spl::token::TokenAccount as SplTokenAccount;

pub fn subscribe(ctx: Context<Subscribe>, max_approve_amount: u64) -> Result<()> {
    let clock = Clock::get()?;
    let plan = &mut ctx.accounts.plan_state;

    require!(plan.active == 1, SubscriptionError::PlanNotActive);

    let sub = &mut ctx.accounts.subscription_state;
    // ensure it is fresh init
    if sub.active == 1 {
        return Err(SubscriptionError::AlreadySubscribed.into());
    }

    sub.subscriber = ctx.accounts.subscriber.key();
    sub.plan = plan.key();
    sub.last_paid_ts = 0;
    sub.next_due_ts = clock.unix_timestamp; // immediate due or can be + interval if you want trial
    sub.active = 1;
    sub.bump = ctx.bumps.subscription_state;

    // increment subscriber count
    plan.total_subscribers = plan
        .total_subscribers
        .checked_add(1)
        .ok_or(SubscriptionError::MathOverflow)?;

    // Approve delegate: make subscription PDA the delegate on user's token account
    // delegate = subscription_state.key()

    let cpi_accounts = Approve {
        to: ctx.accounts.user_token_account.to_account_info(),
        delegate: ctx.accounts.subscription_state.to_account_info(),
        authority: ctx.accounts.subscriber.to_account_info(),
    };

    // user must sign (subscriber is signer)
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);

    // approve amount user provided (u64::MAX to allow unlimited pulls; but pass explicit amount from client)
    token::approve(cpi_ctx, max_approve_amount)?;

    emit!(Subscribed {
        subscriber: ctx.accounts.subscriber.key(),
        plan: plan.key(),
    });

    Ok(())
}

#[derive(Accounts)]
#[instruction(max_approve_amount: u64)]
pub struct Subscribe<'info> {
    #[account(mut)]
    pub subscriber: Signer<'info>,

    /// plan PDA
    #[account(mut, seeds = [PLAN_SEED, plan_state.owner.as_ref()], bump = plan_state.bump)]
    pub plan_state: Account<'info, PlanState>,

    /// subscription PDA
    #[account(
        init_if_needed,
        payer = subscriber,
        seeds = [SUBSCRIPTION_SEED, plan_state.key().as_ref(), subscriber.key().as_ref()],
        bump,
        space = 8 + SUBSCRIPTION_SIZE
    )]
    pub subscription_state: Account<'info, SubscriptionState>,

    #[account(mut)]
    pub user_token_account: Account<'info, SplTokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

