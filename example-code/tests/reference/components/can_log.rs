//! Code from `docs/reference/components/can_log.md` — `CanLog`.

pub mod example {
    use core::fmt::Debug;

    use cgp::core::log::{
        EnableLog, LogFilterComponent, LogWithoutContext, Logger, LoggerComponent,
        LoggerWithContextComponent,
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
            LogFilterComponent: EnableLog,
            LoggerComponent: PrintLog,
            LoggerWithContextComponent: LogWithoutContext,
        }
    }

    use crate::reference::logging::example::Serve;

    check_components! {
        App {
            LoggerComponent: (AnyLogLevel, LogEvent<'static>),
        }
    }

    #[test]
    fn the_logger_serves_a_function() {
        App.serve(8080);
    }
}
