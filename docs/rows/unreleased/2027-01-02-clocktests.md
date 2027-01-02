## Notes

- A guard row is read with one clock, the conversion's own limit (`convert_bytes_files_within`): the limits of 2, 5 and 30 s on a
  formula's sample of trees are lifted to it, so a loaded machine gives the ids a quiet one gives.
- SIGNALSWEEPRACE stays open; its cure needs more than the row says: `unpack_zip` already asks for the claimed exit before each
  entry (#1702), and a thread held back between that question and `create_dir_all` still makes the tree again after the sweep's
  five quiet rounds (25 ms, `watchdog/ending.rs`). With each fourth `mkdir` delayed by up to 60 ms the test fails 3 of 3. The sweep
  has to wait until the thread that unpacks is parked; the test is right as it stands.

## Closes

- ASSETMEMOTEST — three unit tests in `latexml_core`'s `util/image.rs` replace the file between two reads, one for each memo; the
  guard keeps 50 inclusions (`graphics_asset_memo::repeated_inclusions_of_one_asset_all_show_it`).
- CACHECLOSERACE — the test allows side files in 1 round of 50 (with `WalCheck` about 1 of 300 on two overloaded cores, at
  most 3 in a run of 200; without it 64 to 143 of 200 on free ones) and opens and closes each such cache once alone, which must remove them.
