//! `docs/reference/namespaces/cgp_namespace.md`, *Joining*: the statement takes no arguments.

use cgp::prelude::*;

cgp_namespace! { <T> new ListNamespace<T> }

pub struct App;

delegate_components! {
    App {
        namespace ListNamespace<u8>;
    }
}

fn main() {}
