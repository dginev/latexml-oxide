//! A label under an author's own `\refstepcounter` that no element took: the step gets one, an empty `ltx:anchor` where
//! the label stands, as hyperref sets a destination at the step (OXIDIZED_DESIGN_DIVERGENCES #1591).

use super::*;

/// An empty `ltx:anchor`: a destination, which takes no room among a float's panels.
pub fn is_empty_anchor(node: &Node) -> bool {
  get_node_qname(node) == pin!("ltx:anchor")
    && node
      .get_child_nodes()
      .iter()
      .all(|child| get_node_qname(child) == pin!("ltx:tags"))
}

/// An empty anchor, or a paragraph that holds nothing else.
pub fn holds_only_anchors(node: &Node) -> bool {
  is_empty_anchor(node)
    || ([pin!("ltx:p"), pin!("ltx:para")].contains(&get_node_qname(node))
      && !node.get_child_elements().is_empty()
      && node
        .get_child_nodes()
        .iter()
        .all(|child| match child.get_type() {
          Some(NodeType::ElementNode) => holds_only_anchors(child),
          _ => child.get_content().trim().is_empty(),
        }))
}

/// The text of `node` without the numbers of its anchors, which references print and the page does not.
pub fn shown_text(node: &Node) -> String {
  match node.get_type() {
    Some(NodeType::ElementNode) if is_empty_anchor(node) => String::new(),
    Some(NodeType::ElementNode) => node.get_child_nodes().iter().map(shown_text).collect(),
    _ => node.get_content(),
  }
}

/// Whether `qname` may hold `child` in the output: not a capture, which stands for a box still to be placed.
fn may_hold(qname: SymStr, child: SymStr) -> bool {
  can_contain_qsym(qname, child) && !arena::with(qname, |name| name.contains("_Capture"))
}

/// Whether running text may stand in `qname`, in it or in a paragraph of it: not in a list (its items), a table (its
/// rows) or a group of equations, whose paragraphs stand between its displays.
fn holds_running_text(qname: SymStr) -> bool {
  let paragraph = |qname| qname == pin!("ltx:p") || qname == pin!("ltx:para");
  qname != pin!("ltx:equationgroup")
    && (can_contain_qsym(qname, pin!("ltx:anchor"))
      || can_contain_indirect(qname, pin!("ltx:anchor")).is_some_and(paragraph))
}

impl Document {
  /// Gives the raw step `serial`, which no element took, an `ltx:anchor` where its label stands
  /// ([`step_object`](Self::step_object) finds it for the labels after it), or, where none can stand, nothing: the label
  /// climbs ([`float_to_label_scoped`](Self::float_to_label_scoped)). `of_the_float`: the step is of the open float's type.
  pub fn anchor_step(&mut self, serial: i64, of_the_float: bool) -> Result<()> {
    if self.step_object(serial, StepKind::Raw).is_some() {
      return Ok(());
    }
    let Some(before) = self.anchor_place(of_the_float) else {
      return Ok(());
    };
    let mut anchor = match before {
      // (between paragraphs, as TeX's whatsit is: it waits for the next one, which it does not begin; tex.web §1094)
      None
        if let Some(mut place) = self
          .get_element()
          .filter(|at| !may_hold(get_node_qname(at), pin!("ltx:anchor"))) =>
      {
        let mut anchor = self.open_element_at(&mut place, "ltx:anchor", None, None)?;
        anchor.unlink_node();
        self.waiting_anchors.push((place, anchor.clone()));
        self.adopt_step(serial, StepKind::Raw, &anchor);
        return Ok(());
      },
      None => self.insert_element("ltx:anchor", Vec::new(), None)?,
      Some(mut element) => {
        let Some(mut parent) = element.get_parent() else {
          return Ok(());
        };
        let direct = can_contain_qsym(get_node_qname(&parent), pin!("ltx:anchor"));
        let name = if direct { "ltx:anchor" } else { "ltx:p" };
        let mut placed = self.open_element_at(&mut parent, name, None, None)?;
        placed.unlink_node();
        element.add_prev_sibling(&mut placed)?;
        let mut anchor = placed.clone();
        if !direct {
          anchor = self.open_element_at(&mut placed, "ltx:anchor", None, None)?;
          self.close_element_at(&mut anchor)?;
        }
        self.close_element_at(&mut placed)?;
        anchor
      },
    };
    self.generate_id(&mut anchor, "")?;
    self.adopt_step(serial, StepKind::Raw, &anchor);
    Ok(())
  }

  /// `qname` is about to open at `point`, where anchors may wait: they get a paragraph of their own before all but a
  /// paragraph (a box in an `ltx:para` begins one), what holds nothing (a `\newpage`'s `ltx:pagination`), and text's marks
  /// between paragraphs (`\index`).
  pub(super) fn anchors_before(&mut self, point: &Node, qname: &str) -> Result<()> {
    let (at, qname) = (get_node_qname(point), arena::pin(qname));
    let (p, para) = (pin!("ltx:p"), pin!("ltx:para"));
    let leaves_them = if qname == pin!("ltx:_CaptureBlock_") {
      at == para
    } else if can_contain_qsym(p, qname) {
      !can_contain_qsym(at, p)
    } else {
      let contents = model::get_tag_contents(qname);
      [p, para].contains(&qname) || contents.iter().all(|child| *child == pin!(""))
    };
    if !leaves_them {
      self.anchors_alone(point)?;
    }
    Ok(())
  }

  /// `node` opened where anchors may wait: they come first in an `ltx:p`, and wait on in an `ltx:para`.
  pub(super) fn anchors_into(&mut self, node: &mut Node) -> Result<()> {
    let (place, is_p) = (node.get_parent(), get_node_qname(node) == pin!("ltx:p"));
    if !is_p && get_node_qname(node) != pin!("ltx:para") {
      return Ok(());
    }
    for (at, mut anchor) in std::mem::take(&mut self.waiting_anchors) {
      if place.as_ref() != Some(&at) {
        self.waiting_anchors.push((at, anchor));
      } else if is_p {
        node.add_child(&mut anchor)?;
        self.generate_id(&mut anchor, "")?;
      } else {
        self.waiting_anchors.push((node.clone(), anchor));
      }
    }
    Ok(())
  }

  /// `container` ends, or goes on with what is no paragraph: the anchors that wait in it get one.
  pub fn anchors_alone(&mut self, container: &Node) -> Result<()> {
    if self.waiting_anchors.iter().any(|(at, _)| at == container) {
      let holds_p = can_contain_qsym(get_node_qname(container), pin!("ltx:p"));
      let name = if holds_p { "ltx:p" } else { "ltx:para" };
      let font = self.get_node_font(container).clone();
      let mut paragraph = self.open_element_at(&mut container.clone(), name, None, Some(font))?;
      self.anchors_into(&mut paragraph)?;
      // (an `ltx:para` gets its `ltx:p` so as it closes)
      self.close_element_at(&mut paragraph)?;
    }
    Ok(())
  }

  /// Where the anchor of a label made now goes: `Some(None)` at the insertion point, `Some(Some(element))` before `element`.
  /// None in what shows a number of its own (a title, a caption, a tag, a display), beside a step of the float's own type, in
  /// a drawing outside its text, and in a drawing or a listing's line with no number, which takes the step's.
  fn anchor_place(&self, of_the_float: bool) -> Option<Option<Node>> {
    let start = self.get_element()?;
    let (mut before, mut formula, mut found) = (None, None, false);
    let (mut in_text, mut labelled) = (false, false);
    let mut child = None;
    let mut node = Some(start);
    while let Some(current) = node.filter(|node| node.get_type() == Some(NodeType::ElementNode)) {
      let qname = get_node_qname(&current);
      if may_hold(qname, pin!("ltx:tag"))
        || [pin!("ltx:tag"), pin!("ltx:equation")].contains(&qname)
        || (of_the_float && may_hold(qname, pin!("ltx:caption")))
      {
        return None;
      }
      if qname == pin!("svg:foreignObject") || is_capture_block(&current) {
        in_text = true;
      } else if [
        pin!("ltx:picture"),
        pin!("svg:svg"),
        pin!("ltx:listingline"),
      ]
      .contains(&qname)
      {
        // (one with no number takes the step's: a box of tcolorbox's, 2506.01072)
        let takes_it = !labelled
          && current.has_attribute_ns("id", XML_NS)
          && current.get_attribute(RAW_REFSTEP_MARK).is_none()
          && !has_tags(&current);
        if takes_it || (qname != pin!("ltx:listingline") && !in_text) {
          return None;
        }
      } else if qname == pin!("ltx:Math") {
        formula = Some(current.clone());
      }
      labelled |=
        current.has_attribute_ns("id", XML_NS) && can_node_have_attribute(&current, "labels");
      if !found && holds_running_text(qname) {
        found = true;
        before = child;
      }
      child = Some(current.clone());
      node = current.get_parent();
    }
    match formula {
      Some(formula) => Some(Some(formula)),
      None => found.then_some(before),
    }
  }
}

fn has_tags(node: &Node) -> bool {
  node
    .get_child_elements()
    .iter()
    .any(|child| get_node_qname(child) == pin!("ltx:tags"))
}
