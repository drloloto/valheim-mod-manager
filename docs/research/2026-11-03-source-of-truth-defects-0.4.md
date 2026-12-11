# Source-of-truth defects in 0.4.x (found 2026-11-03)

Status: findings, no code changed. Decision (owner, 2026-11-03): no 0.4.x patch; the fixes land in the
companion 0.5 refactor ([spec](../specs/2026-10-22-companion-0.5-identity-and-public-endpoint.md) section 12,
[plan](../plans/2026-10-22-companion-0.5-plan.md) phase B item 8).

## The case

`Azumatt-AzuExtendedPlayerInventory`: Thunderstore ends at 2.4.14 (2.6.6 answers 404 there), Hexium carries
2.4.14 → 2.6.6 (`https://cdn.hexium.gg/upload/11/2.6.6.zip`). The owner's profiles (read only, nothing written):

| profile       | role                                        | link                 | AzuEPI                                    |
| ------------- | ------------------------------------------- | -------------------- | ----------------------------------------- |
| `PetersWelte` | admin profile of the server                 | sync code (gist)     | 2.6.6, adopted 2026-10-31 11:05           |
| `Default`     | game profile: server mods + own client mods | companion URL (HTTP) | 2.6.4, `managed`, `pinned`, adopted 08:12 |

Both profiles name the same server but adopted different manifest hashes. Default shows no hint.

## Findings

1. **The download is correct today, by luck of the index.** The cached 2.6.6 zip is byte-identical to Hexium's
   (SHA-256 `699C88B5…2555C`). The store is not chosen from the profile but re-derived from the merged index on
   every resolve (`thunderstore.rs` `merge_into`, `download_url_of`).
2. **The profile does not record the store.** `"source": "thunderstore"` means "a store, not a local mod"
   (`models.rs` `Source { Thunderstore, Local }`). The name reads as "from Thunderstore"; nothing in the profile
   or the lock pins the store.
3. **Silent fallbacks pick another release.**
   - `resolver.rs:33` `find(version).unwrap_or(latest)`: a version missing from the index (Hexium switched off,
     stale cache, Hexium fetch failed) resolves to the newest known version — here 2.4.14 from Thunderstore —
     without an error.
   - `thunderstore.rs:54` `download_url_of`: an unknown version falls back to Thunderstore's URL pattern.
   - `server.rs:166`, `transfer.rs:329`: manifest entries built with `Store::Thunderstore` hard-coded.
   - No download is verified against a hash from the lock.
4. **Two transports for one server.** Default reads the companion over HTTP, PetersWelte the gist. Which one
   holds 2.6.6 was not verified (production is off limits; the owner decided to fix it in 0.5 instead). Either
   (A) the two transports disagree, and Default is "in sync" with a stale truth, or (B) Default's check fails
   (2 s / 4 s timeouts in `check_link`) and the failure is not shown clearly in the game profile.
5. **Three sealed `release.json` gists** exist on the owner's GitHub account (active 7 hours ago, yesterday,
   3 weeks ago). No profile or companion shows which gist it uses, so "the server" has up to three answers.
6. **Managed mods have no update hint by design** (`resolver::updates` skips `managed`); the server diff is
   the only signal for them, so any gap in the server check (finding 4) hides the change completely.

## Why it slipped through

The 2026-10 Hexium work was specified for the happy path (version on both stores, Hexium on, fresh index).
The failure cases — version only in one store, store switched off, stale index, two links to one server — were
never listed, so no test covered them. Rule for the refactor: every module that selects external data (store,
version, URL, server state) gets a "failure cases" list in its spec, each with a test written first; a missing
match is an error, never a default.
