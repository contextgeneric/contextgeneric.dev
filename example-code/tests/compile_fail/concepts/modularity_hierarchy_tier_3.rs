//! *Modularity Hierarchy*, under *Tier 3*: `open` in the table of a foreign type.

use cgp::prelude::*;

#[cgp_component(SelfEncoder)]
pub trait CanEncodeSelf {
    fn encode(&self) -> Vec<u8>;
}

#[cgp_impl(new EncodeSelfAsText)]
#[uses(core::fmt::Display)]
impl SelfEncoder {
    fn encode(&self) -> Vec<u8> {
        self.to_string().into_bytes()
    }
}

#[cgp_impl(new EncodeSelfAsBytes)]
#[uses(AsRef<[u8]>)]
impl SelfEncoder {
    fn encode(&self) -> Vec<u8> {
        self.as_ref().to_vec()
    }
}

delegate_components! {
    String {
        open SelfEncoderComponent;

        @SelfEncoderComponent: EncodeSelfAsText,
    }
}

fn main() {}
