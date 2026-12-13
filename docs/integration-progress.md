# Upstream integration progress

The integration branch is `dev/upstream-integration`, based on v0.7.0 plus the per-identity warm manifest fix at `3a9ae0c75d36cb4768e3a78ff19524ea10c0bb00`. The fork's published `main` was `ad61e45734ef790fe2de3f16e425eb566e48fc2d` and upstream `main` was `18918459d5c196a6a7704b281de2ac7b06334567` when checked on 2026-12-13.

- The checkout was clean at the start. The existing detached v0.7.0 worktree is the reference for source comparisons. The adjacent CoopSplitscreenVodka checkout contained staged work and was inspected read-only.
- Fetched PR heads are available locally under `refs/audit/vodka/pr/NUMBER`. Use the documented PR head and actual merge base for future diffs. This is a shallow checkout, so older PRs can require their base or individual commits to be fetched separately.
- GitHub returned 694 PR records across seven pages, with 477 open, 217 closed and 14 merged among the closed records. The supplied candidates and selected newer submissions are in the source-review queue. An inventory entry alone does not imply an audit.
- The previous report of 562 passing tests, including 78 pipeline tests, and the 34m25s startup sample are historical observations. A new baseline needs the same effective settings, driver, build and workload.
- Read-only SSH inspection confirmed that the active launcher selects a build labeled `3a9ae0c75d36-cachefix`, explicitly configures cache and data roots, supplies a build-scoped mods directory, and sets lazy pipelines to `0`. The launcher's batch file does not assign the cache switches. `LARP_WARM_MANIFEST` uses its default `on` mode, confirmed in the log. This engine source derives the pipeline cache as the `pipelines` sibling of the shader directory and has no reader for `LARP_PIPELINE_CACHE_DIR`.
- The shader and PSO directories, an older shared manifest, a scoped manifest and recent launch logs exist. The configured title save root exists and its directory entry was not marked as a reparse point. The actual paths and launcher configuration are private and excluded from this repository. No save contents were read, and no deployment, backup or game launch was performed.
- The runtime host has a Rust `1.98.1` MSVC toolchain directory, Visual Studio tooling and Windows SDK `10.0.26100.0`. An isolated Windows build runner was not demonstrated. The owner's execution boundary places compilation and regression execution on the runtime host, with the development machine reserved for source review and Git.

## Existing-build log baseline

| Observation | Latest recorded launch | Another recorded launch |
| --- | ---: | ---: |
| Startup pipeline records processed | 102,737 | 102,735 |
| `skipped_with_blob` | 84,781 | 84,822 |
| `manifest_skipped` | 84,778 | 84,819 |
| Elapsed from logged build identification to queue drain | 59.48 s | 49.86 s |

These are existing log observations for the cache-fix executable, not controlled timings for this integration. The two skip counters overlap and should not be added. The latest log reports 100,055 scoped manifest entries checked in 48 ms. The separate render-phase completion event reported 3 ms after finding the queue empty. Translation counts, fresh and rejected PSO counts, peak memory and frame pacing still need a comparable benchmark capture.

See [the PR audit](upstream-pr-audit.md), [the security review](security-review.md), and [the manual test plan](manual-test-plan.md) for decisions and validation evidence.
