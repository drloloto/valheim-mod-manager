// The protocol check between this companion and the Mod Manager (contract: packages/companion-api).
import type { Context, Next } from "hono";

/** What this companion speaks. Raised only for breaking changes; see packages/companion-api/README.md. */
export const PROTOCOL = 1;
/** The oldest Mod Manager protocol this companion still accepts. */
export const MIN_CLIENT_PROTOCOL = 1;
export const PROTOCOL_HEADER = "X-VMM-Protocol";

/** Goes into every document a client reads: the client checks it before anything else. */
export const declared = { protocol: PROTOCOL, minClientProtocol: MIN_CLIENT_PROTOCOL };

/** Why a client of this protocol is refused, or null. Clients from before the check send nothing: protocol 1. */
export function refuseClient(protocol: unknown, min = MIN_CLIENT_PROTOCOL): string | null {
	const n = Number(protocol ?? 1);
	if (Number.isInteger(n) && n >= min) return null;
	return "This server needs a newer Mod Manager. Update the app and publish again; nothing was changed.";
}

/** Guards the routes that change the server. The companion's own page is served by the same build and always fits. */
export function requireProtocol(min = MIN_CLIENT_PROTOCOL) {
	return async (c: Context, next: Next) => {
		if (c.req.header("sec-fetch-site") === "same-origin") return next();
		const refused = refuseClient(c.req.header(PROTOCOL_HEADER), min);
		return refused ? c.json({ error: refused, ...declared }, 426) : next();
	};
}
