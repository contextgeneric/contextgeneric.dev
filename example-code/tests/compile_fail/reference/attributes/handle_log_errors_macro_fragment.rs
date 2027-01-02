use cgp::prelude::*;

macro_rules! logged {
    ($body:expr) => {
        #[cgp_fn]
        #[handle_log]
        pub fn start(&self) {
            $body
        }
    };
}

logged!(log_info!("starting"));

fn main() {}
