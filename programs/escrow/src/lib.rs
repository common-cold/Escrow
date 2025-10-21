use anchor_lang::prelude::*;

declare_id!("BrfhEtAp13589mfkn1sdYCCoWbaLEsZUrN8maqHCjTQp");

pub mod error;
pub mod instructions;
use crate::instructions::*;

#[program]
pub mod escrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn initialize_escrow<'info> (ctx: Context<'_, '_, '_, 'info, InitializeEscrow<'info>>, offer_id: [u8; 12], receiver: Pubkey, amount: u64, decimals: u8) -> Result<()> {
        ctx.accounts.process(offer_id, receiver, amount, decimals, ctx.bumps.offer_account)
    }

    pub fn claim_escrow<'info> (ctx: Context<'_, '_, '_, 'info, ClaimEscrow<'info>>, offer_id: [u8; 12]) -> Result<()> {
        ctx.accounts.process(offer_id, ctx.bumps.offer_account)
    }

    pub fn cancel_escrow<'info> (ctx: Context<'_, '_, '_, 'info, CancelEscrow<'info>>, offer_id: [u8; 12]) -> Result<()> {
        ctx.accounts.process(offer_id, ctx.bumps.offer_account)
    } 
}

#[derive(Accounts)]
pub struct Initialize {}

