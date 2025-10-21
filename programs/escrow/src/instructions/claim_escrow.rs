use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken, token_2022::{close_account, transfer_checked, CloseAccount, Token2022, TransferChecked}, token_interface::{Mint, TokenAccount}};

use crate::instructions::OfferAccount;

use crate::error::CustomError;


#[derive(Accounts)]
#[instruction(offer_id: [u8; 12])]
pub struct ClaimEscrow<'info> {

    #[account(mut)]
    pub maker: SystemAccount<'info>,

    #[account(mut)]
    pub taker: Signer<'info>,
    
    #[account(
        init_if_needed,
        payer = taker,
        associated_token::mint = mint_account,
        associated_token::authority = taker,
        associated_token::token_program = token_program
    )]
    pub taker_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub mint_account: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        close = maker,
        seeds = [b"offer".as_ref(), maker.key().as_ref(), offer_id.as_ref()],
        bump
    )]
    pub offer_account: Account<'info, OfferAccount>,

    #[account(mut)]
    pub vault: InterfaceAccount<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>
}


impl<'info> ClaimEscrow<'info> {
    pub fn process(&mut self, offer_id: [u8; 12], offer_account_bump: u8) -> Result<()> {
        //verify taker = escrow.receiver
        let offer_account = &mut self.offer_account;
        require!(offer_account.taker == self.taker.key(), CustomError::WrongReceiver);
        require!(offer_account.id == offer_id, CustomError::WrongOfferId);

        let maker_key = self.maker.key();
        let seeds: &[&[&[u8]]] = &[&[b"offer".as_ref(), maker_key.as_ref(), offer_id.as_ref(), &[offer_account_bump]]];

        //transfer token to taker
        let transfer_ctx = CpiContext::new_with_signer(
            self.token_program.to_account_info(), 
            TransferChecked {
                from: self.vault.to_account_info(),
                mint: self.mint_account.to_account_info(),
                to: self.taker_token_account.to_account_info(),
                authority: self.offer_account.to_account_info()
            }, 
            seeds
        );
        transfer_checked(transfer_ctx, self.offer_account.amount, self.offer_account.decimals)?;

        //close vault account
        let close_account_ctx = CpiContext::new_with_signer(
            self.token_program.to_account_info(), 
            CloseAccount {
                account: self.vault.to_account_info(),
                destination: self.maker.to_account_info(),
                authority: self.offer_account.to_account_info()
            }, 
            seeds
        );
        close_account(close_account_ctx)?;
        Ok(())
    }
}