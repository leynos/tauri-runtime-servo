/** @file Check the version boundary and ensure no arbitrary path can be served. */
import { expect, test } from "bun:test";
import { assets, matrix, summarize, matchedSplit, matchedKeys } from "./probe";

test("only 5.3 has a Canvas control", () => {
	expect(
		matrix.filter((row) => row.renderer === "canvas").map((row) => row.version),
	).toEqual(["5.3"]);
	expect(matrix.filter((row) => row.renderer === "dom")).toHaveLength(2);
	expect(matrix.filter((row) => row.renderer === "webgl")).toHaveLength(2);
});

test("unknown paths and host grants are never served", () => {
	const files = assets("/old", "/new");
	for (const path of [
		"/../Cargo.toml",
		"/host.mjs",
		"/grants",
		"/6/canvas.js",
	]) {
		expect(files.has(path)).toBe(false);
	}
});

test("input loss, duplication and fallback cannot pass", () => {
	const sample = {
		requested: "dom",
		actual: "dom",
		line: "A-79xyz",
		other: "B-79",
	};
	expect(summarize(sample)).toBe(true);
	for (const change of [
		{ actual: "canvas" },
		{ line: "A-79xxyz" },
		{ line: "A-79" },
		{ other: "B-79xyz" },
	]) {
		expect(summarize({ ...sample, ...change })).toBe(false);
	}
});

test("a second session must receive a shifted keystroke without changing the first", () => {
	expect(matchedSplit("A-79xyz", "B-79K", [70, 71], 151)).toBe(true);
	expect(matchedSplit("A-79xyzK", "B-79", [70, 71], 151)).toBe(false);
	expect(matchedSplit("A-79xyz", "B-79K", [151, 71], 151)).toBe(false);
});

test("platform charCode belongs only to keypress and data arrives once", () => {
	const down = ["keydown", "K", true, null, 0];
	const press = ["keypress", "K", true, null, 75];
	const up = ["keyup", "k", false, null, 0];
	const data = [
		["data", "K"],
		["keydown", "k", false, null, 0],
		["data", "k"],
		up,
	];
	const trace = [down, press, up, ...data];
	expect(matchedKeys(trace)).toBe(true);
	expect(matchedKeys([down, [...press.slice(0, 4), 0], up, ...data])).toBe(
		false,
	);
	expect(matchedKeys([...trace, data[0]])).toBe(false);
	expect(matchedKeys(trace.slice(0, -2))).toBe(false);
	expect(
		matchedKeys([["keydown", "K", true, null, 75], ...trace.slice(1)]),
	).toBe(false);
	expect(matchedKeys([down, press, ...data])).toBe(false);
	// The later lowercase control must not hide a missing release of Shift+K.
	expect(
		matchedKeys([down, press, ["keydown", "k", false, null, 0], up, ...data]),
	).toBe(false);
	expect(
		matchedKeys([down, ["keypress", "K", false, null, 75], up, ...data]),
	).toBe(false);
});
