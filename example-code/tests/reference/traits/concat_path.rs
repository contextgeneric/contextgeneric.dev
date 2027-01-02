//! Code from `docs/reference/namespaces/concat_path.md` — *`ConcatPath`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::base::traits::ConcatPath;
    use cgp::prelude::*;

    // `UserPath<u8>` is the same type as `Path!(@app.user.u8)`.
    pub type UserPath<Id> = <Path!(@app.user) as ConcatPath<Path!(@Id)>>::Output;

    pub fn same(path: PhantomData<UserPath<u8>>) -> PhantomData<Path!(@app.user.u8)> {
        path
    }
}

/// ## Forms: the generic function.
pub mod forms {
    use cgp::core::base::traits::ConcatPath;
    use cgp::prelude::*;

    pub fn join<First, Second>() -> PhantomData<<First as ConcatPath<Second>>::Output>
    where
        First: ConcatPath<Second> + ?Sized,
        Second: ?Sized,
    {
        PhantomData
    }

    #[test]
    fn the_segments_follow_each_other() {
        let _: PhantomData<Path!(@a.b.c.d)> = join::<Path!(@a.b), Path!(@c.d)>();
    }
}
