use crate::prelude::*;
#[rustfmt::skip]
LoadDefinitions!({
  // The text family times.sty:27-29 sets, kept by the lock of `\rmdefault` & co. for `text_metrics_known`.
  RawTeX!(r"\def\lx@dropped@sfdefault{phv}\def\lx@dropped@rmdefault{ptm}\def\lx@dropped@ttdefault{pcr}");
});
