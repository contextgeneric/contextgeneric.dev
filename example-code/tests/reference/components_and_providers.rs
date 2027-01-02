//! Code from `docs/reference/components/index.md`, the page of the group.

pub mod example {
    use std::f64::consts::PI;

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

    #[cgp_impl(new CircleArea)]
    impl AreaCalculator {
        fn area(&self, #[implicit] radius: f64) -> f64 {
            PI * radius * radius
        }
    }

    #[derive(HasField)]
    pub struct Window {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct Plate {
        pub radius: f64,
    }

    delegate_components! {
        Window {
            AreaCalculatorComponent: RectangleArea,
        }
    }

    delegate_components! {
        Plate {
            AreaCalculatorComponent: CircleArea,
        }
    }

    // The page shows this check under *Rules for the group*.
    check_components! {
        Window {
            AreaCalculatorComponent,
        }
    }

    check_components! {
        #[check_trait(CheckPlate)]
        Plate {
            AreaCalculatorComponent,
        }
    }

    #[test]
    fn each_type_uses_its_provider() {
        let window = Window { width: 2.0, height: 3.0 };
        assert_eq!(window.area(), 6.0);
        assert_eq!(Plate { radius: 1.0 }.area(), PI);
    }
}

/// The ordinary impl of the consumer trait that *When to use it* names.
pub mod an_ordinary_impl {
    use cgp::prelude::*;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    pub struct Square {
        pub side: f64,
    }

    impl CanCalculateArea for Square {
        fn area(&self) -> f64 {
            self.side * self.side
        }
    }

    #[test]
    fn a_plain_impl_works() {
        assert_eq!(Square { side: 2.0 }.area(), 4.0);
    }
}

/// The wrapper that leaves out a method with a default body, from *What to put in one component*.
pub mod a_wrapper_that_skips_a_method {
    use cgp::prelude::*;

    #[cgp_component(ShapeProvider)]
    pub trait CanDescribeShape {
        fn area(&self) -> f64;

        fn describe(&self) -> String {
            "a shape".to_owned()
        }
    }

    #[cgp_impl(new Tile)]
    impl ShapeProvider {
        fn area(&self) -> f64 {
            1.0
        }

        fn describe(&self) -> String {
            "a tile".to_owned()
        }
    }

    #[cgp_impl(new Doubled<Inner>)]
    #[use_provider(Inner: ShapeProvider)]
    impl<Inner> ShapeProvider {
        fn area(&self) -> f64 {
            Inner::area(self) * 2.0
        }
    }

    pub struct App;

    delegate_components! {
        App {
            ShapeProviderComponent: Doubled<Tile>,
        }
    }

    check_components! {
        App {
            ShapeProviderComponent,
        }
    }

    #[test]
    fn the_inner_description_is_skipped() {
        assert_eq!(App.area(), 2.0);
        assert_eq!(App.describe(), "a shape");
    }
}

/// The calls by path of *Rules for the group*.
pub mod calls_by_path {
    use cgp::prelude::*;

    #[cgp_component(Maker)]
    pub trait CanMake {
        fn make() -> u32;
    }

    #[cgp_impl(new MakeOne)]
    impl Maker {
        fn make() -> u32 {
            1
        }
    }

    pub struct App;

    delegate_components! {
        App {
            MakerComponent: MakeOne,
        }
    }

    check_components! {
        App {
            MakerComponent,
        }
    }

    #[test]
    fn the_trait_is_named() {
        assert_eq!(<App as CanMake>::make(), 1);
        assert_eq!(<MakeOne as Maker<App>>::make(), 1);
    }
}
