//! Code from `docs/reference/checking/is_provider_for.md` — *`IsProviderFor`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::component::IsProviderFor;
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) -> String {
            format!("Hello, {name}!")
        }
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    pub fn assert_provider()
    where
        GreetHello: IsProviderFor<GreeterComponent, Person>,
    {
    }

    #[test]
    fn the_bound_holds_without_a_table() {
        assert_provider();
    }
}

/// ## Forms: the parameters of each trait.
pub mod forms {
    use cgp::core::component::IsProviderFor;
    use cgp::core::field::types::Life;
    use cgp::prelude::*;

    pub struct Rectangle;

    pub struct App;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    pub struct AnyArea;

    #[cgp_impl(AnyArea)]
    impl<Shape> AreaCalculator<Shape> {
        fn area(&self, _shape: &Shape) -> f64 {
            1.0
        }
    }

    #[cgp_component(Scaler)]
    pub trait CanScale<Shape, Factor> {
        fn scale(&self, shape: &Shape, factor: Factor) -> f64;
    }

    #[cgp_impl(new ScaleShape)]
    impl<Shape, Factor> Scaler<Shape, Factor> {
        fn scale(&self, _shape: &Shape, _factor: Factor) -> f64 {
            1.0
        }
    }

    #[cgp_component(ReferenceGetter)]
    pub trait HasReference<'a, T> {
        fn reference(&self, value: &'a T) -> &'a T;
    }

    #[cgp_impl(new ReturnReference)]
    impl<'a, T> ReferenceGetter<'a, T> {
        fn reference(&self, value: &'a T) -> &'a T {
            value
        }
    }

    pub fn assert_providers<'a>()
    where
        AnyArea: IsProviderFor<AreaCalculatorComponent, App, Rectangle>,
        ScaleShape: IsProviderFor<ScalerComponent, App, (Rectangle, f64)>,
        ReturnReference: IsProviderFor<ReferenceGetterComponent, App, (Life<'a>, u8)>,
    {
    }
}

/// ## Expansion: the wrapper whose impl the page shows, for `cargo cgp expand`.
pub mod expansion {
    use cgp::prelude::*;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator {
        fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
            width * height
        }
    }

    #[cgp_impl(new ScaledArea<Inner>)]
    #[use_provider(Inner: AreaCalculator)]
    impl<Inner> AreaCalculator {
        fn area(&self, #[implicit] scale: f64) -> f64 {
            Inner::area(self) * scale * scale
        }
    }
}
