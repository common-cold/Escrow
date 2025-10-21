use anchor_lang::prelude::*;

#[error_code]
pub enum CustomError {
    
    #[msg("Receiver does not match")]
    WrongReceiver,

    #[msg("Offer Id does not match")]
    WrongOfferId
}