//! `docs/reference/namespaces/cgp_namespace.md`, *Joining*: the name is a single word.

use cgp::prelude::*;

pub mod names {
    use cgp::prelude::*;

    cgp_namespace! { new AppNamespace }
}

pub struct App;

delegate_components! {
    App {
        namespace names::AppNamespace;
    }
}

fn main() {}
