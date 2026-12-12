# Contributing to `meta-magic_mount-rs`

Contributions are welcome: bug reports, fixes, features, translations, documentation,
and reviews. This guide covers the development workflow and the checks needed to
make a change ready for review. See the [English README](docs/README_en.md) for
configuration, CLI usage, and Lua API documentation.

## Before you start

Search existing issues and pull requests before opening a new one. For changes to
mount behavior, public interfaces, or project architecture, open an issue first to
agree on the problem and scope. Keep discussions respectful and focused on the
technical details.

Use the [issue templates](.github/ISSUE_TEMPLATE) when reporting bugs or requesting
features. A useful bug report includes:

- Steps to reproduce, expected behavior, and actual behavior.
- Module version or Git commit, device model, Android and kernel versions, root
  implementation, and whether SUSFS is involved.
- The affected module package and relevant configuration or Lua script.
- Verbose logs from `/data/adb/magic_mount/mm.log`. Enable **Verbose Log** in the
  WebUI, save, then reboot or reproduce the issue. Include the KernelSU bug report
  requested by the template when applicable.

## Set up the development environment

Linux is the reference environment used by CI and the example commands below.
Keep the repository's Git history available: build metadata and package filenames
use the commit count.

### Rust and Android

The workspace uses Rust nightly, selected by `rust-toolchain.toml`. The root
manifest enables unstable Cargo features and uses Cranelift for the dev profile,
so host tests and development builds need `rustc-codegen-cranelift-preview`.

```bash
rustup toolchain install nightly
rustup component add --toolchain nightly rustfmt clippy rust-src rustc-codegen-cranelift-preview
```

Host tests need a working native C toolchain for vendored Lua. Android builds also
need **Android NDK r29**. Set its location:

```bash
export ANDROID_NDK_HOME="/path/to/android-ndk-r29"
export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"
```

For ARM and x86 packages, install `cargo-ndk` and the targets you plan to build:

```bash
cargo install cargo-ndk --locked
rustup target add --toolchain nightly aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
```

RISC-V packages use the NDK toolchain directly and build the Rust standard library
with `-Z build-std=std,panic_abort`, which needs `rust-src`. The current implementation
expects the NDK's `toolchains/llvm/prebuilt/linux-x86_64` directory. This requirement
also applies to `universal` packages, which include RISC-V.

### WebUI

Install Node.js **24 or later** and the exact pnpm version declared in the
`packageManager` field of [webui/package.json](webui/package.json). From `webui/`, run:

```bash
pnpm install --frozen-lockfile
pnpm run dev
```

Development mode uses the mock API, so frontend work can be done in a browser.
The bridge also falls back to mocks when KernelSU is unavailable. Device testing
is needed to verify calls to the installed binary.

## Find the right code

The Cargo workspace contains the root `magic_mount_rs` binary and `xtask`.

| Location | Responsibility |
| --- | --- |
| `src/main.rs` | CLI parsing and command dispatch |
| `src/framework/runtime.rs` | Environment initialization, configuration, scanning, and mount sequencing |
| `src/framework/config/` | Persistent configuration, partition eligibility, and JSON API conversion |
| `src/framework/scanner.rs` | Module identities and saved scan state |
| `src/framework/extension/` | Lua script loading, header validation, and versioned APIs |
| `src/framework/mount/` | Module tree collection, Magic Mount, custom binds, mirroring, and mount bookkeeping |
| `src/platform/` | KernelSU calls, SELinux contexts, and module description updates |
| `tests/unit/` | Host tests included by their owning Rust modules |
| `xtask/` | Build orchestration and packaging |
| `module/` | Installer scripts, default configuration, and package assets |
| `webui/` | Vue frontend, shared API and stores, themes, and translations |
| `docs/` | User documentation in Chinese, English, and Russian |

Keep changes focused on the problem being addressed. Follow existing code style,
prefer small functions with clear names, and justify new dependencies.

### Rust, mounts, and Lua

Use `FxHashMap` / `FxHashSet` and `parking_lot` locks. The standard equivalents
listed in [clippy.toml](clippy.toml) are denied by Clippy.

Mount collection and mount execution are separate. Preserve module identity and
ordering rules, `.remove` / `.replace` semantics, and behavior for both `system`
and `extra_mount` content. Changes to execution must account for error handling
and the persisted unmount list: record final targets only after a staged parent
move succeeds, detach deeper paths first, and retain failed unmounts for retry.

Lua changes belong in the loader, header validator, or versioned API as appropriate.
Preserve sandbox restrictions and callback lifetimes. Cover interactions between
rules, module exclusion, and collection. For `mountpoints()`, distinguish the
module's candidate snapshot from the final merged mount result. Document public
API changes and migration requirements in all three user READMEs.

### Configuration and WebUI

Configuration changes span Rust, shared frontend types and defaults, stores, and
the mock API. Keep TOML, JSON normalization, and save payloads consistent, including
omitted-field handling and compatibility fields such as `disable_umount`.

Update both configuration pages when changing their behavior:

- `webui/src/ui/miuix/pages/config.vue`
- `webui/src/ui/md3/pages/config.vue`

Share behavior through `configStore` and the API. Keep `extra_mount` name validation
in `webui/src/lib/extraMount.ts` aligned with the backend; filesystem eligibility
remains a backend check.

Follow the existing ESLint and Prettier conventions. Add user-facing text to all
locale JSON files in `webui/src/locales/`: `en`, `ja`, `pt-BR`, `pt-PT`, `ru`, `ua`,
`zh`, and `zh-hant`. New locale JSON files are discovered automatically by
`webui/src/locales/index.ts`; follow the existing structure, including `lang.display`.

### Documentation, licenses, and generated files

Update [Chinese](docs/README.md), [English](docs/README_en.md), and
[Russian](docs/README_ru.md) documentation together when changing behavior, CLI
commands, Lua APIs, or build instructions.

New source and configuration files need the license header defined in
[licenserc.toml](licenserc.toml), unless excluded there. Markdown files are excluded.
CI checks headers with `hawkeye check`.

Commit the relevant lockfile when dependencies change: `Cargo.lock` for Rust and
`webui/pnpm-lock.yaml` for the frontend. Keep version bumps and `update/*` changes
in release work; `cargo xtask update` rewrites `update/update.json`.

Do not edit or commit generated output:

- `module/module.prop`, regenerated by `build.rs` from the manifest and Git history.
- `module/webroot/`, written directly by the frontend build.
- `module/bin/`, `output/`, and `target/`.

## Build an installable package

After installing frontend dependencies, run from the repository root:

```bash
cargo xtask build
```

The default target is `arm64`. Select a target with `cargo xtask build -t <target>`:

| Target | Included architectures | Android build API |
| --- | --- | --- |
| `arm64` | ARM64 | 30 |
| `armv7` | ARMv7 | 26 |
| `x86-64` | x86_64 | 30 |
| `riscv64` | RISC-V 64 | 35 |
| `universal` | All four | 26 for ARM/x86; 35 for RISC-V |

`xtask` builds the WebUI and architecture binaries, then packages them with
`module/`. ZIPs are written to
`output/magic_mount_rs-<version>-<Git commit count>-<arch>.zip`; the x86 suffix is
`x86_64`. Check child-process output and confirm that the expected package contains
the binaries and WebUI from your build: `xtask` does not consistently propagate
failed child-process exit statuses.

Use `cargo xtask -- --help` for task help. Package through `xtask` to inject the
correct `MODULE_ID` into the frontend; standalone frontend builds default to `test`.

## Validate your change

Run the checks relevant to the files and behavior you changed, and report the
commands and results in the PR. For bug fixes, add a regression test where practical
or provide reproducible manual verification steps. Documentation-only changes
need a check of links, commands, and consistency with the implementation.

### Rust

From the repository root:

```bash
cargo fmt --all -- --check
cargo test
cargo ndk --platform 26 -t arm64-v8a -t armeabi-v7a clippy -- -D warnings
```

The Clippy command matches Android CI and needs the NDK and both Rust targets.
Use `cargo fmt --all` to apply formatting. During development, focused checks include:

```bash
cargo test extra_mount
cargo test framework::mount
cargo test framework::extension
cargo test framework::extension::tests::api1_collects_separate_before_and_after_queues -- --exact
```

Although test files live under `tests/unit/`, they are included in the binary with
`#[path = ...]`; test names follow Rust module paths.

### Frontend and shell

From `webui/`:

```bash
pnpm run lint
pnpm run typecheck
pnpm run build
```

For shell changes, run from the repository root using CI's exclusions:

```bash
shellcheck -e SC2034 -e SC2086 -e SC2115 module/*.sh
```

### Device verification

Host tests cover configuration, scanning, Lua, collection, and path preparation.
Real tmpfs, bind, and move mounts need a rooted Android device. For mount changes,
include the tested device and root environment, module layout, relevant scripts
and configuration, expected paths, observed results, and logs. Verify failure and
soft reboot cleanup behavior when affected.

For configuration or WebUI changes, verify both MiuiX and MD3, including save/reload
and device bridge behavior. For `extra_mount`, check add/remove, duplicate
prevention, invalid-name feedback, and mounting after reboot. Configuration changes
require a reboot to affect mounts.

CLI commands initialize `Runtime` before dispatch, including `version`, `gen-config`,
and `emulated-soft-reboot`; they require the device configuration file.
`--help` is handled before initialization. Use host tests for local validation and
verify privileged CLI flows on the device.

## Write commits and open a pull request

Use the subject style established in Git history:

```text
<type>[(scope)][!]: <imperative description>
```

Subsystem prefixes such as `mount`, `lua`, `webui`, `xtask`, `module`, `blocklist`,
and `project` are common, alongside `docs`, `test`, `ci`, `build`, `style`, `fix`,
and `chore`. Use a scope when it adds context, such as `chore(deps): ...`. Use `!`
for a breaking change and explain the compatibility impact and migration in the
body. Keep subjects concise, use a lowercase prefix, and omit the final period.

Examples of the style:

```text
mount: retain failed unmount targets for retry
lua: add mountpoints() to API 2
webui: add extra_mount editor to configuration pages
docs: update Android build instructions
```

Keep commits atomic. Explain the problem, resulting behavior, and any significant
tradeoffs in the body when the subject alone is insufficient. Avoid unrelated
refactors, formatting changes, and release bookkeeping in feature or fix commits.

Target `master` and keep each PR focused on one concern. Include:

1. The problem and resulting behavior, with a before/after example where useful.
2. Related issues, using `Fixes #123` when appropriate.
3. Validation commands and results, plus device verification details when relevant.
   State which checks could not be run.
4. Compatibility impact, migration steps, and documentation updates for public changes.
5. Screenshots or recordings of both themes for visible WebUI changes.

Maintainers may request regression coverage, simplification, or a narrower scope.
Prefer follow-up commits during active review over force-pushing unless asked
otherwise. Ask for clarification in the PR if feedback is unclear.
