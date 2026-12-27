# Documentation contents

[Documentation contents](contents.md) is the index for the generated project's
documentation set.

## Project guides

- [User guide](users-guide.md) explains how to use the generated project and
  its public build and test commands.
- [Developer guide](developers-guide.md) explains the local workflow and
  implementation tooling for contributors.
- [Repository layout](repository-layout.md) explains the generated project's
  top-level files, directories, and ownership boundaries.
- [Documentation style guide](documentation-style-guide.md) defines the
  spelling, structure, Markdown, Architecture Decision Record (ADR), Request
  for Comments (RFC), and roadmap conventions used by this documentation set.
- [Migration guide: v0.1.0 to v0.2.0](v0-2-0-migration-guide.md) lists the
  tooling changes a contributor must make when moving to the next minor release.
- [Polonius borrow-checker policy](polonius.md) records the nightly compiler
  contract, borrow-centric design rules, and audit tags used by this project.

## Architecture

- [Terms of reference](terms-of-reference.md) identifies the users, the
  desktop workflows that matter to them, and the evidence needed to choose a
  host for Velocetty.
- [Project context](context.md) defines the terms shared by the application,
  desktop runtime, and engine.
- [Tauri Servo runtime design](tauri-runtime-servo-design.md) describes the
  proposed desktop runtime, the integration boundaries between Tauri and Servo,
  and the criteria for claiming platform support.
- [Conformance gates](conformance-gates.md) define the acceptance criteria,
  gate identifiers, and evidence modes for every claim in the design.
- [ADR 0001: Desktop-service transport](adrs/adr-0001-desktop-service-transport.md)
  compares the native bridge with two transports that need fewer patches.
- [ADR 0002: Toolchain scope for the engine graph](adrs/adr-0002-toolchain-scope-for-the-engine-graph.md)
  proposes how the workspace compiler flags relate to the Servo build.
- [Design review](design-review.md) records the evidence, risks, and conditions
  for proceeding with the prototype.
- [Stock Servo experiment](stock-servo.md) records the first input blocker.
- [Embedded Servo X11 baseline](servo-x11-baseline.md) records the pinned native
  WebView probe and its preliminary terminal fixture evidence.
- [One-window Tauri Servo runtime experiment](servo-tauri-runtime.md) records
  the custom runtime subset, its restricted origin, and its qualification
  boundary.
- [Delivery roadmap](roadmap.md) sequences the work from the first terminal
  fixture to qualification on each supported desktop target.

## Rust reference material

- [Reliable testing in Rust via dependency injection](reliable-testing-in-rust-via-dependency-injection.md)
  explains how to keep tests deterministic by injecting environment, clock,
  filesystem, and other external dependencies.
- [Rust doctest Don't Repeat Yourself guide](rust-doctest-dry-guide.md)
  explains how to write maintainable, executable Rust documentation examples.
- [Rust testing with `rstest` fixtures](rust-testing-with-rstest-fixtures.md)
  explains fixture-based, parameterized, and asynchronous testing with `rstest`.

## Engineering practice

- [Complexity antipatterns and refactoring strategies](complexity-antipatterns-and-refactoring-strategies.md)
  explains cognitive complexity, the bumpy-road antipattern, and refactoring
  approaches for maintainable code.
- [Scripting standards](scripting-standards.md) explains the preferred Python
  scripting stack, command execution patterns, and test expectations for helper
  scripts.
