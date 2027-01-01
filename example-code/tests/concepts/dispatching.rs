//! Code from `docs/concepts/dispatching.md` — *Dispatching on enum variants*.

/// The `match` at the top of the page.
pub mod with_a_match {
    use core::f64::consts::PI;

    pub struct Circle {
        pub radius: f64,
    }

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    pub enum AnyShape {
        Circle(Circle),
        Rectangle(Rectangle),
    }

    pub fn area(shape: &AnyShape) -> f64 {
        match shape {
            AnyShape::Circle(circle) => PI * circle.radius * circle.radius,
            AnyShape::Rectangle(rectangle) => rectangle.width * rectangle.height,
        }
    }

    #[test]
    fn the_match_calculates_both_areas() {
        assert_eq!(
            area(&AnyShape::Rectangle(Rectangle {
                width: 2.0,
                height: 3.0
            })),
            6.0
        );
        assert_eq!(area(&AnyShape::Circle(Circle { radius: 1.0 })), PI);
    }
}

/// The sections from ## One provider for each shape to ## Other enums and other applications
pub mod a_provider_for_each_shape {
    use cgp::prelude::*;

    use core::f64::consts::PI;

    pub struct Circle {
        pub radius: f64,
    }

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    #[cgp_component(AreaCalculator)]
    #[derive_dispatch]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, #[dispatch] shape: &Shape) -> f64;
    }

    #[cgp_impl(new CircleArea)]
    impl AreaCalculator<Circle> {
        fn area(&self, circle: &Circle) -> f64 {
            PI * circle.radius * circle.radius
        }
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator<Rectangle> {
        fn area(&self, rectangle: &Rectangle) -> f64 {
            rectangle.width * rectangle.height
        }
    }

    use cgp::core::component::UseDispatch;

    #[derive(CgpData)]
    pub enum AnyShape {
        Circle(Circle),
        Rectangle(Rectangle),
    }

    pub struct DrawingApp;

    delegate_components! {
        DrawingApp {
            open AreaCalculatorComponent;

            @AreaCalculatorComponent.Circle: CircleArea,
            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.AnyShape: UseDispatch,
        }
    }

    check_components! {
        DrawingApp {
            AreaCalculatorComponent: [Circle, Rectangle, AnyShape],
        }
    }

    pub struct Triangle {
        pub base: f64,
        pub height: f64,
    }

    #[cgp_impl(new TriangleArea)]
    impl AreaCalculator<Triangle> {
        fn area(&self, triangle: &Triangle) -> f64 {
            triangle.base * triangle.height / 2.0
        }
    }

    #[derive(CgpData)]
    pub enum Tile {
        Rectangle(Rectangle),
        Triangle(Triangle),
    }

    pub struct FloorApp;

    delegate_components! {
        FloorApp {
            open AreaCalculatorComponent;

            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.Triangle: TriangleArea,
            @AreaCalculatorComponent.Tile: UseDispatch,
        }
    }

    #[cgp_impl(new SheetForCircle)]
    impl AreaCalculator<Circle> {
        fn area(&self, #[implicit] margin: f64, circle: &Circle) -> f64 {
            let side = 2.0 * (circle.radius + margin);
            side * side
        }
    }

    #[derive(HasField)]
    pub struct CuttingApp {
        pub margin: f64,
    }

    delegate_components! {
        CuttingApp {
            open AreaCalculatorComponent;

            @AreaCalculatorComponent.Circle: SheetForCircle,
            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.AnyShape: UseDispatch,
        }
    }

    check_components! {
        FloorApp {
            AreaCalculatorComponent: [Rectangle, Triangle, Tile],
        }
    }

    check_components! {
        CuttingApp {
            AreaCalculatorComponent: [Circle, Rectangle, AnyShape],
        }
    }

    #[test]
    fn the_enum_reaches_the_provider_of_its_payload() {
        let rectangle = AnyShape::Rectangle(Rectangle {
            width: 2.0,
            height: 3.0,
        });
        let circle = AnyShape::Circle(Circle { radius: 1.0 });

        assert_eq!(DrawingApp.area(&rectangle), 6.0);
        assert_eq!(
            DrawingApp.area(&circle),
            DrawingApp.area(&Circle { radius: 1.0 })
        );
        assert_eq!(
            FloorApp.area(&Tile::Triangle(Triangle {
                base: 2.0,
                height: 3.0
            })),
            3.0
        );
        assert_eq!(CuttingApp { margin: 1.0 }.area(&circle), 16.0);
    }
}

/// ## The limits: an enum that contains itself
pub mod an_enum_that_contains_itself {
    use cgp::prelude::*;

    use core::f64::consts::PI;

    pub struct Circle {
        pub radius: f64,
    }

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    #[cgp_component(AreaCalculator)]
    #[derive_dispatch]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, #[dispatch] shape: &Shape) -> f64;
    }

    #[cgp_impl(new CircleArea)]
    impl AreaCalculator<Circle> {
        fn area(&self, circle: &Circle) -> f64 {
            PI * circle.radius * circle.radius
        }
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator<Rectangle> {
        fn area(&self, rectangle: &Rectangle) -> f64 {
            rectangle.width * rectangle.height
        }
    }

    use cgp::core::component::UseDispatch;

    #[derive(CgpData)]
    pub enum AnyShape {
        Circle(Circle),
        Rectangle(Rectangle),
        Group(Vec<AnyShape>),
    }

    pub struct DrawingApp;

    delegate_components! {
        DrawingApp {
            open AreaCalculatorComponent;

            @AreaCalculatorComponent.Circle: CircleArea,
            @AreaCalculatorComponent.Rectangle: RectangleArea,
            @AreaCalculatorComponent.Vec<AnyShape>: GroupArea,
            @AreaCalculatorComponent.AnyShape: UseDispatch,
        }
    }

    check_components! {
        DrawingApp {
            AreaCalculatorComponent: [Circle, Rectangle, AnyShape],
        }
    }

    // The page describes this provider and does not show it.
    #[cgp_impl(new GroupArea)]
    impl AreaCalculator<Vec<AnyShape>> for DrawingApp {
        fn area(&self, group: &Vec<AnyShape>) -> f64 {
            group.iter().map(|shape| self.area(shape)).sum()
        }
    }

    #[test]
    fn a_group_adds_the_areas() {
        let square = || {
            AnyShape::Rectangle(Rectangle {
                width: 2.0,
                height: 2.0,
            })
        };
        let group = AnyShape::Group(vec![square(), AnyShape::Group(vec![square()])]);

        assert_eq!(DrawingApp.area(&group), 8.0);
    }
}
