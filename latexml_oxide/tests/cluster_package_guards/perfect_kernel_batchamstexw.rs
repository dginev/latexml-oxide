//! Guards for the AMSTEXW batch: AMS-TeX's `\W@`, its `\Sb … \endSb` scripts and a first line `%&amstex`
//! (repros under `tools/perfect_kernel/repros/amstex/`).
use super::perfect_kernel_batch46::{convert_with, error_count, warning_count};

/// The text of every `<tag>` element, in document order.
fn texts_of(xml: &str, tag: &str) -> Vec<String> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name(tag))
    .map(|n| {
      n.descendants()
        .filter_map(|d| d.text().filter(|_| d.is_text()))
        .collect()
    })
    .collect()
}

/// The `text` attribute of every `<Math>` outside an alignment's cells (a `MathFork`'s branch), in document order.
fn formula_texts(xml: &str) -> Vec<String> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name("Math") && !n.ancestors().any(|a| a.has_tag_name("td")))
    .filter_map(|n| n.attribute("text").map(str::to_string))
    .collect()
}

fn convert_clean(tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  xml
}

/// amstex.tex:51-52 `\W@` (`\immediate\write\sixt@@n`) and `\CR@`, which macro files pasted after `\input amstex`
/// call: Degtyarev's label.def (math0606311, a PushbackLimit Fatal after the undefined `\W@`), an amsppt.sty copy
/// (1004.3941). Perl's pool defines neither (KNOWN_PERL_ERRORS #1366).
#[test]
fn batchamstexw_w_at_writes_to_the_terminal() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/amstex/amstex_w_at_writes_to_the_terminal.tex"
  ));
  assert_eq!(texts_of(&xml, "p"), ["Text after the messages."], "{xml}");
}

/// amstex.tex:491-498 and amstex.sty:855-867: `\Sb … \endSb` (`\Sp`, `\begin{Sb} … \end{Sb}`) is a script whose rows
/// are an alignment of its own, so its `\\` stays in the script: the AMS-TeX pool's (cond-mat0003158) and the
/// amstex.sty binding's under `\documentstyle{amsart}` (1111.3091, q-alg9603025: TooManyErrors in an `align`). Perl
/// read it as a generalized fraction over the rest of the formula (KNOWN_PERL_ERRORS #1365).
#[test]
fn batchamstexw_sb_is_a_script_of_its_own() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/amstex/amstex_sb_rows_in_an_alignment.tex"
  ));
  assert_eq!(
    formula_texts(&xml),
    [
      "x = (sum _ (list@(Array[[i element-of I], [j < k]])))@(a _ (i * j))",
      "y = (product ^ (list@(Array[[n]])))@(b _ n) + ((sum _ (list@(Array[[p]]))) ^ L)@(c _ p)",
      "(sum _ (list@(Array[[i], [j]])))@(x _ (i * j))",
    ],
    "{xml}"
  );
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/amstex/amstex_sty_sb_environment_in_align.tex"
  ));
  assert_eq!(
    formula_texts(&xml),
    [
      "x = (sum _ (list@(Array[[i element-of I], [j < k]])))@(a _ (i * j))",
      "y = (sum _ (list@(Array[[p], [q]])))@(b _ (p * q))",
    ],
    "{xml}"
  );
}

/// amstex.tex:489: the AMS-TeX pool's `\Sb` opens with `\vspace@`, so a `\vspace` between its rows is a skip, not an
/// undefined command whose argument is typeset (amstex.sty:855 has none, so the LaTeX route leaves `\vspace` LaTeX's).
#[test]
fn batchamstexw_sb_takes_a_vspace_between_rows() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/amstex/amstex_sb_vspace_between_rows.tex"
  ));
  let formulas = formula_texts(&xml);
  assert_eq!(formulas.len(), 1, "{xml}");
  assert!(
    formulas[0].starts_with("(sum _ (list@(Array[[i]")
      && formulas[0].contains("[j]]")
      && !formulas[0].contains('2'),
    "{xml}"
  );
}

/// A first line `%&amstex` starts the document from the AMS-TeX format, as pdftex does (web2c `parse_first_line`):
/// q-alg9501008 has no `\input amstex` (TooManyErrors). Perl reads the line as a comment (OD #1194).
#[test]
fn batchamstexw_format_line_loads_amstex() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/amstex/amstex_format_line_loads_amstex.tex"
  ));
  assert_eq!(
    formula_texts(&xml),
    [
      "x = (sum _ (list@(Array[[i], [j]])))@(a _ (i * j))",
      "y = [one]",
    ],
    "{xml}"
  );
  assert_eq!(texts_of(&xml, "note"), ["1 A note."], "{xml}");
  // With `\documentstyle{amsppt}` (a LaTeX document to `compile_route`): the format is read in the document's scope,
  // so the `\TagsOnRight` before the style holds (a session-time load left the tags on the left).
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/amstex/amstex_format_line_then_amsppt.tex"
  ));
  assert_eq!(
    formula_texts(&xml),
    [
      "x element-of R",
      "x",
      "(sum _ (list@(Array[[i], [j]])))@(a _ (i * j))"
    ],
    "{xml}"
  );
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  assert_eq!(doc.root_element().attribute("class"), None, "{xml}");
}
