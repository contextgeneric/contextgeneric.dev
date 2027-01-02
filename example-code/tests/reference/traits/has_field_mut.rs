//! Code from `docs/reference/fields/has_field_mut.md` — *`HasFieldMut`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::HasFieldMut;
    use cgp::prelude::*;

    fn reset<T>(value: &mut T)
    where
        T: HasFieldMut<Symbol!("count"), Value = u64> + HasFieldMut<Symbol!("total"), Value = u64>,
    {
        *value.get_field_mut(PhantomData::<Symbol!("count")>) = 0;
        *value.get_field_mut(PhantomData::<Symbol!("total")>) = 0;
    }

    #[derive(HasField)]
    pub struct Counter {
        pub count: u64,
        pub total: u64,
    }

    #[test]
    fn both_fields_are_reset() {
        let mut counter = Box::new(Counter { count: 1, total: 2 });
        reset(&mut counter);
        assert_eq!((counter.count, counter.total), (0, 0));
    }
}
