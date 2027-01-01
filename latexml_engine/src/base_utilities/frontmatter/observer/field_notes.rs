//! A rehearsal's notes on what its boxes do not hold ([`FieldNotes`]): the definitions and the errors of a frontmatter
//! field's tokens, by position, taken on each field token's invocation (core `token::FieldNotesHook`).

use std::{cell::RefCell, rc::Rc};

use latexml_core::{
  BoxOps, T_CS,
  common::{
    arena::SymStr,
    error::{REPORT, Result},
    object::Object,
    store::Stored,
  },
  definition::{
    ExpansionBody, argument::ArgWrap, conditional::ConditionalType, expandable::Expandable,
    origin::DefinitionOrigin,
  },
  digested::{Digested, DigestedData},
  document::FIELD_FORMULA_START_PROPERTY,
  gullet::{mouth_depth, pushback_is_empty, pushback_len, with_pushback},
  keyvals::KeyVals,
  state::{self, MeaningAssigned, if_stack_depth, lookup_conditional, lookup_definition},
  stomach::{field_position_encloses, field_token_encloses, token_stack_depth, with_box_list},
  token::{
    Catcode, FieldCover, FieldInvocation, TOKEN_EXPANDAFTER, Token, field_cover_pending,
    field_prov_field, field_prov_pos, set_field_notes_hook,
  },
  tokens::Tokens,
};

use super::{
  emitter::OMIT,
  events::BreakKind,
  group_steps::{FieldFrames, GroupNotes},
  rehearsal::footnote_counter,
};
use crate::base_utilities::clean_frontmatter_labels;

/// A definition made while a rehearsal digests a field's tokens ([`FieldNotes`]): what no box says, a definition printing
/// nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDeclaration {
  /// where it starts: the position of the field's token that made it, a definer or the call of a macro whose expansion is
  /// the definer, or before it what leads to it ([`FieldNotes::lead`]: `\global`, `\long`, `\expandafter`)
  pub start:    u16,
  /// one past the last position that invocation read
  pub end:      u16,
  /// the meanings it assigned, in order, each once
  pub definees: Vec<SymStr>,
  /// whether every one of them was assigned globally
  pub global:   bool,
  /// the groups open around it, in the field
  pub depth:    usize,
  /// its call may still be being read ([`field_notes_after`])
  open:         bool,
  /// the position of the invocation that made it, which a macro's expansion shares
  call:         u16,
  /// the field's call it ran at, its token being one of the body of a macro the field defined ([`in_a_definition`]): that
  /// token's position says where it was written, the call where it runs ([`FieldNotes::last_call`])
  run_at:       Option<(u16, u16)>,
  /// one past the last position its call read, the call's inner macros reading on past `end` (babel's robust
  /// `\foreignlanguage`, `\ifthenelse`'s branches: 2606.14878, 2605.24599); its span's end once settled;
  /// 0 for one made after its call printed
  read:         u16,
}

impl FieldDeclaration {
  /// Whether what it defined outlives the call that made it: global, or in no group of the field. A group of the call's own
  /// ends with it (`\begingroup\def\thefootnote{…}\footnote[0]{…}\endgroup`: 0903.4816, 2311.17684, 2602.15181).
  fn outlives_its_call(&self) -> bool { self.global || self.depth == 0 }
}

/// An environment a field's tokens open or close, as the digestion's frames say it, whatever spells it (`\\begin`, a `\\let` copy,
/// a macro pair; no `\\begin` under `\\detokenize`): the positions of what did it, `start..end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvironmentStep {
  pub start: u16,
  pub end:   u16,
  pub opens: bool,
}

/// A creator call of the frontmatter API a block's own expansion makes (`\lx@add@creator[keys]{name}`, bound to the
/// rehearsal's `\lx@fm@obs@creator`, which prints the name: PoS's and JHEP's `\speaker{…}`, `[role=speaker]`; ams's
/// `\contrib[…]{…}`, `[role=contributor, name={…}]`): its keyvals, Perl's API argument, which no box holds, and the
/// positions its name's tokens take (`events::creator_roles`).
#[derive(Debug, Clone, PartialEq)]
pub struct FieldCreator {
  /// the keyvals as tokens, as the call gave them ([`KeyVals::revert`]), but its `annotations`: what the emitter writes on
  /// Perl's call, with `annotations` once
  pub keys:        Tokens,
  /// the role they give (the KeyVals' last `role`, as `\lx@add@frontmatter@now` reads it)
  pub role:        Option<String>,
  /// the labels they give (the last `annotations`), which the emitter's labels join
  pub annotations: Option<Tokens>,
  pub start:       u16,
  /// one past the last position
  pub end:         u16,
}

impl FieldNotes {
  /// The environments and the groups the field's tokens opened and closed; the group an environment's own code opens is the
  /// environment's.
  pub fn frames(&self) -> FieldFrames {
    let environments = self.environments.clone();
    let mut groups = self.groups.steps().to_vec();
    groups.retain(|group| {
      !environments
        .iter()
        .any(|step| step.opens && step.start == group.opens)
    });
    FieldFrames {
      environments,
      groups,
      conditionals: self.conditionals.clone(),
      chains: self.chains.clone(),
      omits: self.omits.clone(),
      unlike: Vec::new(),
      open_if: self.conditionals_open > self.if_depth_begun,
      failed: self.failed.clone(),
    }
  }
}

impl FieldCreator {
  /// The labels its `annotations` give the creator its name makes, Perl's `\lx@add@creator[annotations={ed}]` (the reading's
  /// requests of that creator, `resolver::Input::Block::calls`; the emitter's keys, `emitter::emit::creator_keys`), cleaned as
  /// the API cleans them, Perl's `cleanFrontmatterLabels` (Base_Utility.pool.ltxml:360-372: `\rm` out, `\ref{x}` the label
  /// `LABEL:x`, spaces `_`).
  pub fn labels(&self) -> Vec<String> {
    self
      .annotations
      .as_ref()
      .map(|labels| clean_frontmatter_labels(&labels.to_string(), ""))
      .unwrap_or_default()
  }
}

/// A call of a block break its binding declares (`Policy::block_breaks`), a command printing whatever the class makes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldBreak {
  /// the position of the call
  pub at:      u16,
  /// the command
  pub command: Token,
  /// what it breaks
  pub kind:    BreakKind,
}

/// A rehearsal's notes on what its boxes do not hold, by the field position of the invocation (the stomach's, right after
/// it read what it reads: `field_notes_after`), open from [`field_notes_begin`] to [`field_notes_end`].
#[derive(Debug, Default)]
pub struct FieldNotes {
  /// the definitions made by invocations that made no box ([`FieldDeclaration`])
  pub declarations:  Vec<FieldDeclaration>,
  /// the positions `start..end` of the invocations during which errors were raised, each with how many
  pub errors:        Vec<(u16, u16, usize)>,
  /// the positions the field's tokens end at (the reach of the field's last invocation)
  end:               u16,
  /// the calls of a block break its binding declares ([`FieldBreak`])
  pub breaks:        Vec<FieldBreak>,
  /// the creator calls the block's own expansion made ([`FieldCreator`])
  pub creators:      Vec<FieldCreator>,
  /// which commands those are
  block_breaks:      Vec<(Token, BreakKind)>,
  /// the errors counted so far, and the groups open and the tokens being invoked when the notes began
  errors_seen:       usize,
  depth:             usize,
  stack:             usize,
  /// the meaning log's last read, an empty buffer between two reads (`state::swap_meaning_log`)
  assigned:          Vec<MeaningAssigned>,
  /// the field's tokens by position, what was called there ([`keep_declared`]), the first at each
  field:             Vec<Option<Token>>,
  /// the runs of a kernel's or a binding's macro a paper's macro reached, or of a title-code command, being read
  /// ([`close_runs`]): the position they take, the mouths open and how many tokens the pushback held before each
  kernel_runs:       Vec<(u16, usize, usize)>,
  /// the commands of the class's title code the author markup defines for an author block (`AuthorMarkup::title_code`),
  /// which assign on the title code's account ([`keep_declared`], [`field_expansion`])
  title_code:        Vec<Token>,
  /// where the prefixes waiting for their command start (`\global`, `\long`). With the `\expandafter`s expanded right before
  /// it they lead to a declaration ([`read_lead`]), since a content read of its span without them would be another definition,
  /// or run `\csname` on its own (`\expandafter\def\csname ww\endcsname{1}`, repro `event_declaration_span_holds_its_lead`).
  /// Invocations, not positions: an earlier declaration, a font switch or a conditional ends it, and what those read is theirs
  /// (`\let\xa\global\def\y{1}`, `\ifx\global\global\def\y{1}\fi`)
  lead:              Option<u16>,
  /// the same, as the invocation being noted reads it
  lead_read:         Option<u16>,
  /// the last run of one field token expanded since the last invocation, where it starts (an `\expandafter` chain's), and that of
  /// the invocation being noted: the expansions of a block of a thousand names, no list of them
  expanded:          Option<(u16, Token)>,
  read_expanded:     Option<(u16, Token)>,
  /// whether a declaration's call may still be being read ([`FieldDeclaration`] `open`)
  any_open:          bool,
  /// the last call of a macro at a position no definition of the field holds, and as far as it read: what a token of a body the
  /// field defined runs at ([`FieldDeclaration::run_at`]), `\def\m{\def\n{1}} Ann\m`'s `\n` at `\m` past " Ann"
  last_call:         Option<(u16, u16)>,
  /// the last call of the field heard, as far as it read ([`note_call_read`])
  call_read:         Option<CallRead>,
  /// the environments opened and closed ([`EnvironmentStep`]), and what reading them takes: the frames and environments open at
  /// the last field token heard, and that token, whether it was expanded (what it opens is open by the next token heard); and the
  /// position of the last `\begin` or `\end` heard and as far as what ran at its position read (its arguments, the
  /// environment's own: `{tabular}{c}`), which says what changed there
  pub environments:  Vec<EnvironmentStep>,
  frames_heard:      usize,
  open_heard:        usize,
  token_heard:       Option<(u16, u16, bool, bool)>,
  meaning_heard:     Option<(u16, u16)>,
  /// the groups commands open and close ([`GroupNotes`])
  pub groups:        GroupNotes,
  /// what the conditionals read ([`FieldFrames::conditionals`])
  conditionals:      Vec<(u16, u16)>,
  /// what the expandable primitives read ([`FieldFrames::chains`]), and the last expansion of a field token, as far as it read
  chains:            Vec<(u16, u16)>,
  chain_read:        (u16, u16),
  /// where an `\omit` no alignment read began a row of the author table ([`FieldFrames::omits`]), and the row's first box
  omits:             Vec<u16>,
  row_at:            usize,
  /// how many conditionals the last expansion left open, and how many were open when the notes began
  conditionals_open: usize,
  if_depth_begun:    usize,
  /// where an expansion raised an Error ([`FieldFrames::failed`]), and the errors counted at the last expansion
  failed:            Vec<u16>,
  errors_expanded:   usize,
  /// `\c@footnote` as the last invocation left it (`None`: the format has none), and the positions `start..end` of the
  /// invocations that moved it, making no box: an assignment of the register, whatever spells it
  /// (`\addtocounter{footnote}{-2}`, `\setcounter`, `\global\advance\c@footnote`), which no event says. The rehearsal's
  /// own note and mark bindings never step it (`rehearsal::load`), so each move is the block's own (1507.05018's Ombao)
  footnote:          Option<i64>,
  pub counter_moves: Vec<(u16, u16)>,
  /// each of those moves' position and the value it moved the counter from
  moved_from:        Vec<(u16, Option<i64>)>,
  /// the one-level expansions of the document's macros the field calls ([`HeldExpansion`]), the first at each position
  pub expansions:    Vec<HeldExpansion>,
  /// the calls whose definitions left [`Self::declarations`] since the call prints too, so no replay holds them apart from
  /// what it prints (` \footnote{#2} \newcounter{#1} `: 2407.13730, 2606.19583); only those a later token can read
  /// ([`FieldDeclaration::outlives_its_call`])
  pub printing:      Vec<PrintingCall>,
}

/// The expansion of a field token that calls a macro the document defined, of no parameters ([`FieldNotes::expansions`]): its
/// positions `at..end` and the tokens it expanded to, which the field's text holds in its place
/// (`reading::unfold_held_names`: `\author{\Authors}`, 2103.13804).
#[derive(Debug, Clone, PartialEq)]
pub struct HeldExpansion {
  pub at:     u16,
  pub end:    u16,
  pub tokens: Tokens,
}

/// A field's call as far as it read: its position, one past the last position it or its expansion's tokens read, and whether
/// a token of its arguments made a box yet ([`note_call_read`]).
#[derive(Debug, Clone, Copy)]
struct CallRead {
  at:      u16,
  read:    u16,
  printed: bool,
}

/// A call whose definitions print too ([`FieldNotes::printing`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintingCall {
  /// its positions `start..end`
  pub span:     (u16, u16),
  /// the meanings it assigned
  pub definees: Vec<SymStr>,
  /// whether every one of them was assigned globally: a local one ends with the group around it, the author's cell
  pub global:   bool,
}

/// How many environments are open: the frames binding `current_environment` (an environment a binding defines).
fn environments_open() -> usize {
  state::with_stacked_values("current_environment", |open| open.len())
}

/// Note the field token at `pos` heard ([`FieldNotes::environments`]). One whose meaning is `\begin` or `\end` says it, a `\let` copy
/// too, a raw environment's (`\newenvironment`, `{CJK*}`, 2609.05616) that no frame says, its extent as far as what runs at its
/// position reads (the environment's arguments: `\begin{tabular}{c}`); else the frames: one what a macro's expansion opened (a pair
/// of macros), or an alignment's cell read, says by the next token heard. A frame count unchanged since the last says no environment
/// changed either, the read a letter of a name takes.
fn note_environment(token: &Token, pos: u16, reach: u16, expanded: bool) {
  let frames = state::get_frame_depth();
  let by_meaning = if token.get_catcode() == Catcode::CS {
    lookup_definition(token).ok().flatten().and_then(|meaning| {
      meaning.get_cs().with_cs_name(|name| match name {
        "\\begin" => Some(true),
        "\\end" => Some(false),
        _ => None,
      })
    })
  } else {
    None
  };
  FIELD_NOTES.with(|notes| {
    let notes = &mut *notes.borrow_mut();
    // (what runs at the position of a `\begin` or `\end` heard is read too, its frame count unchanged: `\begin{small}`'s
    // `\begingroup` opens the frame, its `\lx@setcurrenvir` then the environment, which the `\begin` said — left unread, the
    // next group's frame (`Universit{\`a}`) heard it as an environment opened there, which the `\end` closed: the line's run
    // took that `\end` and not its `\begin`, 2512.19748)
    let at_said = notes.meaning_heard.is_some_and(|(at, _)| at == pos);
    if frames != notes.frames_heard || at_said {
      notes.frames_heard = frames;
      let open = environments_open();
      if open != notes.open_heard {
        // (a macro's expansion did it, by this token; or what an alignment's cell read before it, past the last token heard; else
        // this token's own invocation. What a `\begin` or `\end` heard did, it said)
        let (start, end) = match notes.token_heard {
          Some((_, _, true, true)) => (pos, pos),
          Some((heard, _, true, false)) => (heard, pos),
          Some((_, read_to, false, _)) if read_to < pos => (read_to, pos),
          _ => (pos, reach.max(pos + 1)),
        };
        let opens = open > notes.open_heard;
        // (a position whose `\begin` or `\end` was heard said it: a macro's `\begin{tikzpicture}…\end{tikzpicture}`, its tokens
        // all at its call's position, closes once, 2210.03748; and what its reading read, an `{array}`'s arguments in a formula)
        let said = notes
          .meaning_heard
          .is_some_and(|(at, read)| at == pos || (at <= start && start < read));
        if start != end && !said {
          for _ in 0..open.abs_diff(notes.open_heard) {
            notes
              .environments
              .push(EnvironmentStep { start, end, opens });
          }
        }
        notes.open_heard = open;
      }
    }
    // (what runs at a `\begin`'s position reads its environment's arguments: its extent)
    if let Some((at, read)) = &mut notes.meaning_heard
      && *at == pos
    {
      *read = (*read).max(reach);
      for step in notes
        .environments
        .iter_mut()
        .rev()
        .take_while(|step| step.start == pos)
      {
        step.end = step.end.max(reach);
      }
    }
    if let Some(opens) = by_meaning {
      notes.meaning_heard = Some((pos, reach.max(pos + 1)));
      notes.environments.push(EnvironmentStep {
        start: pos,
        end: reach.max(pos + 1),
        opens,
      });
    }
    notes.token_heard = Some((pos, reach.max(pos + 1), expanded, by_meaning.is_some()));
  });
}

/// Note the groups the token at `pos` opened or closed ([`GroupNotes::heard`]).
fn note_groups(pos: u16) { FIELD_NOTES.with(|notes| notes.borrow_mut().groups.heard(pos)); }

/// Note a creator call the notes' tokens make ([`FieldCreator`]): its keyvals and the positions of its name's tokens of the
/// field. A name none of whose tokens is the field's is no name the block's events can say.
pub fn note_creator_call(keys: &KeyVals, name: &Tokens) -> Result<()> {
  let positions = name
    .unlist_ref()
    .iter()
    .filter(|t| field_prov_field(t.prov) == 2)
    .map(|t| field_prov_pos(t.prov));
  let (Some(start), Some(end)) = (positions.clone().min(), positions.max()) else {
    return Ok(());
  };
  // (its keys but its annotations, which the emitter writes once, joined with the reading's labels: a key given twice is a
  // list to Perl's KeyVals, KeyVals.pm:294-300, not the last value)
  let mut others = keys.clone();
  others.set_value("annotations", ArgWrap::None, false)?;
  let creator = FieldCreator {
    keys: others.revert()?,
    role: keys
      .get_value("role")
      .map(|role| role.to_string())
      .filter(|role| !role.is_empty()),
    annotations: keys
      .get_value("annotations")
      .and_then(|labels| labels.clone().owned_tokens()),
    start,
    end: end.saturating_add(1),
  };
  FIELD_NOTES.with(|notes| notes.borrow_mut().creators.push(creator));
  Ok(())
}

/// The environments and groups noted so far ([`FieldNotes::frames`]), for what reads a span while the notes are open.
pub fn field_frames() -> FieldFrames { FIELD_NOTES.with(|notes| notes.borrow().frames()) }

thread_local! {
  /// The notes being taken ([`field_notes_begin`]).
  static FIELD_NOTES: RefCell<FieldNotes> = RefCell::default();
}

/// Begin the notes of the tokens about to be digested, `tokens` the field's (a rehearsal's; rehearsals are not nested,
/// their journals not being: `state::begin_assignment_journal`). Their positions' end bounds what the last of them read.
pub fn field_notes_begin(
  tokens: &Tokens,
  block_breaks: &[(&str, BreakKind)],
  title_code: &[Token],
) {
  let mut field: Vec<Option<Token>> = Vec::new();
  for token in tokens.unlist_ref().iter().filter(|t| t.prov != 0) {
    let pos = usize::from(field_prov_pos(token.prov));
    if field.len() <= pos {
      field.resize(pos + 1, None);
    }
    field[pos].get_or_insert(*token);
  }
  let end = u16::try_from(field.len()).unwrap_or(u16::MAX);
  FIELD_NOTES.with(|notes| {
    *notes.borrow_mut() = FieldNotes {
      end,
      field,
      errors_seen: REPORT.borrow().error,
      depth: state::get_frame_depth(),
      frames_heard: state::get_frame_depth(),
      groups: GroupNotes::begin(),
      conditionals_open: if_stack_depth(),
      if_depth_begun: if_stack_depth(),
      open_heard: environments_open(),
      stack: token_stack_depth(),
      footnote: footnote_counter(),
      block_breaks: block_breaks
        .iter()
        .map(|(command, kind)| (T_CS!(*command), *kind))
        .collect(),
      title_code: title_code.to_vec(),
      ..FieldNotes::default()
    };
  });
  set_field_notes_hook(Some(field_notes_after));
}

/// End the notes ([`field_notes_begin`]), each declaration's span a run of the field a replay can read
/// ([`settle_declarations`]).
pub fn field_notes_end() -> FieldNotes {
  set_field_notes_hook(None);
  let mut notes = FIELD_NOTES.with(RefCell::take);
  if !notes.declarations.is_empty() {
    settle_declarations(&mut notes);
  }
  notes
}

/// The spans of a block's declarations as runs the emitter can replay, in order, none reading what another reads. Where the
/// invocation's reach is true of the reading but not of the content:
/// - **A body's definition.** One in the body of a macro defined in the field runs at the macro's call, its tokens still at their
///   own positions, inside the braces of what defined them: `\def\m{\newcount\qq}\m`'s `\qq` read [3,7] over `\m`'s [0,6]. Its span is
///   that call, wherever the call is ([`FieldDeclaration::run_at`]): `\def\s{\def\t{1}} Ann Bob\s`'s `\t` holds `\s`, not " Ann Bob";
///   `\def\m{\def\n{\def\o{1}}}\m\n`'s `\n` holds `\m` and its `\o` holds `\n`; what one call defines is one declaration
///   (`\def\x{\def\y{1}\def\z{2}}\x`). With no call known (`\aftergroup`), it starts past that definition; with nothing left of its own
///   its names go with the next, or the last.
/// - **A peek.** A macro testing the next token read as far as it (`\mstar\mfile`, whose `\@ifstar` peeked at `\mfile`, itself a
///   declaration's call): outside the braces of the earlier, the later one holds its own call, and the earlier ends there.
/// - **Brace balance.** A definer whose next token is no later one of the field read as far as the call around it read: the end of an
///   argument, `\textbf{\def\x{1}}`, `\AtBeginDocument{\def\x{1}\def\y{2}}`'s last, holds a closing brace of what opened before it. The
///   span ends before it.
#[cold]
#[inline(never)]
fn settle_declarations(notes: &mut FieldNotes) {
  let field = std::mem::take(&mut notes.field);
  let step = |pos: u16| {
    field
      .get(usize::from(pos))
      .copied()
      .flatten()
      .map_or(0, |t| t.group_step())
  };
  let mut settled: Vec<FieldDeclaration> = Vec::with_capacity(notes.declarations.len());
  // (the spans as noted: a definition holds its body's tokens wherever those run)
  let mut written: Vec<(u16, u16)> = Vec::with_capacity(notes.declarations.len());
  let mut waiting: Vec<SymStr> = Vec::new();
  let add = |to: &mut Vec<SymStr>, names: Vec<SymStr>| {
    for name in names {
      if !to.contains(&name) {
        to.push(name);
      }
    }
  };
  for mut declaration in notes.declarations.drain(..) {
    declaration.end = declaration.end.max(declaration.read);
    let at = declaration.start;
    let in_a_body = written
      .iter()
      .any(|&(s, e)| s <= at && at < e && (s..at).map(step).sum::<i32>() > 0);
    written.push((declaration.start, declaration.end));
    if in_a_body && let Some((call, reach)) = declaration.run_at {
      declaration.start = call;
      declaration.end = declaration.end.max(reach);
      if let Some(last) = settled.last_mut()
        && last.start == call
      {
        last.end = last.end.max(declaration.end);
        add(&mut last.definees, declaration.definees);
        continue;
      }
    }
    if let Some(last) = settled.last_mut()
      && declaration.start < last.end
    {
      let inside = (last.start..declaration.start).map(step).sum::<i32>() > 0;
      if inside {
        declaration.start = last.end;
      } else if declaration.start > last.start {
        last.end = declaration.start;
      } else {
        add(&mut last.definees, declaration.definees);
        continue;
      }
    }
    if declaration.end <= declaration.start {
      waiting.append(&mut declaration.definees);
      continue;
    }
    if !waiting.is_empty() {
      let mine = std::mem::replace(&mut declaration.definees, std::mem::take(&mut waiting));
      add(&mut declaration.definees, mine);
    }
    settled.push(declaration);
  }
  for declaration in &mut settled {
    let mut depth = 0i32;
    for pos in declaration.start..declaration.end {
      depth += step(pos);
      if depth < 0 {
        declaration.end = pos;
        break;
      }
    }
  }
  if let Some(last) = settled.last_mut() {
    add(&mut last.definees, waiting);
  }
  notes.declarations = settled;
  notes.field = field;
}

/// Clears the hook however the rehearsal ends, a panic under a worker's `catch_unwind` too: it is set only while
/// [`field_notes_begin`]'s notes are open.
pub struct FieldNotesHookGuard;

impl Drop for FieldNotesHookGuard {
  fn drop(&mut self) { set_field_notes_hook(None); }
}

/// Whether `token`'s meaning reads nothing of the input by its parameters: a primitive naming no definee, whatever it
/// assigns on its own account (`\selectfont`, `tex_fonts::pickup_font`: `\font@name` and the font it loads). A definer reads
/// the name it defines.
fn names_nothing(token: &Token) -> bool {
  state::lookup_meaning(token)
    .and_then(|meaning| meaning.to_definition())
    .is_none_or(|meaning| {
      meaning
        .get_parameters()
        .is_none_or(|params| params.get_parameters().is_empty())
    })
}

/// `token`'s meaning when a macro.
fn macro_of(token: &Token) -> Option<Rc<Expandable>> {
  match state::lookup_meaning(token) {
    Some(Stored::Expandable(meaning)) => Some(meaning),
    _ => None,
  }
}

/// `reach`, or past the group the call at `start` opened before it and had not closed: an opening brace a macro reads is the start
/// of an undelimited argument, which TeX reads whole to its matching close, though the cover seen so far stops at the brace
/// (icrc2009's raw `\IEEEauthorblockN{J.K. de Jong …}`, whose expansion's `\gdef`s are made after it read the argument, 1111.2718).
/// A span ending at that brace would be replayed as the call cut from its argument, with the names inside it printed by the
/// call's box. A reach that closes a group opened before `start` (`\textbf{\def\x{1}}`) is `settle_declarations`'s.
fn balanced_reach(field: &[Option<Token>], start: u16, reach: u16) -> u16 {
  let step = |pos: usize| {
    field
      .get(pos)
      .copied()
      .flatten()
      .map_or(0, |t| t.group_step())
  };
  let mut depth = 0i32;
  for pos in usize::from(start)..usize::from(reach).min(field.len()) {
    depth += step(pos);
    if depth < 0 {
      return reach;
    }
  }
  let mut end = usize::from(reach);
  while depth > 0 && end < field.len() {
    depth += step(end);
    end += 1;
  }
  if depth > 0 {
    reach
  } else {
    u16::try_from(end).unwrap_or(reach)
  }
}

/// The brace closing the group around `pos`, or past the field where none does: where a conditional ends that leaves no input, the
/// whole argument a command digests in a mouth of its own (`\emph{Univ A\ifsv x\fi}, City A`) or the whole field.
fn close_around(field: &[Option<Token>], pos: u16) -> u16 {
  let mut depth = 0i32;
  for (at, token) in field.iter().enumerate().skip(usize::from(pos) + 1) {
    depth += token.map_or(0, |t| t.group_step());
    if depth < 0 {
      return u16::try_from(at).unwrap_or(u16::MAX);
    }
  }
  u16::MAX
}

/// What the field hands a call at `pos` reading up to `reach`: its arguments' tokens.
fn handed_to_a_call(field: &[Option<Token>], pos: u16, reach: u16) -> &[Option<Token>] {
  field
    .get(usize::from(pos) + 1..usize::from(reach).min(field.len()))
    .unwrap_or(&[])
}

/// The names a macro the document defined holds in its body, and those a macro of the same kind in its body holds: what a kernel's or
/// a binding's macro it calls may be defining for it (`\newcommand\m{\newcount\qq}`, `\newcommand\m{\@ifundefined{qq}{\def\qq{1}}{}}`).
/// A name built at run time is in no body (`\@namedef{qq}{1}`). None for a macro of a `.sty` or `.cls` it loaded: a raw package's body names its own
/// state, which a run of the kernel's assigns for it (`\makecell`'s `\tabg@pe`, `\t@bset`, 2203.03195, 2502.11387); nor those of a
/// title-code command's body, which assigns on the title code's account ([`keep_declared`]).
#[cold]
#[inline(never)]
fn names_in_a_papers_macro(call: &Rc<Expandable>, title_code: &[Token]) -> Vec<SymStr> {
  let mut names: Vec<SymStr> = Vec::new();
  if call.get_origin() != DefinitionOrigin::Document {
    return names;
  }
  let mut bodies = vec![Rc::clone(call)];
  let mut read = 0usize;
  while let Some(macro_) = bodies.pop() {
    let Some(ExpansionBody::Tokens(body)) = macro_.expansion.as_ref() else {
      continue;
    };
    for token in body.unlist_ref() {
      let key = state::meaning_key(token);
      if names.contains(&key) {
        continue;
      }
      names.push(key);
      if let Some(meaning) = macro_of(token)
        && meaning.get_origin() == DefinitionOrigin::Document
        && read < MACROS_READ_FOR_NAMES
        && !title_code.contains(token)
      {
        read += 1;
        bodies.push(meaning);
      }
    }
  }
  names
}

/// How many macros [`names_in_a_papers_macro`] reads, past which a name is too far from the call to be its.
const MACROS_READ_FOR_NAMES: usize = 64;

/// Keep of what `token`, invoked at the field position `pos` and reading up to `reach`, assigned what the paper declares. The
/// field's own token there, a definer invoked directly (`\def`, `\let`, `\newcommand`), declares what it assigns. So does the
/// expansion of a call there of a macro the paper or a file it read defined, unless it names nothing. Within the run of a kernel's or
/// a binding's macro that call reached (`inside`, [`close_runs`]) the kernel assigns on its own account (`\size@update`,
/// `\@let@token`), so only what the call's body or its arguments name is the paper's: 2608.17767's `\newcommand\lxaff{\small\itshape}`
/// declares nothing, `\itshape` being made by `\reinstall@nfss@defs` at `\begin{document}`; `\newcommand\m{\newcount\qq}`
/// and `\newcommand\m{\@ifundefined{qq}{\def\qq{1}}{}}` declare `\qq` ([`names_in_a_papers_macro`]). A kernel's or a binding's
/// macro called there assigns on its own account likewise (a font switch's `\f@series`, `\centering`'s `\\`, an environment's
/// `\@currenvir`): only the names the field handed it are the paper's (`\newcount\nn`, `\newsavebox\bb`, whose arguments the
/// expansion reads). So does a command of the class's title code the author markup defines (`title_code`), called there or
/// in a run a paper's macro reached: pdflatex runs it inside the group `\@author` is read in, the digestion inside the
/// creator's `\lx@author@withinst`, so what it assigns is no declaration replayed apart, where it is undefined — klmm.sty's
/// `\def\instref##1{\textsuperscript{##1}\def\current@has@affil{1}}` (2606.12100, 2606.12130, 2606.12144, 2606.22997,
/// 2606.26035); what the paper's macro assigns past the run stays its own.
#[cold]
#[inline(never)]
fn keep_declared(
  token: &Token,
  pos: u16,
  reach: u16,
  inside: bool,
  field: &[Option<Token>],
  title_code: &[Token],
  assigned: &mut Vec<MeaningAssigned>,
) {
  let Some(Some(call)) = field.get(usize::from(pos)) else {
    assigned.clear();
    return;
  };
  let direct = call == token;
  match state::lookup_meaning(call) {
    Some(Stored::Expandable(_)) if direct => assigned.clear(),
    Some(Stored::Expandable(definition))
      if definition.get_origin().is_latexml_owned() || title_code.contains(call) =>
    {
      let handed = handed_to_a_call(field, pos, reach);
      assigned.retain(|assignment| {
        handed
          .iter()
          .flatten()
          .any(|t| state::meaning_key(t) == assignment.key)
      });
    },
    Some(Stored::Expandable(definition)) => {
      if inside {
        let named = names_in_a_papers_macro(&definition, title_code);
        let handed = handed_to_a_call(field, pos, reach);
        assigned.retain(|assignment| {
          named.contains(&assignment.key)
            || handed
              .iter()
              .flatten()
              .any(|t| state::meaning_key(t) == assignment.key)
        });
      } else if names_nothing(token) {
        assigned.clear();
      }
    },
    _ if direct && !names_nothing(token) => {},
    _ => assigned.clear(),
  }
}

/// Close the runs read by now ([`FieldNotes::kernel_runs`]): an invocation that was the run's took a token above what the
/// pushback held before the expansion, and left it at least that (past what it read; its tokens take the position of the
/// call they came from, `token::inherit_field_prov`, so nothing else tells). One that left it below came after the run: a
/// run's last token reading on past it read what the field handed it. An invocation in a mouth opened since is the run's
/// (a constructor digesting its argument, `\textsuperscript{##1}`), one past the mouth the run was read in is not.
fn close_runs(notes: &mut FieldNotes) {
  let (depth, held) = (mouth_depth(), pushback_len());
  while notes
    .kernel_runs
    .last()
    .is_some_and(|&(_, mouths, before)| depth < mouths || (depth == mouths && held < before))
  {
    notes.kernel_runs.pop();
  }
}

/// What `test` says of `token`'s meaning when a macro; false else.
fn with_expandable(token: &Token, test: impl Fn(&Expandable) -> bool) -> bool {
  macro_of(token).is_some_and(|meaning| test(&meaning))
}

/// Whether `token` is an `\expandafter`, a `\let` copy of it too.
pub(super) fn expands_past_next(token: &Token) -> bool {
  with_expandable(token, |meaning| meaning.cs == *TOKEN_EXPANDAFTER)
}

/// Note the expansion of the field token `token`, its tokens about to go on the input: a kernel's or a binding's macro, or a
/// command of the title code (klmm.sty's `\instref`, 2606.12100), a paper's macro reached opens a run ([`keep_declared`]),
/// its arguments of the field's own positions none of it (`\mbox{\def\x{1}}`, `\parbox`); a block break its binding
/// declares is noted; it is kept for what leads to the next invocation ([`read_lead`]).
/// One for every tie of a block of a thousand names (1507.02068): a meaning is looked up only for a token no field holds there.
fn field_expansion(token: &Token, cover: FieldCover, expansion: &Tokens) {
  let pos = field_prov_pos(token.prov);
  note_environment(token, pos, cover.end, true);
  let errors = REPORT.borrow().error;
  FIELD_NOTES.with(|notes| {
    let notes = &mut *notes.borrow_mut();
    if errors > notes.errors_seen.max(notes.errors_expanded) {
      notes.failed.push(pos);
    }
    notes.errors_expanded = errors;
    let own = notes
      .field
      .get(usize::from(pos))
      .copied()
      .flatten()
      .as_ref()
      == Some(token);
    // (an `\else`, `\or` or `\fi` that closed none is an Error of its own, no part of a conditional: 2412.20920)
    let depth = if_stack_depth();
    let closed = depth < std::mem::replace(&mut notes.conditionals_open, depth);
    if own && lookup_conditional(token).is_some_and(|kind| kind == ConditionalType::If || closed) {
      let ends = with_pushback(|input| input.last().is_none_or(|next| next.prov == 0));
      let end = if ends == Some(true) && lookup_conditional(token) != Some(ConditionalType::Fi) {
        close_around(&notes.field, pos)
      } else {
        cover.end
      };
      notes.conditionals.push((pos, end.max(pos + 1)));
    }
    // (a token of a definition's body is read where the macro runs, not where it stands: `\renewcommand\thefootnote{\arabic{…}}`)
    if own && !in_a_definition(&notes.declarations, pos) {
      note_chain(notes, token, (pos, cover.end));
      let call = (pos, cover.end.max(pos + 1));
      notes.last_call = Some(call);
      // (a macro of no parameters: a call's cover past its arguments is not known at the field's end)
      if !notes.expansions.iter().any(|e| e.at == pos)
        && with_expandable(token, |meaning| {
          meaning.get_origin() == DefinitionOrigin::Document
            && meaning
              .paramlist
              .as_ref()
              .is_none_or(|params| params.get_parameters().is_empty())
        })
      {
        notes.expansions.push(HeldExpansion {
          at:     call.0,
          end:    call.1,
          tokens: expansion.clone(),
        });
      }
      if notes.any_open {
        for declaration in &mut notes.declarations {
          declaration.open &= declaration.run_at.is_none_or(|run_at| run_at == call);
        }
      }
    }
    note_call_read(notes, token, pos, cover.end, false);
    let owned = !own
      && (notes.title_code.contains(token)
        || with_expandable(token, |meaning| meaning.get_origin().is_latexml_owned()));
    if !notes.kernel_runs.is_empty() || owned {
      close_runs(notes);
      if owned && notes.kernel_runs.last().is_none_or(|(at, ..)| *at != pos) {
        notes.kernel_runs.push((pos, mouth_depth(), pushback_len()));
      }
    }
    if !notes.block_breaks.is_empty()
      && let Some((_, kind)) = notes
        .block_breaks
        .iter()
        .find(|(command, _)| command == token)
    {
      notes.breaks.push(FieldBreak {
        at:      pos,
        command: *token,
        kind:    *kind,
      });
    }
    notes.expanded = match notes.expanded {
      Some((start, last)) if last == *token => Some((start.min(pos), last)),
      _ => Some((pos, *token)),
    };
  });
}

/// Note what the field's own token `token` read when an expandable primitive ([`FieldFrames::chains`]): a native macro that
/// reads what follows for itself (tex.web §372, §465, §470), none that takes several arguments. An `\expandafter` read the
/// token after it and what the expansion of the one after that, heard just before, read.
fn note_chain(notes: &mut FieldNotes, token: &Token, (pos, end): (u16, u16)) {
  let inner = std::mem::replace(&mut notes.chain_read, (pos, end));
  let inner = if inner.0 > pos { inner.1 } else { 0 };
  let past_next = expands_past_next(token);
  let primitive = past_next
    || with_expandable(token, |meaning| {
      matches!(meaning.expansion, Some(ExpansionBody::Closure(_)))
        && meaning
          .paramlist
          .as_ref()
          .is_none_or(|params| params.get_parameters().len() < 2)
    });
  if !primitive {
    return;
  }
  // (nothing of the field left on the input says no end: an argument digested in a mouth of its own, the field's last tokens)
  let left = with_pushback(|input| input.last().is_some_and(|next| next.prov != 0));
  let end = if left == Some(true) && !past_next {
    end
  } else {
    end.max(inner).max(pos + 2).min(notes.end)
  };
  notes.chain_read.1 = notes.chain_read.1.max(end);
  if end > pos + 1 {
    notes.chains.push((pos, end));
  }
}

/// Whether `pos` is inside a definition the field made: its token is one of a macro's body when it runs.
fn in_a_definition(declarations: &[FieldDeclaration], pos: u16) -> bool {
  declarations
    .iter()
    .any(|declaration| declaration.start < pos && pos < declaration.end)
}

/// Note that the field token `token` at `pos` read as far as `end`: a token of a call's expansion (its position) or of its
/// arguments (inside its reach) reads on for that call, any other of the field's own tokens starts the next. A declaration still
/// open of that call reads as far ([`FieldDeclaration::read`]).
fn note_call_read(notes: &mut FieldNotes, token: &Token, pos: u16, end: u16, boxed: bool) {
  notes.call_read = match notes.call_read {
    Some(call) if call.at == pos => Some(CallRead {
      read: call.read.max(end),
      ..call
    }),
    Some(call) if call.at < pos && pos < call.read => Some(CallRead {
      printed: call.printed || boxed,
      ..call
    }),
    _ if notes
      .field
      .get(usize::from(pos))
      .copied()
      .flatten()
      .as_ref()
      == Some(token) =>
    {
      Some(CallRead {
        at:      pos,
        read:    end.max(pos + 1),
        printed: false,
      })
    },
    other => other,
  };
  if notes.any_open {
    for declaration in &mut notes.declarations {
      if declaration.open
        && declaration.call == pos
        && declaration.run_at.is_none()
        && declaration.read > 0
      {
        declaration.read = declaration.read.max(end);
      }
    }
  }
}

/// Where what leads to an invocation starts ([`FieldNotes::lead`]): the prefixes waiting for it, and the `\expandafter`s last expanded
/// before it, the inner ones first (`\expandafter\def\expandafter\y…`); any other expansion ends those, a prefix waiting past it.
fn read_lead(waiting: Option<u16>, expanded: Option<(u16, Token)>) -> Option<u16> {
  match expanded {
    Some((pos, token)) if expands_past_next(&token) => {
      Some(waiting.map_or(pos, |lead| lead.min(pos)))
    },
    _ => waiting,
  }
}

impl FieldNotes {
  /// Whether the author table's row holds only spaces and `\hline`s so far, in no group: where TeX looks for an `\omit`
  /// (tex.web §785).
  fn at_a_row_start(&self) -> bool {
    state::get_frame_depth() == self.depth
      && with_box_list(|boxes| {
        (boxes.iter().skip(self.row_at))
          .all(|digested| digested.get_property_bool("isSpace") || holds_only_a_rule(digested))
      })
  }
}

/// Whether `digested` is an `\hline` no alignment took, in its `\noalign` group or not.
fn holds_only_a_rule(digested: &Digested) -> bool {
  match digested.data() {
    DigestedData::List(list) => {
      let boxes = &list.borrow().boxes;
      let empty = |digested: &Digested| digested.to_string().is_empty();
      boxes.iter().any(holds_only_a_rule)
        && (boxes.iter()).all(|digested| holds_only_a_rule(digested) || empty(digested))
    },
    _ => digested.get_property_bool("isHorizontalRule"),
  }
}

/// Note that the command being digested ends a row of the author table (`rehearsal::cell_ends`), its own box the last of it.
pub(super) fn field_row_ends() {
  let boxes = with_box_list(|boxes| boxes.len());
  FIELD_NOTES.with(|notes| {
    let notes = &mut *notes.borrow_mut();
    if state::get_frame_depth() == notes.depth {
      notes.row_at = boxes + 1;
    }
  });
}

/// What the hook hears ([`token::FieldNotesHook`]).
fn field_notes_after(token: &Token, cover: FieldCover, invocation: FieldInvocation<'_>) {
  match invocation {
    FieldInvocation::Digested(result) => field_invocation(token, cover, result),
    FieldInvocation::Expanded(expansion) => field_expansion(token, cover, expansion),
  }
}

/// Note the invocation of the field token `token` that read as far as `cover` and made `result`: the errors raised since
/// the last one, and, making no box, the meanings it declared ([`field_declares`]), as far as its call read — a macro's
/// arguments, the pending cover (its expansion's tokens inherit its position). A box made inside the reach of a declaration
/// still open (a macro printing ink, its internal `\let`s) takes it back: that box's span holds the call, and a
/// declaration of it would print it twice. The first token read past its reach closes it.
fn field_invocation(token: &Token, cover: FieldCover, result: &[Digested]) {
  let pos = field_prov_pos(token.prov);
  note_environment(token, pos, cover.end, false);
  note_groups(pos);
  // (the opening shift's invocation holds the box its closing shift made: the formula starts here)
  for digested in result {
    if matches!(digested.data(), DigestedData::Whatsit(w) if w.borrow().is_math()) {
      digested.try_set_property(FIELD_FORMULA_START_PROPERTY, i64::from(pos));
    }
  }
  // (a letter of a name, nearly every invocation: it makes a box, in no run, led by nothing, no error, no declaration its reach
  // could close, nothing assigned)
  let errors = REPORT.borrow().error;
  if !result.is_empty()
    && state::meaning_log_is_empty()
    && FIELD_NOTES.with(|notes| {
      let notes = &mut *notes.borrow_mut();
      note_call_read(notes, token, pos, cover.end, true);
      notes.kernel_runs.is_empty()
        && notes.expanded.is_none()
        && notes.lead.is_none()
        && !notes.any_open
        && errors == notes.errors_seen
    })
  {
    return;
  }
  // (what it is read inside of and led by, as the last left them)
  let waiting = result.is_empty() && state::has_tex_prefixes();
  let (inside, quiet) = FIELD_NOTES.with(|notes| {
    let notes = &mut *notes.borrow_mut();
    if !notes.kernel_runs.is_empty() {
      close_runs(notes);
    }
    let inside = notes.kernel_runs.last().is_some_and(|(at, ..)| *at == pos);
    // (the expansions before it, read at a declaration or by a prefix; the prefixes waiting for it, then for the next)
    notes.read_expanded = notes.expanded.take();
    notes.lead_read = notes.lead.take();
    if result.is_empty() && token.defined_as(&T_CS!(OMIT)) && notes.at_a_row_start() {
      notes.omits.push(pos);
    }
    if waiting {
      notes.lead = read_lead(notes.lead_read, notes.read_expanded).or(Some(pos));
    }
    (inside, errors == notes.errors_seen && !notes.any_open)
  });
  // (an invocation printing nothing that moved the footnote counter: where, `FieldNotes::counter_moves`)
  if result.is_empty() {
    FIELD_NOTES.with(|notes| {
      let notes = &mut *notes.borrow_mut();
      if notes.footnote.is_some() {
        let now = footnote_counter();
        if now != notes.footnote {
          // (one invocation's moves that come back where they started are none: a given `\footnotemark[<n>]`'s
          // binding sets the counter in a group of its own, `rehearsal::load`, both at the mark's position)
          if notes
            .moved_from
            .last()
            .is_some_and(|&(at, from)| at == pos && from == now)
          {
            notes.moved_from.pop();
            notes.counter_moves.pop();
          } else {
            notes.moved_from.push((pos, notes.footnote));
            notes.counter_moves.push((pos, cover.end.max(pos + 1)));
          }
          notes.footnote = now;
        }
      }
    });
  }
  if quiet && state::meaning_log_is_empty() {
    return;
  }
  let mut assigned = FIELD_NOTES.with(|notes| std::mem::take(&mut notes.borrow_mut().assigned));
  state::swap_meaning_log(&mut assigned);
  // (the call's whole reach when its expansion invoked this: a macro's arguments. A field's own token read what its cover says,
  // an `\expandafter` before it having read on past it: `\expandafter\def\expandafter\y\expandafter{\expandafter}Ann`'s `A`)
  let pending = field_cover_pending();
  let own = FIELD_NOTES.with(|notes| {
    notes
      .borrow()
      .field
      .get(usize::from(pos))
      .copied()
      .flatten()
      .as_ref()
      == Some(token)
  });
  // (a field's own token whose next token is no later one of the field read what the call around it read, which shows no more:
  // `\newcommand\pass[1]{#1\relax}\pass{\def\x{1}}`, `\textbf{\def\x{1}}`, the last of `\AtBeginDocument{\def\x{1}\def\y{2}}`)
  let pending_here = (!own || cover.end <= pos + 1)
    && pending.field == cover.field
    && pending.start <= pos
    && pos <= pending.end;
  let reach = if pending_here {
    pending.end.max(cover.end)
  } else {
    cover.end
  };
  let drained = pushback_is_empty();
  let depth = (drained || !assigned.is_empty()).then(state::get_frame_depth);
  FIELD_NOTES.with(|notes| {
    let notes = &mut *notes.borrow_mut();
    // (the field's last token, outside any group: nothing left in the input shows how far it read, which is to the end)
    let reach = if drained && depth == Some(notes.depth) {
      reach.max(notes.end)
    } else {
      reach
    };
    if errors > notes.errors_seen {
      notes
        .errors
        .push((pos, reach.max(pos + 1), errors - notes.errors_seen));
    }
    notes.errors_seen = errors;
    note_call_read(notes, token, pos, reach, !result.is_empty());
    if notes.any_open {
      let in_a_body = in_a_definition(&notes.declarations, pos);
      let stack = notes.stack;
      let printing = &mut notes.printing;
      notes.declarations.retain_mut(|declaration| {
        if declaration.open
          && let Some((call, reach)) = declaration.run_at
        {
          // (a box of its call or of the body it runs prints at that call, which a declaration of it would print twice; one of what
          // encloses the call, `\textbf{\m}`, does not)
          if pos >= reach {
            declaration.open = false;
          } else if !result.is_empty() && (pos >= call || in_a_body) {
            if declaration.outlives_its_call() {
              printing.push(PrintingCall {
                span:     (call, reach),
                definees: declaration.definees.clone(),
                global:   declaration.global,
              });
            }
            return false;
          }
        } else if declaration.open {
          // (a box of what its call digests past its reach: `\begin{CJK*}`'s arguments and body, 2606.12938)
          let end = declaration.end.max(declaration.read);
          let past = pos >= end && !field_position_encloses(stack, declaration.call);
          if past || (pending.field == cover.field && pending.end > end) {
            declaration.open = false;
          } else if !result.is_empty() && declaration.start <= pos {
            if declaration.outlives_its_call() {
              printing.push(PrintingCall {
                span:     (declaration.start, end),
                definees: declaration.definees.clone(),
                global:   declaration.global,
              });
            }
            return false;
          }
        }
        true
      });
      notes.any_open = notes
        .declarations
        .iter()
        .any(|declaration| declaration.open);
    }
    if !result.is_empty() || assigned.is_empty() || field_token_encloses(notes.stack) {
      return;
    }
    // (an enclosing invocation still running assigned the others: `\begin{minipage}`'s, which digests its body)
    assigned.retain(|assignment| assignment.by == *token);
    keep_declared(
      token,
      pos,
      reach,
      inside,
      &notes.field,
      &notes.title_code,
      &mut assigned,
    );
    if assigned.is_empty() {
      return;
    }
    let global = assigned.iter().all(|assignment| assignment.global);
    let definees = assigned.drain(..).map(|assignment| assignment.key);
    match notes.declarations.last_mut() {
      // (a macro's expansion defining several, one after another: one call's)
      Some(last) if last.open && last.call == pos => {
        last.end = balanced_reach(&notes.field, last.start, last.end.max(reach));
        last.global &= global;
        for key in definees {
          if !last.definees.contains(&key) {
            last.definees.push(key);
          }
        }
      },
      _ => {
        let mut once = Vec::new();
        for key in definees {
          if !once.contains(&key) {
            once.push(key);
          }
        }
        let start = read_lead(notes.lead_read, notes.read_expanded).unwrap_or(pos);
        let end = balanced_reach(&notes.field, start, reach.max(pos + 1));
        let run_at = notes
          .last_call
          .filter(|_| in_a_definition(&notes.declarations, pos));
        let call = notes
          .call_read
          .filter(|call| run_at.is_none() && call.at == pos);
        notes.declarations.push(FieldDeclaration {
          start,
          end,
          definees: once,
          global,
          depth: depth.unwrap_or(0).saturating_sub(notes.depth),
          open: true,
          call: pos,
          run_at,
          // (made after its call printed: its span as noted, which `emit::declaration_reads_past` reads, NE5's `\footremember`)
          read: call.map_or(
            end,
            |call| if call.printed { 0 } else { call.read.max(end) },
          ),
        });
        notes.any_open = true;
      },
    }
  });
  assigned.clear();
  FIELD_NOTES.with(|notes| notes.borrow_mut().assigned = assigned);
}
