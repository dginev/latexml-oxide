use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // (a4wide.sty sets `\textwidth` 5.875in/6.125in/6.375in by `\@ptsize`, which this binding does not: no line or width
  // is stated from the page, FIGURE_MODEL.md §7 row 2b)
  declare_page_unknown(true);
  // Perl: a4wide.sty.ltxml
  // Nothing to do here!
});
