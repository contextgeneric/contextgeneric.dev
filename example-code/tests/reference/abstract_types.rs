//! Code from `docs/reference/abstract-types/index.md`, the page of the group.

/// The example, with a check of each context.
pub mod example {
    use core::ops::Mul;

    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Copy + Mul<Output = Self::Scalar>;
    }

    #[cgp_fn]
    #[use_type(HasScalarType.Scalar)]
    pub fn area(&self, #[implicit] width: Scalar, #[implicit] height: Scalar) -> Scalar {
        width * height
    }

    #[derive(HasField)]
    pub struct Window {
        pub width: f64,
        pub height: f64,
    }

    delegate_components! {
        Window {
            type scalar_type_provider::Scalar = f64;
        }
    }

    #[derive(HasField)]
    pub struct Screen {
        pub width: u32,
        pub height: u32,
    }

    delegate_components! {
        Screen {
            type scalar_type_provider::Scalar = u32;
        }
    }

    check_components! {
        Window {
            ScalarTypeProviderComponent,
        }
    }

    check_components! {
        Screen {
            ScalarTypeProviderComponent,
        }
    }

    #[test]
    fn each_context_has_its_number_type() {
        let window = Window { width: 1.5, height: 2.0 };
        let screen = Screen { width: 1920, height: 1080 };

        assert_eq!(window.area(), 3.0);
        assert_eq!(screen.area(), 2_073_600);
    }
}

/// ## The type and its key: the statement with the imported key. The page names the crate's root,
/// which is this module here.
pub mod the_type_and_its_key {
    pub mod shapes {
        use cgp::prelude::*;

        #[cgp_type]
        pub trait HasScalarType {
            type Scalar;
        }
    }

    use cgp::prelude::*;

    use shapes::scalar_type_provider::Scalar;

    pub struct Window;

    delegate_components! {
        Window {
            type Scalar = f64;
        }
    }

    #[test]
    fn the_key_binds_the_type() {
        let _: <Window as shapes::HasScalarType>::Scalar = 1.0f64;
    }
}

/// ## The type and its key: a struct with the name of the key.
pub mod a_struct_with_the_name_of_the_key {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasLabelType {
        type Label;
    }

    pub struct Label;

    pub struct App;

    delegate_components! {
        App {
            type label_type_provider::Label = Label;
        }
    }

    #[test]
    fn the_type_is_the_struct() {
        let Label = <<App as HasLabelType>::Label as Into<Label>>::into(Label);
    }
}

/// ## Types that several contexts share, with a second application that forwards the same prefix.
/// ## Rules for the group: a context that binds one of the types by its path.
pub mod types_that_several_contexts_share {
    use cgp::prelude::*;

    #[cgp_type]
    #[prefix(@app.types in DefaultNamespace)]
    pub trait HasUserIdType {
        type UserId;
    }

    #[cgp_type]
    #[prefix(@app.types in DefaultNamespace)]
    pub trait HasQuantityType {
        type Quantity;
    }

    delegate_components! {
        new AppTypes {
            type user_id_type_provider::UserId = String;
            type quantity_type_provider::Quantity = u64;
        }
    }

    pub struct WebApp;

    delegate_components! {
        WebApp {
            namespace DefaultNamespace;

            @app.types: AppTypes,
        }
    }

    pub struct Worker;

    delegate_components! {
        Worker {
            namespace DefaultNamespace;

            @app.types: AppTypes,
        }
    }

    pub struct Single;

    delegate_components! {
        Single {
            namespace DefaultNamespace;

            type @app.types.quantity_type_provider::Quantity = u32;
        }
    }

    check_components! {
        WebApp {
            UserIdTypeProviderComponent,
            QuantityTypeProviderComponent,
        }
    }

    #[test]
    fn both_applications_have_the_types() {
        let id: <WebApp as HasUserIdType>::UserId = "ada".to_owned();
        let same: <Worker as HasUserIdType>::UserId = id;
        let _: <Worker as HasQuantityType>::Quantity = 3u64;
        let _: <Single as HasQuantityType>::Quantity = 3u32;
        assert_eq!(same, "ada");
    }
}

/// ## Rules for the group: a field that names the abstract type, and is not the last one.
pub mod a_field_of_the_abstract_type {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    #[derive(HasField)]
    pub struct Window {
        pub width: <Window as HasScalarType>::Scalar,
        pub name: String,
    }

    delegate_components! {
        Window {
            type scalar_type_provider::Scalar = f64;
        }
    }

    #[test]
    fn the_field_has_the_type() {
        let window = Window { width: 1.0, name: "Kitchen".to_owned() };
        let _: f64 = window.width;
    }
}
