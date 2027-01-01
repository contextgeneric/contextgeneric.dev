//! *Choosing a provider at runtime*, under *What the compiler still checks*: the context lacks the
//! field that one of the providers needs, and the second check names it.

use std::sync::Arc;

use cgp::core::component::UseDyn;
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
    #[check_trait(CheckSelectableNotifiers)]
    #[check_providers(NotifyByEmail, NotifyBySlack)]
    App {
        NotifierComponent,
    }
}

fn main() {}
