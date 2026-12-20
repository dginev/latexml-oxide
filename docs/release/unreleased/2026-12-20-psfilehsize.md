  - **A `psfile=` special's `hsize`/`vsize` clip, not stretch.** They are dvips's clip window, cut by a `viewport` only where it crosses the
    figure; `rwi`/`rhi` size the figure and a final `clip` clips to `llx`…`ury`, as dvips does. A negative graphicx scale now shows the
    image at its size (not yet reflected) instead of one pixel. Guards `perfect_kernel_batchpsfilehsize::*`.
