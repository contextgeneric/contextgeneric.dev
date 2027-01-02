//! Code from `docs/reference/errors.md`: *Compile errors*.
//!
//! The page shows one program that compiles, and quotes the message of `cargo cgp check` for each
//! mistake. Each mistake is a complete program under `tests/compile_fail/reference/`, named
//! `errors_*.rs`, whose snapshot has the message of `rustc`. The merged message under *When one
//! mistake prints many errors* comes from `diagnostics/reference/shared_missing_name.rs`.

/// ## Unmet dependencies
///
/// The page says in bold that this program compiles, because wiring is lazy. If it stops compiling,
/// the page's explanation is wrong. So it has no `check_components!`, which this crate otherwise
/// adds for each wired context.
pub mod unmet_dependencies {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }

    #[cgp_auto_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    #[cgp_impl(new GreetHello)]
    #[uses(HasName)]
    impl Greeter {
        fn greet(&self) {
            println!("Hello, {}!", self.name());
        }
    }

    #[derive(HasField)]
    pub struct Person {
        pub age: u8, // `GreetHello` needs a `name`
    }

    delegate_components! {
        Person {
            GreeterComponent: GreetHello,
        }
    }
}

/// ### What you see
///
/// The same wiring with the check that the page adds, and with a call in place of the check.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_the_fix_1.rs`
/// - `errors_the_fix_2.rs`
pub mod what_you_see {}

/// ### When the derive is missing entirely
///
/// The struct has the field, and does not derive `HasField`.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_missing_derive.rs`
pub mod missing_derive {}

/// ### When a field has another type
///
/// A field whose type differs from the one that the wiring asks for, and an owned argument of a
/// type without `Copy`.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_field_type.rs`
/// - `errors_field_by_value.rs`
pub mod field_types {}

/// ### When an abstract type is not bound
///
/// A context without the `type` statement, and one whose type misses the bound of the abstract
/// type.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_unbound_type.rs`
/// - `errors_type_without_bound.rs`
pub mod unbound_types {}

/// ### When the missing bound is an ordinary Rust trait
///
/// The same unmet `f64: Eq`, at a check and at a call.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_ordinary_bound.rs`
/// - `errors_ordinary_bound_call.rs`
pub mod ordinary_bounds {}

/// ### When two decisions disagree about a type
///
/// A provider that fixes `Scalar` to `f64`, on a context that chooses `u32`.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_pinned_type.rs`
pub mod pinned_types {}

/// ### When the provider serves another type
///
/// A provider for `Person` alone, wired on `Robot`.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_other_arguments.rs`
pub mod other_arguments {}

/// ### When the provider is a stack
///
/// The field of the inner layer is missing, and then that of the outer one.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_inner_provider.rs`
/// - `errors_outer_provider.rs`
pub mod provider_stack {}

/// ## Missing wiring
///
/// A component with a prefix, and no provider at its path.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_missing_wiring.rs`
pub mod missing_wiring {}

/// ## Mistakes in a check
///
/// A check without parameters, each mistake of the table, and a bundle that is checked as a
/// context.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_check_without_parameters.rs`
/// - `errors_check_of_no_component.rs`
/// - `errors_check_listed_twice.rs`
/// - `errors_two_check_tables.rs`
/// - `errors_checked_bundle.rs`
pub mod checks {}

/// ## Dispatch on an enum
///
/// A payload without a provider, one without the trait, an impl for `Nil`, and an enum that
/// borrows.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_variant_without_provider.rs`
/// - `errors_payload_without_trait.rs`
/// - `errors_impl_beside_dispatch.rs`
/// - `errors_borrowed_enum.rs`
pub mod dispatch {}

/// ### Conflicting entries
///
/// One key twice, and a path that covers another.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_conflicting_entries.rs`
/// - `errors_covering_path.rs`
pub mod conflicting_entries {}

/// ### Unresolved wiring names
///
/// A consumer trait as a key, a key without its import, another type of the same name, a provider
/// without `new`, and a header without its key.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_consumer_trait_as_key.rs`
/// - `errors_key_not_imported.rs`
/// - `errors_type_statement_for_another_type.rs`
/// - `errors_undeclared_provider.rs`
/// - `errors_header_without_key.rs`
pub mod unresolved_names {}

/// ### Joining more than one namespace
///
/// Two `namespace` statements in one table.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_two_namespaces.rs`
pub mod two_namespaces {}

/// ### Overriding something a namespace already binds
///
/// A bound path, a key of the parent, and the bare key of a component with a prefix.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_bound_path.rs`
/// - `errors_key_of_the_parent.rs`
/// - `errors_key_with_a_prefix.rs`
pub mod overrides {}

/// ### Registering into a namespace you do not own
///
/// Both the namespace and the component belong to `cgp`.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_foreign_registration.rs`
pub mod foreign_registration {}

/// ### A lookup that never terminates
///
/// A circle through `UseContext`, and a lookup that grows.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_lookup_cycle.rs`
/// - `errors_growing_lookup.rs`
pub mod endless_lookups {}

/// ### A generic that reaches nothing
///
/// The parameter of an entry stands in the provider alone.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_unused_generic.rs`
pub mod unused_generic {}

/// ## Rejected macro output
///
/// A misspelled import, a parameter of the impl in a signature, and an `Option` of a type without
/// a size.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_imported_type.rs`
/// - `errors_impl_generics.rs`
/// - `errors_option_of_path.rs`
pub mod rejected_output {}

/// ### A trait object that Rust refuses
///
/// An `async fn` in a dyn component, and a field that holds the provider trait.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_dyn_async.rs`
/// - `errors_dyn_provider_trait.rs`
pub mod dyn_traits {}

/// ### A type of a CGP module
///
/// A literal and a field read of a type that is not open, a name without its context, and a
/// parameter that no field uses.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_closed_module_type.rs`
/// - `errors_closed_module_field.rs`
/// - `errors_module_type_without_context.rs`
/// - `errors_unused_module_parameter.rs`
pub mod module_types {}

/// ## Using something you did not declare
///
/// Each row of the table.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_trait_without_uses.rs`
/// - `errors_inner_provider_not_imported.rs`
/// - `errors_type_not_imported.rs`
/// - `errors_requirement_not_declared.rs`
/// - `errors_raised_type_not_named.rs`
pub mod undeclared {}

/// ### Naming the wrong half of a component
///
/// A consumer trait in the header of a provider.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_consumer_trait_in_header.rs`
pub mod wrong_half {}

/// ### A provider impl written without its macro
///
/// A plain `impl` of the provider trait.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_impl_without_macro.rs`
pub mod impl_without_macro {}

/// ## Extensible data
///
/// A field that is set twice, and a builder step before the one that it needs.
///
/// Rejected snippets, as trybuild fixtures in `tests/compile_fail/reference/`:
///
/// - `errors_field_set_twice.rs`
/// - `errors_step_out_of_order.rs`
pub mod extensible_data {}
