//! Code from `docs/reference/components/can_log_with_context.md` — `CanLogWithContext`.

pub mod example {
    use core::cell::RefCell;
    use core::fmt::Debug;

    use cgp::core::log::{EnableLog, LoggerWithContext, LoggerWithContextComponent};
    use cgp::prelude::*;

    use crate::reference::logging::example::Serve;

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

            @cgp.core.log.logger: RecordLog,
            @cgp.core.log.filter: EnableLog,
        }
    }

    #[test]
    fn serving_is_logged() {
        let app = TestApp::default();
        app.serve(8080);

        assert_eq!(
            *app.log_lines.borrow(),
            ["LevelDebug opening the socket", "LevelInfo listening"]
        );
    }
}
