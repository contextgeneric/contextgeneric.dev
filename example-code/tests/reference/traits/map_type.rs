//! Code from `docs/reference/extensible-data/maps/map_type.md` — *`MapType`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::{IsNothing, IsOptional, IsPresent};
    use cgp::core::field::traits::MapType;

    pub type Set = <IsPresent as MapType>::Map<String>; // String
    pub type NotSet = <IsNothing as MapType>::Map<String>; // ()
    pub type Maybe = <IsOptional as MapType>::Map<String>; // Option<String>

    #[test]
    fn each_name_is_the_type_beside_it() {
        let set: Set = "a".to_owned();
        let not_set: NotSet = ();
        let maybe: Maybe = Some(set);

        assert_eq!(not_set, ());
        assert_eq!(maybe, Some("a".to_owned()));
    }
}

/// ## Forms: a bound that fixes the type, and a marker of your own.
pub mod forms {
    use cgp::core::field::impls::IsPresent;
    use cgp::core::field::traits::{
        FinalizeBuild, IntoBuilder, MapType, TransformMap, TransformMapFields, UpdateField,
    };
    use cgp::prelude::*;

    pub struct IsBoxed;

    impl MapType for IsBoxed {
        type Map<T> = Box<T>;
    }

    pub fn text<M: MapType<Map<String> = String>>(value: M::Map<String>) -> String {
        value
    }

    pub struct Unbox;

    impl<T> TransformMap<IsBoxed, IsPresent, T> for Unbox {
        fn transform_mapped(value: Box<T>) -> T {
            *value
        }
    }

    #[derive(CgpData)]
    pub struct Counter {
        pub count: u8,
    }

    #[test]
    fn the_field_is_boxed_and_back() {
        let (count, partial) = UpdateField::<Symbol!("count"), IsBoxed>::update_field(
            Counter { count: 1 }.into_builder(),
            PhantomData,
            Box::new(2),
        );
        let counter =
            TransformMapFields::<Unbox, IsPresent>::transform_map_fields(partial).finalize_build();

        assert_eq!(count, 1);
        assert_eq!(counter.count, 2);
        assert_eq!(text::<IsPresent>("a".to_owned()), "a");
    }
}
