//! Code from `docs/reference/extensible-data/casts/index.md`, the page of the group.

/// ## Example. The page leaves the two handlers out.
pub mod example {
    use cgp::core::field::impls::{CanDowncast, CanDowncastFields};
    use cgp::core::field::traits::FinalizeExtractResult;
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Event {
        Key(char),
        Quit,
        Click(u16),
        Scroll(i32),
    }

    #[derive(CgpData)]
    pub enum KeyboardEvent {
        Key(char),
        Quit,
    }

    #[derive(CgpData)]
    pub enum MouseEvent {
        Click(u16),
        Scroll(i32),
    }

    pub fn handle(event: Event) -> String {
        match event.downcast(PhantomData::<KeyboardEvent>) {
            Ok(event) => handle_keyboard(event),
            Err(rest) => handle_mouse(
                rest.downcast_fields(PhantomData::<MouseEvent>)
                    .finalize_extract_result(),
            ),
        }
    }

    pub fn handle_keyboard(event: KeyboardEvent) -> String {
        match event {
            KeyboardEvent::Key(key) => format!("key {key}"),
            KeyboardEvent::Quit => "quit".to_owned(),
        }
    }

    pub fn handle_mouse(event: MouseEvent) -> String {
        match event {
            MouseEvent::Click(x) => format!("click {x}"),
            MouseEvent::Scroll(lines) => format!("scroll {lines}"),
        }
    }

    #[test]
    fn each_event_has_its_handler() {
        assert_eq!(handle(Event::Key('a')), "key a");
        assert_eq!(handle(Event::Quit), "quit");
        assert_eq!(handle(Event::Click(3)), "click 3");
        assert_eq!(handle(Event::Scroll(-1)), "scroll -1");
    }
}

/// ## Rules for the group: the order of the variants.
pub mod rules_for_the_group {
    use cgp::core::field::impls::CanUpcast;
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Switch {
        Off,
        On,
    }

    #[derive(CgpData)]
    pub enum Dimmer {
        On,
        Level(u8),
        Off,
    }

    #[test]
    fn the_order_does_not_count() {
        assert!(matches!(
            Switch::On.upcast(PhantomData::<Dimmer>),
            Dimmer::On
        ));
        assert!(matches!(
            Switch::Off.upcast(PhantomData::<Dimmer>),
            Dimmer::Off
        ));
    }
}
