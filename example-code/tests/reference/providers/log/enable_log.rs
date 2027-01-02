//! Code from `docs/reference/providers/log/enable_log.md` — `EnableLog`.

pub mod example {
    use cgp::core::log::{EnableLog, NoCommonLogFields};
    use cgp::prelude::*;
    use cgp_log_tracing::LogToTracing;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.log.filter: EnableLog,
            @cgp.core.log.logger: LogToTracing<true>,
            @cgp.core.log.fields: NoCommonLogFields,
        }
    }

    use crate::reference::logging::example::Serve;
    use crate::reference::logging::printed;

    #[test]
    fn the_logger_still_filters() {
        assert_eq!(printed(|| App.serve(8080)).lines().count(), 1);
    }
}
