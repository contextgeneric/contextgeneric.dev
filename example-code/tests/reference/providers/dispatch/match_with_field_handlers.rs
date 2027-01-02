//! Code from `docs/reference/handlers/dispatch/match_with_field_handlers.md` — *`MatchWithFieldHandlers`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::StaticString;
    use cgp::core::field::types::Field;
    use cgp::extra::dispatch::MatchWithFieldHandlers;
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Status {
        Online,
        Offline,
        Delayed(u32),
    }

    #[cgp_computer]
    pub fn status_name<Name: StaticString, Value>(_status: Field<Name, Value>) -> &'static str {
        Name::VALUE
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchWithFieldHandlers<StatusName>,
        }
    }

    #[test]
    fn the_empty_variants_differ() {
        assert_eq!(App.compute(PhantomData::<()>, Status::Offline), "Offline");
        assert_eq!(App.compute(PhantomData::<()>, Status::Online), "Online");
        assert_eq!(
            App.compute(PhantomData::<()>, Status::Delayed(5)),
            "Delayed"
        );
    }
}

/// ## Forms: a borrowed enum.
pub mod forms {
    use cgp::extra::dispatch::MatchWithFieldHandlersRef;
    use cgp::extra::handler::{
        AsyncComputerComponent, ComputerComponent, ComputerRefComponent, PromoteRef,
    };
    use cgp::prelude::*;

    use super::example::{Status, StatusName};

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchWithFieldHandlersRef<StatusName>,
            @cgp.extra.handler.AsyncComputerComponent: MatchWithFieldHandlersRef<StatusName>,
            @cgp.extra.handler.ComputerRefComponent: PromoteRef<MatchWithFieldHandlersRef<StatusName>>,
        }
    }

    check_components! {
        App {
            [ComputerComponent, AsyncComputerComponent]: <'a> ((), &'a Status),
            ComputerRefComponent: ((), Status),
        }
    }
}
