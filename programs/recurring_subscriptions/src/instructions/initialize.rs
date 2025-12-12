use anchor_lang::prelude::*;
use crate::events::*;

pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
    // currently nothing to store globally, but we emit an event
    emit!(ProgramInitialized { admin: ctx.accounts.admin.key() });
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
}
