//! `docs/reference/namespaces/default_impls2.md`, *Forms*: the second type needs a known size.

use cgp::prelude::*;

use cgp::core::component::DefaultImpls2;

#[cgp_component(Converter)]
pub trait CanConvert<Source, Target: ?Sized> {
    fn convert(&self, value: &Source) -> Box<Target>;
}

#[cgp_impl(new ConvertToStr)]
#[default_impl(String in DefaultImpls2<ConverterComponent, str>)]
impl Converter<String, str> {
    fn convert(&self, value: &String) -> Box<str> {
        value.as_str().into()
    }
}

fn main() {}
