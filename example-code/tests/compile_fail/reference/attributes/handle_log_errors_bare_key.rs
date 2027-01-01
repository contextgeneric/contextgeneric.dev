use cgp::prelude::*;

#[cgp_fn]
#[handle_log]
pub fn serve(&self, port: u16) {
    log_info!(port; "listening");
}

fn main() {}
