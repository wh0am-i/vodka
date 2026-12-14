# Upstream integration progress

The active development base is v0.7.2 at `eeb86aeed707beb080e1be68b2aec411ac8d9cbd`. The history below records the earlier `dev/upstream-integration` branch, which started at v0.7.0 plus the per-identity warm manifest fix at `3a9ae0c75d36cb4768e3a78ff19524ea10c0bb00`. The fork's published `main` was `ad61e45734ef790fe2de3f16e425eb566e48fc2d` and upstream `main` was `18918459d5c196a6a7704b281de2ac7b06334567` when checked on 2026-12-13.

- The checkout was clean at the start. The existing detached v0.7.0 worktree is the reference for source comparisons. The adjacent CoopSplitscreenVodka checkout contained staged work and was inspected read-only.
- Fetched PR heads are available locally under `refs/audit/vodka/pr/NUMBER`. Use the documented PR head and actual merge base for future diffs. This is a shallow checkout, so older PRs can require their base or individual commits to be fetched separately.
- GitHub returned 694 PR records across seven pages, with 477 open, 217 closed and 14 merged among the closed records. The supplied candidates and selected newer submissions are in the source-review queue. An inventory entry alone does not imply an audit.
- The previous report of 562 passing tests, including 78 pipeline tests, and the 34m25s startup sample are historical observations. A new baseline needs the same effective settings, driver, build and workload.
- Read-only SSH inspection confirmed that the active launcher selects a build labeled `3a9ae0c75d36-cachefix`, explicitly configures cache and data roots, supplies a build-scoped mods directory, and sets lazy pipelines to `0`. The launcher's batch file does not assign the cache switches. `LARP_WARM_MANIFEST` uses its default `on` mode, confirmed in the log. This engine source derives the pipeline cache as the `pipelines` sibling of the shader directory and has no reader for `LARP_PIPELINE_CACHE_DIR`.
- The shader and PSO directories, an older shared manifest, a scoped manifest and recent launch logs exist. The configured title save root exists and its directory entry was not marked as a reparse point. The actual paths and launcher configuration are private and excluded from this repository. No save contents were read, and no deployment, backup or game launch was performed.
- The runtime host has a Rust `1.98.1` MSVC toolchain directory, Visual Studio tooling and Windows SDK `10.0.26100.0`. An isolated Windows build runner was not demonstrated. The owner's execution boundary places compilation and regression execution on the runtime host, with the development machine reserved for source review and Git.

## Validation checkpoint, 2026-12-14

- Verified the 22 published commits at `41bdeb14f59a9c230ef26f7d8f4c1b15b377f7e1`. Upstream `main` and the peeled `v0.7.1` tag both pointed to `0585b4086b34ce767e0e2e16274ddab240ceba9a`. The integration branch still uses the v0.7.0 cache-fix base. The installed stock v0.7.1 is a separate comparison build.
- A source fixture compiled with Rust 1.98.1 in offline, isolated WSL on the runtime host passed 79 tests at the published head. The extracted modules and helpers covered DXBC, DXIL, GFX ranges, warm manifests, history, blob validation, shader cache write failure, callback lifetime, synthetic save reads and ABI layout, translation setting restoration, mock COM output ownership, queue wait accounting, pager accounting, sampler bounds and projection checks. The compute-barrier test used enum values independently confirmed in the Windows SDK 10.0.26100.0 header.
- Follow-up `ce6983cd71a603a49aae1f0bab56a73142cd7df2` checks arena page indices before narrowing. The expanded fixture passed 82 tests, including the new range checks, a simulated pager block release, and placeholder bookkeeping. All 17 async cases passed in 20 repeated runs with four test threads. The fixture used mock interfaces for platform operations. The full Windows build and native regression suite are pending.
- Source review continued on deferred PRs and checked the v0.7.1 overlap for shader publication fallback and worker recovery. No additional PR implementations entered this branch during validation. The audit records current heads and follow-ups.
- No deployment, save backup or gameplay measurement was performed. The native build and test suite require a Windows runner whose access to live profiles, caches, installations and credentials is demonstrably isolated. WSL covers the portable fixtures.

## Existing-build log baseline

| Observation | Latest recorded launch | Another recorded launch |
| --- | ---: | ---: |
| Startup pipeline records processed | 102,737 | 102,735 |
| `skipped_with_blob` | 84,781 | 84,822 |
| `manifest_skipped` | 84,778 | 84,819 |
| Elapsed from logged build identification to queue drain | 59.48 s | 49.86 s |

These are existing log observations for the cache-fix executable, not controlled timings for this integration. The two skip counters overlap and should not be added. The latest log reports 100,055 scoped manifest entries checked in 48 ms. The separate render-phase completion event reported 3 ms after finding the queue empty. Translation counts, fresh and rejected PSO counts, peak memory and frame pacing still need a comparable benchmark capture.

## Stock v0.7.1 startup observation

The player's 2026-12-14 startup log reported no warm-manifest entries for its current identity. The lookup ran in 47 ms. The available log ended without a matching startup-drain or render-phase cache summary. The displayed pipeline queue counted pipeline records and does not identify how many descriptions, shader translations or driver PSOs were rebuilt. The log does not establish whether a checkpoint was published during that run. Use the isolated A/A/B/A sequence in the manual plan to measure reuse.

## Stock v0.7.2 and the new integration base

The v0.7.1 launcher upgrade omitted 16 binding sidecars for four optimized compute shaders. Both installed executables and all 166 existing shader-pack files matched the official v0.7.2 ZIP. Added the 16 missing sidecars from that verified ZIP and checked all 182 packaged shader files by SHA-256. The official installation's executable and save data were outside the repair. The release also changes the shader-cache encoding to VSH5, so expect a first-run CPU translation pass and keep the existing caches. [v0.7.2 change notes](https://github.com/skuza-oss/vodka/blob/eeb86aeed707beb080e1be68b2aec411ac8d9cbd/CHANGELOG.md)

The verified v0.7.2 release adds 71 commits and changes 266 files relative to v0.7.1. The separate `dev/upstream-integration-v072` branch has 12 candidate source commits through `1e392f4b75c9c51a78c84542d43c877a0eb83b23`. The [source comparison](upstream-pr-audit.md#disposition-of-the-previous-integration-commits) records the disposition of each previous source commit. The historical documentation checkpoints were carried forward in these four audit files.

The Draft #1314 continuation is independent at `fix/pipeline-cache-v072`. Source commit `eb87636477a9ea02ac5cd4c26b224cfbc4f205b8` preserves the existing v2 manifests and keeps the exact upstream identity when native-module absence is uncertain. A confirmed mod-free run may need to create a new manifest once and can still reuse matching driver blobs. The test-only commit `b0cbfc5aab8b09b9e688e0c299c32409a54a65c6` adds coverage inspired by Chocolate #60. Both v0.7.2 development branches were published to the fork, and the existing integration and Draft PR heads were independently checked after publication.

The restarted host started Windows Sandbox. A probe inside the guest found no host volumes or host user profiles, no active adapter or default route, and confirmed that all five input mappings denied writes. The only writable mapping is a newly allocated output folder. Git-authenticated source archives were prepared on the development machine, transferred without credentials, and matched against their SHA-256 digests on the host. The three-way native comparison uses the source of the stock release, the 12-commit integration and the cache candidate separately. The first guest started Rust and Cargo, then stopped before compilation because the Windows PowerShell archive module could not load.

See [the PR audit](upstream-pr-audit.md), [the security review](security-review.md), and [the manual test plan](manual-test-plan.md) for decisions and validation evidence.

## December 14, 2026 startup investigation

GitHub's v0.7.3 release tag and the fetched upstream main both resolved to `8ae22b02f19c15bf0da60a8f0d4fb076004e88f7` at the investigation checkpoint. The installed runtime and launcher SHA-256 values match their respective entries in the verified Windows release ZIP. The installed runtime logged the release build marker `8ae22b02f19c-20261214171456`. The Coop BAT followed the legacy local `larpExe` override and started `3a9ae0c75d36-cachefix`, a v0.7.0-based runtime. The owner retained that binary as a reference. [v0.7.3 release](https://github.com/skuza-oss/vodka/releases/tag/v0.7.3)

Both launchers pointed at the same runtime cache and data roots. At inspection, the pipeline tree contained 119,479 files totaling 7,217,281,255 bytes and the shader tree contained 84,381 files totaling 3,031,848,251 bytes. The scan skipped reparse points and found none in those trees. The Coop executable loaded its own split modules and MFG runtime. Official Play loaded its adjacent native mods and MFG runtime. Both used the official shader replacement folder. The old runtime logged 95 usable replacements and rejected the 16 promoted sidecars as unknown extensions. Official v0.7.3 Play accepted 95 replacements and refused zero files.

| Existing run | Manifest at load | Startup completed | Observed reuse |
| --- | --- | --- | --- |
| Old cachefix, Dec 13 at 19:37 local | 100,055 scoped records | 102,737 processed in 30.14 s from build log to drain | 84,778 manifest skips, 84,781 total blob skips, 17,956 PSOs loaded with a blob, zero fresh creates |
| Old cachefix, Dec 14 at 16:01 local | Different identity, zero records | 102,765 processed in 76.80 s from build log to drain | Zero manifest skips, 84,659 total blob skips, 18,101 PSOs loaded with a blob, five fresh creates |
| Official v0.7.3 Full Prepare, Dec 14 at 14:50 local | Full preparation does not populate the Play manifest | 1,059.17 s reported | Zero CPU shader cache hits, 25,752 translations, 25,758 offline pipeline checks |
| Official v0.7.3 Play, Dec 14 at 16:14 local | Expected v2 path absent | Stopped after roughly 125 s with 101,985 still being made in the last workload report | Final counters unavailable. The session produced a 15-record v2 checkpoint. |

Both Dec 14 old cachefix and Dec 13 warm runs found an empty queue at render entry, with 3 ms and 4 ms of logged waiting respectively. The old build's two scoped v1 snapshots each contain 100,083 records as inspected after their checkpoints. All 100,083 title-key and blob-name pairs agree across the two snapshots. The previous pack had 94 usable replacements and five interfaces. The updated pack had 95 and six. The replacement set participates in the manifest hash, so this is a concrete identity input that changed while the recorded mappings stayed identical. The snapshots cannot isolate other changes in environment or driver modules.

All 15 title keys in the latest v2 checkpoint exist in both v1 snapshots. Their blob names differ in every case. Each referenced v2 blob was present with a `VICBLOB1` header and a modification time during the recorded Play interval. This confirms the session published different blob keys for those pipelines. Modification times provide limited evidence about driver-internal cache use. The sample does not establish a fresh-create rate across the unfinished startup queue. An older v2 checkpoint shares 10,506 title keys and 10,366 exact blob names with the old cachefix snapshot. Its executable provenance is unconfirmed, so it cannot serve as a complete v0.7.2 baseline.

### Recovered native validation

Windows Sandbox completed the three v0.7.2 release builds in 778 s, 778 s and 789 s for stock, integration and cache candidates. The prior runner exported logs only because the test suites failed. All three builds' release directories were inside the disposable guest. Stock and the cache candidate had 19 library test failures apiece from putting writable fixture directories under the source tree, which the runtime path policy rejects. The integration candidate's library tests also contain a test-only compile error in `crash.rs` for an unavailable exception record and aligned context type. All three CLI suites had a shader-output assertion failure due to ANSI-colored output, and v0.7.3 adds `NO_COLOR` to that fixture. Reuse the staged toolchain and reviewed inputs. Future test scratch roots must be siblings of the source tree.

### Coop launcher

The legacy Coop settings merger only used the official profile when the preselected game and executable already matched. Stale local paths and graphics overrides took priority. The Coop branch `fix/follow-official-vodka` at `1115ace3582f4d3632e9b7a3587441bae3f9c281` rereads the selected official profile on every invocation. It resolves the official executable and logs the release and embedded build, uses the official cache, data, shader paths and supported launch settings, and adds Coop's native modules and input controls. The runtime contract covers v0.7.3 and fails explicitly for unreviewed builds. The adapter implements the supported launch settings because official quick-play IPC does not carry per-request environment and input overrides to an existing launcher process. GPU-specific preflight and native hooks still need verification on the physical host.

The launcher compiled with Rust 1.98.1 MSVC in Windows Sandbox and passed 15 of 15 automated tests. The release launcher SHA-256 is `ccc4c4b78c2a7d403f0f8b298319581202d1df669bad52dffd455613c7ddb10f`. It was staged for read-only preflight in a separate verification folder alongside the existing Coop module inputs. The owner can run the staged check to confirm the live official profile without starting the game. Gameplay requires a dedicated cache and data profile and verified read-only access to the shared game assets.
