use std::io;

use cgp::prelude::*;

#[cgp_fn]
#[handle_log]
pub fn report_failure(&self, error: io::Error) {
    log_warn!(error = error; "cannot read the file");
}

fn main() {}
