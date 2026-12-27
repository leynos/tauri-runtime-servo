# One-window Tauri Servo runtime experiment

Issue #43 tests a concrete Tauri 3 runtime against the
[embedded Servo X11 baseline](servo-x11-baseline.md). This is a one-window
experiment for the Velocetty browser fixture. The terminal service remains a
separate loopback process. It does not install a privileged page bridge.

The standalone [`tauri-servo` package](../tools/tauri-servo/Cargo.toml) pins
Tauri's `tauri-v3.0.0-alpha.6` and `tauri-runtime-v3.0.0-alpha.5` packages to
workspace commit `81bfb7ca8f1a17be1e48c9b0d167c77b2137f9d3`. It uses the same
Servo fork commit `a958feef1612c08863f485c1aadf6d111b586b3c` as the #42
control. Rust 1.99.1, an independent lockfile, and a target directory inside
this worktree make the build reproducible.

Build the harness from the repository root, then pass an existing controlled
fixture URL:

```sh
RUSTFLAGS='-C link-arg=-fuse-ld=mold' \
  cargo +1.99.1 build --locked --manifest-path tools/tauri-servo/Cargo.toml
WINIT_UNIX_BACKEND=x11 \
  tools/tauri-servo/target/debug/tauri-servo-runtime-probe \
  http://127.0.0.1:8765/index.html
```

The URL must be HTTP on `127.0.0.1` with an explicit port and no credentials.
Navigation remains on that exact origin. `tauri::Builder` creates the Tauri
application; its setup callback creates one `WebviewWindow` through the custom
runtime. The runtime owns the native winit window and Servo WebView, then
returns Tauri dispatch handles for that window.

## Runtime boundary

The main thread owns Servo, the rendering context, WebView, and native window.
Tauri's thread-safe dispatchers send commands to the winit event loop. A
256-command limit gives callers an error when the queue is full. Servo wakeups
are coalesced separately. The loop waits while idle and paints only on redraw
when the surface has non-zero dimensions. Resize updates Servo's owned
rendering context; scale-factor changes update the WebView's HiDPI factor.
Close drops the WebView before Servo, the rendering context, and the native
window, breaking the delegate ownership cycle.

The supported window subset covers initial title, geometry, visibility,
resizability, decorations, and maximized state; size, focus, visibility,
minimize, title, and close dispatch; and current size, focus, scale, URL, and
visibility reads. The WebView supports same-origin navigation and reload.
Keyboard, pointer, wheel, composition, and focus delivery reuse #42's tested
`InputState` adapter. Unsupported fallible trait operations return an error
that names the operation. Unsupported builder settings fail at window creation,
and a second window is rejected.

Tauri custom protocols, page initialization scripts, and IPC are not installed
in Servo. `eval_script` is rejected because this experiment has no
document-targeted execution identity. Menus, native GTK handles, child
WebViews, multiple windows, and platform integration are outside this subset.
Requests for callbacks that would require a privileged bridge or a second
window fail during WebView creation. Tauri's `transient_for` trait passes a raw
GTK parent pointer without enough ownership information for this safe adapter
to release it. The experiment rejects the option without touching that pointer.
Calls using GTK parent handles are outside the exercised subset and require a
separate ownership contract before support.

## Replay evidence on Ibara

Tauri supplies a default Linux application data directory during setup. The
probe recognizes this default with the same dirs 7 resolver, ignores the path
and rejects custom profile locations. It converts Tauri's default RGBA icon to
a winit icon. These two setup defaults blocked the first launches.

Build the browser fixture and Node launcher following
[Velocetty's instructions](https://github.com/leynos/velocetty/blob/issue-338-servo-harness/docs/browser-terminal-fixture.md).
Use the absolute path of the executable above as the host. On a private Xvfb
display, unset WAYLAND_DISPLAY, set WINIT_UNIX_BACKEND to x11 and use
GALLIUM_DRIVER=d3d12. Run the launcher with `--replay`, then repeat with
`--replay --webgl`. The fixture bundle SHA-256 was
`815deb188dc28db75749fa298365b04922467b1cc47a7385cab55360f293566b`.

Type Shift+K and k, click B and type x. Click A, return to B, type yz, select
Split and resize to 1024 by 680. The [DOM capture](servo-tauri-runtime/dom.png)
and [WebGL capture](servo-tauri-runtime/webgl.png) show `A-79Kk` and `B-79xyz`.
Each launcher and its child exited zero after WM_DELETE_WINDOW. The harness
accepts only fixed renderer labels from the fixture console. Both panes
initially reported DOM. In the second run each also reported WebGL with no
later fallback. These are add-on observations, not GPU telemetry.

A [separate WebGL run](servo-tauri-runtime/remap.png) with faster key delivery
and an X11 unmap and remap before resizing showed `A-79KkK`. The extra K
remains unexplained. The clean run separated the keystrokes and omitted the
remap, so it cannot isolate the cause.

## Qualification boundary

Servo emitted a DRI3 warning. WSL2 and Xvfb leave native GPU presentation,
human input, full IME, DPI transitions, minimize and restore, idle resource
use, shutdown during pending work and lost surface recovery unqualified. These
replay runs provide no shell grants. Live PTY integration and the matched
Electron comparison remain open under [H-2–H-5](conformance-gates.md).
