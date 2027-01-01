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
/// files do not name and the document's packages do not define; none of these while a class loads, where its file is not
/// found or where a base class of it is not known (`\LoadClass{#1}`, ctexart.cls). While a paper's class loads, a plain name its base class defines is no addition either (article's `\bf`).
pub fn is_addition(cs: &Token) -> bool {
  let Some(layer) = addition_layer(cs) else {
    return false;
  };
  if is_kept(cs) {
    return false;
  }
  let name = cs.with_cs_name(|name| name.trim_start_matches('\\').to_string());
  // (a file's load record, which a binding writes where TeX's `\ProvidesPackage` does: a `.bbl` asks
  // `\@ifundefined{ver@biblatex.sty}`, 2205.04544)
  if name.starts_with("ver@") || name.starts_with("opt@") {
    return false;
  }
  // (LaTeX has the plain name too, its definition refused by our lock when the dump was made: `\TeX`)
  if layer == DefinitionOrigin::Plain && is_format_name(&T_CS!(s!("\\lx@dropped@{name}"))) {
    return false;
  }
  let has = if layer == DefinitionOrigin::Plain {
    tex_has(&name, [mentions_unread, defines_unread, defines_now])
  } else {
    tex_has(&name, [mentions, defines, defines_now])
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
        || tex_has(&name, [surely_defines; 3]) == Some(true)
    },
    None => is_format_name(cs) && tex_has(&name, [surely_frees; 3]) != Some(true),
  }
}

/// The code TeX has read for a document of `class`: the class's files (`None` where the class's is not found) and the
/// others asked for, by the document (`ASKED`) and while the class loaded (`READ_FOR_CLASS`). Each is read here once,
/// when a question gets to it.
#[derive(Default)]
struct CodeRead {
  class:          String,
  files:          Option<Files>,
  packages:       Files,
  seen:           HashSet<String>,
  read_for_class: Files,
  /// the paths of `read_for_class`, which the document may ask for too
  seen_for_class: HashSet<String>,
}

/// The code of files, and the paths of those not read yet, each with whether TeX always reads it ([`Code::always`]).
#[derive(Default)]
struct Files {
  read:     Vec<Code>,
  /// how many of them have the files they read among the others
  followed: usize,
  waiting:  Vec<(String, bool)>,
  /// how many of those asked for are among them
  asked:    usize,
  /// they are asked for file by file (`READ_FOR_CLASS`): what one our engine reads itself reads is too
  each:     bool,
  /// the macros a file is read by (`\LoadClass{\@revtex@cls}`), their values taken from the files read
  computed: Vec<Computed>,
  /// a base class is read by a name the code does not spell out (`\LoadClass{#1}`): not all the code is known
  unknown:  bool,
}

/// A macro naming a file to read: the file's kind, how many of the files read its values are taken from, and whether
/// one of them gives it a value.
struct Computed {
  name:     String,
  ext:      &'static str,
  searched: usize,
  valued:   bool,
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
  /// the files raw files have asked for while a class loaded
  // tl: conversion(reset_code_read)
  static READ_FOR_CLASS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
  /// the classes a paper's class has loaded so far
  static BASES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Forget the code read: a new conversion has another class, or another copy of it, and other packages.
pub fn reset_code_read() {
  CODE_READ.with(|read| *read.borrow_mut() = None);
  ASKED.with(|asked| asked.borrow_mut().clear());
  READ_FOR_CLASS.with(|asked| asked.borrow_mut().clear());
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
  ASKED.with(|asked| push_new(asked, file));
}

/// A raw file asks for `file` while a class loads, by whatever command and however the name is made: babel reads
/// `\CurrentOption.ldf` (babel.sty:4131), so the class's text does not show it (2004.06080, 1602.06136). Not a binding's
/// own request (french_ldf.rs's xspace), which TeX does not make; a base class is `note_base_class`'s.
pub fn note_read_for_class(file: &str) {
  if class_loading() && current_origin() == DefinitionOrigin::File && !file.ends_with(".cls") {
    READ_FOR_CLASS.with(|read| push_new(read, file));
  }
}

fn push_new(files: &RefCell<Vec<String>>, file: &str) {
  let mut files = files.borrow_mut();
  if !files.iter().any(|known| known == file) {
    files.push(file.to_string());
  }
}

/// A question of a file's code and a name.
type Ask = fn(&Code, &memmem::Finder) -> bool;

/// Is `of_class` true of a file of the document's class, `of_package` of a package the document asked for, or `of_read` of
/// another file read for the class, and a name of `name` ([`declared_as`])? `None` where there is no class, its file is not
/// found, or none has it and a base class is not known ([`Files::all_known`]). While a class loads: of its loaded classes.
fn tex_has(name: &str, [of_class, of_package, of_read]: [Ask; 3]) -> Option<bool> {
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
      new.read_for_class.each = true;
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
      files,
      packages,
      seen,
      read_for_class,
      seen_for_class,
      ..
    } = read.as_mut()?;
    let names = declared_as(name);
    let names: Vec<memmem::Finder> = names.iter().map(memmem::Finder::new).collect();
    let has = |code: &Code, ask: Ask| names.iter().any(|name| ask(code, name));
    let files = files.as_mut()?;
    if files.any(seen, |code| has(code, of_class)) {
      return Some(true);
    }
    let known = files.all_known();
    (if loading { &BASES } else { &ASKED }).with(|all| {
      // (a file only the author has is the document's own: its definitions are)
      packages.queue(&all.borrow(), |file| {
        pathname::kpsewhich(&[file]).filter(|path| seen.insert(path.clone()))
      });
    });
    let mut has_it = packages.any(seen, |code| has(code, of_package));
    if !has_it && !loading {
      READ_FOR_CLASS.with(|all| {
        read_for_class.queue(&all.borrow(), |file| {
          pathname_of(file)
            .filter(|path| !seen.contains(path) && seen_for_class.insert(path.clone()))
        });
      });
      // (one our engine has read has made the definitions TeX did: a name it leaves ours is in a branch or a group TeX left)
      has_it = read_for_class.any(seen_for_class, |code| !code.raw && has(code, of_read));
    }
    (has_it || known).then_some(has_it)
  })
}

impl Files {
  /// Queue the paths `find` has for the files `asked` for since the last call, as ones TeX always reads.
  fn queue(&mut self, asked: &[String], find: impl FnMut(&str) -> Option<String>) {
    let new = asked[self.asked..].iter().map(String::as_str);
    let paths = new.filter_map(find).map(|path| (path, true));
    self.waiting.extend(paths);
    self.asked = asked.len();
  }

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
        if self.each && code.raw {
          continue;
        }
        let reads = files_read(&code.text);
        let found = reads
          .files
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
        self.unknown |= reads.unknown;
        for (name, ext) in reads.computed {
          if !self
            .computed
            .iter()
            .any(|known| known.name == name && known.ext == ext)
          {
            self.computed.push(Computed {
              name,
              ext,
              searched: 0,
              valued: false,
            });
          }
        }
      } else if !self.follow_computed(seen) {
        return false;
      }
    }
  }

  /// Queue the file of every value the files read since the last call give a computed name, as one TeX may read: a base
  /// class, a package whose load is recorded. A value that is no literal name of a class file leaves the code unknown
  /// (cweb.cls:365 `\def\CwebBaseClass{#1}`, hcletter.cls:106). Is a file queued?
  fn follow_computed(&mut self, seen: &mut HashSet<String>) -> bool {
    let waiting = self.waiting.len();
    for computed in &mut self.computed {
      if computed.searched == self.read.len() {
        continue;
      }
      let name = memmem::Finder::new(&computed.name);
      for code in &self.read[computed.searched..] {
        for value in values(&code.text, &name) {
          computed.valued = true;
          let file = value.map(|value| s!("{value}{}", computed.ext));
          let path = file
            .filter(|file| computed.ext == ".cls" || load_recorded(file))
            .and_then(|file| pathname_of(&file));
          match path {
            Some(path) if seen.insert(path.clone()) => self.waiting.push((path, false)),
            Some(_) => {},
            None => self.unknown |= computed.ext == ".cls",
          }
        }
      }
      computed.searched = self.read.len();
    }
    self.waiting.len() > waiting
  }

  /// Is every base class among the files, once all are read ([`Files::any`] found none that has it)? Not where a
  /// `\LoadClass` has a name no file read spells out (tufte-common.def:250 has, by tufte-handout.cls:7).
  fn all_known(&self) -> bool {
    let valued = |computed: &Computed| computed.valued || computed.ext != ".cls";
    !self.unknown && self.computed.iter().all(valued)
  }
}

/// The values `code` gives the macro `name` where it defines it ([`definitions`]): a literal name (`\def\name{article}`),
/// or `None` for any other (`\def\name{#1}`, `\edef\name{\@currname}`, `\let`); not where it frees it.
fn values(code: &[u8], name: &memmem::Finder) -> Vec<Option<String>> {
  static VALUE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?-u)^(?:\s*\\endcsname)?\s*\}?\s*\{\s*([^{}\\#\s,]+)\s*\}")
      .expect("a valid pattern")
  });
  let after = name.needle().len();
  let defined = definitions(code, name).filter(|(_, _, frees)| !frees);
  let value = |at: usize| {
    let value = VALUE.captures(&code[at + after..])?.get(1)?;
    Some(String::from_utf8_lossy(value.as_bytes()).into_owned())
  };
  defined.map(|(_, at, _)| value(at)).collect()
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
  definitions(&code.text, name).any(|(_, _, frees)| !frees)
}

/// Does `code` define `name` as TeX reads it, a conditional or not: not in the body of a macro, a hook or a caption, which
/// runs later or never (french.ldf:1072 `\AddToHookNext{env/document/before}{\providecommand*{\xspace}…}`)?
fn defines_now(code: &Code, name: &memmem::Finder) -> bool {
  definitions(&code.text, name).any(|(at, _, frees)| {
    !frees && open_at(&code.text, at).is_some_and(|open| open.iter().all(Open::runs_now))
  })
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
    && definitions(&code.text, name).any(|(at, _, does)| {
      does == frees && open_at(&code.text, at).is_some_and(|open| open.is_empty())
    })
}

/// What is open at the command at `at` of `code`; `None` where that is the name another command defines.
fn open_at(code: &[u8], at: usize) -> Option<Vec<Open<'_>>> {
  let mut structure = Structure::new(code);
  while structure.seek().is_some_and(|next| next < at) {
    structure.step();
  }
  (!structure.at_a_name()).then_some(structure.open)
}

/// Where `code` defines `name`: `\def\name`, `\newcommand*{\name}`, `\expandafter\let\csname name`, `\adddialect\name`, or,
/// by its bare name, `\newcounter{name}`, `\newenvironment{name}`, `\@namedef{name}` (no `\DeclareOption{name}`); with where
/// the name is and whether that leaves it free, as `\let\name\relax` and `\undef\name` do. `\ifdef{\name}` only asks.
fn definitions<'a>(
  code: &'a [u8],
  name: &'a memmem::Finder,
) -> impl Iterator<Item = (usize, usize, bool)> + 'a {
  static DEFINER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
      r"(?-u)\\(?:[a-zA-Z@]*def|@?[dD]efine[a-zA-Z@]*|let|(?:[nN]ew|[rR]enew|[pP]rovide|Declare)[a-zA-Z@]*|add(?:dialect|language))",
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
    let command = definer.as_bytes();
    let undefines = command.windows(5).any(|part| part == b"undef");
    (!command.starts_with(b"\\if")).then(|| {
      let frees = undefines || FREE.is_match(&code[at + name.needle().len()..]);
      (from + definer.start(), at, frees)
    })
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
#[derive(Clone, Copy)]
enum Open<'a> {
  /// a brace, with the two commands before it: `\def\name{`, `\DeclareOption{name}{`
  Group(&'a [u8], &'a [u8]),
  /// with whether it is the branch of a literal `\iffalse`, which TeX skips
  Conditional(bool),
}

impl Open<'_> {
  /// May the code in it not run: a conditional's branch, an option's code, a macro's body? A hook's runs (revtex4-2.cls:7604
  /// `\appdef\rtx@require@packages{…}`).
  fn may_not_run(&self) -> bool {
    static OPTION: LazyLock<Regex> = LazyLock::new(|| {
      Regex::new(r"(?-u)^Declare[a-zA-Z@]*(?:Option|Keys)").expect("a valid pattern")
    });
    match self {
      Open::Conditional(_) => true,
      Open::Group(_, command) => self.runs_now() || self.is_body() || OPTION.is_match(command),
    }
  }

  /// Is it a macro's body, or the name or the parameters before one?
  fn is_body(&self) -> bool {
    static DEFINER: LazyLock<Regex> = LazyLock::new(|| {
      Regex::new(r"(?-u)^(?:[egx]?def|(?:re)?new(?:command|environment)|providecommand|DeclareRobustCommand|define@key)$")
        .expect("a valid pattern")
    });
    let Open::Group(before, command) = self else {
      return false;
    };
    DEFINER.is_match(before) || DEFINER.is_match(command)
  }

  /// Does the code in it run as TeX reads it, if it does: a conditional's branch, in braces too (`\@ifundefined{…}{…}{…}`)?
  fn runs_now(&self) -> bool {
    static BRANCH: LazyLock<Regex> = LazyLock::new(|| {
      Regex::new(r"(?-u)^(?:[a-zA-Z@]*@|Input)?(?i:if)").expect("a valid pattern")
    });
    match self {
      Open::Conditional(skipped) => !skipped,
      Open::Group(_, command) => BRANCH.is_match(command) && !self.is_body(),
    }
  }

  /// Is it the text a message command prints or `\DoNotIndex` lists (combine.cls:214, koma-script-source-doc.cls), not the
  /// body of a macro so named (`\def\a@error#1{…}`)?
  fn is_text(&self) -> bool {
    static MESSAGE: LazyLock<Regex> = LazyLock::new(|| {
      Regex::new(
        r"(?-u)(?:(?i:error|warning|info|no@?line|message)|Note|typeout|wlog)$|^DoNotIndex$",
      )
      .expect("a valid pattern")
    });
    static DEFINER: LazyLock<Regex> = LazyLock::new(|| {
      Regex::new(r"(?-u)(?i:def)$|^(?i:new|renew|provide|declare)").expect("a valid pattern")
    });
    let Open::Group(before, command) = self else {
      return false;
    };
    MESSAGE.is_match(command) && !DEFINER.is_match(before)
  }
}

/// The groups and the conditionals open at a place of a file's code, found by stepping over its braces and commands.
#[derive(Clone)]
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

  /// Is the name here, another's ([`Structure::at_a_name`]), the one a `\let` copies?
  fn copied(&self) -> bool { self.names == 1 && self.before == b"let" }

  /// The command the one here is the first argument of, in braces or not, after a `*` or not.
  fn argument_of(&self) -> &'a [u8] {
    let between = &self.code[self.end..self.at];
    if !between
      .iter()
      .all(|c| *c == b'*' || c.is_ascii_whitespace())
    {
      return b"";
    }
    match (self.code[..self.end].last(), self.open.last()) {
      (Some(b'}'), _) => b"",
      (Some(b'{'), Some(Open::Group(_, command))) if self.command.is_empty() => command,
      _ => self.command,
    }
  }

  /// Is the code here in a literal `\iffalse`'s branch that its own `\else` or `\fi` ends further on? TeX skips it,
  /// braces or not (tex.web §494); no other conditional is evaluated, and a branch a `}` or the file's end cuts is none.
  fn skipped(&self) -> bool {
    let dead = |open: &Open| matches!(open, Open::Conditional(true));
    let Some(level) = self.open.iter().position(dead) else {
      return false;
    };
    let mut ahead = self.clone();
    while ahead.seek().is_some() {
      let word = ahead.step();
      match ahead.open.get(level) {
        None => return word == b"fi",
        Some(open) if !dead(open) => return true,
        _ => {},
      }
    }
    false
  }

  /// Is the command here not run with an argument: `\string`'s, `\meaning`'s or `\show`'s own, the name a `\newcommand`
  /// defines, in a message's text ([`Open::is_text`]) or in a skipped branch ([`Structure::skipped`])? A `\noexpand` or a
  /// `\protect` only puts the run off.
  fn only_named(&self) -> bool {
    static NAMER: LazyLock<Regex> = LazyLock::new(|| {
      Regex::new(
        r"(?-u)^(?:string|meaning|show|(?i:new|renew|provide|declare)[a-zA-Z@]*(?i:command|cmd))$",
      )
      .expect("a valid pattern")
    });
    NAMER.is_match(self.argument_of()) || self.open.iter().any(Open::is_text) || self.skipped()
  }

  /// The `\iffalse` branch nearest here ends: at its `\else`, or at a `\fi` inside a group it opened.
  fn end_branch(&mut self) {
    let mut conditionals = self.open.iter_mut().rev();
    if let Some(Open::Conditional(skipped)) =
      conditionals.find(|open| matches!(open, Open::Conditional(_)))
    {
      *skipped = false;
    }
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
          b"fi" if matches!(self.open.last(), Some(Open::Conditional(_))) => {
            self.open.pop();
          },
          b"fi" | b"else" => self.end_branch(),
          // (`\ifthenelse{…}{…}{…}` has its branches in braces)
          _ if word.starts_with(b"if") && !rest.trim_ascii_start().starts_with(b"{") => {
            // (`\expandafter\let\csname ifa\endcsname\iffalse` opens none)
            self.open.push(Open::Conditional(
              word == b"iffalse" && self.before != b"endcsname",
            ));
          },
          _ => {},
        }
        word
      },
    }
  }
}

/// How a file's code names what it reads.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Named {
  /// by the names themselves: `{a,b}`
  Files(String),
  /// by a macro: `{\@revtex@cls}`
  Macro(String),
  /// in no way read here: `\LoadClass{#1}`, `\expandafter\LoadClass\expandafter{\name}`
  Unknown,
}

/// Where `code` names the files it reads, in order, each with the extension of its kind and the names: `\LoadClass{article}`,
/// `\RequirePackage[…]{a,b}`, `\input size10.clo` (not a computed name), or the macro a class or a package is named by
/// (emulateapj.cls:165 `\LoadClass[…]{\@revtex@cls}`). Every other `\LoadClass` is one of an unknown class.
fn reads(code: &[u8]) -> Vec<(usize, &'static str, Named)> {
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
    Regex::new(
      r"(?-u)^(?:WithOptions)?\s*(?:\[[^\]]*\]\s*)?\{(?:([^{}\\#]*)|\s*\\([a-zA-Z@]+)\s*)\}",
    )
    .expect("a valid pattern")
  });
  static INPUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?-u)^(?:\s*\{([^{}\\#]*)\}|\s+([^\s{}\\#]+))").expect("a valid pattern")
  });
  let mut found = Vec::new();
  for (reader, ext) in READERS {
    // (a literal is searched for many bytes at a time)
    for at in memmem::find_iter(code, reader) {
      let rest = &code[at + reader.len()..];
      let text =
        |names: regex::bytes::Match| String::from_utf8_lossy(names.as_bytes()).into_owned();
      let named = if ext.is_empty() {
        let read = INPUT.captures(rest);
        read.and_then(|names| {
          names
            .iter()
            .skip(1)
            .flatten()
            .next()
            .map(text)
            .map(Named::Files)
        })
      } else {
        match LOADED.captures(rest) {
          Some(read) => read
            .get(1)
            .map(text)
            .map(Named::Files)
            .or_else(|| read.get(2).map(text).map(Named::Macro)),
          None => {
            let rest = rest.strip_prefix(b"WithOptions").unwrap_or(rest);
            let reader = ext == ".cls" && !rest.first().is_some_and(|c| in_a_name(*c));
            reader.then_some(Named::Unknown)
          },
        }
      };
      if let Some(named) = named {
        found.push((at, ext, named));
      }
    }
  }
  found.sort_unstable();
  found
}

/// What a file's code reads: the paths of its files, each with whether TeX surely reads it, the macros it names a class
/// or a package by with the kind of file, and whether it loads a class named in no way read here.
#[derive(Default)]
struct Reads {
  files:    Vec<(String, bool)>,
  computed: Vec<(String, &'static str)>,
  unknown:  bool,
}

/// The files `code` reads ([`reads`]): a base class, and an `\input` or a package where it runs whatever the
/// options ([`Open::may_not_run`]: IEEEtran.cls:474's newtxmath does not) or where that package is loaded here. A
/// `\LoadClass` defined or only named ([`Structure::only_named`]) is no load (bgteubner.cls:103); its copy loads what
/// is not known (jmlrbook.cls:277).
fn files_read(code: &[u8]) -> Reads {
  let mut read = Reads::default();
  let mut structure = Structure::new(code);
  for (start, ext, named) in reads(code) {
    while structure.seek().is_some_and(|at| at < start) {
      structure.step();
    }
    if ext == ".cls" && structure.only_named() {
      continue;
    }
    let runs = structure.runs();
    match named {
      Named::Files(names) => {
        for name in names.split(',') {
          let file = s!("{}{ext}", name.trim());
          if (runs || ext == ".cls" || (ext == ".sty" && load_recorded(&file)))
            && let Some(path) = pathname_of(&file)
          {
            read.files.push((path, runs));
          }
        }
      },
      Named::Macro(name) => read.computed.push((name, ext)),
      Named::Unknown => read.unknown |= !structure.at_a_name() || structure.copied(),
    }
  }
  read
}

#[cfg(all(test, unix))]
mod tests {
  use super::*;
  use crate::util::pathname::{InputConfinement, confine};

  /// The names of the files read for a class `code` in `folder`, whose `%` is that folder.
  fn read_from(folder: &Path, code: &str) -> Vec<String> { all_read_from(folder, code).0 }

  /// The same, and whether every base class is among them.
  fn all_read_from(folder: &Path, code: &str) -> (Vec<String>, bool) {
    let class = folder.join("class").to_string_lossy().into_owned();
    std::fs::write(&class, code.replace('%', &folder.to_string_lossy())).unwrap();
    let mut files = Files {
      waiting: vec![(class, true)],
      ..Files::default()
    };
    assert!(!files.any(&mut HashSet::default(), |_| false));
    let names = files
      .read
      .iter()
      .map(|code| {
        String::from_utf8_lossy(&code.text)
          .split_whitespace()
          .next()
          .unwrap()
          .to_string()
      })
      .collect();
    (names, files.all_known())
  }

  /// A base class named by a macro is read for every literal value the files read give the macro, whichever file has
  /// the `\LoadClass` (tufte-common.def:250); any other value, no value, and a `\LoadClass` not followed by its name
  /// leave the code not all known. A package or an `\input` by a computed name does not (article.cls:113).
  #[test]
  fn a_base_class_named_by_a_macro_is_read_or_unknown() {
    let folder = std::env::temp_dir().join(format!("lx_additions_base_{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    for (name, text) in [
      ("base", "BASE"),
      ("other", "OTHER"),
      ("chain", "CHAIN \\def\\c{#1}\\LoadClass{\\c}"),
    ] {
      std::fs::write(folder.join(format!("{name}.cls")), text).unwrap();
    }
    std::fs::write(folder.join("loader.tex"), "LOADER \\LoadClass{\\b}").unwrap();
    for (code, bases, known) in [
      ("", "", true),
      (r"\LoadClass{%/base}", "BASE", true),
      (r"\def\b{%/base}\LoadClass{\b}", "BASE", true),
      (
        r"\newcommand{\b}{%/base} \LoadClassWithOptions [a] { \b }",
        "BASE",
        true,
      ),
      (
        r"\ifx\a\b\def\b{%/base}\else\gdef\b{%/other}\fi\LoadClass[x,y]{\b}",
        "BASE OTHER",
        true,
      ),
      (
        r"\DeclareOption{o}{\renewcommand*\b{%/other}}\LoadClass{\b}\providecommand\b{%/base}",
        "BASE OTHER",
        true,
      ),
      (r"\def\b{%/base}\input{%/loader.tex}", "BASE", true),
      (
        r"\@namedef{b}{%/base}\LoadClass{\b}\let\b\@undefined",
        "BASE",
        true,
      ),
      (r"\LoadClass{\b}", "", false),
      (r"\def\bb{%/base}\LoadClass{\b}", "", false),
      (
        r"\def\b{%/base}\define@key{k}{base}{\def\b{#1}}\LoadClass{\b}",
        "BASE",
        false,
      ),
      (r"\edef\b{\a}\LoadClass{\b}", "", false),
      (r"\newcommand\b[1]{%/base}\LoadClass{\b}", "", false),
      (r"\let\b\a \LoadClass{\b}", "", false),
      (r"\def\b{%/nofile}\LoadClass{\b}", "", false),
      (
        r"\def\b{%/base}\expandafter\LoadClassWithOptions\expandafter{\b}",
        "",
        false,
      ),
      (r"\def\b{[a]{%/base}}\expandafter\LoadClass\b", "", false),
      (r"\def\a#1{\LoadClass{#1}}", "", false),
      (r"\LoadClass{%/ba\b}", "", false),
      (r"\LoadClass{\csname b\endcsname}", "", false),
      (r"\LoadClass{%/chain}", "CHAIN", false),
      (
        r"\let\LoadClass\a \def\LoadClass{} \LoadClassic \LoadClass{%/base}",
        "BASE",
        true,
      ),
      (
        r"\let\a\LoadClass \a{%/other}\LoadClass{%/base}",
        "BASE",
        false,
      ),
      (
        r"\def\b{%/other.cls}\input{\b}\@input{\b}\LoadClass{%/base}",
        "BASE",
        true,
      ),
      (
        r"\input{%/size1\b.clo}\RequirePackage{\b}\usepackage{a\b}\@input{\b}\LoadClass{%/base}",
        "BASE",
        true,
      ),
      // the command only named: no load (combine.cls:214, scrfontsizes.sty:96, koma-script-source-doc.cls)
      (
        r"\LoadClass{%/base}\def\m{\ClassError{x}{do not \LoadClass twice}{}}",
        "BASE",
        true,
      ),
      (
        r"\@latex@error{\noexpand\LoadClass in a package}{Use \LoadClass in a class.}\LoadClass{%/base}",
        "BASE",
        true,
      ),
      (
        r"\typeout{\string\LoadClass, or {\tt\LoadClassWithOptions\space} first}\LoadClass{%/base}",
        "BASE",
        true,
      ),
      (
        r"\DoNotIndex{\LoadClass,\LoadClassWithOptions}\LoadClass{%/base}",
        "BASE",
        true,
      ),
      (
        r"\edef\a{\string\LoadClass}\meaning \LoadClass \show\LoadClassWithOptions \LoadClass{%/base}",
        "BASE",
        true,
      ),
      (
        r"\renewcommand{\LoadClass}[2][]{}\providecommand*\LoadClassWithOptions[1]{}",
        "",
        true,
      ),
      (
        r"\iffalse \LoadClass{\b}\fi \LoadClass{%/base}",
        "BASE",
        true,
      ),
      (
        r"\iffalse\LoadClass{%/other}\def\a{\LoadClass\b}\else\LoadClass{%/base}\fi",
        "BASE",
        true,
      ),
      (
        r"\iffalse\ifx\a\b\else\LoadClass{\b}\fi\LoadClass{#1}\fi\LoadClass{%/base}",
        "BASE",
        true,
      ),
      // … and the command run, or not surely named
      (r"\iffalse\else\LoadClass{\b}\fi", "", false),
      (r"\iftrue\LoadClass{\b}\fi", "", false),
      (r"{\iffalse\LoadClass{\b}}\LoadClass{%/base}", "BASE", false),
      (r"\iffalse\LoadClass{\b}", "", false),
      (r"\def\a@error#1{\LoadClass{#1}}", "", false),
      (r"\newcommand{\a}[1]{}\LoadClass{\b}", "", false),
      (r"\edef\a{\noexpand\LoadClass\b}\a", "", false),
      (
        r"\expandafter\let\csname ifa\endcsname\iffalse \LoadClass{\b}\ifa{}\else\fi",
        "",
        false,
      ),
    ] {
      let (read, all) = all_read_from(&folder, &format!("CLASS\n{code}"));
      let mut read: Vec<&str> = read
        .iter()
        .map(String::as_str)
        .filter(|name| *name != "CLASS" && *name != "LOADER")
        .collect();
      read.sort_unstable();
      assert_eq!((read.join(" ").as_str(), all), (bases, known), "{code}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
  }

  /// A definition is TeX's surely where the file's top level makes it: not in an option's code, a conditional, a macro's body
  /// or argument (amsart.cls:982 `\@tempa{…\newdimen\mathindent…}`), nor a `\let` to nothing. One in a conditional is
  /// made as the file is read, if at all; one in a hook's or a caption's code is not (russianb.ldf:221).
  #[test]
  fn a_mention_is_no_definition() {
    for (text, has) in [
      (r"\newcommand{\X}[1]{a}", [true, true, true, true, false]),
      (r"\long\def \X#1{a}", [true, true, true, true, false]),
      (r"\expandafter\let\csname X\endcsname\a", [
        true, true, true, true, false,
      ]),
      (r"\newif\ifa \newcounter{X}", [
        true, true, true, true, false,
      ]),
      (r"\adddialect\X0 \addlanguage\a", [
        true, true, true, true, false,
      ]),
      (r"\adddialect\a\X", [true, false, false, false, false]),
      (r"\DeclareOption{a}{\def\X{b}}", [
        true, true, false, false, false,
      ]),
      (r"\ifa\def\X{b}\fi", [true, true, true, false, false]),
      (r"\@ifundefined{a}{\ifa\else\def\X{b}\fi}{}", [
        true, true, true, false, false,
      ]),
      (r"\iffalse\def\X{b}\fi", [true, true, false, false, false]),
      (r"\def\@ifa{\def\X{b}}", [true, true, false, false, false]),
      (r"\AtBeginDocument{\providecommand{\X}{b}}", [
        true, true, false, false, false,
      ]),
      (r"\addto\captionsa{\ifa\def\X{b}\fi}", [
        true, true, false, false, false,
      ]),
      (r"\newcommand*{\a}{\let\X\b}", [
        true, true, false, false, false,
      ]),
      (r"\@tempa{\newdimen\X}", [true, true, false, false, false]),
      (r"\let\X=\relax", [true, false, false, false, true]),
      (r"\global\let\X\@undefined \a", [
        true, false, false, false, true,
      ]),
      (r"\let\a\@undefined \X", [true, false, false, false, false]),
      (r"\undef\X \a", [true, false, false, false, true]),
      (r"\ifundef{\X}{\a}{}", [true, false, false, false, false]),
      (r"\DeclareOption{X}{}", [true, false, false, false, false]),
      (r"\a{\X}", [true, false, false, false, false]),
      (r"\def\a@def{\X}", [true, true, false, false, false]),
      (r"\newenvironment{X*}{}{}", [false; 5]),
      (r"\def\Xa{}\csname X+\endcsname X \X@", [false; 5]),
    ] {
      let code = Code {
        path:   String::new(),
        text:   text.as_bytes().to_vec(),
        always: true,
        raw:    false,
      };
      let name = memmem::Finder::new("X");
      let asks: [Ask; 5] = [mentions, defines, defines_now, surely_defines, surely_frees];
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
