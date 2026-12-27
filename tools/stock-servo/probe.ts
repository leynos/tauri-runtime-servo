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

// Shift may be released before K, so either case is valid on keyup.
function isKStroke([type, key]: unknown[]) {
	if (type === "keypress") return key === "K";
	return (
		(type === "keydown" || type === "keyup") && (key === "K" || key === "k")
	);
}

// Compare only the relevant prefix of each trace row. The remaining fields
// include browser-specific legacy codes and the element receiving the event.
const expectedStrokes = [
	["keydown", "K", true],
	["keypress", "K", true, null, 75],
	["keyup"],
	["keydown", "k", false],
	["keyup"],
] as const;

function matchedStrokes(strokes: unknown[][]) {
	return (
		strokes.length === expectedStrokes.length &&
		expectedStrokes.every((fields, index) =>
			fields.every((value, field) => strokes[index]?.[field] === value),
		)
	);
}

function matchedData(rows: unknown[][]) {
	const data = rows.filter(([type]) => type === "data");
	return data.length === 2 && data[0]?.[1] === "K" && data[1]?.[1] === "k";
}

/** Example: reject an input event for K without a corresponding xterm data event. */
export function matchedKeys(events: unknown): boolean {
	if (!Array.isArray(events) || !events.every(Array.isArray)) return false;
	const rows: unknown[][] = events;
	const keys = rows.filter(([type]) => type === "keydown" || type === "keyup");
	return (
		keys.every((row) => row[4] === 0) &&
		matchedStrokes(rows.filter(isKStroke)) &&
		matchedData(rows)
	);
}
