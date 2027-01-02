//! Code from `docs/reference/types/log_levels.md` — the level types.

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
            @cgp.core.log.filter.LogFilterComponent.[
                LevelTrace,
                LevelDebug,
            ]: IgnoreLog,
            @cgp.core.log.filter.LogFilterComponent.[
                LevelInfo,
                LevelWarn,
                LevelError,
                AnyLogLevel,
            ]: LogToTracing,
        }
    }

    use crate::reference::attributes::handle_log::a_level_chosen_at_runtime::LogStatus;
    use crate::reference::logging::printed;

    #[test]
    fn a_level_of_the_program_is_a_value() {
        assert_eq!(printed(|| App.log_status(503)), "ERROR server: request done status=503\n");
    }
}

pub mod converting_a_level {
    use cgp::core::log::LevelWarn;
    use cgp::prelude::*;

    #[test]
    fn the_enum_orders_the_levels() {
        assert_eq!(AnyLogLevel::from(LevelWarn), AnyLogLevel::Warn);
        assert!(AnyLogLevel::Trace < AnyLogLevel::Error);
    }
}
