use crate::constants::*;
use crate::errors::SubscriptionError;
use crate::events::*;
use crate::state::{PlanState, SubscriptionState};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

/// Charge subscription if due. Transfers plan.price_raw from subscriber ATA to plan vault ATA.
/// Requires that subscriber previously approved the subscription PDA as delegate for at least price_raw.
/// The subscription_state PDA is used as the delegate signer via seeds.
pub fn charge_subscription(ctx: Context<ChargeSubscription>) -> Result<()> {
    let clock = Clock::get()?;
    let plan = &ctx.accounts.plan_state;

    // ---- STEP 1: take immutable fields FIRST ----
    let sub = &ctx.accounts.subscription_state;
    let subscriber = sub.subscriber;
    let bump = sub.bump;
    let next_due_ts = sub.next_due_ts;
    let active = sub.active;
    let plan_key = plan.key();
    let interval_days = plan.interval_days;
    // ---------------------------------------------

    require!(active == 1, SubscriptionError::SubscriptionNotActive);

    // check due
    require!(
        clock.unix_timestamp >= next_due_ts,
        SubscriptionError::NotDue
    );

    let amount = plan.price_raw;
    require!(amount > 0, SubscriptionError::InvalidAmount);

    // ---- STEP 2: build PDA seeds using copied values ----
    let subscription_seeds = &[
        SUBSCRIPTION_SEED.as_ref(),
        plan_key.as_ref(),
        subscriber.as_ref(),
        &[bump],
    ];
    let signer_seeds = &[&subscription_seeds[..]];

    // ---- STEP 3: ONLY borrow subscription_state *once* for CPI authority ----
    let cpi_accounts = Transfer {
        from: ctx.accounts.user_token_account.to_account_info(),
        to: ctx.accounts.vault_token_account.to_account_info(),
        authority: ctx.accounts.subscription_state.to_account_info(),
    };

    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );

    token::transfer(cpi_ctx, amount)?;

    // ---- STEP 4: Now mutate subscription_state safely ----
    let sub_mut = &mut ctx.accounts.subscription_state;
    let paid_at = clock.unix_timestamp;
    sub_mut.last_paid_ts = paid_at;

    let add_secs = interval_days
        .checked_mul(86400)
        .ok_or(SubscriptionError::MathOverflow)?;

    sub_mut.next_due_ts = paid_at
        .checked_add(add_secs)
        .ok_or(SubscriptionError::MathOverflow)?;

    emit!(Charged {
        subscriber,
        plan: plan_key,
        amount,
        paid_at,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct ChargeSubscription<'info> {
    /// anyone can call charge if due - typically an off-chain cranker or admin
    pub payer: Signer<'info>,

    /// plan PDA
    #[account(mut, seeds = [PLAN_SEED, plan_state.owner.as_ref()], bump = plan_state.bump)]
    pub plan_state: Account<'info, PlanState>,

    /// subscription PDA (seeds as above)
    #[account(mut, seeds = [SUBSCRIPTION_SEED, plan_state.key().as_ref(), subscription_state.subscriber.as_ref()], bump = subscription_state.bump)]
    pub subscription_state: Account<'info, SubscriptionState>,

    /// subscriber's token account (source) - must be mutable
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,

    /// vault token account (destination) - ATA owned by vault PDA (vault PDA is derived using vault seed + plan.key())
    #[account(mut)]
    pub vault_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}
