//! Code from `docs/reference/extensible-data/casts/can_downcast_fields.md` — *`CanDowncastFields`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::{CanDowncast, CanDowncastFields};
    use cgp::core::field::traits::FinalizeExtractResult;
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

    #[derive(CgpData)]
    pub enum MouseEvent {
        Click(u16),
    }

    pub fn device(event: Event) -> &'static str {
        match event.downcast(PhantomData::<KeyboardEvent>) {
            Ok(_) => "keyboard",
            Err(rest) => {
                let MouseEvent::Click(_) = rest
                    .downcast_fields(PhantomData::<MouseEvent>)
                    .finalize_extract_result();

                "mouse"
            }
        }
    }

    #[test]
    fn each_event_has_a_device() {
        assert_eq!(device(Event::Quit), "keyboard");
        assert_eq!(device(Event::Key('a')), "keyboard");
        assert_eq!(device(Event::Click(1)), "mouse");
    }
}

/// ### A borrowed enum.
pub mod a_borrowed_enum {
    use cgp::core::field::impls::CanDowncastFields;
    use cgp::core::field::traits::HasExtractorMut;
    use cgp::prelude::*;

    use super::example::Event;

    use cgp::core::field::traits::HasExtractorRef;
    use cgp::core::field::types::Nil;

    #[derive(CgpData)]
    pub enum KeyboardRef<'a> {
        Key(&'a char),
        Quit(&'a Nil),
    }

    pub fn keyboard(event: &Event) -> Option<KeyboardRef<'_>> {
        event
            .extractor_ref()
            .downcast_fields(PhantomData::<KeyboardRef>)
            .ok()
    }

    #[derive(CgpData)]
    pub enum KeyboardMut<'a> {
        Key(&'a mut char),
        Quit(&'a mut Nil),
    }

    #[test]
    fn the_event_stays() {
        let mut event = Event::Key('a');

        assert!(matches!(keyboard(&event), Some(KeyboardRef::Key('a'))));
        assert!(matches!(keyboard(&Event::Quit), Some(KeyboardRef::Quit(_))));
        assert!(keyboard(&Event::Click(1)).is_none());

        if let Ok(KeyboardMut::Key(key)) = event
            .extractor_mut()
            .downcast_fields(PhantomData::<KeyboardMut>)
        {
            *key = 'b';
        }

        assert!(matches!(event, Event::Key('b')));
    }
}
