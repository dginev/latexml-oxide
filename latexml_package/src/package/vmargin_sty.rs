use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  DefRegister!("\\PaperWidth" =>  Dimension::new(0));
  DefRegister!("\\PaperHeight" => Dimension::new(0));
  DefConditional!("\\ifLandscape");
  def_macro_noop("\\setpapersize[]{}")?;
  def_macro_noop("\\setmargins{}{}{}{}{}{}{}{}")?;
  def_macro_noop("\\setmarginsrb{}{}{}{}{}{}{}{}")?;
  def_macro_noop("\\setmargnohf{}{}{}{}")?;
  def_macro_noop("\\setmargnohfrb{}{}{}{}")?;
  def_macro_noop("\\setmarg{}{}{}{}")?;
  def_macro_noop("\\setmargrb{}{}{}{}")?;
  def_macro_noop("\\margin@offset")?;
  def_macro_noop("\\shiftmargins")?;
  // vmargin.sty sets `\textwidth` as it loads (`\setpapersize{A4}`, `\setmarginsrb{35mm}{20mm}…`), which this binding
  // does not: no float's line claims the declared page (OXIDIZED_DESIGN_DIVERGENCES #1190).
  withdraw_exact_panel_page();
});
