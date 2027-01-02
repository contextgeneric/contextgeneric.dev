use cgp::prelude::*;
use cgp_log_tracing::LogToTracing;

#[cgp_fn]
#[handle_log]
pub fn serve(&self, port: u16) {
    log_info!(port = port; "listening");
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.[logger, filter]: LogToTracing,
    }
}

fn main() {
    App.serve(8080);
}
