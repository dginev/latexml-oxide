use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: minimal.cls.ltxml — loads article class
  LoadClass!("article");
  // minimal.cls runs no size file: `\parindent` is the format's (latex.ltx:536), not article's size10.clo:90.
  RawTeX!(r"\parindent=20pt");
});
