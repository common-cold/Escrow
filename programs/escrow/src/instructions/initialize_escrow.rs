use anchor_lang::prelude::*;
use anchor_lang::{account, InitSpace, Key, Result, Space, ToAccountInfo};

use anchor_spl::token_interface::{Mint, TokenAccount};
use anchor_spl::token_2022::{transfer_checked, Token2022, TransferChecked};
use anchor_spl::{associated_token::AssociatedToken};

#[derive(Accounts)]
#[instruction(offer_id: [u8; 12])]
pub struct InitializeEscrow<'info> {
    
    #[account(mut)]
    pub maker: Signer<'info>,

    #[account(mut)]
    pub maker_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub mint_account: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = maker,
        space = 8 + OfferAccount::INIT_SPACE,
        seeds = [b"offer".as_ref(), maker.key().as_ref(), offer_id.as_ref()],
        bump
    )]
    pub offer_account: Account<'info, OfferAccount>,

    #[account(
        init,
        payer = maker,
        associated_token::mint = mint_account,
        associated_token::authority = offer_account,
        associated_token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>
}

#[account]
#[derive(InitSpace)]
pub struct OfferAccount {
    pub id: [u8; 12],
    pub maker: Pubkey,
    pub taker: Pubkey,
    pub mint: Pubkey,
    pub amount: u64,
    pub decimals: u8,
    pub bump: u8
}

impl<'info> InitializeEscrow<'info> {
    pub fn process(&mut self, offer_id: [u8; 12], receiver: Pubkey, amount: u64, decimals: u8, offer_account_bump: u8) -> Result<()> {
        
        emit!(OfferEvent { offer_id });

        //add data in offer account
        let offer_account = &mut self.offer_account;
        offer_account.id = offer_id;
        offer_account.maker = self.maker.key();
        offer_account.taker = receiver;
        offer_account.mint = self.mint_account.key();
        offer_account.amount = amount;
        offer_account.decimals = decimals;
        offer_account.bump = offer_account_bump;


        //transfer token from maker to vault
        let transfer_ctx = CpiContext::new(
            self.token_program.to_account_info(), 
            TransferChecked {
                from: self.maker_token_account.to_account_info(),
                mint: self.mint_account.to_account_info(),
                to: self.vault.to_account_info(),
                authority: self.maker.to_account_info()
            }
        );
        transfer_checked(transfer_ctx, amount, decimals)?;

        Ok(())
    }
}


#[event]
pub struct OfferEvent {
    pub offer_id: [u8; 12],
}