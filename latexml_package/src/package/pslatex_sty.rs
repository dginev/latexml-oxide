use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // The text family pslatex.sty sets, kept by the lock of `\rmdefault` & co. for `text_metrics_known`.
  RawTeX!(r"\def\lx@dropped@sfdefault{phv}\def\lx@dropped@rmdefault{ptm}\def\lx@dropped@ttdefault{pcr}");
  // Perl: pslatex.sty.ltxml
  // Nothing much to do here.
  DefMath!("\\omicron", "\u{03BF}"); // GREEK SMALL LETTER OMICRON
});
