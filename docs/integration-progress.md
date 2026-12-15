# Upstream integration progress

The active development base is v0.7.3 at `8ae22b02f19c15bf0da60a8f0d4fb076004e88f7`. The history below records the earlier `dev/upstream-integration` branch, which started at v0.7.0 plus the per-identity warm manifest fix at `3a9ae0c75d36cb4768e3a78ff19524ea10c0bb00`. The fork's published `main` was `ad61e45734ef790fe2de3f16e425eb566e48fc2d` and upstream `main` was `18918459d5c196a6a7704b281de2ac7b06334567` at the initial 2026-12-13 checkpoint.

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

The launcher compiled with Rust 1.98.1 MSVC in Windows Sandbox and passed 15 of 15 automated tests. The release launcher SHA-256 is `ccc4c4b78c2a7d403f0f8b298319581202d1df669bad52dffd455613c7ddb10f`. The reviewed verification BAT invokes only `--check`. A direct SSH run against the live official profile returned exit code 0 and resolved v0.7.3 and build `8ae22b02f19c-20261214171456`. VODKA and the game were absent from the process checks before and after, and the staged launcher created no log directory. Further non-launching runs used a separate process-local profile with synthetic data and cache paths. Changing the selected console from Series X to Series S took effect on the next invocation, and replacing the selected runtime with the old cachefix caused an explicit compatibility failure.

The host's game volume has no existing read-only snapshot, and the current account has an applicable write allow entry on the asset directory. A native gameplay fixture still requires a verified read-only asset view and separate writable data and cache paths. The inspected official logs end with the same interrupted v0.7.3 session, so the next pipeline measurement still needs a completed, controlled run. The active launcher and published cache branches retain their prior state.

## December 14, 2026 authorship audit

The raw author and committer headers on the original #1314 commit both name `wh0am-i` and use `244955656+wh0am-i@users.noreply.github.com`. A recovered creation command passed that address through a per-command `git -c user.email=...` override. GitHub resolves both roles to the account associated with that numeric ID. The verified account `wh0am-i` has ID `84690235`. Current Git system configuration has no identity setting, and the audited process configuration had no Git identity environment override. The repository-local email is `84690235+wh0am-i@users.noreply.github.com` in both development repositories. [Original #1314 commit metadata](https://github.com/wh0am-i/vodka/commit/3a9ae0c75d36cb4768e3a78ff19524ea10c0bb00)

The published VODKA branches contain 26 distinct affected commits. Six have both incorrect owner authorship and committer attribution, while 20 retain third-party authors and have the incorrect committer attribution only. In the three published Coop branches, four original commits have the bare username as the email for both roles and are unlinked on GitHub. Twelve other Coop commits use the older username-only GitHub noreply address and resolve correctly. The latest verified candidate commits resolve to the owner's account. See the private workspace rules for commit and push identity checks.

The owner authorized a metadata correction before the technical disposition of #1314. The original head was saved locally as `backup/pr-1314-v070` and replaced on `fix/pipeline-cache` using an explicit lease on its previous SHA. The replacement `f3f376fc8550ef0eb6986d1324c0a2a8485f9b66` has the same tree, parent, dates and message. GitHub reports the same open Draft PR with one current commit, attributed to `wh0am-i` in both roles. This correction does not require rebuilding the original code. [Current PR commit list](https://github.com/skuza-oss/vodka/pull/1314/commits)

For future VODKA work, carry forward the still-relevant changes from the official release base with correct attribution and original contributor credit. The older integration branches remain historical references. The published v0.7.2 checkpoint commits already use the verified owner identity. Keep Coop changes append-only and verify the two role mappings on every new contribution. Any future rewrite of a still-used branch requires separate authorization and an audit of downstream references before a change is made.

## VODKA v0.7.3 native validation

The official v0.7.3 source and the integration at `c545838af042b2d15b685cb64afb9102ebd8601f` were compiled for tests in an offline Windows Sandbox with Rust 1.98.1 and MSVC. Library results were 1,921 passed and 52 ignored on stock and 1,931 passed and 53 ignored on the integration. Each passed all four source cache-compatibility guards. The separate replacement-pack test was excluded from those four results. The integration passed 76 CLI tests with one ignored, and the opt-in synthetic save-leaf test passed independently. These runs provide no gameplay measurements. All ten commits on `dev/upstream-integration-v073` were published with their intended GitHub author and committer attribution. [Development branch](https://github.com/wh0am-i/vodka/tree/dev/upstream-integration-v073)

The replacement-pack and shader format remain at the v0.7.3 baseline. The three remaining parser and validator candidates affect the translator source digest. They need a separate selective invalidation and risk decision before integration. The stock and candidate library suites used separate disposable data and cache roots. The candidate release build is a separate validation step.

### PR #1314 development

The v0.7.3 follow-up uses its own local branch, `fix/pipeline-cache-v073`. The owner directed both launch-context and cross-update work to the same Draft PR, with independent commits. `e78f3e0c` reuses mappings only across confirmed mod-free launch settings. `e26bf64c` reports selected manifest identities, exact file validation failures and skips after descriptor construction. `b68e4039` avoids the writer queue lock on already indexed blob hits after the current executable resolves the exact blob key. `533bc7ca` gives each atomic manifest publication a new temporary file with exclusive creation and adds concurrent publication coverage.

The first continued official Play run accepted the 15-entry v2 manifest left by the earlier interrupted run. The v0.7.3 changes preserve exact blob key lookup from the current description and driver validation when a PSO is needed. The executable fingerprint continues to gate direct manifest skips across releases. The independently staged source and test outcome decide when the existing PR head can carry the follow-up. [Draft PR](https://github.com/skuza-oss/vodka/pull/1314)

### Resume checkpoint

Separate archives and a reviewed offline Sandbox configuration were used for the Coop launcher at `2379a342fb94de44366954468b298ca2131fb9bf` and the cache candidate at `533bc7caaa266418d07eda64ddcc8704e50ab9a6`. The owner deferred native gameplay validation. At resumption, confirm the game is closed, verify a timestamped backup of the current save files, stage the isolated package, and run the read-only launcher check before handing off the gameplay BAT. No validation package was placed beside the official installation or the active Coop files.

### Recovered v0.7.3 Play results

| Official Play session, local time | Manifest entries at load | Queue | Manifest skips | Passed over with a blob | Loaded with a blob | Created without a blob | Shader hits / misses | Render-phase wait |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dec 14, 17:20 | 15 | 102,765 | 0 | 5,935 | 8,379 | 88,451 | 19,075 / 5,379 | 1,095.269 s |
| Dec 14, 18:11 | 100,086 | 102,768 | 84,648 | 84,651 | 18,117 | 0 | 8,902 / 0 | 4 ms |
| Dec 14, 18:42 | 100,093 | 102,776 | 84,588 | 84,591 | 18,184 | 1 | 8,996 / 1 | 4 ms |

The table uses the first startup and render-phase checkpoint in each session. Passed-over totals include manifest skips. There were zero driver refusals and zero damaged payloads at those checkpoints. Measured runtime startup from the build message to queue drain was 1,836.41 s, 53.22 s and 44.13 s respectively. The owner independently reported fast startup once the first queue finished. Full Prepare had not populated the Play manifest and left 5,379 shader-cache misses during the first completed Play session.

Read-only comparison of the completed v0.7.3 manifest found 100,083 shared title keys with the earlier cachefix v1 snapshot and zero exact blob names in common for those keys. A smaller historical v2 snapshot also shared 10,506 title keys and zero exact blob names. The title keys identify title descriptions, while the blob keys also include current DXIL, serialized root signatures and graphics state. The source diff from the cachefix build includes changed shader lowering and root descriptor layout, including promoted binding tables. The data supports preserving earlier manifests under their own identities. It provides no validated alias between those old and current PSOs. The smaller snapshot's build provenance remains unverified.

After reconnection, the retained integration release build completed with SHA-256 `53284b795037c3f90decbf7042045b23f4115bc526bc4d3585e185b4ead982`. The isolated Coop launcher passed 16 tests and produced release SHA-256 `c6f42043c8c7f6637db34a5325c535773bc464a8aa777dafd42968034a53cc20`. On the physical host, the reviewed read-only BAT rejected the medium-integrity token, accepted the same launcher under low integrity with all-synthetic inputs, and rejected both a scratch path outside the fixture and a junction. The test started no runtime and created no launcher log. GitHub verified `wh0am-i` in both roles for the two published Coop commits. [Coop development branch](https://github.com/wh0am-i/CoopSplitscreenVodka/tree/fix/follow-official-vodka)

The v0.7.2-to-v0.7.3 source comparison still supports reuse of compatible VSH5 translations and matching PSOs. The two NVIDIA sun-tile compute shaders use the new unpromoted binding layout, and stricter sidecar checks can change which replacements are accepted. The available v0.7.2 test evidence is source and synthetic validation. The recovered Play logs do not establish a measured official v0.7.2 migration rate.

The independent cache candidate passed 964 GPU library tests, four source cache-compatibility guards and 78 CLI tests in Windows Sandbox. The GPU and CLI suites had 39 and one ignored tests, respectively. The compatibility run excluded the shipped-pack check. The successful cases cover mod-free identity reuse, incomplete native-mod discovery, manifest rejection and concurrent checkpoints. No cache-candidate release binary or manual hardware performance comparison is part of these results. All four development commits were published and verified on GitHub under `wh0am-i` as author and committer. The original #1314 remains open in Draft at the attribution-corrected head. [Cache development branch](https://github.com/wh0am-i/vodka/tree/fix/pipeline-cache-v073)

## December 14 expanded integration

The latest stable release remains v0.7.3. Upstream `main` was `bd9b7c28d36625fc541f960445a4099ea6f001ff`, one funding-file commit beyond the release. The previous clean release, integration and cache results were recovered. The expanded candidate `ecc157211168c7f58e2566e5ef93bf9436577e11` extends the existing integration by ten focused commits.

The open-PR inventory returned 636 PRs. The requested references and later additions yielded 107 pinned heads. Against the older saved inventory, 20 had the same head, 27 had changed and 60 had no earlier match. GitHub's changed-file list provided the scope for six heads with no merge base in the shallow checkout. The first comparison found no upstream runtime diff after v0.7.3. An additional fetch captured #2374's new head and bounded-backoff revision during the source review.

### Native frame pacing observations

The official v0.7.3 launch selected eight deferred-list translators with the demand-priority and largest-first scheduling policies. It also selected eight pipeline workers, consistent with the installed-memory limit in the automatic policy. The policy checks available physical memory before admission and both physical and commit headroom while work is in flight. An explicit worker override bypasses the initial automatic caps. `LARP_PIPELINE_RECOVERY=1` can admit reserve workers after sustained headroom using the release's two-second recovery window.

In a single already-recorded session, the interval from 18:44:06 to 19:20:00 local time contained 1,516 logged hitches. All had `pso_wait_ms=0`, and 1,514 had no PSO being made. Among these threshold-selected events, median frame interval was 70.6 ms, median preparation was 21.6 ms and deferred translation wait was 22.2 ms median and 37.7 ms P95. These statistics describe logged slow frames. They do not estimate the full frame distribution, reproduce a matched route, or establish the effect of increasing thread priority. [Stuttering observations and discussion](https://github.com/skuza-oss/vodka/issues/2301)

The candidate includes source-credit-preserving mixed-case parsing from #2352. It retains the automatic priority policy. The existing modes `demand` and `above` allow a same-executable comparison. The #2050 counters make it possible to distinguish cumulative worker time spent reading blobs, creating PSOs with blobs, and creating without blobs from the measured startup wall time. Production and candidate execution remain separate from the Sandbox.

### Expanded candidate validation

The expanded runtime passed 1,935 library tests with 53 ignored on Windows MSVC, compared with 1,921 passed and 52 ignored for the official source. The CLI suite completed successfully. The library regressions exercised the descriptor rollback and equal cursor case from #2453, the GPU allocator lease, oversized DirectStorage buffers and priority overrides. The runner used the same reviewed Rust, SDK and vendor inputs in an offline Windows Sandbox.

The initial package check passed the four source guards but could not start Windows PowerShell from the minimal runner PATH. The test-only follow-up `23511bc286dab4f1cc9db089f0b787b49dd08034` passes the absolute SystemRoot PowerShell path to the child process. The rerun in the same guest passed all five checks, including SHA-256 comparison of the 182 shipped replacement files from the verified release archive. The production source is identical to the library and CLI candidate.

The release build started at `23511bc2`. The physical test host became unreachable over the configured SSH connection before an exit code or executable hash could be collected. Recover the existing release log and artifact from its dedicated output before allocating another guest. No new candidate was deployed, and no gameplay was started or measured in the expanded validation.

### Next isolated validation batch

Local branch `dev/v073-next-validation` carries two independent changes above `23511bc2`. Commit `d85c4b608cd61eb0e8ed50c89b919419eb013d4e` carries the upstream #2127 startup progress correction and deterministic early-completion test. Commit `56683c0ae53e80f5bc37d2b9987764e963f88c93` carries #2037's XMA packet and lookahead changes and comparative tests. Both retain their original authors and have passed source-level patch checks. Native regression execution is pending.
