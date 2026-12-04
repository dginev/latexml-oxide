  - **A paper's own longtable.sty keeps its own `longtable` environment, and longtable's "not in 1-column mode" check is
    an Error, as longtable.sty raises it.** Only a copy the paper ships counts, never TeX Live's own file. Guards
    `perfect_kernel_batchltcheckfree::*`, `perfect_kernel_batchlterrsev::*`.
