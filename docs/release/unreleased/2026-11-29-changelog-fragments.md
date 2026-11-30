  - **A pull request's changelog entry is its own file, so pull requests from the same base merge cleanly (DG ruling
    D-38).** Every pull request inserted its entry at the top of `CHANGES_v0.8.1.md`'s list, so each merge left the
    other open pull requests in conflict, to be merged again and to run CI again. An entry is now a new file in
    `docs/release/unreleased/` (`<YYYY-MM-DD>-<branch>.md`, the entry as it will stand in the list), a path no other
    pull request touches; each release preparation folds the files into `CHANGES_vX.Y.Z.md` as a counted
    `### X.Y.Z-rcN` group, and `tools/check_rc_reuse.sh` accepts the promotion's fold, so a fold there keeps the
    release candidate's binaries. The entries written before stay as `### Earlier entries`. Guards
    `docs_tree::changelog::{unreleased_entries_are_well_formed, each_changes_group_states_its_entry_count,
    the_fold_adds_a_counted_group_above_the_others}` and the reuse self-test's two fold cases; procedure in
    `RELEASING.md` step 2.
