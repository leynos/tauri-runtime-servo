# Stock Servo terminal experiment

**Decision on 27 December 2026: stop stock embedding.** Both releases draw the
terminal and echo lowercase input. Both lose Shift+K on the path to xterm.js 6
in the second session. This blocks the interactive demonstrator in
[#40](https://github.com/leynos/tauri-runtime-servo/issues/40). Keep Electron
available. The [patched builds](#results-on-wsl2-and-xvfb) pass this case. The
experiment is preliminary evidence for [roadmap 1.1.1](roadmap.md) and
[P-2 to P-4](conformance-gates.md).

The approved exploratory path for #42 and #43 uses the downstream fork on WSL2.
It leaves stock, native GPU and human qualification open. The standalone shell
and the embedder each own their native event routing.

## Minimal reproducer

Open [the standalone textarea](../tools/stock-servo/keypress.html) in stock
Servo, focus the field and press Shift+K. This requires no terminal library,
server or application. Both releases inserted K in the field but reported
`K/0/75/75` in the title (key, character code, which, key code). The zero
character code is sufficient to explain the missing terminal output below.

```bash
"$SERVO" "file://$PWD/tools/stock-servo/keypress.html"
```

![Servo 0.9 textarea and event fields](stock-servo/keypress.png)

## Reproduce the input failure

Use a private Linux x86-64 development machine with Xvfb, xauth, xdotool, Bun
1.4.3, DejaVu Sans Mono and the unpacked stock Linux GNU releases. Verify each
archive against its published SHA-256 file. The tested versions were
[0.8.0](https://github.com/servo/servo/releases/tag/v0.8.0) at `4e136d8ef` and
[0.9.0](https://github.com/servo/servo/releases/tag/v0.9.0) at `d3c09dcb1`.

Use two Velocetty checkouts. Set `OLD` to the absolute path of revision
`2df6eb81` and `NEW` to the absolute path of
[PR #452](https://github.com/leynos/velocetty/pull/452) at `e8d17ad1`. Run the
frozen install in each. Generate the browser fixture in the latter. Set `SERVO`
to an absolute path to the selected `servoshell` binary and `OUT` to an
existing scratch directory unique to that release. Run from the runtime
repository root. The runner needs an unused local WebDriver port (default
18087, configurable with `SERVO_PORT`). Use only trusted local builds on an
isolated machine. The probe sends real X11 key events.

```bash
(cd "$OLD" && bun install --frozen-lockfile)
(cd "$NEW" && bun install --frozen-lockfile && bun test/browser-terminal/build.ts)
bun test tools/stock-servo
export WINIT_UNIX_BACKEND=x11
unset WAYLAND_DISPLAY
SERVO_SPLIT=1 xvfb-run -a -s '-screen 0 1440x1000x24' \
  bun tools/stock-servo/run.ts "$SERVO" "$OLD" "$NEW" "$OUT/split" both
```

The final command should currently exit 1. Read `report.json` even on failure.
The probe starts a local HTTP server with eight explicit files, no shell, no
session grants and no privileged bridge. It opens A, types `xyz`, selects B,
focuses its textarea, presses Shift+K and reveals both panes. The expected
lines are `A-79xyz` and `B-79K`. Both panes narrowed from 151 to 72 columns,
but B remained at `B-79`. After measuring that line the probe sends lowercase
`k` as a control. The split screenshot includes that control. Both versions
produced the same image.

- [0.8 input events](stock-servo/input-08.json) and
  [split capture](stock-servo/split-08.png).
- [0.9 input events](stock-servo/input-09.json) and
  [split capture](stock-servo/split-08.png).

Event arrays contain type, key, Shift state, input data, `charCode`, `which`,
`keyCode` and target tag. Two-element data records come from xterm's `onData`.
In all four DOM and WebGL runs, the focused textarea received `keypress` with
key K, `charCode` 0 and `which` 75. An input event carried K. Only lowercase k
produced terminal data. The same bundle in Chromium 145.0.7632.6 with
Playwright Shift+K reported `charCode` 75, emitted K and displayed `B-79K`. The
input drivers differ. Check the result by hand on native X11 before
generalizing it.

In the pinned xterm.js 6.0.0 source, `CoreBrowserTerminal._keyDown` defers
uppercase Latin letters to `_keyPress`. That path rejects zero `charCode` with
a non-null `which`. Check any engine patch against the standalone textarea. A
blanket synthetic echo could duplicate input or break composition.

## Isolated platform keypress experiment

[Servo #30822](https://github.com/servo/servo/issues/30822) tracks xterm.js.
[Closed #5108](https://github.com/servo/servo/issues/5108) describes the
expected character code on keypress. The open
[composition issue](https://github.com/servo/servo/issues/46934) concerns a
missing event. Here the event fires. Three merged pull requests cover related
work.

- [#39590](https://github.com/servo/servo/pull/39590) handles synthetic events.
- [#47461](https://github.com/servo/servo/pull/47461) changes legacy key codes.
- [#48324](https://github.com/servo/servo/pull/48324) orders key events.

The
[platform constructor on main](https://github.com/servo/servo/blob/1de54d6d93c9c832a623aae9402b5b596ff5f85b/components/script/dom/event/keyboardevent.rs#L75-L100)
still supplies zero.

The [experimental patch](../tools/stock-servo/keypress.patch) reuses
`keyboard-types` 0.8.3's `Key::legacy_charcode` for platform keypress only. It
leaves `keyCode`, `which`, synthetic events and xterm.js untouched. No
production dependency changes. The patch applies to both tags and the main
revision linked above.

Use a clean Servo v0.8.0 or v0.9.0 checkout in `SRC`. From this repository, run
the following with the Servo build prerequisites and mold installed. Keep the
stock results in separate directories. This build omits GStreamer.

```bash
PATCH="$PWD/tools/stock-servo/keypress.patch"
git -C "$SRC" apply --check "$PATCH"
git -C "$SRC" apply "$PATCH"
(cd "$SRC" && RUSTFLAGS="-C link-arg=-fuse-ld=mold" CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  cargo +1.99.1 build --locked -j 6 -p servoshell --no-default-features --features default_base)
SERVO="$SRC/target/debug/servoshell"
```

Repeat the textarea and split commands above with a fresh output directory.
Expect `K/75/75/75` in the title. The split probe checks zero character codes
on keydown and keyup, one uppercase K keypress with code 75, and exactly two
data records in order, K then k. Keep stock binaries for comparison. Reverse
the source change with `git -C "$SRC" apply -R "$PATCH"` and rebuild before
reusing that checkout as a control.

### Results on WSL2 and Xvfb

With both preferences enabled, DOM and WebGL agreed in every split run. The
fixture hashes matched across builds. Pane A retained `A-79xyz`. The B column
records the line before the lowercase control. Data lists the characters
received by xterm.js, including the control.

| Engine                       | Textarea title suffix | Pane B | Data | Split passes |
| ---------------------------- | --------------------- | ------ | ---- | ------------ |
| Stock 0.8.0                  | K/0/75/75             | B-79   | k    | 0/2          |
| Stock 0.9.0                  | K/0/75/75             | B-79   | k    | 0/2          |
| Patched 0.8.0                | K/75/75/75            | B-79K  | K, k | 2/2          |
| Patched 0.9.0                | K/75/75/75            | B-79K  | K, k | 2/2          |
| Rebuilt 0.9.0 after reversal | K/0/75/75             | B-79   | k    | 0/2          |

Reversing only the patch reproduced the failure with the same compiler,
features and harness. The patch explains the difference for this input. Both
patched builds also passed all five ordinary echo requests with both
preferences enabled. This experiment does not qualify composition, non-Latin
text, shortcuts or a stock release. Keep embedding on hold.

## Terminal input on the downstream fork

Use the three fixture paths from the split check above and an absolute path to
the fork's servoshell. Install xkbcomp, xsel and the US XKB definitions. Use a
separate disposable Xvfb for each run. The probe loads a US keymap with right
Alt as Compose and sets that display's clipboard. Never use a personal desktop
session. Keep the CPU load low enough to finish the WebDriver requests before
their deadlines.

```bash
unset WAYLAND_DISPLAY
export WINIT_UNIX_BACKEND=x11
for renderer in dom webgl; do
  SERVO_TERMINAL_INPUT=1 SERVO_INPUT=1 SERVO_INPUT_RENDERER="$renderer" \
    xvfb-run -a -s '-noreset -screen 0 1440x1000x24' \
    bun tools/stock-servo/run.ts "$SERVO" "$OLD" "$NEW" "$OUT/$renderer" both
done
```

Omit `SERVO_TERMINAL_INPUT` for the control and choose a new output root. The
switch adds `--terminal-input` only on request. It changes Ctrl and Alt
shortcut routing in the focused shell WebView. An embedded application owns its
own key routing. Do not pass this option to a stock binary.

Inspect `results[0].shortcuts.observations` in each report. The probe compares
the UTF-8 bytes from each xterm.js data callback with the expected stream and
requires no input in B. Event rows contain type, key, code, character code, key
code, Ctrl, Alt, Shift, data and composition state. The raw Ctrl+V case expects
byte 22. The paste case reserves Ctrl+V through the fixture's existing key
handler for one event, then checks for the actual clipboard text inside
bracketed paste delimiters with a carriage return. XCompose checks one composed
é. It does not exercise every input method.

### Comparison on the fork

Use [layer one](https://github.com/leynos/servo/pull/1) at `fddaad06` for the
control and [layer two](https://github.com/leynos/servo/pull/2) at `a958feef`
for terminal mode. Both descend from Servo `1de54d6d`. Use the locked build
above without applying the patch file, which is already present as source in
both layers. Build banners made before committing the changes show the parent
SHA. The comparison used fixture `e8d17ad1` with the same JavaScript digest in
all four runs.

| Input group        | Expected bytes             | Layer one         | Layer two with terminal mode |
| ------------------ | -------------------------- | ----------------- | ---------------------------- |
| Ctrl+]             | 1d                         | Absent            | Pass                         |
| Alt+Right          | 1b 5b 31 3b 33 43          | Absent            | Pass                         |
| Ctrl+3 then Ctrl+8 | 1b 7f                      | Absent            | Pass                         |
| Ctrl+W             | 17                         | Closed the window | Pass                         |
| Seven other cases  | See inputCases in input.ts | Pass              | Pass                         |

Both DOM and WebGL passed 7 of 11 cases on the first layer and 11 of 11 on the
second. The split test passed on both layers. During development, clicking the
WebView once changed the result from 7 to 11. Giving the WebView initial focus
in terminal mode removed that prerequisite. Close the window through the window
manager when Ctrl+W belongs to the terminal. Neither layer changes the stock
release decision.

### Velocetty replay

Repeated the fork checks with the initial-focus correction in Velocetty at
`00e6b0cf`. The SHA-256 of the JavaScript bundle was
`2bab4d95105f0045fbb4167b763b6a4c44b914f432472910f1ad91d5102b5f71`. Both
renderers passed all eleven cases and the two-pane check. All five ordinary
echo requests passed. A cold WebDriver startup exceeded the old nine-second
retry window on an earlier run. Allow up to 400 startup polls while keeping the
shorter page readiness check.

The external host launched the same bundle with `--replay` on two private Xvfb
displays. After a resize to 1024 by 680, both displayed `A-79Kk` without a
pointer click. Both launcher processes exited successfully after a window
manager delete request. An earlier DOM trial showed extra repeated characters
under load. The final pair disabled X11 auto-repeat on the disposable displays
to isolate discrete keystrokes. Held-key behaviour remains open. These runs use
a replay host with no shell grants.

### Extended keyboard checks

The runner now includes six more groups. These exercise Space, Return, Tab,
Shift+Tab, Backspace, Escape, navigation and editing keys, F1 through F12,
Ctrl+Space, Ctrl+7, Ctrl+backslash and modified arrows and Backspace. All 17
groups passed on the second layer with both DOM and WebGL. The private evdev
keymap uses keycodes 67 to 76 and 95 to 96 for the function keys. Inspect the
keydown records before interpreting a failure. Using symbolic function names in
xdotool introduced unintended Alt presses on this display.

### X11 focus transfer

The original split check explicitly focused B after selecting it. In terminal
mode the check now relies on the fixture to transfer focus before Shift+K. The
historical control retains its explicit focus. Also run the
[standalone transfer](../tools/stock-servo/focus-transfer.html) on X11.

```bash
"$SERVO" --terminal-input "file://$PWD/tools/stock-servo/focus-transfer.html"
```

Leave the window focused and wait for the title to report a pass or failure.
The page alternates between two textareas eight times. The second fork layer
failed three of three launches. In the external replay, type Shift+K and k,
click B, type x, click B again, type yz and select Split. Both renderers showed
`A-79Kk` and `B-79yz`. The first x went to the document body after the newly
focused textarea blurred. A second click masked the loss.

[Servo's previous change](https://github.com/servo/servo/pull/43872) checks
whether an input method is visible. On X11 a delayed disable notification can
arrive after the next editor has already opened its input method. The expected
result is `B-79xyz` without manual focus repair.

The [third layer](https://github.com/leynos/servo/pull/4) at `13cd31d` keeps
the new editor focused on X11. All three launches completed eight transfers.
The external host showed `A-79Kk` and `B-79xyz` on both renderers and exited
cleanly after a window manager close request. Both renderers passed the split
check without refocusing B, all 17 input groups passed on each, and all five
ordinary echo requests passed. The change is confined to servoshell. The
embedded host owns its event loop and must exercise the same switch itself.

## Renderer matrix

Repeat the following command with `PROFILE` set to `default`, `observer`,
`webgl` and `both`. These enable neither preference explicitly, only
`dom_intersection_observer_enabled`, only `dom_webgl2_enabled`, or both.

```bash
xvfb-run -a -s '-screen 0 1440x1000x24' \
  bun tools/stock-servo/run.ts "$SERVO" "$OLD" "$NEW" "$OUT/$PROFILE" "$PROFILE"
```

Each cell below describes the requested renderer and exact lowercase echo.
Results agreed across the two releases. WebGL unavailability causes exit 1,
including a successful DOM fallback. A zero exit covers only the requested
renderer and echo. Review the filmstrips and buffer records separately.

| Profile  | 5.3 DOM | 5.3 Canvas | 5.3 WebGL    | 6.0 DOM | 6.0 WebGL    |
| -------- | ------- | ---------- | ------------ | ------- | ------------ |
| Default  | Pass    | Pass       | Mount failed | Pass    | DOM fallback |
| Observer | Pass    | Pass       | Mount failed | Pass    | DOM fallback |
| WebGL    | Pass    | Pass       | Pass         | Pass    | Pass         |
| Both     | Pass    | Pass       | Pass         | Pass    | Pass         |

![Before and after lowercase echo on Servo 0.9 with both preferences](stock-servo/echo.png)

Rows follow the five renderer columns above. The left crop precedes typing, the
right follows it. The 5.3 control uses a fixed 80×24 grid, monospace at 14 px
and the locked Canvas 0.5.0 and WebGL 0.16.0 add-ons. The 6.0 fixture uses
Velocetty defaults, 151×45 and WebGL 0.19.0. These are functional checks across
different grids. The
[upstream xterm issue](https://github.com/servo/servo/issues/30822) remains
relevant. The WebGL display failure did not reproduce with the preference
enabled here. The context-loss extension was unavailable.

DOM traces split the synchronized-update sequence and UTF-8 bytes for é. The
final line was `READY é B`. The 5.3 control showed partial images. Seven of
eight 6.0 runs held the stable image through both intermediate captures. One
0.8 run with both preferences took 12.7 seconds before the terminator, beyond
the recovery timeout. Its partial frame changed. Retain that timing caveat. The
probe also records a missing-terminator capture, wide and combining text in the
alternate buffer, scroll position, selection, resize, hit testing and text
metrics.

The environment was WSL2, Xvfb at 1440×1000, 1100×748 content pixels and device
pixel ratio 1. The process used `GALLIUM_DRIVER=d3d12`. EGL warned about DRI3,
so the hardware path is unconfirmed. Exit the process to remove the setting.
The runner stops its child after capture. Ctrl+W did not close the separate
direct launcher during observation. Clean shutdown, native GPU and human
typing, paste, full composition and forced context recovery remain open. No
Tauri runtime or live Servo PTY is qualified.
