//! Pairing `\footnotemark` and `\footnotetext` (and endnote/tablenote siblings) through `Document`'s note index
//! rather than a whole-document XPath search per note (`latexml_core::document::notes`).

use std::{cell::Cell, sync::LazyLock};

use latexml_core::{
  common::xml::is_descendant_or_self,
  document::notes::{is_ltx_elem, is_ltx_note, normalize_note_mark},
};
use regex::Regex;

use crate::{base_utilities::one_note, prelude::*};

static NOTE_TEXT_END: LazyLock<Regex> = LazyLock::new(|| Regex::new("^(\\w+?)text$").unwrap());
static NOTE_MARK_END: LazyLock<Regex> = LazyLock::new(|| Regex::new("^(\\w+?)mark$").unwrap());

/// The bookkeeping attribute holding the footnote counter value a note stands for (`footnote_pairing`).
pub const FOOTNOTE_VALUE: &str = "_fnvalue";

/// The bookkeeping attribute of a note given its number as such (`footnote_pairing`).
pub const FOOTNOTE_GIVEN: &str = "_fngiven";

/// The bookkeeping attribute of a note numbered from the footnote counter in a class that sets the counter back after
/// its `\maketitle` (`footnote_pairing`).
const FOOTNOTE_COUNTED: &str = "_fncounted";

/// `same_count`'s pairing by the printed mark.
const BY_MARK: bool = false;
/// `same_count`'s pairing by the counter value.
const BY_VALUE: bool = true;

thread_local! {
  /// Candidate notes inspected by `footnote_partners` on this thread; guards assert O(N) scaling.
  static FOOTNOTE_PARTNER_CHECKS: Cell<usize> = const { Cell::new(0) };
}

/// How many candidate notes `footnote_partners` inspected on this thread (for work-counting guards).
pub fn footnote_partner_checks() -> usize { FOOTNOTE_PARTNER_CHECKS.with(Cell::get) }

/// Pair a note's mark and text: Perl's `relocateFootnote` (latex_constructs.pool.ltxml:498-510)
/// matches their `mark`s exactly; here spaces are ignored, so a mark printed as set
/// (`\tablenotemark{c, d}`, deluxetable_sty.rs `shown_mark`) pairs with the text given `c,d`. A
/// counter's mark has no space, so a `\footnotemark`'s pairing is Perl's. A mark and a text that print no common
/// mark, one of them in the title block — or neither printing a mark (`title_block_partner`) —, pair by the footnote
/// counter value they stand for (`_fnvalue`, `footnote_pairing`): article's title block marks
/// `\footnotemark[2]` "†" where a `\footnotetext[2]` after `\maketitle` prints "2" (2505.14146; pdflatex prints the
/// two apart, the author pairs them), a class whose title marks are not known (siamltex: 1406.0089, 1503.07490);
/// 2002.11721's sixth is "‖" on both sides since `\fnsymbol` reads `\@fnsymbol`. Either way a mark and a text on the
/// two sides of a class's counter reset after `\maketitle` pair only as `same_count` admits. Comparing marks in Rust
/// avoids the XPath literal syntax error on marks containing `'` (KNOWN_PERL_ERRORS #1060, #1701,
/// OXIDIZED_DESIGN_DIVERGENCES #851).
///
/// A mark in a footnote's text looks for no text (latex.ltx:17632-17637), so a copied text's marks end: 2302.13206 1805.05002
/// 2207.08597 2310.00924 1704.00438 2508.12977 2210.14006 1608.07006, and 2601.08727 (a mark of another text).
pub fn relocate_footnote(document: &mut Document, node: &mut Node) -> Result<()> {
  let role = node.get_attribute("role").unwrap_or_default();
  if let Some(caps) = NOTE_TEXT_END.captures(&role) {
    document.record_note(node);
    let notetype = caps.get(1).map_or("", |m| m.as_str());
    let mut marknotes = footnote_partners(document, node, notetype, "mark", true);
    // (the marks of one text in creators: one note, OD #1059 — `crate::base_utilities::one_note`)
    for marknote in &mut marknotes {
      relocate_footnote_aux(document, notetype, marknote, node)?;
    }
    let in_creators: Vec<Node> = marknotes
      .into_iter()
      .filter(|n| n.get_parent().is_some_and(|p| p.get_name() == "creator"))
      .collect();
    one_note(document, &in_creators)?;
  } else if let Some(caps) = NOTE_MARK_END.captures(&role)
    // (nor is the mark a name's request leaves where it printed, `\lx@frontmatter@namemark`: a body `\footnotetext[1]`
    // is not its text — 1304.5040, 2210.05617, 1812.11634 lost theirs to the settle step, OD #1061)
    && node.get_attribute("_namekeys").is_none()
  {
    document.record_note(node);
    let notetype = caps.get(1).map_or("", |m| m.as_str());
    if is_ltx_note(node) && is_outside_footnotes(node, notetype) {
      for mut textnote in footnote_partners(document, node, notetype, "text", false) {
        relocate_footnote_aux(document, notetype, node, &mut textnote)?;
      }
    }
  }
  Ok(())
}

/// At the document's end, each `\footnotetext` still without a mark goes to every mark of its number, wherever it stands: a
/// title's too, not yet in the document when the text was built (astro-ph9608198). Not to one in a note of the same number,
/// which prints it already; and a text inside a note only to marks inside that note.
pub(crate) fn relocate_inner_footnotes(document: &mut Document) -> Result<()> {
  for mut text in document.pending_footnote_texts() {
    let role = text.get_attribute("role").unwrap_or_default();
    let notetype = role.trim_end_matches("text");
    let home = nearest_ancestor_note(&text);
    let text_mark = text
      .get_attribute("mark")
      .map_or_else(String::new, |m| normalize_note_mark(&m));
    let text_value = text.get_attribute(FOOTNOTE_VALUE).unwrap_or_default();
    for mut marknote in footnote_partners(document, &text, notetype, "mark", false) {
      if home
        .as_ref()
        .is_none_or(|home| is_descendant_or_self(&marknote, home))
        && ancestors_with_same_number_enclose(&marknote, &text, &text_mark, &text_value)
      {
        relocate_footnote_aux(document, notetype, &mut marknote, &mut text)?;
      }
    }
  }
  Ok(())
}

/// Whether `node` has no ancestor `ltx:note` with `role` equal to `notetype` or `{notetype}text`.
fn is_outside_footnotes(node: &Node, notetype: &str) -> bool {
  let mut cur = node.get_parent();
  while let Some(anc) = cur {
    if is_ltx_note(&anc)
      && let Some(role) = anc.get_attribute("role")
      && (role == notetype
        || (role.len() == notetype.len() + 4
          && role.starts_with(notetype)
          && role.ends_with("text")))
    {
      return false;
    }
    cur = anc.get_parent();
  }
  true
}

/// Nearest ancestor `ltx:note` of `node`, matching XPath `ancestor::ltx:note[1]`.
fn nearest_ancestor_note(node: &Node) -> Option<Node> {
  let mut cur = node.get_parent();
  while let Some(anc) = cur {
    if is_ltx_note(&anc) {
      return Some(anc);
    }
    cur = anc.get_parent();
  }
  None
}

/// Every ancestor `ltx:note` of `marknote` with the same mark or counter value as `text` must enclose `text`
/// (and not be `text` itself), matching `relocate_inner_footnotes`'s `ancestor::ltx:note[same_number]` check.
fn ancestors_with_same_number_enclose(
  marknote: &Node,
  text: &Node,
  text_mark: &str,
  text_value: &str,
) -> bool {
  let mut cur = marknote.get_parent();
  while let Some(anc) = cur {
    if is_ltx_note(&anc) {
      let same_mark = anc
        .get_attribute("mark")
        .is_some_and(|m| normalize_note_mark(&m) == text_mark);
      let same_val = anc.get_attribute(FOOTNOTE_VALUE).as_deref() == Some(text_value);
      if (same_mark || same_val) && (anc == *text || !is_descendant_or_self(text, &anc)) {
        return false;
      }
    }
    cur = anc.get_parent();
  }
  true
}

/// The notes of `notetype`'s `kind` ("mark" or "text") that `node`, of the other kind, is one note with
/// (`relocate_footnote`): those printing its mark, else those of its counter value, in document order.
fn footnote_partners(
  document: &mut Document,
  node: &Node,
  notetype: &str,
  kind: &str,
  outside_only: bool,
) -> Vec<Node> {
  let target_role = s!("{notetype}{kind}");
  let node_series = node.get_attribute("_fnseries");
  let mut checked = 0usize;
  let mut partners = Vec::new();
  if let Some(mark) = node.get_attribute("mark") {
    let key = normalize_note_mark(&mark);
    // (a name's mark the frontmatter set after it, `_namemark`, or a request left, `_namekeys`, is no `\footnotemark`:
    // a body `\footnotetext[2]` is not its text, 2208.09944; 1304.5040, 2210.05617, 1812.11634)
    partners = document.notes_by_mark(&target_role, &key, &mut checked);
    partners.retain(|partner| {
      (!outside_only || is_outside_footnotes(partner, notetype))
        && partner.get_attribute("_fnseries") == node_series
        && same_count(node, partner, BY_MARK)
    });
  }
  if partners.is_empty()
    && let Some(value) = node.get_attribute(FOOTNOTE_VALUE)
  {
    let node_in_title = in_title_block(node);
    let node_blank_mark = !node_in_title
      && node
        .get_attribute("mark")
        .is_none_or(|mark| mark.trim().is_empty());
    partners = document.notes_by_value(&target_role, &value, &mut checked);
    partners.retain(|partner| {
      (!outside_only || is_outside_footnotes(partner, notetype))
        && partner.get_attribute("_fnseries") == node_series
        && title_block_partner_matches(node_in_title, node_blank_mark, partner)
        && same_count(node, partner, BY_VALUE)
    });
  }
  if checked > 0 {
    FOOTNOTE_PARTNER_CHECKS.with(|c| c.set(c.get() + checked));
  }
  partners
}

/// Whether `s` is empty after stripping XPath 1.0 whitespace (SP, TAB, LF, CR), matching `normalize-space(@mark)=''`.
fn is_xpath_blank(s: &str) -> bool { s.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r')) }

/// Whether the note is in the title block: in a creator, the document's title (not a section's: 1907.00457's
/// `\section{Results\footnotemark}` and the `\footnotetext` after it are one body note) or the date.
fn in_title_block(node: &Node) -> bool {
  let mut cur = node.get_parent();
  while let Some(anc) = cur {
    if anc.get_type() == Some(NodeType::ElementNode)
      && anc
        .as_readonly()
        .with_namespace_href(|href| href == Some(model::LTX_NAMESPACE))
    {
      let name = anc.get_name();
      if name == "creator" || name == "date" {
        return true;
      }
      if name == "title"
        && anc
          .get_parent()
          .is_some_and(|p| is_ltx_elem(&p, "document"))
      {
        return true;
      }
    }
    cur = anc.get_parent();
  }
  false
}

/// Whether a mark and a text that print the same mark (`BY_MARK`) or stand for the same counter value (`BY_VALUE`) are
/// one note (`relocate_footnote`), in a class that sets the footnote counter back to 0 after its `\maketitle`
/// (article.cls:190, :223, report.cls:196, :229): two notes on the same side of the reset (both in the title block, or
/// neither) count alike, as before; across it, a note numbered from the counter (`_fncounted`: no `[<n>]`,
/// `[\value{footnote}]`, `[\arabic{footnote}]`) has its side's count. So a value pairs across the reset only between two
/// notes that name it (`\footnotemark[2]` "†" and the body's `\footnotetext[2]` "2", 2505.14146), and a printed mark
/// unless both are counted: article's "C†" for `\footnotemark[\value{footnote}]` after two `\thanks` is not the body's
/// `\footnotetext[2]` "2 Body text two", and report's (title page) "B2" for a bare `\footnotemark` after a `\thanks` is
/// not the body's bare `\footnotetext` "2", which answers the body's own mark (pdflatex; review probes rev78o2 art2,
/// ttp3), while a title's bare `\footnotemark` "∗" and the body's `\footnotetext[1]` "∗" under `\fnsymbol` print one
/// note (2507.05750, 1405.7962; astro-ph9712060's `[\thealtnum]` on both sides, a counter of its own).
fn same_count(mark: &Node, text: &Node, by_value: bool) -> bool {
  let counted = |node: &Node| node.get_attribute(FOOTNOTE_COUNTED).is_some();
  let (mark_counted, text_counted) = (counted(mark), counted(text));
  if !(mark_counted || text_counted) || in_title_block(mark) == in_title_block(text) {
    return true;
  }
  !by_value && !(mark_counted && text_counted)
}

/// Whether `partner` may pair with `node` by counter value: one of the two is in the title block (article's
/// `\@fnsymbol` vs body numbers), or neither prints a mark (`{\renewcommand\thefootnote{}\footnotemark\footnotetext{…}}`,
/// 2606.03847). A body text and body mark of the same number printing different marks stay apart (rev78o f2).
fn title_block_partner_matches(node_in_title: bool, node_blank_mark: bool, partner: &Node) -> bool {
  node_in_title
    || in_title_block(partner)
    || (node_blank_mark
      && partner
        .get_attribute("mark")
        .is_none_or(|mark| is_xpath_blank(&mark)))
}

fn relocate_footnote_aux(
  document: &mut Document,
  notetype: &str,
  marknote: &mut Node,
  textnote: &mut Node,
) -> Result<()> {
  // Retire both notes from open buckets before changing marknote's role and unlinking textnote.
  document.retire_note(marknote);
  document.retire_note(textnote);
  // (a footnote before the text's own marks are copied into it)
  document.set_attribute(marknote, "role", notetype)?;
  document.append_clone(marknote, textnote.get_child_nodes())?;
  if let Some(labels) = textnote.get_attribute("labels") {
    document.generate_id(marknote, "")?;
    document.set_attribute(marknote, "labels", &labels)?;
  }
  document.safe_unlink(textnote.clone());
  Ok(())
}
