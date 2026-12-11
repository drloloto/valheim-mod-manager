# Contract between the Mod Manager and the companion

The two are released on their own schedule (`v*` and `companion-v*` tags). What keeps them from breaking each
other is one integer, the **protocol**, not the app versions.

- `contract.json` holds the numbers this repository's `main` speaks. `fixtures/` holds one example of every
  document that crosses the line.
- Both sides carry the numbers as constants (`apps/client/src-tauri/src/compat.rs`,
  `apps/companion/src/protocol.ts`). Their tests read this folder, so a side that drifts turns CI red.

| Document                                  | Direction          | Carries                         |
| ----------------------------------------- | ------------------ | ------------------------------- |
| `GET /api/manifest`, `GET /api/status`    | companion → client | `protocol`, `minClientProtocol` |
| `server.json` (sealed, in the gist)       | companion → client | `protocol`, `minClientProtocol` |
| requests that change the server over HTTP | client → companion | header `X-VMM-Protocol`         |
| `release.json` (sealed, in the gist)      | client → companion | `protocol`                      |

A missing number means 1: releases from before the check (client and companion 0.4.x).

## What happens on a mismatch

The client checks before it reads anything else of a document. It adopts and publishes nothing, leaves the
profile as it is, and says which side needs the update. Playing stays possible. The companion answers a
client that is too old with `426 Upgrade Required`, or marks its gist release `rejected`.

## When to raise the numbers

Adding an optional field changes nothing. Removing or renaming a field, changing its meaning, or requiring a
new one is a breaking change:

1. Raise `protocol` here and in both constants, and update the fixtures.
2. Raise `minClientProtocol` when the companion no longer understands older clients, and
   `minCompanionProtocol` when the client no longer understands older companions. Keep them as low as they
   can be: every raise forces people to update.
3. Clients before 0.6.0 do not know the check. A companion that stops supporting protocol 1 must also stop
   answering the old routes (`410 Gone`).
