# Contributing to emend

## Reporting a bug

Open an issue with the emend version, the Rust version, the target, the
call you made and what came back: the error text, or what the output
holds that you did not expect.

Never attach a private workbook. Reduce the problem to a workbook that
can be public, or describe it by entry names, byte counts and the error
text.

## What the directories are

`specs/` holds a numbered spec for every change: the decision behind it
and how it is accepted. `records/` holds the measurements the README
cites, with the logs that produced them.

## Building and testing

The crate builds and passes its tests with Rust 1.89 and later
(`records/logs/m9p1-p1/README.md`). The repository's own gate and
tools use the pinned 1.98.1.

The toolchain is pinned in `rust-toolchain.toml`, and every change is
built and tested for the host and for the static target that file names,
since the core is meant to be embedded in small, static binaries
(`records/toolchain-2026-09-15.md`). The gate, `scripts/check.sh`, runs
every step, both targets included:

```sh
# the toolchain and the targets: records/toolchain-2026-09-15.md
cargo build --workspace --all-targets
cargo test --workspace
cargo test --workspace --target i686-unknown-linux-musl
cargo test -p emend --all-features
cargo test -p emend --all-features --target i686-unknown-linux-musl
scripts/check.sh
```

## Pull requests

Bug reports are welcome. A pull request follows an issue in which the
change was agreed. It passes `scripts/check.sh` and adds no dependency
to the core.

## Licence

A contribution is offered under the crate's two licences, MIT or
Apache-2.0, at the user's option.
