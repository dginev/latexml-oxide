use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: a4wide.sty.ltxml
  // Nothing to do here! But a4wide.sty:24-40 sets `\textwidth` (5.875in at 10pt), which this binding does not: no
  // float's line claims the declared page (OXIDIZED_DESIGN_DIVERGENCES #1190).
  withdraw_exact_panel_page();
});
