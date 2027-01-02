//! Code from `docs/reference/logging/index.md`, the page of the group, and the function that the
//! tests of the group use to read what `tracing` prints.

use std::io;
use std::sync::{Arc, Mutex};

/// Runs `run` with a subscriber like that of the page's `main`, and returns the lines without the
/// time. The name of this test module stands for the name of the page's program, `server`.
pub fn printed(run: impl FnOnce()) -> String {
    #[derive(Clone, Default)]
    struct Buffer(Arc<Mutex<Vec<u8>>>);

    impl io::Write for Buffer {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    let buffer = Buffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, run);
    let text = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();

    text.lines()
        .map(|line| {
            let (level, rest) = line.split_at(5);
            let (target, message) = rest.split_once(": ").unwrap();
            let target = match target.trim().starts_with("reference_tests::") {
                true => "server",
                false => target.trim(),
            };
            format!("{level} {target}: {message}\n")
        })
        .collect()
}

pub mod example {
    use cgp::prelude::*;
    use cgp_log_tracing::LogToTracingComponents;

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

            @cgp.core.log: LogToTracingComponents,
        }
    }

    pub fn main() {
        tracing_subscriber::fmt().init();

        App.serve(8080);
    }

    #[test]
    fn the_default_subscriber_prints_from_info_on() {
        assert_eq!(super::printed(|| App.serve(8080)), " INFO server: listening port=8080\n");
    }
}
