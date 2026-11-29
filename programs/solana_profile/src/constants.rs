use anchor_lang::prelude::*;

#[constant]
pub const PROFILE_SEED: &[u8] = b"profile";

pub const MAX_NAME_LEN: usize = 32;
pub const MAX_BIO_LEN: usize = 160;
pub const MAX_LABEL_LEN: usize = 24;
pub const MAX_URL_LEN: usize = 120;
pub const MAX_LINKS: usize = 8;
