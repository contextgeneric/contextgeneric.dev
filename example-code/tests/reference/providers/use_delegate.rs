//! Code from `docs/reference/wiring/use_delegate.md` — *`UseDelegate`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page, and a second context with the inner table in a block of its
/// own.
pub mod example {
    use cgp::prelude::*;

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    pub struct Circle {
        pub radius: f64,
    }

    #[cgp_component(AreaCalculator)]
    #[derive_delegate(UseDelegate<Shape>)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator<Rectangle> {
        fn area(&self, shape: &Rectangle) -> f64 {
            shape.width * shape.height
        }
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
            AreaCalculatorComponent: UseDelegate<new AreaComponents {
                Rectangle: RectangleArea,
                Circle: CircleArea,
            }>,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: [Rectangle, Circle],
        }
    }

    pub struct Other;

    delegate_components! {
        Other {
            AreaCalculatorComponent: UseDelegate<AreaComponents>,
        }
    }

    #[test]
    fn the_inner_table_chooses() {
        let rectangle = Rectangle {
            width: 2.0,
            height: 3.0,
        };

        assert_eq!(App.area(&rectangle), 6.0);
        assert_eq!(Other.area(&rectangle), 6.0);
    }
}

/// ## Replacing it: the same table with `open`, without the attribute.
pub mod replacing_it {
    use cgp::prelude::*;

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    pub struct Circle {
        pub radius: f64,
    }

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator<Rectangle> {
        fn area(&self, shape: &Rectangle) -> f64 {
            shape.width * shape.height
        }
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

            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.Circle: CircleArea,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: [Rectangle, Circle],
        }
    }

    #[test]
    fn the_table_chooses() {
        assert_eq!(
            App.area(&Rectangle {
                width: 2.0,
                height: 3.0
            }),
            6.0
        );
    }
}
