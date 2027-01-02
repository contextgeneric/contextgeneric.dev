//! Code from `docs/reference/runtime-choice/index.md`, the page of the group.

use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

pub mod example {
    use super::*;

    #[cgp_component(Notifier)]
    #[derive_dyn]
    #[use_type(HasErrorType.Error)]
    pub trait CanNotify {
        fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
    }

    // The page describes the two providers and does not show them.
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
    #[use_type(HasErrorType.Error)]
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

    pub fn app(kind: &str) -> App {
        App {
            smtp_relay: "smtp.example.com".to_owned(),
            slack_channel: "#ops".to_owned(),
            notifier: notifier_from_config(kind).unwrap(),
        }
    }

    // Property: the configured name decides the provider behind the one call.
    #[test]
    fn the_name_decides_the_provider() {
        assert_eq!(
            app("email").notify("ada@example.com", "deployed").unwrap(),
            "email via smtp.example.com to ada@example.com: deployed"
        );
        assert_eq!(
            app("slack").notify("ada", "deployed").unwrap(),
            "slack in #ops to @ada: deployed"
        );
        assert!(notifier_from_config("pager").is_none());
    }
}

pub mod rules_for_the_group {
    use super::example::*;
    use super::*;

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
}
