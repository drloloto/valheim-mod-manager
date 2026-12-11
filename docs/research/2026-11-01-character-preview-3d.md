# Character and world selection in the client, with a 3D character preview

Status: **parked** (2026-11-01). Discussed, not built. Nothing here was verified against the current game build.

## Idea

Pick character and world in the client before launch (extends the existing `+connect` launch), and show the
character as a rotatable 3D model, like the inventory view of the Extended Inventory mod.

## Findings

- Character data is readable offline: `LocalLow\IronGate\Valheim\characters_local\*.fch` (cloud: `characters\`)
  is a `ZPackage` with name, id, stats, appearance (model, hair, beard, skin and hair colour), inventory with
  equipped flags, skills, and per-world explored map and pins. Worlds: `worlds_local\*.fwl` (name, seed, UID).
  Read only, never write.
- Selecting a character or a local world on launch needs a small `FejdStartup` patch; vanilla has no argument.
- Pre-selection saves the click and wait at the selection screen, not loading time (menu and `ZNet` still
  initialise). Measure before claiming a gain.
- A screenshot portrait was rejected: a modern client needs real 3D.
- "Few assets" holds for body, hair and beard; equipment is an open catalogue (hundreds of vanilla items plus
  every mod's bundles), and it is what makes the character recognisable.

## Options for 3D

1. **Client extracts assets** from `valheim_Data` and mod bundles and assembles the character from `.fch`:
   re-binding armour to the skeleton, hide-hair rules, every mod bundle format, Valheim shaders in three.js.
   Large and brittle across game and mod updates. Rejected.
2. **Game exports the assembled character as glTF** (preferred if resumed): a BepInEx plugin writes one `.glb`
   per character on logout from the player's `SkinnedMeshRenderer`s after `VisEquipment`. Modded armour comes
   for free; appearance only changes in game, so the export is current; a newer `.fch` marks it stale. The
   client shows it with Threlte next to the `.fch` data.

## Open questions for a spike

1. Reading non-readable meshes at runtime (`Mesh.GetVertexBuffer` or `BakeMesh`); textures via a
   `RenderTexture` blit.
2. How close standard PBR in three.js gets to Valheim's shaders (skin tint, hair).
3. File size per character (1k textures, WebP or KTX2).

Assets are exported locally from the player's own install and never distributed.

## Related, independent of 3D

A map preview per character and world: explored bitmap and pins from `.fch`, biome map generated from the seed
(Perlin noise must match Unity bit for bit). Needs no mod.
