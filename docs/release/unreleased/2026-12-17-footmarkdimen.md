  - **A tufte sidenote is marked by its number**: `\sidenote[][<offset>]` and `\sidenote` (tufte-book, tufte-handout and
    renamed copies of the class) marked each margin note with the offset's text, such as ".22636pt14" or ".0pt0" (ar5iv
    issue 333); the offset, an argument of the class's own `\@footnotetext`, is now dropped and the note marked 1, 2, 3
    as its in-text mark, and `\sidenote[7]` marks its note 7; a `\footnotemark` of the same number leaves the sidenote's
    text where it is. A footnote `[<n>]` naming a length or skip register is its value in sp, as pdflatex reads it, with
    no unit left in the text; one naming a token register is "Missing number". Guard rows `cross-references/`
    `tufte_sidenote_vertical_offset_is_no_mark`, `tufte_sidenote_given_number_marks_its_note`,
    `saved_footnotetext_called_with_a_class_offset`, `tufte_sidenote_is_no_footnotemark_text`,
    `footnotetext_dimen_and_glue_register_marks_are_their_sp_value`, `footnotemark_toks_register_is_missing_number`.
