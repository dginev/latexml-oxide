  - **A `\[` inside a table cell or a box no longer turns the rest of the paper into math.** In an `l`, `c` or `r`
    column, an `\mbox` or an `\hbox`, `\[` is an empty formula, as in LaTeX, so table rows that start `\[[O iii]` keep
    their label as text and papers that used the idiom no longer stop at the error limit; displays in paragraphs,
    paragraph columns, `\parbox`, `minipage` and footnotes are unchanged. Inside environments that have no mode of
    their own, such as setspace's `onehalfspace` or `doublespace`, `\[` and `$$` open a display when the
    environment is in a paragraph, as in LaTeX (`$$` there used to give no display).
