use anchor_lang:: prelude::*;
use anchor_spl::token::*;

use crate::{constants::ANCHOR_DESCRIMINATOR, states::ProgramState};
use crate::errors::ErrorCode::*;

pub fn init(ctx:Context<InitCtx>)->Result<()>{
    let program_state = &mut ctx.accounts.program_state;
    let deployer = &ctx.accounts.deployer;

    if program_state.is_active {
        return Err(ProgramAlreadyInitialized.into());
    }

     program_state.admin = ctx.accounts.deployer.key();
        program_state.is_active = true;
        program_state.total_locked = 0;
        program_state.total_minted = 0;
        program_state.original_mint = ctx.accounts.original_mint.key();
        program_state.wrapped_mint = ctx.accounts.wrapped_mint.key();
        program_state.bump = ctx.bumps.program_state;


    Ok(())
}

#[derive(Accounts)]
pub struct InitCtx<'info> {
    #[account(
        init,
        payer = deployer,
        space = ANCHOR_DESCRIMINATOR + ProgramState::INIT_SPACE, 
        seeds = [b"program_state"],
        bump
    )]
    pub program_state: Account<'info, ProgramState>,

    /// CHECK: Mint
    #[account(
        seeds = [b"mint_auth"],
        bump
    )]
    pub mint_authority: UncheckedAccount<'info>,


    pub original_mint: Account<'info,Mint>,

   
    #[account(
        init,
        payer = deployer,
        mint::decimals = original_mint.decimals,
        mint::authority = mint_authority,
        seeds = [b"wrapped_mint"],
        bump
    )]
    pub wrapped_mint: Account<'info, Mint>,

    #[account(mut)]
    pub deployer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}