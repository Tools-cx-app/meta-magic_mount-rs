# Repository Guide

## Toolchain

- Use Rust nightly. The root manifest enables unstable Cargo features and uses Cranelift for the dev profile, so host tests and dev builds need `rustc-codegen-cranelift-preview`. Install `rustfmt` and `clippy` for checks, and `rust-src` for tasks using `-Z build-std`.
- Android builds require Android NDK r29. ARM/x86 builds use `cargo-ndk` and the corresponding Rust targets. RISC-V builds require `ANDROID_NDK_HOME` and use the NDK's `linux-x86_64` toolchain directly with `-Z build-std=std,panic_abort`; this also applies to `universal` packages.
- The frontend requires Node >=24. Use the pnpm version pinned in `webui/package.json` and install dependencies with `pnpm install --frozen-lockfile` in `webui/`.
- `.cargo/config.toml` defines `cargo xtask` as `cargo run --package xtask`. To pass help to xtask rather than Cargo, use `cargo xtask -- --help`.

## Project Boundaries

- The Cargo workspace contains the root `magic_mount_rs` binary and `xtask`; there is no `daemon/` package.
- `src/main.rs` parses the CLI. `src/framework/runtime.rs` initializes the environment, loads configuration and scans module identities before dispatch. With no subcommand it coordinates the privileged mount flow. The WebUI calls `show-config`, `save-config`, `modules` and `version`.
- `src/framework/mount/collect.rs` applies Lua rules and merges module contributions into the tree defined in `tree.rs`. The runtime obtains the before-bind queue before collection, writes the scan snapshot, prepares tmpfs, and runs before binds, Magic Mount, then after binds. `magic.rs` and `bind.rs` share `mirror.rs` and record mounts through `mount_list.rs`.
- `src/framework/mount/mount_list.rs` persists final mount targets to `/data/adb/magic_mount/umount.list`. The `emulated-soft-reboot` command, invoked by `module/emulated-soft-reboot.sh`, detaches deeper paths first and retains failed targets for retry. Stage mounts inside temporary trees and commit them only after the parent move succeeds.
- `src/framework/config/mod.rs` owns the on-disk configuration and partition checks. Its `api.rs` handles the WebUI payload and compatibility fields. `src/platform/` contains KernelSU calls, SELinux contexts and module description updates.
- `webui/src/lib/api.ts` invokes the installed binary through the KernelSU bridge. Its binary path comes from `MODULE_ID`, injected by `xtask`; direct frontend builds default it to `test`.
- WebUI configuration has two implementations: `webui/src/ui/miuix/pages/config.vue` and `webui/src/ui/md3/pages/config.vue`. Keep both in sync through the shared `configStore` and API; update all locale JSON files in `webui/src/locales/` when adding user-facing text (currently eight: `en`, `ja`, `pt-BR`, `pt-PT`, `ru`, `ua`, `zh`, `zh-hant`).
- `webui/src/lib/api.ts` selects `api.mock.ts` in dev mode or when the KernelSU bridge is unavailable. Keep mock behavior and shared types/defaults aligned with API changes.
- Both configuration pages edit `extra_mount` after `partitions`. Name validation is shared in `webui/src/lib/extraMount.ts`; MD3 uses the optional `ChipInput` validation callback. Keep validation aligned with `Config::extra_mount_partitions`; filesystem eligibility remains a backend check.
- `module/` is the install-package template. `xtask` combines it with architecture binaries and the WebUI into ignored `output/*.zip` artifacts.
- User documentation lives in `docs/README.md`, `docs/README_en.md` and `docs/README_ru.md`; keep behavior, CLI and build instructions aligned when changing those interfaces. `CONTRIBUTING.md` describes contribution conventions.

## Generated Side Effects

- Any root Cargo build runs `build.rs`, which regenerates ignored `module/module.prop` from `Cargo.toml` and Git history and sets the compile-time `MODULE_ID`.
- `pnpm run build` in `webui/` writes directly to ignored `module/webroot/`; it does not use a local `webui/dist/` directory.
- Do not edit or commit `module/module.prop`, `module/webroot/`, `module/bin/`, `output/`, or `target/`; they are generated/ignored.
- Keep both `Cargo.lock` and `webui/pnpm-lock.yaml` updated when their respective dependencies change.
- `cargo xtask update` rewrites `update/update.json`; use it for release bookkeeping, not ordinary feature or fix work. New source/configuration files need the license header specified in `licenserc.toml`, unless excluded there.

## Commands

- Host Rust tests: `cargo test`
- Extra mount regression tests: `cargo test extra_mount`
- Mount collection, Lua and soft reboot bookkeeping regressions: `cargo test framework::mount`, `cargo test framework::extension`
- One exact Rust test: `cargo test framework::extension::tests::api1_collects_separate_before_and_after_queues -- --exact`
- Rust formatting check: `cargo fmt --all -- --check`
- CI-equivalent Android lint: `cargo ndk --platform 26 -t arm64-v8a -t armeabi-v7a clippy -- -D warnings`
- Frontend checks, from `webui/`: `pnpm run lint`, `pnpm run typecheck`, `pnpm run build`
- Shell changes under `module/`: `shellcheck -e SC2034 -e SC2086 -e SC2115 module/*.sh` (same exclusions as CI).
- Package a target with `cargo xtask build -t <target>`; choices are `arm64` (default), `armv7`, `x86-64`, `riscv64` and `universal`. Artifacts are `output/magic_mount_rs-<version>-<Git commit count>-<arch>.zip`; the x86 artifact suffix is `x86_64`.
- Individual ARM64/x86 builds use Android API 30, ARMv7 uses 26, and RISC-V uses 35. `universal` includes all four architectures, using API 26 for ARM/x86 and 35 for RISC-V.
- `xtask` does not consistently reject failed child-process exit statuses; check build output and expected artifacts as well as its own exit code.

## Testing And Runtime Gotchas

- Files under `tests/unit/` are included into the binary with `#[path = ...]`. Test names use module paths such as `framework::config::tests::...`.
- Host tests cover parsers, scanning, configuration, and path preparation, but not real tmpfs/bind/move mounts. Mount changes need an Android root environment and explicit manual verification.
- CLI commands call `Runtime::load()` before dispatch, including `version`, `gen-config` and `emulated-soft-reboot`; a missing configuration file fails at that boundary. `--help` is handled before runtime initialization. Avoid running privileged CLI flows on the host as a substitute for tests.
- `/data/adb/magic_mount/config.toml` and `/data/adb/magic_mount/lua/` are persistent runtime inputs. Default install values differ by platform: `module/config.toml` uses `KSU`, while `module/config_apatch.toml` uses `APatch`.
- TOML stores `mountsource`, `partitions`, `extra_mount` and `umount`. `moduledir` is a fixed JSON API field, and `disable_umount` is the inverse compatibility field; when both booleans are supplied, `umount` wins. `save-config --payload` takes hex-encoded UTF-8 JSON and preserves omitted fields. Keep Rust API conversion, frontend normalization and payload serialization consistent.
- `extra_mount` defaults to `[]` and reads `<module>/<partition>/`, unlike `partitions`, which handles entries under `<module>/system/`. The root target must be an existing directory, and `/system/<partition>` must have no entry, including dangling symlinks. Names must be nonempty single components other than `.`, `..`, or `system`, with no slash or NUL. Invalid or ineligible entries are logged and skipped.
- Modules with only top-level `extra_mount` content need no `system/` directory; `disable`, `remove`, and `skip_mount` markers still apply. Configuration changes require a reboot to affect mounts. Verify add/remove, duplicate prevention, invalid-name feedback, and save/reload in both WebUI themes; actual mounting requires a rooted Android device.
- The `modules` CLI command scans current module identities and merges their mount state, mode and rules by ID from `/data/adb/magic_mount/scan.ret`. The no-argument startup path refreshes that snapshot.
- Module identities come from `module.prop`, not directory names, and contributions merge in ascending ID order with the first conflicting entry winning. Collection reads exact IDs from the installed `metainstall.sh` `BLOCKLIST` before Lua rules or content scanning; keep its literal assignment parseable by `read_blocklist`.
- Directory `.remove` takes precedence over `.replace`, hiding the directory from the final view; `.replace` or `trusted.overlay.opaque=y` replaces directory contents. Marker files themselves are excluded. Preserve these semantics for both `system` and `extra_mount` trees.
- Lua 5.5 scripts load in filename order into independent VMs. Only direct regular `.lua` files load; symlinks, subdirectories and the legacy `custom/custom.lua` are ignored. The extension core loads scripts, `header.rs` validates literal `API`/`MODULE` declarations, and `src/framework/extension/api/{v1,v2}.rs` define callbacks. The sandbox excludes filesystem/process APIs and keeps header constants read-only.
- API 1 provides optional no-argument `before()`/`after()` callbacks with `bind_mount(source, target)`. API 2 requires `MODULE` and no-argument `load()`, with `skip`, `block`, `replace` and `remove` available only during that callback. Excluded or absent modules do not execute `load()`.
- API 2 targets must be module-relative under `system` or an eligible `extra_mount` partition. `skip` clears all rules; otherwise priority is `remove > block > replace`. Apply block/replace before merging each module, then global removes before relocating partitions. Repeated replacements of the same target use the last declaration; rules-only modules need no `system/` directory.
- After callbacks run only if before binds and Magic Mount succeed; collect all after commands before executing them. Callback errors cancel that queue without rolling back completed mounts. Bind failures do not guarantee rollback of the whole batch. Missing-target binds mirror the nearest existing non-root ancestor; preserve path validation and refusal to mirror `/`.
- Rust Clippy denies standard `HashMap`/`HashSet` and standard sync locks via `clippy.toml`; use `FxHashMap`/`FxHashSet` and `parking_lot` locks.
