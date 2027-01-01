//! Code from `docs/concepts/runtime-choice.md` — *Choosing a provider at runtime*.

/// ## One type for each choice
pub mod one_type_for_each_choice {
    use cgp::prelude::*;

    #[cgp_component(Notifier)]
    #[use_type(HasErrorType.Error)]
    pub trait CanNotify {
        fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
    }

    #[cgp_impl(new NotifyByEmail)]
    #[handle_error]
    impl Notifier {
        fn notify(
            &self,
            #[implicit] smtp_relay: &str,
            recipient: &str,
            message: &str,
        ) -> Result<String, Error> {
            if !recipient.contains('@') {
                return Err(raise_error!("`{recipient}` is not an email address"));
            }

            Ok(format!("email via {smtp_relay} to {recipient}: {message}"))
        }
    }

    #[cgp_impl(new NotifyBySlack)]
    #[handle_error]
    impl Notifier {
        fn notify(
            &self,
            #[implicit] slack_channel: &str,
            recipient: &str,
            message: &str,
        ) -> Result<String, Error> {
            Ok(format!(
                "slack in {slack_channel} to @{recipient}: {message}"
            ))
        }
    }

    use cgp_error_anyhow::UseAnyhowError;

    #[derive(HasField)]
    pub struct EmailApp {
        pub smtp_relay: String,
    }

    delegate_components! {
        EmailApp {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            NotifierComponent: NotifyByEmail,
        }
    }

    #[derive(HasField)]
    pub struct SlackApp {
        pub slack_channel: String,
    }

    delegate_components! {
        SlackApp {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            NotifierComponent: NotifyBySlack,
        }
    }

    #[cgp_fn]
    #[uses(CanNotify)]
    #[use_type(HasErrorType.Error)]
    pub fn announce_release(&self, recipient: &str, version: &str) -> Result<String, Error> {
        self.notify(recipient, &format!("version {version} is out"))
    }

    #[test]
    fn each_context_has_its_channel() {
        let email = EmailApp {
            smtp_relay: "smtp.example.com".to_owned(),
        };
        let slack = SlackApp {
            slack_channel: "#ops".to_owned(),
        };

        assert_eq!(
            email.announce_release("ada@example.com", "2").unwrap(),
            "email via smtp.example.com to ada@example.com: version 2 is out"
        );
        assert_eq!(
            slack.announce_release("ada", "2").unwrap(),
            "slack in #ops to @ada: version 2 is out"
        );
    }
}

/// ## One type for every choice, and the sections after it
pub mod one_type_for_every_choice {
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_component(Notifier)]
    #[derive_dyn]
    #[use_type(HasErrorType.Error)]
    pub trait CanNotify {
        fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
    }

    #[cgp_impl(new NotifyByEmail)]
    #[handle_error]
    impl Notifier {
        fn notify(
            &self,
            #[implicit] smtp_relay: &str,
            recipient: &str,
            message: &str,
        ) -> Result<String, Error> {
            if !recipient.contains('@') {
                return Err(raise_error!("`{recipient}` is not an email address"));
            }

            Ok(format!("email via {smtp_relay} to {recipient}: {message}"))
        }
    }

    #[cgp_impl(new NotifyBySlack)]
    #[handle_error]
    impl Notifier {
        fn notify(
            &self,
            #[implicit] slack_channel: &str,
            recipient: &str,
            message: &str,
        ) -> Result<String, Error> {
            Ok(format!(
                "slack in {slack_channel} to @{recipient}: {message}"
            ))
        }
    }

    use std::sync::Arc;

    use cgp::core::component::{AsDyn, UseDyn};

    #[derive(HasField)]
    pub struct App {
        pub smtp_relay: String,
        pub slack_channel: String,
        pub notifier: Arc<dyn DynNotifier<App> + Send + Sync>,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            NotifierComponent: UseDyn<Symbol!("notifier")>,
        }
    }

    pub fn notifier_from_config(kind: &str) -> Option<Arc<dyn DynNotifier<App> + Send + Sync>> {
        match kind {
            "email" => Some(Arc::new(AsDyn::<NotifyByEmail>::new())),
            "slack" => Some(Arc::new(AsDyn::<NotifyBySlack>::new())),
            _ => None,
        }
    }

    #[cgp_fn]
    #[uses(CanNotify)]
    #[use_type(HasErrorType.Error)]
    pub fn announce_release(&self, recipient: &str, version: &str) -> Result<String, Error> {
        self.notify(recipient, &format!("version {version} is out"))
    }

    use std::sync::Mutex;

    #[derive(Default)]
    pub struct RecordingNotifier {
        pub sent: Mutex<Vec<String>>,
    }

    impl<Context: HasErrorType> DynNotifier<Context> for RecordingNotifier {
        fn notify(
            &self,
            _context: &Context,
            recipient: &str,
            message: &str,
        ) -> Result<String, Context::Error> {
            self.sent
                .lock()
                .unwrap()
                .push(format!("{recipient}: {message}"));

            Ok("recorded".to_owned())
        }
    }

    check_components! {
        App {
            NotifierComponent,
        }
    }

    check_components! {
        #[check_trait(CheckSelectableNotifiers)]
        #[check_providers(NotifyByEmail, NotifyBySlack)]
        App {
            NotifierComponent,
        }
    }

    fn app(notifier: Arc<dyn DynNotifier<App> + Send + Sync>) -> App {
        App {
            smtp_relay: "smtp.example.com".to_owned(),
            slack_channel: "#ops".to_owned(),
            notifier,
        }
    }

    #[test]
    fn the_field_decides_the_provider() {
        let mut app = app(notifier_from_config("email").unwrap());
        assert!(
            app.announce_release("ada@example.com", "2")
                .unwrap()
                .starts_with("email via")
        );
        assert!(app.announce_release("ada", "2").is_err());

        app.notifier = notifier_from_config("slack").unwrap();
        assert!(
            app.announce_release("ada", "2")
                .unwrap()
                .starts_with("slack in #ops")
        );
        assert!(notifier_from_config("pager").is_none());
    }

    #[test]
    fn a_test_reads_what_was_sent() {
        let notifier = Arc::new(RecordingNotifier::default());
        app(notifier.clone()).announce_release("ada", "2").unwrap();

        assert_eq!(*notifier.sent.lock().unwrap(), ["ada: version 2 is out"]);
    }
}
