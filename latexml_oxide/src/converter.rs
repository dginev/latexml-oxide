#[cfg(feature = "runtime-bindings")]
use std::sync::atomic::{AtomicBool, Ordering};
use std::{rc::Rc, sync::LazyLock};

use latexml_core::{
  Core, CoreOptions, Debug, Error, Fatal, Info, Note, Warn,
  binding::own_file::add_binding_definitions,
  common::{
    BindingDispatcher, BindingSource, Config, DataSize, DigestionMode, OutputFormat, arena,
    error::*, object::Object,
  },
  digested::Digested,
  document::Document,
  list::List,
  report_mut, s,
  state::{
    self, add_binding_names, add_copy_signatures, set_bindings_dispatch, source_map_enabled,
    source_table_snapshot,
  },
  telemetry::{self, Phase},
  util::pathname,
};
use regex::Regex;

use crate::core_interface::DigestionAPI;

/// Where a runtime `.rhai` binding may be looked up — the two tiers differ in
/// *cost* and in *authority*, so they sit at opposite ends of the dispatch
/// chain (see [`install_binding_dispatch`]).
#[cfg(feature = "runtime-bindings")]
#[derive(Clone, Copy)]
enum RhaiScope {
  /// The local search paths only (source directory + `--path`) — a cheap
  /// `pathname::find`, no kpsewhich. Checked FIRST, so a `.rhai` a user put
  /// beside their document *overrides* a compiled binding of the same name.
  LocalPaths,
  /// Additionally the host TeX tree, via kpsewhich (`$TEXINPUTS`). Checked
  /// LAST, only once every compiled dispatcher has declined (#345).
  TeXTree,
}

/// The runtime `<request>.rhai` binding within `scope`, if there is one. A confined conversion passes over one in the
/// document's folders ([`pathname::script_allowed`]), behind a link out of its folder or outside the folders it reads,
/// with one Warning, for the operator's of that name: a `--path` directory's, then, within `scope`, the TeX tree's.
#[cfg(feature = "runtime-bindings")]
fn find_rhai_binding(request: &str, scope: RhaiScope) -> Option<String> {
  use latexml_core::binding::content::{FindFileOptions, find_file};
  let options = FindFileOptions {
    // Append `.rhai`, so `foo.sty` resolves `foo.sty.rhai`.
    ext_type: Some("rhai".into()),
    // `TeXTree` lets the search fall through to kpsewhich, which is what
    // honours `$TEXINPUTS` — so a `<pkg>.sty.rhai` distributed in a texmf
    // tree is found by `\usepackage{pkg}` with no `--path` (#345). kpsewhich
    // locates it fine (the extension is irrelevant to a `//` recursive
    // search). This tier is deliberately NOT used for the first-priority
    // probe: that one runs on EVERY package/class request (64 of them on a
    // plain acmart paper), and a kpathsea miss is a directory-tree probe —
    // or a full fork-exec on the subprocess-`kpsewhich` backend. The memo
    // in `pathname::kpsewhich` is keyed by candidate name, so distinct
    // package names never share a hit.
    search_paths_only: matches!(scope, RhaiScope::LocalPaths),
    ..FindFileOptions::default()
  };
  // (a web address names no script)
  if pathname::is_confined() && pathname::is_url(request) {
    return None;
  }
  // (LaTeXML's own look: a script it refuses is no read of the document's)
  let (found, mut refused) = pathname::passed_over(|| find_file(request, Some(options)));
  let beside = found
    .clone()
    .filter(|found| !pathname::script_allowed(found));
  if beside.is_none() && refused.is_empty() {
    return found;
  }
  let loaded = found.filter(|_| beside.is_none()).or_else(|| {
    let script = if request.ends_with(".rhai") {
      request.to_string()
    } else {
      s!("{request}.rhai")
    };
    let operators = pathname::operator_paths();
    let options = pathname::PathnameFindOptions {
      paths: Some(operators.clone()),
      ..Default::default()
    };
    let (found, links) = pathname::passed_over(|| {
      (!operators.is_empty())
        .then(|| pathname::find(&script, options))
        .flatten()
    });
    refused.extend(links);
    found
      .or_else(|| {
        matches!(scope, RhaiScope::TeXTree)
          .then(|| pathname::kpsewhich_beside_cwd(&script))
          .flatten()
      })
      .filter(|found| pathname::script_allowed(found))
  });
  // (a link to the very file loaded is none passed over)
  refused.retain(|link| {
    loaded
      .as_ref()
      .is_none_or(|loaded| !pathname::same_file(link, loaded))
  });
  pathname::warn_scripts_passed_over(beside.as_deref(), &refused);
  loaded
}

/// Set by [`forbid_runtime_bindings`]: the chain then has no runtime tier.
#[cfg(feature = "runtime-bindings")]
static RUNTIME_BINDINGS_FORBIDDEN: AtomicBool = AtomicBool::new(false);

/// Never load a runtime `.rhai` binding in this process: every binding chain installed after this call resolves as in
/// a build without `runtime-bindings`. One-way and process-wide, for a front end converting untrusted sources
/// (`cortex_worker`: a `<pkg>.sty.rhai` shipped in an arXiv source would otherwise load and run; SAFETY.md).
pub fn forbid_runtime_bindings() {
  #[cfg(feature = "runtime-bindings")]
  RUNTIME_BINDINGS_FORBIDDEN.store(true, Ordering::Relaxed);
}

/// Resolve a runtime `<request>.rhai` binding within `scope` and load it if
/// present. Returns `None` when no such file exists, so the caller falls
/// through to the next tier of the chain.
/// See `docs/parity/script_bindings_plan.md` §7.
#[cfg(feature = "runtime-bindings")]
fn rhai_dispatch(request: &str, scope: RhaiScope) -> Option<Result<BindingSource>> {
  use latexml_core::state::record_opened_source;
  let path = find_rhai_binding(request, scope)?;
  // Pin the resolved `.rhai` in the opened-sources read-log. `load_file`
  // below reads it with a raw `std::fs::read_to_string` (it is not opened
  // through a `Mouth`, so `Mouth::create`'s `record_opened_source` never
  // fires for it). Without this, an edited binding is invisible to the warm
  // LSP preamble cache (`warmup_dep_snapshot` / `deps_still_current`) and the
  // stale macros survive every reconversion. Recording the resolved path lets
  // the cache invalidate on the file's mtime change.
  record_opened_source(arena::pin(&path));
  latexml_core::binding::content::name_loading_binding(&path);
  // #560: report the resolved on-disk path as the load's `BindingSource`, so
  // the "(Loading …)" note names the real `.rhai` file rather than the
  // synthesized `<name>_sty.rs` compiled-module proxy name — more useful, and
  // closer to Perl, which names the actual binding file.
  Some(latexml_contrib::script_bindings::load_file(&path).map(|_| Some(path)))
}

/// The DVI drivers a class option can name (graphics.cfg / the `*.def` drivers that write DVI specials).
const DVI_DRIVER_OPTIONS: [&str; 15] = [
  "dvips",
  "dvipdfm",
  "dvipdfmx",
  "dvisvgm",
  "xdvi",
  "dvipsone",
  "dviwindo",
  "emtex",
  "dvitops",
  "dvitoln03",
  "pctexps",
  "pctexwin",
  "pctexhp",
  "pctex32",
  "truetex",
];

/// `text` as TeX reads its code: each line (ended by CR, LF or CRLF, as the Mouth splits them) up to its first `%`
/// that an even run of backslashes precedes (`\%` is a character, `\\%` a control symbol then a comment), without the
/// files its `filecontents` environments write (a shipped `.sty` ends with its own `\endinput`), up to the first
/// `\endinput` control word (TeX reads no further of the file).
fn uncommented_code(text: &str) -> String {
  static FILECONTENTS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)\\begin\s*\{\s*filecontents\*?\s*\}.*?\\end\s*\{\s*filecontents\*?\s*\}")
      .unwrap()
  });
  static ENDINPUT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\endinput(?:[^A-Za-z@]|$)").unwrap());
  let mut code = String::with_capacity(text.len());
  for line in text.split(['\n', '\r']) {
    let bytes = line.as_bytes();
    let mut backslashes = 0;
    let mut end = bytes.len();
    for (i, &b) in bytes.iter().enumerate() {
      match b {
        b'\\' => backslashes += 1,
        b'%' if backslashes % 2 == 0 => {
          end = i;
          break;
        },
        _ => backslashes = 0,
      }
    }
    code.push_str(&line[..end]);
    code.push('\n');
  }
  let mut code = FILECONTENTS.replace_all(&code, "").into_owned();
  if let Some(at) = ENDINPUT.find(&code) {
    code.truncate(at.start());
  }
  code
}

/// Whether `code` names a LaTeX document's cue: `\documentclass`, `\documentstyle` or `\begin{document}`, or a
/// command plain TeX cannot run (`\usepackage`, `\RequirePackage`, `\include`).
fn has_latex_cue(code: &str) -> bool {
  static LATEX_CUE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
      r"\\document(?:class|style)|\\begin\s*\{\s*document\s*\}|\\(?:usepackage|RequirePackage|include)(?:[^A-Za-z@]|$)",
    )
    .unwrap()
  });
  LATEX_CUE.is_match(code)
}

/// The text of `path.tex` or, failing that, of `path` (TeX tries the `.tex` name first): a regular file of at most
/// 4 MB, so a device or a FIFO named by an `\input` is never read. A confined conversion's pre-scan reads only what
/// its roots admit, silently: the engine's own `\input` reports a refusal (OXIDIZED_DESIGN_DIVERGENCES #1183).
fn read_source_file(path: &std::path::Path) -> Option<String> {
  const MAX_SOURCE_BYTES: u64 = 4 * 1024 * 1024;
  [
    std::path::PathBuf::from(format!("{}.tex", path.display())),
    path.to_path_buf(),
  ]
  .into_iter()
  .find(|candidate| {
    pathname::read_allowed(&candidate.to_string_lossy())
      && std::fs::metadata(candidate).is_ok_and(|m| m.is_file() && m.len() <= MAX_SOURCE_BYTES)
  })
  .and_then(|candidate| std::fs::read(candidate).ok())
  .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

/// How arXiv's AutoTeX compiles a main file: with plain TeX or LaTeX (which format a session preloads), and to DVI
/// (latex+dvips) or PDF (`\pdfoutput`, `core_interface::establish_pdf_output_mode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompileRoute {
  /// A plain TeX document: latexml.sty's preload must not load the LaTeX format for it.
  pub plain_tex: bool,
  /// A latex+dvips document by its class options.
  pub dvi:       bool,
  /// A pdflatex document by its class options (`pdftex`), or one whose text only PDF output reads
  /// (`begins_document_in_pdf_branch`).
  pub pdf:       bool,
  /// What the figures the source includes say of its output mode (`figure_output_cue`).
  pub figures:   state::FigureOutputCue,
  /// The first line requests the AMS-TeX format, `%&amstex` (`requests_amstex_format`).
  pub amstex:    bool,
}

/// The [`CompileRoute`] of the main file `source` (a path, `.tex` resolved as the Mouth does, or `literal:` content).
/// A LaTeX document names `\documentclass` or `\documentstyle` outside a comment
/// (AutoTeX's tex-vs-latex test) or `\begin{document}` (a main file `\input`ting its preamble), in the main file or,
/// when it names none, in a file it `\input`s or `\include`s (a wrapper naming its preamble and body). AMSTeX's own
/// `\documentstyle{amsppt}` (after `\input amstex`) still counts as LaTeX, though Perl reads it plain: kept plain, 64
/// sampled 1996-99 amsppt papers went 192 → 319 errors (math9806005 0 → TooManyErrors), AMSTeX's plain-mode gaps. The
/// first `\documentclass`, its options naming a DVI driver, in a file setting no `\pdfoutput=1`, makes it a latex+dvips one:
/// 0908.4150's `\documentclass[12pt,dvips]{article}` (stopped full-arXiv run 329), which pdflatex stops on with
/// l3backend's "Backend request inconsistent with engine" for `dvips`, `dvipdfmx` and `dvisvgm` (expl3-code.tex's
/// backend options) and whose specials it drops for the other graphics drivers. An unreadable source counts as
/// LaTeX, PDF.
fn compile_route(source: &str) -> CompileRoute {
  static PDFOUTPUT_ONE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\pdfoutput\s*=?\s*1(?:[^0-9]|$)").unwrap());
  static INPUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\(?:input|include)(?:\s*\{\s*([^}]+?)\s*\}|\s+([^\s{}\\]+))").unwrap()
  });
  static IFFALSE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\\iffalse\b.*?\\(?:else|fi)\b").unwrap());
  // A followed file's class cue must be one in use, not a dual-mode test (`\ifx\documentclass\undefined`).
  static CLASS_IN_USE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\document(?:class|style)\s*[\[{]|\\begin\s*\{\s*document\s*\}").unwrap()
  });
  const MAX_INPUT_DEPTH: usize = 3;
  let (text, dir) = match source.strip_prefix("literal:") {
    Some(content) => (content.to_string(), None),
    None => {
      let path = std::path::Path::new(source);
      match read_source_file(path) {
        Some(text) => (text, pathname::source_directory(path)),
        None => return CompileRoute::default(),
      }
    },
  };
  let mut code = uncommented_code(&text);
  let pdf_only = begins_document_in_pdf_branch(&code);
  let figures = figure_output_cue(&code, dir.as_deref());
  let mut latex = has_latex_cue(&code);
  // A main file naming no class: the files it inputs (not in `\iffalse … \fi`), breadth first, a few levels deep,
  // until one names the class; each using a LaTeX cue joins the main file's code for the DVI test.
  if !code.contains("\\documentclass")
    && let Some(dir) = dir
  {
    let mut visited = std::collections::HashSet::new();
    let mut level = vec![IFFALSE.replace_all(&code, "").into_owned()];
    'levels: for _ in 0..MAX_INPUT_DEPTH {
      let mut next_level = Vec::new();
      for parent in &level {
        for captures in INPUT.captures_iter(parent) {
          let Some(name) = captures.get(1).or_else(|| captures.get(2)) else {
            continue;
          };
          // A name only TeX can resolve (`\input{\pre}`) may be the preamble: lean to LaTeX, the previous default. A `#`
          // name is a macro's call-time argument (hep-ph9210212 `\def\inputrefs#1{…\input #1…}`, hep-th0703274
          // `\input #1.aux`), no preamble: leaning to LaTeX there read a plain paper as LaTeX, whose locked `\chapter`
          // refused its own (`\thechapter` undefined).
          if name.as_str().contains('#') {
            continue;
          }
          if name.as_str().contains('\\') {
            latex = true;
            continue;
          }
          if !visited.insert(name.as_str().to_string()) {
            continue;
          }
          let Some(input) = read_source_file(&dir.join(name.as_str())) else {
            continue;
          };
          let input_code = IFFALSE
            .replace_all(&uncommented_code(&input), "")
            .into_owned();
          if CLASS_IN_USE.is_match(&input_code) {
            latex = true;
            code = format!("{code}\n{input_code}");
            if input_code.contains("\\documentclass") {
              break 'levels;
            }
          }
          next_level.push(input_code);
        }
      }
      level = next_level;
    }
  }
  let class_option = |driver: &dyn Fn(&str) -> bool| {
    code.find("\\documentclass").is_some_and(|at| {
      let rest = code[at + "\\documentclass".len()..].trim_start();
      rest
        .strip_prefix('[')
        .and_then(|r| r.split_once(']'))
        .is_some_and(|(options, _)| options.split(',').any(|o| driver(o.trim())))
    })
  };
  let dvi = !pdf_only
    && !PDFOUTPUT_ONE.is_match(&code)
    && class_option(&|o| DVI_DRIVER_OPTIONS.contains(&o));
  // the `pdftex` driver option: a pdflatex document whatever PostScript it also ships (MDPI templates' `logo-*.eps`
  // beside PNG figures, 2210.04612: expl3's backend check, expl3-code.tex:8036-8041, errs under DVI output)
  let pdf = pdf_only || (!dvi && class_option(&|o| o == "pdftex"));
  CompileRoute {
    plain_tex: !latex,
    dvi,
    pdf,
    figures,
    amstex: requests_amstex_format(&text),
  }
}

/// Whether the first line of `text` is a format request (web2c's `parse_first_line`, on for pdftex and etex in TeX
/// Live's texmf.cnf) naming AMS-TeX's format, amstex.ini's `\input plain` then `\input amstex` (q-alg9501008:
/// `%&amstex`, no `\input amstex`). pdftex reads the name after `%&` and any spaces or tabs up to the next space: `%& amstex`
/// and `%&amstex -translate-file=cp227.tcx` load it; `%&AMSTeX`, `%&amstex,` and a tab after the name do not.
/// The author's first line stands under the header arXiv put on its early files (hep-th9410188, alg-geom9405010).
fn requests_amstex_format(text: &str) -> bool {
  let mut lines = text.split(['\n', '\r']);
  let mut first_line = lines.next().unwrap_or_default();
  if first_line.starts_with("%Paper:") {
    let of_header = |line: &&str| {
      line.trim().is_empty()
        || ["%From:", "%Date:", "%Date (revised):"]
          .iter()
          .any(|field| line.starts_with(field))
    };
    first_line = lines.find(|line| !of_header(line)).unwrap_or_default();
  }
  first_line
    .strip_prefix("%&")
    .and_then(|request| request.trim_start_matches([' ', '\t']).split(' ').next())
    == Some("amstex")
}

/// Whether the main file's code `code` opens `\begin{document}` inside the true branch of an `\ifpdf` (ifpdf.sty,
/// iftex.sty) or IEEEtran's `\ifCLASSINFOpdf` that is still open there: DVI output skips the whole text, so the
/// document is a pdflatex one whatever its figures say (DG 2026-11-23, OXIDIZED_DESIGN_DIVERGENCES #1154).
/// 2105.10205 and 2502.09129 deleted the IEEEtran template's `\else…\fi` and name every figure `X.eps`; pdflatex
/// ends them with "(\end occurred when \iftrue … incomplete)". Conservative: the switch stands at brace depth 0, not
/// after a control word (`\newif\ifpdf`, `\let\ifpdf`), and no other conditional token (`\if…`, `\else`, `\or`,
/// `\fi`) and no second `\begin{document}` follows it; 1012.0815's `\ifCLASSINFOpdf … \else` stays a DVI one.
fn begins_document_in_pdf_branch(code: &str) -> bool {
  static BEGIN_DOCUMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\begin\s*\{\s*document\s*\}").unwrap());
  static PDF_SWITCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\if(?:pdf|CLASSINFOpdf)(?:[^A-Za-z@]|$)").unwrap());
  static CONDITIONAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\(?:if[A-Za-z@]*|unless|else|or|fi)(?:[^A-Za-z@]|$)").unwrap());
  static AFTER_CONTROL_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\[A-Za-z@]+\s*$").unwrap());
  let Some(begin) = BEGIN_DOCUMENT.find(code) else {
    return false;
  };
  let preamble = &code[..begin.start()];
  let Some(switch) = PDF_SWITCH.find_iter(preamble).last() else {
    return false;
  };
  // The opener's own name ends where its delimiter starts.
  let opened = &preamble[switch.start() + 1..];
  let name_end = opened
    .find(|c: char| !(c.is_ascii_alphabetic() || c == '@'))
    .map_or(preamble.len(), |at| switch.start() + 1 + at);
  // Braces outside control symbols (`\{` is a character).
  let depth = |text: &str| {
    let (mut depth, mut escaped) = (0i64, false);
    for c in text.chars() {
      match c {
        _ if escaped => escaped = false,
        '\\' => escaped = true,
        '{' => depth += 1,
        '}' => depth -= 1,
        _ => {},
      }
    }
    depth
  };
  depth(&preamble[..switch.start()]) == 0
    && !AFTER_CONTROL_WORD.is_match(&preamble[..switch.start()])
    && depth(&preamble[name_end..]) == 0
    && !CONDITIONAL.is_match(&preamble[name_end..])
    && !BEGIN_DOCUMENT.is_match(&code[begin.end()..])
}

/// The output mode the figures a source includes call for (the K6 ruling's figure cue, OXIDIZED_DESIGN_DIVERGENCES
/// #537): the targets of `\includegraphics`, `\epsfig`/`\psfig`, `\epsfbox`/`\epsffile` and AASTeX's
/// `\plotone`/`\plottwo` in the main file's code `main_code` and the files it inputs (not in `\iffalse … \fi`, a few
/// levels deep), each resolved in the source directory `dir` and the `\graphicspath` directories, as the name stands
/// and with the extensions pdfTeX and dvips try.
/// - PDF: a figure that exists only as PDF/PNG/JPEG (latex+dvips cannot include it).
/// - DVI: a pstricks load (pstricks draws with PostScript specials; pst-pdf, auto-pst-pdf and pdftricks are its
///   pdflatex front ends), or every included figure resolved and each PostScript only — whatever epstopdf
///   conversions (`<stem>-eps-converted-to.pdf`) or epstopdf load the source also carries: arXiv compiled 1806.00093,
///   1806.00188, 1806.00370, 1804.02991, 2104.01314, 1209.6096, 2210.10273 and 1701.08490 with latex+dvips (their
///   PDFs' Producer is "dvips + GPL Ghostscript"), and 1806.00284 (Producer "GPL Ghostscript", Creator dvips(k)).
/// - Otherwise undecided, and the tree's files decide: a figure that does not resolve (a name TeX builds at run time,
///   `\figdir/a`, `#1`; a missing file), or one held in both forms.
///
/// A file the source never includes decides nothing: 1012.0815's EPS figures beside an IEEEtran manual PDF are a
/// latex+dvips document whose `\ifCLASSINFOpdf` (unclosed) swallowed the whole text in PDF mode, and 1002.1751 loads
/// pstricks only in its `\ifpdf` false branch, its tree's stale PDFs included by nothing.
fn figure_output_cue(main_code: &str, dir: Option<&std::path::Path>) -> state::FigureOutputCue {
  use state::FigureOutputCue;
  static IFFALSE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\\iffalse\b.*?\\(?:else|fi)\b").unwrap());
  static INPUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\(?:input|include|subfile)(?:\s*\{\s*([^}]+?)\s*\}|\s+([^\s{}\\]+))").unwrap()
  });
  static FIGURE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
      r"\\includegraphics\*?\s*(?:<[^>]*>\s*)?(?:\[[^\]]*\]\s*){0,2}\{\s*([^}]+?)\s*\}",
      r"|\\(?:epsfig|psfig)\s*\{[^}]*?\b(?:file|figure)\s*=\s*([^,}\s]+)",
      r"|\\(?:epsfbox|epsffile)\s*(?:\[[^\]]*\]\s*)?\{\s*([^}]+?)\s*\}",
      r"|\\plotone\s*\{\s*([^}]+?)\s*\}",
      r"|\\plottwo\s*\{\s*([^}]+?)\s*\}\s*\{\s*([^}]+?)\s*\}",
    ))
    .unwrap()
  });
  static GRAPHICSPATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\graphicspath\s*\{((?:\s*\{[^{}]*\})+)\s*\}").unwrap());
  static BRACED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{([^{}]*)\}").unwrap());
  static PACKAGES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\(?:usepackage|RequirePackage)\s*(?:\[[^\]]*\]\s*)?\{([^}]*)\}|\\input\s*\{?\s*(pstricks)\b").unwrap()
  });
  const MAX_INPUT_DEPTH: usize = 4;
  const MAX_FILES: usize = 200;
  // A name TeX resolves at run time (`#1`, `\figdir`), or one outside the source tree (absolute, `..`), is not read.
  let outside_the_tree = |name: &str| {
    name.contains(['#', '\\']) || name.starts_with('/') || name.split('/').any(|part| part == "..")
  };
  const POSTSCRIPT: [&str; 6] = ["eps", "ps", "epsf", "epsi", "eps.gz", "ps.gz"];
  const NOT_POSTSCRIPT: [&str; 4] = ["pdf", "png", "jpg", "jpeg"];
  // The source's code: the main file's and that of the files it inputs, breadth first.
  let mut codes = vec![IFFALSE.replace_all(main_code, "").into_owned()];
  if let Some(dir) = dir {
    let mut visited = std::collections::HashSet::new();
    let mut level = 0..1;
    for _ in 0..MAX_INPUT_DEPTH {
      let mut names = Vec::new();
      for code in &codes[level.clone()] {
        for captures in INPUT.captures_iter(code) {
          if let Some(name) = captures.get(1).or_else(|| captures.get(2)) {
            names.push(name.as_str().to_string());
          }
        }
      }
      let start = codes.len();
      for name in names {
        if codes.len() >= MAX_FILES {
          break;
        }
        if outside_the_tree(&name) || !visited.insert(name.clone()) {
          continue;
        }
        if let Some(input) = read_source_file(&dir.join(&name)) {
          codes.push(
            IFFALSE
              .replace_all(&uncommented_code(&input), "")
              .into_owned(),
          );
        }
      }
      level = start..codes.len();
      if level.is_empty() {
        break;
      }
    }
  }
  let mut pstricks = false;
  let mut pstricks_for_pdf = false;
  for captures in codes.iter().flat_map(|code| PACKAGES.captures_iter(code)) {
    if captures.get(2).is_some() {
      pstricks = true;
    }
    for package in captures
      .get(1)
      .map_or("", |m| m.as_str())
      .split(',')
      .map(str::trim)
    {
      match package {
        "pst-pdf" | "auto-pst-pdf" | "pdftricks" => pstricks_for_pdf = true,
        _ if package == "pstricks" || package.starts_with("pst-") => pstricks = true,
        _ => {},
      }
    }
  }
  // Every included figure, resolved: how many, how many PostScript only, and whether one did not resolve.
  let (mut figures, mut postscript_only, mut unresolved) = (0usize, 0usize, false);
  if let Some(dir) = dir {
    let mut search = vec![dir.to_path_buf()];
    for captures in codes
      .iter()
      .flat_map(|code| GRAPHICSPATH.captures_iter(code))
    {
      for path in BRACED.captures_iter(&captures[1]) {
        let path = path[1].trim();
        if !path.is_empty() && !outside_the_tree(path) {
          search.push(dir.join(path));
        }
      }
    }
    let is_file = |name: &str| {
      search.iter().any(|base| {
        let path = base.join(name);
        pathname::read_allowed(&path.to_string_lossy()) && path.is_file()
      })
    };
    for captures in codes.iter().flat_map(|code| FIGURE.captures_iter(code)) {
      for name in captures.iter().skip(1).flatten() {
        let name = name.as_str().trim_matches('"');
        if name.is_empty() {
          continue;
        }
        if outside_the_tree(name) {
          unresolved = true;
          continue;
        }
        figures += 1;
        let exists = |ext: &str| {
          is_file(&format!("{name}.{ext}"))
            || is_file(&format!("{name}.{}", ext.to_ascii_uppercase()))
        };
        let named = name.to_ascii_lowercase();
        let named_ext = POSTSCRIPT
          .iter()
          .chain(NOT_POSTSCRIPT.iter())
          .find(|ext| named.ends_with(&format!(".{ext}")));
        let (ps, other) = match named_ext {
          // A name with its extension is that file (graphicx, `\epsfbox`).
          Some(ext) if is_file(name) => (POSTSCRIPT.contains(ext), NOT_POSTSCRIPT.contains(ext)),
          Some(_) => (false, false),
          None => (
            POSTSCRIPT.iter().any(|ext| exists(ext)),
            NOT_POSTSCRIPT.iter().any(|ext| exists(ext)),
          ),
        };
        if other && !ps {
          return FigureOutputCue::Pdf;
        }
        if ps && !other {
          postscript_only += 1;
        }
        unresolved |= !ps && !other;
      }
    }
  }
  if (pstricks && !pstricks_for_pdf) || (figures > 0 && !unresolved && postscript_only == figures) {
    FigureOutputCue::Dvi
  } else {
    FigureOutputCue::Undecided
  }
}

/// Install the binding-resolution **priority chain** as the single dispatcher
/// and register the `latexml_package` binding-name registry.
///
/// This is the one definition of binding-resolution policy, shared by
/// [`Converter::initialize_session`] and the integration-test harness
/// (`util::test::process_texfile`) — so a test exercises the *same* chain a real
/// conversion does, and local `.rhai` fixtures are discovered identically.
///
/// Priority, highest first (installed in ONE slot, so call-site ordering can't
/// reshuffle it):
///   1. a local `<request>.rhai` in the search paths — lets a user (or a test
///      fixture next to its `.tex`) OVERRIDE any compiled binding of the same
///      name (e.g. `article.cls.rhai` shadows `article_cls`). `runtime-bindings`
///      only, and not after [`forbid_runtime_bindings`] (nor is tier 4).
///   2. the `extra` dispatcher (`latexml_contrib` for our binaries) — consulted
///      before `latexml_package` to preserve the prior external-before-internal
///      order; the two registries are disjoint, so the order is immaterial.
///      Compiled `.rs` bindings keep precedence even under the raw-
///      interpretation preloads (`rawstyles`/`rawclasses`) — user directive
///      2026-08-31 (perfect-kernel mission): raw mode governs what happens for
///      names with NO binding (raw-load instead of the OmniBus fallback), it
///      never demotes an existing binding.
///   3. `latexml_package` — core compiled engine bindings.
///   4. a `<request>.rhai` on the host TeX tree (`$TEXINPUTS`, via kpsewhich) —
///      a binding *distributed* with a package, so it FILLS A GAP rather than
///      overriding: `\usepackage{X}` finds `X.sty.rhai` in a texmf tree with no
///      `--path` (#345), while a stray `amsmath.sty.rhai` left on that tree
///      cannot silently displace the compiled `amsmath` binding. Last, so the
///      kpathsea probe is paid only by requests nothing else could answer.
///      `runtime-bindings` only.
///
/// Tier 1's binding is the only one loaded for its name, and is the file itself:
/// what a compiled binding does as a stand-in for an author's file (reading the
/// paper's shipped copy after it) does not follow it either, so the core asks
/// tier 1 first ([`state::set_local_binding_finder`]; #947).
pub(crate) fn install_binding_dispatch(extra: Option<BindingDispatcher>) {
  #[cfg(feature = "runtime-bindings")]
  let runtime_bindings = !RUNTIME_BINDINGS_FORBIDDEN.load(Ordering::Relaxed);
  #[cfg(feature = "runtime-bindings")]
  if runtime_bindings {
    state::set_local_binding_finder(Rc::new(|request: &str| {
      find_rhai_binding(request, RhaiScope::LocalPaths)
    }));
  }
  set_bindings_dispatch(Rc::new(move |request: &str| {
    #[cfg(feature = "runtime-bindings")]
    if runtime_bindings && let Some(result) = rhai_dispatch(request, RhaiScope::LocalPaths) {
      return Some(result);
    }
    // The compiled tiers (contrib `extra`, then `latexml_package`) load
    // in-memory bindings with no source file, so they report `None` source.
    if let Some(extra) = extra.as_ref()
      && let Some(result) = extra(request)
    {
      return Some(result.map(|()| None));
    }
    if let Some(result) = latexml_package::dispatch(request) {
      return Some(result.map(|()| None));
    }
    #[cfg(feature = "runtime-bindings")]
    if runtime_bindings && let Some(result) = rhai_dispatch(request, RhaiScope::TeXTree) {
      return Some(result);
    }
    None
  }));
  // Register every (name, ext) binding pair so `find_file(notex=true)` can
  // resolve compile-time bindings across all extensions
  // (.cls/.sty/.def/.pool/code.tex/...). This also feeds `load_class`'s
  // Perl-parity prefix-match fallback (Package.pm L2702-2706) via the
  // class-filtered `state::get_class_binding_names()` view. Source of
  // truth: `latexml_package::BINDINGS`.
  add_binding_names(latexml_package::binding_names());
  add_binding_definitions(latexml_package::binding_definitions());
  // (a raw class carrying a binding's interface loads the binding first: `route_inlined_bindings`)
  add_copy_signatures(latexml_package::copy_signatures());
}

/// Everything a fresh `Core` needs before its first `input_definitions`:
/// the resolution chain above plus contrib's (name, ext) pairs. `Core::new`
/// resets the State, which starts with NO dispatch, so every site that
/// constructs an engine and loads pools must call this — the converter's
/// `initialize_session` and the post-only recursive bibliography session
/// (`bib_session::ensure_session`); omitting it there once left `TeX.pool`
/// "missing" and every post-only bibliography empty.
///
/// contrib (memoir / siamltex / scrbook / etc.) is registered unconditionally
/// because the canonical setup for both `latexml_oxide` and `cortex_worker`
/// loads it — downstream embedders that replace the dispatchers can register
/// their own (name, ext) slice the same way via `add_binding_names`.
pub(crate) fn install_default_binding_chain(extra: Option<BindingDispatcher>) {
  install_binding_dispatch(extra);
  add_binding_names(latexml_contrib::binding_names());
  add_binding_definitions(latexml_contrib::binding_definitions());
}

/// Warns, in the conversion's log, that the format loaded from [`format_fallback`] because no dump matching this TeX
/// tree could be built (`format_dumps`): format loading precedes the log, so each conversion says so where its status
/// is counted.
///
/// [`format_fallback`]: latexml_engine::dump_paths::format_fallback
pub fn note_format_build_failure() {
  if let Some(reason) = latexml_engine::dump_paths::format_build_failure() {
    Warn!(
      "dump",
      "build_failed",
      s!(
        "No format dump matches this TeX tree and none could be built ({reason}); the format was \
         loaded from {}",
        latexml_engine::dump_paths::format_fallback()
      )
    );
  }
}

pub struct ConversionResponse {
  pub result:       Option<String>,
  pub log:          String,
  pub status:       String,
  pub status_code:  usize,
  /// The file the core result was serialized into ([`Config::handoff_file`]); `result` is then `Some("")`.
  pub handoff_file: Option<String>,
}
pub struct Runtime {
  pub status:      String,
  pub status_code: usize,
}
pub struct Converter {
  runtime:       Runtime,
  ready:         bool,
  opts:          Config,
  core:          Core,
  /// How arXiv compiles the main source ([`Converter::note_main_source`]); a session applies it before its preloads,
  /// and a converter never told its source is a LaTeX, PDF one.
  compile_route: CompileRoute,
  /// The session's own log (its preloads), which the next conversion's log opens with (Perl's `$$self{log}`,
  /// LaTeXML.pm:98-137, 154).
  session_log:   String,
}

impl Converter {
  pub fn from_config(opts: Config) -> Converter {
    // Every field named (no `..Default`): a new option fails to compile until it is wired.
    let core = Core::new(CoreOptions {
      model:            None,
      verbosity:        Some(opts.verbosity),
      include_comments: opts.include_comments.or(Some(false)),
      strict:           opts.strict,
      include_styles:   opts.include_styles,
      preload:          opts.preload.clone(),
      search_paths:     opts.search_paths.clone(),
      nomathparse:      opts.nomathparse,
      source_map:       opts.source_map,
      // Perl Core.pm L60-61: seed State PERL_INPUT_ENCODING from --inputencoding
      // (the Mouth reads it per-line to decode source bytes). `None` ⇒ utf-8.
      input_encoding:   opts.inputencoding.clone(),
      documentid:       opts.documentid.clone(),
      graphics_paths:   None,
    });
    Converter {
      runtime: Runtime {
        status:      String::new(),
        status_code: 3,
      },
      ready: false,
      opts,
      core,
      compile_route: CompileRoute::default(),
      session_log: String::new(),
    }
  }

  /// Records, before a session's preloads load, whether `source` (a path or `literal:` content) is a plain TeX
  /// document: arXiv AutoTeX's tex-vs-latex test (`compile_route`'s cues). latexml.sty's preload registers an
  /// `\AddToHook`, which autoloads the LaTeX format; for a plain document that rebound `\end`, so the document's own
  /// `\end` raised "`\endgroup` Attempt to close a group that switched to mode vertical" (stopped full-arXiv run 329:
  /// 27 of 16,333 papers, 0911.4241, 1001.3079, hep-th9310069), and pstricks.tex took its LaTeX branch (repro
  /// loader/latexml_preload_keeps_plain.tex). A LaTeX document keeps the format at preload time, pdflatex's order.
  /// Also records a DVI driver class option. Every caller that prepares a session first tells it its source; a
  /// streaming restart or a supplement is a converter of its own and is told again.
  pub fn note_main_source(&mut self, source: &str) { self.compile_route = compile_route(source); }
  /// Prepare the session, logging it (a failing `--preload`, the dump loads) into the session log, as Perl's
  /// `initialize_session` binds the log first (LaTeXML.pm:98).
  pub fn initialize_session(&mut self) -> Result<()> {
    self.bind_log();
    let result = self.initialize_session_logged();
    let log = self.flush_log();
    self.session_log.push_str(&log);
    result
  }

  fn initialize_session_logged(&mut self) -> Result<()> {
    // Per-conversion thread-local state owned by engine & package crates
    // (the core's is `latexml_core::reset_conversion_state`, run by
    // `initialize_singletons`): resets frontmatter/title-page/pdftex/lua/
    // bibtex/splice/siunitx caches and the contrib closure-macro names so persistent workers never leak across papers.
    latexml_engine::reset_conversion_state();
    latexml_package::reset_conversion_state();
    latexml_contrib::reset_conversion_state();
    // The main source's kind, for the preloads below and the document's PDF mode
    // (`core_interface::establish_pdf_output_mode`).
    state::set_plain_tex_document(self.compile_route.plain_tex);
    state::set_dvi_driver_option(self.compile_route.dvi);
    state::set_pdf_driver_option(self.compile_route.pdf);
    state::set_figure_output_cue(self.compile_route.figures);
    // The source bundle's date, ar5iv's archival clock — reset every session, so a persistent worker thread never
    // carries one paper's date into the next.
    state::set_source_date_epoch(self.opts.source_date_epoch);
    // The front ends' runaway limits, before the preloads so a latexml.sty option overrides them (OD #1080).
    if let Some(limit) = self.opts.if_limit {
      state::set_if_limit(limit);
    }
    if let Some(limit) = self.opts.absorb_limit {
      state::set_absorb_limit(limit);
    }
    // Install the binding-resolution priority chain (rhai > contrib > package)
    // — the single source of resolution policy, shared with the integration-test
    // harness via `install_binding_dispatch`.
    install_default_binding_chain(self.opts.extra_bindings_dispatch.clone());
    // Prepare LaTeXML object — load mode-specific pool + user preloads.
    // Perl: $self->initializeState($mode.".pool", @{$$self{preload} || []})
    // For `--bibtex` (mode = BibTeX), Perl `Common/Config.pm:406`
    // unshifts ['TeX.pool', 'LaTeX.pool', 'BibTeX.pool'] into the preload
    // list. `BibTeX.pool` already begins with `LoadPool('LaTeX')` (and
    // LaTeX with TeX), so we only need the BibTeX entry — the transitive
    // chain handles the rest, and pool loads are idempotent.
    // The format's dump must be built from the TeX tree this process reads packages from; one is
    // built when none is (`format_dumps`), before the first format loads.
    crate::format_dumps::ensure_format_dumps();
    let mut preloads = match self.opts.mode {
      Some(DigestionMode::BibTeX) => vec![s!("TeX.pool"), s!("BibTeX.pool")],
      _ => vec![s!("TeX.pool")],
    };
    preloads.extend(self.core.preload.iter().cloned());
    self.core.initialize_singletons(preloads)?;
    crate::core_interface::late_failure::injected_session()?;
    // A first line `%&amstex` makes TeX start from the AMS-TeX format: the document reads as one beginning with
    // `\input amstex` (`digest_setup`). Perl reads the line as a comment (OD #1194).
    if self.compile_route.amstex {
      Info!(
        "format",
        "amstex",
        "The first line `%&amstex` requests the AMS-TeX format: inputting amstex"
      );
    }
    state::assign_value(
      "lx@format@amstex",
      self.compile_route.amstex,
      Some(state::Scope::Global),
    );
    if self.opts.site {
      state::assign_value("SITE_DOCUMENT", true, Some(state::Scope::Global));
    }
    if let Some(dir) = self.opts.destination_directory.as_deref() {
      latexml_core::util::image::set_own_outputs(latexml_post::document::own_outputs(dir));
    }
    // Warm libkpathsea's per-format lazy-init tables before the first file
    // lookup, matching the CLI binaries (`latexml_oxide.rs` / `cortex_worker.rs`
    // spawn this at startup). The library entry — tests via the trip harness,
    // `latexml::api`, and downstream embedders — otherwise skips that prewarm,
    // so libkpathsea's lazy `kpathsea_init_format` runs *during* the first
    // lookups. When many conversion threads share the one process-global
    // kpathsea handle under load (e.g. `cargo test --tests`), that mid-flight
    // lazy init can transiently mis-resolve a support file → a spurious, flaky
    // "1 warning". Running it inline here guarantees the tables are complete
    // before `convert()` looks anything up, on every thread. Idempotent and a
    // fast no-op once warm; single-process/single-thread runs (the CLI, the
    // one-conversion-per-process cortex fleet) are unaffected. Honours the
    // CLI's `LATEXML_NO_KPATHSEA_PREWARM` benchmarking opt-out.
    if std::env::var_os("LATEXML_NO_KPATHSEA_PREWARM").is_none() {
      pathname::prewarm_kpathsea();
    }
    // Record which file-resolution backend this process resolved, so every log
    // carries it. A dead or degraded kpathsea is otherwise invisible — it looks
    // exactly like a document referencing files that do not exist — and issue
    // #304 cost days for want of this one line in the reporter's log.
    let (backend, why) = pathname::kpathsea_backend();
    Info!("kpathsea", "backend", s!("{} ({why})", backend.as_str()));
    for root in pathname::trimmed_texmf_roots() {
      let (var, given, used) = (root.var, &root.given, &root.used);
      Info!("kpathsea", "texmf_root", s!("{var}={given} read as {used}"));
    }
    self.ready = true;
    Ok(())
  }

  pub fn bind_log(&mut self) { latexml_core::util::logger::bind_log(); }
  /// Open the bound log with the session's log (once: a persistent converter's later conversions start clean);
  /// the cortex log mirror took it as it was logged.
  fn take_session_log(&mut self) {
    let log = std::mem::take(&mut self.session_log);
    if !log.trim().is_empty() {
      latexml_core::util::logger::append_logged_text(&format!("{}\n", log.trim_end()));
    }
  }
  pub fn flush_log(&mut self) -> String { latexml_core::util::logger::flush_log() }
  /// The log of a session that did not start ([`Converter::prepare_session`] failed), which no conversion's opens with.
  pub fn take_failed_session_log(&mut self) -> String { std::mem::take(&mut self.session_log) }

  pub fn convert(mut self, source: String) -> ConversionResponse {
    // This conversion's count of overflow interns starts at zero (`finish_response` reports it).
    arena::take_overflow_interns();
    // 1 Prepare for conversion
    // 1.1 Initialize session if needed:
    if !self.ready {
      self.note_main_source(&source);
      let _g_bootstrap = telemetry::phase(Phase::Bootstrap);
      if let Err(e) = self.initialize_session() {
        // We can't initialize, return error (in the log, after the session's):
        self.bind_log();
        self.take_session_log();
        e.log_fatal();
        self.session_log = self.flush_log();
      }
      drop(_g_bootstrap);
      if !self.ready {
        return ConversionResponse {
          result:       None,
          log:          std::mem::take(&mut self.session_log),
          status:       s!("Initialization failed."),
          status_code:  3,
          handoff_file: None,
        };
      }
    }

    // (after the session, whose start resets it)
    latexml_core::stomach::time_budget::set_post_follows(self.opts.post_follows);

    self.bind_log();
    self.take_session_log();
    // 1.2 Inform of identity, increase conversion counter. Perl `bin/latexml`
    // L83 logs `Note("$LaTeXML::IDENTITY processing $source")` UNCONDITIONALLY;
    // our banner adds the executable name, git revision and exact start time
    // (`identity.rs`). `Note!` itself does the log-always / stderr-gated split, so
    // the banner reaches `.latexml.log` even under `--quiet` (issue #763) while
    // still being muted on the console — no verbosity guard here.
    Note!(crate::identity::identity_banner());
    note_format_build_failure();
    // info!( "invoked as [$0 " . join(' ', @ARGV) . "]\n" if $$opts{verbosity} >= 1;

    // 1.3 Prepare for What's IN:
    // - We use a new temporary variable to avoid confusion with daemon caching
    // - Math needs to magically trigger math mode if needed
    // - Fragments need to have a default pre- and postamble, if none provided
    // Perl LaTeXML.pm:165-172 keys BOTH ambles on `whatsin`; see
    // `resolve_amble`. (The previous inline code keyed the postamble on
    // `whatsout`, dropping `\end{document}` / `\ensuremathpreceeds` for
    // fragment/math inputs.)
    let (current_preamble, current_postamble) = resolve_amble(
      &self.opts.whatsin,
      &self.opts.preamble,
      &self.opts.postamble,
    );
    // TODO:
    // 1.3.3 Archives need to get unpacked in a sandbox (with sufficient bookkeeping)
    //   elsif ($$opts{whatsin} =~ /^archive/) {
    //     // Sandbox the input
    //     $$opts{archive_sourcedirectory} = $$opts{sourcedirectory};
    //     my $sandbox_directory = File::Temp->newdir(TMPDIR => 1);
    //     $$opts{sourcedirectory} = $sandbox_directory;
    //     // Extract the archive in the sandbox
    //     $source = unpack_source($source, $sandbox_directory);
    //     if (!defined $source) {    // Unpacking failed to find a source
    //       $$opts{sourcedirectory} = $$opts{archive_sourcedirectory};
    //       my $log = $self->flush_log;
    // return { result => undef, log => $log, status => "Fatal:IO:Archive Can't detect a
    // source TeX file!", status_code => 3 }; } // Destination magic: If we expect an archive
    // on output, we need to invent the appropriate destination ourselves when not given.
    // // Since the LaTeXML API never writes the final archive file to disk, we just use a pretend
    // sourcename.zip:     if (($$opts{whatsout} =~ /^archive/) && (!$$opts{destination})) {
    //       $$opts{placeholder_destination} = 1;
    //       $$opts{destination}             = pathname_name($source) . ".zip"; } }

    // 1.4's sandbox (and EPUB's OPS/) is the latexml_oxide binary's archive output (issue 807).
    //   // 1.4 Prepare for What's OUT (if we need a sandbox)
    //   if ($$opts{whatsout} =~ /^archive/) {
    //     $$opts{archive_sitedirectory} = $$opts{sitedirectory};
    //     $$opts{archive_destination}   = $$opts{destination};
    // my $destination_name = $$opts{destination} ? pathname_name($$opts{destination}) :
    // 'document';     my $sandbox_directory = File::Temp->newdir(TMPDIR => 1);
    //     my $extension = $$opts{format};
    //     $extension =~ s/\d+$//;
    //     $extension =~ s/^epub|mobi$/xhtml/;
    //     my $sandbox_destination = "$destination_name.$extension";
    //     $$opts{sitedirectory} = $sandbox_directory;

    //     if ($$opts{format} eq 'epub') {
    //       $$opts{resource_directory} = File::Spec->catdir($sandbox_directory, 'OPS');
    // $$opts{destination} = pathname_concat(File::Spec->catdir($sandbox_directory, 'OPS'),
    // $sandbox_destination); }     else {
    //       $$opts{destination} = pathname_concat($sandbox_directory, $sandbox_destination); }
    //   }

    // 1.5 Prepare a daemon frame
    // ...

    // 2 Beginning Core conversion - digest the source:
    // my ($digested, $dom, $serialized) = (undef, undef, undef);
    // Should be this, but is overridden by withState.
    // local $SIG{'ALRM'} = sub { LaTeXML::Common::Error::Fatal('conversion','timeout',
    // "Conversion timed out after " . $$opts{timeout} . " seconds!\n"); };
    // alarm($$opts{timeout});
    // my $mode = ($$opts{type} eq 'auto') ? 'TeX' : $$opts{type};
    // Streaming (fragmented) conversion: digest and build interleave inside
    // `convert_streaming`, so the eager digest-then-build sequence below does
    // not apply. TeX/Box outputs revert to eager — they serialize the DIGESTED
    // list and never build a DOM, so there is nothing to fragment.
    if let Some(budget) = self.opts.streaming
      && !matches!(self.opts.format, OutputFormat::TeX | OutputFormat::Box)
    {
      let dom_result = {
        let _g = telemetry::phase(Phase::Build);
        self.core.convert_streaming(
          source,
          current_preamble,
          current_postamble,
          self.opts.mode.clone(),
          budget,
        )
      };
      let serialized = match dom_result {
        Ok(dom) => {
          note_rootless_document(&dom);
          let _g = telemetry::phase(Phase::Serialize);
          self.serialize_result(&dom)
        },
        Err(e) => {
          // Same resource-fatal surfacing as the eager DOM arm below.
          if matches!(e.category, ErrorCategory::StreamingRestart) {
            // Not a failure: the CLI reruns this document under --streaming
            // (the watermark crossed during the build; the digest arm above
            // handles the common digestion crossing).
            emit_info("streaming", "restart_watermark", &e.message);
          } else if matches!(e.target, ErrorTarget::Timeout) {
            // (handled here: post does not raise its stash again, `error::record_last_fatal`)
            latexml_core::stomach::take_stashed_resource_fatal();
            e.log_fatal();
          } else {
            let message = s!("{:?}", e);
            let err = || {
              Error!("document", "convert", message);
              Ok(())
            };
            err().ok();
          }
          (String::new(), None)
        },
      };
      // The SHARED tail, not a hand-copy of parts of it: this arm used to
      // reproduce only the verdict fold and silently skip the rest — so a
      // streamed run emitted no MARPA_ASF_STATS line (measured: the 131 MB
      // witness under MARPA_ASF_STATS=1 produced zero stats), and a streamed
      // `--source-map` run emitted `data:sourcepos` tags with NO decoder
      // table in the log. Streaming auto-activates on exactly the large
      // documents where both matter.
      return self.finish_response(serialized.0, serialized.1);
    }

    // Adaptive digestion (single pass): eager, until an RSS-driven yield seam
    // says the process is over the spill watermark — then the accumulated
    // bodies become streaming fragment 1 and digestion CONTINUES as pass 1,
    // instead of the from-scratch `StreamingRestart` (kept as the no-seam
    // fallback). A document that never crosses the watermark is built whole,
    // exactly as before.
    let digest_result = {
      let _g = telemetry::phase(Phase::Digest);
      self.core.digest_adaptive(
        source,
        current_preamble,
        current_postamble,
        self.opts.mode.clone(),
        crate::streaming_restart::transition_budget(),
      )
    };
    let digest_result = match digest_result {
      Ok(crate::core_interface::AdaptiveOutcome::Streamed(dom)) => {
        let dom = *dom;
        note_rootless_document(&dom);
        // Pass 1 + pass 2 + finalize already ran; serialize like the
        // `--streaming` branch above.
        let (serialized, handoff_file) = {
          let _g = telemetry::phase(Phase::Serialize);
          self.serialize_result(&dom)
        };
        return self.finish_response(serialized, handoff_file);
      },
      Ok(crate::core_interface::AdaptiveOutcome::Eager(d)) => Ok(d),
      Err(e) => Err(e),
    };
    let digested = match digest_result {
      Err(e) if matches!(e.category, ErrorCategory::StreamingRestart) => {
        // Not a failure: eager digestion stopped at the streaming-restart
        // watermark and the CLI reruns this document under --streaming. No
        // salvage (that would digest on), no Fatal line, no status change.
        emit_info("streaming", "restart_watermark", &e.message);
        return self.finish_response(String::new(), None);
      },
      Err(e) => {
        report_mut!().status_code = 3;
        e.log_fatal();
        // Perl L251-259: If digestion failed, try finishDigestion to salvage
        // whatever was partially consumed. This allows partial recovery where
        // the beginning of the document is valid but an error occurs midway.
        match self.core.digest_internal() {
          Ok(salvaged) if !salvaged.is_empty().unwrap_or(true) => {
            Info!(
              "recovery",
              "digest",
              "Salvaged partial output after fatal error"
            );
            salvaged
          },
          _ => Digested::from(List::new(Vec::new())),
        }
      },
      Ok(d) => d,
    };
    // 2.1 Now, convert to DOM and output, if desired.
    let dom_result: Result<Document>;
    let mut handoff_file = None;
    let serialized = match self.opts.format {
      OutputFormat::TeX => {
        let untex_result = { digested.untex() };
        match untex_result {
          Ok(tex) => tex,
          Err(e) => {
            return ConversionResponse {
              result:       None,
              log:          self.flush_log(),
              status:       s!("fatal:untex:{:?}", e),
              status_code:  3,
              handoff_file: None,
            };
          },
        }
      },
      OutputFormat::Box => {
        if self.opts.verbosity > 0 {
          digested.stringify()
        } else {
          digested.to_string()
        }
      },
      _ => {
        dom_result = {
          let _g = telemetry::phase(Phase::Build);
          self.core.convert_document(digested)
        };
        match dom_result {
          Ok(dom) => {
            note_rootless_document(&dom);
            let _g = telemetry::phase(Phase::Serialize);
            let serialized;
            (serialized, handoff_file) = self.serialize_result(&dom);
            serialized
          },
          Err(e) => {
            // A resource fatal (Timeout target — e.g. a cycle-guard abort
            // propagated out of math parsing, P1-4) must surface as the
            // standard `Fatal:` log line, not a generic document error;
            // otherwise the summary counts a fatal the log never shows.
            if matches!(e.category, ErrorCategory::StreamingRestart) {
              // Not a failure: the CLI reruns this document under --streaming.
              emit_info("streaming", "restart_watermark", &e.message);
            } else if matches!(e.target, ErrorTarget::Timeout) {
              // (handled here: post does not raise its stash again, `error::record_last_fatal`)
              latexml_core::stomach::take_stashed_resource_fatal();
              e.log_fatal();
            } else {
              let message = s!("{:?}", e);
              let err = || {
                Error!("document", "convert", message);
                Ok(())
              };
              err().ok();
            }
            String::new()
          },
        }
      },
    };

    self.runtime.status = get_status_message();
    self.runtime.status_code = get_status_code();
    // alarm(0)

    // 2.2 Bookkeeping in case fatal errors occurred
    // ...

    // 2.3 Clean up and exit if we only wanted the serialization of the core conversion
    // if ($serialized) {
    //   // If serialized has been set, we are done with the job
    //   // If we just processed an archive, clean up sandbox directory.
    //   if ($$opts{whatsin} =~ /^archive/) {
    //     rmtree($$opts{sourcedirectory});
    //     $$opts{sourcedirectory} = $$opts{archive_sourcedirectory}; }
    //   my $log = $self->flush_log;
    // return { result => $serialized, log => $log, status => $$runtime{status}, status_code =>
    // $$runtime{status_code} }; }

    // 3 If desired, post-process
    // my $result = $dom;
    // if ($$opts{post} && $dom && $dom->documentElement) {
    //   my $post_eval_return = eval {
    //     local $SIG{'ALRM'} = sub { die "alarm\n" };
    //     alarm($$opts{timeout});
    //     $result = $self->convert_post($dom);
    //     alarm(0);
    //     1;
    //   };
    //   // 3.1 Bookkeeping if a post-processing Fatal error occurred
    //   //// $$latexml{state}->noteStatus('fatal') if $latexml && $@; // Fatal Error?
    //   local $@ = 'Fatal:conversion:unknown Post-processing failed! (Unknown Reason)'
    //     if ((!$post_eval_return) && (!$@));
    //   if ($@) {    //Fatal occured!
    //     $$runtime{status_code} = 3;
    //     $@ = 'Fatal:conversion:unknown '.$@ unless $@ =~ /^Fatal:/;
    //     error!($@);
    //     //Since this is postprocessing, we don't need to do anything
    //     //   just avoid crashing...
    //     $result = undef; } }

    // // 4 Clean-up: undo everything we sandboxed
    // if ($$opts{whatsin} =~ /^archive/) {
    //   rmtree($$opts{sourcedirectory});
    //   $$opts{sourcedirectory} = $$opts{archive_sourcedirectory}; }
    // if ($$opts{whatsout} =~ /^archive/) {
    //   rmtree($$opts{sitedirectory});
    //   $$opts{sitedirectory} = $$opts{archive_sitedirectory};
    //   $$opts{destination}   = $$opts{archive_destination};
    //   if (delete $$opts{placeholder_destination}) {
    //     delete $$opts{destination}; } }

    // // 5 Output
    // // 5.1 Serialize the XML/HTML result (or just return the Perl object, if requested)
    // undef $serialized;
    // if ((defined $result) && ref($result) && (ref($result) =~ /^(:?LaTe)?XML/)) {
    //   if (($$opts{format} =~ 'x(ht)?ml') || ($$opts{format} eq 'jats')) {
    //     $serialized = $result->to_string(1); }
    //   elsif ($$opts{format} =~ /^html/) {
    //     if (ref($result) =~ '^LaTeXML::(Post::)?Document$') {    // Special for documents
    //       $serialized = $result->getDocument->to_stringHTML; }
    //     else {                                                   // Regular for fragments
    //       do {
    //         local $XML::LibXML::setTagCompression = 1;
    //         $serialized = $result->to_string(1);
    //         } } }
    //   elsif ($$opts{format} eq 'dom') {
    //     $serialized = $result; } }
    // else { $serialized = $result; }                              // Compressed case

    // 5.2 Finalize logging and return a response containing the document result, log and status
    self.finish_response(serialized, handoff_file)
  }

  /// The core result as a `String`, or (with [`Config::handoff_file`]) written to that file: `("", Some(path))`.
  /// A failed write is reported at Info, as post's own staging failure is, and the result falls back to the
  /// `String`, which post then stages itself or parses from memory.
  fn serialize_result(&self, dom: &Document) -> (String, Option<String>) {
    let Some(path) = self.opts.handoff_file.as_deref() else {
      return (dom.serialize_to_string(), None);
    };
    // The destination's directory may not exist yet (the page writer creates it later).
    let written = std::path::Path::new(path)
      .parent()
      .filter(|dir| !dir.as_os_str().is_empty())
      .map_or(Ok(()), std::fs::create_dir_all)
      .and_then(|()| dom.serialize_to_file(std::path::Path::new(path)));
    match written {
      Ok(_) => (String::new(), Some(path.to_string())),
      Err(e) => {
        emit_info(
          "serialize",
          "handoff",
          &format!("could not serialize the core result to {path} ({e}); serializing in memory"),
        );
        (dom.serialize_to_string(), None)
      },
    }
  }

  /// The SHARED conversion tail: instrumentation flush (ASF stats, the
  /// `--source-map` decoder table), the Perl-faithful completion `Note!`, and
  /// response assembly. Every arm of `convert` must end here — the streaming
  /// arm used to return early with a hand-copy of the verdict fold alone,
  /// silently skipping the rest (no `MARPA_ASF_STATS` line, and a streamed
  /// `--source-map` run emitted `data:sourcepos` tags with no decoder ring).
  ///
  /// Recomputes `status`/`status_code` (idempotent reads of the REPORT
  /// counters), so diagnostics raised during serialization itself still reach
  /// the reported verdict — the streaming arm always did this; the eager path
  /// previously froze status before serializing.
  fn finish_response(
    &mut self,
    serialized: String,
    handoff_file: Option<String>,
  ) -> ConversionResponse {
    self.runtime.status = get_status_message();
    self.runtime.status_code = get_status_code();
    // (taken at every conversion's start too, so a count never carries over; a Debug line, as every document has one)
    let lent_interns = arena::take_overflow_interns();
    if self.opts.verbosity >= 0 {
      Debug!("arena", "strings_allocated", arena::len());
      Debug!(
        "arena",
        "overflow",
        s!("{lent_interns} strings interned while a text was lent went to the overflow page")
      );
      // Final token-read progress: the calibration basis for `token_limit`
      // and `CYCLE_GUARD_ACTIVATE` (the read-checkpoint accounting changed
      // in PR #249 — read_x_token/read_balanced now count too — so limits
      // must be recalibrated against THIS metric, not historical figures).
      Debug!("gullet", "progress", latexml_core::gullet::token_progress());
    }
    // MARPA_ASF_STATS=1: emit ASF instrumentation counters once
    // per converted document. Codex instrumentation plan, see
    // marpa/docs/ASF_PERFORMANCE_FINDINGS.md. The thread-local
    // accumulator is reset after the snapshot so per-document
    // figures are independent.
    latexml_math_parser::report_and_reset_asf_stats();
    // --source-map (#47/#92): serialise the `tag → file` decoder table into the
    // `.log` — latexml-oxide's existing conversion-metadata channel — rather than
    // inlining it into the output. The output carries only the anonymous integer
    // `tag` (in each `data:sourcepos`); this is its decoder ring, Source-Map-v3
    // `sources`-style (the array index *is* the tag). Keeping it out of the
    // HTML/XML keeps that output anonymisable: a consumer without the source
    // files sees only opaque tags. In-process embedders (e.g. the ar5iv-editor
    // server) read the same table programmatically via `source_table_snapshot()`.
    // Gated on the switch, so a normal conversion emits nothing.
    if source_map_enabled() {
      for (tag, sym) in source_table_snapshot().iter().enumerate() {
        arena::with(*sym, |src| {
          Info!("source-map", "source", s!("[{tag}] {src}"));
        });
      }
    }
    // Perl: Note("Conversion complete: " . $$runtime{status}); (LaTeXML.pm:315)
    // is reached only on success — a Fatal `die`s before it, and bin/latexml:127
    // then prints `"Conversion " . ($code == 3 ? 'failed' : 'complete')`. Rust
    // recovers from a Fatal (graceful degradation) instead of dying, so it reaches
    // this note even when status_code == 3; fold in bin/latexml's verdict here so
    // a fatal run reports "failed", never the self-contradictory "complete: N fatal
    // error". Success cases (status_code < 3) stay byte-identical.
    Note!(s!("{}", conversion_verdict(self.runtime.status_code)));
    // The panic-log guard's trigger (`cluster_cli`): a panic with the core's log still unflushed.
    #[cfg(any(debug_assertions, feature = "test-utils"))]
    if std::env::var_os("LATEXML_INJECT_PANIC").is_some_and(|at| at == "core_end") {
      panic!("LATEXML_INJECT_PANIC at the core's end");
    }
    let log = self.flush_log();
    // self->sanitize($log) if ($$runtime{status_code} == 3);

    ConversionResponse {
      result: Some(serialized),
      log,
      status: self.runtime.status.clone(),
      status_code: self.runtime.status_code,
      handoff_file,
    }
  }

  /// Convert in-memory `content` under the source name `name`, producing the
  /// HTML5-format core XML (the persistent server then post-processes it).
  /// Unlike [`Converter::convert`] (`literal:` → anonymous source), the source
  /// is *named*, so `--source-map` stamps its locators. Focused on the
  /// `Document`/HTML5 path the server uses — no amble wrapping, no TeX/Box
  /// output formats.
  pub fn convert_content_with_provenance(
    mut self,
    name: &str,
    content: String,
  ) -> ConversionResponse {
    // (no count carried in from an earlier conversion on this thread: see `convert`)
    arena::take_overflow_interns();
    // Load + digest through the shared top-level loader, so the source-context
    // setup is not duplicated here.
    let digested = match self.digest_content_with_provenance(name, content) {
      Ok(d) => d,
      Err(e) => {
        if !self.ready {
          return ConversionResponse {
            result:       None,
            log:          self.flush_log(),
            status:       s!("Initialization failed."),
            status_code:  3,
            handoff_file: None,
          };
        }
        report_mut!().status_code = 3;
        e.log_fatal();
        // Salvage whatever digested before the error (mirrors `convert`).
        match self.core.digest_internal() {
          Ok(salvaged) if !salvaged.is_empty().unwrap_or(true) => salvaged,
          _ => Digested::from(List::new(Vec::new())),
        }
      },
    };

    let serialized = {
      let _g = telemetry::phase(Phase::Build);
      match self.core.convert_document(digested) {
        Ok(dom) => {
          // No `note_rootless_document` here: this in-process entry is also
          // the editor's fallback for a fragment without `\begin{document}`
          // (lsp_server/server.rs), a legitimate transient state.
          let _g = telemetry::phase(Phase::Serialize);
          dom.serialize_to_string()
        },
        Err(e) => {
          // `Error!` expands into a `Result`-returning context; wrap it the
          // same way `convert` does so it composes in this `-> ConversionResponse` fn.
          // Timeout-target resource fatals get the standard `Fatal:` line
          // (see the sibling handler in `convert` — P1-4).
          if matches!(e.category, ErrorCategory::StreamingRestart) {
            // Not a failure: the CLI reruns this document under --streaming
            // (the watermark crossed during the build; the digest arm above
            // handles the common digestion crossing).
            emit_info("streaming", "restart_watermark", &e.message);
          } else if matches!(e.target, ErrorTarget::Timeout) {
            // (handled here: post does not raise its stash again, `error::record_last_fatal`)
            latexml_core::stomach::take_stashed_resource_fatal();
            e.log_fatal();
          } else {
            let message = s!("{:?}", e);
            let err = || {
              Error!("document", "convert", message);
              Ok(())
            };
            err().ok();
          }
          String::new()
        },
      }
    };

    // The verdict counts what building the document raised too — its own diagnostics, and the deferred ones replayed
    // once every reference is built (ruling 7e) — as `finish_response` recomputes it for `convert`; read after
    // digestion alone, a construction-time error left the status "No obvious problems".
    self.runtime.status = get_status_message();
    self.runtime.status_code = get_status_code();
    let log = self.flush_log();
    ConversionResponse {
      result: Some(serialized),
      log,
      status: self.runtime.status.clone(),
      status_code: self.runtime.status_code,
      handoff_file: None,
    }
  }

  pub fn prepare_session<'preplifetime>(
    &'preplifetime mut self,
    _opts: &'preplifetime Config,
  ) -> Result<()> {
    if !self.ready {
      self.initialize_session()?
    }
    Ok(())
  }

  /// Digest in-memory `content` as the **main document** named `name`, leaving
  /// the thread-local engine state **live**. Used by the persistent server to
  /// warm a preamble once (then resume body digestion in a fork child over the
  /// inherited state) and by [`Converter::convert_content_with_provenance`] for
  /// the in-process path.
  ///
  /// This is the in-memory twin of [`crate::core_interface::DigestionAPI::digest_file`]:
  /// same top-level spine — establish the source context, open the source,
  /// `digest_internal` — but the content is *supplied* rather than read from
  /// disk. It shares `core_interface::establish_source_context` with
  /// `digest_file` (so `SOURCEFILE`/`SOURCEDIRECTORY`/`SEARCHPATHS`/
  /// `GRAPHICSPATHS`/`\jobname` can't drift), making sibling
  /// `\usepackage`/`\input`/`\includegraphics` of local files resolve. The
  /// source is opened as a *named* mouth (not the anonymous `literal:`
  /// protocol) so locators carry `name` — the **provenance** that
  /// `--source-map` needs (`stamp_source_locator` only stamps
  /// `.tex`/`.ltx`/`.bbl`/`.bib` user sources). Initializes the session if
  /// needed; does not finalize a document.
  pub fn digest_content_with_provenance(
    &mut self,
    name: &str,
    content: String,
  ) -> Result<Digested> {
    if !self.ready {
      self.initialize_session()?;
    }
    self.bind_log();
    self.take_session_log();
    note_format_build_failure();
    // Top-level document load: establish the source context (SOURCEFILE,
    // SOURCEDIRECTORY, SEARCHPATHS, GRAPHICSPATHS, \jobname) so sibling
    // \usepackage/\input/\includegraphics of local files resolve. Shared with
    // `digest_file` via `establish_source_context` so the two can't drift.
    // (A continuation/nested mouth must NOT do this — see
    // `open_named_in_memory_mouth`.)
    let path = std::path::Path::new(name);
    let dir = path.parent().and_then(|p| p.to_str()).unwrap_or("");
    let jobname = path.file_stem().and_then(|s| s.to_str()).unwrap_or(name);
    crate::core_interface::establish_source_context(Some(name), jobname, dir);
    open_named_in_memory_mouth(name, content)?;
    self.core.digest_internal()
  }
}

/// Open a gullet mouth over in-memory `content` whose source is named `name`
/// (a real path/filename). Uses the Mouth's cached-content branch so locators
/// carry `name` rather than "Anonymous String".
///
/// Low-level and *position-agnostic*: it does NOT touch the document-global
/// `SOURCEDIRECTORY`/`SEARCHPATHS`, so it is safe for a continuation (the
/// forked child's body over already-inherited state) or a nested include. For
/// the *main* document load, go through `Converter::digest_named`, which
/// installs the document directory first.
pub fn open_named_in_memory_mouth(name: &str, content: String) -> Result<()> {
  use latexml_core::{
    gullet,
    mouth::{Mouth, MouthOptions},
  };
  let mouth = Mouth::create(name, MouthOptions {
    notes: true,
    content: Some(content),
    ..MouthOptions::default()
  })?;
  gullet::open_mouth(mouth, true);
  Ok(())
}

/// Resolve the `(preamble, postamble)` to wrap the source in, based on
/// the requested input chunk size. Faithful port of Perl `LaTeXML.pm`
/// L165-172 — note both ambles key on **`whatsin`** (not `whatsout`):
///
/// * `math` → `\begin{document}\ensuremathfollows` … `\ensuremathpreceeds\end{document}` (magic
///   math-mode trigger).
/// * `fragment` → the caller-supplied `preamble`/`postamble`, defaulting to `standard_preamble.tex`
///   / `standard_postamble.tex`.
/// * everything else (`document`, `archive`, …) → no wrapping.
pub(crate) fn resolve_amble(
  whatsin: &DataSize,
  preamble: &Option<String>,
  postamble: &Option<String>,
) -> (Option<String>, Option<String>) {
  match whatsin {
    DataSize::Math => (
      Some(s!("literal:\\begin{{document}}\\ensuremathfollows")),
      Some(s!("literal:\\ensuremathpreceeds\\end{{document}}")),
    ),
    DataSize::Fragment => (
      Some(
        preamble
          .clone()
          .unwrap_or_else(|| s!("standard_preamble.tex")),
      ),
      Some(
        postamble
          .clone()
          .unwrap_or_else(|| s!("standard_postamble.tex")),
      ),
    ),
    _ => (None, None),
  }
}

/// A built document with no root element — `\begin{document}` was never
/// digested, typically because an unbalanced `\ifX` (an undefined conditional
/// auto-`\newif`ed to `\iffalse`) skipped it through EOF — is a FATAL, not
/// an output. Both engines write the bare XML declaration for it (Perl too:
/// xwatermark-guide), but reporting it as status 2 with "output" hid a whole-
/// document loss behind an `Error:expected:\fi` line (skeyval-pokayoke2,
/// thesis-sample, xwatermark-guide in sweeps s109/s110). The messages are the
/// success signal, so the loss is named here — on the full-document `convert`
/// path (CLI, corpus harness, cortex_worker); the editor's in-process
/// fragment fallback is exempt. `Fatal!` logs and latches the sticky fatal at
/// the raise; the `Err` is not needed — serialization of the empty document
/// proceeds as before. Only a LaTeX document — one whose `\documentclass`
/// loaded a class (`document_class_filename`) — has a `\begin{document}` to
/// miss: a source that is all comments (arXiv's `%auto-ignore` placeholders,
/// 53 papers of sandbox 2605, e.g. 2605.00131; 28 of 2606) or a plain-TeX
/// file that typesets nothing lost no content, and stays clean as in Perl,
/// with an Info that the page is empty.
/// Guards
/// `perfect_kernel_batch56::document_without_a_root_is_a_fatal`,
/// `perfect_kernel_batch56::comment_only_source_is_not_a_fatal`.
fn note_rootless_document(dom: &Document) {
  // A Fatal already on record (TooManyErrors, a resource fuse) explains the
  // loss; do not add a second line for the same event.
  if dom.get_document().get_root_element().is_some() || get_status_code() >= 3 {
    return;
  }
  if !state::has_value("document_class_filename") {
    Info!(
      "document",
      "empty",
      "The source typeset nothing: the output is an empty document"
    );
  } else {
    let _: Result<()> = (|| {
      Fatal!(
        Document,
        Malformed,
        "The conversion built a document with no root element: \\begin{document} was never \
         reached (an unbalanced conditional skipped it?); the output is empty"
      );
    })();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn amble_math_wraps_both_ends() {
    // Perl LaTeXML.pm:166-168 — math sets BOTH preamble and postamble.
    let (pre, post) = resolve_amble(&DataSize::Math, &None, &None);
    assert_eq!(
      pre.as_deref(),
      Some("literal:\\begin{document}\\ensuremathfollows")
    );
    assert_eq!(
      post.as_deref(),
      Some("literal:\\ensuremathpreceeds\\end{document}")
    );
  }

  #[test]
  fn amble_fragment_defaults_to_standard_files() {
    let (pre, post) = resolve_amble(&DataSize::Fragment, &None, &None);
    assert_eq!(pre.as_deref(), Some("standard_preamble.tex"));
    assert_eq!(post.as_deref(), Some("standard_postamble.tex"));
  }

  #[test]
  fn amble_fragment_honors_explicit_files() {
    let (pre, post) = resolve_amble(
      &DataSize::Fragment,
      &Some("my_pre.tex".into()),
      &Some("my_post.tex".into()),
    );
    assert_eq!(pre.as_deref(), Some("my_pre.tex"));
    assert_eq!(post.as_deref(), Some("my_post.tex"));
  }

  #[test]
  fn amble_document_and_archive_have_no_wrapping() {
    assert_eq!(
      resolve_amble(&DataSize::Document, &None, &None),
      (None, None)
    );
    assert_eq!(
      resolve_amble(&DataSize::Archive, &None, &None),
      (None, None)
    );
  }

  /// A first-line format request as pdftex (TL 2025, `parse_first_line = t`) reads it: each row checked with pdftex
  /// on a file printing `\fmtname` (AmS-TeX or plain). The rows under arXiv's header are ours: pdftex reads the first
  /// line alone, which the author's was.
  #[test]
  fn amstex_format_request_is_read_as_pdftex_reads_it() {
    for (first_line, amstex) in [
      ("%&amstex\n", true),
      ("%&amstex\r\n", true),
      ("%&amstex\r", true),
      ("%&amstex  \n", true),
      ("%& amstex\n", true),
      ("%&\tamstex\n", true),
      ("%&amstex -translate-file=cp227.tcx\n", true),
      ("%&AMSTeX\n", false),
      ("%&amstex,\n", false),
      ("%&amstex\ttab\n", false),
      ("%&-translate-file=cp227.tcx amstex\n", false),
      ("\u{feff}%&amstex\n", false),
      ("x %&amstex\n", false),
      ("% a comment\n%&amstex\n", false),
      ("%&latex\n", false),
      (
        "%Paper: hep-th/9410188\n%From: a@b.c\n%Date: Mon, 24 Oct 94\n\n\n%&amstex\n",
        true,
      ),
      (
        "%Paper: hep-th/9410188\r\n%From: a@b.c\r\n%Date: 24 Oct 94\r\n%Date (revised): 1 Nov 94\r\n%&amstex\r\n",
        true,
      ),
      (
        "%Paper: hep-th/9410188\n%From: a@b.c\n%Date: 24 Oct 94\n%&amslplain\n",
        false,
      ),
      (
        "%Paper: hep-th/9410188\n%From: a@b.c\n% a comment\n%&amstex\n",
        false,
      ),
      ("%Paper: hep-th/9410188\n\\def\\x{}\n%&amstex\n", false),
      ("%Paper: hep-th/9410188\n", false),
      ("\n%&amstex\n", false),
      ("%Date: 24 Oct 94\n%&amstex\n", false),
    ] {
      let text = format!("{first_line}\\bye\n");
      assert_eq!(requests_amstex_format(&text), amstex, "{first_line:?}");
      assert_eq!(
        compile_route(&format!("literal:{text}")).amstex,
        amstex,
        "{first_line:?}"
      );
    }
  }

  /// `compile_route`'s tex-vs-latex and DVI cues (62a, stopped full-arXiv run 329; reviewer probes): a LaTeX
  /// document must never read as plain, which drops the preload-time format (ar5iv's locked `\today`).
  #[test]
  fn compile_route_of_main_sources() {
    const PLAIN_TEX: CompileRoute = CompileRoute {
      plain_tex: true,
      dvi:       false,
      pdf:       false,
      figures:   state::FigureOutputCue::Undecided,
      amstex:    false,
    };
    const LATEX_PDF: CompileRoute = CompileRoute {
      plain_tex: false,
      dvi:       false,
      pdf:       false,
      figures:   state::FigureOutputCue::Undecided,
      amstex:    false,
    };
    const LATEX_DVI: CompileRoute = CompileRoute {
      plain_tex: false,
      dvi:       true,
      pdf:       false,
      figures:   state::FigureOutputCue::Undecided,
      amstex:    false,
    };
    const LATEX_PDF_OPTION: CompileRoute = CompileRoute {
      plain_tex: false,
      dvi:       false,
      pdf:       true,
      figures:   state::FigureOutputCue::Undecided,
      amstex:    false,
    };
    let route_of = |code: &str| compile_route(&format!("literal:{code}"));
    assert_eq!(route_of("Hello.\n\\bye\n"), PLAIN_TEX);
    assert_eq!(route_of("\\documentclass{article}\n"), LATEX_PDF);
    assert_eq!(route_of("\\documentstyle{article}\n"), LATEX_PDF);
    // `\begin{document}` in an open `\ifpdf`/`\ifCLASSINFOpdf` true branch (2105.10205, 2502.09129): PDF, over a DVI
    // driver option; not with the branch closed, after its `\else` (1012.0815), inside a group or a definition, after
    // `\newif`, past another conditional, or with a second `\begin{document}`.
    let ieee = "\\documentclass[journal]{IEEEtran}\n\\ifCLASSINFOpdf\n\\hyphenation{}\n\\begin{document}\nA\n";
    assert_eq!(route_of(ieee), LATEX_PDF_OPTION);
    assert_eq!(
      route_of("\\documentclass[dvips]{article}\\usepackage{ifpdf}\\ifpdf %\n\\begin{document}"),
      LATEX_PDF_OPTION
    );
    for not_open in [
      "\\documentclass{IEEEtran}\\ifCLASSINFOpdf\\else\\fi\\begin{document}",
      "\\documentclass{IEEEtran}\\ifCLASSINFOpdf\\else\n\\begin{document}",
      "\\documentclass{IEEEtran}\\ifCLASSINFOpdf\\ifx\\a\\b\\fi\\begin{document}",
      "\\documentclass{article}\\def\\x{\\ifpdf}\\begin{document}",
      "\\documentclass{article}{\\ifpdf}\\begin{document}",
      "\\documentclass{article}\\newif\\ifpdf\n\\begin{document}",
      "\\documentclass{article}\\ifpdfx\\begin{document}",
      "\\documentclass{article}% \\ifpdf\n\\begin{document}",
      "\\documentclass{article}\\ifpdf\\begin{document}A\\fi\\begin{document}B",
    ] {
      assert_eq!(route_of(not_open), LATEX_PDF, "{not_open}");
    }
    // CR-only (old Mac) and CRLF line ends: a comment line does not swallow the class.
    assert_eq!(
      route_of("% Mac file\r\\documentclass{article}\r"),
      LATEX_PDF
    );
    assert_eq!(
      route_of("% PC file\r\n\\documentclass{article}\r\n"),
      LATEX_PDF
    );
    // A commented class is no class; `\%` is a character, `\\%` a control symbol before a comment.
    assert_eq!(route_of("% \\documentclass{article}\nHello.\n"), PLAIN_TEX);
    assert_eq!(route_of("100\\% \\documentclass{article}\n"), LATEX_PDF);
    assert_eq!(route_of("x\\\\% \\documentclass{article}\n"), PLAIN_TEX);
    // A main file that `\input`s its preamble.
    assert_eq!(
      route_of("\\input pre\n\\begin{document}\nX\n\\end{document}\n"),
      LATEX_PDF
    );
    // A `.sty` a `filecontents` writes ends with its own `\endinput`; `\endinputs` is no `\endinput`.
    assert_eq!(
      route_of(
        "\\begin{filecontents*}{x.sty}\n\\def\\x{}\n\\endinput\n\\end{filecontents*}\n\\documentclass[dvips]{article}\n"
      ),
      LATEX_DVI
    );
    assert_eq!(
      route_of("\\def\\endinputs{}\n\\documentclass{article}\n"),
      LATEX_PDF
    );
    assert_eq!(route_of("\\begin {document}\nX\n"), LATEX_PDF);
    // TeX reads no further than `\endinput`.
    assert_eq!(
      route_of("Hello.\n\\endinput\n\\documentclass{article}\n"),
      PLAIN_TEX
    );
    // AMSTeX's own `\documentstyle` counts as LaTeX (plain AMSTeX measured worse; see `compile_route`).
    assert_eq!(
      route_of("\\input amstex\n\\documentstyle{amsppt}\n\\document\nX\n\\enddocument\n"),
      LATEX_PDF
    );
    // A DVI driver class option, unless the file sets `\pdfoutput=1` (exactly 1).
    assert_eq!(
      route_of("\\documentclass[12pt,dvips]{article}\n"),
      LATEX_DVI
    );
    assert_eq!(
      route_of("\\pdfoutput=1\n\\documentclass[dvips]{article}\n"),
      LATEX_PDF
    );
    assert_eq!(
      route_of("\\pdfoutput = 1\n\\documentclass[dvips]{article}\n"),
      LATEX_PDF
    );
    assert_eq!(
      route_of("\\pdfoutput=10\n\\documentclass[dvips]{article}\n"),
      LATEX_DVI
    );
    // The `pdftex` driver option: a pdflatex document (2210.04612's MDPI template, `logo-*.eps` beside PNG figures).
    assert_eq!(
      route_of("\\documentclass[journal,article,pdftex]{Definitions/mdpi}\n"),
      LATEX_PDF_OPTION
    );
    // A `#` name is a macro's call-time argument, no preamble: plain TeX stays plain (hep-ph9210212's
    // `\def\inputrefs#1{…\input #1…}`, hep-th0703274's `\input #1.aux`).
    assert_eq!(
      route_of("\\def\\inputrefs#1{\\input #1 }\n\\inputrefs{refs}\n\\bye\n"),
      PLAIN_TEX
    );
    // A wrapper main file naming only its preamble and body (one level of `\input`/`\include`).
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      dir.path().join("wpre.tex"),
      "\\documentclass[dvips]{article}\n",
    )
    .unwrap();
    std::fs::write(
      dir.path().join("wbody.tex"),
      "\\begin{document}X\\end{document}\n",
    )
    .unwrap();
    let main = dir.path().join("w.tex");
    std::fs::write(&main, "\\input{wpre}\n\\include{wbody}\n").unwrap();
    assert_eq!(compile_route(&main.to_string_lossy()), LATEX_DVI);
    std::fs::write(dir.path().join("wplain.tex"), "Hello.\n").unwrap();
    std::fs::write(&main, "\\input wplain\n\\bye\n").unwrap();
    assert_eq!(compile_route(&main.to_string_lossy()), PLAIN_TEX);
    // Two levels: main → setup → preamble.
    std::fs::write(dir.path().join("setup.tex"), "\\input wpre\n").unwrap();
    std::fs::write(&main, "\\input setup\n\\input wbody\n").unwrap();
    assert_eq!(compile_route(&main.to_string_lossy()), LATEX_DVI);
    // An input in `\iffalse … \fi` is not read; a dual-mode macro file's `\ifx\documentclass\undefined` is no class.
    std::fs::write(
      dir.path().join("dual.tex"),
      "\\ifx\\documentclass\\undefined\\def\\x{}\\fi\n",
    )
    .unwrap();
    std::fs::write(
      &main,
      "\\iffalse\\input{wpre}\\fi\n\\input dual\nHello.\n\\bye\n",
    )
    .unwrap();
    assert_eq!(compile_route(&main.to_string_lossy()), PLAIN_TEX);
    // An input name only TeX resolves leans LaTeX; `\iffalse … \else` keeps its `\else` branch.
    std::fs::write(&main, "\\def\\pre{wpre}\\input{\\pre}\nX \\today\n\\bye\n").unwrap();
    assert_eq!(compile_route(&main.to_string_lossy()), LATEX_PDF);
    std::fs::write(
      &main,
      "\\iffalse\\input{dual}\\else\\input{wpre}\\fi\n\\input wbody\n",
    )
    .unwrap();
    assert_eq!(compile_route(&main.to_string_lossy()), LATEX_DVI);
    // Commands plain TeX cannot run.
    assert_eq!(route_of("\\usepackage{amsmath}\nX\n"), LATEX_PDF);
    assert_eq!(route_of("\\include{chap}\n"), LATEX_PDF);
    assert_eq!(route_of("\\includegraphics{x}\n\\bye\n"), PLAIN_TEX);
    // The main file's `\pdfoutput=1` holds against a followed file's `[dvips]`.
    std::fs::write(&main, "\\pdfoutput=1\n\\input{wpre}\n\\include{wbody}\n").unwrap();
    assert_eq!(compile_route(&main.to_string_lossy()), LATEX_PDF);
  }

  /// `figure_output_cue`: the figures a source includes, resolved in its tree, and a pstricks load (65f; 1012.0815's
  /// EPS figures beside an unincluded PDF, 1002.1751's pstricks).
  #[test]
  fn figure_output_cue_of_sources() {
    use state::FigureOutputCue::{Dvi, Pdf, Undecided};
    let dir = tempfile::tempdir().expect("tempdir");
    let write = |name: &str, content: &str| {
      let path = dir.path().join(name);
      std::fs::create_dir_all(path.parent().unwrap()).unwrap();
      std::fs::write(path, content).unwrap();
    };
    let cue = |code: &str| figure_output_cue(&uncommented_code(code), Some(dir.path()));
    write("figs/a.eps", "");
    write("figs/b.png", "");
    write("figs/c.eps", "");
    write("figs/c.pdf", "");
    write("doc/manual.pdf", "");
    write("img/d.EPS", "");
    // An EPS-only figure, by name or extension-less; one that is PNG only; one in both forms decides nothing.
    assert_eq!(cue("\\includegraphics[width=1cm]{figs/a.eps}"), Dvi);
    assert_eq!(cue("\\includegraphics{figs/a}"), Dvi);
    assert_eq!(
      cue("\\includegraphics{figs/a}\\includegraphics{figs/b}"),
      Pdf
    );
    assert_eq!(cue("\\includegraphics{figs/c}"), Undecided);
    // A missing figure, a macro argument, a commented or `\iffalse`d include: nothing.
    assert_eq!(cue("\\includegraphics{figs/none}"), Undecided);
    assert_eq!(cue("\\includegraphics{../figs/a}"), Undecided);
    assert_eq!(cue("\\def\\f#1{\\includegraphics{#1}}"), Undecided);
    assert_eq!(cue("% \\includegraphics{figs/a}\n"), Undecided);
    assert_eq!(cue("\\iffalse\\includegraphics{figs/a}\\fi"), Undecided);
    // `\graphicspath`, an upper-case extension, the epsf/psfig family, AASTeX's `\plotone`.
    assert_eq!(cue("\\graphicspath{{img/}}\\includegraphics{d}"), Dvi);
    assert_eq!(cue("\\epsfig{file=figs/a.eps,width=3cm}"), Dvi);
    assert_eq!(cue("\\psfig{figure=figs/b.png}"), Pdf);
    assert_eq!(cue("\\epsfbox{figs/a.eps}"), Dvi);
    assert_eq!(cue("\\plotone{figs/a.eps}"), Dvi);
    // pstricks; its pdflatex front ends.
    assert_eq!(cue("\\usepackage{pstricks,pst-node}"), Dvi);
    assert_eq!(cue("\\usepackage{pst-plot}"), Dvi);
    assert_eq!(cue("\\input pstricks"), Dvi);
    assert_eq!(
      cue("\\usepackage{pstricks}\\usepackage{auto-pst-pdf}"),
      Undecided
    );
    assert_eq!(cue("\\usepackage{pstricks}\\includegraphics{figs/b}"), Pdf);
    // Only when every included figure resolves: a missing or run-time-named one leaves the tree's files to decide.
    assert_eq!(
      cue("\\includegraphics{figs/a}\\includegraphics{figs/none}"),
      Undecided
    );
    assert_eq!(
      cue("\\includegraphics{figs/a}\\includegraphics{\\figdir/b}"),
      Undecided
    );
    // epstopdf's conversions beside an EPS figure, or an epstopdf load, are no PDF cue: arXiv compiled such sources
    // with latex+dvips (1806.00093, 1804.02991: Producer "dvips + GPL Ghostscript").
    write("figs/e.eps", "");
    write("figs/e-eps-converted-to.pdf", "");
    assert_eq!(cue("\\includegraphics{figs/e}"), Dvi);
    assert_eq!(cue("\\includegraphics{figs/e.eps}"), Dvi);
    assert_eq!(cue("\\usepackage{epstopdf}\\includegraphics{figs/a}"), Dvi);
    // A file the main file inputs.
    write("sec.tex", "\\includegraphics{figs/b.png}\n");
    assert_eq!(cue("\\input{sec}"), Pdf);
    // No directory: nothing resolves.
    assert_eq!(
      figure_output_cue("\\includegraphics{figs/a}", None),
      Undecided
    );
  }
}
