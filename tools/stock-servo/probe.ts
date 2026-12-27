/** @file Select fixed offline inputs for the stock Servo experiment. */
import { join } from "node:path";

export const matrix = [
	{ version: "5.3", renderer: "dom" },
	{ version: "5.3", renderer: "canvas" },
	{ version: "5.3", renderer: "webgl" },
	{ version: "6.0", renderer: "dom" },
	{ version: "6.0", renderer: "webgl" },
] as const;

/** Example: assets(oldTree, newTree) exposes only the replay bundles and locked control. */
export function assets(oldTree: string, newTree: string) {
	const modules = join(oldTree, "node_modules");
	const fixture = join(newTree, "target/browser-terminal-v1");
	return new Map([
		["/5/index.html", join(import.meta.dir, "control.html")],
		["/5/xterm.js", join(modules, "xterm/lib/xterm.js")],
		["/5/xterm.css", join(modules, "xterm/css/xterm.css")],
		[
			"/5/canvas.js",
			join(modules, "xterm-addon-canvas/lib/xterm-addon-canvas.js"),
		],
		[
			"/5/webgl.js",
			join(modules, "xterm-addon-webgl/lib/xterm-addon-webgl.js"),
		],
		["/6/index.html", join(fixture, "index.html")],
		["/6/entry.js", join(fixture, "entry.js")],
		["/6/entry.css", join(fixture, "entry.css")],
	]);
}

type Observation = {
	requested: string;
	actual: string;
	line: string;
	other: string;
};

/** Example: A-79xxyz fails even when the requested renderer mounted. */
export function summarize({ requested, actual, line, other }: Observation) {
	return requested === actual && line === "A-79xyz" && other === "B-79";
}

/** Example: switching to split must narrow both terminals before testing shifted input. */
export function matchedSplit(
	a: string,
	b: string,
	columns: number[],
	original: number,
) {
	return (
		a === "A-79xyz" &&
		b === "B-79K" &&
		columns.length === 2 &&
		columns.every((width) => width > 0 && width < original)
	);
}

/** Example: reject an input event for K without a corresponding xterm data event. */
export function matchedKeys(events: unknown): boolean {
	if (!Array.isArray(events) || !events.every(Array.isArray)) return false;
	const rows: unknown[][] = events;
	const keys = rows.filter(([type]) => type === "keydown" || type === "keyup");
	// Shift may be released before K, so the first keyup can carry either case.
	const strokes = rows.filter(
		([type, key]) =>
			(type === "keydown" ||
				type === "keyup" ||
				(type === "keypress" && key === "K")) &&
			(key === "K" || key === "k"),
	);
	const [down, press, up, control, release] = strokes;
	const data = rows.filter(([type]) => type === "data");
	return (
		strokes.length === 5 &&
		down?.[0] === "keydown" &&
		down[1] === "K" &&
		down[2] === true &&
		press?.[0] === "keypress" &&
		press[1] === "K" &&
		press[2] === true &&
		press[4] === 75 &&
		up?.[0] === "keyup" &&
		control?.[0] === "keydown" &&
		control[1] === "k" &&
		control[2] === false &&
		release?.[0] === "keyup" &&
		keys.every((row) => row[4] === 0) &&
		data.length === 2 &&
		data[0]?.[1] === "K" &&
		data[1]?.[1] === "k"
	);
}
