use cgp::prelude::*;

#[cgp_auto_dispatch]
pub trait HasLabel {
    fn label(&self) -> String;
}

#[derive(CgpData)]
pub enum Tag<'t> {
    Name(Name<'t>),
}

pub struct Name<'t>(pub &'t str);

impl HasLabel for Name<'_> {
    fn label(&self) -> String {
        self.0.to_owned()
    }
}

fn show(text: &str) -> String {
    Tag::Name(Name(text)).label()
}

fn main() {
    show("hi");
}
