//! Math parsing ends while there is time left to write the document: past the deadline the watchdog ends the process
//! with none (2309.15933, 1509.01908), where Perl's alarm keeps it (Common/Error.pm:341, LaTeXML.pm:277-283).

use std::{cell::Cell, time::Duration};

use libxml::{readonly::RoNode, tree::Node};

use crate::{
  common::error::{Result, latched_memory_fatal},
  document::Document,
  watchdog,
};

/// What follows math parsing (finalize, post-processing), by the elements of the tree it starts from: the median and the
/// 90th percentile of 59 papers of 15 to 410 s. The size foretells it (correlation 0.90), not the build time (-0.12).
const MIDDLE_PER_ELEMENT: Duration = Duration::from_micros(80);
const HIGH_PER_ELEMENT: Duration = Duration::from_micros(135);
/// The part of both that is finalize, which a streamed run's finished segments are past: 0.29 in the median of 78 eager
/// papers, 0.24 in the 10th percentile. After it 37 streamed papers took 59 us an element, 95 in the 90th percentile.
const FINALIZE_SHARE: f64 = 0.25;
/// Added to the high estimate: the formula in progress and what does not grow with the tree (1508.07800, 1201.0830).
const FIXED: Duration = Duration::from_secs(10);
/// The same where the XML is the output: twice what serializing and writing 58 to 84 MB took, 0.6 to 0.9 s (2204.05240,
/// 2611.10069, 2609.34830, 2312.17275; their finalize, 17 to 20 us an element, is [`FINALIZE_SHARE`] of the median).
const FIXED_WITHOUT_POST: Duration = Duration::from_secs(2);
/// No projection of the formulas left before a twentieth of them, and this long, is behind: at one twentieth alone it
/// stopped 2308.09670 and 2603.12258, which end in time.
const FIRST_PROJECTION: Duration = Duration::from_secs(5);

/// What a check knows of the conversion.
#[derive(Clone, Copy, Debug)]
struct Progress {
  /// Whether the document is post-processed, or written as the XML it is.
  post_follows: bool,
  /// Elements of the tree when math parsing starts.
  elements:     usize,
  /// Those of the segments a streamed run has finished.
  finished:     usize,
  formulas:     usize,
  read:         usize,
  /// Time math parsing took so far, a streamed run's other work on its segments left out (1906.02170).
  spent:        Duration,
  /// Time to the watchdog's deadline.
  left:         Duration,
}

impl Progress {
  /// Stop when the document may not be written in the time left (the high estimate), unless it is expected to be with
  /// every formula read (the middle one): being wrong there loses what is lost anyway.
  fn must_stop(&self) -> bool {
    let finalize = self.elements.saturating_sub(self.finished) as f64 * FINALIZE_SHARE;
    let (post, fixed) = if self.post_follows {
      (self.elements as f64 * (1.0 - FINALIZE_SHARE), FIXED)
    } else {
      (0.0, FIXED_WITHOUT_POST)
    };
    let per_element = |cost: Duration| (finalize + post) * cost.as_secs_f64();
    let left = self.left.as_secs_f64();
    left < per_element(HIGH_PER_ELEMENT) + fixed.as_secs_f64()
      && self.time_for_the_rest() + per_element(MIDDLE_PER_ELEMENT) > left
  }

  /// The formulas left at the pace of those read, in seconds.
  fn time_for_the_rest(&self) -> f64 {
    if self.read * 20 < self.formulas || self.spent < FIRST_PROJECTION {
      return 0.0;
    }
    self.spent.as_secs_f64() * self.formulas_left() as f64 / self.read as f64
  }

  /// (a nested formula read again counts again)
  fn formulas_left(&self) -> usize { self.formulas.saturating_sub(self.read) }
}

#[derive(Clone, Copy)]
struct Budget {
  post_follows: bool,
  elements:     usize,
  finished:     usize,
  formulas:     usize,
  read:         usize,
  /// Time the parses before this one took.
  spent:        Duration,
  /// The time left at the first check of this parse.
  at_start:     Option<Duration>,
}

impl Budget {
  fn spent(&self, left: Duration) -> Duration {
    self.spent + self.at_start.unwrap_or(left).saturating_sub(left)
  }
}

thread_local! {
  static BUDGET: Cell<Option<Budget>> = const { Cell::new(None) };
  /// The elements and formulas a streamed run has spilled ([`note_spilled`]).
  static SPILLED: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
  /// See [`set_post_follows`].
  static POST_FOLLOWS: Cell<bool> = const { Cell::new(true) };
}

/// Whether this conversion's document is post-processed under the same deadline (`Config::post_follows`); it is until a
/// conversion says otherwise.
pub fn set_post_follows(post_follows: bool) { POST_FOLLOWS.set(post_follows); }

/// While it lives, the check before each formula holds the budget it was made for.
#[must_use]
pub struct TimeBudgetGuard(());

impl Drop for TimeBudgetGuard {
  fn drop(&mut self) { BUDGET.set(None); }
}

/// The math parsing of one segment of a streamed run: dropped, it stops the clock until the next one's first formula.
#[must_use]
pub struct SegmentGuard {
  elements: usize,
}

impl Drop for SegmentGuard {
  fn drop(&mut self) {
    if let (Some(mut budget), Some(left)) = (BUDGET.get(), watchdog::time_left()) {
      budget.spent = budget.spent(left);
      budget.at_start = None;
      // (no check comes before the segment is finalized)
      budget.finished += self.elements;
      BUDGET.set(Some(budget));
    }
  }
}

/// Before the formulas of a streamed run's segment are parsed.
pub fn budget_segment(segment: &Document) -> SegmentGuard {
  let root = BUDGET
    .get()
    .and_then(|_| segment.get_document().get_root_element());
  SegmentGuard {
    elements: root.map_or(0, |root| count(&root).0),
  }
}

/// Budgets the math parsing of `document`, what it spilled included; `None` without a deadline, or where the streamed
/// run around this parse holds one already.
pub fn budget_math(document: &Document) -> Option<TimeBudgetGuard> {
  if BUDGET.get().is_some() || watchdog::time_left().is_none() {
    return None;
  }
  // (taken: a `.bib` read on this engine after a streamed run is a document of its own)
  let (mut elements, mut formulas) = SPILLED.take();
  if let Some(root) = document.get_document().get_root_element() {
    let (in_tree, formulas_in_tree) = count(&root);
    elements += in_tree;
    formulas += formulas_in_tree;
  }
  BUDGET.set(Some(Budget {
    post_follows: POST_FOLLOWS.get(),
    elements,
    finished: 0,
    formulas,
    read: 0,
    spent: Duration::ZERO,
    at_start: None,
  }));
  Some(TimeBudgetGuard(()))
}

/// Counts a subtree a streamed run spills: part of the document [`budget_math`] budgets.
pub fn note_spilled(node: &Node) {
  if watchdog::time_left().is_some() {
    let (elements, formulas) = SPILLED.get();
    let (more, more_formulas) = count(node);
    SPILLED.set((elements + more, formulas + more_formulas));
  }
}

/// A conversion starts.
pub(super) fn reset() {
  BUDGET.set(None);
  SPILLED.set((0, 0));
  POST_FOLLOWS.set(true);
}

/// Before each formula: one Fatal once the time left is needed for the document.
pub(super) fn check() -> Result<()> {
  let Some(mut budget) = BUDGET.get() else {
    return Ok(());
  };
  let Some(left) = watchdog::time_left() else {
    return Ok(());
  };
  let progress = Progress {
    post_follows: budget.post_follows,
    elements: budget.elements,
    finished: budget.finished,
    formulas: budget.formulas,
    read: budget.read,
    spent: budget.spent(left),
    left,
  };
  if progress.must_stop() {
    // (the build stopped at the memory fuse already: that is the document's one Fatal)
    if let Some(fatal) = latched_memory_fatal() {
      return Err(fatal);
    }
    fatal!(
      Timeout,
      TimeBudget,
      format!(
        "The {} s left before the time limit are needed to write the document: {} of {} formulas stay unparsed",
        left.as_secs(),
        progress.formulas_left(),
        budget.formulas
      )
    );
  }
  budget.at_start.get_or_insert(left);
  budget.read += 1;
  BUDGET.set(Some(budget));
  Ok(())
}

/// The elements and the formulas of `root`'s subtree, `root` included.
fn count(root: &Node) -> (usize, usize) {
  let root = root.as_readonly();
  let (mut elements, mut formulas) = (0, 0);
  let mut next = Some(root);
  while let Some(node) = next {
    elements += 1;
    formulas += usize::from(node.with_name(|name| name == "XMath"));
    next = node.get_first_element_child().or_else(|| after(node, root));
  }
  (elements, formulas)
}

/// The element after `node`'s subtree in document order, within `root`'s.
fn after(mut node: RoNode, root: RoNode) -> Option<RoNode> {
  while node != root {
    if let Some(sibling) = node.get_next_element_sibling() {
      return Some(sibling);
    }
    node = node.get_parent()?;
  }
  None
}

#[cfg(test)]
mod tests {
  use super::*;

  /// 1,000,000 elements: 80 s expected after math parsing, 145 s at most.
  fn stops(formulas: usize, read: usize, spent: u64, left: u64) -> bool {
    Progress {
      post_follows: true,
      elements: 1_000_000,
      finished: 0,
      formulas,
      read,
      spent: Duration::from_secs(spent),
      left: Duration::from_secs(left),
    }
    .must_stop()
  }

  #[test]
  fn math_parsing_stops_only_where_the_document_is_at_risk_and_not_expected_whole() {
    // Not at risk, however much math is left.
    assert!(!stops(1000, 500, 80, 146));
    assert!(stops(1000, 500, 80, 144));
    // At risk, but 40 s of math and 80 s after it fit in 121 s; they do not in 119 s.
    assert!(!stops(1000, 600, 60, 121));
    assert!(stops(1000, 600, 60, 119));
    // The last formulas are read while the document is expected in time, and not below it.
    assert!(!stops(1000, 999, 60, 81));
    assert!(stops(1000, 999, 60, 79));
  }

  #[test]
  fn the_first_formulas_project_nothing() {
    // (4 s for 50 of 1,000 formulas would be 76 s for the rest, 40 s for 49 of them 776 s)
    assert!(!stops(1000, 50, 4, 100));
    assert!(!stops(1000, 49, 40, 100));
    assert!(stops(1000, 50, 5, 100));
    // Without a projection the document alone counts.
    assert!(!stops(1000, 0, 0, 81));
    assert!(stops(1000, 0, 0, 79));
  }

  /// The same tree and clock: 145 s at most with post-processing; without it 20 s expected and 35.75 s at most, for the
  /// half of a streamed run's segments not yet finished 10 s and 18.875 s.
  #[test]
  fn without_post_processing_only_finalize_and_the_writing_follow() {
    let stops = |post_follows, finished, read, left| {
      Progress {
        post_follows,
        elements: 1_000_000,
        finished,
        formulas: 1000,
        read,
        spent: Duration::from_secs(60),
        left: Duration::from_secs(left),
      }
      .must_stop()
    };
    for left in [36, 60, 100, 144] {
      assert!(stops(true, 0, 400, left), "{left}");
      assert!(!stops(false, 0, 400, left), "{left}");
    }
    assert!(stops(false, 0, 400, 35));
    // At risk, but 12.8 s of math and 20 s after it fit in 33 s; they do not in 32 s.
    assert!(!stops(false, 0, 824, 33));
    assert!(stops(false, 0, 824, 32));
    assert!(!stops(false, 500_000, 400, 19));
    assert!(stops(false, 500_000, 400, 18));
  }

  /// Half the elements finished: 70 s expected after math parsing, 118 s at most.
  #[test]
  fn a_finished_segment_owes_no_finalize() {
    let half = |read, left| {
      Progress {
        post_follows: true,
        elements: 1_000_000,
        finished: 500_000,
        formulas: 1000,
        read,
        spent: Duration::from_secs(60),
        left: Duration::from_secs(left),
      }
      .must_stop()
    };
    assert!(!half(500, 129));
    assert!(half(500, 127));
    assert!(!half(600, 111));
    assert!(half(600, 109));
  }

  #[test]
  fn a_small_document_is_stopped_only_in_the_last_seconds() {
    let small = |read, left| {
      Progress {
        post_follows: true,
        elements: 1000,
        finished: 0,
        formulas: 100,
        read,
        spent: Duration::from_secs(170),
        left: Duration::from_secs(left),
      }
      .must_stop()
    };
    assert!(!small(50, 11));
    assert!(small(50, 10));
    assert!(!small(99, 10));
    // More readings than formulas (nested ones read again) leave none.
    assert!(!small(120, 10));
  }
}
