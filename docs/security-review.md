# Integration security review

## Scope and execution boundary

Development uses the trusted checkout. Runtime inspection is read-only over SSH with strict host-key checking, an explicit lab identity and agent forwarding disabled. Treat logs, remote files and PR text as untrusted inputs. SSH verified the expected account and returned targeted launcher, toolchain and log metadata. No runtime artifacts or save contents were retrieved.

The preliminary Linux source-only harness ran in a user namespace with the home, Windows volumes and network absent. The compiler archive was verified against the Rust release signing key. Linking stopped because the development environment lacked the `libgcc_s` linker name, so no test binary ran. The owner subsequently directed all compilation and tests to the runtime host. Its Rust/MSVC installation was located, but isolation from the real Windows save locations and user files has not been demonstrated for its Windows compiler. Earlier test counts are prior-session evidence. [Rust standalone release signing](https://forge.rust-lang.org/infra/other-installation-methods.html)

Review the resolved dependency graph, build scripts, proc macros, linker configuration and executable fixture setup before a Cargo build. Keep repository inputs read-only in the runner, with a dedicated writable output and temp directory and no access to secrets, personal mounts or network during execution. PR refs were fetched as Git objects without checkout, submodule recursion or hooks. The integration commits use verified contributor attribution and no workflow changes are staged.

## Save protection

Production saves are outside the test fixture boundary. Do not open, copy into fixtures, modify, migrate or remove an existing save. Verify that the entire fixture path is independent of the actual saves, including junctions and symlinks, before running save tests. Fixtures contain only newly generated data in dedicated temporary directories. Keep the installed launcher's active data root and profile intact.

Before any candidate runtime deployment, confirm every save root used by the active launcher. With the game stopped, create a timestamped backup in a separate approved location and verify it against the source using relative filenames, sizes and content hashes. Keep the manifest and backup private. Stop deployment on an inaccessible root, a reparse target that cannot be safely accounted for, a file changing during backup, or any verification mismatch. Do not test the candidate with production saves.

## Open security risks

- **Updater.** Keep signature enforcement deferred until production keys, authenticated release metadata, authorized destinations, redirect handling, and anti-rollback state are designed and validated together. Keep private signing keys on a dedicated release signer.
- **Repository policy and reparse points.** Canonicalizing a path and checking it against a root helps with containment at lookup time. It cannot pin directory objects across a later path-based operation. A Windows validation fixture should cover ancestor substitution, leaf links, external junctions, cycles and nonexistent descendants independently.
- **Host runtime paths.** The environment and local configuration select directories holding mods, caches and saves. Preserve translation and D3D12 compatibility checks, atomic publication, and all existing user data during this work.
- **GitHub Actions.** Evaluate comment deletion and issue locking under the actual token scope and events. Existing workflows remain out of the integration changes.
