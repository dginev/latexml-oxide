//! LaTeX's `\b@<key>`, for a class's or a package's own citation command (aaai18.sty:188 `\citeauthor`, chicago.sty
//! `\citeN`). TeX's second run reads them from the `.aux` file's `\bibcite` records (latex.ltx:9489, :17746-17752); Perl
//! has none, and prints "?". Here the first undefined `\b@…` a document asks for reads the heads of its entries, and
//! defines each to print its label as a link. Only where the records are of LaTeX's own shape (`records_are_latex`):
//! any other document keeps its "?".

use std::collections::HashSet;

use super::{
  sect11::{BibliographySource, bibcite_label_end, bibliography_source, expand_written_label},
  *,
};

/// Set where `\begin{document}` reads the `.aux` file (`sample_bibcite_at_aux_read`): no `\b@<key>` is defined before.
pub(super) const AUX_READ: &str = "lx@bibcite@aux@read";
/// Set once the heads were read, or refused.
const FILLED: &str = "lx@bibcite@filled";
/// The records no `\bibitem` has confirmed: the entry's key to its label, or to `true` for its number.
const UNCONFIRMED: &str = "lx@bibcite@unconfirmed";
/// The entries before the heads were read, as `UNCONFIRMED`'s records (1103.4778: an entry cites another).
const SEEN: &str = "lx@bibcite@seen";

/// Whether the undefined `cs` is a `\b@<key>` the entries' heads define, read now if they were not. It only expands and
/// assigns, for `\csname`, `\ifcsname` and `\lx@ifundefined` ask it in expansion; other names cost one prefix test.
pub fn bibcite_defines(cs: &Token) -> Result<bool> {
  if !cs.with_cs_name(|name| name.starts_with("\\b@")) || !lookup_bool(AUX_READ) {
    return Ok(false);
  }
  if !lookup_bool(FILLED) {
    assign_value(FILLED, true, Some(Scope::Global));
    if records_are_latex() {
      fill()?;
      return Ok(is_defined_token(cs));
    }
  }
  Ok(false)
}

/// Defines `\b@<key>` where the heads tell the label TeX prints; any other key keeps its "?" (one Info for them all).
fn fill() -> Result<()> {
  let mut heads = Heads::default();
  if let Some(text) = main_source_text() {
    // (a look ahead: the document's own `\input` reports a file a confined conversion refuses)
    pathname::probing(|| heads.read(text, false))?;
  }
  let mut left = Vec::new();
  heads.found.sort_by(|a, b| a.name.cmp(&b.name));
  for same in heads.found.chunk_by(|a, b| a.name == b.name) {
    let name = &same[0].name;
    let key = clean_bib_key(name);
    if key.is_empty() {
      continue;
    }
    let Some(record) = settled_record(same)? else {
      left.push(name.as_str());
      continue;
    };
    let mut value = vec![T_BEGIN!()];
    value.extend(Explode!(key.as_str()));
    value.push(T_END!());
    if let Stored::Tokens(written) = &record {
      value.insert(0, T_CS!("\\lx@bibcite@label"));
      value.push(T_BEGIN!());
      value.extend_from_slice(written.unlist_ref());
      value.extend(bibcite_label_end());
      value.push(T_END!());
    } else {
      value.insert(0, T_CS!("\\lx@bibcite@number"));
    }
    DefMacro!(T_CS!(s!("\\b@{name}")), None, Tokens::new(value), scope => Some(Scope::Global));
    match lookup_mapping(SEEN, &key) {
      Some(seen) => check(&key, &record, &seen),
      None => assign_mapping(UNCONFIRMED, &key, Some(record)),
    }
  }
  if !left.is_empty() {
    Info!(
      "bibcite",
      "not_filled",
      s!(
        "{} entries whose label is not known at the first citation: {}",
        left.len(),
        left.join(",")
      )
    );
  }
  Ok(())
}

/// The record all heads of one key agree on, when one of them runs. Which of them TeX runs is not known here (1304.1996:
/// a second list in a version macro that prints nothing; a head in an environment that hides its body).
fn settled_record(same: &[Head]) -> Result<Option<Stored>> {
  if !same.iter().any(|head| head.runs) {
    return Ok(None);
  }
  let mut settled = None;
  for head in same {
    let Some(record) = record_of(head)? else {
      return Ok(None);
    };
    if settled.as_ref().is_some_and(|other| !agree(other, &record)) {
      return Ok(None);
    }
    settled = Some(record);
  }
  Ok(settled)
}

/// What a head's `\bibcite` records: its label as written, or `true` for its number.
fn record_of(head: &Head) -> Result<Option<Stored>> {
  let Some(label) = &head.label else {
    return Ok(Some(Stored::Bool(true)));
  };
  let label = active_as_in_document(label);
  // alpha.bst's `\etalchar` is defined in the `.bbl` alone: TeX's `\write` expanded it there, here it is not known
  if !typesettable(&label) {
    return Ok(None);
  }
  let written = written_outside_the_citation(label)?;
  Ok(
    written
      .filter(|written| typesettable(written.unlist_ref()))
      .map(Stored::Tokens),
  )
}

/// The label as its `\bibitem` writes it: without the meanings the citing command's group gives (`apa-uiuc.sty:255`
/// `\def\&{and}`; cs0402032, cs0502034). None where the label at the `\bibitem` is not known here.
fn written_outside_the_citation(label: Vec<Token>) -> Result<Option<Tokens>> {
  let Some(kept) = local_and_kept(&label)? else {
    return Ok(None);
  };
  bgroup();
  for cs in &kept {
    let_i(cs, &TOKEN_RELAX, Some(Scope::Local));
  }
  let written = expand_written_label(label);
  egroup()?;
  written.map(Some)
}

/// The group-local commands the label's expansion meets, when TeX leaves each as it stands at the `\bibitem`. None too
/// where the expansion reads a counter, which steps before the `\bibitem`.
fn local_and_kept(label: &[Token]) -> Result<Option<Vec<Token>>> {
  let mut kept = Vec::new();
  let mut met = HashSet::new();
  let mut left = unprotected(label);
  while let Some(cs) = left.pop() {
    if !met.insert(cs) {
      continue;
    }
    if reads_a_counter(&cs) {
      return Ok(None);
    }
    if meaning_is_group_local(&cs) {
      let expands = |m: &Stored| match m {
        Stored::Expandable(d) => !d.is_protected(),
        other => matches!(other, Stored::Conditional(_)),
      };
      // (outermost last; a single one: undefined at the `\bibitem`)
      if !with_stacked_meanings(&cs, |all| {
        all.len() > 1 && !all.last().is_some_and(|m| expands(m))
      }) {
        return Ok(None);
      }
      kept.push(cs);
    } else if lookup_expandable(&cs, Some(false))?.is_some()
      && !writes_itself(&cs)?
      && let Some((_, body)) = token_body(&cs)
    {
      left.extend(unprotected(&body));
    }
  }
  Ok(Some(kept))
}

/// Whether `cs` is a `\count` register, a primitive that prints a value or builds a name, or a counter command our
/// kernel has no token body for.
fn reads_a_counter(cs: &Token) -> bool {
  const READERS: &[&str] = &[
    "\\the",
    "\\number",
    "\\romannumeral",
    "\\csname",
    "\\value",
    "\\arabic",
    "\\roman",
    "\\Roman",
    "\\alph",
    "\\Alph",
    "\\fnsymbol",
    "\\lx@counter@arabic",
  ];
  READERS.iter().any(|reader| cs.defined_as(&T_CS!(*reader)))
    || lookup_register_definition(cs).is_some_and(|r| r.address.starts_with("\\count"))
}

/// Whether `cs` is a text command (`\i`, `\ss`), which `\write` leaves as it stands (latex.ltx:9865-9888), or an active
/// character, whose macro picks a glyph or a shorthand (babel's `~`; 1111.1102, cs0502034).
fn writes_itself(cs: &Token) -> Result<bool> {
  let dispatches =
    |t: &Token| x_equals(t, &T_CS!("\\@current@cmd")) || x_equals(t, &T_CS!("\\@changed@cmd"));
  Ok(
    cs.get_catcode() == Catcode::ACTIVE
      || text_command_dispatched_name(cs)?.is_some()
      || token_body(cs).is_some_and(|(_, body)| body.first().is_some_and(dispatches)),
  )
}

/// The commands of `tokens` no `\protect` stands before.
fn unprotected(tokens: &[Token]) -> Vec<Token> {
  let protect = T_CS!("\\protect");
  let is_protected = |i: usize| i > 0 && tokens[i - 1] == protect;
  let commands = tokens
    .iter()
    .enumerate()
    .filter(|(i, t)| t.get_catcode().is_active_or_cs() && **t != protect && !is_protected(*i));
  commands.map(|(_, t)| *t).collect()
}

/// A label's characters the document has made active (babel's `"`), as TeX reads them; the heads are read under the
/// standard catcodes.
fn active_as_in_document(label: &[Token]) -> Vec<Token> {
  let active = |t: Token| match t.get_catcode() {
    Catcode::OTHER | Catcode::LETTER => t
      .with_str(|s| s.chars().next())
      .filter(|c| lookup_catcode(*c) == Some(Catcode::ACTIVE))
      .map_or(t, |c| T_ACTIVE!(c)),
    _ => t,
  };
  label.iter().copied().map(active).collect()
}

/// Whether every command of a label means something where the citation stands.
fn typesettable(label: &[Token]) -> bool {
  label.iter().all(|t| {
    !t.get_catcode().is_active_or_cs()
      || (has_meaning(t) && !is_error_stub(t) && crate::tex::unfired_autoload_package(t).is_none())
  })
}

/// A real `\bibitem`, its label as written or none for a number, against its record.
pub(super) fn confirm(key: &str, written: Option<&Tokens>) {
  let entry = written.map_or(Stored::Bool(true), |label| Stored::Tokens(label.clone()));
  if !lookup_bool(FILLED) {
    assign_mapping(SEEN, key, Some(entry));
  } else if let Some(record) = lookup_mapping(UNCONFIRMED, key) {
    assign_mapping(UNCONFIRMED, key, None::<Stored>);
    check(key, &record, &entry);
  }
}

/// Warns where the entry's label is not the record's, as `\enddocument` does (latex.ltx:15268 `\@testdef`).
fn check(key: &str, record: &Stored, entry: &Stored) {
  if !agree(record, entry) {
    Warn!(
      "bibcite",
      "label",
      s!("The label of \\bibitem{{{key}}} is not the one its citations print")
    );
  }
}

fn agree(record: &Stored, other: &Stored) -> bool {
  match (record, other) {
    (Stored::Tokens(record), Stored::Tokens(other)) => label_text(record) == label_text(other),
    (Stored::Bool(_), Stored::Bool(_)) => true,
    _ => false,
  }
}

/// The records no `\bibitem` confirmed, when the document ends: heads TeX never ran.
pub(super) fn report_unconfirmed() {
  if lookup_bool(BIBITEM_OWN_RECORDS) {
    return;
  }
  let mut keys: Vec<String> = with_value(UNCONFIRMED, |records| match records {
    Some(Stored::HashStored(records)) => records.keys().map(|key| to_string(*key)).collect(),
    _ => Vec::new(),
  });
  keys.sort_unstable();
  for key in keys {
    assign_mapping(UNCONFIRMED, &key, None::<Stored>);
    Warn!(
      "bibcite",
      "no_entry",
      s!("\\bibitem{{{key}}} was read for the citations and is not in the document")
    );
  }
}

/// A label as text, the braces around all of it and the kind of its spaces aside.
fn label_text(label: &Tokens) -> String {
  let tokens = label.unlist_ref();
  let inner = match tokens.first() {
    Some(open) if open.group_step() == 1 && sect11::group_end(tokens, 0) == Some(tokens.len()) => {
      &tokens[1..tokens.len() - 1]
    },
    _ => tokens,
  };
  let text = Tokens::new(inner.to_vec()).untex();
  text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ======================================================================
// The writer's shape

/// Whether the `\bibitem` in force writes LaTeX's records and `\bibcite` reads them so: `\bibitem` the kernel's, the
/// class's refused one (`\lx@dropped@bibitem`) its dispatcher, `\@lbibitem` writing `{#2}{#1}`, `\@bibitem` a number.
/// PASJ's (pasj01.cls:1619-1645) and mnras_cite.sty:37's are not.
fn records_are_latex() -> bool {
  let one_of = |cs: &str, others: &[&str]| others.iter().any(|o| x_equals(&T_CS!(cs), &T_CS!(*o)));
  let dropped = T_CS!("\\lx@dropped@bibitem");
  !lookup_bool(BIBITEM_OWN_RECORDS)
    // (`\nofiles`: no record is written, and TeX prints "?")
    && one_of("\\if@filesw", &["\\iftrue"])
    // (a `\let` passes the lock; OmniBus's `\bibitem` wraps the kernel's)
    && with_meaning(&T_CS!("\\bibitem"), |m| {
      matches!(m, Some(Stored::Expandable(d)) if d.get_origin().is_latexml_owned())
    })
    && (!has_meaning(&dropped) || one_of("\\lx@dropped@bibitem", &["\\lx@latex@bibitem"]))
    // (hyperref's and babel's readers link the label, or end babel's safe characters in it)
    && one_of("\\bibcite", &["\\lx@kernel@bibcite", BIBCITE_LABEL_END_BIBCITE, "\\bbl@bibcite"])
    && writes_records("\\@lbibitem", 2, |key, value| {
      is_argument(key, "2") && is_argument(value, "1")
    })
    && writes_records("\\@bibitem", 1, |key, value| is_argument(key, "1") && is_a_number(value))
}

/// Whether the macro `cs` of `arguments` parameters writes a `\bibcite{key}{value}`, and each it writes is `shaped`.
fn writes_records(cs: &str, arguments: usize, shaped: impl Fn(&[Token], &[Token]) -> bool) -> bool {
  let Some((parameters, body)) = token_body(&T_CS!(cs)) else {
    return false;
  };
  let bibcite = T_CS!("\\bibcite");
  let mut writes = body
    .iter()
    .enumerate()
    .filter(|(_, t)| **t == bibcite)
    .peekable();
  parameters == arguments
    && writes.peek().is_some()
    && writes.all(|(i, _)| {
      group_at(&body, i + 1)
        .and_then(|(key, next)| Some((key, group_at(&body, next)?.0)))
        .is_some_and(|(key, value)| shaped(key, value))
    })
}

/// The parameter count and the token body of the macro `cs`.
fn token_body(cs: &Token) -> Option<(usize, Vec<Token>)> {
  let definition = lookup_definition(cs).ok().flatten()?;
  let parameters = definition.get_parameters().map_or(0, |p| p.get_num_args());
  match definition.get_expansion() {
    Some(ExpansionBody::Tokens(body)) if definition.is_expandable() => {
      Some((parameters, body.unlist_ref().to_vec()))
    },
    // (an empty body)
    None if definition.is_expandable() => Some((parameters, Vec::new())),
    _ => None,
  }
}

fn is_argument(tokens: &[Token], number: &str) -> bool {
  matches!(tokens, [t] if t.get_catcode() == Catcode::ARG && t.with_str(|s| s == number))
}

/// Whether `value` prints a counter: `\the\value{…}` (latex.ltx:17751), `\the\c@enumi` (kapproc.cls:1832),
/// `\arabic{…}`, or a macro of no arguments that does.
fn is_a_number(value: &[Token]) -> bool {
  let is = |t: &Token, cs: &str| t.defined_as(&T_CS!(cs));
  match value {
    [the, count, ..] if is(the, "\\the") || is(the, "\\number") => {
      is(count, "\\value")
        || with_meaning(
          count,
          |m| matches!(m, Some(Stored::Register(r)) if matches!(r.register_type, RegisterType::Number)),
        )
    },
    [arabic, ..] if is(arabic, "\\arabic") || is(arabic, "\\@arabic") => true,
    [cs] => token_body(cs)
      .is_some_and(|(parameters, body)| parameters == 0 && body.len() > 1 && is_a_number(&body)),
    _ => false,
  }
}

/// The group after any spaces at `start`: its contents, and the index past it.
fn group_at(tokens: &[Token], start: usize) -> Option<(&[Token], usize)> {
  let open = skip_spaces(tokens, start);
  if tokens.get(open)?.group_step() != 1 {
    return None;
  }
  let end = sect11::group_end(tokens, open)?;
  Some((&tokens[open + 1..end - 1], end))
}

fn skip_spaces(tokens: &[Token], mut at: usize) -> usize {
  while tokens
    .get(at)
    .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
  {
    at += 1;
  }
  at
}

// ======================================================================
// The heads of the entries

/// The environments whose body TeX reads as text, or not at all: no entry stands there.
const UNREAD: &[&str] = &[
  "comment",
  "verbatim",
  "verbatim*",
  "Verbatim",
  "lstlisting",
  "filecontents",
  "filecontents*",
];

/// `\bibitem[label]{key}` as the source has it.
struct Head {
  name:  String,
  label: Option<Vec<Token>>,
  /// whether TeX runs it, as far as the conditionals and the macros around it tell at the citation
  runs:  bool,
}

/// The entries' heads, read from the source as tokens, which leaves its comments out.
#[derive(Default)]
struct Heads {
  found:       Vec<Head>,
  in_document: bool,
  ended:       bool,
  /// the files read, each once
  files:       HashSet<String>,
  /// the environments comment.sty's `\excludecomment` or version.sty's `\excludeversion` drops
  excluded:    HashSet<String>,
  /// the open conditionals, each with whether its current branch runs, where a switch tells
  branches:    Vec<Option<bool>>,
}

impl Heads {
  /// Reads `text`, which stands in an argument its macro may drop when `dropped`.
  fn read(&mut self, text: String, dropped: bool) -> Result<()> {
    let tokens = mouth::tokenize(TeXString::assembled(text)).unlist();
    let mut drops: Vec<std::ops::Range<usize>> = Vec::new();
    let is_dropped = |drops: &[std::ops::Range<usize>], at: usize| {
      dropped || drops.iter().any(|drop| drop.contains(&at))
    };
    let mut at = 0;
    while at < tokens.len() && !self.ended {
      let token = tokens[at];
      at += 1;
      if token.get_catcode() != Catcode::CS {
        continue;
      }
      if let Some(kind) = lookup_conditional(&token) {
        at = self.conditional(&tokens, at, kind);
        continue;
      }
      // the names the source writes: what they mean where the entries stand is not known at the citation
      match token.with_str(str::to_string).as_str() {
        "\\begin" => {
          let name = environment_at(&tokens, at);
          if name == "document" {
            self.in_document = true;
            self.branches.clear();
          } else if UNREAD.contains(&name.as_str()) || self.excluded.contains(&name) {
            at = end_of_environment(&tokens, at, &name);
          }
        },
        "\\end" => self.ended = self.in_document && environment_at(&tokens, at) == "document",
        "\\excludecomment" | "\\excludeversion" => {
          self.excluded.insert(environment_at(&tokens, at));
        },
        "\\newif" => at += 1,
        "\\let" => at = past_let(&tokens, at),
        "\\endinput" => return Ok(()),
        "\\input" | "\\include" => {
          let name = file_name_at(&tokens, at)?;
          let options = FindFileOptions {
            search_paths_only: true,
            ..FindFileOptions::default()
          };
          if !name.is_empty()
            && let Some(path) = find_file(&name, Some(options))
          {
            self.read_file(path, is_dropped(&drops, at))?;
          }
        },
        "\\bibliography" if self.in_document => {
          if let Some((files, _)) = group_at(&tokens, at) {
            let files = Tokens::new(files.to_vec()).to_string();
            let jobname = Expand!(T_CS!("\\jobname")).to_string();
            if bibliography_source(&files, &jobname) == BibliographySource::Bbl
              && let Some(path) = FindFile!(&jobname, type => "bbl")
            {
              self.read_file(path, is_dropped(&drops, at))?;
            }
          }
        },
        "\\bibitem" if self.in_document => {
          if let Some((name, label)) = head_at(&tokens, at) {
            self.found.push(Head {
              name,
              label,
              runs: !is_dropped(&drops, at) && self.branches.iter().all(|runs| *runs == Some(true)),
            });
          }
        },
        _ if self.in_document => drops.extend(dropped_arguments(&token, &tokens, at)),
        _ => {},
      }
    }
    Ok(())
  }

  /// Follows a conditional's token, and gives where to read on: past what `\iffalse` skips.
  fn conditional(&mut self, tokens: &[Token], at: usize, kind: ConditionalType) -> usize {
    match kind {
      ConditionalType::If => {
        let token = tokens[at - 1];
        if token == T_CS!("\\iffalse") {
          if let Some((next, in_else)) = end_of_branch(tokens, at) {
            if in_else {
              self.branches.push(Some(true));
            }
            return next;
          }
        } else if x_equals(&token, &T_CS!("\\iftrue")) {
          self.branches.push(Some(true));
        } else if x_equals(&token, &T_CS!("\\iffalse")) {
          self.branches.push(Some(false));
        } else {
          self.branches.push(None);
        }
      },
      ConditionalType::Else => {
        if let Some(runs) = self.branches.last_mut() {
          *runs = runs.map(|runs| !runs);
        }
      },
      ConditionalType::Fi => {
        self.branches.pop();
      },
      _ => {},
    }
    at
  }

  fn read_file(&mut self, path: String, dropped: bool) -> Result<()> {
    if self.files.insert(path.clone())
      && let Some(text) = file_text(&path)
    {
      let open = self.branches.len();
      self.read(text, dropped)?;
      self.branches.truncate(open);
    }
    Ok(())
  }
}

/// The index past the branch open at `start`, as TeX skips it (tex.web §500), and whether its `\else` ends it.
fn end_of_branch(tokens: &[Token], start: usize) -> Option<(usize, bool)> {
  let mut level = 0;
  for (i, token) in tokens.iter().enumerate().skip(start) {
    match lookup_conditional(token) {
      Some(ConditionalType::If) => level += 1,
      Some(ConditionalType::Fi) if level > 0 => level -= 1,
      Some(ConditionalType::Fi) => return Some((i + 1, false)),
      Some(ConditionalType::Else) if level == 0 => return Some((i + 1, true)),
      _ => {},
    }
  }
  None
}

/// The index past the `\end{name}` after `start`, or past all tokens.
fn end_of_environment(tokens: &[Token], start: usize, name: &str) -> usize {
  let end = T_CS!("\\end");
  (start..tokens.len())
    .find(|i| tokens[*i] == end && environment_at(tokens, i + 1) == name)
    .map_or(tokens.len(), |i| i + 1)
}

/// The index past a `\let`'s two tokens, which run nothing (`\let\ifdraft\iffalse`; `@` is no letter here).
fn past_let(tokens: &[Token], start: usize) -> usize {
  let is_char = |t: &Token| matches!(t.get_catcode(), Catcode::LETTER | Catcode::OTHER);
  let mut at = skip_spaces(tokens, start) + 1;
  while tokens.get(at).is_some_and(is_char) {
    at += 1;
  }
  at = skip_spaces(tokens, at);
  if tokens.get(at) == Some(&T_OTHER!("=")) {
    at = skip_spaces(tokens, at + 1);
  }
  at + usize::from(
    tokens
      .get(at)
      .is_some_and(|t| t.get_catcode() == Catcode::CS),
  )
}

/// The braced arguments after the macro `cs` that its body does not use (`\newcommand\sv[1]{}`; 1304.1996's), or may
/// not (`\newcommand\full[1]{\iffull#1\fi}`).
fn dropped_arguments(cs: &Token, tokens: &[Token], start: usize) -> Vec<std::ops::Range<usize>> {
  let mut dropped = Vec::new();
  if group_at(tokens, start).is_none() {
    return dropped;
  }
  let Some((parameters, body)) = token_body(cs) else {
    return dropped;
  };
  let chooses = body.iter().any(|t| lookup_conditional(t).is_some());
  let mut at = start;
  for number in 1..=parameters {
    let Some((_, next)) = group_at(tokens, at) else {
      break;
    };
    let number = number.to_string();
    if chooses || !body.iter().any(|t| is_argument(&[*t], &number)) {
      dropped.push(at..next);
    }
    at = next;
  }
  dropped
}

/// The head after a `\bibitem`: `[label]`, delimited as `\@lbibitem[#1]#2` is, and `{key}`. A `#` is a macro's body.
fn head_at(tokens: &[Token], start: usize) -> Option<(String, Option<Vec<Token>>)> {
  let mut at = skip_spaces(tokens, start);
  let mut label = None;
  if *tokens.get(at)? == T_OTHER!("[") {
    let open = at + 1;
    let par = T_CS!("\\par");
    let mut level = 0;
    at = open;
    loop {
      let token = tokens.get(at)?;
      if *token == par {
        return None;
      }
      if level == 0 && *token == T_OTHER!("]") {
        break;
      }
      level += token.group_step();
      if level < 0 {
        return None;
      }
      at += 1;
    }
    label = Some(tokens[open..at].to_vec());
    at += 1;
  }
  let (key, _) = group_at(tokens, at)?;
  let is_parameter = |t: &Token| t.get_catcode() == Catcode::PARAM;
  if key.iter().any(is_parameter) || label.iter().flatten().any(is_parameter) {
    return None;
  }
  Some((Tokens::new(key.to_vec()).to_string(), label))
}

fn environment_at(tokens: &[Token], at: usize) -> String {
  group_at(tokens, at).map_or_else(String::new, |(name, _)| {
    Tokens::new(name.to_vec()).to_string()
  })
}

/// An `\input`'s file name, in braces or up to a space (tex.web §526); empty for one a macro gives, but `\jobname`.
fn file_name_at(tokens: &[Token], at: usize) -> Result<String> {
  let name = match group_at(tokens, at) {
    Some((name, _)) => name,
    None => {
      let start = skip_spaces(tokens, at);
      let rest = &tokens[start..];
      let is_name = |t: &Token| !matches!(t.get_catcode(), Catcode::SPACE | Catcode::CS);
      &rest[..rest.iter().position(|t| !is_name(t)).unwrap_or(rest.len())]
    },
  };
  let mut text = String::new();
  for token in name {
    if *token == T_CS!("\\jobname") {
      text.push_str(&Expand!(*token).to_string());
    } else if token.get_catcode() == Catcode::CS {
      return Ok(String::new());
    } else {
      token.with_str(|s| text.push_str(s));
    }
  }
  Ok(text.trim().to_string())
}

/// The text of the document's main file, or of its `literal:` source.
fn main_source_text() -> Option<String> {
  let source = lookup_string("SOURCEFILE");
  if source.is_empty() {
    return content_files()
      .iter()
      .find_map(|file| file.strip_prefix("literal:").map(str::to_string));
  }
  file_text(&source)
}

fn file_text(path: &str) -> Option<String> {
  vfs_read(path).or_else(|| {
    // (a file a confined conversion may read, OXIDIZED_DESIGN_DIVERGENCES #1183, and a regular one: a FIFO would block)
    let readable = pathname::read_allowed(path) && std::path::Path::new(path).is_file();
    let bytes = readable.then(|| std::fs::read(path).ok()).flatten()?;
    Some(mouth::decode_input_bytes(&bytes))
  })
}
