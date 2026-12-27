/** @file Optional two-pane input and renderer-loss diagnostics for Velocetty. */
import { matchedKeys, matchedSplit } from "./probe";

type Driver = {
	evaluate: (source: string) => Promise<unknown>;
	capture: (name: string) => Promise<string>;
};

/** Example: after the echo test, switch to B, press Shift+K and reveal both panes. */
export async function split({ evaluate, capture }: Driver, name: string) {
	const original = Number(
		await evaluate("return fixtureTerminals.get('A').cols"),
	);
	await evaluate("document.querySelectorAll('button')[1].click()");
	await Bun.sleep(400);
	await evaluate(`
    window.events = [];
    const b = fixtureTerminals.get('B');
    b.onData(text => window.events.push(['data', text]));
    for (const type of ['keydown', 'keyup', 'keypress', 'compositionstart','compositionend','input']) {
      document.addEventListener(type, e => window.events.push([type, e.key, e.shiftKey, e.data, e.charCode, e.which, e.keyCode, e.target.tagName]), true);
    }
    // Historical controls predate the fixture's automatic pane focus.
    if (${process.env.SERVO_TERMINAL_INPUT !== "1"}) b.focus();
  `);
	await Bun.sleep(300);
	const typed = Bun.spawnSync(["xdotool", "key", "--delay", "120", "shift+k"]);
	if (typed.exitCode !== 0) throw Error("X11 modifier input failed");
	await Bun.sleep(350);
	await evaluate("document.querySelectorAll('button')[2].click()");
	await Bun.sleep(700);
	const [a, b, columns] = (await evaluate(`
    const terms = Array.from(fixtureTerminals.values());
    return [...terms.map(t => t.buffer.active.getLine(79).translateToString(true)), terms.map(t => t.cols)];
  `)) as [string, string, number[]];
	await evaluate("fixtureTerminals.get('B').focus()");
	const lower = Bun.spawnSync(["xdotool", "key", "k"]);
	if (lower.exitCode !== 0) throw Error("Lowercase control failed");
	await Bun.sleep(300);
	const events = await evaluate("return window.events");
	const visible = await capture(name + "-split");
	const loss = await evaluate(`
    const term = fixtureTerminals.get('A');
    const addons = term._addonManager?._addons ?? [];
    const gl = addons.map(x => x.instance?._renderer?._gl).find(Boolean);
    if (!gl) return 'no live context';
    const ext = gl.getExtension('WEBGL_lose_context');
    if (!ext) return 'extension unavailable';
    ext.loseContext();
    return 'requested';
  `);
	await Bun.sleep(500);
	const after = await evaluate(
		"return document.querySelector('[data-renderer]').dataset.renderer",
	);
	await capture(name + "-after");
	return {
		events,
		a,
		b,
		columns,
		original,
		visible,
		loss,
		after,
		matched: matchedKeys(events) && matchedSplit(a, b, columns, original),
	};
}
