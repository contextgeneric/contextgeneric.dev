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
        Ok(format!("slack in {slack_channel} to @{recipient}: {message}"))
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
            self.sent.lock().unwrap().push(format!("{recipient}: {message}"));

            Ok("recorded".to_owned())
        }
    }

    #[test]
    fn announces_the_version() -> anyhow::Result<()> {
        let recorder = Arc::new(RecordingNotifier::default());
        let app = App {
            smtp_relay: String::new(),
            notifier: recorder.clone(),
        };

        app.announce_release("ada", "1.4")?;

        assert_eq!(*recorder.sent.lock().unwrap(), ["ada: version 1.4 is out"]);

        Ok(())
    }
}

// `docs/tutorials/configuration-file.md`, under *Check every channel*: `App` lacks the field that
// `NotifyBySlack` reads. The explanation is at the end, so that the line numbers match a reader's
// file.
