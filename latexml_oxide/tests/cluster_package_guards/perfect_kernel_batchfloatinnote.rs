//! Guards for FLOATINNOTE: a wrap float (wrapfig, picins, floatflt, floatfig, JHEP's `{floatingfigure}`) opened in a
//! container that cannot hold it (`{abstract}`, `{quote}`) floats out after it, as a kernel float does, with the `^^`
//! float-up marker; one begun in a box (`\ifinner`: a `\footnote`, a cell) is set in place, in an
//! `ltx:inline-logical-block` where the box holds no float (`Document::set_in_place`, wrapfig.sty:104-107); Perl inserts
//! it in place and errs (OXIDIZED_DESIGN_DIVERGENCES #1254, witness arXiv 2604.11706). Repros under
//! `tools/perfect_kernel/repros/captions-floats/`.

use latexml::util::test::{convert_with, error_count, warning_count};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/captions-floats/",
      $name,
      ".tex"
    ))
  };
}

/// The elements a float can leave or land beside.
const SHAPE: &[&str] = &[
  "abstract",
  "section",
  "para",
  "p",
  "quote",
  "note",
  "itemize",
  "item",
  "figure",
  "table",
  "float",
  "inline-logical-block",
  "td",
];

/// The document body as an outline, one line per [`SHAPE`] element in document order, indented by its depth among
/// them: its name, a float's `float` side in brackets, then its own words (the text outside nested outline elements,
/// tags and list-of-figures copies), so a float's caption is on its line and a moved float shows where it landed.
fn outline(xml: &str) -> Vec<String> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  let mut out = Vec::new();
  for node in doc.root_element().children() {
    walk(node, 0, &mut out);
  }
  out
}

fn walk(node: roxmltree::Node, depth: usize, out: &mut Vec<String>) {
  if !node.is_element() {
    return;
  }
  let name = node.tag_name().name();
  if !SHAPE.contains(&name) {
    for child in node.children() {
      walk(child, depth, out);
    }
    return;
  }
  let mut words = String::new();
  own_words(node, &mut words);
  let side = node
    .attribute("float")
    .map(|f| format!("[{f}]"))
    .unwrap_or_default();
  let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
  out.push(
    format!("{}{name}{side}: {words}", "  ".repeat(depth))
      .trim_end()
      .to_string(),
  );
  for child in node.children() {
    walk(child, depth + 1, out);
  }
}

fn own_words(node: roxmltree::Node, words: &mut String) {
  for child in node.children() {
    if child.is_text() {
      words.push_str(child.text().unwrap_or_default());
    } else if child.is_element()
      && !SHAPE.contains(&child.tag_name().name())
      && !matches!(child.tag_name().name(), "tags" | "tag" | "toccaption")
    {
      own_words(child, words);
    }
  }
}

/// A `{wrapfigure}` in an `{abstract}` and a `{quote}` lands after each (the abstract's right after it, the quote's
/// after the paragraph holding it), caption kept, the containers' words in place and in order; one in a `\footnote`
/// stays in the note; a `{wraptable}` moved out of a quote keeps its label, which the reference after it names.
/// pdflatex 0 `!`; MAIN1239base and Perl 3 and 1 Errors (`<ltx:figure> isn't allowed in <ltx:abstract>`, `ltx:note`,
/// `ltx:quote`).
#[test]
fn batchfloatinnote_wrapfig_floats_leave_a_quote_and_an_abstract_and_stay_in_a_note() {
  let (log, xml) = convert_with(
    repro!("wrap_floats_leave_a_quote_and_an_abstract_and_stay_in_a_note"),
    None,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    outline(&xml),
    [
      "abstract:",
      "  p: Abstract words here.",
      "figure[right]: Cap",
      "  p: X",
      "para:",
      "  p: Body.",
      "    note: Note",
      "      inline-logical-block:",
      "        figure[right]:",
      "          p: Y",
      "        para:",
      "          p: words.",
      "  quote:",
      "    p: Quote words.",
      "  p: After.",
      "figure[right]:",
      "  p: Z",
    ],
    "{xml}"
  );

  let (log, xml) = convert_with(
    repro!("a_wraptable_moved_out_of_a_quote_keeps_its_label"),
    None,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    outline(&xml),
    [
      "para:",
      "  p: Before.",
      "  quote:",
      "    p: Quote words.",
      "  p: After, see Table .",
      "table[right]: TCap",
      "  td: T",
    ],
    "{xml}"
  );
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  let table = doc
    .descendants()
    .find(|n| n.has_tag_name("table"))
    .expect("the table");
  let reference = doc
    .descendants()
    .find(|n| n.has_tag_name("ref"))
    .expect("the reference");
  assert_eq!(
    (table.attribute("labels"), reference.attribute("labelref")),
    (Some("LABEL:tab:w"), Some("LABEL:tab:w")),
    "{xml}"
  );
}

/// The sibling bindings' wrap floats take the same ways: picins' `\parpic` stays in a note and leaves a quote,
/// floatflt's `{floatingfigure}` and `{floatingtable}` stay in notes (pdflatex 0 `!`, both set in the notes), floatfig's
/// `{floatingfigure}` and JHEP's leave a quote (picins, floatfig and JHEP.cls are not in TeX Live 2025: no oracle).
/// MAIN1239base 2, 2, 1, 1 Errors.
#[test]
fn batchfloatinnote_sibling_wrap_floats_leave_a_quote_and_stay_in_a_note() {
  let cases: [(&str, &str, &[&str]); 4] = [
    (
      "picins",
      repro!("parpic_leaves_a_quote_and_stays_in_a_note"),
      &[
        "para:",
        "  p: Body.",
        "    note: Note words.",
        "      inline-logical-block:",
        "        figure[right]:",
        "          p: P",
        "        para:",
        "          p: More note words.",
        "  quote:",
        "    p: Quote words.",
        "  p: After.",
        "figure[left]:",
        "  p: Q",
      ],
    ),
    ("floatflt", repro!("floatflt_floats_stay_in_a_note"), &[
      "para:",
      "  p: Body. Text. After.",
      "    note: Note words.",
      "      inline-logical-block:",
      "        figure[right]: FCap",
      "          p: F",
      "        para:",
      "          p: More note.",
      "    note: Table note.",
      "      inline-logical-block:",
      "        table[left]: TCap",
      "          td: T",
      "        para:",
      "          p: More table note.",
    ]),
    ("floatfig", repro!("floatfig_float_leaves_a_quote"), &[
      "para:",
      "  quote:",
      "    p: Quote words.",
      "  p: After.",
      "figure[right]: FCap",
      "  p: F",
    ]),
    ("JHEP", repro!("jhep_floatingfigure_leaves_a_quote"), &[
      "para:",
      "  quote:",
      "    p: Quote words.",
      "  p: After.",
      "figure[right]: JCap",
      "  p: J",
    ]),
  ];
  for (package, tex, expected) in cases {
    let (log, xml) = convert_with(tex, None);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{package}: {log}"
    );
    let body: Vec<String> = outline(&xml)
      .into_iter()
      .skip_while(|line| !line.starts_with("para"))
      .collect();
    assert_eq!(body, expected, "{package}: {xml}");
  }
}

/// A `{wrapfigure}` opening a revtex4-2 `{abstract}` (2604.11706's graphical abstract) lands right after the abstract,
/// before the first section; the abstract keeps its words. pdflatex 0 `!` and sets it inside the abstract (the open
/// question of OD #1254); MAIN1239base and Perl 1 Error, the figure in the abstract.
#[test]
fn batchfloatinnote_a_wrapfigure_opening_a_revtex_abstract_follows_it() {
  let (log, xml) = convert_with(repro!("wrapfigure_opening_a_revtex_abstract"), None);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    outline(&xml),
    [
      "abstract:",
      "  p: Abstract words here.",
      "figure[right]:",
      "  p: G",
      "section: Intro",
      "  para:",
      "    p: Body words.",
    ],
    "{xml}"
  );
}

/// A kernel `{figure}[h]` in a first quote and a `{wrapfigure}` in a second, one paragraph: both land after the
/// paragraph, F1 before F2 (pdflatex 0 `!` sets F1 in place, after the first quote: a float that cannot close the
/// quote waits for the paragraph's end, kernel behaviour). MAIN1239base 1 Error, F2 in the second quote.
#[test]
fn batchfloatinnote_floats_from_two_quotes_keep_document_order() {
  let (log, xml) = convert_with(repro!("floats_from_two_quotes_keep_document_order"), None);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    outline(&xml),
    [
      "para:",
      "  p: Start words.",
      "  quote:",
      "    p: First quote.",
      "  p: Middle words.",
      "  quote:",
      "    p: Second quote.",
      "  p: End words.",
      "figure: F1",
      "  p: A",
      "figure[right]: F2",
      "  p: B",
    ],
    "{xml}"
  );
}

/// A wrap float begun in a box (`\ifinner`, wrapfig.sty:104-107) is set where it stands: in a `\footnote` (also one in
/// a quote in `{multicols}`, which the `^^` marker alone carried past "Final words.") inside an
/// `ltx:inline-logical-block`, the note's later words after it in the block; in a `p{}` cell beside the cell's words
/// (no-regression row: MAIN1239base the same). pdflatex 0 `!`, each figure in its note or cell; MAIN1239base 1 and 1
/// Errors (`<ltx:figure> isn't allowed in <ltx:note>`), FLOATINNOTE r0 0 Errors with the figure after the paragraph.
#[test]
fn batchfloatinnote_a_wrap_float_in_a_box_is_set_in_place() {
  let cases: [(&str, &str, &[&str]); 3] = [
    (
      "footnote",
      repro!("wrapfigure_in_a_footnote_is_set_in_the_note"),
      &[
        "para:",
        "  p: Body. After.",
        "    note: Note words.",
        "      inline-logical-block:",
        "        figure[right]: NCap",
        "          p: N",
        "        para:",
        "          p: More note words.",
      ],
    ),
    (
      "multicols",
      repro!("wrapfigure_in_a_note_in_multicols_stays_in_the_note"),
      &[
        "section: S",
        "  para:",
        "    p: Multi words.",
        "    quote:",
        "      p: In quote. Quote after note.",
        "        note: Note words A.",
        "          inline-logical-block:",
        "            figure[right]: NoteCap",
        "              p: NF",
        "            para:",
        "              p: Note words B.",
        "    p: After quote.",
        "    p: Final words.",
      ],
    ),
    (
      "p cell",
      repro!("wrapfigure_in_a_p_cell_stays_in_the_cell"),
      &[
        "para:",
        "  td:",
        "    inline-logical-block:",
        "      para:",
        "        p: Cell words",
        "      figure[right]: PCap",
        "        p: P",
        "      para:",
        "        p: more cell words.",
        "  p: After.",
      ],
    ),
  ];
  for (case, tex, expected) in cases {
    let (log, xml) = convert_with(tex, None);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{case}: {log}"
    );
    assert_eq!(outline(&xml), expected, "{case}: {xml}");
  }
}

/// The wrap floats whose pattern is a conditional: wrapfig's `{wrapfloat}` (float.sty's `wrap<type>`) carries `^^` at
/// the head of each branch, so it leaves a quote and stays in a note as `{wrapfigure}` does (pdflatex 0 `!`);
/// wrapstuff's `{wrapstuff}` is set in place everywhere, in a quote too, as pdflatex sets it. MAIN1239base 2 and 2
/// Errors (`isn't allowed in` note, quote).
#[test]
fn batchfloatinnote_conditional_wrap_floats_leave_a_quote_or_stay() {
  let cases: [(&str, &str, &[&str]); 2] = [
    (
      "wrapfloat",
      repro!("wrapfloat_leaves_a_quote_and_stays_in_a_note"),
      &[
        "para:",
        "  p: Body.",
        "    note: Note words.",
        "      inline-logical-block:",
        "        float[right]: WCap",
        "          p: W",
        "        para:",
        "          p: More words.",
        "  quote:",
        "    p: Quote words.",
        "  p: After.",
        "figure[right]: QCap",
        "  p: Q",
      ],
    ),
    (
      "wrapstuff",
      repro!("wrapstuff_stays_in_a_note_and_a_quote"),
      &[
        "para:",
        "  p: Body.",
        "    note: Note words.",
        "      inline-logical-block:",
        "        figure[right]: NCap",
        "          p: N",
        "        para:",
        "          p: More words.",
        "  quote:",
        "    inline-logical-block:",
        "      figure[right]: QCap",
        "        p: Q",
        "      para:",
        "        p: Quote words.",
        "  p: After.",
      ],
    ),
  ];
  for (package, tex, expected) in cases {
    let (log, xml) = convert_with(tex, None);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{package}: {log}"
    );
    assert_eq!(outline(&xml), expected, "{package}: {xml}");
  }
}
