//! `docs/tutorials/configuration-file.md`
//!
//! The page builds one `src/main.rs` in steps, so each module below is that file as it stands at
//! the end of the heading it names, assembled from the page's blocks. Each `main` is the page's,
//! compiled but not run, since it reads a file. The tests compare the lines with the output that
//! the page quotes. The program without the field is
//! `tests/compile_fail/tutorials/configuration_file_missing_field.rs`.

/// *Write the two channels*.
mod write_the_two_channels {
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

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

    #[cgp_fn]
    #[uses(CanNotify)]
    #[use_type(HasErrorType.Error)]
    pub fn announce_release(&self, recipient: &str, version: &str) -> Result<String, Error> {
        self.notify(recipient, &format!("version {version} is out"))
    }

    #[derive(HasField)]
    pub struct App {
        pub smtp_relay: String,
        pub slack_channel: String,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            NotifierComponent: NotifyByEmail,
        }
    }

    fn main() -> anyhow::Result<()> {
        let recipient = std::env::args().nth(1).unwrap_or_default();

        let app = App {
            smtp_relay: "smtp.example.com".to_owned(),
            slack_channel: "#ops".to_owned(),
        };

        println!("{}", app.announce_release(&recipient, "1.4")?);

        Ok(())
    }

    #[test]
    fn the_program_sends_by_email() {
        let app = App {
            smtp_relay: "smtp.example.com".to_owned(),
            slack_channel: "#ops".to_owned(),
        };

        assert_eq!(
            app.announce_release("ada@example.com", "1.4").unwrap(),
            "email via smtp.example.com to ada@example.com: version 1.4 is out",
        );
        assert_eq!(
            app.announce_release("ada", "1.4").unwrap_err().to_string(),
            "`ada` is not an email address",
        );
    }
}

/// *Read the file*.
mod read_the_file {
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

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

    #[cgp_fn]
    #[uses(CanNotify)]
    #[use_type(HasErrorType.Error)]
    pub fn announce_release(&self, recipient: &str, version: &str) -> Result<String, Error> {
        self.notify(recipient, &format!("version {version} is out"))
    }

    #[derive(HasField)]
    pub struct App {
        pub smtp_relay: String,
        pub slack_channel: String,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            NotifierComponent: NotifyByEmail,
        }
    }

    #[derive(serde::Deserialize)]
    pub struct Config {
        pub notifier: String,
        pub smtp_relay: String,
        pub slack_channel: String,
    }

    fn main() -> anyhow::Result<()> {
        let recipient = std::env::args().nth(1).unwrap_or_default();
        let config: Config = toml::from_str(&std::fs::read_to_string("notify.toml")?)?;

        let app = App {
            smtp_relay: config.smtp_relay,
            slack_channel: config.slack_channel,
        };

        println!("{}", app.announce_release(&recipient, "1.4")?);

        Ok(())
    }

    const NOTIFY_TOML: &str = r##"notifier = "slack"
smtp_relay = "smtp.example.com"
slack_channel = "#ops"
    "##;

    #[test]
    fn the_file_does_not_choose_yet() {
        let config: Config = toml::from_str(NOTIFY_TOML).unwrap();
        assert_eq!(config.notifier, "slack");

        let app = App {
            smtp_relay: config.smtp_relay,
            slack_channel: config.slack_channel,
        };

        assert_eq!(
            app.announce_release("ada@example.com", "1.4").unwrap(),
            "email via smtp.example.com to ada@example.com: version 1.4 is out",
        );
    }
}

/// *Let the file choose*.
mod let_the_file_choose {
    use std::sync::Arc;

    use cgp::core::component::{AsDyn, UseDyn};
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

    #[cgp_fn]
    #[uses(CanNotify)]
    #[use_type(HasErrorType.Error)]
    pub fn announce_release(&self, recipient: &str, version: &str) -> Result<String, Error> {
        self.notify(recipient, &format!("version {version} is out"))
    }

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

    pub fn notifier_from_config(
        kind: &str,
    ) -> anyhow::Result<Arc<dyn DynNotifier<App> + Send + Sync>> {
        match kind {
            "email" => Ok(Arc::new(AsDyn::<NotifyByEmail>::new())),
            "slack" => Ok(Arc::new(AsDyn::<NotifyBySlack>::new())),
            _ => anyhow::bail!("unknown notifier {kind:?}"),
        }
    }

    #[derive(serde::Deserialize)]
    pub struct Config {
        pub notifier: String,
        pub smtp_relay: String,
        pub slack_channel: String,
    }

    fn main() -> anyhow::Result<()> {
        let recipient = std::env::args().nth(1).unwrap_or_default();
        let config: Config = toml::from_str(&std::fs::read_to_string("notify.toml")?)?;

        let app = App {
            smtp_relay: config.smtp_relay,
            slack_channel: config.slack_channel,
            notifier: notifier_from_config(&config.notifier)?,
        };

        println!("{}", app.announce_release(&recipient, "1.4")?);

        Ok(())
    }

    const NOTIFY_TOML: &str = r##"notifier = "slack"
smtp_relay = "smtp.example.com"
slack_channel = "#ops"
    "##;

    #[test]
    fn the_file_chooses() {
        let app = |file: &str| {
            let config: Config = toml::from_str(file).unwrap();

            App {
                smtp_relay: config.smtp_relay,
                slack_channel: config.slack_channel,
                notifier: notifier_from_config(&config.notifier).unwrap(),
            }
        };

        assert_eq!(
            app(NOTIFY_TOML).announce_release("ada", "1.4").unwrap(),
            "slack in #ops to @ada: version 1.4 is out",
        );

        let email = NOTIFY_TOML.replace("\"slack\"", "\"email\"");
        assert_eq!(
            app(&email)
                .announce_release("ada@example.com", "1.4")
                .unwrap(),
            "email via smtp.example.com to ada@example.com: version 1.4 is out",
        );
        assert!(notifier_from_config("pager").is_err());
    }
}

/// *Record what was sent*.
mod record_what_was_sent {
    use std::sync::Arc;

    use cgp::core::component::{AsDyn, UseDyn};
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

    #[cgp_fn]
    #[uses(CanNotify)]
    #[use_type(HasErrorType.Error)]
    pub fn announce_release(&self, recipient: &str, version: &str) -> Result<String, Error> {
        self.notify(recipient, &format!("version {version} is out"))
    }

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

    pub fn notifier_from_config(
        kind: &str,
    ) -> anyhow::Result<Arc<dyn DynNotifier<App> + Send + Sync>> {
        match kind {
            "email" => Ok(Arc::new(AsDyn::<NotifyByEmail>::new())),
            "slack" => Ok(Arc::new(AsDyn::<NotifyBySlack>::new())),
            _ => anyhow::bail!("unknown notifier {kind:?}"),
        }
    }

    #[derive(serde::Deserialize)]
    pub struct Config {
        pub notifier: String,
        pub smtp_relay: String,
        pub slack_channel: String,
    }

    fn main() -> anyhow::Result<()> {
        let recipient = std::env::args().nth(1).unwrap_or_default();
        let config: Config = toml::from_str(&std::fs::read_to_string("notify.toml")?)?;

        let app = App {
            smtp_relay: config.smtp_relay,
            slack_channel: config.slack_channel,
            notifier: notifier_from_config(&config.notifier)?,
        };

        println!("{}", app.announce_release(&recipient, "1.4")?);

        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use std::sync::Mutex;

        use super::*;

        #[derive(Default)]
        struct RecordingNotifier {
            sent: Mutex<Vec<String>>,
        }

        impl DynNotifier<App> for RecordingNotifier {
            fn notify(&self, _app: &App, recipient: &str, message: &str) -> anyhow::Result<String> {
                self.sent
                    .lock()
                    .unwrap()
                    .push(format!("{recipient}: {message}"));

                Ok("recorded".to_owned())
            }
        }

        #[test]
        fn announces_the_version() -> anyhow::Result<()> {
            let recorder = Arc::new(RecordingNotifier::default());
            let app = App {
                smtp_relay: String::new(),
                slack_channel: String::new(),
                notifier: recorder.clone(),
            };

            app.announce_release("ada", "1.4")?;

            assert_eq!(*recorder.sent.lock().unwrap(), ["ada: version 1.4 is out"]);

            Ok(())
        }
    }
}

/// *Check every channel*.
mod check_every_channel {
    use std::sync::Arc;

    use cgp::core::component::{AsDyn, UseDyn};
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

    #[cgp_fn]
    #[uses(CanNotify)]
    #[use_type(HasErrorType.Error)]
    pub fn announce_release(&self, recipient: &str, version: &str) -> Result<String, Error> {
        self.notify(recipient, &format!("version {version} is out"))
    }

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

    check_components! {
        App {
            NotifierComponent,
        }
    }

    check_components! {
        #[check_trait(CheckChannels)]
        #[check_providers(NotifyByEmail, NotifyBySlack)]
        App {
            NotifierComponent,
        }
    }

    pub fn notifier_from_config(
        kind: &str,
    ) -> anyhow::Result<Arc<dyn DynNotifier<App> + Send + Sync>> {
        match kind {
            "email" => Ok(Arc::new(AsDyn::<NotifyByEmail>::new())),
            "slack" => Ok(Arc::new(AsDyn::<NotifyBySlack>::new())),
            _ => anyhow::bail!("unknown notifier {kind:?}"),
        }
    }

    #[derive(serde::Deserialize)]
    pub struct Config {
        pub notifier: String,
        pub smtp_relay: String,
        pub slack_channel: String,
    }

    fn main() -> anyhow::Result<()> {
        let recipient = std::env::args().nth(1).unwrap_or_default();
        let config: Config = toml::from_str(&std::fs::read_to_string("notify.toml")?)?;

        let app = App {
            smtp_relay: config.smtp_relay,
            slack_channel: config.slack_channel,
            notifier: notifier_from_config(&config.notifier)?,
        };

        println!("{}", app.announce_release(&recipient, "1.4")?);

        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use std::sync::Mutex;

        use super::*;

        #[derive(Default)]
        struct RecordingNotifier {
            sent: Mutex<Vec<String>>,
        }

        impl DynNotifier<App> for RecordingNotifier {
            fn notify(&self, _app: &App, recipient: &str, message: &str) -> anyhow::Result<String> {
                self.sent
                    .lock()
                    .unwrap()
                    .push(format!("{recipient}: {message}"));

                Ok("recorded".to_owned())
            }
        }

        #[test]
        fn announces_the_version() -> anyhow::Result<()> {
            let recorder = Arc::new(RecordingNotifier::default());
            let app = App {
                smtp_relay: String::new(),
                slack_channel: String::new(),
                notifier: recorder.clone(),
            };

            app.announce_release("ada", "1.4")?;

            assert_eq!(*recorder.sent.lock().unwrap(), ["ada: version 1.4 is out"]);

            Ok(())
        }
    }
}
