//! Code from `docs/reference/abstract-types/cgp_type.md` — *`#[cgp_type]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page, with its check.
pub mod example {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Copy;
    }

    pub struct App;

    delegate_components! {
        App {
            type scalar_type_provider::Scalar = f64;
        }
    }

    check_components! {
        App {
            ScalarTypeProviderComponent,
        }
    }

    #[test]
    fn the_scalar_is_f64() {
        let _: <App as HasScalarType>::Scalar = 1.0f64;
    }
}

/// ## Forms: the impl by hand, and the exports.
pub mod forms {
    mod types {
        use cgp::prelude::*;

        #[cgp_type]
        pub trait HasScalarType {
            type Scalar;
        }
    }

    use cgp::prelude::*;

    pub use types::{HasScalarType, ScalarTypeProviderComponent, scalar_type_provider};

    pub struct App;

    impl HasScalarType for App {
        type Scalar = f64;
    }

    pub struct WiredApp;

    delegate_components! {
        WiredApp {
            type scalar_type_provider::Scalar = f64;
        }
    }

    check_components! {
        WiredApp {
            ScalarTypeProviderComponent,
        }
    }

    #[test]
    fn the_impl_sets_the_type() {
        let _: <App as HasScalarType>::Scalar = 1.0f64;
    }
}

/// ### The generated names: the two arguments that rename them.
pub mod the_generated_names {
    use cgp::prelude::*;

    pub mod provider {
        use cgp::prelude::*;

        #[cgp_type(ProvideScalar)]
        pub trait HasScalarType {
            type Scalar;
        }
    }

    pub mod key {
        use cgp::prelude::*;

        #[cgp_type { name: ScalarKey }]
        pub trait HasScalarType {
            type Scalar;
        }
    }

    pub struct App;

    delegate_components! {
        App {
            type provider::provide_scalar::Scalar = f64;
            type key::scalar_type_provider::Scalar = u8;
        }
    }

    check_components! {
        App {
            provider::ProvideScalarComponent,
            key::ScalarKey,
        }
    }
}

/// ### Bounds: each thing that a bound can name.
pub mod bounds {
    use core::ops::Mul;

    use cgp::prelude::*;

    pub trait Database {}

    impl Database for u8 {}

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Mul<Output = Self::Scalar>;
    }

    #[cgp_type]
    pub trait HasRunnerType: Sized {
        type Runner: From<Self>;
    }

    #[cgp_type]
    pub trait HasAmountType {
        type Amount;
    }

    #[cgp_type]
    #[use_type(HasAmountType.Amount)]
    pub trait HasPriceType {
        type Price: Into<Amount>;
    }

    #[cgp_type]
    pub trait HasCostType: HasAmountType {
        type Cost: Into<Self::Amount>;
    }

    #[cgp_type]
    pub trait HasDatabaseType {
        type Database: Database;
    }

    pub struct App;

    pub struct AppRunner(pub App);

    impl From<App> for AppRunner {
        fn from(app: App) -> Self {
            Self(app)
        }
    }

    delegate_components! {
        App {
            type scalar_type_provider::Scalar = f64;
            type runner_type_provider::Runner = AppRunner;
            type amount_type_provider::Amount = u32;
            type price_type_provider::Price = u8;
            type cost_type_provider::Cost = u16;
            type database_type_provider::Database = u8;
        }
    }

    check_components! {
        App {
            ScalarTypeProviderComponent,
            RunnerTypeProviderComponent,
            PriceTypeProviderComponent,
            CostTypeProviderComponent,
            DatabaseTypeProviderComponent,
        }
    }
}

/// ### Parameters, with the plain statement for all arguments.
pub mod parameters {
    use cgp::prelude::*;

    pub struct App;

    #[cgp_type]
    pub trait HasLabelType<Kind> {
        type Label;
    }

    delegate_components! {
        App {
            open label_type_provider::Label;

            type @label_type_provider::Label.u32 = String;
            type @label_type_provider::Label.u64 = u8;
        }
    }

    pub struct OneLabel;

    delegate_components! {
        OneLabel {
            type label_type_provider::Label = String;
        }
    }

    #[test]
    fn each_argument_has_its_type() {
        let _: <App as HasLabelType<u32>>::Label = String::new();
        let _: <App as HasLabelType<u64>>::Label = 1u8;
        let _: <OneLabel as HasLabelType<u64>>::Label = String::new();
    }
}

/// ### Types that it does not take: the component with an unsized type.
pub mod types_that_it_does_not_take {
    use cgp::prelude::*;

    #[cgp_component(TextTypeProvider)]
    pub trait HasTextType {
        type Text: ?Sized;
    }

    #[cgp_impl(new UseStr)]
    impl TextTypeProvider {
        type Text = str;
    }

    pub struct App;

    delegate_components! {
        App {
            TextTypeProviderComponent: UseStr,
        }
    }

    #[test]
    fn the_text_is_a_str() {
        let _: &<App as HasTextType>::Text = "text";
    }
}
