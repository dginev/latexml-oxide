//! Tie-breaks between top-level candidates of one score and depth that the files themselves answer, where no `00README`
//! names one. Perl reads none of this (Pack.pm:186-212: pdf figures, `.bbl`, common names, the alphabet;
//! OXIDIZED_DESIGN_DIVERGENCES #1306).
use std::path::{Path, PathBuf};

use rustc_hash::FxHashSet;

use super::*;

/// What a candidate reads in ([`reads`]).
#[derive(Debug, Default)]
struct Reads {
  /// The files it opens, by their canonical path.
  files:   FxHashSet<PathBuf>,
  /// Those of `files` that TeX certainly comes to ([`Flow`]).
  certain: FxHashSet<PathBuf>,
  /// TeX has to ask the terminal, where nobody answers (tex.web §484): at a `\typein`, or at an `\input` whose file the
  /// source, the TeX tree and our bindings all lack (latex.ltx:9731-9737). Or it `\include`s several files and has none
  /// of them: another document's frame (1303.0639's header.tex, 19 chapters nowhere).
  stops:   bool,
  /// Where its `\input`s alone stop it, each by a name that stays in the source: the names of the files they lack.
  absent:  Vec<String>,
  /// It prints a `\documentclass` line inside its own document: a manual showing how a document is written.
  manual:  bool,
  /// The files, itself among them, with a `\begin{document}` in the lines TeX runs.
  openers: FxHashSet<PathBuf>,
  /// Its own lines that TeX runs hold a `\documentclass`: read in after another's, TeX stops there.
  classed: bool,
}

/// The files the candidate `path` reads in, to its `\end{document}`, those they read too, [`FOLLOW_CAP`] at most. Text
/// TeX does not run (`\iffalse`, [`split_unread`]) names none; a name the file tests for (`\IfFileExists`) or writes
/// (`filecontents`) is not missing, nor one holding a control sequence or a parameter, nor one TeX may not come to
/// read ([`Flow`]).
fn reads(path: &Path, dir: &Path, confined: bool) -> Reads {
  let root = path.parent().unwrap_or(dir);
  let mut found = Reads::default();
  let mut provided: FxHashSet<String> = FxHashSet::default();
  let mut asked: Vec<(String, bool)> = Vec::new();
  let (mut chapters, mut absent_chapters) = (0, 0);
  let (mut asks, mut own_typein) = (false, false);
  let mut seen: FxHashSet<PathBuf> = FxHashSet::default();
  let mut pending = vec![(path.to_path_buf(), root.to_path_buf(), 0, true)];
  while let Some((file, base, depth, run)) = pending.pop() {
    let key = canonical_key(&file);
    if !seen.insert(key.clone()) || seen.len() > FOLLOW_CAP {
      continue;
    }
    let (mut skipped, mut opened, mut ended) = (false, false, false);
    let mut unread: Option<String> = None;
    let mut flow = Flow::default();
    scan_lines(&file, u64::MAX, |_, line| {
      if unread.is_none() {
        let line = strip_comment(line);
        if skipped || RE_IFFALSE.is_match(&line) {
          skipped = !RE_FI.is_match(&line);
          return ControlFlow::Continue(());
        }
      }
      let (line, printed) = split_unread(line, &mut unread);
      if depth == 0 {
        let has = |sign: &Regex| sign.is_match(&line) || sign.is_match(&printed);
        // (TeX stops at the first `\end{document}`: a second document after it is no printed source; astro-ph9906310)
        found.manual |= opened && !ended && has(&RE_DOCCLASS);
        opened |= has(&RE_BEGIN_DOCUMENT);
      }
      if RE_BEGIN_DOCUMENT.is_match(&line) {
        found.openers.insert(key.clone());
      }
      found.classed |= depth == 0 && RE_DOCCLASS.is_match(&line);
      for named in RE_NOT_MISSING.captures_iter(&line) {
        provided.insert(stem(&named[1]));
      }
      own_typein |= RE_OWN_TYPEIN.is_match(&line);
      if depth < INPUT_DEPTH && !ended {
        // (a manual's `\texttt{\string\end{document}}` or `\verb|\end{document}|` ends nothing)
        let end = if depth == 0 {
          met_at(&RE_END_DOCUMENT, &line, &flow, false)
        } else {
          None
        };
        ended = end.is_some();
        asks |=
          run && met_at(&RE_TYPEIN, &line[..end.unwrap_or(line.len())], &flow, true).is_some();
        let mut at = 0;
        for (start, read_in) in read_ins_at(&line) {
          flow.pass(line.get(at..start).unwrap_or_default());
          at = at.max(start);
          // (TeX certainly reads this one: the file is read, and here no brace and no conditional is open)
          let certain = run && flow.is_open();
          let (bases, name, from) = read_in.lookup(&base, root);
          if name.is_empty() || name.contains(['\\', '#', '$', '&', '{', '}', '~']) {
            continue;
          }
          match tex_input(&bases, &name, dir, confined) {
            Some(input) => {
              chapters += usize::from(RE_INCLUDE.is_match(&line));
              let key = canonical_key(&input);
              if certain {
                found.certain.insert(key.clone());
              }
              found.files.insert(key);
              pending.push((input, from, depth + 1, certain));
            },
            None if !certain => {},
            None if stops_when_missing(&line, &name) => {
              let inside = bases.iter().any(|base| {
                let asked = base.join(&name);
                latexml_core::util::pathname::named_inside(
                  &asked.to_string_lossy(),
                  &dir.to_string_lossy(),
                )
              });
              asked.push((name, inside));
            },
            None => absent_chapters += usize::from(RE_INCLUDE.is_match(&line)),
          }
        }
        flow.pass(line.get(at..).unwrap_or_default());
      }
      ControlFlow::Continue(())
    });
  }
  // (a `\typein` the document defines itself asks nothing, wherever the definition stands)
  found.stops = asks && !own_typein || chapters == 0 && absent_chapters > 1;
  if !found.stops {
    asked.retain(|(name, _)| !provided.contains(&stem(name)) && !conversion_finds(name));
    found.stops = !asked.is_empty();
    if asked.iter().all(|(_, inside)| *inside) {
      found.absent = asked.into_iter().map(|(name, _)| name).collect();
    }
  }
  found
}

impl Reads {
  /// Is `reader`, whose reads these are, a wrapper of `file`: its only `\begin{document}` lines are those of
  /// `documents`, candidates under their own class line, `file` among them? TeX stops at the second `\documentclass`
  /// (latex.ltx `\@twoclasseserror`; 2112.13942's guidelines file reading main.tex, 2307.13586).
  fn wraps(&self, reader: &PathBuf, file: &PathBuf, documents: impl Fn(&PathBuf) -> bool) -> bool {
    self.openers.contains(file)
      && self
        .openers
        .iter()
        .all(|opener| opener != reader && documents(opener))
  }
}

/// The files a reader opens, as the vetoes ask ([`Scores::viable`]).
pub(super) struct Opened(Reads);

impl Opened {
  pub(super) fn by(reader: &Path, dir: &Path, confined: bool) -> Self {
    Self(reads(reader, dir, confined))
  }

  /// Does TeX, running the reader, come to `file`? Certainly; or perhaps, in a branch or a macro, where the reader is a
  /// `document` of its own and no mere line that names a paper (`\def\run{\input paper }`).
  pub(super) fn comes_to(&self, file: &Path, document: bool) -> bool {
    let key = canonical_key(file);
    let Self(reads) = self;
    reads.certain.contains(&key) || document && reads.files.contains(&key)
  }
}

/// Where TeX stands in a file's own lines: the braces and conditionals open. Only with none open does it certainly
/// read an `\input` (tex.web §366, §494; 1911.01251's `\def\MAKEINDEX{…\input gnuindex.sty…}`, 2011.12177's `\ifsupp
/// \else \input{appendix} \fi`). Neither count goes below 0: a `\fi` or `}` met at top level leaves TeX there in any
/// file that compiles, so one miscounted (`\verb|\fi|`) does not make every later `\input` uncertain.
#[derive(Clone, Debug, Default)]
struct Flow {
  braces:       i32,
  conditionals: i32,
  /// The control words still to come that a `\newif`, `\def`, `\newcommand` or `\let` names: no conditionals met.
  named:        u8,
}

impl Flow {
  fn is_open(&self) -> bool { self.braces == 0 && self.conditionals == 0 }

  /// TeX passes `text`, comments stripped.
  fn pass(&mut self, text: &str) {
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
      let byte = bytes[at];
      at += 1;
      if byte != b'\\' {
        match byte {
          b'{' => self.braces += 1,
          b'}' => self.braces = (self.braces - 1).max(0),
          _ => {},
        }
        // (`\newcommand*\ifoo`: the star stands before the name)
        if !byte.is_ascii_whitespace() && !matches!(byte, b'=' | b'*') {
          self.named = 0;
        }
        continue;
      }
      let letters = bytes[at..]
        .iter()
        .take_while(|byte| byte.is_ascii_alphabetic() || **byte == b'@')
        .count();
      if letters == 0 {
        // `\{`, `\}`, `\\`: a control symbol, no brace
        at += 1;
        continue;
      }
      let word = &text[at..at + letters];
      at += letters;
      if self.named > 0 {
        self.named -= 1;
        continue;
      }
      let braced = text[at..].trim_start().starts_with('{');
      match word {
        "newif" | "def" | "gdef" | "edef" | "xdef" => self.named = 1,
        "newcommand" | "renewcommand" | "providecommand" | "DeclareRobustCommand" => self.named = 1,
        "let" | "futurelet" => self.named = 2,
        "fi" if self.braces == 0 => self.conditionals = (self.conditionals - 1).max(0),
        // (`\iff` is the kernel's symbol; `\ifthenelse{…}`, `\iftoggle{…}` take arguments and need no `\fi`)
        _ if word.starts_with("if") && word != "iff" && !braced && self.braces == 0 => {
          self.conditionals += 1;
        },
        _ => {},
      }
    }
  }
}

/// Where in `line`, which TeX comes to as `flow` stands, it first meets `sign` outside every brace, not printed by a
/// `\string`, a `\verb` or a `\lstinline`; `certain`, outside every conditional too and not as a name a `\let` defines.
/// A sign in a `verbatim` is not in `line` ([`split_unread`]).
fn met_at(sign: &Regex, line: &str, flow: &Flow, certain: bool) -> Option<usize> {
  sign.find_iter(line).map(|met| met.start()).find(|&start| {
    let before = &line[..start];
    let mut flow = flow.clone();
    flow.pass(before);
    let printed = RE_PRINTS.captures_iter(before).any(|prints| {
      // (a `\string` stands right before it)
      let Some(open) = prints.get(1) else {
        return true;
      };
      let close = if open.as_str() == "{" {
        "}"
      } else {
        open.as_str()
      };
      !before[open.end()..].contains(close)
    });
    flow.braces == 0 && !printed && (!certain || flow.conditionals == 0 && flow.named == 0)
  })
}

/// `line` without its first comment, which ends at a `\r` (Mac line ends, as `RE_STRIP_COMMENT`); `\%` is a percent
/// sign.
fn strip_comment(line: &str) -> std::borrow::Cow<'_, str> {
  match comment_of(line) {
    Some(comment) => format!("{}{}", &line[..comment.start], &line[comment.end..]).into(),
    None => line.into(),
  }
}

/// The first comment of `text`: from a `%` no backslash escapes to the next `\r` or the end.
pub(super) fn comment_of(text: &str) -> Option<std::ops::Range<usize>> {
  let bytes = text.as_bytes();
  let start = (0..bytes.len()).find(|&at| {
    bytes[at] == b'%'
      && bytes[..at]
        .iter()
        .rev()
        .take_while(|byte| **byte == b'\\')
        .count()
        % 2
        == 0
  })?;
  let end = bytes[start..]
    .iter()
    .position(|byte| *byte == b'\r')
    .map_or(bytes.len(), |cr| start + cr);
  Some(start..end)
}

/// The part of `line` TeX runs, comments aside, and the part it prints as it stands (`verbatim`); what a `comment`
/// environment holds is in neither (2309.17245). `unread` is the environment of these open at the line's start, then
/// the one open at its end.
fn split_unread(line: &str, unread: &mut Option<String>) -> (String, String) {
  let (mut run, mut printed) = (String::new(), String::new());
  let mut rest = line;
  loop {
    if let Some(name) = unread.as_deref() {
      let end = format!("\\end{{{name}}}");
      let (held, after) = match rest.split_once(&end) {
        Some((held, after)) => (held, Some(after)),
        None => (rest, None),
      };
      if name != "comment" {
        printed.push_str(&strip_comment(held));
      }
      let Some(after) = after else { break };
      *unread = None;
      rest = after;
      continue;
    }
    let comment = comment_of(rest);
    let begin = RE_UNREAD.captures_iter(rest).find_map(|begin| {
      let whole = begin.get(0)?;
      let hidden = comment
        .as_ref()
        .is_some_and(|comment| comment.contains(&whole.start()));
      (begin.get(1).is_none() && !hidden).then(|| (whole.range(), begin[2].to_string()))
    });
    let Some((at, name)) = begin else {
      run.push_str(&strip_comment(rest));
      break;
    };
    run.push_str(&strip_comment(&rest[..at.start]));
    *unread = Some(name);
    rest = &rest[at.end..];
  }
  (run, printed)
}

/// Does `line` read `name` by a command that stops TeX when there is no such file: `\input`, `\subfile` or `\import`, not
/// `\include` (`\@input@`: "No file"), `\@input` or `\InputIfFileExists`?
fn stops_when_missing(line: &str, name: &str) -> bool {
  RE_MUST_INPUT
    .captures_iter(line)
    .filter_map(|read| read.get(1).or_else(|| read.get(2)))
    .any(|read| tex_file_name(read.as_str()) == name)
    || RE_SUBFILE.is_match(line)
    || RE_IMPORT.is_match(line)
}

fn stem(name: &str) -> String { name.trim().trim_end_matches(".tex").to_string() }

/// Does the conversion read `name` with no file of the paper's? The TeX tree has it (`\input epsf`,
/// `\input{glyphtounicode}`), or a binding answers it ([`a_binding_answers`]). Asked for a bare name only: kpathsea
/// finds another from the process's directory.
fn conversion_finds(name: &str) -> bool {
  !name.starts_with(['/', '.', '~'])
    && (latexml_core::util::pathname::kpsewhich(&[&format!("{name}.tex"), name])
      .is_some_and(|path| Path::new(&path).is_absolute())
      || a_binding_answers(name))
}

/// Is `name` a file the converter's bindings answer, as its `\input` asks them (Perl `Input`, Package.pm:2277-2297):
/// the file itself, or for a name with no folder and no extension but `.tex`, its `.tex` or `.sty`? `\input psfig` and
/// `\input{tcilatex}` name files TeX Live lacks (astro-ph0002132, astro-ph9809260).
fn a_binding_answers(name: &str) -> bool {
  use latexml_core::state::binding_entry_matches_nocase as answers;
  if name.contains('/') {
    return false;
  }
  let stem = name.strip_suffix(".tex").unwrap_or(name);
  let files = [format!("{stem}.tex"), format!("{stem}.sty")];
  let files = if stem.contains('.') {
    &[name.to_string()][..]
  } else {
    &files[..]
  };
  [
    latexml_package::binding_names(),
    latexml_contrib::binding_names(),
  ]
  .iter()
  .any(|bound| {
    bound
      .iter()
      .any(|(bound, extension)| files.iter().any(|file| answers(file, bound, extension)))
  })
}

/// `candidates` without those `loses` names, or all of them where it names all.
fn keep_unless(candidates: &mut Vec<PathBuf>, loses: impl Fn(&PathBuf) -> bool) {
  let kept: Vec<PathBuf> = candidates
    .iter()
    .filter(|file| !loses(file))
    .cloned()
    .collect();
  if !kept.is_empty() {
    *candidates = kept;
  }
}

/// A candidate another one reads in is a part of it, whatever its `\documentclass` says: main_5.tex's appendix_1.tex
/// (1902.03515, its class line in `\iffalse`), a `\subfile` chapter (1906.09200, 1906.08355, 2307.07324, 1502.05436).
/// Two that read each other decide nothing; a wrapper has no parts and loses ([`Reads::wraps`]).
pub(super) fn drop_parts(candidates: &mut Vec<PathBuf>, dir: &Path, confined: bool) {
  if candidates.len() < 2 {
    return;
  }
  let read: Vec<(PathBuf, Reads)> = candidates
    .iter()
    .map(|file| (canonical_key(file), reads(file, dir, confined)))
    .collect();
  // (does `reader` wrap `file`?)
  let wraps = |reader: &PathBuf, reads: &Reads, file: &PathBuf| {
    reads.wraps(reader, file, |opener| {
      read
        .iter()
        .any(|(candidate, own)| candidate == opener && own.classed)
    })
  };
  keep_unless(candidates, |file| {
    let key = canonical_key(file);
    let own = read
      .iter()
      .find(|(other, _)| *other == key)
      .map(|(_, reads)| reads);
    read.iter().any(|(other, reads)| {
      *other != key
        && (own.is_some_and(|own| wraps(&key, own, other))
          || reads.files.contains(&key)
            && !own.is_some_and(|own| own.files.contains(other))
            && !wraps(other, reads, &key))
    })
  });
}

/// A candidate at which TeX has to ask the terminal loses to one it runs through (2104.11299, 1007.0328, 1303.0639,
/// 1603.00954, 2109.13634, 2111.04006, 2309.16886, 2404.00467; a style's test: 1801.01836, 2009.11234, 1310.6316). One
/// that lacks only other candidates, asked for in a wrong folder, is their reader, and they its parts ([`misplaced`]).
pub(super) fn drop_incomplete(candidates: &mut Vec<PathBuf>, dir: &Path, confined: bool) {
  if candidates.len() < 2 {
    return;
  }
  let (mut parts, mut stopped) = (FxHashSet::default(), FxHashSet::default());
  for file in candidates.iter() {
    let own = reads(file, dir, confined);
    match misplaced(file, &own, candidates) {
      Some(found) => parts.extend(found),
      None if own.stops => {
        stopped.insert(file.clone());
      },
      None => {},
    }
  }
  keep_unless(candidates, |file| parts.contains(file));
  keep_unless(candidates, |file| stopped.contains(file));
}

/// The candidates that are all the files the document `reader` lacks, by file name: 1812.09978's
/// `\import{sections/}{supp_info}`, the file beside it. A supplement that asks for its paper so has no parts
/// (2206.08929's `\input{suppl/main}`).
fn misplaced(reader: &Path, own: &Reads, candidates: &[PathBuf]) -> Option<Vec<PathBuf>> {
  if own.absent.is_empty() || own.openers.is_empty() || says_supplement(reader) {
    return None;
  }
  let bare = |file: &Path| {
    file
      .file_name()
      .map(|name| stem(&name.to_string_lossy().to_lowercase()))
  };
  let mut parts = Vec::new();
  for name in &own.absent {
    let asked = bare(Path::new(name))?;
    let before = parts.len();
    parts.extend(
      candidates
        .iter()
        .filter(|file| *file != reader && bare(file).as_ref() == Some(&asked))
        .cloned(),
    );
    if parts.len() == before {
      return None;
    }
  }
  Some(parts)
}

/// A supplement, by its name or its `\title`, loses to a paper, though it be called `main.tex` (2502.08012, 2609.01009,
/// 2005.10360, 2108.06803, 2501.07322). A name with `SI` or `SM` alone is no evidence (`SM_higgs.tex`, the Standard
/// Model), unless it is another candidate's with that added (2404.11442's NOC_SI_v13.tex beside NOC_v13.tex).
pub(super) fn drop_supplements(candidates: &mut Vec<PathBuf>) {
  if candidates.len() < 2 {
    return;
  }
  let words = |file: &Path| -> Vec<String> {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    stem
      .split(['_', '-'])
      .map(str::to_ascii_lowercase)
      .collect()
  };
  let all: Vec<Vec<String>> = candidates.iter().map(|file| words(file)).collect();
  keep_unless(candidates, |file| {
    if says_supplement(file) {
      return true;
    }
    let own = words(file);
    let paper: Vec<String> = own
      .iter()
      .filter(|word| !matches!(word.as_str(), "si" | "sm"))
      .cloned()
      .collect();
    paper.len() < own.len()
      && (all.contains(&paper)
        || first_title(file).is_some_and(|title| title.to_lowercase().contains("supporting")))
  });
}

/// A manual of a class, which prints a document's source, loses to a paper (1212.6165's manptpj.tex, ptptex.cls's).
pub(super) fn drop_manuals(candidates: &mut Vec<PathBuf>, dir: &Path, confined: bool) {
  if candidates.len() > 1 {
    keep_unless(candidates, |file| reads(file, dir, confined).manual);
  }
}

/// Does `main` read `file` in? Then `file` is no document beside it.
pub(super) fn reads_in(main: &Path, file: &Path, dir: &Path, confined: bool) -> bool {
  reads(main, dir, confined)
    .files
    .contains(&canonical_key(file))
}

/// Is the file at `path`, named `.bbl`, a BibTeX style (2405.21016's cas-refs.bbl, model1-num-names.bst renamed)? Its
/// first command is `ENTRY`.
pub(super) fn is_bibtex_style(path: &Path) -> bool {
  any_line(path, GUESS_CAP, |_, line| {
    let code = line.trim_start();
    (!code.is_empty() && !code.starts_with('%'))
      .then(|| code.to_ascii_uppercase().starts_with("ENTRY"))
  })
}

static RE_IFFALSE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\\iffalse(?:[^A-Za-z@]|$)").unwrap());
/// An environment whose text TeX does not run, not one a `\verb` prints.
static RE_UNREAD: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(
    r"(\\verb\*?[^A-Za-z\s])?\\begin\s*\{(comment|verbatim\*?|[BL]?Verbatim\*?|lstlisting)\}",
  )
  .unwrap()
});
static RE_FI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\fi(?:[^A-Za-z@]|$)").unwrap());
/// The question at the terminal (latex.ltx:1198-1215), and its name given another meaning.
static RE_TYPEIN: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\\typein(?:[^A-Za-z@]|$)").unwrap());
static RE_OWN_TYPEIN: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"\\(?:[gex]?def|let|[A-Za-z]*[cC]ommand\*?)\s*\{?\s*\\typein(?:[^A-Za-z@]|$)")
    .unwrap()
});
static RE_END_DOCUMENT: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\\end\s*\{document\}").unwrap());
/// What prints the code after it: a `\string` (the next token), a `\verb` or `\lstinline` (to its delimiter, group 1).
static RE_PRINTS: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"\\string\s*$|\\(?:verb\*?|lstinline\s*(?:\[[^\]]*\])?\s*)([^A-Za-z\s])").unwrap()
});
static RE_NOT_MISSING: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"\\(?:IfFileExists\s*|begin\s*\{filecontents\*?\}\s*(?:\[[^\]]*\])?\s*)\{([^{}]*)\}")
    .unwrap()
});
static RE_INCLUDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\include\s*\{").unwrap());
static RE_MUST_INPUT: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r#"\\input(?:\s*\{+([^{}]*)\}|\s+((?:"[^"]*"|[^\s"\\{}])+))"#).unwrap()
});

#[cfg(test)]
mod tests {
  use super::*;

  /// Each folder of `main-file/` is one archive whose right pick prints CHOSE-MAIN; its header there names the witness.
  #[test]
  fn each_archive_picks_its_main_file() {
    let repros = Path::new(concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/../tools/perfect_kernel/repros/main-file"
    ));
    let mut wrong = Vec::new();
    let mut archives = 0;
    for entry in std::fs::read_dir(repros).unwrap() {
      let archive = entry.unwrap().path();
      if !archive.is_dir() {
        continue;
      }
      archives += 1;
      for confined in [true, false] {
        let picked = find_main_tex(&archive, confined).unwrap();
        if !std::fs::read_to_string(&picked)
          .unwrap()
          .contains("CHOSE-MAIN")
        {
          wrong.push((confined, picked));
        }
      }
    }
    assert!(archives >= 70, "the folders of main-file");
    assert!(wrong.is_empty(), "not the main file: {wrong:#?}");
  }

  /// What TeX runs of a line, and what it prints as it stands: a `\verb` or a `%` before it opens no environment.
  #[test]
  fn a_line_is_split_at_the_environments_tex_does_not_run() {
    for (line, run, printed, open) in [
      (r"a\begin{comment}\input{x}\end{comment}b", "ab", "", None),
      (
        r"a\begin{verbatim}\input{x}\end{verbatim}b",
        "ab",
        r"\input{x}",
        None,
      ),
      (r"\begin{lstlisting}[a]", "", "[a]", Some("lstlisting")),
      (
        r"\verb|\begin{verbatim}| \input{x}",
        r"\verb|\begin{verbatim}| \input{x}",
        "",
        None,
      ),
      (r"\input{x}% \begin{comment}", r"\input{x}", "", None),
    ] {
      let mut unread = None;
      let split = split_unread(line, &mut unread);
      assert_eq!(split, (run.to_string(), printed.to_string()), "{line}");
      assert_eq!(unread.as_deref(), open, "{line}");
    }
  }

  /// The names the conversion reads with no file of the paper's: the TeX tree's, and those a binding answers as
  /// `\input` asks (its `.tex`, its `.sty`, the file named), in any letter case; not one in a folder.
  #[test]
  fn a_bound_name_is_not_missing() {
    for (name, bound, found) in [
      ("psfig", true, true),
      ("psfig.tex", true, true),
      ("psfig.sty", true, true),
      ("PSFIG", true, true),
      ("tcilatex", true, true),
      ("tcilatex.tex", true, true),
      ("styles/psfig", false, false),
      ("./psfig", false, false),
      ("psfig.bib", false, false),
      ("preamble_nowhere", false, false),
    ] {
      assert_eq!(a_binding_answers(name), bound, "{name}");
      assert_eq!(conversion_finds(name), found, "{name}");
    }
  }

  /// Where an `\input` is certainly read: outside every brace and conditional of its file. A name a `\newif`, `\def` or
  /// `\let` defines opens none, nor `\iff`, nor a command taking its test as an argument; `\%` is no comment.
  #[test]
  fn an_input_is_certain_outside_braces_and_conditionals() {
    for (text, braces, conditionals) in [
      (r"\input{a} \include{b}", 0, 0),
      (r"\def\MAKEINDEX{\makeatletter", 1, 0),
      (r"\newcommand{\x}[1]{\ifx#1\relax\fi}", 0, 0),
      (r"\ifsupp \else", 0, 1),
      (r"\ifsupp \else \input{appendix} \fi", 0, 0),
      (r"\newif\ifsupp \supptrue", 0, 0),
      (r"\def\ifoo{1} \let\ifa=\ifb \let\ifc\iftrue", 0, 0),
      (r"\ifthenelse{\boolean{preprint}}{", 1, 0),
      (r"\iftoggle {long}{a}{b} $a \iff b$", 0, 0),
      (r"\expandafter\ifx\csname a\endcsname\relax", 0, 1),
      (r"\ifnum1=1 \ifdefined\x", 0, 2),
      (r"100\% \{ sure \} {\em x", 1, 0),
      // (neither count goes below 0: TeX is at top level after a `}` or `\fi` it met there)
      (r"} \fi", 0, 0),
      (r"\fi", 0, 0),
      (r"\verb|\fi| \csname ifdraft\endcsname x\fi }", 0, 0),
      (r"\newcommand\ifoo[1]{#1} \renewcommand*\ifoo{x}", 0, 0),
      (r"\providecommand \ifa{} \DeclareRobustCommand\ifb{}", 0, 0),
      (r"\newcommand{\ifoo}{x} \ifoo", 0, 1),
      (r"\ifdef\foo{a}{b}", 0, 1),
    ] {
      let mut flow = Flow::default();
      flow.pass(&strip_comment(text));
      assert_eq!(
        (flow.braces, flow.conditionals),
        (braces, conditionals),
        "{text}"
      );
      assert_eq!(flow.is_open(), braces == 0 && conditionals == 0, "{text}");
    }
    for (line, stripped) in [
      (r"a % b", "a "),
      (r"100\% {x} % y", r"100\% {x} "),
      (r"a \\% b", r"a \\"),
      ("a % b\r\\input{c} % d", "a \r\\input{c} % d"),
      ("a", "a"),
    ] {
      assert_eq!(strip_comment(line), stripped, "{line}");
    }
  }

  /// A manual prints a class line inside its document, be it after a `\verb|\end{document}|`; a second document after
  /// the file's own `\end{document}` is not printed source (astro-ph9906310, 2009.10129, astro-ph9608199).
  #[test]
  fn a_second_document_is_no_manual() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("doc.tex");
    let listing = "\\begin{verbatim}\n\\documentclass{own}\n\\end{verbatim}\n\\end{document}\n";
    for (body, manual) in [
      (
        "\\end{document}\n\\documentclass{article}\n\\begin{document}\nT\n\\end{document}\n"
          .to_string(),
        false,
      ),
      (
        "\\end{document}\n\\documentstyle{article}\n".to_string(),
        false,
      ),
      ("\\end{document}\n".to_string(), false),
      (listing.to_string(), true),
      (
        format!("It ends with \\verb|\\end{{document}}|.\n{listing}"),
        true,
      ),
      // (printed in other ways: `\string` in an argument, another delimiter, `\lstinline`, a `verbatim`; m1)
      (
        format!("It ends with \\texttt{{\\string\\end{{document}}}}.\n{listing}"),
        true,
      ),
      (
        format!(
          "\\verb+\\begin{{document}} \\end{{document}}+ and \\string\\end{{document}}\n{listing}"
        ),
        true,
      ),
      (
        format!(
          "\\lstinline[language=TeX]!\\end{{document}}! or \\lstinline{{\\end{{document}}}}\n{listing}"
        ),
        true,
      ),
      (
        format!("\\begin{{verbatim}}\n\\end{{document}}\n\\end{{verbatim}}\n{listing}"),
        true,
      ),
      // (the lax side: an end inside an open group is not taken for the file's, so the file is judged as before)
      (
        "{\\em open\n\\end{document}\n\\documentclass{article}\n".to_string(),
        true,
      ),
      // (the file's own end after a closed `\verb` and a closed group ends it)
      (
        "\\verb|x| {\\small y} \\end{document}\n\\documentclass{article}\n".to_string(),
        false,
      ),
    ] {
      let text = format!("\\documentclass{{article}}\n\\begin{{document}}\nText.\n{body}");
      std::fs::write(&file, &text).unwrap();
      assert_eq!(reads(&file, d.path(), true).manual, manual, "{text}");
    }
  }

  /// A wrapper is a reader with no `\begin{document}` but other candidates' own: it loses and they are no parts. A
  /// reader whose document a file of its own opens (a frame of `\subfile` chapters) keeps its parts.
  #[test]
  fn a_wrapper_is_no_document() {
    let d = tempfile::tempdir().unwrap();
    let write = |name: &str, body: &str| {
      let file = d.path().join(name);
      std::fs::write(&file, body).unwrap();
      file
    };
    let document = "\\documentclass{article}\n\\begin{document}\nText.\n\\end{document}\n";
    let paper = write("paper.tex", document);
    let second = write("second.tex", document);
    let wrapper = write("wrapper.tex", "\\documentclass{article}\n\\input{paper}\n");
    let both = write(
      "both.tex",
      "\\documentclass{article}\n\\input{paper}\n\\input{second}\n",
    );
    let chapter = write(
      "chapter.tex",
      "\\documentclass[book]{subfiles}\n\\begin{document}\nChapter.\n\\end{document}\n",
    );
    let book = write("book.tex", "\\documentclass{book}\n\\input{frame}\n");
    write(
      "frame.tex",
      "\\begin{document}\n\\subfile{chapter}\n\\end{document}\n",
    );
    let guarded = write(
      "guarded.tex",
      "\\iffalse\n\\documentclass{article}\n\\fi\n\\begin{document}\nText.\n\\end{document}\n",
    );
    let reader = write("reader.tex", "\\documentclass{article}\n\\input{guarded}\n");
    let driver = write(
      "driver.tex",
      "\\documentclass{book}\n\\begin{document}\n\\subfile{chapter}\n\\end{document}\n",
    );
    for (candidates, kept) in [
      (vec![&paper, &wrapper], vec![&paper]),
      (vec![&wrapper, &paper, &second], vec![&paper, &second]),
      (vec![&both, &paper, &second], vec![&paper, &second]),
      (vec![&book, &chapter], vec![&book]),
      (vec![&driver, &chapter], vec![&driver]),
      (vec![&wrapper, &second], vec![&wrapper, &second]),
      (vec![&guarded, &reader], vec![&reader]),
    ] {
      let mut left: Vec<PathBuf> = candidates.iter().map(|file| file.to_path_buf()).collect();
      drop_parts(&mut left, d.path(), true);
      let kept: Vec<PathBuf> = kept.iter().map(|file| file.to_path_buf()).collect();
      assert_eq!(left, kept, "{candidates:?}");
    }
  }

  /// A directory's documents: a part the main file reads in is not converted a second time after it, a supplement of its
  /// own is (1902.03515's appendix_1.tex).
  #[test]
  fn a_part_is_no_second_document() {
    let files = |archive: &str| -> Vec<String> {
      let dir = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tools/perfect_kernel/repros/main-file"
      ))
      .join(archive);
      find_top_level_texs(&dir, true)
        .unwrap()
        .iter()
        .map(|file| file.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
    };
    assert_eq!(files("part_named_appendix"), ["tides.tex"]);
    assert_eq!(files("appendix_with_a_bbl"), [
      "tides.tex",
      "appendix_1.tex"
    ]);
    // (nor does the main print a file it asks for in a folder where it is not; 1812.09978)
    assert_eq!(files("supplement_in_a_wrong_folder"), [
      "paper_arXiv.tex",
      "supp_info.tex"
    ]);
  }
}
