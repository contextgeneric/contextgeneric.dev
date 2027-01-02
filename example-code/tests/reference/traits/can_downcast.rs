//! Code from `docs/reference/extensible-data/casts/can_downcast.md` — *`CanDowncast`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::CanDowncast;
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Event {
        Key(char),
        Quit,
        Click(u16),
    }

    #[derive(CgpData)]
    pub enum KeyboardEvent {
        Key(char),
        Quit,
    }

    pub fn keyboard_events(events: Vec<Event>) -> Vec<KeyboardEvent> {
        events
            .into_iter()
            .filter_map(|event| event.downcast(PhantomData::<KeyboardEvent>).ok())
            .collect()
    }

    #[test]
    fn the_click_is_dropped() {
        let events = keyboard_events(vec![Event::Key('a'), Event::Click(1), Event::Quit]);

        assert!(matches!(
            events[..],
            [KeyboardEvent::Key('a'), KeyboardEvent::Quit]
        ));
    }
}

/// ## Forms: the derives that each side needs.
pub mod forms {
    use cgp::core::field::impls::CanDowncast;
    use cgp::prelude::*;

    #[derive(ExtractField)]
    pub enum Source {
        Quit,
        Other,
    }

    #[derive(HasFields, FromVariant)]
    pub enum Target {
        Quit,
    }

    #[test]
    fn two_small_sets_are_enough() {
        assert!(Source::Quit.downcast(PhantomData::<Target>).is_ok());
        assert!(Source::Other.downcast(PhantomData::<Target>).is_err());
    }
}
