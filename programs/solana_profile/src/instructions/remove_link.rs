use anchor_lang::prelude::*;

use crate::{constants::*, error::ProfileError, state::*};

#[derive(Accounts)]
#[instruction(index: u8)]
pub struct RemoveLink<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [PROFILE_SEED, owner.key().as_ref()],
        bump = profile.bump,
        has_one = owner,
        constraint = (index as usize) < profile.links.len() @ ProfileError::InvalidLinkIndex,
        realloc = profile.to_account_info().data_len() - link_space(&profile, index),
        realloc::payer = owner,
        realloc::zero = false
    )]
    pub profile: Account<'info, Profile>,
    pub system_program: Program<'info, System>,
}

// Realloc runs before the other constraints, so an index that doesn't exist
// counts as zero bytes here, and the index constraint rejects it right after.
fn link_space(profile: &Profile, index: u8) -> usize {
    profile
        .links
        .get(index as usize)
        .map_or(0, |link| Link::space(&link.label, &link.url))
}

pub fn handle_remove_link(ctx: Context<RemoveLink>, index: u8) -> Result<()> {
    ctx.accounts.profile.links.remove(index as usize);
    Ok(())
}
