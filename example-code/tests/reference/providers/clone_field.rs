//! Code from `docs/reference/fields/clone_field.md` — *`CloneField`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::CloneField;
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn signature(&self, #[implicit(CloneField)] name: String) -> String {
        name + ", on behalf of the team"
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    #[test]
    fn the_field_is_cloned() {
        let person = Person { name: "Ada".to_owned() };
        assert_eq!(person.signature(), "Ada, on behalf of the team");
        assert_eq!(person.name, "Ada");
    }
}
