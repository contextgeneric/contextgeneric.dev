//! Code from `docs/reference/enum-dispatch/index.md`, the page of the group.

pub mod example {
    use cgp::core::component::UseDispatch;
    use cgp::prelude::*;

    #[cgp_component(AreaCalculator)]
    #[derive_dispatch]
    pub trait CanCalculateArea<Shape> {
        fn calculate_area(&self, #[dispatch] shape: &Shape) -> f64;
    }

    #[derive(CgpData)]
    pub enum AnyShape {
        Circle(Circle),
        Rectangle(Rectangle),
    }

    pub struct Circle {
        pub radius: f64,
    }

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    #[cgp_impl(new CircleArea)]
    impl AreaCalculator<Circle> {
        fn calculate_area(&self, shape: &Circle) -> f64 {
            core::f64::consts::PI * shape.radius * shape.radius
        }
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator<Rectangle> {
        fn calculate_area(&self, shape: &Rectangle) -> f64 {
            shape.width * shape.height
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open AreaCalculatorComponent;

            @AreaCalculatorComponent.Circle: CircleArea,
            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.AnyShape: UseDispatch,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: AnyShape,
        }
    }

    #[test]
    fn the_enum_reaches_the_entry_of_its_payload() {
        let shape = AnyShape::Rectangle(Rectangle { width: 2.0, height: 3.0 });
        assert_eq!(App.calculate_area(&shape), 6.0);

        let circle = AnyShape::Circle(Circle { radius: 1.0 });
        assert_eq!(App.calculate_area(&circle), core::f64::consts::PI);
    }

    /// ## A type and a value: another application changes one entry.
    pub mod a_type_and_a_value {
        use super::*;

        #[cgp_impl(new SheetArea)]
        impl AreaCalculator<Circle> {
            fn calculate_area(&self, shape: &Circle) -> f64 {
                4.0 * shape.radius * shape.radius
            }
        }

        pub struct CuttingApp;

        delegate_components! {
            CuttingApp {
                open AreaCalculatorComponent;

                @AreaCalculatorComponent.Circle: SheetArea,
                @AreaCalculatorComponent.Rectangle: RectangleArea,
                @AreaCalculatorComponent.AnyShape: UseDispatch,
            }
        }

        check_components! {
            CuttingApp {
                AreaCalculatorComponent: AnyShape,
            }
        }

        #[test]
        fn one_entry_changes_the_circle() {
            let circle = AnyShape::Circle(Circle { radius: 1.0 });
            assert_eq!(CuttingApp.calculate_area(&circle), 4.0);
        }
    }
}

pub mod a_trait_without_wiring {
    use cgp::prelude::*;

    #[cgp_auto_dispatch]
    pub trait HasArea {
        fn area(&self) -> f64;
    }

    impl HasArea for Circle {
        fn area(&self) -> f64 {
            core::f64::consts::PI * self.radius * self.radius
        }
    }

    impl HasArea for Rectangle {
        fn area(&self) -> f64 {
            self.width * self.height
        }
    }

    #[derive(CgpData)]
    pub enum AnyShape {
        Circle(Circle),
        Rectangle(Rectangle),
    }

    pub struct Circle {
        pub radius: f64,
    }

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    #[test]
    fn the_enum_has_the_trait() {
        let shape = AnyShape::Rectangle(Rectangle { width: 2.0, height: 3.0 });
        assert_eq!(shape.area(), 6.0);
    }
}
