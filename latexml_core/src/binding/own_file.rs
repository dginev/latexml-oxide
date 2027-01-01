//! Is a shipped file named after a bound one (`myarticle.cls`, `diagrams_new.sty`) a copy of it or a file of its own? TeX
//! reads the file; Perl always takes the binding of the stripped name or of the class name's beginning
//! (Package.pm:2188-2226, :2711-2716), and the file's own commands are lost (OXIDIZED_DESIGN_DIVERGENCES #1560).
use std::sync::{LazyLock, RwLock};

use regex::Regex;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use crate::{
  binding::{
    author_files::{FORMER_TEX_LIVE, LATEXML_OWN, STANDARD_CLASSES, stands_in_for_an_author_file},
    content::*,
  },
  common::{
    arena,
    error::{Result, SuppressLogOutputGuard, resource_fatal_latched, unlatch_runaway_fatal},
    object::Object,
    store::Stored,
  },
  definition::{Definition, ExpansionBody, origin::DefinitionOrigin},
  gullet::{self, ExpansionLevel},
  mouth::{self, Mouth},
  state::*,
  stomach::{StomachMark, check_timeout_reading, pop_frames_to},
  token::Token,
  tokens::{TeXString, Tokens},
  util::{logger::DiagnosticsHold, pathname},
};

/// The names one binding module defines and what it is built on, read from its source at build time
/// (`latexml_codegen::binding_definitions!`): known before the binding is loaded.
#[derive(Debug)]
pub struct BindingDefinitions {
  pub module:        &'static str,
  /// The files its registry rows answer (`aa.cls`).
  pub files:         &'static [&'static str],
  /// Separated by spaces, without the backslash.
  pub names:         &'static str,
  /// Files (`OmniBus.cls`) and modules (`aa_support_sty`), separated by spaces.
  pub built_on:      &'static str,
  /// It reads the paper's file raw itself, under the name asked for (`shipped_class::requested_shipped_class`).
  pub reads_request: bool,
  /// It answers for the paper's file of its name: reads it raw itself (`shipped_class::input_shipped_package`) or says
  /// it is not to be read (`shipped_class::leave_copy_unread`).
  pub answers_copy:  bool,
}

impl BindingDefinitions {
  fn answers(&self, file: &str) -> bool {
    self
      .files
      .iter()
      .any(|answers| answers.eq_ignore_ascii_case(file))
  }
}

static DEFINITIONS: RwLock<Vec<&'static [BindingDefinitions]>> = RwLock::new(Vec::new());

/// Register one crate's table, once a process.
pub fn add_binding_definitions(table: &'static [BindingDefinitions]) {
  if let Ok(mut tables) = DEFINITIONS.write()
    && !tables.iter().any(|known| std::ptr::eq(*known, table))
  {
    tables.push(table);
  }
}

/// The modules behind the binding of `file`: its own, and those of the LaTeXML, author-file and former TeX Live bindings
/// it is built on (emulateapj.sty's names come through aastex.sty: astro-ph9605026), not a TeX Live file's it loads.
fn binding_modules_of(file: &str) -> Vec<&'static BindingDefinitions> {
  modules_behind(file, false)
}

/// [`binding_modules_of`], and with `tree` those of the TeX Live files it loads too.
fn modules_behind(file: &str, tree: bool) -> Vec<&'static BindingDefinitions> {
  let Ok(tables) = DEFINITIONS.read() else {
    return Vec::new();
  };
  let modules = || tables.iter().flat_map(|table| table.iter());
  let ours = |file: &str| {
    tree
      || LATEXML_OWN.iter().any(|own| own.eq_ignore_ascii_case(file))
      || FORMER_TEX_LIVE
        .iter()
        .any(|(former, _)| former.eq_ignore_ascii_case(file))
      || stands_in_for_an_author_file(file)
  };
  let mut found = Vec::new();
  let mut waiting: Vec<&'static BindingDefinitions> =
    modules().filter(|module| module.answers(file)).collect();
  let mut seen: HashSet<&str> = waiting.iter().map(|module| module.module).collect();
  while let Some(module) = waiting.pop() {
    found.push(module);
    for base in module.built_on.split_ascii_whitespace() {
      waiting.extend(modules().filter(|other| {
        let named = if base.contains('.') {
          other
            .files
            .iter()
            .any(|answers| answers.eq_ignore_ascii_case(base))
            && ours(base)
        } else {
          other.module == base
            && (other.files.is_empty() || other.files.iter().any(|file| ours(file)))
        };
        named && seen.insert(other.module)
      }));
    }
  }
  found
}

/// The names the binding of `file` defines ([`binding_modules_of`]).
fn binding_names_of(file: &str) -> HashSet<&'static str> {
  names_of(&binding_modules_of(file)).collect()
}

fn names_of(modules: &[&'static BindingDefinitions]) -> impl Iterator<Item = &'static str> {
  modules
    .iter()
    .flat_map(|module| module.names.split_ascii_whitespace())
}

/// Is `test` true of a module that answers `file`?
fn binding_module_is(file: &str, test: impl Fn(&BindingDefinitions) -> bool) -> bool {
  DEFINITIONS.read().is_ok_and(|tables| {
    tables
      .iter()
      .flat_map(|table| table.iter())
      .any(|module| test(module) && module.answers(file))
  })
}

/// Does the binding of `file` read the file asked for itself, whatever its name (iucr_cls.rs, iucrjournals.cls:
/// 2608.11466, 2609.21618, 2607.09916, 2503.09183, 2507.03170, 2511.12314, 2509.01370)?
fn reads_the_request(file: &str) -> bool { binding_module_is(file, |module| module.reads_request) }

/// What the paper's file of the very name of a stand-in is ([`stood_in_file`]), and why, for the log.
#[derive(Debug)]
pub(super) enum StoodIn {
  /// The file the binding stands in for: read after it, providing what it lacks (OXIDIZED_DESIGN_DIVERGENCES #731).
  Copy(String),
  /// The binding alone answers.
  Unread(String),
  /// A file of the paper's own that shares only the name: read as TeX reads it, the binding not loaded.
  Own(String),
}

/// What the paper's file `request`.`ext`, which the binding `binding` of an author's file answers, is; `None` where the
/// paper ships none. Asked before the binding is loaded, which could not be undone (OXIDIZED_DESIGN_DIVERGENCES #731
/// rule 0).
pub(super) fn stood_in_file(request: &str, binding: &str, ext: &str) -> Option<StoodIn> {
  let bound = s!("{}.{ext}", file_stem(binding));
  let request = request
    .strip_suffix(ext)
    .and_then(|stem| stem.strip_suffix('.'))
    .unwrap_or(request);
  let text = papers_copy_requested(&s!("{request}.{ext}")).and_then(|path| source_text(&path))?;
  let loaded = shipped_files_loaded(&text, None);
  let texts = || std::iter::once(&text).chain(loaded.iter().map(|file| &file.text));
  let modules = binding_modules_of(&bound);
  let bases = |module: &'static BindingDefinitions| {
    let built_on = module.built_on.split_ascii_whitespace();
    module
      .files
      .iter()
      .copied()
      .chain(built_on.filter(|base| base.contains('.')))
  };
  let declared = texts()
    .filter_map(|text| file_declaration(text))
    .map(|(_, declared)| file_stem(&declared).to_string())
    .find(|declared| {
      std::iter::once(bound.as_str())
        .chain(modules.iter().copied().flat_map(bases))
        .any(|file| file_stem(file).eq_ignore_ascii_case(declared))
    });
  // (or a file it loads does: 2608.05601's ptephy_v1.cls inputs the class)
  if let Some(declared) = declared {
    return Some(StoodIn::Copy(s!("declares itself {declared}")));
  }
  // (a header that names the file's own name is as good: 2605.23799's cimart.cls has its `\ProvidesClass` commented out)
  let names_it = |text: &String| {
    let mut named = header_names(text, ext).into_iter();
    named.any(|name| name.eq_ignore_ascii_case(file_stem(&bound)))
  };
  if texts().any(names_it) {
    return Some(StoodIn::Copy(s!("is {bound} by its header")));
  }
  let standard = standard_names();
  let mut theirs = compared_names(&bound, &standard);
  if theirs.is_empty() {
    // (a binding that only loads TeX Live's files stands in for what those define: lanlmac.tex is harvmac, 1207.4878)
    theirs = names_of(&modules_behind(&bound, true))
      .filter(|name| !is_latex_name(name, &standard))
      .collect();
  }
  let own: HashSet<String> = texts()
    .flat_map(|text| own_names(text, &standard))
    .collect();
  let shared = shared_names(&own, &theirs);
  let why = s!(
    "defines {} names, {shared} of the binding's {}",
    own.len(),
    theirs.len()
  );
  // (the binding's own names, LaTeX's among them: nic-series.cls's binding defines `\chapter` alone)
  let its_own: HashSet<&str> = modules
    .iter()
    .filter(|module| module.answers(&bound))
    .flat_map(|module| module.names.split_ascii_whitespace())
    .collect();
  let defined = defined_names(&text);
  let defined = defined
    .iter()
    .filter(|name| its_own.contains(name.trim_start_matches('\\')))
    .count();
  // (2107.02579; a quarter of the names the binding itself defines, 0902.2652)
  let is_a_copy = (shared > 0 && shares_names(&own, &theirs, "its").0)
    || (defined > 0 && defined * 4 >= its_own.len());
  Some(if is_a_copy {
    StoodIn::Copy(why)
  // (no verdict, the binding alone answers: revtex.sty, 6 of 139, gr-qc0305073)
  } else if shared > 1
    || binding_module_is(&bound, |module| module.answers_copy)
    || loads_its_other_type(&text, file_stem(binding), ext)
    || (own.is_empty() && texts().all(|text| theorem_names(text).is_empty()))
    || !file_stem(request).eq_ignore_ascii_case(file_stem(binding))
  {
    StoodIn::Unread(why)
  } else {
    // (hep-ph9609379, 2411.02780, 2112.02863, 2504.12908, 1703.05139, cond-mat9712192, 2412.19893, 2405.18387)
    StoodIn::Own(why)
  })
}

/// Is the file `name`.`ext` the paper ships one of its own, which shares only the name with the file its binding is for
/// (an author's, [`stood_in_file`], or TeX Live's, [`is_not_the_trees_file`])? The reason, for the log; `None` for the
/// file itself, a file the binding answers for, and where the paper ships none or a user's binding answers.
pub(super) fn own_file_of_a_bound_name(name: &str, ext: &str) -> Option<String> {
  if !matches!(ext, "sty" | "cls" | "tex") {
    return None;
  }
  let file = s!("{}.{ext}", file_stem(name));
  if stands_in_for_an_author_file(&file) {
    return stood_in_file(name, name, ext)
      .and_then(|stood_in| own_file_beside(Some(&stood_in), name, ext));
  }
  // (the binding's own spelling: a request matches in any case, a tree's file in its own)
  let bound = registered_binding(file_stem(name), ext)
    .filter(|_| local_binding_file(&file).is_none())
    .map(|bound| s!("{bound}.{ext}"))?;
  papers_own_copy(&s!("{name}.{ext}"))
    .and_then(|path| source_text(&path))
    .and_then(|text| is_not_the_trees_file(&text, &bound))
    .map(|why| s!("{IS_ITS_OWN}: {why}"))
}

/// [`own_file_of_a_bound_name`], where `stood_in`, the verdict on a stand-in's file, may be known already.
pub(super) fn own_file_beside(stood_in: Option<&StoodIn>, name: &str, ext: &str) -> Option<String> {
  match stood_in {
    Some(StoodIn::Own(why)) => Some(s!("{IS_ITS_OWN}: {why}")),
    Some(_) => None,
    None => own_file_of_a_bound_name(name, ext),
  }
}

const IS_ITS_OWN: &str = "is not the file of that name its binding is for, read as itself";

/// Is `text`, the paper's file of the name `file`, another than TeX Live's of that name, and why? It does not declare
/// itself `file` (an old biblatex.sty shares none of the names: 1405.2249), half its lines are not the original's, and it
/// has too few of the names the original and the binding define for a copy ([`shares_names`]): 2308.06096's import.sty.
/// No verdict where the original defines no name (pgfmath.sty, expl3.sty).
fn is_not_the_trees_file(text: &str, file: &str) -> Option<String> {
  if file_declaration(text)
    .is_some_and(|(_, declared)| file_stem(&declared).eq_ignore_ascii_case(file_stem(file)))
    || binding_module_is(file, |module| module.answers_copy)
  {
    return None;
  }
  let original = tree_file(file).and_then(|tree| source_text(&tree))?;
  if shares_its_lines(text, &original) {
    return None;
  }
  let standard = standard_names();
  let (own, originals) = (own_names(text, &standard), own_names(&original, &standard));
  if own.is_empty() || originals.is_empty() {
    return None;
  }
  let mut theirs = compared_names(file, &standard);
  theirs.extend(originals.iter().map(String::as_str));
  let (copy, why) = shares_names(&own, &theirs, "its");
  (!copy).then_some(why)
}

/// Is `name` one LaTeX or its standard classes define, which any class or package may define again?
fn is_latex_name(name: &str, standard: &HashSet<&str>) -> bool {
  standard.contains(name)
    || lookup_definition(&T_CS!(s!("\\{name}")))
      .ok()
      .flatten()
      .is_some_and(|definition| {
        matches!(
          definition.get_origin(),
          DefinitionOrigin::Plain
            | DefinitionOrigin::LatexDump
            | DefinitionOrigin::Pool
            | DefinitionOrigin::Format
        )
      })
}

/// The binding that answers `name`.`ext`, which has none of its own, by its name alone: the version-stripped name's
/// ([`version_stripped_name`]), or for a class the longest one its name begins with ([`class_binding_alternate`]).
fn answering_binding(name: &str, ext: &str) -> Option<String> {
  if registered_binding(name, ext).is_some() {
    return None;
  }
  version_stripped_name(name)
    .and_then(|base| registered_binding(&base, ext))
    .or_else(|| {
      (ext == "cls")
        .then(|| class_binding_alternate(name))
        .flatten()
        .filter(|binding| !is_unrelated_distribution_class(name, binding))
        .map(str::to_string)
    })
}

/// What the file `name`.`ext` the paper ships is by the binding of a similar name ([`answering_binding`]).
pub(super) fn route_by_name(name: &str, ext: &str) -> Option<DeclaredFile> {
  matches!(ext, "sty" | "cls")
    .then(|| answering_binding(name, ext))
    .flatten()
    .and_then(|binding| route(name, ext, &binding, ext))
}

/// The shipped `name`.`ext` as a copy of the bound file its header names, the one that has most of its lines (1009.5642, q-bio0509014,
/// 1605.04053; packages 1501.03461, gr-qc0303091). `None` for a package without half its lines in TeX Live's (1603.04871: 2 of 34),
/// and for a class with a title page of its own ([`own_title_page`]), whose words the binding would not print.
pub(super) fn header_route(name: &str, ext: &str) -> Option<DeclaredFile> {
  if !matches!(ext, "sty" | "cls") {
    return None;
  }
  let text = source_text(&shipped_request(name, ext)?)?;
  let (bound, original) = header_files(&text, ext)
    .into_iter()
    .filter(|bound| !bound.eq_ignore_ascii_case(file_stem(name)))
    .map(|bound| {
      let original = tree_text(&s!("{bound}.{ext}"));
      (bound, original)
    })
    // (the first of equals)
    .rev()
    .max_by_key(|(_, original)| {
      original
        .as_ref()
        .map_or(0, |original| shared_lines(&text, original).shared)
    })?;
  let is_itself = match ext {
    "cls" => own_title_page(&text, original.as_deref()),
    _ => original.is_none(),
  };
  if is_itself {
    return None;
  }
  // (a file is what its `\Provides…` says, then its header where TeX Live's lines or the file's name bear it out, [`stood_in_file`],
  // then its name, then the header alone: 2606.06896's autartmod.cls keeps elsart.cls's, of which autart.cls is made)
  let in_its_name = || contains_ignoring_case(file_stem(name), &bound);
  if original.is_none()
    && !in_its_name()
    && let Some(named @ DeclaredFile::Copy(..)) = route_by_name(name, ext)
  {
    return Some(named);
  }
  route(name, ext, &bound, ext).filter(|route| matches!(route, DeclaredFile::Copy(..)))
}

/// Does `name` hold `part`, as aamn2e holds mn2e?
fn contains_ignoring_case(name: &str, part: &str) -> bool {
  name
    .to_ascii_lowercase()
    .contains(&part.to_ascii_lowercase())
}

/// Does the class `text` set another title page than `original`: has a line of its `\maketitle` or `\…@maketitle` that is not
/// the original's (0905.0819's m-elsarticle.cls)? Where TeX Live has no original: does it save one of them to define it again?
fn own_title_page(text: &str, original: Option<&str>) -> bool {
  static SETS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
      r"\\(?:[egx]?def|(?:new|renew|provide)command\*?|(let))\s*\{?\s*\\(?:[A-Za-z@]*@)?maketitle(?:[^A-Za-z@]|$)",
    )
    .expect("a valid pattern")
  });
  static SAVES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\let\s*\\[A-Za-z@]+\s*=?\s*\\@?maketitle(?:[^A-Za-z@]|$)")
      .expect("a valid pattern")
  });
  static CLEARS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
      r"\\let\s*\\(?:[A-Za-z@]*@)?maketitle\s*=?\s*\\(?:relax|@empty|undefined|@undefined)(?:[^A-Za-z@]|$)",
    )
    .expect("a valid pattern")
  });
  let Some(original) = original else {
    return code_lines(text).any(|line| SAVES.is_match(line));
  };
  let original: HashSet<&str> = code_lines(original).collect();
  // (the braces open in the definition being read, and whether its body is still to come)
  let (mut open, mut awaited) = (0_i64, false);
  code_lines(text).any(|line| {
    let sets = SETS.captures(line).filter(|_| !CLEARS.is_match(line));
    if open == 0 && !awaited && sets.is_none() {
      return false;
    }
    awaited = (awaited || sets.is_some_and(|sets| sets.get(1).is_none())) && !line.contains('{');
    // (`\\`, `\{` and `\}` open and close nothing)
    let code = line
      .replace(r"\\", "")
      .replace(r"\{", "")
      .replace(r"\}", "");
    open += code.matches('{').count() as i64 - code.matches('}').count() as i64;
    open = open.max(0);
    !original.contains(line)
  })
}

/// The sources REVTeX 4 shares among its versions, and the classes made of them: jasatex.cls lists them beside its own.
const REVTEX_SOURCES: &[(&str, &[&str])] = &[
  ("ltxutil", &["revtex4", "revtex4-1", "revtex4-2"]),
  ("ltxgrid", &["revtex4", "revtex4-1", "revtex4-2"]),
  ("ltxfront", &["revtex4-1", "revtex4-2"]),
];

/// The bound files of type `ext` that [`header_names`] names, and the classes made of a source REVTeX shares ([`REVTEX_SOURCES`]).
fn header_files(text: &str, ext: &str) -> Vec<String> {
  let mut files: Vec<String> = Vec::new();
  for source in header_names(text, ext) {
    let versions = REVTEX_SOURCES
      .iter()
      .filter(|(shared, _)| shared.eq_ignore_ascii_case(source))
      .flat_map(|(_, classes)| classes.iter().copied());
    for file in std::iter::once(source).chain(versions) {
      if let Some(file) = registered_binding(file, ext)
        && !files.contains(&file)
      {
        files.push(file);
      }
    }
  }
  files
}

/// What the docstrip header of `text`, its first comment lines (1303.0681's follow a line of CTeX's), says it was made as ("This is
/// file `revtex4.cls'", docstrip.tex:768; cimart.cls leaves "file" out) or, a class, of (`revtex4.dtx  (with options: `class-pre')`);
/// a package made of another's source is its own (2410.17019's jovcite.sty).
fn header_names<'a>(text: &'a str, ext: &str) -> Vec<&'a str> {
  static MADE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
      r"^%+\s*(?:This is (?:file\s+[`'\x22]*|[`'\x22]+)([^\s`'\x22]+)\.(sty|cls|tex)\b|(\S+)\.dtx\s+\(with options:)",
    )
    .expect("a valid pattern")
  });
  text
    .split(['\n', '\r'])
    .map(str::trim)
    .skip_while(|line| !line.starts_with('%'))
    .take_while(|line| line.is_empty() || line.starts_with('%'))
    .filter_map(|line| MADE.captures(line))
    .filter_map(|made| match made.get(2) {
      Some(made_as) => made.get(1).filter(|_| made_as.as_str() == ext),
      None => made.get(3).filter(|_| ext == "cls"),
    })
    .map(|name| name.as_str())
    .collect()
}

/// Is `name`.sty, which the paper ships and `\documentstyle{name}` asks for, a file of its own beside the binding of a
/// similar name, class or package (math0112009's Article209.sty)?
pub fn style_is_its_own(name: &str) -> bool {
  let Some(base) = version_stripped_name(name) else {
    return false;
  };
  ["sty", "cls"]
    .into_iter()
    .find_map(|ext| Some((registered_binding(&base, ext)?, ext)))
    .and_then(|(binding, ext)| route(name, "sty", &binding, ext))
    .is_some_and(|route| matches!(route, DeclaredFile::Extension(_)))
}

/// The file `name`.`ext` the paper ships.
fn shipped_request(name: &str, ext: &str) -> Option<String> {
  find_file(
    name,
    Some(FindFileOptions {
      ext_type: Some(ext.to_string().into()),
      forbid_ltxml: true,
      search_paths_only: true,
      ..FindFileOptions::default()
    }),
  )
  .filter(|path| shipped_with_paper(path))
}

/// The shipped `name`.`ext` as `binding`.`binding_ext` answers it: a copy, read after the binding and providing what that
/// lacks (OXIDIZED_DESIGN_DIVERGENCES #731), or a file of its own, read raw ([`is_a_copy`]).
fn route(name: &str, ext: &str, binding: &str, binding_ext: &str) -> Option<DeclaredFile> {
  let path = shipped_request(name, ext)?;
  // (a file TeX Live has under this very name is that file: caption3.sty, revsymb4-2.sty)
  if tree_file(&s!("{}.{ext}", pathname::file_name(name))).is_some() {
    return None;
  }
  let bound = s!("{binding}.{binding_ext}");
  // (the binding reads the paper's file, so nothing of it is lost)
  if reads_the_request(&bound) {
    return None;
  }
  let text = source_text(&path)?;
  Some(match is_a_copy(name, &text, binding, binding_ext) {
    (true, why) => DeclaredFile::Copy(binding.to_string(), s!("is a copy of {bound} ({why})")),
    (false, why) => DeclaredFile::Extension(s!("is no copy of {bound}, read as itself: {why}")),
  })
}

/// TeX Live's file of the name `file`, not one of the paper's.
fn tree_file(file: &str) -> Option<String> {
  let found = pathname::kpsewhich(&[file])?;
  if shipped_with_paper(&found) {
    pathname::kpsewhich_beside_cwd(file).filter(|tree| !shipped_with_paper(tree))
  } else {
    Some(found)
  }
}

/// The text of TeX Live's file of the name `file`, not of one of the paper's (confined by `kpsewhich`), each byte a character.
pub fn tree_text(file: &str) -> Option<String> { source_text(&tree_file(file)?) }

/// The code of TeX Live's file `binding` of the type of the paper's `file`, without its white space.
pub fn original_code(binding: &str, file: &str) -> Option<String> {
  let (_, ext) = file.rsplit_once('.')?;
  tree_text(&s!("{binding}.{ext}"))
    .map(|text| unspaced(&source_code_lines(&text).collect::<String>()))
}

/// `code` without its white space, to be compared as [`original_code`].
pub fn unspaced(code: &str) -> String { code.split_whitespace().collect() }

/// Does the copy `code` state `line` on a line of its own, more often than its original does (both, and `line`, [`unspaced`])?
/// revtex4.cls:6059 has an arabic `\thesection` too, for its option `secnumarabic`.
pub fn states_itself(code: &str, original: &str, line: &str) -> bool {
  code.matches(line).count() > original.matches(line).count()
}

/// Does the copy `code` define `name` as `body` on a line of its own ([`states_itself`])?
pub fn gives_form(code: &str, original: &str, name: &str, body: &Tokens) -> bool {
  let body = unspaced(&body.to_string());
  [s!("{name}{{{body}}}"), s!("{name}}}{{{body}}}")]
    .iter()
    .any(|form| states_itself(code, original, form))
}

/// The formats of citations and numbers whose setting the copy `code` may state on a line of its own ([`states_itself`]):
/// `\bibpunct{…}…`, `\the<ctr>{…}`, `\the<ctr>}{…}`, each with all the groups after it (the copy has one of these more often too
/// where it has a setting with fewer more often).
fn formats_stated(code: &str, original: &str) -> HashSet<Token> {
  static STARTS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\\[A-Za-z@]+)\}?[\[{]").expect("a valid pattern"));
  let braces = only_braces(code);
  let mut formats: HashMap<&str, bool> = HashMap::default();
  let mut compared = HashSet::default();
  let mut stated = HashSet::default();
  for start in STARTS.captures_iter(code) {
    let (Some(whole), Some(name)) = (start.get(0), start.get(1)) else {
      continue;
    };
    let is_format = *formats.entry(name.as_str()).or_insert_with(|| {
      let name = T_CS!(name.as_str());
      sets_citations(&name) || is_number_form(&name)
    });
    if is_format {
      let setting = &code[whole.start()..groups_end(&braces, whole.end() - 1)];
      if compared.insert(setting) && states_itself(code, original, setting) {
        stated.insert(T_CS!(name.as_str()));
      }
    }
  }
  stated
}

/// Where the groups `[…]`, `{…}` that begin at `from` in an unspaced code end, by its `braces` ([`only_braces`]).
fn groups_end(braces: &str, from: usize) -> usize {
  let (mut end, mut depth, mut bracket) = (from, 0_usize, false);
  for (at, byte) in braces.bytes().enumerate().skip(from) {
    match byte {
      b'{' => depth += 1,
      b'}' if depth > 0 => depth -= 1,
      b'[' if depth == 0 && !bracket => bracket = true,
      b']' if depth == 0 && bracket => bracket = false,
      _ if depth == 0 && !bracket => break,
      _ => {},
    }
    if depth == 0 && !bracket {
      end = at + 1;
    }
  }
  end
}

/// The code of the paper's `file`, read after `binding`, and its original's ([`original_code`]).
pub fn copy_and_original(file: &str, binding: &str) -> Option<(String, Option<String>)> {
  let path = raw_read_paths()
    .into_iter()
    .find(|path| path.rsplit(['/', '\\']).next() == Some(file))?;
  let code = source_code_lines(&source_text(&path)?)
    .collect::<Vec<_>>()
    .join("\n");
  // (a copy of the bound file's own name is an author's, which TeX Live lacks: aastex.cls, 1412.3469; asking for it would
  // start the `kpsewhich` program, [`tree_file`])
  let original = (!file_stem(file).eq_ignore_ascii_case(binding))
    .then(|| original_code(binding, file))
    .flatten();
  Some((code, original))
}

/// [`copy_and_original`] of each of the paper's files read as a copy.
pub fn copies_and_originals() -> Vec<(String, Option<String>)> {
  let copies = copies_provided();
  copies
    .iter()
    .filter_map(|(file, binding)| copy_and_original(file, binding))
    .collect()
}

/// `code`, each byte in its place, with blanks for its `\\`, `\{` and `\}`: `\{` opens no group.
fn only_braces(code: &str) -> String {
  code
    .replace(r"\\", "  ")
    .replace(r"\{", "  ")
    .replace(r"\}", "  ")
}

/// The code `code`, a file's, gives to the document's beginning in no definition or option of its own.
pub fn begin_document_code(code: &str) -> String {
  static HOOKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
      r"\\AtBeginDocument\s*\{|\\AddToHook\s*\{begindocument(?:/before|/end)?\}\s*\{|\\@begindocumenthook\s*\{",
    )
    .expect("a valid pattern")
  });
  // (the braces open at each byte's end)
  let braces = only_braces(code);
  let mut depth = 0_i64;
  let depths: Vec<i64> = braces
    .bytes()
    .map(|byte| {
      depth += i64::from(byte == b'{') - i64::from(byte == b'}');
      depth
    })
    .collect();
  HOOKS
    .find_iter(code)
    .filter(|hook| depths[hook.start()] == 0)
    .filter_map(|hook| {
      let end = (hook.end()..code.len()).find(|&at| depths[at] == 0)?;
      code.get(hook.end()..end)
    })
    .collect::<Vec<_>>()
    .join("\n")
}

/// Does `t` set how a citation prints (natbib.sty:289-343)?
fn sets_citations(t: &Token) -> bool {
  t.defined_as(&T_CS!("\\bibpunct"))
    || t.defined_as(&T_CS!("\\setcitestyle"))
    || t.defined_as(&T_CS!("\\citestyle"))
}

/// Does running `code` reach one of the formats `stated` ([`formats_stated`]), in it or in a raw file's macro it names?
fn reaches_a_format(code: &Tokens, stated: &HashSet<Token>) -> bool {
  let mut seen = HashSet::default();
  let mut waiting = vec![code.clone()];
  while let Some(code) = waiting.pop() {
    for t in code.unlist_ref() {
      if stated.contains(t) {
        return true;
      }
      if seen.insert(meaning_key(t))
        && let Ok(Some(Stored::Expandable(defn))) = lookup_definition_stored(t)
        && defn.get_origin() == DefinitionOrigin::File
        && let Some(ExpansionBody::Tokens(body)) = defn.get_expansion()
      {
        waiting.push(body.clone());
      }
    }
  }
  false
}

/// The formats of citations and numbers that the paper's copies set in their document hooks, which are not run
/// ([`copy_provides_defers`]), on lines of their own: jasatex.cls:6240's superscripts (1207.5618; OXIDIZED_DESIGN_DIVERGENCES #1560).
pub fn copy_hook_formats() -> Result<Tokens> {
  let mut formats = Vec::new();
  for (code, original) in copies_and_originals() {
    let Some(original) = original else {
      continue;
    };
    let hooks = begin_document_code(&code);
    if hooks.is_empty() {
      continue;
    }
    let code = unspaced(&code);
    let stated = formats_stated(&code, &original);
    if stated.is_empty() {
      continue;
    }
    let hooks = mouth::tokenize_internal(TeXString::assembled(hooks));
    if reaches_a_format(&hooks, &stated) {
      formats.extend(formats_set_by(hooks, &code, &original, &stated)?);
    }
  }
  Ok(Tokens::new(formats))
}

/// The formats `stated` that `hooks`, code of the copy `code`, sets, read in a run that is undone (as
/// `stomach::digest_speculatively`'s): only conditionals and the macros on the way to one of them are expanded. Another format is
/// no way: acmart's `\@for\@tempa` would expand manyfoot's `\@tempa`, a `\thefootnote…`, without end (2606.30338).
fn formats_set_by(
  hooks: Tokens,
  code: &str,
  original: &str,
  stated: &HashSet<Token>,
) -> Result<Vec<Token>> {
  // (assignments are not made, so a loop may not end)
  const MOST_READS: usize = 100_000;
  let Some(journal) = begin_assignment_journal() else {
    return Ok(Vec::new());
  };
  let _speculative = gullet::speculative_digestion();
  let hold = DiagnosticsHold::begin();
  let resource_fatal_before = resource_fatal_latched();
  let muted = SuppressLogOutputGuard::new(true);
  let depth = get_frame_depth();
  let mark = StomachMark::take();
  let budget = gullet::read_budget(MOST_READS);
  let mut formats = Vec::new();
  let result = gullet::reading_from_mouth(Mouth::default(), || {
    gullet::unread(hooks);
    read_formats(code, original, stated, &mut formats)?;
    check_timeout_reading()
  });
  budget.end();
  let unwound = pop_frames_to(depth);
  mark.restore();
  drop(muted);
  let undone = journal.rollback();
  let unfinished = match result {
    Err(err) if resource_fatal_latched() && !resource_fatal_before && !unlatch_runaway_fatal() => {
      hold.commit();
      return Err(err);
    },
    result => result.is_err(),
  };
  if undone {
    hold.discard();
  } else {
    hold.commit();
  }
  unwound?;
  if unfinished {
    Info!(
      "ignore",
      "\\AtBeginDocument",
      "A class copy's document hook was not read to its end: the formats it sets later are not applied"
    );
  }
  Ok(
    formats
      .into_iter()
      .flat_map(|(_, format)| format.unlist())
      .collect(),
  )
}

/// Read the input of [`formats_set_by`] to its end, each format found put on `formats` with what it sets: the last setting of one
/// thing only, as a loop sets it at each turn.
fn read_formats(
  code: &str,
  original: &str,
  stated: &HashSet<Token>,
  formats: &mut Vec<(Tokens, Tokens)>,
) -> Result<()> {
  let mut set = |what: Tokens, format: Tokens| {
    formats.retain(|(other, _)| *other != what);
    formats.push((what, format));
  };
  while let Some(t) = gullet::read_token()? {
    if lookup_conditional(&t).is_some()
      || t.defined_as(&T_CS!("\\expandafter"))
      || t.defined_as(&T_CS!("\\csname"))
    {
      gullet::expand_once_partial(t)?;
      continue;
    }
    let Some(defn) = lookup_definition(&t)? else {
      continue;
    };
    let mut arguments: Vec<Option<Tokens>> = Vec::new();
    let mut read = Vec::new();
    if let Some(parameters) = defn.get_parameters() {
      for argument in parameters.read_arguments(None)? {
        arguments.push(argument.is_some().then(|| argument.revert()).transpose()?);
      }
      read = parameters.revert_arguments(arguments.clone())?;
    }
    if sets_citations(&t) {
      let call = Tokens::new([vec![t], read].concat());
      if states_itself(code, original, &unspaced(&call.to_string())) {
        set(call.clone(), call);
      }
    } else if lookup_expandable(&t, None)?.is_some() {
      // (and the groups after it, which `\@firstoftwo` in its body may read)
      gullet::skip_spaces()?;
      while gullet::if_next(T_BEGIN!())? {
        read.push(T_BEGIN!());
        read.extend(gullet::read_arg(ExpansionLevel::Off)?.unlist());
        read.push(T_END!());
      }
      let read = Tokens::new(read);
      if reaches_a_format(&read, stated) || reaches_a_format(&Tokens::new(vec![t]), stated) {
        gullet::unread(read);
        gullet::expand_once_partial(t)?;
      }
    } else if t.defined_as(&T_CS!("\\let")) {
      gullet::skip_spaces()?;
      if gullet::if_next(T_OTHER!("="))? {
        gullet::read_token()?;
      }
      gullet::read_arg(ExpansionLevel::Off)?;
    } else if !t.defined_as(&T_CS!("\\g@addto@macro"))
      && let Some(Some(body)) = arguments.pop()
      && let Some(name) = read.iter().find(|t| is_number_form(t))
      && gives_form(code, original, &arena::to_string(name.get_cs_name()), &body)
    {
      let form = [
        vec![T_CS!("\\def"), *name, T_BEGIN!()],
        body.unlist(),
        vec![T_END!()],
      ];
      set(Tokens::new(vec![*name]), Tokens::new(form.concat()));
    }
  }
  Ok(())
}

/// The calls `\name{…}…` in `code` with nothing but braced arguments, each the name, the arguments and the whole call.
pub fn braced_calls(code: &str) -> impl Iterator<Item = (&str, Vec<&str>, &str)> {
  static CALL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\\[A-Za-z@]+)((?:\s*\{[^{}]*\})+)").expect("a valid pattern"));
  CALL.captures_iter(code).filter_map(|call| {
    let (name, args) = (call.get(1)?.as_str(), call.get(2)?.as_str());
    let args = args.split('}').filter_map(|arg| arg.split_once('{'));
    Some((
      name,
      args.map(|(_, arg)| arg).collect(),
      call.get(0)?.as_str(),
    ))
  })
}

/// Is `text`, the file `name`, a copy of `binding`.`binding_ext`, and why? In this order: it loads the bound file
/// ([`loads_its_base`]); half of its code lines are TeX Live's bound file's, where there is one; it is the bound file of a
/// year ([`is_of_a_year`]); by the names it defines ([`shares_names`]). Cuts and witnesses: OD #1560.
fn is_a_copy(name: &str, text: &str, binding: &str, binding_ext: &str) -> (bool, String) {
  let bound = s!("{binding}.{binding_ext}");
  if loads_itself(text, binding, binding_ext) || inputs(text, &bound) {
    return loads_its_base(text, &bound).map_or_else(
      || (false, "it loads it".to_string()),
      |(copy, why)| (copy, s!("it loads it, and {why}")),
    );
  }
  if let Some(original) = tree_text(&bound) {
    let copy = shared_lines(text, &original);
    return (
      copy.half(),
      s!(
        "{} of its {} code lines are in TeX Live's",
        copy.shared,
        copy.lines
      ),
    );
  }
  if is_of_a_year(pathname::file_name(name).as_str(), binding) {
    return (true, "a year of it".to_string());
  }
  copy_by_names(text, &bound, None)
}

/// Is `text`, which loads `bound`, a copy of it, and why? By its names, as the binding answers the load without the real file's
/// internals (cond-mat0605226, cond-mat0605515). `None`, the load decides: TeX Live has it, or the binding reads the paper's own
/// (iccv.sty under 2208.04766's myiccv.sty) or defines no name.
pub(super) fn loads_its_base(text: &str, bound: &str) -> Option<(bool, String)> {
  (tree_file(bound).is_none()
    && !binding_module_is(bound, |module| module.answers_copy || module.reads_request)
    && !compared_names(bound, &standard_names()).is_empty())
  .then(|| copy_by_names(text, bound, Some(bound)))
}

/// Do the names `text` defines, or where it defines none those of the shipped files it loads (but the base `but`: not its
/// own), make it a copy of `bound`, and why ([`shares_names`])?
fn copy_by_names(text: &str, bound: &str, but: Option<&str>) -> (bool, String) {
  let standard = standard_names();
  let theirs = compared_names(bound, &standard);
  let own = own_names(text, &standard);
  if !own.is_empty() || theirs.is_empty() {
    return shares_names(&own, &theirs, "its");
  }
  // (a file that defines nothing is what the shipped files it loads are: imsart2.cls, 1509.07566, all in imsart2.sty;
  // aipproc2.cls, hep-ph9906224, whose aipproc2.sty is a copy of aipproc.sty; none for 2106.15861's mydiagrams.sty)
  let loaded = shipped_files_loaded(text, but);
  let names: HashSet<String> = loaded
    .iter()
    .flat_map(|file| own_names(&file.text, &standard))
    .collect();
  if names.is_empty() {
    return (
      false,
      "neither it nor a shipped file it loads defines a name".to_string(),
    );
  }
  let (copy, why) = shares_names(&names, &theirs, "its files'");
  if !copy
    && let Some(file) = loaded.iter().find(|file| {
      !own_names(&file.text, &standard).is_empty() && file.is_a_copy_of(file_stem(bound))
    })
  {
    return (true, s!("it loads {}.{}, a copy too", file.name, file.ext));
  }
  (copy, why)
}

/// The names of LaTeX's standard classes, which any class may define again.
fn standard_names() -> HashSet<&'static str> {
  STANDARD_CLASSES
    .iter()
    .flat_map(|class| binding_names_of(class))
    .collect()
}

/// The names of the binding of `bound` a file is compared with: LaTeX's own aside.
fn compared_names<'a>(bound: &str, standard: &HashSet<&str>) -> HashSet<&'a str> {
  binding_names_of(bound)
    .into_iter()
    .filter(|name| !is_latex_name(name, standard))
    .collect()
}

/// How many of the names `own` are among `theirs`.
fn shared_names(own: &HashSet<String>, theirs: &HashSet<&str>) -> usize {
  own
    .iter()
    .filter(|name| theirs.contains(name.as_str()))
    .count()
}

/// Do the names `own` make their file a copy of the binding that defines `theirs`: a quarter of the binding's are among
/// them, half of them are the binding's, or two at least that are an eighth of the binding's or a fifth of `own`? Also
/// where the binding has none to compare (tacl2021v1.sty: 2208.01376, 2407.20083).
fn shares_names(own: &HashSet<String>, theirs: &HashSet<&str>, whose: &str) -> (bool, String) {
  let shared = shared_names(own, theirs);
  let copy = theirs.is_empty()
    || shared * 4 >= theirs.len()
    || shared * 2 >= own.len()
    || (shared > 1 && (shared * 8 >= theirs.len() || shared * 5 >= own.len()));
  let why = s!(
    "{shared} of {whose} {} names are among the binding's {}",
    own.len(),
    theirs.len()
  );
  (copy, why)
}

/// The names `text` defines, LaTeX's own aside, and its theorems': every class with theorems has a `lemma`.
fn own_names(text: &str, standard: &HashSet<&str>) -> HashSet<String> {
  let theorems = theorem_names(text);
  defined_names(text)
    .iter()
    .map(|name| name.trim_start_matches('\\'))
    .filter(|name| {
      !is_latex_name(name, standard)
        && !theorems.contains(name.strip_prefix("end").unwrap_or(name))
        && !theorems.contains(*name)
    })
    .map(str::to_string)
    .collect()
}

/// A file the paper ships that another one loads ([`shipped_files_loaded`]).
struct Loaded {
  name: String,
  ext:  String,
  text: String,
}

impl Loaded {
  /// Is it a copy of the binding `binding` of its own kind, by its declaration or its text?
  fn is_a_copy_of(&self, binding: &str) -> bool {
    match provided_binding(&self.name, &self.ext) {
      Some(DeclaredFile::Copy(declared, _)) => declared.eq_ignore_ascii_case(binding),
      Some(DeclaredFile::Extension(_)) => false,
      None => answering_binding(&self.name, &self.ext)
        .filter(|answer| answer.eq_ignore_ascii_case(binding))
        .is_some_and(|answer| is_a_copy(&self.name, &self.text, &answer, &self.ext).0),
    }
  }
}

/// The files the paper ships that `text` loads or reads in, and those they load, each once; `but` and its loads left out.
fn shipped_files_loaded(text: &str, but: Option<&str>) -> Vec<Loaded> {
  static LOADS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
      r"\\(?:(LoadClass|RequirePackage|usepackage)(?:WithOptions)?\s*(?:\[[^\]]*\]\s*)?\{([^{}]*)\}",
      r"|(?:@{0,2}input|InputIfFileExists)(?:\s*\{([^{}]*)\}|\s+([^\s{}\\]+)))"
    ))
    .expect("a valid pattern")
  });
  let mut found: Vec<Loaded> = Vec::new();
  let mut seen: HashSet<String> = HashSet::default();
  let mut waiting = vec![text.to_string()];
  while let Some(text) = waiting.pop() {
    let code = read_code_lines(&text).join("\n");
    for load in LOADS.captures_iter(&code) {
      let files: Vec<String> = match (load.get(1), load.get(2)) {
        (Some(command), Some(names)) => {
          let ext = if command.as_str() == "LoadClass" {
            "cls"
          } else {
            "sty"
          };
          let names = names.as_str().split(',').map(str::trim);
          names.map(|name| s!("{name}.{ext}")).collect()
        },
        // (TeX looks for `x.tex` before `x`)
        _ => load
          .get(3)
          .or_else(|| load.get(4))
          .map(|name| name.as_str().trim())
          .and_then(|name| {
            [s!("{name}.tex"), name.to_string()]
              .into_iter()
              .find(|file| papers_own_copy(file).is_some())
          })
          .into_iter()
          .collect(),
      };
      for file in files {
        if let Some((name, ext)) = file.rsplit_once('.')
          && but.is_none_or(|but| !file.eq_ignore_ascii_case(but))
          && let Some(path) = papers_own_copy(&file)
          && seen.insert(path.clone())
          && let Some(text) = source_text(&path)
        {
          waiting.push(text.clone());
          found.push(Loaded {
            name: name.to_string(),
            ext: ext.to_string(),
            text,
          });
        }
      }
    }
  }
  found
}

/// The shipped `.sty` that a shipped class's copy loads and that declares itself `file`, the package the class's binding
/// reads: read in its place, once, as in TeX (2309.13135: archive.cls, a jmlr.cls, loads archive.sty,
/// `\ProvidesPackage{jmlrutils}`; OD #1560).
pub(super) fn renamed_companion(file: &str) -> Option<String> {
  let target = lookup_string("fallback_provides");
  let (_, ext) = target.rsplit_once('.')?;
  let shipped = |name: &str, ext: &str| papers_own_copy(&s!("{name}.{ext}"));
  if registered_binding(file, "sty").is_some() || shipped(file, "sty").is_some() {
    return None;
  }
  let class = source_text(&shipped(&lookup_string("fallback_request"), ext)?)?;
  static LOADS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\RequirePackage(?:WithOptions)?\s*(?:\[[^\]]*\])?\s*\{([^}]*)\}")
      .expect("a valid pattern")
  });
  let companion = source_code_lines(&class)
    .flat_map(|code| LOADS.captures_iter(code))
    .filter_map(|load| load.get(1))
    .flat_map(|names| names.as_str().split(','))
    .map(str::trim)
    .find(|name| {
      shipped(name, "sty")
        .and_then(|path| source_text(&path))
        .and_then(|text| file_declaration(&text))
        .is_some_and(|(kind, declared)| kind == "Package" && declared == file)
    })?;
  Info!(
    "provide",
    companion,
    s!("The paper's {companion}.sty is read as {file}.sty, the file the {target} binding reads")
  );
  Some(companion.to_string())
}

/// Is `name` that of `binding` with a year after it (`aaai21`, `neurips_2018`, `colm2024_conference`): the binding's file
/// for one year of its conference or journal?
fn is_of_a_year(name: &str, binding: &str) -> bool {
  static YEAR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[-_.]?(?:(?:19|20)\d\d|\d\d)(?:[-_.][-_.\w]*)?$").expect("a valid pattern")
  });
  name
    .get(..binding.len())
    .is_some_and(|start| start.eq_ignore_ascii_case(binding))
    && YEAR.is_match(&name[binding.len()..])
}

/// The environments `text` declares by `\newtheorem`.
fn theorem_names(text: &str) -> HashSet<&str> {
  static THEOREM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\newtheorem\*?\s*\{([A-Za-z]+)\}").expect("a valid pattern"));
  source_code_lines(text)
    .flat_map(|code| THEOREM.captures_iter(code))
    .filter_map(|theorem| theorem.get(1))
    .map(|name| name.as_str())
    .collect()
}

/// What the code lines of a file are beside another's ([`shared_lines`]).
struct SharedLines {
  lines:  usize,
  /// Those the other has too.
  shared: usize,
}

impl SharedLines {
  /// Are the shared lines at least half? A file without a code line shares none.
  fn half(&self) -> bool { self.shared > 0 && self.shared * 2 >= self.lines }
}

/// The code lines of `text` beside `original`'s.
fn shared_lines(text: &str, original: &str) -> SharedLines {
  let original: HashSet<&str> = code_lines(original).collect();
  let (mut lines, mut shared) = (0, 0);
  for line in code_lines(text) {
    lines += 1;
    shared += usize::from(original.contains(line));
  }
  SharedLines { lines, shared }
}

/// Is `text` a copy of `original` by its code lines: at least half are `original`'s?
pub(super) fn shares_its_lines(text: &str, original: &str) -> bool {
  shared_lines(text, original).half()
}

/// Has `text`, the paper's copy of the package `file`, TeX Live's code lines in the same order, and a version known without reading
/// it or declared as the original's? Then its binding says all it says, and a second reading errs (calc 6 times; OD #1560). A class
/// is read all the same: its binding may leave it texts and lengths (revtex4-1's "FIG.").
pub(super) fn adds_nothing(text: &str, file: &str) -> bool {
  file.ends_with(".sty")
    && tree_text(file).is_some_and(|original| {
      let ((code, dates), (originals, its_dates)) = (undated_code(text), undated_code(&original));
      !code.is_empty()
        && code == originals
        && (version_in_text(text).is_some()
          || (dates == its_dates && declared_text(text) == declared_text(&original)))
    })
}

/// The code lines TeX reads of `text` without what names and dates the file (`\Provides…`, `\NeedsTeXFormat`, and the macros
/// `\GetFileInfo` names, doc.sty's `\filedate`), and the definitions of those macros. A comment goes, its `%` stays: it ends the line.
fn undated_code(text: &str) -> (String, Vec<String>) {
  static COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)((?:^|[^\\])(?:\\\\)*%).*$").expect("a valid pattern"));
  static NAMES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
      r"\\ProvidesExpl(?:Class|Package|File)(?:[\s%]*\{[^{}]*\}){1,4}",
      r"|\\(?:Provides(?:Class|Package|File)|NeedsTeXFormat)[\s%]*\{[^{}]*\}(?:[\s%]*\[[^\]]*\])?",
    ))
    .expect("a valid pattern")
  });
  static DATES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\def\s*\\file(?:date|version|info)\s*\{[^{}]*\}").expect("a valid pattern")
  });
  let read: Vec<&str> = text
    .split(['\n', '\r'])
    .take(read_code_lines(text).len())
    .collect();
  let read = read.join("\n");
  let code = COMMENT.replace_all(&read, "$1");
  let dates = DATES
    .find_iter(&code)
    .map(|date| date.as_str().to_string())
    .collect();
  let unnamed = NAMES.replace_all(&code, "");
  let undated = DATES.replace_all(&unnamed, "");
  let lines: Vec<&str> = undated
    .lines()
    .map(str::trim)
    .filter(|line| !matches!(*line, "" | "%"))
    .collect();
  (lines.join("\n"), dates)
}

/// The lines of `text` TeX reads as code, trimmed, the empty ones left out.
fn code_lines(text: &str) -> impl Iterator<Item = &str> {
  source_code_lines(text)
    .map(str::trim)
    .filter(|line| !line.is_empty())
}

/// Does `text`, a file of the name `stem`.`ext`, load the paper's missing `stem` of another type, which the binding is for
/// too: astro-ph0308167's mn.cls, a dozen lines and `\input mn.sty`?
fn loads_its_other_type(text: &str, stem: &str, ext: &str) -> bool {
  ["sty", "cls", "tex"]
    .into_iter()
    .filter(|other| *other != ext)
    .any(|other| {
      let file = s!("{stem}.{other}");
      (inputs(text, &file) || loads_itself(text, stem, other)) && papers_own_copy(&file).is_none()
    })
}

/// Does `text` `\input` the file `file`?
fn inputs(text: &str, file: &str) -> bool {
  let Ok(input) = Regex::new(&s!(
    r"\\(?:@{{0,2}}input|InputIfFileExists)\s*\{{?\s*(?i:{})(?:[\s}}\\]|$)",
    regex::escape(file)
  )) else {
    return false;
  };
  source_code_lines(text).any(|code| input.is_match(code))
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{binding::def::dialect::def_register, common::number::Number};

  /// The formats a copy states more often than its original, the only ones its hook is read for.
  #[test]
  fn the_formats_a_copy_states_are_found() {
    for name in ["\\c@section", "\\c@page"] {
      def_register(T_CS!(name), None, Number(0), None).unwrap();
    }
    let original = r"\def\thesection{\Roman{section}}\renewcommand{\thepage}{\arabic{page}}\def\@x{\bibpunct{[}{]}{,}{n}{}{,}}";
    let stated = |code: &str| {
      let mut names: Vec<String> = formats_stated(&unspaced(code), original)
        .into_iter()
        .map(|name| name.to_string())
        .collect();
      names.sort();
      names
    };
    for (own, names) in [
      ("", vec![]),
      (
        r"\@ifxundefined\x{\bibpunct{\unskip}{}{,}{s}{}{,}}{}",
        vec!["\\bibpunct"],
      ),
      (r"\bibpunct[; ]{[}{]}{,}{n}{}{,}", vec!["\\bibpunct"]),
      (r"\setcitestyle{round}\citestyle{aa}", vec![
        "\\citestyle",
        "\\setcitestyle",
      ]),
      (r"\def\p@section {\S\{}\let\x\thepage", vec!["\\p@section"]),
      (r"\renewcommand{\thepage}{\roman{page}}", vec!["\\thepage"]),
      // (no number of a counter's, a form of the original's, a name that only stands there)
      (r"\def\thenosuch{1}", vec![]),
      (r"\ifx\thesection\thepage\bibpunct\fi", vec![]),
    ] {
      assert_eq!(stated(&format!("{original}{own}")), names, "{own}");
    }
    let edited = original.replace("Roman", "Alph").replace("{n}", "{s}");
    assert_eq!(stated(&edited), ["\\bibpunct", "\\thesection"]);
  }

  /// The files a header says it is (docstrip.tex:768, 774): its first comment lines, quoted where "file" is left out.
  #[test]
  fn a_header_names_the_file_it_is() {
    let long = format!("{}%% This is `cim.cls'\n", "%% A line\n".repeat(400));
    for (header, ext, names) in [
      ("%% This is `cim.cls'\n", "cls", vec!["cim"]),
      ("% This is file `cim.cls', generated\n", "cls", vec!["cim"]),
      ("%% This is file cim.cls\n", "cls", vec!["cim"]),
      ("%%This is 'cim.sty'\n", "sty", vec!["cim"]),
      ("%% This is file `cim.tex',\n", "tex", vec!["cim"]),
      ("%% Old\r\n%% This is `cim.cls'\r\n\\x\r\n", "cls", vec![
        "cim",
      ]),
      ("%% Old\r%% This is `cim.cls'\r\\x\r", "cls", vec!["cim"]),
      (
        "\\NeedsTeXFormat{LaTeX2e}\n\n%% This is `cim.cls'\n",
        "cls",
        vec!["cim"],
      ),
      (
        "%% This is file `a.cls',\n%%\n%% This is file `b.cls',\n",
        "cls",
        vec!["a", "b"],
      ),
      ("%% cim.dtx  (with options: `class')\n", "cls", vec!["cim"]),
      ("%% cim.dtx  (with options: `package')\n", "sty", vec![]),
      (long.as_str(), "cls", vec!["cim"]),
      ("%% This is file `cim.sty',\n", "cls", vec![]),
      ("%% This is cim.cls\n", "cls", vec![]),
      ("%% This is a modification of `cim.cls'\n", "cls", vec![]),
      ("%% This is not `cim.cls'\n", "cls", vec![]),
      ("%% based on `cim.cls'\n", "cls", vec![]),
      ("%% My class\n\\x\n%% This is `cim.cls'\n", "cls", vec![]),
    ] {
      assert_eq!(header_names(header, ext), names, "{header}");
    }
  }

  /// A change after `\%`, or of the `%` that ends a line, is a change of the code; one in a comment or a date is none.
  #[test]
  fn code_is_compared_up_to_its_comments() {
    let code = |text: &str| undated_code(text).0;
    let original =
      "%% A header\n\\ProvidesPackage{a}%\n  [2020/01/01 v1]\n\\def\\unit{\\% pct}% a note\n\\x\n";
    let renamed = "\\ProvidesPackage{b} [1997/01/02]\n\n  \\def\\unit{\\% pct}% another\r\n\\x\n";
    assert_eq!(code(original), "\\def\\unit{\\% pct}%\n\\x");
    assert_eq!(code(renamed), code(original));
    assert_ne!(code(&original.replace("pct", "per cent")), code(original));
    assert_ne!(code(&original.replace("% a note", "")), code(original));
  }
}
