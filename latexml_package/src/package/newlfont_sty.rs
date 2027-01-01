use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  Let!("\\pcal", "\\@undefined");
  Let!("\\pmit", "\\@undefined");
  Let!("\\cal",  "\\mathcal");
  Let!("\\mit",  "\\mathnormal");
  // newlfont.sty: an alphabet reads its argument again, where latex209.def made it a switch.
  RawTeX!(r"\let\math@bgroup\bgroup\def\math@egroup#1{#1\egroup}");
  RequirePackage!("latexsym");
});
