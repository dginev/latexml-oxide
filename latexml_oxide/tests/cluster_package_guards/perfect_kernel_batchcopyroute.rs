//! Red/green guards for batch COPYROUTE: a paper's file that declares itself a bound file and reads as it is read where
//! the binding reads that file, and its request for the file reads the real one (`content::SubstitutedRead`,
//! OXIDIZED_DESIGN_DIVERGENCES #1118); a wrapper whose text loads the file with a load of its own kind, however late,
//! is that file's extension, read as itself (`content::loads_itself`, #731 rule 12, AALONGEXT); a file that does not
//! read as it stays its own; `\ProvidesPackage`/`\ProvidesClass`
//! record the version under the requested name and warn as LaTeX does (latex.ltx:18471-18486; KNOWN_PERL_ERRORS #1307).
//! Known red, no guard (rows R COPYTHENREAL, COPYSMALL): repros copy_then_real_load, small_file_declares_tikzcd,
//! small_file_declares_tcolorbox (deferred_wrapper_load_with_options is green since AALONGEXT:
//! `perfect_kernel_batchaalongext::deferred_wrapper_load_with_options_extends_the_file`). Green, no guard (the path of
//! `perfect_kernel_batchregfixq::wrapper_is_read_after_the_file_it_loads`): conditional_wrapper.
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/stand-in-copies/copy_route/",
      $path
    ))
  };
}

/// Converts `tex` beside `files` with ar5iv.sty preloaded; checks the Error and Warning counts; returns (log, XML).
#[track_caller]
fn convert(tex: &str, files: &[(&str, &str)], counts: (usize, usize)) -> (String, String) {
  let (log, xml) = convert_files_with(tex, files, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), counts, "{log}");
  (log, xml)
}

/// LaTeX's warning for a file that declares a name other than its request.
#[track_caller]
fn provides_warning(log: &str, kind: &str, request: &str, declared: &str) {
  let warning = format!(
    "Warning:latex:provides You have requested {kind} `{request}', but the {kind} provides `{declared}'"
  );
  assert!(log.contains(&warning), "{warning}\n{log}");
}

/// The Info of a paper's file that loads the file it declares itself: that file's extension, read as itself
/// (`content::provided_binding`, OXIDIZED_DESIGN_DIVERGENCES #731 rule 12).
#[track_caller]
fn extension(log: &str, file: &str, declared: &str) {
  let request = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
  let info = format!(
    "Info:provide:{request} The paper's {file} declares itself {declared} and loads it: an extension of {declared}, \
     read as itself"
  );
  assert!(log.contains(&info), "{info}\n{log}");
}

/// copy_route/class_wrapper_with_options: `\ProvidesClass{smfart}\LoadClassWithOptions{smfart}` loads the class it
/// declares, so it is smfart's extension, read as itself (`content::loads_itself`), its load reading smfart_cls.rs's
/// TeX Live class (before AALONGEXT: kept out by the content test `content::reads_as_the_file` and read after the
/// class). Distinct: the `\LoadClassWithOptions` form, which `content::loads_file` does not see.
#[test]
fn class_wrapper_with_options_reads_the_class() {
  let (log, xml) = convert(
    repro!("class_wrapper_with_options.tex"),
    &[("mysmfw.cls", repro!("mysmfw.cls"))],
    (0, 1),
  );
  provides_warning(&log, "document class", "mysmfw", "smfart");
  extension(&log, "mysmfw.cls", "smfart");
  assert!(
    xml.contains("<title><tag close=\" \"> 1</tag>Intro</title>"),
    "{xml}"
  );
  assert!(xml.contains("class=\"ltx_leqno\""), "{xml}");
}

/// copy_route/deferred_wrapper_load, later_wrapper_load: an author's wrapper declaring itself csquotes whose
/// `\RequirePackage{csquotes}` runs after its read — deferred to `\AtEndOfPackage`, or in a macro the preamble calls —
/// is csquotes' extension, read as itself (`content::loads_itself`; before AALONGEXT read after the binding's TeX Live
/// file, `content::loads_file`), its load reading the binding, its `\renewcommand*{\mkcitation}` then standing.
/// Red on the COPYROUTE r1 branch: 26 Errors each, `\textquote` undefined (the wrapper read in the binding's place, the
/// request made once the binding was marked loaded). Distinct: a request no read-time scope (rule W) sees.
#[test]
fn deferred_wrapper_load_reads_the_file() {
  for (tex, file, copy) in [
    (
      repro!("deferred_wrapper_load.tex"),
      "mycsqend.sty",
      repro!("mycsqend.sty"),
    ),
    (
      repro!("later_wrapper_load.tex"),
      "mycsqlater.sty",
      repro!("mycsqlater.sty"),
    ),
  ] {
    let (log, xml) = convert(tex, &[(file, copy)], (0, 1));
    provides_warning(&log, "package", file.trim_end_matches(".sty"), "csquotes");
    extension(&log, file, "csquotes");
    assert_element(
      &xml,
      "p",
      &[r#"xml:id="p1.1""#],
      "<p xml:id=\"p1.1\">CSQ-Y MY-Y <text class=\"ltx_textquote\" xml:id=\"p1.1.1\"><text class=\"ltx_inline-quote \
       ltx_outerquote\" xml:id=\"p1.1.1.1\">\u{201c}inline\u{201d}</text><text class=\"ltx_citation\" \
       xml:id=\"p1.1.1.2\"> [CIT:Doe]</text></text> <text class=\"ltx_inline-quote ltx_outerquote\" \
       xml:id=\"p1.1.2\">\u{201c}x\u{201d}</text></p>",
    );
  }
}

/// copy_route/deferred_class_wrapper_load: `\ProvidesClass{smfart}\AtEndOfClass{\LoadClass{smfart}\renewcommand…}`
/// is smfart's extension, read as itself (`content::loads_itself`; before AALONGEXT read after smfart_cls.rs's TeX Live
/// class, `content::loads_file`). Red on the COPYROUTE r1 branch: 0 Errors, the
/// section unnumbered (`sectionx1`). Distinct: the deferred request of a class, whose repeat load is silent.
#[test]
fn deferred_class_wrapper_load_reads_the_class() {
  let (log, xml) = convert(
    repro!("deferred_class_wrapper_load.tex"),
    &[("mysmfend.cls", repro!("mysmfend.cls"))],
    (0, 1),
  );
  provides_warning(&log, "document class", "mysmfend", "smfart");
  extension(&log, "mysmfend.cls", "smfart");
  assert!(
    xml.contains("<title><tag close=\" \"> 1</tag>Intro</title>"),
    "{xml}"
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="section1.p1.1""#],
    "<p xml:id=\"section1.p1.1\">Text SMALLER end.</p>",
  );
  assert!(xml.contains("class=\"ltx_leqno\""), "{xml}");
}

/// copy_route/wrapper_renews_a_command: an author's `\ProvidesPackage{csquotes}` wrapper whose
/// `\RequirePackageWithOptions{csquotes}` reads TeX Live's csquotes.sty and whose `\renewcommand{\mktextquote}` then
/// stands. Red on INT7b: 25 Errors, the wrapper read after the binding. Since AALONGEXT the wrapper is csquotes'
/// extension, read as itself (`content::loads_itself`), no longer rule W's. Distinct: a package the wrapper renews a
/// command of (the advisor's F3).
#[test]
fn wrapper_renewing_a_command_reads_the_file() {
  let (log, xml) = convert(
    repro!("wrapper_renews_a_command.tex"),
    &[("mycsq.sty", repro!("mycsq.sty"))],
    (0, 1),
  );
  provides_warning(&log, "package", "mycsq", "csquotes");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    "<p xml:id=\"p1.1\">CSQ-Y MY-Y Say <text class=\"ltx_inline-quote ltx_outerquote ltx_textquote\" \
     xml:id=\"p1.1.1\">\u{201c}[hello]\u{201d}</text> twice.</p>",
  );
}

/// copy_route/ims/class_declaring_imsart_keeps_its_package: a class declaring imsart that loads imsart, beside the
/// paper's imsart.sty and an author's myims.sty: imsart_cls.rs's read of imsart.sty reads the paper's imsart.sty, not
/// myims.sty, which the class never loads. Red on the COPYROUTE r0 branch: "PKG-N". Distinct: the binding's read of
/// its other type, where the copy's own file of that type is routed only when the copy loads it (`loads_file`).
#[test]
fn class_declaring_imsart_reads_the_papers_imsart() {
  let (log, xml) = convert(
    repro!("ims/class_declaring_imsart_keeps_its_package.tex"),
    &[
      ("myims.cls", repro!("ims/myims.cls")),
      ("myims.sty", repro!("ims/myims.sty")),
      ("imsart.sty", repro!("ims/imsart.sty")),
    ],
    (0, 1),
  );
  provides_warning(&log, "document class", "myims", "imsart");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    "<p xml:id=\"p1.1\">IMS-Y MY-Y PKG-Y MYMAC</p>",
  );
}

/// copy_route/misdeclared_csquotes, misdeclared_cleveref_then_real: an author's file declaring a raw-reading binding's
/// name that defines none of its names stays its own, the binding's code after its read never run over it, and a later
/// real request loads the binding once: cleveref loaded, its `\cref` a reference. Red on the COPYROUTE r0 branch: 24
/// Errors (csquotes), a Fatal timeout (cleveref). Distinct: the content test that keeps a misdeclared file out of the
/// binding's place.
#[test]
fn misdeclared_files_stay_their_own() {
  for (tex, file, copy, declared, id, p) in [
    (
      repro!("misdeclared_csquotes.tex"),
      "mycsquotes.sty",
      repro!("mycsquotes.sty"),
      "csquotes",
      "p1.1",
      "<p xml:id=\"p1.1\">Text MYFOO.</p>",
    ),
    (
      repro!("misdeclared_cleveref_then_real.tex"),
      "mycleveref.sty",
      repro!("mycleveref.sty"),
      "cleveref",
      "S1.p1.1",
      "<p xml:id=\"S1.p1.1\">Text MYFOO CR-Y MY-Y <ref labelref=\"LABEL:a\" show=\"creftype~creflabel\"/>.</p>",
    ),
  ] {
    let (log, xml) = convert(tex, &[(file, copy)], (0, 1));
    assert!(!log.contains("Fatal:"), "{file}: {log}");
    provides_warning(&log, "package", file.trim_end_matches(".sty"), declared);
    let id = format!("xml:id=\"{id}\"");
    assert_element(&xml, "p", &[id.as_str()], p);
  }
}

/// copy_route/requested_name: `\ProvidesPackage{foonobinding}` in mywrap.sty and `\ProvidesClass{fooclass}` in
/// myart.cls record their versions under mywrap.sty and myart.cls, the declared names stay unloaded, and LaTeX's two
/// warnings are logged. Red: "FOO-YES", no warning, `\ver@mywrap.sty` the format's date. Distinct: the kernel event
/// alone, with no binding.
#[test]
fn provides_records_the_requested_name() {
  let (log, xml) = convert(
    repro!("requested_name.tex"),
    &[
      ("mywrap.sty", repro!("mywrap.sty")),
      ("myart.cls", repro!("myart.cls")),
    ],
    (0, 2),
  );
  provides_warning(&log, "document class", "myart", "fooclass");
  provides_warning(&log, "package", "mywrap", "foonobinding");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    "<para xml:id=\"p1\"><p xml:id=\"p1.1\">WRAP FOO-NO WRAP-YES\nFC-NO MA-YES\n[2020/01/01 v1 wrap] [2020/01/01 v2 \
     art]</p></para>",
  );
}
