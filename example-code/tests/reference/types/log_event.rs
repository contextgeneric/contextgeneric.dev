//! Code from `docs/reference/types/log_event.md` — `LogEvent`.

pub mod example {
    use core::fmt::Debug;

    use cgp::core::log::{LoggerWithContext, LoggerWithContextComponent};
    use cgp::prelude::*;

    fn to_line<Level: Debug>(level: Level, event: &LogEvent<'_>) -> String {
        let mut line = format!("{level:?} {}: {}", event.site.target, event.message);

        for (key, value) in event.fields.keys().iter().zip(event.fields.values()) {
            line.push_str(&format!(" {key}={value}"));
        }

        line
    }

    #[cgp_impl(new PrintEvent)]
    impl<'a, Level: Debug> LoggerWithContext<Level, LogEvent<'a>> {
        fn log_with_context(&self, level: Level, event: LogEvent<'a>) {
            println!("{}", to_line(level, &event));
        }
    }

    use cgp::core::log::{LevelInfo, LogFields, LogSite};

    #[test]
    fn a_line_has_every_part() {
        static SITE: LogSite = LogSite::new("server", module_path!(), file!(), line!());

        let line = to_line(
            LevelInfo,
            &LogEvent {
                site: &SITE,
                message: format_args!("listening"),
                fields: LogFields::new(&["port"], &[&8080u16]),
            },
        );
        assert_eq!(line, "LevelInfo server: listening port=8080");
    }
}

pub mod building_an_event {
    use cgp::core::log::{LevelInfo, LogFields, LogSite};
    use cgp::prelude::*;

    pub fn log_listening<Context>(port: u16)
    where
        Context: CanFilterLog<LevelInfo> + for<'a> CanLog<LevelInfo, LogEvent<'a>>,
    {
        static SITE: LogSite = LogSite::new("server", module_path!(), file!(), line!());
        const KEYS: [&str; 1] = ["port"];

        if Context::log_enabled(&LevelInfo, &SITE, &KEYS) {
            Context::log(
                LevelInfo,
                LogEvent {
                    site: &SITE,
                    message: format_args!("listening"),
                    fields: LogFields::new(&KEYS, &[&port]),
                },
            );
        }
    }

    use crate::reference::logging::{example::App, printed};

    #[test]
    fn the_event_reaches_the_backend() {
        assert_eq!(
            printed(|| log_listening::<App>(8080)),
            " INFO server: listening port=8080\n"
        );
    }
}
