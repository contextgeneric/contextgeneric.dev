use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Printer)]
#[derive_dispatch]
pub trait CanPrint<T> {
    fn print(&self, #[dispatch] value: &T) -> String;
}

#[derive(CgpData)]
pub enum Token<'a> {
    Word(Word<'a>),
}

pub struct Word<'a>(pub &'a str);

#[cgp_impl(new PrintWord)]
impl<'a> Printer<Word<'a>> {
    fn print(&self, value: &Word<'a>) -> String {
        value.0.to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        open PrinterComponent;

        @PrinterComponent.<'a> Word<'a>: PrintWord,
        @PrinterComponent.<'a> Token<'a>: UseDispatch,
    }
}

fn show(text: &str) -> String {
    App.print(&Token::Word(Word(text)))
}

fn main() {
    show("hi");
}
