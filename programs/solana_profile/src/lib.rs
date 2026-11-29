pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("FS21VGFxtuUmSUSL1SQeAhDMe8SXjpr2hHu8yKSTHmPt");

#[program]
pub mod solana_profile {
    use super::*;

    pub fn create_profile(ctx: Context<CreateProfile>, name: String, bio: String) -> Result<()> {
        handle_create_profile(ctx, name, bio)
    }

    pub fn add_link(ctx: Context<AddLink>, label: String, url: String) -> Result<()> {
        handle_add_link(ctx, label, url)
    }

    pub fn remove_link(ctx: Context<RemoveLink>, index: u8) -> Result<()> {
        handle_remove_link(ctx, index)
    }

    pub fn update_bio(ctx: Context<UpdateBio>, bio: String) -> Result<()> {
        handle_update_bio(ctx, bio)
    }
}
