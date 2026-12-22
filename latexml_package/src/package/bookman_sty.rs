use crate::prelude::*;
#[rustfmt::skip]
LoadDefinitions!({
  // The text family bookman.sty sets, kept by the lock of `\rmdefault` & co. for `text_metrics_known`.
  RawTeX!(r"\def\lx@dropped@rmdefault{pbk}\def\lx@dropped@sfdefault{pag}\def\lx@dropped@ttdefault{pcr}");
});
