//! Code from `docs/reference/extensible-data/optional-fields/can_build_with_default.md` — *`CanBuildWithDefault`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::field::impls::CanBuildWithDefault;
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Point2d {
        pub x: u64,
        pub y: u64,
    }

    #[derive(CgpData)]
    pub struct Point3d {
        pub x: u64,
        pub y: u64,
        pub z: u64,
    }

    pub fn lift(point: Point2d) -> Point3d {
        Point3d::build_with_default(point)
    }

    #[test]
    fn the_new_field_is_zero() {
        let point = lift(Point2d { x: 1, y: 2 });

        assert_eq!((point.x, point.y, point.z), (1, 2, 0));
    }
}

/// ## Forms: the three calls.
pub mod forms {
    use cgp::core::field::impls::CanBuildFrom;
    use cgp::core::field::traits::HasBuilder;
    use cgp::extra::field::impls::CanFinalizeWithDefault;

    use super::example::{Point2d, Point3d};

    pub fn lift(point: Point2d) -> Point3d {
        Point3d::builder().build_from(point).finalize_with_default()
    }

    #[test]
    fn the_calls_do_the_same() {
        let point = lift(Point2d { x: 1, y: 2 });

        assert_eq!((point.x, point.y, point.z), (1, 2, 0));
    }
}
