//! Code from `docs/reference/type-level/product.md` — *`Product!` & `product!`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
    use cgp::prelude::*;

    #[cgp_computer]
    pub fn double(value: u64) -> u64 {
        value * 2
    }

    #[cgp_computer]
    pub fn describe(value: u64) -> String {
        format!("got {value}")
    }

    pub struct App;

    delegate_components! {
        App {
            ComputerComponent: PipeHandlers<Product![Double, Describe]>,
        }
    }

    #[test]
    fn the_steps_run_in_order() {
        assert_eq!(App.compute(PhantomData::<()>, 5), "got 10");
    }
}

/// ## Forms, with a value taken apart, and the expansion.
pub mod forms {
    use cgp::core::field::types::{Cons, Nil};
    use cgp::prelude::*;

    pub type Row = Product![u32, String, bool];

    pub fn first_row() -> Row {
        product![1, "hi".to_string(), true]
    }

    /// Compiles only if the two types are one.
    pub fn same<T: ?Sized>(_: PhantomData<T>, _: PhantomData<T>) {}

    #[test]
    fn a_row_comes_apart() {
        let row = first_row();
        let Cons(number, Cons(text, Cons(flag, Nil))) = row;

        assert_eq!((number, text.as_str(), flag), (1, "hi", true));
    }

    #[test]
    fn the_macros_write_cells() {
        same(
            PhantomData::<Product![u8, u16, u32]>,
            PhantomData::<Cons<u8, Cons<u16, Cons<u32, Nil>>>>,
        );
        same(PhantomData::<Product![]>, PhantomData::<Nil>);
        same(PhantomData::<Product![u8,]>, PhantomData::<Cons<u8, Nil>>);
        assert_eq!(product![1, 2, 3], Cons(1, Cons(2, Cons(3, Nil))));
    }
}
