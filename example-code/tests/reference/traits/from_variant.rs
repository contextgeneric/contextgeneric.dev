//! Code from `docs/reference/extensible-data/extraction/from_variant.md` — *`FromVariant`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::FromVariant;
    use cgp::prelude::*;

    pub fn fail<Event>(message: &str) -> Event
    where
        Event: FromVariant<Symbol!("Failed"), Value = String>,
    {
        Event::from_variant(PhantomData, message.to_owned())
    }

    #[derive(FromVariant)]
    pub enum Download {
        Done(u64),
        Failed(String),
    }

    pub fn lost_connection() -> Download {
        fail("connection lost")
    }

    #[derive(FromVariant)]
    pub enum Job {
        Queued,
        Failed(String),
    }

    #[test]
    fn each_enum_gets_its_variant() {
        assert!(
            matches!(lost_connection(), Download::Failed(message) if message == "connection lost")
        );
        assert!(matches!(fail::<Job>("lost"), Job::Failed(message) if message == "lost"));
    }
}

/// ## Forms: the variant as a parameter.
pub mod forms {
    use cgp::core::field::traits::FromVariant;
    use cgp::prelude::*;

    use super::example::{Download, Job};

    pub fn build<Enum, Tag>(value: Enum::Value) -> Enum
    where
        Enum: FromVariant<Tag>,
    {
        Enum::from_variant(PhantomData, value)
    }

    #[test]
    fn the_caller_chooses() {
        assert!(matches!(
            build::<Download, Symbol!("Done")>(1),
            Download::Done(1)
        ));
        assert!(matches!(
            build::<Job, Symbol!("Queued")>(cgp::core::field::types::Nil),
            Job::Queued
        ));
    }
}
