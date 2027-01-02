//! Code from `docs/reference/components/has_common_log_fields.md` — `HasCommonLogFields`.

pub mod example {
    use cgp::core::log::{CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogValue};
    use cgp::prelude::*;
    use cgp_log_tracing::LogToTracingComponents;

    #[cgp_impl(new RequestFields)]
    impl CommonLogFieldsGetter {
        const COMMON_LOG_KEYS: &'static [&'static str] = &["request_id", "user"];

        fn with_common_log_values<R>(
            &self,
            #[implicit] request_id: u64,
            #[implicit] user: &str,
            f: impl FnOnce(&[&dyn LogValue]) -> R,
        ) -> R {
            f(&[&request_id, &user])
        }
    }

    #[derive(HasField)]
    pub struct Request {
        pub request_id: u64,
        pub user: String,
    }

    delegate_components! {
        Request {
            namespace DefaultNamespace;

            @cgp.core.log: LogToTracingComponents<RequestFields>,
        }
    }

    use crate::reference::logging::example::Serve;
    use crate::reference::logging::printed;

    #[test]
    fn the_fields_stand_on_each_line() {
        let request = Request { request_id: 7, user: "ada".to_owned() };
        assert_eq!(
            printed(|| request.serve(8080)),
            " INFO server: listening request_id=7 user=\"ada\" port=8080\n"
        );
    }
}
