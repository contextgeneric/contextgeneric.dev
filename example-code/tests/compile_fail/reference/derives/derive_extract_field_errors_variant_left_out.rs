//! `docs/reference/extensible-data/shapes/derive_extract_field.md`, *Errors*: the rectangle is
//! left.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, FinalizeExtractResult, HasExtractor};
pub struct Circle {
    pub radius: f64,
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

#[derive(ExtractField)]
pub enum Shape {
    Circle(Circle),
    Rectangle(Rectangle),
}

pub fn only_circle(shape: Shape) -> Circle {
    shape
        .to_extractor()
        .extract_field(PhantomData::<Symbol!("Circle")>)
        .finalize_extract_result()
}

fn main() {}
