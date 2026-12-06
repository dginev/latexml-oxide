//! Red/green guards for batch AMSSPLITRELET: amsmath's gather (amsmath.sty:1565 `\gather@`) and align family (:1749
//! `\start@align`) `\let\split\insplit@`, so `{split}` inside them is amsmath's whatever a document made of `\split`
//! (2605.03921: a recursive `\renewcommand`, Fatal; 2207.02118: a symbol, 43 Errors); `{equation}` keeps the
//! document's. Each guard converts its repro under `tools/perfect_kernel/repros/ams-internals/`, against pdflatex.
use latexml::util::test::{convert_with, element_count};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/ams-internals/",
      $path
    ))
  };
}

/// Converts `tex` and the same document with `redef` (the document's `\split`) removed and every remaining `\split`
/// replaced by `body`; both convert cleanly and give the same XML.
fn same_as_without(tex: &str, redef: &str, body: &str) {
  assert!(tex.contains(redef), "{tex}");
  let plain = tex
    .replace(redef, "")
    .replace("\\split}", &format!("{body}}}"));
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let (plain_log, plain_xml) = convert_with(&plain, Some(PRELOAD));
  assert_eq!(
    (error_count(&plain_log), warning_count(&plain_log)),
    (0, 0),
    "{plain_log}"
  );
  assert!(xml.contains("ltx_eqn_"), "{xml}");
  assert_eq!(xml, plain_xml);
}

/// amsmath.sty:1565, :1749: `{split}` in `{gather}`, `{gather*}` and the whole align family (align, flalign, alignat,
/// xalignat, their stars, xxalignat) is `\insplit@` under a document's `\def\split{{\mathrm{split}}}`, and the
/// document's `\split` is back after the display (`$G^{\split}$` "Gsplit", pdflatex 0 `!`; was 101 Errors + Fatal);
/// a recursive `\renewcommand{\split}[1]{\begin{split}#1\end{split}}` never runs in `{align}` (was
/// Fatal:Timeout:PushbackLimit). Each document converts as it does without its `\split`.
#[test]
fn align_and_gather_split_is_amsmath_s() {
  same_as_without(
    repro!("amsmath_split_redefined_in_gather_and_the_align_family.tex"),
    "\\def\\split{{\\mathrm{split}}}\n",
    "{\\mathrm{split}}",
  );
  same_as_without(
    repro!("amsmath_split_renewed_runs_amsmath_s_in_align.tex"),
    "\\renewcommand{\\split}[1]{\\begin{split}#1\\end{split}}\n",
    "",
  );
}

/// No-regression CONTROL (the brief's boundary row): `{equation}` re-lets nothing (amsmath.sty:2382), so its
/// `{split}` runs the document's `\split` and errs, as in pdflatex (5 `!`); the text after it is kept.
#[test]
fn equation_split_keeps_the_documents_split() {
  let (log, xml) = convert_with(
    repro!("amsmath_split_redefined_in_equation_errs.tex"),
    Some(PRELOAD),
  );
  assert_eq!(error_count(&log), 3, "{log}");
  assert_eq!(
    element_count(&xml, "Math", &["tex=\"G^{{\\mathrm{split}}}\""]),
    1,
    "{xml}"
  );
}
