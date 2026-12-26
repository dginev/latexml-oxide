//! Red/green guards for batch LIPICSMETAMARKS: the LIPIcs and OASIcs event, series and copyright metadata as the one
//! block the class prints in the first page's footer (`\copyrightline`, lipics-v2021.cls:133-160; lipics.cls:123-147;
//! oasics-v2021.cls:133-160), a `copyright` pubnote composed at the document's end where a `\maketitle` ran (its lines
//! those the paper's copy's `\copyrightline` reads, its holder and licence lines as the copy's `\Copyright` prints
//! them), and the DOI the title block prints from the event's
//! acronym, year and article number (:437-442), where before each setter was a document note (a row of daggers in the
//! HTML, 1912.06110, ar5iv issue 75). The running title and author are page furniture and are dropped (DG 2026-12-18).
//! Each guard converts a repro under `tools/perfect_kernel/repros/class-bindings/` with no Warning and no Error but where
//! pdflatex errs, and asserts every pubnote whole and that no document note is left.
use latexml::util::test::{convert_files_with, convert_with, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/class-bindings/",
      $name
    ))
  };
}

/// A conversion of `tex` with no Error and no Warning.
#[track_caller]
fn converted(tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  xml
}

fn all(xml: &str, tag: &str) -> Vec<String> { xml_elements(xml, tag, &[]) }

/// The block the class's `\copyrightline` prints: `lines` (the holder, the licence, the event, the editors), then the
/// series and the publisher.
fn copyright_line(lines: &[&str], series: (&str, &str)) -> String {
  format!(
    r#"<pubnote role="copyright">{}<break/><ref class="ltx_href" href="https://www.dagstuhl.de/{}/">{}</ref><break/><ref class="ltx_href" href="https://www.dagstuhl.de">Schloss Dagstuhl – Leibniz-Zentrum für Informatik, Dagstuhl Publishing, Germany</ref></pubnote>"#,
    lines.join("<break/>"),
    series.0,
    series.1
  )
}

const LIPICS: (&str, &str) = ("lipics", "Leibniz International Proceedings in Informatics");

/// Every setter of lipics-v2021 given: one pubnote with the footer's lines as the class prints them, "Editors" for
/// `\EventNoEds{2}`, the page range left out; the DOI from the acronym, year and article number; the short title, date,
/// location and volume (printed in no text of the page) and the running title and author (the page heads) nowhere.
#[test]
fn lipics_copyright_line_is_one_pubnote() {
  let xml = converted(repro!("lipics_copyright_line_one_pubnote.tex"));
  assert_eq!(
    all(&xml, "pubnote"),
    vec![
      "<pubnote name=\"Digital Object Identifier\u{a0}\" role=\"doi\">10.4230/LIPIcs.CVIT.2016.23</pubnote>".to_string(),
      copyright_line(
        &[
          "© Ann Able;",
          "licensed under Creative Commons License CC-BY 4.0",
          "42nd Conference on Very Important Topics (CVIT 2016).",
          "Editors: John Q. Open and Joan R. Access; Article\u{a0}No.\u{2009}23",
        ],
        LIPICS
      ),
    ],
    "{xml}"
  );
  assert_eq!(all(&xml, "note"), Vec::<String>::new(), "{xml}");
  for furniture in ["A. Able", "Short T", "Little Whinging", "December"] {
    assert!(!xml.contains(furniture), "{furniture}: {xml}");
  }
}

/// `\hideLIPIcs` (1912.06110's shape): the class prints neither the footer nor the DOI, so nothing of them is kept.
#[test]
fn lipics_hidden_copyright_line_prints_nothing() {
  let xml = converted(repro!("lipics_copyright_line_hidden.tex"));
  assert_eq!(all(&xml, "pubnote"), Vec::<String>::new(), "{xml}");
  assert_eq!(all(&xml, "note"), Vec::<String>::new(), "{xml}");
}

/// Under `anonymous` the holder reads "Anonymous author(s)" (lipics-v2021.cls:849); one editor is "Editor".
#[test]
fn lipics_anonymous_copyright_holder() {
  let xml = converted(repro!("lipics_copyright_line_anonymous.tex"));
  assert_eq!(
    all(&xml, "pubnote"),
    vec![copyright_line(
      &[
        "© Anonymous author(s);",
        "licensed under Creative Commons License CC-BY 4.0",
        "Conf X.",
        "Editor: J. Open; Article\u{a0}No.\u{2009}7",
      ],
      LIPICS
    )],
    "{xml}"
  );
  assert_eq!(all(&xml, "note"), Vec::<String>::new(), "{xml}");
  assert!(!xml.contains("Ann Able"), "{xml}");
}

/// A field left unset prints nothing: no holder's line (the class's red placeholder), no editors line, no DOI with an
/// empty part; the event title keeps its markup.
#[test]
fn lipics_copyright_line_unset_fields_print_nothing() {
  let xml = converted(repro!("lipics_copyright_line_unset_fields.tex"));
  assert_eq!(
    all(&xml, "pubnote"),
    vec![copyright_line(
      &[
        "licensed under Creative Commons License CC-BY 4.0",
        r#"Conf <text font="bold" xml:id="id1">X</text>."#,
      ],
      LIPICS
    )],
    "{xml}"
  );
  assert_eq!(all(&xml, "note"), Vec::<String>::new(), "{xml}");
}

/// lipics.cls (2012, 1209.2229's; here with no copy): `\volumeinfo`'s editors, their count and event are the footer's lines, the licence has no
/// version, and the class prints no DOI of the event.
#[test]
fn lipics_volumeinfo_copyright_line() {
  let xml = converted(repro!("lipics_volumeinfo_copyright_line.tex"));
  assert_eq!(
    all(&xml, "pubnote"),
    vec![copyright_line(
      &[
        "© Ann Able;",
        "licensed under Creative Commons License CC-BY",
        "Conf Y.",
        "Editors: J. Open, K. Shut",
      ],
      LIPICS
    )],
    "{xml}"
  );
  assert_eq!(all(&xml, "note"), Vec::<String>::new(), "{xml}");
}

/// An OASIcs copy: the footer names "OpenAccess Series in Informatics" and the DOI its prefix; `\hideOASIcs` hides
/// both.
#[test]
fn oasics_copyright_line_names_its_series() {
  let tex = repro!("oasics_v2021/oasics_copyright_line.tex");
  let copy = repro!("oasics_v2021/oasics-v2021.cls");
  let hidden = tex.replace(r"\Copyright{Ann Able}", r"\Copyright{Ann Able}\hideOASIcs");
  let mut pubnotes = Vec::new();
  for tex in [tex.to_string(), hidden] {
    let (log, xml) = convert_files_with(&tex, &[("oasics-v2021.cls", copy)], Some("ar5iv.sty"));
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_eq!(all(&xml, "note"), Vec::<String>::new(), "{xml}");
    pubnotes.push(all(&xml, "pubnote"));
  }
  assert_eq!(pubnotes, vec![
    vec![
      "<pubnote name=\"Digital Object Identifier\u{a0}\" role=\"doi\">10.4230/OASIcs.WX.2021.3</pubnote>"
        .to_string(),
      copyright_line(
        &[
          "© Ann Able;",
          "licensed under Creative Commons License CC-BY 4.0",
          "Wkshp X.",
          "Editor: J. Open; Article\u{a0}No.\u{2009}3",
        ],
        ("oasics", "OpenAccess Series in Informatics")
      ),
    ],
    Vec::new(),
  ]);
}

/// A conversion of `tex` with `class` as the paper's `lipics.cls`, its Error count and its pubnotes, and no Warning or
/// document note.
#[track_caller]
fn with_lipics_copy(tex: &str, class: Option<&str>) -> (usize, Vec<String>) {
  with_copy(tex, "lipics.cls", class)
}

/// A conversion of `tex` with `class` as the paper's copy `name`, its Error count and its pubnotes, and no Warning or
/// document note.
#[track_caller]
fn with_copy(tex: &str, name: &str, class: Option<&str>) -> (usize, Vec<String>) {
  let files: Vec<(&str, &str)> = class.map(|class| (name, class)).into_iter().collect();
  let (log, xml) = convert_files_with(tex, &files, Some("ar5iv.sty"));
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_eq!(all(&xml, "note"), Vec::<String>::new(), "{xml}");
  (error_count(&log), all(&xml, "pubnote"))
}

/// The copy's `\Copyright` decides the holder's line and the licence (lipics.cls:616-627): `[2][]` (1306.6427,
/// 1507.05544) "© holder;" and "\MakeUppercase{licence}" with a licence, "© holder" alone without one, the licence
/// alone without a holder; `[1]` (1209.2229) "© holder;" and CC-BY; with no copy a licence is read as `[2][]`'s, never
/// as the holder. Each row as pdflatex prints page 1, the page range left out.
#[test]
fn lipics_copyright_reads_the_copys_shape() {
  let tex = repro!("lipics_v2013/lipics_copyright_optional_licence.tex");
  let optional = repro!("lipics_v2013/lipics.cls");
  let fixed = repro!("lipics_v2012/lipics.cls");
  let http = |lines: &[&str]| copyright_line(lines, LIPICS).replace("https://", "http://");
  let event = ["Conf Y.", "Editor: J. Open"];
  let rows: Vec<(&str, Option<&str>, String)> = vec![
    (
      r"\Copyright[by]{Ann Able}",
      Some(optional),
      http(&[
        "© Ann Able;",
        "licensed under Creative Commons License BY",
        event[0],
        event[1],
      ]),
    ),
    (
      r"\Copyright{Ann Able}",
      Some(optional),
      http(&["© Ann Able", event[0], event[1]]),
    ),
    (
      r"\Copyright[by-nd]{}",
      Some(optional),
      http(&[
        "licensed under Creative Commons License BY-ND",
        event[0],
        event[1],
      ]),
    ),
    (
      r"\Copyright{Ann Able}",
      Some(fixed),
      http(&[
        "© Ann Able;",
        "licensed under Creative Commons License CC-BY",
        event[0],
        event[1],
      ]),
    ),
    (
      r"\Copyright[by]{Ann Able}",
      None,
      copyright_line(
        &[
          "© Ann Able;",
          "licensed under Creative Commons License BY",
          event[0],
          event[1],
        ],
        LIPICS,
      ),
    ),
  ];
  for (copyright, class, expected) in rows {
    let tex = tex.replace(r"\Copyright[by]{Ann Able}", copyright);
    assert_eq!(
      with_lipics_copy(&tex, class),
      (0, vec![expected]),
      "{copyright} {:?}",
      class.map(|c| &c[..60])
    );
  }
}

/// The class reads `\hideLIPIcs` as page 1 ships, after `\maketitle`: one given after it hides the footer and the DOI,
/// and a `\Copyright` given after it is the footer's. `\hideLIPIcs` is lipics' and `\hideOASIcs` OASIcs': the other
/// series' is undefined (an Error, as pdflatex's) and hides nothing (lipics-v2021.cls:860, oasics-v2021.cls:860).
#[test]
fn lipics_hide_after_maketitle_and_per_series() {
  let tex = repro!("lipics_copyright_line_hidden_after_maketitle.tex");
  let footer = |series, prefix| {
    vec![
      format!(
        "<pubnote name=\"Digital Object Identifier\u{a0}\" role=\"doi\">10.4230/{prefix}.CX.2020.7</pubnote>"
      ),
      copyright_line(
        &[
          "© Ann Able;",
          "licensed under Creative Commons License CC-BY 4.0",
          "Conf X.",
          "Editor: J. Open; Article\u{a0}No.\u{2009}7",
        ],
        series,
      ),
    ]
  };
  let moved = tex
    .replacen("\\Copyright{Ann Able}\n", "", 1)
    .replace("\\hideLIPIcs\n", "\\Copyright{Ann Able}\n");
  let rows = [
    (tex.to_string(), (0, Vec::new())),
    (moved, (0, footer(LIPICS, "LIPIcs"))),
    (
      tex.replace("\\hideLIPIcs\n", "\\hideOASIcs\n"),
      (1, footer(LIPICS, "LIPIcs")),
    ),
    (
      tex.replace("{lipics-v2021}", "{oasics-v2021}"),
      (
        1,
        footer(("oasics", "OpenAccess Series in Informatics"), "OASIcs"),
      ),
    ),
  ];
  for (tex, expected) in rows {
    assert_eq!(with_lipics_copy(&tex, None), expected, "{tex}");
  }
}

/// The block's lines are the copy's `\copyrightline`'s: 1705.02257's lipics-v2016-arxiv.cls prints the holder's and
/// the licence lines alone, as pdflatex's page 1 does; a copy that never sets `\copyrightline` as the foot (1908.06777's
/// lipics_md.cls) prints no block.
#[test]
fn lipics_copyright_line_follows_the_copys_footer() {
  let tex = repro!("lipics_v2016_arxiv/lipics_copyright_line_holder_alone.tex");
  let copy = repro!("lipics_v2016_arxiv/lipics-v2016-arxiv.cls");
  let footless = copy.replace("\\def\\ps@plain{\\let\\@oddfoot\\copyrightline}\n", "");
  assert_ne!(footless, copy);
  let name = "lipics-v2016-arxiv.cls";
  assert_eq!(
    [with_copy(tex, name, Some(copy)), with_copy(tex, name, Some(&footless))],
    [
      (
        0,
        vec![
          r#"<pubnote role="copyright">© Ann Able;<break/>licensed under Creative Commons License CC-BY</pubnote>"#
            .to_string()
        ]
      ),
      (0, Vec::new()),
    ]
  );
}

/// lipics-v2016.cls (1610.00361's) and lipics.cls define no `\hideLIPIcs`: pdflatex errs once and prints the footer and
/// the DOI, so both are kept; a copy that defines it (lipics-v2018.cls:682 on) hides both.
#[test]
fn lipics_hide_only_where_the_copy_defines_it() {
  let tex = repro!("lipics_v2016/lipics_v2016_hide_undefined.tex");
  let copy = repro!("lipics_v2016/lipics-v2016.cls");
  let defining = copy.replace(
    "\\endinput",
    "\\def\\hideLIPIcs{\\let\\@hideLIPIcs\\relax}\n\\endinput",
  );
  let name = "lipics-v2016.cls";
  assert_eq!(
    [with_copy(tex, name, Some(copy)), with_copy(tex, name, Some(&defining))],
    [
      (
        1,
        vec![
          "<pubnote name=\"Digital Object Identifier\u{a0}\" role=\"doi\">10.4230/LIPIcs.CY.2016.3</pubnote>".to_string(),
          copyright_line(
            &[
              "© Ann Able;",
              "licensed under Creative Commons License CC-BY",
              "Conf Y.",
              "Editor: J. Open; Article\u{a0}No.\u{2009}3",
            ],
            LIPICS
          ),
        ]
      ),
      (0, Vec::new()),
    ]
  );
}
