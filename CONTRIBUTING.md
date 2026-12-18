# Contributing to g3-ui

[AGENTS.md](AGENTS.md) holds the conventions (component rules, Dioxus patterns,
styling, releases) for people and coding agents alike. This file covers the
day-to-day commands.

## Setup

- Rust 1.88+ (`rust-toolchain.toml`), the `wasm32-unknown-unknown` target, and
  [`just`](https://github.com/casey/just).
- `dx` from the same Dioxus fork the manifests patch in:

  ```powershell
  cargo install --git https://github.com/Gateway3B/dioxus --branch main dioxus-cli --locked
  ```

- `just setup` installs the lefthook commit hooks.

The manifests' `[patch.crates-io]` blocks name the remote forks. To build
against sibling checkouts of Dioxus, `dioxus-icons` or `g3-route-transitions`,
override those entries with `path = ...` patches in a `.cargo/config.toml`
outside this repository (a config patch wins over a manifest patch), and keep
the resulting `Cargo.lock` out of commits.

## Checks

```powershell
just pre-push
```

That runs formatting, clippy, the Rust and doc tests, the script tests and the
spell check. `just ci` adds cargo-deny and a package check.

With the playground running, the real-browser regressions run under
Playwright:

```powershell
npm ci --prefix playground
npx --prefix playground playwright install chromium
just browser-test
```

[docs/testing.md](docs/testing.md) has the runtime matrix and the Android checks.

## Playground

The gallery at [g3ui.g3tech.net](https://g3ui.g3tech.net/) is built from
`playground/`.

```powershell
cd playground
dx serve
```

To type-check it without a dev server:

```powershell
cargo check --manifest-path playground/Cargo.toml
```

To regenerate the transition showcase media while the playground runs on port
8080 (the tour pauses between animations so each one is readable):

```powershell
npm ci --prefix playground
just record-transitions
```

## Product reel

[The G3 Stack](showreel/README.md) is a regeneratable 68-second showcase of
the playground and a live app across phone, tablet and desktop sizes.
`just showreel --capture` refreshes the footage and renders it.

## Deployment

Pushes to `main` publish the playground image to
`ghcr.io/g3techhq/g3-ui-playground`. [deploy/README.md](deploy/README.md)
covers running it.

## Releases

Every user-visible change goes under `## [Unreleased]` in
[CHANGELOG.md](CHANGELOG.md) in the same commit. Releases publish from the
`publish-crate.yml` workflow; never run `cargo publish` by hand.
