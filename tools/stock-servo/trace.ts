/** @file Replay the split-update checkpoints from Velocetty #345 in stock Servo. */
type Driver = {
	evaluate: (source: string) => Promise<unknown>;
	capture: (name: string) => Promise<string>;
};

/** Example: tracing a synchronized clear compares the intermediate frame with the stable image. */
export async function trace({ evaluate, capture }: Driver, name: string) {
	async function write(data: string | number[]) {
		const encoded = JSON.stringify(data);
		const payload =
			typeof data === "string" ? encoded : "new Uint8Array(" + encoded + ")";
		await evaluate(`
      window.painted = false;
      fixtureTerminals.get('A').write(${payload}, () => {
        requestAnimationFrame(() => requestAnimationFrame(() => { window.painted = true; }));
      });
    `);
		for (let attempt = 0; attempt < 80; attempt++) {
			if (await evaluate("return window.painted")) return;
			await Bun.sleep(16);
		}
		throw Error("Missing parser completion or animation frames");
	}

	async function filmstrip(sync: boolean) {
		const prefix = name + (sync ? "-sync-" : "-plain-");
		await write("\x1b[?25l\x1b[2J\x1b[HSTABLE A");
		const first = await capture(prefix + "stable");
		const start = performance.now();
		await write(sync ? "\x1b[?2026h\x1b[" : "\x1b[");
		await write("2J\x1b[H");
		const clear = await capture(prefix + "clear");
		await write("READY ");
		await write([195]);
		const partial = await capture(prefix + "partial");
		const elapsed = performance.now() - start;
		await write([169]);
		await write(sync ? " B\x1b[?2026l" : " B");
		const final = await capture(prefix + "final");
		const line = await evaluate(
			"const b = fixtureTerminals.get('A').buffer.active; return b.getLine(b.baseY).translateToString(true)",
		);
		return { first, clear, partial, final, elapsed, line };
	}

	const plain = await filmstrip(false);
	const sync = await filmstrip(true);
	await write("\x1b[?2026h\x1b[2J\x1b[HTIMEOUT");
	await Bun.sleep(1300);
	const recovery = await capture(name + "-timeout");
	await write("\x1b[?2026l\x1b[?1049h\x1b[H界e\u0301");
	const alternate = await evaluate(
		"const b=fixtureTerminals.get('A').buffer.active; return [b.type,b.cursorX,b.getLine(0).translateToString(true)]",
	);
	await write("\x1b[?1049l");
	const restored = await evaluate(`
    const t=fixtureTerminals.get('A');
    t.scrollToTop();
    const top=t.buffer.active.viewportY;
    t.scrollToBottom();
    t.resize(79,23);
    return [t.buffer.active.type,top,t.buffer.active.viewportY,t.cols,t.rows];
  `);
	return { plain, sync, recovery, alternate, restored };
}
