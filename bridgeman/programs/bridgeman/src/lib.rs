use anchor_lang::prelude::*;

declare_id!("CdxWsKSeshbtznf11PJeY89qNeXNR9ZyMC2PyYvyNpkB");

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod states;

#[program]
pub mod bridgeman {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
