use cgp::prelude::*;

cgp_namespace! {
    new NamespaceA {}
}

cgp_namespace! {
    new NamespaceB {}
}

pub struct App;

delegate_components! {
    App {
        namespace NamespaceA;
        namespace NamespaceB;
    }
}

fn main() {}
