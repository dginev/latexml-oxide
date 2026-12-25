//! Guards for AALONGEXT: a shipped file that declares a bound file and loads it with a load of its own kind is an
//! extension of that file, not its copy, read raw as itself, its later definitions standing
//! (`content::provided_binding`, `DeclaredFile::Extension`; OXIDIZED_DESIGN_DIVERGENCES #731 rules 0 and 12). A `.cls`
//! that `\RequirePackage`s the class it declares stays a copy:
//! `perfect_kernel_batchcopyroute::class_declaring_imsart_reads_the_papers_imsart`.

use latexml::util::test::{assert_element, convert_files_with, error_count, warning_count};

use super::perfect_kernel_batchz4::run;

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/stand-in-copies/",
      $path
    ))
  };
}

/// Each `<p>` element's text, whole, in document order.
fn paragraphs(xml: &str) -> Vec<String> {
  xml
    .match_indices("<p ")
    .map(|(start, _)| {
      let open = start + xml[start..].find('>').expect("p open tag") + 1;
      let close = open + xml[open..].find("</p>").expect("closed p");
      xml[open..close].to_string()
    })
    .collect()
}

/// The long table `n` (`S0.T<n>`) whose one row is `cell` and the column flag `flag`, captioned `caption`.
fn long_table(n: usize, caption: &str, cell: &str, flag: &str) -> String {
  format!(
    concat!(
      r#"<table inlist="lot" xml:id="S0.T{n}"><tags><tag>Table {n}</tag><tag role="refnum">{n}</tag>"#,
      r#"<tag role="typerefnum">Table {n}</tag></tags><caption><tag close=": ">Table {n}</tag>{caption}</caption>"#,
      r#"<toccaption><tag close=" ">{n}</tag>{caption}</toccaption>"#,
      r#"<tabular xml:id="S0.T{n}.1"><tr xml:id="S0.T{n}.1.1">"#,
      r#"<td align="center" xml:id="S0.T{n}.1.1.1">{cell}</td><td align="center" xml:id="S0.T{n}.1.1.2">{flag}</td>"#,
      r#"</tr></tabular></table>"#
    ),
    n = n,
    caption = caption,
    cell = cell,
    flag = flag
  )
}

/// stand-in-copies/extension/aalongtable_extends_longtable, aalongtable_in_filecontents: A&A's aalongtable.sty
/// (`\ProvidesPackage{longtable}`, `\RequirePackage{longtable}`, then its own `\longtable`,
/// `\par\onecolumn\clearpage…`) shipped beside the document or written by its `{filecontents}`, in aa's two-column
/// body. pdflatex (1406.2868's aa.cls v7.0): 0 errors, no longtable error, "Before: two.", the cells and every text
/// after the first table "one", the captions "First."/"Second.", LaTeX's "You have requested package" Warning. Red
/// (base b9462e14ed9): the file read as longtable's stand-in copy, its `\longtable` kept for its own code only: a
/// longtable Info per table, "two" in the cells and after, no page break. Witnesses 1406.2868, 1412.3469.
#[test]
fn aalongtable_extends_longtable() {
  let provides = "Warning:latex:provides You have requested package `aalongtable', but the package provides \
                  `longtable'";
  let extension = "Info:provide:aalongtable The paper's aalongtable.sty declares itself longtable and loads it: an \
                   extension of longtable, read as itself";
  let (log, xml) = convert_files_with(
    repro!("extension/aalongtable_extends_longtable.tex"),
    &[("aalongtable.sty", repro!("extension/aalongtable.sty"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(log.contains(provides) && log.contains(extension), "{log}");
  assert!(!log.contains("longtable not in 1-column mode"), "{log}");
  assert_eq!(paragraphs(&xml), ["Before: two.", "After: one."], "{xml}");
  assert_element(
    &xml,
    "table",
    &[r#"xml:id="S0.T1""#],
    &long_table(1, "First.", "a", "one"),
  );
  assert_eq!(
    xml.matches(r#"<pagination role="newpage"/>"#).count(),
    1,
    "{xml}"
  );

  let (log, xml) = run(repro!("extension/aalongtable_in_filecontents.tex"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(log.contains(provides) && log.contains(extension), "{log}");
  assert!(!log.contains("longtable not in 1-column mode"), "{log}");
  assert_eq!(
    paragraphs(&xml),
    ["Before: two.", "After: one.", "Second: one."],
    "{xml}"
  );
  assert_element(
    &xml,
    "table",
    &[r#"xml:id="S0.T1""#],
    &long_table(1, "First.", "a", "one"),
  );
  assert_element(
    &xml,
    "table",
    &[r#"xml:id="S0.T2""#],
    &long_table(2, "Second.", "b", "one"),
  );
  assert_eq!(
    xml.matches(r#"<pagination role="newpage"/>"#).count(),
    2,
    "{xml}"
  );
}

/// stand-in-copies/copy_route/deferred_wrapper_load_with_options: an author's wrapper declaring itself csquotes that
/// defers `\RequirePackageWithOptions{csquotes}` to `\AtEndOfPackage` loads the file it declares, so it is csquotes'
/// extension, read as itself: its deferred load reads the binding, its `\renewcommand*{\mkcitation}` then stands.
/// pdflatex: 0 errors, "CSQ-Y MY-Y “inline” [CIT:Doe] “x”", LaTeX's "You have requested package" Warning. Red (base
/// b9462e14ed9, row R COPYTHENREAL): 26 Errors, `\textquote` and `\enquote` undefined — the wrapper read in the
/// binding's place, the real file never read. Distinct: the `WithOptions` load, which `content::loads_file` does not
/// see.
#[test]
fn deferred_wrapper_load_with_options_extends_the_file() {
  let (log, xml) = convert_files_with(
    repro!("copy_route/deferred_wrapper_load_with_options.tex"),
    &[("mycsqendopt.sty", repro!("copy_route/mycsqendopt.sty"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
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

/// stand-in-copies/extension/guarded_load_extends_longtable, split_load_extends_longtable, edef_load_extends_longtable:
/// a file that declares longtable and loads it is its extension wherever TeX runs the load — after a load guard's
/// `\endinput` inside `\ifx…\else`/`\fi`, with the load's `[` open over a line end, made by an `\edef` with
/// `\noexpand\RequirePackage` (`content::loads_itself`, `content::read_code_lines`). pdflatex: 0 errors, "Before:
/// two.", the cell "one", "After: one. Mark: ext.", LaTeX's "You have requested package" Warning. Red (AALONGEXT round
/// 1, 92a523c98ec): each file read as longtable's stand-in copy, its `\longtable` kept for its own code only, 1 Error
/// "longtable not in 1-column mode" and "two" (REV_AALONGEXT S2).
#[test]
fn loads_tex_runs_make_an_extension() {
  let extension = "Info:provide:mylt The paper's mylt.sty declares itself longtable and loads it: an extension of \
                   longtable, read as itself";
  for (name, tex) in [
    (
      "guarded",
      repro!("extension/guarded_load_extends_longtable.tex"),
    ),
    (
      "split",
      repro!("extension/split_load_extends_longtable.tex"),
    ),
    ("edef", repro!("extension/edef_load_extends_longtable.tex")),
  ] {
    let (log, xml) = run(tex);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 1),
      "{name}: {log}"
    );
    assert!(log.contains(extension), "{name}: {log}");
    assert!(
      !log.contains("longtable not in 1-column mode"),
      "{name}: {log}"
    );
    assert_eq!(
      paragraphs(&xml),
      ["Before: two.", "After: one. Mark: ext."],
      "{name}: {xml}"
    );
    assert_element(
      &xml,
      "tabular",
      &[r#"xml:id="S0.T1.1""#],
      concat!(
        r#"<tabular xml:id="S0.T1.1"><tr xml:id="S0.T1.1.1"><td align="center" xml:id="S0.T1.1.1.1">a</td>"#,
        r#"<td align="center" xml:id="S0.T1.1.1.2">one</td></tr></tabular>"#
      ),
    );
  }
}

/// class-bindings/aa_v9_longtab_body_is_grouped: aa.cls v9 runs `\longtab[…]{…}`'s and `\longtab{…}`'s body at the
/// document's end (`\aalongfloat`, 2607.25052's v9.4 :1385-1422), so its `\footnotesize`, `\def` and `\newif` flag
/// never reach the text after it; the binding sets the body in place inside a group (`aa_support_sty.rs` `\longtab`).
/// pdflatex: 0 errors, Before, After and Last "[nodef, size 10, noflag]", the cell "In[def, flag]", "See Table 1".
/// Red (base 9a604f2f32f): After and Last "[def, size 8, flag]" at `fontsize="80%"`.
#[test]
fn aa_v9_longtab_body_is_grouped() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/aa_v9_longtab_body_is_grouped.tex"
  );
  for form in ["\\longtab[1]{", "\\longtab{"] {
    let (log, xml) = run(&tex.replace("\\longtab[1]{", form));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{form}: {log}"
    );
    assert_eq!(
      paragraphs(&xml),
      [
        "Abs.",
        "Before[nodef, size 10, noflag].",
        "After[nodef, size 10, noflag]. See Table\u{a0}<ref labelref=\"LABEL:tab:x\"/>.",
        "Last[nodef, size 10, noflag]."
      ],
      "{form}: {xml}"
    );
    let table = xml
      .find("<table ")
      .map(|at| &xml[at..at + xml[at..].find('>').unwrap() + 1]);
    assert_eq!(
      table,
      Some(r#"<table inlist="lot" labels="LABEL:tab:x" xml:id="S0.T1">"#),
      "{form}: {xml}"
    );
    assert!(xml.contains(">In[def, flag]</text></td>"), "{form}: {xml}");
  }
}
