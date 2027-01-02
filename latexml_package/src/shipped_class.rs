//! Shared helper: the shipped class file a class-family binding reads or inspects (`compositio_cls`, `jinst_cls`,
//! `mn2e_cls`).
use latexml_core::definition::origin::ProvideOnlyGuard;

pub use crate::engine::latex_constructs::{FNSYMBOL_TITLE_MARKS, TitleMarkLine};
use crate::{
  engine::latex_constructs::{BoundMaketitle, body_title_marks, declare_package_title_marks},
  prelude::*,
};

/// The class file in the paper's source that the family binding `binding` interprets: the class the document asked for
/// when the loader answered it with this binding, else the binding's own name; `None` when the source does not have it.
/// The request is the fallback's (`fallback_request`, when its `fallback_target` is this binding: a renamed `JINST_mod`
/// or `myJINST`, 1307.5525, 1407.3938, and a path-prefixed request loaded as its basename's binding,
/// `JINST-Sample-files/JINST`, whose class is in a subdirectory: 1504.01965, 1410.4420, 1805.09245; `load_class`), or
/// the load's own `\@currname` when it names the binding with a directory (the raw load of a basename-keyed package
/// binding resolves its directory the same way, `input_definitions`).
pub fn requested_shipped_class(binding: &str) -> Result<Option<String>> {
  let is_binding = |name: &str| {
    let name = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let name = strip_cls(name);
    name.eq_ignore_ascii_case(binding)
  };
  let fallback_request = lookup_string("fallback_request");
  let currname = Expand!(Tokens!(T_CS!("\\@currname"))).to_string();
  let class = if !fallback_request.is_empty() && is_binding(&lookup_string("fallback_target")) {
    strip_cls(&fallback_request)
  } else if is_binding(&currname) {
    strip_cls(&currname)
  } else {
    binding
  };
  Ok(
    find_file(
      class,
      Some(FindFileOptions {
        ext_type: Some(Cow::Borrowed("cls")),
        forbid_ltxml: true,
        ..Default::default()
      }),
    )
    .map(|_| class.to_string()),
  )
}

/// A stand-in binding's answer when the source lacks the class it reads raw ([`requested_shipped_class`] is `None`):
/// OmniBus, with the loader's missing-file status and `missing_file` Warning for a class it has no binding for
/// (`load_class`; Perl Package.pm:2717-2728), which the binding's presence kept the loader from raising — pdflatex
/// stops on the missing file. Not again for a request the prefix fallback answered with this binding: the loader
/// warned for it. an.cls (astro-ph0611016), cimento, compositio, jinst, the apa family.
pub fn omnibus_without_copy(binding: &str) -> Result<()> {
  let fallback_target = lookup_string("fallback_target");
  let answered = !lookup_string("fallback_request").is_empty()
    && strip_cls(
      fallback_target
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default(),
    )
    .eq_ignore_ascii_case(binding);
  if !answered {
    let name = Expand!(Tokens!(T_CS!("\\@currname"))).to_string();
    let name = if name.is_empty() {
      binding.to_string()
    } else {
      name
    };
    note_status(LogStatus::Missing, Some(&s!("{name}.cls")));
    Warn!(
      "missing_file",
      &name,
      s!("Can't find binding for class {name} (using OmniBus)"),
      "Anticipate undefined macros or environments"
    );
  }
  LoadClass!("OmniBus");
  Ok(())
}

/// The text of the class file [`requested_shipped_class`] finds, its bytes read as Latin-1 characters; `None` when
/// the source does not have it or it cannot be read (so a family binding takes its no-copy choices). A family binding
/// reads the copy the paper ships to follow its version where the versions conflict (`mn2e_cls`, `mdpi_cls`,
/// `jfm_cls`). A copy the document writes with `{filecontents}` is read where the dependency scan reads it, from the
/// virtual files (`require_dependencies_only`).
pub fn shipped_class_text(binding: &str) -> Result<Option<String>> {
  Ok(requested_shipped_class(binding)?.and_then(|class| shipped_file_text(&class, "cls")))
}

/// The text of the paper's copy of the file a stand-in binding answers ([`require_shipped_packages`]'s request: the
/// load's `\@currname`, or the request a versioned fallback answers with this binding), read as
/// [`shipped_class_text`] reads a class; `None` when the source has no copy. The ICML styles read the notice strings
/// a copy edits (`\ICML@appearing`: 2606.28747's "3rd AI for Math Workshop", 2604.14572, 2507.02987, 2506.09099).
pub fn shipped_copy_text(ext: &str) -> Result<Option<String>> {
  let request = stand_in_request()?;
  Ok(if request.is_empty() {
    None
  } else {
    shipped_file_text(&request, ext)
  })
}

/// The text of the file `file` of type `ext` in the paper's source (not a binding), decoded as the mouth decodes a
/// file it reads, or the virtual file a `{filecontents}` wrote. A binding that serves every version of a generic file
/// reads the copy TeX would load where the versions conflict (epsf's size reset, `epsf_sty`).
pub fn shipped_file_text(file: &str, ext: &str) -> Option<String> {
  read_shipped_file(file, ext).map(|(text, _)| text)
}

/// [`shipped_file_text`], and whether the file on disk is UTF-8.
fn read_shipped_file(file: &str, ext: &str) -> Option<(String, bool)> {
  let text_and_whether_utf8 = |bytes: &[u8]| {
    (
      mouth::decode_input_bytes(bytes),
      str::from_utf8(bytes).is_ok(),
    )
  };
  find_file(
    file,
    Some(FindFileOptions {
      ext_type: Some(Cow::Owned(ext.to_string())),
      forbid_ltxml: true,
      ..Default::default()
    }),
  )
  .and_then(|path| {
    vfs_read(&path).map(|text| (text, false)).or_else(|| {
      std::fs::read(path)
        .ok()
        .map(|bytes| text_and_whether_utf8(&bytes))
    })
  })
}

/// `RawTeX!` of code that quotes the text of the paper's `file` of type `ext` ([`shipped_file_text`]). A UTF-8 file's
/// characters are read as themselves; one in an 8-bit encoding has its bytes for characters, and a `{filecontents}`
/// the document's own, which the document's encoding reads.
pub fn raw_tex_quoting_file(code: &str, file: &str, ext: &str) -> Result<()> {
  match read_shipped_file(file, ext) {
    Some((_, false)) => raw_tex_of_file(code),
    _ => raw_tex(code),
  }
}

/// Does `text` (a class file's) load `package` with `\RequirePackage`/`\usepackage` outside a comment, alone or in a
/// list (`\RequirePackage{graphicx,epstopdf}`), its options spanning lines or not (aa.cls's
/// `\RequirePackage[colorlinks=true,⏎ linkcolor=blue, …]{hyperref}`)? A load inside a conditional or a hook
/// (`\IfFileExists`, `\AtBeginDocument`) counts; `\RequirePackageWithOptions` does not.
pub fn class_text_loads(text: &str, package: &str) -> bool {
  class_text_loads_at(text, package).is_some()
}

/// Where in `text`'s [`class_code`] it first loads `package` ([`class_text_loads`]).
pub fn class_text_loads_at(text: &str, package: &str) -> Option<usize> {
  let code = class_code(text);
  let commands = ["\\RequirePackage", "\\usepackage"].iter();
  let loads = commands.filter_map(|command| {
    code.match_indices(command).map(|(at, _)| at).find(|at| {
      let rest = code[at + command.len()..].trim_start();
      let rest = match rest.strip_prefix('[') {
        Some(options) => options
          .split_once(']')
          .map(|(_, after)| after)
          .unwrap_or_default(),
        None => rest,
      };
      rest
        .trim_start()
        .strip_prefix('{')
        .and_then(|list| list.split_once('}'))
        .is_some_and(|(list, _)| list.split(',').any(|name| name.trim() == package))
    })
  });
  loads.min()
}

/// Whether `text` (a class file's) defines `\cs` or, `environment`, the environment `cs` after `at` ([`class_code`]'s index).
pub fn class_code_defines_after(text: &str, at: usize, cs: &str, environment: bool) -> bool {
  let name = regex::escape(cs);
  let definition = if environment {
    s!(r"\\(?:re)?newenvironment\*?\s*\{{{name}\}}")
  } else {
    s!(
      r"\\(?:def|gdef|(?:re)?newcommand\*?|DeclareRobustCommand\*?)\s*\{{?\s*\\{name}(?:[^A-Za-z@]|$)"
    )
  };
  Regex::new(&definition).is_ok_and(|definition| {
    definition
      .find_iter(&class_code(text))
      .any(|found| found.start() > at)
  })
}

/// Does the begin code `text` (a class file's) gives the environment `name` run `\command`? (sn-jnl.cls:1342-1344 sets
/// its `{table}` in `\tablebodyfont`; the `{sidewaystable}` beside it is commented out in some copies.)
pub fn class_environment_runs(text: &str, name: &str, command: &str) -> bool {
  let definition = s!(
    r"\\(?:re)?newenvironment\*?\s*\{{{}\}}\s*(?:\[[^\]]*\]\s*)*",
    regex::escape(name)
  );
  let code = class_code(text);
  Regex::new(&definition).is_ok_and(|definition| {
    definition.find_iter(&code).any(|found| {
      braced(&code[found.end()..]).is_some_and(|(begin, _)| {
        begin.match_indices(command).any(|(at, _)| {
          !begin[at + command.len()..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '@')
        })
      })
    })
  })
}

/// Does `text` (a class file's) contain `needle` outside a comment? (mdpi.cls's `\begin{paracol}` in its
/// `\AfterEndPreamble`, which a copy may have commented out.)
pub fn class_code_contains(text: &str, needle: &str) -> bool { class_code(text).contains(needle) }

/// Does `text` (a class file's) assign `\let` `cs` the meaning of `meaning` outside a comment, in any spelling TeX
/// reads as that assignment (`\let\section\@abssection`, `\let \section = \@abssection`; MRM.cls:1584)?
pub fn class_code_lets(text: &str, cs: &str, meaning: &str) -> bool {
  // tex.web §1221 `\let⟨cs⟩⟨equals⟩⟨one optional space⟩⟨token⟩`: spaces and one line end are skipped after a control
  // word or become the optional space after `=`; a second line end would be a `\par`
  let gap = r"[ \t]*(?:\n[ \t]*)?";
  Regex::new(&s!(
    r"\\let{gap}{}{gap}(?:={gap})?{}(?:[^A-Za-z@]|$)",
    regex::escape(cs),
    regex::escape(meaning)
  ))
  .is_ok_and(|assignment| assignment.is_match(&class_code(text)))
}

/// The astronomical journal abbreviations (`\apj`, `\mnras`, `\aap`…), aas_macros.sty pasted into individual copies of
/// a class whose releases have none: aas_macros' binding provides them where the paper's copy of `binding` defines
/// them, and only the names still undefined (`ProvideOnlyGuard`), so a paper's own definition stays its own.
/// elsarticle (0812.4232 `\def\apj{ApJ}`, 1504.02326, 1807.02064 `\newcommand*\apj{ApJ}`, 2003.05953, 2401.03908
/// `\newcommand\mnras{\ref@jnl{MNRAS}}`), PoS (16 of 92 copies: 0810.0108, 1212.1356, 1708.06808, 1802.02766), svmult
/// (0803.2826, 1801.09940's svmult_aa.cls), svjour3 (0811.4367, 1111.3868) and mdpi (Definitions/mdpi.cls: 2005.05017,
/// 2111.02495; 2510.22959's mdpi_mod.cls).
pub fn provide_shipped_aas_macros(binding: &str) -> Result<()> {
  if shipped_class_text(binding)?.is_some_and(|text| {
    ["\\apj", "\\mnras", "\\aap"]
      .iter()
      .any(|name| class_code_contains(&text, name))
  }) {
    let _provide_only = ProvideOnlyGuard::new();
    RequirePackage!("aas_macros");
  }
  Ok(())
}

/// The algorithm packages, whose choice differs between copies of one class or package: the ICML styles load
/// `algorithm` and `algorithmic` (icml2016.sty:70-71 … icml2025.sty:95-96) and papers edit `algorithmic` out for
/// `algpseudocode` (icml2024.sty:94 "removed due to conflict with algpseudocode", 2402.05403); WileyNJD-v2.cls:3331
/// and WileyNJDv5.cls:6820 load `algorithm, algorithmicx, algpseudocode`, a copy `algorithm2e` (2002.02812); bmvc2k.cls
/// `algorithm` with `algorithmic` (2002.09958:132-133) or with `algpseudocode` (2210.06270:139-142).
pub const ALGORITHM_PACKAGES: &[&str] = &[
  "algorithm",
  "algorithmic",
  "algorithmicx",
  "algpseudocode",
  "algcompatible",
  "algpascal",
  "algc",
  "algmatlab",
  "algorithm2e",
];

/// A binding standing in for the class or package being loaded — as the paper asked for it: the load's
/// `\@currname`, or the request a versioned fallback answers with this binding (`fallback_request` while its
/// `fallback_target` is the binding: `icml2026`, `./icml2018` → icml.sty, 1706.04964) — leaves the algorithm packages
/// to the paper's copy of that file: those of [`ALGORITHM_PACKAGES`] the copy loads are required in its order with its
/// options (Perl's dependency scan, Package.pm:2776-2813, kept to that family: [`require_dependencies_only`]).
/// `false` when the source has no copy, so the binding takes its own default. Algorithmicx's `\State` stays
/// undefined when a stand-in loads `algorithmic`, which bails algorithmicx (algorithmicx.sty.ltxml:9-12), where the
/// paper's copy loads none (icml 1706.03643, 2002.06473, 2106.05074), and `{algorithm}` when it omits the class's own
/// (WileyNJD-v2 1810.03033, 2106.06046; bmvc2k 2210.06270).
pub fn require_shipped_algorithm_packages(ext: &str) -> Result<bool> {
  require_shipped_packages(ext, ALGORITHM_PACKAGES)
}

/// The sub-figure packages, whose choice differs between copies of one class: bmvc2k.cls loads
/// `\RequirePackage{graphicx,subfigure}` (1507.05726's copy:121, 54 of 60 sampled copies), a copy
/// `{graphicx,subcaption}` (2110.13859:133, 1311.3715:117), `\usepackage{caption,subcaption}` (1709.02848:135) or
/// `\usepackage{subfig}` (2107.03463:150) instead; loading one a copy replaced clashes with the paper's own (subfigure
/// and subcaption both define `{subfigure}`).
pub const SUBFIGURE_PACKAGES: &[&str] = &["caption", "subfigure", "subfig", "subcaption"];

/// [`require_shipped_algorithm_packages`] for any such `family` of packages whose choice differs between copies of
/// the file a binding stands in for: those of `family` the paper's copy loads are required in its order with its
/// options; `false` when the source has no copy.
pub fn require_shipped_packages(ext: &str, family: &[&str]) -> Result<bool> {
  let request = stand_in_request()?;
  Ok(!request.is_empty() && require_dependencies_only(&request, ext, family))
}

/// A stand-in binding reads the paper's copy of the package it answers (`stand_in_request`) raw, as pdflatex loads it
/// (acl_sty, aaai_sty, iclr_sty); `false` when the source has none, which the raw load reports as the loader does.
/// The read is the loader's: after it, the step the loader takes after any package it reads raw
/// (`\lx@package@loaded@raw`, which a binding's own read skips) — usenix2019_v3.sty's `\abstract` heading stays out of
/// the creators (2301.04841).
pub fn input_shipped_package() -> Result<bool> {
  let request = stand_in_request()?;
  let shipped = !request.is_empty() && shipped_file_text(&request, "sty").is_some();
  InputDefinitions!(&request, noltxml => true, extension => Some(Cow::Borrowed("sty")));
  if shipped && IsDefined!(&T_CS!("\\lx@package@loaded@raw")) {
    Digest!(mouth::tokenize_internal(TeXString::assembled(s!(
      "\\lx@package@loaded@raw{{{request}}}"
    ))))?;
  }
  Ok(shipped)
}

/// A stand-in binding whose paper's copy of `file` is not to be read says why, for the log
/// (`own_file::BindingDefinitions::answers_copy`).
pub fn leave_copy_unread(file: &str, why: &str) {
  Info!("provide", file, s!("The paper's {file} is not read: {why}"));
}

/// A stand-in binding reads its paper's copy raw ([`input_shipped_package`]) and declares the title marks the copy's
/// `\maketitle` sets ([`read_copy_title_marks`]).
pub fn input_shipped_package_title_marks(lines: &'static [TitleMarkLine]) -> Result<bool> {
  read_copy_title_marks(lines, input_shipped_package)
}

/// A binding's raw read of its copy (`read`), then the marks the copy's `\maketitle` sets, by the body TeX records
/// (DG 2026-11-17; revMTREDUCE B1, S2): the one the lock refused as `read` ran, else at `\begin{document}` the one the
/// copy's own `\AtBeginDocument` code defines (acl.sty:147-150) or its stand-in copy's ([`declare_stand_in_copy_title_marks`]).
pub fn read_copy_title_marks(
  lines: &'static [TitleMarkLine],
  read: impl FnOnce() -> Result<bool>,
) -> Result<bool> {
  let before = refused_maketitle();
  // (runs ahead of the copy's own `\AtBeginDocument` code, registered as it is read; under a label of its own, as the
  // copy's would else come before that of the packages it loads: geometry's, arxiv.sty:12, 1906.10497)
  RawTeX!(
    r"\AddToHook{begindocument}[lx@title@copy]{\global\let\lx@title@copy@before\lx@dropped@maketitle}"
  );
  let shipped = read()?;
  match refused_maketitle() {
    Some(now) if !before.is_some_and(|before| Rc::ptr_eq(&before, &now)) => {
      declare_body_title_marks(&now, lines, BoundMaketitle::Refused)?;
    },
    _ if shipped => declare_stand_in_copy_title_marks(lines)?,
    _ => {},
  }
  Ok(shipped)
}

/// A binding declares the title marks of its stand-in copy's `\maketitle`, read after it (`content::read_stand_in_copy`:
/// jmlr2e, neurips, ijcai), or of one the copy's `\AtBeginDocument` code defines: at `\begin{document}`, by the body TeX
/// records ([`read_copy_title_marks`]). The lines wait in the state, under the copy's file, with the number its stand-in
/// copy gets.
pub fn declare_stand_in_copy_title_marks(lines: &'static [TitleMarkLine]) -> Result<()> {
  // (the copy's record is its file's basename, `content::new_copy_provides_record`: a request from a subdirectory,
  // `\usepackage{sub/neurips_2022}`, names it by that too — revMTREDUCEc B1, 2210.05974, 2510.04543)
  let request = stand_in_request()?;
  let file = s!(
    "{}.sty",
    request.rsplit(['/', '\\']).next().unwrap_or(&request)
  );
  let mut record = next_copy_provides_id().to_string();
  for (line, marks) in lines {
    record.push_str(&s!("\n{line}\t{marks}"));
  }
  assign_value(
    &s!("{COPY_TITLE_LINES}{file}"),
    Stored::String(pin(&record)),
    Some(Scope::Global),
  );
  DefMacro!("\\lx@title@copy@marks{}", sub[(file)] {
    declare_copy_title_marks_at_begin_document(&file.to_string())?;
    Ok(Tokens::new(Vec::new()))
  });
  RawTeX!(&s!(r"\AtBeginDocument{{\lx@title@copy@marks{{{file}}}}}"));
  Ok(())
}

/// The state key of a copy's title-mark lines ([`declare_stand_in_copy_title_marks`]), its file after it.
const COPY_TITLE_LINES: &str = "lx_title_copy_lines:";

/// `\lx@title@copy@marks{<file>}` at `\begin{document}` ([`declare_stand_in_copy_title_marks`]): the `\maketitle` the
/// copy's `\AtBeginDocument` code defined, which the lock refused there (since `\lx@title@copy@before`), else its stand-in
/// copy's.
fn declare_copy_title_marks_at_begin_document(file: &str) -> Result<()> {
  let record = lookup_string(&s!("{COPY_TITLE_LINES}{file}"));
  let mut rows = record.lines();
  let from = rows
    .next()
    .and_then(|id| id.parse::<u32>().ok())
    .unwrap_or(1);
  let lines: Vec<(&str, &str)> = rows.filter_map(|row| row.split_once('\t')).collect();
  let before = lookup_definition(&T_CS!("\\lx@title@copy@before"))?;
  match refused_maketitle() {
    Some(now) if !before.is_some_and(|before| Rc::ptr_eq(&before, &now)) => {
      declare_body_title_marks(&now, &lines, BoundMaketitle::Refused)
    },
    _ => match copy_provides_maketitle_of(file, from) {
      Some((id, body)) => match body_title_marks(&body, &lines) {
        Some(marks) => declare_package_title_marks(&marks, BoundMaketitle::Copy(id)),
        None => Ok(()),
      },
      None => Ok(()),
    },
  }
}

/// The `\maketitle` the lock refused last (`\lx@dropped@maketitle`, state.rs `note_redefined`).
fn refused_maketitle() -> Option<Rc<dyn Definition>> {
  lookup_definition(&T_CS!("\\lx@dropped@maketitle"))
    .ok()
    .flatten()
}

/// Declare the title marks the refused `\maketitle` `definition` sets ([`body_title_marks`]), if any.
fn declare_body_title_marks(
  definition: &Rc<dyn Definition>,
  lines: &[(&str, &str)],
  bound: BoundMaketitle,
) -> Result<()> {
  if let Some(ExpansionBody::Tokens(body)) = definition.get_expansion()
    && let Some(marks) = body_title_marks(body, lines)
  {
    declare_package_title_marks(&marks, bound)?;
  }
  Ok(())
}

/// The file a stand-in binding answers, as the paper asked for it: the request a versioned fallback answers with
/// this binding (`fallback_request` while its `fallback_target` is the load's `\@currname`), else `\@currname`.
pub fn stand_in_request() -> Result<String> {
  let currname = Expand!(Tokens!(T_CS!("\\@currname"))).to_string();
  let fallback_request = lookup_string("fallback_request");
  Ok(
    if !fallback_request.is_empty() && lookup_string("fallback_target") == currname {
      fallback_request
    } else {
      currname
    },
  )
}

/// Does the paper's copy of the class `binding` stands in for load `package` ([`class_text_loads`])? `default` when
/// the source has no (readable) copy — the class as distributed. For a package without a binding, which the
/// dependency scan ([`require_shipped_packages`]) does not load: the binding requires it itself, raw.
pub fn shipped_class_loads_or(binding: &str, package: &str, default: bool) -> Result<bool> {
  Ok(
    shipped_class_text(binding)?
      .map(|text| class_text_loads(&text, package))
      .unwrap_or(default),
  )
}

/// Does the paper's copy of the file a stand-in binding answers ([`shipped_copy_text`]) load `package`
/// ([`class_text_loads`])? `false` when the source has no copy: versions of one class differ (sn-jnl.cls, ws-procs9x6.cls
/// load amsmath in some copies, not in others; `amsmath_sty::require_amsmath_beyond_original`).
pub fn shipped_copy_loads(ext: &str, package: &str) -> Result<bool> {
  Ok(shipped_copy_text(ext)?.is_some_and(|text| class_text_loads(&text, package)))
}

/// Does the paper's copy of the file a binding stands in for ([`shipped_copy_text`], of type `ext`) make the load the
/// distributed file makes: does its code (comments out, spaces ignored) have every one of `code`, the load command and
/// what it rests on, as written there? `true` where the source has no copy: the file as distributed. A binding that loads
/// a package where its file does records that load as the file's own only then (`record_load_as_the_files_own`): TeX
/// Live's elsarticle.cls copied beside the document and a later `\usepackage[authoryear]{natbib}` is LaTeX's "Option
/// clash", while a copy that loads natbib otherwise or not at all leaves the binding's load an early one (2105.06643,
/// 2206.02837, 2402.13480; 2209.10785's cidr.cls, an acmart.cls copy whose `\ExecuteOptionsX{natbib=true}` is commented
/// out).
pub fn shipped_copy_makes_load(ext: &str, code: &[&str]) -> Result<bool> {
  Ok(shipped_copy_text(ext)?.is_none_or(|text| class_code_has(&text, code)))
}

/// Does the paper's own `file` of type `ext` ([`shipped_file_text`]) have every one of `code` in its code (comments
/// out, spaces ignored), as [`shipped_copy_makes_load`] reads a copy? `false` when the source has none: for a file read
/// by `\input` (Scientific Word 4.0 <12 Mar 2002>'s tcilatex.tex loads amsmath under `\if@compatibility\else`, 4.0
/// <27 Sept 2001>'s unconditionally).
pub fn shipped_file_has_code(file: &str, ext: &str, code: &[&str]) -> bool {
  shipped_file_text(file, ext).is_some_and(|text| class_code_has(&text, code))
}

/// Has `text`'s code (comments out, spaces ignored) every one of `code`?
fn class_code_has(text: &str, code: &[&str]) -> bool {
  let copy: String = class_code(text)
    .chars()
    .filter(|c| !c.is_whitespace())
    .collect();
  code.iter().all(|piece| copy.contains(piece))
}

/// Does the paper's own `file` of type `ext` (not a binding) load `package` ([`class_text_loads`])? `false` when the
/// source has none: for a file read by `\input`, which has no `\@currname` of its own ([`shipped_copy_loads`]):
/// Scientific Word 5.x's tcilatex.tex loads amsmath (2212.12000's :851), 2.5's does not (0805.4522's).
pub fn shipped_file_loads(file: &str, ext: &str, package: &str) -> bool {
  shipped_file_text(file, ext).is_some_and(|text| class_text_loads(&text, package))
}

/// Does the document's class option list (`\@classoptionslist`) name `option`? For a class option a binding that
/// does not process its options reads (ieeeaccess's `jtehm`).
pub fn class_option_given(option: &str) -> Result<bool> {
  Ok(class_options()?.iter().any(|given| given == option))
}

/// The document's class options (`\@classoptionslist`) in the order given, for a binding that reads them as its class
/// does rather than in the order they are declared (REVTeX's journal, `revtex4_support_sty::selected_journal`).
pub fn class_options() -> Result<Vec<String>> {
  let Some(defn) = lookup_definition(&T_CS!("\\@classoptionslist"))? else {
    return Ok(Vec::new());
  };
  let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() else {
    return Ok(Vec::new());
  };
  Ok(
    body
      .to_string()
      .split(',')
      .map(|given| given.trim().to_string())
      .filter(|given| !given.is_empty())
      .collect(),
  )
}

/// The braced argument of the first `call` in `text` (a class file's) outside a comment that is followed by one, its
/// braces balanced: the default a copy gives a setting command (sn-jnl.cls's `\def\interntxt#1{…}\interntxt{Work done
/// as an intern at Westlake University.}`, 2606.24824's copy :598).
pub fn class_code_argument(text: &str, call: &str) -> Option<String> {
  let code = class_code(text);
  code
    .match_indices(call)
    .find_map(|(at, _)| braced(&code[at + call.len()..]).map(|(argument, _)| argument.to_string()))
}

/// The label with `words` that the paper's copy of the class `binding` prints, without its colon, for words that change
/// with the version (sigma.cls's "2000 Mathematics Subject Classification", math-ph0306056; "2020 …", 2103.05078): `words`
/// alone where the copy prints none as plain text, `None` without a copy.
pub fn shipped_class_label(binding: &str, words: &str) -> Result<Option<String>> {
  Ok(
    shipped_class_text(binding)?
      .map(|text| class_code_label(&text, words).unwrap_or_else(|| words.to_string())),
  )
}

/// The plain text of the innermost braces around the first `words` in `text` (a class file's), after the control
/// words that begin it (`{\it 2010 …:}`) and up to its colon; line ends are spaces (tac.cls's "… Subject⏎Classification").
fn class_code_label(text: &str, words: &str) -> Option<String> {
  let code = class_code(text);
  let code = code.split_whitespace().collect::<Vec<_>>().join(" ");
  let at = code.find(words)?;
  let begin = code[..at].rfind(['{', '}'])?;
  let mut label = code[begin..].strip_prefix('{')?;
  label = &label[..label.find([':', '{', '}']).unwrap_or(label.len())];
  while let Some(switch) = label.trim_start().strip_prefix('\\') {
    label = switch.trim_start_matches(is_name_letter);
  }
  let label = label.trim();
  (label.contains(words) && !label.contains(['\\', '#', '$', '~', '&', '^', '_', '%']))
    .then(|| label.to_string())
}

/// The options of each load of `package` in `text`'s code, in its order: a class that loads geometry by layout writes
/// one load for each (sn-jnl.cls's `[…,text={160mm,216mm},…,twocolumn]{geometry}` under `iicol`, another without).
pub fn class_code_load_options(text: &str, package: &str) -> Vec<String> {
  let load = s!(
    r"\\(?:RequirePackage|usepackage)\s*\[([^\]]*)\]\s*\{{{}\}}",
    regex::escape(package)
  );
  Regex::new(&load).map_or_else(
    |_| Vec::new(),
    |load| {
      load
        .captures_iter(&class_code(text))
        .map(|found| found[1].to_string())
        .collect()
    },
  )
}

/// The calls of `commands` in `text` (a class file's), in the file's order, outside comments and braces (a macro's body is
/// not run): the command, and its arguments as written. A command comes with its parameters, `m` a braced one and `o` one in
/// brackets, empty here where the call leaves it out (`("\\newtheorem", "momo")`); whatever follows them is not read.
pub fn class_code_calls<'a>(
  text: &str,
  commands: &[(&'a str, &str)],
) -> Vec<(&'a str, Vec<String>)> {
  let code = class_code(text);
  let mut calls = Vec::new();
  let (mut depth, mut escaped) = (0usize, false);
  for (at, c) in code.char_indices() {
    match c {
      _ if escaped => escaped = false,
      '{' => depth += 1,
      '}' => depth = depth.saturating_sub(1),
      '\\' => {
        escaped = true;
        if depth == 0 {
          calls.extend(commands.iter().find_map(|&(command, parameters)| {
            let rest = code[at..].strip_prefix(command)?;
            Some((command, call_arguments(rest, parameters)?))
          }));
        }
      },
      _ => {},
    }
  }
  calls
}

/// The arguments that begin `text`, one for each of `parameters` ([`class_code_calls`]).
fn call_arguments(text: &str, parameters: &str) -> Option<Vec<String>> {
  let mut rest = text;
  let mut arguments = Vec::new();
  for parameter in parameters.chars() {
    let from = rest.trim_start();
    rest = match from.strip_prefix('[') {
      Some(optional) if parameter == 'o' => optional.split_once(']')?.1,
      _ if parameter == 'o' => from,
      _ => braced(from)?.1,
    };
    arguments.push(from[..from.len() - rest.len()].to_string());
  }
  Some(arguments)
}

/// The braced text that begins `text`, its braces balanced, and what follows it.
fn braced(text: &str) -> Option<(&str, &str)> {
  let inner = text.strip_prefix('{')?;
  let mut depth = 0usize;
  for (i, c) in inner.char_indices() {
    match c {
      '{' => depth += 1,
      '}' if depth == 0 => return Some((&inner[..i], &inner[i + 1..])),
      '}' => depth -= 1,
      _ => {},
    }
  }
  None
}

/// `text` without its comments. A line ends where TeX Live's TeX ends it, at a carriage return, a line feed or the
/// pair: a copy saved with classic Mac line ends (23 of the census's 164 sn-jnl.cls: 2609.04047's, 2106.13602's), which
/// pdflatex reads line by line (2609.04047's "Table A1"), was read here as one comment, and none of the code a binding
/// looks for in it was found.
///
/// A comment takes the line's end with it, and the next line's indent is skipped (tex.web §345-347, state N): left as a
/// blank line it was a `\par` in code a binding runs (`\newgeometry{…⏎ % …⏎ …}`, neurips_2025.sty: 2605.01144). A line
/// that is blank after it is a `\par`, and a control word before it ends there.
pub fn class_code(text: &str) -> String {
  let mut code = String::with_capacity(text.len());
  let mut commented = true;
  let lines = text
    .split("\r\n")
    .flat_map(|chunk| chunk.split(['\n', '\r']));
  for line in lines {
    let before = before_comment(line);
    if !commented {
      code.push('\n');
      code.push_str(before);
    } else if line.trim_ascii().is_empty() {
      code.push_str(if code.is_empty() { "" } else { "\n\n" });
    } else {
      let kept = before.trim_ascii_start();
      if kept.starts_with(is_name_letter) && ends_in_control_word(&code) {
        code.push(' ');
      }
      code.push_str(kept);
    }
    commented = before.len() < line.len();
  }
  code
}

/// A letter of a class file's control words, `@` one.
fn is_name_letter(c: char) -> bool { c.is_ascii_alphabetic() || c == '@' }

/// Whether `code` ends in a control word (`\relax`, not `\\relax`).
fn ends_in_control_word(code: &str) -> bool {
  let before = code.trim_end_matches(is_name_letter);
  let slashes = before.len() - before.trim_end_matches('\\').len();
  before.len() < code.len() && slashes % 2 == 1
}

/// `line` before its comment: at a `%` no backslash escapes (`$^{\%}$`, a mark; `\\%`, a break and a comment).
fn before_comment(line: &str) -> &str {
  let mut escaped = false;
  for (i, c) in line.char_indices() {
    match c {
      '%' if !escaped => return &line[..i],
      '\\' => escaped = !escaped,
      _ => escaped = false,
    }
  }
  line
}

/// `name` without a `.cls` extension, in any case.
fn strip_cls(name: &str) -> &str {
  match name.len().checked_sub(4) {
    Some(cut) if name.is_char_boundary(cut) && name[cut..].eq_ignore_ascii_case(".cls") => {
      &name[..cut]
    },
    _ => name,
  }
}

/// A file a binding reads raw — a TeX Live class or package, or an author's class the paper ships — with the binding's
/// adjustments, each placed where the file defines what it adjusts ([`read_raw`]). One declaration per binding, so the
/// read, the no-copy fallback and the order of the adjustments cannot drift between bindings.
pub struct RawRead<'a> {
  /// The file's name, without its extension (`pasa`; a family binding's, chosen as it loads: `compositio`).
  pub name:     &'a str,
  /// Its extension (`cls`, `sty`).
  pub ext:      &'static str,
  /// An author's class, not in TeX Live: read from the paper's copy ([`requested_shipped_class`]); without one the
  /// document gets OmniBus and the missing-file warning, as for any class the paper names and lacks.
  pub shipped:  bool,
  /// `(cs, definition)`: held while the file is read — `definition` (TeX) replaces the meaning of `cs`, locked against
  /// the file's own definition — and the meaning before returns after it (pasa.cls's era `\@popfilename`).
  pub held:     &'static [(&'static str, &'static str)],
  /// Meanings the file overrides with copies of an older kernel's: left to the file while it is read (its own code may
  /// need them), and the meaning before restored after it (pasa.cls's era `\@pushfilename`).
  pub restored: &'static [&'static str],
  /// `(setter, body)`: a store the file defines (`\aaabstract`), redefined after the read to `body`, a frontmatter API
  /// call with `#1` the setter's argument (the body grammar of K11's `STORE_SETTERS`) — only when the file defines it.
  pub setters:  &'static [(&'static str, &'static str)],
  /// TeX run last, for what the declarations above do not cover.
  pub after:    &'static str,
}

impl<'a> RawRead<'a> {
  /// The plain declaration of `name`.`ext`: read raw, nothing held, no setter, nothing after.
  pub const fn new(name: &'a str, ext: &'static str) -> Self {
    RawRead {
      name,
      ext,
      shipped: false,
      held: &[],
      restored: &[],
      setters: &[],
      after: "",
    }
  }
}

/// Read the file `spec` declares, raw, with its adjustments in their order: the held meanings in place and locked, the
/// file, the held and restored meanings back to what they were before it, the setters the file defined redefined, then
/// `after`. `false` when a shipped class is not in the paper's source: the document then has OmniBus
/// ([`omnibus_without_copy`]) and the binding stops there.
pub fn read_raw(spec: &RawRead) -> Result<bool> {
  let file = if spec.shipped {
    let Some(class) = requested_shipped_class(spec.name)? else {
      omnibus_without_copy(spec.name)?;
      return Ok(false);
    };
    class
  } else {
    spec.name.to_string()
  };
  let kept = |cs: &str| s!("\\lx@raw@kept@{}", &cs[1..]);
  for cs in spec.held.iter().map(|(cs, _)| cs).chain(spec.restored) {
    Let!(T_CS!(&kept(cs)), T_CS!(*cs));
  }
  // (a lock the name had before the read is its again after it)
  let was_locked: Vec<bool> = spec
    .held
    .iter()
    .map(|(cs, _)| lookup_bool(&s!("{cs}:locked")))
    .collect();
  for (cs, definition) in spec.held {
    RawTeX!(*definition);
    AssignValue!(&s!("{cs}:locked") => true, Some(Scope::Global));
  }
  InputDefinitions!(&file, noltxml => true, extension => Some(Cow::Owned(spec.ext.to_string())));
  for ((cs, _), locked) in spec.held.iter().zip(was_locked) {
    AssignValue!(&s!("{cs}:locked") => locked, Some(Scope::Global));
  }
  for cs in spec.held.iter().map(|(cs, _)| cs).chain(spec.restored) {
    Let!(T_CS!(*cs), T_CS!(&kept(cs)), Scope::Global);
  }
  for (setter, body) in spec.setters {
    if IsDefined!(&T_CS!(*setter)) {
      RawTeX!(&s!("\\long\\def{setter}#1{{{body}}}"));
    }
  }
  if !spec.after.is_empty() {
    RawTeX!(spec.after);
  }
  Ok(true)
}

#[cfg(test)]
mod tests {
  use super::{
    class_code, class_code_contains, class_code_label, class_code_lets, class_text_loads,
  };

  /// A copy with classic Mac line ends (2609.04047's sn-jnl.cls) is code line by line, as TeX reads it: a comment ends
  /// at its carriage return, and the code after it is found (batch 79b).
  #[test]
  fn class_code_ends_a_line_at_a_carriage_return() {
    let class = "%% sn-jnl.cls\r\\usepackage[title]{appendix}%\r\\let\\oldappendices\\appendices%\r%\\def\\x{}\r\n\\def\\y{}";
    assert!(class_text_loads(class, "appendix"));
    assert!(class_code_contains(
      class,
      "\\let\\oldappendices\\appendices"
    ));
    assert!(class_code_contains(class, "\\def\\y{}"));
    assert!(!class_code_contains(class, "\\def\\x{}"));
  }

  /// A comment takes its line's end and the next line's indent (neurips_2025.sty's `\newgeometry`, 2605.01144), a blank
  /// line stays a `\par`, and a control word before a comment does not grow into the next line's word.
  #[test]
  fn class_code_drops_a_comment_with_its_line_end() {
    for (class, code) in [
      (
        "{\n    a=1,\n    % b=2,\n    c=3\n}",
        "{\n    a=1,\n    c=3\n}",
      ),
      ("a%\n  b", "ab"),
      ("\\relax%\n  b", "\\relax b"),
      ("\\\\relax%\n  b", "\\\\relaxb"),
      ("a% one\n\n  b", "a\n\n\n  b"),
      ("a\\%\nb", "a\\%\nb"),
      ("% one\n% two\na", "a"),
    ] {
      assert_eq!(class_code(class), code, "{class:?}");
    }
  }

  /// MRM.cls's `\let\section\@abssection` (:1584) in the spellings TeX reads as the assignment; not commented out,
  /// not a blank line between (a `\par`), not another macro of a longer name (MRMABSSECTION).
  #[test]
  fn class_code_lets_reads_the_assignment() {
    for class in [
      "\\let\\section\\@abssection%",
      "  \\let \\section \\@abssection",
      "\\let\\section=\\@abssection",
      "\\global\\let \\section = \\@abssection\\relax",
      "\\let\\section%\n  \\@abssection%",
      "\\let\\section\r\n  \\@abssection",
      "\\let\t\\section\t\\@abssection",
    ] {
      assert!(
        class_code_lets(class, "\\section", "\\@abssection"),
        "{class}"
      );
    }
    for class in [
      "%\\let\\section\\@abssection",
      "\\let\\section\n\n\\@abssection",
      "\\let\\section%\n\n\\@abssection",
      "\\let\\section\n%note\n\n\\@abssection",
      "\\def\\x{} %\\let\\section\\@abssection",
      "\\let\\section% was \\@abssection\n    \\relax",
      "\\let\\section\\@abssectionx",
      "\\let\\subsection\\@abssection",
      "\\let\\sectionmark\\@abssection",
    ] {
      assert!(
        !class_code_lets(class, "\\section", "\\@abssection"),
        "{class}"
      );
    }
  }

  #[test]
  fn class_text_loads_reads_the_load_commands() {
    let class = "\\RequirePackage[T1]{fontenc}\n\\RequirePackage{graphicx,epstopdf}\n%\\RequirePackage{subfig}\n\
                 \\RequirePackageWithOptions{article}\n\\@ifpackageloaded{hyperref}{}{\\RequirePackage[colorlinks=true,\n\
                 urlcolor=blue]{hyperref}}\n\\usepackage{lineno} % \\RequirePackage{caption}\n\\RequirePackage[a]{float}[2001/01/01]";
    for package in [
      "fontenc", "graphicx", "epstopdf", "hyperref", "lineno", "float",
    ] {
      assert!(class_text_loads(class, package), "{package}");
    }
    for package in ["subfig", "article", "caption", "T1", "colorlinks"] {
      assert!(!class_text_loads(class, package), "{package}");
    }
  }

  /// The shapes of the label in the copies of sigma.cls, tac.cls, ejpecp.cls and siamonline190516.cls.
  #[test]
  fn class_code_label_reads_the_words_the_copy_prints() {
    for (class, words, label) in [
      (
        "% 2010 Mathematics Subject Classification\n\\small {\\it 2000 Mathematics Subject Classification:} \\rm #1}",
        "Mathematics Subject Classification",
        Some("2000 Mathematics Subject Classification"),
      ),
      (
        "\\def\\amsclass#1{\\def\\@amsclass{2010 Mathematics Subject\nClassification: #1.}\\amsclasstrue}",
        "Mathematics Subject Classification",
        Some("2010 Mathematics Subject Classification"),
      ),
      (
        "\\ifx\\@AMSSUBJ\\undefined\\fi\\noindent\\textbf{AMS MSC 2010: }%",
        "MSC",
        Some("AMS MSC 2010"),
      ),
      (
        "\\newcommand\\AMSname{AMS subject classifications (2020)}",
        "AMS subject classifications",
        Some("AMS subject classifications (2020)"),
      ),
      ("\\textbf{\\bfseries\\small MSC}", "MSC", Some("MSC")),
      ("\\textbf{AMS \\the\\year\\ MSC}", "MSC", None),
      ("\\textbf{#1 MSC:}", "MSC", None),
      ("MSC", "MSC", None),
    ] {
      assert_eq!(class_code_label(class, words).as_deref(), label, "{class}");
    }
  }
}
