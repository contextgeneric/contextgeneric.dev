//! Code from `docs/reference/abstract-types/has_type.md` — *`HasType`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::types::{HasType, TypeOf, TypeProviderComponent};
    use cgp::prelude::*;

    pub struct ScalarTag;
    pub struct NameTag;

    pub struct App;

    delegate_components! {
        App {
            open TypeProviderComponent;

            type @TypeProviderComponent.ScalarTag = f64;
            type @TypeProviderComponent.NameTag = String;
        }
    }

    pub fn zero<Context>() -> TypeOf<Context, ScalarTag>
    where
        Context: HasType<ScalarTag>,
        TypeOf<Context, ScalarTag>: Default,
    {
        Default::default()
    }

    check_components! {
        App {
            TypeProviderComponent: [ScalarTag, NameTag],
        }
    }

    #[test]
    fn each_tag_has_its_type() {
        assert_eq!(zero::<App>(), 0.0f64);
        let _: TypeOf<App, NameTag> = String::new();
    }
}

/// ## Forms: one type for all tags.
pub mod one_type_for_all_tags {
    use cgp::core::types::{TypeOf, TypeProviderComponent};
    use cgp::prelude::*;

    pub struct App;

    delegate_components! {
        App {
            type TypeProviderComponent = f64;
        }
    }

    #[test]
    fn every_tag_has_the_type() {
        let _: TypeOf<App, u8> = 1.0f64;
        let _: TypeOf<App, u16> = 1.0f64;
    }
}

/// ### Your own type provider, with its check.
pub mod your_own_type_provider {
    use cgp::core::component::WithProvider;
    use cgp::core::types::{TypeProvider, TypeProviderComponent};
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasItemType {
        type Item;
    }

    #[cgp_type]
    pub trait HasListType {
        type List;
    }

    pub struct ListOfItems;

    #[cgp_provider(TypeProviderComponent)]
    impl<Context, Tag> TypeProvider<Context, Tag> for ListOfItems
    where
        Context: HasItemType,
    {
        type Type = Vec<Context::Item>;
    }

    pub struct Shop;

    delegate_components! {
        Shop {
            type item_type_provider::Item = String;

            ListTypeProviderComponent: WithProvider<ListOfItems>,
        }
    }

    check_components! {
        Shop {
            ListTypeProviderComponent,
        }
    }

    #[test]
    fn the_list_holds_the_items() {
        let _: <Shop as HasListType>::List = vec![String::new()];
    }
}
