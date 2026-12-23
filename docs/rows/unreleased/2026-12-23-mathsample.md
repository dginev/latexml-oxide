## Notes

  - MATHTAIL — the retries for deeper bar fences judge one sample of trees (`semantics/bar_depth.rs`; the recognizer reads the
    tokens alone, so the depths sample the same trees), and the ASF forest is read after 200 rejected trees
    (`parser/forest.rs`), ending a sample it settles. Guards: `perfect_kernel_batchmathsample.rs`.
