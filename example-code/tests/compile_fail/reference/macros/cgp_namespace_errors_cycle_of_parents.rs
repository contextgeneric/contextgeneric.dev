//! `docs/reference/namespaces/cgp_namespace.md`, *Errors*: each of the two inherits the other.

use cgp::prelude::*;

cgp_namespace! { new WebNamespace: ShopNamespace }

cgp_namespace! { new ShopNamespace: WebNamespace }

fn main() {}
