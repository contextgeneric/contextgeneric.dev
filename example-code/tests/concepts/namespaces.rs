//! Code from `docs/concepts/namespaces.md` — *Namespaces*.

/// The two tables at the top of the page.
pub mod repeated_tables {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_component(Farewell)]
    pub trait CanSayFarewell {
        fn say_farewell(&self) -> String;
    }

    #[cgp_component(Announcer)]
    pub trait CanAnnounce {
        fn announce(&self) -> String;
    }

    // The page names these providers and does not show them.
    #[cgp_impl(new GreetLoudly)]
    impl Greeter {
        fn greet(&self) -> String {
            "HELLO!".to_owned()
        }
    }

    #[cgp_impl(new GreetQuietly)]
    impl Greeter {
        fn greet(&self) -> String {
            "hello".to_owned()
        }
    }

    #[cgp_impl(new SayGoodbye)]
    impl Farewell {
        fn say_farewell(&self) -> String {
            "Goodbye!".to_owned()
        }
    }

    #[cgp_impl(new AnnounceNews)]
    impl Announcer {
        fn announce(&self) -> String {
            "news".to_owned()
        }
    }

    pub struct App;

    pub struct TestApp;

    delegate_components! {
        App {
            GreeterComponent: GreetLoudly,
            FarewellComponent: SayGoodbye,
            AnnouncerComponent: AnnounceNews,
        }
    }

    delegate_components! {
        TestApp {
            GreeterComponent: GreetQuietly,
            FarewellComponent: SayGoodbye,
            AnnouncerComponent: AnnounceNews,
        }
    }

    check_components! {
        App {
            [GreeterComponent, FarewellComponent, AnnouncerComponent],
        }
    }

    check_components! {
        TestApp {
            [GreeterComponent, FarewellComponent, AnnouncerComponent],
        }
    }
}

/// ## A table that contexts join, and the sections that use it
pub mod a_table_that_contexts_join {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_component(Farewell)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanSayFarewell {
        fn say_farewell(&self) -> String;
    }

    #[cgp_component(Announcer)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanAnnounce {
        fn announce(&self) -> String;
    }

    // The page names these providers and does not show them.
    #[cgp_impl(new GreetLoudly)]
    impl Greeter {
        fn greet(&self) -> String {
            "HELLO!".to_owned()
        }
    }

    #[cgp_impl(new GreetQuietly)]
    impl Greeter {
        fn greet(&self) -> String {
            "hello".to_owned()
        }
    }

    #[cgp_impl(new SayGoodbye)]
    impl Farewell {
        fn say_farewell(&self) -> String {
            "Goodbye!".to_owned()
        }
    }

    #[cgp_impl(new AnnounceNews)]
    impl Announcer {
        fn announce(&self) -> String {
            "news".to_owned()
        }
    }

    cgp_namespace! {
        new AppDefaults: DefaultNamespace {
            @app.FarewellComponent: SayGoodbye,
            @app.AnnouncerComponent: AnnounceNews,
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace AppDefaults;

            @app.GreeterComponent: GreetLoudly,
        }
    }

    pub struct TestApp;

    delegate_components! {
        TestApp {
            namespace AppDefaults;

            @app.GreeterComponent: GreetQuietly,
        }
    }

    cgp_namespace! {
        new ProductionDefaults: AppDefaults {
            @app.GreeterComponent: GreetLoudly,
        }
    }

    cgp_namespace! {
        new TestDefaults: AppDefaults {
            @app.GreeterComponent: GreetQuietly,
        }
    }

    // The page describes these two and does not show them.
    delegate_components! {
        new AppComponents {
            GreeterComponent: GreetQuietly,
            FarewellComponent: SayGoodbye,
            AnnouncerComponent: AnnounceNews,
        }
    }

    pub struct ProductionApp;

    delegate_components! {
        ProductionApp {
            namespace ProductionDefaults;
        }
    }

    pub struct SmallApp;

    delegate_components! {
        SmallApp {
            namespace DefaultNamespace;

            @app: AppComponents,
        }
    }

    check_components! {
        App {
            [GreeterComponent, FarewellComponent, AnnouncerComponent],
        }
    }

    check_components! {
        TestApp {
            [GreeterComponent, FarewellComponent, AnnouncerComponent],
        }
    }

    check_components! {
        ProductionApp {
            [GreeterComponent, FarewellComponent, AnnouncerComponent],
        }
    }

    check_components! {
        SmallApp {
            [GreeterComponent, FarewellComponent, AnnouncerComponent],
        }
    }

    #[test]
    fn the_contexts_differ_in_one_entry() {
        assert_eq!(
            (App.greet(), TestApp.greet()),
            ("HELLO!".to_owned(), "hello".to_owned())
        );
        assert_eq!(App.say_farewell(), TestApp.say_farewell());
        assert_eq!(ProductionApp.greet(), "HELLO!");
        assert_eq!(SmallApp.announce(), "news");
    }
}

/// ## One entry for a whole path: an entry for each type
pub mod an_entry_for_each_type {
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanShow<Value> {
        fn show(&self, value: &Value) -> String;
    }

    pub struct ReportApp;

    delegate_components! {
        ReportApp {
            namespace DefaultNamespace;

            @app.ShowerComponent.String: ShowText,
            @app.ShowerComponent.u64: ShowNumber,
        }
    }

    // The page names these providers and does not show them.
    #[cgp_impl(new ShowText)]
    impl Shower<String> {
        fn show(&self, value: &String) -> String {
            value.clone()
        }
    }

    #[cgp_impl(new ShowNumber)]
    impl Shower<u64> {
        fn show(&self, value: &u64) -> String {
            value.to_string()
        }
    }

    #[cgp_component(Formatter)]
    pub trait CanFormat<Value> {
        fn format(&self, value: &Value) -> String;
    }

    #[cgp_impl(new FormatText)]
    impl Formatter<String> {
        fn format(&self, value: &String) -> String {
            value.clone()
        }
    }

    #[cgp_impl(new FormatNumber)]
    impl Formatter<u64> {
        fn format(&self, value: &u64) -> String {
            value.to_string()
        }
    }

    pub struct Encoder;

    delegate_components! {
        Encoder {
            open FormatterComponent;

            @FormatterComponent.String: FormatText,
            @FormatterComponent.u64: FormatNumber,
        }
    }

    check_components! {
        ReportApp {
            ShowerComponent: [String, u64],
        }
    }

    check_components! {
        Encoder {
            FormatterComponent: [String, u64],
        }
    }

    #[test]
    fn each_type_has_its_provider() {
        assert_eq!(ReportApp.show(&5), "5");
        assert_eq!(Encoder.format(&"text".to_owned()), "text");
    }
}
