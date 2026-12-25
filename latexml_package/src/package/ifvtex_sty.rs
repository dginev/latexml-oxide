//! ifvtex.sty — VTeX detection (replaced by iftex)
//! Perl: ifvtex.sty.ltxml
use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  RequirePackage!("iftex");
  // ifvtex.sty:20-24, false without VTeX (geometry.sty:1073 reads `\ifvtexdvi`; Perl's binding defines none)
  RawTeX!(r"\let\ifvtexdvi\iffalse\let\ifvtexpdf\iffalse\let\ifvtexps\iffalse\let\ifvtexhtml\iffalse\let\ifvtexgex\iffalse");
});
