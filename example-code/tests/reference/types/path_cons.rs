//! Code from `docs/reference/namespaces/path_cons.md` — *`PathCons`*.

/// The type at the top of the page, and the list of characters.
pub mod example {
    use cgp::core::base::types::PathCons;
    use cgp::core::field::types::{Chars, Nil, Symbol};
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    pub type Listed = PathCons<Symbol!("app"), PathCons<GreeterComponent, Nil>>;

    pub type Name = Symbol<3, Chars<'a', Chars<'p', Chars<'p', Nil>>>>;

    pub fn same_path(path: PhantomData<Path!(@app.GreeterComponent)>) -> PhantomData<Listed> {
        path
    }

    pub fn same_name(name: PhantomData<Symbol!("app")>) -> PhantomData<Name> {
        name
    }
}
