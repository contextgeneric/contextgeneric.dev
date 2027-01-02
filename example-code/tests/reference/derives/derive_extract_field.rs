//! Code from `docs/reference/extensible-data/shapes/derive_extract_field.md` — *`#[derive(ExtractField)]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/derives/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{ExtractField, FinalizeExtractResult, HasExtractor};
    use cgp::prelude::*;

    pub struct Circle {
        pub radius: f64,
    }

    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    #[derive(ExtractField)]
    pub enum Shape {
        Circle(Circle),
        Rectangle(Rectangle),
    }

    pub fn area(shape: Shape) -> f64 {
        match shape
            .to_extractor()
            .extract_field(PhantomData::<Symbol!("Circle")>)
        {
            Ok(circle) => core::f64::consts::PI * circle.radius * circle.radius,
            Err(rest) => {
                let rectangle = rest
                    .extract_field(PhantomData::<Symbol!("Rectangle")>)
                    .finalize_extract_result();

                rectangle.width * rectangle.height
            }
        }
    }

    #[test]
    fn each_variant_has_an_area() {
        assert_eq!(
            area(Shape::Rectangle(Rectangle {
                width: 2.0,
                height: 3.0
            })),
            6.0
        );
        assert_eq!(
            area(Shape::Circle(Circle { radius: 1.0 })),
            core::f64::consts::PI
        );
    }
}

/// ## Forms: the payloads of the three ways.
pub mod forms {
    use cgp::core::field::traits::{ExtractField, HasExtractor, HasExtractorMut, HasExtractorRef};
    use cgp::core::field::types::Nil;
    use cgp::prelude::*;

    #[derive(ExtractField)]
    pub enum Status {
        Active(u64),
        Closed,
    }

    #[test]
    fn the_payload_follows_the_start() {
        let mut status = Status::Active(1);

        if let Ok(count) = status
            .extractor_mut()
            .extract_field(PhantomData::<Symbol!("Active")>)
        {
            *count += 1;
        }

        assert_eq!(
            status
                .extractor_ref()
                .extract_field(PhantomData::<Symbol!("Active")>)
                .ok(),
            Some(&2)
        );
        assert_eq!(
            status
                .to_extractor()
                .extract_field(PhantomData::<Symbol!("Active")>)
                .ok(),
            Some(2)
        );
    }

    #[test]
    fn an_empty_variant_holds_nil() {
        let mut status = Status::Closed;

        assert_eq!(
            status
                .extractor_mut()
                .extract_field(PhantomData::<Symbol!("Closed")>)
                .ok(),
            Some(&mut Nil)
        );
        assert_eq!(
            status
                .extractor_ref()
                .extract_field(PhantomData::<Symbol!("Closed")>)
                .ok(),
            Some(&Nil)
        );
        assert_eq!(
            status
                .to_extractor()
                .extract_field(PhantomData::<Symbol!("Closed")>)
                .ok(),
            Some(Nil)
        );
    }
}
