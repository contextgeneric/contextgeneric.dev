use cgp::core::log::{IgnoreLog, LevelDebug, LogFilterComponent};
use cgp::prelude::*;
use cgp_log_tracing::LogToTracingComponents;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log: LogToTracingComponents,
        @cgp.core.log.filter.LogFilterComponent.LevelDebug: IgnoreLog,
    }
}

fn main() {}
