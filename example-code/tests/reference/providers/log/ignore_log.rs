//! Code from `docs/reference/providers/log/ignore_log.md` — `IgnoreLog`.

pub mod example {
    use cgp::core::log::{
        IgnoreLog, LevelDebug, LevelError, LevelInfo, LevelTrace, LevelWarn, LogFilterComponent,
        NoCommonLogFields,
    };
    use cgp::prelude::*;
    use cgp_log_tracing::LogToTracing;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.log.logger: LogToTracing,
            @cgp.core.log.fields: NoCommonLogFields,
            @cgp.core.log.filter.LogFilterComponent.[LevelTrace, LevelDebug]: IgnoreLog,
            @cgp.core.log.filter.LogFilterComponent.[LevelInfo, LevelWarn, LevelError]: LogToTracing,
        }
    }

    use crate::reference::attributes::handle_log::a_costly_field::Report;

    #[test]
    fn a_debug_call_runs_nothing() {
        App.report();
    }

    use crate::reference::logging::example::Serve;
    use crate::reference::logging::printed;

    #[test]
    fn the_other_levels_stay() {
        assert_eq!(printed(|| App.serve(8080)).lines().count(), 1);
    }
}

pub mod no_logs_at_all {
    use cgp::core::log::IgnoreLog;
    use cgp::prelude::*;

    pub struct TestApp;

    delegate_components! {
        TestApp {
            namespace DefaultNamespace;

            @cgp.core.log: IgnoreLog,
        }
    }

    use crate::reference::logging::example::Serve;
    use crate::reference::logging::printed;

    #[test]
    fn nothing_is_printed() {
        assert_eq!(printed(|| TestApp.serve(8080)), "");
    }
}
