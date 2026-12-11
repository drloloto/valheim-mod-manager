# From Play to standing in the world: where the time goes

Date: 2026-10-30. Question: Play in the client until the player stands on the server takes 2–3 minutes with the
same 27 mods, the same character and the same server every time. Where does the time go, and what can be cut?

## Method

- Bench profile: a copy of the Default profile (27 plugins, BepInExPack 5.4.2351, Valheim 1.0.21) in
  `<workspace>\vmm-launch-bench` (outside the repository and outside `%APPDATA%`), plus the
  LogTimestamps plugin rebuilt with GUID `0.logtimestamps` so it loads first and stamps every plugin.
- `bench.ps1` starts `valheim.exe` directly with Doorstop, polls `Player.log` every 100 ms for milestones and stops
  the game by PID at the main menu. The `Probe.cs` in the bench copy of the plugin adds up the time all plugins spend in
  `ConfigFile.Save`, `AssetBundle.LoadFrom*`, `AssetBundle.LoadAsset*` and Harmony `PatchProcessor.Patch`.
  `LAUNCHPROBE_DEFER=1` skips every `ConfigFile.Save` while the chainloader runs and saves each file once on the
  first frame.
- The connect phase comes from the owner's real session on 2026-10-29 (`Player.log`, Valheim's own second-precision
  stamps), joining the production server from the main menu. Nothing was connected to a server for this research.

## Launch → main menu (seconds after process start)

| variant                        | chainloader done |    main menu |
| ------------------------------ | ---------------: | -----------: |
| vanilla (no BepInEx)           |                – |       8.5–12 |
| 27 mods, console on (as today) |     40 / 43 / 47 | 49 / 53 / 57 |
| 27 mods, console off           |     38 / 39 / 41 | 47 / 49 / 50 |
| 27 mods, config saves deferred |      25.2 / 25.5 |  34.3 / 34.8 |
| + bundles from the LZ4 cache   |      13.6 / 14.3 |  22.5 / 23.2 |

`steam.exe -applaunch` (how the client starts the game) adds 2.5 s when Steam already runs.

The game window only appears when the chainloader is done: BepInEx runs every plugin's `Awake` from
`GameObject..cctor` before Unity draws the first frame. The "BepInEx window" is the 40–45 s of plugin `Awake`s.

### What the plugins do in those 40 s

| cost                                         | time   | note                                                                |
| -------------------------------------------- | ------ | ------------------------------------------------------------------- |
| `ConfigFile.Save`, 4,179 calls               | 14.5 s | OdinArchitect alone: 2,669 saves of a 287 KB cfg, 12.6 s            |
| `AssetBundle.LoadFrom*`, 11 bundles          | 11.5 s | mostly Warfare (174 MB dll) and Monstrum (117 MB dll), from streams |
| `AssetBundle.LoadAsset*`, 1,519 calls        | 2.5 s  |                                                                     |
| Harmony patching, 360 patches                | 1.0 s  | patching is not the problem                                         |
| everything else (prefabs, Jotunn, EpicLoot…) | ~10 s  |                                                                     |

Per plugin with saves deferred: Warfare 7.6 s, Monstrum 5.3 s, EpicLoot 3.1 s, OdinArchitect 1.7 s (was 14.4 s).

Why every start redoes it: Harmony patches are generated code in memory and cannot be stored. But the time
goes into content work, not into patching. Configs are written once per `Bind` because
`SaveOnConfigSet = true` (the BepInEx default), and compressed bundles are unpacked again on every start.

### The bundles: LZMA in one block

Reading the UnityFS headers embedded in the DLLs (`scratchpad/bundles.ps1`, `blocks.ps1`):

| mod      | bundle                    | blocks                                 | unpacked |
| -------- | ------------------------- | -------------------------------------- | -------- |
| Warfare  | 173 MB, embedded resource | 1 block, LZMA                          | 413 MB   |
| Monstrum | 116 MB, embedded resource | 1 block, LZMA                          | 265 MB   |
| EpicLoot | 20 MB + 40 MB from memory | 128 KB blocks, LZ4HC (the fast layout) | –        |

A single LZMA block has to be decoded completely, single-threaded, before the first asset is available: 678 MB
at ~55 MB/s is the 11.5 s. `AssetBundle.LoadFromStream` from an embedded resource adds managed read callbacks on
top. LZ4 bundles in 128 KB blocks are opened by header and decoded per block on `LoadAsset`.

Measured fix: the probe copies each stream bundle to `BepInEx/cache/vmm-bundles/<length>-<hash of first 64 KB>.raw`
and, after the chainloader, `AssetBundle.RecompressAssetBundleAsync(raw, dst, BuildCompression.LZ4Runtime)`
(Unity's runtime API, present in 6000.0.75) converts it once in the background: Warfare 8.8 s, Monstrum 4.3 s,
total 13.3 s, run while the menu is up. On the next start the hook on `LoadFromStream` answers with
`LoadFromFile(dst)`: 9 cache hits in 63 ms, bundle loading 11.5 s → 0.1 s, `LoadAsset*` unchanged at 2.8 s. On
disk: 260 + 174 MB (LZ4 is bigger than LZMA, by design). Per plugin afterwards: EpicLoot 2.9 s, Warfare 1.4 s,
OdinArchitect 1.1 s, Monstrum 1.1 s; all 27 `Awake`s together 11.0 s (were 37.4 s).

Pitfall found on the way: plugins keep loading bundles after the first frame, so the pending list must be drained,
not enumerated. And the game sets `Application.backgroundLoadingPriority` to BelowNormal in the menu; the probe
raises it to High while recompressing.

Alternative producer: the client (Rust) repacks at install time, no first-run cost. The format is small (header,
LZ4-compressed blocks info, data blocks; `lzma-rs`/`lz4_flex`), but the in-game API is the format-exact reference,
so start with it and keep Rust as a follow-up if the one-time 13 s matter.

## Main menu → spawned (2026-10-29, production server)

| phase                                             | time  | cause                                                                            |
| ------------------------------------------------- | ----- | -------------------------------------------------------------------------------- |
| menu, character, server list, password            | human | 1 s on that day; usually 10–20 s of clicks                                       |
| backend lookup ("Backend not retreived yet" ×20)  | 8 s   | `JoinServer` asks PlayFab for a lobby with that IP before it falls back to Steam |
| main scene + Jotunn prefabs                       | 3 s   |                                                                                  |
| connect, version check, ServerSync, EpicLoot push | 7 s   | not resolved at second precision; needs one stamped join                         |
| "Generating new world minimap done [5457ms]"      | 5.5 s | a client never uses the minimap cache (below)                                    |
| respawn, zones around the spawn point             | 8 s   | `Spawned after 8.0`                                                              |

Minimap cache: `Minimap.Awake` sets the `cacheMinimap*` paths only if `ZNet.World != null`. On a client the world
arrives later with the peer info, so the paths stay empty. `TryLoadMinimapTextureData` then fails and
`SaveMapTextureDataToDisk` returns early. The 8 MB texture is computed again on every join (checked in the 1.0.21
`assembly_valheim`).

`-joinserverwithcharacter <host:port> <character> …` and `-password <pw>` are vanilla arguments
(`FejdStartup.ParseArguments`, 1.0.21): they select the character, set `m_instantStart` and join without the menu.
The check needs one more argument after the character, and the character must be in `characters_local`
(`FileSource.Local` is hard-coded).

## The join, measured against the test stack (2026-10-30)

Test server: the docker stack seeded with a fresh production snapshot (`prod-20261030`, the owner's one-time
permission, read-only), same 24 server mods as live. Client: the bench profile with saves deferred and the LZ4
cache, started with `-joinserverwithcharacter 127.0.0.1:2456 petra x -password …` (`join.ps1`), stopped by PID
8 s after the spawn so nothing is written to the character. Seconds from process start:

| milestone               | manual join, real profile (owner, 08:42) | instant join | + fast spawn, saves deferred |
| ----------------------- | ---------------------------------------- | -----------: | ---------------------------: |
| chainloader done        | –                                        |         14.3 |                         14.5 |
| backend determined      | character + 12 s PlayFab lobby search    |         22.7 |                         22.4 |
| ZNet start (connecting) | +4 s                                     |         27.0 |                         26.8 |
| version check           | +1 s                                     |         27.7 |                         27.5 |
| client got keys         | +6 s                                     |         34.2 |                         33.9 |
| minimap done            | +6 s                                     |         40.2 |                         39.6 |
| spawned                 | +8 s                                     |         48.3 |                         44.4 |

Findings, each with its evidence:

- **PlayFab lobby search: gone with the instant join.** `JoinServer()` runs from `Awake`, before PlayFab is
  logged in, so `FejdStartup` takes the Steamworks branch directly; no "lobby matching search" line in the log.
  From the menu the same join spends 12–14 s in `ZPlayFabMatchmaking.FindHostByIp` (two lobby searches, then
  the fail callback). A prefix on `FindHostByIp` that calls the fail callback at once covers the menu path too,
  for servers the client knows are Steam-only.
- **"Spawned after 8.02" is a constant.** `Game.m_respawnLoadDuration = 8f` (public field); the condition is
  `m_respawnWait > 8 && ZNetScene.IsAreaReady(point)`. Set to 0, the spawn comes at 4.40 s in three runs: that is
  when the area is actually ready. 3.6 s saved; the field is public, one assignment after `Game.Awake`.
- **Config saves during the join are small.** 427 saves, 1.1 s, 388 of them AdventureBackpacks. Deferred with a
  2 s flush: 1 s saved. Not the 6.5 s gap.
- **The 6.5 s between version check and keys is not the client and not the server computing.** The server
  logs "sending global keys" 0.13 s after the connection; the client logs "client got keys" 7 s later, then
  admin status, EpicLoot's 14 pushed files and Jotunn's data arrive within 0.3 s. Both sides are silent in
  between. The game pins Steam networking to **153,600 B/s** (`ZSteamSocket.RegisterGlobalCallbacks`,
  `k_ESteamNetworkingConfig_SendRateMin/Max`, both ends) and the server starts streaming the ZDOs around the
  spawn point right after the peer info: 6.5 s × 150 KB/s ≈ 1 MB queued ahead of the small RPCs. Measured
  below with bytes per second on the client and a raised rate on the test server.
- **Minimap cache for clients needs its own check.** With the paths set, the game wrote the four files
  (4.5 MB) but rejected them on the next join: the client's `World` is built from the peer info without a
  world version, and `TryLoadMinimapTextureData` compares that. The probe now loads the files itself when the
  seed matches (`worlds_local/<world name>/`, the same place and format the game uses).
- The start scene is still loaded (8 s from chainloader done to backend determined: scene load, localization,
  `FejdStartup.Awake`), the main scene 3 s after that. Vanilla has the same cost.

Second round (`suite6.ps1`, network probe on both ends; `suite7.ps1`, stall probe):

| milestone       | instant join | + fast spawn | + minimap cache, send rate 1 MB/s both ends |
| --------------- | -----------: | -----------: | ------------------------------------------: |
| version check   |         27.7 |         27.5 |                                 27.7 / 27.6 |
| client got keys |         34.2 |         33.9 |                                 34.3 / 34.0 |
| respawn starts  |         40.4 |         40.2 |                                 35.1 / 34.8 |
| spawned         |         48.3 |         44.4 |                             **39.2 / 39.1** |

- **Minimap cache works: 167–269 ms instead of 5.5 s.** The files the game writes, in `worlds_local/<name>/`,
  checked by seed only.
- **The 6.5 s before the keys is not bandwidth.** With the send rate raised to 1 MB/s on server and client the
  gap is unchanged. The client's byte counter (`ZSteamSocket.Recv`) shows 14 KB in the first 0.3 s after
  connecting, then nothing for 7 s, then 550–600 KB (441 KB ZDOs in 54 packages) within one second once the
  keys are processed; the ZDOs around the spawn point take ~0.7 MB in total and arrive at up to 500 KB/s. The
  counter runs from `Update`, so a silent counter means the main thread did not run: something on the client
  blocks for ~7 s after the peer info, and the queued packets are read in one go afterwards. Not the config
  saves (deferred, still 6.3 s). Candidates: the `SettingChanged` handlers behind the 1,050 ServerSync values of
  Warfare's ItemManager; measured next with per-RPC and per-config-file timers.
- SteadyFrame (community, closed source, decompiled by the fork) shows a second limiter for ZDO streaming:
  `ZDOMan.SendZDOs` adds at most 10,240 B per round while the send queue is below that. It did not matter here
  (the ZDOs came through fast once the client read), but it will for a slower link; keep in mind for later.
- **The 6.4 s has a name: the client's `ZNet.RPC_PeerInfo` handler** (`suite7`/`suite8`, per-RPC timer: "RPC
  PeerInfo took 6396 ms", one 7,090 ms frame; `SettingChanged` handlers 0 ms, so ServerSync is innocent).
  Inside it, vanilla code only:
  - `WorldGenerator.Initialize(world)` → `Pregenerate()`: lakes, rivers, streams placed and rasterized into the
    river grid from the seed: **2.3 s**.
  - `AltBiomeWorldData.VerifyBiomeData(world)`: `GenerateBiomePoints` evaluates biome and height for
    2048 × 2048 = 4.2 million points, **3.6 s**, then `GenerateSectors` (flood fill) **0.45 s**. The game has
    `SaveCache`/`TryLoadCache` for exactly this data (`<world>_biomedatacache.bin`) but no caller; `VerifyBiomeData`
    deletes the file and regenerates. Every join, every server start (`ZNet.cs:464` and `:1117`).
    Both are pure functions of seed and generator version. Measured caches (`BiomeCache.cs`, `RiverCache.cs`,
    files under the game's `cache/` folder keyed by name/seed/version): biome points from disk in 73 ms (20 MB raw
    heights + biomes) plus the sector pass 481 ms; `VerifyBiomeData` 4.07 s → 0.55 s, `RPC_PeerInfo` 6.4 s →
    2.9 s, spawned at **35.5 s**. With the river cache as well (`suite10`: 117 lakes, 159 rivers, 2,083 streams,
    24,590 grid cells, 8.4 MB, read in 89 ms): `RPC_PeerInfo` **602 ms**, keys 0.6 s after the version check,
    spawned at **33.2 s**. First join after a mod/world change writes both caches (229 + 67 ms).

## ValPerfPatcher 1.0.27 (BarryWhite / skatefast29, MIT, source, updated 2026-10-29)

Measured on the same bench profile (`suite11`–`suite13`), our probe only counting, its own caches active:

|                                                           |                      our prototype |                                                                                ValPerfPatcher alone |
| --------------------------------------------------------- | ---------------------------------: | --------------------------------------------------------------------------------------------------: |
| config saves at startup                                   |              deferred, 45 ms flush |                                                                           held, written once (4 ms) |
| bundle loading                                            |                  95 ms (LZ4 cache) |                                      128 ms (its LZ4 cache, `BepInEx/cache/ValPerfPatcher/bundles`) |
| all 27 `Awake`s                                           |                             11.0 s |                                                                                              12.1 s |
| main menu                                                 |                      22.5 / 23.2 s |                                                                                       23.1 / 23.5 s |
| translation cache                                         |                                  – | applied, no measurable gain here (5 LocalizationManager copies; its 9 s figure is a 62-mod profile) |
| biome points on join                                      | disk cache 0.05 s + sectors 0.45 s |                                                         parallel on 8 threads 0.72–0.75 s + sectors |
| `RPC_PeerInfo` (with our river cache in both)             |                              0.6 s |                                                                                               1.3 s |
| spawned (with our river cache, minimap cache, fast spawn) |                      33.2 / 33.4 s |                                                                                       33.7 / 35.0 s |

So its startup work equals ours, its join work lacks the river cache (2.3 s), the minimap cache (5.3 s), the
fast spawn (3.6 s) and the Steam-only join; its biome fill is 0.7 s behind a disk cache and needs no file. It
also holds config saves during the world load and ends the hold on the server connection, handles
`ConfigFile.Reload`, and runs its startup hold on a dedicated server too. Its config hold is the more careful
implementation of the two. Found on the way: two bundle caches on the same hook load the same bundle twice
(`AssetBundle … can't be loaded`, then NullReferenceExceptions in the mods and a clutter error flood in the
world), so whichever mod ships a bundle cache must stand down when the other is present; ours did not, the
first ValPerfPatcher joins failed because of that. One of 16 fast-spawn joins hung after "Starting respawn"
(the area never became ready; the 8 s minimum would not have changed that); not reproduced.

Decision for the mod: ValPerfPatcher is the base for the startup side (config hold, bundle cache, translations)
and a dependency the client installs; our own work is the join side, which it does not have: river cache,
biome disk cache, minimap cache, fast spawn, Steam-only join, plus the client's instant join. Two ways to ship
that, to be chosen by the owner: a pull request to ValPerfPatcher (MIT, active, its README invites fixes and
its one-file-per-fix layout with stand-down checks fits ours), or a small own mod `LaunchBoost` with those five
fixes that stands down for any of them ValPerfPatcher adds later.

## Where it stands (2026-10-30, end of day)

Process start → standing in the world, test stack, same 27 mods, nothing clicked:

| step                            | today (menu path) | measured, all levers |
| ------------------------------- | ----------------: | -------------------: |
| Steam `-applaunch`              |             2.5 s |                  0 s |
| plugins (chainloader)           |           40–47 s |               14.5 s |
| start scene → backend           |     ~8 s + clicks |                  8 s |
| PlayFab lobby search            |           12–14 s |                  0 s |
| main scene → connected          |             4.5 s |                4.5 s |
| PeerInfo (rivers, biome points) |             6.4 s |                0.6 s |
| keys → respawn (minimap)        |             5.5 s |                0.8 s |
| respawn → spawned               |             8.0 s |                4.4 s |
| **total**                       |     **~95–110 s** |           **33.2 s** |

What is left is the game itself: 8 s start scene, 4.5 s main scene, 4.4 s until the zone is ready, and 14.5 s of
plugin `Awake` work that is real content (EpicLoot 2.9 s, Warfare 1.4 s, Odin 1.1 s, Monstrum 1.1 s, Jotunn,
2.8 s of asset deserialization). Further gains there are in the single seconds and belong to the mod authors
(texture compression, lazy loading) or to skipping the start scene, which this research did not try.

Rejected: keeping the game process warm between sessions (the owner: "das macht kein Mensch"); PlayFab stubbed
out entirely (too much hangs on it, and the instant join avoids the lookup anyway); DLL resource stripping and
texture recompression of closed-source mods (≤2 s, own projects).

Artifacts: bench folder `<workspace>\vmm-launch-bench\` (outside the repository: profile copy,
`bench.ps1`, `join.ps1`, `suite*.ps1`, `results.csv`, `join-results.csv`, all logs); probe sources in
`…\lts-src\src\` (`Probe.cs`, `JoinProbe.cs`, `NetProbe.cs`, `StallProbe.cs`, `PeerInfoProbe.cs`, `BiomeCache.cs`,
`RiverCache.cs`): the prototype of the patcher in the spec `2026-10-30-launch-boost.md`. The owner's game got
two cache files in `AppData\LocalLow\IronGate\Valheim\cache\` (`*.vmmbiome`, `*.vmmriver`, 28 MB) and the
minimap cache in `worlds_local\PetersWelte\`; the test server ran the probe plugin once (send rate raised), its
files are removed again and vanish at the next container restart.

- Server side: the test server's own startup spends **87 s in 4,189 config saves** on the docker bind mount
  (same `SaveOnConfigSet` mechanism, slow filesystem). The same deferral on the server would cut its restart
  from ~2 min to under a minute; relevant for the companion's update/restart path, not for the join.

## Levers, by size

| lever                                                                                             | saves                     | where                         | status              |
| ------------------------------------------------------------------------------------------------- | ------------------------- | ----------------------------- | ------------------- |
| defer `ConfigFile.Save` during the chainloader, save once on frame 1                              | 14–15 s                   | small plugin the client ships | measured            |
| join from the client: character and server picked there, `-joinserverwithcharacter` + `-password` | the clicks + 12 s PlayFab | client launch args            | measured            |
| skip the PlayFab lookup for a server the companion reports as Steam-only (menu path)              | 12–14 s                   | same plugin, hint from client | code read, untested |
| `Game.m_respawnLoadDuration = 0` (spawn when the area is ready instead of after 8 s)              | 3.6 s                     | same plugin                   | measured            |
| client-side minimap cache keyed by world name + seed, own validity check                          | ~5 s                      | same plugin                   | built, measuring    |
| raise the Steam send rate above the game's 150 KB/s (server side; client side for uploads)        | up to 6 s                 | server plugin / companion     | measuring           |
| defer config saves during the join too (2 s flush)                                                | 1 s                       | same plugin                   | measured            |
| LZMA bundles recompressed once to LZ4 on disk, served through `LoadFromFile`                      | 11.4 s                    | same plugin                   | measured            |
| start `valheim.exe` directly instead of `steam.exe -applaunch` (Steam running)                    | 2.5 s                     | client                        | measured (bench)    |
| BepInEx console off                                                                               | ~2 s                      | BepInEx.cfg                   | measured            |

Today: ~2.5 + ~52 + clicks + ~33 ≈ 90–100 s plus the clicks. Measured levers only (saves, bundles, direct
start): ~0 + ~23 + clicks + ~33 ≈ 56 s plus the clicks. With the code-read join levers on top: ~23 + ~19 ≈ 42 s,
no clicks. The floor with these mods is the vanilla menu (8.5–12 s) plus ~11 s of plugin work that is real
content (EpicLoot's JSON and prefabs, Jotunn, 2.8 s of asset deserialization).

"Compile the configs once": not needed. After deferral the whole config work of all plugins is the one flush
(45 ms) plus the `Bind` calls themselves (inside the remaining `Awake` times, well under a second in total). What
is worth adding: skip the flush for a file whose text did not change, so configs stop getting rewritten on every
start and their mtimes stay meaningful for the client's config views.

## Shape of the fix: one BepInEx patcher the client ships

`BepInEx/patchers/VMM.LaunchBoost.dll` in every profile (patchers run before any plugin, so load order is not a
question):

1. `Initialize()`: Harmony prefix on `ConfigFile.Save` (deferred while loading), postfix on `Chainloader.Start`
   flushes the changed files (skip unchanged text).
2. `AppDomain.AssemblyLoad` hook: when `UnityEngine.AssetBundleModule` loads, patch `LoadFromStream`/`LoadFromMemory`
   for the bundle cache; when `assembly_valheim` loads, patch `Minimap` (cache paths for clients) and
   `ZPlayFabMatchmaking.FindHostByIp` (skip when the client says the server is Steam-only).
3. The client passes the hints as launch arguments or environment variables, and `-joinserverwithcharacter`.

Cache invalidation is by content (length + hash), so a mod update produces a new key and the old file can be
swept by the client.

## Open

- One join with LogTimestamps in the real profile, to break up the 7 s connect/ServerSync phase.
- Risks of deferring saves: a plugin that reads its own cfg file from disk during `Awake` sees the old content.
  In the deferred runs all plugins loaded (0 failed) with the same 2 error lines as a normal start, and the flush
  took 45 ms. Not yet checked: that the cfg
  files after the flush match a normal start byte for byte, and how the plugins behave in play.
