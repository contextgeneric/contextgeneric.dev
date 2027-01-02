//! Code from `docs/reference/macros/blanket_trait.md` — `#[blanket_trait]`.

pub mod example {
    use core::fmt::Debug;

    use cgp::core::macros::blanket_trait;

    #[blanket_trait]
    pub trait CanDescribe: Clone + Debug {
        fn describe(&self) -> String {
            format!("{self:?}")
        }
    }

    pub fn describe_twice<Value: CanDescribe>(value: &Value) -> String {
        let copy = value.clone();
        format!("{} and {copy:?}", value.describe())
    }

    #[test]
    fn every_type_with_the_supertraits_has_it() {
        assert_eq!(describe_twice(&1), "1 and 1");
    }
}

pub mod an_alias_for_several_traits {
    use core::fmt::Debug;

    use cgp::core::macros::blanket_trait;

    #[blanket_trait]
    pub trait CloneDebug: Clone + Debug {}

    fn copy_and_print<Value: CloneDebug>(value: &Value) -> String {
        format!("{:?}", value.clone())
    }

    #[test]
    fn the_alias_gives_both() {
        assert_eq!(copy_and_print(&1), "1");
    }
}

pub mod an_associated_type {
    use cgp::core::macros::blanket_trait;

    pub trait HasTypeAt<Tag> {
        type Type;
    }

    pub struct Width;

    #[blanket_trait]
    pub trait HasWidthType: HasTypeAt<Width, Type = Self::WidthType> {
        type WidthType: Clone;
    }

    pub struct App;

    impl HasTypeAt<Width> for App {
        type Type = f64;
    }

    fn same_type(width: <App as HasWidthType>::WidthType) -> f64 {
        width
    }

    pub mod generated {
        use super::{HasTypeAt, Width};

        pub trait HasWidthType: HasTypeAt<Width, Type = Self::WidthType> {
            type WidthType: Clone;
        }

        impl<__Context__, __WidthTypeType__> HasWidthType for __Context__
        where
            __Context__: HasTypeAt<Width, Type = __WidthTypeType__>,
            __WidthTypeType__: Clone,
        {
            type WidthType = __WidthTypeType__;
        }
    }
}

pub mod a_type_with_the_name_of_its_bound {
    use core::error::Error;

    use cgp::core::macros::blanket_trait;

    use super::an_associated_type::{HasTypeAt, Width};

    #[blanket_trait]
    pub trait HasWidthError: HasTypeAt<Width, Type = Self::Error> {
        type Error: Error;
    }
}

pub mod expansion {
    use core::fmt::Debug;

    pub trait CanDescribe: Clone + Debug {
        fn describe(&self) -> String {
            format!("{self:?}")
        }
    }

    impl<__Context__> CanDescribe for __Context__
    where
        __Context__: Clone + Debug,
    {
        fn describe(&self) -> String {
            format!("{self:?}")
        }
    }
}
