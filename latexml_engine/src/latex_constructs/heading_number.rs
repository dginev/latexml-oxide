//! Whether TeX numbers a locked heading whose redefinition the lock refused: the markup stays the binding's, the number is
//! the refused definition's (`state::keep_refused_heading`), which is only read, never expanded. Witnesses 2412.14815,
//! 2305.00635, 2111.09950, 2509.13772, 2010.05066 (no number), 2509.23656 (numbered).
//!
//! And whether that definition takes a title at all ([`titleless`]): `\renewcommand{\subsection}{\par\refstepcounter
//! {subsection}…}` takes none, so the `\label` or the letter after the call is no title (1404.7044, 1010.3446, math0312382).

use latexml_core::{definition::ExpansionBody, state::refused_heading};

use super::*;

/// How many macros deep the definition is followed.
const STEPS: u8 = 3;
/// How many commands of it are read.
const TOKENS: usize = 4096;
/// The headings whose number follows a refused definition (OXIDIZED_DESIGN #1564).
const NUMBERED_AS_REDEFINED: [&str; 2] = ["paragraph", "subparagraph"];

/// `Some` of whether the refused definition, which `last` (the binding's last `\@startsection` argument) carries, numbers
/// the heading `name`. `None`, the level decides: no definition, or one unclear, as a number behind a conditional, which
/// may test `secnumdepth` (1702.05386, 2102.02145, 2104.08809, 2104.09947, 2501.11221, 2507.06967).
pub(super) fn numbered_by_refused_definition(
  name: &str,
  last: &Tokens,
  secnumdepth: i64,
) -> Option<bool> {
  let refused = |name: &str, last: &Tokens| {
    NUMBERED_AS_REDEFINED
      .contains(&name)
      .then(|| refused_heading(last))?
  };
  let mut left = Left::default();
  left.push(&body_without_arguments(&refused(name, last)?)?, 0);
  let within_depth = |level: &Tokens| {
    (!level.is_empty() && level.unlist_ref().iter().all(|t| t.group_step() == 0))
      .then(|| sect04::section_level(level) <= secnumdepth)
  };
  let the_name = s!("\\the{name}");
  let (mut told, mut branched) = (true, false);
  for _ in 0..TOKENS {
    let Some((t, depth)) = left.next_command() else {
      return told.then_some(false);
    };
    let (meaning, is) = looked_up(t);
    let numbered = if is("\\@startsection") {
      let args = left.arguments(6)?;
      if left.starred() {
        false
      } else if let Some(earlier) = refused(&name_of(&args[0]), &args[5]) {
        // (a copy of the heading made after an earlier refusal: that definition's)
        left.push(&body_without_arguments(&earlier)?, depth + 1);
        continue;
      } else {
        name_of(&args[0]) == name && within_depth(&args[1])?
      }
    } else if is("\\@sect") {
      within_depth(&left.arguments(2)?[1])?
    } else if is("\\@ssect") {
      false
    } else if is("\\@seccntformat") || is(&the_name) {
      true
    } else if is("\\refstepcounter") || is("\\stepcounter") || is("\\addtocounter") {
      if left.name()? != name {
        continue;
      }
      true
    } else {
      if is("\\@ifstar") {
        // the unstarred call's branch, which stands second (a starred one never asks here)
        left.argument()?;
      } else if is("\\IfBooleanTF") || is("\\IfBooleanT") || is("\\IfBooleanF") {
        // (the star itself, which `body_without_arguments` left empty, or another switch)
        if left
          .argument()?
          .unlist_ref()
          .iter()
          .any(|t| t.group_step() == 0)
        {
          branched = true;
        } else if !is("\\IfBooleanF") {
          left.argument()?;
        }
      } else if is("\\secdef") {
        let args = left.arguments(2)?;
        left.push(&args[0], depth);
      } else if is("\\__cmd_start:nNNnnn") {
        // (ltcmd's `{<spec>}\cs\<cs code>{<grabbers>}{}{}`: the arguments are the call's, the star among them)
        let args = left.arguments(6)?;
        left.push(&args[2], depth);
      } else if is("\\csname") {
        told = false;
      } else {
        match meaning {
          _ if lookup_conditional(&t).is_some() => branched = true,
          Some(Stored::Expandable(defn)) => match defn.get_expansion() {
            Some(ExpansionBody::Tokens(body)) if is_read(&defn, body) => {
              if depth == STEPS {
                told = false;
                continue;
              }
              let behind = branched.then(|| left.0.clone());
              let args = left.call_arguments(&defn);
              // (`\ps` of `\@ifnextchar[\ps\pn` does not take the `\pn` behind it)
              if let Some(behind) = behind {
                left.0 = behind;
              }
              left.push(&body.substitute_parameters(&args), depth + 1);
            },
            // (`\@dblarg` gives an optional argument to its one argument, whichever way it goes)
            _ => branched = branched || (!is("\\@dblarg") && chooses(&defn, 1)),
          },
          _ => {},
        }
      }
      continue;
    };
    if !branched {
      return Some(numbered);
    } else if numbered {
      return None;
    }
  }
  None
}

/// What a heading is whose refused definition takes no title.
pub(super) enum Titleless {
  /// The definition steps a counter itself: the heading is LaTeXML's element, with that counter's number.
  Numbered(ByHand),
  /// It steps none: what the definition itself expands to, which prints its text (`\renewcommand\subsection{\S~}`) or
  /// opens a heading whose title it gives (`\renewcommand\subsection[1][]{\presub{#1}}`, math0701479).
  Run(Tokens),
}

#[derive(Default)]
pub(super) struct ByHand {
  /// The counter a `\label` after it names.
  pub(super) counter: String,
  /// The step stands behind no conditional, which may test `secnumdepth`.
  pub(super) always:  bool,
  /// The definition's optional argument, or its default: what it prints where a title stands.
  pub(super) title:   Tokens,
  /// The steps of other counters before and after that one (dg-ga9701008).
  pub(super) before:  Vec<Token>,
  pub(super) after:   Vec<Token>,
}

/// `Some` where no title follows the call of a heading of `unit`, whose level `numbers`, and the refused definition that
/// `last` carries takes none. `None`, what follows is read as the title: `{` or `*` is next (the lock owns such calls), or the definition needs an
/// argument, or is unclear.
pub(super) fn titleless(unit: &str, numbers: bool, last: &Tokens) -> Result<Option<Titleless>> {
  let Some(definition) = refused_heading(last) else {
    return Ok(None);
  };
  let Some(next) = peek_non_space()? else {
    return Ok(None);
  };
  let titled = |next: Token| next.group_step() > 0;
  if titled(next) || next.defined_as(&T_OTHER!("*")) {
    return Ok(None);
  }
  let Some(read) = Titled::read((unit, numbers), &definition) else {
    return Ok(None);
  };
  let mut given = None;
  if let Some(option) = read_optional(None)? {
    let after = peek_non_space()?;
    let taken = read.option && read.by_hand.is_some();
    if !taken {
      let mut option = option.clone().unlist();
      option.insert(0, next);
      option.push(T_OTHER!("]"));
      unread(Tokens::new(option));
    }
    // (`\subsection[short]{Title}` of a definition that reads neither: the lock's heading, as `\subsection{Title}`)
    if !read.option && after.is_some_and(titled) {
      return Ok(None);
    }
    given = taken.then_some(option);
  }
  let Some(mut heading) = read.by_hand else {
    return Ok(Some(Titleless::Run(definition.invoke(false)?)));
  };
  heading.title = given.or(read.default).unwrap_or_default();
  Ok(Some(Titleless::Numbered(heading)))
}

/// The next token that is no space. It stays in the input, as do the spaces before it: a macro reads none but for an
/// argument (tex.web §391, §393).
fn peek_non_space() -> Result<Option<Token>> {
  let mut read = Vec::new();
  while let Some(t) = read_token()? {
    read.push(t);
    if !is_space(&t) {
      break;
    }
  }
  let next = read.last().copied();
  unread_slice(&read);
  Ok(next.filter(|t| !is_space(t)))
}

fn is_space(t: &Token) -> bool { t.get_catcode() == Catcode::SPACE }

/// A counter's step in a definition.
struct Step {
  counter: String,
  /// By `\refstepcounter`, whose number a `\label` names.
  labels:  bool,
  always:  bool,
  /// The step again, without the label's part.
  again:   Vec<Token>,
}

/// What a refused definition that takes no title does, read to its end.
#[derive(Default)]
struct Titled {
  /// Its steps of counters, where it opens no heading.
  by_hand: Option<ByHand>,
  /// It reads an optional argument, which has this default.
  option:  bool,
  default: Option<Tokens>,
}

impl Titled {
  /// `None` where the definition takes an argument, needs one still at its end (`\@startsection{…}…{…}`, `\secdef`, a
  /// saved heading), or may: what the reader cannot tell is no titleless heading.
  fn read(heading: (&str, bool), definition: &Expandable) -> Option<Self> {
    let mut read = Titled::default();
    let mut left = Left::default();
    read.enter(&mut left, definition, 0)?;
    let (mut steps, mut opened, mut branched) = (Vec::new(), false, false);
    // (where each open conditional starts in `steps`, and its branch being read)
    let mut conditionals: Vec<(usize, usize)> = Vec::new();
    for _ in 0..TOKENS {
      let Some((t, depth)) = left.next_command() else {
        read.by_hand = numbered_by_hand(heading, steps).filter(|_| !opened);
        return Some(read);
      };
      let (meaning, is) = looked_up(t);
      if is("\\@startsection") {
        let args = left.arguments(6)?;
        if let Some(earlier) = refused_heading(&args[5]) {
          read.enter(&mut left, &earlier, depth + 1)?;
          continue;
        }
        opened = true;
        if !left.starred() {
          left.optional_argument();
        }
        left.argument()?;
      } else if is("\\@ifstar") {
        // (no star follows the call, `titleless`; one may stand in the definition)
        let args = left.arguments(2)?;
        let starred = left.starred();
        left.push(&args[usize::from(!starred)], depth);
      } else if is("\\secdef") || is("\\@dblarg") {
        return None;
      } else if is("\\refstepcounter") || is("\\stepcounter") {
        let mut step = Step::new(left.name()?, None, !branched);
        step.labels = is("\\refstepcounter");
        steps.push(step);
      } else if is("\\addtocounter") {
        let (counter, by) = (left.name()?, left.argument()?);
        if by.unlist_ref().contains(&unknown()) {
          return None;
        }
        steps.push(Step::new(counter, Some(by), !branched));
      } else if is("\\advance") {
        // (`\c@<name>`, the register of LaTeX's counter <name>, latex.ltx `\@definecounter`)
        let (register, _) = left.0.pop()?;
        if let Some(counter) =
          register.with_cs_name(|cs| cs.strip_prefix("\\c@").map(str::to_string))
        {
          steps.push(Step::new(counter, Some(left.amount()?), !branched));
        }
      } else if is("\\csname") {
        let command = left.named_command()?;
        left.push(&Tokens::new(vec![command]), depth);
      } else if is("\\ifx") {
        // (the two tokens it compares, tex.web §507, do not run)
        left.0.pop()?;
        left.0.pop()?;
        conditionals.push((steps.len(), steps.len()));
        branched = true;
      } else if is("\\else") || is("\\or") || is("\\fi") {
        if let Some((start, branch)) = conditionals.pop() {
          join_branch(&mut steps, start, branch);
          if !is("\\fi") {
            conditionals.push((start, steps.len()));
          }
        }
      } else if lookup_conditional(&t).is_some() {
        conditionals.push((steps.len(), steps.len()));
        branched = true;
      } else if is("\\ifthenelse") {
        // (ifthen.sty: its test, then two branches)
        left.argument()?;
        left.pass_branches(2)?;
      } else if is("\\__cmd_start:nNNnnn") {
        // (ltcmd's `{<spec>}\cs\<cs code>{<grabbers>}{}{}`, whose arguments are optional ones, `enter`)
        let args = left.arguments(6)?;
        read.option |= left.0.is_empty() && !args[0].is_empty();
        let Some(Stored::Expandable(code)) = lookup_meaning(args[2].unlist_ref().first()?) else {
          return None;
        };
        left.push(&body_without_arguments(&code)?, depth);
      } else if is("\\newcommand")
        || is("\\renewcommand")
        || is("\\providecommand")
        || is("\\DeclareRobustCommand")
      {
        // (`\newcommand*\name[1][default]{body}`, which does not run here)
        left.starred();
        let name = left.argument()?;
        left.1.extend(name.unlist_ref().first());
        left.optional_argument();
        left.optional_argument();
        left.argument()?;
      } else if left.1.contains(&t) {
        // (what the definition itself defined, it may have given an argument: `\def\act{\nsec}\act`)
        return None;
      } else {
        match meaning {
          Some(Stored::Expandable(defn)) => match defn.get_expansion() {
            Some(ExpansionBody::Tokens(body)) if is_read(&defn, body) => {
              read.enter(&mut left, &defn, depth + 1)?;
            },
            _ => {
              let chooses = chooses(&defn, 1);
              left.pass_arguments(defn.get_parameters(), chooses)?;
              branched |= chooses;
            },
          },
          Some(Stored::Constructor(defn)) => left.pass_arguments(defn.get_parameters(), false)?,
          Some(Stored::Primitive(defn)) => left.pass_arguments(defn.get_parameters(), false)?,
          Some(_) => {},
          None => return None,
        }
      }
    }
    None
  }

  /// The body of `definition` is read next, its arguments taken from what follows the call.
  fn enter(&mut self, left: &mut Left, definition: &Expandable, depth: u8) -> Option<()> {
    let Some(ExpansionBody::Tokens(body)) = definition.get_expansion() else {
      return None;
    };
    // (ltcmd states a command's arguments in its body, as a name's reader knows)
    let by_ltcmd = body.unlist_ref().first().is_some_and(|t| {
      t.spelled_as(&T_CS!("\\__cmd_start:nNNnnn"))
        || t.spelled_as(&T_CS!("\\__cmd_start_expandable:nNNNNn"))
    });
    if depth > STEPS || by_ltcmd && !xparse_signature_is_optional(&body.unlist_ref()[1..]) {
      return None;
    }
    let parameters = definition
      .get_parameters()
      .map_or(&[][..], |p| p.get_parameters());
    // (it reads on behind the heading's call)
    let at_end = left.0.is_empty();
    if at_end && let Some(optional) = parameters.iter().find(|p| p.optional) {
      self.option = true;
      self.default = optional.extra.first().cloned();
    }
    let mut args = left.call_arguments(definition);
    for (arg, parameter) in args.iter_mut().zip(parameters) {
      if !parameter.optional && (arg.is_none() || parameter.name != pin!("Plain")) {
        return None;
      }
      // (what `[opt]` gives is no part of the question, but a test may compare it)
      if at_end || arg.is_none() {
        *arg = Some(Cow::Owned(Tokens::new(vec![unknown()])));
      }
    }
    left.push(&body.substitute_parameters(&args), depth);
    Some(())
  }
}

/// What stands in a definition read for an optional argument.
fn unknown() -> Token { T_OTHER!("#") }

impl Step {
  /// `\stepcounter{<counter>}`, or `\addtocounter{<counter>}{<by>}`.
  fn new(counter: String, by: Option<Tokens>, always: bool) -> Self {
    let command = if by.is_some() {
      "\\addtocounter"
    } else {
      "\\stepcounter"
    };
    let mut again = vec![T_CS!(command)];
    for argument in std::iter::once(Tokens::new(Explode!(counter))).chain(by) {
      again.push(T_BEGIN!());
      again.extend(argument.unlist());
      again.push(T_END!());
    }
    Step {
      counter,
      labels: false,
      always,
      again,
    }
  }
}

/// The steps of a conditional's branch that ends, from `branch` on, go where an earlier one, from `start`, makes them too:
/// TeX runs one branch.
fn join_branch(steps: &mut Vec<Step>, start: usize, branch: usize) {
  let ended = steps.split_off(branch);
  let mut earlier: Vec<Vec<Token>> = steps[start..]
    .iter()
    .map(|step| step.again.clone())
    .collect();
  for step in ended {
    if let Some(same) = earlier.iter().position(|again| *again == step.again) {
      earlier.swap_remove(same);
    } else {
      steps.push(step);
    }
  }
}

/// The heading of `unit` whose definition takes these `steps`: a `\label` names the last `\refstepcounter`'s number
/// (latex.ltx:14956-14967); without one, the heading has its own counter's, or the first. The others are stepped beside it.
fn numbered_by_hand((unit, numbers): (&str, bool), mut steps: Vec<Step>) -> Option<ByHand> {
  let at = steps
    .iter()
    .rposition(|step| step.labels)
    .or_else(|| steps.iter().position(|step| step.counter == unit))
    .unwrap_or_default();
  let again = |steps: Vec<Step>| {
    // (behind a conditional, the heading's own follows its level, as its number does)
    let sure = steps
      .into_iter()
      .filter(|step| step.always || numbers && step.counter == unit);
    sure.flat_map(|step| step.again).collect()
  };
  let after = again(steps.split_off((at + 1).min(steps.len())));
  let Step { counter, always, .. } = steps.pop()?;
  Some(ByHand {
    counter,
    always,
    before: again(steps),
    after,
    ..ByHand::default()
  })
}

/// The heading a [`Titleless::Numbered`] opens takes another counter's number, until this is dropped: first its step, as
/// of types that share a counter (`counter_for_type`, Perl Package.pm:758), then its printed form.
pub(super) struct NumberedBy {
  unit:    String,
  counter: String,
  /// The unit's mapping is the counter; `mapping` is its own.
  steps:   bool,
  mapping: Option<Stored>,
  printed: Option<Stored>,
}

impl NumberedBy {
  pub(super) fn of(unit: &str) -> Option<Self> {
    let counter = lookup_string(HEADING_COUNTER);
    if counter.is_empty() {
      return None;
    }
    assign_value(HEADING_COUNTER, "", Some(Scope::Global));
    let mapping = lookup_mapping("counter_for_type", unit);
    assign_mapping("counter_for_type", unit, Some(counter.clone()));
    Some(NumberedBy {
      unit: unit.to_string(),
      counter,
      steps: true,
      mapping,
      printed: None,
    })
  }

  /// The title prints the number as its class writes it, often `\the<unit>` itself (ams_support_sty.rs). That is the text
  /// of `\the<counter>`, expanded, which may hold `\the<unit>`.
  pub(super) fn print_number(&mut self) -> Result<()> {
    let number = do_expand(T_CS!(s!("\\the{}", self.counter)))?;
    assign_mapping("counter_for_type", &self.unit, self.mapping.take());
    self.steps = false;
    let the_unit = T_CS!(s!("\\the{}", self.unit));
    self.printed = lookup_meaning(&the_unit);
    def_macro(the_unit, None, number, None)
  }
}

impl Drop for NumberedBy {
  fn drop(&mut self) {
    if let Some(printed) = self.printed.take() {
      assign_meaning(&T_CS!(s!("\\the{}", self.unit)), printed, None);
    }
    if self.steps {
      assign_mapping("counter_for_type", &self.unit, self.mapping.take());
    }
  }
}

/// The counter of the next heading, where it is not the heading's own.
pub(super) const HEADING_COUNTER: &str = "lx_heading_counter";

/// The meaning of `t`, and whether it is that of a command: what `defined_as` compares, looked up once; `x_equals` adds
/// a macro defined with the same body.
fn looked_up(t: Token) -> (Option<Stored>, impl Fn(&str) -> bool) {
  let (meaning, named) = (lookup_meaning(&t), t.meaning_name());
  let is_macro = matches!(meaning, Some(Stored::Expandable(_)));
  let is = move |cs: &str| {
    let cs = T_CS!(cs);
    t.spelled_as(&cs)
      || named.is_some_and(|named| named.spelled_as(&cs))
      || (is_macro && x_equals(&t, &cs))
  };
  (meaning, is)
}

/// Whether the reader goes into the macro: a raw file's or the document's, and a heading of the binding.
fn is_read(defn: &Expandable, body: &Tokens) -> bool {
  !defn.origin.is_latexml_owned()
    || body
      .unlist_ref()
      .first()
      .is_some_and(|t| t.defined_as(&T_CS!("\\@startsection")))
}

/// Whether a macro that is not read may choose among pieces of code its call gives: it reaches native code over several
/// arguments (`\@ifnextchar`, `\@ifundefined`), or a body with a conditional and a macro that drops an argument
/// (`\@secondoftwo`, `\use_none:n`).
fn chooses(defn: &Expandable, steps: u8) -> bool {
  let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() else {
    return defn.get_expansion().is_some() && plain_parameters(defn) > 1;
  };
  let meanings: Vec<Stored> = body
    .unlist_ref()
    .iter()
    .filter_map(lookup_meaning)
    .collect();
  let macros = || {
    meanings.iter().filter_map(|meaning| match meaning {
      Stored::Expandable(defn) => Some(defn),
      _ => None,
    })
  };
  body
    .unlist_ref()
    .iter()
    .any(|t| lookup_conditional(t).is_some())
    && macros().any(|m| drops_argument(m))
    || steps > 0 && macros().any(|m| chooses(m, steps - 1))
}

fn plain_parameters(defn: &Expandable) -> usize {
  defn.get_parameters().map_or(0, |p| {
    p.get_parameters()
      .iter()
      .filter(|p| p.name == pin!("Plain"))
      .count()
  })
}

fn drops_argument(defn: &Expandable) -> bool {
  (1..=plain_parameters(defn)).any(|n| match defn.get_expansion() {
    Some(ExpansionBody::Tokens(body)) => !body.unlist_ref().contains(&T_ARG!(n)),
    Some(ExpansionBody::Closure(_)) => false,
    None => true,
  })
}

/// A counter's or a heading's name, text to LaTeX (`\csname c@<name>`).
fn name_of(name: &Tokens) -> String { name.to_string().trim().to_string() }

/// A definition's body, each argument an empty group: the title is no part of the question.
fn body_without_arguments(definition: &Expandable) -> Option<Tokens> {
  let Some(ExpansionBody::Tokens(body)) = definition.get_expansion() else {
    return None;
  };
  let empty = || Some(Cow::Owned(Tokens::new(vec![T_BEGIN!(), T_END!()])));
  Some(body.substitute_parameters(&std::array::from_fn::<_, 9, _>(|_| empty())))
}

/// The tokens of a definition left to read, the next one last, each with how many macros deep it stands; and the commands
/// it has defined so far.
#[derive(Default)]
struct Left(Vec<(Token, u8)>, Vec<Token>);

impl Left {
  fn push(&mut self, tokens: &Tokens, depth: u8) {
    self
      .0
      .extend(tokens.unlist_ref().iter().rev().map(|t| (*t, depth)));
  }

  /// Passes a command that is not read: what it defines is gone (`\def\x#1{…}`), its other arguments stay, to be read as
  /// the code they may be (`\textbf{\refstepcounter{…}}`, `\ifthenelse`'s branches, `\futurelet`'s macro). `None` where
  /// one is missing, before the end of the definition or of a branch. Of a command that `chooses` they are the branches.
  fn pass_arguments(&mut self, parameters: Option<&Parameters>, chooses: bool) -> Option<()> {
    let parameters = parameters.map_or(&[][..], |p| p.get_parameters());
    if parameters.is_empty() {
      return Some(());
    }
    let here = self.0.clone();
    let (mut kept, mut defined) = (Vec::new(), None);
    for parameter in parameters {
      let before = self.0.len();
      if parameter.optional {
        self.optional_argument();
      } else if parameter.name == pin!("UntilBrace") {
        while self.0.last()?.0.group_step() != 1 {
          self.0.pop();
        }
      } else if parameter.name == pin!("RedefinableToken") {
        defined = self.argument()?.unlist_ref().first().copied();
      } else if parameter.name == pin!("DefPlain") {
        self.argument()?;
        self.1.extend(defined);
      } else if parameter.name == pin!("Plain")
        || with(parameter.name, |name| name.ends_with("Token"))
      {
        self.argument()?;
        kept.push(self.0.len()..before);
      } else if parameter.name != pin!("SkipSpaces") {
        // (a number, a glue, a box's text: read where it stands)
        self.0.last()?;
      }
    }
    self.put_back(&here, kept, chooses);
    Some(())
  }

  /// Passes a command whose `n` arguments are the branches it chooses from.
  fn pass_branches(&mut self, n: usize) -> Option<()> {
    let here = self.0.clone();
    let mut kept = Vec::new();
    for _ in 0..n {
      let before = self.0.len();
      self.argument()?;
      kept.push(self.0.len()..before);
    }
    self.put_back(&here, kept, true);
    Some(())
  }

  /// The arguments `kept`, which stand so in `here`, are read next; as the branches of a conditional where it `chooses`.
  fn put_back(&mut self, here: &[(Token, u8)], kept: Vec<std::ops::Range<usize>>, chooses: bool) {
    let chooses = chooses && kept.len() > 1;
    for (after, argument) in kept.into_iter().rev().enumerate() {
      if chooses {
        let end = if after == 0 { "\\fi" } else { "\\else" };
        self.0.push((T_CS!(end), 0));
      }
      self.0.extend_from_slice(&here[argument]);
    }
    if chooses {
      self.0.push((T_CS!("\\iftrue"), 0));
    }
  }

  /// The command `\csname <characters>\endcsname` names.
  fn named_command(&mut self) -> Option<Token> {
    let mut name = String::from("\\");
    loop {
      let (t, _) = self.0.pop()?;
      if t.defined_as(&T_CS!("\\endcsname")) {
        return Some(T_CS!(name));
      }
      if t.get_catcode() == Catcode::CS {
        return None;
      }
      t.with_str(|c| name.push_str(c));
    }
  }

  /// The amount an `\advance` adds, written in digits or `\@ne`.
  fn amount(&mut self) -> Option<Tokens> {
    self.skip_spaces();
    if self.0.last()?.0.get_catcode() == Catcode::LETTER {
      self.0.truncate(self.0.len().saturating_sub("by".len()));
      self.skip_spaces();
    }
    if self.0.last()?.0.defined_as(&T_CS!("\\@ne")) {
      return Some(Tokens::new(vec![T_OTHER!("1")]));
    }
    let digit = |t: &Token| t.with_str(|c| c == "-" || c.bytes().all(|c| c.is_ascii_digit()));
    let digits = self.0.iter().rev().map(|(t, _)| *t);
    let digits: Vec<Token> = digits.take_while(digit).collect();
    (!digits.is_empty()).then(|| Tokens::new(digits))
  }

  /// The next control sequence or active character, and how many macros deep it stands.
  fn next_command(&mut self) -> Option<(Token, u8)> {
    while let Some(next) = self.0.pop() {
      if matches!(next.0.get_catcode(), Catcode::CS | Catcode::ACTIVE) {
        return Some(next);
      }
    }
    None
  }

  /// The next argument as a name, a counter's.
  fn name(&mut self) -> Option<String> { self.argument().map(|name| name_of(&name)) }

  fn skip_spaces(&mut self) {
    while self.0.last().is_some_and(|(t, _)| is_space(t)) {
      self.0.pop();
    }
  }

  /// Whether a `*` comes next, which it takes (`\@ifstar`).
  fn starred(&mut self) -> bool {
    self.skip_spaces();
    let starred = self
      .0
      .last()
      .is_some_and(|(t, _)| t.defined_as(&T_OTHER!("*")));
    if starred {
      self.0.pop();
    }
    starred
  }

  /// The next undelimited argument (tex.web §392-393).
  fn argument(&mut self) -> Option<Tokens> {
    self.skip_spaces();
    let (first, _) = self.0.pop()?;
    let mut level = first.group_step();
    if level < 0 {
      self.0.push((first, 0));
      return None;
    }
    if level == 0 {
      // (the end of a conditional, which a macro before it would take for its argument)
      let ends = first.defined_as(&T_CS!("\\fi"))
        || first.defined_as(&T_CS!("\\else"))
        || first.defined_as(&T_CS!("\\or"));
      return (!ends).then(|| Tokens::new(vec![first]));
    }
    let mut argument = Vec::new();
    while let Some((t, _)) = self.0.pop() {
      level += t.group_step();
      if level == 0 {
        return Some(Tokens::new(argument));
      }
      argument.push(t);
    }
    None
  }

  fn arguments(&mut self, n: usize) -> Option<Vec<Tokens>> {
    (0..n).map(|_| self.argument()).collect()
  }

  /// The arguments of a call of `defn`, whose parameters are LaTeX's (undelimited, after an optional one).
  fn call_arguments(&mut self, defn: &Expandable) -> Vec<Option<Cow<'static, Tokens>>> {
    let parameters = defn
      .get_parameters()
      .map_or(&[][..], |p| p.get_parameters());
    let mut args = Vec::new();
    for parameter in parameters {
      let argument = if parameter.optional {
        self
          .optional_argument()
          .or_else(|| parameter.extra.first().cloned())
      } else if parameter.name == pin!("Plain") {
        self.argument()
      } else {
        None
      };
      args.push(argument.map(Cow::Owned));
    }
    args
  }

  fn optional_argument(&mut self) -> Option<Tokens> {
    self.skip_spaces();
    if !self.0.last()?.0.defined_as(&T_OTHER!("[")) {
      return None;
    }
    self.0.pop();
    let (mut level, mut argument) = (0, Vec::new());
    while let Some((t, _)) = self.0.pop() {
      level += t.group_step();
      if level == 0 && t == T_OTHER!("]") {
        break;
      }
      argument.push(t);
    }
    Some(Tokens::new(argument))
  }
}
