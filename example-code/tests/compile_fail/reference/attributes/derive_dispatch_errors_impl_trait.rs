use cgp::prelude::*;

#[cgp_component(CornerLister)]
#[derive_dispatch]
pub trait CanListCorners<Shape> {
    fn corners(&self, #[dispatch] shape: &Shape) -> impl Iterator<Item = (f64, f64)>;
}

fn main() {}
