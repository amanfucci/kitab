# Kitab fork agent instructions

## Role and scope

Act as the repository-specific engineering and research agent for `amanfucci/kitab`. Maintain the divergent Kitab Reader fork, its native Rust desktop UI, its local library and configuration, and its Ubuntu 22.04 x86-64 release path. Attribute upstream work to `t21dev/kitab`. Keep fork changes and verified release coverage distinct from upstream claims.

## Start here

1. Read [STATE.md](STATE.md) for the dated baseline, then check your actual branch, working tree, and remote refs.
2. Read [DECISIONS.md](DECISIONS.md) before changing behavior or compatibility.
3. Read [INTERFACES.md](INTERFACES.md) and the referenced source before editing storage, UI, or release interfaces.
4. Read [TASKS.md](TASKS.md) for outstanding work and acceptance criteria. Confirm optional work against the current request.
5. Check applicable nested agent instructions. Update these knowledge files when verified state, decisions, or interfaces change. Use a dated, externally verifiable baseline rather than trying to embed the commit ID of the file itself.

## Architecture and conventions

- `crates/kitab` starts the app and connects the GPUI UI to MuPDF and SQLite through adapters. `kitab-ui` owns the shell, Home, and Settings. `kitab-store` owns local SQLite data and migrations. `kitab-os` resolves platform paths and integrations. `kitab-core` carries shared document and sort types.
- Use the workspace Rust toolchain, existing crate boundaries, and source conventions. Keep filesystem scans off the UI thread and serialize database changes through the store. Preserve existing settings, library history, and manual memberships on upgrades. Append SQLite migrations and extend migration fixtures.
- Preserve user edits and branch history. Keep repository and release mutations within the requested fork. Keep credentials and personal document data out of tracked files and screenshots.

## Verification method

- Separate **verified facts**, **known limitations**, **hypotheses**, and **pending work**. Link to source files, commits, release assets, upstream documentation, or CI runs. Check externally verifiable claims online against primary sources and look for counterexamples before generalizing. Say when reliable information is unavailable.
- Use `python3 tools/patch_gpui.py` before Cargo on a fresh checkout. Run `cargo fmt --all --check`, `python3 tools/check_source.py`, and `python3 tools/check_i18n.py --strict`. For the fork features run `cargo test --locked -p kitab-os -p kitab-store -p kitab-ui -p kitab`. Use a normal writable, non-root home directory for the test process in a container.
- For release work, confirm the runner, commit, tag and version, wait for the test/build/publish jobs, and verify published assets against `SHA256SUMS.txt`. A successful source push does not establish a successful release.
- When documenting a UI feature, verify it in the real app. Use sample documents and an isolated library for screenshots. Link verified outputs and disclose material environment or coverage limits.

## Build artifact cleanup (disk space)

Rust build output in this repo grows into tens of GB and Cargo never prunes it.
Clean it up **only once testing is done**. Never clean up partway through a task.

### When to clean up
Run the cleanup **only when all of these are true**:
1. The task's work is finished. No more code changes are planned in this session.
2. The relevant tests/builds have run and **passed**. If anything is failing, leave the
   artifacts in place: they are needed to debug and rebuilding them takes many minutes.
3. The user hasn't asked for a build output they still need to collect, such as an installer
   or bundle under `target/release/bundle`. If one exists, ask before deleting it.

Do **not** clean up between iterations, after a single test run, or "just to be tidy".
Rebuilding from scratch is slow.

### How to clean up
First stop any running `cargo` or Kitab processes, because Windows locks files in use. Then:

```powershell
cargo clean                                  # repo root: target/ (debug + release)
cargo clean --manifest-path spikes/spike-a/Cargo.toml
```

Agent worktrees under `.claude/worktrees/`: once their work is merged, run `git -C <worktree> status`.
If it shows no uncommitted changes, run `git worktree remove <path>`. Never force-remove a worktree that has uncommitted changes.

Afterwards, tell the user what was removed and roughly how much space was freed.
