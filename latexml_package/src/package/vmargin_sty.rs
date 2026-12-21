use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // (vmargin.sty:162-177 sets A4 paper and its margins at load, which this binding does not: no line or width is stated
  // from the page, FIGURE_MODEL.md §7 row 2b)
  declare_page_unknown(true);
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
});
