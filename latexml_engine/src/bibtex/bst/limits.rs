//! What a style and its `.bib`s may use: they are a stranger's files, and one that needs more is given up.

use latexml_core::state::{Scope, assign_value, lookup_bool, lookup_int};

use super::string::BstStr;

/// What stopped a style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
  Steps,
  Reruns,
  Depth,
  Stack,
  Size,
  Entries,
}

/// The most a list may use; the steps and the tokens, the document's lists together.
#[derive(Debug, Clone)]
pub struct Limits {
  /// Tokens of the style run and pieces of text read or made, over all the reruns: a few seconds.
  pub steps:  u64,
  /// How often a cited entry's own citations have the `.bib`s read again.
  pub reruns: usize,
  /// The bytes of one string.
  pub string: usize,
  /// The bytes in memory, of the `.bib`s' fields, of the style's variables and stack and of what it wrote, with the
  /// record of their fields. Counted when as many new ones were made, so twice as many can be there.
  pub text:   usize,
  /// The bytes of the heads LaTeX then reads.
  pub heads:  usize,
  /// The entries times their fields and variables (`ENTRY` more for the entry itself).
  pub slots:  usize,
  pub stack:  usize,
  /// Functions that call functions.
  pub depth:  usize,
  /// The tokens TeX reads of the heads: a style may write TeX that never ends.
  pub reads:  Reads,
}

/// A number of tokens for the document, and one more for each head, up to a last.
#[derive(Debug, Clone)]
pub struct Reads {
  pub document: usize,
  pub head:     usize,
  pub most:     usize,
}

impl Default for Limits {
  /// The largest honest runs measured (205 lists, 116 styles) take 20 million steps, make 268 MB, a string of 27 KB, a
  /// stack of 24 and calls 91 deep.
  fn default() -> Self {
    Limits {
      steps:  300_000_000,
      reruns: 2_000,
      string: 1_000_000,
      text:   100_000_000,
      heads:  10_000_000,
      slots:  10_000_000,
      stack:  1_000,
      depth:  2_000,
      // (40,000 plain entries read 20 to 40 million)
      reads:  Reads {
        document: 2_000_000,
        head:     4_000,
        most:     100_000_000,
      },
    }
  }
}

impl Limits {
  /// The bytes of a `.bst` that is read; TeX Live's longest has 142 KB.
  pub const SOURCE: usize = 4_000_000;
  /// What an entry takes beside its slots, in slots.
  const ENTRY: usize = 20;

  /// Whether `entries` with `slots` each fit.
  pub fn check_entries(&self, entries: usize, slots: usize) -> Result<(), Limit> {
    match entries.checked_mul(slots + Self::ENTRY) {
      Some(used) if used <= self.slots => Ok(()),
      _ => Err(Limit::Entries),
    }
  }

  pub fn check_string(&self, len: usize) -> Result<(), Limit> { within(len, self.string) }
  pub fn check_text(&self, len: usize) -> Result<(), Limit> { within(len, self.text) }
  pub fn check_heads(&self, len: usize) -> Result<(), Limit> { within(len, self.heads) }
}

fn within(size: usize, limit: usize) -> Result<(), Limit> {
  if size > limit {
    Err(Limit::Size)
  } else {
    Ok(())
  }
}

/// The limits, and what the document's lists have used of them.
#[derive(Debug)]
pub struct Budget {
  pub limits: Limits,
  steps:      u64,
  reruns:     usize,
  heads:      usize,
  reads:      usize,
}

const GIVEN_UP: &str = "lx@bst@given@up";
const STEPS: &str = "lx@bst@steps";
const HEADS: &str = "lx@bst@heads";
const READS: &str = "lx@bst@reads";

impl Budget {
  /// The bytes of text one step reads or makes.
  const STEP: usize = 8;

  pub fn new(limits: Limits) -> Self {
    Budget {
      limits,
      steps: 0,
      reruns: 0,
      heads: 0,
      reads: 0,
    }
  }

  /// What the document's earlier lists left; `None` once a style was given up ([`Budget::give_up`]).
  pub fn of_document() -> Option<Self> {
    let used = |name| lookup_int(name).max(0);
    (!lookup_bool(GIVEN_UP)).then(|| Budget {
      steps: used(STEPS) as u64,
      heads: used(HEADS) as usize,
      reads: used(READS) as usize,
      ..Budget::new(Limits::default())
    })
  }

  /// Keeps what a list used for the document's next one.
  pub fn keep(&self) {
    let used = [
      (STEPS, self.steps as i64),
      (HEADS, self.heads as i64),
      (READS, self.reads as i64),
    ];
    for (name, used) in used {
      assign_value(name, used, Some(Scope::Global));
    }
  }

  /// A style passed a limit: the document runs no other, or each of its lists would take as long.
  pub fn give_up() { assign_value(GIVEN_UP, true, Some(Scope::Global)); }

  /// The next list: its reruns are its own.
  pub(super) fn start_list(&mut self) { self.reruns = 0; }

  /// How many tokens TeX may read of the next list's `heads`.
  pub fn reads_for(&mut self, heads: usize) -> usize {
    self.heads = self.heads.saturating_add(heads);
    let Reads { document, head, most } = self.limits.reads;
    let all = document.saturating_add(self.heads.saturating_mul(head));
    all.min(most).saturating_sub(self.reads)
  }

  /// TeX read `tokens` of a list's heads.
  pub fn note_reads(&mut self, tokens: usize) { self.reads = self.reads.saturating_add(tokens); }

  pub fn spend(&mut self, steps: usize) -> Result<(), Limit> {
    self.steps = self.steps.saturating_add(steps as u64);
    if self.steps > self.limits.steps {
      return Err(Limit::Steps);
    }
    Ok(())
  }

  /// One step, and those `bytes` of text take.
  pub fn spend_text(&mut self, bytes: usize) -> Result<(), Limit> {
    self.spend(1 + bytes / Self::STEP)
  }

  pub fn rerun(&mut self) -> Result<(), Limit> {
    self.reruns += 1;
    if self.reruns > self.limits.reruns {
      return Err(Limit::Reruns);
    }
    Ok(())
  }

  /// Whether `texts` fit in memory together.
  pub fn check_memory<'t>(&mut self, texts: impl Iterator<Item = &'t BstStr>) -> Result<(), Limit> {
    let (mut size, mut count) = (0usize, 0);
    for text in texts {
      size = size.saturating_add(text.size());
      count += 1;
    }
    self.spend(count)?;
    self.limits.check_text(size)
  }
}
