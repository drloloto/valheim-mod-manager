# Launch boost: plan

Spec: [2026-10-30-launch-boost.md](../specs/2026-10-30-launch-boost.md). Prototype code (measured, not
production): `<workspace>\vmm-launch-bench\lts-src\src\` (`Probe.cs`, `JoinProbe.cs`,
`BiomeCache.cs`, `RiverCache.cs`, `NetProbe.cs`).

## Revision (same day): ValPerfPatcher is the base

After measuring ValPerfPatcher 1.0.27 (spec, "Revision"): A2, A3 and the send rate are dropped (ValPerfPatcher
does them; a second bundle cache conflicts). A1, A4, A5 stay and become a plain BepInEx plugin, not a patcher
(no load-order need any more). The repository is a separate one (`<workspace>\valheim-LaunchBoost`,
own git, Thunderstore manifest, MIT), or the fixes become a pull request to ValPerfPatcher; in the client
(B) ValPerfPatcher becomes the profile dependency the client installs, next to this mod if it exists.

Decision 2026-10-30 (owner): no own mod now. The four join fixes (A4, A5 minus the Steam-only join) become a
pull request to ValPerfPatcher, prepared in `<workspace>\ValPerfPatcher` (git-ignored `CLAUDE.md`
and `.claude/pr-join-fixes/` carry the brief, prototypes and measurements). Part A below is kept as the record of
what was measured; only part B (client) and the two reserved items (Steam-only join, instant join) remain for
this repository.

## A. The patcher (`apps/launchboost/`, C#, net48, BepInEx 5 patcher)

- [ ] A1 Project skeleton: `VMM.LaunchBoost.csproj` referencing BepInEx, 0Harmony, UnityEngine.CoreModule,
      AssetBundleModule, assembly_valheim, assembly_utils, Steamworks.NET from the game folder
      (`Environment.props`, like `valheim-LogTimestamps`); patcher entry (`TargetDLLs` empty, `Initialize`,
      `Finish`), `AppDomain.AssemblyLoad` dispatcher, config file with one switch per feature, a log source.
- [ ] A2 Deferred config saves: `ConfigFile.Save` prefix/postfix, `Chainloader.Start` postfix flush with
      unchanged-text skip, 2 s flush after loading. Test: the cfg files after a start are byte-identical to a
      normal start.
- [ ] A3 LZ4 bundle cache: stream and memory variants, key, raw copy, recompress coroutine (priority High,
      drained list), sweep of unreferenced keys. Test: Warfare/Monstrum from cache, a damaged cache file.
- [ ] A4 Biome point cache and river cache (from the prototypes; add the sector pass to the biome cache if it
      is worth the 0.45 s). Test: seed change → regeneration.
- [ ] A5 Minimap cache for clients, fast spawn, Steam-only join prefix, send rate switch (default off).
- [ ] A6 Build and pack: `vp run --filter @vmm/launchboost build` producing the dll; the client's Rust side
      installs it into `BepInEx/patchers/` of every profile on profile creation and on client update (version
      stamp in `profile.json`), removes it when the switch in the settings is off.
- [ ] A7 Bench: `bench.ps1` and `join.ps1` moved into `apps/launchboost/bench/`, run before and after; numbers
      into the research doc.

## B. The client (`apps/client`)

- [ ] B1 `launch_game`: start `valheim.exe` directly with the Doorstop arguments (keep `steam.exe -applaunch`
      as a fallback when Steam is not running: start Steam, wait, then the exe).
- [ ] B2 Per-profile play settings: character (from `characters_local`, listed by the Rust side), server
      (linked companion server, or host:port + password + Steam-only flag entered by hand). Stored in the
      profile, password in the OS keyring like the sync secrets.
- [ ] B3 "Play" with a stored choice adds `-joinserverwithcharacter … -password …` and the Steam-only hint
      (`VMM_STEAM_ONLY=1` in the environment of the game process); without one it starts to the menu.
- [ ] B4 Settings: switch for the patcher (default on), a "clear caches" action (bundle, biome, river, minimap).
- [ ] B5 Mock preview and `mock:audit` for the play settings; `vp run ci`.

## C. Later

- Server-side use of the patcher in the companion image (config saves, pregeneration at start).
- Companion reports the server's backend and seed so the client can pre-warm caches before the first join.
