use cgp::core::log::{
    IgnoreLog, LevelDebug, LevelInfo, LogFilterComponent, LoggerWithContextComponent,
    NoCommonLogFields,
};
use cgp::prelude::*;
use cgp_log_tracing::LogToTracing;

#[cgp_fn]
#[handle_log]
pub fn serve(&self, port: u16) {
    log_debug!("opening the socket");
    log_info!(port = port; "listening");
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.fields: NoCommonLogFields,
        @cgp.core.log.filter.LogFilterComponent.LevelDebug: IgnoreLog,
        @cgp.core.log.filter.LogFilterComponent.LevelInfo: LogToTracing,
        @cgp.core.log.logger.LoggerWithContextComponent.LevelInfo: LogToTracing,
    }
}

fn main() {
    App.serve(8080);
}
