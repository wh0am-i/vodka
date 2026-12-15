# Integration security review

## Scope and execution boundary

Development uses the trusted checkout. Runtime inspection is read-only over SSH with strict host-key checking, an explicit lab identity and agent forwarding disabled. Treat logs, remote files and PR text as untrusted inputs. SSH verified the expected account and returned targeted launcher, toolchain and log metadata. No runtime artifacts or save contents were retrieved.

The 2026-12-14 validation executed on the runtime host using WSL, an isolated network namespace, a temporary filesystem root, read-only inputs, a cleared environment and dropped capabilities. Host volumes, home directories and production saves were absent from the fixture. The staged inputs were hash-checked, the standalone Rust toolchain was verified against the release signing key and the extracted libraries matched the lockfile. The runner invoked `rustc --test` directly on reviewed source and synthetic fixtures. Cargo build scripts, proc macros, installer packaging and upstream binaries were outside this execution. [Rust standalone release signing](https://forge.rust-lang.org/infra/other-installation-methods.html)

The runtime host has the MSVC toolchain and Windows SDK. The Windows Sandbox client was unavailable during this checkpoint. The native build, Windows no-follow save open, DXIL DLL unload, exception dispatcher, view restoration and device tests still need an isolated Windows runner. The portable COM test verifies mock output release and the portable async test verifies the Rust queue logic. The save fixture used temporary synthetic files exclusively.

A subsequent Windows LPAC probe used a disposable profile, zero capabilities and a separate output directory. Its synthetic canary distinguished ordinary AppContainer from LPAC, and the LPAC process was denied access to the production data, cache and installation roots. Cargo 1.98.1 aborted while initializing libcurl, before reading the workspace. Native `rustc` started in the same boundary. The Windows Sandbox optional feature was disabled at that checkpoint. Keep network access disabled for the eventual build and keep save and installation roots out of its mappings.

Review the resolved dependency graph, build scripts, proc macros, linker configuration and executable fixture setup before a Cargo build. Keep repository inputs read-only in the runner, with a dedicated writable output and temp directory and no access to secrets, personal mounts or network during execution. PR refs were fetched as Git objects without checkout, submodule recursion or hooks. The integration commits use verified contributor attribution and no workflow changes are staged.

## v0.7.2 review

The integration and Draft continuation branches use the verified release base. Their changes leave Cargo manifests, the lockfile, build scripts and workflows at the release versions. Cargo initialization failed in the LPAC runner before reading the workspace. Direct Windows MSVC Rust code generation produced object files for an earlier narrow fixture, but the runner denied the nested linker. This did not execute the resulting tests. A Windows Sandbox build requires disabled networking and clipboard sharing, read-only reviewed inputs, a dedicated output mapping and no access to production data.

The Windows Sandbox probe passed after the host restart. The configuration enables Protected Client and disables networking, clipboard sharing, device redirection and vGPU. The tested guest could not resolve the host profiles or data volume, had no active network adapter or default route, and could not write into any mapped input. Before launch, the host scanned all six named mapping trees for reparse points. Stock and candidate inputs each have a pinned archive hash, with an independent output and synthetic test profile inside the guest for each build. [Windows Sandbox configuration](https://learn.microsoft.com/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-configure-using-wsb-file)

- The save read opens the leaf with `FILE_FLAG_OPEN_REPARSE_POINT` and checks type and length on that handle before allocation. The existing format and version selection are retained. Ancestor replacement and in-place same-size writes are outside the guarantee of this leaf check. The regression link and its target both use the synthetic test root.
- DXIL validation retains the release's COM cleanup and limits the DLL search to the executable directory and System32, or an explicitly selected absolute file with its own directory and System32 available for dependency lookup.
- A failed native mapping lift retains the previous view and republishes its GPU registration. The streaming pager rejects out-of-range page indices and wrong-class small releases. Native D3D12 mapping, retirement and allocator tests remain pending.
- The Draft manifest continuation only normalizes the three switches after supported native-mod loading has been ruled out. Unknown discovery, failed load attempts or an external frame-generation module keep the upstream identity. This decision applies to cache lookup. It does not authorize any native module to run.

## Save protection

Production saves are outside the test fixture boundary. Do not open, copy into fixtures, modify, migrate or remove an existing save. Verify that the entire fixture path is independent of the actual saves, including junctions and symlinks, before running save tests. Fixtures contain only newly generated data in dedicated temporary directories. Keep the installed launcher's active data root and profile intact.

Before any candidate runtime deployment, confirm every save root used by the active launcher. With the game stopped, create a timestamped backup in a separate approved location and verify it against the source using relative filenames, sizes and content hashes. Keep the manifest and backup private. Stop deployment on an inaccessible root, a reparse target that cannot be safely accounted for, a file changing during backup, or any verification mismatch. Do not test the candidate with production saves.

## Open security risks

The currently configured official and Coop data roots resolve to the same title save tree. The December 14 preflight verified a private timestamped backup of 15 files totaling 669,914 bytes while the game was stopped. Each copy was checked against the open source file by length and SHA-256. No active separate Coop profile tree was present under that data root at inspection. The verification folder contains only the candidate launcher, required existing module inputs and a BAT that always requests the non-launching check. None of the backup, game or cache files are test inputs.

- **Updater.** Keep signature enforcement deferred until production keys, authenticated release metadata, authorized destinations, redirect handling, and anti-rollback state are designed and validated together. Keep private signing keys on a dedicated release signer.
- **Repository policy and reparse points.** Canonicalizing a path and checking it against a root helps with containment at lookup time. It cannot pin directory objects across a later path-based operation. A Windows validation fixture should cover ancestor substitution, leaf links, external junctions, cycles and nonexistent descendants independently.
- **Host runtime paths.** The environment and local configuration select directories holding mods, caches and saves. Preserve translation and D3D12 compatibility checks, atomic publication, and all existing user data during this work.
- **Streaming arena.** The pager now checks a page index at native width before converting it to `u32`. Small-slot releases rely on this lookup to confine work to the arena. The regression uses synthetic addresses without reserving or touching title memory. Native allocation, decommit and resource retirement remain validation gates.
- **GitHub Actions.** Evaluate comment deletion and issue locking under the actual token scope and events. Existing workflows remain out of the integration changes.

## Native validation fixture

The physical host probe launched a signed Windows command interpreter copy at low integrity. The probe wrote a synthetic file to the intended low-integrity fixture and was denied a write outside it. The checked shared asset tree contained no reparse points or explicit low-integrity labels. The Coop validation launcher checks the integrity level and write-up policy before opening its fixture profile. Its runtime inputs and cache and data directories are checked against the prepared copy. It supplies separate process-local profile, app-data and temporary roots. Windows Mandatory Integrity Control restricts writes. The guest isolation used for compilation provides the separate network and host-filesystem boundary. [Windows integrity controls](https://learn.microsoft.com/en-us/windows/win32/secauthz/mandatory-integrity-control)

The v0.7.3 cache candidate creates manifest temporary files exclusively and retries failed checkpoint publication from its dirty in-memory state. The digest, strict record order and scoped manifest filenames remain in force. Blob loads on demand still validate the payload and retry on driver rejection. The publication change addresses temporary leaf creation. Ancestor substitution still requires a separate containment review.

## Expanded v0.7.3 batch

The new commits retain the release's dependency manifests, lockfile, build scripts and workflows. The Sandbox used the existing reviewed vendor tree with networking and clipboard redirection disabled. Source and package inputs were read-only. Test data and caches use disposable guest roots, with a separate writable mapping for logs and artifacts. No production installation, credentials or save tree entered the guest mappings.

The descriptor rollback is limited to an unpublished allocation and checks its source batch. Allocator leases remain gated by completed fences before recycling outside pool locks. The compatibility test invokes Windows PowerShell with a fixed command and enumerates only pinned relative shader paths from the trusted fixture. It starts with profiles and interactive input disabled. The resulting five pack and cache checks passed inside the offline Sandbox.

## Standalone graphics fixture

The two build commands use a clean process environment with separate profile, temporary, data and cache roots. Both select the same already verified shader pack and Direct3D runtime. No game files are duplicated. Before publishing the Play launchers, validate every fixture path, reject reparse points, check the actual title save and asset roots, and verify a fresh backup. Native mods and external frame generation stay disabled for this comparison.

A separate synthetic Windows test verified that the signed low-integrity command interpreter passes its integrity label and the expected fixture root to Windows PowerShell. The process could write in the disposable low-integrity directory and was denied write access to a synthetic medium-integrity file. The fixture uses Mandatory Integrity Control to protect ordinary host objects during manual execution. Offline Windows Sandbox provides the separate network and filesystem boundary for builds and automated tests. [Windows integrity controls](https://learn.microsoft.com/en-us/windows/win32/secauthz/mandatory-integrity-control)
