  - **LIPIcs and OASIcs papers show their copyright, event and series as one block, as the first page's footer prints
    them.** The copyright holder, the licence, the event's long title, the editors with the article number, the series
    and the publisher are one publication note at the title, in place of a row of eleven hover notes
    ("event-shorttitle: ICALP 2021"); the event's DOI is the "Digital Object Identifier" note the title block prints.
    Each line shows only where the paper sets its field, and the holder and licence lines read as the paper's copy of
    the class prints them: the older `lipics.cls` with an optional licence prints "© holder" alone without one, and
    "licensed under Creative Commons License BY" for `\Copyright[by]{…}`; a copy whose footer prints only the holder
    and licence lines (`lipics-v2016-arxiv.cls`) keeps only those. Under `\hideLIPIcs` (or `\hideOASIcs`), even one
    given after `\maketitle`, the PDF prints neither, and neither is kept; where the paper's copy defines no
    `\hideLIPIcs` (`lipics.cls`, `lipics-v2016.cls`) it is an undefined command, as in pdflatex, and both are kept.
    The running title and author, the footer's short title and the event's date, location and volume, which the page
    prints only in its heads, footer box or PDF metadata, are no longer notes. Guards
    `perfect_kernel_batchlipicsmetamarks::{lipics_copyright_line_is_one_pubnote,
    lipics_hidden_copyright_line_prints_nothing, lipics_anonymous_copyright_holder,
    lipics_copyright_line_unset_fields_print_nothing, lipics_volumeinfo_copyright_line,
    oasics_copyright_line_names_its_series, lipics_copyright_reads_the_copys_shape,
    lipics_hide_after_maketitle_and_per_series, lipics_copyright_line_follows_the_copys_footer,
    lipics_hide_only_where_the_copy_defines_it}`.
