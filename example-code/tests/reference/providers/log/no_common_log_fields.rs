//! Code from `docs/reference/providers/log/no_common_log_fields.md` — `NoCommonLogFields`.

pub mod example {
    use cgp::core::log::NoCommonLogFields;
    use cgp::prelude::*;
    use cgp_log_tracing::LogToTracing;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.log.[logger, filter]: LogToTracing,
            @cgp.core.log.fields: NoCommonLogFields,
        }
    }

    use crate::reference::logging::example::Serve;
    use crate::reference::logging::printed;

    #[test]
    fn only_the_call_has_fields() {
        assert_eq!(printed(|| App.serve(8080)), " INFO server: listening port=8080\n");
    }
}
