//! Code from `docs/concepts/modular-logging.md` — *Modular logging*.

/// The function and every context of the page.
pub mod example {
    use core::cell::Cell;
    use std::io;
    use std::sync::{Arc, Mutex};

    use core::num::ParseIntError;

    use cgp::prelude::*;

    #[cgp_fn]
    #[handle_error]
    #[handle_log]
    pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        log_debug!("parsing {raw:?}");

        let port = raw
            .parse::<u16>()
            .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")?;

        log_info!(port = port; "parsed the port");
        Ok(port)
    }

    use cgp_error_anyhow::UseAnyhowError;
    use cgp_log_tracing::LogToTracingComponents;

    pub struct Server;

    delegate_components! {
        Server {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.core.log: LogToTracingComponents,
        }
    }

    use cgp_log_log::LogToLogComponents;

    pub struct Cli;

    delegate_components! {
        Cli {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.core.log: LogToLogComponents,
        }
    }

    use cgp::core::log::{
        IgnoreLog, LevelDebug, LevelError, LevelInfo, LevelTrace, LevelWarn, LogFilterComponent,
        NoCommonLogFields,
    };
    use cgp_log_tracing::LogToTracing;

    pub struct QuietServer;

    delegate_components! {
        QuietServer {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.core.log.logger: LogToTracing,
            @cgp.core.log.fields: NoCommonLogFields,
            @cgp.core.log.filter.LogFilterComponent.[LevelTrace, LevelDebug]: IgnoreLog,
            @cgp.core.log.filter.LogFilterComponent.[LevelInfo, LevelWarn, LevelError]: LogToTracing,
        }
    }

    use cgp::core::log::{CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogValue};

    #[cgp_impl(new RequestIdFields)]
    impl CommonLogFieldsGetter {
        const COMMON_LOG_KEYS: &'static [&'static str] = &["request_id"];

        fn with_common_log_values<R>(
            &self,
            #[implicit] request_id: &u64,
            f: impl FnOnce(&[&dyn LogValue]) -> R,
        ) -> R {
            f(&[request_id])
        }
    }

    #[derive(HasField)]
    pub struct Request {
        pub request_id: u64,
    }

    delegate_components! {
        Request {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.core.log: LogToTracingComponents<RequestIdFields>,
        }
    }

    use core::cell::RefCell;
    use core::fmt::Debug;

    use cgp::core::log::{EnableLog, LoggerWithContext, LoggerWithContextComponent};

    #[cgp_impl(new RecordLog)]
    impl<'a, Level: Debug> LoggerWithContext<Level, LogEvent<'a>> {
        fn log_with_context(
            &self,
            #[implicit] log_lines: &RefCell<Vec<String>>,
            level: Level,
            event: LogEvent<'a>,
        ) {
            log_lines
                .borrow_mut()
                .push(format!("{level:?} {}", event.message));
        }
    }

    #[derive(HasField, Default)]
    pub struct TestApp {
        pub log_lines: RefCell<Vec<String>>,
    }

    delegate_components! {
        TestApp {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.core.log.logger: RecordLog,
            @cgp.core.log.filter: EnableLog,
        }
    }

    /// The lines of `tracing` without the time, with a subscriber that shows debug lines. The name
    /// of this test stands for the name of the page's program, `ports`.
    fn printed(run: impl FnOnce()) -> String {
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
            .with_max_level(tracing_subscriber::filter::LevelFilter::DEBUG)
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, run);

        let text = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
        text.replace(module_path!(), "ports")
    }

    #[test]
    fn the_contexts_with_tracing_print_the_lines_of_the_page() {
        let server = printed(|| assert_eq!(Server.parse_port("8080").unwrap(), 8080));
        assert_eq!(
            server,
            "DEBUG ports: parsing \"8080\"\n INFO ports: parsed the port port=8080\n"
        );

        let quiet = printed(|| assert!(QuietServer.parse_port("8080").is_ok()));
        assert_eq!(quiet, " INFO ports: parsed the port port=8080\n");

        let request = printed(|| assert!(Request { request_id: 7 }.parse_port("8080").is_ok()));
        assert_eq!(
            request,
            "DEBUG ports: parsing \"8080\" request_id=7\n INFO ports: parsed the port request_id=7 port=8080\n"
        );
    }

    /// The last log records of this thread, since the `log` crate has one logger for the program.
    struct Recorder;

    thread_local! {
        static RECORDS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    impl log::Log for Recorder {
        fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
            true
        }

        fn log(&self, record: &log::Record<'_>) {
            let fields = record.key_values().count();
            RECORDS.with_borrow_mut(|all| {
                all.push(format!("{} {} ({fields})", record.level(), record.args()));
            });
        }

        fn flush(&self) {}
    }

    #[test]
    fn the_tool_logs_to_the_other_library() {
        log::set_logger(&Recorder).unwrap();
        log::set_max_level(log::LevelFilter::Debug);
        Cli.parse_port("8080").unwrap();

        assert_eq!(
            RECORDS.take(),
            ["DEBUG parsing \"8080\" (0)", "INFO parsed the port (1)"]
        );
    }

    #[cgp_fn]
    #[handle_log]
    fn log_costly(&self, computed: &Cell<bool>) {
        log_debug!(value = { computed.set(true); 1_u64 }; "costly");
    }

    // Property: a refused line computes none of its fields.
    #[test]
    fn a_level_that_is_off_computes_nothing() {
        let computed = Cell::new(false);
        printed(|| QuietServer.log_costly(&computed));
        assert!(!computed.get());

        printed(|| Server.log_costly(&computed));
        assert!(computed.get());
    }

    #[test]
    fn a_test_reads_its_own_lines() {
        let app = TestApp::default();
        app.parse_port("8080").unwrap();

        assert_eq!(
            *app.log_lines.borrow(),
            ["LevelDebug parsing \"8080\"", "LevelInfo parsed the port"]
        );
    }
}
