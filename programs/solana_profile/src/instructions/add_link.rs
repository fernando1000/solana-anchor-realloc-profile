use anchor_lang::prelude::*;

use crate::{constants::*, error::ProfileError, state::*};

#[derive(Accounts)]
#[instruction(label: String, url: String)]
pub struct AddLink<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [PROFILE_SEED, owner.key().as_ref()],
        bump = profile.bump,
        has_one = owner,
        constraint = profile.links.len() < MAX_LINKS @ ProfileError::TooManyLinks,
        realloc = profile.to_account_info().data_len() + Link::space(&label, &url),
        realloc::payer = owner,
        realloc::zero = false
    )]
    pub profile: Account<'info, Profile>,
    pub system_program: Program<'info, System>,
}

pub fn handle_add_link(ctx: Context<AddLink>, label: String, url: String) -> Result<()> {
    require!(label.len() <= MAX_LABEL_LEN, ProfileError::LabelTooLong);
    require!(url.len() <= MAX_URL_LEN, ProfileError::UrlTooLong);

    ctx.accounts.profile.links.push(Link { label, url });
    Ok(())
}
