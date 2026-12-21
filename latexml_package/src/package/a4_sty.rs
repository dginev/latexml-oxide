use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // (a4.sty:50-87 sets `\textwidth` by `\@ptsize`, which this binding does not: no line or width is stated from the
  // page, FIGURE_MODEL.md §7 row 2b)
  declare_page_unknown(true);
  // Perl: a4.sty.ltxml
  def_macro_noop("\\WideMargins")?;
  DefRegister!("\\ExtraWidth" => Dimension::new(0));
});
