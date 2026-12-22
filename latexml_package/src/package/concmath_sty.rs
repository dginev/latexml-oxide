use crate::prelude::*;
#[rustfmt::skip]
LoadDefinitions!({
  // The text family concmath.sty sets, kept by the lock of `\rmdefault` & co. for `text_metrics_known`.
  RawTeX!(r"\def\lx@dropped@rmdefault{ccr}");
});
