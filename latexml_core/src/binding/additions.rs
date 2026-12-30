//! The names LaTeXML adds: made by its own code (the kernel pool, a class's binding) where neither the LaTeX format nor
//! the document's class defines them. In TeX such a name is free, so it yields to the document's own definition and
//! `\@ifundefined` finds it undefined (OXIDIZED_DESIGN_DIVERGENCES #1571).
use std::{cell::RefCell, path::Path, sync::LazyLock};

use memchr::{memchr, memchr2, memchr3, memmem};
use regex::bytes::Regex;
use rustc_hash::FxHashSet as HashSet;

use crate::{
  binding::{content::*, virtual_files::vfs_read},
  definition::origin::{DefinitionOrigin, current_origin},
  state::*,
  token::Token,
  util::pathname,
};

/// The additions that do not yield, also as an environment, each with its reason: the document's own definition prints
/// what ours says, drops it, or stores it for a printer of the document's that we refuse (`\\maketitle`, a heading).
const KEPT: &[(&str, &str)] = &[
  (
    "abstract",
    "a class without one (book) leaves a paper's `\\abstract#1` to store for its own `\\maketitle` or `\\chapter`, which we refuse; ours is the abstract element (0709.2138, 2508.21620)",
  ),
  (
    "keywords",
    "templates have authors paste a `\\keywords` that sets a paragraph; ours is the keywords element (1301.2734, 1112.1489)",
  ),
  (
    "url",
    "BibTeX styles write `\\providecommand{\\url}[1]{\\texttt{#1}}`; ours is the link (1708.03812, 1606.03774)",
  ),
  (
    "href",
    "the same styles write `\\providecommand{\\href}[2]{#2}`, which drops the address (1810.03586, 2509.15427)",
  ),
  (
    "orcid",
    "templates write `\\newcommand{\\orcid}[1]{}`, which drops an author's identifier (2507.12116)",
  ),
];

/// Is `cs` one of `KEPT`, or a half of that environment?
pub fn is_kept(cs: &Token) -> bool {
  let name = cs.with_cs_name(|name| name.trim_start_matches('\\').to_string());
  declared_as(&name)
    .iter()
    .any(|name| KEPT.iter().any(|(kept, _)| kept == name))
}

/// Is `cs` a name only LaTeXML defines, by its present meaning ([`addition_layer`])? Of plain TeX's names, those LaTeX
/// lacks (`\headline`, `\tabs`, `\tenrm`; not `\d`, `\matrix`). Of the pool's and the class binding's, those the class's
/// files do not name and the document's packages do not define; none of these while a class loads or where its file is not
/// found. While a paper's class loads, a plain name its base class defines is no addition either (article's `\bf`).
pub fn is_addition(cs: &Token) -> bool {
  let Some(layer) = addition_layer(cs) else {
    return false;
  };
  if is_kept(cs) {
    return false;
  }
  let name = cs.with_cs_name(|name| name.trim_start_matches('\\').to_string());
  // (LaTeX has the plain name too, its definition refused by our lock when the dump was made: `\TeX`)
  if layer == DefinitionOrigin::Plain && is_format_name(&T_CS!(s!("\\lx@dropped@{name}"))) {
    return false;
  }
  let has = if layer == DefinitionOrigin::Plain {
    tex_has(&name, mentions_unread, defines_unread)
  } else {
    tex_has(&name, mentions, defines)
  };
  match has {
    Some(has) if has || !class_loading() => !has,
    _ => layer == DefinitionOrigin::Plain,
  }
}

/// May a copy take `cs`, whose meaning is LaTeXML's ([`tex_defines`]; also one of `KEPT`, whose reason is no copy's)?
pub fn free_to_copy(cs: &Token) -> bool { addition_layer(cs).is_some() && !tex_defines(cs) }

/// Does `cs` yield to the definition made now, an addition ([`is_addition`]) and the document's or its author's own
/// file's definition? A plain TeX name yields to every one's, as in Perl (`isDefinableLaTeX`).
pub fn addition_yields(cs: &Token) -> bool {
  let Some(layer) = addition_layer(cs) else {
    return false;
  };
  let writer = match current_origin() {
    DefinitionOrigin::Document => true,
    DefinitionOrigin::File => layer == DefinitionOrigin::Plain || reading_author_file(),
    _ => layer == DefinitionOrigin::Plain,
  };
  writer && is_addition(cs)
}

/// Does TeX find `cs`, whose meaning is LaTeXML's, defined: by the LaTeX format, by the document's class or its packages?
/// Only where one of their files defines it at its top level: a name that may be free after all is no Error (acmart's ifthen
/// has `\let\AND\and` in a macro). Nor is the format's own that the class frees (ltxgrid's `\let\onecolumn\@undefined`).
pub fn tex_defines(cs: &Token) -> bool {
  let name = cs.with_cs_name(|name| name.trim_start_matches('\\').to_string());
  match addition_layer(cs) {
    Some(layer) => {
      (layer == DefinitionOrigin::Plain && is_format_name(&T_CS!(s!("\\lx@dropped@{name}"))))
        || tex_has(&name, surely_defines, surely_defines) == Some(true)
    },
    None => is_format_name(cs) && tex_has(&name, surely_frees, surely_frees) != Some(true),
  }
}

/// The code TeX has read for a document of `class`: the class's files (`None` where the class's is not found) and those
/// of the packages the document asked for, of which the first `asked` are among them. Each is read here once, when a
/// question gets to it.
#[derive(Default)]
struct CodeRead {
  class:    String,
  files:    Option<Files>,
  asked:    usize,
  packages: Files,
  seen:     HashSet<String>,
}

/// The code of files, and the paths of those not read yet, each with whether TeX always reads it ([`Code::always`]).
#[derive(Default)]
struct Files {
  read:     Vec<Code>,
  /// how many of them have the files they read among the others
  followed: usize,
  waiting:  Vec<(String, bool)>,
}

/// A file's code.
struct Code {
  path:   String,
  text:   Vec<u8>,
  /// read whatever the options, not in a conditional nor as one of several beside the class's ([`files_beside`])
  always: bool,
  /// our engine has read the file itself
  raw:    bool,
}

thread_local! {
  static CODE_READ: RefCell<Option<CodeRead>> = const { RefCell::new(None) };
  static ASKED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
  /// the classes a paper's class has loaded so far
  static BASES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Forget the code read: a new conversion has another class, or another copy of it, and other packages.
pub fn reset_code_read() {
  CODE_READ.with(|read| *read.borrow_mut() = None);
  ASKED.with(|asked| asked.borrow_mut().clear());
  BASES.with(|bases| bases.borrow_mut().clear());
}

/// The load of the class `name` is over: a class file's `\LoadClass`, while that file's own load goes on, or the
/// document's class, whose files name the bases it has (`CodeRead::files`).
pub fn note_base_class(name: &str) {
  BASES.with(|bases| {
    let mut bases = bases.borrow_mut();
    if !class_loading() {
      bases.clear();
      CODE_READ.with(|read| {
        read.borrow_mut().take_if(|read| read.class.is_empty());
      });
    } else if current_origin() == DefinitionOrigin::File {
      bases.push(s!("{name}.cls"));
    }
  });
}

/// The document's load of the package `file` is over: what the real file defines is no addition any more, also where the
/// kernel or the class's binding had it first (`\mathscr`; elsarticle's hyperref).
pub fn note_package_asked(file: &str) {
  if class_loading() || current_origin() == DefinitionOrigin::Borrowed {
    return;
  }
  ASKED.with(|asked| {
    let mut asked = asked.borrow_mut();
    if !asked.iter().any(|known| known == file) {
      asked.push(file.to_string());
    }
  });
}

/// A question of a file's code and a name.
type Ask = fn(&Code, &memmem::Finder) -> bool;

/// Is `of_class` true of a file of the document's class, or `of_package` of one of the packages the document asked for, and a
/// name of `name` ([`declared_as`])? `None` where there is no class or its file is not found. While a paper's class loads, the
/// question is of the classes it has loaded, as `of_package` asks it.
fn tex_has(name: &str, of_class: Ask, of_package: Ask) -> Option<bool> {
  let loading = class_loading();
  let class = if loading {
    String::new()
  } else {
    lookup_string("lx@document@class")
  };
  if class.is_empty() && !(loading && BASES.with(|bases| !bases.borrow().is_empty())) {
    return None;
  }
  CODE_READ.with(|read| {
    let mut read = read.borrow_mut();
    if read.as_ref().is_none_or(|read| read.class != class) {
      let mut new = CodeRead::default();
      new.files = if loading {
        Some(Files::default())
      } else {
        pathname_of(&s!("{class}.cls")).map(|path| {
          new.seen.insert(path.clone());
          Files {
            waiting: vec![(path, true)],
            ..Files::default()
          }
        })
      };
      new.class = class;
      *read = Some(new);
    }
    let CodeRead {
      files, asked, packages, seen, ..
    } = read.as_mut()?;
    let names = declared_as(name);
    let names: Vec<memmem::Finder> = names.iter().map(memmem::Finder::new).collect();
    let has = |code: &Code, ask: Ask| names.iter().any(|name| ask(code, name));
    if files.as_mut()?.any(seen, |code| has(code, of_class)) {
      return Some(true);
    }
    (if loading { &BASES } else { &ASKED }).with(|all| {
      let all = all.borrow();
      // (a file only the author has is the document's own: its definitions are)
      let new = all[*asked..]
        .iter()
        .filter_map(|file| pathname::kpsewhich(&[file.as_str()]));
      packages.waiting.extend(
        new
          .filter(|path| seen.insert(path.clone()))
          .map(|path| (path, true)),
      );
      *asked = all.len();
    });
    Some(packages.any(seen, |code| has(code, of_package)))
  })
}

impl Files {
  /// Does the code of one of these files, or of a file they read, `have` it? Reads on until one does.
  fn any(&mut self, seen: &mut HashSet<String>, have: impl Fn(&Code) -> bool) -> bool {
    if self.read.iter().any(&have) {
      return true;
    }
    loop {
      if let Some((path, always)) = self.waiting.pop() {
        if let Some(text) = source_code(&path) {
          let raw = read_raw_already(&path);
          let code = Code { path, text, always, raw };
          let has = have(&code);
          self.read.push(code);
          if has {
            return true;
          }
        }
      } else if let Some(code) = self.read.get(self.followed) {
        self.followed += 1;
        let found = files_read(&code.text)
          .into_iter()
          .map(|(path, runs)| (path, code.always && runs));
        let beside = files_beside(&code.path, &code.text)
          .into_iter()
          .map(|path| (path, false));
        self.waiting.extend(
          found
            .chain(beside)
            .filter(|(path, _)| seen.insert(path.clone())),
        );
      } else {
        return false;
      }
    }
  }
}

/// `name` and what declares it: an environment its two halves and our `\begin{name}`, a counter `\c@name`, `\thename`,
/// a `\newif\ifname` or a `\newboolean{name}` its two setters, and what a name made from it carries after its last `@`
/// (`\AC@cnt@lemma`).
fn declared_as(name: &str) -> Vec<String> {
  let mut names = vec![name.to_string()];
  if let Some((_, stem)) = name.rsplit_once('@') {
    names.push(stem.to_string());
  }
  for prefix in ["begin{", "end{", "end", "theH", "the", "if"] {
    if let Some(declared) = name.strip_prefix(prefix) {
      names.push(declared.trim_end_matches('}').to_string());
    }
  }
  for setter in ["true", "false"] {
    if let Some(stem) = name.strip_suffix(setter) {
      names.extend([s!("if{stem}"), stem.to_string()]);
    }
  }
  names.retain(|name| !name.is_empty());
  names
}

/// Where the TeX code `code` has `name` as `\name`, `{name` or `\csname name`.
fn places<'a>(code: &'a [u8], name: &'a memmem::Finder) -> impl Iterator<Item = usize> + 'a {
  name.find_iter(code).filter(|&at| {
    let before = code[..at].trim_ascii_end();
    let after = &code[at + name.needle().len()..];
    !after.first().is_some_and(|c| in_a_name(*c))
      && (code[..at].ends_with(b"\\")
        || before.ends_with(b"{") && after.first() != Some(&b'*')
        || before.ends_with(b"csname") && after.trim_ascii_start().starts_with(b"\\endcsname"))
  })
}

/// Is `c` part of a control word in a class's or a package's code?
fn in_a_name(c: u8) -> bool { c.is_ascii_alphabetic() || c == b'@' }

/// Does `code` name `name`? That keeps the name from being an addition; it proves no definition ([`surely_defines`]).
fn mentions(code: &Code, name: &memmem::Finder) -> bool {
  places(&code.text, name).next().is_some()
}

/// Does `code` define `name` ([`definitions`])?
fn defines(code: &Code, name: &memmem::Finder) -> bool {
  definitions(&code.text, name).any(|(_, frees)| !frees)
}

/// The same questions of a plain TeX name, which yields to every file: one our engine has read has made its definitions,
/// and what else it says of the name (a use, a definition in a macro or for `\begin{document}`) leaves it free.
fn mentions_unread(code: &Code, name: &memmem::Finder) -> bool { !code.raw && mentions(code, name) }

fn defines_unread(code: &Code, name: &memmem::Finder) -> bool { !code.raw && defines(code, name) }

/// Does `code` define `name` where TeX surely reads the definition?
fn surely_defines(code: &Code, name: &memmem::Finder) -> bool { surely(code, name, false) }

/// Does `code` free `name` where TeX surely reads it?
fn surely_frees(code: &Code, name: &memmem::Finder) -> bool { surely(code, name, true) }

fn surely(code: &Code, name: &memmem::Finder, frees: bool) -> bool {
  code.always
    && definitions(&code.text, name).any(|(at, does)| {
      let mut structure = Structure::new(&code.text);
      while structure.seek().is_some_and(|next| next < at) {
        structure.step();
      }
      does == frees && structure.open.is_empty() && !structure.at_a_name()
    })
}

/// Where `code` defines `name`: `\def\name`, `\newcommand*{\name}`, `\expandafter\let\csname name`, or, by its bare name,
/// `\newcounter{name}`, `\newboolean{name}`, `\newenvironment{name}`, `\@namedef{name}` (no `\DeclareOption{name}`);
/// and whether that leaves it free, as `\let\name\relax` does.
fn definitions<'a>(
  code: &'a [u8],
  name: &'a memmem::Finder,
) -> impl Iterator<Item = (usize, bool)> + 'a {
  static DEFINER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
      r"(?-u)\\(?:[a-zA-Z@]*def|@?[dD]efine[a-zA-Z@]*|let|(?:[nN]ew|[rR]enew|[pP]rovide|Declare)[a-zA-Z@]*)",
      r"\s*\*?\s*\{?\s*(?:\\csname\s*|\\)$",
      r"|\\(?:[a-zA-Z@]*(?:namedef|[eE]nvironment)|newcounter|newboolean|newtheorem)\s*\*?\s*\{\s*$"
    ))
    .expect("a valid pattern")
  });
  static FREE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?-u)^(?:\s*\\endcsname)?\s*=?\s*\\(?:relax|@?undefined)(?:[^a-zA-Z@]|$)")
      .expect("a valid pattern")
  });
  places(code, name).filter_map(|at| {
    let from = at.saturating_sub(60);
    let definer = DEFINER.find(&code[from..at])?;
    Some((
      from + definer.start(),
      FREE.is_match(&code[at + name.needle().len()..]),
    ))
  })
}

/// The path of `file`: the paper's own copy, or the installed one. Our own question: a refusal is not reported.
fn pathname_of(file: &str) -> Option<String> {
  pathname::unreported(|| papers_own_copy(file).or_else(|| pathname::kpsewhich(&[file])))
}

/// The code of the file at `path` TeX reads, its `%` comments dropped: a regular file the conversion may read, no longer
/// than TeX code is.
fn source_code(path: &str) -> Option<Vec<u8>> {
  const LONGEST: u64 = 1 << 22;
  let text = vfs_read(path).map(String::into_bytes).or_else(|| {
    let readable = pathname::read_allowed(path)
      && std::fs::metadata(path).is_ok_and(|file| file.is_file() && file.len() <= LONGEST);
    readable.then(|| std::fs::read(path).ok()).flatten()
  })?;
  let (mut code, mut rest) = (Vec::with_capacity(text.len()), text.as_slice());
  while let Some(at) = memchr(b'%', rest) {
    code.extend_from_slice(&rest[..at]);
    let escapes = rest[..at].iter().rev().take_while(|c| **c == b'\\').count();
    let to = if escapes % 2 == 1 {
      code.push(b'%');
      at + 1
    } else {
      memchr2(b'\n', b'\r', &rest[at..]).map_or(rest.len(), |end| at + end)
    };
    rest = &rest[to..];
  }
  code.extend_from_slice(rest);
  cut_at_endinput(&mut code);
  Some(code)
}

/// `code` without what follows the line of its first `\endinput` outside groups and conditionals.
fn cut_at_endinput(code: &mut Vec<u8>) {
  const END: &[u8] = b"\\endinput";
  // (most files have no code after one)
  if !memmem::find_iter(code, END).any(|end| !code[end + END.len()..].trim_ascii().is_empty()) {
    return;
  }
  let mut structure = Structure::new(code);
  while let Some(at) = structure.seek() {
    if structure.step() == &END[1..] && structure.open.is_empty() {
      let line = memchr2(b'\n', b'\r', &code[at..]).map_or(code.len(), |length| at + length);
      code.truncate(line);
      return;
    }
  }
}

/// The files beside the one at `path` of the kinds its `code` reads by a computed name (`size10.clo`, `aps.rtx`).
fn files_beside(path: &str, code: &[u8]) -> Vec<String> {
  let mut files = Vec::new();
  // (revtex names the kind apart: `\def\substyle@ext{rtx}`)
  for (written, kind) in [(".clo", ".clo"), ("rtx", ".rtx")] {
    if memmem::find(code, written.as_bytes()).is_some()
      && let Some(beside) = Path::new(path).parent()
      && let Ok(entries) = std::fs::read_dir(beside)
    {
      let names = entries
        .flatten()
        .map(|entry| entry.path().to_string_lossy().into_owned());
      files.extend(names.filter(|name| name.ends_with(kind)));
    }
  }
  files.sort();
  files
}

/// A group or a conditional open in a file's code.
enum Open<'a> {
  /// a brace, with the two commands before it: `\def\name{`, `\DeclareOption{name}{`
  Group(&'a [u8], &'a [u8]),
  Conditional,
}

impl Open<'_> {
  /// May the code in it not run: a conditional's branch, an option's code, a macro's body? A hook's runs (revtex4-2.cls:7604
  /// `\appdef\rtx@require@packages{…}`).
  fn may_not_run(&self) -> bool {
    static BRANCH: LazyLock<Regex> = LazyLock::new(|| {
      Regex::new(r"(?-u)^(?:[a-zA-Z@]*@|Input)?(?i:if)|^Declare[a-zA-Z@]*(?:Option|Keys)")
        .expect("a valid pattern")
    });
    static DEFINER: LazyLock<Regex> = LazyLock::new(|| {
      Regex::new(r"(?-u)^(?:[egx]?def|(?:re)?new(?:command|environment)|providecommand|DeclareRobustCommand|define@key)$")
        .expect("a valid pattern")
    });
    match self {
      Open::Conditional => true,
      Open::Group(before, command) => {
        BRANCH.is_match(command) || DEFINER.is_match(before) || DEFINER.is_match(command)
      },
    }
  }
}

/// The groups and the conditionals open at a place of a file's code, found by stepping over its braces and commands.
struct Structure<'a> {
  code:    &'a [u8],
  at:      usize,
  open:    Vec<Open<'a>>,
  /// the last two commands
  before:  &'a [u8],
  command: &'a [u8],
  /// how many of the commands right after `end`, where the last step ended, are names: `\def\ifname`, `\let\ifname=\iftrue`
  names:   u8,
  end:     usize,
}

impl<'a> Structure<'a> {
  fn new(code: &'a [u8]) -> Self {
    Structure {
      code,
      at: 0,
      open: Vec::new(),
      before: b"",
      command: b"",
      names: 0,
      end: 0,
    }
  }

  /// Go to the next brace or command.
  fn seek(&mut self) -> Option<usize> {
    self.at += memchr3(b'\\', b'{', b'}', &self.code[self.at..])?;
    Some(self.at)
  }

  /// Does the code here run whatever the options?
  fn runs(&self) -> bool { !self.open.iter().any(Open::may_not_run) }

  /// Is the command here the name another defines? (`\def\a@def{…}` defines `\a@def`)
  fn at_a_name(&self) -> bool {
    self.names > 0
      && self.code[self.at] == b'\\'
      && self.code[self.end..self.at]
        .iter()
        .all(|c| *c == b'=' || c.is_ascii_whitespace())
  }

  /// Step over the brace or the command here; the command's name, where it is no other's argument.
  fn step(&mut self) -> &'a [u8] {
    let here = self.code[self.at];
    let named = self.at_a_name();
    self.names = if named { self.names - 1 } else { 0 };
    self.at += 1;
    self.end = self.at;
    match here {
      b'{' => {
        self.open.push(Open::Group(self.before, self.command));
        (self.before, self.command) = (b"", b"");
        b""
      },
      b'}' => {
        while let Some(closed) = self.open.pop() {
          if let Open::Group(before, command) = closed {
            (self.before, self.command) = (before, command);
            break;
          }
        }
        b""
      },
      _ => {
        let rest = &self.code[self.at..];
        let letters = rest.iter().take_while(|c| in_a_name(**c)).count();
        let (word, rest) = rest.split_at(letters.max(1).min(rest.len()));
        self.at += word.len();
        self.end = self.at;
        (self.before, self.command) = (self.command, word);
        if named {
          return b"";
        }
        match word {
          b"let" => self.names = 2,
          b"newif" | b"def" | b"edef" | b"gdef" | b"xdef" => self.names = 1,
          b"fi" if matches!(self.open.last(), Some(Open::Conditional)) => {
            self.open.pop();
          },
          // (`\ifthenelse{…}{…}{…}` has its branches in braces)
          _ if word.starts_with(b"if") && !rest.trim_ascii_start().starts_with(b"{") => {
            self.open.push(Open::Conditional);
          },
          _ => {},
        }
        word
      },
    }
  }
}

/// Where `code` names the files it reads, in order, each with the extension of its kind and the names: `\LoadClass{article}`,
/// `\RequirePackage[…]{a,b}`, `\input size10.clo` (not a computed name).
fn reads(code: &[u8]) -> Vec<(usize, &'static str, String)> {
  const READERS: [(&str, &str); 7] = [
    ("\\LoadClass", ".cls"),
    ("\\RequirePackage", ".sty"),
    ("\\usepackage", ".sty"),
    ("\\input", ""),
    ("\\@input", ""),
    ("\\@@input", ""),
    ("\\InputIfFileExists", ""),
  ];
  static LOADED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?-u)^(?:WithOptions)?\s*(?:\[[^\]]*\]\s*)?\{([^{}\\#]*)\}")
      .expect("a valid pattern")
  });
  static INPUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?-u)^(?:\s*\{([^{}\\#]*)\}|\s+([^\s{}\\#]+))").expect("a valid pattern")
  });
  let mut found = Vec::new();
  for (reader, ext) in READERS {
    let names = if ext.is_empty() { &INPUT } else { &LOADED };
    // (a literal is searched for many bytes at a time)
    for at in memmem::find_iter(code, reader) {
      let read = names.captures(&code[at + reader.len()..]);
      if let Some(names) = read.and_then(|names| names.iter().skip(1).flatten().next()) {
        found.push((
          at,
          ext,
          String::from_utf8_lossy(names.as_bytes()).into_owned(),
        ));
      }
    }
  }
  found.sort_unstable();
  found
}

/// The paths of the files `code` reads ([`reads`]): a base class, and an `\input` or a package where it runs whatever the
/// options ([`Open::may_not_run`]: IEEEtran.cls:474's newtxmath does not) or where that package is loaded here; each with
/// whether TeX surely reads it.
fn files_read(code: &[u8]) -> Vec<(String, bool)> {
  let mut files = Vec::new();
  let mut structure = Structure::new(code);
  for (start, ext, names) in reads(code) {
    while structure.seek().is_some_and(|at| at < start) {
      structure.step();
    }
    let runs = structure.runs();
    for name in names.split(',') {
      let file = s!("{}{ext}", name.trim());
      if (runs || ext == ".cls" || (ext == ".sty" && load_recorded(&file)))
        && let Some(path) = pathname_of(&file)
      {
        files.push((path, runs));
      }
    }
  }
  files
}

#[cfg(all(test, unix))]
mod tests {
  use super::*;
  use crate::util::pathname::{InputConfinement, confine};

  /// The names of the files read for a class `code` in `folder`, whose `%` is that folder.
  fn read_from(folder: &Path, code: &str) -> Vec<String> {
    let class = folder.join("class").to_string_lossy().into_owned();
    std::fs::write(&class, code.replace('%', &folder.to_string_lossy())).unwrap();
    let mut files = Files {
      waiting: vec![(class, true)],
      ..Files::default()
    };
    assert!(!files.any(&mut HashSet::default(), |_| false));
    files
      .read
      .iter()
      .map(|code| {
        String::from_utf8_lossy(&code.text)
          .split_whitespace()
          .next()
          .unwrap()
          .to_string()
      })
      .collect()
  }

  /// A definition is TeX's surely where the file's top level makes it: not in an option's code, a conditional, a macro's body
  /// or argument (amsart.cls:982 `\@tempa{…\newdimen\mathindent…}`), nor a `\let` to nothing.
  #[test]
  fn a_mention_is_no_definition() {
    for (text, has) in [
      (r"\newcommand{\X}[1]{a}", [true, true, true, false]),
      (r"\long\def \X#1{a}", [true, true, true, false]),
      (r"\expandafter\let\csname X\endcsname\a", [
        true, true, true, false,
      ]),
      (r"\newif\ifa \newcounter{X}", [true, true, true, false]),
      (r"\DeclareOption{a}{\def\X{b}}", [true, true, false, false]),
      (r"\ifa\def\X{b}\fi", [true, true, false, false]),
      (r"\newcommand*{\a}{\let\X\b}", [true, true, false, false]),
      (r"\@tempa{\newdimen\X}", [true, true, false, false]),
      (r"\let\X=\relax", [true, false, false, true]),
      (r"\global\let\X\@undefined \a", [true, false, false, true]),
      (r"\let\a\@undefined \X", [true, false, false, false]),
      (r"\DeclareOption{X}{}", [true, false, false, false]),
      (r"\a{\X}", [true, false, false, false]),
      (r"\def\a@def{\X}", [true, true, false, false]),
      (r"\newenvironment{X*}{}{}", [false; 4]),
      (r"\def\Xa{}\csname X+\endcsname X \X@", [false; 4]),
    ] {
      let code = Code {
        path:   String::new(),
        text:   text.as_bytes().to_vec(),
        always: true,
        raw:    false,
      };
      let name = memmem::Finder::new("X");
      let asks: [Ask; 4] = [mentions, defines, surely_defines, surely_frees];
      assert_eq!(asks.map(|ask| ask(&code, &name)), has, "{text}");
    }
  }

  /// Only a regular file of a TeX file's size, which the conversion may read, is opened for a question of ours, and none
  /// after an `\endinput` or in code that may not run; a refusal is no message (a FIFO opened would hang the test).
  #[test]
  fn a_question_opens_only_files_tex_could_have_read() {
    let base = std::env::temp_dir().join(format!("lx_additions_{}", std::process::id()));
    let folder = base.join("paper");
    std::fs::create_dir_all(folder.join("dir.tex")).unwrap();
    let made = std::process::Command::new("mkfifo")
      .arg(folder.join("pipe.tex"))
      .status();
    assert!(made.is_ok_and(|status| status.success()), "mkfifo");
    for (name, text) in [
      ("in.tex", "INSIDE"),
      ("late.tex", "LATE"),
      ("../outside.tex", "OUTSIDE"),
    ] {
      std::fs::write(folder.join(name), text).unwrap();
    }
    let long = std::fs::File::create(folder.join("long.tex")).unwrap();
    long.set_len(1 << 40).unwrap();
    std::os::unix::fs::symlink("../outside.tex", folder.join("link.tex")).unwrap();
    std::os::unix::fs::symlink("nowhere.tex", folder.join("dangling.tex")).unwrap();
    let inputs = "CLASS\n\\input{%/pipe.tex}\\input{/dev/zero}\\input{%/dir.tex}\\input{%/long.tex}\
      \\input{%/dangling.tex}\\input{|sleep 100}\\input{%/in.tex}";
    assert_eq!(read_from(&folder, inputs), ["CLASS", "INSIDE"]);
    {
      let _confined = confine(InputConfinement {
        source: Some(folder.to_string_lossy().into_owned()),
        ..InputConfinement::default()
      });
      let before = crate::common::error::get_status_code();
      let outside =
        "CLASS\n\\input{%/link.tex}\\input{%/../outside.tex}\\input{/etc/passwd}\\input{%/in.tex}";
      assert_eq!(read_from(&folder, outside), ["CLASS", "INSIDE"]);
      assert_eq!(
        crate::common::error::get_status_code(),
        before,
        "nothing is reported"
      );
    }
    for (code, late) in [
      ("\\endinput\\relax\n\\input{%/late.tex}", false),
      ("\\ifx\\a\\b\\endinput\\fi\n\\input{%/late.tex}", true),
      ("\\ifx\\a\\b\n\\endinput\n\\input{%/late.tex}", false),
      ("\\def\\a{\\endinput}\n\\input{%/late.tex}", true),
      (
        "\\newif\\ifa \\let\\ifb\\iftrue \\ifthenelse{x}{y}{z}\n\\input{%/late.tex}",
        true,
      ),
      (
        "\\DeclareOption{a}{\\let\\b=Y}\\let\\ifc\\iftrue\n\\input{%/late.tex}",
        true,
      ),
      ("\\let\\a=1 \\ifb\\input{%/late.tex}\\fi", false),
      ("\\ifa\\input{%/late.tex}\\fi", false),
      ("\\DeclareOption{a}{\\input{%/late.tex}}", false),
      ("\\@ifundefined{a}{}{\\input{%/late.tex}}", false),
      ("\\newcommand{\\a}[1]{\\input{%/late.tex}}", false),
      ("\\appdef\\a@b{\\input{%/late.tex}}", true),
      ("{\\input{%/late.tex}}", true),
    ] {
      let read = read_from(&folder, &format!("CLASS\n{code}"));
      assert_eq!(read.iter().any(|name| name == "LATE"), late, "{code}");
    }
    std::fs::remove_dir_all(&base).unwrap();
  }
}
