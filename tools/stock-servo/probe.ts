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
