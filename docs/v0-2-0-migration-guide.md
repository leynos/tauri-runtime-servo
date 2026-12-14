# Migration guide: v0.1.0 to v0.2.0

## Who should read this

Contributors who built the project with the Cranelift backend or set
`RUSTFLAGS` by hand. The release removes Cranelift, drops the Polonius flag,
and denies warnings again in CI and coverage builds. Library callers of the
crate see no change.

## Impact at a glance

| Priority           | Area                     | What to do                                                           |
| ------------------ | ------------------------ | -------------------------------------------------------------------- |
| Required           | `make install-cranelift` | Stop calling it. Run `make install-build-tools` instead.             |
| Required           | Installer option         | Stop passing `--cranelift-only` to `scripts/install-build-tools.sh`. |
| Required           | Local toolchain          | Remove `rustc-codegen-cranelift-preview` from local setups.          |
| Required if called | Custom `RUSTFLAGS`       | Drop `-Zpolonius=next` and add the flags you need.                   |
| Review if enabled  | CI and coverage          | Expect `-D warnings` to apply again.                                 |

_Table 1: Obligations when moving from v0.1.0 to v0.2.0._

## 1. Replace the Cranelift installer

### Before: installer

```sh
make install-cranelift
scripts/install-build-tools.sh --cranelift-only
```

### After: installer

```sh
make install-build-tools
```

`make install-build-tools` now installs the pinned toolchain and the `mold`
linker only. The installer takes no arguments.

## 2. Remove the Cranelift component

Remove `rustc-codegen-cranelift-preview` from any local toolchain setup. The
`check-build-tools` script no longer exempts that component in coverage mode,
and `rust-toolchain.toml` no longer lists it.

## 3. Drop the Polonius flag

The Polonius alpha analysis is the default on the pinned nightly, so
`-Zpolonius=next` is no longer needed. A build that assigns `RUSTFLAGS`
replaces the flags in `.cargo/config.toml`, so it must now state its own flags.

### Before: hand-set flags

```sh
RUSTFLAGS="-Zpolonius=next -Zthreads=8" cargo build
```

### After: hand-set flags

```sh
RUSTFLAGS="-Zthreads=8" cargo build
```

## 4. Expect warnings to fail CI and coverage

CI and coverage builds apply `-D warnings` again. A warning that the build
tolerated now fails the run.

## What does not need to change

The public API, the pinned toolchain, the `mold` linker setup, and the
development flags in `.cargo/config.toml` (apart from the removed Polonius
flag) are unchanged.

## Migration checklist

- [ ] Stop calling `make install-cranelift`.
- [ ] Stop passing `--cranelift-only` to the installer.
- [ ] Remove `rustc-codegen-cranelift-preview` from local toolchains.
- [ ] Remove `-Zpolonius=next` from any hand-set `RUSTFLAGS`.
- [ ] Fix any warning that now fails CI or coverage.

## Common errors and fixes

- **Error:** `make: *** No rule to make target 'install-cranelift'.  Stop.`
  - **Fix:** Run `make install-build-tools`.
- **Error:** `build-tools: usage: scripts/install-build-tools.sh`
  - **Fix:** Call the installer with no arguments.

See the
[addendum on the Cranelift exclusion](adrs/adr-0002-toolchain-scope-for-the-engine-graph.md#addendum-cranelift-is-not-part-of-the-build-standard)
for the rationale.
