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
  /// An `\input` whose file the source, the TeX tree and our bindings all lack: the conversion stops there. Or it `\include`s several
  /// files and has none of them: another document's frame (1303.0639's header.tex, 19 chapters nowhere).
  missing: bool,
  /// It prints a `\documentclass` line after its own `\begin{document}`: a manual showing how a document is written.
  manual:  bool,
}

/// The files the candidate `path` reads in, to its `\end{document}`, those they read too, [`FOLLOW_CAP`] at most. Text
/// TeX does not run (`\iffalse`, [`split_unread`]) names none; a name the file tests for (`\IfFileExists`) or writes
/// (`filecontents`) is not missing, nor one holding a control sequence or a parameter.
fn reads(path: &Path, dir: &Path, confined: bool) -> Reads {
  let root = path.parent().unwrap_or(dir);
  let mut found = Reads::default();
  let mut provided: FxHashSet<String> = FxHashSet::default();
  let mut asked: Vec<String> = Vec::new();
  let (mut chapters, mut absent_chapters) = (0, 0);
  let mut seen: FxHashSet<PathBuf> = FxHashSet::default();
  let mut pending = vec![(path.to_path_buf(), root.to_path_buf(), 0)];
  while let Some((file, base, depth)) = pending.pop() {
    if !seen.insert(canonical_key(&file)) || seen.len() > FOLLOW_CAP {
      continue;
    }
    let (mut skipped, mut opened, mut ended) = (false, false, false);
    let mut unread: Option<String> = None;
    scan_lines(&file, u64::MAX, |_, line| {
      if unread.is_none() {
        let line = RE_STRIP_COMMENT.replacen(line, 1, "");
        if skipped || RE_IFFALSE.is_match(&line) {
          skipped = !RE_FI.is_match(&line);
          return ControlFlow::Continue(());
        }
      }
      let (line, printed) = split_unread(line, &mut unread);
      if depth == 0 {
        let has = |sign: &Regex| sign.is_match(&line) || sign.is_match(&printed);
        found.manual |= opened && has(&RE_DOCCLASS);
        opened |= has(&RE_BEGIN_DOCUMENT);
      }
      for named in RE_NOT_MISSING.captures_iter(&line) {
        provided.insert(stem(&named[1]));
      }
      if depth < INPUT_DEPTH && !ended {
        for read_in in read_ins(&line) {
          let (bases, name, from) = read_in.lookup(&base, root);
          if name.is_empty() || name.contains(['\\', '#', '$', '&', '{', '}', '~']) {
            continue;
          }
          match tex_input(&bases, &name, dir, confined) {
            Some(input) => {
              chapters += usize::from(RE_INCLUDE.is_match(&line));
              found.files.insert(canonical_key(&input));
              pending.push((input, from, depth + 1));
            },
            None if stops_when_missing(&line, &name) => asked.push(name),
            None => absent_chapters += usize::from(RE_INCLUDE.is_match(&line)),
          }
        }
      }
      // (a manual prints `\end{document}` too: what follows it still tells one)
      ended |= depth == 0 && RE_END_DOCUMENT.is_match(&line);
      ControlFlow::Continue(())
    });
  }
  found.missing = asked
    .iter()
    .any(|name| !provided.contains(&stem(name)) && !conversion_finds(name))
    || (chapters == 0 && absent_chapters > 1);
  found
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
        printed.push_str(&RE_STRIP_COMMENT.replacen(held, 1, ""));
      }
      let Some(after) = after else { break };
      *unread = None;
      rest = after;
      continue;
    }
    let comment = RE_STRIP_COMMENT.find(rest).map(|comment| comment.range());
    let begin = RE_UNREAD.captures_iter(rest).find_map(|begin| {
      let whole = begin.get(0)?;
      let hidden = comment
        .as_ref()
        .is_some_and(|comment| comment.contains(&whole.start()));
      (begin.get(1).is_none() && !hidden).then(|| (whole.range(), begin[2].to_string()))
    });
    let Some((at, name)) = begin else {
      run.push_str(&RE_STRIP_COMMENT.replacen(rest, 1, ""));
      break;
    };
    run.push_str(&RE_STRIP_COMMENT.replacen(&rest[..at.start], 1, ""));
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
/// Two that read each other decide nothing.
pub(super) fn drop_parts(candidates: &mut Vec<PathBuf>, dir: &Path, confined: bool) {
  if candidates.len() < 2 {
    return;
  }
  let read: Vec<(PathBuf, FxHashSet<PathBuf>)> = candidates
    .iter()
    .map(|file| (canonical_key(file), reads(file, dir, confined).files))
    .collect();
  keep_unless(candidates, |file| {
    let key = canonical_key(file);
    let own = read
      .iter()
      .find(|(other, _)| *other == key)
      .map(|(_, files)| files);
    read.iter().any(|(other, files)| {
      *other != key && files.contains(&key) && !own.is_some_and(|own| own.contains(other))
    })
  });
}

/// A candidate reading a file that is nowhere loses to one that compiles (2104.11299, 1007.0328, 1303.0639, 1603.00954,
/// 2109.13634, 2111.04006, 2309.16886, 2404.00467).
pub(super) fn drop_incomplete(candidates: &mut Vec<PathBuf>, dir: &Path, confined: bool) {
  if candidates.len() > 1 {
    keep_unless(candidates, |file| reads(file, dir, confined).missing);
  }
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
static RE_END_DOCUMENT: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\\end\s*\{document\}").unwrap());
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
    assert!(archives >= 18, "the folders of main-file");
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
  }
}
