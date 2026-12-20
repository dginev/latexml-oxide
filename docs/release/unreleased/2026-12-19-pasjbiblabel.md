  - **A PASJ reference's label is no longer read as typeset text.** The PASJ classes write a `\bibitem`'s label only
    to the `.aux`, so a malformed accent in it (`{M{\u}ller}`) is now a Warning naming the entry, not two Errors;
    the label stays the entry's tag. Guards in `perfect_kernel_batchpasjbiblabel`.
