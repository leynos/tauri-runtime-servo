/** @file Drive a disposable stock Servo process on a private Xvfb display. */
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { configureCompose } from "./private-x11";
import { inputMatrix } from "./input";
import { trace } from "./trace";
import { split } from "./split";
import { assets, matrix, summarize } from "./probe";

const [binary, oldTree, newTree, output, profile] = Bun.argv.slice(2);
const preferences = new Map([
	["default", []],
	["observer", ["--pref=dom_intersection_observer_enabled=true"]],
	["webgl", ["--pref=dom_webgl2_enabled=true"]],
	[
		"both",
		[
			"--pref=dom_webgl2_enabled=true",
			"--pref=dom_intersection_observer_enabled=true",
		],
	],
]);
const flags = preferences.get(profile);
// Opt in only on a fork build that exposes the shell's terminal switch.
if (process.env.SERVO_TERMINAL_INPUT === "1") flags?.push("--terminal-input");
if (!flags || !output)
	throw Error(
		"Pass servoshell, old tree, new tree, output directory and profile",
	);
if (!process.env.DISPLAY || !process.env.XAUTHORITY?.includes("xvfb-run."))
	throw Error("Use a private Xvfb display");
const inputMode = process.env.SERVO_INPUT === "1";
const inputRenderer = process.env.SERVO_INPUT_RENDERER ?? "dom";
if (inputMode) {
	if (
		process.env.SERVO_SPLIT === "1" ||
		!["dom", "webgl"].includes(inputRenderer)
	)
		throw Error("Input mode requires dom or webgl without split mode");
	configureCompose();
}
await mkdir(output);
const files = assets(oldTree, newTree);
const hashes: Record<string, string> = {};
for (const [url, file] of files) {
	hashes[url] = new Bun.CryptoHasher("sha256")
		.update(await Bun.file(file).arrayBuffer())
		.digest("hex");
}
const site = Bun.serve({
	hostname: "127.0.0.1",
	port: 0,
	fetch(request) {
		const file = files.get(new URL(request.url).pathname);
		if (!file || request.method !== "GET")
			return new Response(null, { status: 404 });
		return new Response(Bun.file(file));
	},
});
const port = Number(process.env.SERVO_PORT ?? 18087);
const endpoint = "http://127.0.0.1:" + port;
const reserved = Bun.listen({
	hostname: "127.0.0.1",
	port,
	socket: { data() {} },
});
reserved.stop(true);
const engine = Bun.spawnSync([binary, "--version"]).stdout.toString().trim();
const child = Bun.spawn(
	[
		binary,
		"--config-dir=" + join(output, "profile"),
		"--webdriver=" + port,
		"--window-size=1100x800",
		...flags,
		"about:blank",
	],
	{ stdout: "inherit", stderr: "inherit" },
);
let session = "";

async function command(route: string, body?: object) {
	const response = await fetch(endpoint + session + route, {
		method: body ? "POST" : "GET",
		headers: { "Content-Type": "application/json" },
		body: body ? JSON.stringify(body) : undefined,
		signal: AbortSignal.timeout(12000),
	});
	const { value } = await response.json();
	if (!response.ok) throw Error(JSON.stringify(value));
	return value;
}
const evaluate = (script: string) =>
	command("/execute/sync", { script, args: [] });

async function until(
	check: () => Promise<boolean>,
	message: string,
	attempts = 60,
) {
	for (let attempt = 0; attempt < attempts; attempt++) {
		if (child.exitCode !== null) throw Error("Servo exited: " + child.exitCode);
		if (await check()) return;
		await Bun.sleep(150);
	}
	throw Error(message);
}

async function capture(name: string) {
	const data = await command("/screenshot");
	const png = Buffer.from(data, "base64");
	await Bun.write(join(output, name + ".png"), png);
	return new Bun.CryptoHasher("sha256").update(png).digest("hex");
}

function typeKeys() {
	// Only send events on the private display owned by the caller.
	const window = Bun.spawnSync([
		"xdotool",
		"search",
		"--onlyvisible",
		"--name",
		"Terminal",
	]);
	const ids = window.stdout.toString().trim().split("\n");
	if (ids.length !== 1 || !ids[0])
		throw Error("Expected one visible fixture window");
	const typed = Bun.spawnSync([
		"xdotool",
		"windowfocus",
		ids[0],
		"sleep",
		"0.3",
		"key",
		"--delay",
		"180",
		"x",
		"y",
		"z",
	]);
	if (typed.exitCode !== 0) throw Error("X11 input failed");
}

async function exercise(version: string, requested: string) {
	const name = version + "-" + requested;
	const url = new URL(
		"/" + version[0] + "/index.html?renderer=" + requested,
		site.url,
	);
	await command("/url", { url: url.href });
	await until(
		() =>
			evaluate(
				`return window.fixtureTerminals?.get('B')?.buffer.active.getLine(79)?.translateToString(true)==='B-79'`,
			),
		"Second terminal did not mount",
	);
	const initial = await evaluate(`
    const t = fixtureTerminals.get('A');
    window.keys = [];
    t.onData(data => keys.push(data));
    const text = document.createElement('canvas').getContext('2d');
    const pane = document.querySelector('[data-renderer]');
    const box = pane.getBoundingClientRect();
    const hit = document.elementFromPoint(box.x + 10, box.y + 10);
    t.select(0, 79, 4);
    const selection = t.getSelection();
    t.clearSelection();
    t.focus();
    return {actual:pane.dataset.renderer.toLowerCase(), focused:document.activeElement.tagName,
      selection, observer:typeof IntersectionObserver, bitmap:typeof createImageBitmap,
      webgl2:typeof WebGL2RenderingContext, width:text.measureText('界').width,
      hit:pane.contains(hit), cols:t.cols, rows:t.rows, dpi:devicePixelRatio,
      viewport:[innerWidth,innerHeight], font:t.options.fontFamily};
  `);
	await Bun.sleep(450);
	await capture(name + "-initial");
	typeKeys();
	await Bun.sleep(500);
	const input = await evaluate(`
    const line = id => fixtureTerminals.get(id).buffer.active.getLine(79).translateToString(true);
    return {line:line('A'), other:line('B'), keys:window.keys};
  `);
	await capture(name + "-typed");
	const report = { version, requested, ...initial, ...input };
	const shortcuts = inputMode ? await inputMatrix(evaluate) : undefined;
	const panes =
		process.env.SERVO_SPLIT === "1" && version === "6.0"
			? await split({ evaluate, capture }, name)
			: undefined;
	const frames =
		!shortcuts && !panes && requested === "dom"
			? await trace({ evaluate, capture }, name)
			: undefined;
	return { ...report, exactEcho: summarize(report), frames, panes, shortcuts };
}

try {
	await until(
		async () => (await command("/status").catch(() => null))?.ready,
		"WebDriver unavailable",
		400, // A cold debug shell can spend tens of seconds loading under I/O pressure.
	);
	const created = await command("/session", { capabilities: {} });
	session = "/session/" + created.sessionId;
	const results = [];
	for (const { version, renderer } of matrix) {
		if (inputMode && (version !== "6.0" || renderer !== inputRenderer))
			continue;
		if (process.env.SERVO_SPLIT === "1" && version !== "6.0") continue;
		try {
			results.push(await exercise(version, renderer));
		} catch (error) {
			results.push({ version, requested: renderer, error: String(error) });
		}
		console.log(JSON.stringify(results.at(-1)));
		await Bun.write(
			join(output, "report.json"),
			JSON.stringify({ engine, profile, flags, hashes, results }, null, 2),
		);
	}
	if (
		results.some(
			(row) =>
				!row.exactEcho ||
				row.panes?.matched === false ||
				row.shortcuts?.matched === false,
		)
	)
		process.exitCode = 1;
} finally {
	site.stop(true);
	child.kill();
	const timer = setTimeout(() => child.kill("SIGKILL"), 2500);
	await child.exited;
	clearTimeout(timer);
}
