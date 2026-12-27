# Embedded Servo X11 baseline

The experimental [`servo-embed` manifest](../tools/servo-embed/Cargo.toml) pins
the downstream Servo fork at `a958feef1612c08863f485c1aadf6d111b586b3c`. It
builds a single native `winit` window and one embedded Servo WebView. The
example accepts exactly one HTTP fixture URL on `127.0.0.1` with an explicit
port. It does not install an application bridge or grant the page native
capabilities. Navigation outside the fixture origin is denied. The terminal
service remains outside this process. The pure `is_fixture_url` predicate is
exported for the #43 adapter to apply the same URL policy.

This probe uses Rust 1.99.1 and its own lockfile and target directory. Run it
from the repository root with an existing loopback fixture:

```sh
RUSTFLAGS='-C link-arg=-fuse-ld=mold' \
  cargo +1.99.1 build --locked --manifest-path tools/servo-embed/Cargo.toml
WINIT_UNIX_BACKEND=x11 \
  tools/servo-embed/target/debug/servo-terminal-embed-probe \
  http://127.0.0.1:8765/index.html
```

The window forwards native keyboard, mouse, wheel and IME events to the focused
WebView. The key conversion follows Servo's desktop-shell mapping for Space,
terminal navigation keys and F1–F12; it lives in one module that the #43
adapter can reuse. Servo's event-loop waker schedules work through `winit`.
Frame notifications request redraw, which paints and presents the surface.
Window resize calls `WebView::resize`, which updates its rendering context;
close exits the loop.

## Evidence and limits

The controlled fixture is Velocetty #452 at
`00e6b0cfec9c8f9befa6f66e407143daa1591bda`. The copied `host.mjs` has SHA-256
`5eeb497d465af7f0b7753e703dedceca473002ad00c315108b1ca785a3731d61`; the served
`entry.js` has SHA-256
`2bab4d95105f0045fbb4167b763b6a4c44b914f432472910f1ad91d5102b5f71`. The final
probe executable has SHA-256
`4683699badd5960027ef44f3ed503c2796b79e05d623765d04381bf2603429a0`. The
launcher started the loopback HTTP server, passed its URL to the probe, and
waited for the window to close. The private Xvfb display used a 1440×1000×24
screen with `WINIT_UNIX_BACKEND=x11` and `GALLIUM_DRIVER=d3d12`.

| Check                 | Result   | Evidence                                                                        |
| --------------------- | -------- | ------------------------------------------------------------------------------- |
| Locked build          | Pass     | Rust 1.99.1; incremental builds 2m43s and 2m08s                                 |
| Initial paint         | Pass     | [Initial window](servo-x11-baseline/initial.png)                                |
| Real keyboard input   | Pass     | `Shift+K`, `k` gave `A-79Kk` in [capture](servo-x11-baseline/typed-resized.png) |
| Pane switch and split | Pass     | B, x, A, B, yz, Split in [capture](servo-x11-baseline/switch.png)               |
| Resize                | Pass     | X11 geometry 800×600 → 1024×680 in captures                                     |
| Close                 | Pass     | `WM_DELETE_WINDOW`; child and launcher exit 0 in three final replays            |
| Driver and resources  | Measured | D3D12 GL report; idle RSS 293,336 KiB                                           |

The URL-policy repair rebuilt in 11m18s under severe host I/O contention. The
replay after that repair passed the same pane-switch and close checks.

The first cold build compiled the dependency graph for 48m43s before probe
source errors stopped it. After local API repairs, the locked incremental build
succeeded in 2m43s; trimming two unused direct dependencies then rebuilt in
2m08s. During the cold attempt, `/usr/bin/time -v` reported 4,550,432 KiB
maximum RSS for one process; a 5-second child-tree sampler starting partway
through the run saw a 5.80 GB maximum. The final `target/` occupied 4.0 GB
before tests and the debug executable was 501 MiB. These are observations on a
heavily contended WSL2 host, not a clean-build benchmark.

The separate pane-switch replay used real pointer clicks and typed input. After
`B` → `x`, `A`, `B` → `y z`, and `Split`, the resized capture visibly contains
`A-79Kk` and `B-79xyz` side by side. The probe again exited zero after
`WM_DELETE_WINDOW`.

`glxinfo -B` reported `D3D12 (NVIDIA Quadro P2200)` and `Accelerated: yes` on
the Xvfb display. Servo also emitted a DRI3/EGL warning about obtaining a
device. This does not establish which renderer presented the captured frames.
The run remains preliminary and cannot qualify a native GPU or a human-observed
gate in the [conformance criteria](conformance-gates.md).

## Validation

The standalone crate passed six unit tests and two doctests with the locked
graph. Run the crate checks with stable Rust and the worktree-local target:

```sh
RUSTFLAGS='-C link-arg=-fuse-ld=mold' \
  cargo +1.99.1 test --locked --offline -j 6 \
  --manifest-path tools/servo-embed/Cargo.toml
cargo +1.99.1 fmt --manifest-path tools/servo-embed/Cargo.toml -- --check
```

The repository gates passed in this order: `make check-fmt`, `make lint`,
`make test`, `make test-ui`, `make test-workflow-contracts`,
`make markdownlint`, `make nixie` and `make spelling`.
