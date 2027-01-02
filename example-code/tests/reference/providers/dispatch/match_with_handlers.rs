//! Code from `docs/reference/handlers/dispatch/match_with_handlers.md` — *`MatchWithHandlers`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::dispatch::{ExtractFieldAndHandle, HandleFieldValue, MatchWithHandlers};
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Reading {
        Temperature(f64),
        DewPoint(f64),
        Humidity(u8),
    }

    #[cgp_computer]
    pub fn show_temperature(celsius: f64) -> String {
        format!("{celsius:.1}°")
    }

    #[cgp_computer]
    pub fn show_dew_point(celsius: f64) -> String {
        format!("dew at {celsius:.1}°")
    }

    #[cgp_computer]
    pub fn show_humidity(percent: u8) -> String {
        format!("{percent} %")
    }

    pub type On<Name, Handler> = ExtractFieldAndHandle<Name, HandleFieldValue<Handler>>;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchWithHandlers<Product![
                On<Symbol!("Temperature"), ShowTemperature>,
                On<Symbol!("DewPoint"), ShowDewPoint>,
                On<Symbol!("Humidity"), ShowHumidity>,
            ]>,
        }
    }

    pub fn show(reading: Reading) -> String {
        App.compute(PhantomData::<()>, reading)
    }

    #[test]
    fn each_variant_has_its_handler() {
        assert_eq!(show(Reading::Temperature(21.5)), "21.5°");
        assert_eq!(show(Reading::DewPoint(11.5)), "dew at 11.5°");
        assert_eq!(show(Reading::Humidity(40)), "40 %");
    }
}

/// ### A borrowed enum.
pub mod a_borrowed_enum {
    use cgp::extra::dispatch::{MatchWithHandlersMut, MatchWithHandlersRef};
    use cgp::extra::handler::{
        CanCompute, CanComputeRef, ComputerComponent, ComputerRefComponent, PromoteRef,
    };
    use cgp::prelude::*;

    use super::example::{On, Reading};

    #[cgp_computer]
    pub fn show<Value: core::fmt::Display>(value: Value) -> String {
        value.to_string()
    }

    pub type List = Product![
        On<Symbol!("Temperature"), Show>,
        On<Symbol!("DewPoint"), Show>,
        On<Symbol!("Humidity"), Show>,
    ];

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchWithHandlersRef<List>,
            @cgp.extra.handler.ComputerRefComponent: PromoteRef<MatchWithHandlersRef<List>>,
        }
    }

    #[cgp_computer]
    pub fn clear<Value: Default>(value: &mut Value) {
        *value = Value::default();
    }

    pub struct Clearer;

    delegate_components! {
        Clearer {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchWithHandlersMut<Product![
                On<Symbol!("Temperature"), Clear>,
                On<Symbol!("DewPoint"), Clear>,
                On<Symbol!("Humidity"), Clear>,
            ]>,
        }
    }

    #[test]
    fn the_enum_stays_with_the_caller() {
        let mut reading = Reading::Humidity(40);

        assert_eq!(App.compute(PhantomData::<()>, &reading), "40");
        assert_eq!(App.compute_ref(PhantomData::<()>, &reading), "40");

        Clearer.compute(PhantomData::<()>, &mut reading);

        assert!(matches!(reading, Reading::Humidity(0)));
    }
}

/// ### Handlers that can fail.
pub mod handlers_that_can_fail {
    use cgp::extra::dispatch::MatchWithHandlers;
    use cgp::extra::handler::{
        CanHandle, CanTryCompute, HandlerComponent, PromoteTryComputer, TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::{On, Reading};

    #[cgp_computer]
    pub fn accept(celsius: f64) -> Result<String, anyhow::Error> {
        Ok(celsius.to_string())
    }

    #[cgp_computer]
    pub fn check(percent: u8) -> Result<String, anyhow::Error> {
        anyhow::ensure!(percent <= 100, "{percent} % is too much");
        Ok(percent.to_string())
    }

    pub type Matcher = MatchWithHandlers<
        Product![
            On<Symbol!("Temperature"), Accept>,
            On<Symbol!("DewPoint"), Accept>,
            On<Symbol!("Humidity"), Check>,
        ],
    >;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent: PromoteTryComputer<Matcher>,
            @cgp.extra.handler.HandlerComponent: PromoteTryComputer<Matcher>,
        }
    }

    #[tokio::test]
    async fn an_err_is_the_failure() {
        assert!(
            App.try_compute(PhantomData::<()>, Reading::Temperature(1.0))
                .is_ok()
        );
        assert!(
            App.try_compute(PhantomData::<()>, Reading::Humidity(200))
                .is_err()
        );
        assert!(
            App.handle(PhantomData::<()>, Reading::Humidity(200))
                .await
                .is_err()
        );
    }
}
