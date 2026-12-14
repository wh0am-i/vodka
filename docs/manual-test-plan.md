# Manual validation plan

The owner performs game launches. Begin after the baseline and candidate pass their non-game checks and after the save backup and deployment checks in the [security review](security-review.md). Keep a rollback copy of the selected runtime. Use the regular CoopSplitscreenVodka launcher in a separate test environment with a new disposable profile and synthetic or newly generated data. Keep the active launcher's data root, profile and bindings intact. Never use or alter production saves, even for a baseline launch.

## Native checks before deployment

Use a Windows runner on the runtime host with read-only source and dependency inputs, a dedicated output directory, a disposable profile, and no access to credentials, production data or the network. Verify the boundary before compiling. Record the pinned source commit, MSVC Rust and SDK versions, feature flags and built binaries. Run the normal workspace regression suite and release CPU build for the selected configuration after auditing the build-time inputs.

- Exercise `larp-hle` async cancellation, completion and termination alongside synthetic save reads and forced mapping failures. Verify that a previously mapped neighboring page still contains its fixture data after a failed join. Exercise leaf reparse handling in the synthetic save root.
- Exercise `larp-loader` exception diagnostics against reserved pages and unaligned stack reads, and verify TLS diagnostics in the diagnostics build. Exercise the DXIL validator's actual DLL selection and exit paths in a separate process.
- Use disposable D3D12 fixtures and the debug layer to check compute layouts, sampler copies and descriptor lifetimes, cached PSO fallback, and streaming release and trim. Include device-loss and resource-pressure cases where the fixture supports them.

## Startup and cache reuse

1. Record the build commit, GPU and driver version, title build, mods configuration and effective values of `LARP_CACHE_DIR`, `LARP_PIPELINE_CACHE_DIR`, `LARP_MODS_DIR`, `LARP_WARM_MANIFEST`, and `LARP_LAZY_PIPELINES` in a private note. This branch derives PSO storage from the cache root. It does not read `LARP_PIPELINE_CACHE_DIR`.
2. Allocate fresh, separate cache roots for the reference and candidate. In the test launcher configuration, set the cache root and verify the `shaders` and `pipelines` children remain inside it. Confirm from startup logs that no root refers to the existing production cache or save data. Keep workload, GPU, driver and launch settings the same for both builds. Set `LARP_WARM_MANIFEST=on` for normal runs. Keep lazy pipeline mode fixed when comparing equivalent runs.
3. For each build, record a cold launch, exit normally to allow writes to finish, and record three warm launches. Use the same route to the first interactable frame and save the logs privately. Record render-phase wait, shader hits and translations, manifest skips, PSO blob hits, driver-rejected blobs, fresh PSO compilations, peak RAM and VRAM, and worker/queue counters. If a metric is unavailable, mark it unavailable. Driver-private caches can stay warm even when VODKA's fixtures are cold.
4. In the candidate cache alone, use configuration **A**, then **B** with a different `LARP_MODS_DIR`, then **A** again. Verify each context gets its own manifest file and returning to A can skip compatible work. Verify each configuration supplies the intended mods and uses the same title build, GPU and driver. In a separate isolated run, `LARP_WARM_MANIFEST=verify` can rebuild descriptions to compare manifest names with computed blob keys.
5. Repeat A/B with overlapping launches only in a dedicated test environment with separate save and mods state and a deliberately shared disposable cache. Verify complete manifests and reusable blobs after both writers finish. Run missing, truncated, or driver-rejected cache cases against copies of the disposable fixture. Record whether each request recompiles safely and whether valid neighbor entries remain usable.

Use stock v0.7.2 as a separate reference with its own disposable cache for both v0.7.2 branches. Record an initial run and subsequent warm runs for each build. The first translation pass on old shader data uses the new VSH5 format. Count that separately from driver PSO creation. Label the version and cache history in each capture.

### PR #1314 follow-up

For stock v0.7.2 and `fix/pipeline-cache-v072`, use one disposable cache per executable and one disposable data root per series. Before each series, confirm the executable's adjacent `mods` folder and configured mod folder contain no native mods. Leave `LARP_MFG_UNLOCKER` unset and vary only `LARP_MNK` through four Play launches in the order `1`, `1`, `0`, `1`. Let startup reach the first interactive frame and exit normally after each launch. Expect the candidate's second, third and fourth launches to load the same manifest and skip records whose driver blobs remain compatible. Record a separate comparable stock series, with the same graphics settings, title build and workload.

In a second disposable cache, run Balanced Prepare Shaders followed by Play from the same candidate executable. Compare `pipeline warm manifest` load events and the manifest filenames. Check whether the preparation actually published entries before comparing Play, since only eligible pipeline work can contribute. For the CoopSplitscreenVodka configuration, use a separate fixture and keep its intended native mods configured. Check that switching between modded and mod-free contexts does not consume the same manifest. Use only previously reviewed native modules in the isolated fixture.

Capture the manifest-load event, the pipeline queue drain and the `cache reuse` summaries from startup and render phases. Report shader hits and misses, manifest skips, driver blobs loaded, driver refusals, fresh PSOs and failed or pending writes separately. Avoid adding cumulative checkpoint counters together. Test the native-mod configuration in a separate series, where the candidate keeps the conservative identity.

## Rendering, frame pacing, and input

After startup tests, record comparable steady-state passes along the same route. Capture frame times, P95/P99, average FPS, 1% lows, stutter frequency, available CPU/GPU utilization and peak memory. Keep capture tooling, graphics settings, frame generation and VRR state consistent. Compare repeated runs against the same baseline. Report absent instrumentation and any driver cache or thermal variation.

In the supported CoopSplitscreenVodka layout, verify F8 opens the existing menu once per press, controller assignment remains intact, and add/remove P2 returns to the original story state. Record the input devices, player routing, cameras, compositing and pause/focus behavior separately. Confirm any save read checks with expendable test data and keep production saves out of fault fixtures.
