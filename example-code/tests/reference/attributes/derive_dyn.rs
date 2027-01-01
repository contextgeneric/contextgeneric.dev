//! Code from `docs/reference/runtime-choice/derive_dyn.md`.

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

pub mod example {
    use super::*;

    #[cgp_component(Greeter)]
    #[derive_dyn]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetCasually)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) -> String {
            format!("Hi, {name}!")
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub name: String,
        pub greeter: Box<dyn DynGreeter<App>>,
    }

    delegate_components! {
        App {
            GreeterComponent: UseDyn<Symbol!("greeter")>,
        }
    }

    check_components! { App { GreeterComponent } }

    #[test]
    fn the_stored_provider_greets() {
        let app = App {
            name: "Ada".to_owned(),
            greeter: Box::new(AsDyn::<GreetCasually>::new()),
        };

        assert_eq!(app.greet(), "Hi, Ada!");
    }
}

pub mod a_name_for_the_trait {
    use super::*;

    #[cgp_component(Announcer)]
    #[derive_dyn(AnnouncerObject)]
    pub trait CanAnnounce {
        fn announce(&self, news: &str) -> String;
    }

    pub type Stored<App> = Box<dyn AnnouncerObject<App>>;
}

pub mod components_with_parameters {
    use super::*;

    pub struct Usd;
    pub struct Eur;

    #[cgp_component(PriceFormatter)]
    #[derive_dyn]
    pub trait CanFormatPrice<Currency> {
        fn format_price(&self, cents: u64) -> String;
    }

    #[derive(HasField)]
    pub struct App {
        pub usd_formatter: Box<dyn DynPriceFormatter<App, Usd>>,
        pub eur_formatter: Box<dyn DynPriceFormatter<App, Eur>>,
    }

    delegate_components! {
        App {
            open PriceFormatterComponent;

            @PriceFormatterComponent.Usd: UseDyn<Symbol!("usd_formatter")>,
            @PriceFormatterComponent.Eur: UseDyn<Symbol!("eur_formatter")>,
        }
    }

    check_components! { App { PriceFormatterComponent: [Usd, Eur] } }

    // A lifetime parameter, which the page shows as the type of a field alone.
    #[cgp_component(Labeler)]
    #[derive_dyn]
    pub trait CanLabel<'a> {
        fn label(&self, text: &'a str) -> &'a str;
    }

    #[derive(HasField)]
    pub struct Labels {
        pub labeler: Box<dyn for<'a> DynLabeler<'a, Labels>>,
    }

    delegate_components! { Labels { LabelerComponent: UseDyn<Symbol!("labeler")> } }

    pub fn use_label(app: &Labels, text: &str) -> usize {
        app.label(text).len()
    }
}

pub mod associated_types {
    use super::*;

    #[cgp_component(TemplateRenderer)]
    #[derive_dyn]
    pub trait CanRenderTemplate {
        type Output;

        fn render(&self, template: &str) -> Self::Output;
    }

    #[derive(HasField)]
    pub struct App {
        pub renderer: Box<dyn DynTemplateRenderer<App, Output = String>>,
    }

    delegate_components! { App { TemplateRendererComponent: UseDyn<Symbol!("renderer")> } }
    check_components! { App { TemplateRendererComponent } }
}

pub mod async_methods {
    use super::*;

    #[cgp_component(Fetcher)]
    #[async_trait::async_trait]
    #[derive_dyn]
    #[extend(Sync)]
    pub trait CanFetch {
        async fn fetch(&self, url: &str) -> String;
    }

    #[derive(HasField)]
    pub struct App {
        pub fetcher: Box<dyn DynFetcher<App> + Send + Sync>,
    }

    delegate_components! {
        App {
            FetcherComponent: UseDyn<Symbol!("fetcher")>,
        }
    }

    check_components! { App { FetcherComponent } }

    // The page names the two attributes of a provider, and does not show one.
    #[cgp_impl(new FetchNothing)]
    #[async_trait::async_trait]
    #[uses(Sync)]
    impl Fetcher {
        async fn fetch(&self, url: &str) -> String {
            format!("nothing at {url}")
        }
    }

    #[tokio::test]
    async fn a_dyn_value_can_be_awaited() {
        let app = App { fetcher: Box::new(AsDyn::<FetchNothing>::new()) };
        assert_eq!(app.fetch("/").await, "nothing at /");
    }
}

/// The page names this form of the attribute in one sentence.
pub mod async_methods_without_send {
    use super::*;

    #[cgp_component(Fetcher)]
    #[async_trait::async_trait(?Send)]
    #[derive_dyn]
    pub trait CanFetch {
        async fn fetch(&self, url: &str) -> String;
    }

    #[cgp_impl(new FetchNothing)]
    #[async_trait::async_trait(?Send)]
    impl Fetcher {
        async fn fetch(&self, url: &str) -> String {
            format!("nothing at {url}")
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub fetcher: std::rc::Rc<dyn DynFetcher<App>>,
    }

    delegate_components! { App { FetcherComponent: UseDyn<Symbol!("fetcher")> } }

    #[tokio::test]
    async fn the_context_is_not_sync() {
        let app = App { fetcher: std::rc::Rc::new(AsDyn::<FetchNothing>::new()) };
        assert_eq!(app.fetch("/").await, "nothing at /");
    }
}

pub mod a_type_of_your_own {
    use std::sync::{Arc, Mutex};

    use crate::reference::runtime_choice::example::{App, CanNotify, DynNotifier};

    #[derive(Default)]
    pub struct RecordingNotifier {
        pub sent: Mutex<Vec<String>>,
    }

    impl DynNotifier<App> for RecordingNotifier {
        fn notify(
            &self,
            _context: &App,
            recipient: &str,
            message: &str,
        ) -> Result<String, anyhow::Error> {
            self.sent.lock().unwrap().push(format!("{recipient}: {message}"));
            Ok("recorded".to_owned())
        }
    }

    #[test]
    fn a_test_reads_what_was_sent() {
        let recorder = Arc::new(RecordingNotifier::default());

        let app = App {
            smtp_relay: String::new(),
            slack_channel: String::new(),
            notifier: recorder.clone(),
        };

        app.notify("ada", "deployed").unwrap();

        assert_eq!(*recorder.sent.lock().unwrap(), ["ada: deployed"]);
    }
}
