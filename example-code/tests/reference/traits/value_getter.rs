//! Code from `docs/reference/fields/value_getter.md` — *`ValueGetter`*.

/// The example at the top of the page.
pub mod example {
    use core::time::Duration;

    use cgp::core::field::traits::{HasField, ValueGetter};
    use cgp::prelude::*;

    pub struct FromSeconds;

    impl<Context, Tag> ValueGetter<Context, Tag> for FromSeconds
    where
        Context: HasField<Tag, Value = u64>,
    {
        type Value = Duration;

        fn get_value(context: &Context, _tag: PhantomData<Tag>) -> Duration {
            Duration::from_secs(*context.get_field(PhantomData::<Tag>))
        }
    }

    #[cgp_fn]
    pub fn total_wait(
        &self,
        #[implicit(FromSeconds)] timeout: Duration,
        #[implicit] retries: u32,
    ) -> Duration {
        timeout * retries
    }

    #[derive(HasField)]
    pub struct Client {
        pub timeout: u64,
        pub retries: u32,
    }

    #[test]
    fn the_getter_computes() {
        assert_eq!(Client { timeout: 5, retries: 3 }.total_wait(), Duration::from_secs(15));
    }
}
