use anchor_lang::{prelude::*, solana_program::system_instruction::transfer};
use anchor_spl::{associated_token::AssociatedToken, token_2022::{close_account, transfer_checked, CloseAccount, Token2022, TransferChecked}, token_interface::{Mint, TokenAccount}};

use crate::instructions::OfferAccount;


#[derive(Accounts)]
#[instruction(offer_id: [u8; 12])]
pub struct CancelEscrow<'info> {
    
    #[account(mut)]
    pub maker: Signer<'info>,

    #[account(mut)]
    pub maker_token_account: InterfaceAccount<'info, TokenAccount>,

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

impl<'info> CancelEscrow<'info> {
    pub fn process(&mut self, offer_id: [u8; 12], offer_account_bump: u8) -> Result<()> {

        let maker_key = self.maker.key();
        let seeds: &[&[&[u8]]] = &[&[b"offer".as_ref(), maker_key.as_ref(), offer_id.as_ref(), &[offer_account_bump]]];

        //transfer token from vault to maker ATA
        let transfer_ctx = CpiContext::new_with_signer(
            self.token_program.to_account_info(), 
            TransferChecked {
                from: self.vault.to_account_info(),
                mint: self.mint_account.to_account_info(),
                to: self.maker_token_account.to_account_info(),
                authority: self.offer_account.to_account_info()
            }, 
            seeds
        );
        transfer_checked(transfer_ctx, self.offer_account.amount, self.offer_account.decimals)?;
        
        //close vault
        let close_ctx = CpiContext::new_with_signer(
            self.token_program.to_account_info(), 
            CloseAccount {
                account: self.vault.to_account_info(),
                destination: self.maker.to_account_info(),
                authority: self.offer_account.to_account_info()
            }, 
            seeds
        );
        close_account(close_ctx)?;
        
        Ok(())
    }
}
