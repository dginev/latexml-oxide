//! Guards for BINDGAPS3: three names a file read raw takes from a binding. The standard classes' paper options set
//! `\paperwidth`/`\paperheight` (article.cls:53-74; amsart.cls:97-101; IEEEtran.cls:296-320), which layaureo.sty:35
//! tests (1805.05584, 1805.09996, 1807.08269); hyperref keeps the class's `\appendix` and url.sty's `\url` as
//! `\HyOrg@appendix`/`\HyOrg@url` (hyperref.sty:6785-6808, :4797; JASA.cls's wrapper: 2111.09493, 2201.08583,
//! 2202.04150); graphicx reads `\rotatebox` through `\Grot@box@std`/`\Grot@box@kv` (graphicx.sty:217-226), which
//! realboxes.sty:299-302 calls (2010.14413, 2010.15742, 2011.08018). One test per binding; each row converts a repro or
//! an inline variant and asserts the exact Error and Warning counts and the whole result.

use latexml::util::test::{
  convert_files_with, error_count, kpse_has, vendored_fixtures, warning_count,
};
use regex::Regex;

use super::{
  perfect_kernel_batch84b::text, perfect_kernel_batchmtreduce::NEURIPS_COMMENTED,
  perfect_kernel_batchz4::run,
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// The paper's width and height a document printed as `PW=… PH=…`.
fn paper(xml: &str) -> (String, String) {
  let found = Regex::new(r"PW=(\S+?pt)\s*PH=(\S+?pt)")
    .expect("regex")
    .captures(xml)
    .unwrap_or_else(|| panic!("no PW=/PH= in {xml}"));
  (found[1].to_string(), found[2].to_string())
}

const A4: (&str, &str) = ("597.50787pt", "845.04684pt");
const A4_LANDSCAPE: (&str, &str) = ("845.04684pt", "597.50787pt");
const A5: (&str, &str) = ("421.10078pt", "597.50787pt");
const LETTER: (&str, &str) = ("614.295pt", "794.96999pt");
const LETTER_LANDSCAPE: (&str, &str) = ("794.96999pt", "614.295pt");

/// A class's paper option sets the paper registers as the class file does (pdflatex's values, `\the`); a class given
/// none keeps letter paper. Rows: the layaureo witness shape and each paper option of article, `landscape` after a
/// paper and alone, the last of two papers, report, book, the classes passing their options to article (llncs,
/// extarticle, elsarticle, revtex4-2), the classes with options of their own (amsart, amsbook, IEEEtran, its letterpaper
/// default), and geometry's paper state (geometry.sty:625-645 `\Gm@adjustpaper`; 1807.08269's `\geometry{a4paper}`
/// before layaureo): the class options it reads first, the swap a paper key or a change of orientation sets, the
/// paper `\newgeometry` keeps.
#[test]
fn bindgaps3_paper_options_set_the_paper_registers() {
  let mut rows: Vec<(String, (&str, &str))> = vec![
    (
      repro!("class-bindings/paper_option_landscape_swaps_paper_registers.tex").into(),
      A4_LANDSCAPE,
    ),
    (
      repro!("class-bindings/paper_option_amsart_landscape.tex").into(),
      A4_LANDSCAPE,
    ),
    (
      repro!("class-bindings/paper_option_ieeetran_a4.tex").into(),
      A4,
    ),
  ];
  if kpse_has("layaureo.sty") {
    rows.push((
      repro!("class-bindings/paper_option_sets_paper_registers_layaureo.tex").into(),
      A4,
    ));
    rows.push((
      repro!("class-bindings/paper_option_geometry_command_layaureo.tex").into(),
      A4,
    ));
  } else {
    latexml::util::test::skip_this(
      "paper_option_sets_paper_registers_layaureo: layaureo.sty is not in this TeX Live",
    );
  }
  // geometry's paper keys, landscape resolved: its option over the class's paper, a preamble `\geometry`, `paperwidth`/
  // `paperheight`, a later `\geometry` over the option; `\newgeometry` in the body keeps the paper.
  for (preamble, body, expected) in [
    (
      "\\documentclass[a4paper]{article}\n\\usepackage[landscape]{geometry}",
      "",
      A4_LANDSCAPE,
    ),
    (
      "\\documentclass{article}\n\\usepackage{geometry}\n\\geometry{a5paper,landscape}",
      "",
      ("597.50787pt", "421.10078pt"),
    ),
    (
      "\\documentclass{article}\n\\usepackage[paperwidth=10cm,paperheight=20cm]{geometry}",
      "",
      ("284.52756pt", "569.05511pt"),
    ),
    (
      "\\documentclass{article}\n\\usepackage[a4paper]{geometry}\n\\geometry{letterpaper}",
      "",
      LETTER,
    ),
    (
      "\\documentclass[a4paper]{article}\n\\usepackage{geometry}",
      "\\newgeometry{left=1cm}",
      A4,
    ),
    // geometry reads the class options first (geometry.sty:976-990, :1003); with no paper among them it takes the
    // registers as they stand, unswapped (:619-624); `landscape`/`portrait` flip the swap only on a change (:471-478).
    (
      "\\documentclass[a4paper,landscape]{article}\n\\usepackage[landscape,margin=2cm]{geometry}",
      "",
      A4_LANDSCAPE,
    ),
    (
      "\\documentclass[a4paper,landscape]{article}\n\\usepackage[landscape]{geometry}",
      "",
      A4_LANDSCAPE,
    ),
    (
      "\\documentclass[landscape]{article}\n\\usepackage[a4paper]{geometry}",
      "",
      A4_LANDSCAPE,
    ),
    (
      "\\documentclass[a4paper]{article}\n\\setlength\\paperwidth{100mm}\n\\usepackage{geometry}",
      "",
      A4,
    ),
    (
      "\\documentclass[landscape]{article}\n\\usepackage[portrait]{geometry}",
      "",
      LETTER,
    ),
  ] {
    rows.push((
      format!(
        "{preamble}\n\\begin{{document}}\n{body}\nPaper PW=\\the\\paperwidth\\ PH=\\the\\paperheight. \
         After.\n\\end{{document}}\n"
      ),
      expected,
    ));
  }
  for (class, options, expected) in [
    ("article", "a5paper", A5),
    ("article", "b5paper", ("500.7685pt", "711.3189pt")),
    ("article", "legalpaper", ("614.295pt", "1011.78pt")),
    ("article", "executivepaper", ("523.95749pt", "758.83499pt")),
    ("article", "landscape", LETTER_LANDSCAPE),
    ("article", "a4paper,letterpaper", LETTER),
    ("article", "", LETTER),
    ("report", "a4paper", A4),
    ("book", "a5paper", A5),
    ("llncs", "a4paper", A4),
    ("extarticle", "a4paper,14pt", A4),
    ("elsarticle", "a4paper", A4),
    ("revtex4-2", "a4paper", A4),
    ("amsart", "", LETTER),
    ("amsbook", "a4paper", A4),
    // acmart's format paper (acmart.cls:700-779) over the geometry keys among its options (`screen`, `a4paper`), and
    // sigchi-a's landscape page
    ("acmart", "sigconf,screen", LETTER),
    ("acmart", "sigconf", LETTER),
    ("acmart", "sigconf,a4paper", LETTER),
    ("acmart", "sigchi-a", LETTER_LANDSCAPE),
    // geometry's own `screen` key, with no class that sets a paper after it
    ("article", "screen", ("640.187pt", "512.1496pt")),
  ] {
    let geometry = if options == "screen" {
      "\\usepackage{geometry}\n"
    } else {
      ""
    };
    rows.push((
      format!(
        "\\documentclass[{options}]{{{class}}}\n{geometry}\\begin{{document}}\nPaper PW=\\the\\paperwidth\\ \
         PH=\\the\\paperheight. After.\n\\end{{document}}\n"
      ),
      expected,
    ));
  }
  for (tex, (width, height)) in rows {
    let (log, xml) = run(&tex);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{tex}\n{log}"
    );
    assert_eq!(
      paper(&xml),
      (width.to_string(), height.to_string()),
      "{tex}"
    );
  }
  // The review's blocker: the class's `landscape` and geometry's give landscape letter once, and the picture is drawn
  // at geometry's text width (pdflatex 681.15898pt, 943.07px), not swapped back (693.07px).
  let (log, xml) = run(repro!(
    "class-bindings/paper_option_geometry_landscape_over_class_landscape.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    paper(&xml),
    (LETTER_LANDSCAPE.0.into(), LETTER_LANDSCAPE.1.into()),
    "{xml}"
  );
  let svg = Regex::new(r"<svg:svg [^>]*>").expect("regex");
  assert_eq!(
    svg.find(&xml).map(|m| m.as_str()),
    Some(
      "<svg:svg height=\"2.885em\" overflow=\"visible\" style=\"font-size:1rem\" version=\"1.1\" viewBox=\"0 0 943.07 39.92\" \
       width=\"68.156em\">"
    ),
    "{xml}"
  );
  // `\newgeometry` skips its paper keys with geometry's message each (geometry.sty:61-65, an Info here: the page is not set) and sizes the text from the
  // paper kept (pdflatex `\textwidth` 788.14136pt).
  let (log, xml) = run(
    "\\documentclass[a4paper]{article}\n\\usepackage[landscape]{geometry}\n\\begin{document}\n\
     \\newgeometry{a5paper,portrait,margin=1cm}\nPaper PW=\\the\\paperwidth\\ PH=\\the\\paperheight\\ \
     \\makeatletter\\lx@page@open TW=\\the\\textwidth\\lx@page@close\\makeatother. After.\n\\end{document}\n",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for key in ["a5paper", "portrait"] {
    assert!(
      log.contains(&format!(
        "Package geometry Info: `{key}': not available in `\\newgeometry'; skipped"
      )),
      "{log}"
    );
  }
  assert_eq!(
    text(&xml),
    "Paper PW=845.04684pt PH=597.50787pt TW=788.14136pt. After.",
    "{xml}"
  );
  // acmsmall's 6.75in x 10in over `screen` (pdflatex 487.8225pt x 722.7pt; round 1 kept geometry's screen).
  let (log, xml) = run(repro!(
    "class-bindings/paper_option_acmart_screen_format_paper.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(text(&xml), "T Paper PW=487.8225pt PH=722.7pt.", "{xml}");
  // IEEEtran's letterpaper default (IEEEtran.cls:374) names the paper with no option given.
  let (log, xml) = run(repro!(
    "class-bindings/paper_option_ieeetran_default_letter.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(text(&xml), "Paper letter, 8.5in by 11in.", "{xml}");
}

/// A repeat load of geometry takes its new options as keys where TeX sees that load first, after a compiled binding's
/// early load (the paper's neurips_2022.sty:35 `[verbose=true,letterpaper]`, pdflatex letter over the class's
/// a4paper); elsewhere LaTeX's "Option clash" Error, the first load's paper kept: a document's second load, a load
/// after the copy's, and one after a class that loads geometry itself (acmart.cls:700); quantumarticle's blacklist
/// (quantumarticle.cls:256-286) skips it silently.
#[test]
fn bindgaps3_geometry_repeat_load_options() {
  // (the paper's neurips_2022.sty, a whole third-party file, is local only: without it its two conversions are
  // skipped visibly, the others run)
  let copy: Vec<(&str, String)> = vendored_fixtures([NEURIPS_COMMENTED])
    .into_iter()
    .map(|[sty]| ("neurips_2022.sty", sty))
    .collect();
  let copy: Vec<(&str, &str)> = copy
    .iter()
    .map(|(name, sty)| (*name, sty.as_str()))
    .collect();
  let mut rows = vec![];
  if !copy.is_empty() {
    let (log, xml) = convert_files_with(
      repro!("class-bindings/neurips_commented/bindgaps3_neurips_copy_geometry_letterpaper.tex"),
      &copy,
      Some("ar5iv.sty"),
    );
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_eq!(text(&xml), "Paper PW=614.295pt PH=794.96999pt.", "{xml}");
    rows.push((
      "\\documentclass[a4paper]{article}\n\\usepackage{neurips_2022}\n\\usepackage[a5paper]{geometry}",
      &copy[..],
      LETTER,
      1,
    ));
  }
  let clash = "Option clash for package geometry: options 'a5paper' of a repeat load dropped";
  rows.extend([
    (
      "\\documentclass{article}\n\\usepackage{geometry}\n\\usepackage[a5paper]{geometry}",
      &[][..],
      LETTER,
      1,
    ),
    (
      "\\documentclass[sigconf]{acmart}\n\\usepackage[a5paper]{geometry}\n\\title{T}",
      &[],
      LETTER,
      1,
    ),
    (
      "\\documentclass{article}\n\\usepackage[a5paper]{geometry}\n\\usepackage[a5paper]{geometry}",
      &[],
      A5,
      0,
    ),
    (
      "\\pdfoutput=1\n\\documentclass[a4paper]{quantumarticle}\n\\usepackage[a5paper]{geometry}",
      &[],
      A4,
      0,
    ),
  ]);
  for (preamble, files, expected, errors) in rows {
    let tex = format!(
      "{preamble}\n\\begin{{document}}\nPaper PW=\\the\\paperwidth\\ PH=\\the\\paperheight. \
       After.\n\\end{{document}}\n"
    );
    let (log, xml) = convert_files_with(&tex, files, Some("ar5iv.sty"));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (errors, 0),
      "{tex}\n{log}"
    );
    assert_eq!(log.contains(clash), errors == 1, "{tex}\n{log}");
    assert_eq!(
      paper(&xml),
      (expected.0.to_string(), expected.1.to_string()),
      "{tex}"
    );
  }
}

/// hyperref's saves of what it wraps: a class's own copy of hyperref's `\appendix` wrapper calling `\HyOrg@appendix`
/// (article, report's chapters) and a document restoring it, each giving the appendix unit "A"; `\HyOrg@url` is
/// url.sty's `\url`.
#[test]
fn bindgaps3_hyperref_keeps_appendix_and_url() {
  let appendix = Regex::new(r"(?s)<appendix\b.*?</appendix>").expect("regex");
  for (tex, unit) in [
    (
      repro!("package-bindings/hyperref_hyorg_appendix_kept.tex"),
      "Appendix text.",
    ),
    (
      repro!("package-bindings/hyperref_hyorg_appendix_chapter.tex"),
      "Appendix text.",
    ),
    (
      repro!("package-bindings/hyperref_hyorg_appendix_restored.tex"),
      "Appendix text.",
    ),
  ] {
    let (log, xml) = run(tex);
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    let units: Vec<String> = appendix.find_iter(&xml).map(|m| text(m.as_str())).collect();
    assert_eq!(
      units,
      [format!(
        "Appendix A Appendix A A Appendix A Appendix A App A App {unit}"
      )],
      "{xml}"
    );
  }
  let (log, xml) = run(repro!("package-bindings/hyperref_hyorg_url_kept.tex"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let para = Regex::new(r#"<p xml:id="p1.1">.*</p>"#).expect("regex");
  assert_eq!(
    para.find(&xml).map(|m| m.as_str()),
    Some(
      "<p xml:id=\"p1.1\">See <ref class=\"ltx_nolink ltx_url\" font=\"typewriter\" \
       href=\"http://example.org/a_b\">http://example.org/a_b</ref> there.</p>"
    ),
    "{xml}"
  );
}

/// graphicx's two `\rotatebox` readers: realboxes' `\Rotatebox` (a rotated table, the witnesses' shape; the bare, `[…]`,
/// environment and `\verb` forms) and a direct call, each box rotated by its angle with the text kept; under graphics
/// alone, which defines neither, `\Rotatebox` errs as in pdflatex.
#[test]
fn bindgaps3_graphicx_rotation_readers() {
  let angle = Regex::new(r#"<inline-block angle="([0-9]+)""#).expect("regex");
  for (tex, errors, angles, words) in [
    (
      repro!("package-bindings/realboxes_rotatebox_forms.tex"),
      0,
      &["90"][..],
      "Table 1 1 Table 1 Cell one Cell two Cell three Cell four 1 Rotated table. Table 1 Rotated table.",
    ),
    (
      repro!("package-bindings/realboxes_rotatebox_std_kv_env_verb.tex"),
      0,
      &["90", "45", "90", "90"][..],
      "A Rot std B. A Rot kv B. A Rot env B. X v_b End.",
    ),
    (
      repro!("package-bindings/graphicx_grot_box_called_directly.tex"),
      0,
      &["90", "30"][..],
      "A Direct std B Direct kv C.",
    ),
    (
      repro!("package-bindings/graphicx_rotatebox_redefined_over_readers.tex"),
      0,
      &["90", "45"][..],
      "Before Rot middle Kv after.",
    ),
    (
      repro!("package-bindings/realboxes_rotatebox_graphics_only_errs.tex"),
      1,
      &[][..],
      "A \\Grot@box@std 90 Rot graphics B.",
    ),
  ] {
    let (log, xml) = run(tex);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (errors, 0),
      "{log}"
    );
    assert!(!log.contains("Fatal:"), "{log}");
    let found: Vec<&str> = angle
      .captures_iter(&xml)
      .map(|c| c.get(1).unwrap().as_str())
      .collect();
    assert_eq!(found, angles, "{xml}");
    let body = xml.split_once("<document").map_or("", |(_, rest)| rest);
    let body = body.split_once('>').map_or("", |(_, rest)| rest);
    assert_eq!(text(body), words, "{xml}");
  }
}
