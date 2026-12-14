# Polonius borrow-checker policy

This project uses the Polonius alpha borrow-checking analysis, the default on
the dated nightly pinned in `rust-toolchain.toml` (nightly-2026-08-06 and
later), so no flag selects it. Polonius accepts borrow-returning control-flow
patterns that non-lexical lifetimes (NLL) reject, allowing internal APIs to
model borrowing directly.

## Compiler contract

Every Cargo command, rust-analyzer included, uses Polonius by default on the
pinned nightly, with no flag needed; only an explicit `-Zpolonius=off`, such as
the comparison run below, selects the old checker. An inherited `RUSTFLAGS`
value still overrides the build flags in `.cargo/config.toml`, so every recipe
and workflow step that sets `RUSTFLAGS` states the flags it needs: development
recipes restate `-D warnings` and the build-standard flags, and coverage states
`-D warnings` and the `lld` link flag. Release builds use the same pinned
nightly.

Source builds performed outside this repository, including registry installs,
do not inherit its toolchain or Cargo configuration. If this crate later ships
Polonius-only source through a registry, its installation instructions must
name the pinned nightly (or a later one), or direct users to pre-built
artefacts.

## Borrow-centric design

- Prefer lookup and get-or-create APIs that return references.
- Clone keys only on insertion, not on successful lookup.
- Build owned error context only in the failure branch where it escapes.
- Reserve ids and indexes for persistent or cross-boundary identity, not as
  substitutes for references.
- Remember that Polonius changes lifetime analysis, not aliasing: simultaneous
  mutable borrows, borrows across suspension points, lock-guard lifetimes, and
  thread boundaries remain real constraints.

## Audit tags

Use one of these greppable tags when a borrow-sensitive design needs its
classification preserved:

- `POLONIUS(case-3)` marks code verified to require the Polonius analysis.
- `POLONIUS-CANDIDATE(pattern)` marks an NLL workaround awaiting a verified
  borrow-centric rewrite.
- `POLONIUS-REFUSED(constraint)` records why an owned form remains necessary,
  such as `aliasing`, `suspension-point`, `lock-boundary`, or `id-is-data`.

Record verified sites below so later reviews start from evidence rather than
re-running the same analysis.

| Site     | Classification            | Verified nightly     | Notes                                             |
| -------- | ------------------------- | -------------------- | ------------------------------------------------- |
| None yet | Initial generated project | `nightly-2026-11-19` | Add rows as borrow-sensitive APIs are introduced. |

## Verification

For each borrow-sensitive change, first run the supported configuration:

```sh
make typecheck
make test
```

Then classify the changed form under plain NLL by overriding the checked-in
flag deliberately:

```sh
RUSTFLAGS="-Zthreads=8 -Zpolonius=off" cargo check --all-targets --all-features
```

A borrow error in this run at the site you changed establishes that the changed
form genuinely requires Polonius; it does not make the supported build invalid.
An error at a site you did not touch is not automatically unrelated: a changed
early return can make the old checker report a conflict at a later insertion.
Compare the same run on the unchanged code, or isolate the changed form, before
classifying the diagnostic. Run the complete behavioural suite under the normal
configuration.
