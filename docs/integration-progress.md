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

The Draft #1314 continuation is independent at `fix/pipeline-cache-v072`, source commit `eb87636477a9ea02ac5cd4c26b224cfbc4f205b8`. It preserves the existing v2 manifests and keeps the exact upstream identity when native-module absence is uncertain. A confirmed mod-free run may need to create a new manifest once and can still reuse matching driver blobs. The published v0.7.0 and v0.7.1 branches and the original Draft PR head remain available. Source diff checks passed for both v0.7.2 branches. The isolated native build and any deployment are pending.

See [the PR audit](upstream-pr-audit.md), [the security review](security-review.md), and [the manual test plan](manual-test-plan.md) for decisions and validation evidence.
