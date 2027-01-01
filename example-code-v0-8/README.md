# Website example code on `cgp` 0.8.0

This crate compiles the site's snippets that stay on `cgp` 0.8.0, while
[`example-code`](../example-code/README.md) checks the rest against the release the site documents.
**It is not part of the website**, and it follows every convention of `example-code`: one file per
page, one module per heading, and compile-fail fixtures under `tests/compile_fail/` with `.stderr`
snapshots.

Run it from this directory:

```sh
cargo test              # the full check, compile-fail snapshots included
cargo test --no-run     # the fast check: everything compiles, nothing runs
```

CI runs the same suite with the compile-fail snapshots skipped
(`cargo test -- --skip rejected_snippets_do_not_compile`), in a job of its own.

## What belongs here

A snippet belongs here in one of two cases. Everything else stays in `example-code`:

- **It uses a project on `cgp` 0.8.0.** `cgp-serde` 0.3.0 and Hypershell 0.2.0 implement the traits
  of that release, and the compiler treats the traits of `cgp` 0.9.0 as different ones. When such a
  project moves to a newer `cgp`, its snippets move to `example-code`.
- **It is from a blog post about `cgp` 0.8.0.** A published post is not revised, so its code stays
  on the release that it describes.

| Page | Coverage |
|---|---|
| `blog/2026-11-18-v0.8.0-release.md` | complete: `tests/blog/v0_8_0_release.rs` checks each wiring stage, the default-binding alternatives, and the migrated configuration, and the deliberate missing-field error is a compile-fail fixture |
| `blog/2026-11-29-incoherent-rust-today.md` | complete for the CGP code the post keeps on stable Rust: `tests/blog/incoherent_rust_today.rs` checks each desugaring by heading, the arena deserializer against `cgp-serde`, and the Hypershell program against `hypershell`; the four sections that use the `Name` component need nightly's `const_type_name`, so they and the struct-binding type error are in [`example-code-nightly`](../example-code-nightly/README.md) |
| `docs/projects/cgp-serde/guides/debugging-wiring.md` | the four failing programs alone, as compile-fail fixtures under `tests/compile_fail/cgp_serde/`: a missing byte-vector entry, a missing iterator-reference entry, absent JSON error wiring, and a fixed-size array key that the macro parser rejects; the page quotes the output of `cargo cgp check`, which a `.stderr` file does not hold |

The pins in [`Cargo.toml`](Cargo.toml) stay as they are at a `cgp` release. After a change to
[`rust-toolchain.toml`](rust-toolchain.toml), re-bless the snapshots:

```sh
TRYBUILD=overwrite cargo test --test compile_fail_tests
```
