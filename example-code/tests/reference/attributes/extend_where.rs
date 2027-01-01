//! Code from `docs/reference/dependencies/extend_where.md` — *`#[extend_where]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/attributes/`.

/// The example at the top of the page, and the caller of ## Forms.
pub mod example {
    use core::ops::Mul;

    use cgp::prelude::*;

    #[cgp_fn]
    #[extend_where(Scalar: Clone)]
    pub fn rectangle_area<Scalar>(
        &self,
        #[implicit] width: &Scalar,
        #[implicit] height: &Scalar,
    ) -> Scalar
    where
        Scalar: Mul<Output = Scalar>,
    {
        width.clone() * height.clone()
    }

    fn area_of<T, Scalar>(shape: &T) -> Scalar
    where
        T: RectangleArea<Scalar>,
        Scalar: Clone,
    {
        shape.rectangle_area()
    }

    #[derive(HasField)]
    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    #[test]
    fn the_caller_states_the_condition() {
        assert_eq!(area_of(&Rectangle { width: 2.0, height: 3.0 }), 6.0);
    }
}

/// The bound in the `where` clause of the function, with which Rust accepts `print_area`.
pub mod on_the_impl_alone {
    use core::ops::Mul;

    use cgp::prelude::*;

    #[cgp_fn]
    pub fn rectangle_area<Scalar>(
        &self,
        #[implicit] width: &Scalar,
        #[implicit] height: &Scalar,
    ) -> Scalar
    where
        Scalar: Mul<Output = Scalar> + Clone,
    {
        width.clone() * height.clone()
    }

    pub struct NoClone;

    pub fn print_area<T: RectangleArea<NoClone>>(_shape: &T) {}
}

/// The predicates of ## Forms, and the module.
pub mod forms {
    use cgp::prelude::*;

    #[cgp_fn]
    #[extend_where(Values: 'static, for<'a> &'a Values: IntoIterator)]
    pub fn count_values<Values>(&self, values: &Values) -> usize {
        values.into_iter().count()
    }

    #[cgp_module]
    #[generics(Item)]
    #[extend_where(Item: Clone)]
    pub mod copies {
        pub fn copy_item(&self, item: &Item) -> Item {
            item.clone()
        }
    }
}
