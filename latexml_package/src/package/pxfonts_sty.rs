use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: pxfonts.sty.ltxml
  // As far as LaTeXML is concerned, these are identical — but pxfonts.sty has no `\varmathbb`
  // (txfonts.sty:920), so a txfonts loaded only for pxfonts leaves it undefined.
  let txfonts_before = package_loaded("txfonts");
  RequirePackage!("txfonts");
  // The text family pxfonts.sty sets, kept by the lock of `\rmdefault` & co. for `text_metrics_known`.
  RawTeX!(r"\def\lx@dropped@rmdefault{pxr}\def\lx@dropped@sfdefault{pxss}\def\lx@dropped@ttdefault{pxtt}");
  if !txfonts_before {
    assign_meaning(&T_CS!("\\varmathbb"), Stored::None, None);
  }
  // pxfonts.sty:102, as txfonts.sty's (txfonts_sty.rs).
  RawTeX!(r"\DeclareSymbolFont{AMSb}{U}{pxsyb}{m}{n}");
});
