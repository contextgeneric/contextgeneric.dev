//! Compile-fail checks for the snippets the docs pages deliberately reject.
//!
//! Each fixture under `tests/compile_fail/` is a complete program the compiler must refuse, carrying
//! the rejected snippet with its elided bodies filled in so the intended error is the only thing
//! wrong with it. `trybuild` compiles each one and compares its output against the sibling `.stderr`
//! file; a fixture that has started compiling is the regression this guards against.
//!
//! Re-bless the `.stderr` files after a toolchain or `cgp` bump with
//! `TRYBUILD=overwrite cargo test --test compile_fail_tests`.

/// The snippets that `cgp` 0.9.0 accepts, whose pages still call them rejected. A path named here
/// takes precedence over the pattern in the test. Remove the line, and the fixture, with the page's
/// revision.
const ACCEPTED_NOW: &[&str] = &[
    "reference/attributes/use_provider_common_mistakes_comma_list.rs", // waits for its page
    "reference/components/handler_common_mistakes_bundle_on_a_plain_computer.rs", // waits for its page
    "reference/components/producer_common_mistakes_bundle_on_a_plain_producer.rs", // waits for its page
    "reference/macros/cgp_auto_dispatch_common_mistakes_associated_type.rs", // waits for its page
    "reference/macros/cgp_auto_dispatch_common_mistakes_generic_method.rs", // waits for its page
    "reference/macros/cgp_auto_dispatch_common_mistakes_hand_impl_on_extensible_enum.rs", // waits for its page
    "reference/macros/cgp_auto_dispatch_common_mistakes_shared_method_name.rs", // waits for its page
    "reference/macros/cgp_type_common_mistakes_type_shadows_bound.rs", // waits for its page
    "reference/providers/promote_try_computer_common_mistakes_hand_written_base.rs", // waits for its page
    "reference/types/mref_common_mistakes_qualified_path.rs", // waits for its page
];

#[test]
fn rejected_snippets_do_not_compile() {
    // Needed only while `cgp` comes from Git, as the script says.
    // SAFETY: this is the only test of the binary, so no other thread reads the environment.
    unsafe {
        std::env::set_var(
            "RUSTC_WRAPPER",
            concat!(env!("CARGO_MANIFEST_DIR"), "/registry_paths.sh"),
        );
    }

    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/compile_fail/**/*.rs");
    for path in ACCEPTED_NOW {
        cases.pass(format!("tests/compile_fail/{path}"));
    }
}
