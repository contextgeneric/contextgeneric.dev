//! Code from `docs/reference/checking/check_components.md` — *`check_components!`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page. ### The name of the check: a table for a reference.
pub mod example {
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

    #[derive(HasField)]
    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    delegate_components! {
        Rectangle {
            AreaCalculatorComponent: RectangleArea,
        }
    }

    check_components! {
        Rectangle {
            AreaCalculatorComponent,
        }
    }

    delegate_components! {
        <'a> &'a Rectangle {
            AreaCalculatorComponent: FixedArea,
        }
    }

    #[cgp_impl(new FixedArea)]
    impl AreaCalculator {
        fn area(&self) -> f64 {
            1.0
        }
    }

    check_components! {
        #[check_trait(CheckBorrowedRectangle)]
        <'a> &'a Rectangle {
            AreaCalculatorComponent,
        }
    }

    #[test]
    fn the_rectangle_has_an_area() {
        assert_eq!(
            Rectangle {
                width: 2.0,
                height: 3.0
            }
            .area(),
            6.0
        );
    }
}

/// ### Parameters: lists, several parameters, and the other forms.
pub mod parameters {
    use cgp::core::field::types::Life;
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

    delegate_components! {
        App {
            [AreaCalculatorComponent, PerimeterCalculatorComponent]: AnyShape,
            ScalerComponent: ScaleShape,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: [Rectangle, Circle],
            ScalerComponent: (Rectangle, f64),
            [AreaCalculatorComponent, PerimeterCalculatorComponent]: Triangle,
        }
    }

    pub trait HasShape {
        type Shape;
    }

    impl HasShape for App {
        type Shape = Circle;
    }

    #[cgp_component(ReferenceGetter)]
    pub trait HasReference<'a, T: ?Sized> {
        fn reference(&self, value: &'a T) -> &'a T;
    }

    #[cgp_impl(new ReturnReference)]
    impl<'a, T: ?Sized> ReferenceGetter<'a, T> {
        fn reference(&self, value: &'a T) -> &'a T {
            value
        }
    }

    pub struct Other;

    delegate_components! {
        Other {
            AreaCalculatorComponent: AnyShape,
            ReferenceGetterComponent: ReturnReference,
        }
    }

    impl HasShape for Other {
        type Shape = Circle;
    }

    type OtherShape = <Other as HasShape>::Shape;

    check_components! {
        Other {
            AreaCalculatorComponent: [<T> Vec<T>, Self, OtherShape],
            ReferenceGetterComponent: <'a> (Life<'a>, str),
        }
    }
}

/// ### Generic types, with a provider that needs the bound of the `where` clause.
pub mod generic_types {
    use cgp::prelude::*;

    pub struct Stack<T>(pub Vec<T>);

    #[cgp_component(Shower)]
    pub trait CanShow<Value> {
        fn show(&self, value: &Value) -> Value;
    }

    #[cgp_impl(new ShowClone)]
    impl<Value: Clone> Shower<Value> {
        fn show(&self, value: &Value) -> Value {
            value.clone()
        }
    }

    delegate_components! {
        <T> Stack<T> {
            ShowerComponent: ShowClone,
        }
    }

    check_components! {
        <T> Stack<T>
        where
            T: Clone,
        {
            ShowerComponent: T,
        }
    }
}

/// ### Single providers. The page leaves out the definitions.
pub mod single_providers {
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

    #[derive(HasField)]
    pub struct Room {
        pub width: f64,
        pub height: f64,
        pub scale: f64,
    }

    check_components! {
        #[check_trait(CheckAreaProviders)]
        #[check_providers(RectangleArea, ScaledArea<RectangleArea>)]
        Room {
            AreaCalculatorComponent,
        }
    }
}

/// ### Entries that check nothing: each of them compiles on a context that lacks what the entry
/// seems to check.
pub mod entries_that_check_nothing {
    use cgp::prelude::*;

    #[cgp_component(Encoder)]
    pub trait CanEncode<Value: ?Sized> {
        fn encode(&self, value: &Value) -> u8;
    }

    #[cgp_impl(new EncodeSized)]
    impl<Value> Encoder<Value> {
        fn encode(&self, _value: &Value) -> u8 {
            0
        }
    }

    pub struct Rectangle;

    pub struct App;

    delegate_components! {
        App {
            EncoderComponent: EncodeSized,
        }
    }

    pub struct Empty;

    /// None of them asks for the slice `[u8]`, which `EncodeSized` does not take.
    pub mod checks {
        use super::*;

        check_components! {
            App {
                EncoderComponent,
                []: Rectangle,
            }
        }

        check_components! {
            #[check_trait(CheckBytes)]
            App {
                EncoderComponent: [u8],
            }
        }

        check_components! {
            #[check_trait(CheckEmptyList)]
            App {
                EncoderComponent: [],
            }
        }

        check_components! {
            Empty {
                []: Rectangle,
            }
        }
    }
}

/// ## Errors: an array in a list of its own.
pub mod an_array {
    use cgp::prelude::*;

    #[cgp_component(Encoder)]
    pub trait CanEncode<Value> {
        fn encode(&self, value: &Value) -> u8;
    }

    #[cgp_impl(new EncodeAny)]
    impl<Value> Encoder<Value> {
        fn encode(&self, _value: &Value) -> u8 {
            0
        }
    }

    pub struct App;

    delegate_components! {
        App {
            EncoderComponent: EncodeAny,
        }
    }

    check_components! {
        App {
            EncoderComponent: [[u8; 4]],
        }
    }
}
