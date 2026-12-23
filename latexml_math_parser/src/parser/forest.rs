//! The forest of a formula whose sampled trees give no parse, or were cut short: marpa's ASF, which evaluates a shared
//! part once, bounded (`ASF_SECOND_CHANCE_*`). Past [`FOREST_FIRST_TREES`] rejected trees it is read ahead of the
//! sample's rest: every tree of the sample is in the forest, so a forest without a reading leaves the sample none, and
//! one with a single reading leaves it that one or none.

use std::{io::Cursor, rc::Rc, time::Instant};

use latexml_core::{
  common::{
    error::{Error, take_last_resource_fatal},
    xml::XML_NS,
  },
  document::Document,
};
use libxml::tree::Node;
use marpa::{lexer::byte_scanner::ByteScanner, parser::HybridParseResult};

use super::{
  ASF_SECOND_CHANCE_AND_NODE_LIMIT, ASF_SECOND_CHANCE_ATTEMPTS, ASF_SECOND_CHANCE_TIME, MathParser,
  UniqueTrees, asf_second_chance_alternatives, holds_differential_letters, holds_letter_readings,
  parse_deadline, resource_fatal_from_message,
};
use crate::{
  asf_traverser::{AsfBudget, MathTraverser},
  semantics::{
    XM,
    bar_depth::{HeldBack, add_time_aside, expect_no_retry, look_ahead, max_abs_depth, refers_to},
  },
};

/// How many trees a sample rejects, with none accepted, before the forest is read ahead of the rest: as many as put the
/// sample on its short clock (parser.rs `pruned_only_count_threshold`).
pub(super) const FOREST_FIRST_TREES: usize = 200;

/// One reading of the forest.
pub(super) struct Forest {
  /// What marpa gave: the root's alternatives, or its error; `None` for a forest it did not read as one.
  pub outcome: Option<Result<Vec<Option<XM>>, String>>,
  /// The traversal was cut short: its alternatives are an arbitrary part of the whole.
  pub spent:   bool,
  pub pruned:  usize,
  /// The alternatives it took of the formula's budget, and what is left.
  pub used:    usize,
  budget:      Option<AsfBudget>,
  held:        HeldBack,
}

impl Forest {
  /// The distinct readings, if the whole forest was read.
  fn readings(&self) -> Option<Vec<XM>> {
    let Some(Ok(alternatives)) = self.outcome.as_ref().filter(|_| !self.spent) else {
      return None;
    };
    let mut distinct = UniqueTrees::default();
    for tree in alternatives.iter().flatten() {
      distinct.insert(tree.clone());
    }
    Some(distinct.into_vec())
  }
}

/// A forest read ahead of the sample's rest.
#[derive(Default)]
pub(super) struct Ahead {
  /// The forest, if it stands as it would when read after the sample.
  pub forest: Option<Forest>,
  /// Its readings, if they leave the sample none to choose from: one at most.
  readings:   Option<Vec<XM>>,
  /// The nodes it refers to that have no id yet.
  without_id: Vec<Node>,
}

impl Ahead {
  /// Does the sample's rest change nothing? The sample numbers the nodes in its own order, so not while two wait for
  /// their ids. The last one gets the next id whoever refers to it: the sample, or the forest after it, which is read
  /// when there is no reading; with one, the reading itself has to.
  pub fn settles(&mut self) -> bool {
    let Some(readings) = &self.readings else {
      return false;
    };
    self
      .without_id
      .retain(|node| !node.has_attribute_ns("id", XML_NS));
    match self.without_id.as_slice() {
      [] => true,
      [node] => readings.iter().all(|reading| refers_to(reading, node)),
      _ => false,
    }
  }
}

impl MathParser {
  /// Is the forest of `and_nodes` to be read when the sample fails?
  pub(super) fn may_read_forest(&self, and_nodes: usize) -> bool {
    and_nodes <= ASF_SECOND_CHANCE_AND_NODE_LIMIT
      && !self
        .second_chance_budget
        .as_ref()
        .is_some_and(|budget| budget.exhausted)
  }

  /// Read the forest at the present depth, on what is left of the formula's budget, which stays as it was until
  /// `take_forest`.
  pub(super) fn read_forest(
    &mut self,
    input: &str,
    nodes: &[Node],
    document: &mut Document,
    and_nodes: usize,
  ) -> Result<Forest, Error> {
    let start = Instant::now();
    // The counts carry over from an earlier attempt; the deadline, a safety net, is the attempt's own, so the tree
    // samples between attempts do not spend it (review round 8).
    let deadline = start + parse_deadline(ASF_SECOND_CHANCE_TIME);
    let budget = match self.second_chance_budget {
      Some(budget) => AsfBudget { deadline, ..budget },
      None => AsfBudget {
        attempts: ASF_SECOND_CHANCE_ATTEMPTS,
        alternatives: asf_second_chance_alternatives(),
        deadline,
        exhausted: false,
      },
    };
    let mut traverser = MathTraverser {
      actions: &self.actions,
      pragmas: self.expert_pragmatics.as_slice(),
      builder: &self.builder,
      nodes,
      document,
      pruned_count: 0,
      budget: Some(budget),
      letter_readings: holds_letter_readings(input),
      differential_letters: holds_differential_letters(input),
    };
    let result = self.engine.parse_hybrid_with_and_node_limit(
      ByteScanner::new(Cursor::new(input)),
      (),
      &mut traverser,
      None,
    );
    let spent = traverser.budget_spent();
    let pruned = traverser.pruned_count;
    let left = traverser.budget.take();
    let used = budget.alternatives - left.map_or(0, |left| left.alternatives);
    if std::env::var("LATEXML_MARPA_ASF_AUDIT").is_ok() {
      eprintln!(
        "ASF_SECOND_CHANCE: and_nodes={and_nodes} attempts_left={:?} alternatives_left={:?} spent={spent} in {:?}",
        left.map(|left| left.attempts),
        left.map(|left| left.alternatives),
        start.elapsed(),
      );
    }
    let outcome = match result {
      Ok(HybridParseResult::Ambiguous(alternatives, _state)) => Some(Ok(
        Rc::try_unwrap(alternatives).unwrap_or_else(|shared| (*shared).clone()),
      )),
      // The same ambiguous bocage, now with no AND-node limit: ASF's is the only answer.
      Ok(HybridParseResult::Unambiguous(_) | HybridParseResult::AmbiguousTree(..)) => None,
      Err(e) => {
        // A resource fatal propagates, as from the first pass.
        let message = e.to_string();
        if let Some(fatal) =
          take_last_resource_fatal().or_else(|| resource_fatal_from_message(&message))
        {
          return Err(fatal);
        }
        Some(Err(message))
      },
    };
    Ok(Forest {
      outcome,
      spent,
      pruned,
      used,
      budget: left,
      held: HeldBack::default(),
    })
  }

  /// Read the forest ahead of the sample's rest, changing nothing.
  pub(super) fn read_forest_ahead(
    &mut self,
    input: &str,
    nodes: &[Node],
    document: &mut Document,
    and_nodes: usize,
  ) -> Result<Ahead, Error> {
    let start = Instant::now();
    let (forest, held) = look_ahead(|| self.read_forest(input, nodes, document, and_nodes));
    let forest = Forest { held, ..forest? };
    let readings = forest.readings();
    add_time_aside(start.elapsed());
    // (a reading at this depth: no retry follows, whether or not the forest itself is used below)
    if readings
      .as_ref()
      .is_some_and(|readings| !readings.is_empty())
    {
      expect_no_retry();
    }
    // These glades keep a part of their readings (`keep_fewest_letter_readings`), which the sample does not.
    if holds_letter_readings(input)
      || holds_differential_letters(input)
      || forest.held.is_undecided()
    {
      return Ok(Ahead::default());
    }
    let without_id = forest.held.nodes_without_id();
    // One reading: the sample may find it, and then the forest is not read, nor its attributes set.
    let readings = readings.filter(|readings| {
      readings.is_empty() || readings.len() == 1 && !forest.held.sets_attributes()
    });
    Ok(Ahead {
      forest: without_id.is_empty().then_some(forest),
      readings,
      without_id,
    })
  }

  /// Take a forest as read here: its budget and its writes.
  pub(super) fn take_forest(
    &mut self,
    mut forest: Forest,
    document: &mut Document,
  ) -> Result<Forest, Error> {
    self.second_chance_budget = forest.budget;
    forest.held.write(max_abs_depth(), document)?;
    Ok(forest)
  }
}
