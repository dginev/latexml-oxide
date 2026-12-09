  - **enumitem's description `style=nextline` and `style=multiline` are laid out**: the list carries the class
    `ltx_description_nextline` or `ltx_description_multiline`, and the bundled stylesheet starts the item text at the
    list's indent, a `nextline` label wider than the indent on its own line, a `multiline` label wrapped inside it,
    its words whole up to half the list's width (issue 1210).
  - **A list nested in an enumitem list with `leftmargin=` keeps its own default indent** in the bundled stylesheet,
    instead of taking the outer list's margin again.
