//! Code from `docs/reference/extensible-data/builder-traits/index.md`, the page of the group.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// ## Example.
pub mod example {
    use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    pub fn stamp<Partial>(partial: Partial, now: u64) -> Partial::Output
    where
        Partial: BuildField<Symbol!("created_at"), Value = u64>,
    {
        partial.build_field(PhantomData, now)
    }

    #[derive(BuildField)]
    pub struct Order {
        pub item: String,
        pub created_at: u64,
    }

    pub fn new_order(item: String, now: u64) -> Order {
        stamp(Order::builder(), now)
            .build_field(PhantomData::<Symbol!("item")>, item)
            .finalize_build()
    }

    #[derive(BuildField)]
    pub struct Comment {
        pub created_at: u64,
        pub text: String,
    }

    #[test]
    fn the_order_is_stamped() {
        let order = new_order("pen".to_owned(), 5);

        assert_eq!(order.item, "pen");
        assert_eq!(order.created_at, 5);
    }

    #[test]
    fn a_comment_is_stamped_last() {
        let comment =
            Comment::builder().build_field(PhantomData::<Symbol!("text")>, "hi".to_owned());

        assert_eq!(stamp(comment, 6).finalize_build().created_at, 6);
    }
}

/// ## The state of a field: the three types of the table.
pub mod the_state_of_a_field {
    use cgp::core::field::impls::{IsNothing, IsPresent};
    use cgp::core::field::traits::{BuildField, HasBuilder};
    use cgp::prelude::*;

    use super::example::{__PartialOrder, Order, stamp};

    #[test]
    fn each_call_changes_one_marker() {
        let partial: __PartialOrder<IsNothing, IsNothing> = Order::builder();
        let partial: __PartialOrder<IsNothing, IsPresent> = stamp(partial, 5);
        let partial: __PartialOrder<IsPresent, IsPresent> =
            partial.build_field(PhantomData::<Symbol!("item")>, "pen".to_owned());

        assert_eq!(partial.created_at, 5);
    }
}
