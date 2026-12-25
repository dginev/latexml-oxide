//! What the number of a raw counter step (`\refstepcounter` that no constructor took) does to the object its `\label`
//! names: `ltx:tags` with the step's reference forms, printing nothing
//! ([`Document::take_raw_refstep_number`]).

use super::*;
use crate::binding::counter::dialect::raw_refstep_began;

/// On an item's `ltx:tags` whose `\item[…]` holds the step: how many reference forms stand there, the step's. Those the
/// item adds after them name its label (`\item[\refstepcounter{equation}(\theequation)\label{a}]`, 1104.5472).
const STEP_FORMS: &str = "_step_forms";

fn reference_forms(tags: &Node) -> Vec<Node> {
  let mut forms = tags.get_child_elements();
  forms.retain(|tag| tag.has_attribute("role"));
  forms
}

fn numbered(tags: &Node) -> bool {
  reference_forms(tags).iter().any(|tag| {
    tag
      .get_attribute("role")
      .is_some_and(|role| role == "refnum")
  })
}

/// Whether the step numbers `unit`, a unit with a heading that no label names yet: it was made before the unit began
/// (`\refstepcounter{supp}\section*{A. Proofs}\label{a}`, 2607.25933, 2102.13606) or right after the heading,
/// with nothing below it yet (2605.02682). One made further down numbers something in the text.
fn is_beside_heading(unit: &Node, serial: i64) -> bool {
  if unit.has_attribute("labels") {
    return false;
  }
  let id = unit.get_attribute_ns("id", XML_NS);
  if id.is_some_and(|id| raw_refstep_began(&id, serial)) {
    return true;
  }
  let heading = [pin!("ltx:title"), pin!("ltx:toctitle"), pin!("ltx:tags")];
  unit.get_child_nodes().iter().all(|child| {
    let element = child.get_type() == Some(NodeType::ElementNode);
    (element && heading.contains(&get_node_qname(child))) || child.get_content().trim().is_empty()
  })
}

impl Document {
  /// A closed note, which no label after it names: LaTeX sets its `\@currentlabel` inside the note (latex.ltx
  /// `\@footnotetext`; `Text\footnote{n} more.\label{a}`, 2404.10624, cs0109010; `\todo`, `\footnotemark[2]`), but
  /// for the label of a raw step, whose number it takes (`\footnote{n}\addtocounter{footnote}{-1}
  /// \refstepcounter{footnote}\label{a}`, 2209.03441; `\refstepcounter{footnote}\footnotetext{n}\label{a}`).
  pub(super) fn is_closed_note(&self, node: &Node) -> bool {
    get_node_qname(node) == pin!("ltx:note") && !self.is_open_node(node)
  }

  /// A float still open that has no id, which one with a numbered caption of its own has from its start: its close
  /// makes one.
  pub(super) fn is_open_uncaptioned_float(&self, node: &Node) -> bool {
    let qname = get_node_qname(node);
    [pin!("ltx:figure"), pin!("ltx:table"), pin!("ltx:float")].contains(&qname)
      && !node.has_attribute_ns("id", XML_NS)
      && self.is_open_node(node)
  }

  /// Whether `target`, which has no `ltx:tags`, may show the step's number to references: `Some(alone)`, `alone` where
  /// it keeps the labels of this step only (a box drawn as a picture). A unit stays open to the labels that follow an
  /// equation or a figure in it, and so does a float.
  pub(super) fn may_take_step_number(&self, target: &Node, serial: i64) -> Option<bool> {
    let qname = get_node_qname(target);
    // (the document would lend the number to every unnumbered target in it)
    if !can_contain_qsym(qname, pin!("ltx:tags")) || qname == pin!("ltx:document") {
      return None;
    }
    if can_contain_qsym(qname, pin!("ltx:title")) {
      return is_beside_heading(target, serial).then_some(false);
    }
    Some(!self.is_open_uncaptioned_float(target))
  }

  /// Whether the step's number is that of `target`, which has `own_tags`: an item or a note whatever it prints, as
  /// `\@currentlabel` is the later step's (2105.02599, math9607226 `\item[…]`), and an unnumbered theorem beside its
  /// heading (1405.4426). One labelled before keeps what that label names (2407.04428: item (ii), then a step's 4.1).
  fn is_numbered_by_step(target: &Node, own_tags: &Node, serial: i64) -> bool {
    let qname = get_node_qname(target);
    if [pin!("ltx:item"), pin!("ltx:inline-item"), pin!("ltx:note")].contains(&qname) {
      return !target.has_attribute("labels");
    }
    can_contain_qsym(qname, pin!("ltx:title"))
      && !numbered(own_tags)
      && is_beside_heading(target, serial)
  }

  /// The step's reference forms (its `tags`) in the place of those in `own_tags`, where the step numbers `target`.
  pub(super) fn number_by_step(
    &mut self,
    target: &Node,
    mut own_tags: Node,
    step: &RawRefstep,
  ) -> Result<()> {
    if !Self::is_numbered_by_step(target, &own_tags, step.serial) {
      return Ok(());
    }
    for form in reference_forms(&own_tags) {
      self.remove_node(form);
    }
    self.add_reference_forms(target, own_tags.clone(), &step.tags)?;
    let count = reference_forms(&own_tags).len();
    own_tags.set_attribute(STEP_FORMS, &count.to_string())?;
    Ok(())
  }

  /// `node`, labelled, closes: the reference forms its label made after the step's go (`STEP_FORMS`).
  pub fn settle_step_forms(&mut self, node: &Node) {
    for tags in node.get_child_elements() {
      if let Some(count) = tags.get_attribute(STEP_FORMS) {
        let count = count.parse().unwrap_or(usize::MAX);
        for form in reference_forms(&tags).into_iter().skip(count) {
          self.remove_node(form);
        }
      }
    }
  }
}
