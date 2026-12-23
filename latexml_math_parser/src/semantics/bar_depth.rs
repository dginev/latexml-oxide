//! How deep bar fences may nest (Perl `$LaTeXML::MathParser::MAX_ABS_DEPTH`, MathParser.pm:813-836). The recognizer
//! reads the tokens alone, so every depth samples the same trees: a tree past the limit is rejected, but evaluated on as
//! a trial, its writes to the document held back for the retry that takes the sample over (`Sample::take_over`).

use std::{
  cell::{Cell, RefCell},
  error::Error,
  time::{Duration, Instant},
};

use latexml_core::{
  common::{error::Result as CoreResult, xml::XML_NS},
  document::Document,
};
use libxml::tree::Node as XMLNode;

use super::tree::XM;

/// Perl's deepest `MAX_ABS_DEPTH` retry (MathParser.pm:833, `< 3`).
pub(crate) const MAX_ABS_DEPTH_RETRY: u8 = 3;

/// Begins the id a trial gives a node that has none yet: no real id holds a control character.
const TRIAL_ID: &str = "\u{1}trial-";

thread_local! {
  /// How deep bar fences may nest in the parse under way: 1, then 2 and 3 on the retries of `parse_lexemes`.
  static MAX_ABS_DEPTH: Cell<u8> = const { Cell::new(1) };
  /// Perl `SawNotation('AbsFail')` (MathGrammar:412): a bar fence nested deeper than allowed.
  static ABS_FAIL: Cell<bool> = const { Cell::new(false) };
  /// See `time_aside`.
  static ASIDE: Cell<Duration> = const { Cell::new(Duration::ZERO) };
  /// The sample whose trees are being evaluated.
  static SAMPLING: RefCell<Option<Sampling>> = const { RefCell::new(None) };
  /// What a forest read ahead of the sample's rest holds back.
  static AHEAD: RefCell<Option<HeldBack>> = const { RefCell::new(None) };
}

/// A write to the document.
enum Write {
  Id(XMLNode),
  Attribute(XMLNode, &'static str, &'static str),
}

/// The writes an evaluation held back, in its order, each with the depth that makes it.
#[derive(Default)]
pub(crate) struct HeldBack {
  writes:    Vec<(u8, Write)>,
  /// The least depth at which the evaluation read what it can't tell before those writes are made.
  undecided: Option<u8>,
}

impl HeldBack {
  /// Make the writes of `depth` and the ones below it. Made twice, they are as made once.
  pub fn write(&mut self, depth: u8, document: &mut Document) -> CoreResult<()> {
    for (_, write) in self.writes.iter_mut().filter(|(at, _)| *at <= depth) {
      match write {
        Write::Id(node) => document.generate_id(node, "")?,
        Write::Attribute(node, name, value) => {
          let _ = node.set_attribute(name, value);
        },
      }
    }
    Ok(())
  }

  /// Did the evaluation read what it can't tell before the writes are made?
  pub fn is_undecided(&self) -> bool { self.undecided.is_some() }

  /// Does a node wait for an attribute?
  pub fn sets_attributes(&self) -> bool {
    self
      .writes
      .iter()
      .any(|(_, write)| matches!(write, Write::Attribute(..)))
  }

  /// The nodes that wait for an id.
  pub fn nodes_without_id(&self) -> Vec<XMLNode> {
    self
      .writes
      .iter()
      .filter_map(|(_, write)| match write {
        Write::Id(node) => Some(node.clone()),
        Write::Attribute(..) => None,
      })
      .collect()
  }
}

/// The trees sampled at one depth, all rejected there, as the deeper ones judge them.
pub(crate) struct Sample {
  /// The trees rejected.
  pub trees:     usize,
  /// The bocage they come from, its AND-nodes.
  pub and_nodes: usize,
  /// The sample ended early, the forest having settled the formula (`parser::forest`): more trees may follow.
  pub ended:     bool,
  /// The deepest fence any of them tried.
  deepest:       u8,
  /// The least depth at which one of them may be a reading.
  may_read_from: u8,
  held:          HeldBack,
}

impl Sample {
  /// Is each of these trees rejected at `depth` too?
  pub fn rejects_all(&self, depth: u8) -> bool { depth < self.may_read_from }

  /// Leave what sampling these trees again at the present depth would: `AbsFail`, the ids and the roles.
  pub fn take_over(&mut self, document: &mut Document) -> CoreResult<()> {
    let depth = max_abs_depth();
    if self.deepest > depth {
      ABS_FAIL.with(|fail| fail.set(true));
    }
    self.held.write(depth, document)
  }
}

/// A sample under way.
struct Sampling {
  sample: Sample,
  /// The depth the tree under evaluation needs so far.
  needs:  u8,
  /// When the tree's trial began.
  began:  Option<Instant>,
}

/// Set how deep bar fences may nest, clearing `AbsFail`; the previous limit.
pub(crate) fn set_max_abs_depth(depth: u8) -> u8 {
  ABS_FAIL.with(|fail| fail.set(false));
  // (left behind only by a panic)
  AHEAD.with(RefCell::take);
  SAMPLING.with(RefCell::take);
  ASIDE.with(|aside| aside.set(Duration::ZERO));
  MAX_ABS_DEPTH.with(|max| max.replace(depth))
}

pub(crate) fn max_abs_depth() -> u8 { MAX_ABS_DEPTH.with(Cell::get) }

/// Did a bar fence nest deeper than allowed since the limit was set (Perl `AbsFail`)?
pub(crate) fn abs_fail() -> bool { ABS_FAIL.with(Cell::get) }

/// May a bar fence nest at `depth`: within the limit, or on trial for a retry.
pub(super) fn admits(depth: u8) -> bool {
  if depth <= max_abs_depth() {
    return true;
  }
  ABS_FAIL.with(|fail| fail.set(true));
  if AHEAD.with(|ahead| ahead.borrow().is_some()) {
    return false;
  }
  SAMPLING.with(|sampling| {
    let mut sampling = sampling.borrow_mut();
    let Some(sampling) = sampling.as_mut() else {
      return false;
    };
    sampling.needs = sampling.needs.max(depth);
    sampling.began.get_or_insert_with(Instant::now);
    depth <= MAX_ABS_DEPTH_RETRY
  })
}

/// What the evaluation under way holds back, and at which depth: a forest read ahead, or a tree on trial. `None` when
/// its writes are made at once.
fn held_back<T>(then: impl FnOnce(&mut HeldBack, u8) -> T) -> Option<T> {
  AHEAD.with(|ahead| {
    if let Some(held) = ahead.borrow_mut().as_mut() {
      return Some(then(held, 0));
    }
    SAMPLING.with(|sampling| {
      sampling
        .borrow_mut()
        .as_mut()
        .filter(|sampling| sampling.began.is_some())
        .map(|sampling| then(&mut sampling.sample.held, sampling.needs))
    })
  })
}

/// The evaluation reads what can't be told before its writes are made (or reports it, once for each evaluation): it
/// answers for no retry that reaches this place. Are its writes held back?
pub(crate) fn undecided() -> bool {
  held_back(|held, depth| {
    held.undecided.get_or_insert(depth);
  })
  .is_some()
}

/// Set an attribute of a source node, which a rejected tree leaves behind.
pub(super) fn set_source_attribute(node: &XMLNode, name: &'static str, value: &'static str) {
  let held = held_back(|held, depth| {
    if node.get_attribute(name).as_deref() != Some(value) {
      let write = Write::Attribute(node.clone(), name, value);
      held.writes.push((depth, write));
    }
  });
  if held.is_none() {
    let _ = node.clone().set_attribute(name, value);
  }
}

/// The id of a source node, given one if it has none, a stand-in where the writes are held back. Read by its
/// namespace: `get_attribute("xml:id")` is always `None`.
pub(crate) fn source_id(node: &XMLNode, document: &mut Document) -> CoreResult<Option<String>> {
  if let Some(id) = node.get_attribute_ns("id", XML_NS) {
    return Ok(Some(id));
  }
  let mut node = node.clone();
  let stand_in = held_back(|held, depth| {
    held.writes.push((depth, Write::Id(node.clone())));
    stand_in(&node)
  });
  if stand_in.is_some() {
    return Ok(stand_in);
  }
  document.generate_id(&mut node, "")?;
  Ok(node.get_attribute_ns("id", XML_NS))
}

fn stand_in(node: &XMLNode) -> String { format!("{TRIAL_ID}{}", node.to_hashable()) }

/// Does `xm` refer to `node` by its stand-in?
pub(crate) fn refers_to(xm: &XM, node: &XMLNode) -> bool {
  let id = stand_in(node);
  fn within(xm: &XM, id: &str) -> bool {
    match xm {
      XM::Ref(props) => props.id.as_deref() == Some(id),
      XM::Lexeme(..) | XM::Token(..) => false,
      XM::Apply(op, args, ..) => within(&op.0, id) || args.trees().iter().any(|xm| within(xm, id)),
      XM::Dual(content, presentation, ..) => within(content, id) || within(presentation, id),
      XM::Wrap(items, ..) | XM::Arg(items) | XM::Choices(items) => {
        items.iter().any(|xm| within(xm, id))
      },
    }
  }
  within(xm, &id)
}

/// Is `id` a stand-in, which no node of the document has yet?
pub(super) fn is_stand_in(id: &str) -> bool { id.starts_with(TRIAL_ID) }

/// Begin a sample over a bocage of `and_nodes`, if a retry may follow it.
pub(crate) fn begin_sample(and_nodes: usize) {
  let sampling = (max_abs_depth() < MAX_ABS_DEPTH_RETRY).then(|| Sampling {
    sample: Sample {
      trees: 0,
      and_nodes,
      ended: false,
      deepest: 0,
      may_read_from: u8::MAX,
      held: HeldBack::default(),
    },
    needs:  0,
    began:  None,
  });
  SAMPLING.with(|cell| cell.replace(sampling));
}

/// A tree's outcome at the present depth, its trial (if any) noted for the retries.
pub(crate) fn judge(
  outcome: Result<Option<XM>, Box<dyn Error>>,
) -> Result<Option<XM>, Box<dyn Error>> {
  SAMPLING.with(|cell| {
    let mut cell = cell.borrow_mut();
    let Some(sampling) = cell.as_mut() else {
      return outcome;
    };
    let needs = std::mem::take(&mut sampling.needs);
    let trial = sampling.began.take();
    let sample = &mut sampling.sample;
    sample.deepest = sample.deepest.max(needs);
    let undecided = sample.held.undecided.take();
    if let Some(began) = trial {
      add_time_aside(began.elapsed());
      sample.trees += 1;
      let may_read_from = undecided.or_else(|| outcome.is_ok().then_some(needs));
      sample.may_read_from = sample.may_read_from.min(may_read_from.unwrap_or(u8::MAX));
      // The next retry has to sample again: no more trials for it.
      if sample.may_read_from <= max_abs_depth() + 1 {
        *cell = None;
      }
      return Err("bar fence: nested deeper than MAX_ABS_DEPTH (Perl AbsFail)".into());
    }
    match outcome {
      // A reading at this depth: no retry follows.
      Ok(Some(_)) => *cell = None,
      Ok(None) => sample.may_read_from = 0,
      Err(_) => sample.trees += 1,
    }
    outcome
  })
}

/// The time since the sample began that its own clock leaves out: the trials', and a forest's read ahead of its rest.
pub(crate) fn time_aside() -> Duration { ASIDE.with(Cell::get) }

pub(crate) fn add_time_aside(time: Duration) { ASIDE.with(|aside| aside.set(aside.get() + time)); }

/// End the sample under way: what it says of a retry, if none of its trees is a reading. `ended`: before its caps.
pub(crate) fn end_sample(ended: bool) -> Option<Sample> {
  SAMPLING.with(|cell| {
    cell
      .take()
      .map(|sampling| Sample { ended, ..sampling.sample })
  })
}

/// No retry follows the sample under way: its trees go on no trial.
pub(crate) fn expect_no_retry() { SAMPLING.with(RefCell::take); }

/// What `read` gives, evaluated with its writes held back.
pub(crate) fn look_ahead<T>(read: impl FnOnce() -> T) -> (T, HeldBack) {
  AHEAD.with(|ahead| ahead.replace(Some(HeldBack::default())));
  let outcome = read();
  let held = AHEAD.with(RefCell::take).unwrap_or_default();
  (outcome, held)
}
