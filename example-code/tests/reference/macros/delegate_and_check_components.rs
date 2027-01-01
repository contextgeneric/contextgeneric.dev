//! Code from `docs/reference/checking/delegate_and_check_components.md` — *`delegate_and_check_components!`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page. ### The name of the check: both macros in one module.
pub mod example {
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

    delegate_and_check_components! {
        Person {
            GreeterComponent: GreetHello,
        }
    }

    check_components! {
        Person {
            GreeterComponent,
        }
    }

    #[test]
    fn the_person_greets() {
        assert_eq!(
            Person {
                name: "Ada".to_owned()
            }
            .greet(),
            "Hello, Ada!"
        );
    }
}

/// ### What it checks: `->`, a `type` statement, and a list. The entries without a check have a
/// wrong provider, and compile.
pub mod what_it_checks {
    use cgp::prelude::*;

    pub struct Rectangle;

    pub struct Circle;

    pub struct Triangle;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator<Rectangle> {
        fn area(&self, _shape: &Rectangle) -> f64 {
            1.0
        }
    }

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

    #[cgp_type]
    pub trait HasWidthType {
        type Width: Copy;
    }

    delegate_components! {
        new PersonComponents {
            GreeterComponent: GreetHello,
        }
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    delegate_and_check_components! {
        Person {
            type width_type_provider::Width = u32;

            GreeterComponent -> PersonComponents,
        }
    }

    pub struct Unchecked;

    delegate_and_check_components! {
        Unchecked {
            open AreaCalculatorComponent;

            GreeterComponent => @greeter,

            @greeter: GreetHello,
            @AreaCalculatorComponent.Circle: RectangleArea,
        }
    }

    #[test]
    fn the_entry_behind_the_arrow_serves() {
        assert_eq!(
            Person {
                name: "Ada".to_owned()
            }
            .greet(),
            "Hello, Ada!"
        );
    }
}

/// ### Types for a parameter.
pub mod types_for_a_parameter {
    use cgp::prelude::*;

    pub struct Rectangle;

    pub struct Circle;

    pub struct Triangle;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    pub struct ShapeArea;

    #[cgp_impl(ShapeArea)]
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

    pub struct App;

    delegate_and_check_components! {
        App {
            #[check_params(Rectangle, Circle)]
            AreaCalculatorComponent: ShapeArea,

            #[check_params((Rectangle, f64))]
            ScalerComponent: ScaleShape,
        }
    }
}

/// ### No check, with the providers checked one by one.
pub mod no_check {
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

    #[cgp_component(PerimeterCalculator)]
    pub trait CanCalculatePerimeter {
        fn perimeter(&self) -> f64;
    }

    #[cgp_impl(new RectanglePerimeter)]
    impl PerimeterCalculator {
        fn perimeter(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
            2.0 * (width + height)
        }
    }

    #[derive(HasField)]
    pub struct Room {
        pub width: f64,
        pub height: f64,
        pub scale: f64,
    }

    delegate_and_check_components! {
        Room {
            PerimeterCalculatorComponent: RectanglePerimeter,

            #[skip_check]
            AreaCalculatorComponent: ScaledArea<RectangleArea>,
        }
    }

    check_components! {
        #[check_providers(RectangleArea, ScaledArea<RectangleArea>)]
        Room {
            AreaCalculatorComponent,
        }
    }

    #[test]
    fn the_room_is_scaled() {
        assert_eq!(
            Room {
                width: 2.0,
                height: 3.0,
                scale: 2.0
            }
            .area(),
            24.0
        );
    }
}

/// ### Where the attributes stand: the types of a list and of a key inside it.
pub mod where_the_attributes_stand {
    use cgp::prelude::*;

    pub struct Rectangle;

    pub struct Circle;

    pub struct Triangle;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_component(PerimeterCalculator)]
    pub trait CanCalculatePerimeter<Shape> {
        fn perimeter(&self, shape: &Shape) -> f64;
    }

    pub struct AnyShape;

    #[cgp_impl(AnyShape)]
    impl<Shape> AreaCalculator<Shape> {
        fn area(&self, _shape: &Shape) -> f64 {
            1.0
        }
    }

    #[cgp_impl(AnyShape)]
    impl<Shape> PerimeterCalculator<Shape> {
        fn perimeter(&self, _shape: &Shape) -> f64 {
            1.0
        }
    }

    pub struct App;

    delegate_and_check_components! {
        App {
            #[check_params(Rectangle)]
            [
                #[check_params(Circle)]
                AreaCalculatorComponent,
                PerimeterCalculatorComponent,
            ]: AnyShape,
        }
    }
}

/// ### Keys with a parameter.
pub mod keys_with_a_parameter {
    use cgp::prelude::*;

    #[cgp_component {
        provider: AreaCalculator,
        name: AreaComponent<Shape>,
    }]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_impl(new AnyShape: AreaComponent<Shape>)]
    impl<Shape> AreaCalculator<Shape> {
        fn area(&self, _shape: &Shape) -> f64 {
            1.0
        }
    }

    pub struct App;

    delegate_and_check_components! {
        App {
            #[check_params(Shape)]
            <Shape> AreaComponent<Shape>: AnyShape,
        }
    }
}
