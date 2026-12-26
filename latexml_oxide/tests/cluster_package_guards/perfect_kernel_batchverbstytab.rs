//! Guards for batch VERBSTYTAB: a tab in verbatim.sty's readers is an obeyed space (latex.ltx:15430-15434
//! `\@vobeytabs`, run by verbatim.sty:50), `␣` under `\@setupverbvisiblespace`; never OT1 slot 9 `Ψ`.
use super::perfect_kernel_batch46::{convert, error_count, warning_count};

/// Every `<tag …>…</tag>` element of `xml` (not nesting itself), whole, in document order.
fn elements<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
  let close = format!("</{tag}>");
  [format!("<{tag} "), format!("<{tag}>")]
    .iter()
    .flat_map(|open| xml.match_indices(open.as_str()).map(|(at, _)| at))
    .collect::<std::collections::BTreeSet<_>>()
    .into_iter()
    .map(|at| &xml[at..xml[at..].find(&close).expect("closed element") + at + close.len()])
    .collect()
}

/// Every `<verbatim …>…</verbatim>` element of `xml`, whole, in document order.
fn verbatims(xml: &str) -> Vec<&str> { elements(xml, "verbatim") }

/// The repro: `{verbatim}` with a tab between words, a leading tab and two tabs in a row; `{verbatim*}`;
/// `\verbatiminput` and `\verbatiminput*` of a file with tabs (whose star was read as the file name). 1605.07330.
#[test]
fn verbatim_sty_tab_is_an_obeyed_space() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/verbatim_sty_tab_is_a_space.tex"
  );
  let (stderr, xml) = convert(tex, false);
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_eq!(
    verbatims(&xml),
    [
      "<verbatim font=\"typewriter\">\na b c\n lead\nx  y\n</verbatim>",
      "<verbatim font=\"typewriter\">\na\u{2423}b\u{2423}c\n</verbatim>",
      "<verbatim font=\"typewriter\">p q\n r\n</verbatim>",
      "<verbatim font=\"typewriter\">p\u{2423}q\n\u{2423}r\n</verbatim>",
    ],
    "{xml}"
  );
}

/// `{verbatim*}`'s visible space is local to its group (latex.ltx:15474 `\@setupverbvisiblespace` inside the
/// environment's `\begingroup`): a `{verbatim}` after it, and one in a user environment wrapping `\verbatim`, print
/// plain spaces; a user environment wrapping `\verbatim*` prints `␣` (pdflatex: `c d`, `e f`, `g␣h`).
#[test]
fn verbatim_sty_visible_space_stays_in_its_group() {
  let tex = "\\documentclass{article}\n\\usepackage{verbatim}\n\\newenvironment{code}{\\verbatim}{\\endverbatim}\n\
\\newenvironment{scode}{\\csname verbatim*\\endcsname}{\\csname endverbatim*\\endcsname}\n\\begin{document}\n\
\\begin{verbatim*}\na\tb\n\\end{verbatim*}\n\\begin{verbatim}\nc\td\n\\end{verbatim}\n\
\\begin{code}\ne\tf\n\\end{code}\n\\begin{scode}\ng\th\n\\end{scode}\n\\end{document}\n";
  let (stderr, xml) = convert(tex, false);
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_eq!(
    verbatims(&xml),
    [
      "<verbatim font=\"typewriter\">\na\u{2423}b\n</verbatim>",
      "<verbatim font=\"typewriter\">\nc d\n</verbatim>",
      "<verbatim font=\"typewriter\">\ne f\n</verbatim>",
      "<verbatim font=\"typewriter\">\ng\u{2423}h\n</verbatim>",
    ],
    "{xml}"
  );
}

/// No-regression (passes on base; the brief asks for it): without verbatim.sty the kernel's `{verbatim}` and
/// `{verbatim*}` already print a tab as a space and `␣` (KNOWN_PERL_ERRORS #165), and fancyvrb's `{Verbatim}` and
/// listings expand it to their tab stop; neither reaches `explode_verbatim_line`.
#[test]
fn kernel_fancyvrb_listings_tabs_unchanged() {
  let tex = "\\documentclass{article}\n\\usepackage{fancyvrb}\n\\usepackage{listings}\n\\begin{document}\n\
\\begin{verbatim}\na\tb\n\tlead\n\\end{verbatim}\n\\begin{verbatim*}\nc\td\n\\end{verbatim*}\n\
\\begin{Verbatim}\ne\tf\n\\end{Verbatim}\n\\begin{lstlisting}\ng\th\n\\end{lstlisting}\n\\end{document}\n";
  let (stderr, xml) = convert(tex, false);
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_eq!(
    verbatims(&xml),
    [
      "<verbatim font=\"typewriter\">\na b\n lead\n</verbatim>",
      "<verbatim font=\"typewriter\">\nc\u{2423}d\n</verbatim>",
    ],
    "{xml}"
  );
  assert!(
    xml.contains("<text class=\"ltx_verbatim\" font=\"typewriter\" width=\"345.0pt\">e<text width=\"42.0pt\"/>f</text>"),
    "{xml}"
  );
  assert_eq!(
    elements(&xml, "listingline"),
    [
      "<listingline xml:id=\"lstnumberx1\"><text class=\"ltx_lst_identifier\">g</text><text class=\"ltx_lst_space\">       </text><text \
       class=\"ltx_lst_identifier\">h</text></listingline>"
    ],
    "{xml}"
  );
  assert!(!xml.contains('Ψ'), "{xml}");
}

/// moreverb (round 1 review, B1 and S2): a verbatim line's tab follows its catcode. `\verbatimwrite` keeps it other
/// (moreverb.sty:26) and writes it, so `\verbatimtabinput` and `\listinginput` indent 8 and 16 columns; `{listing}` and
/// `{verbatimtab}` run the active tab's tab stops (moreverb.sty:42-60); `{listing*}` prints the other tab as OT1 slot 9
/// `Ψ`, from moreverb v2.3b (2026/10/26) on as `␣`; a `{verbatim}` tab only fills moreverb's `\toks@`. pdflatex alike,
/// its spaces U+00A0 here.
#[test]
fn moreverb_tab_follows_its_catcode() {
  if !latexml::util::test::check_requirements(&["moreverb.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/moreverb_tab_follows_its_catcode.tex"
  );
  let (stderr, xml) = convert(tex, true);
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  let tt = |s: &str| format!("<p><text font=\"typewriter\">{s}</text></p>");
  let line = |n: u32, s: &str| {
    format!(
      "<p><text fontsize=\"90%\" width=\"0.0pt\">{n}</text><text font=\"typewriter\">\u{2003}\u{2002}{s}</text></p>"
    )
  };
  let nb = |n: usize| "\u{a0}".repeat(n);
  // v2.3b's `\listingcont*` runs `\@setupverbvisiblespace\@vobeyspaces`
  let moreverb = latexml::util::test::kpse_text("moreverb.sty").expect("moreverb.sty");
  let star_tab = if moreverb.contains(r"\@setupverbvisiblespace\@vobeyspaces") {
    "p\u{2423}q"
  } else {
    "p\u{3a8}q"
  };
  assert_eq!(
    elements(&xml, "p"),
    [
      tt(&format!("{}if{}x:", nb(8), nb(1))),
      tt(&format!("{}return{}1", nb(16), nb(1))),
      line(1, ""),
      line(2, &format!("{}if{}x:", nb(8), nb(1))),
      line(3, &format!("{}return{}1", nb(16), nb(1))),
      line(1, ""),
      line(2, &format!("x{}y", nb(7))),
      line(3, &format!("ab{}c", nb(14))),
      tt(&format!("a{}b", nb(3))),
      tt(&format!("abc{}d", nb(1))),
      line(1, ""),
      line(2, star_tab),
    ],
    "{xml}"
  );
  assert_eq!(
    verbatims(&xml),
    ["<verbatim font=\"typewriter\">\nmn\n</verbatim>"],
    "{xml}"
  );
}

/// A copy of verbatim.sty:85-87's `{verbatim*}` (round 1 review, S3) runs `\@setupverbvisiblespace`, which the binding
/// hooks: its spaces and tab print `␣` (pdflatex `a␣b␣c`), and the `{verbatim}` after it plain spaces.
#[test]
fn copied_verbatim_star_shows_visible_spaces() {
  let tex = "\\documentclass{article}\n\\usepackage{verbatim}\n\\makeatletter\n\\newenvironment{vis}{\\begingroup\\@verbatim\
\\@setupverbvisiblespace\\@vobeyspaces\\verbatim@start}{\\endgroup}\n\\makeatother\n\\begin{document}\n\
\\begin{vis}\na b\tc\n\\end{vis}\n\\begin{verbatim}\nd e\tf\n\\end{verbatim}\n\\end{document}\n";
  let (stderr, xml) = convert(tex, false);
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_eq!(
    elements(&xml, "p"),
    ["<p><text font=\"typewriter\">a\u{2423}b\u{2423}c</text></p>"],
    "{xml}"
  );
  assert_eq!(
    verbatims(&xml),
    ["<verbatim font=\"typewriter\">\nd e f\n</verbatim>"],
    "{xml}"
  );
}

/// A second load of verbatim.sty (`\input`, `\InputIfFileExists`) after `\usepackage` changes nothing (verbatim.sty:43):
/// the binding's saved `\@vobeyspaces`/`\@setupverbvisiblespace` must not save their own wrappers and recurse (Fatal, an
/// empty document). pdflatex `a␣b␣c`, `d e`.
#[test]
fn verbatim_sty_reload_keeps_its_wrappers() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/verbatim_sty_reload_loads_once.tex"
  );
  let (stderr, xml) = convert(tex, false);
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_eq!(
    verbatims(&xml),
    [
      "<verbatim font=\"typewriter\">\na\u{2423}b\u{2423}c\n</verbatim>",
      "<verbatim font=\"typewriter\">\nd e\n</verbatim>",
    ],
    "{xml}"
  );
}

/// `\verbatiminput` reads its lines after its setup (verbatim.sty:207-217), so a user's active tab
/// is the setup's obeyed space there, `␣` under the star (pdflatex `X[TAB]Y`, `p␣q`, `p q`).
#[test]
fn verbatiminput_setup_precedes_its_lines() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/verbatiminput_setup_precedes_its_lines.tex"
  );
  let (stderr, xml) = convert(tex, false);
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_eq!(elements(&xml, "p"), ["<p>X[TAB]Y</p>"], "{xml}");
  assert_eq!(
    verbatims(&xml),
    [
      "<verbatim font=\"typewriter\">p\u{2423}q\n</verbatim>",
      "<verbatim font=\"typewriter\">p q\n</verbatim>",
    ],
    "{xml}"
  );
}
