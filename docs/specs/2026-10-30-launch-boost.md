# Launch boost: from Play to the world in 30 seconds

Date: 2026-10-30. Research: [2026-10-30-launch-to-world-timing.md](../research/2026-10-30-launch-to-world-timing.md).
Status: decided, measured on the bench profile and the test stack; to be built.

## Goal

A player with a settled mod set, one character and one server presses Play in the client and stands in the
world without touching the game's menus. Measured today: 95–110 s plus the clicks. Measured with every lever
of this spec on the owner's 27 mods: 33 s. Nothing in the game is modified on disk, nothing changes for a
profile without the patcher, and a closed-source mod needs no cooperation: every hook sits on BepInEx, Unity or
the game, not on a mod.

## Two pieces

### 1. `VMM.LaunchBoost`, a BepInEx patcher the client puts into every profile

`BepInEx/patchers/VMM.LaunchBoost.dll`. A patcher runs before any plugin, so load order is not a question;
hooks on Unity and game assemblies are applied from an `AppDomain.AssemblyLoad` handler when the assembly
appears. One Harmony instance, one config file (`BepInEx/config/vmm.launchboost.cfg`), every feature a switch.

| feature                | what                                                                                                                                                                                                                                                                                                                                             | measured       |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------- |
| deferred config saves  | `ConfigFile.Save` is a no-op while the chainloader runs; `Chainloader.Start` postfix flushes each touched file once, skipping files whose text did not change. After loading: collect, flush every 2 s.                                                                                                                                          | 14.5 s + 1 s   |
| LZ4 bundle cache       | `AssetBundle.LoadFromStream/LoadFromMemory` prefix: key = length + hash of the first 64 KB; hit → `LoadFromFile(cache)`; miss → copy the raw bundle next to it and `RecompressAssetBundleAsync(LZ4Runtime)` after the first frame with `backgroundLoadingPriority = High`, pending list drained, never enumerated. `BepInEx/cache/vmm-bundles/`. | 11.4 s         |
| biome point cache      | `AltBiomeWorldData.VerifyBiomeData` prefix: `<cache>/<world>_<seed>_<genver>.vmmbiome` (raw heights + biomes, 20 MB) → `GenerateSectors` only; postfix writes it after a miss.                                                                                                                                                                   | 3.6 s          |
| river cache            | `WorldGenerator.Pregenerate` prefix: `<cache>/rivers_<seed>_<genver>.vmmriver` (lakes, rivers, streams, river grid) → skip; postfix writes it after a miss.                                                                                                                                                                                      | 2.3 s          |
| minimap cache (client) | `Minimap.TryLoadMinimapTextureData` prefix: set the four paths and `m_saveDirectory` to `worlds_local/<world>/`, load the game's own files when the seed matches, else let the game generate and save.                                                                                                                                           | 5.3 s          |
| fast spawn             | `Game.Awake` postfix: `m_respawnLoadDuration = 0`; the spawn then waits for `IsAreaReady` alone.                                                                                                                                                                                                                                                 | 3.6 s          |
| Steam-only join        | `ZPlayFabMatchmaking.FindHostByIp` prefix: when the launch says the server is Steam-only, call the fail callback at once (Steamworks backend, no lobby search). Only for the menu path; the instant join never reaches it.                                                                                                                       | 12–14 s (menu) |
| send rate (optional)   | `ZSteamSocket.RegisterGlobalCallbacks` postfix: Steam send rate from config instead of the game's 153,600 B/s. Measured no effect on the join here; kept as a switch for slow links, default off.                                                                                                                                                | 0              |

Cache keys are content or seed based: a mod update, a new world or a new generator version produces a new file
and leaves the old one; the client sweeps files whose key is no longer referenced. Every cache miss falls back
to the game's own code path; every cache read is wrapped, a damaged file is ignored and rewritten.

The same patcher works on the dedicated server (config saves: 87 s on the test stack's bind mount; biome and
river pregeneration at every start). The companion image can carry it; out of scope for the first release.

### 2. Play in the client: launch with character and server

The client starts `valheim.exe` directly (Steam must run; the game checks the app id itself) instead of
`steam.exe -applaunch` (2.5 s), with Doorstop as today plus:

```
-joinserverwithcharacter <host:port> <character> x -password <password>
```

These are vanilla arguments (`FejdStartup.ParseArguments`): the character is selected, `m_instantStart` set, the
join starts from `Awake`, before PlayFab is logged in, so the Steamworks backend is used directly. The character
must exist in `characters_local` (the argument reads `FileSource.Local` only): the client lists local
characters; a cloud-only character is shown with the hint to move it to local once in the game's save manager.

UI: the profile card gets a "Play" that remembers character and server (per profile: character name, server =
the linked companion server's address and password, or a manually entered one). Without a stored choice the
button starts the game to the menu as today. The server's backend (Steam-only or crossplay) comes from the
companion where linked; the manual entry has a checkbox.

The password goes on the command line of the game process, as the game itself expects it; it is not logged
by the client and not written anywhere else.

## Revision after ValPerfPatcher (same day)

ValPerfPatcher 1.0.27 (MIT, maintained) already does the startup side of this spec as well as the prototype:
config hold (also during world load, Reload-safe, on servers too), LZ4 bundle cache, translation cache. Measured
equal to ours (see the research doc). The mod therefore shrinks to the join side, with ValPerfPatcher as a
dependency the client installs into every profile:

| kept in our mod                         | measured                                                                  | ValPerfPatcher has     |
| --------------------------------------- | ------------------------------------------------------------------------- | ---------------------- |
| river cache                             | 2.3 s                                                                     | no                     |
| biome disk cache                        | 0.7 s over its parallel fill                                              | parallel fill (0.75 s) |
| minimap cache (client)                  | 5.3 s                                                                     | no                     |
| fast spawn                              | 3.6 s                                                                     | no                     |
| Steam-only join                         | 12–14 s menu path                                                         | no                     |
| deferred saves, bundle cache, send rate | dropped: ValPerfPatcher's, and a second bundle cache conflicts (measured) | yes                    |

Every fix stands down with a log line when ValPerfPatcher (or another mod) hooks the same method. Whether these
five go upstream as a pull request to ValPerfPatcher or into an own Thunderstore package `LaunchBoost` is the
owner's call; the client side (direct start, `-joinserverwithcharacter`, character and server per profile,
dependency installation) is the same either way.

## Not in this spec

Keeping the game process warm between sessions (rejected by the owner), stubbing PlayFab out, rewriting
closed-source mods (resource stripping, texture recompression), skipping the start scene, server-side ZDO
send budget (`SendZDOs`, 10,240 B per round; measured irrelevant on LAN, note for slow links).

## Verification

The bench scripts (`vmm-launch-bench\bench.ps1`, `join.ps1`) are the reference: process start to main menu
and to "Spawned after" on the test stack, three runs each, with and without the patcher. Acceptance: menu
≤ 25 s, spawned ≤ 35 s on the owner's profile; every cache miss path exercised once (fresh profile, changed
seed, deleted cache folder); a damaged cache file logs a warning and the join succeeds.
