//! Code from `docs/reference/extensible-data/casts/can_build_from.md` — *`CanBuildFrom`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::CanBuildFrom;
    use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Position {
        pub x: f64,
        pub y: f64,
    }

    #[derive(CgpData)]
    pub struct Label {
        pub text: String,
    }

    #[derive(CgpData)]
    pub struct Marker {
        pub x: f64,
        pub y: f64,
        pub text: String,
    }

    pub fn marker(position: Position, label: Label) -> Marker {
        Marker::builder()
            .build_from(position)
            .build_from(label)
            .finalize_build()
    }

    #[test]
    fn the_marker_has_all_fields() {
        let marker = marker(
            Position { x: 1.0, y: 2.0 },
            Label {
                text: "here".to_owned(),
            },
        );

        assert_eq!((marker.x, marker.y), (1.0, 2.0));
        assert_eq!(marker.text, "here");
    }
}

/// ## Forms: the derives that each side needs, and tuple structs.
pub mod forms {
    use cgp::core::field::impls::CanBuildFrom;
    use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
    use cgp::core::field::types::Index;
    use cgp::prelude::*;

    #[derive(HasFields, BuildField)]
    pub struct Single(pub u8);

    #[derive(BuildField)]
    pub struct Pair(pub u8, pub u16);

    #[test]
    fn the_positions_count() {
        let pair = Pair::builder()
            .build_from(Single(1))
            .build_field(PhantomData::<Index<1>>, 2)
            .finalize_build();

        assert_eq!((pair.0, pair.1), (1, 2));
    }
}
