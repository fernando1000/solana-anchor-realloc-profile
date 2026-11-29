use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Link {
    pub label: String,
    pub url: String,
}

#[account]
pub struct Profile {
    pub owner: Pubkey,
    pub bump: u8,
    pub name: String,
    pub bio: String,
    pub links: Vec<Link>,
}

impl Profile {
    // discriminator + owner + bump + the 4-byte length of name, bio and links
    pub const BASE_SPACE: usize = 8 + 32 + 1 + 4 + 4 + 4;

    pub fn space(name: &str, bio: &str) -> usize {
        Self::BASE_SPACE + name.len() + bio.len()
    }
}

impl Link {
    pub fn space(label: &str, url: &str) -> usize {
        4 + label.len() + 4 + url.len()
    }
}
