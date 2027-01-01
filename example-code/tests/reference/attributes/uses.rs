//! Code from `docs/reference/dependencies/uses.md` — *`#[uses]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/attributes/`.

/// The example at the top of the page, with the component from the group page.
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
            AreaCalculatorComponent: RectangleArea,
        }
    }

    check_components! {
        Room {
            AreaCalculatorComponent,
        }
    }

    #[test]
    fn the_cost_uses_the_area() {
        let room = Room { width: 2.0, height: 3.0, scale: 1.0, price: 10.0 };
        assert_eq!(room.carpet_cost(), 60.0);
    }
}

/// ## Forms: the list, and the other bounds that the page names.
pub mod forms {
    use core::fmt::Display;

    use cgp::extra::handler::CanCompute;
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
    #[uses(CanCalculateArea, CanCompute<Code, Input>, Display)]
    pub fn takes_a_list<Code, Input>(&self, _input: Input) -> String {
        format!("{self}: {}", self.area())
    }

    #[cgp_fn]
    #[uses('static, for<'a> PartialEq<&'a str>, Iterator<Item = u8>)]
    pub fn takes_other_bounds(&self) -> bool {
        *self == "x"
    }

    #[cgp_type]
    pub trait HasFooType {
        type Foo;
    }

    #[cgp_component(FooMaker)]
    #[use_type(HasFooType.Foo)]
    pub trait CanMakeFoo {
        fn make_foo(&self) -> Foo;
    }

    #[cgp_fn]
    #[uses(CanMakeFoo)]
    #[use_type(HasFooType.Foo)]
    pub fn make_two(&self) -> (Foo, Foo) {
        (self.make_foo(), self.make_foo())
    }
}
