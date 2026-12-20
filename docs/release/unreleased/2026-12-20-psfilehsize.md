  - **A `psfile=` special's `hsize`/`vsize` clip, not stretch.** They are dvips's clip window, cut by a `viewport` only where it crosses the
    figure; `rwi`/`rhi` size the figure and a final `clip` clips to `llx`…`ury`, as dvips does. A negative graphicx scale now reflects the
    image at its size instead of shrinking it to one pixel. Guards `perfect_kernel_batchpsfilehsize::*`.
