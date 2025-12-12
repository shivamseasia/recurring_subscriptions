use anchor_lang::prelude::*;
use crate::state::PlanState;
use crate::errors::SubscriptionError;
use crate::events::*;
use anchor_spl::token::{self, Transfer, Token, TokenAccount};
use crate::constants::*;

pub fn withdraw_tokens(ctx: Context<WithdrawTokens>, amount: u64) -> Result<()> {
    let plan = &ctx.accounts.plan_state;
    require!(ctx.accounts.owner.key() == plan.owner, SubscriptionError::Unauthorized);

    // Use vault PDA as signer to transfer from vault_token_account to owner_token_account
    let plan_key = plan.key();
    let vault_seeds = &[
        VAULT_SEED.as_ref(),
        plan_key.as_ref(),
        &[plan.bump], // using plan.bump here is convenient but you may store a separate vault bump if desired
    ];
    // It's safer to derive vault bump separately; for simplicity we reuse plan.bump. If you prefer separate bump,
    // update constants and plan_state to store vault_bump.
    let signer_seeds = &[&vault_seeds[..]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.vault_token_account.to_account_info(),
        to: ctx.accounts.owner_token_account.to_account_info(),
        authority: ctx.accounts.vault_authority.to_account_info(),
    };

    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );

    token::transfer(cpi_ctx, amount)?;

    emit!(Withdrawn { owner: plan.owner, amount });

    Ok(())
}

#[derive(Accounts)]
pub struct WithdrawTokens<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(seeds = [PLAN_SEED, owner.key().as_ref()], bump = plan_state.bump)]
    pub plan_state: Account<'info, PlanState>,

    /// vault authority PDA (used as owner of vault_token_account)
    /// For simplicity we expect this to be `[VAULT_SEED, plan.key()]`
    /// Caller must ensure vault_authority bump derivation matches the account.
    #[account(mut, seeds = [VAULT_SEED, plan_state.key().as_ref()], bump = plan_state.bump)]
    pub vault_authority: UncheckedAccount<'info>,

    /// vault token account (owned by vault_authority)
    #[account(mut)]
    pub vault_token_account: Account<'info, TokenAccount>,

    /// owner's ATA to receive funds (init_if_needed allowed)
    #[account(mut)]
    pub owner_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}
