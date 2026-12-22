use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // The text family mathptm.sty sets, kept by the lock of `\rmdefault` & co. for `text_metrics_known`.
  RawTeX!(r"\def\lx@dropped@rmdefault{ptm}");
  // Perl: mathptm.sty.ltxml
  // Nothing much to do here.
  DefMath!("\\omicron", "\u{03BF}"); // GREEK SMALL LETTER OMICRON
});
