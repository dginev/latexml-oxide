use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: a4.sty.ltxml
  def_macro_noop("\\WideMargins")?;
  DefRegister!("\\ExtraWidth" => Dimension::new(0));
  // a4.sty:59-105 sets `\textwidth` (5in at 10pt), which this binding does not: no float's line claims the declared
  // page (OXIDIZED_DESIGN_DIVERGENCES #1190).
  withdraw_exact_panel_page();
});
