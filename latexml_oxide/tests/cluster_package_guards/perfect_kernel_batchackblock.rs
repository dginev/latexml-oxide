//! Red/green guards for batch ACKBLOCK: `ltx:acknowledgements` admits Block.class but `p` beside its inline content
//! (user ruling 2026-12-09, OXIDIZED_DESIGN_DIVERGENCES #1275), so a quote, a list or a display in an acknowledgements
//! environment stays inside it; and the environment's end (`end_acknowledgements`, latex_constructs sect04.rs) passes
//! with a Warning naming the element when a sectional unit, a bibliography or a float closed it already. Repros in
//! `tools/perfect_kernel/repros/sectioning-frontmatter/acknowledgements/`.
use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

fn squash(xml: &str) -> String { xml.split_whitespace().collect::<Vec<_>>().join(" ") }

/// Every `<acknowledgements …>…</acknowledgements>` of the squashed XML, in document order.
fn acknowledgements(xml: &str) -> Vec<String> {
  let xml = squash(xml);
  let mut found = Vec::new();
  let mut rest = xml.as_str();
  while let Some(start) = rest.find("<acknowledgements ") {
    let end = rest[start..]
      .find("</acknowledgements>")
      .expect("closed acknowledgements")
      + start;
    found.push(rest[start..end + "</acknowledgements>".len()].to_string());
    rest = &rest[end..];
  }
  found
}

/// The squashed XML from the first `</acknowledgements>` on: where the closing unit and the text after it went.
fn after_acknowledgements(xml: &str) -> String {
  let xml = squash(xml);
  xml[xml.find("</acknowledgements>").expect("acknowledgements")..].to_string()
}

/// The log's `Warning:` lines.
fn warnings(log: &str) -> Vec<&str> { log.lines().filter(|l| l.starts_with("Warning:")).collect() }

/// The Warning `end_acknowledgements` gives when `element` closed the acknowledgements before `\end{env}`.
fn end_warning(env: &str, element: &str) -> String {
  format!(
    "Warning:malformed:ltx:acknowledgements \\end{{{env}}}: <ltx:{element}> closed the acknowledgements before their \
     end; it and what follows stand after them"
  )
}

fn repro(name: &str) -> String {
  std::fs::read_to_string(format!(
    "{}/../tools/perfect_kernel/repros/sectioning-frontmatter/acknowledgements/{name}.tex",
    env!("CARGO_MANIFEST_DIR")
  ))
  .expect("read repro")
}

/// acmart's `{acks}` keeps a quote, an itemize, an enumerate, a description, a `\[…\]`, an `{equation}`, a list
/// holding a quote, a block first and a block last, each with the text after it; a two-paragraph ack keeps its one
/// run of text (no `ltx:p` beside bare text). Witness 0807.1196 (aa, a quote).
#[test]
fn acks_holds_quote_list_and_display() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/acknowledgements/acks_holds_quote_list_and_display.tex"
    ),
    None,
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    acknowledgements(&xml),
    [
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements1"> We thank Alice.<quote> <p>Quoted thanks.</p> </quote>And Bob. </acknowledgements>"#,
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements2"> We thank:<itemize xml:id="S1.I1"> <item xml:id="S1.I1.i1"> <tags> <tag>•</tag> <tag role="autoref">item </tag> <tag role="typerefnum">1st item</tag> </tags> <para xml:id="S1.I1.i1.p1"> <p>Carol</p> </para> </item> </itemize>for help. </acknowledgements>"#,
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements3"> We thank:<enumerate xml:id="S1.I2"> <item xml:id="S1.I2.i1"> <tags> <tag>(1)</tag> <tag role="autoref">item 1</tag> <tag role="refnum">1</tag> <tag role="typerefnum">item 1</tag> </tags> <para xml:id="S1.I2.i1.p1"> <p>Dan</p> </para> </item> </enumerate>for help. </acknowledgements>"#,
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements4"> We thank:<description xml:id="S1.I3"> <item xml:id="S1.I3.ix1"> <tags> <tag><text font="bold">E: </text></tag> <tag role="autoref">item </tag> <tag role="typerefnum">item E</tag> </tags> <para xml:id="S1.I3.ix1.p1"> <p>Eve</p> </para> </item> </description>for help. </acknowledgements>"#,
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements5"> We thank Fay, <equation xml:id="S1.Ex1"> <Math mode="display" tex="a+b=c" text="a + b = c" xml:id="S1.Ex1.m1"> <XMath> <XMApp> <XMTok meaning="equals" role="RELOP">=</XMTok> <XMApp> <XMTok meaning="plus" role="ADDOP">+</XMTok> <XMTok font="italic" role="UNKNOWN">a</XMTok> <XMTok font="italic" role="UNKNOWN">b</XMTok> </XMApp> <XMTok font="italic" role="UNKNOWN">c</XMTok> </XMApp> </XMath> </Math> </equation>and Gus. </acknowledgements>"#,
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements6"> We thank Hal, <equation xml:id="S1.E1"> <tags> <tag>(1)</tag> <tag role="autoref">Equation 1</tag> <tag role="refnum">1</tag> </tags> <Math mode="display" tex="d=e" text="d = e" xml:id="S1.E1.m1"> <XMath> <XMApp> <XMTok meaning="equals" role="RELOP">=</XMTok> <XMTok font="italic" role="UNKNOWN">d</XMTok> <XMTok font="italic" role="UNKNOWN">e</XMTok> </XMApp> </XMath> </Math> </equation>and Ivy. </acknowledgements>"#,
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements7"> We thank:<itemize xml:id="S1.I4"> <item xml:id="S1.I4.i1"> <tags> <tag>•</tag> <tag role="autoref">item </tag> <tag role="typerefnum">1st item</tag> </tags> <para xml:id="S1.I4.i1.p1"> <p>Jo</p> <quote> <p>inner</p> </quote> </para> </item> </itemize>done. </acknowledgements>"#,
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements8"> <quote> <p>Quoted first.</p> </quote>Then text. </acknowledgements>"#,
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements9"> Text first.<quote> <p>Quoted last.</p> </quote></acknowledgements>"#,
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements10"> We thank Kim. We also thank Lee. </acknowledgements>"#,
    ],
    "{xml}"
  );
}

/// A `\section*`, a `\paragraph`, a `{thebibliography}` or a `{figure}` in acmart's `{acks}` closes the element; the
/// end passes with one Warning naming it, and the unit and the text after it follow the acknowledgements, each once.
/// Witnesses 2402.11895 (`\section*`), 0709.0411 (a bibliography), 1904.01687 (figures).
#[test]
fn acks_end_passes_after_a_unit_that_closed_it() {
  for (name, element, acks, after) in [
    (
      "acks_end_after_section_star_warns",
      "section",
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements1"> We thank the referees. </acknowledgements>"#,
      r#"</acknowledgements> </section> <section xml:id="Sx1"> <title>Supplementary Material</title> <para xml:id="Sx1.p1"> <p>We provide replication code. After acks.</p> </para> </section> </document>"#,
    ),
    (
      "acks_end_after_paragraph_warns",
      "paragraph",
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements1"> We thank the referees. </acknowledgements>"#,
      r#"</acknowledgements> <paragraph inlist="toc" xml:id="S1.SS0.SSS0.Px1"> <title>Funding</title> <para xml:id="S1.SS0.SSS0.Px1.p1"> <p>Grant one. After acks.</p> </para> </paragraph> </section> </document>"#,
    ),
    (
      "acks_end_after_thebibliography_warns",
      "bibliography",
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements1"> We thank the referees. </acknowledgements>"#,
      r#"</acknowledgements> </section> <bibliography inlist="toc" xml:id="bib"> <title>References</title> <biblist> <bibitem key="a" xml:id="bib.bib1"> <tags> <tag role="number">1</tag> <tag role="refnum">[1]</tag> <tag role="key">a</tag> </tags> <bibblock> A. Author, Title.</bibblock> </bibitem> </biblist> </bibliography> <para xml:id="p1"> <p>After acks.</p> </para> </document>"#,
    ),
    (
      "acks_end_after_figure_warns",
      "figure",
      r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements1"> We thank the referees and </acknowledgements>"#,
      r#"</acknowledgements> <figure inlist="lof" placement="h" xml:id="S1.F1"> <tags> <tag>Figure 1</tag> <tag role="autoref">Figure 1</tag> <tag role="refnum">1</tag> <tag role="typerefnum">Figure 1</tag> </tags> <p align="center">FigBody</p> <toccaption class="ltx_centering"><tag close=" ">1</tag>Fig cap</toccaption> <caption class="ltx_centering"><tag close=": ">Figure 1</tag>Fig cap</caption> </figure> <para xml:id="S1.p2"> <p>the funders. After acks.</p> </para> </section> </document>"#,
    ),
  ] {
    let (log, xml) = convert_with(&repro(name), None);
    assert_eq!(error_count(&log), 0, "{name}: {log}");
    assert_eq!(
      warnings(&log),
      [end_warning("acks", element)],
      "{name}: {log}"
    );
    assert_eq!(acknowledgements(&xml), [acks], "{name}: {xml}");
    assert_eq!(after_acknowledgements(&xml), after, "{name}: {xml}");
  }
}

/// The bindings' ends share the kernel's: aa's `{acknowledgements}` keeps a quote and reports a bibliography (0807.1196,
/// 0709.0411); svjour3's keeps a list and reports a `\section*`; revtex's tolerant close now reports the bibliography
/// it passed over silently (2202.04803); emulateapj's `\acknowledgments` command keeps a quote and the text after it.
#[test]
fn acknowledgements_bindings_keep_blocks_and_report_their_end() {
  for (name, warning, acks) in [
    (
      "aa_acknowledgements_quote_then_bibliography",
      Some(("acknowledgements", "bibliography")),
      vec![
        r#"<acknowledgements inlist="toc" name="Acknowledgements" xml:id="S1.acknowledgements1"> We thank the referee, in Cicero’s words: <quote> <p>Patientia est honestatis causa.</p> </quote></acknowledgements>"#,
        r#"<acknowledgements inlist="toc" name="Acknowledgements" xml:id="S1.acknowledgements2"> We thank the archive. </acknowledgements>"#,
      ],
    ),
    (
      "svjour3_acknowledgements_list_then_section_star",
      Some(("acknowledgements", "section")),
      vec![
        r#"<acknowledgements inlist="toc" name="Acknowledgements" xml:id="S1.acknowledgements1"> We thank:<itemize xml:id="S1.I1"> <item xml:id="S1.I1.i1"> <tags> <tag>•</tag> <tag role="typerefnum">1st item</tag> </tags> <para xml:id="S1.I1.i1.p1"> <p>Alice</p> </para> </item> </itemize>for help. </acknowledgements>"#,
        r#"<acknowledgements inlist="toc" name="Acknowledgements" xml:id="S1.acknowledgements2"> We thank Bob. </acknowledgements>"#,
      ],
    ),
    (
      "revtex_acknowledgments_bibliography_now_warns",
      Some(("acknowledgments", "bibliography")),
      vec![
        r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements1"> We thank the referees. </acknowledgements>"#,
      ],
    ),
    ("emulateapj_acknowledgments_quote_stays", None, vec![
      r#"<acknowledgements aria:label="Acknowledgments" aria:role="group" inlist="toc" xml:id="S1.acknowledgements1">We thank Alice.<quote> <p>Quoted thanks.</p> </quote>And Bob too. </acknowledgements>"#,
    ]),
  ] {
    let (log, xml) = convert_with(&repro(name), None);
    assert_eq!(error_count(&log), 0, "{name}: {log}");
    let expected: Vec<String> = warning
      .map(|(env, el)| end_warning(env, el))
      .into_iter()
      .collect();
    assert_eq!(warnings(&log), expected, "{name}: {log}");
    assert_eq!(acknowledgements(&xml), acks, "{name}: {xml}");
  }
}

/// apa.cls's `\acknowledgements{…}`, a frontmatter item: a quote and a list stay in it, where they and the text after
/// them fell into the document unreported; its paragraph break stays a line break (OD #766). The list is the class's own,
/// with its `$\bullet$` (apa.cls:404-416, `\let\itemize=\APAitemize`; OD #1589).
#[test]
fn frontmatter_acknowledgements_item_holds_blocks() {
  let (log, xml) = convert_with(&repro("apa_acknowledgements_hold_a_quote_and_a_list"), None);
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(
    warnings(&log),
    [
      r#"Warning:latex:(apa)  Class apa Warning: Using BibTeX with apacite for citations and references    "#
    ],
    "{log}"
  );
  assert_eq!(
    acknowledgements(&xml),
    [
      r#"<acknowledgements inlist="toc" name="Author Note" xml:id="acknowledgements1">We thank the funding agency: <quote> <p>Quoted thanks.</p> </quote> and the referees. <break/>Correspondence to: <itemize> <item xml:id="S0.I1.i1"> <tags> <tag><Math mode="inline" tex="\bullet" text="bullet" xml:id="S0.I1.i1.m1"> <XMath> <XMTok name="bullet" role="MULOP">∙</XMTok> </XMath> </Math></tag> <tag role="typerefnum">1st item</tag> </tags> <para xml:id="S0.I1.i1.p1"> <p>A. Author</p> </para> </item> </itemize> at the address.</acknowledgements>"#,
    ],
    "{xml}"
  );
}
