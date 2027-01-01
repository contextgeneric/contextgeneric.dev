//! `docs/reference/checking/delegate_and_check_components.md`, *Errors*: two parameters of one
//! trait stand in parentheses.

use cgp::prelude::*;

pub struct Rectangle;

#[cgp_component(Scaler)]
pub trait CanScale<Shape, Factor> {
    fn scale(&self, shape: &Shape, factor: Factor);
}

#[cgp_impl(new AnyScale)]
impl<Shape, Factor> Scaler<Shape, Factor> {
    fn scale(&self, _shape: &Shape, _factor: Factor) {}
}

pub struct App;

delegate_and_check_components! {
    App {
        #[check_params(Rectangle, f64)]
        ScalerComponent: AnyScale,
    }
}

fn main() {}
