//! `docs/reference/namespaces/cgp_namespace.md`, *Errors*: a table joins one namespace.

use cgp::prelude::*;

cgp_namespace! { new WebNamespace }

cgp_namespace! { new ShopNamespace }

pub struct App;

delegate_components! {
    App {
        namespace WebNamespace;
        namespace ShopNamespace;
    }
}

fn main() {}
