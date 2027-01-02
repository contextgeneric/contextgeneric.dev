//! Code from `docs/reference/namespaces/redirect_lookup.md` — *`RedirectLookup`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::prelude::*;

    pub struct Circle {
        pub radius: f64,
    }

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_impl(new CircleArea)]
    impl AreaCalculator<Circle> {
        fn area(&self, shape: &Circle) -> f64 {
            core::f64::consts::PI * shape.radius * shape.radius
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open AreaCalculatorComponent;

            @AreaCalculatorComponent.Circle: CircleArea,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: Circle,
        }
    }

    #[test]
    fn the_circle_has_an_area() {
        assert!((App.area(&Circle { radius: 1.0 }) - core::f64::consts::PI).abs() < 1e-9);
    }
}

/// The entry that the page writes out for the `open` statement.
pub mod the_entry_behind_open {
    use cgp::core::component::RedirectLookup;
    use cgp::prelude::*;

    pub struct Circle {
        pub radius: f64,
    }

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_impl(new CircleArea)]
    impl AreaCalculator<Circle> {
        fn area(&self, shape: &Circle) -> f64 {
            core::f64::consts::PI * shape.radius * shape.radius
        }
    }

    pub struct App;

    delegate_components! {
        App {
            AreaCalculatorComponent: RedirectLookup<App, Path!(@AreaCalculatorComponent)>,
            @AreaCalculatorComponent.Circle: CircleArea,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: Circle,
        }
    }
}
