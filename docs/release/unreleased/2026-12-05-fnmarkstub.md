  - **`\footref` prints its footnote's mark as a superscript**, as LaTeX does: the kernel's `\@makefnmark`
    (latex.ltx) now stands, as in Perl, where a stub printed the bare reference; marks printed through it (nccfoots'
    `\Footnotemark`) are superscripts too (issue #1211). Guard row `footref_prints_the_kernel_superscript_mark`.
