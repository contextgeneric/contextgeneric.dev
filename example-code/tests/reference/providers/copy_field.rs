//! Code from `docs/reference/fields/copy_field.md` — *`CopyField`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::{CopyField, UseField};
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn is_adult(
        &self,
        #[implicit(CopyField<UseField<Symbol!("age_in_years")>>)] age: u8,
    ) -> bool {
        age >= 18
    }

    #[derive(HasField)]
    pub struct Person {
        pub age_in_years: u8,
    }

    #[test]
    fn the_field_is_copied() {
        assert!(Person { age_in_years: 36 }.is_adult());
    }
}
