//! Main `.tex` discovery for directory inputs.
//!
//! Equivalent to the binary's `--whatsin=directory` mode: given a
//! source directory, return the path of the file the converter should
//! treat as the top-level entrypoint. Lifted from
//! `bin/latexml_oxide.rs` so embedders (e.g. `ar5iv-editor`,
//! `cortex_worker`) can run the same heuristic without shelling out.
//!
//! Detection order:
//!  1. `00README.json` "sources" entry with `usage == "toplevel"` (modern arXiv format).
//!  2. `00README.XXX` line tagged `toplevelfile` (legacy arXiv). The files either form tags `ignore` are no candidates
//!     (Perl `Pack.pm::detect_source` `unlink`s those of the `.XXX`; we filter the list, safer outside a sandbox).
//!  3. Pack.pm-derived likelihood scoring across every `.tex` / `.txt` / `.ltx`, else, as Perl's fallback, every
//!     long-extensioned or extension-less file; where none of these shows a document ([`shows_document`]), the
//!     documents among all other files, of any name by a `\documentclass` in its first 64 KiB. Each file is read line
//!     by line up to the line that decides, a format line not ending the search for its `\input`s. Files another one
//!     reads in are excluded; `\documentclass` / `\documentstyle` and Mac-classic markers boost the score; bibtex /
//!     metafont / %auto-ignore / withdrawal sentinels disqualify. Ties go by depth, a candidate another one reads in,
//!     `.bbl`, `\begin{document}`, a question at the terminal (a missing `\input`, a `\typein`), supplements, pdf
//!     markers, common names, manuals, the alphabet (`main_tex/ties.rs`).
//!
//! Returns the absolute path of the chosen entry as a `PathBuf`. The
//! `Err` arm carries a Perl-canonical `Fatal:invalid:not_tex_source`
//! style message (matching what the binary printed before this lift).

use std::{
  ops::ControlFlow,
  path::{Path, PathBuf},
  sync::LazyLock,
};

use regex::Regex;

mod ties;

/// Discover the main `.tex` file inside `dir`, mirroring the binary's
/// `--whatsin=directory` heuristic. The returned path is rooted at
/// `dir`. Errors carry a human-readable diagnostic on `Fatal:` failure
/// modes (PDF mis-named as TeX, only `%auto-ignore` files, no TeX at
/// all). `confined` is whether the conversion will read confined (OXIDIZED_DESIGN_DIVERGENCES #1183: an archive input,
/// `--paranoid-input`, the cortex worker): then only a file that opens inside `dir` is a candidate or a `.bbl`, and a
/// link leading out of it counts for nothing; unconfined, a link is followed, as Perl's detection does.
pub fn find_main_tex(dir: &Path, confined: bool) -> Result<PathBuf, String> {
  main_tex_in(dir, true, confined)
}

/// [`find_main_tex`]; `report` warns of a `00README` entry outside `dir` ([`readme_entry`]) — the language server's
/// detection passes false, as its warnings would only pile up unreported.
pub fn main_tex_in(dir: &Path, report: bool, confined: bool) -> Result<PathBuf, String> {
  choose_main(dir, report, report, confined)
}

/// [`main_tex_in`]; `report` as there, and `report_follow` logs an `Info:archive:input` where [`follow_inputs`] stops
/// at its cap: [`find_top_level_texs`] has warned of the `00README` entries already, not of that.
fn choose_main(
  dir: &Path,
  report: bool,
  report_follow: bool,
  confined: bool,
) -> Result<PathBuf, String> {
  // Phase I.1: Check 00README.json (2025 arXiv format)
  // Format: { "sources": [{"filename": "main.tex", "usage": "toplevel"}, ...] }
  if let Some(main_path) =
    parse_readme_json(dir, confined).and_then(|name| entry_in(dir, &name, report))
  {
    return Ok(main_path);
  }

  // Phase I.1.2: Check 00README.XXX (legacy arXiv format).
  // `<name> toplevelfile` returns directly, `<name> ignore` is no candidate below (Perl Pack.pm:82-97).
  if let Some(content) = readme_text(dir, "00README.XXX", confined) {
    for line in content.lines() {
      let parts: Vec<&str> = line.split_whitespace().collect();
      if parts.len() >= 2
        && parts[1] == "toplevelfile"
        && let Some(main_path) = entry_in(dir, parts[0], report)
      {
        return Ok(main_path);
      }
    }
  }
  // (arXiv compiles no file its `00README.json` ignores either; Perl does not ask there, Pack.pm:68-80)
  let mut ignored_names = readme_ignored(dir, confined);
  let ignored_by_json = parse_readme_json_all(dir, "ignore", confined);
  ignored_names.extend(ignored_by_json.iter().map(|name| dir.join(name)));

  // Phase I.2: Heuristic detection (ported from arXiv::FileGuess via Pack.pm)
  let mut tex_files: Vec<PathBuf> = Vec::new();
  collect_tex_files(dir, &mut tex_files, Names::Tex, confined);
  if !ignored_names.is_empty() {
    tex_files.retain(|p| !ignored_names.contains(p));
  }
  let candidates_before_pdf_filter = tex_files.len();
  tex_files.retain(|p| !is_pdf_magic(p));
  if tex_files.is_empty() && candidates_before_pdf_filter > 0 {
    return Err(s(
      "Fatal:invalid:not_tex_source PDF magic detected in source file (no TeX-format files in archive)",
    ));
  }
  let fallback = tex_files.is_empty();
  let mut companions = Vec::new();
  if fallback {
    // Perl's fallback names: no extension or a long one (Pack/Dir.pm:47, Pack/Zip.pm:60-63; 0908.4110's bare
    // `birkhoffproofrev1`).
    collect_tex_files(dir, &mut tex_files, Names::Fallback, confined);
    tex_files.retain(|p| !is_pdf_magic(p) && !ignored_names.contains(p));
    (companions, tex_files) = tex_files.into_iter().partition(|p| accompanies(p));
  }
  let unnamed = |names, known: &[PathBuf], accompanying| {
    let mut files = unnamed_files(names, known, &ignored_names, dir, confined);
    files.retain(|p| accompanies(p) == accompanying);
    files
  };
  let mut scores = Scores::default();
  scores.score(&tex_files, dir, u64::MAX);
  let (mut likelihood, mut candidates) = scores.viable(dir, confined);
  if fallback && candidates.is_empty() {
    // arXiv guesses a file's type from its content whatever its name (Perl's passes, Pack.pm:25, Pack/Dir.pm:47, look at
    // names only): when Perl's named passes find no candidate, a LaTeX document under another name is one, as flatex's
    // `main.flt` beside its `main.bbl` (1606.05250, ar5iv issue 537); OXIDIZED_DESIGN_DIVERGENCES #1306. The type guess
    // reads the first `GUESS_CAP` bytes, of a file the mouth would read (a tar holding a `.tex` is none).
    // Guard `tests::a_latex_document_of_any_name_is_a_candidate`.
    let documents = unnamed(Names::Any, &tex_files, false);
    scores.score(&documents, dir, GUESS_CAP);
    tex_files.extend(documents);
    (likelihood, candidates) = scores.viable(dir, confined);
  }
  if !fallback && !scores.had_auto_ignore && scores.documents.is_empty() {
    // No named file shows a document: a `.tex` of macros hides the paper under another name (quant-ph0701082's
    // main.latex, patt-sol9603002's RBCTc, cond-mat9609197's zhoupaper.rev, astro-ph9408078's plain-TeX one), so the
    // passes above are made for the other files, and those that are documents join.
    let mut others = Scores::default();
    let perls = unnamed(Names::Fallback, &tex_files, false);
    others.score(&perls, dir, u64::MAX);
    tex_files.extend(perls);
    let documents = unnamed(Names::Any, &tex_files, false);
    others.score(&documents, dir, GUESS_CAP);
    tex_files.extend(documents);
    scores.join_documents(others);
    (likelihood, candidates) = scores.viable(dir, confined);
  }
  if candidates.is_empty() && (fallback || !scores.had_auto_ignore) {
    // Last, where nothing else is a candidate: a style, a backup or a README.
    scores.score(&companions, dir, u64::MAX);
    tex_files.extend(companions);
    let documents = unnamed(Names::Any, &tex_files, true);
    scores.score(&documents, dir, GUESS_CAP);
    tex_files.extend(documents);
    (likelihood, candidates) = scores.viable(dir, confined);
  }
  if tex_files.is_empty() {
    return Err(s("No .tex files found in directory"));
  }

  if candidates.is_empty() {
    if scores.had_auto_ignore {
      // Perl-faithful: process %auto-ignore sources as normal (the
      // `%` is a comment, the rest is empty → empty XML output, no
      // Fatal). Witness: 2307.10758 (12-byte `%auto-ignore` source) —
      // Perl reports "Conversion complete: No obvious problems"; the
      // old Rust path turned 90 wp4 corpus entries into hard
      // failures (cortex_worker reads this chooser too: 0903.3183, a bare
      // `%auto-ignore`). Prefer the dirname-matching .tex (arxiv convention
      // `<id>/<id>.tex`), else the first available.
      let dir_name = dir.file_name().and_then(|s| s.to_str()).unwrap_or_default();
      let auto_ignore_main = tex_files
        .iter()
        .find(|p| {
          p.file_stem()
            .and_then(|s| s.to_str())
            .is_some_and(|stem| stem == dir_name)
        })
        .cloned()
        .or_else(|| tex_files.first().cloned());
      if let Some(p) = auto_ignore_main {
        return Ok(p);
      }
    }
    return Err(s("No viable .tex files found in directory"));
  }

  let max_score = likelihood[&candidates[0]];
  candidates.retain(|f| (likelihood[f] - max_score).abs() < f32::EPSILON);

  if candidates.len() > 1 {
    let min_depth = candidates
      .iter()
      .map(|f| f.strip_prefix(dir).unwrap_or(f).components().count())
      .min()
      .unwrap_or(0);
    candidates.retain(|f| f.strip_prefix(dir).unwrap_or(f).components().count() == min_depth);
  }

  ties::drop_parts(&mut candidates, dir, confined);

  // OXIDIZED_DESIGN #132 (surpass-perl): the `.bbl`-sibling heuristic runs
  // BEFORE the pdf-`\includegraphics` heuristic — Perl (Pack.pm L197-204)
  // runs them in the opposite order. arXiv requires the compiled `<main>.bbl`
  // to be bundled (BibTeX is not re-run), so a candidate with a matching
  // `.bbl` is the single strongest fingerprint of the real top-level file.
  // Perl's pdf heuristic, run first, silently eliminates a true main that
  // delegates all its figures to `\input`-ed section files (hence carries no
  // direct `\includegraphics`) whenever a shipped class template / how-to /
  // supplement DOES contain an example `\includegraphics{fig.png}`; the `.bbl`
  // tie-break that would have rescued it never gets to run. Ordering `.bbl`
  // first fixes that class. Witnesses (all SHARED-FAILURE vs production Perl,
  // html_feedback autotex issues): 2407.05010 (#1721, IEEEtran how-to),
  // 2409.06957 (#6100, ICLR template), 2409.02543 (#5867, supp.tex),
  // 2406.08688 (#5476, IEEEtran template), 2310.02368 (#4156, IEEE template),
  // 2505.05625 (#4067, supplementary.tex), 2410.12672 (#2369, ICLR template),
  // 2410.01562 (#2224, ICASSP template), 2401.17263 (#442, ICML example_paper),
  // 2403.17719 (#859, rebuttal.tex). When >1 candidate carries a `.bbl` (e.g.
  // 2506.05564, 2401.07129) the set survives and the later heuristics
  // (pdf-include, common-name, alphabetical) still discriminate as before.
  // 2011.11637: arxiv_paper.tex (with its .bbl) beside the CVPR template
  // cvpr.tex, whose `\includegraphics{….pdf}` the pdf filter kept.
  if candidates.len() > 1 {
    let bbl_candidates: Vec<PathBuf> = candidates
      .iter()
      .filter(|f| has_bbl(f, dir, confined))
      .cloned()
      .collect();
    if !bbl_candidates.is_empty() {
      candidates = bbl_candidates;
    }
  }

  // A file with a `\documentclass` and no `\begin{document}` loses to a tied candidate with one (1710.02427,
  // 2501.05096, 1409.3401, 1907.13413, 1501.01918, 1310.8238: a preamble was converted, Fatal `Document:Malformed`;
  // 2407.16897: a guide whose `\input` body pdflatex cannot compile). Without a `.bbl`, a file it reads in may hold
  // the line; with one, only its own (an empirical tie-break). Perl never asks (Pack.pm:128-130); OD #1306.
  if candidates.len() > 1 {
    let bbl_backed = candidates.iter().any(|f| has_bbl(f, dir, confined));
    let documents: Vec<PathBuf> = candidates
      .iter()
      .filter(|f| {
        let follow = follow_inputs(f, dir, confined, !bbl_backed);
        if follow.capped && !follow.opens && report_follow {
          latexml_core::common::error::info_at_session_start(
            "archive",
            "input",
            format!(
              "stopped following the files {} reads in at {FOLLOW_CAP} files or {NAME_CAP} names; it stays a \
               candidate",
              f.display()
            ),
          );
        }
        follow.opens || follow.capped
      })
      .cloned()
      .collect();
    if !documents.is_empty() {
      candidates = documents;
    }
  }
  ties::drop_incomplete(&mut candidates, dir, confined);
  ties::drop_supplements(&mut candidates);

  if candidates.len() > 1 {
    let pdf_candidates: Vec<PathBuf> = candidates
      .iter()
      .filter(|f| has_pdftex_marker(f))
      .cloned()
      .collect();
    if !pdf_candidates.is_empty() {
      candidates = pdf_candidates;
    }
  }

  if candidates.len() > 1 {
    let common: Vec<PathBuf> = candidates
      .iter()
      .filter(|f| {
        f.file_name().is_some_and(|n| {
          let n = n.to_str().unwrap_or("");
          n == "main.tex" || n == "ms.tex" || n == "paper.tex"
        })
      })
      .cloned()
      .collect();
    if !common.is_empty() {
      candidates = common;
    }
  }

  ties::drop_manuals(&mut candidates, dir, confined);
  // The alphabet, as Perl's final tie-break, not a filter on names such as `template`: 2107.07756's
  // `quantum-template.tex` sorts before `quantumarticle.tex`, the paper.
  candidates.sort();
  Ok(
    candidates
      .into_iter()
      .next()
      .expect("non-empty after filtering"),
  )
}

/// Ordered list of top-level `.tex` files: the main document first, then any
/// **Supplementary-Material** documents that ship alongside it. `find_main_tex`
/// returns element 0 of this list; embedders that want to convert the whole
/// submission (main + supplements, appended in order — arXiv's multi-top-level
/// model, [`submit_legacy_differences`]) drive off the full list.
///
/// Detection is deliberately **precision-first / template-safe**. A supplement
/// is admitted only when it is a `\documentclass` file that (a) ships its own
/// matching `.bbl` — arXiv's canonical `ms.tex`+`ms.bbl` / `supplement.tex`+
/// `supplement.bbl` fingerprint, which bundled class *templates* do not have —
/// and (b) self-identifies as supplementary by `\title` or filename
/// (`supplement`/`supporting`/`supplemental`/`appendix`/`SI`/`SM`). Both gates
/// together keep a messy bundle's template from ever being mistaken for a
/// second document. An explicit `00README` listing two or more top-level files
/// overrides the heuristic (author intent), still ordered main-first.
///
/// Conservative residual: a supplement bundled *without* its own `.bbl`, or one
/// that does not self-identify, is not auto-detected.
///
/// [`submit_legacy_differences`]: https://info.arxiv.org/help/submit_legacy_differences.html
/// `confined` as for [`find_main_tex`].
pub fn find_top_level_texs(dir: &Path, confined: bool) -> Result<Vec<PathBuf>, String> {
  // An explicit multi-file 00README designation wins over the heuristic.
  let explicit = explicit_top_levels(dir, confined);
  if explicit.len() >= 2 {
    return Ok(order_main_first(explicit, dir));
  }
  // `explicit_top_levels` has warned of every `00README` entry outside `dir` already.
  let main = choose_main(dir, false, true, confined)?;
  // The set of `.bbl`-backed top-level documents at the main's depth — arXiv's
  // multi-top-level fingerprint. Include `main` even if it ships no `.bbl`
  // (inline bibliography) so a `.bbl`-backed supplement can still attach to it.
  let mut set = top_level_bbl_docs(dir, &main, confined);
  // (a file the main reads in is printed there: 1902.03515's appendix_1.tex)
  set.retain(|f| f == &main || !ties::reads_in(&main, f, dir, confined));
  if !set.contains(&main) {
    set.push(main.clone());
  }
  // Split into the single true main (the lone non-supplement) and supplements.
  // This is done over the whole set rather than trusting `find_main_tex`'s
  // alphabetical tie-break, which can pick a supplement (e.g. `Appendix.tex`
  // sorts before `Note.tex`) when two `.bbl` documents are otherwise level.
  let (mut supps, mains): (Vec<PathBuf>, Vec<PathBuf>) =
    set.into_iter().partition(|f| is_supplement(f));
  if mains.len() == 1 && !supps.is_empty() {
    supps.sort();
    supps.dedup();
    let mut tops = mains;
    tops.extend(supps);
    return Ok(tops);
  }
  // No clean 1-main + supplements split → single-file (unchanged behavior).
  Ok(vec![main])
}

// ---------------------------------------------------------------------------
// Internal helpers.
// ---------------------------------------------------------------------------

fn s(msg: &str) -> String { msg.to_string() }

/// Perl `detect_source`'s likelihood scores (`%Main_TeX_likelihood`, Util/Pack.pm:101-176) and its `\input` vetoes.
#[derive(Default)]
struct Scores {
  /// Score 0-3 of each file read.
  likelihood:      rustc_hash::FxHashMap<PathBuf, f32>,
  /// (vetoed_path, vetoer_path): which of these hold, [`Scores::viable`] says.
  vetoed:          Vec<(PathBuf, PathBuf)>,
  /// The files with a `\begin{document}` line: a driver whose veto holds whatever the scores, as Perl's every veto
  /// does (Pack.pm:180-182) — its `\input{preamble}` names the `\documentclass` file, which outscores it (1402.3465,
  /// 2503.12837, 1505.07539, hep-th0609123: the preamble was converted, Fatal `Document:Malformed`). The wrapper of
  /// 2307.13586 has none. Guard `tests::driver_vetoes_the_preamble_it_inputs`.
  drivers:         rustc_hash::FxHashSet<PathBuf>,
  had_auto_ignore: bool,
  /// The files scoring above 0 that show a document: [`shows_document`], or a score that says so (`\input amstex`).
  documents:       rustc_hash::FxHashSet<PathBuf>,
}

/// The score of a file with a `\documentclass` line.
const CLASSED: f32 = 3.0;
/// The score of a plain-TeX file that ends its job (`\end`, `\bye` at a line's start) or reads AmSTeX: with less, a
/// file of another name is no document.
const ENDS_ITS_JOB: f32 = 2.0;

/// Does `line` hold a sign of a document outside its comments: `\begin{document}`, a class line anywhere, AmSTeX's
/// `\enddocument`, plain TeX's `\bye` or the primitive `\end`? LaTeX's `\end{…}` is none, nor an `\end` that macros
/// take for a delimiter (`\ifx\end#1`: astro-ph9408078's jnl_ref.tex).
fn shows_document(line: &str) -> bool {
  RE_DOCUMENT_SIGN.find_iter(line).any(|sign| {
    let before = line[..sign.start()].rsplit('\r').next();
    before.is_some_and(|before| ties::comment_of(before).is_none())
  })
}

/// Is the file, by its name, one that comes with a paper: a style or its source, a backup, a README? Its class line is
/// an example's or an older paper's: it is asked only where nothing else is a candidate (2611.04420's vruler.sty).
fn accompanies(path: &Path) -> bool {
  let name = path.file_name().unwrap_or_default().to_string_lossy();
  RE_ACCOMPANIES.is_match(&name)
}

impl Scores {
  /// The files of `other` that are documents join these, with what they read in.
  fn join_documents(&mut self, other: Scores) {
    let document = |file: &PathBuf| {
      other
        .likelihood
        .get(file)
        .is_some_and(|score| *score >= ENDS_ITS_JOB)
    };
    self
      .vetoed
      .extend(other.vetoed.iter().filter(|(_, by)| document(by)).cloned());
    for (mine, others) in [
      (&mut self.drivers, &other.drivers),
      (&mut self.documents, &other.documents),
    ] {
      mine.extend(others.iter().filter(|file| document(file)).cloned());
    }
    let joined = other.likelihood.iter().filter(|(file, _)| document(file));
    self
      .likelihood
      .extend(joined.map(|(file, score)| (file.clone(), *score)));
  }

  /// Score `files`, each read line by line up to its first decisive line (Perl's `while (<$FH>) … last`) and at most
  /// `limit` bytes.
  fn score(&mut self, files: &[PathBuf], dir: &Path, limit: u64) {
    for tex_file in files {
      let mut maybe_tex = false;
      let mut maybe_tex_priority = false;
      let mut maybe_tex_priority2 = false;
      let mut score: Option<f32> = None;
      let mut document = false;
      let opened = scan_lines(tex_file, limit, |lineno1, raw_line| {
        document = document || shows_document(raw_line);
        // A format line has decided: Perl stops there (Pack.pm:122-154), but the file still reads in what it names
        // (math9606220's `%&plain` then `\input oldamstex`, hep-th9111038's `\input phyzzx` then `\input refer.tex`).
        if score.is_some() {
          let line = RE_STRIP_COMMENT.replacen(raw_line, 1, "");
          if RE_BEGIN_DOCUMENT.is_match(&line) {
            self.drivers.insert(tex_file.clone());
          }
          if let Some(cap) = RE_INPUT_INCLUDE.captures(&line) {
            self
              .vetoed
              .push((input_path(tex_file, dir, &cap[1]), tex_file.clone()));
          }
          return if RE_UUENCODE.is_match(raw_line) {
            ControlFlow::Break(())
          } else {
            ControlFlow::Continue(())
          };
        }
        let mut decide = |value: f32| {
          score = Some(value);
          ControlFlow::Break(())
        };
        // Perl L117-120: early-line checks (first 10-12 lines)
        if lineno1 <= 10
          && (RE_AUTOIGNORE.is_match(raw_line)
            || RE_TEXINFO.is_match(raw_line)
            || RE_AUTOINCLUDE.is_match(raw_line))
        {
          if RE_AUTOIGNORE.is_match(raw_line) {
            self.had_auto_ignore = true;
          }
          return decide(0.0);
        }
        if lineno1 <= 12
          && let Some(cap) = RE_FORMAT_HINT.captures(raw_line)
        {
          let fmt = &cap[1];
          if matches!(fmt, "latex209" | "biglatex" | "latex" | "LaTeX") {
            return decide(CLASSED);
          }
          score = Some(1.0);
          return ControlFlow::Continue(());
        }
        // Perl L128: strip ONE `%`-comment up to the next `\r`. `\r`-aware
        // so bare-`\r` line-ended files (read as one big "line" in Perl
        // because `$/=\n`) preserve subsequent `\r\documentclass` chunks.
        let stripped: std::borrow::Cow<str> = RE_STRIP_COMMENT.replacen(raw_line, 1, "");
        let line: &str = &stripped;

        if RE_DOCCLASS.is_match(line) {
          return decide(CLASSED);
        }
        if RE_MAYBE_TEX.is_match(line) {
          maybe_tex = true;
        }
        if RE_BEGIN_DOCUMENT.is_match(line) {
          self.drivers.insert(tex_file.clone());
        }
        // Perl L133-148: \input/\include → veto the included file
        if let Some(cap) = RE_INPUT_INCLUDE.captures(line) {
          maybe_tex = true;
          if RE_AMSTEX.is_match(&cap[1]) {
            score = Some(ENDS_ITS_JOB);
            return ControlFlow::Continue(());
          }
          self
            .vetoed
            .push((input_path(tex_file, dir, &cap[1]), tex_file.clone()));
        }
        if RE_END_BYE.is_match(line) {
          maybe_tex_priority = true;
        }
        if RE_END_BYE2.is_match(line) {
          maybe_tex_priority2 = true;
        }
        if RE_MAC_TEX.is_match(line) {
          score = Some(1.0);
          return ControlFlow::Continue(());
        }
        if RE_METAFONT.is_match(line) || RE_BIBTEX.is_match(raw_line) {
          return decide(0.0);
        }
        if RE_UUENCODE.is_match(raw_line) {
          return decide(if maybe_tex_priority {
            ENDS_ITS_JOB
          } else if maybe_tex {
            1.0
          } else {
            0.0
          });
        }
        if RE_WITHDRAWN.is_match(line) {
          return decide(0.0);
        }
        ControlFlow::Continue(())
      });
      if !opened {
        continue;
      }
      let score = score.unwrap_or(if maybe_tex_priority {
        ENDS_ITS_JOB
      } else if maybe_tex_priority2 {
        1.5
      } else if maybe_tex {
        1.0
      } else {
        0.0
      });
      if score > 0.0 && (document || score >= ENDS_ITS_JOB) {
        self.documents.insert(tex_file.clone());
      }
      self.likelihood.insert(tex_file.clone(), score);
    }
  }

  /// The scores once the vetoes hold (Pack.pm:180-182), and the files scoring above 0, best first. A reader vetoes
  /// what scores no higher (2307.13586), and a file with no class line wherever TeX comes to it (1007.3522's tables.tex).
  /// In a ring no file is a part, but a driver's; a file scoring 0 reads none: so one is always left.
  fn viable(
    &self,
    dir: &Path,
    confined: bool,
  ) -> (rustc_hash::FxHashMap<PathBuf, f32>, Vec<PathBuf>) {
    let score = |file: &PathBuf| self.likelihood.get(file).copied().unwrap_or(0.0);
    let readers = Readers::of(&self.vetoed);
    let mut opened = rustc_hash::FxHashMap::default();
    let mut likelihood = self.likelihood.clone();
    for (vetee, vetoer) in &self.vetoed {
      if vetee == vetoer || score(vetoer) <= 0.0 || score(vetee) <= 0.0 {
        continue;
      }
      if score(vetoer) < ENDS_ITS_JOB && self.documents.contains(vetee) && is_run_note(vetoer) {
        likelihood.remove(vetoer);
        continue;
      }
      let driver = self.drivers.contains(vetoer);
      if !(driver && !self.drivers.contains(vetee)) && readers.reads_back(vetee, vetoer) {
        continue;
      }
      let no_higher = score(vetoer) >= score(vetee);
      let holds = driver
        || no_higher && (score(vetee) >= CLASSED || !self.documents.contains(vetee))
        || score(vetee) < CLASSED
          && opened
            .entry(vetoer)
            .or_insert_with(|| ties::Opened::by(vetoer, dir, confined))
            .comes_to(vetee, self.documents.contains(vetoer));
      if holds {
        likelihood.remove(vetee);
      }
    }
    let mut candidates: Vec<PathBuf> = likelihood
      .keys()
      .filter(|f| likelihood[*f] > 0.0)
      .cloned()
      .collect();
    candidates.sort_by(|a, b| likelihood[b].partial_cmp(&likelihood[a]).unwrap());
    (likelihood, candidates)
  }
}

/// Who reads what, by the `vetoed` pairs: a file's `\input`s, each as often as it stands there.
struct Readers<'a> {
  reads: rustc_hash::FxHashMap<&'a PathBuf, Vec<&'a PathBuf>>,
  read:  rustc_hash::FxHashSet<&'a PathBuf>,
}

impl<'a> Readers<'a> {
  fn of(vetoed: &'a [(PathBuf, PathBuf)]) -> Self {
    let mut reads: rustc_hash::FxHashMap<_, Vec<_>> = rustc_hash::FxHashMap::default();
    for (file, reader) in vetoed {
      reads.entry(reader).or_default().push(file);
    }
    let read = vetoed.iter().map(|(file, _)| file).collect();
    Self { reads, read }
  }

  /// Does `file` read `reader` in, itself or through the files it reads?
  fn reads_back(&self, file: &PathBuf, reader: &PathBuf) -> bool {
    if !self.reads.contains_key(file) || !self.read.contains(reader) {
      return false;
    }
    let mut seen = rustc_hash::FxHashSet::default();
    let mut pending = vec![file];
    while let Some(file) = pending.pop() {
      for &read in self.reads.get(file).into_iter().flatten() {
        if read == reader {
          return true;
        }
        if seen.insert(read) {
          pending.push(read);
        }
      }
    }
    false
  }
}

/// A `.txt` whose only TeX is one `\input` says how to run the file it names ("at the prompt type `\input paper`"): it
/// is neither its reader nor a paper.
fn is_run_note(path: &Path) -> bool {
  let mut inputs = 0;
  path
    .extension()
    .is_some_and(|extension| extension.eq_ignore_ascii_case("txt"))
    && !any_line(path, u64::MAX, |_, line| {
      let line = RE_STRIP_COMMENT.replacen(line, 1, "");
      let named = RE_CONTROL_WORD.find_iter(&line);
      let other = named.filter(|word| word.as_str() != r"\input").count() > 0;
      inputs += line.matches(r"\input").count();
      (other || inputs > 1).then_some(true)
    })
    && inputs == 1
}

/// The files of `dir` beside `known` that a pass over `names` takes: those the mouth would read, with a backslash in
/// their first [`GUESS_CAP`] bytes (a folder of data files costs no scoring), of any name with a class line there.
fn unnamed_files(
  names: Names,
  known: &[PathBuf],
  ignored: &rustc_hash::FxHashSet<PathBuf>,
  dir: &Path,
  confined: bool,
) -> Vec<PathBuf> {
  let known: rustc_hash::FxHashSet<&PathBuf> = known.iter().collect();
  let mut files = Vec::new();
  collect_tex_files(dir, &mut files, names, confined);
  files.retain(|p| {
    !known.contains(p)
      && !ignored.contains(p)
      && !is_pdf_magic(p)
      && head_has_backslash(p)
      && !latexml_core::mouth::appears_binary(p)
      && (!matches!(names, Names::Any) || file_has_documentclass(p, GUESS_CAP))
  });
  files
}

/// Is there a backslash in the file's first [`GUESS_CAP`] bytes?
fn head_has_backslash(path: &Path) -> bool {
  use std::io::Read;
  let mut head = Vec::new();
  std::fs::File::open(path)
    .and_then(|file| file.take(GUESS_CAP).read_to_end(&mut head))
    .is_ok_and(|_| head.contains(&b'\\'))
}

/// The file an `\input{name}` in `tex_file` names, as Perl's veto resolves it (Pack.pm:141-147): `.tex` added to a
/// name with no dot, beside `tex_file`.
fn input_path(tex_file: &Path, dir: &Path, name: &str) -> PathBuf {
  let name = if name.contains('.') {
    name.to_string()
  } else {
    name.trim_end().to_string() + ".tex"
  };
  tex_file.parent().unwrap_or(dir).join(name)
}

/// The most of one line a content test holds: a longer line (a binary file with no newline) is read on and cut there.
const LINE_CAP: usize = 4 << 20;
/// The bytes the any-name pass reads of a file to guess its type, as arXiv's type guess reads a file's head.
const GUESS_CAP: u64 = 64 << 10;

/// Read the file `path` line by line (`\n`, a `\r\n` taken whole, as `str::lines`), lossily decoded, up to `limit`
/// bytes, until `visit` breaks, as Perl's `while (<$FH>) { … last }`; the memory held is one line of at most
/// `LINE_CAP` bytes. False when the file does not open.
fn scan_lines(
  path: &Path,
  limit: u64,
  mut visit: impl FnMut(usize, &str) -> ControlFlow<()>,
) -> bool {
  use std::io::{BufRead, Read};
  let Ok(file) = std::fs::File::open(path) else {
    return false;
  };
  let mut reader = std::io::BufReader::new(file.take(limit));
  let mut line: Vec<u8> = Vec::new();
  let mut lineno = 0;
  loop {
    line.clear();
    match (&mut reader)
      .take(LINE_CAP as u64 + 1)
      .read_until(b'\n', &mut line)
    {
      Ok(0) | Err(_) => return true,
      Ok(_) => {},
    }
    if line.last() == Some(&b'\n') {
      line.pop();
      if line.last() == Some(&b'\r') {
        line.pop();
      }
    } else if line.len() > LINE_CAP {
      line.truncate(LINE_CAP);
      let _ = reader.skip_until(b'\n');
    }
    lineno += 1;
    if visit(lineno, &String::from_utf8_lossy(&line)).is_break() {
      return true;
    }
  }
}

/// The file `name` a `00README` marks top-level, inside `dir`; `None` when it is not a file (`.`, a folder), or, with a
/// `Warning:archive:path`, when `name` is absolute, has a `..` or resolves outside `dir` (Perl `Util/Pack.pm`
/// `detect_source` L78, L93; OXIDIZED_DESIGN_DIVERGENCES #1166).
pub fn readme_entry(dir: &Path, name: &str) -> Option<PathBuf> { entry_in(dir, name, true) }

/// [`readme_entry`], warning only when `report`.
fn entry_in(dir: &Path, name: &str, report: bool) -> Option<PathBuf> {
  use std::path::Component;
  let climbs = Path::new(name).components().any(|c| {
    matches!(
      c,
      Component::ParentDir | Component::RootDir | Component::Prefix(_)
    )
  });
  let path = dir.join(name);
  if !climbs && !path.is_file() {
    return None;
  }
  let inside = !climbs && latexml_core::util::pathname::opens_inside(&path, dir) == Some(true);
  if inside {
    return Some(path);
  }
  if report {
    latexml_core::common::error::warn_at_session_start(
      "archive",
      "path",
      format!(
        "the 00README names '{name}' as a top-level file outside the source directory; ignored"
      ),
    );
  }
  None
}

/// All files a `00README.json`/`00README.XXX` explicitly marks as top-level, in
/// listed order, restricted to those that exist (main-first ordering applied by
/// the caller). Empty when there is no explicit designation.
fn explicit_top_levels(dir: &Path, confined: bool) -> Vec<PathBuf> {
  let mut out: Vec<PathBuf> = Vec::new();
  for name in parse_readme_json_all(dir, "toplevel", confined) {
    if let Some(p) = readme_entry(dir, &name)
      && !out.contains(&p)
    {
      out.push(p);
    }
  }
  if let Some(content) = readme_text(dir, "00README.XXX", confined) {
    for line in content.lines() {
      let parts: Vec<&str> = line.split_whitespace().collect();
      if parts.len() >= 2
        && parts[1] == "toplevelfile"
        && let Some(p) = readme_entry(dir, parts[0])
        && !out.contains(&p)
      {
        out.push(p);
      }
    }
  }
  out
}

/// The set of `.bbl`-backed top-level documents at `main`'s depth: `\document`-
/// class files that carry their own sibling `.bbl` (arXiv's own top-level
/// fingerprint, which bundled templates lack), excluding `%auto-ignore` and
/// `00README` `ignore` files. `main` itself is included when it qualifies.
fn top_level_bbl_docs(dir: &Path, main: &Path, confined: bool) -> Vec<PathBuf> {
  let main_depth = main.strip_prefix(dir).unwrap_or(main).components().count();
  let ignored = readme_ignored(dir, confined);
  let mut tex_files: Vec<PathBuf> = Vec::new();
  collect_tex_files(dir, &mut tex_files, Names::Tex, confined);
  tex_files
    .into_iter()
    .filter(|f| f.strip_prefix(dir).unwrap_or(f).components().count() == main_depth)
    .filter(|f| !ignored.contains(f))
    .filter(|f| !has_auto_ignore(f))
    .filter(|f| has_bbl(f, dir, confined))
    .filter(|f| file_has_documentclass(f, u64::MAX))
    .collect()
}

/// Files a `00README.XXX` marks `ignore` (Perl `Pack.pm` `unlink`s them; we
/// exclude by set — see `find_main_tex`).
fn readme_ignored(dir: &Path, confined: bool) -> rustc_hash::FxHashSet<PathBuf> {
  let mut ignored = rustc_hash::FxHashSet::default();
  if let Some(content) = readme_text(dir, "00README.XXX", confined) {
    for line in content.lines() {
      let parts: Vec<&str> = line.split_whitespace().collect();
      if parts.len() >= 2 && parts[1] == "ignore" {
        ignored.insert(dir.join(parts[0]));
      }
    }
  }
  ignored
}

/// Whether one of the file's first 10 lines carries the `%auto-ignore` marker
/// (arXiv: keep in the bundle, do not process — `submit_legacy_differences`).
fn has_auto_ignore(path: &Path) -> bool {
  any_line(path, u64::MAX, |lineno, line| {
    (lineno > 10)
      .then_some(false)
      .or(RE_AUTOIGNORE.is_match(line).then_some(true))
  })
}

/// Whether `test` says yes of a line of the file, read as [`scan_lines`] does up to `limit` bytes; `test` answers
/// `Some` to stop there.
fn any_line(path: &Path, limit: u64, mut test: impl FnMut(usize, &str) -> Option<bool>) -> bool {
  let mut found = false;
  scan_lines(path, limit, |lineno, line| match test(lineno, line) {
    Some(answer) => {
      found = answer;
      ControlFlow::Break(())
    },
    None => ControlFlow::Continue(()),
  });
  found
}

/// Order a set of top-level files main-first: any file that looks like a
/// supplement goes last (arXiv-alphanumeric within each group); among the
/// non-supplements a `main`/`ms`/`paper` common name is promoted to the front.
fn order_main_first(mut files: Vec<PathBuf>, _dir: &Path) -> Vec<PathBuf> {
  files.sort();
  files.dedup();
  let (supps, mut mains): (Vec<PathBuf>, Vec<PathBuf>) =
    files.into_iter().partition(|f| is_supplement(f));
  if let Some(pos) = mains.iter().position(|f| is_common_main_name(f)) {
    let m = mains.remove(pos);
    mains.insert(0, m);
  }
  mains.extend(supps);
  mains
}

/// Whether the file names itself `main.tex` / `ms.tex` / `paper.tex` (the same
/// common-name set the single-file heuristic prefers).
fn is_common_main_name(path: &Path) -> bool {
  path
    .file_name()
    .and_then(|n| n.to_str())
    .is_some_and(|n| n == "main.tex" || n == "ms.tex" || n == "paper.tex")
}

/// A top-level `.tex` reads as Supplementary Material when its filename or its `\title` announces it
/// ([`says_supplement`]), or its name by a delimited `SI`/`SM`. Asked of a directory's several documents; between two
/// candidate main files the short form alone is no evidence (`ties::drop_supplements`).
fn is_supplement(path: &Path) -> bool {
  path
    .file_stem()
    .and_then(|s| s.to_str())
    .is_some_and(|stem| RE_SUPP_SHORT_NAME.is_match(stem))
    || says_supplement(path)
}

/// Does the file's name (`supplement`, `supporting`, `appendix`) or `\title` say that it is a supplement? A title says
/// so by what it is, not by what it mentions ([`title_announces_supplement`]).
fn says_supplement(path: &Path) -> bool {
  if let Some(stem) = path.file_stem().and_then(|s| s.to_str())
    && RE_SUPP_NAME.is_match(stem)
  {
    return true;
  }
  first_title(path).is_some_and(|title| title_announces_supplement(&title))
}

/// Is `title` a supplement's? Its own words decide, not a `\footnote` or `\thanks` on it; and the word must be the
/// title's subject, not something the paper comes with ("with an appendix by …", "and an appendix on …": 2103.11207)
/// nor a journal's name ("Supplement Series": astro-ph9901175).
fn title_announces_supplement(title: &str) -> bool {
  let own = RE_TITLE_NOTE.split(title).next().unwrap_or_default();
  RE_SUPP_TITLE.is_match(&RE_SUPP_MENTION.replace_all(own, " "))
}

/// True when the file defines a `\documentclass`/`\documentstyle` (i.e. is a
/// top-level document, not an `\input`-ed fragment) in its first `limit` bytes.
fn file_has_documentclass(path: &Path, limit: u64) -> bool {
  any_line(path, limit, |_, l| {
    RE_DOCCLASS
      .is_match(&RE_STRIP_COMMENT.replacen(l, 1, ""))
      .then_some(true)
  })
}

/// What [`follow_inputs`] found of a candidate.
#[derive(Debug, Default, PartialEq, Eq)]
struct Follow {
  /// An uncommented line opens `\begin{document}`.
  opens:  bool,
  /// The files read, the candidate included.
  read:   usize,
  /// [`FOLLOW_CAP`] files were read and more were left to read, or [`NAME_CAP`] names and more were left to look
  /// up: the files read so far are followed, and the candidate is undecided unless `opens`.
  capped: bool,
}

/// Whether an uncommented line of the file opens `\begin{document}`, or, `through_inputs`, a line of a file it reads in
/// by `\input`, `\include`, `\InputIfFileExists`, `\@input`, `\import`, `\subimport` or `\subfile`, followed
/// `INPUT_DEPTH` files deep and resolved as pdflatex opens it ([`tex_input`]); `confined`, only a file that opens
/// inside `dir` is read. The files are read in TeX's order, a file's inputs before the lines after it; each once,
/// however its path is spelled (`a/../x`, `./x`, a link: its canonical path), its inputs followed from the shallowest
/// depth it is met; at most [`FOLLOW_CAP`] files and [`NAME_CAP`] names.
fn follow_inputs(path: &Path, dir: &Path, confined: bool, through_inputs: bool) -> Follow {
  // TeX resolves an `\input` name from the folder it runs in, the candidate's own.
  let root = path.parent().unwrap_or(dir);
  let mut follow = Follow::default();
  // Each file read: the shallowest depth it is met at, and the names it reads in (`lists`). A file met higher up than
  // before is not read again; its names are queued again, for the files below it the depth cap stopped
  // (`\input{a}` reaching `d` four deep, then `\input{d}`).
  let mut read_at: rustc_hash::FxHashMap<PathBuf, (usize, usize)> =
    rustc_hash::FxHashMap::default();
  let mut lists: Vec<Vec<ReadIn>> = Vec::new();
  let read_above =
    |read_at: &rustc_hash::FxHashMap<PathBuf, (usize, usize)>, key: &Path, depth: usize| {
      read_at.get(key).is_some_and(|&(seen, _)| seen <= depth)
    };
  let mut names = 0;
  let mut pending = vec![(
    canonical_key(path),
    path.to_path_buf(),
    root.to_path_buf(),
    0,
  )];
  while let Some((key, file, base, depth)) = pending.pop() {
    let list = match read_at.get_mut(&key) {
      Some((seen, _)) if *seen <= depth => continue,
      Some((seen, list)) => {
        *seen = depth;
        *list
      },
      None => {
        if follow.read == FOLLOW_CAP {
          follow.capped = true;
          break;
        }
        follow.read += 1;
        // The file's names, each once, in TeX's order, at every depth (a file met again higher up follows them); a
        // line repeated costs no lookup. Past `NAME_CAP` names, those collected are still followed.
        let mut inputs: Vec<ReadIn> = Vec::new();
        let mut named = rustc_hash::FxHashSet::default();
        follow.opens = any_line(&file, u64::MAX, |_, line| {
          let line = RE_STRIP_COMMENT.replacen(line, 1, "");
          if through_inputs && !follow.capped {
            for read_in in read_ins(&line) {
              if named.contains(&read_in) {
                continue;
              }
              if names == NAME_CAP {
                follow.capped = true;
                break;
              }
              names += 1;
              named.insert(read_in.clone());
              inputs.push(read_in);
            }
          }
          RE_BEGIN_DOCUMENT.is_match(&line).then_some(true)
        });
        lists.push(inputs);
        read_at.insert(key, (depth, lists.len() - 1));
        lists.len() - 1
      },
    };
    if follow.opens {
      break;
    }
    if depth >= INPUT_DEPTH {
      continue;
    }
    let mut queued = rustc_hash::FxHashSet::default();
    let mut next = Vec::new();
    for read_in in &lists[list] {
      let (bases, name, from) = read_in.lookup(&base, root);
      if let Some(input) = tex_input(&bases, &name, dir, confined) {
        let key = canonical_key(&input);
        if !read_above(&read_at, &key, depth + 1) && queued.insert(key.clone()) {
          next.push((key, input, from, depth + 1));
        }
      }
    }
    pending.extend(next.into_iter().rev());
  }
  follow
}

/// The path that names a file however it is spelled (`a/../x`, `./x`, a link), else the path as given.
fn canonical_key(file: &Path) -> PathBuf {
  std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf())
}

/// How many files deep [`follow_inputs`] follows the files a candidate reads in.
const INPUT_DEPTH: usize = 4;
/// The most distinct files [`follow_inputs`] reads for one candidate; a candidate it stops at is undecided and stays
/// one, with an `Info:archive:input`.
const FOLLOW_CAP: usize = 256;
/// The most names [`follow_inputs`] collects for one candidate, each distinct name of a file once; past it the names
/// collected are still followed, and the candidate is undecided unless a file read opens the document.
const NAME_CAP: usize = 65_536;

/// A file a line reads in, as written.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum ReadIn {
  /// `\input`, `\include`, `\InputIfFileExists`, `\@input`: the name.
  Input(String),
  /// `\import{d}{f}`, or with `sub`, `\subimport{d}{f}`: the folder and the name.
  Import {
    sub:    bool,
    folder: String,
    name:   String,
  },
  /// `\subfile{f}`: the name.
  Subfile(String),
}

impl ReadIn {
  /// The folders to look the name up in, the name, and the folder the file's own reads resolve from: `\input` and its
  /// kin from `base`, then `root`; `\import{d}{f}` from `root`/d, `\subimport{d}{f}` from `base`/d and `\subfile{f}`
  /// from `base`, each then reading from the folder it names (`\import@path`, import.sty:82-93). `\subfile` from `root`
  /// too, as the conversion finds it (2008.07611; the subfiles.sty of TeX Live 2025 does not).
  fn lookup(&self, base: &Path, root: &Path) -> (Vec<PathBuf>, String, PathBuf) {
    let both = || {
      if base == root {
        vec![root.to_path_buf()]
      } else {
        vec![base.to_path_buf(), root.to_path_buf()]
      }
    };
    match self {
      ReadIn::Input(name) => (both(), name.clone(), base.to_path_buf()),
      ReadIn::Import { sub, folder, name } => {
        let from = if *sub { base } else { root }.join(folder);
        (vec![from.clone()], name.clone(), from)
      },
      ReadIn::Subfile(name) => {
        let from = base.join(name).parent().unwrap_or(base).to_path_buf();
        (both(), name.clone(), from)
      },
    }
  }
}

/// The files `line` reads in, in the order it reads them.
fn read_ins(line: &str) -> Vec<ReadIn> {
  read_ins_at(line)
    .into_iter()
    .map(|(_, read_in)| read_in)
    .collect()
}

/// [`read_ins`], each with the place in `line` where its command starts.
fn read_ins_at(line: &str) -> Vec<(usize, ReadIn)> {
  let mut found: Vec<(usize, ReadIn)> = Vec::new();
  for cap in RE_READ_IN.captures_iter(line) {
    let name = match cap.get(2) {
      // `\input{{f}}` opens `f`: `\set@curr@file` reads the name through `\@firstofone` (latex.ltx:9654-9660).
      Some(braced) => tex_file_name(&first_of_one(braced.as_str())),
      None => tex_file_name(cap.get(3).map_or("", |m| m.as_str())),
    };
    // `\include{f}` drops a `.tex` from `f` (`\@strip@tex@ext`); before `\begin{document}`, where the follower meets
    // it, it then reads `f` as `\input` does (latex.ltx `\@include`'s `\@nodocument` branch, `\@input@{#1}`).
    let name = match name.strip_suffix(".tex") {
      Some(stem) if cap.get(1).is_some() => stem.to_string(),
      _ => name,
    };
    found.push((cap.get(0).map_or(0, |m| m.start()), ReadIn::Input(name)));
  }
  for cap in RE_IMPORT.captures_iter(line) {
    found.push((cap.get(0).map_or(0, |m| m.start()), ReadIn::Import {
      sub:    cap.get(1).is_some(),
      folder: tex_file_name(&cap[2]),
      name:   tex_file_name(&cap[3]),
    }));
  }
  for cap in RE_SUBFILE.captures_iter(line) {
    found.push((
      cap.get(0).map_or(0, |m| m.start()),
      ReadIn::Subfile(tex_file_name(&cap[1])),
    ));
  }
  found.sort_by_key(|(start, _)| *start);
  found
}

/// A braced name as `\@firstofone` reads it: a leading group loses its braces (`{body}.sec` is `body.sec`).
fn first_of_one(name: &str) -> String {
  let trimmed = name.trim_start();
  if let Some(group) = trimmed.strip_prefix('{')
    && let Some(close) = group.find('}')
  {
    format!("{}{}", &group[..close], &group[close + 1..])
  } else {
    name.to_string()
  }
}

/// The name TeX opens for a file name as written: its quotes dropped and the blanks around it (latex.ltx
/// `\set@curr@file`'s `\unquote@name`; tex.web §526 skips the leading blanks), the blanks inside kept.
fn tex_file_name(written: &str) -> String { written.replace('"', "").trim().to_string() }

/// kpathsea's suffixes of the `tex` format, its `.tex` and the alternates (the table the `kpathsea` crate dumped from
/// TeX Live 2025's libkpathsea, `kpathsea-0.3.6/src/lib.rs:550-551`, format 26): a name ending in one is opened as it
/// is, any other first with `.tex` added (texmf.cnf `try_std_extension_first`). Case matters: `x.TEX` opens
/// `x.TEX.tex` first.
const KPSE_TEX_SUFFIXES: [&str; 9] = [
  ".tex", ".sty", ".cls", ".fd", ".aux", ".bbl", ".def", ".clo", ".ldf",
];

/// The file the conversion opens for `\input{name}` from `bases`: `name` when it ends in a suffix of
/// [`KPSE_TEX_SUFFIXES`], else `name.tex` before `name`; the first that is a file, else the first that is one in
/// another letter case (`pathname::find`'s second pass; 2212.01042). `confined`, one that opens inside `dir`.
fn tex_input(bases: &[PathBuf], name: &str, dir: &Path, confined: bool) -> Option<PathBuf> {
  use latexml_core::util::pathname;
  if name.is_empty() {
    return None;
  }
  let names: &[String] = if KPSE_TEX_SUFFIXES
    .iter()
    .any(|suffix| name.ends_with(suffix))
  {
    &[name.to_string()]
  } else {
    &[format!("{name}.tex"), name.to_string()]
  };
  let inputs = || {
    bases
      .iter()
      .flat_map(|base| names.iter().map(move |name| base.join(name)))
  };
  inputs()
    .find(|input| opens_in(input, dir, confined) && input.is_file())
    .or_else(|| {
      // (a name that leaves the source by its spelling lists no folder: `\input{/etc/Hostname}`)
      inputs()
        .filter(|input| {
          !confined || pathname::named_inside(&input.to_string_lossy(), &dir.to_string_lossy())
        })
        .filter_map(|input| pathname::in_another_case(input.to_str()?))
        .map(PathBuf::from)
        .find(|input| opens_in(input, dir, confined))
    })
}

/// The text of the first non-commented `\title{…}` / `\icmltitle{…}` in the
/// file (up to ~120 chars), for supplement classification.
fn first_title(path: &Path) -> Option<String> {
  // Strip `%`-comments line-by-line so a commented template placeholder title
  // (`%% \title{Title}`) does not count. Witness 2402.13498 (elsarticle).
  // A `.bbl`-backed top-level document, which the conversion reads whole too.
  let mut stripped = String::new();
  if !scan_lines(path, u64::MAX, |lineno, line| {
    if lineno > 1 {
      stripped.push('\n');
    }
    stripped.push_str(&RE_STRIP_COMMENT.replacen(line, 1, ""));
    ControlFlow::Continue(())
  }) {
    return None;
  }
  RE_TITLE_ARG
    .captures(&stripped)
    .map(|c| c[1].chars().take(120).collect())
}

/// Parse `00README.json` and return the filenames of **every** source of this
/// `usage` (`toplevel`, `ignore`), in document order. `parse_readme_json` returns
/// only the first toplevel; this drives multi-top-level detection.
fn parse_readme_json_all(dir: &Path, usage: &str, confined: bool) -> Vec<String> {
  let mut out = Vec::new();
  let Some(content) = readme_text(dir, "00README.json", confined) else {
    return out;
  };
  let Some(sources_start) = content.find("\"sources\"") else {
    return out;
  };
  let rest = &content[sources_start..];
  let (Some(arr_start), Some(arr_end)) = (rest.find('['), rest.find(']')) else {
    return out;
  };
  let arr = &rest[arr_start + 1..arr_end];
  let usage = format!("\"{usage}\"");
  for obj_str in arr.split('}') {
    if !obj_str.contains(&usage) {
      continue;
    }
    if let Some(fn_pos) = obj_str.find("\"filename\"") {
      let after = obj_str[fn_pos + 10..].trim_start();
      if let Some(after) = after.strip_prefix(':') {
        let after = after.trim_start();
        if let Some(after) = after.strip_prefix('"') {
          let name: String = after
            .chars()
            .take_while(|&c| c != '"')
            .filter(|&c| c != '\\')
            .collect();
          if !name.is_empty() {
            out.push(name);
          }
        }
      }
    }
  }
  out
}

// Perl Pack.pm L25 TEX_EXT = qr/\.(?:[tT](:?[eE][xX]|[xX][tT])|ltx|LTX)$/
// → .tex, .txt, .ltx (case-insensitive). The `fallback` arm matches Perl
// Pack/Dir.pm L47: `!/\./ || /\.[^.]{4,}$/` — extension-less or extension
// ≥4 chars, used when nothing TeX-shaped surfaces in the strict pass.
/// The candidate files under `dir`; `confined`, those that open inside it: a link leading out of the source directory
/// is no candidate, as a `00README` entry outside it is none ([`entry_in`]), so a top-level guess never reads outside.
fn collect_tex_files(dir: &Path, files: &mut Vec<PathBuf>, names: Names, confined: bool) {
  let mut found = Vec::new();
  collect_tex_files_under(dir, &mut found, names);
  files.extend(
    found
      .into_iter()
      .filter(|file| opens_in(file, dir, confined)),
  );
}

/// Whether `file` may be read for the detection: always unconfined, else when it opens inside `dir`. A name whose way
/// leads elsewhere is none by its spelling, before its links are followed.
fn opens_in(file: &Path, dir: &Path, confined: bool) -> bool {
  use latexml_core::util::pathname;
  !confined
    || pathname::named_inside(&file.to_string_lossy(), &dir.to_string_lossy())
      && pathname::opens_inside(file, dir) == Some(true)
}

/// Whether `file` ships its sibling `.bbl`; `confined`, one that opens inside `dir`, so that the existence of a file
/// outside it never picks the main file.
fn has_bbl(file: &Path, dir: &Path, confined: bool) -> bool {
  let bbl = file.with_extension("bbl");
  let ships = if confined {
    opens_in(&bbl, dir, true)
  } else {
    bbl.exists()
  };
  ships && !ties::is_bibtex_style(&bbl)
}

/// The text of the `00README` file `name` in `dir`; `confined`, only when it opens inside it (as `collect_tex_files`
/// keeps a file).
pub fn readme_text(dir: &Path, name: &str, confined: bool) -> Option<String> {
  use std::io::Read;
  let path = dir.join(name);
  // A file only: reading a FIFO waits for a writer without end. Its first `LINE_CAP` bytes, as any content test holds.
  if !(opens_in(&path, dir, confined) && path.is_file()) {
    return None;
  }
  let mut bytes = Vec::new();
  std::fs::File::open(&path)
    .and_then(|file| file.take(LINE_CAP as u64).read_to_end(&mut bytes))
    .ok()?;
  match String::from_utf8(bytes) {
    Ok(text) => Some(text),
    // A character cut by the cap is dropped; a file that is not UTF-8 is none, as `read_to_string` gave.
    Err(cut) if cut.utf8_error().error_len().is_none() => {
      let valid = cut.utf8_error().valid_up_to();
      let mut bytes = cut.into_bytes();
      bytes.truncate(valid);
      String::from_utf8(bytes).ok()
    },
    Err(_) => None,
  }
}

/// The file names a collection pass takes: TeX's extensions (Perl `TEX_EXT`), Perl's fallback (no extension or a long
/// one) or any.
#[derive(Clone, Copy)]
enum Names {
  Tex,
  Fallback,
  Any,
}

fn collect_tex_files_under(dir: &Path, files: &mut Vec<PathBuf>, names: Names) {
  if let Ok(entries) = std::fs::read_dir(dir) {
    for entry in entries.flatten() {
      let path = entry.path();
      // Recurse into real directories only, as Perl's walk does (Util/Pack/Dir.pm:45, File::Find without `follow`):
      // a link to a directory (an archive's `a -> .`) would cycle without end.
      if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
        collect_tex_files_under(&path, files, names);
      } else if !path.is_file() {
        // A candidate is a file or a link to one: reading a FIFO (`mkfifo x.tex`, or any name in the any-name pass)
        // waits for a writer without end; a link to a directory, a device or a dangling link is none.
        continue;
      } else {
        let keep = match names {
          Names::Tex => path.extension().is_some_and(|e| {
            let e = e.to_ascii_lowercase();
            e == "tex" || e == "txt" || e == "ltx"
          }),
          Names::Fallback => path
            .extension()
            .and_then(|e| e.to_str())
            .is_none_or(|ext| ext.len() >= 4),
          Names::Any => true,
        };
        if keep {
          files.push(path);
        }
      }
    }
  }
}

// Faithful port of Perl `Pack.pm::heuristic_check_for_pdftex` (L222-241):
// a file counts as a pdf-include candidate only when some line carries
// `\includegraphics{...ext}` with the raster/pdf extension INSIDE the
// argument (`\includegraphics[^%]*\.(?:pdf|png|gif|jpg)\s?\}`, case-insensitive,
// not preceded by a `%`), or a `\pdfoutput=1` marker. Perl's `$pdfoutput_checks`
// counter clamps at 0, so its `>= 0` guard is always true and the `\pdfoutput`
// probe effectively scans every line — we mirror that (no first-N-lines cap).
//
// The earlier Rust port used a loose whole-file
// `contains("\\includegraphics") && contains(".png"|".pdf"|".jpg")`, which
// FALSE-POSITIVES on class templates whose `\includegraphics` examples are
// extensionless (`{icml_numpapers}`) or `.eps` (`{egfigure.eps}`) yet mention
// a raster extension elsewhere (prose/comments). Because the pdf heuristic runs
// before the `.bbl` tie-break, that false positive eliminated the true
// figure-delegating `main.tex`: 2401.17263 (#442, example_paper.tex) and
// 2403.17719 (#859, rebuttal.tex) were mis-picked by Rust though Perl picks
// their `main.tex`. Argument-anchoring restores parity.
fn has_pdftex_marker(path: &Path) -> bool {
  any_line(path, u64::MAX, |_, line| {
    (RE_PDF_INCLUDE.is_match(line) || RE_PDFOUTPUT.is_match(line)).then_some(true)
  })
}

// Skip files whose magic bytes identify them as PDF (e.g. arXiv source
// archives that contain a PDF mis-named with a `.tex` extension).
pub fn is_pdf_magic(path: &Path) -> bool {
  let mut buf = [0u8; 5];
  if let Ok(mut f) = std::fs::File::open(path) {
    use std::io::Read;
    if f.read(&mut buf).is_ok_and(|n| n == 5) {
      return &buf == b"%PDF-";
    }
  }
  false
}

/// Parse `00README.json` in `dir` and return the "filename" of the
/// toplevel source. Perl Pack.pm L68-80: scans `sources[]` for the
/// entry tagged `usage == "toplevel"`. Minimal hand-rolled JSON
/// scanner — we don't pull a full JSON dep just for this.
fn parse_readme_json(dir: &Path, confined: bool) -> Option<String> {
  parse_readme_json_all(dir, "toplevel", confined)
    .into_iter()
    .next()
}

// ---------------------------------------------------------------------------
// Pre-compiled regexes used by `find_main_tex`. Parking these as module-
// level `LazyLock<Regex>` keeps a single instance per process and avoids the
// per-call recompile that nesting them inside the function caused.
// ---------------------------------------------------------------------------

static RE_AUTOIGNORE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"%auto-ignore").unwrap());
static RE_TEXINFO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\input texinfo").unwrap());
static RE_AUTOINCLUDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"%auto-include").unwrap());
static RE_FORMAT_HINT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\r?%&(\S+)").unwrap());
// (a UTF-8 byte-order mark at the file's start is no text: utf8.def's `\DeclareUnicodeCharacter{FEFF}`; 2611.04420)
static RE_DOCCLASS: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?:^\u{feff}?|\r)\s*\\document(?:style|class)").unwrap());
static RE_DOCUMENT_SIGN: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(concat!(
    r"\\begin\s*\{document\}|\\(?:documentclass|documentstyle|enddocument|bye)(?:[^A-Za-z@]|$)",
    r"|\\end(?:\s+[^{\s]|\s*$|[}%])",
  ))
  .unwrap()
});
static RE_ACCOMPANIES: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"(?i)^read_?me|~$|\.(?:sty|cls|clo|dtx|ins|bak|old|orig|md)$").unwrap()
});
static RE_CONTROL_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\[A-Za-z@]+").unwrap());
static RE_MAYBE_TEX: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"(?:^|\r)\s*\\(?:font|magnification|input|def|special|baselineskip|begin)").unwrap()
});
static RE_INPUT_INCLUDE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\\(?:input|include)(?:\s+|\{)([^ \}]+)").unwrap());
// The files a line reads in as LaTeX reads it: `\input{f}` and `\input f` (`\@iinput`, `\@@input`), `\@input{f}`,
// `\InputIfFileExists{f}` and `\include{f}` (group 1), the braced name, a group inside it kept, group 2, the unbraced
// one, which a blank or a control sequence ends outside quotes, group 3 (latex.ltx `\input`, `\@input`,
// `\InputIfFileExists`, `\include`).
static RE_READ_IN: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(concat!(
    r"\\(?:(include)|input|@@input|@input|InputIfFileExists)\s*\{((?:[^{}]|\{[^{}]*\})*)\}",
    r#"|\\(?:@@)?input\s+((?:"[^"]*"|[^\s"\\{}])+)"#
  ))
  .unwrap()
});
// import.sty's `\import{dir}{file}`, `\subimport{dir}{file}` and their `from` and starred forms (import.sty:49-58).
static RE_IMPORT: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"\\(sub)?(?:import|inputfrom|includefrom)\*?\s*\{([^}]*)\}\s*\{([^}]*)\}").unwrap()
});
// subfiles.sty's `\subfile{file}` and `\subfileinclude{file}`, a `\subimport` of the file's folder (subfiles.sty:118-131).
static RE_SUBFILE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\\subfile(?:include)?\s*\{([^}]*)\}").unwrap());
static RE_END_BYE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?:^|\r)\s*\\(?:end|bye)(?:\s|$)").unwrap());
static RE_END_BYE2: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\\(?:end|bye)(?:\s|$)").unwrap());
static RE_BEGIN_DOCUMENT: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\\begin\s*\{document\}").unwrap());
static RE_MAC_TEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\\input *(?:harv|lanl)mac|\\input\s+phyzzx").unwrap());
static RE_METAFONT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"beginchar\(").unwrap());
static RE_BIBTEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?i)(?:^|\r)@(?:book|article|inbook|unpublished)\{").unwrap());
static RE_UUENCODE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^begin \d{1,4}\s+\S+\r?$").unwrap());
static RE_WITHDRAWN: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"paper deliberately replaced by what little").unwrap());
static RE_AMSTEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^amstex$").unwrap());
// Perl `heuristic_check_for_pdftex` pdf-include probe: an `\includegraphics`
// whose argument names a raster/pdf image (case-insensitive), not behind a `%`;
// 1907.06674's elsdoc.tex has `\includegraphics` and `.pdf` on separate lines.
static RE_PDF_INCLUDE: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"(?i)^[^%]*\\includegraphics[^%]*\.(?:pdf|png|gif|jpg)\s?\}").unwrap()
});
// Perl `\pdfoutput(?:\s+)?=(?:\s+)?1` marker, not behind a `%`.
static RE_PDFOUTPUT: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^[^%]*\\pdfoutput\s*=\s*1").unwrap());
// Supplementary-Material detection (find_top_level_texs). Filename tokens
// (`paper_SI`, `supplement`, `z_SI_renamed`, `Supplemental_Materials`) — the
// short `si`/`sm` forms only as delimited tokens so they can't match a substring.
static RE_SUPP_NAME: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"(?i)(^|[_-])(supp(lement(ary|al)?)?|supporting|supplemental|appendix)([_-]|$)")
    .unwrap()
});
static RE_SUPP_SHORT_NAME: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?i)(^|[_-])(si|sm)([_-]|$)").unwrap());
// Supplement `\title` text ("Supplementary Information for …", "SUPPLEMENTAL
// MATERIALS", "Supporting Information", "Supplemental Materials for:").
static RE_SUPP_TITLE: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"(?i)(supplement|supporting\s+information|supplemental|appendix|appendices)").unwrap()
});
// A note on a title: what follows is not the title.
static RE_TITLE_NOTE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\\(?:footnote|thanks)(?:[^A-Za-z@]|$)").unwrap());
// An appendix a title's subject comes with (`with`, `including`; `and` only before an article, "Tables and Appendix"
// being a supplement's; credited by `by` after a `(`, `,` or `.`), and a journal's "Supplement Series".
static RE_SUPP_MENTION: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(concat!(
    r"(?i)\b(?:with|including)\s+(?:(?:an?|the|its)\s+(?:[a-z-]+\s+)?)?append(?:ix|ices)\b",
    r"|\band\s+(?:an?|the|its)\s+(?:[a-z-]+\s+)?append(?:ix|ices)\b",
    r"|[(,.]\s*appendix\s+by\b",
    r"|\bsupplement\s+series\b",
  ))
  .unwrap()
});
// First braced argument of a `\title`/`\icmltitle` (comments already stripped).
static RE_TITLE_ARG: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"\\(?:icml)?title\s*(?:\[[^\]]*\])?\s*\{([^}]*)").unwrap());
// Strip a single `%`-comment, stopping at the next `\r` so bare-`\r`
// line-ended files (Mac classic) preserve post-comment `\documentclass`
// (cond-mat0002096, 0708.2784).
static RE_STRIP_COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"%[^\r]*").unwrap());

#[cfg(test)]
mod tests {
  use tempfile::tempdir;

  use super::*;

  fn write(dir: &Path, name: &str, body: &str) { std::fs::write(dir.join(name), body).unwrap(); }

  /// A probe row: its name, the files (name, body) and the expected pick or error.
  type Row<'a, B> = (&'a str, &'a [(&'a str, B)], &'a str);

  #[test]
  fn picks_documentclass_over_input_only_file() {
    let d = tempdir().unwrap();
    write(
      d.path(),
      "main.tex",
      "\\documentclass{article}\n\\begin{document}x\\end{document}",
    );
    write(d.path(), "intro.tex", "\\input{intro_body}\n");
    let pick = find_main_tex(d.path(), false).unwrap();
    assert_eq!(pick.file_name().unwrap(), "main.tex");
  }

  // Pack.pm:180-182 vetoes every `\input` argument; a driver with `\begin{document}` vetoes the `\documentclass` preamble
  // it inputs although the preamble scores higher (1402.3465, 2503.12837, 1505.07539, hep-th0609123), while a wrapper
  // without one keeps the score gate (2307.13586).
  #[test]
  fn driver_vetoes_the_preamble_it_inputs() {
    let d = tempdir().unwrap();
    write(
      d.path(),
      "paper.tex",
      "\\input{preamble}\n\\begin{document}\nMain body text.\n\\end{document}\n",
    );
    write(
      d.path(),
      "preamble.tex",
      "\\documentclass{article}\n\\usepackage{amsmath}\n",
    );
    let pick = find_main_tex(d.path(), false).unwrap();
    assert_eq!(pick.file_name().unwrap(), "paper.tex");
  }

  // A `\documentclass` file with no `\begin{document}` loses a tie to one with it (1710.02427 top-apj.tex,
  // 1907.13413 Preamble.tex; 2407.16897 EGauthorGuidelines-…-full.tex, whose `\input` body pdflatex cannot compile),
  // after the `.bbl` filter; with none, the pick stands (2506.15424, math0507272).
  #[test]
  fn a_preamble_with_its_own_documentclass_is_not_the_main() {
    let doc = "\\documentclass{article}\n\\begin{document}\nBody.\n\\end{document}\n";
    let preamble = "\\documentclass{article}\n\\usepackage{amsmath}\n\\newcommand\\R{x}\n";
    let rows: &[Row<'_, &str>] = &[
      (
        "preamble first",
        &[("a-preamble.tex", preamble), ("z.tex", doc)],
        "z.tex",
      ),
      (
        "preamble named main",
        &[("main.tex", preamble), ("paper2.tex", doc)],
        "paper2.tex",
      ),
      (
        "commented begin",
        &[
          ("a.tex", &format!("{preamble}% \\begin{{document}}\n")),
          ("b.tex", doc),
        ],
        "b.tex",
      ),
      (
        "spaced begin",
        &[
          ("a.tex", preamble),
          (
            "b.tex",
            "\\documentclass{article}\n\\begin {document}x\\end{document}\n",
          ),
        ],
        "b.tex",
      ),
      (
        "template's .bbl beside the paper's",
        &[
          ("EGguide.tex", "\\documentclass{egpubl}\n\\input{body}\n"),
          ("body.tex", "\\begin{document}\nGuide.\n\\end{document}\n"),
          (
            "template.tex",
            "\\documentclass{egpubl}\n\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("EGguide.bbl", ""),
          ("template.bbl", ""),
        ],
        "template.tex",
      ),
      (
        "the .bbl keeps a main whose body is input",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{body}\n"),
          ("body.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("aa-template.tex", doc),
          ("main.bbl", ""),
        ],
        "main.tex",
      ),
      // Without a `.bbl`, a `\begin{document}` in an `\input` or `\include` file makes a document; the common name
      // then decides (repro main-file/begin_document_in_an_input_file).
      (
        "an input file holds it",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{body}\n"),
          ("body.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      // `\include{f}` in the preamble reads `f`, a `.tex` dropped, as `\input` does (latex.ltx `\@include`).
      (
        "an included file with its extension",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\include{body.inc}\n",
          ),
          ("body.inc", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "an included file, .tex added",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\include{body.inc}\n",
          ),
          ("body.inc", "Preamble.\n"),
          (
            "body.inc.tex",
            "\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "an included file named with .tex",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\include{body.tex}\n",
          ),
          ("body.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("body.tex.tex", "Preamble.\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      // pdflatex's names: kpathsea adds `.tex` first to a name with no suffix of the `tex` format, and opens one with
      // such a suffix as it is; LaTeX drops the quotes and the blanks around a name.
      (
        "a dotted name, .tex added",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{body.sec}\n"),
          ("body.sec", "Preamble.\n"),
          (
            "body.sec.tex",
            "\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "a dotted name, .tex added, unbraced",
        &[
          ("main.tex", "\\documentclass{article}\n\\input body.sec \n"),
          (
            "body.sec.tex",
            "\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "a tex-format suffix, opened as it is",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{body.sty}\n"),
          ("body.sty", "Preamble.\n"),
          (
            "body.sty.tex",
            "\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("template.tex", doc),
        ],
        "template.tex",
      ),
      (
        "a quoted name with a blank",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\input{\"my body\"}\n",
          ),
          (
            "my body.tex",
            "\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "a name with a blank",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{my body}\n"),
          (
            "my body.tex",
            "\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "a quoted name, unbraced",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\input \"my body\" \n",
          ),
          (
            "my body.tex",
            "\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "blanks around the name",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{ body }\n"),
          ("body.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "InputIfFileExists",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\InputIfFileExists{body}{}{}\n",
          ),
          ("body.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "an @input",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\makeatletter\\@input{body}\\makeatother\n",
          ),
          ("body.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      // TeX resolves a name as it opens a file: `name.tex` first, from the folder TeX runs in, through import.sty's
      // and subfiles.sty's folders, files read in by files read in (the delta review's r1, r3, r6).
      (
        "a ./ name (r1)",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{./body}\n"),
          ("body.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "an import (r3)",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\usepackage{import}\n\\import{sec/}{body}\n",
          ),
          (
            "sec/body.tex",
            "\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "an input chain (r6)",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{setup}\n"),
          ("setup.tex", "\\usepackage{amsmath}\n\\input{body}\n"),
          ("body.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "an input from the import folder, then a subimport",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\usepackage{import}\n\\import{sec/}{part}\n",
          ),
          (
            "sec/part.tex",
            "\\input{front}\n\\subimport{inner/}{body}\n",
          ),
          ("sec/front.tex", "\\usepackage{amsmath}\n"),
          (
            "sec/inner/body.tex",
            "\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "a subfile",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\usepackage{subfiles}\n\\subfile{sec/body}\n",
          ),
          (
            "sec/body.tex",
            "\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "four files deep",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{a1}\n"),
          ("a1.tex", "\\input{a2}\n"),
          ("a2.tex", "\\input{a3}\n"),
          ("a3.tex", "\\input{a4}\n"),
          ("a4.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "five files deep, past the cap",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{a1}\n"),
          ("a1.tex", "\\input{a2}\n"),
          ("a2.tex", "\\input{a3}\n"),
          ("a3.tex", "\\input{a4}\n"),
          ("a4.tex", "\\input{a5}\n"),
          ("a5.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "template.tex",
      ),
      (
        "a file met four deep, then read in from the main",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\input{a}\n\\input{d}\n",
          ),
          ("a.tex", "\\input{b}\n"),
          ("b.tex", "\\input{c}\n"),
          ("c.tex", "\\input{d}\n"),
          ("d.tex", "\\input{e}\n"),
          ("e.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "a file read in from the main, then met four deep",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\input{d}\n\\input{a}\n",
          ),
          ("a.tex", "\\input{b}\n"),
          ("b.tex", "\\input{c}\n"),
          ("c.tex", "\\input{d}\n"),
          ("d.tex", "\\input{e}\n"),
          ("e.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "a braced name in braces",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{{body}}\n"),
          ("body.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "a braced name led by a group",
        &[
          (
            "main.tex",
            "\\documentclass{article}\n\\input{{body}.sec}\n",
          ),
          (
            "body.sec.tex",
            "\\begin{document}\nPaper.\n\\end{document}\n",
          ),
          ("body.tex", "% A fragment.\n"),
          ("template.tex", doc),
        ],
        "main.tex",
      ),
      (
        "a cycle of inputs",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{a}\n"),
          ("a.tex", "\\input{b}\n"),
          ("b.tex", "\\input{a}\n\\input{main}\n"),
          ("template.tex", doc),
        ],
        "template.tex",
      ),
      (
        "the input file is missing",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{body}\n"),
          ("template.tex", doc),
        ],
        "template.tex",
      ),
      (
        "the input file has it in a comment",
        &[
          ("main.tex", "\\documentclass{article}\n\\input{body}\n"),
          ("body.tex", "% \\begin{document}\nPaper.\n"),
          ("template.tex", doc),
        ],
        "template.tex",
      ),
      (
        "a commented input",
        &[
          ("main.tex", "\\documentclass{article}\n% \\input{body}\n"),
          ("body.tex", "\\begin{document}\nPaper.\n\\end{document}\n"),
          ("template.tex", doc),
        ],
        "template.tex",
      ),
      (
        "none has one",
        &[("b.tex", preamble), ("a.tex", preamble)],
        "a.tex",
      ),
      (
        "three, one document",
        &[("a.tex", preamble), ("b.tex", preamble), ("c.tex", doc)],
        "c.tex",
      ),
      (
        "two documents",
        &[("b.tex", doc), ("a.tex", preamble), ("c.tex", doc)],
        "b.tex",
      ),
    ];
    for (row, files, pick) in rows {
      let d = tempdir().unwrap();
      for (name, body) in *files {
        let path = d.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, body).unwrap();
      }
      for confined in [false, true] {
        assert_eq!(
          find_main_tex(d.path(), confined).unwrap(),
          d.path().join(pick),
          "{row}"
        );
      }
    }
  }

  // The follower reads each file once, however its path is spelled, and at most `FOLLOW_CAP` distinct files (K lines
  // `\subimport{dNN/../}{x}` in `x.tex` read it K³ times, 330 lines past the 180 s timeout).
  #[test]
  fn the_follower_reads_each_file_once_and_at_most_its_cap() {
    let doc = "\\documentclass{article}\n\\begin{document}\nT.\n\\end{document}\n";
    let d = tempdir().unwrap();
    write(
      d.path(),
      "main.tex",
      "\\documentclass{article}\n\\usepackage{import}\n\\import{./}{x}\n",
    );
    let mut x = String::new();
    for k in 0..40 {
      std::fs::create_dir(d.path().join(format!("d{k:02}"))).unwrap();
      x.push_str(&format!(
        "\\subimport{{d{k:02}/../}}{{x}}\n\\input{{./d{k:02}/../x}}\n"
      ));
    }
    write(d.path(), "x.tex", &x);
    write(d.path(), "template.tex", doc);
    let main = d.path().join("main.tex");
    for confined in [false, true] {
      assert_eq!(follow_inputs(&main, d.path(), confined, true), Follow {
        opens:  false,
        read:   2,
        capped: false,
      });
      assert_eq!(
        find_main_tex(d.path(), confined).unwrap(),
        d.path().join("template.tex")
      );
    }
    // A link to a file is that file.
    #[cfg(unix)]
    {
      let d = tempdir().unwrap();
      write(
        d.path(),
        "main.tex",
        "\\documentclass{article}\n\\input{a}\n",
      );
      write(d.path(), "a.tex", "\\input{b}\n\\input{main}\n");
      std::os::unix::fs::symlink(d.path().join("a.tex"), d.path().join("b.tex")).unwrap();
      assert_eq!(
        follow_inputs(&d.path().join("main.tex"), d.path(), true, true),
        Follow {
          opens:  false,
          read:   2,
          capped: false,
        }
      );
    }
    // A preamble whose 140 definition files are met four deep, then read in from the main: each file counts once
    // toward the cap (144 files, not 285 reads), so the preamble is decided and the template is the document.
    let d = tempdir().unwrap();
    write(
      d.path(),
      "main.tex",
      "\\documentclass{article}\n\\input{setup}\n\\input{defs}\n",
    );
    write(d.path(), "setup.tex", "\\input{s1}\n");
    write(d.path(), "s1.tex", "\\input{defs}\n");
    let mut defs = String::new();
    for k in 0..140 {
      defs.push_str(&format!("\\input{{x{k:03}}}\n"));
      write(
        d.path(),
        &format!("x{k:03}.tex"),
        &format!("\\def\\x{k}{{}}\n"),
      );
    }
    write(d.path(), "defs.tex", &defs);
    write(d.path(), "template.tex", doc);
    for confined in [false, true] {
      assert_eq!(
        follow_inputs(&d.path().join("main.tex"), d.path(), confined, true),
        Follow {
          opens:  false,
          read:   144,
          capped: false,
        }
      );
      assert_eq!(
        find_main_tex(d.path(), confined).unwrap(),
        d.path().join("template.tex")
      );
    }
    // 300 files read in, in TeX's order: the follower stops at its cap before the last, which opens the document; the
    // main, undecided, stays a candidate, and its common name keeps it.
    let d = tempdir().unwrap();
    let mut main = String::from("\\documentclass{article}\n");
    for k in 0..300 {
      main.push_str(&format!("\\input{{f{k:03}}}\n"));
      write(d.path(), &format!("f{k:03}.tex"), "Text.\n");
    }
    write(
      d.path(),
      "f299.tex",
      "\\begin{document}\nPaper.\n\\end{document}\n",
    );
    write(d.path(), "main.tex", &main);
    write(d.path(), "template.tex", doc);
    assert_eq!(
      follow_inputs(&d.path().join("main.tex"), d.path(), true, true),
      Follow {
        opens:  false,
        read:   FOLLOW_CAP,
        capped: true,
      }
    );
    assert_eq!(
      find_main_tex(d.path(), true).unwrap(),
      d.path().join("main.tex")
    );
    // The first file read in opens it: two files read.
    write(
      d.path(),
      "f000.tex",
      "\\begin{document}\nPaper.\n\\end{document}\n",
    );
    assert_eq!(
      follow_inputs(&d.path().join("main.tex"), d.path(), true, true),
      Follow {
        opens:  true,
        read:   2,
        capped: false,
      }
    );
  }

  // The names a file reads in are looked up each once, at most `NAME_CAP` for a candidate, in the order a line reads
  // them (2,000,000 lines `\input{y}` were 2,000,000 lookups queued; `\import` before `\input` on one line).
  #[test]
  fn the_follower_looks_each_name_up_once_and_at_most_its_cap() {
    let d = tempdir().unwrap();
    let main = d.path().join("main.tex");
    write(
      d.path(),
      "main.tex",
      "\\documentclass{article}\n\\input{x}\n",
    );
    write(d.path(), "x.tex", &"\\input{y}\n".repeat(NAME_CAP + 10));
    write(d.path(), "y.tex", "% A fragment.\n");
    assert_eq!(follow_inputs(&main, d.path(), true, true), Follow {
      opens:  false,
      read:   3,
      capped: false,
    });
    // As many distinct names as the cap allows, and one more: undecided.
    let names = |n: usize| {
      (0..n)
        .map(|k| format!("\\input{{y{k}}}\n"))
        .collect::<String>()
    };
    write(d.path(), "x.tex", &names(NAME_CAP - 1));
    assert_eq!(follow_inputs(&main, d.path(), true, true), Follow {
      opens:  false,
      read:   2,
      capped: false,
    });
    write(d.path(), "x.tex", &names(NAME_CAP));
    assert_eq!(follow_inputs(&main, d.path(), true, true), Follow {
      opens:  false,
      read:   2,
      capped: true,
    });
    // Past the cap the names collected are still followed: the first one opens the document, so the main is decided.
    let m = tempdir().unwrap();
    write(
      m.path(),
      "main.tex",
      &format!(
        "\\documentclass{{article}}\n\\input{{head}}\nPaper.\n\\end{{document}}\n{}",
        names(NAME_CAP + 10)
      ),
    );
    write(m.path(), "head.tex", "\\begin{document}\n");
    write(
      m.path(),
      "template.tex",
      "\\documentclass{article}\n\\begin{document}\nT.\n\\end{document}\n",
    );
    assert_eq!(
      follow_inputs(&m.path().join("main.tex"), m.path(), true, true),
      Follow {
        opens:  true,
        read:   2,
        capped: true,
      }
    );
    assert_eq!(
      find_main_tex(m.path(), true).unwrap(),
      m.path().join("main.tex")
    );
    // One line, `\import` first: the imported file is read first and opens the document.
    write(
      d.path(),
      "b.tex",
      "\\begin{document}\nPaper.\n\\end{document}\n",
    );
    write(d.path(), "c.tex", "% A fragment.\n");
    for (line, read) in [
      ("\\import{./}{b}\\input{c}", 2),
      ("\\input{c}\\import{./}{b}", 3),
    ] {
      write(
        d.path(),
        "main.tex",
        &format!("\\documentclass{{article}}\n{line}\n"),
      );
      assert_eq!(
        follow_inputs(&main, d.path(), true, true),
        Follow {
          opens: true,
          read,
          capped: false,
        },
        "{line}"
      );
    }
  }

  // Confined, a file read in from outside the source folder (`..`) is not read: the template keeps the tie.
  #[test]
  fn an_input_file_outside_the_source_is_read_only_unconfined() {
    let root = tempdir().unwrap();
    let src = root.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    write(
      &src,
      "main.tex",
      "\\documentclass{article}\n\\input{../body}\n",
    );
    write(
      &src,
      "template.tex",
      "\\documentclass{article}\n\\begin{document}\nT.\n\\end{document}\n",
    );
    write(
      root.path(),
      "body.tex",
      "\\begin{document}\nPaper.\n\\end{document}\n",
    );
    assert_eq!(find_main_tex(&src, true).unwrap(), src.join("template.tex"));
    assert_eq!(find_main_tex(&src, false).unwrap(), src.join("main.tex"));
  }

  // A LaTeX document under a name no TeX extension covers is a candidate when no file has one: flatex's `main.flt`
  // (1606.05250, ar5iv issue 537); a file without `\documentclass` stays none.
  #[test]
  fn a_latex_document_of_any_name_is_a_candidate() {
    let doc = "% flatex input: [main.tex]\n\\documentclass{article}\n\\begin{document}\nBody.\n\\end{document}\n";
    let sty = "\\def\\x{1}\n% \\documentclass{article} in a comment\n\\endinput\n";
    // A tar of a `main.tex`: a 512-byte header, its name and NULs, then the file, whose second line opens the class.
    let mut tar = b"main.tex".to_vec();
    tar.resize(512, 0);
    tar.extend_from_slice(
      b"% main.tex\n\\documentclass{article}\n\\begin{document}\nT.\n\\end{document}\n",
    );
    let ok: &[Row<'_, &[u8]>] = &[
      (
        "flatex's output",
        &[
          ("main.flt", doc.as_bytes()),
          (
            "main.bbl",
            b"\\begin{thebibliography}{1}\\end{thebibliography}\n",
          ),
          ("x.sty", sty.as_bytes()),
          ("fig.png", b"\x89PNG\r\n"),
        ],
        "main.flt",
      ),
      (
        "beside a README",
        &[
          ("main.flt", doc.as_bytes()),
          ("README", b"Compile with pdflatex.\n"),
        ],
        "main.flt",
      ),
      (
        "in a folder",
        &[("src/paper.flt", doc.as_bytes())],
        "src/paper.flt",
      ),
      (
        "a .tex is taken first",
        &[("main.flt", doc.as_bytes()), ("paper.tex", doc.as_bytes())],
        "paper.tex",
      ),
      // Perl's fallback names come first: any other name joins only when they give no candidate.
      (
        "a long extension, Perl's fallback",
        &[("paper.latex", doc.as_bytes()), ("b.flt", doc.as_bytes())],
        "paper.latex",
      ),
      (
        "no extension, Perl's fallback (0908.4110)",
        &[("paper", doc.as_bytes()), ("a.old", doc.as_bytes())],
        "paper",
      ),
      (
        "Perl's fallback gives none",
        &[("notes", b"Some notes.\n"), ("main.flt", doc.as_bytes())],
        "main.flt",
      ),
      // A file the mouth refuses as binary is none, whatever it holds (the delta review's q5).
      (
        "a tar beside it (q5)",
        &[("archive.tar", &tar), ("main.flt", doc.as_bytes())],
        "main.flt",
      ),
    ];
    for (row, files, pick) in ok {
      let d = tempdir().unwrap();
      for (name, body) in *files {
        let path = d.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, body).unwrap();
      }
      assert_eq!(
        find_main_tex(d.path(), true).unwrap(),
        d.path().join(pick),
        "{row}"
      );
    }
    let none: &[Row<'_, &[u8]>] = &[
      (
        "a style file",
        &[("x.sty", sty.as_bytes()), ("main.bbl", b"")],
        "No .tex files",
      ),
      (
        "a PDF",
        &[("main.flt", b"%PDF-1.4\n\\documentclass{article}\n")],
        "No .tex files",
      ),
      (
        "ignored",
        &[
          ("main.flt", doc.as_bytes()),
          ("00README.XXX", b"main.flt ignore\n"),
        ],
        "No .tex files",
      ),
      ("a tar only", &[("archive.tar", &tar)], "No .tex files"),
    ];
    for (row, files, err) in none {
      let d = tempdir().unwrap();
      for (name, body) in *files {
        std::fs::write(d.path().join(name), body).unwrap();
      }
      assert!(
        find_main_tex(d.path(), true).unwrap_err().starts_with(err),
        "{row}"
      );
    }
    // A FIFO is no candidate, whatever its name: reading it would wait for a writer without end.
    #[cfg(unix)]
    {
      let d = tempdir().unwrap();
      for name in ["x.flt", "y.tex"] {
        let made = std::process::Command::new("mkfifo")
          .arg(d.path().join(name))
          .status();
        assert!(made.is_ok_and(|status| status.success()), "mkfifo {name}");
      }
      assert!(
        find_main_tex(d.path(), true)
          .unwrap_err()
          .starts_with("No .tex files")
      );
      write(d.path(), "main.flt", doc);
      assert_eq!(
        find_main_tex(d.path(), false).unwrap(),
        d.path().join("main.flt")
      );
      write(d.path(), "paper.tex", doc);
      assert_eq!(
        find_main_tex(d.path(), true).unwrap(),
        d.path().join("paper.tex")
      );
    }
    // Confined, a link leading out of the source is none, as for a `.tex`; unconfined it is followed.
    #[cfg(unix)]
    {
      let root = tempdir().unwrap();
      let (src, out) = (root.path().join("src"), root.path().join("out"));
      std::fs::create_dir_all(&src).unwrap();
      std::fs::create_dir_all(&out).unwrap();
      write(&out, "main.flt", doc);
      std::os::unix::fs::symlink(out.join("main.flt"), src.join("main.flt")).unwrap();
      assert!(
        find_main_tex(&src, true)
          .unwrap_err()
          .starts_with("No .tex files")
      );
      assert_eq!(find_main_tex(&src, false).unwrap(), src.join("main.flt"));
    }
  }

  // A content test reads a file line by line to its decisive line, one line held at most `LINE_CAP` bytes, and the
  // any-name pass reads `GUESS_CAP` bytes: a large non-TeX file beside the source (a sparse 384 MiB file, 4 KiB of text
  // then zeros, one line) costs no memory of its size. Each row runs in its own child process, this test binary filtered to this test,
  // whose peak RSS (`VmHWM`) no other test shares. Without `/proc` (no `current_exe`, no `VmHWM`) the test prints a
  // `SKIP` line, the parent echoing each child's, and passes.
  #[cfg(target_os = "linux")]
  #[test]
  fn content_tests_read_a_bounded_stream() {
    const ROW: &str = "LATEXML_TEST_BOUNDED_STREAM_ROW";
    const NAME: &str = "main_tex::tests::content_tests_read_a_bounded_stream";
    let doc = "\\documentclass{article}\n\\begin{document}\nBody.\n\\end{document}\n";
    let rows: &[(Row<'_, &str>, &str)] = &[
      (
        (
          "an extension-less main, data under any name",
          &[("paper", doc)],
          "paper",
        ),
        "data.bin",
      ),
      (
        (
          "flatex's output, data under any name",
          &[("main.flt", doc)],
          "main.flt",
        ),
        "data.bin",
      ),
      (
        (
          "an extension-less main, data under no extension",
          &[("paper", doc)],
          "paper",
        ),
        "data",
      ),
      (
        (
          "a .tex main, data under .tex",
          &[("paper.tex", doc)],
          "paper.tex",
        ),
        "data.tex",
      ),
    ];
    let Ok(index) = std::env::var(ROW) else {
      let Ok(exe) = std::env::current_exe() else {
        crate::util::test::skip_this(&format!(
          "{NAME}: no current_exe (Linux reads it from /proc/self/exe); the rows are not run"
        ));
        return;
      };
      for (index, ((row, ..), _)) in rows.iter().enumerate() {
        let run = std::process::Command::new(&exe)
          .args([NAME, "--exact", "--nocapture", "--test-threads=1"])
          .env(ROW, index.to_string())
          .output()
          .unwrap();
        let (out, err) = (
          String::from_utf8_lossy(&run.stdout),
          String::from_utf8_lossy(&run.stderr),
        );
        assert!(run.status.success(), "{row}: {out}{err}");
        assert!(
          out.contains("1 passed"),
          "{row}: the child ran no test: {out}{err}"
        );
        for skip in err.lines().filter(|line| line.starts_with("Skip: ")) {
          eprintln!("{skip}");
        }
      }
      return;
    };
    let ((row, files, pick), data) = rows[index.parse::<usize>().unwrap()];
    let peak_kib = || {
      let status = std::fs::read_to_string("/proc/self/status").ok()?;
      let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
      line.split_whitespace().nth(1)?.parse::<u64>().ok()
    };
    let d = tempdir().unwrap();
    for (name, body) in files {
      write(d.path(), name, body);
    }
    // Text for its first block, so the any-name pass's binary test passes it to the type guess.
    std::fs::write(d.path().join(data), "x".repeat(4096)).unwrap();
    let big = std::fs::OpenOptions::new()
      .write(true)
      .open(d.path().join(data))
      .unwrap();
    big.set_len(384 << 20).unwrap();
    drop(big);
    // Reset the peak to the current RSS where Linux allows it (`clear_refs` 5); a fresh process's peak is near it anyway.
    let _ = std::fs::write("/proc/self/clear_refs", "5");
    let (before, start) = (peak_kib(), std::time::Instant::now());
    let main = find_main_tex(d.path(), true).unwrap();
    assert_eq!(main, d.path().join(pick), "{row}");
    let (Some(before), Some(after)) = (before, peak_kib()) else {
      crate::util::test::skip_this(&format!(
        "{row}: /proc/self/status gives no VmHWM; the peak RSS is not measured"
      ));
      return;
    };
    let grown = after.saturating_sub(before);
    assert!(grown < 64 << 10, "{row}: the peak RSS grew {grown} KiB");
    assert!(
      start.elapsed().as_secs() < 60,
      "{row}: {:?}",
      start.elapsed()
    );
  }

  #[test]
  fn wrapper_without_begin_document_keeps_its_main() {
    let d = tempdir().unwrap();
    write(d.path(), "wrapper.tex", "%\n\\input{main}\n");
    write(
      d.path(),
      "main.tex",
      "\\documentclass{article}\n\\begin{document}x\\end{document}\n",
    );
    let pick = find_main_tex(d.path(), false).unwrap();
    assert_eq!(pick.file_name().unwrap(), "main.tex");
  }

  #[test]
  fn errors_when_directory_has_no_tex() {
    let d = tempdir().unwrap();
    let err = find_main_tex(d.path(), false).unwrap_err();
    assert!(err.contains("No .tex files"));
  }

  #[test]
  fn prefers_main_over_other_documentclass_files() {
    let d = tempdir().unwrap();
    write(d.path(), "draft.tex", "\\documentclass{article}\n");
    write(d.path(), "main.tex", "\\documentclass{article}\n");
    let pick = find_main_tex(d.path(), false).unwrap();
    assert_eq!(pick.file_name().unwrap(), "main.tex");
  }

  #[test]
  fn readme_xxx_toplevelfile_directive_short_circuits() {
    let d = tempdir().unwrap();
    // Two candidate documents — main.tex would normally win,
    // but the 00README directive points at draft.tex.
    write(d.path(), "draft.tex", "\\documentclass{article}\n");
    write(d.path(), "main.tex", "\\documentclass{article}\n");
    write(d.path(), "00README.XXX", "draft.tex toplevelfile\n");
    let pick = find_main_tex(d.path(), false).unwrap();
    assert_eq!(pick.file_name().unwrap(), "draft.tex");
  }

  #[test]
  fn readme_xxx_ignore_directive_excludes_candidate() {
    let d = tempdir().unwrap();
    // Without a directive, `main.tex` would tie with `old.tex`
    // and the "common name" heuristic prefers `main.tex`. With
    // an `ignore` directive on main.tex, the heuristic falls back
    // to `old.tex`.
    write(d.path(), "old.tex", "\\documentclass{article}\n");
    write(d.path(), "main.tex", "\\documentclass{article}\n");
    write(d.path(), "00README.XXX", "main.tex ignore\n");
    let pick = find_main_tex(d.path(), false).unwrap();
    assert_eq!(pick.file_name().unwrap(), "old.tex");
  }

  #[test]
  fn readme_xxx_mixed_directives() {
    let d = tempdir().unwrap();
    write(d.path(), "intro.tex", "\\documentclass{article}\n");
    write(d.path(), "paper.tex", "\\documentclass{article}\n");
    write(d.path(), "junk.tex", "\\documentclass{article}\n");
    // `paper.tex toplevelfile` short-circuits the heuristic; the
    // ignore line is unreachable in this test but exercises the
    // parser's multi-line/multi-kind handling.
    write(
      d.path(),
      "00README.XXX",
      "junk.tex ignore\npaper.tex toplevelfile\n",
    );
    let pick = find_main_tex(d.path(), false).unwrap();
    assert_eq!(pick.file_name().unwrap(), "paper.tex");
  }

  // OXIDIZED_DESIGN #132: a matching `.bbl` sibling outranks the pdf-include
  // heuristic. Models the witness class (2407.05010 #1721 et al.): the true
  // main delegates its figures (no direct `\includegraphics`) but ships a
  // `main.bbl`, while a class how-to/template carries an example
  // `\includegraphics{fig.png}`. Perl's pdf-before-bbl order (and our old port)
  // picked the template; bbl-first recovers the real main.
  #[test]
  fn bbl_sibling_outranks_pdf_include_marker() {
    let d = tempdir().unwrap();
    write(
      d.path(),
      "main.tex",
      "\\documentclass{IEEEtran}\n\\input{sections/intro}\n\\begin{document}\\title{Real}\\end{document}",
    );
    write(
      d.path(),
      "New_IEEEtran_how-to.tex",
      "\\documentclass{IEEEtran}\n\\includegraphics[width=1in]{fig1.png}\n\\begin{document}How to.\\end{document}",
    );
    write(
      d.path(),
      "main.bbl",
      "\\begin{thebibliography}{1}\\end{thebibliography}\n",
    );
    let pick = find_main_tex(d.path(), false).unwrap();
    assert_eq!(pick.file_name().unwrap(), "main.tex");
  }

  // Reorder must not swallow the later common-name tie-break: when >1 candidate
  // carries a `.bbl` (2506.05564, 2401.07129), the `.bbl` set survives and
  // main/ms/paper still wins over an alphabetically-earlier sibling.
  #[test]
  fn reorder_preserves_common_name_when_multiple_bbl() {
    let d = tempdir().unwrap();
    write(
      d.path(),
      "aaa.tex",
      "\\documentclass{article}\n\\includegraphics{x.png}\n",
    );
    write(
      d.path(),
      "main.tex",
      "\\documentclass{article}\n\\includegraphics{y.png}\n",
    );
    write(d.path(), "aaa.bbl", "");
    write(d.path(), "main.bbl", "");
    let pick = find_main_tex(d.path(), false).unwrap();
    assert_eq!(pick.file_name().unwrap(), "main.tex");
  }

  // Parity fix (Perl `heuristic_check_for_pdftex`): the extension must sit
  // INSIDE the `\includegraphics{…}` argument. The old loose whole-file
  // `contains` false-positived on templates whose examples are extensionless
  // (2401.17263 #442 `{icml_numpapers}`) or `.eps` (2403.17719 #859
  // `{egfigure.eps}`) yet mention a raster extension elsewhere.
  #[test]
  fn strict_pdf_marker_rejects_extensionless_eps_and_comments() {
    let d = tempdir().unwrap();
    // extensionless arg + an unrelated `.png` mention in prose → not a marker
    write(
      d.path(),
      "example_paper.tex",
      "\\centerline{\\includegraphics[width=\\columnwidth]{icml_numpapers}}\nResults saved as results.png.\n",
    );
    // `.eps` extension is not in the raster/pdf set
    write(
      d.path(),
      "rebuttal.tex",
      "\\includegraphics[width=0.8\\linewidth]{egfigure.eps}\n",
    );
    // commented-out include must not count (behind `%`)
    write(d.path(), "commented.tex", "%\\includegraphics{fig.png}\n");
    assert!(!has_pdftex_marker(&d.path().join("example_paper.tex")));
    assert!(!has_pdftex_marker(&d.path().join("rebuttal.tex")));
    assert!(!has_pdftex_marker(&d.path().join("commented.tex")));
  }

  #[test]
  fn strict_pdf_marker_accepts_arg_extension_and_pdfoutput() {
    let d = tempdir().unwrap();
    write(
      d.path(),
      "fig.tex",
      "\\includegraphics[width=2in]{diagram.pdf}\n",
    );
    write(d.path(), "gif.tex", "\\includegraphics{anim.gif}\n"); // Perl includes gif
    write(
      d.path(),
      "pdfout.tex",
      "\\pdfoutput=1\n\\includegraphics{noext}\n",
    );
    assert!(has_pdftex_marker(&d.path().join("fig.tex")));
    assert!(has_pdftex_marker(&d.path().join("gif.tex")));
    assert!(has_pdftex_marker(&d.path().join("pdfout.tex")));
  }

  // Multi-top-level detection (find_top_level_texs). Models the real
  // main+supplement pattern (2408.13687, 2401.07129, …): both documents carry
  // their own `.bbl`; the supplement self-identifies by title/filename.
  #[test]
  fn top_level_texs_appends_supplement() {
    let d = tempdir().unwrap();
    write(
      d.path(),
      "main.tex",
      "\\documentclass{article}\n\\title{Quantum error correction}\n",
    );
    write(
      d.path(),
      "supplement.tex",
      "\\documentclass{article}\n\\title{Supplementary Information for Quantum error correction}\n",
    );
    write(d.path(), "main.bbl", "");
    write(d.path(), "supplement.bbl", "");
    let tops = find_top_level_texs(d.path(), false).unwrap();
    let names: Vec<_> = tops
      .iter()
      .map(|p| p.file_name().unwrap().to_str().unwrap())
      .collect();
    assert_eq!(names, vec!["main.tex", "supplement.tex"]);
    // `find_main_tex` stays the first entry.
    assert_eq!(find_main_tex(d.path(), false).unwrap(), tops[0]);
  }

  // Main first even when the supplement sorts alphabetically before it
  // (2506.05564: `Note.tex` main + `Appendix.tex` supplement).
  #[test]
  fn top_level_texs_orders_main_first_despite_alpha() {
    let d = tempdir().unwrap();
    write(
      d.path(),
      "Note.tex",
      "\\documentclass{article}\n\\title{Bayesian Inference of the Landau Parameter}\n",
    );
    write(
      d.path(),
      "Appendix.tex",
      "\\documentclass{article}\n\\title{SUPPLEMENTAL MATERIALS}\n",
    );
    write(d.path(), "Note.bbl", "");
    write(d.path(), "Appendix.bbl", "");
    let tops = find_top_level_texs(d.path(), false).unwrap();
    let names: Vec<_> = tops
      .iter()
      .map(|p| p.file_name().unwrap().to_str().unwrap())
      .collect();
    assert_eq!(names, vec!["Note.tex", "Appendix.tex"]);
  }

  // Template safety: a bundled template (no `.bbl`, does not self-identify as a
  // supplement) is never appended, even when it carries example graphics.
  #[test]
  fn top_level_texs_excludes_template_without_bbl() {
    let d = tempdir().unwrap();
    write(
      d.path(),
      "main.tex",
      "\\documentclass{IEEEtran}\n\\input{sec}\n\\title{Real Paper}\n",
    );
    write(
      d.path(),
      "New_IEEEtran_how-to.tex",
      "\\documentclass{IEEEtran}\n\\includegraphics{fig1.png}\n\\title{How to Use the IEEEtran Templates}\n",
    );
    write(d.path(), "main.bbl", "");
    let tops = find_top_level_texs(d.path(), false).unwrap();
    let names: Vec<_> = tops
      .iter()
      .map(|p| p.file_name().unwrap().to_str().unwrap())
      .collect();
    assert_eq!(names, vec!["main.tex"]);
  }

  // Precision: a supplement-titled document WITHOUT its own `.bbl` is not
  // auto-detected (conservative residual).
  #[test]
  fn supplement_without_bbl_is_not_detected() {
    let d = tempdir().unwrap();
    write(
      d.path(),
      "main.tex",
      "\\documentclass{article}\n\\title{Real Paper}\n",
    );
    write(
      d.path(),
      "supp.tex",
      "\\documentclass{article}\n\\title{Supplementary Information}\n",
    );
    write(d.path(), "main.bbl", "");
    let tops = find_top_level_texs(d.path(), false).unwrap();
    assert_eq!(tops.len(), 1);
    assert_eq!(tops[0].file_name().unwrap(), "main.tex");
  }

  // Explicit 00README with two toplevelfile lines → both, main-first even when
  // listed supplement-first.
  #[test]
  fn readme_two_toplevelfiles_ordered_main_first() {
    let d = tempdir().unwrap();
    write(
      d.path(),
      "main.tex",
      "\\documentclass{article}\n\\title{Paper}\n",
    );
    write(
      d.path(),
      "si.tex",
      "\\documentclass{article}\n\\title{Supporting Information}\n",
    );
    write(
      d.path(),
      "00README.XXX",
      "si.tex toplevelfile\nmain.tex toplevelfile\n",
    );
    let tops = find_top_level_texs(d.path(), false).unwrap();
    let names: Vec<_> = tops
      .iter()
      .map(|p| p.file_name().unwrap().to_str().unwrap())
      .collect();
    assert_eq!(names, vec!["main.tex", "si.tex"]);
  }

  /// A `00README` top-level entry outside the source directory (absolute, `..`, a link out) is ignored with one
  /// `Warning:archive:path` and the heuristic picks the archive's own main; an entry inside it is kept, unwarned.
  #[test]
  fn readme_entries_outside_the_source_directory_are_ignored() {
    use latexml_core::common::error::{LogStatus, get_status, log_session_records};
    let root = tempdir().unwrap();
    let (src, out) = (root.path().join("src"), root.path().join("x"));
    std::fs::create_dir_all(src.join("sub")).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let canary = out.join("canary.tex");
    write(&out, "canary.tex", "\\documentclass{article}\n");
    let abs = canary.to_string_lossy().into_owned();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&canary, src.join("link.tex")).unwrap();
    let json =
      |name: &str| format!(r#"{{"sources":[{{"filename":"{name}","usage":"toplevel"}}]}}"#);
    let mut rows: Vec<(&str, String, &str, usize)> = vec![
      ("00README.json", json("../x/canary.tex"), "main.tex", 1),
      ("00README.json", json(&abs), "main.tex", 1),
      (
        "00README.XXX",
        "../x/canary.tex toplevelfile\n".into(),
        "main.tex",
        1,
      ),
      (
        "00README.XXX",
        format!("{abs} toplevelfile\n"),
        "main.tex",
        1,
      ),
      ("00README.json", json("sub/../sub/paper.tex"), "main.tex", 1),
      ("00README.json", json("sub/paper.tex"), "sub/paper.tex", 0),
      ("00README.json", json("absent.tex"), "main.tex", 0),
      ("00README.XXX", ". toplevelfile\n".into(), "main.tex", 0),
      ("00README.json", json("sub"), "main.tex", 0),
    ];
    #[cfg(unix)]
    rows.push((
      "00README.XXX",
      "link.tex toplevelfile\n".into(),
      "main.tex",
      1,
    ));
    #[cfg(windows)]
    rows.push((
      "00README.XXX",
      "..\\x\\canary.tex toplevelfile\n".into(),
      "main.tex",
      1,
    ));
    // A short source directory and an entry whose path passes 260 characters, which Windows canonicalizes to another
    // form: both sides are compared in one.
    let deep = [
      "d".repeat(60),
      "e".repeat(60),
      "f".repeat(60),
      "g".repeat(60),
    ]
    .join("/");
    std::fs::create_dir_all(src.join(&deep)).unwrap();
    write(&src.join(&deep), "paper.tex", "\\input{x}\n");
    let deep = format!("{deep}/paper.tex");
    rows.push(("00README.json", json(&deep), deep.as_str(), 0));
    for (readme, body, pick, warnings) in rows {
      for name in ["00README.json", "00README.XXX"] {
        let _ = std::fs::remove_file(src.join(name));
      }
      write(
        &src,
        "main.tex",
        "\\documentclass{article}\n\\begin{document}x\\end{document}\n",
      );
      write(&src.join("sub"), "paper.tex", "\\input{x}\n");
      write(&src, readme, &body);
      let before = get_status(LogStatus::Warning);
      let main = find_main_tex(&src, true).unwrap();
      // `find_top_level_texs` reads the entries twice and warns once.
      let tops = find_top_level_texs(&src, true).unwrap();
      log_session_records();
      assert_eq!(main, src.join(pick), "{readme}: {body}");
      assert_eq!(tops, vec![main], "{readme}: {body}");
      assert_eq!(
        get_status(LogStatus::Warning) - before,
        2 * warnings,
        "{readme}: {body}"
      );
    }
  }

  // The conversion reads `\input{intro}` from Intro.tex (`pathname::find`'s second pass), so the chooser does: the
  // exact name first, then another letter case of the file's name, folder by folder; confined, no link out
  // (2212.01042).
  #[test]
  fn an_input_is_found_in_another_letter_case() {
    let root = tempdir().unwrap();
    let src = root.path().join("src");
    std::fs::create_dir_all(src.join("fig")).unwrap();
    write(&src, "Intro.tex", "I.\n");
    write(&src.join("fig"), "sliding_2.tex", "S.\n");
    write(&src, "Tail", "T.\n");
    write(root.path(), "outside.tex", "O.\n");
    // (every file is written before the first lookup: the folder index is then read once, whatever the time stamps)
    write(&src, "sliding_2.tex", "Top.\n");
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.path().join("outside.tex"), src.join("Linked.tex")).unwrap();
    let bases = [src.clone()];
    // (a file is told by what it holds: macOS finds `intro.tex` itself, by the name asked)
    let text = |p: PathBuf| std::fs::read_to_string(p).unwrap();
    let path = |name: &str, confined: bool| tex_input(&bases, name, &src, confined);
    let found = |name: &str, confined: bool| path(name, confined).map(text);
    assert_eq!(found("intro", true), Some("I.\n".into()));
    assert_eq!(found("INTRO.tex", true), Some("I.\n".into()));
    assert_eq!(found("fig/Sliding_2.tex", true), Some("S.\n".into()));
    assert_eq!(found("fig/Sliding_2", true), Some("S.\n".into()));
    assert_eq!(found("tail", true), Some("T.\n".into()));
    assert_eq!(found("outro", true), None);
    // The folder nearer the reading file answers first, in any letter case, before the candidate's own.
    let nested = [src.join("fig"), src.clone()];
    assert_eq!(
      tex_input(&nested, "sliding_2", &src, true).map(text),
      Some("S.\n".into())
    );
    assert_eq!(
      tex_input(&nested, "Intro", &src, true).map(text),
      Some("I.\n".into())
    );
    #[cfg(unix)]
    {
      assert_eq!(found("linked", true), None);
      assert_eq!(found("linked", false), Some("O.\n".into()));
    }
    // A name that leaves the source by its spelling is none, confined, and its folder is not listed.
    assert_eq!(found("../Outside", true), None);
    assert_eq!(found("../Outside", false), Some("O.\n".into()));
    // The exact name wins over its twin in another letter case (a file system that tells them apart).
    write(&src, "intro.tex", "i.\n");
    if std::fs::read_to_string(src.join("Intro.tex")).unwrap() == "I.\n" {
      assert_eq!(path("intro", true), Some(src.join("intro.tex")));
      assert_eq!(path("Intro", true), Some(src.join("Intro.tex")));
    }
  }

  // The lookup's two other users: a `\begin{document}` in a file read under another letter case opens the candidate's
  // document, and a candidate read in under another letter case is a part of its reader.
  #[test]
  fn another_letter_case_is_followed_and_makes_a_part() {
    let d = tempdir().unwrap();
    write(
      d.path(),
      "tides.tex",
      "\\documentclass{article}\n\\input{Body}\nPaper.\n\\input{EXTRA}\n\\end{document}\n",
    );
    write(d.path(), "body.tex", "\\begin{document}\n");
    write(
      d.path(),
      "extra.tex",
      "\\iffalse\n\\documentclass{article}\n\\begin{document}\n\\fi\nMore.\n",
    );
    let tides = d.path().join("tides.tex");
    assert!(follow_inputs(&tides, d.path(), true, true).opens);
    let mut candidates = vec![d.path().join("extra.tex"), tides.clone()];
    ties::drop_parts(&mut candidates, d.path(), true);
    assert_eq!(candidates, std::slice::from_ref(&tides));
    assert_eq!(find_main_tex(d.path(), true).unwrap(), tides);
  }

  // A title announces a supplement by what it is: a note on it and an appendix the paper comes with say nothing
  // (2103.11207, astro-ph9901175); a cut title that still begins the word does (2206.07260), as before.
  #[test]
  fn a_title_announces_a_supplement_by_what_it_is() {
    for (title, supplement) in [
      ("Tides: Supplementary Material", true),
      (
        "Supplementary Material \\\\ Exact Statistics of Tides",
        true,
      ),
      (
        "Tides in a long title cut at its end \\\\ \\large{Supplementary M",
        true,
      ),
      ("Supporting Information for Tides", true),
      ("SUPPLEMENTAL MATERIALS", true),
      ("Online Appendix to Tides", true),
      ("Appendix: Tides", true),
      ("Appendix by B. Author to Tides", true),
      ("Tides and their Supplement", true),
      ("Tides (with an appendix by B. Author)", false),
      ("Tides, with an Appendix by B. Author", false),
      ("Tides with appendices on moons", false),
      ("Tides, including a technical appendix", false),
      ("Tides and an appendix on moons", false),
      ("Tides. Appendix by B. Author", false),
      (
        "Tides\\footnote{To appear in the Journal Supplement Series",
        false,
      ),
      ("Tides\\thanks{See the supplementary material", false),
      (
        "A Catalog for the Astrophysical Journal Supplement Series",
        false,
      ),
      ("Tides with an appendix: Supplementary Material", true),
      // (a supplement's own title, the reviewer's probes: "and" with no article, a colon before "Appendix by")
      ("Additional Derivations and Appendix to Tides", true),
      ("Tables and Appendix", true),
      ("Tides: Appendix by B. Author", true),
      ("Proofs and Appendices for Tides", true),
      ("Tides and its technical appendices", false),
      ("Tides", false),
    ] {
      assert_eq!(title_announces_supplement(title), supplement, "{title}");
    }
  }
}
