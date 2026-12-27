/** @file Check the version boundary and ensure no arbitrary path can be served. */
import { expect, test } from "bun:test";
import { assets, matrix, summarize, matchedSplit } from "./probe";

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
