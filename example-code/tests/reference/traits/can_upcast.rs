//! Code from `docs/reference/extensible-data/casts/can_upcast.md` — *`CanUpcast`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::CanUpcast;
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

    pub fn send<Part>(queue: &mut Vec<Event>, event: Part)
    where
        Part: CanUpcast<Event>,
    {
        queue.push(event.upcast(PhantomData));
    }

    pub fn quit(queue: &mut Vec<Event>) {
        send(queue, KeyboardEvent::Quit);
    }

    #[test]
    fn the_queue_takes_each_part() {
        let mut queue = Vec::new();
        quit(&mut queue);
        send(&mut queue, KeyboardEvent::Key('a'));
        send(&mut queue, Event::Click(1));

        assert!(matches!(
            queue[..],
            [Event::Quit, Event::Key('a'), Event::Click(1)]
        ));
    }
}

/// ## Forms: the derives that each side needs.
pub mod forms {
    use cgp::core::field::impls::CanUpcast;
    use cgp::prelude::*;

    #[derive(HasFields, ExtractField)]
    pub enum Source {
        Quit,
    }

    #[derive(FromVariant)]
    pub enum Target {
        Quit,
        Other,
    }

    #[test]
    fn two_small_sets_are_enough() {
        assert!(matches!(
            Source::Quit.upcast(PhantomData::<Target>),
            Target::Quit
        ));
    }
}

/// ## Errors: both types named.
pub mod errors {
    use cgp::core::field::impls::CanUpcast;
    use cgp::prelude::*;

    use super::example::{Event, KeyboardEvent};

    #[test]
    fn the_call_without_a_method() {
        let event = <KeyboardEvent as CanUpcast<Event>>::upcast(KeyboardEvent::Quit, PhantomData);

        assert!(matches!(event, Event::Quit));
    }
}
