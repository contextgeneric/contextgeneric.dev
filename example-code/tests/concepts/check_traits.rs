//! Code from `docs/concepts/check-traits.md` — *Checking your wiring*.

/// The table at the top of the page, which compiles although the height is missing.
pub mod a_silent_mistake {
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
    }

    delegate_components! {
        Rectangle {
            AreaCalculatorComponent: RectangleArea,
        }
    }
}

/// ## Writing a check trait, on a rectangle that has its height
pub mod writing_a_check_trait {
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

    trait CanUseRectangle: CanCalculateArea {}

    impl CanUseRectangle for Rectangle {}

    check_components! {
        Rectangle {
            AreaCalculatorComponent,
        }
    }

    #[test]
    fn the_checked_rectangle_has_an_area() {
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

/// ## The `IsProviderFor` marker: the provider trait, written by hand with its supertrait
pub mod the_marker {
    use cgp::core::component::IsProviderFor;

    pub struct AreaCalculatorComponent;

    pub trait AreaCalculator<Context>: IsProviderFor<AreaCalculatorComponent, Context, ()> {
        fn area(context: &Context) -> f64;
    }

    pub struct UnitArea;

    // The provider macros write this with the bounds of the provider, which has none here.
    impl<Context> IsProviderFor<AreaCalculatorComponent, Context, ()> for UnitArea {}

    impl<Context> AreaCalculator<Context> for UnitArea {
        fn area(_context: &Context) -> f64 {
            1.0
        }
    }
}

/// ## Checking each provider layer
pub mod checking_each_provider_layer {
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
    pub struct Drawing {
        pub width: f64,
        pub height: f64,
        pub scale: f64,
    }

    delegate_components! {
        Drawing {
            AreaCalculatorComponent: ScaledArea<RectangleArea>,
        }
    }

    check_components! {
        #[check_providers(
            RectangleArea,
            ScaledArea<RectangleArea>,
        )]
        Drawing {
            AreaCalculatorComponent,
        }
    }

    #[test]
    fn both_layers_work() {
        assert_eq!(
            Drawing {
                width: 2.0,
                height: 3.0,
                scale: 2.0
            }
            .area(),
            24.0
        );
    }
}
