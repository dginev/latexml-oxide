use crate::prelude::*;
#[rustfmt::skip]
LoadDefinitions!({
  // The text family palatino.sty sets, kept by the lock of `\rmdefault` & co. for `text_metrics_known`.
  RawTeX!(r"\def\lx@dropped@rmdefault{ppl}\def\lx@dropped@sfdefault{phv}\def\lx@dropped@ttdefault{pcr}");
});
