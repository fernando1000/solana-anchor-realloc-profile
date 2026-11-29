use anchor_lang::prelude::*;

#[error_code]
pub enum ProfileError {
    #[msg("Name is too long")]
    NameTooLong,
    #[msg("Bio is too long")]
    BioTooLong,
    #[msg("Link label is too long")]
    LabelTooLong,
    #[msg("URL is too long")]
    UrlTooLong,
    #[msg("A profile can have at most 8 links")]
    TooManyLinks,
    #[msg("Invalid link index")]
    InvalidLinkIndex,
}
