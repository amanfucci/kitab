# Verified repository state

Snapshot verified on 2026-12-03. Recheck live refs and GitHub settings before acting.

| Item | Verified baseline |
| --- | --- |
| Repository | Divergent public fork [amanfucci/kitab](https://github.com/amanfucci/kitab) of [t21dev/kitab](https://github.com/t21dev/kitab) |
| Branch | `main` was the checkout, default branch, and only remote branch before this handoff |
| Upstream starting snapshot | [b293d45](https://github.com/amanfucci/kitab/commit/b293d45), Kitab 1.9.0 |
| Fork implementation | [aa27d4d](https://github.com/amanfucci/kitab/commit/aa27d4d), external configuration, sorting, filename display, linked collections and Sync all |
| Release automation and release source | [f7b7e19](https://github.com/amanfucci/kitab/commit/f7b7e19), tagged `kitab-ubuntu-v1.10.0` |
| README and screenshots baseline | [e659ef9](https://github.com/amanfucci/kitab/commit/e659ef9), last commit before handoff files |
| Published release | [1.10.0 for Ubuntu 22.04 x86-64](https://github.com/amanfucci/kitab/releases/tag/kitab-ubuntu-v1.10.0) |

## Completed and verified

- The [release workflow](https://github.com/amanfucci/kitab/actions/runs/46635078877) passed its Ubuntu test, build and publish jobs. The targeted test suite reported 233 passed and two ignored. The new tests cover collection ordering and add, rename, remove, and unavailable-source scenarios. Migration fixtures checked prior schema versions.
- The standalone ELF binary, amd64 Debian package, and x86-64 tarball were downloaded and their SHA-256 checksums matched the published manifest. The Debian package metadata reported package `kitab`, version `1.10.0`, architecture `amd64`.
- The README discloses Codex assistance and includes actual captures from the published binary using a sample library. The screenshots show the linked collection icon, Sync all, sort choices, and the Show filenames switch. The sample linked collection was seeded in an isolated database for the capture. The screenshots do not establish end-to-end file-picker coverage.

## Outstanding and unverified

- GitHub Issues was still disabled at this snapshot. Earlier attempts to enable Issues and create a tracking issue returned HTTP 403 and 410 respectively. The README and changelog contain the completed documentation.
- A local Ubuntu container run failed the existing home-directory abbreviation test with the container home resolving to the filesystem root. The test passed in GitHub Actions. A corrected local rerun did not complete because Cloud disk space ran out. This is a local verification gap. No production regression was established from that run.
- Fork packages were verified on the Ubuntu x86-64 release path. This handoff has no evidence of fork-specific builds on other operating systems or architectures.
