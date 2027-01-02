//! Code from `docs/reference/extensible-data/builder-traits/partial_data.md` — *`PartialData`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::PartialData;

    pub fn target_name<Partial>(_partial: &Partial) -> &'static str
    where
        Partial: PartialData,
    {
        core::any::type_name::<Partial::Target>()
    }

    use cgp::core::field::traits::{BuildField, HasBuilder, HasExtractor};
    use cgp::prelude::*;

    #[derive(HasFields, BuildField)]
    pub struct Person {
        pub first_name: String,
        pub last_name: String,
    }

    #[derive(ExtractField)]
    pub enum Shape {
        Circle(f64),
    }

    #[test]
    fn every_state_names_its_type() {
        let empty = Person::builder();
        assert!(target_name(&empty).ends_with("Person"));

        let started = empty.build_field(PhantomData::<Symbol!("first_name")>, "Ada".to_owned());
        assert!(target_name(&started).ends_with("Person"));

        assert!(target_name(&Shape::Circle(1.0).to_extractor()).ends_with("Shape"));
    }
}
