/** @file Measure xterm.js 6 onData bytes for real X11 shortcuts and XCompose. */
import { checkedDisplay, populateClipboard } from "./private-x11";

export const inputCases = [
	{
		keys: ["space", "Return", "Tab", "shift+Tab", "BackSpace", "Escape"],
		expected: " \r\t\x1b[Z\x7f\x1b",
	},
	{
		keys: ["Home", "End", "Insert", "Delete", "Prior", "Next"],
		expected: "\x1b[H\x1b[F\x1b[2~\x1b[3~\x1b[5~\x1b[6~",
	},
	// The private evdev keymap uses 67–76 for F1–F10 and 95–96 for F11–F12.
	// xdotool resolves the symbolic names with an unintended Alt modifier.
	{ keys: ["67", "68", "69", "70"], expected: "\x1bOP\x1bOQ\x1bOR\x1bOS" },
	{
		keys: ["71", "72", "73", "74", "75", "76", "95", "96"],
		expected:
			"\x1b[15~\x1b[17~\x1b[18~\x1b[19~\x1b[20~\x1b[21~\x1b[23~\x1b[24~",
	},
	{
		keys: ["ctrl+space", "ctrl+7", "ctrl+backslash"],
		expected: "\x00\x1f\x1c",
	},
	{
		keys: ["ctrl+Left", "ctrl+Right", "shift+Up", "alt+BackSpace"],
		expected: "\x1b[1;5D\x1b[1;5C\x1b[1;2A\x1b\x7f",
	},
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
	populateClipboard();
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
