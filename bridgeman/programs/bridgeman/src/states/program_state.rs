use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct ProgramState{
    pub admin  : Pubkey,
    pub  is_active : bool,
    pub total_locked: u64,
    pub total_minted : u64,
    pub bump : u8,
    pub original_mint : Pubkey,
    pub wrapped_mint :Pubkey
}