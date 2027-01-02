//! Code from `docs/reference/attributes/handle_log.md`.

pub mod example {
    use cgp::prelude::*;

    #[cgp_fn]
    #[handle_log]
    pub fn handle_request(&self, path: &str, status: u16) {
        log_info!(path = path, status = status; "request done");

        if status >= 500 {
            log_error!("the server failed on {path}");
        }
    }
}

pub mod app {
    use cgp::prelude::*;
    use cgp_log_tracing::LogToTracingComponents;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.log: LogToTracingComponents,
        }
    }
}

pub mod the_parts_of_a_call {
    use cgp::prelude::*;

    use super::app::App;
    use crate::reference::logging::printed;

    #[derive(Debug)]
    pub enum Method {
        Get,
    }

    #[cgp_fn]
    #[handle_log]
    pub fn log_call(&self, method: Method, peer: std::net::IpAddr, size: usize) {
        log_info!(target: "server::access", ?method, %peer, size = size; "{size} bytes sent");
    }

    #[test]
    fn each_part_is_printed() {
        let line = printed(|| App.log_call(Method::Get, [127, 0, 0, 1].into(), 42));
        assert_eq!(
            line,
            " INFO server::access: 42 bytes sent method=Get peer=127.0.0.1 size=42\n"
        );
    }
}

pub mod a_costly_field {
    use cgp::prelude::*;

    use super::app::App;
    use crate::reference::logging::printed;

    fn count_connections() -> usize {
        panic!("the field of a call that is off ran")
    }

    #[cgp_fn]
    #[handle_log]
    pub fn report(&self) {
        log_debug!(connections = count_connections(); "report");
    }

    #[test]
    fn a_call_that_is_off_runs_no_field() {
        assert_eq!(printed(|| App.report()), "");
    }
}

pub mod errors_as_fields {
    use std::error::Error;
    use std::io;

    use cgp::prelude::*;

    use super::app::App;
    use crate::reference::logging::printed;

    #[cgp_fn]
    #[handle_log]
    pub fn report_failure(&self, error: io::Error) {
        log_warn!(error = &error as &(dyn Error + 'static); "cannot read the file");
        log_warn!(%error; "cannot read the file");
    }

    #[test]
    fn both_forms_print_the_error() {
        let lines = printed(|| App.report_failure(io::Error::other("disk full")));
        let line = " WARN server: cannot read the file error=disk full\n";
        assert_eq!(lines, format!("{line}{line}"));
    }
}

pub mod a_level_chosen_at_runtime {
    use cgp::prelude::*;

    use super::app::App;
    use crate::reference::logging::printed;

    #[cgp_fn]
    #[handle_log]
    pub fn log_status(&self, status: u16) {
        let level = if status >= 500 { AnyLogLevel::Error } else { AnyLogLevel::Info };

        log_any_level!(level, status = status; "request done");
    }

    #[test]
    fn the_value_decides_the_level() {
        assert_eq!(printed(|| App.log_status(503)), "ERROR server: request done status=503\n");
        assert_eq!(printed(|| App.log_status(200)), " INFO server: request done status=200\n");
    }
}

pub mod without_a_receiver {
    use cgp::prelude::*;

    use super::app::App;
    use crate::reference::logging::printed;

    #[cgp_fn]
    #[handle_log]
    pub fn log_start(version: &str) {
        log_info!(version = version; "starting");
    }

    #[test]
    fn the_context_type_is_enough() {
        assert_eq!(
            printed(|| App::log_start("1.2")),
            " INFO server: starting version=\"1.2\"\n"
        );
    }
}

pub mod providers_and_modules {
    use cgp::prelude::*;
    use cgp_log_tracing::LogToTracingComponents;

    use crate::reference::logging::printed;

    #[cgp_component(Notifier)]
    pub trait CanNotify {
        fn notify(&self, recipient: &str);
    }

    #[cgp_impl(new NotifyByLog)]
    #[handle_log]
    impl Notifier {
        fn notify(&self, recipient: &str) {
            log_info!("notified {recipient}");
        }
    }

    #[cgp_module]
    #[handle_log]
    pub mod lifecycle {
        pub fn start(&self) {
            log_info!("started");
        }

        pub fn stop(&self) {
            log_info!("stopped");
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.log: LogToTracingComponents,
            NotifierComponent: NotifyByLog,
        }
    }

    #[test]
    fn both_forms_log() {
        let lines = printed(|| {
            App.start();
            App.notify("ada");
            App.stop();
        });
        assert_eq!(lines.lines().count(), 3);
    }
}

/// The expansion in the page's simplified form, beside the real one.
pub mod expansion {
    use core::borrow::Borrow;
    use core::marker::PhantomData;

    use cgp::core::field::traits::HasField;
    use cgp::core::log::{LevelInfo, LogDisplay, LogFields, LogSite, LogValue};
    use cgp::prelude::*;
    use cgp_log_tracing::LogToTracingComponents;

    use crate::reference::logging::printed;

    #[derive(HasField)]
    pub struct App {
        pub name: String,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.log: LogToTracingComponents,
        }
    }

    #[cgp_fn]
    #[handle_log]
    pub fn serve(&self, #[implicit] name: &str, port: u16) {
        log_info!(target: "server", port = port, %name; "listening on {port}");
    }

    pub mod generated {
        use super::*;

        pub trait Serve {
            fn serve(&self, port: u16);
        }

        impl<__Context__> Serve for __Context__
        where
            Self: CanFilterLog<LevelInfo>
                + for<'__log> CanLogWithContext<LevelInfo, LogEvent<'__log>>,
            Self: HasField<Symbol!("name"), Value: AsRef<str>>,
        {
            fn serve(&self, port: u16) {
                let name: &str = AsRef::as_ref(self.get_field(PhantomData::<Symbol!("name")>));
                {
                    static __CGP_LOG_SITE: LogSite =
                        LogSite::new("server", module_path!(), file!(), line!());
                    const __CGP_LOG_KEYS: &[&str; 2] = &["port", "name"];

                    if <Self as CanFilterLog<LevelInfo>>::log_enabled(
                        &LevelInfo,
                        &__CGP_LOG_SITE,
                        __CGP_LOG_KEYS,
                    ) {
                        let __cgp_log_value_0 = &(port);
                        let __cgp_log_value_1 = &(name);

                        <Self as CanLogWithContext<LevelInfo, LogEvent<'_>>>::log_with_context(
                            Borrow::<Self>::borrow(&self),
                            LevelInfo,
                            LogEvent {
                                site: &__CGP_LOG_SITE,
                                message: format_args!("listening on {port}"),
                                fields: LogFields::new(
                                    __CGP_LOG_KEYS,
                                    &[
                                        __cgp_log_value_0 as &dyn LogValue,
                                        &LogDisplay(__cgp_log_value_1) as &dyn LogValue,
                                    ],
                                ),
                            },
                        );
                    }
                };
            }
        }
    }

    #[test]
    fn the_listing_behaves_as_the_attribute() {
        let app = App { name: "api".to_owned() };
        let real = printed(|| Serve::serve(&app, 80));
        assert_eq!(real, " INFO server: listening on 80 port=80 name=api\n");
        assert_eq!(printed(|| generated::Serve::serve(&app, 80)), real);
    }
}
