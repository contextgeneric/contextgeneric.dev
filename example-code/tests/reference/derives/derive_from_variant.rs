//! Code from `docs/reference/extensible-data/shapes/derive_from_variant.md` — *`#[derive(FromVariant)]`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::FromVariant;
    use cgp::prelude::*;

    pub struct Circle {
        pub radius: f64,
    }

    #[derive(FromVariant)]
    pub enum Shape {
        Circle(Circle),
        Empty,
    }

    pub fn circle(radius: f64) -> Shape {
        Shape::from_variant(PhantomData::<Symbol!("Circle")>, Circle { radius })
    }

    #[test]
    fn the_name_selects_the_variant() {
        assert!(matches!(circle(2.0), Shape::Circle(Circle { radius: 2.0 })));
    }
}

/// ## Forms: an empty variant, explicit numbers, and a `Drop` impl.
pub mod forms {
    use cgp::core::field::traits::FromVariant;
    use cgp::core::field::types::Nil;
    use cgp::prelude::*;

    use super::example::Shape;

    #[derive(FromVariant)]
    pub enum Code {
        Low = 1,
        High = 2,
    }

    #[derive(FromVariant)]
    pub enum Handle {
        Open(String),
        Closed,
    }

    impl Drop for Handle {
        fn drop(&mut self) {}
    }

    #[test]
    fn these_enums_are_accepted() {
        assert!(matches!(
            Shape::from_variant(PhantomData::<Symbol!("Empty")>, Nil),
            Shape::Empty
        ));
        assert_eq!(
            Code::from_variant(PhantomData::<Symbol!("High")>, Nil) as u8,
            2
        );
        assert!(matches!(
            Handle::from_variant(PhantomData::<Symbol!("Closed")>, Nil),
            Handle::Closed
        ));
    }
}
