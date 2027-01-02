//! Code from `docs/reference/type-level/index_type.md` — *`Index`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/types/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::UseField;
    use cgp::core::field::types::Index;
    use cgp::prelude::*;

    #[cgp_getter]
    pub trait HasCount {
        fn count(&self) -> u32;
    }

    #[derive(HasField)]
    pub struct Tally(pub u32, pub String);

    delegate_components! {
        Tally {
            CountGetterComponent: UseField<Index<0>>,
        }
    }

    check_components! {
        Tally {
            CountGetterComponent,
        }
    }

    #[test]
    fn the_getter_reads_the_position() {
        let label = String::new();

        assert_eq!(Tally(3, label).count(), 3);
    }
}

/// ## Forms: an implicit argument, a call, and the text.
pub mod forms {
    use cgp::core::field::impls::{CopyField, UseField};
    use cgp::core::field::traits::HasField;
    use cgp::core::field::types::Index;
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn doubled(&self, #[implicit(CopyField<UseField<Index<0>>>)] count: u32) -> u32 {
        count * 2
    }

    #[derive(HasField)]
    pub struct Tally(pub u32, pub String);

    #[test]
    fn a_position_is_read_and_printed() {
        let tally = Tally(3, String::new());

        assert_eq!(tally.doubled(), 6);
        assert_eq!(*tally.get_field(PhantomData::<Index<0>>), 3);
        assert_eq!(Index::<2>.to_string(), "2");
        assert_eq!(format!("{:?}", Index::<2>), "2");
    }
}
