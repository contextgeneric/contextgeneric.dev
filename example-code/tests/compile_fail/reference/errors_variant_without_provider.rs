use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dispatch]
pub trait CanEncode<T> {
    fn encode(&self, #[dispatch] value: &T) -> String;
}

pub struct Text(pub String);
pub struct Number(pub u64);

#[derive(CgpData)]
pub enum Value {
    Text(Text),
    Number(Number),
}

#[cgp_impl(new EncodeText)]
impl Encoder<Text> {
    fn encode(&self, value: &Text) -> String {
        value.0.clone()
    }
}

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.Text: EncodeText,
        @EncoderComponent.Value: UseDispatch,
    }
}

check_components! {
    App {
        EncoderComponent: Value,
    }
}

fn main() {}
