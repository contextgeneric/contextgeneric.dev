//! Code from `docs/reference/components/cgp_impl.md` — *`#[cgp_impl]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`. The component
//! stands in each module, where the page names it from the group page.

/// The example at the top of the page, with the wrapper and the struct of ### The provider, and the
/// headers of ### The header.
pub mod example {
    use core::marker::PhantomData;

    use cgp::core::component::UseContext;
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

    pub mod a_struct_of_your_own {
        use super::*;

        pub struct ScaledArea<Inner = UseContext>(pub PhantomData<Inner>);

        #[cgp_impl(ScaledArea<Inner>)]
        #[use_provider(Inner: AreaCalculator)]
        impl<Inner> AreaCalculator {
            fn area(&self, #[implicit] scale: f64) -> f64 {
                Inner::area(self) * scale * scale
            }
        }
    }

    pub mod headers {
        use super::*;

        #[cgp_impl(new NamedContext)]
        impl<Context> AreaCalculator for Context {
            fn area(&self) -> f64 {
                1.0
            }
        }

        #[cgp_impl(new WindowArea)]
        impl AreaCalculator for Window {
            fn area(&self) -> f64 {
                self.width * self.height
            }
        }

        #[cgp_impl(new LengthAsArea)]
        impl<T> AreaCalculator for Vec<T> {
            fn area(&self) -> f64 {
                self.len() as f64
            }
        }

        #[cgp_impl(new CountAsArea)]
        impl AreaCalculator
        where
            for<'a> &'a Self: IntoIterator,
        {
            fn area(&self) -> f64 {
                self.into_iter().count() as f64
            }
        }

        delegate_components! {
            Vec<u8> {
                AreaCalculatorComponent: CountAsArea,
            }
        }

        check_components! {
            Vec<u8> {
                AreaCalculatorComponent,
            }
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

    check_components! {
        #[check_trait(CheckTheOtherForms)]
        #[check_providers(
            a_struct_of_your_own::ScaledArea<RectangleArea>,
            headers::NamedContext,
            headers::WindowArea,
        )]
        Window {
            AreaCalculatorComponent,
        }
    }

    #[test]
    fn the_providers_compute() {
        let window = Window { width: 2.0, height: 3.0, scale: 2.0 };
        assert_eq!(window.area(), 24.0);
        assert_eq!(<headers::WindowArea as AreaCalculator<Window>>::area(&window), 6.0);
        assert_eq!(vec![1u8, 2].area(), 2.0);
        assert_eq!(<headers::LengthAsArea as AreaCalculator<Vec<u8>>>::area(&vec![1]), 1.0);
    }
}

/// ### Importing the component key. The modules are nested here, so their paths start from
/// `super::` where the page writes `crate::`. The program without the import is the fixture
/// `cgp_impl_importing_the_component_key.rs`.
pub mod importing_the_component_key {
    pub mod components {
        use cgp::prelude::*;

        #[cgp_component(AreaCalculator)]
        pub trait CanCalculateArea {
            fn area(&self) -> f64;
        }
    }

    pub mod providers {
        use cgp::prelude::*;

        use super::components::{AreaCalculator, AreaCalculatorComponent};

        #[cgp_impl(new RectangleArea)]
        impl AreaCalculator {
            fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
                width * height
            }
        }
    }

    pub mod by_path {
        use cgp::prelude::*;

        #[cgp_impl(new UnitArea)]
        impl super::components::AreaCalculator {
            fn area(&self) -> f64 {
                1.0
            }
        }
    }

    use cgp::prelude::*;

    use components::{AreaCalculatorComponent, CanCalculateArea};

    #[derive(HasField)]
    pub struct Window {
        pub width: f64,
        pub height: f64,
    }

    delegate_components! {
        Window {
            AreaCalculatorComponent: providers::RectangleArea,
        }
    }

    check_components! {
        Window {
            AreaCalculatorComponent,
        }
    }

    pub struct Unit;
    delegate_components! { Unit { AreaCalculatorComponent: by_path::UnitArea } }
    check_components! { #[check_trait(CheckUnit)] Unit { AreaCalculatorComponent } }

    #[test]
    fn both_forms_reach_the_key() {
        assert_eq!(Window { width: 3.0, height: 4.0 }.area(), 12.0);
        assert_eq!(Unit.area(), 1.0);
    }
}

/// ## `self` and `Self`
pub mod self_and_self_type {
    use cgp::prelude::*;

    #[cgp_component(Counter)]
    pub trait CanCount {
        fn one(&self) -> u32;

        fn two(&self) -> u32;
    }

    #[cgp_impl(new CountInPairs)]
    impl Counter {
        fn one(&self) -> u32 {
            1
        }

        fn two(&self) -> u32 {
            <CountInPairs as Counter<Self>>::one(self) * 2
        }
    }

    pub trait HasLimit {
        const LIMIT: u64;
    }

    /// The rows of the table on an own type and an own const, beside a const of the context.
    #[cgp_component(RateLimiter)]
    pub trait CanRateLimit {
        type Output;

        const LIMIT: u64;

        fn own(&self) -> Self::Output;

        fn of_the_context(&self) -> u64;
    }

    #[cgp_impl(new AllowFive)]
    #[uses(HasLimit)]
    impl RateLimiter {
        type Output = u64;

        const LIMIT: u64 = 5;

        fn own(&self) -> Self::Output {
            Self::LIMIT
        }

        fn of_the_context(&self) -> u64 {
            <Self as HasLimit>::LIMIT
        }
    }

    pub struct App;

    impl HasLimit for App {
        const LIMIT: u64 = 9;
    }

    delegate_components! {
        App {
            CounterComponent: CountInPairs,
            RateLimiterComponent: AllowFive,
        }
    }

    check_components! {
        App {
            CounterComponent,
            RateLimiterComponent,
        }
    }

    #[test]
    fn each_name_means_what_the_table_says() {
        assert_eq!(App.two(), 2);
        assert_eq!(App.own(), 5);
        assert_eq!(App.of_the_context(), 9);
    }
}

/// ### Implementing the consumer trait
pub mod implementing_the_consumer_trait {
    use cgp::prelude::*;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    #[derive(HasField)]
    pub struct Window {
        pub width: f64,
        pub height: f64,
    }

    #[cgp_impl(Self)]
    impl CanCalculateArea for Window {
        fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
            width * height
        }
    }

    #[test]
    fn the_direct_impl_applies() {
        assert_eq!(Window { width: 2.0, height: 3.0 }.area(), 6.0);
    }
}

/// ## Expansion, whose listing was compared with `cargo cgp expand`.
pub mod expansion {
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

    #[cgp_impl(new RectangleArea)]
    #[uses(HasDimensions)]
    impl AreaCalculator {
        fn area(&self) -> f64 {
            self.width() * self.height()
        }
    }
}
