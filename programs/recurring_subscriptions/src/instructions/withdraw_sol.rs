use crate::constants::*;
use crate::errors::SubscriptionError;
use crate::events::*;
use crate::state::PlanState;
use anchor_lang::prelude::*;
use anchor_lang::system_program;

pub fn withdraw_sol(ctx: Context<WithdrawSol>, amount: u64) -> Result<()> {
    let plan = &ctx.accounts.plan_state;
    require!(
        ctx.accounts.owner.key() == plan.owner,
        SubscriptionError::Unauthorized
    );

    // bind plan.key() to a variable to avoid temporary borrow issue
    let plan_key = plan.key();
    let vault_seeds = &[VAULT_SEED.as_ref(), plan_key.as_ref(), &[plan.bump]];
    let signer_seeds = &[&vault_seeds[..]];

    let vault_lamports = **ctx.accounts.vault.to_account_info().lamports.borrow();
    require!(
        vault_lamports >= amount,
        SubscriptionError::InsufficientVaultFunds
    );

    system_program::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.owner.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
    )?;

    emit!(SolWithdrawn {
        owner: plan.owner,
        amount
    });

    Ok(())
}

#[derive(Accounts)]
pub struct WithdrawSol<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(seeds = [PLAN_SEED, owner.key().as_ref()], bump = plan_state.bump)]
    pub plan_state: Account<'info, PlanState>,

    /// vault PDA holding lamports
    #[account(mut, seeds = [VAULT_SEED, plan_state.key().as_ref()], bump = plan_state.bump)]
    pub vault: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}
