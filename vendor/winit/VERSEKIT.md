# winit 0.30.13, changed for VerseKit

The crate as published on crates.io (licence: `LICENSE`, Apache-2.0), used through
`[patch.crates-io]` in the workspace. The `docs` folder (pictures of the documentation) and the
packaging files of the download are left out.

## Why

`MonitorHandle::size()` and `name()` on Windows unwrapped the answer of `GetMonitorInfoW`. A
monitor can be gone between `current_monitor()` and that call (the display wakes up, a cable is
pulled), and the program ended with OS error 1461. egui-winit asks for the size in every frame.
Upstream: rust-windowing/winit#3102, no release with a fix.

## What is changed

- `src/platform_impl/windows/monitor.rs`: the last rectangle of each handle is kept. `size()` and
  `position()` answer with it when Windows gives none (else with the one asked for last), `name()`
  answers `None`, `native_identifier()` an empty string.
- `src/platform/windows.rs`, `src/platform_impl/windows/mod.rs`: two hidden functions for the test
  `crates/versekit-ui/tests/monitor_gone.rs`.
- `Cargo.toml`: a comment at the line of the authors, so that `tools/privacy_scan.py` leaves their
  published addresses alone.

Left as they were: a gone monitor reports a scale factor of 1; a monitor that was never read
answers with the rectangle of another one.

Not changed: the `unwrap` in exclusive fullscreen (`window.rs`), which egui does not use.

## Advisories

`cargo deny check advisories` does not match this copy: a crate from a path is not looked up in
RustSec (tried with `ttf-parser`, which has an advisory: found from crates.io, silent as a path
crate). Look winit up by hand before each release:

    cargo deny fetch
    ls ~/.cargo/advisory-dbs/*/crates/winit

No such folder means no advisory for winit. None as of 2026-12-23.

## When to remove

When egui takes a winit release that no longer unwraps there: drop `vendor/winit`, the
`[patch.crates-io]` entry and the test.
