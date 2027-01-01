//! `docs/tutorials/area-calculation/static-dispatch.md`
//!
//! The page builds one `src/main.rs` in steps, so each module below is that file as it stands at
//! the end of the part it names, assembled from the page's blocks. A test runs each `main`.
//! The two blanket implementations that Rust rejects are
//! `tests/compile_fail/tutorials/area_calculation_static_dispatch_overlap.rs`.

/// *A second shape*, with an implementation for each struct.
mod a_second_shape {
    use core::f64::consts::PI;

    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    #[cgp_fn]
    #[uses(RectangleArea)]
    pub fn scaled_rectangle_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.rectangle_area() * scale_factor * scale_factor
    }

    #[cgp_fn]
    pub fn circle_area(&self, #[implicit] radius: f64) -> f64 {
        PI * radius * radius
    }

    #[cgp_fn]
    #[uses(CircleArea)]
    pub fn scaled_circle_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.circle_area() * scale_factor * scale_factor
    }

    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangleIn2dSpace {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
        pub pos_x: f64,
        pub pos_y: f64,
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    #[derive(HasField)]
    pub struct ScaledCircle {
        pub radius: f64,
        pub scale_factor: f64,
    }

    impl CanCalculateArea for PlainRectangle {
        fn area(&self) -> f64 {
            self.rectangle_area()
        }
    }

    impl CanCalculateArea for ScaledRectangle {
        fn area(&self) -> f64 {
            self.rectangle_area()
        }
    }

    impl CanCalculateArea for ScaledRectangleIn2dSpace {
        fn area(&self) -> f64 {
            self.rectangle_area()
        }
    }

    impl CanCalculateArea for PlainCircle {
        fn area(&self) -> f64 {
            self.circle_area()
        }
    }

    impl CanCalculateArea for ScaledCircle {
        fn area(&self) -> f64 {
            self.circle_area()
        }
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 3.0,
            height: 4.0,
        };

        assert_eq!(rectangle.area(), 12.0);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *A second shape*, with one function for the scaled area.
mod one_scaled_area {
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

    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangleIn2dSpace {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
        pub pos_x: f64,
        pub pos_y: f64,
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    #[derive(HasField)]
    pub struct ScaledCircle {
        pub radius: f64,
        pub scale_factor: f64,
    }

    impl CanCalculateArea for PlainRectangle {
        fn area(&self) -> f64 {
            self.rectangle_area()
        }
    }

    impl CanCalculateArea for ScaledRectangle {
        fn area(&self) -> f64 {
            self.rectangle_area()
        }
    }

    impl CanCalculateArea for ScaledRectangleIn2dSpace {
        fn area(&self) -> f64 {
            self.rectangle_area()
        }
    }

    impl CanCalculateArea for PlainCircle {
        fn area(&self) -> f64 {
            self.circle_area()
        }
    }

    impl CanCalculateArea for ScaledCircle {
        fn area(&self) -> f64 {
            self.circle_area()
        }
    }

    #[cgp_fn]
    #[uses(CanCalculateArea)]
    pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.area() * scale_factor * scale_factor
    }

    fn main() {
        let circle = ScaledCircle {
            radius: 3.0,
            scale_factor: 2.0,
        };
        assert_eq!(circle.area(), 9.0 * PI);
        assert_eq!(circle.scaled_area(), 36.0 * PI);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *Named implementations*, in the long form.
mod named_implementations {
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
    impl<Context> AreaCalculator for Context
    where
        Self: RectangleArea,
    {
        fn area(&self) -> f64 {
            self.rectangle_area()
        }
    }

    #[cgp_impl(new CircleAreaCalculator)]
    impl<Context> AreaCalculator for Context
    where
        Self: CircleArea,
    {
        fn area(&self) -> f64 {
            self.circle_area()
        }
    }

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangleIn2dSpace {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
        pub pos_x: f64,
        pub pos_y: f64,
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    #[derive(HasField)]
    pub struct ScaledCircle {
        pub radius: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct IsThisRectangleOrCircle {
        pub width: f64,
        pub height: f64,
        pub radius: f64,
    }

    #[cgp_fn]
    #[uses(CanCalculateArea)]
    pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.area() * scale_factor * scale_factor
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 2.0,
            height: 3.0,
        };

        let area = RectangleAreaCalculator::area(&rectangle);
        assert_eq!(area, 6.0);

        let rectangle_or_circle = IsThisRectangleOrCircle {
            width: 2.0,
            height: 3.0,
            radius: 4.0,
        };

        let rectangle_area = RectangleAreaCalculator::area(&rectangle_or_circle);
        assert_eq!(rectangle_area, 6.0);

        let circle_area = CircleAreaCalculator::area(&rectangle_or_circle);
        assert_eq!(circle_area, 16.0 * PI);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *Named implementations*, in the short form.
mod the_short_form {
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
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangleIn2dSpace {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
        pub pos_x: f64,
        pub pos_y: f64,
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    #[derive(HasField)]
    pub struct ScaledCircle {
        pub radius: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct IsThisRectangleOrCircle {
        pub width: f64,
        pub height: f64,
        pub radius: f64,
    }

    #[cgp_fn]
    #[uses(CanCalculateArea)]
    pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.area() * scale_factor * scale_factor
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 2.0,
            height: 3.0,
        };

        let area = RectangleAreaCalculator::area(&rectangle);
        assert_eq!(area, 6.0);

        let rectangle_or_circle = IsThisRectangleOrCircle {
            width: 2.0,
            height: 3.0,
            radius: 4.0,
        };

        let rectangle_area = RectangleAreaCalculator::area(&rectangle_or_circle);
        assert_eq!(rectangle_area, 6.0);

        let circle_area = CircleAreaCalculator::area(&rectangle_or_circle);
        assert_eq!(circle_area, 16.0 * PI);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *Named implementations*, which read the fields themselves.
mod providers_with_fields {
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
    impl AreaCalculator {
        fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
            width * height
        }
    }

    #[cgp_impl(new CircleAreaCalculator)]
    impl AreaCalculator {
        fn area(&self, #[implicit] radius: f64) -> f64 {
            PI * radius * radius
        }
    }

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangleIn2dSpace {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
        pub pos_x: f64,
        pub pos_y: f64,
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    #[derive(HasField)]
    pub struct ScaledCircle {
        pub radius: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct IsThisRectangleOrCircle {
        pub width: f64,
        pub height: f64,
        pub radius: f64,
    }

    #[cgp_fn]
    #[uses(CanCalculateArea)]
    pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.area() * scale_factor * scale_factor
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 2.0,
            height: 3.0,
        };

        let area = RectangleAreaCalculator::area(&rectangle);
        assert_eq!(area, 6.0);

        let rectangle_or_circle = IsThisRectangleOrCircle {
            width: 2.0,
            height: 3.0,
            radius: 4.0,
        };

        let rectangle_area = RectangleAreaCalculator::area(&rectangle_or_circle);
        assert_eq!(rectangle_area, 6.0);

        let circle_area = CircleAreaCalculator::area(&rectangle_or_circle);
        assert_eq!(circle_area, 16.0 * PI);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *Choosing one provider for a type*.
mod choosing_by_hand {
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
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangleIn2dSpace {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
        pub pos_x: f64,
        pub pos_y: f64,
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    #[derive(HasField)]
    pub struct ScaledCircle {
        pub radius: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct IsThisRectangleOrCircle {
        pub width: f64,
        pub height: f64,
        pub radius: f64,
    }

    #[cgp_fn]
    #[uses(CanCalculateArea)]
    pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.area() * scale_factor * scale_factor
    }

    impl CanCalculateArea for PlainRectangle {
        fn area(&self) -> f64 {
            RectangleAreaCalculator::area(self)
        }
    }

    impl CanCalculateArea for ScaledRectangle {
        fn area(&self) -> f64 {
            RectangleAreaCalculator::area(self)
        }
    }

    impl CanCalculateArea for ScaledRectangleIn2dSpace {
        fn area(&self) -> f64 {
            RectangleAreaCalculator::area(self)
        }
    }

    impl CanCalculateArea for PlainCircle {
        fn area(&self) -> f64 {
            CircleAreaCalculator::area(self)
        }
    }

    impl CanCalculateArea for ScaledCircle {
        fn area(&self) -> f64 {
            CircleAreaCalculator::area(self)
        }
    }

    impl CanCalculateArea for IsThisRectangleOrCircle {
        fn area(&self) -> f64 {
            CircleAreaCalculator::area(self)
        }
    }

    fn main() {
        let rectangle_or_circle = IsThisRectangleOrCircle {
            width: 2.0,
            height: 3.0,
            radius: 4.0,
        };

        let area = rectangle_or_circle.area();
        assert_eq!(area, 16.0 * PI);

        let rectangle_area = RectangleAreaCalculator::area(&rectangle_or_circle);
        assert_eq!(rectangle_area, 6.0);

        let circle_area = CircleAreaCalculator::area(&rectangle_or_circle);
        assert_eq!(circle_area, 16.0 * PI);

        let rectangle_area = rectangle_or_circle.rectangle_area();
        assert_eq!(rectangle_area, 6.0);

        let circle_area = rectangle_or_circle.circle_area();
        assert_eq!(circle_area, 16.0 * PI);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *The wiring table*.
mod the_wiring_table {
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
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangleIn2dSpace {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
        pub pos_x: f64,
        pub pos_y: f64,
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    #[derive(HasField)]
    pub struct ScaledCircle {
        pub radius: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct IsThisRectangleOrCircle {
        pub width: f64,
        pub height: f64,
        pub radius: f64,
    }

    #[cgp_fn]
    #[uses(CanCalculateArea)]
    pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.area() * scale_factor * scale_factor
    }

    delegate_components! {
        PlainRectangle {
            AreaCalculatorComponent: RectangleAreaCalculator,
        }
    }

    delegate_components! {
        ScaledRectangle {
            AreaCalculatorComponent: RectangleAreaCalculator,
        }
    }

    delegate_components! {
        ScaledRectangleIn2dSpace {
            AreaCalculatorComponent: RectangleAreaCalculator,
        }
    }

    delegate_components! {
        PlainCircle {
            AreaCalculatorComponent: CircleAreaCalculator,
        }
    }

    delegate_components! {
        ScaledCircle {
            AreaCalculatorComponent: CircleAreaCalculator,
        }
    }

    impl CanCalculateArea for IsThisRectangleOrCircle {
        fn area(&self) -> f64 {
            CircleAreaCalculator::area(self)
        }
    }

    fn main() {
        let rectangle_or_circle = IsThisRectangleOrCircle {
            width: 2.0,
            height: 3.0,
            radius: 4.0,
        };

        let area = rectangle_or_circle.area();
        assert_eq!(area, 16.0 * PI);

        let rectangle_area = RectangleAreaCalculator::area(&rectangle_or_circle);
        assert_eq!(rectangle_area, 6.0);

        let circle_area = CircleAreaCalculator::area(&rectangle_or_circle);
        assert_eq!(circle_area, 16.0 * PI);

        let rectangle_area = rectangle_or_circle.rectangle_area();
        assert_eq!(rectangle_area, 6.0);

        let circle_area = rectangle_or_circle.circle_area();
        assert_eq!(circle_area, 16.0 * PI);

        let circle = ScaledCircle {
            radius: 3.0,
            scale_factor: 2.0,
        };
        assert_eq!(circle.area(), 9.0 * PI);
        assert_eq!(circle.scaled_area(), 36.0 * PI);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *A provider that uses another*.
mod a_provider_that_uses_another {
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

    #[cgp_impl(new ScaledRectangleAreaCalculator)]
    #[use_provider(RectangleAreaCalculator: AreaCalculator)]
    impl AreaCalculator {
        fn area(&self, #[implicit] scale_factor: f64) -> f64 {
            RectangleAreaCalculator::area(self) * scale_factor * scale_factor
        }
    }

    #[cgp_impl(new ScaledCircleAreaCalculator)]
    #[use_provider(CircleAreaCalculator: AreaCalculator)]
    impl AreaCalculator {
        fn area(&self, #[implicit] scale_factor: f64) -> f64 {
            CircleAreaCalculator::area(self) * scale_factor * scale_factor
        }
    }

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangleIn2dSpace {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
        pub pos_x: f64,
        pub pos_y: f64,
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    #[derive(HasField)]
    pub struct ScaledCircle {
        pub radius: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct IsThisRectangleOrCircle {
        pub width: f64,
        pub height: f64,
        pub radius: f64,
    }

    #[cgp_fn]
    #[uses(CanCalculateArea)]
    pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.area() * scale_factor * scale_factor
    }

    delegate_components! {
        PlainRectangle {
            AreaCalculatorComponent:
                RectangleAreaCalculator,
        }
    }

    delegate_components! {
        ScaledRectangle {
            AreaCalculatorComponent:
                ScaledRectangleAreaCalculator,
        }
    }

    delegate_components! {
        PlainCircle {
            AreaCalculatorComponent:
                CircleAreaCalculator,
        }
    }

    delegate_components! {
        ScaledCircle {
            AreaCalculatorComponent:
                ScaledCircleAreaCalculator,
        }
    }

    delegate_components! {
        ScaledRectangleIn2dSpace {
            AreaCalculatorComponent: RectangleAreaCalculator,
        }
    }

    impl CanCalculateArea for IsThisRectangleOrCircle {
        fn area(&self) -> f64 {
            CircleAreaCalculator::area(self)
        }
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 3.0,
            height: 4.0,
        };

        assert_eq!(rectangle.area(), 12.0);

        let scaled_rectangle = ScaledRectangle {
            scale_factor: 2.0,
            width: 3.0,
            height: 4.0,
        };

        assert_eq!(scaled_rectangle.area(), 48.0);

        let circle = PlainCircle { radius: 3.0 };

        assert_eq!(circle.area(), 9.0 * PI);

        let scaled_circle = ScaledCircle {
            scale_factor: 2.0,
            radius: 3.0,
        };

        assert_eq!(scaled_circle.area(), 36.0 * PI);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *Higher-order providers*.
mod higher_order_providers {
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

    #[cgp_impl(new ScaledAreaCalculator<InnerCalculator>)]
    #[use_provider(InnerCalculator: AreaCalculator)]
    impl<InnerCalculator> AreaCalculator {
        fn area(&self, #[implicit] scale_factor: f64) -> f64 {
            InnerCalculator::area(self) * scale_factor * scale_factor
        }
    }

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangleIn2dSpace {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
        pub pos_x: f64,
        pub pos_y: f64,
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    #[derive(HasField)]
    pub struct ScaledCircle {
        pub radius: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct IsThisRectangleOrCircle {
        pub width: f64,
        pub height: f64,
        pub radius: f64,
    }

    #[cgp_fn]
    #[uses(CanCalculateArea)]
    pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.area() * scale_factor * scale_factor
    }

    delegate_components! {
        PlainRectangle {
            AreaCalculatorComponent:
                RectangleAreaCalculator,
        }
    }

    delegate_components! {
        PlainCircle {
            AreaCalculatorComponent:
                CircleAreaCalculator,
        }
    }

    delegate_components! {
        ScaledRectangle {
            AreaCalculatorComponent:
                ScaledAreaCalculator<RectangleAreaCalculator>,
        }
    }

    delegate_components! {
        ScaledCircle {
            AreaCalculatorComponent:
                ScaledAreaCalculator<CircleAreaCalculator>,
        }
    }

    delegate_components! {
        ScaledRectangleIn2dSpace {
            AreaCalculatorComponent: RectangleAreaCalculator,
        }
    }

    impl CanCalculateArea for IsThisRectangleOrCircle {
        fn area(&self) -> f64 {
            CircleAreaCalculator::area(self)
        }
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 3.0,
            height: 4.0,
        };

        assert_eq!(rectangle.area(), 12.0);

        let scaled_rectangle = ScaledRectangle {
            scale_factor: 2.0,
            width: 3.0,
            height: 4.0,
        };

        assert_eq!(scaled_rectangle.area(), 48.0);

        let circle = PlainCircle { radius: 3.0 };

        assert_eq!(circle.area(), 9.0 * PI);

        let scaled_circle = ScaledCircle {
            scale_factor: 2.0,
            radius: 3.0,
        };

        assert_eq!(scaled_circle.area(), 36.0 * PI);
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *Higher-order providers*, with the aliases.
mod aliases {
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

    #[cgp_impl(new ScaledAreaCalculator<InnerCalculator>)]
    #[use_provider(InnerCalculator: AreaCalculator)]
    impl<InnerCalculator> AreaCalculator {
        fn area(&self, #[implicit] scale_factor: f64) -> f64 {
            InnerCalculator::area(self) * scale_factor * scale_factor
        }
    }

    pub type ScaledRectangleAreaCalculator = ScaledAreaCalculator<RectangleAreaCalculator>;

    pub type ScaledCircleAreaCalculator = ScaledAreaCalculator<CircleAreaCalculator>;

    #[derive(HasField)]
    pub struct PlainRectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangle {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct ScaledRectangleIn2dSpace {
        pub width: f64,
        pub height: f64,
        pub scale_factor: f64,
        pub pos_x: f64,
        pub pos_y: f64,
    }

    #[derive(HasField)]
    pub struct PlainCircle {
        pub radius: f64,
    }

    #[derive(HasField)]
    pub struct ScaledCircle {
        pub radius: f64,
        pub scale_factor: f64,
    }

    #[derive(HasField)]
    pub struct IsThisRectangleOrCircle {
        pub width: f64,
        pub height: f64,
        pub radius: f64,
    }

    #[cgp_fn]
    #[uses(CanCalculateArea)]
    pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
        self.area() * scale_factor * scale_factor
    }

    delegate_components! {
        PlainRectangle {
            AreaCalculatorComponent:
                RectangleAreaCalculator,
        }
    }

    delegate_components! {
        ScaledRectangle {
            AreaCalculatorComponent:
                ScaledRectangleAreaCalculator,
        }
    }

    delegate_components! {
        PlainCircle {
            AreaCalculatorComponent:
                CircleAreaCalculator,
        }
    }

    delegate_components! {
        ScaledCircle {
            AreaCalculatorComponent:
                ScaledCircleAreaCalculator,
        }
    }

    delegate_components! {
        ScaledRectangleIn2dSpace {
            AreaCalculatorComponent: RectangleAreaCalculator,
        }
    }

    impl CanCalculateArea for IsThisRectangleOrCircle {
        fn area(&self) -> f64 {
            CircleAreaCalculator::area(self)
        }
    }

    fn main() {
        let rectangle = PlainRectangle {
            width: 3.0,
            height: 4.0,
        };

        assert_eq!(rectangle.area(), 12.0);

        let scaled_rectangle = ScaledRectangle {
            scale_factor: 2.0,
            width: 3.0,
            height: 4.0,
        };

        assert_eq!(scaled_rectangle.area(), 48.0);

        let circle = PlainCircle { radius: 3.0 };

        assert_eq!(circle.area(), 9.0 * PI);

        let scaled_circle = ScaledCircle {
            scale_factor: 2.0,
            radius: 3.0,
        };

        assert_eq!(scaled_circle.area(), 36.0 * PI);
    }

    #[test]
    fn main_runs() {
        main();
    }
}
