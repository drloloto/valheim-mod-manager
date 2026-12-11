import { describe, expect, it } from "bun:test";
import { Hono } from "hono";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { normalizeManifest } from "./manifest";
import { declared, MIN_CLIENT_PROTOCOL, PROTOCOL, PROTOCOL_HEADER, refuseClient, requireProtocol } from "./protocol";

const contract = (file: string) => JSON.parse(readFileSync(join(import.meta.dir, "../../../packages/companion-api", file), "utf8"));

describe("protocol", () => {
	it("speaks what the contract says", () => {
		expect(contract("contract.json")).toMatchObject({ protocol: PROTOCOL, minClientProtocol: MIN_CLIENT_PROTOCOL });
	});

	it("produces the manifest the contract shows", () => {
		const { features, ...fixture } = contract("fixtures/manifest.json");
		const m = normalizeManifest(fixture, fixture.server, fixture.configs);
		expect(Object.keys({ ...declared, ...m }).sort()).toEqual(Object.keys(fixture).sort());
		expect(m.mods).toEqual(fixture.mods);
		expect(features).toHaveProperty("publish");
	});

	it("refuses clients below the minimum; a missing number is protocol 1", () => {
		expect(refuseClient(undefined, 1)).toBeNull();
		expect(refuseClient("2", 2)).toBeNull();
		expect(refuseClient(3, 2)).toBeNull();
		for (const old of [undefined, "1", 1, "nonsense"]) expect(refuseClient(old, 2)).toContain("newer Mod Manager");
	});

	it("answers 426 over HTTP and lets its own page through", async () => {
		const app = new Hono().post("/x", requireProtocol(2), (c) => c.json({ ok: true }));
		const status = async (headers: Record<string, string>) => (await app.request("/x", { method: "POST", headers })).status;
		expect(await status({})).toBe(426);
		expect(await status({ [PROTOCOL_HEADER]: "1" })).toBe(426);
		expect(await status({ [PROTOCOL_HEADER]: "2" })).toBe(200);
		expect(await status({ "Sec-Fetch-Site": "same-origin" })).toBe(200);
	});
});
