//! Code from `docs/reference/dependencies/index.md`, the page of the group.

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
    #[uses(CanCalculateArea)]
    pub fn carpet_cost(&self, #[implicit] price: f64) -> f64 {
        self.area() * price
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

    // From ## Needs and promises
    fn print_cost<T: CarpetCost>(room: &T) {
        println!("{}", room.carpet_cost());
    }

    #[test]
    fn the_room_has_the_numbers_of_the_page() {
        let room = Room { width: 2.0, height: 3.0, scale: 2.0, price: 10.0 };
        print_cost(&room);
        assert_eq!(room.area(), 24.0);
        assert_eq!(room.carpet_cost(), 240.0);
    }
}

/// The promise of ## Needs and promises, which the page describes and does not show.
pub mod a_promise {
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

    #[cgp_fn]
    #[extend(CanCalculateArea)]
    pub fn carpet_cost(&self, #[implicit] price: f64) -> f64 {
        self.area() * price
    }

    pub fn cost_and_area<T: CarpetCost>(room: &T) -> (f64, f64) {
        (room.carpet_cost(), room.area())
    }
}
