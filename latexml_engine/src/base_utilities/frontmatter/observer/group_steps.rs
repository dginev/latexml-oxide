//! The groups a frontmatter field's tokens open and close by commands (`\bgroup`, `\begingroup`, a paper's macro holding
//! one), as the digestion's frames say them: a count of tokens sees none in a macro. Braces are the tokens' own balance
//! (`Token::group_step`), environments `field_notes::EnvironmentStep`'s.

use latexml_core::{
  common::{numeric_ops::NumericOps, store::Stored},
  state::{get_frame_depth, lookup_conditional, value_in_frame},
  stomach::group_commands_at,
  token::{Token, field_prov_pos},
  tokens::Tokens,
};

use super::field_notes::EnvironmentStep;

/// A group a command of the field opens: the field position of what opened it and of what closed it (a macro's call where its
/// expansion did), `None` where the field leaves it open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupStep {
  pub opens:    u16,
  pub closes:   Option<u16>,
  /// a command that opens one, as this was opened, and the one that closes it
  pub commands: (Token, Token),
}

/// The environments and the groups a field's tokens open and close by commands, as the digestion's frames say them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldFrames {
  pub environments: Vec<EnvironmentStep>,
  pub groups:       Vec<GroupStep>,
  /// what each conditional's own token read, `start..end`: its test and the branch it skipped (`end` past the field where
  /// nothing of the field follows)
  pub conditionals: Vec<(u16, u16)>,
  /// what each expandable primitive read, `start..end`: `\csname…\endcsname`, `\the` with its register, `\number` with its
  /// number, `\expandafter` with what it expanded
  pub chains:       Vec<(u16, u16)>,
  /// where an `\omit` outside any alignment began a row, each time: a cell of the author line itself (`emitter::cells`)
  pub omits:        Vec<u16>,
  /// the inks whose run prints something else digested again, a run of the field holding a conditional (`emitter::ink_check`)
  pub unlike:       Vec<(u16, u16)>,
  /// whether the field leaves a conditional open
  pub open_if:      bool,
  /// where an expansion raised an Error ([`FieldFrames::branches_taken`] asks for those in a conditional's test)
  pub failed:       Vec<u16>,
}

/// A field's text as its conditionals left it ([`FieldFrames::branches_taken`]).
pub struct BranchesTaken {
  pub list:        Tokens,
  /// what they took out, which prints nothing digested alone
  pub dropped:     Tokens,
  /// how many of those stood before the position asked about
  pub before:      usize,
  /// a test raised an Error, which a cut text would not raise again
  pub failed_test: bool,
}

impl FieldFrames {
  pub fn is_empty(&self) -> bool {
    self.environments.is_empty() && self.groups.is_empty() && self.conditionals.is_empty()
  }

  /// Whether a conditional read the token at `pos`: its own, its test's or a branch's it skipped.
  pub fn read_by_a_conditional(&self, pos: usize) -> bool {
    (self.conditionals.iter())
      .any(|&(start, end)| (usize::from(start)..usize::from(end)).contains(&pos))
  }

  /// `content` (its first token at position 0) as its conditionals left it, `before` counted to `at`; `None` where a part
  /// of one is outside the text, in a macro (an `\if…` of its own, the `\fi` in the text) or past the text's end
  /// (`\IEEEauthorblockA{… \if\sw1 E-mail: …} \else … \fi`, 2606.17718), which no cut of the text takes out.
  pub fn branches_taken(&self, content: &[Token], at: usize) -> Option<BranchesTaken> {
    let read = |i: &usize| self.read_by_a_conditional(*i);
    let (dropped, kept): (Vec<usize>, Vec<usize>) = (0..content.len()).partition(read);
    let text = |at: &[usize]| Tokens::new(at.iter().map(|&i| content[i]).collect());
    let whole = !self.open_if
      && kept
        .iter()
        .all(|&i| lookup_conditional(&content[i]).is_none());
    whole.then(|| BranchesTaken {
      list:        text(&kept),
      before:      dropped.iter().filter(|&&i| i < at).count(),
      dropped:     text(&dropped),
      failed_test: (self.failed.iter()).any(|&pos| self.read_by_a_conditional(usize::from(pos))),
    })
  }

  /// The positions `start..end` of what closes an environment or a group.
  pub fn closing_runs(&self) -> impl Iterator<Item = (u16, u16)> + '_ {
    let environments = self.environments.iter().filter(|step| !step.opens);
    let groups = self.groups.iter().filter_map(|group| group.closes);
    environments
      .map(|step| (step.start, step.end))
      .chain(groups.map(|at| (at, at + 1)))
  }
}

/// The group steps of a field being digested, and the frames above the rehearsal's own that say them.
#[derive(Debug, Default)]
pub struct GroupNotes {
  steps:  Vec<GroupStep>,
  /// the frame depth the notes began at
  base:   usize,
  /// the frames open past it, outermost first: each one's serial, and the step a command's group makes
  frames: Vec<(Option<i64>, Option<usize>)>,
}

impl GroupNotes {
  pub fn begin() -> Self {
    GroupNotes {
      base: get_frame_depth(),
      ..Self::default()
    }
  }

  pub fn steps(&self) -> &[GroupStep] { &self.steps }

  /// The field token at `pos` was invoked: the frames gone since the last one closed here, a new one opened where its opener stands.
  pub fn heard(&mut self, pos: u16) {
    let open = get_frame_depth().saturating_sub(self.base);
    if open == self.frames.len() {
      return;
    }
    let serial = |frame: usize| match value_in_frame("lx@frame@id", open - 1 - frame) {
      Some(Stored::Number(id)) => Some(id.value_of()),
      _ => None,
    };
    let kept = self
      .frames
      .iter()
      .enumerate()
      .take(open)
      .take_while(|(n, (id, _))| *id == serial(*n))
      .count();
    for (_, step) in self.frames.drain(kept..) {
      if let Some(step) = step {
        self.steps[step].closes = Some(pos);
      }
    }
    for frame in kept..open {
      let step = group_commands_at(open - 1 - frame)
        .filter(|(opener, _)| opener.prov != 0 && opener.group_step() == 0)
        .map(|(opener, closer)| {
          self.steps.push(GroupStep {
            opens:    field_prov_pos(opener.prov),
            closes:   None,
            commands: (Token { prov: 0, ..opener }, closer),
          });
          self.steps.len() - 1
        });
      self.frames.push((serial(frame), step));
    }
  }
}
