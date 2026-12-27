# Explore one embedded Servo terminal on X11

Status: approved and in progress. Tracks #40, #42 and roadmap 1.2.1. Read
docs/stock-servo.md and docs/conformance-gates.md first.

## Scope and decision

The stock #41 failure persists. Test the fork as a reversible experiment
without qualifying stock Servo or closing the native or human gates. Keep
Electron available. WSL2, Xvfb and uncertain hardware acceleration must be
labelled preliminary. No changes to production dependencies or IPC grants.

## Milestones

- Pin the tested leynos/servo revision, Rust 1.99.1 and feature selection in
  an isolated example with a lockfile. Compare the design's Tauri 3 alpha.6
  sources and Copse's Tauri 2 approach. Use Servo's minimal winit example for
  the event loop and window surface. Do not substitute Tauri 2.
- Build with Cargo locked. Present one loopback fixture in a native window
  on a disposable X11 display. Record build duration, peak memory, disk, idle
  usage, driver and viewport. Verify paint, resize, real key input and window
  closure. Exercise the existing Velocetty browser fixture from #452.
- If the baseline works, explore #43 in a separate worktree with a one-window
  Tauri 3 adapter. Keep terminal data on the existing local service. Test
  session switching, geometry, typed bytes and teardown against #452. Never
  expose a privileged host to remote content.

## Validation and recovery

Run the locked example tests, make check-fmt, lint, test, test-ui,
test-workflow-contracts, markdownlint, nixie and spelling. Preserve failing
traces in expiring scratch. Keep each PR draft until its evidence is complete.
Stop on unusable DOM input, an incompatible public API requiring a new fork, or
any new trust boundary. Report the smallest reproducer. Recover by stopping
owned child processes, leaving the disposable display and reverting the
experimental branch. Do not change system graphics settings.

## Progress

- [x] Isolate shifted input and test reversible patches on two Servo releases.
- [x] Add the pinned isolated embedding manifest, native event loop and input
  forwarding, with a loopback-only URL guard.
- [x] Build and measure the isolated embedding against the #452 replay:
  paint, `A-79Kk`, resize and normal close passed in Xvfb.
- [x] Exercise native pane switching and split rendering: the resized
  [capture](../servo-x11-baseline/switch.png) shows `A-79Kk` and `B-79xyz`; the
  child exited zero after close.
- [x] Assess Tauri 3 integration and record remaining gates.

## Decision log

- Use a standalone Cargo workspace under `tools/servo-embed` so the Servo
  graph uses stable Rust 1.99.1 without changing the repository's nightly
  Polonius graph. Pin the tested fork revision in the manifest and lockfile.
- Forward `winit` keyboard, mouse, wheel and committed or active IME text to
  the WebView. Do not translate `Ime::Disabled` to `ImeEvent::Dismissed`: on
  X11, the former can acknowledge a non-IME context immediately after focus and
  could blur the terminal textarea.
- Keep the #42 proof to one loopback page and one native window. Assess the
  Tauri runtime adapter in the separate #43 branch after this launch works.
- Export `is_fixture_url(&Url)` so the standalone launcher and #43 adapter
  apply one loopback policy. Keep its checks separate for readable evidence and
  a CodeScene score of 10.

## Risks

- Git resolution and compilation of the pinned Servo graph are expensive.
  Record duration, peak memory and output size. Use the worktree's own
  `target/` directory and retain logs in expiring scratch.

## Verification plan

- Verify actual terminal paint, shifted and unshifted input, geometry after
  resize and normal close in Xvfb. Record the software driver and mark this
  evidence preliminary under the conformance gates.

## Surprises & discoveries

- Cargo fetched the full Servo Git history and expanded a large checkout
  before lockfile generation completed. The locked build then contended with a
  separate Servo shell build on this host. The reproducibility record must
  distinguish dependency acquisition from compilation time.
- Cargo printed a parser error for Servo's intentionally invalid
  `python/tidy/tests/lints-configuration/no-workspace/Cargo.toml` fixture while
  fetching the Git source. Lockfile generation still exited zero and pinned the
  requested revision; the embed manifest does not include it.
- Servo's `WebView::resize` already resizes its rendering context. A second
  direct `WindowRenderingContext::resize` call was removed before building.
- The first close request aborted during Servo teardown because the WebView
  retained its delegate `Rc<AppState>`. Taking and dropping the WebView on
  `CloseRequested`, then spinning Servo, broke that ownership cycle. The second
  replay exited zero. Field order now drops WebView before Servo, rendering
  context and native window.

## Conformance basis

The #42 branch establishes an experimental stage P engine candidate only. The
[baseline record](../servo-x11-baseline.md) identifies the exact fork,
toolchain, fixture, driver, viewport and command. WSL2/Xvfb evidence remains
preliminary and does not satisfy the native GPU or human-observed gates.

## Outcomes & retrospective

The pinned standalone embedder painted the #452 terminal, delivered real
shifted and unshifted keys, switched panes, rendered split output, resized the
window and closed with status zero. Six unit tests and two doctests passed. The
[baseline record](../servo-x11-baseline.md)
contains exact fixture hashes, captures, build cost and driver observations.
Standalone unit tests and the ordered local gates passed: `make check-fmt`,
`make lint`, `make test`, `make test-ui`, `make test-workflow-contracts`,
`make markdownlint`, `make nixie` and `make spelling`. The native GPU and
human-observed gates remain open; the [#43 adapter](../servo-tauri-runtime.md)
now launches both renderers with separate per-pane observations. A remap trial
showed an extra key.

## Preflight findings

The two [downstream changes](https://github.com/leynos/servo/pull/2) descend
from Servo main at `1de54d6d`. Use the fork revision
`a958feef1612c08863f485c1aadf6d111b586b3c` for the experiment. The platform
keypress change applies to embedded WebViews. The terminal flag changes
servoshell only. The embedder must itself forward keyboard events, including
modifiers, and focus the active WebView.

Both Tauri tags, `tauri-v3.0.0-alpha.6` and `tauri-runtime-v3.0.0-alpha.5`,
resolve to `81bfb7ca8f1a17be1e48c9b0d167c77b2137f9d3`. The earlier design
reference uses runtime alpha.4. Pin the workspace as a unit. Do not assume
equivalent package suffixes or a working shared dependency graph.

Review
[Copse's embedder](https://github.com/copse-dev/tauri-runtime-servo/blob/main/src/servo/embedder.rs)
for surface lifetime, delegate and input handling. Its Tauri 2 and Servo 0.5
types cannot establish the Tauri 3 baseline. Start with the
[Servo example](https://github.com/leynos/servo/blob/a958feef1612c08863f485c1aadf6d111b586b3c/components/servo/examples/winit_minimal.rs)
for wake, redraw, resize and present. Add keyboard delivery explicitly. The
example's wheel path alone cannot exercise a terminal.
