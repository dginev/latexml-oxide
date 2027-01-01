//! What a span of a field holds (the digested refactor's Stage 3, `docs/archive/FRONTMATTER_DIGESTED_REFACTOR_2026-11-07.md`): the tokens a
//! piece, a line or an entry the reading cut is made from, read from the digested list and its spans. A box covers what
//! it prints and no more, so a span stops short of what prints nothing around it, and that is said by the digested list
//! too, not by walking tokens back from the span: the formula it starts or ends in, whole (`Field::formulas`, whatever
//! opens it: `$\rm ^{3}$`, `${}^{*}$`, `\( ^{1} \)`, `\protect\(`, 2105.07958, hep-ph0110378, 2307.12984), and a mark's own
//! print inside a wrapper whose cover its first box took ([`Field::own_print`], `\textbf{$^2$Univ B}`, 2605.25195). What
//! is left of the tokens is brace balance, a property of the content itself, as the declarations' spans clamp at it
//! (`field_notes::settle_declarations`).

use latexml_core::definition::origin::DefinitionOrigin;

use super::{
  super::{
    events::{EventKind, HeldError},
    field_notes::expands_past_next,
    group_steps::FieldFrames,
  },
  cells::CELL_ENDED,
  emit::leading_spaces,
  plan::reads_as_alignment,
  *,
};

/// A field's tokens as a rehearsal read them: `tokens[0]` at position `base`, and its formulas (`events::lex_with_formulas`:
/// outermost, in order).
pub(in crate::base_utilities::frontmatter::observer) struct Field<'a> {
  pub tokens:   &'a [Token],
  pub base:     usize,
  pub formulas: &'a [Formula],
  /// the environments and groups they open and close, as the digestion's frames say it (`group_steps::FieldFrames`)
  pub frames:   &'a FieldFrames,
  /// the errors its rehearsal held, where (`events::HeldError`; none for a call's rehearsal)
  pub held:     &'a [HeldError],
  /// whether their digestion holds an alignment ([`aligned`])
  pub aligned:  bool,
  /// their groups as the braces open them, read once for the field ([`Groups`])
  pub groups:   Groups,
}

/// A field's groups as its braces open and close them, read once as far as asked, not again from its start for each
/// piece: before token `i`, the innermost group still open — `inner[i]`, its opening brace's index plus one, 0 for none —,
/// a group's own enclosing one the innermost open before its brace (`inner[brace]`). A closing brace no group is open at
/// closes none (1507.02068's 418 names, each piece's open groups read from the block's start: about 0.7 % of the run).
#[derive(Debug, Default)]
pub(in crate::base_utilities::frontmatter::observer) struct Groups {
  inner: std::cell::RefCell<Vec<usize>>,
}

impl Groups {
  /// The opening braces in `content[from..to]` of the groups still open at `to`, in order: the innermost open group's
  /// enclosing ones down to `from`, each read once for the field.
  fn open(&self, content: &[Token], from: usize, to: usize) -> Vec<usize> {
    let to = to.min(content.len());
    let mut inner = self.inner.borrow_mut();
    if inner.is_empty() {
      inner.push(0);
    }
    while inner.len() <= to {
      let i = inner.len() - 1;
      let here = inner[i];
      let next = match content[i].group_step() {
        1 => i + 1,
        -1 => here.checked_sub(1).map_or(0, |brace| inner[brace]),
        _ => here,
      };
      inner.push(next);
    }
    let mut open = Vec::new();
    let mut at = inner[to];
    while let Some(brace) = at.checked_sub(1).filter(|&brace| brace >= from) {
      open.push(brace);
      at = inner[brace];
    }
    open.reverse();
    open
  }
}

/// Whether a digested list's events hold an alignment's cell (`events::Walker`'s `Layout{role="cell"}`): where none is, no tab of
/// it is an alignment's — a verbatim argument read it as a character (`\url{http://y.org/?c=1&d=2}`), or it was a stray one in
/// the rehearsal as everywhere. A note's events too (`Event::inner`, `Event::body`): a tabular in a `\thanks`.
pub(in crate::base_utilities::frontmatter::observer) fn aligned(events: &[Event]) -> bool {
  events.iter().any(|e| {
    (e.kind == EventKind::Layout && e.role.as_deref() == Some("cell"))
      || aligned(&e.inner)
      || aligned(&e.body)
  })
}

/// Where a call in `tokens` reads past them: a macro at their top level whose parameters are each undelimited (TeX's
/// `#1#2`, `\newcommand`'s `[2]`; a verbatim group, `\href`'s URL), an optional one (`[…]`) or a star (`\vspace*`), by its
/// meaning now, an
/// undelimited argument of which the tokens don't hold — the next read at a closing brace or past the last token, there
/// the wrapper's own tokens (`\lx@author@withinst`'s `\let\inst\lx@saved@inst…`, `frontmatter_fields.rs`) or the item's
/// brace. Whether it is cut between its arguments (`\def\authord#1#2{…}`'s `\authord{Anh Thu Nguyen}`, 2209.12410) or
/// the tokens end at it, none of its arguments theirs (a mark's span covering the call alone: aiaa-tc's
/// `\thanksibid{2}`, 1505.07844, 1411.3642, 1602.00849; a preamble's `\footrecall{uva}`, 2503.21719, 2407.13730,
/// 2606.19583; a URL cut out of `\href{…}{…}`, 2603.11001). A parameter of any other kind (a delimited one) is not
/// judged, nor a command inside a group of theirs (an argument a primitive may never expand: `\detokenize{\begin}`). A
/// call's arguments are its [`tail_call`]'s where `tail` (a printed call's); a declaration's are its own macro's.
pub(super) fn reads_past(tokens: &[Token], tail: bool) -> Option<usize> {
  let mut depth = 0i32;
  tokens.iter().enumerate().position(|(i, t)| {
    depth += t.group_step();
    depth == 0 && arguments_end(tokens, i, tail) == Some(None)
  })
}

/// Whether `tokens` read a meaning of `definees`: its control sequence, or a counter's name as an argument (`\c@uni`'s
/// `{uni}`: `\footnoterecall{uni}`, `\value{uni}`), in them or one level into a document's macro they call.
pub(super) fn reads_definition(tokens: &[Token], definees: &[SymStr]) -> bool {
  let counters: Vec<String> = definees
    .iter()
    .filter_map(|&key| with(key, |cs| cs.strip_prefix("\\c@").map(str::to_string)))
    .collect();
  let reads = |tokens: &[Token]| {
    tokens.iter().enumerate().any(|(i, t)| {
      if t.get_catcode().is_active_or_cs() {
        return definees.contains(&meaning_key(t));
      }
      if t.get_catcode() != Catcode::BEGIN || counters.is_empty() {
        return false;
      }
      let name: Option<String> = tokens[i + 1..]
        .iter()
        .take_while(|u| u.get_catcode() != Catcode::END)
        .map(|u| {
          matches!(u.get_catcode(), Catcode::LETTER | Catcode::OTHER)
            .then(|| u.with_str(str::to_string))
        })
        .collect();
      name.is_some_and(|name| counters.contains(&name))
    })
  };
  reads(tokens)
    || tokens.iter().any(|t| match lookup_meaning(t) {
      Some(Stored::Expandable(d))
        if d.made_in_own_file || d.get_origin() == DefinitionOrigin::Document =>
      {
        matches!(d.get_expansion(), Some(ExpansionBody::Tokens(body)) if reads(body.unlist_ref()))
      },
      _ => false,
    })
}

/// Where the call at `tokens[at]` ends, past the arguments its meaning now reads ([`reads_past`]'s parameters):
/// `Some(None)` where an undelimited one is not in the tokens, `None` for no such call (a primitive, an unexpandable
/// command, no parameters, a parameter of another kind).
pub(super) fn arguments_end(tokens: &[Token], at: usize, tail: bool) -> Option<Option<usize>> {
  let (plain, verbatim, hyper, optional, matched) = (
    pin!("Plain"),
    pin!("Semiverbatim"),
    pin!("HyperVerbatim"),
    pin!("Optional"),
    pin!("OptionalMatch"),
  );
  let meaning = if tail {
    tail_call(&tokens[at])?
  } else {
    let Some(Stored::Expandable(meaning)) = lookup_meaning(&tokens[at]) else {
      return None;
    };
    meaning
  };
  let parameters = meaning.get_parameters()?.get_parameters();
  if parameters.is_empty()
    || parameters.iter().any(|p| {
      !(p.name == plain
        || p.name == verbatim
        || p.name == hyper
        || p.name == optional
        || p.name == matched)
    })
  {
    return None;
  }
  let mut j = at + 1;
  for parameter in parameters {
    while tokens
      .get(j)
      .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
    {
      j += 1;
    }
    // (`\vspace*`'s star, read where it stands, peeked where it does not: Perl's `readMatch`, Gullet.pm:604)
    if parameter.name == matched {
      if tokens.get(j).is_some_and(|t| {
        parameter
          .extra
          .iter()
          .any(|m| m.unlist_ref().first() == Some(t))
      }) {
        j += 1;
      }
      continue;
    }
    if parameter.name == optional {
      // (an option present is read to its `]` at the top level; one absent reads nothing: the next token is peeked)
      if tokens
        .get(j)
        .is_some_and(|t| t.get_catcode() == Catcode::OTHER && t.with_str(|s| s == "["))
      {
        let mut inner = 0i32;
        loop {
          let Some(t) = tokens.get(j) else {
            return Some(None);
          };
          inner += t.group_step();
          j += 1;
          if inner == 0 && t.get_catcode() == Catcode::OTHER && t.with_str(|s| s == "]") {
            break;
          }
        }
      }
      continue;
    }
    match tokens.get(j).map(Token::group_step) {
      None | Some(-1) => return Some(None),
      Some(1) => {
        let mut inner = 0i32;
        loop {
          let Some(t) = tokens.get(j) else {
            return Some(None);
          };
          inner += t.group_step();
          j += 1;
          if inner == 0 {
            break;
          }
        }
      },
      Some(_) => j += 1,
    }
  }
  Some(Some(j))
}

/// The macro whose parameters a call of `cs` reads, by its meaning now: `cs`'s own, or, for a parameterless macro whose
/// expansion ends in a command, that command's — a robust command's `\protect \cs␣` (icrc2009.cls's
/// `\DeclareRobustCommand*{\IEEEauthorrefmark}[1]`, 0912.0896), IEEEtran's `\def\authorrefmark{…\IEEEauthorrefmark}`
/// (2609.25589): cut from its `{1}`, the mark read the wrapper's `\let` as its `\ifcase` number.
fn tail_call(cs: &Token) -> Option<Rc<Expandable>> {
  match tail(cs) {
    Tail::Call(meaning) => Some(meaning),
    Tail::Nothing | Tail::Group | Tail::Unknown => None,
  }
}

/// Whether a call of `cs` reads no argument, by its meaning now: a parameterless macro whose expansion ends in a
/// character, or in a command that reads none (`\newcommand{\todaysdate}{1 May 2024}`) — not where its meaning does not
/// tell (a primitive, an expansion computed by code). Caveat: a body ending in a character can still read on, an
/// unfinished number or assignment (`\def\x{\kern 2}`, `\def\x{\count0=}`). A body ending in a group may read on through
/// it, a letter or a group, none `before_a_command` (T5's `\horn`, `{\csname\cf@encoding\string\horn\endcsname}`: 1905.00819).
pub(super) fn reads_no_argument(cs: &Token, before_a_command: bool) -> bool {
  match tail(cs) {
    Tail::Nothing => true,
    Tail::Group => before_a_command,
    Tail::Call(_) | Tail::Unknown => false,
  }
}

/// Where a call's reading ends, by [`tail_call`]'s walk: the macro whose parameters it reads, a parameterless expansion
/// ending in no command (it reads nothing) or in a group (its last command may read on), or a meaning that does not tell.
enum Tail {
  Call(Rc<Expandable>),
  Nothing,
  Group,
  Unknown,
}

fn tail(cs: &Token) -> Tail {
  let mut called = *cs;
  for _ in 0..8 {
    let Some(Stored::Expandable(meaning)) = lookup_meaning(&called) else {
      return Tail::Unknown;
    };
    let parameterless = meaning
      .get_parameters()
      .is_none_or(|parameters| parameters.get_parameters().is_empty());
    match meaning.get_expansion() {
      Some(ExpansionBody::Tokens(body)) if parameterless => match body.unlist_ref().last() {
        Some(last) if last.get_catcode() == Catcode::CS => called = *last,
        Some(last) if last.group_step() < 0 => return Tail::Group,
        _ => return Tail::Nothing,
      },
      _ => return Tail::Call(meaning),
    }
  }
  Tail::Unknown
}

/// Where `tokens` hold a conditional cut apart, by their meanings now: an `\else`, `\or` or `\fi` whose `\if…` is not
/// theirs, or an `\if…` whose `\fi` is not theirs — digested apart, the one errs ("not in a conditional"), the other
/// stays open to the end of the document (`\iffull Bob Baker\fnm{2}\fi`'s name run `\iffull Bob Baker`, review revX4 2).
/// A switch's name not executed where it stands is one as well (`\newif\iffull`, `\let\ifa\iftrue`, what `\ifx`
/// compares), which no meaning tells apart from a test: such a run is refused too, its item written as its text, counted.
fn conditional_cut(tokens: &[Token]) -> Option<usize> {
  let mut open = Vec::new();
  for (i, t) in tokens.iter().enumerate() {
    match lookup_conditional(t) {
      Some(ConditionalType::If) => open.push(i),
      Some(ConditionalType::Else | ConditionalType::Or | ConditionalType::Fi)
        if open.is_empty() =>
      {
        return Some(i);
      },
      Some(ConditionalType::Fi) => {
        open.pop();
      },
      _ => {},
    }
  }
  open.first().copied()
}

/// `end` grown over the `\fi`s right after `content[start..end]` that close a conditional it opens, as [`Field::balanced`]
/// grows over closing braces: an entry printed by its last branch ends before the `\fi` that prints nothing (`\ifx\zz\end
/// Q\else X\fi`, `perfect_kernel_batchz4::an_environment_by_its_frames`).
fn past_closing_fis(content: &[Token], start: usize, end: usize) -> usize {
  let mut open = 0usize;
  for t in &content[start..end] {
    match lookup_conditional(t) {
      Some(ConditionalType::If) => open += 1,
      Some(ConditionalType::Fi) => open = open.saturating_sub(1),
      _ => {},
    }
  }
  let mut end = end;
  let mut next = end;
  while open > 0 {
    while content
      .get(next)
      .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
    {
      next += 1;
    }
    if !content
      .get(next)
      .is_some_and(|t| lookup_conditional(t) == Some(ConditionalType::Fi))
    {
      break;
    }
    next += 1;
    end = next;
    open -= 1;
  }
  end
}

/// Whether `t` is the control sequence `name`.
pub(super) fn is_cs(t: &Token, name: &str) -> bool {
  t.get_catcode() == Catcode::CS && t.with_cs_name(|n| n == name)
}

impl Field<'_> {
  /// The opening braces in `tokens[from..to]` of the groups still open at `to` ([`Groups`]).
  pub(super) fn open_groups(&self, from: usize, to: usize) -> Vec<usize> {
    self.groups.open(self.tokens, from, to)
  }

  /// The switches opening the group a cut from `start` sits in, read up to `first` (the run's own start), which
  /// [`Self::content_cut`] takes with the cut: past the group's opening brace, when only commands and spaces stand
  /// there (`{\em\small Univ M}`'s `\em\small`); the reading's `events::lead_fonts` reads the font where they start.
  pub(in crate::base_utilities::frontmatter::observer) fn group_switches(
    &self,
    start: usize,
    first: usize,
  ) -> Option<std::ops::Range<usize>> {
    let group = *self.open_groups(0, start).last()?;
    let switches = group + 1..first.min(start);
    (group < first
      && self
        .tokens
        .get(switches.clone())?
        .iter()
        .all(|t| matches!(t.get_catcode(), Catcode::CS | Catcode::SPACE))
      && !self.opens_a_frame(&switches))
    .then_some(switches)
  }

  /// The formula holding `tokens[index]`: its indices, opening shift to past its closing shift.
  fn formula_at(&self, index: usize) -> Option<(usize, usize)> {
    let pos = u16::try_from(self.base + index).ok()?;
    let at = self.formulas.partition_point(|formula| formula.end <= pos);
    let formula = self.formulas.get(at)?;
    (formula.start <= pos).then_some((
      usize::from(formula.start).checked_sub(self.base)?,
      usize::from(formula.end).checked_sub(self.base)?,
    ))
  }

  /// `index`, or where the formula holding it starts.
  pub(super) fn formula_start(&self, index: usize) -> usize {
    self.formula_at(index).map_or(index, |(start, _)| start)
  }

  /// `index` (the end of a span), or past the formula holding the token before it.
  pub(super) fn formula_end(&self, index: usize) -> usize {
    index
      .checked_sub(1)
      .and_then(|last| self.formula_at(last))
      .map_or(index, |(_, end)| end.max(index))
  }

  /// A Mark's own print as indices, where its span is wider or narrower: the whole formula it is in (the first box in a
  /// wrapper takes the cover of the call around it: `\textbf{$^2$Univ B}`'s span is the wrapper's), or the
  /// `\textsuperscript{…}` call to its closing brace. `None` for a mark of neither.
  pub(super) fn own_print(&self, mark: &Event) -> Option<(usize, usize)> {
    let index = |p: u16| usize::from(p).checked_sub(self.base);
    if let Some(formula) = mark.formula.filter(|f| f.base.is_some()) {
      let (start, end) = formula.span?;
      return Some((index(start)?, index(end)?));
    }
    let call = index(mark.own_at?)?;
    let mut depth = 0;
    for (k, t) in self.tokens.iter().enumerate().skip(call + 1) {
      if depth == 0 && t.group_step() != 1 {
        return None;
      }
      depth += t.group_step();
      if depth == 0 {
        return Some((call, k + 1));
      }
    }
    None
  }

  /// The content of the span `start..end` (indices), past `floor` (where the piece before ended): the balanced run of
  /// tokens holding it, and where that ends — with the switches that open the group it sits in, when it sits inside one
  /// (`{\bf $^1$Univ A, $^2$Univ B}`: each piece keeps the `\bf`, unless `first` is 0: a piece carrying the font it
  /// starts in, `events::entry_font`) —, or `None` when no balanced run holds it.
  ///
  /// The run takes each formula the span starts or ends in whole, a mark's own font group from its opening brace
  /// (`{\bf $^1$} Univ A`) and the closing braces right after a group it opens.
  pub(super) fn content_of(
    &self,
    range: (usize, usize),
    floor: usize,
    first: usize,
  ) -> Option<(Tokens, usize)> {
    self.content_cut(range, floor, first, &[])
  }

  /// [`Self::content_of`] without the runs `cuts` (indices, each balanced: an entry's address runs, `address_cut`), `None`
  /// where one of them is partly inside the content and partly outside it.
  pub(super) fn content_cut(
    &self,
    (start, end): (usize, usize),
    floor: usize,
    first: usize,
    cuts: &[(usize, usize)],
  ) -> Option<(Tokens, usize)> {
    let content = self.tokens;
    if start > end || end > content.len() || start < floor {
      return None;
    }
    let (mut start, mut end) = (start, end);
    // (a formula the piece before ended in stays as it was, its other end past `floor`: the mark's closing shift is the
    // mark's, `$^1 Univ$`)
    if let Some((s, e)) = self.formula_at(start).filter(|&(s, _)| s >= floor) {
      start = s;
      end = end.max(e);
    }
    if let Some((s, e)) = end
      .checked_sub(1)
      .and_then(|last| self.formula_at(last))
      .filter(|&(s, _)| s >= floor)
    {
      start = start.min(s);
      end = end.max(e);
    }
    end = end.min(content.len());
    let end = self.past_chains(start, self.past_held_undefined(end));
    let cells = self.cells();
    let end = self.past_cell_arguments(&cells, start, end)?;
    let (lead, start, end, closes) = match self.balanced(start, end, floor) {
      Some((start, end)) => (Vec::new(), start, end, false),
      None => self.parts_of_cells(&cells, start, end, floor)?,
    };
    let end = past_closing_fis(content, start, end);
    let opened = !lead.is_empty();
    // (the group the pieces sit in: its opening brace, and the switches before the first piece in it)
    let mut tokens = lead;
    if let Some(switches) = self.group_switches(start, first) {
      tokens.extend_from_slice(&content[switches]);
    }
    if cuts
      .iter()
      .any(|&(s, t)| s < end && t > start && (s < start || t > end))
    {
      return None;
    }
    // (a conditional the run holds a part of, as the digestion took it: its test and the branch it skipped out, `\ifFull and
    // \else \and \fi Joseph A. Simons`, 1409.0597; the affiliations of 2501.12046, cut at their marks in a branch)
    let apart = conditional_cut(&content[start..end]).is_some();
    // (never one that prints something else digested again, `ink_check`: its caller writes the item's text, counted)
    if self.unlike(start, end) {
      DebugFeature!(
        "frontmatter",
        "FRONT writer: the run {start}..{end} prints another ink digested again"
      );
      return None;
    }
    if cuts.is_empty() && self.held.is_empty() && !apart && cells.is_empty() {
      tokens.extend_from_slice(&content[start..end]);
    } else {
      // (a script character its rehearsal read outside math, in no formula, an error held there, is the character that rehearsal printed:
      // `\textbf{Ningkai Mo} ^1` is a text-mode `^`, which TeX errs at (Missing $) and the digestion's recovery prints;
      // digested apart as a script it erred again, once per piece (2204.01080). `\lx@fm@script@char` prints it and
      // counts the recovery, a Warning. An `_` a verbatim argument reads as a character holds no error: `\url{a_b}` stays)
      let cut = |i: &usize| cuts.iter().any(|&(s, t)| (s..t).contains(i));
      let read_apart = apart.then(|| self.read_by_conditionals(start, end));
      let read = |i: &usize| read_apart.as_ref().is_some_and(|read| read[i - start]);
      for i in (start..end).filter(|i| !cut(i) && !read(i)) {
        let t = content[i];
        if let Some(cell) = cells.iter().find(|cell| cell.at == i) {
          tokens.extend(cell.begun());
        }
        if matches!(t.get_catcode(), Catcode::SUPER | Catcode::SUB)
          && self.formula_at(i).is_none()
          && self.held_at(i)
        {
          tokens.push(T_CS!("\\lx@fm@script@char"));
          tokens.push(T_BEGIN!());
          tokens.push(T_OTHER!(if t.get_catcode() == Catcode::SUPER {
            "^"
          } else {
            "_"
          }));
          tokens.push(T_END!());
        } else {
          tokens.push(t);
        }
        // (a cell the run starts inside is opened before it)
        if cells
          .iter()
          .any(|cell| cell.end == Some(i + 1) && (start <= cell.at || opened))
        {
          tokens.push(T_CS!(CELL_ENDED));
        }
      }
    }
    if closes {
      tokens.extend([T_END!(), T_CS!(CELL_ENDED)]);
    }
    // (never a run holding an alignment's tab or alignment-only command outside an environment or a formula it holds whole, as
    // the digestion's frames say them (a macro pair's `\bx a&b\\ c&d\ex` is one): digested apart, it is a stray one, an Error
    // — its caller writes the item's text, counted (the rule of `plan::cell_tokens`; 1304.3138, 1504.01048, 2607.22455). Only
    // where the digestion holds an alignment ([`aligned`]): a `\url{…?c=1&d=2}` in a block of none keeps its link (review
    // revNE1 1))
    // (nor a run a macro of which reads past its end, by its meaning, which the run is digested under: `\def\authord#1#2{…}`'s
    // `\authord{Anh Thu Nguyen}`, its second argument the affiliation's piece, read the item's closing brace (an undefined
    // `\@undefined` and a group ended in the wrong mode, 2209.12410) — its caller writes the item's text, counted)
    // (nor a run still holding a conditional cut apart, a part of which a macro holds: an Error — its caller writes the item's
    // text, counted)
    if let Some(at) = conditional_cut(&tokens) {
      DebugFeature!(
        "frontmatter",
        "FRONT writer: the run {start}..{end} holds {:?}, a conditional cut apart",
        tokens[at]
      );
      return None;
    }
    if let Some(call) = reads_past(&tokens, true) {
      DebugFeature!(
        "frontmatter",
        "FRONT writer: the run {start}..{end} holds {:?}, whose arguments run past it",
        tokens[call]
      );
      return None;
    }
    // (what it holds whole read only for a run holding such a token at all)
    let mut held: Option<Vec<(usize, usize)>> = None;
    if let Some(stray) = (start..end).find(|&i| {
      self.aligned
        && reads_as_alignment(&content[i])
        && !cells.iter().any(|cell| cell.at == i)
        && !cuts.iter().any(|&(s, t)| (s..t).contains(&i))
        && !held
          .get_or_insert_with(|| self.held_whole(start, end))
          .iter()
          .any(|&(s, t)| (s..t).contains(&i))
    }) {
      DebugFeature!(
        "frontmatter",
        "FRONT writer: the run {start}..{end} holds an alignment's {:?} at {stray}",
        content[stray]
      );
      return None;
    }
    Some((
      Tokens::new(self.groups_paired(tokens, (start, end), cuts)),
      end,
    ))
  }

  /// Whether a conditional read a token of `start..end`: what the run prints hangs on its test.
  pub(super) fn holds_a_test(&self, start: usize, end: usize) -> bool {
    (start..end).any(|i| self.frames.read_by_a_conditional(self.base + i))
  }

  /// Whether the run `start..end` is one of [`FieldFrames::unlike`]'s: it holds the ink, or is the argument in it. One that
  /// only meets it is its neighbour: the span of `\eq` in `\ifanon X\else Ann\fi\eq` starts at the `\fi`.
  fn unlike(&self, start: usize, end: usize) -> bool {
    let (start, end) = (self.base + start, self.base + end);
    self.frames.unlike.iter().any(|&(s, t)| {
      let (s, t) = (usize::from(s), usize::from(t));
      (start <= s && t <= end) || (s <= start && end <= t)
    })
  }

  /// `end`, past what an expandable primitive in `start..end` read ([`FieldFrames::chains`]): TeX expands on to find the
  /// end of a number, so the ink of `\ifnum1<3\csname n1\endcsname\fi` stands where the `\csname` does (2504.13757).
  fn past_chains(&self, start: usize, end: usize) -> usize {
    let mut end = end;
    while let Some(past) = self
      .frames
      .chains
      .iter()
      .map(|&(s, t)| (usize::from(s), usize::from(t).saturating_sub(self.base)))
      .filter(|&(s, t)| self.base + start <= s && s < self.base + end && end < t)
      .map(|(_, t)| t.min(self.tokens.len()))
      .max()
      .filter(|&past| past > end)
    {
      end = past;
    }
    end
  }

  /// Which of `tokens[start..end]` a conditional read, an `\expandafter` that expanded for one too: `\expandafter\ifx\csname…`.
  fn read_by_conditionals(&self, start: usize, end: usize) -> Vec<bool> {
    let mut read: Vec<bool> = (start..end)
      .map(|i| self.frames.read_by_a_conditional(self.base + i))
      .collect();
    for i in (0..read.len()).rev() {
      read[i] |= read[i + 1..].iter().take(2).any(|&read| read)
        && expands_past_next(&self.tokens[start + i]);
    }
    read
  }

  /// `end` moved past the undefined commands right after it, each one its rehearsal held an Error at (one past a space or
  /// a mark is a name's by [`super::emit`]'s `block_names`, else the flush's net raises it, `reading::HeldUndefined`): the
  /// command prints nothing (TeX's "Undefined control sequence"), so no event covers it and the piece before it would
  /// stop short of it, its Error — the rehearsal's, held and discarded — never raised again. Taken into the
  /// piece, its digestion raises it there once, its `<ltx:ERROR>` in the piece, as Perl's whole-block creator raises it
  /// in the personname (Base_Utility.pool.ltxml:691-693, State.pm:547-551). Told by the rehearsal's own record of the
  /// Error (`Error:undefined:`, at the command's position), not by the command's spelling or meaning. The segmentation is
  /// the reading's, unchanged: the piece only grows over what prints nothing. Repro
  /// sectioning-frontmatter/emitter_undefined_command_in_author_errs_once; 2309.09045, 2405.06973, 2506.10896,
  /// 2508.08170, 2602.18351, 2604.26688, 1101.4098, 1808.09392, 2601.17318, hep-th9306034 (OXIDIZED_DESIGN_DIVERGENCES
  /// #983).
  fn past_held_undefined(&self, end: usize) -> usize {
    let mut end = end;
    while end < self.tokens.len() && self.held_undefined_at(end) {
      end += 1;
    }
    end
  }

  /// Whether its rehearsal held an undefined command's Error (`Error:undefined:`) at `tokens[index]`'s position: the
  /// command's own, raised where it was invoked — and one a piece may take alone. A command reading arguments that the
  /// class's title code defines where it reads `\@author` is no such command: the rehearsal reads the author content under
  /// that definition, as its digestion does (`author_markup_begin`, `title_code::reads_arguments`) — pazhastl.cls:112's
  /// `\def\address##1{\textsuperscript{##1}}` (1108.4222, 1202.2889, 1206.0451, 1207.2226, 1301.4791, 1307.2761,
  /// 2103.05801, 2408.01858, 2412.06362; pazha2.cls:126's `\addres`, 2607.07582). A parameterless one stays undefined
  /// there and is taken: in a name's piece it prints, under the title code's definitions the piece is digested with
  /// (`\lx@author@withinst`), what the piece holds — aaai2026.sty's `\co`, its corresponding-author note (2508.04047,
  /// 2508.08170). Repro sectioning-frontmatter/title_code_command_after_an_email_keeps_its_argument
  /// (OXIDIZED_DESIGN_DIVERGENCES #983).
  pub(super) fn held_undefined_at(&self, index: usize) -> bool {
    let pos = self.base + index;
    self.held.iter().any(|error| {
      error.message.starts_with("Error:undefined:")
        && error
          .span
          .is_some_and(|(from, to)| usize::from(from) <= pos && pos < usize::from(to))
    })
  }

  /// Whether its rehearsal held an error at `tokens[index]`'s position.
  fn held_at(&self, index: usize) -> bool {
    let pos = self.base + index;
    self
      .held
      .iter()
      .filter_map(|error| error.span)
      .any(|(from, to)| usize::from(from) <= pos && pos < usize::from(to))
  }

  /// The environments (their frames' steps, paired) and the formulas the run `start..end` holds whole: their indices.
  fn held_whole(&self, start: usize, end: usize) -> Vec<(usize, usize)> {
    let at = |p: u16| usize::from(p).checked_sub(self.base);
    let mut held = Vec::new();
    let mut open = Vec::new();
    for step in &self.frames.environments {
      let (Some(from), Some(to)) = (at(step.start), at(step.end)) else {
        continue;
      };
      if from < start || from >= end {
        continue;
      }
      if step.opens {
        open.push(from);
      } else if let Some(opened) = open.pop()
        && to <= end
      {
        held.push((opened, to));
      }
    }
    let formulas = self
      .formulas
      .iter()
      .filter_map(|formula| Some((at(formula.start)?, at(formula.end)?)));
    held.extend(formulas.filter(|&(s, t)| start <= s && t <= end));
    held
  }

  /// Whether the `nth` group around the formula starting at `from`, from the innermost, closing at `close`, starts at its brace with that formula: it prints
  /// the formula alone (`events::Formula::alone_in`: `{\bf $^{1}$} Univ X`, `{$^{1}$\,} Univ X`, a mark's own group), or the formula opens it where a line
  /// starts (`Formula::opens_line_in`: `\\ \normalsize{$^{1}$ Univ X,} Moscow`, 2005.08290, the entry's own group). A group going on after a mark elsewhere is
  /// no such thing, and no cut: `Univ A, \textit{$^{2}$H} Lab`, an isotope (`perfect_kernel_batch107e::a_wrapped_isotope_is_entry_text`).
  fn starts_at_its_brace(&self, nth: u8, from: usize, close: usize) -> bool {
    let Ok(pos) = u16::try_from(self.base + from) else {
      return false;
    };
    let at = self.formulas.partition_point(|formula| formula.end <= pos);
    self.formulas.get(at).is_some_and(|formula| {
      formula.start == pos
        && usize::from(formula.end) <= self.base + close
        && (formula.alone_in >= nth || formula.opens_line_in >= nth)
    })
  }

  /// `start..end` grown to a balanced run, its shifts in pairs: back to the opening brace of a group it closes that starts there
  /// ([`Self::starts_at_its_brace`]; any other group it closes is no run), on over the closing braces right after a group it
  /// opens.
  pub(super) fn balanced(&self, start: usize, end: usize, floor: usize) -> Option<(usize, usize)> {
    let content = self.tokens;
    let mut start = start;
    let mut before = self.open_groups(floor, start);
    let from = start;
    let mut depth = 0;
    let mut closed = 0u8;
    for (close, t) in content.iter().enumerate().take(end).skip(from) {
      depth += t.group_step();
      if depth < 0 {
        let open = before.pop()?;
        closed = closed.saturating_add(1);
        self
          .starts_at_its_brace(closed, from, close)
          .then_some(())?;
        start = open;
        depth = 0;
      }
    }
    let end = past_closers(content, end, depth)?;
    let end = self.environments_closed(start, end)?;
    let mut end = self.past_group_closers(start, end);
    // (a formula the digested list did not say, its shifts in pairs all the same)
    let run = &content[start..end];
    let spelled = |name| run.iter().filter(|t| is_cs(t, name)).count();
    let shifts = run
      .iter()
      .filter(|t| t.get_catcode() == Catcode::MATH)
      .count();
    if spelled("\\(") != spelled("\\)") {
      return None;
    }
    if shifts % 2 == 1 {
      (content.get(end)?.get_catcode() == Catcode::MATH).then_some(())?;
      end += 1;
    }
    Some((start, end))
  }

  /// `end`, grown past the `\end` of each environment the run `start..end` opens, as the digestion's frames pair them;
  /// `None` where the run closes one it doesn't open.
  fn environments_closed(&self, start: usize, end: usize) -> Option<usize> {
    let content = self.tokens;
    let mut end = end;
    // (its environments in pairs, as the digestion's frames say them: what `\end{ee}` prints or closes holds a position no box stops at, its
    // body's `E` written in `\newenvironment{ee}{B}{E}`, an alignment's last cell, and a run with no `\end` lost them, in an Error; a `\let` copy
    // and a macro pair count, a `\begin` under `\detokenize` doesn't)
    let at = |p: u16| usize::from(p).checked_sub(self.base);
    let mut environments = 0i32;
    for step in &self.frames.environments {
      // (one a formula holds is the formula's, taken whole: `$\begin{array}{c}a\end{array}$`, review revZ4a)
      let Some(from) = at(step.start).filter(|&from| self.formula_at(from).is_none()) else {
        continue;
      };
      if from < start {
        continue;
      }
      if from >= end && environments == 0 {
        break;
      }
      environments += if step.opens { 1 } else { -1 };
      (environments >= 0).then_some(())?;
      if from >= end || environments == 0 {
        end = end.max(at(step.end)?.min(content.len()));
        // (an alignment's cell read its `\\end` and heard the name's brace next: the name is the `\\end`'s)
        if !step.opens
          && at(step.end)? == from + 1
          && content
            .get(end)
            .is_some_and(|t| t.get_catcode() == Catcode::BEGIN)
        {
          let mut depth = 0;
          while let Some(t) = content.get(end) {
            depth += t.group_step();
            end += 1;
            if depth == 0 {
              break;
            }
          }
        }
      }
    }
    (environments == 0).then_some(())?;
    Some(end)
  }

  /// `start`, or past the environment a span opens and doesn't close: its first box takes the cover of what opened it
  /// (1507.02068's `\\begin{center}M. Ablikim`; a `\thanks{\begin{tabular}{l}$^{1}$Univ A\\ $^{2}$Univ B\end{tabular}}`
  /// line's piece), a column spec with it, as the digestion's frames say it; and past the spaces after each such opening,
  /// which print nothing (1507.02068, 2609.17357).
  pub(super) fn past_open_environment(&self, start: usize, end: usize) -> usize {
    let at = |p: u16| usize::from(p).saturating_sub(self.base);
    let environments = &self.frames.environments;
    let mut from = start;
    for (n, step) in environments.iter().enumerate() {
      if step.opens && at(step.start) == from && at(step.end) < end {
        let closed = environments[n + 1..]
          .iter()
          .any(|later| !later.opens && at(later.start) < end);
        if !closed {
          from = at(step.end);
          from += self.tokens.get(from..end).map_or(0, leading_spaces);
        }
      }
    }
    from
  }

  /// `all[start..end]`, a piece cut from the field, made whole as TeX reads it: an `\end{…}` it opens with is the piece
  /// before's (2606.27043's `\end{CJK}\yangchar`), an environment it opens and doesn't close is the pieces' around it
  /// ([`Self::past_open_environment`]); a command it ends on takes its arguments (`notes::takes_arguments`; 2606.14188);
  /// a group it closes but does not open is opened again (`notes::reopened`; 2605.27539, 2605.00634); one it opens is
  /// closed by the closers after it. `None` where a group or an environment stays unpaired.
  pub(super) fn whole(&self, start: usize, end: usize) -> Option<Vec<Token>> {
    let all = self.tokens;
    let past_spaces = |i: usize| i + all.get(i..).map_or(0, leading_spaces);
    let (mut start, mut end) = (start.min(all.len()), end.min(all.len()));
    let first = past_spaces(start);
    if first < end && all[first] == T_CS!(ENV_END) {
      start = past_spaces(skip_group(all, past_spaces(first + 1)));
    }
    start = self.past_open_environment(start.min(end), end);
    if let Some(last) = all[start..end].iter().rposition(|t| *t != T_SPACE!())
      && takes_arguments(&all[start + last])
    {
      loop {
        let past = optional_arguments_end(all, end);
        let open = past_spaces(past);
        if !all
          .get(open)
          .is_some_and(|t| t.get_catcode() == Catcode::BEGIN)
        {
          end = past;
          break;
        }
        end = skip_group(all, open);
      }
    }
    // (the groups it closes but does not open, innermost first)
    let mut reopen = Vec::new();
    let mut depth = 0i32;
    let mut before = (0..start).rev();
    for t in &all[start..end] {
      depth += t.group_step();
      if depth < 0 {
        let mut inner = 0i32;
        let open = before.by_ref().find(|&k| {
          inner += all[k].group_step();
          inner > 0
        })?;
        reopen.push(reopened(all, open, start));
        depth = 0;
      }
    }
    // (a group it leaves open closes only where the field closes it: what lies between is no piece's to drop, a picture's
    // `;` in `\tikz\draw (0,0)--(1,0);}`, perfect_kernel_batchcr8)
    let end = past_closers(all, end, depth)?;
    (self.environments_closed(start, end)? == end).then_some(())?;
    let mut out: Vec<Token> = reopen.into_iter().rev().flatten().collect();
    out.extend_from_slice(&all[start..end]);
    Some(self.groups_paired(out, (start, end), &[]))
  }
}

/// `end`, past the closing braces right after it of the `depth` groups a run leaves open; `None` where another token comes
/// first.
fn past_closers(tokens: &[Token], mut end: usize, depth: i32) -> Option<usize> {
  for _ in 0..depth.max(0) {
    (tokens.get(end)?.group_step() == -1).then_some(())?;
    end += 1;
  }
  Some(end)
}
