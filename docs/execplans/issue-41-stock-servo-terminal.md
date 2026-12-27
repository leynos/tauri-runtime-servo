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
