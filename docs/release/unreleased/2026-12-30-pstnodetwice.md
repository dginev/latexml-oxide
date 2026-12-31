  - **A PSTricks frame node no longer ends the conversion when pst-node is read twice.** A `.tex` binding now runs once per
    document however often its file is `\input` (`pst-coil`, `pst-tree`, `pstricks-add`, `pst-sigsys` beside `pst-node`
    with `\fnode`, `\psfblock` or `\Tf` ended in "Infinite digestion loop"); a raw file is still read again.
