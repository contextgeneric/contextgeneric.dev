//! Code from `docs/reference/components/cgp_provider.md` — *`#[cgp_provider]` and
//! `#[cgp_new_provider]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page, with the wrapper of ### `#[cgp_new_provider]`. The page
/// names `HasDimensions` and `HasScale` without their definitions.
pub mod example {
    use cgp::prelude::*;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    #[cgp_auto_getter]
    pub trait HasDimensions {
        fn width(&self) -> f64;
        fn height(&self) -> f64;
    }

    #[cgp_auto_getter]
    pub trait HasScale {
        fn scale(&self) -> f64;
    }

    pub struct RectangleArea;

    #[cgp_provider]
    impl<Context> AreaCalculator<Context> for RectangleArea
    where
        Context: HasDimensions,
    {
        fn area(context: &Context) -> f64 {
            context.width() * context.height()
        }
    }

    #[cgp_new_provider]
    impl<Context, Inner> AreaCalculator<Context> for ScaledArea<Inner>
    where
        Context: HasScale,
        Inner: AreaCalculator<Context>,
    {
        fn area(context: &Context) -> f64 {
            Inner::area(context) * context.scale() * context.scale()
        }
    }

    #[derive(HasField)]
    pub struct Window {
        pub width: f64,
        pub height: f64,
        pub scale: f64,
    }

    delegate_components! {
        Window {
            AreaCalculatorComponent: ScaledArea<RectangleArea>,
        }
    }

    check_components! {
        Window {
            AreaCalculatorComponent,
        }
    }

    #[test]
    fn the_providers_compute() {
        assert_eq!(Window { width: 2.0, height: 3.0, scale: 2.0 }.area(), 24.0);
    }
}

/// ### The key
pub mod the_key {
    use cgp::prelude::*;

    #[cgp_component {
        provider: AreaCalculator,
        name: AreaComponent,
    }]
    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    pub struct UnitArea;

    #[cgp_provider(AreaComponent)]
    impl<Context> AreaCalculator<Context> for UnitArea {
        fn area(_context: &Context) -> f64 {
            1.0
        }
    }

    pub struct Unit;

    delegate_components! {
        Unit {
            AreaComponent: UnitArea,
        }
    }

    check_components! {
        Unit {
            AreaComponent,
        }
    }
}

/// The structs of the table under ### `#[cgp_new_provider]`.
pub mod declared_structs {
    use core::marker::PhantomData;

    use cgp::core::field::types::Life;
    use cgp::prelude::*;

    #[cgp_component(Labeler)]
    pub trait CanLabel {
        fn label() -> u32;
    }

    #[cgp_new_provider]
    impl<Context, A, B> Labeler<Context> for Both<A, B> {
        fn label() -> u32 {
            2
        }
    }

    #[cgp_new_provider]
    impl<'a, Context> Labeler<Context> for Borrowed<'a> {
        fn label() -> u32 {
            1
        }
    }

    #[test]
    fn the_structs_have_the_shapes_of_the_table() {
        let _ = Both::<u8, u16>(PhantomData::<(u8, u16)>);
        let _ = Borrowed(PhantomData::<Life<'static>>);
        assert_eq!(<Both<u8, u16> as Labeler<()>>::label(), 2);
        assert_eq!(<Borrowed<'static> as Labeler<()>>::label(), 1);
    }
}

/// An own const, from ## Errors.
pub mod an_own_const {
    use cgp::prelude::*;

    #[cgp_component(RateLimiter)]
    pub trait CanRateLimit {
        const LIMIT: u64;

        fn allowed(&self) -> bool;
    }

    pub struct AllowUnderLimit;

    #[cgp_provider]
    impl<Context> RateLimiter<Context> for AllowUnderLimit {
        const LIMIT: u64 = 5;

        fn allowed(_context: &Context) -> bool {
            <Self as RateLimiter<Context>>::LIMIT > 0
        }
    }
}
