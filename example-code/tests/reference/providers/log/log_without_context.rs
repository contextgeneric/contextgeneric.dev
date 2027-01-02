//! Code from `docs/reference/providers/log/log_without_context.md` — `LogWithoutContext`.

pub mod example {
    use core::fmt::Debug;

    use cgp::core::log::{
        EnableLog, LogWithoutContext, Logger, LoggerComponent, LoggerWithContextComponent,
    };
    use cgp::prelude::*;

    #[cgp_impl(new PrintLog)]
    impl<'a, Level: Debug> Logger<Level, LogEvent<'a>> {
        fn log(level: Level, event: LogEvent<'a>) {
            println!("{level:?}: {}", event.message);
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.log.filter: EnableLog,
            @cgp.core.log.logger.LoggerComponent: PrintLog,
            @cgp.core.log.logger.LoggerWithContextComponent: LogWithoutContext,
        }
    }

    use crate::reference::logging::example::Serve;

    #[test]
    fn a_call_with_a_receiver_reaches_the_logger() {
        App.serve(8080);
    }
}
