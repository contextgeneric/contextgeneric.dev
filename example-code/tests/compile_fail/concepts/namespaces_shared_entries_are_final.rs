//! *Namespaces*, under *Shared entries are final*: a context adds an entry for a path that its
//! namespace has already.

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

#[cgp_impl(new SayNothing)]
impl Farewell {
    fn say_farewell(&self) -> String {
        String::new()
    }
}

cgp_namespace! {
    new AppDefaults: DefaultNamespace {
        @app.FarewellComponent: SayGoodbye,
        @app.AnnouncerComponent: AnnounceNews,
    }
}

pub struct SilentApp;

delegate_components! {
    SilentApp {
        namespace AppDefaults;

        @app.GreeterComponent: GreetQuietly,
        @app.FarewellComponent: SayNothing,
    }
}

fn main() {}
