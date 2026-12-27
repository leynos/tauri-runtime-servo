/** @file Check exact terminal bytes and the disposable-display guard. */
import { expect, test } from "bun:test";
import { privateDisplay } from "./private-x11";
import { inputCases, inspectBytes } from "./input";

test("a composed character must reach only session A, exactly once", () => {
	expect(inspectBytes("é", ["", "é"], [])).toEqual({
		expectedBytes: [195, 169],
		bytes: [195, 169],
		matched: true,
	});
	for (const data of [[], ["e"], ["é", "é"], ["e", "\u0301"]]) {
		expect(inspectBytes("é", data, []).matched).toBe(false);
	}
	expect(inspectBytes("é", ["é"], ["é"]).matched).toBe(false);
});

test("arrows can arrive in chunks and Ctrl+W must be last", () => {
	expect(inspectBytes("\x1b[A", ["\x1b", "[A"], []).matched).toBe(true);
	expect(inputCases.at(-1)?.keys).toEqual(["ctrl+w"]);
});

test("a user display cannot be used for the temporary keymap", () => {
	expect(privateDisplay(":100", "/tmp/xvfb-run.A1/Xauthority.a")).toBe(true);
	expect(privateDisplay(":0", "/home/a/.Xauthority")).toBe(false);
	expect(privateDisplay("host:1", "/tmp/xvfb-run.a/Xauthority")).toBe(false);
});

test("clipboard paste must retain its fences, accents and carriage return", () => {
	const sample = inputCases.find((entry) => "paste" in entry);
	if (!sample) throw Error("Missing browser paste sample");
	const expected = "\x1b[200~café\rpaste\x1b[201~";
	expect(inspectBytes(sample.expected, [expected], []).matched).toBe(true);
	for (const text of ["café\rpaste", expected.replace("\r", "\n"), "\x16"]) {
		expect(inspectBytes(sample.expected, [text], []).matched).toBe(false);
	}
});

test("the private evdev map covers all twelve unmodified function keys", () => {
	const groups = inputCases.filter(({ keys }) => /^\d+$/.test(keys[0]));
	expect(groups.flatMap(({ keys }) => keys.map(Number))).toEqual(
		[67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 95, 96],
	);
	const bytes = groups.map(({ expected }) => expected).join("");
	expect(bytes.split("\x1b").slice(1)).toEqual([
		"OP",
		"OQ",
		"OR",
		"OS",
		"[15~",
		"[17~",
		"[18~",
		"[19~",
		"[20~",
		"[21~",
		"[23~",
		"[24~",
	]);
});
