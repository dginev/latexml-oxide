//! Whether TeX numbers a locked heading whose redefinition the lock refused: the markup stays the binding's, the number is
//! the refused definition's (`state::keep_refused_heading`), which is only read, never expanded. Witnesses 2412.14815,
//! 2305.00635, 2111.09950, 2509.13772, 2010.05066 (no number), 2509.23656 (numbered).
//!
//! And whether that definition takes a title at all ([`titleless`]): `\renewcommand{\subsection}{\par\refstepcounter
//! {subsection}…}` takes none, so the `\label` or the letter after the call is no title (1404.7044, 1010.3446, math0312382).

use latexml_core::{definition::ExpansionBody, state::REFUSED_HEADING};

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
      .then(|| refused_definition(last))?
  };
  let mut left = Left::default();
  left.push(&body_without_arguments(&refused(name, last)?.1)?, 0);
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
      } else if let Some((_, earlier)) = refused(&name_of(&args[0]), &args[5]) {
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
  /// The definition steps this counter itself: the heading is LaTeXML's element, with that counter's number.
  Numbered {
    /// The counter a `\label` after it names.
    counter: String,
    /// The step stands behind no conditional, which may test `secnumdepth`.
    always:  bool,
    /// The definition's optional argument, or its default: what it prints where a title stands.
    title:   Tokens,
  },
  /// It steps none: this command, the definition itself, runs, which prints its text (`\renewcommand\subsection{\S~}`) or
  /// opens a heading whose title it gives (`\renewcommand\subsection[1][]{\presub{#1}}`, math0701479).
  Run(Token),
}

/// `Some` where no title follows a heading's call and the refused definition `last` names takes none. `None`, what follows
/// is read as the title: `{` or `*` is next (the lock owns such calls), or the definition needs an argument, or is unclear.
pub(super) fn titleless(last: &Tokens) -> Result<Option<Titleless>> {
  let Some((name, definition)) = refused_definition(last) else {
    return Ok(None);
  };
  let Some(next) = read_non_space()? else {
    return Ok(None);
  };
  unread_one(next);
  let titled = |next: Token| next.group_step() > 0;
  if titled(next) || next.defined_as(&T_OTHER!("*")) {
    return Ok(None);
  }
  let Some(read) = Titled::read(&name, &definition) else {
    return Ok(None);
  };
  let mut given = None;
  if let Some(option) = read_optional(None)? {
    let after = read_non_space()?;
    if let Some(after) = after {
      unread_one(after);
    }
    let taken = read.option && read.counter.is_some();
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
  let default = || {
    definition
      .get_parameters()
      .and_then(|p| p.get_parameters().first()?.extra.first().cloned())
  };
  Ok(Some(match read.counter {
    Some(counter) => Titleless::Numbered {
      counter,
      always: read.always,
      title: given.or_else(default).unwrap_or_default(),
    },
    None => Titleless::Run(name),
  }))
}

/// What a refused definition that takes no title does, read to its end.
#[derive(Default)]
struct Titled {
  /// The counter it steps itself, where it opens no heading.
  counter: Option<String>,
  always:  bool,
  /// It reads an optional argument.
  option:  bool,
}

impl Titled {
  /// `None` where the definition takes an argument, needs one still at its end (`\@startsection{…}…{…}`, `\secdef`, a
  /// saved heading), or may: what the reader cannot tell is no titleless heading.
  fn read(name: &Token, definition: &Expandable) -> Option<Self> {
    let mut read = Titled::default();
    let mut left = Left::default();
    read.enter(&mut left, name, definition, 0)?;
    let (mut own, mut opened, mut branched) = (None, false, false);
    for _ in 0..TOKENS {
      let Some((t, depth)) = left.next_command() else {
        if read.counter.is_none()
          && let Some((counter, always)) = own
        {
          (read.counter, read.always) = (Some(counter), always);
        }
        read.counter.take_if(|_| opened);
        return Some(read);
      };
      let (meaning, is) = looked_up(t);
      if is("\\@startsection") {
        let args = left.arguments(6)?;
        if let Some((name, earlier)) = refused_definition(&args[5]) {
          read.enter(&mut left, &name, &earlier, depth + 1)?;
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
      } else if is("\\refstepcounter") {
        read.counter = Some(left.name()?);
        read.always = !branched;
      } else if is("\\stepcounter") || is("\\addtocounter") {
        let counter = left.name()?;
        own = own.or(Some((counter, !branched)));
      } else if is("\\advance") {
        // (`\c@<name>`, the register of LaTeX's counter <name>, latex.ltx `\@definecounter`)
        let (register, _) = left.0.last()?;
        let counter = register.with_cs_name(|cs| cs.strip_prefix("\\c@").map(str::to_string));
        own = own.or(counter.map(|counter| (counter, !branched)));
      } else if is("\\csname") {
        let command = left.named_command()?;
        left.push(&Tokens::new(vec![command]), depth);
      } else if lookup_conditional(&t).is_some() {
        branched = true;
      } else if is("\\ifthenelse") {
        // (ifthen.sty: its test, then two branches)
        left.argument()?;
        left.pass_plain_arguments(2)?;
        branched = true;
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
        left.argument()?;
        left.optional_argument();
        left.optional_argument();
        left.argument()?;
      } else {
        match meaning {
          Some(Stored::Expandable(defn)) => match defn.get_expansion() {
            Some(ExpansionBody::Tokens(body)) if is_read(&defn, body) => {
              read.enter(&mut left, &t, &defn, depth + 1)?;
            },
            _ => {
              left.pass_arguments(defn.get_parameters())?;
              branched = branched || chooses(&defn, 1);
            },
          },
          Some(Stored::Constructor(defn)) => left.pass_arguments(defn.get_parameters())?,
          Some(Stored::Primitive(defn)) => left.pass_arguments(defn.get_parameters())?,
          _ => {},
        }
      }
    }
    None
  }

  /// The body of `definition` is read next, its arguments taken from what follows the call.
  fn enter(
    &mut self,
    left: &mut Left,
    name: &Token,
    definition: &Expandable,
    depth: u8,
  ) -> Option<()> {
    let Some(ExpansionBody::Tokens(body)) = definition.get_expansion() else {
      return None;
    };
    // (ltcmd states a command's arguments in its body, as a name's reader knows)
    let by_ltcmd = body.unlist_ref().first().is_some_and(|t| {
      t.spelled_as(&T_CS!("\\__cmd_start:nNNnnn"))
        || t.spelled_as(&T_CS!("\\__cmd_start_expandable:nNNNNn"))
    });
    if depth > STEPS || by_ltcmd && !name.with_cs_name(is_name_noun_cs) {
      return None;
    }
    let parameters = definition
      .get_parameters()
      .map_or(&[][..], |p| p.get_parameters());
    self.option |= left.0.is_empty() && parameters.iter().any(|p| p.optional);
    let mut args = left.call_arguments(definition);
    for (arg, parameter) in args.iter_mut().zip(parameters) {
      if !parameter.optional && (arg.is_none() || parameter.name != pin!("Plain")) {
        return None;
      }
      // (the title `[opt]` gives is no part of the question)
      arg.get_or_insert_with(|| Cow::Owned(Tokens::default()));
    }
    left.push(&body.substitute_parameters(&args), depth);
    Some(())
  }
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

/// The refused definition the last argument of a heading's `\@startsection` names, and its name.
fn refused_definition(last: &Tokens) -> Option<(Token, Rc<Expandable>)> {
  let [name] = last.unlist_ref()[..] else {
    return None;
  };
  if !name.with_str(|cs| cs.starts_with(REFUSED_HEADING)) {
    return None;
  }
  match lookup_meaning(&name) {
    Some(Stored::Expandable(definition)) => Some((name, definition)),
    _ => None,
  }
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

/// The tokens of a definition left to read, the next one last, each with how many macros deep it stands.
#[derive(Default)]
struct Left(Vec<(Token, u8)>);

impl Left {
  fn push(&mut self, tokens: &Tokens, depth: u8) {
    self
      .0
      .extend(tokens.unlist_ref().iter().rev().map(|t| (*t, depth)));
  }

  /// Passes a command that is not read: what it defines is gone (`\def\x#1{…}`), its other arguments stay, to be read as
  /// the code they may be (`\textbf{\refstepcounter{…}}`, `\ifthenelse`'s branches, `\futurelet`'s macro). `None` where
  /// one is missing, before the end of the definition or of a branch.
  fn pass_arguments(&mut self, parameters: Option<&Parameters>) -> Option<()> {
    let parameters = parameters.map_or(&[][..], |p| p.get_parameters());
    if parameters.is_empty() {
      return Some(());
    }
    let here = self.0.clone();
    let mut kept = Vec::new();
    for parameter in parameters {
      let before = self.0.len();
      if parameter.optional {
        self.optional_argument();
      } else if parameter.name == pin!("UntilBrace") {
        while self.0.last()?.0.group_step() != 1 {
          self.0.pop();
        }
      } else if parameter.name == pin!("RedefinableToken") || parameter.name == pin!("DefPlain") {
        self.argument()?;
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
    for argument in kept.into_iter().rev() {
      self.0.extend_from_slice(&here[argument]);
    }
    Some(())
  }

  /// As [`Self::pass_arguments`], of a command with `n` plain arguments.
  fn pass_plain_arguments(&mut self, n: usize) -> Option<()> {
    let here = self.0.clone();
    self.arguments(n)?;
    self.0 = here;
    Some(())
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
    while self
      .0
      .last()
      .is_some_and(|(t, _)| t.get_catcode() == Catcode::SPACE)
    {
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
