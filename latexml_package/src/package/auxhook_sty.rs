use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: auxhook.sty.ltxml
  // auxhook.sty:44-50: `\relax` once the document has opened its .aux file; no .aux is written here. KOMA-Script reads it
  // at `\begin{document}` (scrartcl.cls 2022 :924).
  RawTeX!(r"\global\let\@beginmainauxhook\relax");
  def_primitive_noop("\\AddLineBeginAux{}")?;
  def_primitive_noop("\\AddLineBeginMainAux{}")?;
  def_primitive_noop("\\AddLineBeginPartAux{}")?;
});
