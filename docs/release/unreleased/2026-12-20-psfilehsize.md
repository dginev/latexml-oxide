  - **A `psfile=` special's `hsize`/`vsize` clip, not stretch.** They are dvips's clip window, so the figure keeps its
    `hscale`/`vscale` size instead of being stretched to the window, and is cut by a `viewport` clip only where the
    window crosses it. Guards `perfect_kernel_batchpsfilehsize::*`.
