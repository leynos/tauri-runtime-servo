# Test terminal viability before building the Tauri adapter

Status: BLOCKED on shifted input. Both versions approved. The first milestone
of tracker #40 is issue #41.

## Purpose and contract

Determine whether stock Servo 0.8.0 and 0.9.0 can display an interactive
xterm.js 6 terminal. Follow [roadmap 1.1.1](../roadmap.md) and
[engine gates P-2 to P-4](../conformance-gates.md). The result is an engine
experiment. No privileged bridge, application shell, production dependency
change or new Rust runtime belongs here. Keep Electron available.

## Implementation and verification plan

- Prepare a loopback-only harness under `tools/stock-servo`. Use a bounded
  set of assets from Velocetty's existing 5.3 and 6.0 dependency trees. Test
  unknown asset rejection and the renderer matrix before implementation. Keep
  the 5.3 Canvas control separate from 6.0 DOM and optional WebGL2.
- Keep 0.8.0 as the roadmap control. Compare the same fixture on 0.9.0
  and record engine-specific results without changing production pins.
- Exercise stock Servo against fixed input and the browser-only Velocetty
  fixture. Observe cells, input, focus, text metrics, visibility, resize, and
  synchronized updates. Compare screenshots and parser results separately.
  Retain exact commands and observed discrepancies. Do not count an unavailable
  test or a fallback as a pass. Use Bun tests and a browser control.
- Run `make check-fmt`, `make lint`, `make test`, `make test-ui`,
  `make test-workflow-contracts`, `make markdownlint`, `make nixie` and
  `make spelling`. Record evidence in the draft pull request. The linked
  Velocetty draft provides opt-in fixture and host support only.

## Tolerances and stopping conditions

Limit this increment to the probe, tests, evidence and documentation. Use
process-local graphics selection with a disposable display and profiles. Treat
WSL2 as preliminary. Native Linux X11 and human typing evidence remain
necessary. Stop before #42 if DOM rendering or input fails. Isolate a
reproducer and refer to servo/servo#30822. Escalate changes to production
dependencies, application trust or the qualifying platform.

## Progress and decisions

- [x] Locate the locked control, candidate and browser fixture.
- [x] Run the stock engine matrix and record gaps.
- [ ] Decide whether to proceed with embedding after native evidence.

## Recovery

Stop the disposable processes and remove launch overrides by exiting their
shell. Roll back this isolated branch without changing the application.

## Outcome

The [probe guide](../stock-servo.md) records the commands, eight profiles and
four shifted-key failures. The browser fixture passed lowercase input. The
native and human checks remain open. Stop before #42 pending a fix and repeat
the split test on both releases.

## Approved follow-up experiment

Keep both release controls intact. Check Servo's current platform event
constructor and upstream issues before experimenting. Use the existing
keyboard-types mapping for platform keypress only. Preserve keydown, keyup,
synthetic events and the existing keyCode mapping. Carry a removable patch
alongside the probe. Do not change xterm.js or the application.

Verify that stock Shift+K fails, then check patch applicability against both
tags and main. Build a patched servoshell in isolation. Repeat the textarea and
split checks on a disposable display. Require charCode 75 for K, zero for
keydown and keyup, and exactly one uppercase and one lowercase echo. Repeat the
repository gates above. Record build limitations separately from test results.
Discard the patched build to return to stock. Keep #42 blocked pending native
qualification.

### Follow-up outcome

The same patch passed the standalone and split checks on both tags in WSL2.
Reversing it and rebuilding 0.9.0 restored both failures. See the
[comparison](../stock-servo.md#results-on-wsl2-and-xvfb). No stock release
passed Shift+K. Keep #42 blocked.

## Downstream compatibility checks

Keep all engine branches on leynos/servo. Start the stack with a platform
keypress test and the proven mapping. Measure the exact bytes from both
renderers using X11, a disposable clipboard and XCompose. A browser window
closed by Ctrl+W counts as failure. If shell shortcuts intercept input, add an
opt-in terminal mode as the next layer. Repeat with the same assets with and
without that switch. Keep normal browser behaviour by default. Test the fork
with the standalone reproducer, the split checks and the real keyboard matrix.
Retain the native X11 and human qualification gates.

Both layers are in leynos/servo stack #3. The second layer passed 11 of 11
cases on each renderer. The fixture also passed external replay, resize and
window close. See the [evidence](../stock-servo.md#velocetty-replay). The
separate embedded host still needs to prove its own keyboard routing.

### X11 follow-up

A real pointer switch dropped the first key in B. The split check had
explicitly refocused the terminal. Remove that repair in terminal mode and
exercise the native transition in isolation. Retain the previous stock
decision. The approved #42 exploration uses a separate native event loop with
the fork and must test this transition independently.

The third downstream layer passed the standalone transfer and both real
pane-switch replays. The [results](../stock-servo.md#x11-focus-transfer) also
record the extended keyboard matrix. The embedding still needs its own native
input and shutdown evidence.
