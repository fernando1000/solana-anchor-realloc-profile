use anchor_lang::prelude::*;

use crate::{constants::*, error::ProfileError, state::*};

#[derive(Accounts)]
#[instruction(name: String, bio: String)]
pub struct CreateProfile<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = Profile::space(&name, &bio),
        seeds = [PROFILE_SEED, owner.key().as_ref()],
        bump
    )]
    pub profile: Account<'info, Profile>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_profile(ctx: Context<CreateProfile>, name: String, bio: String) -> Result<()> {
    require!(name.len() <= MAX_NAME_LEN, ProfileError::NameTooLong);
    require!(bio.len() <= MAX_BIO_LEN, ProfileError::BioTooLong);

    let profile = &mut ctx.accounts.profile;
    profile.owner = ctx.accounts.owner.key();
    profile.bump = ctx.bumps.profile;
    profile.name = name;
    profile.bio = bio;
    profile.links = Vec::new();
    Ok(())
}
