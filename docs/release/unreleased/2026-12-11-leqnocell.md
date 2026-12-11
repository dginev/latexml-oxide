  - **An unnumbered row of a left-numbered display stays in its columns**: where equation numbers sit on the left (the
    AMS classes, or the `leqno` option), an `align`, `gather`, `eqnarray`, `alignat` or `flalign` row without a number
    (`\nonumber`, `\notag`, or a row of an `align*` with a `\tag` elsewhere) now keeps an empty number cell in the HTML,
    so its parts line up under the numbered rows' instead of shifting one column left. A long unnumbered row no longer
    widens the display past the page and makes the page scroll sideways. Guard: `perfect_kernel_batchleqnocell`.
