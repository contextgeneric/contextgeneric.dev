//! `docs/reference/extensible-data/extraction/has_extractor_ref.md`, *Errors*: the token
//! borrows its word.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, HasExtractorRef};

pub fn is_number<T>(token: &T) -> bool
where
    T: HasExtractorRef,
    for<'a> T::ExtractorRef<'a>: ExtractField<Symbol!("Number")>,
{
    token.extractor_ref().extract_field(PhantomData).is_ok()
}

#[derive(ExtractField)]
pub enum Token<'a> {
    Word(&'a str),
    Number(u64),
}

pub fn check(word: &str) -> bool {
    let token = Token::Word(word);

    is_number(&token)
}

fn main() {}
