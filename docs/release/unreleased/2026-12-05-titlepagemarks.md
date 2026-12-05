  - **A title page's `\thanks` notes carry the marks it prints**: report, book and `[titlepage]` article mark them in
    the `\thefootnote` in force as `\maketitle` begins (arabic, a preamble's `\fnsymbol`), titling's series after it,
    where the `\@makefnmark` in force prints the mark, itself or through a macro it calls (scrextend's).
    Guard `perfect_kernel_batchfmmarks::notes_are_marked_only_where_the_class_prints_marks`.
