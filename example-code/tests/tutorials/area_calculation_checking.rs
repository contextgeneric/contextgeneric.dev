//! `docs/tutorials/area-calculation/checking.md`
//!
//! The page walks one mistake through three diagnostics and then repairs it. The modules below are
//! its `src/main.rs`, assembled from the page's blocks: with the mistake, which compiles as long as
//! nothing uses the component, and after the repair. The program with the check and the mistake is
//! `tests/compile_fail/tutorials/area_calculation_checking_miswired.rs`.

/// *A wrong choice*: the mistake compiles.
mod a_wrong_choice {
    use core::f64::consts::PI;

    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    #[cgp_fn]
    pub fn circle_area(&self, #[implicit] radius: f64) -> f64 {
        PI * radius * radius
    }

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    #[cgp_impl(new RectangleAreaCalculator)]
    #[uses(RectangleArea)]
    impl AreaCalculator {
        fn area(&self) -> f64 {
            self.rectangle_area()
        }
    }

    #[cgp_impl(new CircleAreaCalculator)]
    #[uses(CircleArea)]
    impl AreaCalculator {
        fn area(&self) -> f64 {
            self.circle_area()
        }
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    delegate_components! {
        PlainCircle {
            AreaCalculatorComponent: RectangleAreaCalculator,
        }
    }

    fn main() {}
}

/// *The repair*, and the check by hand from *How it works*.
mod the_repair {
    use core::f64::consts::PI;

    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    #[cgp_fn]
    pub fn circle_area(&self, #[implicit] radius: f64) -> f64 {
        PI * radius * radius
    }

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    #[cgp_impl(new RectangleAreaCalculator)]
    #[uses(RectangleArea)]
    impl AreaCalculator {
        fn area(&self) -> f64 {
            self.rectangle_area()
        }
    }

    #[cgp_impl(new CircleAreaCalculator)]
    #[uses(CircleArea)]
    impl AreaCalculator {
        fn area(&self) -> f64 {
            self.circle_area()
        }
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    delegate_components! {
        PlainCircle {
            AreaCalculatorComponent: CircleAreaCalculator,
        }
    }

    check_components! {
        PlainCircle {
            AreaCalculatorComponent,
        }
    }

    pub trait CanUseAreaCalculator: CanCalculateArea {}

    impl CanUseAreaCalculator for PlainCircle {}

    fn main() {
        let circle = PlainCircle { radius: 2.0 };
        println!("{}", circle.area());
    }

    #[test]
    fn main_runs() {
        main();
    }

    #[test]
    fn the_area_is_the_one_that_the_page_prints() {
        let circle = PlainCircle { radius: 2.0 };

        assert_eq!(circle.area().to_string(), "12.566370614359172");
    }
}
