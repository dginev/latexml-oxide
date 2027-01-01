//! XSLT + document-split post-processing tests.
//!
//! Auto-consolidated test binary: each former file is an inline `mod`
//! below, body preserved verbatim, merged into one link unit for CI
//! economy. All members are subprocess- or few-conversion tests, so
//! co-locating them in one process stays far under the RSS fuse.

mod cluster;

mod xslt_seclev_levels {
  //! XSLT `f:seclev-aux` heading-level regression guard (full pipeline, runs XSLT).
  //!
  //! Guards the memoization in `resources/XSLT/LaTeXML-structure-xhtml.xsl`
  //! (OXIDIZED_DESIGN #37 / ARXIV_PERFORMANCE Hotspot #2): heading `<hN>` levels are
  //! computed from per-element-name global `<xsl:variable>`s evaluated ONCE, instead of
  //! recomputed per heading via whole-tree `//` descendant scans (the O(n²) XSLT hotspot
  //! — witness 2404.12418: 179s fatal timeout → 34.7s). The fix is output-neutral, so the
  //! heading-level sequence for a `book` with an `\appendix` must stay stable.
  //!
  //! The in-process `Converter` (used by `06_cluster_regressions.rs`) stops at Core XML
  //! and does NOT run post-processing/XSLT, so seclev's HTML output can only be checked
  //! end-to-end via the binary — like `001_single_binary_smoke.rs` / `91_whatsinout.rs`.

  use std::{path::Path, process::Command};

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  /// A `book` exercises every seclev path: document/part reservations, chapter→section→
  /// subsection→subsubsection, and an `\appendix` chapter→backmatter level. The expected
  /// `<hN>` sequence in document order is [2,3,4,5,2,3] (chapter=h2, section=h3,
  /// subsection=h4, subsubsection=h5; appendix chapter=h2 since `//ltx:chapter` exists,
  /// appendix section=h3). A `f:seclev-aux` regression would shift these.
  #[test]
  fn seclev_heading_levels_stable() {
    const BOOK: &str = "\\documentclass{book}\n\
                        \\begin{document}\n\
                        \\chapter{Chap One}\nText.\n\
                        \\section{Sec One}\nMore.\n\
                        \\subsection{Sub One}\nDeep.\n\
                        \\subsubsection{SubSub One}\nDeeper.\n\
                        \\appendix\n\
                        \\chapter{App One}\nAppendix text.\n\
                        \\section{App Sec}\nAppendix section.\n\
                        \\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("book.tex"), BOOK).unwrap();
    let out = run(work.path(), &["book.tex", "--dest", "book.html"]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );
    let html = std::fs::read_to_string(work.path().join("book.html")).expect("read book.html");
    // Heading-level sequence in document order. `<h` also prefixes `<html`/`<head`/`<hr`,
    // but only `<h1`..`<h6` have a digit at the next byte, so those filter out cleanly.
    let levels: Vec<u8> = html
      .match_indices("<h")
      .filter_map(|(i, _)| html.as_bytes().get(i + 2).copied())
      .filter(|b| (b'1'..=b'6').contains(b))
      .map(|b| b - b'0')
      .collect();
    assert_eq!(
      levels,
      vec![2, 3, 4, 5, 2, 3],
      "seclev heading-level sequence changed (f:seclev-aux regression?):\n{html}"
    );
  }
}

mod xslt_head_keywords {
  //! XSLT `head-keywords` index-dedup regression guard (full pipeline, runs XSLT).
  //!
  //! Guards the Muenchian-key rewrite in `resources/XSLT/LaTeXML-webpage-xhtml.xsl`
  //! (ARXIV_PERFORMANCE Hotspot #3): the `<meta name="keywords">` content is the set of
  //! DISTINCT-by-string-value `ltx:indexphrase`s, sorted. Upstream LaTeXML computes that
  //! distinct set with `//ltx:indexphrase[not(.=preceding::ltx:indexphrase)]`, an O(n²)
  //! scan (each indexphrase walks the `preceding::` axis) — the XSLT hotspot on
  //! index-bearing docs (witness 1802.06435: 78s → 17s; 2208.07515: 95s → 33s). The fix
  //! replaces it with a hashed `xsl:key` (Muenchian method), O(n), and MUST stay
  //! output-neutral: same distinct phrases, same sort order, same first-occurrence pick.
  //!
  //! Like the seclev guard, this can only be checked end-to-end via the binary (the
  //! in-process `Converter` stops at Core XML and never runs post-processing/XSLT).

  use std::{path::Path, process::Command};

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  /// `\index` entries with a duplicate ("banana" twice) and out-of-order keys exercise
  /// every property of the dedup: distinctness (one "banana", not two), document-order
  /// first-occurrence (Muenchian `key(...)[1]`), and the `<xsl:sort>` (alphabetical
  /// output regardless of source order). The keywords meta content must be exactly
  /// "apple, banana, cherry" — a regression in the dedup/sort would drop, duplicate, or
  /// reorder a phrase.
  #[test]
  fn head_keywords_distinct_sorted() {
    const DOC: &str = "\\documentclass{article}\n\
                       \\usepackage{makeidx}\n\
                       \\begin{document}\n\
                       \\section{S}\n\
                       Text\\index{banana} more\\index{apple} and\\index{banana} \
                       also\\index{cherry}.\n\
                       \\printindex\n\
                       \\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("idx.tex"), DOC).unwrap();
    let out = run(work.path(), &["idx.tex", "--dest", "idx.html"]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );
    let html = std::fs::read_to_string(work.path().join("idx.html")).expect("read idx.html");
    // Pull the content="..." of <meta name="keywords" ...>.
    let meta = html
      .split("<meta name=\"keywords\"")
      .nth(1)
      .expect("keywords meta present");
    let content = meta
      .split("content=\"")
      .nth(1)
      .and_then(|s| s.split('"').next())
      .expect("keywords content attr");
    assert_eq!(
      content, "apple, banana, cherry",
      "head-keywords distinct/sort changed (Muenchian-key regression?):\n{html}"
    );
  }
}

mod xslt_maketitle_navscan {
  //! XSLT `maketitle` navigation-scan regression guard (full pipeline, runs XSLT).
  //!
  //! Guards the memoization in `resources/XSLT/LaTeXML-structure-xhtml.xsl`
  //! (OXIDIZED_DESIGN #41 / ARXIV_PERFORMANCE Hotspot #4): `maketitle` decides whether to
  //! emit the title's `\date` block with `not(//ltx:navigation/ltx:ref[@rel='up'])`. That
  //! `//` descendant scan is document-global, so it is computed ONCE into the global
  //! `$maketitle_has_up_nav` variable instead of re-scanning the whole tree from every
  //! title — the dominant XSLT cost on large books (witness 2605.01585: a 2000+-formula
  //! physics book, 22.7s of 24.9s of XSLT collapsed to 0.004s; output byte-identical).
  //!
  //! The fix is output-neutral: for an ordinary (non-split) document there is no
  //! `ltx:navigation`, so `$maketitle_has_up_nav` is `false` and the date MUST still
  //! render in the title block. A regression that flipped the memoized value would drop
  //! the date. (The in-process `Converter` stops at Core XML and skips XSLT, so this can
  //! only be checked end-to-end via the binary — like `cluster_xslt_split.rs`.)

  use std::{path::Path, process::Command};

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  /// A titled document with several sections (so `maketitle` runs for each title, the
  /// O(n²) shape) and an explicit `\date`. With no navigation present the date block must
  /// be emitted in the title — its marker string must survive into the HTML.
  #[test]
  fn maketitle_date_renders_without_navigation() {
    const DOC: &str = "\\documentclass{article}\n\
                       \\title{Memoized Title}\n\
                       \\author{An Author}\n\
                       \\date{NAVSCANDATE2026}\n\
                       \\begin{document}\n\
                       \\maketitle\n\
                       \\section{One}\nText.\n\
                       \\section{Two}\nMore.\n\
                       \\section{Three}\nYet more.\n\
                       \\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("doc.tex"), DOC).unwrap();
    let out = run(work.path(), &["doc.tex", "--dest", "doc.html"]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );
    let html = std::fs::read_to_string(work.path().join("doc.html")).expect("read doc.html");
    assert!(
      html.contains("NAVSCANDATE2026"),
      "title \\date dropped — $maketitle_has_up_nav memoization regressed (the \
       //ltx:navigation scan must resolve to `false` for a non-split document):\n{html}"
    );
  }
}

mod xslt_generator_version {
  //! XSLT `LATEXML_VERSION` generator-stamp: parity with Perl (`LaTeXML.pm:562`) + BookML.
  //!
  //! Perl LaTeXML always passes its `$LaTeXML::VERSION` as the XSLT `LATEXML_VERSION`
  //! parameter, so `resources/XSLT/LaTeXML-common.xsl`'s `LaTeXML_identifier` template
  //! emits the `<!--Generated by LaTeXML oxide (version X) http://dlmf.nist.gov/LaTeXML/.-->`
  //! stamp into the HTML head/footer. oxide historically left the param unset, so the
  //! `<xsl:if test="$LATEXML_VERSION">` was false and the stamp was silently omitted — a
  //! parity gap, and BookML's `utils.xsl` `b:version-leq($LATEXML_VERSION,…)` saw an
  //! empty string. We now inject `core_interface::LATEXML_VERSION` (our OWN Cargo
  //! `X.Y.Z`, see #320) as the default, overridable via `--xsltparameter`.
  //!
  //! Branding divergence from Perl: the generator identifier spells out the full product
  //! name **"LaTeXML oxide"** (head comment `by LaTeXML oxide`; footer logo `…XML` + `oxide`,
  //! not the old parenthesized `(oxide)`).
  //!
  //! End-to-end only: the in-process `Converter` stops at Core XML; the XSLT chain runs
  //! solely through the binary (`--dest *.html`), like the other stylesheet tests of this binary.

  use std::{path::Path, process::Command};

  use latexml::core_interface::LATEXML_VERSION;

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  const DOC: &str = "\\documentclass{article}\n\\begin{document}\nHello.\n\\end{document}\n";

  /// Default HTML output carries the generator stamp with OUR crate version (parity with
  /// Perl `LaTeXML.pm:562`; BookML's `$LATEXML_VERSION` becomes non-empty).
  #[test]
  fn generator_stamp_carries_our_version() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("v.tex"), DOC).unwrap();
    let out = run(work.path(), &["v.tex", "--dest", "v.html"]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );
    let html = std::fs::read_to_string(work.path().join("v.html")).expect("read v.html");
    let expected = format!("by LaTeXML oxide (version {LATEXML_VERSION})");
    assert!(
      html.contains(&expected),
      "generator stamp missing OUR version; expected substring {expected:?} in the \
       <!--Generated…--> comment (is the LATEXML_VERSION XSLT param injected?):\n{html}"
    );
    // The footer logo spells the full product name — "…XML oxide", not "(oxide)".
    assert!(
      html.contains("</a> oxide</div>") && !html.contains("(oxide)"),
      "footer generator logo should read '…LaTeXML oxide' (no parenthesized '(oxide)'):\n{html}"
    );
  }

  /// A user `--xsltparameter LATEXML_VERSION=<x>` overrides the injected default. This is
  /// the mechanism Perl's own test suite uses (via `LATEXML_VERSION:TEST`) to keep golden
  /// HTML version-independent (`LaTeXML.pm:574-576`; the `daemon/formats/citation.xml`
  /// Perl golden shows `version TEST`). Confirms the default does not shadow an explicit
  /// param — the override loop runs last in `post.rs`.
  #[test]
  fn xsltparameter_overrides_generator_version() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("v.tex"), DOC).unwrap();
    let out = run(work.path(), &[
      "v.tex",
      "--dest",
      "v.html",
      "--xsltparameter",
      "LATEXML_VERSION=9.9.9-probe",
    ]);
    assert!(
      out.status.success(),
      "conversion failed:\n{}",
      String::from_utf8_lossy(&out.stderr)
    );
    let html = std::fs::read_to_string(work.path().join("v.html")).expect("read v.html");
    assert!(
      html.contains("by LaTeXML oxide (version 9.9.9-probe)"),
      "explicit --xsltparameter LATEXML_VERSION did not win:\n{html}"
    );
    assert!(
      !html.contains(&format!("version {LATEXML_VERSION})")),
      "override did not replace the injected default version:\n{html}"
    );
  }
}

mod xslt_custom_stylesheet {
  //! Issue #292: a user `--stylesheet` that `<xsl:import>`s the built-in engine
  //! via the LaTeXML-canonical `urn:x-LaTeXML:XSLT:` scheme must resolve against
  //! the embedded XSLT (as Perl's XML catalog does), not fail with
  //! "unable to load urn:x-LaTeXML:XSLT:LaTeXML-html5.xsl".
  //!
  //! Like the other `*_xslt_*` guards this can only be exercised end-to-end via
  //! the binary — the in-process `Converter` stops at Core XML and never runs
  //! post-processing/XSLT.

  use std::{path::Path, process::Command};

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  /// A custom header stylesheet that imports the native HTML5 engine by URN and
  /// overrides `head-resources` to inject an extra CSS link — the exact shape from
  /// the issue. The import must resolve from the embedded XSLT table.
  const CUSTOM_XSL: &str = r#"<?xml version="1.0" encoding="utf-8"?>
  <xsl:stylesheet version="1.0"
    xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
    xmlns:ltx="http://dlmf.nist.gov/LaTeXML"
    exclude-result-prefixes="ltx">
    <xsl:import href="urn:x-LaTeXML:XSLT:LaTeXML-html5.xsl"/>
    <xsl:template match="/" mode="head-resources">
      <xsl:apply-imports/>
      <link href="/styles/css/nma_latexml.css" rel="stylesheet" type="text/css"/>
    </xsl:template>
  </xsl:stylesheet>
  "#;

  #[test]
  fn custom_stylesheet_imports_engine_by_urn() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      work.path().join("B.tex"),
      "\\documentclass{article}\n\\begin{document}\nHello stylesheet world.\n\\end{document}\n",
    )
    .unwrap();
    std::fs::write(work.path().join("my_header.xsl"), CUSTOM_XSL).unwrap();

    let out = run(work.path(), &[
      "--stylesheet=my_header.xsl",
      "B.tex",
      "--dest",
      "B.html",
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr);

    // Canary: the urn import must not fail to load.
    assert!(
      !stderr.contains("Failed to parse XSLT stylesheet")
        && !stderr.contains("unable to load urn:x-LaTeXML:XSLT"),
      "#292: `urn:x-LaTeXML:XSLT:` import in a user stylesheet failed to resolve:\n{stderr}"
    );
    assert!(
      out.status.success(),
      "#292: conversion failed (status {:?}):\n{stderr}",
      out.status.code()
    );

    let html = std::fs::read_to_string(work.path().join("B.html")).expect("read B.html");
    // The engine imported (real HTML5 body rendered) AND the custom override fired.
    assert!(
      html.contains("Hello stylesheet world"),
      "#292: document body missing — engine import didn't apply:\n{html}"
    );
    assert!(
      html.contains("nma_latexml.css"),
      "#292: the custom head-resources override was not applied:\n{html}"
    );
  }

  /// #806: with no `--stylesheet`, the default is the embedded sheet, whatever engine-named
  /// copies sit in the working (and source) directory — probe revW1 p806.
  #[test]
  fn stray_engine_sheets_do_not_replace_the_default() {
    let work = tempfile::tempdir().expect("tempdir");
    let marker = |m: &str| {
      format!(
        "<xsl:stylesheet version=\"1.0\" xmlns:xsl=\"http://www.w3.org/1999/XSL/Transform\">\
         <xsl:template match=\"/\"><out>{m}</out></xsl:template></xsl:stylesheet>"
      )
    };
    std::fs::create_dir_all(work.path().join("resources/XSLT")).unwrap();
    for (path, m) in [
      ("resources/XSLT/LaTeXML-html5.xsl", "STRAY-HTML5"),
      ("LaTeXML-html5.xsl", "STRAY-BARE-HTML5"),
      ("LaTeXML-all-xhtml.xsl", "STRAY-ALL-XHTML"),
    ] {
      std::fs::write(work.path().join(path), marker(m)).unwrap();
    }
    std::fs::write(
      work.path().join("B.tex"),
      "\\documentclass{article}\n\\begin{document}\nHello stray world.\n\\end{document}\n",
    )
    .unwrap();
    let out = run(work.path(), &["B.tex", "--dest", "B.html"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    let html = std::fs::read_to_string(work.path().join("B.html")).expect("read B.html");
    assert!(!html.contains("STRAY"), "{html}");
    assert!(html.contains("<article class=\"ltx_document\">"), "{html}");
    assert!(html.contains("Hello stray world."), "{html}");
  }
}

mod xslt_failure_is_fatal {
  //! #782: a stylesheet that fails (a bad XPath, `xsl:message terminate`, a missing import) stops
  //! post-processing with a Fatal, exit 1 and no output, as Perl's die inside ProcessChain does
  //! (LaTeXML.pm L605-614) — not an Error with the raw XML written under `.html`.

  use std::{path::Path, process::Command};

  const XML: &str = "<?xml version=\"1.0\"?><document xmlns=\"http://dlmf.nist.gov/LaTeXML\"><para><p>Hi</p></para></document>";

  fn stylesheet(dir: &Path, name: &str, body: &str) -> String {
    let path = dir.join(name);
    std::fs::write(
      &path,
      format!(
        "<xsl:stylesheet version=\"1.0\" xmlns:xsl=\"http://www.w3.org/1999/XSL/Transform\">{body}</xsl:stylesheet>"
      ),
    )
    .unwrap();
    path.to_string_lossy().into_owned()
  }

  fn rows(dir: &Path) -> [String; 3] {
    [
      stylesheet(
        dir,
        "bad_xpath.xsl",
        "<xsl:template match=\"/\"><x><xsl:value-of select=\"//*[[bad\"/></x></xsl:template>",
      ),
      stylesheet(
        dir,
        "terminate.xsl",
        "<xsl:template match=\"/\"><xsl:message terminate=\"yes\">STOP</xsl:message></xsl:template>",
      ),
      stylesheet(
        dir,
        "badimport.xsl",
        "<xsl:import href=\"does-not-exist.xsl\"/><xsl:template match=\"/\"><x/></xsl:template>",
      ),
    ]
  }

  pub(super) fn post_options(xsl: &str) -> latexml::post::PostOptions<'_> {
    latexml::post::PostOptions {
      pmml:                      false,
      cmml:                      false,
      keep_xmath:                false,
      stylesheet:                Some(xsl),
      destination:               None,
      source_directory:          None,
      site_directory:            None,
      search_paths:              &[],
      default_resources:         false,
      css_files:                 &[],
      js_files:                  &[],
      noinvisibletimes:          false,
      plane1:                    true,
      hackplane1:                false,
      mathtex:                   false,
      unicodemath:               false,
      url_style:                 latexml_post::crossref::UrlStyle::File,
      navigationtoc:             None,
      is_html:                   None,
      schemadocs:                false,
      split:                     false,
      split_xpath:               None,
      split_naming:              None,
      xslt_parameters:           &[],
      graphics_svg_threshold_kb: 0,
      graphicimages:             true,
      timestamp:                 None,
      icon:                      None,
      whatsout:                  latexml_post::extract::Whatsout::default(),
      nocache:                   false,
      site:                      None,
    }
  }

  #[test]
  fn a_failing_stylesheet_is_fatal_with_no_output() {
    let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
    let dir = tempfile::tempdir().expect("tempdir");
    for xsl in rows(dir.path()) {
      latexml_core::common::error::initialize_report();
      let out = latexml::post::run_post_processing_logged(XML, &post_options(&xsl));
      assert_eq!(out.status_code, 3, "{xsl}: {}", out.log);
      assert_eq!(out.html, "", "{xsl}");
      assert_eq!(
        out.log.matches("Fatal:post:convert").count(),
        1,
        "{xsl}: {}",
        out.log
      );
      assert_eq!(out.log.matches("Error:").count(), 0, "{xsl}: {}", out.log);
    }
    latexml_core::common::error::initialize_report();
  }

  /// A sheet that dies only on the page carrying the paragraph `BOOM`.
  fn boom(dir: &Path) -> String {
    stylesheet(
      dir,
      "boom.xsl",
      "<xsl:template match=\"/\"><xsl:if test=\"//*[local-name()='p' and .='BOOM']\">\
       <xsl:message terminate=\"yes\">STOP</xsl:message></xsl:if><out/></xsl:template>",
    )
  }

  fn html_files(dir: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(dir)
      .unwrap()
      .filter_map(|e| e.ok()?.file_name().into_string().ok())
      .filter(|n| n.ends_with(".html"))
      .collect();
    found.sort();
    found
  }

  /// `--split`: the pages rendered before the failing one are removed, as Perl writes none.
  #[test]
  fn a_split_render_that_dies_keeps_no_page() {
    let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
    let dir = tempfile::tempdir().expect("tempdir");
    let xsl = boom(dir.path());
    let dest = dir.path().join("index.html").to_string_lossy().into_owned();
    let xml = "<?xml version=\"1.0\"?><document xmlns=\"http://dlmf.nist.gov/LaTeXML\">\
               <section xml:id=\"S1\"><title>One</title><para><p>fine</p></para></section>\
               <section xml:id=\"S2\"><title>Two</title><para><p>BOOM</p></para></section>\
               </document>";
    latexml_core::common::error::initialize_report();
    let out = latexml::post::run_post_processing_logged(xml, &latexml::post::PostOptions {
      destination: Some(&dest),
      split: true,
      split_xpath: Some("//ltx:section".to_string()),
      ..post_options(&xsl)
    });
    latexml_core::common::error::initialize_report();
    assert_eq!(out.status_code, 3, "{}", out.log);
    assert_eq!(out.html, "");
    assert_eq!(
      out.log.matches("Fatal:post:convert").count(),
      1,
      "{}",
      out.log
    );
    assert_eq!(html_files(dir.path()), Vec::<String>::new(), "{}", out.log);
  }

  /// The parallel page render (`LATEXML_RENDER_JOBS`, 64+ pages): a worker's Fatal removes every
  /// page the workers wrote, never a stale page of an earlier run (`S70.html`, planned but unwritten
  /// here), and the CLI exits 1.
  #[test]
  fn a_parallel_split_render_that_dies_keeps_no_page() {
    let dir = tempfile::tempdir().expect("tempdir");
    let xsl = boom(dir.path());
    let mut tex = String::from("\\documentclass{article}\n\\begin{document}\n");
    for i in 1..=70 {
      let body = if i == 60 { "BOOM" } else { "fine" };
      tex.push_str(&format!("\\section{{S{i}}}\n{body}\n\n"));
    }
    tex.push_str("\\end{document}\n");
    std::fs::write(dir.path().join("a.tex"), tex).unwrap();
    std::fs::write(dir.path().join("S70.html"), "STALE").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        &format!("--stylesheet={xsl}"),
        "--splitat=section",
        "--dest=a.html",
        "a.tex",
      ])
      .env("LATEXML_RENDER_JOBS", "2")
      .current_dir(dir.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
      stderr.contains("parallel page render engaged: 2 worker(s)"),
      "{stderr}"
    );
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert_eq!(stderr.matches("Fatal:post:convert").count(), 1, "{stderr}");
    assert_eq!(html_files(dir.path()), vec!["S70.html"], "{stderr}");
    assert_eq!(
      std::fs::read_to_string(dir.path().join("S70.html")).unwrap(),
      "STALE"
    );
  }

  /// An abandoned fleet whose serial render then dies: the workers wrote their pages but died
  /// before naming them (the test hook `unreported`), and worker 0's range holds `BOOM`, so the
  /// serial render stops before rewriting worker 1's pages. None of them stays (#782).
  #[test]
  fn an_abandoned_fleet_then_a_serial_fatal_keeps_no_page() {
    let dir = tempfile::tempdir().expect("tempdir");
    let xsl = boom(dir.path());
    let mut tex = String::from("\\documentclass{article}\n\\begin{document}\n");
    for i in 1..=70 {
      let body = if i == 10 { "BOOM" } else { "fine" };
      tex.push_str(&format!("\\section{{S{i}}}\n{body}\n\n"));
    }
    tex.push_str("\\end{document}\n");
    std::fs::write(dir.path().join("a.tex"), tex).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        &format!("--stylesheet={xsl}"),
        "--splitat=section",
        "--dest=a.html",
        "a.tex",
      ])
      .env("LATEXML_RENDER_JOBS", "2")
      .env("LATEXML_RENDER_WORKER_TEST_ABORT", "unreported")
      .current_dir(dir.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
      stderr.matches("parallel render abandoned (worker ").count(),
      1,
      "{stderr}"
    );
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    // The serial render's Fatal; the worker's own ends the abandon Info's message.
    assert_eq!(
      stderr
        .lines()
        .filter(|l| l.starts_with("Fatal:post:convert"))
        .count(),
      1,
      "{stderr}"
    );
    assert_eq!(html_files(dir.path()), Vec::<String>::new(), "{stderr}");
  }

  /// An abandoned fleet whose serial render then stops (the hook `LATEXML_RENDER_TEST_SERIAL_STOP`,
  /// as the fuse or the timeout would): the fleet's pages past the stop are removed, so the site is
  /// the serial render's five pages, the count its Info names.
  #[test]
  fn an_abandoned_fleet_then_a_serial_stop_keeps_only_the_rewritten_pages() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut tex = String::from("\\documentclass{article}\n\\begin{document}\n");
    for i in 1..=70 {
      tex.push_str(&format!("\\section{{S{i}}}\nfine\n\n"));
    }
    tex.push_str("\\end{document}\n");
    std::fs::write(dir.path().join("a.tex"), tex).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(["--splitat=section", "--dest=a.html", "a.tex"])
      .env("LATEXML_RENDER_JOBS", "2")
      .env("LATEXML_RENDER_WORKER_TEST_ABORT", "unreported")
      .env("LATEXML_RENDER_TEST_SERIAL_STOP", "5")
      .current_dir(dir.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
      stderr.matches("parallel render abandoned (worker ").count(),
      1,
      "{stderr}"
    );
    assert_eq!(
      stderr
        .matches("render stopped after 5 page(s); partial site preserved")
        .count(),
      1,
      "{stderr}"
    );
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert_eq!(stderr.matches("Fatal:").count(), 1, "{stderr}");
    assert_eq!(
      html_files(dir.path()),
      ["S1.html", "S2.html", "S3.html", "S4.html", "a.html"],
      "{stderr}"
    );
  }

  /// The CLI exits 1 and writes no `.html`.
  #[test]
  fn the_cli_exits_nonzero_and_writes_nothing() {
    let dir = tempfile::tempdir().expect("tempdir");
    let xsl = &rows(dir.path())[1];
    std::fs::write(
      dir.path().join("a.tex"),
      "\\documentclass{article}\n\\begin{document}\nHello.\n\\end{document}\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([&format!("--stylesheet={xsl}"), "--dest=a.html", "a.tex"])
      .current_dir(dir.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert_eq!(stderr.matches("Fatal:post:convert").count(), 1, "{stderr}");
    assert!(!dir.path().join("a.html").exists(), "{stderr}");
  }
}

mod split_page_title {
  //! Split-page `<head><title>` regression guard (full pipeline, runs CrossRef + XSLT).
  //!
  //! Guards the faithful port of Perl `Post::CrossRef::generateDocumentTile`
  //! (`CrossRef.pm` L805-814), which calls `generateTitle($doc, $docid)` with **no**
  //! `$shown` argument (so `$shown=''`). The Rust port originally passed `"toctitle"`
  //! as `shown`; because `generate_title`'s dup test is `shown.contains("title")` (Perl
  //! `$shown =~ /title/`) and `"toctitle"` contains the substring `"title"`, every split
  //! *section* page's own (deepest) title was falsely flagged a duplicate and dropped —
  //! the `<title>` collapsed to `In <parent-chapter>` instead of `<section> ‣ <ancestors>`.
  //! Witnessed on Nasser's 40 201-page `index.xml`; same-host Perl 0.8.8 emits the full
  //! chain. Only checkable end-to-end (the in-process `Converter` stops at Core XML).

  use std::{path::Path, process::Command};

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  /// A two-section chapter split at `section` must give each section page a `<title>`
  /// carrying the SECTION's own title (Perl: `1.1 Section One ‣ Chapter 1 Chapter Alpha`),
  /// never the bug's bare `In Chapter 1 Chapter Alpha`.
  #[test]
  fn split_section_page_title_includes_own_title() {
    const DOC: &str = "\\documentclass{book}\n\
                       \\begin{document}\n\
                       \\chapter{Chapter Alpha}\n\
                       \\section{Section One}\n\
                       Text one. \\[ y'(t) = -y(t) \\]\n\
                       \\section{Section Two}\n\
                       Text two. \\[ x'(t) = x(t) \\]\n\
                       \\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("book.tex"), DOC).unwrap();
    let out = run(work.path(), &[
      "book.tex",
      "--split",
      "--splitat",
      "section",
      "--format",
      "html5",
      "--dest",
      "index.html",
    ]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );

    let page = std::fs::read_to_string(work.path().join("Ch1.S1.html")).expect("read Ch1.S1.html");
    let title = page
      .split("<title>")
      .nth(1)
      .and_then(|s| s.split("</title>").next())
      .expect("section page has <title>");

    // Faithful to Perl: the section's own title is present, and the buggy
    // "In <parent>" collapse (dropped section title) must NOT occur.
    assert!(
      title.contains("Section One"),
      "split section page <title> dropped its own section title (generate_document_title \
       `shown` regression): got {title:?}"
    );
    assert!(
      !title.trim_start().starts_with("In "),
      "split section page <title> collapsed to the buggy \"In <parent>\" form: got {title:?}"
    );
  }
}

mod split_nav_context_toc {
  //! Split-document context navigation TOC (`--navigationtoc context`) guard.
  //!
  //! Guards the faithful port of Perl `Post::CrossRef::gentoc_context`
  //! (`CrossRef.pm` L288-311) plus the `gentoc` `$localto`/`$selfid` params
  //! (L246-262) and the format dispatch in `fill_in_tocs` (L232-236). The Perl nav
  //! TOC is added as `['ltx:TOC', {format => context}]` — **no `scope`** — so it is
  //! built relative to EACH page (`scope=current`), yielding a per-page breadcrumb:
  //! the current page's own contents expanded (marked `ltx_ref_self`), enclosed
  //! within its ancestors and their sibling sections, with sibling *pages* pruned
  //! to plain links. The port previously forced `scope=global`, producing one
  //! identical global sidebar on every page (no breadcrumb, no `localto` pruning).
  //! Cross-checked structurally against same-host Perl 0.8.8. Only checkable
  //! end-to-end (split pages are written to disk; the in-process `Converter` and
  //! `run_post_processing` return only the root page).

  use std::{path::Path, process::Command};

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  /// The `<nav class="ltx_TOC">` region of a split page (its content is `ol`/`li`,
  /// no nested `nav`, so the first `</nav>` closes it).
  fn nav_toc(page: &str) -> String {
    page
      .split("<nav class=\"ltx_TOC\">")
      .nth(1)
      .and_then(|s| s.split("</nav>").next())
      .unwrap_or("")
      .to_string()
  }

  /// A two-chapter book split at `chapter`, with `--navigationtoc context`, must
  /// give each chapter page a breadcrumb: its OWN sections expanded and marked
  /// `ltx_ref_self`, while the sibling chapter stays a bare link (its deeper
  /// contents pruned by `$localto`).
  #[test]
  fn context_toc_breadcrumb_across_split_pages() {
    const DOC: &str = "\\documentclass{book}\n\
                       \\begin{document}\n\
                       \\chapter{Alpha}\n\
                       \\section{Alpha One}\n\
                       \\section{Alpha Two}\n\
                       \\chapter{Beta}\n\
                       \\section{Beta One}\n\
                       \\subsection{Beta One Deep}\n\
                       \\section{Beta Two}\n\
                       \\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("book.tex"), DOC).unwrap();
    let out = run(work.path(), &[
      "book.tex",
      "--split",
      "--splitat",
      "chapter",
      "--navigationtoc",
      "context",
      "--format",
      "html5",
      "--dest",
      "book.html",
    ]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );

    // --- Chapter 1 (Alpha) page ---
    let ch1 = std::fs::read_to_string(work.path().join("Ch1.html")).expect("read Ch1.html");
    let nav1 = nav_toc(&ch1);
    assert!(
      nav1.contains("ltx_ref_self"),
      "#gentoc_context: Ch1 nav must mark the current chapter with ltx_ref_self:\n{nav1}"
    );
    // The current chapter's OWN sections are expanded (downward, page-local).
    assert!(
      nav1.contains("Alpha One") && nav1.contains("Alpha Two"),
      "#gentoc_context: Ch1 nav must expand the current chapter's own sections:\n{nav1}"
    );
    // The sibling chapter is a bare link to its page…
    assert!(
      nav1.contains("Ch2.html"),
      "#gentoc_context: Ch1 nav must link to the sibling chapter page:\n{nav1}"
    );
    // …but its contents are pruned ($localto): Beta's sections/subsection absent.
    assert!(
      !nav1.contains("Beta One") && !nav1.contains("Beta Two"),
      "#gentoc_context: the sibling chapter must be pruned to a link — its sections \
       leaked into Ch1's nav (localto pruning failed):\n{nav1}"
    );

    // --- Chapter 2 (Beta) page: the mirror, incl. the deep subsection ---
    let ch2 = std::fs::read_to_string(work.path().join("Ch2.html")).expect("read Ch2.html");
    let nav2 = nav_toc(&ch2);
    assert!(
      nav2.contains("ltx_ref_self") && nav2.contains("Beta One Deep"),
      "#gentoc_context: Ch2 nav must expand the current chapter down to its \
       subsection (Beta One Deep):\n{nav2}"
    );
    assert!(
      nav2.contains("Ch1.html") && !nav2.contains("Alpha One"),
      "#gentoc_context: on Ch2 the sibling chapter Alpha must be a pruned link, not \
       expanded:\n{nav2}"
    );
  }

  /// Deeper nesting exercises `gentoc_context`'s UPWARD **ancestor-wrap** — the
  /// `gentocentry($doc, $entry, undef, $show, @navtoc)` at Perl L304-306 that
  /// encloses the accumulated subtree in a parent tocentry. Splitting at `section`
  /// puts a section page under a chapter, so the current section must appear
  /// *nested inside* its (linked, non-current) chapter, expanded down to its own
  /// subsection, while the sibling section and the sibling chapter are pruned to
  /// links. Cross-checked structurally against same-host Perl 0.8.8.
  #[test]
  fn context_toc_breadcrumb_deep_split_wraps_ancestors() {
    const DOC: &str = "\\documentclass{book}\n\
                       \\begin{document}\n\
                       \\chapter{Alpha}\n\
                       \\section{Alpha One}\n\
                       \\subsection{A1 Sub}\n\
                       \\section{Alpha Two}\n\
                       \\chapter{Beta}\n\
                       \\section{Beta One}\n\
                       \\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("book.tex"), DOC).unwrap();
    let out = run(work.path(), &[
      "book.tex",
      "--split",
      "--splitat",
      "section",
      "--navigationtoc",
      "context",
      "--format",
      "html5",
      "--dest",
      "book.html",
    ]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );

    // The first section page (Alpha One), nested under chapter Alpha.
    let page = std::fs::read_to_string(work.path().join("Ch1.S1.html")).expect("read Ch1.S1.html");
    let nav = nav_toc(&page);

    // The current entry is the SECTION, marked ltx_ref_self…
    assert!(
      nav.contains("ltx_tocentry_section ltx_ref_self"),
      "#gentoc_context: the current section must be the ltx_ref_self entry:\n{nav}"
    );
    // …expanded down to its own subsection…
    assert!(
      nav.contains("A1 Sub"),
      "#gentoc_context: the current section must expand to its subsection:\n{nav}"
    );
    // …and it must be ENCLOSED by its (linked, non-current) chapter — the
    // ancestor-wrap — so the chapter link precedes the current section entry.
    let chapter_link = nav.find("Ch1.html");
    let self_entry = nav.find("ltx_ref_self");
    assert!(
      chapter_link.is_some() && self_entry.is_some() && chapter_link < self_entry,
      "#gentoc_context: the current section must be wrapped inside its chapter \
       (chapter link should precede the ltx_ref_self section):\n{nav}"
    );
    // Sibling section (Alpha Two) and sibling chapter (Beta) are pruned to links.
    assert!(
      nav.contains("Ch1.S2.html") && !nav.contains("Beta One"),
      "#gentoc_context: sibling section/chapter must be pruned to links (Beta's \
       contents leaked = localto/normaltoctypes pruning failed):\n{nav}"
    );
  }
}

mod split_css_links {
  //! Split-page default-stylesheet `<link>` regression guard (full pipeline: split + XSLT).
  //!
  //! GitHub #341 (Nasser): with `--splitat`, only the top-level `index.html` carried
  //! the default `<link rel="stylesheet" href="LaTeXML.css">` / `ltx-book.css` in its
  //! `<head>`; every auto-generated split child page (`Ch1.html`, …) was missing them
  //! and rendered unstyled. Same-host Perl 0.8.8 (`latexmlc --format=html5 --splitat`)
  //! emits both stylesheet links on ALL split pages — the CSS `<ltx:resource>` elements
  //! must be propagated from the root document into every split sub-document. Only
  //! checkable end-to-end (the in-process `Converter` stops at Core XML, before split).

  use std::{path::Path, process::Command};

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  /// Every page produced by a `--splitat=subsection` run — the root `index.html` AND
  /// each split child — must load the default `LaTeXML.css` + `ltx-book.css`, matching
  /// Perl. Before the fix the two child stylesheet links were dropped. The document
  /// also carries a `\date`, so the same run guards `Post::Document::newDocument`'s
  /// `addDate` propagation (Perl Post.pm L774) into every dateless split child.
  #[test]
  fn split_children_load_default_stylesheets() {
    const DOC: &str = "\\documentclass[12pt]{book}\n\
                       \\title{T}\\author{A}\\date{January 2026}\n\
                       \\begin{document}\n\
                       \\maketitle\n\
                       \\chapter{A}\n\
                       \\section{B}\n\
                       \\subsection{C}\n\
                       text\n\n\
                       \\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("index.tex"), DOC).unwrap();
    let out = run(work.path(), &[
      "index.tex",
      "--splitat",
      "subsection",
      "--format",
      "html5",
      "--dest",
      "index.html",
    ]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );

    // The root plus the three split children the MWE produces.
    for page in ["index.html", "Ch1.html", "Ch1.S1.html", "Ch1.S1.SS1.html"] {
      let html = std::fs::read_to_string(work.path().join(page))
        .unwrap_or_else(|e| panic!("read {page}: {e}"));
      for css in ["LaTeXML.css", "ltx-book.css"] {
        let needle = format!("href=\"{css}\"");
        assert!(
          html.contains(&needle) && html.contains("rel=\"stylesheet\""),
          "split page {page} is missing the default stylesheet <link> for {css} \
           (the CSS <ltx:resource> was not propagated into the split child); head:\n{}",
          html.split("</head>").next().unwrap_or(&html),
        );
      }
    }

    // addDate parity: the parent's date must be copied into each dateless child.
    let child = std::fs::read_to_string(work.path().join("Ch1.html")).expect("read Ch1.html");
    assert!(
      child.contains("January 2026"),
      "split child Ch1.html is missing the parent document's date (newDocument addDate); head:\n{}",
      child.split("</head>").next().unwrap_or(&child),
    );
  }

  /// A split run finds and copies each CSS resource once, and makes the page directory once, not per
  /// page — both the `<ltx:resource>` route and the `--css` parameter route (Perl `copyResource` skips an
  /// up-to-date copy, `Pathname.pm` `pathname_copy`). Nasser's 71,476-page document paid ~35 `statx`, 2
  /// copies and 3 `mkdir` a page (#777 FAQ); every page still links both, and the copies hold the
  /// bundled bytes.
  #[test]
  fn split_copies_each_resource_once() {
    let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
    let dir = tempfile::tempdir().expect("tempdir");
    let dest = dir.path().join("index.html").to_string_lossy().into_owned();
    let mut xml = String::from(
      "<?xml version=\"1.0\"?><document xmlns=\"http://dlmf.nist.gov/LaTeXML\">\
       <resource src=\"LaTeXML.css\" type=\"text/css\"/><title>T</title>",
    );
    for n in 1..=6 {
      xml.push_str(&format!(
        "<section xml:id=\"S{n}\"><title>Sec {n}</title><para><p>text {n}</p></para></section>"
      ));
    }
    xml.push_str("</document>");
    let css = ["LaTeXML-blue.css".to_string()];
    let (copies, dirs) = (
      latexml_post::xslt::resource_copy_count(),
      latexml_post::writer::made_dir_count(),
    );
    latexml_core::common::error::initialize_report();
    let out = latexml::post::run_post_processing_logged(&xml, &latexml::post::PostOptions {
      destination: Some(&dest),
      split: true,
      split_xpath: Some("//ltx:section".to_string()),
      default_resources: true,
      css_files: &css,
      ..super::xslt_failure_is_fatal::post_options("LaTeXML-html5.xsl")
    });
    latexml_core::common::error::initialize_report();
    assert_eq!(out.status_code, 0, "{}", out.log);
    assert_eq!(out.log.matches("Warning:").count(), 0, "{}", out.log);
    assert_eq!(
      latexml_post::xslt::resource_copy_count() - copies,
      2,
      "one copy per resource, not per page"
    );
    assert_eq!(
      latexml_post::writer::made_dir_count() - dirs,
      1,
      "one mkdir for the page directory"
    );
    let pages = [
      "index.html",
      "S1.html",
      "S2.html",
      "S3.html",
      "S4.html",
      "S5.html",
      "S6.html",
    ];
    for page in pages {
      let html =
        std::fs::read_to_string(dir.path().join(page)).unwrap_or_else(|e| panic!("{page}: {e}"));
      for css in ["LaTeXML.css", "LaTeXML-blue.css"] {
        assert!(
          html.contains(&format!(
            "<link rel=\"stylesheet\" href=\"{css}\" type=\"text/css\">"
          )),
          "{page} lacks {css}: {}",
          html.split("</head>").next().unwrap_or(&html)
        );
      }
    }
    for (css, source) in [
      (
        "LaTeXML.css",
        include_str!("../../latexml_post/resources/CSS/LaTeXML.css"),
      ),
      (
        "LaTeXML-blue.css",
        include_str!("../../latexml_post/resources/CSS/LaTeXML-blue.css"),
      ),
    ] {
      assert_eq!(
        std::fs::read_to_string(dir.path().join(css)).unwrap(),
        source,
        "{css}"
      );
    }
  }

  /// `--css=ar5iv.css` names the bundled ar5iv-css stylesheet, embedded only in release builds
  /// (`tools/ar5iv-css.pin`). Embedded: it is written beside the page and linked after LaTeXML.css, and with
  /// `--nodefaultresources` it is the page's only stylesheet. Not embedded (dev, CI): one Warning says so.
  #[test]
  fn bundled_ar5iv_css_follows_latexml_css() {
    let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
    let xml = "<?xml version=\"1.0\"?><document xmlns=\"http://dlmf.nist.gov/LaTeXML\">\
               <resource src=\"LaTeXML.css\" type=\"text/css\"/><title>T</title><para><p>x</p></para></document>";
    let css = ["ar5iv.css".to_string()];
    let link = |name: &str| format!("<link rel=\"stylesheet\" href=\"{name}\" type=\"text/css\">");
    let bundled = latexml_post::xslt::ar5iv_css_bundled().is_some();
    for default_resources in [true, false] {
      let dir = tempfile::tempdir().expect("tempdir");
      let dest = dir.path().join("main.html").to_string_lossy().into_owned();
      latexml_core::common::error::initialize_report();
      let out = latexml::post::run_post_processing_logged(xml, &latexml::post::PostOptions {
        destination: Some(&dest),
        default_resources,
        css_files: &css,
        ..super::xslt_failure_is_fatal::post_options("LaTeXML-html5.xsl")
      });
      latexml_core::common::error::initialize_report();
      assert_eq!(out.status_code, if bundled { 0 } else { 1 }, "{}", out.log);
      let html = std::fs::read_to_string(dir.path().join("main.html")).unwrap();
      let head = html.split("</head>").next().unwrap_or(&html);
      let (base_at, ar5iv_at) = (
        head.find(&link("LaTeXML.css")),
        head.find(&link("ar5iv.css")),
      );
      assert!(ar5iv_at.is_some(), "{head}");
      if default_resources {
        assert!(
          base_at < ar5iv_at && base_at.is_some(),
          "LaTeXML.css first: {head}"
        );
      } else {
        assert_eq!(base_at, None, "--nodefaultresources: {head}");
      }
      let written = std::fs::read_to_string(dir.path().join("ar5iv.css")).ok();
      if bundled {
        assert_eq!(out.log.matches("Warning:").count(), 0, "{}", out.log);
        let written = written.expect("ar5iv.css written beside the page");
        assert!(
          written.starts_with("/*! ar5iv-css ")
            && written.contains("MIT License")
            && written.len() > 1000,
          "{}",
          &written[..written.len().min(200)]
        );
      } else {
        assert_eq!(out.log.matches("Warning:").count(), 1, "{}", out.log);
        assert_eq!(
          out
            .log
            .matches("ar5iv.css is bundled only in release builds; pass a path to a local copy")
            .count(),
          1,
          "{}",
          out.log
        );
        assert_eq!(written, None);
      }
      assert_eq!(out.log.matches("Error:").count(), 0, "{}", out.log);
    }
    // A path the user wrote names their own file: missing, it keeps the plain message in every build, and nothing
    // is written (the bundled copy answers the bare name only).
    {
      let dir = tempfile::tempdir().expect("tempdir");
      let dest = dir.path().join("main.html").to_string_lossy().into_owned();
      let css = ["nosuch/ar5iv.css".to_string()];
      latexml_core::common::error::initialize_report();
      let out = latexml::post::run_post_processing_logged(xml, &latexml::post::PostOptions {
        destination: Some(&dest),
        css_files: &css,
        ..super::xslt_failure_is_fatal::post_options("LaTeXML-html5.xsl")
      });
      latexml_core::common::error::initialize_report();
      assert_eq!(out.log.matches("Warning:").count(), 1, "{}", out.log);
      assert_eq!(
        out
          .log
          .matches("Couldn't find resource file nosuch/ar5iv.css")
          .count(),
        1,
        "{}",
        out.log
      );
      assert!(!dir.path().join("nosuch").exists(), "{}", out.log);
    }
  }

  /// A stylesheet already in place in the destination, which is also the source directory (#312's same-file
  /// branch), is used as-is under every spelling, an `ar5iv.css` of an unknown older release included (XSLT.pm:117-118);
  /// only an empty leftover is rewritten from the embedded bytes. `ar5iv.css` rows hold in every build: without the
  /// bundled copy an empty one stays empty.
  #[test]
  fn css_already_in_place_is_used_as_is() {
    let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
    let xml = "<?xml version=\"1.0\"?><document xmlns=\"http://dlmf.nist.gov/LaTeXML\">\
               <resource src=\"LaTeXML.css\" type=\"text/css\"/><title>T</title><para><p>x</p></para></document>";
    let bundled_css = latexml_post::xslt::ar5iv_css_bundled();
    let own = "/* my own */ body{color:red}\n";
    let glowup = "@import url(\"./ar5iv/part.css\");\nbody{color:red}\n";
    let ours = "/*! ar5iv-css 0.0.1 (stale) | MIT License */\n.x{}\n";
    for (spelling, file, before) in [
      (None, "LaTeXML.css", own),
      (None, "LaTeXML.css", ""),
      (Some("ar5iv.css"), "ar5iv.css", own),
      (Some("./ar5iv.css"), "ar5iv.css", own),
      (Some("ar5iv.css"), "ar5iv.css", glowup),
      (Some("./ar5iv.css"), "ar5iv.css", glowup),
      (Some("ar5iv.css"), "ar5iv.css", ours),
      (Some("ar5iv.css"), "ar5iv.css", ""),
    ] {
      let dir = tempfile::tempdir().expect("tempdir");
      std::fs::write(dir.path().join(file), before).unwrap();
      std::fs::create_dir(dir.path().join("ar5iv")).unwrap();
      std::fs::write(dir.path().join("ar5iv/part.css"), "p{margin:0}\n").unwrap();
      let dest = dir.path().join("main.html").to_string_lossy().into_owned();
      let source = dir.path().to_string_lossy().into_owned();
      let css: Vec<String> = spelling.into_iter().map(str::to_string).collect();
      latexml_core::common::error::initialize_report();
      let out = latexml::post::run_post_processing_logged(xml, &latexml::post::PostOptions {
        destination: Some(&dest),
        source_directory: Some(&source),
        default_resources: true,
        css_files: &css,
        ..super::xslt_failure_is_fatal::post_options("LaTeXML-html5.xsl")
      });
      latexml_core::common::error::initialize_report();
      let row = format!("{spelling:?} {file} {before:?}");
      assert_eq!(out.status_code, 0, "{row}: {}", out.log);
      assert_eq!(out.log.matches("Warning:").count(), 0, "{row}: {}", out.log);
      let after = std::fs::read_to_string(dir.path().join(file)).unwrap();
      match (before.is_empty(), file) {
        (true, "LaTeXML.css") => assert!(
          after.len() > 1000 && after.contains("ltx_"),
          "{row}: {after}"
        ),
        (true, _) => assert_eq!(after, bundled_css.unwrap_or(""), "{row}"),
        _ => assert_eq!(after, before, "{row}: the file in place was replaced"),
      }
      assert_eq!(
        std::fs::read_to_string(dir.path().join("ar5iv/part.css")).unwrap(),
        "p{margin:0}\n",
        "{row}"
      );
      let html = std::fs::read_to_string(dir.path().join("main.html")).unwrap();
      let head = html.split("</head>").next().unwrap_or(&html);
      assert!(head.contains("href=\"LaTeXML.css\""), "{row}: {head}");
      if spelling.is_some() {
        assert!(head.contains("href=\"ar5iv.css\""), "{row}: {head}");
      }
    }
  }

  /// A bundled stylesheet in a destination apart from the source directory (also a `--sitedirectory` root): a user's
  /// own is kept and reported by one Info; a missing or empty one (#312) and an earlier release's copy (OD #1165) are
  /// written from the embedded bytes; an identical one is not written again. A user's file next to the source is
  /// copied with its `@import`s. The bundled `ar5iv.css` rows run in release builds only; no earlier `ar5iv.css` is
  /// known, so an old one is the user's.
  #[test]
  fn css_in_a_separate_destination_is_kept_or_refreshed() {
    let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
    let xml = "<?xml version=\"1.0\"?><document xmlns=\"http://dlmf.nist.gov/LaTeXML\">\
               <resource src=\"LaTeXML.css\" type=\"text/css\"/><title>T</title><para><p>x</p></para></document>";
    let latexml_css = include_str!("../../latexml_post/resources/CSS/LaTeXML.css");
    let bundled = latexml_post::xslt::ar5iv_css_bundled().unwrap_or("");
    let own = "/* my own */ body{color:red}\n";
    // (0.8.0's `ltx-ulem.css`, in the list of earlier copies, which is one for all names)
    let old = "\n.ltx_ulem_uline     { border-bottom:1px solid  black; }\n.ltx_ulem_uuline    { border-bottom:3px \
               double black; }\n.ltx_ulem_dashuline { border-bottom:1px dashed black; }\n.ltx_ulem_dotuline  { \
               border-bottom:1px dotted black; }\n.ltx_ulem_uwave     { border-bottom:3px groove black; } \
               /*!?!!?!*/\n.ltx_ulem_sout      { text-decoration:line-through; }\n.ltx_ulem_xout      { \
               text-decoration:line-through; } /*Should be multiple slashes! How??*/\n";
    let glowup = "@import url(\"./ar5iv/part.css\");\nbody{color:red}\n";
    let part = "p{margin:0}\n";
    // (layout, --css, the file, its bytes beforehand (None: absent), its bytes afterwards). Layouts: "dest"
    // `out/main.html` beside an empty source directory; "site" `site/p1/main.html` under `--sitedirectory=site`, so the
    // file is the site root's; "copy" `out/main.html` from `doc/`, which holds `ar5iv.css` (`glowup`).
    let rows = [
      ("dest", None, "LaTeXML.css", Some(own), own),
      ("dest", None, "LaTeXML.css", Some(old), latexml_css),
      ("dest", None, "LaTeXML.css", Some(latexml_css), latexml_css),
      ("dest", None, "LaTeXML.css", Some(""), latexml_css),
      ("dest", None, "LaTeXML.css", None, latexml_css),
      ("site", None, "LaTeXML.css", Some(own), own),
      ("site", None, "LaTeXML.css", Some(old), latexml_css),
      ("site", None, "LaTeXML.css", Some(latexml_css), latexml_css),
      ("copy", Some("ar5iv.css"), "ar5iv.css", None, glowup),
      ("dest", Some("ar5iv.css"), "ar5iv.css", Some(own), own),
      ("dest", Some("ar5iv.css"), "ar5iv.css", Some(""), bundled),
      ("dest", Some("ar5iv.css"), "ar5iv.css", None, bundled),
      ("site", Some("ar5iv.css"), "ar5iv.css", Some(own), own),
    ];
    let mut failed = Vec::new();
    for (layout, css, file, before, after) in rows {
      let row = format!("{layout} {css:?} {file} {before:?}");
      if layout != "copy" && css.is_some() && bundled.is_empty() {
        latexml::util::test::skip_this(&format!(
          "{row}: this build bundles no ar5iv.css (release builds only; tools/release_smoke.sh)"
        ));
        continue;
      }
      let src = tempfile::tempdir().expect("tempdir");
      let dir = tempfile::tempdir().expect("tempdir");
      let (out, dest) = if layout == "site" {
        (dir.path().to_path_buf(), dir.path().join("p1/main.html"))
      } else {
        (dir.path().join("out"), dir.path().join("out/main.html"))
      };
      std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
      if layout == "copy" {
        std::fs::write(src.path().join("ar5iv.css"), glowup).unwrap();
        std::fs::create_dir(src.path().join("ar5iv")).unwrap();
        std::fs::write(src.path().join("ar5iv/part.css"), part).unwrap();
      }
      if let Some(before) = before {
        std::fs::write(out.join(file), before).unwrap();
      }
      let (dest, source, site) = (
        dest.to_string_lossy().into_owned(),
        src.path().to_string_lossy().into_owned(),
        dir.path().to_string_lossy().into_owned(),
      );
      let css: Vec<String> = css.into_iter().map(str::to_string).collect();
      let copies = latexml_post::xslt::resource_copy_count();
      latexml_core::common::error::initialize_report();
      let out_log = latexml::post::run_post_processing_logged(xml, &latexml::post::PostOptions {
        destination: Some(&dest),
        source_directory: Some(&source),
        site_directory: (layout == "site").then_some(site.as_str()),
        default_resources: true,
        css_files: &css,
        ..super::xslt_failure_is_fatal::post_options("LaTeXML-html5.xsl")
      });
      latexml_core::common::error::initialize_report();
      let copied = latexml_post::xslt::resource_copy_count() - copies;
      if out_log.status_code != 0 || out_log.log.contains("Warning:") {
        failed.push(format!("{row}: {}", out_log.log));
      }
      // (the page's other sheets are written in every row; the row's own file only where its bytes change)
      let others = if css.is_empty() { 0 } else { 1 };
      let written = usize::from(before != Some(after)) + others;
      if copied != written {
        failed.push(format!("{row}: {copied} files written, expected {written}"));
      }
      let infos = out_log.log.matches("Info:resource:").count();
      if infos != usize::from(before == Some(own)) {
        failed.push(format!("{row}: {infos} Info lines: {}", out_log.log));
      }
      let got = std::fs::read_to_string(out.join(file)).unwrap();
      if got != after {
        failed.push(format!(
          "{row}: {} bytes, expected {}",
          got.len(),
          after.len()
        ));
      }
      if layout == "copy"
        && std::fs::read_to_string(out.join("ar5iv/part.css"))
          .ok()
          .as_deref()
          != Some(part)
      {
        failed.push(format!("{row}: ar5iv/part.css not copied"));
      }
    }
    assert!(failed.is_empty(), "{failed:#?}");
  }

  /// `my.css`, which `@import`s `base.css`.
  fn write_importing_css(dir: &Path) {
    std::fs::write(dir.join("my.css"), "@import \"base.css\";\n.x{color:red}\n").unwrap();
    std::fs::write(dir.join("base.css"), ".y{color:blue}\n").unwrap();
  }

  /// One CSS file requested by both routes: `\lxRequireResource` (an `<ltx:resource>`, copied without
  /// its `@import`s) runs first, then `--css` (which follows them). The once-per-conversion cache must
  /// not let the first request stand in for the second, or `base.css` is silently never copied.
  #[test]
  fn css_imports_followed_after_a_resource_copy() {
    const DOC: &str = "\\documentclass{book}\n\\usepackage{latexml}\n\\lxRequireResource{my.css}\n\
                       \\begin{document}\n\\chapter{One}\nText one.\n\\section{Sec A}\nAlpha.\n\
                       \\chapter{Two}\nText two.\n\\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("doc.tex"), DOC).unwrap();
    write_importing_css(work.path());
    let out = run(work.path(), &[
      "--css=my.css",
      "--splitat=section",
      "--format=html5",
      "--dest=out/index.html",
      "doc.tex",
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert_eq!(stderr.matches("Warning:").count(), 0, "{stderr}");
    assert_eq!(stderr.matches("Error:").count(), 0, "{stderr}");
    for css in ["my.css", "base.css"] {
      assert_eq!(
        std::fs::read_to_string(work.path().join("out").join(css)).ok(),
        std::fs::read_to_string(work.path().join(css)).ok(),
        "{css} not copied: {stderr}"
      );
    }
  }

  /// A `--css` file whose `@import` target cannot be copied (the destination is a directory) is
  /// retried, with its Warning, on every page, as a failed copy of the file itself is.
  #[test]
  fn failed_css_import_copy_is_retried_per_page() {
    let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
    let src = tempfile::tempdir().expect("tempdir");
    write_importing_css(src.path());
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir(dir.path().join("base.css")).unwrap();
    let dest = dir.path().join("index.html").to_string_lossy().into_owned();
    let mut xml = String::from(
      "<?xml version=\"1.0\"?><document xmlns=\"http://dlmf.nist.gov/LaTeXML\"><title>T</title>",
    );
    for n in 1..=2 {
      xml.push_str(&format!(
        "<section xml:id=\"S{n}\"><title>Sec {n}</title><para><p>text {n}</p></para></section>"
      ));
    }
    xml.push_str("</document>");
    let css = ["my.css".to_string()];
    let search = [src.path().to_string_lossy().into_owned()];
    latexml_core::common::error::initialize_report();
    let out = latexml::post::run_post_processing_logged(&xml, &latexml::post::PostOptions {
      destination: Some(&dest),
      source_directory: Some(&search[0]),
      search_paths: &search,
      split: true,
      split_xpath: Some("//ltx:section".to_string()),
      css_files: &css,
      ..super::xslt_failure_is_fatal::post_options("LaTeXML-html5.xsl")
    });
    latexml_core::common::error::initialize_report();
    // The root page and two sections: one Warning each, and no Error.
    assert_eq!(
      out.log.matches("Warning:").count(),
      3,
      "a Warning per page: {}",
      out.log
    );
    assert_eq!(
      out.log.matches("Couldn't copy @import").count(),
      3,
      "{}",
      out.log
    );
    assert_eq!(out.log.matches("Error:").count(), 0, "{}", out.log);
    assert_eq!(
      std::fs::read_to_string(dir.path().join("my.css")).unwrap(),
      "@import \"base.css\";\n.x{color:red}\n"
    );
  }
}

mod split_nav_relations {
  //! Split-page navigation relations (full pipeline: split + CrossRef + XSLT).
  //!
  //! Each split page's head carries `up`/"up up"/`start`/`prev`/`next` (Perl
  //! `CrossRef::fill_in_relations`, `prev` being the parent page for a first-child
  //! section) and, of the relation-typed sibling/ancestor and child links (Perl L105-130),
  //! only those something reads: `bibliography`/`index`/`glossary` (the footer navigation).
  //! Perl's sectional `rel="chapter"`/`rel="section"`/… links, one per sibling of every
  //! ancestor, are dropped (OXIDIZED_DESIGN_DIVERGENCES #1134). Every link carries the full
  //! breadcrumb `fulltitle` the XSLT head-links template prefers over `title`.

  use std::{path::Path, process::Command};

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  /// The `<link rel=…>` lines of a page's `<head>`, stylesheets excluded.
  fn head_links(page: &str) -> Vec<String> {
    let head = page.split("</head>").next().unwrap_or(page);
    head
      .match_indices("<link rel=")
      .map(|(i, _)| {
        let rest = &head[i..];
        rest[..rest.find('>').map(|j| j + 1).unwrap_or(rest.len())].to_string()
      })
      .filter(|l| !l.contains("stylesheet"))
      .collect()
  }

  /// The whole head link set of a first `\section` of a `\chapter` (an ancestor's
  /// sibling bibliography kept, the sectional siblings dropped) and of the root page
  /// (its child bibliography kept, its child chapters dropped), split at `section`.
  #[test]
  fn split_page_navigation_relations() {
    const DOC: &str = "\\documentclass[12pt]{book}\n\
                       \\begin{document}\n\
                       \\chapter{Alpha}\n\
                       \\section{Beta}\n\
                       \\subsection{Gamma}\n\
                       \\section{Delta}\n\
                       \\chapter{Epsilon}\n\
                       \\section{Zeta}\n\
                       \\begin{thebibliography}{9}\n\
                       \\bibitem{k} A. Author, \\emph{A Title}.\n\
                       \\end{thebibliography}\n\
                       \\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("index.tex"), DOC).unwrap();
    let out = run(work.path(), &[
      "index.tex",
      "--splitat",
      "section",
      "--format",
      "html5",
      "--dest",
      "index.html",
    ]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );
    let read = |name: &str| {
      std::fs::read_to_string(work.path().join(name)).unwrap_or_else(|e| panic!("read {name}: {e}"))
    };

    assert_eq!(head_links(&read("Ch1.S1.html")), [
      r#"<link rel="up" href="Ch1.html" title="Chapter 1 Alpha">"#,
      r#"<link rel="start" href="index.html" title="">"#,
      r#"<link rel="prev" href="Ch1.html" title="Chapter 1 Alpha">"#,
      "<link rel=\"next\" href=\"Ch1.S2.html\" title=\"1.2 Delta \u{2023} Chapter 1 Alpha\">",
      r#"<link rel="bibliography" href="bib.html" title="Bibliography">"#,
    ]);
    assert_eq!(head_links(&read("index.html")), [
      r#"<link rel="next" href="Ch1.html" title="Chapter 1 Alpha">"#,
      r#"<link rel="bibliography" href="bib.html" title="Bibliography">"#,
    ]);
  }

  /// Every `href` of every page of a split run, keyed by the page's path under `out` (stylesheets left out: a site
  /// directory moves them to its root, as Perl does).
  fn split_hrefs(out: &Path) -> Vec<(String, Vec<String>)> { split_links(out, r#"href="([^"]*)""#) }

  /// Every image reference (`src`, `data`; inline `data:` images left out) of every page of a split run, keyed as
  /// [`split_hrefs`].
  fn split_images(out: &Path) -> Vec<(String, Vec<String>)> {
    split_links(out, r#"\b(?:src|data)="([^"]*)""#)
  }

  fn split_links(out: &Path, pattern: &str) -> Vec<(String, Vec<String>)> {
    let href = regex::Regex::new(pattern).unwrap();
    let mut pages: Vec<(String, Vec<String>)> = Vec::new();
    let mut dirs = vec![out.to_path_buf()];
    while let Some(dir) = dirs.pop() {
      for entry in std::fs::read_dir(&dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
          dirs.push(path);
        } else if path.extension().is_some_and(|e| e == "html") {
          let html = std::fs::read_to_string(&path).unwrap();
          let links = href
            .captures_iter(&html)
            .map(|c| c[1].to_string())
            .filter(|h| !h.ends_with(".css") && !h.ends_with(".js") && !h.starts_with("data:"))
            .collect();
          let name = path
            .strip_prefix(out)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
          pages.push((name, links));
        }
      }
    }
    pages.sort();
    pages
  }

  /// A `--sitedirectory` or a `./`-spelled `--dest` moves no navigation link (issue 1006): Split named its pages
  /// `./Ch1.html` beside a root `index.html`, so their site-relative locations had two spellings and a chapter's `up`
  /// read `../index.html`; Perl names a page with `pathname_make` (`Split.pm` L185-191) and canonicalizes `--dest` and
  /// `--sitedirectory` first (`Common/Config.pm` L395-397). Every page's links equal the plain run's, for `index.html`,
  /// `./index.html` and `./out/index.html`, with no site directory, an ancestor, or the destination's own, on both
  /// split paths (the streamed default and the whole-DOM one) and with pages in folders (`idrelative`).
  #[test]
  fn split_navigation_ignores_an_ancestor_site_directory() {
    // The figure is kept at its own name beside the pages in every layout (kept path, OXIDIZED_DESIGN_DIVERGENCES
    // #1081); a site named through a link once renamed it `x1.svg` (KNOWN_PERL_ERRORS #1334).
    // It has a `viewBox`: one without gets a copy, beside the source another file (OD #1570).
    const DOC: &str = "\\documentclass[12pt,oneside]{book}\n\\usepackage{graphicx}\n\\begin{document}\n\
                       \\title{Book}\\maketitle\n\\tableofcontents\n\\chapter{One}\n\\section{A}\n\
                       \\subsection{A1}\nText A.\n\\includegraphics{pic.svg}\n\\section{B}\nText B.\n\\end{document}\n";
    const PIC: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"8\" \
                       viewBox=\"0 0 8 8\"><rect width=\"8\" height=\"8\"/></svg>\n";
    #[derive(Clone, Copy, Debug)]
    enum Site {
      None,
      Ancestor,
      AncestorSlash,
      DestDir,
      // The ancestor named through a symbolic link, the conversion run from inside the link: the working directory
      // is reported resolved and the site directory is not, as macOS's `/var` → `/private/var` in every temporary
      // directory (KNOWN_PERL_ERRORS #1334; rc3 refused it as outside the site). An ordinary ancestor off Unix.
      AncestorThroughLink,
    }
    for stream in ["1", "0"] {
      for naming in [None, Some("idrelative")] {
        let run = |dest: &str, site: Site| {
          let work = tempfile::tempdir().expect("tempdir");
          let book = work.path().join("book");
          std::fs::create_dir_all(&book).unwrap();
          std::fs::write(book.join("index.tex"), DOC).unwrap();
          std::fs::write(book.join("pic.svg"), PIC).unwrap();
          let out = book.join(Path::new(dest).parent().unwrap());
          let link = work.path().join("link");
          let through_link = cfg!(unix) && matches!(site, Site::AncestorThroughLink);
          let cwd = if through_link {
            link.join("book")
          } else {
            book.clone()
          };
          let site_arg = match site {
            Site::None => None,
            Site::Ancestor => Some(format!("--sitedirectory={}", work.path().display())),
            // The issue's own shape: `--sitedirectory=/mnt/g/public_html/`.
            Site::AncestorSlash => Some(format!("--sitedirectory={}/", work.path().display())),
            Site::DestDir => Some(format!("--sitedirectory={}", out.display())),
            Site::AncestorThroughLink => {
              #[cfg(unix)]
              std::os::unix::fs::symlink(work.path(), &link).unwrap();
              let site_dir = if through_link { &link } else { work.path() };
              Some(format!("--sitedirectory={}", site_dir.display()))
            },
          };
          let dest_arg = format!("--dest={dest}");
          let naming_arg = naming.map(|n| format!("--splitnaming={n}"));
          let mut args = vec![
            "index.tex",
            "--splitat=section",
            "--format=html5",
            &dest_arg,
          ];
          args.extend(site_arg.as_deref());
          args.extend(naming_arg.as_deref());
          let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
            .args(&args)
            .env("LATEXML_POST_STREAM_SPLIT", stream)
            .current_dir(&cwd)
            .output()
            .expect("spawn latexml_oxide");
          assert!(
            output.status.success(),
            "conversion failed ({dest}, {site:?}, stream {stream}, {naming:?}):\n{}",
            String::from_utf8_lossy(&output.stderr)
          );
          (split_hrefs(&out), split_images(&out))
        };
        let plain = run("index.html", Site::None);
        let up = plain
          .0
          .iter()
          .find(|(page, _)| {
            page
              == if naming.is_none() {
                "Ch1.html"
              } else {
                "Ch1/S1.html"
              }
          })
          .map(|(_, links)| links.clone())
          .unwrap_or_default();
        assert!(
          up.iter().any(|h| h == "index.html"),
          "stream {stream}, {naming:?}: {up:?}"
        );
        assert!(
          plain
            .1
            .iter()
            .any(|(_, images)| images.iter().any(|i| i.ends_with("pic.svg"))),
          "stream {stream}, {naming:?}: {:?}",
          plain.1
        );
        for (dest, site) in [
          ("index.html", Site::Ancestor),
          ("index.html", Site::AncestorSlash),
          ("./index.html", Site::Ancestor),
          ("./index.html", Site::DestDir),
          ("./out/index.html", Site::None),
          ("./out/index.html", Site::Ancestor),
          ("index.html", Site::AncestorThroughLink),
          ("./out/index.html", Site::AncestorThroughLink),
        ] {
          assert_eq!(
            run(dest, site),
            plain,
            "{dest}, {site:?}, stream {stream}, {naming:?}"
          );
        }
      }
    }
  }

  /// Every `.html` file under `root`, its path relative to `root` with `/` separators, sorted.
  fn html_files(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
      for entry in std::fs::read_dir(&dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
          dirs.push(path);
        } else if path.extension().is_some_and(|e| e == "html") {
          files.push(
            path
              .strip_prefix(root)
              .unwrap()
              .to_string_lossy()
              .replace('\\', "/"),
          );
        }
      }
    }
    files.sort();
    files
  }

  /// Every relative link of every split page under `work` names a file (`#` fragments and absolute URLs left out).
  fn assert_split_links_resolve(work: &Path, case: &str) {
    for (page, links) in split_hrefs(work) {
      let dir = work.join(&page).parent().unwrap().to_path_buf();
      for link in &links {
        let target = link.split('#').next().unwrap();
        if target.is_empty() || link.contains("://") {
          continue;
        }
        assert!(
          !target.starts_with('/') && dir.join(target).is_file(),
          "{case}, {page}: {link} does not resolve ({links:?})"
        );
      }
    }
  }

  /// `labelrelative` drops the parent's label from a child's only with a `.`, `_` or `:` after it, Perl's
  /// `/^\Q$pname\E(\.|_|:)+(.*)$/` (`Split.pm` L180-181): `section` under `sec` stays `section` (rc3: `tion`). What
  /// remains is a page name like any other (`sec:./dot` is `dot`, not the rooted `/dot`), a run of `:` is one `_`
  /// (`s/:+/_/g`, L183: `sec::a::b` is `a_b`), and `up/../b` is `b`, as `pathname_canonical` collapses it (rc3:
  /// `up/../b/index.html`, which made `up/`). On both split paths, every link resolving.
  #[test]
  fn split_label_names_follow_perls_relative_strip() {
    const DOC: &str = "\\documentclass{article}\n\\begin{document}\n\\section{Sec}\\label{sec}\nA.\n\
                       \\subsection{Section}\\label{section}\nB.\n\\subsection{Dot}\\label{sec:./dot}\nC.\n\
                       \\subsection{Colons}\\label{sec::a::b}\nD.\n\\section{Up}\\label{up/../b}\nE \\ref{sec:./dot}.\n\
                       \\end{document}\n";
    for stream in ["1", "0"] {
      let work = tempfile::tempdir().expect("tempdir");
      std::fs::write(work.path().join("doc.tex"), DOC).unwrap();
      let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
        .args([
          "doc.tex",
          "--splitat=subsection",
          "--splitnaming=labelrelative",
          "--format=html5",
          "--dest=index.html",
        ])
        .env("LATEXML_POST_STREAM_SPLIT", stream)
        .current_dir(work.path())
        .output()
        .expect("spawn latexml_oxide");
      let case = format!("stream {stream}");
      assert!(
        output.status.success(),
        "{case}: {}",
        String::from_utf8_lossy(&output.stderr)
      );
      assert_eq!(
        html_files(work.path()),
        [
          "b/index.html",
          "index.html",
          "sec/a_b.html",
          "sec/dot.html",
          "sec/index.html",
          "sec/section.html"
        ],
        "{case}"
      );
      assert!(!work.path().join("up").exists(), "{case}: a stray up/");
      assert_split_links_resolve(work.path(), &case);
    }
  }

  /// `--splitnaming=label` and `labelrelative` also take a labelled element's fragment id (its HTML `id` and the
  /// `#fragment` of every link to it) from its first label, relative to its page's first label: Perl's `labelids`
  /// (`LaTeXML.pm` L462, `latexmlpost` L422) read by `inPageID` (`Post/Scan.pm` L171-194). Unlabelled elements keep
  /// their `xml:id`-derived ids, and `id` naming none of it. Every page's ids and fragment links, in order, are
  /// Perl's (same-host `latexmlc`), on both split paths (issue 1032; red at 0fd54d5405a: `E2`, `F1`, `I1.i1`, `SS1`
  /// and `S2.html#E2`-style links under `label`). pdflatex 0 `!`.
  #[test]
  fn split_label_naming_takes_fragment_ids_from_labels() {
    const DOC: &str = include_str!(
      "../../tools/perfect_kernel/repros/split-navigation/split_label_naming_takes_fragment_ids_from_labels.tex"
    );
    let labelled = [
      (
        "S3.html",
        r##"id="p1" id="eq:two" id="E4.m1" href="#eq:two" href="sec_alt.html#sub:x""##,
      ),
      (
        "sec_alt.html",
        r##"id="p1" href="#it:a" id="eq:one" id="E2.m1" id="rel" id="E3.m1" id="fig:a" id="p2" id="I1" id="it:a" id="I1.i1.p1" id="sub:x" id="SS1.p1""##,
      ),
      (
        "sec_intro.html",
        r##"id="p1" href="sec_alt.html#eq:one" href="sec_alt.html#fig:a" href="sec_alt.html#rel" id="E1" id="E1.m1""##,
      ),
    ];
    let by_id = [
      (
        "S1.html",
        r##"id="p1" href="S2.html#E2" href="S2.html#F1" href="S2.html#E3" id="E1" id="E1.m1""##,
      ),
      (
        "S2.html",
        r##"id="p1" href="#I1.i1" id="E2" id="E2.m1" id="E3" id="E3.m1" id="F1" id="p2" id="I1" id="I1.i1" id="I1.i1.p1" id="SS1" id="SS1.p1""##,
      ),
      (
        "S3.html",
        r##"id="p1" id="E4" id="E4.m1" href="#E4" href="S2.html#SS1""##,
      ),
    ];
    let token = regex::Regex::new(r#"\b(?:id|href)="[^"]*""#).unwrap();
    for (naming, expected) in [
      ("label", labelled),
      ("labelrelative", labelled),
      ("id", by_id),
    ] {
      for stream in ["1", "0"] {
        let case = format!("{naming}, stream {stream}");
        let work = tempfile::tempdir().expect("tempdir");
        std::fs::write(work.path().join("doc.tex"), DOC).unwrap();
        let naming_arg = format!("--splitnaming={naming}");
        let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
          .args([
            "doc.tex",
            "--splitat=section",
            &naming_arg,
            "--format=html5",
            "--dest=index.html",
          ])
          .env("LATEXML_POST_STREAM_SPLIT", stream)
          .current_dir(work.path())
          .output()
          .expect("spawn latexml_oxide");
        assert!(
          output.status.success(),
          "{case}: {}",
          String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
          error_warning_lines(&output.stderr),
          Vec::<String>::new(),
          "{case}"
        );
        let mut files: Vec<&str> = expected.iter().map(|(f, _)| *f).collect();
        files.push("index.html");
        files.sort();
        assert_eq!(html_files(work.path()), files, "{case}");
        for (page, ids) in expected {
          let html = std::fs::read_to_string(work.path().join(page)).unwrap();
          let found: Vec<&str> = token
            .find_iter(&html)
            .map(|m| m.as_str())
            .filter(|t| t.starts_with("id=") || t.contains('#'))
            .collect();
          assert_eq!(found.join(" "), ids, "{case}, {page}");
        }
        assert_split_links_resolve(work.path(), &case);
      }
    }
  }

  /// The `Error:` and `Warning:` lines of a run's log, in order.
  fn error_warning_lines(stderr: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(stderr)
      .lines()
      .filter(|line| line.starts_with("Error:") || line.starts_with("Warning:"))
      .map(str::to_string)
      .collect()
  }

  /// The title of the section a split page holds, `""` for the root page.
  fn page_heading(page: &Path) -> String {
    let title = regex::Regex::new(
      r#"<h\d class="ltx_title ltx_title_(?:sub)*section">(?:<span class="ltx_tag[^"]*">[^<]*</span>)?([^<]*)<"#,
    )
    .unwrap();
    let html = std::fs::read_to_string(page).unwrap_or_else(|e| panic!("{}: {e}", page.display()));
    title
      .captures(&html)
      .map_or(String::new(), |c| c[1].to_string())
  }

  /// A page named after a label is written where the label says, inside the destination, and so are its child pages
  /// (OXIDIZED_DESIGN_DIVERGENCES #1164): no `~` expansion and no root (Perl's `pathname_make` makes `\label{~one}`
  /// `$HOME`one and `\label{/x}` the absolute `/x.html`), empty and `.` segments dropped as Perl drops them
  /// (`\label{./dot}` is `dot`, so its links need no extra `../`), and a label of separators alone (`\label{/}`) takes
  /// the unnamed page's `xml:id`. An unlabelled page takes its `xml:id`, relative to its parent's `xml:id`
  /// (`Split.pm` L171: `~one/SS2.html`; red: `~one/S1.SS2.html`). A label whose pathname is already issued (`dot` after
  /// `./dot`; `index`, the root's, under `label`) takes the page's `xml:id` with one Warning (red: the page lost), and
  /// `\label{../esc}`, outside the destination, takes it with an Error (as Perl's site check, `Post.pm` L700-704;
  /// pdflatex 0 `!`, Perl 0 errors, esc.html outside; red: the same). For `label` and `labelrelative` naming, on both
  /// split paths, with a bare and a
  /// foldered destination under a site directory, the exact set of pages under a root holding `$HOME` beside the work
  /// directory is asserted (a page written anywhere else is missing from it), the section each page holds, the exact
  /// Error and Warning lines (paths relative to the destination's directory), and that every page's relative links
  /// resolve.
  #[test]
  fn split_label_names_stay_in_the_destination() {
    const DOC: &str = "\\documentclass{article}\n\\begin{document}\n\\section{One}\\label{~one}\nA.\n\
                       \\subsection{Sub}\\label{two}\nB \\ref{~one}.\n\\subsection{Bare}\nB2.\n\
                       \\section{Two}\\label{/lzxrev}\nC.\n\
                       \\section{Three}\\label{three}\nD \\ref{two}.\n\\section{Dot}\\label{./dot}\nE.\n\
                       \\section{Root}\\label{/}\nF.\n\\subsection{Leaf}\\label{leaf}\nG \\ref{./dot}.\n\
                       \\section{Twin}\\label{dot}\nH \\ref{./dot}.\n\\section{Index}\\label{index}\nI \\ref{dot}.\n\
                       \\section{Esc}\\label{../esc}\nJ \\ref{index}.\n\\end{document}\n";
    for (dest, site) in [
      ("index.html", None),
      ("out/index.html", Some("--sitedirectory=.")),
    ] {
      let folder = dest.strip_suffix("index.html").unwrap();
      for stream in ["1", "0"] {
        for (naming, messages, expected) in [
          (
            "label",
            [
              "Warning:unexpected:dot.html The page of label 'dot' would overwrite the page of label './dot' \
               (dot.html); it is written to S6.html instead",
              "Warning:unexpected:index.html The page of label 'index' would overwrite the document's own page \
               (index.html); it is written to S7.html instead",
              "Error:unexpected:../esc.html The page of label '../esc' (../esc.html) must be within the destination \
               directory ({dir}); it is written to S8.html instead",
            ]
            .as_slice(),
            [
              ("S1.SS2.html", "Bare"),
              ("S5.html", "Root"),
              ("S6.html", "Twin"),
              ("S7.html", "Index"),
              ("S8.html", "Esc"),
              ("dot.html", "Dot"),
              ("index.html", ""),
              ("leaf.html", "Leaf"),
              ("lzxrev.html", "Two"),
              ("three.html", "Three"),
              ("two.html", "Sub"),
              ("~one.html", "One"),
            ],
          ),
          (
            "labelrelative",
            [
              "Warning:unexpected:dot/index.html The page of label 'dot' would overwrite the page of label './dot' \
               (dot/index.html); it is written to S6/index.html instead",
              "Error:unexpected:../esc/index.html The page of label '../esc' (../esc/index.html) must be within the \
               destination directory ({dir}); it is written to S8/index.html instead",
            ]
            .as_slice(),
            [
              ("S5/index.html", "Root"),
              ("S5/leaf.html", "Leaf"),
              ("S6/index.html", "Twin"),
              ("S8/index.html", "Esc"),
              ("dot/index.html", "Dot"),
              ("index.html", ""),
              ("index/index.html", "Index"),
              ("lzxrev/index.html", "Two"),
              ("three/index.html", "Three"),
              ("~one/SS2.html", "Bare"),
              ("~one/index.html", "One"),
              ("~one/two.html", "Sub"),
            ],
          ),
        ] {
          let root = tempfile::tempdir().expect("tempdir");
          let (work, home) = (root.path().join("w"), root.path().join("home"));
          std::fs::create_dir_all(&work).unwrap();
          std::fs::create_dir_all(&home).unwrap();
          std::fs::write(work.join("doc.tex"), DOC).unwrap();
          let naming_arg = format!("--splitnaming={naming}");
          let dest_arg = format!("--dest={dest}");
          let mut args = vec![
            "doc.tex",
            "--splitat=subsection",
            &naming_arg,
            "--format=html5",
            &dest_arg,
          ];
          args.extend(site);
          let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
            .args(&args)
            .env("HOME", &home)
            .env("LATEXML_POST_STREAM_SPLIT", stream)
            .current_dir(&work)
            .output()
            .expect("spawn latexml_oxide");
          let case = format!("{naming}, stream {stream}, {dest}");
          assert!(
            output.status.success(),
            "{case}: {}",
            String::from_utf8_lossy(&output.stderr)
          );
          // Paths relative to the destination's directory, which is named as Perl's `$dir || '.'` (`Post.pm` L697).
          let dir = folder.strip_suffix('/').unwrap_or(".");
          let messages: Vec<String> = messages.iter().map(|m| m.replace("{dir}", dir)).collect();
          assert_eq!(error_warning_lines(&output.stderr), messages, "{case}");
          let files: Vec<String> = expected.iter().map(|(f, _)| format!("w/{folder}{f}")).collect();
          assert_eq!(html_files(root.path()), files, "{case}");
          for (file, heading) in expected {
            assert_eq!(page_heading(&work.join(folder).join(file)), heading, "{case}, {file}");
          }
          assert_split_links_resolve(&work, &case);
        }
      }
    }
    // The Error boundary, beside a foldered destination: `../esc` leaves it (an Error; the page is `out/S1.html`, which
    // `out`'s pages link; red: esc.html beside `out`, as Perl and rc3), `a/../b` stays in it (`out/b.html`, 0 errors;
    // Perl the same). pdflatex 0 `!` both.
    for (label, messages, page) in [
      (
        "../esc",
        ["Error:unexpected:../esc.html The page of label '../esc' (../esc.html) must be within the destination directory \
          (out); it is written to S1.html instead"]
        .as_slice(),
        "S1.html",
      ),
      ("a/../b", [].as_slice(), "b.html"),
    ] {
      let work = tempfile::tempdir().expect("tempdir");
      std::fs::write(
        work.path().join("doc.tex"),
        format!(
          "\\documentclass{{article}}\n\\begin{{document}}\n\\section{{One}}\\label{{{label}}}\nA \\ref{{{label}}}.\n\
           \\section{{Two}}\\label{{two}}\nB \\ref{{{label}}}.\n\\end{{document}}\n"
        ),
      )
      .unwrap();
      for stream in ["1", "0"] {
        let case = format!("{label}, stream {stream}");
        let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
          .args([
            "doc.tex",
            "--splitat=section",
            "--splitnaming=label",
            "--format=html5",
            "--dest=out/index.html",
          ])
          .env("LATEXML_POST_STREAM_SPLIT", stream)
          .current_dir(work.path())
          .output()
          .expect("spawn latexml_oxide");
        assert!(
          output.status.success(),
          "{case}: {}",
          String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(error_warning_lines(&output.stderr), messages, "{case}");
        let mut expected = vec![
          format!("out/{page}"),
          "out/index.html".into(),
          "out/two.html".into(),
        ];
        expected.sort();
        assert_eq!(html_files(work.path()), expected, "{case}");
        let pages = split_hrefs(&work.path().join("out"));
        for from in ["index.html", "two.html"] {
          let links = &pages.iter().find(|(p, _)| p == from).unwrap().1;
          assert!(
            links.iter().any(|h| h.starts_with(page)),
            "{case}, {from}: {links:?}"
          );
        }
        assert_split_links_resolve(work.path(), &case);
      }
    }
    // Order and climbing (review of SPLITFIX). Pages are named in Perl's order, each before its children
    // (`prenamePages`, `Split.pm` L87-93); on a collision the earlier page keeps the name (our rule, OD #1164: Perl
    // writes both pages to one file, which holds the later one): `y` (A1) keeps `y.html` before `y/` (B), and the
    // `FOO<n>` fallbacks count in that order (red: B in `y.html`, A1 in `S1.SS1.html`, `FOO1` E). A `labelrelative`
    // child `../up` of a foldered page lies beside it, its pathname resolved so its links are made from it (red: 10 of
    // 29 links dead). An EPUB's messages name its pages as the package does (red: `/tmp/…/OPS/…`), and its package
    // keeps the four pages apart, the nav on the root. pdflatex 0 `!` each.
    for (repro, args, messages, pages) in [
      (
        include_str!("../../tools/perfect_kernel/repros/split-navigation/split_label_names_collide_in_document_order.tex"),
        ["--splitat=subsection", "--splitnaming=label", "--format=html5", "--dest=index.html"].as_slice(),
        [
          "Warning:unexpected:y.html The page of label 'y/' would overwrite the page of label 'y' (y.html); it is \
           written to S2.html instead",
          "Warning:unexpected:x.html The page of label 'x/' would overwrite the page of label 'x' (x.html); it is \
           written to S2.SS1.html instead",
          "Warning:unexpected:S3.SS1.html The page of id 'S3.SS1' would overwrite the page of label 'S3.SS1' \
           (S3.SS1.html); it is written to FOO1.html instead",
          "Warning:unexpected:S5.html The page of id 'S5' would overwrite the page of label 'S5' (S5.html); it is \
           written to FOO2.html instead",
        ]
        .as_slice(),
        [
          ("FOO1.html", "C1"),
          ("FOO2.html", "E"),
          ("S2.SS1.html", "B1"),
          ("S2.html", "B"),
          ("S3.SS1.html", "C"),
          ("S5.html", "D"),
          ("index.html", ""),
          ("x.html", "A"),
          ("y.html", "A1"),
        ]
        .as_slice(),
      ),
      (
        include_str!("../../tools/perfect_kernel/repros/split-navigation/split_labelrelative_page_climbs_out_of_its_folder.tex"),
        ["--splitat=subsection", "--splitnaming=labelrelative", "--format=html5", "--dest=out/index.html"].as_slice(),
        [].as_slice(),
        [
          ("out/S1/index.html", "Five"),
          ("out/index.html", ""),
          ("out/six/index.html", "Six"),
          ("out/up.html", "FiveA"),
        ]
        .as_slice(),
      ),
      (
        include_str!("../../tools/perfect_kernel/repros/epub/split_label_collides_with_root.tex"),
        ["--split", "--splitnaming=label", "--dest=doc.epub"].as_slice(),
        ["Warning:unexpected:doc.xhtml The page of label 'doc' would overwrite the document's own page (doc.xhtml); \
          it is written to S1.xhtml instead"]
        .as_slice(),
        [].as_slice(),
      ),
    ] {
      for stream in ["1", "0"] {
        let work = tempfile::tempdir().expect("tempdir");
        // The EPUB repro's root is named after its label.
        let tex = repro.replace("split_label_collides_with_root", "doc");
        std::fs::write(work.path().join("doc.tex"), tex).unwrap();
        let case = format!("{args:?}, stream {stream}");
        let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
          .arg("doc.tex")
          .args(args)
          .env("LATEXML_POST_STREAM_SPLIT", stream)
          .current_dir(work.path())
          .output()
          .expect("spawn latexml_oxide");
        assert!(
          output.status.success(),
          "{case}: {}",
          String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(error_warning_lines(&output.stderr), messages, "{case}");
        let files: Vec<&str> = pages.iter().map(|(file, _)| *file).collect();
        assert_eq!(html_files(work.path()), files, "{case}");
        for (file, heading) in pages {
          assert_eq!(page_heading(&work.path().join(file)), *heading, "{case}, {file}");
        }
        assert_split_links_resolve(work.path(), &case);
        if let Some(epub) = args.iter().find_map(|a| a.strip_prefix("--dest=").filter(|d| d.ends_with(".epub"))) {
          let file = std::fs::File::open(work.path().join(epub)).expect("the package");
          let mut archive = zip::ZipArchive::new(file).expect("a zip container");
          let mut opf = String::new();
          std::io::Read::read_to_string(&mut archive.by_name("OPS/content.opf").expect("OPS/content.opf"), &mut opf)
            .unwrap();
          let pages: Vec<String> = opf
            .split("<item ")
            .skip(1)
            .filter_map(|item| {
              let item = &item[..item.find('>')?];
              let href = item.split("href=\"").nth(1)?.split('"').next()?;
              let nav = if item.contains("properties=\"nav\"") { " nav" } else { "" };
              href.ends_with(".xhtml").then(|| format!("{href}{nav}"))
            })
            .collect();
          assert_eq!(pages, ["doc.xhtml nav", "S1.xhtml", "a.xhtml", "bib.xhtml"], "{case}");
        }
      }
    }
  }

  /// A `~` in `--dest` is expanded once, for the CLI and post alike (Perl `Config.pm` L395-397 canonicalizes it): the
  /// whole site lands in `$HOME/out`, and no second root page is written under a literal `./~`.
  #[test]
  fn split_tilde_destination_is_one_place() {
    const DOC: &str = "\\documentclass{book}\n\\begin{document}\n\\chapter{One}\nA.\n\\chapter{Two}\nB.\n\
                       \\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    let home = work.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(work.path().join("doc.tex"), DOC).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "doc.tex",
        "--splitat=chapter",
        "--format=html5",
        "--dest=~/out/index.html",
      ])
      .env("HOME", &home)
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    assert!(
      output.status.success(),
      "{}",
      String::from_utf8_lossy(&output.stderr)
    );
    for page in ["index.html", "Ch1.html", "Ch2.html", "LaTeXML.css"] {
      assert!(home.join("out").join(page).is_file(), "no $HOME/out/{page}");
    }
    assert!(!work.path().join("~").exists(), "a stray ./~ was written");
  }

  /// The back matter belongs to no part (OXIDIZED_DESIGN_DIVERGENCES #1147, row R BACKMATTERPART): split at
  /// `chapter`, the bibliography is a page of the root, so its title has no "‣ Part II B", its `up` is the root (no
  /// link, as a part page's), and the first part's chapter links it too. Red (INT081C, Perl the same): "Bibliography ‣
  /// Part II B", `up` Pt2.html, Ch1.html without the `bibliography` link (KEPT_RELATIONS, #1134). Repro
  /// sectioning-frontmatter/book_backmatter_closes_the_last_part.
  #[test]
  fn split_backmatter_pages_belong_to_no_part() {
    const DOC: &str = "\\documentclass{book}\n\\begin{document}\n\\part{A}\n\\chapter{x}\nX \\cite{k}.\n\
                       \\part{B}\n\\chapter{y}\nY.\n\\backmatter\n\\begin{thebibliography}{9}\n\
                       \\bibitem{k} K. Ref.\n\\end{thebibliography}\n\\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("index.tex"), DOC).unwrap();
    let out = run(work.path(), &[
      "index.tex",
      "--splitat",
      "chapter",
      "--format",
      "html5",
      "--dest",
      "index.html",
    ]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );
    let read = |name: &str| {
      std::fs::read_to_string(work.path().join(name)).unwrap_or_else(|e| panic!("read {name}: {e}"))
    };
    let bib = read("bib.html");
    assert!(bib.contains("<title>Bibliography</title>"), "{bib}");
    assert_eq!(head_links(&bib), [
      r#"<link rel="start" href="index.html" title="">"#,
      "<link rel=\"prev\" href=\"Ch2.html\" title=\"Chapter 2 y \u{2023} Part II B\">",
    ]);
    assert_eq!(head_links(&read("Ch1.html")), [
      r#"<link rel="up" href="Pt1.html" title="Part I A">"#,
      r#"<link rel="start" href="index.html" title="">"#,
      r#"<link rel="prev" href="Pt1.html" title="Part I A">"#,
      r#"<link rel="next" href="Pt2.html" title="Part II B">"#,
      r#"<link rel="bibliography" href="bib.html" title="Bibliography">"#,
    ]);
    assert_eq!(head_links(&read("Ch2.html")), [
      r#"<link rel="up" href="Pt2.html" title="Part II B">"#,
      r#"<link rel="start" href="index.html" title="">"#,
      r#"<link rel="prev" href="Pt2.html" title="Part II B">"#,
      r#"<link rel="next" href="bib.html" title="Bibliography">"#,
      r#"<link rel="bibliography" href="bib.html" title="Bibliography">"#,
    ]);
  }
}

mod toc_math_ref {
  //! Math in a section title must survive into the table of contents (issue #356).
  //!
  //! `\section{... $math$ ...}` renders its math correctly in the body, but the
  //! same title copied into the `\tableofcontents` used to arrive as flattened
  //! token text (a bare run of `=`, `y`, `+`, … with no `<math>` wrapper), while
  //! Perl LaTeXML keeps the math markup.
  //!
  //! Ground truth: Perl `Post::CrossRef::generateRef_aux` (`CrossRef.pm` L779)
  //! fills an `<ltx:ref>` with `prepRefText` = `cloneNodes(trimChildNodes(...))` —
  //! a DEEP CLONE of the title's child nodes, `<ltx:Math>` included. The clone
  //! happens in the CrossRef pass, which runs BEFORE the MathML pass, so the
  //! later MathML conversion turns the cloned `<ltx:Math>` into `<math>` in the
  //! TOC exactly as it does for the body copy. The Rust port had stored only the
  //! title's flattened text in the ObjectDB, so the ref could never carry math.

  use std::{path::Path, process::Command};

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  /// The `<nav class="ltx_TOC …">` region of the page (its content is `ol`/`li`
  /// with no nested `nav`, so the first `</nav>` closes it).
  fn nav_toc(page: &str) -> String {
    page
      .split("<nav class=\"ltx_TOC")
      .nth(1)
      .and_then(|s| s.split("</nav>").next())
      .unwrap_or("")
      .to_string()
  }

  /// The MWE from issue #356: an inline `\tableofcontents`, then subsections whose
  /// titles carry inline math. The TOC entries must render that math as `<math>`,
  /// not as a flattened token soup.
  #[test]
  fn toc_entry_keeps_section_title_math() {
    const DOC: &str = "\\documentclass[12pt]{article}\n\
                       \\begin{document}\n\
                       \\tableofcontents\n\
                       \\section{Examples}\n\
                       \\subsection{Example 1 \\ $y=xp+\\frac{1}{p}$ (Clairaut)}\n\
                       \\subsection{Example 2 $y=xp-p^{2}$ (Clairaut)}\n\
                       test\n\
                       \\end{document}\n";
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("index.tex"), DOC).unwrap();
    let out = run(work.path(), &[
      "index.tex",
      "--format",
      "html5",
      "--dest",
      "index.html",
    ]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );
    let page = std::fs::read_to_string(work.path().join("index.html")).expect("read index.html");
    let nav = nav_toc(&page);

    // Core regression: the TOC carries real MathML, not flattened token text.
    assert!(
      nav.contains("<math"),
      "#356: the TOC must contain the section title's math as <math>, not \
       flattened text:\n{nav}"
    );
    // Both subsection titles' formulas must appear, inside the ref-title span.
    assert!(
      nav.contains("ltx_ref_title") && nav.matches("<math").count() >= 2,
      "#356: both subsection formulas must survive into the TOC (found {} <math>):\n{nav}",
      nav.matches("<math").count()
    );
    // The surrounding literal title text must still be present alongside the math.
    assert!(
      nav.contains("Example 1") && nav.contains("Example 2") && nav.contains("(Clairaut)"),
      "#356: the literal title words must remain around the math:\n{nav}"
    );

    // The body copy of the math is unaffected (no regression): the document still
    // has more <math> than the TOC alone (body + TOC copies).
    let body_and_toc = page.matches("<math").count();
    assert!(
      body_and_toc > nav.matches("<math").count(),
      "#356: body math must remain in addition to the TOC copies (total {}, toc {}):\n",
      body_and_toc,
      nav.matches("<math").count()
    );

    // Edge case — no duplicate `id`. The cloned title (with its `<Math xml:id>`)
    // must never re-emit the body copy's id: the clone's `xml:id` is uniquified
    // and its `fragid` (the source of the HTML `id`) is stripped from the ref
    // display copy. Matches Perl, whose TOC math carries no `id` at all.
    let ids: Vec<&str> = collect_ids(&page);
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(
      ids.len(),
      sorted.len(),
      "#356: duplicate id= in output (invalid HTML). ids: {ids:?}"
    );

    // Perl parity: the TOC math carries NO `id` (it is a display copy, not an
    // anchor), while the body math keeps its `id`.
    assert!(
      !nav.contains("<math id="),
      "#356: TOC math must not carry an `id` (Perl emits none — display copy):\n{nav}"
    );
    assert!(
      page.contains("<math id=\"S1.SS1.m1\"") && page.contains("<math id=\"S1.SS2.m1\""),
      "#356: the body math must retain its stable id (no regression)"
    );
  }

  /// Collect every `id="..."` value in the document (order preserved).
  fn collect_ids(html: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(pos) = rest.find(" id=\"") {
      rest = &rest[pos + 5..];
      if let Some(end) = rest.find('"') {
        out.push(&rest[..end]);
        rest = &rest[end + 1..];
      } else {
        break;
      }
    }
    out
  }
}

mod cluster_toc_navigation {
  //! Cluster regressions in post-processing TOC generation and split-document
  //! navigation.
  //!
  //! Split out of `06_cluster_regressions`; shares its helpers via
  //! [`mod cluster`](cluster).

  use crate::cluster::{convert_and_post, convert_and_post_navtoc};

  /// Issue #291: `\setcounter{tocdepth}{0}` in a `book` must restrict the
  /// `\tableofcontents` to chapters only. The `\tableofcontents` constructor
  /// already computes the correct `select="ltx:part | ltx:chapter | ..."`
  /// attribute from `tocdepth`; the defect was purely in POST — CrossRef's
  /// `gen_toc` ignored `select` (and the TOC's `lists`), hardcoding
  /// `NORMAL_TOC_TYPES` + `inlist=="toc"`, so every level leaked into the ToC.
  /// Faithful Perl: `CrossRef.pm::gentoc` L246-261 filters by the `select`-derived
  /// `$types` and `inlist_match($lists, ...)`. Witness = the issue's MWE.
  #[test]
  fn tocdepth_select_restricts_the_toc() {
    // tocdepth=0 ⇒ chapters only; sections/subsubsections must be filtered out.
    let x = convert_and_post("tests/cluster_regressions/tocdepth0.tex");
    assert!(
      x.contains("ltx_tocentry_chapter"),
      "#291: chapters must appear in the ToC:\n{x}"
    );
    assert!(
      !x.contains("ltx_tocentry_section"),
      "#291: \\setcounter{{tocdepth}}{{0}} must drop sections from the ToC, but a \
       section tocentry is present (CrossRef gen_toc ignored the `select` attr):\n{x}"
    );
    assert!(
      !x.contains("ltx_tocentry_subsubsection"),
      "#291: subsubsections must be dropped from a tocdepth=0 ToC:\n{x}"
    );

    // Guard against over-filtering: with the book default (tocdepth=2), sections
    // MUST still appear.
    let y = convert_and_post("tests/cluster_regressions/tocdepth_default.tex");
    assert!(
      y.contains("ltx_tocentry_chapter") && y.contains("ltx_tocentry_section"),
      "#291 guard: default tocdepth must still list chapters AND sections:\n{y}"
    );

    // Connected behavior — upstream LaTeXML#2316 / arXiv-fork: the abstract carries
    // inlist="toc" (so it shows in the navigation TOC), but the user
    // `\tableofcontents` emits a `select` that omits ltx:abstract, so the abstract
    // must be EXEMPT here. Honoring `select` (the #291 fix) is exactly what keeps
    // it out; before the fix `gen_toc` ignored `select`, so the abstract LEAKED
    // into `\tableofcontents` (`ltx_tocentry_abstract` present). `convert_and_post`
    // runs no navigation TOC, so the only TOC here is the user's.
    let z = convert_and_post("tests/cluster_regressions/toc_abstract_exempt.tex");
    assert!(
      z.contains("ltx_tocentry_section"),
      "#2316 guard: sections must appear in \\tableofcontents:\n{z}"
    );
    assert!(
      !z.contains("ltx_tocentry_abstract"),
      "#2316/#291 guard: the abstract (inlist=toc, for the nav TOC) must stay \
       EXEMPT from the user \\tableofcontents, whose `select` omits ltx:abstract:\n{z}"
    );
  }
  /// Upstream LaTeXML#2316 / arXiv-fork, the *inclusion* half: with the `context`
  /// navigation TOC enabled, the abstract MUST appear in the nav TOC (screenreader
  /// accessibility) — and, because its `select`-less nav TOC accepts all types
  /// while the user `\tableofcontents` omits `ltx:abstract`, it must appear
  /// **exactly once** (nav TOC only, not the inline one). This is the companion of
  /// `tocdepth_select_restricts_the_toc`'s exempt half: both rely on `gen_toc`
  /// honoring `select` (the #291 fix). Before that fix the abstract appeared twice
  /// (leaked into `\tableofcontents`). Witness = the issue's frontmatter shape.
  ///
  /// The navigation TOC now runs Perl's `format="context"` path
  /// (`gen_toc_context`); on a single page that reduces to the same downward tree
  /// as a normal TOC, so the count == 1 invariant holds. The multi-page breadcrumb
  /// shape is covered by `context_toc_breadcrumb_across_split_pages`.
  #[test]
  fn nav_toc_includes_abstract_issue_2316() {
    let x = convert_and_post_navtoc("tests/cluster_regressions/toc_abstract_exempt.tex");
    let n = x.matches("ltx_tocentry_abstract").count();
    assert_eq!(
      n, 1,
      "#2316: the abstract must appear in the navigation TOC exactly once (nav \
       only — present for accessibility, exempt from \\tableofcontents), got {n}:\n{x}"
    );
    // Sections still populate both TOCs — sanity that the nav TOC was built at all.
    assert!(
      x.contains("ltx_tocentry_section"),
      "#2316: sections missing — navigation TOC was not generated:\n{x}"
    );
  }
  /// Issue #291 hardening: a *negative* `\setcounter{tocdepth}` must not panic.
  /// `\tableofcontents` builds `select` from `tocdepth` by taking the first
  /// `tocdepth + 1` section types; the old code cast that through `as usize`, so
  /// `tocdepth = -1` (parts only) overflowed — a debug panic, and in release a
  /// silently over-full ToC (`{-2}` listed everything). Faithful Perl
  /// (`latex_constructs.pool.ltxml` L727-733) computes `0 .. $td` in signed space,
  /// an empty range for negative `$td`. `tocdepth = -1` ⇒ the part stays, chapters
  /// and sections are dropped. The conversion completing at all is the no-panic
  /// guard (the fixture converts under the debug profile's overflow-checks).
  #[test]
  fn tocdepth_negative_is_parts_only_no_panic() {
    let x = convert_and_post("tests/cluster_regressions/tocdepth_negative.tex");
    assert!(
      x.contains("ltx_tocentry_part"),
      "#291: tocdepth=-1 must still list the part:\n{x}"
    );
    assert!(
      !x.contains("ltx_tocentry_chapter"),
      "#291: tocdepth=-1 (parts only) must drop chapters from the ToC:\n{x}"
    );
    assert!(
      !x.contains("ltx_tocentry_section"),
      "#291: tocdepth=-1 must drop sections from the ToC:\n{x}"
    );
  }
  /// Issue #291 latent fix: honoring the `<ltx:TOC>` `lists` attribute (`lof`)
  /// also repairs `\listoffigures`/`\listoftables`, which the old hardcoded `"toc"`
  /// bucket broke outright — `\listoffigures` listed a document *section* (an
  /// `inlist="toc"` entry) instead of the figures (`inlist="lof"`). It must now
  /// list exactly the figures and no section. Faithful Perl: `\listoffigures`
  /// emits `<ltx:TOC lists='lof'>` and CrossRef draws only from that `inlist`
  /// bucket. Guards a fix the #291 change delivered but did not otherwise cover.
  #[test]
  fn listoffigures_lists_figures_not_toc_sections() {
    let x = convert_and_post("tests/cluster_regressions/listoffigures.tex");
    let n = x.matches("ltx_tocentry_figure").count();
    assert_eq!(
      n, 2,
      "#291: \\listoffigures must list both figures (inlist=lof), got {n}:\n{x}"
    );
    assert!(
      !x.contains("ltx_tocentry_section"),
      "#291: \\listoffigures must NOT list document sections (inlist=toc) — the old \
       hardcoded `toc` bucket did exactly that:\n{x}"
    );
  }

  /// Issue #761: math in a title leaked into the `title=` tooltip of every TOC /
  /// cross-ref link as the raw *content*-tree token dump — operator-first
  /// (`= sin x x`) with all the inter-token whitespace preserved — producing a
  /// huge, wrongly-ordered browser tooltip. Perl's `CrossRef::getTextContent_rec`
  /// routes an `ltx:Math` node through `unicodemath` (presentation-order infix,
  /// `sin𝑥=𝑥`), and `getTextContent` collapses whitespace to single spaces.
  /// Witness = the issue MWE (doc title `$\sin x = x$`, two sections).
  #[test]
  fn ref_title_math_uses_unicodemath_not_content_dump() {
    let x = convert_and_post("tests/cluster_regressions/ref_title_math.tex");
    // The document title carries `$\sin x = x$`; it becomes the "In <doc title>"
    // context on every section's cross-ref `title=` tooltip.
    let start = x
      .find("title=\"In my title")
      .unwrap_or_else(|| panic!("#761: expected an `In my title…` ref tooltip:\n{x}"));
    let rest = &x[start + "title=\"".len()..];
    let end = rest
      .find('"')
      .expect("#761: ref title attribute must close");
    let title_val = &rest[..end];
    // Byte-for-byte the Perl LaTeXML oracle output: presentation-order infix
    // (`sin` right after `solve `, RELOP `=` in the middle — NOT the
    // operator-first content dump `= sin x x`), math-italic `𝑥` (U+1D465) from
    // the tokens' `font="italic"`, and whitespace collapsed to single spaces
    // (no `&#10;` newline runs bloating the tooltip).
    assert_eq!(
      title_val, "In my title to solve sin\u{1D465}=\u{1D465}",
      "#761: ref title must match Perl's unicodemath serialization; got: {title_val:?}"
    );
  }
}

mod cleanup_scripts_xmlid {
  //! Guard for the re-enabled `cleanup_scripts` pass — the port of Perl
  //! `MathParser.pm:cleanupScripts` (L106-126).
  //!
  //! The pass was silently dead: its bare `get_attribute("xml:id")` reads always
  //! returned `None` (xml:id is stored namespaced — local `id` in the XML
  //! namespace), so every iteration bailed at the `appid` read and no XMRef was
  //! ever redirected. This test drives it against a crafted XMath fragment in a
  //! fully-initialized session (the schema model gates both `generate_id` and
  //! the attribute copy of the replacement build, so a bare `Document` is not a
  //! faithful environment — role= would be dropped and namespaces misresolved).
  //!
  //! Covers the `createXMRefs` branches the pass exercises (Perl `Package.pm`
  //! L1544-1575): a script child that already has an id ("refer to it"), a
  //! script child with NO id (gets one via `generate_id`), and an XMRef child
  //! (its idref is cloned — never a ref-to-a-ref).

  use latexml_core::{common::xml::XML_NS, document::Document};
  use latexml_math_parser::MathParser;

  #[test]
  fn cleanup_scripts_redirects_script_xmapp_refs() {
    // A tiny conversion first: initializes the session singletons, the schema
    // model, and namespace registration that the pass's replacement build
    // depends on. The output itself is irrelevant here. (The cluster helpers
    // take a file path, so stage the doc in a tempdir.)
    let boot = tempfile::tempdir().expect("tempdir");
    let boot_tex = boot.path().join("boot.tex");
    std::fs::write(
      &boot_tex,
      "\\documentclass{article}\n\\begin{document}\n$x$\n\\end{document}\n",
    )
    .expect("write boot.tex");
    crate::cluster::convert_clean(boot_tex.to_str().expect("utf8 path"));

    // NOTE: no whitespace inside the XMApps — the pass takes `firstChild`
    // verbatim (as Perl does; XMath trees carry no indentation text nodes),
    // so a pretty-printed fixture would hand it a text node.
    let xml_doc = libxml::parser::Parser::default()
      .parse_string(
        r#"<?xml version="1.0"?>
  <XMath xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="m1"><XMDual><XMRef idref="m1.app1"/><XMApp xml:id="m1.app1" role="POSTSUBSCRIPT"><XMTok xml:id="m1.x1">b</XMTok></XMApp></XMDual><XMDual><XMRef idref="m1.app2"/><XMApp xml:id="m1.app2" role="POSTSUPERSCRIPT"><XMRef idref="m1.tok9"/></XMApp></XMDual><XMDual><XMRef idref="m1.app3"/><XMApp xml:id="m1.app3" role="FLOATSUPERSCRIPT"><XMTok>c</XMTok></XMApp></XMDual><XMTok xml:id="m1.tok9">d</XMTok></XMath>"#,
      )
      .expect("parse fixture");
    let mut document = Document::from_xml_document(xml_doc, Default::default()).expect("wrap");
    let mut parser = MathParser::default();
    parser.cleanup_scripts(&mut document).expect("cleanup");

    // Every script XMApp lost its id (NS-aware remove + unrecord)…
    for app_id in ["m1.app1", "m1.app2", "m1.app3"] {
      assert!(
        document
          .findnodes(&format!("//*[@xml:id='{app_id}']"), None)
          .is_empty(),
        "{app_id} must lose its xml:id"
      );
      assert!(document.lookup_id(app_id).is_none());
      // …so nothing may still reference it.
      assert!(
        document
          .findnodes(&format!("//*[@idref='{app_id}']"), None)
          .is_empty(),
        "no ref to the stripped {app_id} may survive"
      );
    }

    // Branch 1 (script child already carrying an id — Perl createXMRefs
    // L1563-1565 "already has id, so refer to it"): the dual's ref slot became
    // an XMApp (attrs copied from app1) wrapping an XMRef to the XMTok itself.
    assert_eq!(
      document
        .findnodes(
          "//*[local-name()='XMApp' and @role='POSTSUBSCRIPT']/*[local-name()='XMRef' and @idref='m1.x1']",
          None
        )
        .len(),
      1,
      "exactly one replacement XMApp[XMRef -> already-id'd script tok] expected"
    );

    // Branch 2 (XMRef script child): the replacement clones the idref —
    // original + replacement both point at m1.tok9 directly, and no XMRef
    // acquired an xml:id of its own (no ref-to-a-ref).
    assert_eq!(
      document
        .findnodes(
          "//*[local-name()='XMApp' and @role='POSTSUPERSCRIPT']/*[local-name()='XMRef' and @idref='m1.tok9']",
          None
        )
        .len(),
      2,
      "original app2 and its replacement must both ref m1.tok9 directly"
    );
    assert!(
      document
        .findnodes("//*[local-name()='XMRef' and @xml:id]", None)
        .is_empty(),
      "no XMRef may be given an xml:id (ref-to-a-ref)"
    );

    // Branch 3 (id-less script child): generate_id gave the XMTok an id, the
    // replacement refs it, and the id is recorded in the idstore.
    let tok3 = document
      .findnodes(
        "//*[local-name()='XMApp' and @role='FLOATSUPERSCRIPT']/*[local-name()='XMTok']",
        None,
      )
      .into_iter()
      .next()
      .expect("original app3 still holds its XMTok");
    let tok3_id = tok3
      .get_attribute_ns("id", XML_NS)
      .expect("id-less script content must receive a generated xml:id");
    assert!(
      document.lookup_id(&tok3_id).is_some(),
      "generated script id must be recorded in the idstore"
    );
    assert_eq!(
      document
        .findnodes(
          &format!(
            "//*[local-name()='XMApp' and @role='FLOATSUPERSCRIPT']/*[local-name()='XMRef' and @idref='{tok3_id}']"
          ),
          None
        )
        .len(),
      1,
      "replacement must ref the generated script id"
    );

    // The replacement XMApps live in the LaTeXML namespace (the build sets the
    // namespace from the original app; a bare environment misresolved this).
    for repl in document.findnodes("//*[local-name()='XMApp' and @role]", None) {
      assert_eq!(
        repl.get_namespace().map(|ns| ns.get_href()).as_deref(),
        Some("http://dlmf.nist.gov/LaTeXML"),
        "replacement XMApp must stay in the ltx namespace"
      );
    }

    // Duplicate-id guard: the attrs copy must not mint a second xml:id
    // (get_attributes() reports xml:id under its LOCAL name "id" — copying it
    // onto every replacement would duplicate ids the moment the pass fires).
    let all_ids: Vec<String> = document
      .findnodes("//*[@xml:id]", None)
      .into_iter()
      .filter_map(|n| n.get_attribute_ns("id", XML_NS))
      .collect();
    let unique: std::collections::HashSet<&String> = all_ids.iter().collect();
    assert_eq!(
      all_ids.len(),
      unique.len(),
      "duplicate xml:id minted: {all_ids:?}"
    );
  }
}

mod urlstyle {
  //! `--urlstyle` (#656, feature parity with `latexmlpost`): rewrite generated
  //! cross-reference URLs for the serving environment. Full pipeline (split +
  //! CrossRef `generateURL` + the output-extension plumbing + XSLT `f:url`).
  //!
  //! Perl `CrossRef::generateURL` (CrossRef.pm L656-663) with `extension =>`
  //! set to the output extension (LaTeXML.pm L479): `server` strips a trailing
  //! `index.<ext>`, `negotiated` also strips the `.<ext>` extension, `file`
  //! keeps the full path. Only checkable end-to-end — the in-process `Converter`
  //! stops at Core XML, before CrossRef runs. The default is `file` (Rust keeps
  //! full paths; a documented divergence from Perl's `server` default —
  //! OXIDIZED_DESIGN).

  use std::process::Command;

  const DOC: &str = "\\documentclass[12pt]{book}\n\
                     \\begin{document}\n\
                     \\chapter{Alpha}\n\
                     \\section{Beta}\n\
                     \\subsection{Gamma}\n\
                     \\section{Delta}\n\
                     \\chapter{Epsilon}\n\
                     \\end{document}\n";

  /// Convert the book with `--splitat=section` (plus `extra` args), returning the
  /// `<head>` navigation `<link rel=… href=…>` hrefs of the `Ch1.S1.html` page.
  fn nav_hrefs(extra: &[&str]) -> Vec<String> {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("index.tex"), DOC).unwrap();
    let mut args = vec![
      "index.tex",
      "--splitat",
      "section",
      "--format",
      "html5",
      "--dest",
      "index.html",
    ];
    args.extend_from_slice(extra);
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(&args)
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );
    let page = std::fs::read_to_string(work.path().join("Ch1.S1.html")).expect("read Ch1.S1.html");
    let head = page.split("</head>").next().unwrap_or(&page);
    head
      .match_indices("<link rel=")
      .map(|(i, _)| {
        let rest = &head[i..];
        rest[..rest.find('>').map(|j| j + 1).unwrap_or(rest.len())].to_string()
      })
      .filter(|l| !l.contains("stylesheet"))
      .collect()
  }

  fn has(links: &[String], rel: &str, href: &str) -> bool {
    let needle_rel = format!("rel=\"{rel}\"");
    let needle_href = format!("href=\"{href}\"");
    links
      .iter()
      .any(|l| l.contains(&needle_rel) && l.contains(&needle_href))
  }

  /// Default (`file`, no `--urlstyle`): full paths, nothing stripped.
  #[test]
  fn default_is_file_style_full_paths() {
    let links = nav_hrefs(&[]);
    assert!(
      has(&links, "start", "index.html"),
      "default should keep index.html: {links:?}"
    );
    assert!(
      has(&links, "up", "Ch1.html"),
      "default should keep Ch1.html: {links:?}"
    );
    // Explicit `--urlstyle=file` is identical to the default.
    let explicit = nav_hrefs(&["--urlstyle", "file"]);
    assert!(has(&explicit, "start", "index.html") && has(&explicit, "up", "Ch1.html"));
  }

  /// `server`: strip a trailing `index.html` (landing page → `./`); a non-index
  /// sub-page keeps its `.html`.
  #[test]
  fn server_style_strips_trailing_index() {
    let links = nav_hrefs(&["--urlstyle", "server"]);
    assert!(
      has(&links, "start", "./"),
      "server should strip index.html → ./ : {links:?}"
    );
    assert!(
      has(&links, "up", "Ch1.html"),
      "server keeps a non-index sub-page: {links:?}"
    );
    assert!(
      !has(&links, "start", "index.html"),
      "server must not leave index.html: {links:?}"
    );
  }

  /// `negotiated`: also strip the `.html` extension (and a trailing `index`).
  /// Proves the output-extension is plumbed into CrossRef (else `.html` would
  /// survive because the default strip target is `xml`).
  #[test]
  fn negotiated_style_strips_extension() {
    let links = nav_hrefs(&["--urlstyle", "negotiated"]);
    assert!(
      has(&links, "up", "Ch1"),
      "negotiated should drop .html → Ch1: {links:?}"
    );
    assert!(
      has(&links, "start", "."),
      "negotiated should strip index.html → . : {links:?}"
    );
    assert!(
      !links.iter().any(|l| l.contains(".html\"")),
      "negotiated must leave no .html in nav hrefs: {links:?}"
    );
  }

  /// An unknown `--urlstyle` value is rejected at the CLI (Perl `_checkOptionValue`).
  #[test]
  fn unknown_urlstyle_value_is_rejected() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("index.tex"), DOC).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(["index.tex", "--urlstyle", "bogus", "--dest", "index.html"])
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    assert!(
      !out.status.success(),
      "an invalid --urlstyle value must fail"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
      err.contains("bogus") || err.to_lowercase().contains("invalid"),
      "error should name the bad value:\n{err}"
    );
  }
}

/// Batch 56bz: `<ltx:picture>` is converted to SVG on the live page DOM by
/// `latexml_post::svg::SVG` before MathML/XSLT (Perl's chain order,
/// `LaTeXML.pm` Graphics → SVG → MathML → XSLT), not by a regex over the
/// serialized XML spliced into the XSLT's placeholder span after the fact. The
/// regex path truncated an outer picture at its first NESTED `</picture>` and
/// had no `foreignObject` branch for `<block>`/`<p>`/`<inline-block>` children
/// (`SVG.pm:148` `convertNode`'s else-branch), so every text label after a
/// nested picture and every `\parbox`/`minipage` inside a picture vanished
/// between the core XML and the HTML: pagelayout ×3, ticket ×2, vocaltract,
/// bookcover-example2 and latex-refsheet/header-graph went from 100% to 0-11%
/// PDF-text recall at post. The assertions cover the WHOLE rendered `<svg>`:
/// the nested picture's group and path, then the label after it. The outer
/// `<svg>` carries the picture's own valid attributes (`fill`/`stroke`, as
/// `SVG.pm::ProcessSVG`'s `copy_valid_attributes`).
mod picture_svg_on_the_live_dom {
  use std::{path::Path, process::Command};

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  fn html_of(name: &str, tex: &str) -> String {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join(format!("{name}.tex")), tex).unwrap();
    let out = run(work.path(), &[
      &format!("{name}.tex"),
      "--dest",
      &format!("{name}.html"),
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{stderr}",
      out.status.code()
    );
    let diagnostic = regex::Regex::new(r"^(Error|Fatal):[A-Za-z_]+:").unwrap();
    assert!(!stderr.lines().any(|l| diagnostic.is_match(l)), "{stderr}");
    std::fs::read_to_string(work.path().join(format!("{name}.html"))).expect("read html")
  }

  /// The page without the id a `{picture}`'s svg carries, last in its tag (`cluster_package_guards`
  /// `a_picture_environments_svg_can_scale` holds those); a labelled picture's, written first, stays.
  fn without_svg_ids(html: &str) -> String {
    regex::Regex::new(r#"(<svg [^>]*) id="[^"]*">"#)
      .unwrap()
      .replace_all(html, "$1>")
      .into_owned()
  }

  /// A text label placed AFTER a nested picture survives, black (Perl's font
  /// stack `{ fill => 'black' }`, SVG.pm:82: the picture's `fill="none"` is
  /// inherited, and the label was invisible), and the nested picture is a plain
  /// group in the enclosing picture's y-up space: its rule at y=0 is the outer
  /// picture's bottom. Perl flips it about its mid-height (`SVG.pm:191-197`
  /// `convertPicture`); OXIDIZED_DESIGN_DIVERGENCES #414.
  #[test]
  fn label_after_a_nested_picture_renders_in_the_svg() {
    let html = html_of(
      "nested",
      "\\documentclass{article}\n\\begin{document}\n\\setlength{\\unitlength}{1pt}\n\
       \\begin{picture}(200,100)\n\
       \\put(0,0){\\begin{picture}(50,50)\\put(0,0){\\line(1,0){50}}\\end{picture}}\n\
       \\put(100,50){\\makebox(0,0){VISIBLETEXTLABEL}}\n\
       \\end{picture}\n\\end{document}\n",
    );
    let expected = concat!(
      r##"<svg style="font-size:10pt;--svg-text-size:10pt" fill="none" height="132.84" overflow="visible" stroke="none" version="1.1" viewBox="0 0 265.67 132.84" width="265.67" id="p1.pic1">"##,
      r##"<g transform="translate(0,132.84) scale(0.96,-0.96)">"##,
      r##"<g transform="translate(0,0)"><g>"##,
      r##"<g transform="translate(0,0)">"##,
      r##"<path style="--ltx-stroke-color:#000000;" d="M 0,0 69.19,0" stroke="#000000" stroke-width="0.4"></path>"##,
      r##"</g></g></g>"##,
      r##"<g transform="translate(138.37,69.19)"><g class="ltx_makebox" transform="translate(-71.3,-4.73)">"##,
      r##"<text style="--ltx-fill-color:black;" fill="black" transform="scale(1.041667,-1.041667)" x="0" y="0">VISIBLETEXTLABEL</text>"##,
      r##"</g></g></g></svg>"##,
    );
    assert!(html.contains(expected), "{html}");
  }

  /// A `\parbox` inside a picture is wrapped in `<foreignObject>` with the
  /// XSLT's container spans (`SVG.pm:148-183` `convertNode` else-branch), and
  /// sized from the containing `<g>`'s `innerheight`/`innerdepth` (the parbox
  /// carries no height of its own). It spans the box (PICSVG, OD #1332): its
  /// height and depth, 27.63 px at the page's 96 dpi, its top 17.85 of the
  /// drawing's 100-dpi pixels above the point; Perl's is the height alone (17.85)
  /// at a y-offset of height and depth (28.78), KNOWN_PERL_ERRORS #1487. Since 56eq (#243) the
  /// `\parbox` capture in the picture `<g>` is a schema-valid `<inline-block>`
  /// (an LR-box), so the foreignObject holds `<span class="ltx_inline-block">`
  /// (was Perl's schema-invalid `<block>`/`<div class="ltx_block">`); the
  /// foreignObject dimensions and position are unchanged (render-faithful).
  /// The parbox's width is `--ltx-box-width` in its style (OD #1045, QAB57b).
  #[test]
  fn parbox_inside_a_picture_renders_as_a_foreign_object() {
    let html = html_of(
      "parbox",
      "\\documentclass{article}\n\\begin{document}\n\\setlength{\\unitlength}{1pt}\n\
       \\begin{picture}(200,100)\n\
       \\put(0,0){\\parbox{100pt}{PARBOXVISIBLEWORD inside picture}}\n\
       \\end{picture}\n\\end{document}\n",
    );
    let expected = concat!(
      r##"<svg style="font-size:10pt;--svg-text-size:10pt" fill="none" height="132.84" overflow="visible" stroke="none" version="1.1" viewBox="0 0 265.67 132.84" width="265.67" id="p1.pic1">"##,
      r##"<g transform="translate(0,132.84) scale(0.96,-0.96)"><g transform="translate(0,0)">"##,
      r##"<g transform="translate(0,17.85) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="27.63" overflow="visible" width="132.84">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      "\n",
      r##"<span class="ltx_inline-block ltx_parbox ltx_align_middle" style="--ltx-box-width:100.0pt;">"##,
      "\n",
      r##"<span class="ltx_p">PARBOXVISIBLEWORD inside picture</span>"##,
      "\n",
      r##"</span></span></span></foreignObject></g></g></g></svg>"##,
    );
    assert!(html.contains(expected), "{html}");
  }

  /// 59p: a tikzpicture `\put` in a picture keeps its orientation. Its `svg:svg`
  /// (y-down) is flipped back once inside the enclosing picture's y-up space and
  /// stays SVG; Perl wraps it in a flipped `foreignObject` on top of the nested
  /// picture's own flip, and it came out upside-down (uantwerpenexam's title page,
  /// a tikzpicture in eso-pic's page picture). Repro
  /// graphics-tikz/picture_put_tikzpicture_keeps_orientation (pdflatex: HIGH over
  /// the rule, TIKZHIGH over TIKZLOW); OXIDIZED_DESIGN_DIVERGENCES #414.
  #[test]
  fn tikzpicture_in_a_picture_keeps_its_orientation() {
    let html = html_of(
      "tikzput",
      include_str!(
        "../../tools/perfect_kernel/repros/graphics-tikz/picture_put_tikzpicture_keeps_orientation.tex"
      ),
    );
    let expected = concat!(
      r##"<g transform="translate(0,0)"><g><g transform="translate(0,0)">"##,
      r##"<path style="--ltx-stroke-color:#000000;" d="M 0,0 69.19,0" stroke="#000000" stroke-width="0.4"></path></g>"##,
      r##"<g transform="translate(0,55.35)">"##,
      r##"<text style="--ltx-fill-color:black;" fill="black" transform="scale(1.041667,-1.041667)" x="0" y="0">HIGH</text></g></g></g>"##,
      r##"<g transform="translate(138.37,0)"><g transform="translate(0,58.60) scale(1,-1)">"##,
      r##"<svg height="58.6" overflow="visible" version="1.1" viewBox="0 0 80.04 58.6" width="80.04">"##,
    );
    assert!(html.contains(expected), "{html}");
  }

  /// A picture less than a pixel wide or tall is drawn at 1px with a negative margin making up the difference, so
  /// Chrome paints it (it skips an outer svg it snaps to zero size; Firefox paints the overflow) and the text
  /// around it keeps TeX's box: `margin-right` the width's, `margin-top` the height's, the y-flip from the floored
  /// height so the origin stays on the baseline. A centered picture, or one alone in its paragraph, is a block that
  /// auto margins center: no `margin-right`, unless the HTML sets it straight into a panel row on a row break's line
  /// (a flex item of a figure or table, after a break or alone before one), where it adds nothing to its row; a
  /// centered flex item on a line of panels has no `margin-top` either, the row's auto margins centering it. A sized
  /// picture is unchanged. Perl writes the raw size
  /// (SVG.pm:103-112); KNOWN_PERL_ERRORS #1473, OXIDIZED_DESIGN_DIVERGENCES #1314. The paint itself: `cluster_cli`
  /// `browser_render_zero_size_picture`.
  #[test]
  fn a_zero_size_picture_is_drawn_one_pixel_wide_with_a_negative_margin() {
    let html = html_of(
      "zeropic",
      include_str!("../../tools/perfect_kernel/repros/graphics-post/picture_zero_size_paints.tex"),
    );
    let html = without_svg_ids(&html);
    let tags: Vec<&str> = regex::Regex::new(r"<svg [^>]*><g [^>]*>")
      .unwrap()
      .find_iter(&html)
      .map(|m| m.as_str())
      .collect();
    assert_eq!(tags, [
      concat!(
        r##"<svg style="margin-right:-1.00px;margin-top:-1.00px;" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00">"##,
        r##"<g transform="translate(0,1.00) scale(0.96,-0.96)">"##
      ),
      concat!(
        r##"<svg style="margin-right:-1.00px;" fill="none" height="13.28" overflow="visible" stroke="none" version="1.1" width="1.00">"##,
        r##"<g transform="translate(0,13.28) scale(0.96,-0.96)">"##
      ),
      concat!(
        r##"<svg style="margin-top:-1.00px;" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="13.28">"##,
        r##"<g transform="translate(0,1.00) scale(0.96,-0.96)">"##
      ),
      concat!(
        r##"<svg style="margin-right:-14.28px;margin-top:-0.34px;" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00">"##,
        r##"<g transform="translate(0,1.00) scale(0.96,-0.96)">"##
      ),
      concat!(
        r##"<svg fill="none" height="39.85" overflow="visible" stroke="none" version="1.1" viewBox="0 0 53.13 39.85" width="53.13">"##,
        r##"<g transform="translate(0,39.85) scale(0.96,-0.96)">"##
      ),
      // Centered (a `\centering` figure, a `{center}`) and alone in its paragraph: a block, no `margin-right`.
      concat!(
        r##"<svg style="margin-top:-1.00px;" class="ltx_centering" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00">"##,
        r##"<g transform="translate(0,1.00) scale(0.96,-0.96)">"##
      ),
      concat!(
        r##"<svg style="margin-top:-1.00px;" class="ltx_centering" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00">"##,
        r##"<g transform="translate(0,1.00) scale(0.96,-0.96)">"##
      ),
      concat!(
        r##"<svg style="margin-top:-1.00px;" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00">"##,
        r##"<g transform="translate(0,1.00) scale(0.96,-0.96)">"##
      ),
      // A flex item of a panel row on a row break's line (labels under panels, an overlay row): the advance.
      concat!(
        r##"<svg style="margin-right:-1.00px;margin-top:-1.00px;" class="ltx_centering" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00">"##,
        r##"<g transform="translate(0,1.00) scale(0.96,-0.96)">"##
      ),
      concat!(
        r##"<svg style="margin-right:-1.00px;margin-top:-1.00px;" class="ltx_centering" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00">"##,
        r##"<g transform="translate(0,1.00) scale(0.96,-0.96)">"##
      ),
      // Beside a panel on its line: neither margin, its auto margins centering it on the line, both ways, as before
      // the floor.
      concat!(
        r##"<svg class="ltx_centering" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00">"##,
        r##"<g transform="translate(0,1.00) scale(0.96,-0.96)">"##
      ),
      // A table's row, before a break at the run's start: the advance.
      concat!(
        r##"<svg style="margin-right:-1.00px;margin-top:-1.00px;" class="ltx_centering" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00">"##,
        r##"<g transform="translate(0,1.00) scale(0.96,-0.96)">"##
      ),
      // Past the caption, in a run with no panel: no flex item, a centered block.
      concat!(
        r##"<svg style="margin-top:-1.00px;" class="ltx_centering" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00">"##,
        r##"<g transform="translate(0,1.00) scale(0.96,-0.96)">"##
      ),
    ]);
  }

  /// No-regression guard for the floor's one consumer: a negative space after a picture in a formula rewraps it in an
  /// `mpadded` of the picture's declared width less the space (`presentation.rs` `atom_box_parts`), which is the svg's
  /// width plus the `margin-right` it gives back, so a zero picture stays 0 wide, not the floor's 1px (0.045em).
  #[test]
  fn a_zero_size_picture_before_negative_space_in_math_keeps_no_width() {
    let html = html_of(
      "zeropicmath",
      "\\documentclass{article}\n\\begin{document}\n\\setlength{\\unitlength}{1pt}\n\
       $a\\begin{picture}(0,0)\\put(0,5){\\line(1,0){20}}\\end{picture}\\mkern-0.5mu b$\n\\end{document}\n",
    );
    let expected = concat!(
      r##"<mpadded style="width:0em;" width="0em"><mtext>"##,
      r##"<svg style="margin-right:-1.00px;margin-top:-1.00px;" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00" id="p1.m1.1">"##,
      r##"<g transform="translate(0,1.00) scale(0.96,-0.96)"><g transform="translate(0,6.92)">"##,
      r##"<path style="--ltx-stroke-color:#000000;" d="M 0,0 27.67,0" stroke="#000000" stroke-width="0.4"></path>"##,
      r##"</g></g></svg></mtext></mpadded>"##,
    );
    assert!(html.contains(expected), "{html}");
  }

  /// xfig's overlay (a `picture(0,0)` drawing, a sized labels picture) is one centred `span.ltx_picture_line` (1104.2983
  /// S1.F1, 0909.4013, math0410336; 1712.02271 figure2 in a panel row); OXIDIZED_DESIGN_DIVERGENCES #1323.
  #[test]
  fn an_overlay_s_pictures_share_one_line() {
    let html = html_of(
      "overlay",
      include_str!("../../tools/perfect_kernel/repros/graphics-post/picture_overlay_one_line.tex"),
    );
    let html = without_svg_ids(&html);
    let svg = regex::Regex::new(r"(?s)(<svg [^>]*)>.*?</svg>").unwrap();
    let figures: Vec<String> = regex::Regex::new(r"(?s)<figure [^>]*>(.*?)<figcaption")
      .unwrap()
      .captures_iter(&html)
      .map(|c| svg.replace_all(&c[1], "$1/>").replace('\n', ""))
      .collect();
    let zero = r##"<svg style="margin-right:-1.00px;margin-top:-1.00px;" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00"/>"##;
    let zero_block = r##"<svg style="margin-top:-1.00px;" class="ltx_centering" fill="none" height="1.00" overflow="visible" stroke="none" version="1.1" width="1.00"/>"##;
    let box40 = r##"fill="none" height="39.85" overflow="visible" stroke="none" version="1.1" width="53.13"/>"##;
    // (alone on its line: the one svg here a stylesheet may scale)
    let alone = box40.replace(" width=", " viewBox=\"0 0 53.13 39.85\" width=");
    let box60 = r##"fill="none" height="39.85" overflow="visible" stroke="none" version="1.1" width="79.70"/>"##;
    assert_eq!(figures, [
      format!(r#"<span class="ltx_picture_line ltx_centering">{zero}<svg {box40}</span>"#),
      format!(r#"<span class="ltx_picture_line">{zero}<svg {box40}</span>"#),
      format!(
        concat!(
          r#"<div class="ltx_flex_figure"><div class="ltx_flex_cell ltx_flex_size_1">"#,
          r#"<span class="ltx_picture_line ltx_centering">{zero}<svg class="ltx_figure_panel" {box40}</span></div>"#,
          r#"<div class="ltx_flex_break"></div><div class="ltx_flex_cell ltx_flex_size_1">"#,
          r#"<span class="ltx_picture_line ltx_centering">{zero}<svg class="ltx_figure_panel" {box60}</span></div>"#,
          r#"</div>"#
        ),
        zero = zero,
        box40 = box40,
        box60 = box60
      ),
      format!(
        r#"{zero_block}<br class="ltx_break ltx_centering"><svg class="ltx_picture ltx_centering" {alone}"#
      ),
      format!(
        r#"{zero_block}<br class="ltx_break"><p class="ltx_p ltx_align_center">x<svg {alone}</p>"#
      ),
    ]);
  }

  /// A run is joined only where a `\par` leaves a mark (`ltx:p`, a float's body): in a `{center}`'s `ltx:para` or a
  /// minipage the pictures stay as before, and a labelled member's svg drops its centring, an empty member's span too.
  /// In an `ltx:p` a space or a newline between two pictures is TeX's interword glue: the pictures stay apart, the
  /// space between them (OD #1323).
  #[test]
  fn pictures_join_only_where_a_par_shows() {
    let html = html_of(
      "scope",
      include_str!("../../tools/perfect_kernel/repros/graphics-post/picture_line_par_scope.tex"),
    );
    let html = without_svg_ids(&html);
    let body =
      &html[html.find("Text above.</p>").unwrap() + 15..html.find(r#"<div id="p6""#).unwrap()];
    let body = regex::Regex::new(r"(?s)(<svg [^>]*)>.*?</svg>")
      .unwrap()
      .replace_all(body, "$1/>");
    // The white space between the pictures of `p5` is content: assert it before the layout white space goes.
    let spaced = body.find(r#"<div id="p5""#).unwrap();
    let spaced_end = spaced + body[spaced..].find("</div>").unwrap() + 6;
    let plain = r#"<svg style="font-size:10pt;--svg-text-size:10pt" fill="none" height="26.57" overflow="visible" stroke="none" version="1.1" viewBox="0 0 53.13 26.57" width="53.13"/>"#;
    assert_eq!(
      &body[spaced..spaced_end],
      format!(
        "<div id=\"p5\" class=\"ltx_para\">\n<p class=\"ltx_p\">Spaced {plain} {plain} and\n{plain}\n{plain} end.</p>\n</div>"
      )
    );
    let body = format!("{}{}", &body[..spaced], &body[spaced_end..]);
    let body = regex::Regex::new(r"(?s)<figcaption.*?</figcaption>")
      .unwrap()
      .replace_all(&body, "");
    let body = regex::Regex::new(r">\s+<")
      .unwrap()
      .replace_all(&body, "><");
    let svg = |attrs: &str, h: &str, w: &str| {
      format!(
        r#"<svg {attrs}fill="none" height="{h}" overflow="visible" stroke="none" version="1.1" width="{w}"/>"#
      )
    };
    let (a, z) = (
      svg(
        r#"style="font-size:10pt;--svg-text-size:10pt" "#,
        "26.57",
        "53.13",
      ),
      svg(
        r#"style="font-size:10pt;--svg-text-size:10pt;margin-right:-1.00px;margin-top:-1.00px;" "#,
        "1.00",
        "1.00",
      ),
    );
    // (an svg alone on its line, a stylesheet may scale it; one in a sized float states its share, 40/345pt)
    let alone = |attrs: &str| {
      svg(attrs, "26.57", "53.13").replace(" width=", " viewBox=\"0 0 53.13 26.57\" width=")
    };
    let ca = alone(r#"style="font-size:10pt;--svg-text-size:10pt" class="ltx_centering" "#);
    let shared = alone(
      r#"style="--ltx-panel-width:0.116;font-size:10pt;--svg-text-size:10pt" class="ltx_picture ltx_centering" "#,
    );
    // (a float's own drawing has the class, whether its line is known or not: FIGURE_MODEL.md section 3.3)
    let drawn = ca.replace("ltx_centering", "ltx_picture ltx_centering");
    let cz = svg(
      r#"style="font-size:10pt;--svg-text-size:10pt;margin-top:-1.00px;" class="ltx_centering" "#,
      "1.00",
      "1.00",
    );
    let mini = r#"<div class="ltx_block ltx_figure_panel ltx_minipage ltx_align_middle" style="--ltx-box-width:138.0pt;--ltx-panel-width:0.4;">"#;
    // (with an id left on it, its style stands after its own attributes)
    let labelled = svg(r#"id="S0.F3.pic2" "#, "26.57", "53.13").replace(
      " version",
      r#" style="font-size:10pt;--svg-text-size:10pt" version"#,
    );
    assert_eq!(body.trim(), [
      format!(r#"</div><div class="ltx_logical-block"><div id="p2" class="ltx_para">{ca}{ca}</div></div>"#),
      format!(r#"<div class="ltx_logical-block"><div id="p3" class="ltx_para">{cz}{ca}</div></div>"#),
      format!(
        r#"<figure id="S0.F1" class="ltx_figure"><div class="ltx_block ltx_minipage ltx_align_center ltx_align_middle" style="--ltx-box-width:138.0pt;">{cz}<div class="ltx_break"></div>{drawn}</div></figure>"#
      ),
      format!(
        r#"<figure id="S0.F2" class="ltx_figure ltx_panels_gallery" style="--ltx-panel-cols:2;--ltx-panel-line:1;--ltx-panel-column:34.5;--ltx-panel-fill:0.8;"><div class="ltx_flex_figure"><div class="ltx_flex_cell ltx_flex_size_2" style="--ltx-panel-width:0.4;">{mini}{shared}<div class="ltx_break"></div>{shared}</div></div><div class="ltx_flex_cell ltx_flex_size_2" style="--ltx-panel-width:0.4;">{mini}{shared}<div class="ltx_break"></div>{shared}</div></div></div></figure>"#
      ),
      format!(
        r#"<div id="p4" class="ltx_para"><p class="ltx_p">In text <span class="ltx_picture_line">{a}{z}{a}</span> end.</p></div>"#
      ),
      format!(
        r#"<figure id="S0.F3" class="ltx_figure"><span class="ltx_picture_line ltx_centering">{z}<span class="ltx_inline-block">{labelled}</span></span></figure>"#
      ),
      format!(
        r#"<figure id="S0.F4" class="ltx_figure"><span class="ltx_picture_line ltx_centering"><span id="S0.F4.pic1" class="ltx_picture" style="--ltx-box-width:0.0pt;--ltx-box-height:0.0pt;"></span>{a}</span></figure>"#
      ),
    ]
    .concat());
  }

  /// Thousands of adjacent pictures are one line, gathered without recursion: one call per picture had libxslt abort
  /// the whole HTML ("potential infinite template recursion"; OD #1323).
  #[test]
  fn a_run_of_thousands_of_pictures_is_one_line() {
    let html = html_of(
      "run",
      include_str!("../../tools/perfect_kernel/repros/graphics-post/picture_line_long_run.tex"),
    );
    let picture = regex::Regex::new(
      r#"<span id="p1\.pic\d+" class="ltx_picture" style="--ltx-box-width:2\.0pt;--ltx-box-height:2\.0pt;"></span>\s*"#,
    )
    .unwrap();
    let open = r#"<p class="ltx_p">Text: <span class="ltx_picture_line">"#;
    let start = html.find(open).expect("one line") + open.len();
    let line = &html[start
      ..start
        + html[start..]
          .find("</span> end.</p>")
          .expect("the line's end")];
    assert_eq!(picture.find_iter(line).count(), 3000);
    assert_eq!(picture.replace_all(line, ""), "");
    assert_eq!(html.matches("ltx_picture_line").count(), 1);
  }
}

mod fontawesome_standin {
  //! FontAwesome icons in HTML (OXIDIZED_DESIGN_DIVERGENCES #1249, DG 2026-12-05): an icon with a Unicode twin is
  //! `ltx_standin`, its twin moved to `data-standin` for LaTeXML.css's zero-specificity `::before`, and the page links
  //! the Font Awesome stylesheet its binding requires (`RequireResource`, an absolute URL, never read) once, on every
  //! split page, also under `--nodefaultresources` (DG ruling 2026-12-05; Perl Post/XSLT.pm:63-65 drops it) and in
  //! the ar5iv profile, whose ar5iv.sty rewrite keeps it (ar5iv.sty.ltxml:27-35), where a remote resource the
  //! document requires goes (DG ruling 2026-12-05). Only checkable end-to-end: the split and the XSLT run after Core
  //! XML.

  use std::{path::Path, process::Command};

  const DOC: &str = "\\documentclass{article}\n\\usepackage{fontawesome5,xcolor}\n\\begin{document}\n\
                     \\section{One}\nNo icon here.\n\\section{Two}\n\\textcolor{red}{\\faHeart} and \
                     \\faStar[regular].\n\\section{Three}\n\\faGithub{} and \\faStar.\n\\end{document}\n";
  const FA5_CSS: &str = "https://cdnjs.cloudflare.com/ajax/libs/font-awesome/5.9.0/css/all.min.css";
  const LINK: &str = "<link rel=\"stylesheet\" \
                      href=\"https://cdnjs.cloudflare.com/ajax/libs/font-awesome/5.9.0/css/all.min.css\" \
                      type=\"text/css\">";

  /// Converts `tex` in a fresh directory with `args`; the stderr and the directory.
  fn convert(tex: &str, args: &[&str]) -> (String, tempfile::TempDir) {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("index.tex"), tex).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .arg("index.tex")
      .args(args)
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let log = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{log}");
    (log, work)
  }

  fn read(dir: &Path, page: &str) -> String {
    std::fs::read_to_string(dir.join(page)).unwrap_or_else(|e| panic!("read {page}: {e}"))
  }

  fn lines<'a>(log: &'a str, class: &str) -> Vec<&'a str> {
    log.lines().filter(|l| l.starts_with(class)).collect()
  }

  /// The default HTML: each icon one span, the twin an attribute (none for a brand, which has no twin), the classes the
  /// web font's (`fas`, `far` for the regular star, `fab` for the brand), the colour and name kept; the link once.
  #[test]
  fn a_stand_in_yields_to_the_linked_font_awesome() {
    let (log, dir) = convert(DOC, &["--format=html5", "--dest=index.html"]);
    assert_eq!(lines(&log, "Error:"), Vec::<&str>::new(), "{log}");
    assert_eq!(
      lines(&log, "Warning:"),
      [
        "Warning:missing_feature:fontawesome No Unicode stand-in for the icon(s): github; each shows only where the \
         Font Awesome stylesheet loads"
      ],
      "{log}"
    );
    let html = read(dir.path(), "index.html");
    for span in [
      "<span class=\"ltx_text fas fa-heart ltx_standin\" style=\"--ltx-fg-color:#FF0000;\" aria-label=\"heart\" \
       role=\"img\" data-standin=\"\u{2665}\u{FE0E}\"></span>",
      "<span class=\"ltx_text far fa-star ltx_standin\" aria-label=\"star\" role=\"img\" \
       data-standin=\"\u{2606}\"></span>",
      "<span class=\"ltx_text fab fa-github\" aria-label=\"github\" role=\"img\"></span>",
      "<span class=\"ltx_text fas fa-star ltx_standin\" aria-label=\"star\" role=\"img\" \
       data-standin=\"\u{2605}\"></span>",
    ] {
      assert_eq!(html.matches(span).count(), 1, "{span}\n{html}");
    }
    assert_eq!(
      stylesheets(&html),
      ["LaTeXML.css", "ltx-article.css", FA5_CSS],
      "{html}"
    );
    let css = read(dir.path(), "LaTeXML.css");
    assert!(
      css.contains(":where(.ltx_standin)::before { content: attr(data-standin); }"),
      "{css}"
    );
  }

  /// `--splitat=section`: every page, those holding an icon among them, links the stylesheet once.
  #[test]
  fn every_split_page_links_font_awesome_once() {
    let (log, dir) = convert(DOC, &[
      "--format=html5",
      "--splitat=section",
      "--dest=index.html",
    ]);
    for (page, icons) in [
      ("index.html", 0),
      ("S1.html", 0),
      ("S2.html", 2),
      ("S3.html", 2),
    ] {
      let html = read(dir.path(), page);
      assert_eq!(
        (
          html.matches(LINK).count(),
          html.matches("role=\"img\"").count()
        ),
        (1, icons),
        "{page}\n{log}\n{html}"
      );
    }
  }

  /// Every `<link rel="stylesheet" href=…>` target of a page, in order.
  fn stylesheets(html: &str) -> Vec<&str> {
    html
      .split("<link rel=\"stylesheet\" href=\"")
      .skip(1)
      .filter_map(|link| link.split('"').next())
      .collect()
  }

  /// The one Warning `DOC` gives: `\faGithub` has no twin.
  const GITHUB_WARNING: &str = "Warning:missing_feature:fontawesome No Unicode stand-in for the icon(s): github; each \
                                shows only where the Font Awesome stylesheet loads";

  /// `--nodefaultresources` drops the local resources and keeps the remote link a binding required (DG rulings
  /// 2026-12-05, a divergence from Perl Post/XSLT.pm:63-65, which drops every one); the twins stay attributes.
  #[test]
  fn nodefaultresources_keeps_the_remote_link() {
    let (log, dir) = convert(DOC, &[
      "--format=html5",
      "--nodefaultresources",
      "--dest=index.html",
    ]);
    assert_eq!(
      (lines(&log, "Error:"), lines(&log, "Warning:")),
      (vec![], vec![GITHUB_WARNING]),
      "{log}"
    );
    let html = read(dir.path(), "index.html");
    assert_eq!(
      (stylesheets(&html), html.matches("data-standin=").count()),
      (vec![FA5_CSS], 3),
      "{log}\n{html}"
    );
  }

  /// The ar5iv profile (cortex_worker.rs's `ar5iv.sty` preload without default resources, a stylesheet of its own):
  /// ar5iv.sty's rewrite (ar5iv.sty.ltxml:27-35) keeps the remote resource and the ruling keeps it through
  /// post-processing, so the page links its own stylesheet and Font Awesome's, each once.
  #[test]
  fn the_ar5iv_profile_links_its_stylesheet_and_font_awesome() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("ar5iv.css"), ".ltx_page_main{}\n").unwrap();
    std::fs::write(work.path().join("index.tex"), DOC).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "index.tex",
        "--preload=ar5iv.sty",
        "--format=html5",
        "--css=ar5iv.css",
        "--nodefaultresources",
        "--dest=out/index.html",
      ])
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let log = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
      (lines(&log, "Error:"), lines(&log, "Warning:")),
      (vec![], vec![GITHUB_WARNING]),
      "{log}"
    );
    let html = read(work.path(), "out/index.html");
    assert_eq!(stylesheets(&html), [FA5_CSS, "ar5iv.css"], "{log}\n{html}");
  }

  /// A remote resource the document requires (`\lxRequireResource`, latexml.sty.ltxml:244-248; the source is
  /// untrusted) is linked as Perl links it by default, and dropped with the default resources, as in the ar5iv
  /// profile, where only the style sheet a binding required stays (DG ruling 2026-12-05; review probe `js.tex`).
  #[test]
  fn a_documents_remote_resources_go_with_the_default_ones() {
    const TEX: &str = "\\documentclass{article}\n\\usepackage{latexml,fontawesome5}\n\\begin{document}\n\
                       \\lxRequireResource[type=text/javascript]{https://evil.example/x.js}\n\
                       \\lxRequireResource{https://evil.example/y.css}\nHello \\faStar.\n\\end{document}\n";
    let (log, dir) = convert(TEX, &["--format=html5", "--dest=index.html"]);
    assert_eq!(
      (lines(&log, "Error:"), lines(&log, "Warning:")),
      (vec![], vec![]),
      "{log}"
    );
    let html = read(dir.path(), "index.html");
    assert_eq!(
      (
        stylesheets(&html),
        html
          .matches("<script src=\"https://evil.example/x.js\">")
          .count()
      ),
      (
        vec![
          "LaTeXML.css",
          "ltx-article.css",
          FA5_CSS,
          "https://evil.example/y.css"
        ],
        1
      ),
      "{html}"
    );
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("ar5iv.css"), ".ltx_page_main{}\n").unwrap();
    std::fs::write(work.path().join("index.tex"), TEX).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "index.tex",
        "--preload=ar5iv.sty",
        "--format=html5",
        "--css=ar5iv.css",
        "--nodefaultresources",
        "--dest=out/index.html",
      ])
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let log = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
      (lines(&log, "Error:"), lines(&log, "Warning:")),
      (vec![], vec![]),
      "{log}"
    );
    let html = read(work.path(), "out/index.html");
    assert_eq!(
      (
        stylesheets(&html),
        html.matches("<script").count(),
        html.matches("evil.example").count()
      ),
      (vec![FA5_CSS, "ar5iv.css"], 0, 0),
      "{html}"
    );
  }

  /// An icon alone in `\emph` or `\href` collapses into it (Perl Document.pm:1265-1287 `autoCollapseChildren`), so
  /// the stand-in is the `em` or `a`: its twin is the attribute, not a second glyph beside Font Awesome's, for
  /// fontawesome5 and fontawesome (FA4) alike (OD #1249).
  #[test]
  fn a_stand_in_collapsed_into_its_parent_yields_too() {
    for (package, star, envelope) in [
      ("fontawesome5", "fa-star fas", "fa-envelope fas"),
      ("fontawesome", "fa fa-star", "fa fa-envelope"),
    ] {
      let tex = format!(
        "\\documentclass{{article}}\n\\usepackage{{hyperref,{package}}}\n\\begin{{document}}\n\
         \\emph{{\\faStar}} and \\href{{http://x.org}}{{\\faEnvelope}}.\n\\end{{document}}\n"
      );
      let (log, dir) = convert(&tex, &["--format=html5", "--dest=index.html"]);
      assert_eq!(
        (lines(&log, "Error:"), lines(&log, "Warning:")),
        (vec![], vec![]),
        "{log}"
      );
      let html = read(dir.path(), "index.html");
      let para = format!(
        "<p class=\"ltx_p\"><em class=\"ltx_emph {star} ltx_standin ltx_font_italic\" aria-label=\"star\" \
         role=\"img\" data-standin=\"\u{2605}\"></em> and <a href=\"http://x.org\" title=\"\" \
         class=\"ltx_ref {envelope} ltx_href ltx_standin\" aria-label=\"envelope\" role=\"img\" \
         data-standin=\"\u{2709}\u{FE0E}\"></a>.</p>"
      );
      assert_eq!(html.matches(&para).count(), 1, "{package}: {para}\n{html}");
    }
  }

  /// An icon in math is an `XMText` holding its twin: the `mtext` takes the twin as its attribute, with no text,
  /// which LaTeXML.css draws only where Font Awesome does not (OD #1249, FAMATH; `::before` renders on `mtext` in
  /// Firefox and Chrome). A wrapper the icon's box became (`\boxed`'s `menclose`, `\mathrlap`'s `mpadded`) stays
  /// whole, its class on the token inside, not on the frame beside the glyph (OD #1249); in `mphantom` it
  /// stays hidden.
  #[test]
  fn a_stand_in_in_math_is_an_empty_mtext() {
    const TEX: &str = "\\documentclass{article}\n\\usepackage{mathtools,fontawesome5}\n\\begin{document}\n\
                       Math $x\\faStar y$ and $x^{\\faCheck}$.\n\n\
                       Wrapped $\\boxed{\\faStar}$ $\\mathrlap{\\faStar}$ $a\\phantom{\\faStar}b$.\n\\end{document}\n";
    let (log, dir) = convert(TEX, &["--format=html5", "--dest=index.html"]);
    assert_eq!(
      (lines(&log, "Error:"), lines(&log, "Warning:")),
      (vec![], vec![]),
      "{log}"
    );
    let html = read(dir.path(), "index.html");
    let star = "<mtext class=\"ltx_mathvariant_italic fas fa-star ltx_standin\" data-standin=\"\u{2605}\"></mtext>";
    for mtext in [
      format!("<mo>\u{2062}</mo>{star}<mo>\u{2062}</mo>"),
      "<msup><mi>x</mi><mtext class=\"ltx_mathvariant_italic fas fa-check ltx_standin\" \
       data-standin=\"\u{2713}\"></mtext></msup>"
        .to_string(),
      format!("display=\"inline\"><menclose notation=\"box\">{star}</menclose></math>"),
      format!(
        "display=\"inline\"><mpadded style=\"width:0pt;\" width=\"0pt\">{star}</mpadded></math>"
      ),
      format!("<mrow><mi>a</mi><mphantom>{star}</mphantom></mrow>"),
    ] {
      assert_eq!(html.matches(&mtext).count(), 1, "{mtext}\n{html}");
    }
  }

  /// The html5 pre-pass (xslt.rs `standin_to_attribute`) takes a stand-in's own text, by its class token: words beside
  /// an icon stay text (OD #1249), and a class that merely contains `ltx_standin` is no stand-in
  /// (`\DeclareUrlCommand\standinurl` makes `ltx_standinurl`).
  #[test]
  fn a_stand_in_gives_only_its_own_text() {
    const TEX: &str = "\\documentclass{article}\n\\usepackage{hyperref,url,fontawesome5}\n\
                       \\DeclareUrlCommand\\standinurl{\\urlstyle{tt}}\n\\begin{document}\n\
                       R1 \\emph{see \\faStar here} and \\href{http://x.org}{Mail \\faEnvelope} and \
                       \\textbf{A\\faStar B}.\n\nR2 U \\standinurl{http://example.org/path} end.\n\\end{document}\n";
    let (log, dir) = convert(TEX, &["--format=html5", "--dest=index.html"]);
    assert_eq!(
      (lines(&log, "Error:"), lines(&log, "Warning:")),
      (vec![], vec![]),
      "{log}"
    );
    let html = read(dir.path(), "index.html");
    let star = "<span class=\"ltx_text fas fa-star ltx_standin\" aria-label=\"star\" role=\"img\" \
                data-standin=\"\u{2605}\"></span>";
    for para in [
      format!(
        "<p class=\"ltx_p\">R1 <em class=\"ltx_emph ltx_font_italic\">see {star}here</em> and <a \
         href=\"http://x.org\" title=\"\" class=\"ltx_ref ltx_href\">Mail <span class=\"ltx_text fas fa-envelope \
         ltx_standin\" aria-label=\"envelope\" role=\"img\" data-standin=\"\u{2709}\u{FE0E}\"></span></a> and <span \
         class=\"ltx_text ltx_font_bold\">A{star}B</span>.</p>"
      ),
      "<p class=\"ltx_p\">R2 U <span class=\"ltx_ref ltx_nolink ltx_standinurl ltx_font_typewriter \
       ltx_ref_self\">http://example.org/path</span> end.</p>"
        .to_string(),
    ] {
      assert_eq!(html.matches(&para).count(), 1, "{para}\n{html}");
    }
  }

  /// `\phantom{\faStar}` and `\hphantom{\faStar}`: the icon collapses into the phantom, whose outer span then
  /// carries the classes Font Awesome draws on, so that span is hidden too, as pdflatex leaves the box blank (OD
  /// #1249).
  #[test]
  fn a_phantom_stand_in_stays_invisible() {
    const TEX: &str = "\\documentclass{article}\n\\usepackage{fontawesome5}\n\\begin{document}\n\
                       A[\\phantom{\\faStar}]B[\\hphantom{\\faStar}]C\n\\end{document}\n";
    let (log, dir) = convert(TEX, &["--format=html5", "--dest=index.html"]);
    assert_eq!(
      (lines(&log, "Error:"), lines(&log, "Warning:")),
      (vec![], vec![]),
      "{log}"
    );
    let html = read(dir.path(), "index.html");
    let phantom = "<span class=\"ltx_text fa-star fas ltx_phantom ltx_standin\" style=\"visibility:hidden\" \
                   aria-label=\"star\" role=\"img\" data-standin=\"\u{2605}\"><span \
                   style=\"visibility:hidden\"></span></span>";
    assert_eq!(
      html
        .matches(&format!("<p class=\"ltx_p\">A[{phantom}]B[{phantom}]C</p>"))
        .count(),
      1,
      "{html}"
    );
  }

  /// EPUB 3.3 allows a remote resource only for audio, video and fonts (epubcheck RSC-006): the package links no
  /// remote style sheet, and an icon keeps its twin as text, which no style sheet draws over, in math too
  /// (OD #1249).
  #[test]
  fn an_epub_links_no_remote_stylesheet_and_keeps_the_twin() {
    let tex = DOC.replace("\\end{document}", "Math $x\\faStar y$.\n\\end{document}");
    let (log, dir) = convert(&tex, &["--dest=index.epub"]);
    assert_eq!(
      (lines(&log, "Error:"), lines(&log, "Warning:")),
      (vec![], vec![GITHUB_WARNING]),
      "{log}"
    );
    let file = std::fs::File::open(dir.path().join("index.epub")).expect("the package");
    let mut archive = zip::ZipArchive::new(file).expect("a zip container");
    let mut page = String::new();
    std::io::Read::read_to_string(
      &mut archive.by_name("OPS/index.xhtml").expect("OPS/index.xhtml"),
      &mut page,
    )
    .unwrap();
    assert_eq!(
      (
        stylesheets(&page),
        page.matches("data-standin").count(),
        page
          .matches(
            "<span class=\"ltx_text fas fa-star ltx_standin\" aria-label=\"star\" role=\"img\">\u{2605}</span>"
          )
          .count(),
        page
          .matches("<mtext class=\"ltx_mathvariant_italic fas fa-star ltx_standin\">\u{2605}</mtext>")
          .count()
      ),
      (vec!["LaTeXML.css", "ltx-article.css"], 0, 1, 1),
      "{page}"
    );
  }

  /// XHTML 1.1 keeps a stand-in's twin as text (the html5 pre-pass only): it links no style sheet a binding requires,
  /// so the icon shows once, its twin, online and off (OD #1249; FASTANDINLEGACY).
  #[test]
  fn an_xhtml_page_links_no_binding_stylesheet_and_keeps_the_twin() {
    let (log, dir) = convert(DOC, &["--format=xhtml", "--dest=index.xhtml"]);
    assert_eq!(
      (lines(&log, "Error:"), lines(&log, "Warning:")),
      (vec![], vec![GITHUB_WARNING]),
      "{log}"
    );
    let page = read(dir.path(), "index.xhtml");
    assert_eq!(
      (
        stylesheets(&page),
        page.matches("data-standin").count(),
        page
          .matches(
            "class=\"ltx_text fas fa-star ltx_standin\" aria:label=\"star\" aria:role=\"img\">\u{2605}</span>"
          )
          .count()
      ),
      (vec!["LaTeXML.css", "ltx-article.css"], 0, 1),
      "{page}"
    );
  }

  /// `\lxRequireResource` (latexml.sty.ltxml:244-248): an inline `content=` style sheet reaches the XML and the HTML
  /// head; an option `RequireResource` does not take is Perl's CheckOptions Error, and the resource is still linked.
  #[test]
  fn an_inline_resource_round_trips_and_an_unknown_option_errs() {
    const TEX: &str = "\\documentclass{article}\n\\usepackage{latexml}\n\
                       \\lxRequireResource[type=text/css,content={.ltx_p{color:green}}]{}\n\
                       \\lxRequireResource[type=text/css,bogus=1]{https://example.org/x.css}\n\
                       \\begin{document}\nText.\n\\end{document}\n";
    let (log, dir) = convert(TEX, &["--format=xml", "--dest=index.xml"]);
    assert_eq!(
      lines(&log, "Error:"),
      ["Error:misdefined:RequireResource RequireResource does not accept options:bogus"],
      "{log}"
    );
    let xml = read(dir.path(), "index.xml");
    for resource in [
      "<resource type=\"text/css\">.ltx_p{color:green}</resource>",
      "<resource src=\"https://example.org/x.css\" type=\"text/css\"/>",
    ] {
      assert_eq!(xml.matches(resource).count(), 1, "{resource}\n{xml}");
    }
    let (_, dir) = convert(TEX, &["--format=html5", "--dest=index.html"]);
    let html = read(dir.path(), "index.html");
    for head in [
      "<style type=\"text/css\">.ltx_p{color:green}</style>",
      "<link rel=\"stylesheet\" href=\"https://example.org/x.css\" type=\"text/css\">",
    ] {
      assert_eq!(html.matches(head).count(), 1, "{head}\n{html}");
    }
  }
}

mod anchor_in_a_link {
  //! A `\hypertarget` inside a link — copied into a TOC, list-of-figures or `\nameref` entry, or written in a
  //! `\hyperlink`, a `\glslink` or an `\email` — is a `<span>`, never an `<a>` in an `<a>` (a browser ends the outer
  //! link at the inner one), and keeps its `id` where it is the destination; one around a link is a point before it,
  //! hyperref's default (OXIDIZED_DESIGN_DIVERGENCES #1245). Repros cross-references/anchor_in_a_link_is_a_span,
  //! anchor_holding_a_link_is_a_point, anchor_holding_a_link_keeps_its_font, anchor_in_a_contact_is_a_span (pdflatex
  //! 0 errors).
  use std::{collections::HashSet, path::Path, process::Command};

  const TEX: &str = include_str!(
    "../../tools/perfect_kernel/repros/cross-references/anchor_in_a_link_is_a_span.tex"
  );

  /// Convert the repro in a fresh directory with `args`; 0 errors and 0 warnings.
  fn convert(args: &[&str]) -> tempfile::TempDir { convert_tex(TEX, args) }

  /// Convert `tex` in a fresh directory with `args`; 0 errors and 0 warnings.
  fn convert_tex(tex: &str, args: &[&str]) -> tempfile::TempDir {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("a.tex"), tex).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .arg("a.tex")
      .args(args)
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
      out.status.success(),
      "status {:?}:\n{stderr}",
      out.status.code()
    );
    let diagnostic = regex::Regex::new(r"(?m)^(Error|Fatal|Warning):").unwrap();
    assert!(!diagnostic.is_match(&stderr), "{stderr}");
    work
  }

  fn page(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
  }

  /// The deepest nesting of `<a …>` elements in `html`: 1 when no link holds another.
  fn a_depth(html: &str) -> usize {
    let tag = regex::Regex::new(r"<a[ >]|</a>").unwrap();
    let (mut depth, mut max) = (0usize, 0usize);
    for m in tag.find_iter(html) {
      if m.as_str() == "</a>" {
        depth = depth.saturating_sub(1);
      } else {
        depth += 1;
        max = max.max(depth);
      }
    }
    max
  }

  /// No `id` occurs twice on the page.
  fn assert_unique_ids(html: &str) {
    let id = regex::Regex::new(r#" id="([^"]*)""#).unwrap();
    let mut seen = HashSet::new();
    for capture in id.captures_iter(html) {
      assert!(
        seen.insert(capture[1].to_string()),
        "id {} twice\n{html}",
        &capture[1]
      );
    }
  }

  fn assert_has(html: &str, fragments: &[&str]) {
    for fragment in fragments {
      assert!(html.contains(fragment), "missing {fragment}\n{html}");
    }
  }

  #[test]
  fn anchor_in_a_link_is_a_span_keeping_its_id() {
    let dir = convert(&["--dest", "a.html"]);
    let html = page(dir.path(), "a.html");
    assert_eq!(a_depth(&html), 1, "{html}");
    assert_unique_ids(&html);
    assert_has(&html, &[
      // the TOC and list-of-figures entries' copies: no id
      r##"<a href="#S1" title="" class="ltx_ref"><span class="ltx_text ltx_ref_title"><span class="ltx_tag ltx_tag_ref">1 </span>Intro <span class="ltx_anchor">Sec target</span> tail</span></a>"##,
      r##"<a href="#S1.F1" title="Figure 1" class="ltx_ref"><span class="ltx_text ltx_ref_title"><span class="ltx_tag ltx_tag_ref">1 </span>Cap <span class="ltx_anchor">Tgt</span> end</span></a>"##,
      // the \nameref copy
      r##"<a href="#S1.F1" title="Figure 1" class="ltx_ref ltx_refmacro_nameref"><span class="ltx_text ltx_ref_title">Cap <span class="ltx_anchor">Tgt</span> end</span></a>"##,
      // a destination in a link keeps its id; one around a link is a point before it
      r##"<a href="#t1" title="plain ‣ 2 Other" class="ltx_ref">link <span id="in1" class="ltx_anchor">inner</span> tail</a>"##,
      r##"<a name="out2" id="out2" class="ltx_anchor"></a>see <a href="#S1.F1" title="Figure 1 ‣ 1 Intro Sec target tail" class="ltx_ref"><span class="ltx_text ltx_ref_tag">1</span></a> done;"##,
      r##"<a name="o3" id="o3" class="ltx_anchor"></a>outer <a name="i3" id="i3" class="ltx_anchor">nested</a> rest."##,
      // anchors outside links are unchanged
      r##"Intro <a name="s" id="s" class="ltx_anchor">Sec target</a> tail</h2>"##,
      r##"Body <a name="b" id="b" class="ltx_anchor">body target</a>;"##,
      r##"Cap <a name="tg" id="tg" class="ltx_anchor">Tgt</a> end</figcaption>"##,
      r##"<a name="t1" id="t1" class="ltx_anchor">plain</a>"##,
    ]);
  }

  /// Split pages: the copies on other pages carry no id, and the links from another page reach the destinations
  /// written inside a link.
  #[test]
  fn split_pages_link_to_an_anchor_in_a_link() {
    let dir = convert(&["--splitat=section", "--dest", "index.html"]);
    let (index, s1, s2) = (
      page(dir.path(), "index.html"),
      page(dir.path(), "S1.html"),
      page(dir.path(), "S2.html"),
    );
    for html in [&index, &s1, &s2] {
      assert_eq!(a_depth(html), 1, "{html}");
      assert_unique_ids(html);
    }
    assert_has(&index, &[
      r##"<a href="S1.html" title="" class="ltx_ref"><span class="ltx_text ltx_ref_title"><span class="ltx_tag ltx_tag_ref">1 </span>Intro <span class="ltx_anchor">Sec target</span> tail</span></a>"##,
      r##"<a href="S1.html#F1" title="Figure 1" class="ltx_ref"><span class="ltx_text ltx_ref_title"><span class="ltx_tag ltx_tag_ref">1 </span>Cap <span class="ltx_anchor">Tgt</span> end</span></a>"##,
    ]);
    assert_has(&s1, &[
      r##"Intro <a name="s" id="s" class="ltx_anchor">Sec target</a> tail</h1>"##,
      r##"<a href="S2.html#t1" title="plain ‣ 2 Other" class="ltx_ref">link <span id="in1" class="ltx_anchor">inner</span> tail</a>"##,
      r##"<a name="out2" id="out2" class="ltx_anchor"></a>see <a href="#F1" title="Figure 1 ‣ 1 Intro Sec target tail" class="ltx_ref"><span class="ltx_text ltx_ref_tag">1</span></a> done;"##,
      r##"<a name="o3" id="o3" class="ltx_anchor"></a>outer <a name="i3" id="i3" class="ltx_anchor">nested</a> rest."##,
    ]);
    assert_has(&s2, &[
      r##"<a href="S1.html#s" title="Sec target ‣ 1 Intro Sec target tail" class="ltx_ref">gosec</a>"##,
      r##"<a href="S1.html#in1" title="inner ‣ 1 Intro Sec target tail" class="ltx_ref">goin</a>"##,
      r##"<a href="S1.html#out2" title="1 Intro Sec target tail" class="ltx_ref">goout</a>"##,
      r##"<a href="S1.html#i3" title="nested ‣ 1 Intro Sec target tail" class="ltx_ref">goi3</a>"##,
    ]);
  }

  /// A `\hypertarget` whose text holds a `\ref`, `\gls` or `\cite` — in running text, or in vertical mode where
  /// the walk lands it on a section title's `\ref` — is an empty anchor before that text (hyperref_sty.rs
  /// `point_before_links`); one in a `\glslink` is a span (the XSLT's `ltx:glossaryref//ltx:anchor`).
  #[test]
  fn anchor_holding_a_link_is_a_point() {
    let dir = convert_tex(
      include_str!(
        "../../tools/perfect_kernel/repros/cross-references/anchor_holding_a_link_is_a_point.tex"
      ),
      &["--dest", "a.html"],
    );
    let html = page(dir.path(), "a.html");
    assert_eq!(a_depth(&html), 1, "{html}");
    assert_unique_ids(&html);
    assert_has(&html, &[
      r##"<p class="ltx_p">A <a name="x" id="x" class="ltx_anchor"></a><a href="#S1" title="1 One" class="ltx_ref"><span class="ltx_text ltx_ref_tag">1</span></a> B. See <a name="g" id="g" class="ltx_anchor"></a>the <a href="#glo.main.term"><span title="a term" class="ltx_glossaryref">term</span></a> here; <a name="c" id="c" class="ltx_anchor"></a>see <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bib1" title="" class="ltx_ref">1</a>]</cite> too."##,
      r##"See <a href="#glo.main.term"><span title="a term" class="ltx_glossaryref">the <span id="w" class="ltx_anchor">word</span></span></a>."##,
      r##"<h2 class="ltx_title ltx_title_section"><span class="ltx_tag ltx_tag_section">2 </span>See <a name="sx" id="sx" class="ltx_anchor"></a><a href="#S1" title="1 One" class="ltx_ref"><span class="ltx_text ltx_ref_tag">1</span></a></h2>"##,
    ]);
  }

  /// The moved text of an anchor holding a link keeps the font or colour switched on before the `\hypertarget`
  /// (the anchor's `_font`): an `ltx:text` around it where the paragraph is in another font, none where it is in
  /// the same one or where the anchor held math alone (hyperref_sty.rs `point_before_links`).
  #[test]
  fn anchor_holding_a_link_keeps_its_font() {
    let dir = convert_tex(
      include_str!(
        "../../tools/perfect_kernel/repros/cross-references/anchor_holding_a_link_keeps_its_font.tex"
      ),
      &["--dest", "a.html"],
    );
    let html = page(dir.path(), "a.html");
    assert_eq!(a_depth(&html), 1, "{html}");
    assert_unique_ids(&html);
    let link = r##"<a href="#S1" title="1 One" class="ltx_ref"><span class="ltx_text ltx_ref_tag">1</span></a>"##;
    let point = |id: &str| format!(r#"<a name="{id}" id="{id}" class="ltx_anchor"></a>"#);
    let styled =
      |id: &str, span: &str, words: &str| format!("{}{span}{words} {link}</span>", point(id));
    assert_has(&html, &[
      &format!(
        "A {} B.\n",
        styled("b1", r#"<span class="ltx_text ltx_font_bold">"#, "bold see")
      ),
      &format!(
        "C {} D.\n",
        styled("i1", r#"<span class="ltx_text ltx_font_italic">"#, "it see")
      ),
      &format!(
        "E {} F.\n",
        styled(
          "r1",
          r#"<span class="ltx_text" style="--ltx-fg-color:#FF0000;">"#,
          "red see"
        )
      ),
      &format!(
        "G {} H.\n",
        styled(
          "t1",
          r#"<span class="ltx_text" style="--ltx-fg-color:#0000FF;">"#,
          "blue see"
        )
      ),
      &format!(
        "I {} J.\n",
        styled(
          "l1",
          r#"<span class="ltx_text" style="font-size:120%;--ltx-font-scale:1.2;">"#,
          "large see"
        )
      ),
      &format!("K {}plain see {link} L.\n", point("n1")),
      &format!(r#"M {}<math id="m1.m1" class="ltx_Math" "#, point("m1")),
    ]);
  }

  /// amsart's `\email`/`\urladdr` contact is an `<a href>`: a `\hypertarget` in it is a span (the XSLT's
  /// `ltx:contact//ltx:anchor`). Its ids `ma`/`ua` are note CONTACTANCHORID.
  #[test]
  fn anchor_in_a_contact_is_a_span() {
    let dir = convert_tex(
      include_str!(
        "../../tools/perfect_kernel/repros/cross-references/anchor_in_a_contact_is_a_span.tex"
      ),
      &["--dest", "a.html"],
    );
    let html = page(dir.path(), "a.html");
    assert_eq!(a_depth(&html), 1, "{html}");
    assert_unique_ids(&html);
    assert_has(&html, &[
      r##"<a href="mailto:a@b.org"><span id="ma" class="ltx_anchor"><span class="ltx_text ltx_font_typewriter">a@b.org</span></span></a>"##,
      r##"<a href="https://b.org"><span id="ua" class="ltx_anchor"><span class="ltx_text ltx_font_typewriter">https://b.org</span></span></a>"##,
    ]);
  }
}

mod html_validity {
  //! Markup the stylesheets wrote that HTML does not allow, each Perl's own (OXIDIZED_DESIGN_DIVERGENCES: the entry
  //! "HTML validity of the stylesheets' output"): `colspan="NaN"`, an empty `tbody`, `rowspan`/`colspan` on a span
  //! cell, a `math` without `ltx_Math`, `href` on `abbr`/`span`, a link around a link, a class token twice. Each
  //! input: pdflatex 0 errors.
  use std::process::Command;

  /// The HTML of `tex`, converted with 0 errors and 0 warnings.
  fn html_of(tex: &str) -> String { converted("a.tex", tex, "a.html") }

  /// `source` (a TeX document, or LaTeXML XML to post-process) written as `input` and converted to `dest`, with 0
  /// errors and 0 warnings.
  fn converted(input: &str, source: &str, dest: &str) -> String {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join(input), source).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([input, "--dest", dest])
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
      out.status.success(),
      "status {:?}:\n{stderr}",
      out.status.code()
    );
    let count = |kind: &str| stderr.lines().filter(|line| line.starts_with(kind)).count();
    assert_eq!(
      (count("Error:"), count("Fatal:"), count("Warning:")),
      (0, 0, 0),
      "{stderr}"
    );
    std::fs::read_to_string(work.path().join(dest)).expect("read output")
  }

  /// The first group of each match of `pattern` in `text`, in order.
  fn captured(text: &str, pattern: &str) -> Vec<String> {
    let pattern = regex::Regex::new(pattern).unwrap();
    pattern
      .captures_iter(text)
      .map(|c| c[1].to_string())
      .collect()
  }

  /// Every `xml:id` of an equation or equation group in `xml` is an `id` of `html`, and every link of `html` into
  /// the page has its target there. Returns the ids of the XML's equations and groups.
  fn assert_ids_reach_the_page(xml: &str, html: &str) -> Vec<String> {
    let page_ids = captured(html, r#"<[^>]* id="([^"]*)""#);
    let equation_ids = captured(xml, r#"<equation(?:group)?\b[^>]*\bxml:id="([^"]*)""#);
    let links = captured(html, r##"href="#([^"]*)""##);
    for wanted in equation_ids.iter().chain(&links) {
      assert!(
        page_ids.contains(wanted),
        "no id {wanted} on the page\n{html}"
      );
    }
    equation_ids
  }

  /// Every match of `pattern` in `html`, in order.
  fn all(html: &str, pattern: &str) -> Vec<String> {
    regex::Regex::new(pattern)
      .unwrap()
      .find_iter(html)
      .map(|m| m.as_str().to_string())
      .collect()
  }

  /// The columns of a group's table are a number: 0 equation columns for a group holding text alone (its row spans
  /// the 3 padding and number columns; witness 1902.04813), and counted through groups nested three deep (the two id
  /// rows span the align's 2 + 3). Perl wrote `colspan="NaN"` for both.
  #[test]
  fn a_group_table_s_colspan_is_a_number() {
    let html = html_of(
      "\\documentclass{article}\n\\usepackage{amsmath}\n\\begin{document}\n\\begin{subequations}\n\
       For any coupling $c$,\n\\begin{itemize}\\item the first \\begin{equation} a = b \\end{equation}\\end{itemize}\n\
       \\end{subequations}\n\\begin{subequations}\\begin{subequations}\n\
       \\begin{align} a &= b \\\\ c &= d \\end{align}\n\\end{subequations}\\end{subequations}\n\\end{document}\n",
    );
    assert_eq!(all(&html, r#"<td[^>]* colspan="[^"]*">[^<]*"#), [
      r#"<td class="ltx_eqn_cell ltx_align_left" style="white-space:normal;" colspan="3">For any coupling "#,
      r#"<td class="ltx_eqn_cell" colspan="5">"#,
      r#"<td class="ltx_eqn_cell" colspan="5">"#,
    ]);
  }

  /// A group with no row (an empty `subequations`; witnesses cond-mat/0101378, quant-ph/0007111) is no table but an
  /// empty `div` with its id, the groups nested in it anchors inside it; one nested in a group with rows keeps its
  /// id row. The rule: every id below a group is on the page, so every `\ref` has its target.
  #[test]
  fn a_group_with_no_row_is_an_anchor() {
    let tex = "\\documentclass{article}\n\\usepackage{amsmath}\n\\begin{document}\n\\begin{subequations}\\label{g}\n\
       \\end{subequations}\nAfter \\begin{equation} e=f\\label{x}\\end{equation}\n\\begin{subequations}\\label{o}\n\
       \\begin{equation} a=b \\end{equation}\n\\begin{subequations}\\label{h}\n\\end{subequations}\n\
       \\end{subequations}\n\\begin{subequations}\\label{outer}\n\\begin{subequations}\\label{inner}\n\
       \\begin{subequations}\\label{deep}\n\\end{subequations}\n\\end{subequations}\n\
       \\begin{subequations}\\label{second}\n\\end{subequations}\n\\end{subequations}\n\
       Text\\footnote{Noted \\begin{subequations}\\label{n}\\begin{subequations}\\label{m}\n\
       \\end{subequations}\\end{subequations} done.}\n\
       See \\ref{g}, \\ref{x}, \\ref{o}, \\ref{h}, \\ref{outer}, \\ref{inner}, \\ref{deep}, \\ref{second}, \\ref{n}, \
       \\ref{m}.\n\\end{document}\n";
    let html = html_of(tex);
    let ids = assert_ids_reach_the_page(&converted("a.tex", tex, "a.xml"), &html);
    assert_eq!(ids, [
      "S0.E1",
      "S0.E2",
      "S0.E3",
      "S0.E3.1",
      "S0.E3.2",
      "S0.E4",
      "S0.E4.1",
      "S0.E4.1.1",
      "S0.E4.2",
      "S0.E5",
      "S0.E5.1"
    ]);
    assert_eq!(all(&html, r"<tbody[^>]*>\s*</tbody>"), [""; 0], "{html}");
    assert_eq!(
      all(&html, r#"<[a-z]+ id="S0\.E[0-9.]*"[^>]*>(</[a-z]+>)*"#),
      [
        r#"<div id="S0.E1" class="ltx_equationgroup"></div>"#,
        r#"<table id="S0.E2" class="ltx_equation ltx_eqn_table">"#,
        r#"<table id="S0.E3" class="ltx_equationgroup ltx_eqn_table">"#,
        r#"<tr id="S0.E3.1" class="ltx_equation ltx_eqn_row ltx_align_baseline">"#,
        r#"<tr id="S0.E3.2" class="ltx_eqn_row">"#,
        r#"<div id="S0.E4" class="ltx_equationgroup">"#,
        r#"<div id="S0.E4.1" class="ltx_equationgroup">"#,
        r#"<div id="S0.E4.1.1" class="ltx_equationgroup"></div></div>"#,
        r#"<div id="S0.E4.2" class="ltx_equationgroup"></div></div>"#,
        r#"<span id="S0.E5" class="ltx_equationgroup">"#,
        r#"<span id="S0.E5.1" class="ltx_equationgroup"></span></span>"#,
      ]
    );
    assert_eq!(captured(&html, r##"<a href="#(S0\.E[0-9.]*)""##), [
      "S0.E1",
      "S0.E2",
      "S0.E3",
      "S0.E3.2",
      "S0.E4",
      "S0.E4.1",
      "S0.E4.1.1",
      "S0.E4.2",
      "S0.E5",
      "S0.E5.1"
    ]);
  }

  /// The anchor is only for a group the table would leave empty (`f:grouprows`): one holding only a constraint keeps
  /// its table and words (alone, nested, in a note; not a hidden one), and a tagged group with no row inside a table
  /// is an id row, not an empty `tbody`. Hand-made XML: no binding writes `ltx:constraint` or the second shape.
  #[test]
  fn a_group_with_only_a_constraint_keeps_its_table() {
    let xml = concat!(
      r#"<?xml version="1.0" encoding="UTF-8"?>"#,
      "\n",
      r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><para xml:id="p1">"#,
      r#"<equationgroup xml:id="E1" fragid="E1"><constraint>for all x</constraint></equationgroup>"#,
      r#"<equationgroup xml:id="E2" fragid="E2"><tags><tag>(2)</tag></tags>"#,
      r#"<equationgroup xml:id="E2.1" fragid="E2.1"><tags><tag>(2a)</tag></tags>"#,
      r#"<equationgroup xml:id="E2.1.1" fragid="E2.1.1"/></equationgroup>"#,
      r#"<equationgroup xml:id="E2.2" fragid="E2.2"/></equationgroup>"#,
      r#"<equationgroup xml:id="E3" fragid="E3"><constraint hidden="true">hidden words</constraint></equationgroup>"#,
      r#"<equationgroup xml:id="E4" fragid="E4"><equationgroup xml:id="E4.1" fragid="E4.1">"#,
      r#"<constraint>nested words</constraint></equationgroup></equationgroup>"#,
      r#"<equationgroup xml:id="E5" fragid="E5"><p>some text</p>"#,
      r#"<equationgroup xml:id="E5.1" fragid="E5.1"><tags><tag>(5a)</tag></tags>"#,
      r#"<equationgroup xml:id="E5.1.1" fragid="E5.1.1"><tags><tag>(5aa)</tag></tags></equationgroup></equationgroup>"#,
      r#"<equationgroup xml:id="E5.2" fragid="E5.2"><tags><tag>(5b)</tag></tags></equationgroup>"#,
      r#"<equationgroup><tags><tag>(5c)</tag></tags></equationgroup></equationgroup>"#,
      r#"</para><para xml:id="p2"><p>Text<note role="footnote" mark="1" xml:id="n1" fragid="n1">In a note "#,
      r#"<equationgroup xml:id="E6" fragid="E6"><equationgroup xml:id="E6.1" fragid="E6.1"/></equationgroup> and "#,
      r#"<equationgroup xml:id="E7" fragid="E7"><constraint>note words</constraint></equationgroup></note></p></para>"#,
      "</document>\n"
    );
    let html = converted("a.xml", xml, "a.html");
    assert_eq!(assert_ids_reach_the_page(xml, &html).len(), 15);
    assert_eq!(all(&html, r"<tbody[^>]*>\s*</tbody>"), [""; 0], "{html}");
    assert_eq!(all(&html, r#"<[a-z]+ id="E[0-9.]*"[^>]*>(</[a-z]+>)*"#), [
      r#"<table id="E1" class="ltx_equationgroup ltx_eqn_table">"#,
      r#"<div id="E2" class="ltx_equationgroup">"#,
      r#"<div id="E2.1" class="ltx_equationgroup">"#,
      r#"<div id="E2.1.1" class="ltx_equationgroup"></div></div>"#,
      r#"<div id="E2.2" class="ltx_equationgroup"></div></div>"#,
      r#"<div id="E3" class="ltx_equationgroup"></div>"#,
      r#"<table id="E4" class="ltx_equationgroup ltx_eqn_table">"#,
      r#"<tbody id="E4.1">"#,
      r#"<table id="E5" class="ltx_equationgroup ltx_eqn_table">"#,
      r#"<tbody id="E5.1">"#,
      r#"<tr id="E5.1.1" class="ltx_eqn_row">"#,
      r#"<tr id="E5.2" class="ltx_eqn_row">"#,
      r#"<span id="E6" class="ltx_equationgroup">"#,
      r#"<span id="E6.1" class="ltx_equationgroup"></span></span>"#,
      r#"<span id="E7" class="ltx_equationgroup ltx_eqn_table">"#,
    ]);
    assert_eq!(
      all(
        &html,
        r#"<(td|span) class="ltx_eqn_cell[^>]*>[^<]*(<span class="ltx_constraint">[^<]*</span>)?"#
      ),
      [
        r#"<td class="ltx_eqn_cell ltx_align_right" colspan="2"><span class="ltx_constraint">for all x</span>"#,
        r#"<td class="ltx_eqn_cell ltx_align_right" colspan="2"><span class="ltx_constraint">nested words</span>"#,
        r#"<td class="ltx_eqn_cell ltx_align_left" style="white-space:normal;" colspan="3">some text"#,
        r#"<td class="ltx_eqn_cell" colspan="3">"#,
        r#"<td class="ltx_eqn_cell" colspan="3">"#,
        r#"<span class="ltx_eqn_cell ltx_align_right ltx_colspan ltx_colspan_2"><span class="ltx_constraint">note words</span>"#,
      ]
    );
    assert!(!html.contains("hidden words"), "{html}");
  }

  /// The cells of an equation table in a note are spans, which take no `colspan`/`rowspan`: a colspan is the classes
  /// `ltx_colspan ltx_colspan_N` there (the tabular template's), a rowspan nothing; the same displays outside the note
  /// keep the attributes on their `td`s. In order: the lone equation in a group of aligned ones, the align's id row,
  /// `\intertext`, a short row's padding, `\lefteqn`'s cell.
  #[test]
  fn a_span_cell_of_an_equation_table_has_no_span_attribute() {
    let html = html_of(
      "\\documentclass{article}\n\\usepackage{amsmath}\n\
       \\newcommand\\displays{\\begin{subequations}\\begin{equation} a=b \\end{equation}\n\
       \\begin{align} a&=b & c&=d\\\\ \\intertext{and} e&=f \\end{align}\\end{subequations}\n\
       \\begin{eqnarray} \\lefteqn{a+b+c}\\\\ &=&b \\end{eqnarray}\n\
       \\begin{gather} a=b\\\\ c=d \\end{gather}}\n\
       \\begin{document}\nText\\footnote{Note \\displays done.}\n\\displays\n\\end{document}\n",
    );
    assert_eq!(
      all(&html, r"<span[^>]*(rowspan|colspan)="),
      [""; 0],
      "{html}"
    );
    assert_eq!(all(&html, r"<span[^>]*ltx_colspan[^>]*>"), [
      r#"<span class="ltx_eqn_cell ltx_align_center ltx_colspan ltx_colspan_4">"#,
      r#"<span class="ltx_eqn_cell ltx_colspan ltx_colspan_7">"#,
      r#"<span class="ltx_eqn_cell ltx_align_left ltx_colspan ltx_colspan_7" style="white-space:normal;">"#,
      r#"<span class="ltx_eqn_cell ltx_eqn_center_padright ltx_colspan ltx_colspan_3">"#,
      r#"<span class="ltx_td ltx_align_left ltx_eqn_cell ltx_colspan ltx_colspan_3">"#,
    ]);
    assert_eq!(all(&html, r"<td[^>]*colspan=[^>]*>"), [
      r#"<td class="ltx_eqn_cell ltx_align_center" colspan="4">"#,
      r#"<td class="ltx_eqn_cell" colspan="7">"#,
      r#"<td class="ltx_eqn_cell ltx_align_left" style="white-space:normal;" colspan="7">"#,
      r#"<td class="ltx_eqn_cell ltx_eqn_center_padright" colspan="3">"#,
      r#"<td colspan="3" class="ltx_td ltx_align_left ltx_eqn_cell">"#,
    ]);
    let number = r#"class="ltx_eqn_cell ltx_eqn_eqno ltx_align_middle ltx_align_right">"#;
    assert_eq!(
      html.matches(&format!("<span {number}")).count(),
      7,
      "{html}"
    );
    assert_eq!(
      html
        .matches(&format!(r#"<td rowspan="1" {number}"#))
        .count(),
      7,
      "{html}"
    );
  }

  /// A formula with a class of its own (`\centering` in a caption) keeps `ltx_Math` before it; Perl's stylesheet
  /// copied the `m:math`'s class over the one it had just written.
  #[test]
  fn a_formula_with_a_class_keeps_ltx_math() {
    let html = html_of(
      "\\documentclass{article}\n\\usepackage{subfig}\n\\begin{document}\n\\begin{figure}\n\
       \\subfloat[\\centering $\\lambda = 10$.]{A}\n\\caption{\\centering $x$ is here}\n\\end{figure}\n$y=1$\n\
       \\end{document}\n",
    );
    assert_eq!(all(&html, r#"<math id="[^"]*" class="[^"]*""#), [
      r#"<math id="S0.F1.sf1.m2" class="ltx_Math ltx_centering""#,
      r#"<math id="S0.F1.m2" class="ltx_Math ltx_centering""#,
      r#"<math id="p1.m1" class="ltx_Math""#,
    ]);
    assert_eq!(all(&html, "<math ").len(), 3, "{html}");
  }

  /// The link of a glossary reference is on its `a` alone: the `abbr` (a short form) or `span` inside has no `href`
  /// (Perl repeats it there). acronym's `\ac`, `\acl`; glossaries' `\gls` is `anchor_in_a_link`'s and issue 1208's.
  #[test]
  fn a_glossary_reference_s_inner_element_has_no_href() {
    let html = html_of(
      "\\documentclass{article}\n\\usepackage{hyperref}\n\\usepackage{acronym}\n\\begin{document}\n\
       First \\ac{DNA} then \\ac{DNA} and \\acl{DNA}.\n\\begin{acronym}\n\
       \\acro{DNA}{deoxyribonucleic acid}\n\\end{acronym}\n\\end{document}\n",
    );
    let long = r##"<a href="#id1"><span title="deoxyribonucleic acid" class="ltx_glossaryref">"##;
    let short = r##"<a href="#id1"><abbr title="deoxyribonucleic acid" class="ltx_glossaryref">"##;
    assert_eq!(all(&html, r##"<a href="#id1">[^>]*>"##), [
      long, short, short, long
    ]);
    assert_eq!(all(&html, r"<(abbr|span)[^>]* href="), [""; 0], "{html}");
  }

  /// An ORCID link in a superscript (`$^{\href{https://orcid.org/…}{ID}}$` after a name; witnesses 2201.07362,
  /// 2302.01163, 2208.08888) is the contact's one link: no second `a` around the `sup`, made from the contact's text.
  /// The link text is a symbol: the witnesses' "ID" converts too, with a false Warning of the frontmatter content
  /// check (row ORCIDGUARDWARN).
  #[test]
  fn an_orcid_link_in_a_superscript_is_the_only_link() {
    let html = html_of(
      "\\documentclass[journal]{IEEEtran}\n\\usepackage{hyperref}\n\\begin{document}\n\\title{A Title}\n\
       \\author{Kiarash Aryankia$^{\\href{https://orcid.org/0000-0002-4751-3925}{\\dagger}}$, \
       \\IEEEmembership{Student Member, IEEE} and Rastko Selmic}\n\\maketitle\nText.\n\\end{document}\n",
    );
    assert_eq!(
      all(
        &html,
        r#"<span class="ltx_contact ltx_role_orcid">(<[^>]*>){2}"#
      ),
      [concat!(
        r#"<span class="ltx_contact ltx_role_orcid"><sup class="ltx_sup">"#,
        r#"<a href="https://orcid.org/0000-0002-4751-3925" title="ORCID 0000-0002-4751-3925" "#,
        r#"class="ltx_ref ltx_orcid ltx_font_italic" style="font-size:70%;--ltx-font-scale:0.7;">"#
      )]
    );
    assert_eq!(all(&html, r#"href="https://orcid\.org/[^"]*""#), [
      r#"href="https://orcid.org/0000-0002-4751-3925""#
    ]);
    assert_eq!(all(&html, r"<a [^>]*>(<sup[^>]*>)+<a "), [""; 0], "{html}");
  }

  /// A link in a contact's note is not the contact's own (`f:contact-refs`): an orcid, email or url contact with
  /// such a note still gets its link, and the note is set after it, not inside (no link in a link); a contact with
  /// a link of its own, or with a note that holds none, is as before. Hand-made XML: no TeX input was found for it.
  #[test]
  fn a_link_in_a_contact_s_note_is_not_the_contact_s_link() {
    let note =
      |mark: usize, text: &str| format!(r#"<note role="footnote" mark="{mark}">{text}</note>"#);
    let linked = |mark: usize| note(mark, r#"see <ref href="http://example.org/n">n</ref>"#);
    let xml = format!(
      concat!(
        r#"<?xml version="1.0" encoding="UTF-8"?>"#,
        "\n",
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><creator role="author"><personname>A</personname>"#,
        r#"<contact role="orcid">0000-0001-2345-6789{}</contact>"#,
        r#"<contact role="orcid"><sup><ref href="https://orcid.org/0000-0003-2345-6789">ID</ref></sup>{}</contact>"#,
        r#"<contact role="orcid">0000-0004-2345-6789{}</contact>"#,
        r#"<contact role="email">a@b.org{}</contact>"#,
        r#"<contact role="url">http://e.org{}</contact>"#,
        "</creator></document>\n"
      ),
      linked(1),
      linked(2),
      note(3, "plain"),
      linked(4),
      linked(5)
    );
    let html = converted("a.xml", &xml, "a.html");
    assert_eq!(
      all(
        &html,
        r#"<span class="ltx_contact [^>]*>(<sup[^>]*>)?<a [^>]*>[^<]*</a>"#
      ),
      [
        r#"<span class="ltx_contact ltx_role_orcid"><a href="https://orcid.org/0000-0001-2345-6789">0000-0001-2345-6789</a>"#,
        concat!(
          r#"<span class="ltx_contact ltx_role_orcid"><sup class="ltx_sup">"#,
          r#"<a href="https://orcid.org/0000-0003-2345-6789" title="" class="ltx_ref">ID</a>"#
        ),
        r#"<span class="ltx_contact ltx_role_email"><a href="mailto:a@b.org">a@b.org</a>"#,
        r#"<span class="ltx_contact ltx_role_url"><a href="http://e.org">http://e.org</a>"#,
      ],
      "{html}"
    );
    // the plain note stays inside its contact's link, as before
    assert_eq!(
      all(
        &html,
        r#"<a href="https://orcid.org/0000-0004-2345-6789">[^<]*<span class="ltx_note [^>]*>"#
      )
      .len(),
      1,
      "{html}"
    );
    assert_eq!(
      captured(&html, r#"<a href="(http://example.org/n)""#).len(),
      4,
      "{html}"
    );
    assert_eq!(
      all(&html, r"<a [^>]*>([^<]|<[^/a][^>]*>|</[^a][^>]*>)*<a "),
      [""; 0],
      "{html}"
    );
  }

  /// A tab or newline between the tokens of an element's class (kept by a character reference) separates them as a
  /// space does: the font's token is still found there, not added again.
  #[test]
  fn a_tab_separates_class_tokens() {
    let xml = concat!(
      r#"<?xml version="1.0" encoding="UTF-8"?>"#,
      "\n",
      r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><para xml:id="p1"><p>"#,
      r#"<text class="ltx_font_bold&#9;y&#10;z" font="bold">A5</text>"#,
      r#"<text class="ltx_font_boldsymbol&#9;y" font="bold">A3</text></p></para></document>"#,
      "\n"
    );
    let html = converted("a.xml", xml, "a.html");
    assert_eq!(all(&html, r#"<span class="[^"]*">A[0-9]</span>"#), [
      "<span class=\"ltx_text ltx_font_bold\ty\nz\">A5</span>",
      "<span class=\"ltx_text ltx_font_boldsymbol\ty ltx_font_bold\">A3</span>",
    ]);
  }

  /// No class on the page names a token twice: a listing (`ltx_listing`), `\centerline` in `{center}`
  /// (`ltx_align_center`; math/0510448, 2309.00005), a break between the pieces of a float (`ltx_break`;
  /// astro-ph/0106027) and IEEEtran's bold biography name (`ltx_font_bold`). Perl repeats each.
  #[test]
  fn no_class_repeats_a_token() {
    let html = html_of(
      "\\documentclass{IEEEtran}\n\\usepackage{listings,graphicx}\n\\begin{document}\n\\section{A}\n\
       \\begin{lstlisting}\nint x;\n\\end{lstlisting}\n\\begin{center}\n\
       \\centerline{\\parbox{2.5in}{David\\\\Dept}}\n\\end{center}\n\\begin{figure}\n\\caption{Spectra}\n\
       \\rule{2cm}{1cm}\n\n\\null\n\\vskip -1.0in\n\\end{figure}\n\
       \\begin{IEEEbiographynophoto}{\\textbf{Ann Other}}\nreceived.\n\\end{IEEEbiographynophoto}\n\
       \\end{document}\n",
    );
    let repeated: Vec<String> = all(&html, r#" class="[^"]*""#)
      .into_iter()
      .filter(|class| {
        let tokens: Vec<&str> = class[8..class.len() - 1].split_whitespace().collect();
        tokens
          .iter()
          .any(|token| tokens.iter().filter(|other| other == &token).count() > 1)
      })
      .collect();
    assert_eq!(repeated, [""; 0], "{html}");
    for once in [
      r#"<div class="ltx_listing ltx_lstlisting">"#,
      r#"<p class="ltx_p ltx_align_center">"#,
      r#"<br class="ltx_break">"#,
      r#"<span class="ltx_text ltx_font_bold">Ann Other</span>"#,
    ] {
      assert_eq!(html.matches(once).count(), 1, "{once}\n{html}");
    }
  }
}
