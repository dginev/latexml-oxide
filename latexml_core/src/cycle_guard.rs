//! Windowed cycle-detection infinite-loop guard.
//!
//! A general defense layer that complements the coarse size/count limits
//! (`Gullet::token_limit` / `pushback_limit`) and the outermost RSS soft cap
//! (`stomach::check_timeout`). Where those catch a runaway only after it has
//! consumed millions of tokens or gigabytes of RSS, this guard spots the
//! *structure* of a loop directly: a short window of items that repeats many
//! times back-to-back.
//!
//! Two instances run at different kernel levels (the project's layered-guard
//! philosophy): one over the gullet's expansion stream (token fingerprints),
//! one over the stomach's accumulated digest list (box fingerprints). Either
//! can terminate a runaway with a clean `Fatal` long before the RSS cap.
//!
//! Algorithm (per the design directive): record a stream of `u64`
//! fingerprints in a fixed ring buffer. Periodically check whether the most
//! recent items are periodic with some period `W` in `1..=MAX_WINDOW`,
//! repeated at least `REPEAT` times. The check is pure periodicity over the
//! last `need(W)` items (`item[i] == item[i-W]`), so it is **phase/offset
//! independent** — the cycle need not align to any buffer boundary. The
//! smallest matching period is reported.
//!
//! Cost: detection is throttled to once per `CHECK_EVERY` pushes. Each period's
//! scan stops at its first mismatch, so a non-periodic stream costs about
//! `MAX_WINDOW` compares per check; the windows a uniform tail rules out are
//! skipped unscanned (`CycleGuard::detect`), so a long run of one item, which
//! matches every period to the end, costs `MAX_WINDOW` compares too, not
//! `MAX_WINDOW^2 * REPEAT / 2`. Callers further gate activation on an
//! already-high item count so normal conversions pay nothing.

use std::cell::Cell;

use crate::{common::numeric_ops::NumericOps, definition::register::RegisterValue};

thread_local! {
  /// The numeric register values read since the gullet last fingerprinted a token, and since the stomach last
  /// recorded a box's span, each folded together; and the lines read by `\read`/`\readline` since that box alone.
  static VALUE_SALT: (Cell<u64>, Cell<u64>, Cell<u64>) =
    const { (Cell::new(0), Cell::new(0), Cell::new(0)) };
}

/// Fold a register value just read (`\ifnum\n<…`, `\advance\n`) into the next token's fingerprint: a loop
/// whose tokens repeat but whose counters move is making progress, so it is no cycle. A token-list or pair value
/// is no number and is skipped.
#[inline]
pub fn note_value(value: Option<&RegisterValue>) {
  let v = match value {
    Some(RegisterValue::Number(n)) => n.value_of(),
    Some(RegisterValue::Dimension(d)) => d.value_of(),
    Some(RegisterValue::MuDimension(d)) => d.value_of(),
    Some(RegisterValue::Glue(g)) => g.value_of(),
    Some(RegisterValue::MuGlue(g)) => g.value_of(),
    _ => return,
  };
  VALUE_SALT.with(|(token, span, _)| {
    token.set(token.get().rotate_left(7) ^ v as u64);
    span.set(span.get().rotate_left(7) ^ v as u64);
  });
}

/// Fold the number of the line a `\read`/`\readline` on `stream` has just read into the next token's fingerprint and
/// the next box's spans, with and without the register values: a loop over a file's lines reads input that advances,
/// as the Mouth's does (OD #538), and is finite however equal the lines are. A read past the end is no line read.
#[inline]
pub fn note_input_line(stream: u64, line: u64) {
  let v = (stream << 32) ^ line;
  VALUE_SALT.with(|(token, span, input)| {
    token.set(token.get().rotate_left(7) ^ v);
    span.set(span.get().rotate_left(7) ^ v);
    input.set(input.get().rotate_left(7) ^ v);
  });
}

/// The values folded by [`note_value`] and [`note_input_line`] since the gullet's last call, cleared.
#[inline]
pub fn take_value_salt() -> u64 { VALUE_SALT.with(|(token, ..)| token.replace(0)) }

/// The values folded by [`note_value`] and [`note_input_line`] since the stomach's last call ([`SpanHistory::push`]),
/// cleared.
#[inline]
pub fn take_span_salt() -> u64 { VALUE_SALT.with(|(_, span, _)| span.replace(0)) }

/// The lines folded by [`note_input_line`] alone since the stomach's last call, cleared.
#[inline]
pub fn take_input_salt() -> u64 { VALUE_SALT.with(|(.., input)| input.replace(0)) }

/// Clear every fold, at the start of a conversion: a reused thread (cortex_worker) must fingerprint the same
/// document the same way.
pub fn reset_value_salt() {
  VALUE_SALT.with(|(token, span, input)| {
    token.set(0);
    span.set(0);
    input.set(0);
  });
}

/// Largest cycle period (in items) we look for. 32 catches a loop through a
/// dozen-odd macros with their arguments (apacite's `\citeA`/natbib name-call
/// loop, 1909.02387, 2212.08776, ran to the 180 s wall clock at 10).
pub const MAX_WINDOW: usize = 32;
/// How many consecutive repetitions of a window constitute "infinite".
///
/// Stays at 100 (not thousands): the gullet fingerprints only a
/// `CYCLE_GUARD_DUTY_ON` = 4 096-token window per duty period, so
/// `MAX_WINDOW * REPEAT` (plus one `CHECK_EVERY`) must fit inside it. Finite constructs that emit a
/// short window thousands of times (`\prg_replicate:nn {10000} {…}`,
/// maze manual) are told apart by the backlog gate in [`CycleGuard::push`],
/// not by a larger count. A window of 2 must repeat 128 times ([`need`]).
pub const REPEAT: usize = 100;
/// Ring-buffer capacity: enough to hold what `MAX_WINDOW` needs.
const CAP: usize = need(MAX_WINDOW);
/// Run the (cheap but non-trivial) periodicity scan only this often.
const CHECK_EVERY: usize = 256;

/// Number of check points (every [`CHECK_EVERY`] pushes) whose backlog
/// samples are kept — enough to cover the largest window ([`CAP`] items) plus one.
const BACKLOG_SAMPLES: usize = CAP / CHECK_EVERY + 2;
// `CycleGuard::backlog_drained` looks `span_checks(w)` samples back, and needs data eaten one item a period to fall
// by more than twice the period over that span (the period, plus a swing inside a period).
const _: () = assert!(
  span_checks(MAX_WINDOW) < BACKLOG_SAMPLES && {
    let mut w = 2;
    while w <= MAX_WINDOW && CHECK_EVERY * span_checks(w) / w > 2 * w {
      w += 1;
    }
    w > MAX_WINDOW
  }
);
// Every period is judged by a backlog sample taken inside its repeated span, and fits the ring; `CycleGuard::detect`
// stops at the first period the history is too short for, so the spans may not shrink as the period grows.
const _: () = {
  let mut w = 2;
  while w <= MAX_WINDOW {
    assert!(span_checks(w) * CHECK_EVERY < need(w) && need(w) <= CAP && need(w - 1) <= need(w));
    w += 1;
  }
};

/// How many of the latest items must be periodic for a period of `w` items: [`REPEAT`] repetitions, and far enough back
/// to hold the older backlog sample `CycleGuard::backlog_drained` compares (more than the repetitions for `w` = 2
/// alone: 2105.14066's siunitx exponent and 2111.01722's list of zeros were judged by a sample before their refill).
pub const fn need(w: usize) -> usize {
  let repeats = w * REPEAT;
  let sampled = span_checks(w) * CHECK_EVERY + 1;
  if repeats > sampled { repeats } else { sampled }
}

/// The checks that fit inside a window of `w` items repeated [`REPEAT`] times, at least one:
/// ⌊`w · REPEAT / CHECK_EVERY`⌋. A sample further back may predate the repetition: a refill of the backlog just
/// before it (2410.02434's pgfplots list of `\pgfpl@@{nan}`, read in chunks).
const fn span_checks(w: usize) -> usize {
  let checks = w * REPEAT / CHECK_EVERY;
  if checks == 0 { 1 } else { checks }
}
/// Sentinel for a backlog sample not yet taken since the last reset.
const UNFILLED: usize = usize::MAX;

/// A windowed cycle detector over a stream of `u64` fingerprints.
pub struct CycleGuard {
  /// Backlog sampled at the last `BACKLOG_SAMPLES` checks (newest last).
  backlog:      [usize; BACKLOG_SAMPLES],
  backlog_head: usize,
  /// The ring, `CAP` items once the first [`Self::push`] allocates it: a guard never pushed to holds no buffer (the
  /// gullet and stomach an exiting thread leaves behind, `crate::shrink_thread_engine`).
  buf:          Box<[u64]>,
  /// next write position (ring)
  head:         usize,
  /// number of valid entries (saturates at CAP)
  len:          usize,
  /// throttle counter
  since:        usize,
}

impl Default for CycleGuard {
  fn default() -> Self { Self::new() }
}

impl std::fmt::Debug for CycleGuard {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    // The ring buffer is large and uninteresting; show only the state.
    f.debug_struct("CycleGuard")
      .field("len", &self.len)
      .field("head", &self.head)
      .finish()
  }
}

impl CycleGuard {
  pub fn new() -> Self {
    CycleGuard {
      buf:          Box::default(),
      head:         0,
      len:          0,
      since:        0,
      backlog:      [UNFILLED; BACKLOG_SAMPLES],
      backlog_head: 0,
    }
  }

  /// Drop all recorded history (call at the start of each conversion).
  pub fn reset(&mut self) {
    self.head = 0;
    self.len = 0;
    self.since = 0;
    self.backlog = [UNFILLED; BACKLOG_SAMPLES];
    self.backlog_head = 0;
  }

  /// Record one fingerprint. Returns `Some(period)` if the recent stream is a
  /// window of `period` items repeated at least [`REPEAT`] times.
  ///
  /// `backlog` is the caller's pending-input measure at this push — the
  /// gullet passes its pushback length, sampled only at check points. A
  /// detected period is reported only when the backlog did NOT shrink
  /// across the repeated span: a genuine cycle re-expands every period, so
  /// its backlog holds level or grows (`\def\x{a\x}`, `\def\x{\x\x}`),
  /// while a periodic stream whose backlog drains is pre-built data being
  /// consumed — `\prg_replicate:nn {10000} {<body>}` unpacking l3intarray's
  /// `\intarray_gzero:N` body into the pushback and then executing it entry
  /// by entry (maze manual, a cycle-guard Fatal on a finite construct).
  /// Callers without a backlog notion (the stomach's box stream) pass a
  /// constant, which never gates.
  #[inline]
  pub fn push(&mut self, fp: u64, backlog: usize) -> Option<usize> {
    match self.buf.get_mut(self.head) {
      Some(slot) => *slot = fp,
      None => {
        self.buf = vec![0; CAP].into_boxed_slice();
        self.buf[self.head] = fp;
      },
    }
    self.head = if self.head + 1 == CAP {
      0
    } else {
      self.head + 1
    };
    if self.len < CAP {
      self.len += 1;
      if self.len == 1 {
        // First push after a reset: a baseline sample, so the first check
        // (which may already see a `REPEAT`-fold window) can judge the trend.
        self.backlog[self.backlog_head] = backlog;
        self.backlog_head = (self.backlog_head + 1) % BACKLOG_SAMPLES;
      }
    }
    self.since += 1;
    if self.since >= CHECK_EVERY {
      self.since = 0;
      self.backlog[self.backlog_head] = backlog;
      self.backlog_head = (self.backlog_head + 1) % BACKLOG_SAMPLES;
      return self.detect().filter(|&w| !self.backlog_drained(w));
    }
    None
  }

  /// True when the backlog fell across the repeated span of a period-`w` window: the newest sample sits more than
  /// `w` below the one taken [`span_checks`]`(w)` checks earlier (the post-reset baseline at the first checks). A
  /// cycle's backlog swings by at most `w` inside a period and holds level or grows across periods; a recursion
  /// eating one pushed-back item a period lowers it by more than `2 * w` over the span (a compile-time assert), so
  /// by more than `w` after the swing, whatever its period (`\eat#1` over a 30,000-token list, a 9-token window,
  /// falls by 28 a check: a per-check tolerance of `MAX_WINDOW` read it as a cycle).
  fn backlog_drained(&self, w: usize) -> bool {
    let sample = |back: usize| {
      self.backlog[(self.backlog_head + BACKLOG_SAMPLES - 1 - back) % BACKLOG_SAMPLES]
    };
    let older = sample(span_checks(w));
    older != UNFILLED && sample(0) + w < older
  }

  /// True when the newest [`Self::push`] ran the periodicity check, whatever it found: a caller tracking how long a
  /// period holds ([`Persistence`]) learns from it that a check saw none.
  #[inline]
  pub fn checked(&self) -> bool { self.since == 0 && self.len > 0 }

  /// The backlog samples, oldest first (for the `LATEXML_DEBUG_FATAL` trace).
  pub fn backlog_trace(&self) -> Vec<usize> {
    (0..BACKLOG_SAMPLES)
      .map(|k| self.backlog[(self.backlog_head + k) % BACKLOG_SAMPLES])
      .filter(|&b| b != UNFILLED)
      .collect()
  }

  /// The `k`-th most recently pushed item (`k = 0` is newest) in `buf`, the allocated ring.
  #[inline]
  fn at_from_end(&self, buf: &[u64; CAP], k: usize) -> u64 {
    // head points one past the newest, modulo CAP.
    buf[(self.head + CAP - 1 - k) % CAP]
  }

  fn detect(&self) -> Option<usize> {
    let buf: &[u64; CAP] = (*self.buf).try_into().ok()?;
    // The uniform tail, up to MAX_WINDOW: a period `w` no longer than it has a
    // uniform window, which the UNIFORM-run rule below rejects (periodic or not).
    let first = self.at_from_end(buf, 0);
    let uniform = (1..MAX_WINDOW)
      .find(|&k| self.at_from_end(buf, k) != first)
      .unwrap_or(MAX_WINDOW);
    // Smallest period first, so a 2-cycle reports period 2, not 4/6/…
    for w in uniform + 1..=MAX_WINDOW {
      let need = need(w);
      if self.len < need {
        // Larger windows need even more history; the loop is monotone in `w`.
        break;
      }
      // The last `need` items are periodic with period `w` iff
      // item[i] == item[i-w] for every i in the most-recent `need - w`.
      let mut periodic = true;
      for k in 0..(need - w) {
        if self.at_from_end(buf, k) != self.at_from_end(buf, k + w) {
          periodic = false;
          break;
        }
      }
      if periodic {
        // UNIFORM-run suppression (PR #249 review P1-3): a window whose
        // items are all IDENTICAL describes a long run of one repeated
        // fingerprint — textually legitimate input (a verbatim `====…`
        // separator row, dot leaders, repeated rule glyphs), not a loop.
        // Real macro loops re-read ≥2 distinct tokens per cycle
        // (`\def\x{a\x}` → a,\x,a,\x…), and the pure single-token
        // self-expansion `\def\x{\x}` is caught by the Expandable
        // self-recursion error before any guard. Note a uniform stream
        // matches EVERY w, so rejecting uniform windows here rejects the
        // whole stream (each larger window is uniform too) — by design.
        // Every `w` scanned here exceeds the uniform tail, so its window holds
        // two distinct items.
        return Some(w);
      }
    }
    None
  }
}

/// How long a detected period has held, on the caller's clock (boxes recorded, tokens read): from the first check
/// that saw it, through every later check, to now. A check that sees none ends the run. The stomach's guard Fatals
/// on a period only once it has held for a bounded stretch (OD #538), so repeated data or a counter loop that ends
/// inside the hold is no loop; one that runs past it still reads as one.
#[derive(Default)]
pub struct Persistence {
  since: Option<u64>,
}

impl Persistence {
  /// Forget the run.
  pub fn reset(&mut self) { self.since = None; }

  /// Note a check at clock reading `now` that saw the period (`holds`) or not; how long the run has held.
  #[inline]
  pub fn note(&mut self, holds: bool, now: u64) -> u64 {
    if holds {
      now.saturating_sub(*self.since.get_or_insert(now))
    } else {
      self.since = None;
      0
    }
  }
}

/// The least input pending in memory ([`crate::gullet::read_position`]) during a run of repetition. Data stored in
/// memory is a finite token list read to its end (tex.web §357), so eating it reaches a new low at every check; a loop
/// reaches one finitely often. The low is the run's own: a store replayed in chunks fills the input again (OD #538).
#[derive(Default)]
pub struct PendingLow {
  low:   Option<usize>,
  /// The least amount sampled since the last check: it covers every phase of a period, which a check every 256 boxes
  /// sees at shifting ones.
  least: Option<usize>,
}

impl PendingLow {
  /// Forget the run.
  pub fn reset(&mut self) { *self = Self::default(); }

  /// Note the input pending at a box.
  #[inline]
  pub fn sample(&mut self, pending: usize) {
    self.least = Some(self.least.map_or(pending, |least| least.min(pending)));
  }

  /// Note a check that saw a repetition or not (`repeats`): whether the input pending since the last check fell below
  /// the run's low. A check that sees none ends the run, as it ends [`Persistence`]'s.
  pub fn fell(&mut self, repeats: bool) -> bool {
    let least = self.least.take();
    if !repeats {
      self.low = None;
      return false;
    }
    let before = self.low;
    self.low = before.into_iter().chain(least).min();
    before.is_some() && self.low < before
  }
}

/// How many recent token spans [`SpanHistory`] keeps.
const SPAN_CAP: usize = 1024;
/// The largest input period, in boxes, [`SpanHistory::input_period`] looks for:
/// eight repetitions fill the ring.
pub const MAX_SPAN_PERIOD: usize = SPAN_CAP / 8;

/// The recent token spans behind the stomach's boxes: how many tokens the
/// gullet read for each box the stomach's [`CycleGuard`] records. A box period
/// alone cannot tell a loop from a long run over data: every point of a pgf
/// `plot[smooth]` digests the same content-free boxes (tkz-grapheur's
/// 11,000-point plot read as a 6-box cycle). A loop repeats the same boxes from
/// the same input; a run over data repeats them from input of varying length.
/// So a detected box period is a loop only when the spans repeat too, with a
/// period that is a multiple of the box period ([`Self::input_period`]).
#[derive(Default)]
pub struct SpanHistory {
  /// The ring, `SPAN_CAP` spans once the first [`Self::push`] allocates it (as [`CycleGuard`]'s).
  buf:  Box<[u32]>,
  head: usize,
  len:  usize,
}

impl SpanHistory {
  /// Forget every recorded span.
  pub fn reset(&mut self) {
    self.head = 0;
    self.len = 0;
  }

  /// Record the span of the newest box, with the register values read for it ([`take_span_salt`]): a counter loop
  /// reads the same input each period but a new count, so its spans do not repeat. The salt also holds where the input
  /// stands ([`crate::gullet::read_position`]): equal lines of a file are read from a new place each period.
  #[inline]
  pub fn push(&mut self, span: usize, salt: u64) {
    let salt = (salt.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as u32;
    let span = u32::try_from(span).unwrap_or(u32::MAX) ^ salt;
    match self.buf.get_mut(self.head) {
      Some(slot) => *slot = span,
      None => {
        self.buf = vec![0; SPAN_CAP].into_boxed_slice();
        self.buf[self.head] = span;
      },
    }
    self.head = (self.head + 1) % SPAN_CAP;
    self.len = (self.len + 1).min(SPAN_CAP);
  }

  /// The `k`-th most recent span (`k = 0` is newest) in `buf`, the allocated ring.
  #[inline]
  fn at_from_end(&self, buf: &[u32; SPAN_CAP], k: usize) -> u32 {
    buf[(self.head + SPAN_CAP - 1 - k) % SPAN_CAP]
  }

  /// The smallest period, a multiple of `box_period` up to
  /// [`MAX_SPAN_PERIOD`], with which the recorded spans repeat over the whole
  /// history (at least eight repetitions of it); `None` when they do not.
  pub fn input_period(&self, box_period: usize) -> Option<usize> {
    let buf: &[u32; SPAN_CAP] = (*self.buf).try_into().ok()?;
    let n = self.len;
    (box_period..=MAX_SPAN_PERIOD)
      .step_by(box_period.max(1))
      .filter(|&p| n >= 8 * p)
      .find(|&p| (0..n - p).all(|k| self.at_from_end(buf, k) == self.at_from_end(buf, k + p)))
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::common::number::Number;

  fn spans(stream: impl IntoIterator<Item = usize>) -> SpanHistory {
    let mut h = SpanHistory::default();
    for s in stream {
      h.push(s, 0);
    }
    h
  }

  /// A guard never pushed to holds no ring, so the gullet and stomach an exiting thread leaves behind
  /// (`crate::shrink_thread_engine`) hold none (they held 59 KB, measured per retired API worker); the first push
  /// allocates it, and a reset keeps it.
  #[test]
  fn the_rings_are_allocated_at_the_first_push() {
    let (mut guard, mut history) = (CycleGuard::default(), SpanHistory::default());
    assert!(guard.buf.is_empty() && history.buf.is_empty());
    assert_eq!(guard.detect(), None);
    assert_eq!(history.input_period(1), None);
    guard.push(7, 0);
    history.push(7, 0);
    assert_eq!((guard.buf.len(), history.buf.len()), (CAP, SPAN_CAP));
    assert_eq!((guard.buf[0], guard.len, guard.head), (7, 1, 1));
    guard.reset();
    history.reset();
    assert_eq!((guard.buf.len(), history.buf.len()), (CAP, SPAN_CAP));
  }

  #[test]
  fn constant_spans_repeat_with_any_box_period() {
    let h = spans(std::iter::repeat_n(4, 1500));
    assert_eq!(h.input_period(1), Some(1));
    assert_eq!(h.input_period(6), Some(6));
  }

  #[test]
  fn spans_repeating_at_a_multiple_of_the_box_period_repeat() {
    // A 2-box window whose input alternates over 12 boxes (two macros).
    let pattern = [3, 1, 3, 1, 3, 1, 4, 1, 4, 1, 4, 2];
    let h = spans((0..1500).map(|i| pattern[i % pattern.len()]));
    assert_eq!(h.input_period(2), Some(12));
    assert_eq!(h.input_period(4), Some(12));
    // A counter wrapping every 33 iterations of a 2-box loop: input period 66.
    let h = spans((0..1500).map(|i| if i % 66 == 65 { 9 } else { 3 }));
    assert_eq!(h.input_period(2), Some(66));
  }

  #[test]
  fn varying_spans_do_not_repeat() {
    // Coordinates of different lengths behind the same boxes (a smooth plot):
    // xorshift output, with no short period.
    let mut x: u32 = 0x9E37_79B9;
    let h = spans((0..1500).map(|_| {
      x ^= x << 13;
      x ^= x >> 17;
      x ^= x << 5;
      5 + (x % 7) as usize
    }));
    assert_eq!(h.input_period(6), None);
    assert_eq!(h.input_period(1), None);
  }

  #[test]
  fn a_moving_count_breaks_the_span_period() {
    // The same input every box, but a counter read once per 11-box period that moves (a finite `\loop`).
    let mut h = SpanHistory::default();
    for i in 0..1500u64 {
      h.push(1, if i % 11 == 10 { i / 11 } else { 0 });
    }
    assert_eq!(h.input_period(11), None);
  }

  /// OD #538: whether each check saw a new low, for the amounts sampled before it and whether it saw a repetition.
  #[test]
  fn a_store_eaten_falls_at_every_check_and_a_loop_settles() {
    let falls = |checks: &[(&[usize], bool)]| {
      let mut pending = PendingLow::default();
      checks
        .iter()
        .map(|(samples, repeats)| {
          samples.iter().for_each(|&n| pending.sample(n));
          pending.fell(*repeats)
        })
        .collect::<Vec<_>>()
    };
    assert_eq!(
      falls(&[(&[90, 80], true), (&[70, 60], true), (&[50, 0], true)]),
      [false, true, true],
      "data eaten"
    );
    assert_eq!(
      falls(&[(&[3, 9], true), (&[6, 3], true), (&[9, 3, 6], true)]),
      [false, false, false],
      "a loop of three phases"
    );
    assert_eq!(
      falls(&[
        (&[9, 1], true),
        (&[90], false),
        (&[80], true),
        (&[70], true)
      ]),
      [false, false, false, true],
      "a store filled again: the last run's low is forgotten"
    );
  }

  #[test]
  fn a_salt_new_once_a_period_breaks_it_and_a_repeating_one_does_not() {
    // Four boxes a line: a file's Mouth advances a line each period (OD #1648); a new Mouth each period reads the
    // same places again.
    let salted = |salt: fn(u64) -> u64| {
      let mut h = SpanHistory::default();
      for i in 0..1500u64 {
        h.push(3, salt(i));
      }
      h.input_period(4)
    };
    assert_eq!(salted(|i| (i / 4) << 32), None);
    assert_eq!(salted(|i| (i % 4) << 32), Some(4));
  }

  #[test]
  fn a_period_holds_until_a_check_misses_it() {
    let mut run = Persistence::default();
    assert_eq!(run.note(true, 1_000), 0);
    assert_eq!(run.note(true, 51_000), 50_000);
    assert_eq!(run.note(false, 51_256), 0);
    assert_eq!(run.note(true, 60_000), 0);
    assert_eq!(run.note(true, 60_256), 256);
  }

  #[test]
  fn a_guard_says_when_it_checked() {
    let mut g = CycleGuard::new();
    assert!(!g.checked());
    for i in 1..=2 * CHECK_EVERY {
      g.push(i as u64, 0);
      assert_eq!(g.checked(), i % CHECK_EVERY == 0, "push {i}");
    }
  }

  #[test]
  fn a_conversion_starts_with_no_folded_values() {
    note_value(Some(&RegisterValue::Number(Number(7))));
    note_input_line(1, 3);
    reset_value_salt();
    assert_eq!(
      (take_value_salt(), take_span_salt(), take_input_salt()),
      (0, 0, 0)
    );
  }

  #[test]
  fn a_line_read_salts_every_fold_and_a_value_not_the_input_one() {
    note_input_line(0, 1);
    let (token, span, input) = (take_value_salt(), take_span_salt(), take_input_salt());
    assert!(token != 0 && token == span && span == input);
    note_value(Some(&RegisterValue::Number(Number(7))));
    assert_eq!(take_input_salt(), 0);
    reset_value_salt();
  }

  #[test]
  fn an_input_period_past_the_ring_is_not_seen() {
    // Eight repetitions must fit the ring: period 160 over 1024 spans is not.
    let h = spans((0..2000).map(|i| if i % 160 == 0 { 9 } else { 3 }));
    assert_eq!(h.input_period(2), None);
  }

  fn run(stream: &[u64]) -> Option<usize> {
    let mut g = CycleGuard::new();
    let mut hit = None;
    // A level backlog: the guard's core periodicity contract.
    for &x in stream {
      if let Some(p) = g.push(x, 0) {
        hit = Some(p);
        break;
      }
    }
    hit
  }

  #[test]
  fn periodic_stream_with_draining_backlog_is_data() {
    // A perfect period-2 stream consumed while the backlog falls is
    // pre-built data (`\prg_replicate` output), not a loop.
    let mut g = CycleGuard::new();
    let n = 9 * REPEAT;
    let hit = (0..n).find_map(|i| g.push((i % 2) as u64, n - i));
    assert_eq!(hit, None);
  }

  /// A period-`p` stream whose backlog falls by `fall` each period. Each period re-pushes a body of `p - 1` items and
  /// reads it back, so the backlog swings by `p - 1` inside a period, as an `\eat#1` recursion's does.
  fn run_with_backlog(p: usize, fall: usize) -> Option<usize> {
    let mut g = CycleGuard::new();
    (0..20 * MAX_WINDOW * REPEAT).find_map(|i| {
      let backlog = 1_000_000 - fall * (i / p) + (p - 1 - i % p);
      g.push(1 + (i % p) as u64, backlog)
    })
  }

  #[test]
  fn a_period_consuming_one_pushed_back_item_is_data() {
    // `\def\eat#1{\ifx#1\relax\else\expandafter\eat\fi}` over a 30,000-token list: one item a period, a 9-token
    // (eat8) or 14-token (eat13) window, whose backlog falls by fewer items a check (256/9 = 28) than MAX_WINDOW.
    for p in [9, 14, 20, MAX_WINDOW] {
      assert_eq!(run_with_backlog(p, 1), None, "period {p}");
    }
  }

  #[test]
  fn data_eaten_after_a_refill_is_data() {
    // 2410.02434: a pgfplots list of `\pgfpl@@{nan}` (a 6-token window), refilled into the pushback in chunks and
    // eaten a token a read. The sample to compare lies inside the repetition, never before the refill, at any phase.
    for noise in (2000usize..2256).step_by(8) {
      let mut g = CycleGuard::new();
      let hit = (0..noise + 3000).find_map(|i| match i.checked_sub(noise) {
        None => g.push(10_000 + i as u64, 500),
        Some(k) => g.push(1 + (k % 6) as u64, 5_000 - k),
      });
      assert_eq!(hit, None, "{noise} reads before the refill");
    }
  }

  /// A 2-token argument of 200 to 256 tokens read at once after other input (2105.14066's fixed-exponent shift,
  /// 2111.01722's list of zeros): the older backlog sample lies before its refill unless the window reaches it.
  #[test]
  fn data_of_period_two_eaten_after_a_refill_is_data() {
    for length in [200, 230, 256, 300, 3000] {
      for noise in 2000usize..2256 {
        let mut g = CycleGuard::new();
        let hit = (0..noise + length).find_map(|i| match i.checked_sub(noise) {
          None => g.push(10_000 + i as u64, 500),
          Some(k) => g.push(1 + (k % 2) as u64, 5_000 - k),
        });
        assert_eq!(
          hit, None,
          "{length} tokens, {noise} reads before the refill"
        );
      }
    }
  }

  #[test]
  fn a_period_with_a_level_backlog_fires() {
    for p in [9, 14, 20, MAX_WINDOW] {
      assert_eq!(run_with_backlog(p, 0), Some(p), "period {p}");
    }
  }

  #[test]
  fn periodic_stream_with_growing_backlog_fires() {
    // `\def\x{\x\x}`-style growth: the backlog rises, the cycle is real.
    let mut g = CycleGuard::new();
    let hit = (0..9 * REPEAT).find_map(|i| g.push((i % 2) as u64, i));
    assert_eq!(hit, Some(2));
  }

  #[test]
  fn uniform_run_does_not_fire() {
    // A long run of IDENTICAL fingerprints is textually legitimate input
    // (a verbatim `====…` separator row, a dot-leader, a repeated rule
    // glyph) — NOT a loop. Real macro loops re-read at least two distinct
    // tokens (`\def\x{a\x}` → a, \x, a, \x …), and a pure single-token
    // self-expansion is caught by the Expandable self-recursion error
    // before any guard. PR #249 review P1-3.
    let s: Vec<u64> = std::iter::repeat_n(7, 20 * REPEAT).collect();
    assert_eq!(run(&s), None);
  }

  #[test]
  fn alternating_pair_still_fires() {
    // `\def\x{a\x}` shape: two distinct fingerprints alternating — the
    // canonical real loop must still be detected (as period 2).
    let s: Vec<u64> = (0..9 * REPEAT).map(|i| (i % 2) as u64).collect();
    assert_eq!(run(&s), Some(2));
  }

  #[test]
  fn detects_period_three() {
    // Stream must outlast the first throttled scan that sees >= 3*REPEAT items.
    let s: Vec<u64> = (0..9 * REPEAT).map(|i| (i % 3) as u64).collect();
    assert_eq!(run(&s), Some(3));
  }

  #[test]
  fn detects_period_ten() {
    let s: Vec<u64> = (0..20 * REPEAT).map(|i| (i % 10) as u64).collect();
    assert_eq!(run(&s), Some(10));
  }

  #[test]
  fn detects_period_up_to_max_window() {
    // A loop through fifteen macros, and one of exactly MAX_WINDOW items.
    for p in [15, MAX_WINDOW] {
      let s: Vec<u64> = (0..3 * p * REPEAT).map(|i| (i % p) as u64).collect();
      assert_eq!(run(&s), Some(p));
    }
  }

  #[test]
  fn a_uniform_tail_does_not_hide_a_longer_period() {
    // A period-12 window whose tail is four equal fingerprints: the
    // uniform-tail skip must stop below 12.
    // The first check that holds 12 * REPEAT items ends at item 1279, the
    // last of the four 9s (1279 % 12 = 7).
    let pattern: [u64; 12] = [1, 2, 3, 4, 9, 9, 9, 9, 5, 6, 7, 8];
    let s: Vec<u64> = (0..20 * REPEAT).map(|i| pattern[i % 12]).collect();
    assert_eq!(run(&s), Some(12));
  }

  #[test]
  fn ignores_non_cycle() {
    // Strictly increasing — never periodic.
    let s: Vec<u64> = (0..(50 * REPEAT) as u64).collect();
    assert_eq!(run(&s), None);
  }

  #[test]
  fn ignores_short_repeat() {
    // A window repeated only 50 times (< REPEAT) must NOT fire.
    let s: Vec<u64> = (0..REPEAT / 2 * 4).map(|i| (i % 4) as u64).collect();
    assert_eq!(run(&s), None);
  }

  #[test]
  fn ignores_period_over_max_window() {
    // A period past MAX_WINDOW repeated many times must NOT fire.
    let p = MAX_WINDOW + 1;
    let s: Vec<u64> = (0..p * 3 * REPEAT).map(|i| (i % p) as u64).collect();
    assert_eq!(run(&s), None);
  }

  #[test]
  fn reset_clears_history() {
    let mut g = CycleGuard::new();
    for _ in 0..150 {
      g.push(1, 0);
    }
    g.reset();
    // After reset, a fresh non-cyclic stream must not immediately fire.
    let mut hit = None;
    for i in 0..50 {
      if let Some(p) = g.push(i, 0) {
        hit = Some(p);
      }
    }
    assert_eq!(hit, None);
  }
}
