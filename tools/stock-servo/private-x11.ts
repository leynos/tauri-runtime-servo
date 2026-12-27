/** @file Configure a disposable X11 keymap and clipboard for the input probe. */
import { readFileSync } from "node:fs";

const clipboard = "café\npaste";

/** Example: disallow a forwarded display even when the authority file looks local. */
export function privateDisplay(display = "", authority = "") {
	return (
		/^:\d+$/.test(display) &&
		/\/xvfb-run\.[^/]+\/Xauthority(?:\.[^/]+)?$/.test(authority)
	);
}

export function checkedDisplay() {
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

/** Example: supply a multiline selection for a single bracketed paste. */
export function populateClipboard() {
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
}
