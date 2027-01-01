//! Code from `docs/reference/dependencies/use_provider.md` — *`#[use_provider]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/attributes/`.

/// The example at the top of the page, and the function of ## Forms.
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

    #[cgp_impl(new ScaledArea<Inner>)]
    #[use_provider(Inner: AreaCalculator)]
    impl<Inner> AreaCalculator {
        fn area(&self, #[implicit] scale: f64) -> f64 {
            Inner::area(self) * scale * scale
        }
    }

    #[cgp_fn]
    #[use_provider(RectangleArea: AreaCalculator)]
    pub fn flat_area(&self) -> f64 {
        RectangleArea::area(self)
    }

    #[derive(HasField)]
    pub struct Room {
        pub width: f64,
        pub height: f64,
        pub scale: f64,
        pub price: f64,
    }

    delegate_components! {
        Room {
            AreaCalculatorComponent: ScaledArea<RectangleArea>,
        }
    }

    check_components! {
        Room {
            AreaCalculatorComponent,
        }
    }

    #[test]
    fn the_function_ignores_the_table() {
        let room = Room { width: 2.0, height: 3.0, scale: 2.0, price: 1.0 };
        assert_eq!(room.area(), 24.0);
        assert_eq!(room.flat_area(), 6.0);
    }
}

/// ## Forms: the lists and the bounds that the page names.
pub mod forms {
    use core::marker::PhantomData;

    use cgp::extra::handler::{Computer, ComputerComponent};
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

    #[cgp_component(PerimeterCalculator)]
    pub trait CanCalculatePerimeter {
        fn perimeter(&self) -> f64;
    }

    #[cgp_impl(new AreaPerEdge<A, P>)]
    #[use_provider(A: AreaCalculator, P: PerimeterCalculator)]
    impl<A, P> AreaCalculator {
        fn area(&self) -> f64 {
            A::area(self) / P::perimeter(self)
        }
    }

    #[cgp_impl(new OneProvider<Inner>)]
    #[use_provider(Inner: AreaCalculator + PerimeterCalculator)]
    impl<Inner> AreaCalculator {
        fn area(&self) -> f64 {
            Inner::area(self) / Inner::perimeter(self)
        }
    }

    #[cgp_component(Picker)]
    pub trait CanPick<'a> {
        fn pick(&self, text: &'a str) -> &'a str;
    }

    #[cgp_impl(new OtherBounds<Inner, Pick>)]
    #[use_provider(
        Inner: Computer<Code, Input, Output = u32> + 'static,
        Pick: for<'a> Picker<'a>,
    )]
    impl<Code, Input, Inner, Pick> Computer<Code, Input> {
        type Output = u32;

        fn compute(&self, code: PhantomData<Code>, input: Input) -> u32 {
            let _ = Pick::pick(self, "text");
            Inner::compute(self, code, input)
        }
    }
}

/// The type of a module in the attribute, from ## Forms.
pub mod on_a_module {
    use cgp::prelude::*;

    #[cgp_component(Encoder)]
    pub trait CanEncode<Value> {
        fn encode(&self, value: &Value) -> Vec<u8>;
    }

    pub struct ByText;

    #[cgp_module]
    #[use_provider(ByText: Encoder<Amount>)]
    pub mod amounts {
        use super::{ByText, Encoder};

        pub struct Amount {
            pub cents: u64,
        }

        pub fn encode_amount(&self, amount: &Amount) -> Vec<u8> {
            ByText::encode(self, amount)
        }
    }
}

/// ## Expansion: the same bound in a `where` clause.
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
    impl<Inner> AreaCalculator
    where
        Inner: AreaCalculator<Self>,
    {
        fn area(&self, #[implicit] scale: f64) -> f64 {
            Inner::area(self) * scale * scale
        }
    }

    #[derive(HasField)]
    pub struct Room {
        pub width: f64,
        pub height: f64,
        pub scale: f64,
        pub price: f64,
    }

    delegate_components! {
        Room {
            AreaCalculatorComponent: ScaledArea<RectangleArea>,
        }
    }

    check_components! {
        Room {
            AreaCalculatorComponent,
        }
    }
}
