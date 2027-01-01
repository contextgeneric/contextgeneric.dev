//! `docs/tutorials/errors-and-logging.md`
//!
//! The page builds one `src/main.rs` in steps, so each module below is that file as it stands at
//! the end of the heading it names, assembled from the page's blocks. Each `main` is the page's,
//! compiled but not run. The tests compare the errors and the log lines with the output that the
//! page quotes. The step that does not compile is
//! `tests/compile_fail/tutorials/errors_and_logging_missing_entry.rs`.

/// *Raise an error*.
mod raise_an_error {
    use std::num::ParseIntError;

    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_fn]
    #[handle_error]
    pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        if raw.is_empty() {
            return Err(raise_error!("no port given"));
        }

        raw.parse().raise_error::<ParseIntError>()
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
        }
    }

    fn main() -> anyhow::Result<()> {
        let raw = std::env::args().nth(1).unwrap_or_default();

        let port = App.parse_port(&raw)?;
        println!("port: {port}");

        Ok(())
    }

    #[test]
    fn a_good_port_is_returned() {
        assert_eq!(App.parse_port("8080").unwrap(), 8080);
    }

    #[test]
    fn a_bad_port_gives_the_error_of_parse() {
        let error = App.parse_port("80a").unwrap_err();

        assert_eq!(
            format!("{error:?}"),
            [r#"invalid digit found in string"#,].join("\n"),
        );
    }

    #[test]
    fn an_empty_text_gives_the_message() {
        let error = App.parse_port("").unwrap_err();

        assert_eq!(format!("{error:?}"), [r#"no port given"#,].join("\n"),);
    }
}

/// *Say what was wrong*.
mod say_what_was_wrong {
    use std::num::ParseIntError;

    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_fn]
    #[handle_error]
    pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        if raw.is_empty() {
            return Err(raise_error!("no port given"));
        }

        raw.parse()
            .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
        }
    }

    fn main() -> anyhow::Result<()> {
        let raw = std::env::args().nth(1).unwrap_or_default();

        let port = App.parse_port(&raw)?;
        println!("port: {port}");

        Ok(())
    }

    #[test]
    fn the_message_stands_before_the_cause() {
        let error = App.parse_port("80a").unwrap_err();

        assert_eq!(
            format!("{error:?}"),
            [
                r#"invalid port "80a""#,
                r#""#,
                r#"Caused by:"#,
                r#"    invalid digit found in string"#,
            ]
            .join("\n"),
        );
    }
}

/// *Pass an error on*.
mod pass_an_error_on {
    use std::num::ParseIntError;

    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_fn]
    #[handle_error]
    pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        if raw.is_empty() {
            return Err(raise_error!("no port given"));
        }

        raw.parse()
            .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
    }

    #[cgp_fn]
    #[uses(ParsePort)]
    #[handle_error]
    pub fn parse_address(&self, raw: &str) -> Result<(String, u16), Error> {
        let Some((host, port)) = raw.rsplit_once(':') else {
            return Err(raise_error!("expected host:port, found {raw:?}"));
        };

        let port = self.parse_port(port).wrap_error("in the address {raw:?}")?;

        Ok((host.to_owned(), port))
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
        }
    }

    fn main() -> anyhow::Result<()> {
        let raw = std::env::args().nth(1).unwrap_or_default();

        let (host, port) = App.parse_address(&raw)?;
        println!("host: {host}, port: {port}");

        Ok(())
    }

    #[test]
    fn each_function_adds_its_part() {
        let error = App.parse_address("localhost:80a").unwrap_err();

        assert_eq!(
            format!("{error:?}"),
            [
                r#"in the address "localhost:80a""#,
                r#""#,
                r#"Caused by:"#,
                r#"    0: invalid port "80a""#,
                r#"    1: invalid digit found in string"#,
            ]
            .join("\n"),
        );
    }

    #[test]
    fn an_address_without_a_colon_is_refused() {
        let error = App.parse_address("localhost").unwrap_err();

        assert_eq!(
            format!("{error:?}"),
            [r#"expected host:port, found "localhost""#,].join("\n"),
        );
    }
}

/// *Log a line*.
mod log_a_line {
    use std::num::ParseIntError;

    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;
    use cgp_log_tracing::LogToTracingComponents;

    #[cgp_fn]
    #[handle_error]
    pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        if raw.is_empty() {
            return Err(raise_error!("no port given"));
        }

        raw.parse()
            .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
    }

    #[cgp_fn]
    #[uses(ParsePort)]
    #[handle_error]
    #[handle_log]
    pub fn parse_address(&self, raw: &str) -> Result<(String, u16), Error> {
        let Some((host, port)) = raw.rsplit_once(':') else {
            return Err(raise_error!("expected host:port, found {raw:?}"));
        };

        let port = self.parse_port(port).wrap_error("in the address {raw:?}")?;
        log_info!(%host, port = port; "parsed the address");

        Ok((host.to_owned(), port))
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.core.log: LogToTracingComponents,
        }
    }

    fn main() -> anyhow::Result<()> {
        tracing_subscriber::fmt().without_time().init();

        let raw = std::env::args().nth(1).unwrap_or_default();

        let (host, port) = App.parse_address(&raw)?;
        println!("host: {host}, port: {port}");

        Ok(())
    }

    /// The lines of `tracing` from a call, with the page's program name in place of this test's.
    fn printed(run: impl FnOnce()) -> String {
        use std::io;
        use std::sync::{Arc, Mutex};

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
        text.replace(module_path!(), "check_address")
    }

    #[test]
    fn the_address_is_logged() {
        let lines = printed(|| {
            App.parse_address("localhost:8080").unwrap();
        });

        assert_eq!(
            lines,
            [" INFO check_address: parsed the address host=localhost port=8080\n",].concat(),
        );
    }
}

/// *Log from another function*.
mod log_from_another_function {
    use std::num::ParseIntError;

    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;
    use cgp_log_tracing::LogToTracingComponents;

    #[cgp_fn]
    #[handle_error]
    #[handle_log]
    pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        if raw.is_empty() {
            return Err(raise_error!("no port given"));
        }

        let port = raw
            .parse()
            .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")?;

        if port < 1024 {
            log_warn!(port = port; "a port below 1024 often needs extra rights");
        }

        Ok(port)
    }

    #[cgp_fn]
    #[uses(ParsePort)]
    #[handle_error]
    #[handle_log]
    pub fn parse_address(&self, raw: &str) -> Result<(String, u16), Error> {
        let Some((host, port)) = raw.rsplit_once(':') else {
            return Err(raise_error!("expected host:port, found {raw:?}"));
        };

        let port = self.parse_port(port).wrap_error("in the address {raw:?}")?;
        log_info!(%host, port = port; "parsed the address");

        Ok((host.to_owned(), port))
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.core.log: LogToTracingComponents,
        }
    }

    fn main() -> anyhow::Result<()> {
        tracing_subscriber::fmt().without_time().init();

        let raw = std::env::args().nth(1).unwrap_or_default();

        let (host, port) = App.parse_address(&raw)?;
        println!("host: {host}, port: {port}");

        Ok(())
    }

    /// The lines of `tracing` from a call, with the page's program name in place of this test's.
    fn printed(run: impl FnOnce()) -> String {
        use std::io;
        use std::sync::{Arc, Mutex};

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
        text.replace(module_path!(), "check_address")
    }

    #[test]
    fn both_functions_log() {
        let lines = printed(|| {
            App.parse_address("localhost:80").unwrap();
        });

        assert_eq!(
            lines,
            [
                " WARN check_address: a port below 1024 often needs extra rights port=80\n",
                " INFO check_address: parsed the address host=localhost port=80\n",
            ]
            .concat(),
        );
    }
}
