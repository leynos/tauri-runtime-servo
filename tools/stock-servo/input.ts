/** @file Measure xterm.js 6 onData bytes for real X11 shortcuts and XCompose. */
import { readFileSync } from "node:fs";

const clipboard = "café\npaste";

export const inputCases = [
	{ keys: ["ctrl+c"], expected: "\x03" },
	{
		keys: ["Up", "Down", "Right", "Left"],
		expected: "\x1b[A\x1b[B\x1b[C\x1b[D",
	},
	{ keys: ["shift+1", "shift+slash"], expected: "!?" },
	{ keys: ["alt+x"], expected: "\x1bx" },
	{ keys: ["Multi_key", "apostrophe", "e"], expected: "é" },
	{ keys: ["ctrl+bracketright"], expected: "\x1d" },
	{ keys: ["alt+Right"], expected: "\x1b[1;3C" },
	{ keys: ["ctrl+3", "ctrl+8"], expected: "\x1b\x7f" },
	{ keys: ["ctrl+v"], expected: "\x16" },
	{ keys: ["ctrl+v"], paste: true, expected: "\x1b[200~café\rpaste\x1b[201~" },
	// A shell shortcut can close the top-level window. Run it last.
	{ keys: ["ctrl+w"], expected: "\x17" },
] as const;

/** Example: disallow a forwarded display even when the authority file looks local. */
export function privateDisplay(display = "", authority = "") {
	return (
		/^:\d+$/.test(display) &&
		/\/xvfb-run\.[^/]+\/Xauthority(?:\.[^/]+)?$/.test(authority)
	);
}

function checkedDisplay() {
	const display = process.env.DISPLAY;
	if (!display || !privateDisplay(display, process.env.XAUTHORITY))
		throw Error("Input mode needs a private Xvfb display");
	const pid = readFileSync(
		"/tmp/.X" + display.slice(1) + "-lock",
		"utf8",
	).trim();
	if (
		!/^\d+$/.test(pid) ||
		readFileSync("/proc/" + pid + "/comm", "utf8").trim() !== "Xvfb"
	)
		throw Error("Refusing to remap a non-Xvfb display");
	return display;
}

/** Example: enable Multi_key on right Alt before Servo connects to Xvfb -noreset. */
export function configureCompose() {
	const display = checkedDisplay();
	const keymap = `xkb_keymap {
		xkb_keycodes { include "evdev+aliases(qwerty)" };
		xkb_types { include "complete" };
		xkb_compatibility { include "complete" };
		xkb_symbols { include "pc+us+inet(evdev)+compose(ralt)" };
	};`;
	const setup = Bun.spawnSync(["xkbcomp", "-w0", "-", display], {
		stdin: Buffer.from(keymap),
	});
	if (setup.exitCode !== 0) throw Error("Failed to load XCompose keymap");
	const check = Bun.spawnSync(["xkbcomp", "-xkb", display, "-"]);
	if (check.exitCode !== 0 || !check.stdout.toString().includes("Multi_key"))
		throw Error(
			"Use xkbcomp and xvfb-run -s '-noreset -screen 0 1440x1000x24'",
		);
}

/** Example: a composed é should produce the UTF-8 bytes 195 and 169. */
export function inspectBytes(
	expected: string,
	sent: string[],
	other: string[],
) {
	// Velocetty encodes each data callback separately before writing it.
	const bytes = Buffer.concat(sent.map((text) => Buffer.from(text)));
	const expectedBytes = Buffer.from(expected);
	return {
		expectedBytes: Array.from(expectedBytes),
		bytes: Array.from(bytes),
		matched: other.length === 0 && bytes.equals(expectedBytes),
	};
}

type Evaluate = (script: string) => Promise<unknown>;
type Trace = { sent: string[]; other: string[]; events: unknown[] };

async function enablePaste(evaluate: Evaluate) {
	checkedDisplay();
	const setup = Bun.spawnSync(["xsel", "-b", "-i"], {
		stdin: Buffer.from(clipboard),
		stdout: "ignore",
		stderr: "ignore",
	});
	if (setup.exitCode !== 0) throw Error("Failed to populate private clipboard");
	const contents = Bun.spawnSync(["xsel", "-b", "-o"]);
	if (contents.stdout.toString() !== clipboard)
		throw Error("Clipboard mismatch");
	// Reserve Ctrl+V only for this case via the fixture's existing handler.
	// The browser must dispatch paste from the actual X selection.
	await evaluate(`
		document.addEventListener('keydown', function reserve(e) {
			if (e.ctrlKey && e.code === 'KeyV') {
				e.catched = true;
				document.removeEventListener('keydown', reserve, true);
			}
		}, true);
		fixtureTerminals.get('A').write('\\x1b[?2004h');
	`);
	await Bun.sleep(250);
}

async function measure(
	evaluate: Evaluate,
	sample: (typeof inputCases)[number],
) {
	const { keys, expected } = sample;
	try {
		await evaluate(
			"window.record = {sent:[], other:[], events:[]}; fixtureTerminals.get('A').focus()",
		);
		if ("paste" in sample) await enablePaste(evaluate);
		const typed = Bun.spawnSync(["xdotool", "key", "--delay", "160", ...keys]);
		if (typed.exitCode !== 0) throw Error("X11 key delivery failed");
		await Bun.sleep(550);
		const trace = (await evaluate("return window.record")) as Trace;
		return {
			...sample,
			...trace,
			...inspectBytes(expected, trace.sent, trace.other),
		};
	} catch (error) {
		return { ...sample, error: String(error), matched: false };
	}
}

/** Example: run one renderer per shell so Ctrl+W cannot hide the next renderer. */
export async function inputMatrix(evaluate: Evaluate) {
	checkedDisplay();
	await evaluate(`
		window.record = {sent:[], other:[], events:[]};
		for (const [id, field] of [['A', 'sent'], ['B', 'other']]) {
			fixtureTerminals.get(id).onData(text => window.record[field].push(text));
		}
		for (const type of ['keydown','keypress','keyup','compositionstart','compositionupdate','compositionend','beforeinput','input','paste']) {
			document.addEventListener(type, e => window.record.events.push([
				type, e.key, e.code, e.charCode, e.keyCode, e.ctrlKey, e.altKey, e.shiftKey, e.data, e.isComposing
			]), true);
		}
	`);
	const observations = [];
	for (const sample of inputCases)
		observations.push(await measure(evaluate, sample));
	return { observations, matched: observations.every((row) => row.matched) };
}
