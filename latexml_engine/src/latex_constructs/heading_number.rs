//! Whether TeX numbers a locked heading whose redefinition the lock refused: the markup stays the binding's, the number is
//! the refused definition's (`state::keep_refused_heading`), which is only read, never expanded. Witnesses 2412.14815,
//! 2305.00635, 2111.09950, 2509.13772, 2010.05066 (no number), 2509.23656 (numbered).

use latexml_core::{definition::ExpansionBody, state::REFUSED_HEADING};

use super::*;

/// How many macros deep the definition is followed.
const STEPS: u8 = 3;
/// How many tokens of it are read.
const TOKENS: usize = 4096;

/// `Some` of whether the refused definition, which `last` (the binding's last `\@startsection` argument) carries, numbers
/// the heading `name`. `None`, the level decides: no definition, or one unclear, as a number behind a conditional, which
/// may test `secnumdepth` (1702.05386, 2102.02145, 2104.08809, 2104.09947, 2501.11221, 2507.06967).
pub(super) fn numbered_by_refused_definition(
  name: &str,
  last: &Tokens,
  secnumdepth: i64,
) -> Option<bool> {
  let definition = refused_definition(last.unlist_ref())?;
  // (the tokens left to read, the next one last, each with how many macros deep it stands)
  let mut left = Left(definition.iter().rev().map(|t| (*t, 0)).collect());
  let within_depth = |level: &Tokens| {
    (!level.is_empty() && level.unlist_ref().iter().all(|t| t.group_step() == 0))
      .then(|| sect04::section_level(level) <= secnumdepth)
  };
  let the_name = s!("\\the{name}");
  let (mut told, mut branched) = (true, false);
  for _ in 0..TOKENS {
    let Some((t, depth)) = left.0.pop() else {
      return told.then_some(false);
    };
    if !matches!(t.get_catcode(), Catcode::CS | Catcode::ACTIVE) {
      continue;
    }
    // (what `defined_as` compares, looked up once; `x_equals` adds a macro defined with the same body)
    let (meaning, named) = (lookup_meaning(&t), t.meaning_name());
    let is_macro = matches!(meaning, Some(Stored::Expandable(_)));
    let is = |cs: &str| {
      let cs = T_CS!(cs);
      t.spelled_as(&cs)
        || named.is_some_and(|named| named.spelled_as(&cs))
        || (is_macro && x_equals(&t, &cs))
    };
    let numbered = if is("\\@startsection") {
      let args = left.arguments(6)?;
      if left.starred() {
        false
      } else if let Some(earlier) = refused_definition(args[5].unlist_ref()) {
        // (a copy of the heading made after an earlier refusal: that definition's)
        left.push(earlier, depth + 1);
        continue;
      } else {
        args[0].to_string().trim() == name && within_depth(&args[1])?
      }
    } else if is("\\@sect") {
      within_depth(&left.arguments(2)?[1])?
    } else if is("\\@ssect") {
      false
    } else if is("\\@seccntformat") || is(&the_name) {
      true
    } else if is("\\refstepcounter") || is("\\stepcounter") || is("\\addtocounter") {
      if left.argument()?.to_string().trim() != name {
        continue;
      }
      true
    } else {
      if is("\\@ifstar") {
        // the unstarred call's branch, which stands second (a starred one never asks here)
        left.argument()?;
      } else if is("\\IfBooleanTF") || is("\\IfBooleanT") || is("\\IfBooleanF") {
        // (the star itself, which `keep_refused_heading` left empty, or another switch)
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
        left.push(args[0].unlist_ref(), depth);
      } else if is("\\__cmd_start:nNNnnn") {
        // (ltcmd's `{<spec>}\cs\<cs code>{<grabbers>}{}{}`: the arguments are the call's, the star among them)
        let args = left.arguments(6)?;
        left.push(args[2].unlist_ref(), depth);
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
              left.push(body.substitute_parameters(&args).unlist_ref(), depth + 1);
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

/// The refused definition an argument carries.
fn refused_definition(argument: &[Token]) -> Option<&[Token]> {
  let (marker, definition) = argument.split_first()?;
  marker
    .with_str(|cs| cs == REFUSED_HEADING)
    .then_some(definition)
}

struct Left(Vec<(Token, u8)>);

impl Left {
  fn push(&mut self, tokens: &[Token], depth: u8) {
    self.0.extend(tokens.iter().rev().map(|t| (*t, depth)));
  }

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
    let starred = self.0.last().is_some_and(|(t, _)| *t == T_OTHER!("*"));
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
      return Some(Tokens::new(vec![first]));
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
    if self.0.last()?.0 != T_OTHER!("[") {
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
