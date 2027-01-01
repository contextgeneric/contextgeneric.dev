//! Code from `docs/reference/extensible-data/shapes/derive_cgp_variant.md` — *`#[derive(CgpVariant)]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/derives/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::CanDowncast;
    use cgp::prelude::*;

    #[derive(CgpVariant)]
    pub enum Value {
        Number(u64),
        Text(String),
    }

    #[derive(CgpVariant)]
    pub enum Number {
        Number(u64),
    }

    pub fn is_number(value: Value) -> bool {
        value.downcast(PhantomData::<Number>).is_ok()
    }

    #[test]
    fn only_the_number_is_one() {
        assert!(is_number(Value::Number(1)));
        assert!(!is_number(Value::Text("one".to_owned())));
    }
}
