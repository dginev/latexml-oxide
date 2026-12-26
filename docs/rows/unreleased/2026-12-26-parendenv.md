## Rows

v0.8.2:

  - DISPLAYINBOX — [layout] what a box holds is measured short: displays, headings, `{center}`, `{quote}` without their spaces above and
    below, a display's rows and the text around it as one line, a `{…}` group in vertical mode as one line, a `[c]` box with one item
    not centred; lists are too high (their `\itemsep`, enumitem's keys). The rule: an environment without a box stands in the list
    around it as its own items (latex.ltx `\addvspace`, tex.web §679), as `{verbatim}`'s lines do. TeX's height alone does not make a
    frame fit its text on the page (78 of 223 frames still run out): decide first whether the page draws simple frames itself
    (2607.20926 A1.F17: two table rows below the border, its code block without the spaces); 3
  - CODELINEBREAK — [layout] a line of `{alltt}` or verbatim.sty's `{verbatim}` wider than its box is measured as two or three
    lines, where TeX's obeyed space `\leavevmode\nobreak\ ` never breaks (2503.23989, 75-115 px of empty frame): a space after a
    `\nobreak`, and a tie, are no breakpoint (tex.web §866) in `compute_boxes_size_words`; `{spverbatim}` counts one line too many,
    an empty `{alltt}` is `<code>`, EPUB and JATS print the newline that begins a `<pre>`; 2

## Notes

- PARENDENV: `{verbatim}`, `{alltt}` and amsthm's `{proof}` end the paragraph before them, as `\trivlist` does, and their lines are the
  box's; fancyvrb's, listings' and moreverb's did already. The spaces above and below them are row DISPLAYINBOX.
