### OD-NEXT. `\if` and `\ifcat` read LaTeX's `\par` as the macro it is

`\par` stays the primitive `\lx@normal@par`, as in Perl, but `ExpandedIfToken` (`tex_logic.rs`) reads a token with that
meaning as LaTeX's `\para_end:` expands (latex.ltx:9088-9108; tex.web §506): the operand is `\relax`, and out of an
`\hbox` the paragraph end stays in the input, so `\if\par` is true and the paragraph still ends. Only where
`\para_end:` is defined; a `\par` the document redefined is read as it stands. Perl: KNOWN_PERL_ERRORS KPE-NEXT2.
Not modelled: the list environments' `\par` (`\@setpar`, latex.ltx:9031), where pdflatex's test is false. Guards:
`guard_rows::parameter_conditional` (`if_par_ending_an_input_file_keeps_the_rest`, `if_par_is_true_as_the_macro_par`).
