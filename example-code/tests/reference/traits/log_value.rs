//! Code from `docs/reference/traits/log_value.md` — `LogValue`.

pub mod example {
    use core::fmt;

    use cgp::core::log::{LogPrimitive, LogValue};
    use cgp::prelude::*;

    pub struct RequestId(pub u64);

    impl fmt::Display for RequestId {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "req-{}", self.0)
        }
    }

    impl LogValue for RequestId {
        fn log_value(&self) -> LogPrimitive<'_> {
            LogPrimitive::Any(self)
        }
    }

    #[cgp_fn]
    #[handle_log]
    pub fn accept(&self, id: RequestId) {
        log_info!(id = id; "accepted");
    }

    use crate::reference::attributes::handle_log::app::App;
    use crate::reference::logging::printed;

    #[test]
    fn the_type_is_a_field() {
        assert_eq!(
            printed(|| App.accept(RequestId(3))),
            " INFO server: accepted id=req-3\n"
        );
    }
}

pub mod optional_values {
    use cgp::core::log::LogOption;
    use cgp::prelude::*;

    #[cgp_fn]
    #[handle_log]
    pub fn finish(&self, size: Option<u64>) {
        log_info!(size = LogOption(size); "finished");
    }

    use crate::reference::attributes::handle_log::app::App;
    use crate::reference::logging::printed;

    #[test]
    fn none_records_nothing() {
        assert_eq!(printed(|| App.finish(Some(4))), " INFO server: finished size=4\n");
        assert_eq!(printed(|| App.finish(None)), " INFO server: finished\n");
    }
}

pub mod reading_a_value {
    use cgp::core::log::{LogPrimitive, LogValue};

    use super::example::RequestId;

    pub fn describe(value: &dyn LogValue) -> String {
        match value.log_value() {
            LogPrimitive::U64(number) => format!("number {number}"),
            LogPrimitive::Absent => "nothing".to_owned(),
            LogPrimitive::Any(any) => match any.as_any().downcast_ref::<RequestId>() {
                Some(id) => format!("request {}", id.0),
                None => format!("text {value}"),
            },
            _ => format!("text {value}"),
        }
    }

    #[test]
    fn each_kind_is_read() {
        assert_eq!(describe(&7u16), "number 7");
        assert_eq!(describe(&RequestId(3)), "request 3");
        assert_eq!(describe(&"ok"), "text ok");
    }
}
