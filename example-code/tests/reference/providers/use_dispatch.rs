//! Code from `docs/reference/enum-dispatch/use_dispatch.md` — *`UseDispatch`*.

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

/// The opening example.
pub mod example {
    use super::*;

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
}

/// ## Forms: a named inner provider.
pub mod one_provider_for_every_variant {
    use super::*;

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

    #[cgp_impl(new AreaFromTrait)]
    impl<Shape: HasArea> AreaCalculator<Shape> {
        fn calculate_area(&self, shape: &Shape) -> f64 {
            shape.area()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open AreaCalculatorComponent;

            @AreaCalculatorComponent.AnyShape: UseDispatch<AreaFromTrait>,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: AnyShape,
        }
    }

    #[test]
    fn no_entry_for_a_payload_is_needed() {
        let shape = AnyShape::Rectangle(Rectangle { width: 2.0, height: 3.0 });
        assert_eq!(App.calculate_area(&shape), 6.0);
    }
}

/// ## Forms: an enum in an enum dispatches twice, and a handler takes the provider.
pub mod nested {
    use super::*;
    use cgp::core::field::types::Nil;
    use cgp::extra::handler::{CanCompute, Computer, ComputerComponent};

    #[derive(CgpData)]
    pub enum Item {
        Shape(AnyShape),
        Empty,
    }

    #[cgp_impl(new NoArea)]
    impl AreaCalculator<Nil> {
        fn calculate_area(&self, _shape: &Nil) -> f64 {
            0.0
        }
    }

    #[cgp_impl(new ShowCircle)]
    impl<Code> Computer<Code, Circle> {
        type Output = String;

        fn compute(&self, _code: PhantomData<Code>, input: Circle) -> String {
            format!("circle {}", input.radius)
        }
    }

    #[cgp_impl(new ShowRectangle)]
    impl<Code> Computer<Code, Rectangle> {
        type Output = String;

        fn compute(&self, _code: PhantomData<Code>, input: Rectangle) -> String {
            format!("rectangle {} x {}", input.width, input.height)
        }
    }

    pub struct App;
    pub struct Show;

    delegate_components! {
        App {
            open { AreaCalculatorComponent, ComputerComponent };

            @AreaCalculatorComponent.Circle: CircleArea,
            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.Nil: NoArea,
            @AreaCalculatorComponent.[AnyShape, Item]: UseDispatch,

            @ComputerComponent.Show.Circle: ShowCircle,
            @ComputerComponent.Show.Rectangle: ShowRectangle,
            @ComputerComponent.Show.AnyShape: UseDispatch,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: Item,
            ComputerComponent: (Show, AnyShape),
        }
    }

    #[test]
    fn both_forms_dispatch() {
        let shape = || AnyShape::Rectangle(Rectangle { width: 2.0, height: 3.0 });
        assert_eq!(App.calculate_area(&Item::Shape(shape())), 6.0);
        assert_eq!(App.calculate_area(&Item::Empty), 0.0);
        assert_eq!(App.compute(PhantomData::<Show>, shape()), "rectangle 2 x 3");
    }
}
