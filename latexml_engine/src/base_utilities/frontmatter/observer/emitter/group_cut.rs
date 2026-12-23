//! What a run cut from a field does with the groups its commands open and close (`group_steps::GroupStep`): the digestion's
//! record, since a paper's macro holds the command and no count of the run's tokens sees it.

use super::{super::group_steps::GroupStep, content::Field, emit::leading_spaces, *};

impl Field<'_> {
  /// The index of a field position, `None` before the field's first token.
  fn index(&self, pos: u16) -> Option<usize> { usize::from(pos).checked_sub(self.base) }

  /// Whether a command in `range` opens an environment or a group: `{\bc Ann Able, Bob Roe \ec}`'s `\bc` is no switch of the
  /// names' group (1207.5684).
  pub(super) fn opens_a_frame(&self, range: &std::ops::Range<usize>) -> bool {
    let environments = self.frames.environments.iter().filter(|step| step.opens);
    let opened = environments.map(|step| step.start);
    (opened.chain(self.frames.groups.iter().map(|group| group.opens)))
      .any(|at| self.index(at).is_some_and(|at| range.contains(&at)))
  }

  /// The groups the run `start..end` closes but does not open, innermost first.
  fn groups_closed_only(
    &self,
    start: usize,
    end: usize,
  ) -> impl DoubleEndedIterator<Item = &GroupStep> {
    self.frames.groups.iter().rev().filter(move |group| {
      self.index(group.opens).is_none_or(|at| at < start)
        && group
          .closes
          .and_then(|at| self.index(at))
          .is_some_and(|at| start <= at && at < end)
    })
  }

  /// `start`, or the opening of the group `start..end` closes where it starts right after it, spaces aside: `{\large Olga
  /// Kichakova}$^{1}$`, its first box's cover from the switch (1208.4825); `\bgroup\itshape Univ B\egroup, City B`, whose run
  /// from the switch closed the group around the whole entry and lost the city.
  pub(super) fn in_a_group(&self, start: usize, end: usize) -> usize {
    let tokens = self.tokens;
    let (mut depth, mut lowest) = (0, 0);
    for t in tokens.get(start..end).into_iter().flatten() {
      depth += t.group_step();
      lowest = lowest.min(depth);
    }
    let mut at = start;
    while let Some(before) = tokens[..at]
      .iter()
      .rposition(|t| t.get_catcode() != Catcode::SPACE)
    {
      let brace = lowest < 0 && tokens[before].group_step() > 0;
      if brace {
        lowest += 1;
      } else if !self
        .groups_closed_only(start, end)
        .any(|group| self.index(group.opens) == Some(before))
      {
        break;
      }
      at = before;
    }
    at
  }

  /// The groups the run `start..end` opens and does not close, innermost first.
  fn groups_left_open(
    &self,
    start: usize,
    end: usize,
  ) -> impl DoubleEndedIterator<Item = &GroupStep> {
    self.frames.groups.iter().rev().filter(move |group| {
      (self.index(group.opens)).is_some_and(|at| start <= at && at < end)
        && (group.closes)
          .and_then(|at| self.index(at))
          .is_none_or(|at| at >= end)
    })
  }

  /// `end` grown over what closes, right after the run `start..end`, the groups it opens ([`super::content::Field::balanced`]
  /// does over braces).
  pub(super) fn past_group_closers(&self, start: usize, end: usize) -> usize {
    let mut end = end;
    loop {
      let spaces = self.tokens.get(end..).map_or(0, leading_spaces);
      let closer = end + spaces;
      let closes = |group: &GroupStep| group.closes.and_then(|at| self.index(at)) == Some(closer);
      let Some(group) = self.groups_left_open(start, end).next() else {
        return end;
      };
      // (a call closing one with an argument of its own is more than a closer)
      let alone = (self.tokens.get(closer + 1)).is_none_or(|t| t.group_step() <= 0);
      if !closes(group) || !alone {
        return end;
      }
      end = closer + 1;
    }
  }

  /// `run`, the tokens of `start..end` without the runs `cuts`, its groups in pairs: one it closes but did not open opened before
  /// it, one it opens but does not close (`\bgroup Ann Able`, its `\egroup` after the next name) closed after it — each by its
  /// own command, as TeX pairs `\begingroup` with `\endgroup` alone (tex.web §1065).
  pub(super) fn groups_paired(
    &self,
    run: Vec<Token>,
    (start, end): (usize, usize),
    cuts: &[(usize, usize)],
  ) -> Vec<Token> {
    // (a step inside braces the run holds crosses them, `\begingroup … \href{…}{Matteo Scandi\endgroup}`, 2505.20064: nothing
    // around the run pairs it)
    let own = |at: Option<u16>| {
      let at = at.and_then(|at| self.index(at));
      at.is_some_and(|at| {
        cuts.iter().all(|&(s, t)| !(s..t).contains(&at))
          && self.tokens[start..at]
            .iter()
            .map(Token::group_step)
            .sum::<i32>()
            == 0
      })
    };
    let mut out: Vec<Token> = (self.groups_closed_only(start, end))
      .filter(|group| own(group.closes))
      .map(|group| group.commands.0)
      .collect();
    out.reverse();
    out.extend(run);
    // (one the field never closes stays open, its Error TeX's: `Ann Able\begingroup\bfseries Bob \and Carl`)
    out.extend(
      (self.groups_left_open(start, end))
        .filter(|group| group.closes.is_some() && own(Some(group.opens)))
        .map(|group| group.commands.1),
    );
    out
  }
}
