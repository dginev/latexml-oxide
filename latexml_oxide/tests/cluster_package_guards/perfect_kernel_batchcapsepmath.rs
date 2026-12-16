//! Guards for CAPSEPMATH: a caption label separator holding math (caption3.sty:746-766 `\DeclareCaptionLabelSeparator`,
//! typeset between label and text, :1688-1699) is typeset in the caption's tag, as an `\lx@tag` open or close with no
//! attribute form is (`Digested::attribute_form_is_source`); a text separator stays the tag's `close`; an empty label
//! leaves no tag (caption3.sty:1673-1675). Witness 2406.16860 (cambrian.cls:325 `{ $\vert$ }`: "Figure N $|$").
//! Repros under `tools/perfect_kernel/repros/captions-floats/`.
use latexml::util::test::{convert_with, xml_elements};

/// The inside of each `<caption>`, in document order.
fn caption_contents(xml: &str) -> Vec<String> {
  xml_elements(xml, "caption", &[])
    .iter()
    .map(|c| {
      c.split_once('>')
        .map_or("", |(_, rest)| rest)
        .trim_end_matches("</caption>")
        .to_string()
    })
    .collect()
}

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The math separators (`$…$`, `\(…\)`, `{\boldmath$…$}`, `\ensuremath`) are the tag's last items, math as pdflatex
/// sets it ("Figure 1 | Pipe."); `\textbar`, `colon` and `quad` keep their `close`.
#[test]
fn caption_separator_holding_math_is_typeset_in_the_tag() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/captions-floats/caption_separator_holding_math_is_typeset.tex"
    ),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let tag = |label: &str, math: &str| {
    format!(r#"<tag>{label}<Math mode="inline" {math}</XMath></Math> </tag>"#)
  };
  assert_eq!(caption_contents(&xml), [
    tag(
      "Figure 1 ",
      r#"tex="|" text="|" xml:id="S0.F1.m1"><XMath xml:id="S0.F1.m1.1"><XMTok role="VERTBAR" stretchy="false">|</XMTok>"#
    ) + "Pipe.",
    tag(
      "Table 1 ",
      r#"tex="|" text="|" xml:id="S0.T1.m1"><XMath xml:id="S0.T1.m1.1"><XMTok role="VERTBAR" stretchy="false">|</XMTok>"#
    ) + "Paren.",
    tag(
      "Figure 2 ",
      r#"tex="|" text="|" xml:id="S0.F2.m1"><XMath xml:id="S0.F2.m1.1"><XMTok font="bold" role="VERTBAR" stretchy="false">|</XMTok>"#
    ) + "Bold.",
    tag(
      "Figure 3",
      r#"tex="\cdot" text="cdot" xml:id="S0.F3.m1"><XMath xml:id="S0.F3.m1.1"><XMTok name="cdot" role="MULOP">⋅</XMTok>"#
    ) + "Ens.",
    r#"<tag close=" | ">Figure 4</tag>Bar."#.to_string(),
    r#"<tag close=": ">Figure 5</tag>Colon."#.to_string(),
    "<tag close=\"\u{2003}\">Figure 6</tag>Quad.".to_string(),
  ]);
}

/// An empty label leaves no tag, its typeset open and close included, as caption3 sets the separator to `none` for a
/// zero-width label (caption3.sty:1673-1675): `labelformat=empty` globally and for one type, and `\lx@tag[($a$][)]{}`.
/// A typeset part beside a label stays (`(<Math>a</Math> x)`), as do the non-math ones (`\textsuperscript`, `\newline`).
#[test]
fn caption_empty_label_drops_its_typeset_separator() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/captions-floats/caption_empty_label_drops_its_typeset_separator.tex"
    ),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(caption_contents(&xml), [
    r#"C<tag close=")">(<Math mode="inline" tex="a" text="a" xml:id="m1"><XMath xml:id="m1.1"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMath></Math> x</tag>D"#,
    "AB",
    r#"P<tag close=")"><text font="bold" xml:id="fig3.2">(<Math mode="inline" tex="a" text="a" xml:id="m3"><XMath xml:id="m3.1"><XMTok font="italic" role="UNKNOWN">a</XMTok></XMath></Math><rule height="3.0pt" width="3.0pt"/></text></tag>Q"#,
    "EmptyLabel.",
    "FigEmpty.",
    "<tag>Table\u{a0}1 <Math mode=\"inline\" tex=\"|\" text=\"|\" xml:id=\"S0.T1.m1\"><XMath xml:id=\"S0.T1.m1.1\"><XMTok role=\"VERTBAR\" stretchy=\"false\">|</XMTok></XMath></Math> </tag>TabKept.",
    "<tag>Figure\u{a0}3<sup xml:id=\"S0.F3.2\">†</sup></tag>Sup.",
    "<tag>Figure\u{a0}4:<break/></tag>Brk.",
  ]);
}
