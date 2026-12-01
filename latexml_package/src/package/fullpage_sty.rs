use crate::prelude::*;
LoadDefinitions!({
  // Ignore the options
  for option in ["in", "cm", "plain", "empty", "headings", "myheadings"] {
    DeclareOption!(option, None);
  }
  ProcessOptions!();
  // fullpage.sty:63-64 sets `\textwidth` to the paper less two margins, which this binding does not: no float's line
  // claims the declared page (OXIDIZED_DESIGN_DIVERGENCES #1190).
  withdraw_exact_panel_page();
  // Nothing else to do....
});
