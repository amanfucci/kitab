# Pending work and open questions

The requested Ubuntu release and fork README are complete. Priorities below are for handoff and do not authorize new product work.

| Priority | Status | Item and acceptance criteria |
| --- | --- | --- |
| P1 | Blocked by repository settings | **Fork issue documentation.** If the owner enables Issues, first find any matching issue in the fork. Update it or create one tracking record if none exists. Include the implementation commit, release, feature summary, and test evidence. Confirm the resulting issue URL. Recheck current settings before retrying. |
| P2 | Verification gap | **Repeat the application test suite locally**, if local reproducibility is needed. Use Ubuntu 22.04, a writable non-root home directory, and sufficient disk. Capture the full suite result and confirm `reader::info::tests::a_path_under_home_starts_with_a_tilde` passes. The tagged CI suite already passed. |
| P2 | Optional verification, no established defect | **Exercise the interactive folder picker**, if UI acceptance coverage is required. Start the released app with a disposable library. Create a collection using **+ From folder**, check the link icon, add and remove sample files, and verify automatic sync and **Sync all**. Confirm that a temporarily unavailable source retains membership. |

## Unresolved product questions

- Should the fork have a fork-specific in-app update feed? Current behavior follows upstream. If requested, define how fork releases are selected and verify that the updater chooses the correct repo and platform asset.
- Are other architectures or platforms in scope? Only Ubuntu 22.04 x86-64 was requested and verified in this work. If expanded, define the target matrix and verify packages on each declared target.
