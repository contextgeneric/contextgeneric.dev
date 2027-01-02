//! Code from `docs/reference/macros/cgp_fn.md` — `#[cgp_fn]`.

pub mod example {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    #[derive(HasField)]
    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    #[test]
    fn the_function_is_a_method() {
        let rectangle = Rectangle { width: 2.0, height: 3.0 };
        assert_eq!(rectangle.rectangle_area(), 6.0);
    }
}

pub mod a_name_of_your_own {
    use cgp::prelude::*;

    #[cgp_fn(CanCalculateArea)]
    pub fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    fn total<Shape: CanCalculateArea>(shapes: &[Shape]) -> f64 {
        shapes.iter().map(|shape| shape.area()).sum()
    }

    #[test]
    fn the_trait_has_the_name() {
        use super::example::Rectangle;
        assert_eq!(total(&[Rectangle { width: 2.0, height: 3.0 }]), 6.0);
    }
}

pub mod generics_and_bounds {
    use core::fmt::Display;
    use core::ops::Mul;

    use cgp::prelude::*;

    #[cgp_fn]
    pub fn square<Scalar>(&self, #[implicit] side: Scalar) -> Scalar
    where
        Scalar: Mul<Output = Scalar> + Copy,
    {
        side * side
    }

    #[cgp_fn]
    pub fn label(&self, #[implicit] name: &str, value: impl Display) -> String {
        format!("{name}: {value}")
    }

    #[derive(HasField)]
    pub struct Tile {
        pub name: String,
        pub side: u32,
    }

    #[test]
    fn the_field_fixes_the_parameter() {
        let tile = Tile { name: "tile".to_owned(), side: 3 };
        assert_eq!(tile.square(), 9);
        assert_eq!(tile.label(1), "tile: 1");
        assert_eq!(tile.label("large"), "tile: large");
    }
}

/// ### Generics and bounds: a named lifetime is a parameter of the trait.
pub mod a_named_lifetime {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn pick<'a>(&self, #[implicit] first: bool, left: &'a str, right: &'a str) -> &'a str {
        if first { left } else { right }
    }

    #[cgp_fn]
    #[uses(for<'a> Pick<'a>)]
    pub fn greet(&self) -> String {
        self.pick("Hello", "Goodbye").to_owned()
    }

    #[derive(HasField)]
    pub struct App {
        pub first: bool,
    }

    #[test]
    fn the_caller_asks_for_every_lifetime() {
        assert_eq!(App { first: true }.greet(), "Hello");
    }
}

/// The expansion in the page's simplified form, beside the real one.
pub mod expansion {
    use cgp::core::field::impls::CopyField;
    use cgp::core::field::traits::ValueGetter;
    use cgp::prelude::*;

    use crate::reference::functions::example::RectangleArea;

    pub trait ScaledRectangleArea {
        fn scaled_rectangle_area(&self) -> f64;
    }

    impl<__Context__> ScaledRectangleArea for __Context__
    where
        Self: RectangleArea,
        CopyField: ValueGetter<Self, Symbol!("scale_factor"), Value = f64>,
    {
        fn scaled_rectangle_area(&self) -> f64 {
            let scale_factor: f64 =
                <CopyField as ValueGetter<Self, Symbol!("scale_factor")>>::get_value(
                    self,
                    PhantomData,
                );

            self.rectangle_area() * scale_factor * scale_factor
        }
    }

    use core::marker::PhantomData;

    #[test]
    fn the_listing_behaves_as_the_macro() {
        use crate::reference::functions::example::{self, Rectangle};
        let rectangle = Rectangle { width: 2.0, height: 3.0, scale_factor: 2.0 };
        assert_eq!(
            ScaledRectangleArea::scaled_rectangle_area(&rectangle),
            example::ScaledRectangleArea::scaled_rectangle_area(&rectangle),
        );
    }
}
