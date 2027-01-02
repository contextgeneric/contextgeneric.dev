//! Code from `docs/reference/extensible-data/maps/transform_map.md` — *`TransformMap`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The two examples at the top of the page.
pub mod example {
    use cgp::core::field::impls::{IsNothing, IsPresent};
    use cgp::core::field::traits::TransformMap;

    pub trait Fallback {
        fn fallback() -> Self;
    }

    pub struct FillFallback;

    impl<T> TransformMap<IsPresent, IsPresent, T> for FillFallback {
        fn transform_mapped(value: T) -> T {
            value
        }
    }

    impl<T: Fallback> TransformMap<IsNothing, IsPresent, T> for FillFallback {
        fn transform_mapped(_value: ()) -> T {
            T::fallback()
        }
    }

    use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder, TransformMapFields};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Server {
        pub host: String,
        pub port: u16,
    }

    impl Fallback for String {
        fn fallback() -> Self {
            "localhost".to_owned()
        }
    }

    impl Fallback for u16 {
        fn fallback() -> Self {
            8080
        }
    }

    pub fn local(port: u16) -> Server {
        let partial = Server::builder().build_field(PhantomData::<Symbol!("port")>, port);

        TransformMapFields::<FillFallback, IsPresent>::transform_map_fields(partial)
            .finalize_build()
    }

    #[test]
    fn the_host_is_filled() {
        let server = local(80);

        assert_eq!(server.host, "localhost");
        assert_eq!(server.port, 80);
        assert_eq!(<u16 as Fallback>::fallback(), 8080);
    }
}

/// ## Forms: the third impl, for an optional builder.
pub mod forms {
    use cgp::core::field::impls::{IsOptional, IsPresent};
    use cgp::core::field::traits::{FinalizeBuild, TransformMap, TransformMapFields};
    use cgp::extra::field::impls::{HasOptionalBuilder, SetOptional};
    use cgp::prelude::*;

    use super::example::{Fallback, FillFallback, Server};

    impl<T: Fallback> TransformMap<IsOptional, IsPresent, T> for FillFallback {
        fn transform_mapped(value: Option<T>) -> T {
            value.unwrap_or_else(T::fallback)
        }
    }

    #[test]
    fn the_port_is_filled() {
        let partial =
            Server::optional_builder().set(PhantomData::<Symbol!("host")>, "a".to_owned());
        let server = TransformMapFields::<FillFallback, IsPresent>::transform_map_fields(partial)
            .finalize_build();

        assert_eq!(server.host, "a");
        assert_eq!(server.port, 8080);
    }
}
