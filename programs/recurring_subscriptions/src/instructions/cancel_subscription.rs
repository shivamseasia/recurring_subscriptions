use anchor_lang::prelude::*;
use crate::state::SubscriptionState;
use crate::events::*;
use crate::constants::*;
use crate::errors::SubscriptionError;
use anchor_spl::token::{self, Revoke, Token};

pub fn cancel_subscription(ctx: Context<CancelSubscription>) -> Result<()> {
    let sub = &mut ctx.accounts.subscription_state;
    require!(sub.active == 1, SubscriptionError::SubscriptionNotActive);
    require!(ctx.accounts.subscriber.key() == sub.subscriber, SubscriptionError::NotSubscriptionOwner);

    // Revoke delegate on user's token account (best-effort)
    let cpi_accounts = Revoke {
        source: ctx.accounts.user_token_account.to_account_info(),
        authority: ctx.accounts.subscriber.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    token::revoke(cpi_ctx)?;

    sub.active = 0;

    emit!(SubscriptionCancelled {
        subscriber: sub.subscriber,
        plan: sub.plan,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct CancelSubscription<'info> {
    #[account(mut)]
    pub subscriber: Signer<'info>,

    #[account(mut, seeds = [SUBSCRIPTION_SEED, subscription_state.plan.as_ref(), subscriber.key().as_ref()], bump = subscription_state.bump)]
    pub subscription_state: Account<'info, SubscriptionState>,

    /// subscriber token account
    #[account(mut)]
    pub user_token_account: Account<'info, anchor_spl::token::TokenAccount>,

    pub token_program: Program<'info, Token>,
}
