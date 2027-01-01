//! Code from `docs/reference/runtime-choice/as_dyn.md`.

use std::sync::Arc;

use cgp::core::component::AsDyn;
use cgp::prelude::*;

use crate::reference::runtime_choice::example::{
    App, DynNotifier, Notifier, NotifierComponent, NotifyByEmail,
};

pub mod example {
    use super::*;

    #[test]
    fn a_provider_becomes_a_value() {
        let notifier: Arc<dyn DynNotifier<App> + Send + Sync> =
            Arc::new(AsDyn::<NotifyByEmail>::new());
    }
}

pub mod forms {
    use super::*;

    // `new` is a `const fn`, and `Default` gives the same value.
    pub const EMAIL: AsDyn<NotifyByEmail> = AsDyn::new();

    // The page names this higher-order provider and does not show it.
    #[cgp_impl(new NotifyTwice<Inner>)]
    #[use_provider(Inner: Notifier)]
    #[use_type(HasErrorType.Error)]
    impl<Inner> Notifier {
        fn notify(&self, recipient: &str, message: &str) -> Result<String, Error> {
            Inner::notify(self, recipient, message)?;
            Inner::notify(self, recipient, message)
        }
    }

    #[test]
    fn default_and_higher_order() {
        let _: AsDyn<NotifyByEmail> = Default::default();
        let _: Box<dyn DynNotifier<App>> = Box::new(AsDyn::<NotifyTwice<NotifyByEmail>>::new());
    }
}
