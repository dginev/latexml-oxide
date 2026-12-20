  - **titlesec keeps its format record.** `\ttlf@section` and its siblings hold each title format as titlesec.sty
    keeps it: filled at titlesec's load from the sectioning command's `\@startsection` call, replaced by each
    `\titleformat`, and changed in its format alone by `\titleformat*`. A document that reads the format back (to
    add `\MakeUppercase` to it) no longer errs "Argument of \@secondofsix has an extra }". Guards in
    `perfect_kernel_batchebtitlesec`.
