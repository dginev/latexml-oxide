  - **A collcell column keeps its `\multicolumn` cells.** In a `\multicolumn` cell over a column built with collcell
    (`>{\collectcell\cmd}…<{\endcollectcell}`), an internal end-of-cell marker stood between the cell's text and the
    column's `<{…}` part, so `\collectcell` passed it to the user's command, which then failed on it. The marker now
    follows the `<{…}` part, where array.sty's and latex.ltx's cell group ends. Guard
    `perfect_kernel_batchr423fix::collcell_multicolumn_collects_to_endcollectcell`.
