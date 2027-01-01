//! Code from `docs/reference/components/can_filter_log.md` — `CanFilterLog`.

pub mod example {
    use cgp::core::log::{LogFilter, LogFilterComponent, LogSite, NoCommonLogFields};
    use cgp::prelude::*;
    use cgp_log_tracing::LogToTracing;

    #[cgp_impl(new KeepAccessLog)]
    impl<Level> LogFilter<Level> {
        fn log_enabled(
            _level: &Level,
            site: &'static LogSite,
            _keys: &[&'static str],
        ) -> bool {
            site.target == "server::access"
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.log.filter: KeepAccessLog,
            @cgp.core.log.logger: LogToTracing<true>,
            @cgp.core.log.fields: NoCommonLogFields,
        }
    }

    use crate::reference::attributes::handle_log::the_parts_of_a_call::{LogCall, Method};
    use crate::reference::logging::example::Serve;
    use crate::reference::logging::printed;

    #[test]
    fn only_the_access_log_is_kept() {
        let lines = printed(|| {
            App.serve(8080);
            App.log_call(Method::Get, [127, 0, 0, 1].into(), 42);
        });
        assert_eq!(lines.lines().count(), 1);
        assert!(lines.contains("server::access"));
    }
}
