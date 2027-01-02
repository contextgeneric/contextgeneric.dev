//! Code from `docs/reference/namespaces/path.md` — *`Path!`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page, with its expansion.
pub mod example {
    use cgp::core::base::types::PathCons;
    use cgp::core::error::ErrorRaiserComponent;
    use cgp::core::field::types::Nil;
    use cgp::prelude::*;

    pub type ErrorRoute = Path!(@cgp.core.error.raiser.ErrorRaiserComponent);

    pub type Expanded = PathCons<
        Symbol!("cgp"),
        PathCons<
            Symbol!("core"),
            PathCons<
                Symbol!("error"),
                PathCons<Symbol!("raiser"), PathCons<ErrorRaiserComponent, Nil>>,
            >,
        >,
    >;

    pub fn same(route: PhantomData<ErrorRoute>) -> PhantomData<Expanded> {
        route
    }
}

/// ## Forms: how each segment is read.
pub mod forms {
    use cgp::core::base::types::PathCons;
    use cgp::core::field::types::Nil;
    use cgp::prelude::*;

    #[allow(non_camel_case_types)]
    pub struct my_type;

    /// Compiles only if the two types are one.
    pub fn same<T: ?Sized>(_: PhantomData<T>, _: PhantomData<T>) {}

    #[test]
    fn each_segment_is_read_as_the_page_says() {
        same(
            PhantomData::<Path!(@app)>,
            PhantomData::<PathCons<Symbol!("app"), Nil>>,
        );
        same(
            PhantomData::<Path!(@my_type)>,
            PhantomData::<PathCons<Symbol!("my_type"), Nil>>,
        );
        same(
            PhantomData::<Path!(@string)>,
            PhantomData::<PathCons<Symbol!("string"), Nil>>,
        );
        same(
            PhantomData::<Path!(@u32)>,
            PhantomData::<PathCons<u32, Nil>>,
        );
        same(
            PhantomData::<Path!(@bool)>,
            PhantomData::<PathCons<bool, Nil>>,
        );
        same(
            PhantomData::<Path!(@char)>,
            PhantomData::<PathCons<char, Nil>>,
        );
        same(
            PhantomData::<Path!(@str)>,
            PhantomData::<PathCons<str, Nil>>,
        );
        same(
            PhantomData::<Path!(@Vec<u8>)>,
            PhantomData::<PathCons<Vec<u8>, Nil>>,
        );
        same(
            PhantomData::<Path!(@&'static str)>,
            PhantomData::<PathCons<&'static str, Nil>>,
        );
        same(
            PhantomData::<Path!(@self::my_type)>,
            PhantomData::<PathCons<my_type, Nil>>,
        );
        same(
            PhantomData::<Path!(@r#type)>,
            PhantomData::<PathCons<Symbol!("type"), Nil>>,
        );
        same(
            PhantomData::<Path!(@r#Foo)>,
            PhantomData::<PathCons<Symbol!("Foo"), Nil>>,
        );
        same(
            PhantomData::<Path!(@r#_app)>,
            PhantomData::<PathCons<Symbol!("_app"), Nil>>,
        );
    }
}
