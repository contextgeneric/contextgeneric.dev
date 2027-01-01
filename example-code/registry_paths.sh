#!/bin/sh
# A compiler wrapper for the compile-fail checks, needed only while `cgp` comes from Git. trybuild
# shortens the path of a crate from crates.io to `$CARGO`, and leaves a Git checkout's path as it is,
# with the machine's home directory in it. This wrapper gives a crate from a checkout the path that
# it will have as a crate from crates.io, so the `.stderr` files do not depend on the machine.
case "$CARGO_MANIFEST_DIR" in
*/git/checkouts/*)
    registry="/registry/src/index.crates.io-0000000000000000"
    exec "$@" --remap-path-prefix="$CARGO_MANIFEST_DIR=$registry/$CARGO_PKG_NAME-$CARGO_PKG_VERSION"
    ;;
*) exec "$@" ;;
esac
