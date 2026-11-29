//! Red/green guard for batch IEEEAPPX: IEEEtran's `\appendix` reads only its optional argument, so a `{` after it
//! opens a plain group (IEEEtran.cls:5719-5745) that OXIDIZED_DESIGN_DIVERGENCES #793's look-ahead must not read as
//! an argument. Witnesses 2501.11844 (an unclosed `\appendix{`), 2002.07641 (`\appendix{}`).
use latexml::util::test::{assert_element, convert_with, element_count};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

/// The `<appendix>` head as the binding makes it after an argument-less `\appendix`.
const HEAD: &str = "<appendix inlist=\"toc\" xml:id=\"A1\"><tags><tag>Appendix</tag>\
 <tag role=\"refnum\">A</tag><tag role=\"typerefnum\">Appendix A</tag></tags>\
 <title><tag close=\" \">Appendix</tag></title><toctitle><tag close=\" \">A</tag></toctitle>";

/// A `{` after an argument-less `\appendix` is the class's plain group (pdflatex "APPENDIX", then the group's
/// content): red on main 07f3eeb, the look-ahead read the group as an argument — an unclosed one (2501.11844, repro
/// sectioning-frontmatter/ieeetran_appendix_open_brace_group) ran to the end of the file, 5 Errors and no appendix;
/// a closed one froze its catcodes, so a `\verb` in it erred (4 Errors). An empty group still skips to the
/// `\section` that titles the appendix (#793; `{}` itself and `[<title>]` are rows of
/// `perfect_kernel_batch78d::ieeetran_appendix_with_a_title_is_one_appendix`).
#[test]
fn ieeetran_appendix_brace_opens_a_plain_group() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/sectioning-frontmatter/ieeetran_appendix_open_brace_group.tex"
  );
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  // The one Warning is pdflatex's "(\end occurred inside a group at level 2)".
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert_element(
    &xml,
    "appendix",
    &["xml:id=\"A1\""],
    &format!(
      "{HEAD}<subsection inlist=\"toc\" xml:id=\"A1.SS1\"><tags><tag>A.</tag>\
 <tag role=\"refnum\">A</tag><tag role=\"typerefnum\">§A</tag></tags><title><tag close=\" \">A.</tag>\
 <text font=\"italic\" xml:id=\"A1.SS1.1\">Proof of Property 1</text></title><toctitle>\
 <tag close=\" \">A</tag>Proof of Property 1</toctitle><para xml:id=\"A1.SS1.p1\"><p xml:id=\"A1.SS1.p1.1\">\
 <text font=\"italic\" xml:id=\"A1.SS1.p1.1.1\">Take the transformation as an example.</text></p></para>\
 </subsection></appendix>"
    ),
  );
  let tail = "\\appendix{\n\\subsection{Proof of Property 1}\n{\\itshape\nTake the transformation as an example.\n";
  // (name, replacement of the appendix part, the whole appendix element)
  for (name, replacement, appendix) in [
    (
      "a closed group with \\verb",
      "\\appendix{Code \\verb|#$%| here.}\nAfter.\n",
      format!(
        "{HEAD}<para xml:id=\"A1.p1\"><p xml:id=\"A1.p1.1\">Code \
 <verbatim font=\"typewriter\" xml:id=\"A1.p1.1.1\">#$%</verbatim> here.\nAfter.</p></para></appendix>"
      ),
    ),
    (
      "a closed group of text",
      "\\appendix{Closed group text.}\nAfter text.\n",
      format!("{HEAD}<para xml:id=\"A1.p1\"><p xml:id=\"A1.p1.1\">Closed group text.\nAfter text.</p></para></appendix>"),
    ),
    (
      "a group of a space, then the \\section",
      "\\appendix{ }\n\\section{Proof of X}\nProof text.\n",
      "<appendix inlist=\"toc\" xml:id=\"A1\"><tags><tag>Appendix</tag><tag role=\"refnum\">A</tag>\
 <tag role=\"typerefnum\">Appendix A</tag></tags><title><tag close=\" \">Appendix</tag>Proof of X</title>\
 <toctitle><tag close=\" \">A</tag>Proof of X</toctitle><para xml:id=\"A1.p1\"><p xml:id=\"A1.p1.1\">Proof text.\
 </p></para></appendix>"
        .to_string(),
    ),
  ] {
    let variant = tex.replace(tail, replacement);
    let (log, xml) = convert_with(&variant, Some(PRELOAD));
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{name}: {log}");
    assert_eq!(element_count(&xml, "appendix", &[]), 1, "{name}: {xml}");
    assert_element(&xml, "appendix", &["xml:id=\"A1\""], &appendix);
  }
}
