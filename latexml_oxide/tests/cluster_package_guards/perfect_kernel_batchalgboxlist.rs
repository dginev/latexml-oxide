//! Red/green guards for batch ALGBOXLIST: an algorithmic `\item` inside a box within the listing is a line of the list
//! in the box, so it opens a listing of its own there (algorithmic_sty.rs `close_or_nest_algorithmic_line`). Each guard
//! converts its repro under `tools/perfect_kernel/repros/package-bindings/` (pdflatex: 0 errors) and reads every line of
//! the document in order. Distinct paths: a drawn tcolorbox (its `svg:foreignObject`), nested minipages (the capture
//! inside a capture, whose hoist erred), two lines in one box, the `\item[label]` constructor, and a `{quote}` (an
//! element that is no box: the nested listing auto-closes with it).
use latexml::util::test::convert_files_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $name,
      ".tex"
    ))
  };
}

/// Every `ltx:listingline` in document order as `<listings above it> <the box it sits in, or -> <tag> | <its text>`:
/// the tag is the first `ltx:tag`'s text, the text the line's own, without its tags and without the lines of a
/// listing nested in it; the box is the outermost `inline-block`, `block`, `quote` or `foreignObject` between the line
/// and the listing above it.
fn lines(xml: &str) -> Vec<String> {
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  doc
    .descendants()
    .filter(|n| n.has_tag_name("listingline"))
    .map(|line| {
      let depth = line
        .ancestors()
        .filter(|a| a.has_tag_name("listing"))
        .count();
      let boxed = line
        .ancestors()
        .skip(1)
        .take_while(|a| !a.has_tag_name("listingline"))
        .filter(|a| {
          ["inline-block", "block", "quote", "foreignObject"].contains(&a.tag_name().name())
        })
        .last()
        .map_or("-", |b| b.tag_name().name());
      let tag = line
        .descendants()
        .find(|t| t.has_tag_name("tag"))
        .filter(|t| t.ancestors().find(|a| a.has_tag_name("listingline")) == Some(line))
        .map(|t| {
          t.descendants()
            .filter(|d| d.is_text())
            .filter_map(|d| d.text())
            .collect::<String>()
        })
        .unwrap_or_default();
      let text: String = line
        .descendants()
        .filter(|d| d.is_text())
        .filter(|d| {
          d.ancestors()
            .take_while(|a| *a != line)
            .all(|a| !a.has_tag_name("tags") && !a.has_tag_name("listing"))
        })
        .filter_map(|d| d.text())
        .collect();
      format!(
        "{depth} {boxed} {tag} | {}",
        text.split_whitespace().collect::<Vec<_>>().join(" ")
      )
    })
    .collect()
}

fn convert(tex: &str) -> (String, Vec<String>) {
  let (log, xml) = convert_files_with(tex, &[], Some(PRELOAD));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  (xml.clone(), lines(&xml))
}

/// A tcolorbox holding a `\STATE` (2503.15111, 2504.11903, 2510.04507): the line went into the box's capture
/// (`<ltx:listingline> isn't allowed in <ltx:_CaptureBlock_>`); it is line 2 of a listing in the drawn frame. The
/// `\newtcolorbox` after a `\STATE` (2504.11903's shape) is the same path: that line holds the box.
#[test]
fn algorithmic_state_in_a_tcolorbox_opens_a_listing_in_it() {
  let (_, got) = convert(repro!(
    "algorithmic_state_in_a_flow_box_opens_a_listing_in_it"
  ));
  assert_eq!(got, [
    "1 - 1: | Before box;",
    "2 foreignObject 2: | Inside one;"
  ]);
  let (_, got) = convert(repro!(
    "algorithmic_state_in_a_newtcolorbox_opens_a_listing_in_it"
  ));
  assert_eq!(got, [
    "1 - 1: | Before box;",
    "1 - 2: | Step",
    "2 foreignObject 3: | Inside one;"
  ]);
}

/// Nested minipages (2409.16392's boxes): the lines in the inner capture were hoisted out past the outer one, still
/// open (`Attempt to close ltx:_CaptureBlock_`); now they are lines 2 and 3 of a listing inside the inner box.
#[test]
fn algorithmic_states_in_nested_minipages() {
  let (xml, got) = convert(repro!(
    "algorithmic_state_in_nested_minipages_opens_a_listing_in_them"
  ));
  assert_eq!(got, [
    "1 - 1: | Before box;",
    "2 inline-block 2: | Inside one;",
    "2 inline-block 3: | Inside two;",
    "1 - 4: | After box;"
  ]);
  // The nested listing is the inner minipage's whole content (each line's text after the `\ALC@tlm` en space).
  latexml::util::test::assert_element(
    &xml,
    "inline-block",
    &[r#"xml:id="alg1.l1.2.1.1""#],
    &r#"<inline-block class="ltx_minipage" vattach="middle" width="345.0pt" xml:id="alg1.l1.2.1.1">
      <listing xml:id="alg1.l1.2.1.1.1">
        <listingline cssstyle="--ltx-line-indent:0.5em" xml:id="alg1.l2"><tags>
            <tag><text fontsize="80%" xml:id="alg1.l2.1">2:</text></tag>
            <tag role="refnum">2</tag>
          </tags> Inside one;
</listingline>
        <listingline cssstyle="--ltx-line-indent:0.5em" xml:id="alg1.l3"><tags>
            <tag><text fontsize="80%" xml:id="alg1.l3.1">3:</text></tag>
            <tag role="refnum">3</tag>
          </tags> Inside two;
</listingline>
      </listing>
    </inline-block>"#
      .replace(" Inside", "\u{2002}Inside"),
  );
}

/// Two lines in one titled tcolorbox in an `{algorithm}` float (2503.15111, 2510.04507): both in the frame,
/// numbered 2: and 3:, and the next `\STATE` after the box closes line 1.
#[test]
fn algorithmic_two_states_in_a_titled_tcolorbox() {
  let (_, got) = convert(repro!("algorithmic_two_states_in_a_titled_tcolorbox"));
  assert_eq!(got, [
    "1 - 1: | Before box; Extra",
    "2 foreignObject 2: | Inside one;",
    "2 foreignObject 3: | Inside two;",
    "1 - 4: | After box;"
  ]);
}

/// `\REQUIRE` is `\item[\algorithmicrequire]`, the labelled constructor: the same rule.
#[test]
fn algorithmic_require_in_a_minipage() {
  let (_, got) = convert(repro!("algorithmic_require_in_a_minipage"));
  assert_eq!(got, [
    "1 - 1: | Before box;",
    "2 inline-block Require: | Inside input",
    "2 inline-block 2: | Inside one;"
  ]);
}

/// A `{quote}` is an element but no box: its close did not auto-close the nested listing (`Closing tag "ltx:quote"
/// whose open descendents do not auto-close`); the nested listing and its lines auto-close with it. The `2:` pins row
/// ALGQUOTELABEL's divergence: TeX's trivlist prints no label there ("1: Before quote; / Inside one; / 3: After quote;").
#[test]
fn algorithmic_state_in_a_quote() {
  let (_, got) = convert(repro!("algorithmic_state_in_a_quote"));
  assert_eq!(got, [
    "1 - 1: | Before quote;",
    "2 inline-block 2: | Inside one;",
    "1 - 3: | After quote;"
  ]);
}
