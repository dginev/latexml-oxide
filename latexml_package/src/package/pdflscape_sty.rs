use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: pdflscape.sty.ltxml
  RequirePackage!("lscape");
  RequirePackage!("ifpdf");
  RequirePackage!("ifxetex");
  // pdflscape-nometadata.sty:156-222: they set the page's `/Rotate` and print nothing; a class or a paper turns a page
  // of its own with them (2504.03830, 2607.00078).
  def_macro_noop("\\PLS@Rotate{}")?;
  def_macro_noop("\\PLS@AddRotate{}")?;
  def_macro_noop("\\PLS@RemoveRotate")?;
});
