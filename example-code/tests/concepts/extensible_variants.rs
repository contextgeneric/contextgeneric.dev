//! Code from `docs/concepts/extensible-variants.md` — *Extensible variants*.

/// The page except for its two forms of a shape, which the last test has.
pub mod example {
    use cgp::prelude::*;

    #[derive(Debug, PartialEq, CgpData)]
    pub enum Reading {
        Temperature(u64),
        Label(String),
    }

    #[derive(Debug, PartialEq, CgpData)]
    pub enum ExtendedReading {
        Temperature(u64),
        Label(String),
        Flag(bool),
    }

    pub fn extend_by_hand(reading: Reading) -> ExtendedReading {
        match reading {
            Reading::Temperature(value) => ExtendedReading::Temperature(value),
            Reading::Label(text) => ExtendedReading::Label(text),
        }
    }

    use cgp::core::field::impls::{CanDowncast, CanUpcast};

    pub fn extend(reading: Reading) -> ExtendedReading {
        reading.upcast(PhantomData::<ExtendedReading>)
    }

    pub fn narrow(reading: ExtendedReading) -> Option<Reading> {
        reading.downcast(PhantomData::<Reading>).ok()
    }

    use cgp::core::field::traits::{ExtractField, FinalizeExtract, HasExtractor};

    pub fn describe(reading: Reading) -> String {
        let rest = match reading
            .to_extractor()
            .extract_field(PhantomData::<Symbol!("Temperature")>)
        {
            Ok(celsius) => return format!("{celsius} °C"),
            Err(rest) => rest,
        };

        match rest.extract_field(PhantomData::<Symbol!("Label")>) {
            Ok(text) => text,
            Err(rest) => rest.finalize_extract(),
        }
    }

    use core::fmt::Display;

    use cgp::core::component::UseDispatch;

    #[cgp_component(Shower)]
    #[derive_dispatch]
    pub trait CanShow<Value> {
        fn show(&self, #[dispatch] value: &Value) -> String;
    }

    #[cgp_impl(new ShowWithDisplay)]
    impl<Value: Display> Shower<Value> {
        fn show(&self, value: &Value) -> String {
            value.to_string()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open ShowerComponent;

            @ShowerComponent.[Reading, ExtendedReading]: UseDispatch<ShowWithDisplay>,
        }
    }

    check_components! {
        App {
            ShowerComponent: [Reading, ExtendedReading],
        }
    }

    #[test]
    fn a_reading_moves_between_the_enums() {
        assert_eq!(
            extend(Reading::Temperature(21)),
            extend_by_hand(Reading::Temperature(21))
        );

        let label = || "north".to_owned();
        assert_eq!(
            narrow(ExtendedReading::Label(label())),
            Some(Reading::Label(label()))
        );
        assert_eq!(narrow(ExtendedReading::Flag(true)), None);
    }

    #[test]
    fn the_chain_handles_each_variant() {
        assert_eq!(describe(Reading::Temperature(21)), "21 °C");
        assert_eq!(describe(Reading::Label("north".to_owned())), "north");
    }

    #[test]
    fn one_provider_serves_both_enums() {
        assert_eq!(App.show(&Reading::Temperature(21)), "21");
        assert_eq!(App.show(&ExtendedReading::Flag(true)), "true");
    }

    #[test]
    fn a_shape_is_a_list_of_variants() {
        use cgp::core::field::traits::HasFields;
        use cgp::core::field::types::Field;

        fn same<T: HasFields<Fields = Fields>, Fields>() {}

        same::<Reading, Sum![Field<Symbol!("Temperature"), u64>, Field<Symbol!("Label"), String>]>(
        );
        same::<Reading, Enum! { Temperature(u64), Label(String) }>();
    }
}
