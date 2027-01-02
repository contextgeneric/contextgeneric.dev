use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasLabel {
    fn label(&self) -> String;
}

pub struct Name<'a>(pub &'a str);

impl HasLabel for Name<'_> {
    fn label(&self) -> String {
        self.0.to_owned()
    }
}

#[derive(CgpData)]
pub enum Tag<'a> {
    Name(Name<'a>),
}

pub fn show(text: &str) -> String {
    Tag::Name(Name(text)).label()
}

fn main() {}
