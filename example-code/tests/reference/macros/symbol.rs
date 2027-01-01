//! Code from `docs/reference/type-level/symbol.md` — *`Symbol!`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::UseField;
    use cgp::prelude::*;

    #[cgp_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    #[derive(HasField)]
    pub struct Person {
        pub first_name: String,
    }

    delegate_components! {
        Person {
            NameGetterComponent: UseField<Symbol!("first_name")>,
        }
    }

    check_components! {
        Person {
            NameGetterComponent,
        }
    }

    #[test]
    fn the_getter_reads_the_other_name() {
        assert_eq!(
            Person {
                first_name: "Ada".to_owned()
            }
            .name(),
            "Ada"
        );
    }
}

/// ## Forms, with the expansion and the text of a symbol.
pub mod forms {
    use cgp::core::field::traits::HasField;
    use cgp::core::field::types::{Chars, Nil, Symbol};
    use cgp::prelude::*;

    /// Compiles only if the two types are one.
    pub fn same<T: ?Sized>(_: PhantomData<T>, _: PhantomData<T>) {}

    macro_rules! tag {
        ($name:literal) => {
            Symbol!($name)
        };
    }

    #[derive(HasField)]
    pub struct Entry {
        pub r#type: u8,
    }

    #[test]
    fn equal_strings_are_one_type() {
        same(
            PhantomData::<Symbol!("abc")>,
            PhantomData::<Symbol<3, Chars<'a', Chars<'b', Chars<'c', Nil>>>>>,
        );
        same(
            PhantomData::<Symbol!("世界")>,
            PhantomData::<Symbol<6, Chars<'世', Chars<'界', Nil>>>>,
        );
        same(PhantomData::<Symbol!("")>, PhantomData::<Symbol<0, Nil>>);
        same(
            PhantomData::<Symbol!(r"raw")>,
            PhantomData::<Symbol!("raw")>,
        );
        same(PhantomData::<tag!("a")>, PhantomData::<Symbol!("a")>);
    }

    #[test]
    fn a_raw_name_has_no_prefix() {
        assert_eq!(
            *Entry { r#type: 3 }.get_field(PhantomData::<Symbol!("type")>),
            3
        );
    }

    #[test]
    fn a_symbol_prints_its_text() {
        let name = <Symbol!("width")>::default();

        assert_eq!(name.to_string(), "width");
    }

    #[test]
    fn a_width_has_no_effect() {
        assert_eq!(format!("{:>6}", <Symbol!("width")>::default()), "width");
    }
}
