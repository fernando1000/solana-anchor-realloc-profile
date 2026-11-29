use anchor_lang::prelude::*;

use crate::{constants::*, error::ProfileError, state::*};

#[derive(Accounts)]
#[instruction(bio: String)]
pub struct UpdateBio<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [PROFILE_SEED, owner.key().as_ref()],
        bump = profile.bump,
        has_one = owner,
        realloc = profile.to_account_info().data_len() - profile.bio.len() + bio.len(),
        realloc::payer = owner,
        realloc::zero = false
    )]
    pub profile: Account<'info, Profile>,
    pub system_program: Program<'info, System>,
}

pub fn handle_update_bio(ctx: Context<UpdateBio>, bio: String) -> Result<()> {
    require!(bio.len() <= MAX_BIO_LEN, ProfileError::BioTooLong);

    ctx.accounts.profile.bio = bio;
    Ok(())
}
