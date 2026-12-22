use crate::prelude::*;
// lmodern.sty — no-op (font package, nothing to do for LaTeXML)
#[rustfmt::skip]
LoadDefinitions!({
  // The text family lmodern.sty sets (over a class's Times), kept by the lock of `\rmdefault` & co. for
  // `text_metrics_known`.
  RawTeX!(r"\def\lx@dropped@rmdefault{lmr}\def\lx@dropped@sfdefault{lmss}\def\lx@dropped@ttdefault{lmtt}");
});
