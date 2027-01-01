//! Code from `docs/reference/wiring/index.md`, the page of the group.

/// The example, the shared table, and the check, as one program.
pub mod example {
    use core::f64::consts::PI;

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
            PI * shape.radius * shape.radius
        }
    }

    #[cgp_component(AreaFormatter)]
    pub trait CanFormatArea {
        fn format_area(&self, area: f64) -> String;
    }

    #[cgp_impl(new FormatRounded)]
    impl AreaFormatter {
        fn format_area(&self, area: f64) -> String {
            format!("{area:.1} m²")
        }
    }

    pub struct Planner;

    delegate_components! {
        Planner {
            open AreaCalculatorComponent;

            AreaFormatterComponent: FormatRounded,

            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.Circle: CircleArea,
        }
    }

    delegate_components! {
        new PlanComponents {
            open AreaCalculatorComponent;

            AreaFormatterComponent: FormatRounded,

            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.Circle: CircleArea,
        }
    }

    #[cgp_impl(new FormatExact)]
    impl AreaFormatter {
        fn format_area(&self, area: f64) -> String {
            area.to_string()
        }
    }

    pub struct Estimator;

    delegate_components! {
        Estimator {
            [AreaCalculatorComponent, AreaFormatterComponent]: PlanComponents,
        }
    }

    pub struct Exporter;

    delegate_components! {
        Exporter {
            AreaCalculatorComponent: PlanComponents,
            AreaFormatterComponent: FormatExact,
        }
    }

    check_components! {
        Planner {
            AreaFormatterComponent,
            AreaCalculatorComponent: [Rectangle, Circle],
        }
    }

    check_components! {
        Estimator {
            AreaFormatterComponent,
            AreaCalculatorComponent: [Rectangle, Circle],
        }
    }

    check_components! {
        Exporter {
            AreaFormatterComponent,
            AreaCalculatorComponent: [Rectangle, Circle],
        }
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn the_planner_has_a_provider_for_each_entry() {
        assert_eq!(Planner.area(&Circle { radius: 1.0 }), PI);
        assert_eq!(
            Planner.area(&Rectangle {
                width: 2.0,
                height: 3.0
            }),
            6.0
        );
        assert_eq!(Planner.format_area(3.14159), "3.1 m²");
    }

    #[test]
    fn two_applications_share_the_table() {
        let circle = Circle { radius: 1.0 };

        assert_eq!(Estimator.area(&circle), PI);
        assert_eq!(Estimator.format_area(2.25), "2.2 m²");
        assert_eq!(Exporter.area(&circle), PI);
        assert_eq!(Exporter.format_area(2.25), "2.25");
    }
}

/// ## When to use it: an ordinary impl, for a type that shares its code with no other.
pub mod when_to_use_it {
    use cgp::prelude::*;

    #[cgp_component(AreaFormatter)]
    pub trait CanFormatArea {
        fn format_area(&self, area: f64) -> String;
    }

    pub struct Planner;

    impl CanFormatArea for Planner {
        fn format_area(&self, area: f64) -> String {
            area.to_string()
        }
    }

    #[test]
    fn the_impl_needs_no_entry() {
        assert_eq!(Planner.format_area(2.5), "2.5");
    }
}

/// ## Rules for the group: a table for a type of the standard library.
pub mod a_table_for_a_type_of_another_crate {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    delegate_components! {
        String {
            GreeterComponent: GreetHello,
        }
    }

    #[test]
    fn the_string_greets() {
        assert_eq!(String::new().greet(), "Hello!");
    }
}
