//! Which element was built for each event a `\label` can name, by its serial (`binding::counter::refstep`).

use super::*;

/// What an event is to the element built for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKind {
  /// The step or begin the element's own whatsit holds (`refstep`). No `\label` asks for it yet: the climb
  /// (`float_to_label_scoped`) finds these.
  Own,
  /// A caption's step, which numbers the float that holds the caption.
  Caption,
  /// A raw `\refstepcounter`, whose number the element prints itself: a line of algorithm2e's or of a listing.
  Raw,
}

pub(super) type StepObjects = HashMap<i64, (StepKind, Node)>;

/// The serial of the event `digested` is the whatsit of (`refstep`).
fn step_of(digested: &Digested) -> Option<i64> {
  digested.with_properties(|props| match props.get_sym(pin!("refstep")) {
    Some(Stored::Int(serial)) => Some(*serial),
    _ => None,
  })
}

impl Document {
  /// `object` is the element of the counter step `serial`, which a `\label` in that step's scope names
  /// (latex.ltx:14963-14967 `\@currentlabel`) wherever it stands. One of a raw step is marked with it
  /// (`RAW_REFSTEP_MARK`), so it takes the step's reference forms
  /// ([`take_raw_refstep_number`](Self::take_raw_refstep_number)).
  pub fn adopt_step(&mut self, serial: i64, kind: StepKind, object: &Node) {
    let mut object = object.clone();
    if kind == StepKind::Raw {
      let _ = object.set_attribute(RAW_REFSTEP_MARK, &serial.to_string());
    }
    self.step_objects.insert(serial, (kind, object));
  }

  /// `element` was just opened for the box being absorbed: the first one a whatsit with a `refstep` opens (its
  /// constructor's `<ltx:… xml:id='#id'>`, whose id a float with no caption has not) is that event's.
  pub(super) fn adopt_opened(&mut self, element: &Node) {
    if let Some(serial) = self.box_to_absorb.as_ref().and_then(step_of)
      && !self.stands(serial)
      && !is_autoopened_element(element)
    {
      self.adopt_step(serial, StepKind::Own, element);
    }
  }

  /// The serial of the event `element` was built for ([`adopt_opened`](Self::adopt_opened)): `refstep` of its box, or,
  /// where streaming released the box (`release_wrapper_boxes`), the serial it stands under here.
  pub(super) fn own_step(&self, element: &Node) -> Option<i64> {
    match self.get_node_box(element) {
      Some(digested) => step_of(&digested),
      None => self
        .step_objects
        .iter()
        .find(|(_, (kind, object))| *kind == StepKind::Own && object == element)
        .map(|(serial, _)| *serial),
    }
  }

  /// `element` was renamed to `renamed`: the event's element is that one now.
  pub(super) fn rename_step_object(&mut self, element: &Node, renamed: &Node) {
    if let Some(serial) = self.own_step(element)
      && let Some((_, object)) = self.step_objects.get_mut(&serial)
      && object == element
    {
      *object = renamed.clone();
    }
  }

  /// Whether an element of the event `serial` stands in the tree.
  fn stands(&self, serial: i64) -> bool {
    self
      .step_objects
      .get(&serial)
      .is_some_and(|(_, object)| object.get_parent().is_some())
  }

  /// The element [`adopt_step`](Self::adopt_step) recorded for a step of this kind, if it still stands or waits
  /// for its place ([`anchor_step`](Self::anchor_step)).
  pub fn step_object(&self, serial: i64, kind: StepKind) -> Option<Node> {
    self
      .step_objects
      .get(&serial)
      .filter(|(of, object)| {
        let waits = || {
          self
            .waiting_anchors
            .iter()
            .any(|(_, anchor)| anchor == object)
        };
        *of == kind && (object.get_parent().is_some() || waits())
      })
      .map(|(_, object)| object.clone())
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::whatsit::Whatsit;

  /// Two steps, two elements; each is found by its serial and its kind, and one that left the tree no more.
  #[test]
  fn a_steps_element_is_found_by_its_serial() {
    let mut document = Document::new();
    let mut root = Node::new("float", None, &document.document).unwrap();
    document.document.set_root_element(&root);
    let mut line = Node::new("line", None, &document.document).unwrap();
    root.add_child(&mut line).unwrap();
    document.adopt_step(1, StepKind::Caption, &root);
    document.adopt_step(2, StepKind::Raw, &line);
    assert_eq!(document.step_object(1, StepKind::Caption), Some(root));
    assert_eq!(document.step_object(2, StepKind::Raw), Some(line.clone()));
    assert_eq!(line.get_attribute(RAW_REFSTEP_MARK).as_deref(), Some("2"));
    assert_eq!(document.step_object(2, StepKind::Caption), None);
    assert_eq!(document.step_object(3, StepKind::Raw), None);
    line.unlink_node();
    assert_eq!(document.step_object(2, StepKind::Raw), None);
  }

  /// A whatsit with a `refstep` opens a float and then its caption: the float is the event's, by its serial and by its
  /// box, until it leaves the tree.
  #[test]
  fn the_first_element_a_whatsit_opens_is_its_events() {
    let mut document = Document::new();
    let mut root = Node::new("p", None, &document.document).unwrap();
    document.document.set_root_element(&root);
    let mut float = Node::new("float", None, &document.document).unwrap();
    root.add_child(&mut float).unwrap();
    let mut caption = Node::new("caption", None, &document.document).unwrap();
    float.add_child(&mut caption).unwrap();
    let mut whatsit = Whatsit::default();
    whatsit.set_property("refstep", Stored::Int(7));
    let whatsit: Digested = whatsit.into();
    document.adopt_opened(&root);
    document.set_box_to_absorb(Some(whatsit.clone()));
    document.set_node_box(&float, whatsit);
    document.adopt_opened(&float);
    document.adopt_opened(&caption);
    document.expire_box_to_absorb();
    assert_eq!(document.step_objects.len(), 1);
    assert_eq!(document.step_object(7, StepKind::Own), Some(float.clone()));
    assert_eq!(document.own_step(&float), Some(7));
    document.node_boxes.remove(&float.to_hashable());
    assert_eq!(document.own_step(&float), Some(7), "its box released");
    assert_eq!(document.own_step(&caption), None);
    document.rename_step_object(&float, &caption);
    assert_eq!(
      document.step_object(7, StepKind::Own),
      Some(caption.clone())
    );
    document.rename_step_object(&caption, &float);
    assert_eq!(document.step_object(7, StepKind::Own), Some(float.clone()));
    float.unlink_node();
    assert_eq!(document.step_object(7, StepKind::Own), None);
  }
}
