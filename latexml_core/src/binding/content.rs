use std::{borrow::Cow, collections::VecDeque, path::Path, rc::Rc, sync::LazyLock};

use regex::Regex;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

// use crate::util::pathname::PathnameFindOptions;
use crate::Digested;
use crate::{
  binding::{
    def::dialect::{def_macro, is_defined},
    file_substitution, load_once,
  },
  common::{
    BindingSource, arena,
    arena::SymStr,
    error::{emit_error, *},
    font::{self, Font, Fontmap},
    model,
  },
  definition::{
    Definition, ExpansionBody,
    argument::ArgWrap,
    expandable::ExpandableOptions,
    native::{expand_native_once, expand_once_before},
  },
  document::{
    resource::*,
    tag::{TagOptionName, TagOptions},
  },
  gullet,
  gullet::do_expand,
  mouth::{Mouth, MouthOptions},
  parameter::{Parameter, Parameters},
  pin,
  state::{let_i, *},
  stomach::*,
  token::*,
  tokens::{TeXString, Tokens},
  util::pathname::{self, PathnameFindOptions},
};

/// Maximum nesting depth for package/class loading to prevent infinite recursion.
/// Perl LaTeXML has no explicit limit but rarely exceeds 20 levels in practice.
const MAX_INPUT_DEPTH: usize = 500;

thread_local! {
  /// Current nesting depth of input_definitions calls.
  static INPUT_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
  /// Classes a binding read raw itself (`InputDefinitions!(noltxml)` of a `.cls`, without the class-load options
  /// handling) that no class load has yet given to K11: the enclosing class load claims them at its end
  /// (`input_definitions_impl`). A Rust local count, so nested loads pair by the call stack.
  static UNCLAIMED_RAW_CLASS_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
  /// The stand-in bindings loading now, innermost last (`StandInBindingName`; a renamed elsarticle.cls copy's natbib
  /// load, 1811.10063).
  static STAND_IN_BINDINGS: std::cell::RefCell<Vec<String>> =
    const { std::cell::RefCell::new(Vec::new()) };
  /// The standard-class derivatives read now, innermost last, each with the names its standard class's binding
  /// assigned in its own load ([`reading_standard_class_derivative`], [`standard_class_binding_assigned`]; aip-cp.cls,
  /// 1506.04050).
  static STANDARD_CLASS_DERIVATIVE: std::cell::RefCell<Vec<HashSet<SymStr>>> =
    const { std::cell::RefCell::new(Vec::new()) };
  /// Current nesting depth of [`load_class`] calls: above 0, a class is loading,
  /// and a class it loads is nested.
  static CLASS_LOAD_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
  /// Stack of each active input_definitions frame's `grandparent_in_expl3` flag.
  /// A native binding that force-raw-loads its own `\ProvidesExplPackage` .sty via
  /// `InputDefinitions!(noltxml => true)` (e.g. derivative_sty.rs, #630) re-enters
  /// input_definitions AFTER the outer `\@pushfilename` already ran `\ExplSyntaxOff`
  /// (`_` -> SUB). A fresh snapshot then reads false, so the exit cleanup over-fires
  /// `\ExplSyntaxOff` and corrupts `\l__expl_status_stack_tl`. The inner frame
  /// inherits the outer's flag instead. Witness arXiv:2605.21946 (pomegranate.sty
  /// -> `\RequirePackage{derivative}`).
  static INPUT_DEF_EXPL3: std::cell::RefCell<Vec<bool>> =
    const { std::cell::RefCell::new(Vec::new()) };
}

/// a configuration for loading LaTeX definition files (such as .sty, .cls, and their bindings)
pub struct InputDefinitionOptions {
  /// an optional extension (such as "sty")
  pub extension:        Option<Cow<'static, str>>,
  /// package options to pass into the loaded library, appended to `\opt@<name>.<ext>` (`pass_options`). A binding that
  /// reads its own raw file passes none: the `\usepackage` that loaded the binding recorded them already, and passing
  /// them again runs every option twice (`\opt@<name>.<ext>` read `noautomatic,noautomatic`).
  pub options:          Vec<String>,
  /// Tokens to process after the definition is loaded
  pub after:            Tokens,
  /// flag to forbid raw TeX sources
  pub notex:            bool,
  /// flag to forbid errors ?
  pub noerror:          bool,
  /// flag to forbid binding dispatch
  pub noltxml:          bool,
  /// collection of (package) options to process when loading the dependency
  pub withoptions:      Option<Vec<String>>,
  /// flag to handle options, or ignore them
  pub handleoptions:    bool,
  /// flag to process in .cls mode (default: false)
  pub as_class:         bool,
  /// flag to indicate reading the file raw in Gullet
  pub raw:              bool,
  /// flag to allow reloading a previously loaded definitions file
  pub reloadable:       bool,
  /// `\input` of a raw file already read while reading definitions: TeX
  /// reads it again. Forbids binding dispatch like `noltxml`, without the
  /// `\@currname` directory resolution `noltxml` also implies (see `input`).
  pub reread:           bool,
  /// flag: set @ catcode to LETTER during loading (default true).
  /// Set to false for packages like xy.tex that need @ to stay as OTHER.
  pub at_letter:        bool,
  /// When set, raw-file lookup is restricted to the user-supplied
  /// SEARCHPATHS (SOURCEDIRECTORY + graphicspaths), skipping the
  /// kpsewhich fallback into system texmf. Matches Perl Package.pm's
  /// `searchpaths_only => 1` — enabled by the `localrawstyles` option
  /// to latexml.sty. Perl ref: Package.pm L2135, L2674.
  pub searchpaths_only: bool,
  /// A class loaded while another class loads (`\LoadClass`): its options are
  /// its own (`\opt@<name>.cls`), never the global options. latex.ltx sets
  /// `\@classoptionslist` only at the first class load, `\documentclass`
  /// (latex.ltx:18716-18718; KPE #304).
  pub nested_class:     bool,
  /// The binding's own raw file is a module the LaTeX format holds: while the format holds it, the read takes the TeX
  /// tree's file, not a paper's copy (`format_module_path`).
  pub format_module:    Option<FormatModule>,
  /// What the shipped file behind this request is, where the caller has worked it out already (`load_class`).
  pub shipped_route:    Option<ShippedRoute>,
}

/// A module the LaTeX format holds (OXIDIZED_DESIGN_DIVERGENCES #1142): `marker` is a control sequence the format
/// defines while it does (`\bbl@version` from babel's hyphen.cfg, `\c__kernel_expl_date_tl` from expl3-code.tex),
/// `tree_dir` the module's directory in the TeX tree (`babel`, `l3kernel`), which finds the tree's file past a copy in
/// the current directory (kpathsea's `.` comes first).
#[derive(Clone, Copy, Debug)]
pub struct FormatModule {
  /// The control sequence the format's dump defines for the module.
  pub marker:   &'static str,
  /// The module's directory under the tree's `tex/` (kpathsea matches it as a path suffix).
  pub tree_dir: &'static str,
}
impl Default for InputDefinitionOptions {
  fn default() -> Self {
    InputDefinitionOptions {
      extension:        None,
      options:          Vec::new(),
      after:            Tokens!(),
      notex:            false,
      noerror:          false,
      noltxml:          false,
      raw:              false,
      reloadable:       false,
      reread:           false,
      withoptions:      None,
      handleoptions:    false,
      as_class:         false,
      at_letter:        true,
      searchpaths_only: false,
      nested_class:     false,
      format_module:    None,
      shipped_route:    None,
    }
  }
}

/// PLANS P16 xii: fire the kernel's generic package/class load hooks around a
/// load that bypasses `\@onefilewithoptions` (a binding or a raw read).
/// latex.ltx:18843-18850 runs `\UseHook{package/before}` +
/// `\UseOneTimeHook{package/<name>/before}` (or `class/…`) before the file
/// and :18867-18875 `\UseOneTimeHook{package/<name>/after}` +
/// `\UseHook{package/after}` after its `-h@@k`; `\InputIfFileExists`'
/// `\@input@file@exists@with@hooks` adds `file/<name>.<ext>/before|after`
/// and `file/before|after`, plain `\UseHook`s whose `after` pair runs ahead of
/// the `-h@@k` (`when` = `file/after`). Perl fires none of them (Package.pm L2620-2655),
/// so `\AddToHook{class/scrbook/after}{…}` (tudapub.cls hooking scrbook's
/// `\addchap`, DEMO-TUDaPhD) never ran. Only when lthooks is loaded
/// (`\UseHook` defined) and only for package/class loads. Guard:
/// `perfect_kernel_batch54::package_after_hook_fires_for_a_binding_load`.
///
/// The load is bracketed, as in `\@onefilewithoptions` (latex.ltx:18772/18789)
/// and `\InputIfFileExists` (:19649/19655), by ltfilehook's file-name stack
/// (`push_load_file_stack` before, `…@pop@@` after the hooks), which packages
/// read to learn which files are open: scrlfile-hook.sty:146-158 seeds its own
/// stack from it and pops once per `file/after`, so with the kernel stack left
/// empty every file already open when it loaded underflowed ("More file names
/// popped from stack than put to", 983 corpus manuals, 5 per nomencl load).
/// Guard: `perfect_kernel_batch56::file_hooks_keep_the_file_name_stack`.
fn use_load_hooks(name: &str, as_type: &str, when: &str) -> Result<()> {
  if !load_hooks_active(name)? {
    return Ok(());
  }
  let kind = if as_type == "cls" { "class" } else { "package" };
  // The file hooks are plain `\UseHook`s (latex.ltx:19668-19673), the package/class ones one-time (:18843-18848)
  let code = match when {
    "before" => vec![
      use_hook(&s!("{kind}/before"), false),
      use_hook(&s!("{kind}/{name}/before"), true),
      use_hook("file/before", false),
      use_hook(&s!("file/{name}.{as_type}/before"), false),
    ],
    // `\InputIfFileExists`' end, ahead of the load's `-h@@k` (:18865)
    "file/after" => vec![
      use_hook(&s!("file/{name}.{as_type}/after"), false),
      use_hook("file/after", false),
    ],
    _ => vec![
      use_hook(&s!("{kind}/{name}/after"), true),
      use_hook(&s!("{kind}/after"), false),
    ],
  }
  .concat();
  digest(crate::mouth::tokenize_internal(TeXString::assembled(code)))?;
  Ok(())
}

/// `\UseHook{hook}` (`once`: `\UseOneTimeHook`) as `\lx@usehook` reads it where it runs (sect11.rs,
/// `hook_use_tokens`): an empty hook passes without the 1-3M instructions lthooks' preamble mode costs a use (QAB1b).
fn use_hook(hook: &str, once: bool) -> String {
  let fast = crate::binding::def::dialect::is_defined_token(&T_CS!("\\lx@usehook"));
  match (fast, once) {
    (true, false) => s!("\\lx@usehook{{{hook}}}"),
    (true, true) => s!("\\lx@useonetimehook{{{hook}}}"),
    (false, false) => s!("\\UseHook{{{hook}}}"),
    (false, true) => s!("\\UseOneTimeHook{{{hook}}}"),
  }
}

/// Push the load onto ltfilehook's file-name stack, outermost as in latex.ltx
/// (before the `before` hooks); true when pushed. The caller pops exactly when
/// this pushed, whether or not the file was found: the decision is taken once,
/// before the load, since the load itself can define the kernel (the
/// `latexml.sty` preload brings in LaTeX.pool).
fn push_load_file_stack(name: &str) -> Result<bool> {
  let active = load_hooks_active(name)?
    && lookup_definition(&T_CS!("\\@expl@@@filehook@file@push@@"))?.is_some();
  if active {
    digest(T_CS!("\\@expl@@@filehook@file@push@@"))?;
  }
  Ok(active)
}

/// Whether `use_load_hooks` runs for this load: lthooks is loaded, and the
/// name is a file name.
fn load_hooks_active(name: &str) -> Result<bool> {
  if lookup_definition(&T_CS!("\\UseHook"))?.is_none() {
    return Ok(false);
  }
  // latex.ltx:18766-18827 runs no hooks for a file that does not exist
  // (`\@missing@onefilewithoptions`); a request whose name is a control
  // sequence (frankenstein lips/slemph/blkcntrl/achicago `\usepackage{…}`
  // reached with `\aftergroup` as the name — already a `missing_file`
  // error) would otherwise put that CS inside every `\csname __hook…` label,
  // 12 more errors per document.
  Ok(!name.contains('\\'))
}

/// TODO: Flesh out with the full infrastructure, incremental functionality for now.
pub fn input_definitions(raw_file: &str, options: InputDefinitionOptions) -> Result<()> {
  // K1 provenance: what this load defines is a pool (`.pool`), a raw format
  // file, or a raw file the document loaded. A compiled binding found by the
  // dispatch below narrows its own code to `Binding` (latexml_package /
  // latexml_contrib `dispatch`), and its `InputDefinitions!(noltxml)` re-enters
  // here as `File` for the real package's definitions. A file a fallback class requires while it guesses (OmniBus's
  // `inst_support`, `aas_macros`) is part of that guess: it stays `Fallback`, so the document's own `\newcommand` of
  // one of its names wins as it does over the class's (2603.21740 `\newcommand{\inst}{\mathcal I}`; OXIDIZED_DESIGN
  // #408).
  use crate::definition::origin::{DefinitionOrigin, OriginGuard, current_origin};
  let requested_by_fallback = current_origin() == DefinitionOrigin::Fallback;
  // (and a file a borrowed binding requires is borrowed with it: amsthm's amsgen, `require_package_borrowed`)
  let requested_by_borrow = current_origin() == DefinitionOrigin::Borrowed;
  // (a compiled binding's own code requests it — its `RequirePackage!`: `<file>:requested_by_binding`, which a repeat
  // load's options read, `apply_new_options_on_reload`)
  let requested_by_binding = current_origin() == DefinitionOrigin::Binding;
  // (a raw file's own request — a copy's `\RequirePackage{natbib}`, neurips_2024.sty:71: the load TeX sees, which a
  // binding's early load of the package only anticipated; `apply_new_options_on_reload`)
  let requested_by_file = current_origin() == DefinitionOrigin::File;
  super::additions::note_read_for_class(&match options.extension.as_deref() {
    Some(ext) if !ext.is_empty() => s!("{}.{ext}", raw_file.trim()),
    _ => raw_file.trim().to_string(),
  });
  // (or the document's world, a raw file's or the document's own, made after the preloads)
  let requested_by_documents_world =
    !current_origin().is_latexml_owned() && !lookup_bool("InitialPreloads");
  // (a stand-in's copy's own request, read before its provides-mode is suspended for the load below — by the stand-in
  // binding it is read after: `apply_repeat_options`; an elsarticle.cls copy's `\RequirePackage[square,…]{natbib}`,
  // 1811.10063)
  let requested_by_copy = copy_provides_binding();
  let base = raw_file
    .trim()
    .rsplit(['/', '\\'])
    .next()
    .unwrap_or("")
    .to_string();
  let origin = if options.extension.as_deref() == Some("pool") || base.ends_with(".pool") {
    DefinitionOrigin::Pool
  } else if requested_by_fallback {
    DefinitionOrigin::Fallback
  } else if requested_by_borrow {
    DefinitionOrigin::Borrowed
  } else if matches!(
    base.as_str(),
    "latex.ltx" | "plain.tex" | "expl3-code.tex" | "latex" | "plain" | "expl3-code"
  ) {
    DefinitionOrigin::Format
  } else {
    DefinitionOrigin::File
  };
  let _origin = OriginGuard::new(origin);
  // A class load is a frame whose definitions are the class's (`state::ClassLoadFrame`); one a stand-in's copy requests
  // — its `\LoadClass`, or a class loaded while that is open — is a base class of the copy, whose names the real class
  // has (the reviewer's probes newcmd_base, nc_chain).
  let class = options.extension.as_deref() == Some("cls") || raw_file.ends_with(".cls");
  let _class_frame = (class && options.handleoptions).then(|| {
    let copy = crate::definition::origin::copy_provides();
    ClassLoadFrame::enter(
      raw_file,
      if copy != 0 {
        Some(copy)
      } else {
        open_copy_class_load()
      },
    )
  });
  // A package or class a stand-in's copy loads (`\RequirePackage`, `\usepackage`, `\LoadClass`) is a real load, read
  // whole as TeX reads it: the copy's provides-mode is suspended for it (`read_stand_in_copy`). A file the copy pulls
  // in by `\input` (`\@input`, `\InputIfFileExists`: the `.clo`/`.cfg` it ships) is part of the copy and follows its
  // rule (main-session ruling 2026-10-18): svepj.clo:280-284's `\AtEndOfClass{\let\maketitle=\epj@maketitle}` and
  // svepjc3.clo:57/:71's `\def\maketitle`, read through svjour.cls:86's `\InputIfFileExists{sv\CurrentOption.clo}`,
  // replaced the binding's `\maketitle`, the affiliations lost to "Address(es) of author(s) should be given" (0901.1015,
  // 1012.5412, 1111.3868, 1512.01957, 2411.18962, 2107.02119). (a binding the `\input` reaches is a load of its own:
  // the binding branch of `input_definitions_impl`)
  let _suspended = (crate::definition::origin::copy_provides() != 0 && options.handleoptions)
    .then(|| crate::definition::origin::CopyProvidesGuard::new(0));
  // A file a stand-in binding loads is not part of the binding's command set (`StandInLoadGuard::suspend`); a
  // stand-in it loads records its own (`input_definitions_impl`).
  // (a class it loads is its base class, whose text defaults are not its own: `StandInLoadGuard::suspend_for`)
  let _nested = crate::definition::origin::stand_in_loading()
    .then(|| crate::definition::origin::StandInLoadGuard::suspend_for(class));
  // A load TeX does not make there leaves `\CurrentOption` as it was: one in an option's code, which LaTeX refuses
  // (latex.ltx:18931 `\@badrequireerror`), and one in a language file's binding, which reads its language from it
  // (french_ldf.rs loads xspace, then `\ldf@finish\CurrentOption`).
  let in_a_package =
    || binding_request().is_some_and(|file| file.ends_with(".sty") || file.ends_with(".cls"));
  let gives_the_option_back = options.handleoptions
    && (RUNNING_OPTION.get()
      || (!requested_by_documents_world && !options.noltxml && !in_a_package()));
  let load = || {
    input_definitions_impl(
      raw_file,
      options,
      requested_by_binding,
      requested_by_file,
      requested_by_documents_world,
      requested_by_copy,
    )
  };
  if gives_the_option_back {
    let option = T_CS!("\\CurrentOption");
    with_let(&option, &option, || with_option_code(false, load))
  } else {
    load()
  }
}

/// Is the file now being read one the author shipped: under the document's own source directory
/// (`SOURCEDIRECTORY`), not the TeX Live tree? K22's ownership rule — the author's files outrank our guesses — reads
/// it for a fallback meaning (`is_definable_latex`): a `\newcommand` in the paper's own `.sty` replaces a binding's
/// guess as the document's does (0901.4335's `mn2e_journal_style.sty` `\newcommand{\araa}{ARAA}`).
pub fn reading_author_file() -> bool {
  let dir = lookup_string("SOURCEDIRECTORY");
  if dir.is_empty() {
    return false;
  }
  let source = arena::to_string(gullet::get_locator().get_source());
  if source.is_empty() {
    return false;
  }
  let canonical = |p: &str| std::fs::canonicalize(p).unwrap_or_else(|_| Path::new(p).to_path_buf());
  canonical(&source).starts_with(canonical(&dir))
}

/// May no raw file of this type be read here (`--noincludestyles`, `[norawclasses]latexml.sty`)?
fn raw_reads_are_off(as_type: &str) -> bool {
  !lookup_bool(if as_type == "cls" {
    "INCLUDE_CLASSES"
  } else {
    "INCLUDE_STYLES"
  })
}

fn input_definitions_impl(
  raw_file: &str,
  mut options: InputDefinitionOptions,
  requested_by_binding: bool,
  requested_by_file: bool,
  requested_by_documents_world: bool,
  requested_by_copy: String,
) -> Result<()> {
  let trimmed = raw_file.trim();
  // A compiled binding keyed by BASENAME raw-loads its own name (`noltxml`), but
  // the dispatch dropped any directory the user wrote — so `\usepackage{DIR/pkg}`
  // would raw-load a bare `pkg.sty` and miss the author's bundled `DIR/pkg.sty`.
  // `\@currname` still holds the full request (`DIR/pkg`) from the OUTER load
  // (set at `before_input_handle_options`, later than here), so load the file the
  // user actually asked for — exactly as Perl does (it has no such binding and
  // raw-loads the dir-prefixed path directly, 0 errors; witness 2510.09534,
  // `\usepackage[preprint]{AISTATS/aistats2026}`). Scoped to `noltxml` + a bare
  // basename that matches `\@currname`'s basename, so an unrelated `\input` in the
  // package is NOT auto-resolved in the subdir (stock LaTeX does not do that —
  // that is what the `import` package is for). This replaces the former
  // SearchPathGuard, which injected the subdir into SEARCHPATHS instead.
  let currname_request: Option<String> = if options.noltxml && !trimmed.contains(['/', '\\']) {
    do_expand(T_CS!("\\@currname"))
      .ok()
      .map(|toks| toks.to_string())
      .filter(|currname| {
        currname
          .rsplit_once(['/', '\\'])
          .is_some_and(|(dir, base)| base == trimmed && !dir.is_empty())
      })
  } else {
    None
  };
  // (a request for the file a shipped copy is read in place of, made while it is read, reads the real file raw:
  // [`SubstitutedRead`])
  let real_file = options
    .extension
    .as_deref()
    .is_some_and(|ext| !options.reread && substituting_for(&s!("{}.{ext}", file_stem(trimmed))));
  if real_file && !options.noltxml {
    Info!(
      "provide",
      trimmed,
      s!(
        "{trimmed} is requested while a copy is read in its place: its own file is read, not its binding"
      )
    );
    options.noltxml = true;
  }
  // (and a binding a shipped copy's declaration routed its request to reads that copy as its own file:
  // [`routed_copy_request`])
  let routed_copy = (options.noltxml && requested_by_binding && !options.reread && !real_file)
    .then(|| routed_copy_request(trimmed, options.extension.as_deref()))
    .flatten()
    .or_else(|| {
      (requested_by_binding && !options.reread && !real_file)
        .then_some(options.extension.as_deref())
        .flatten()
        .filter(|ext| *ext == "sty")
        .and_then(|_| super::own_file::renamed_companion(trimmed))
    });
  // (a module the format holds reads the tree's file, whichever copy the request found: [`format_module_path`])
  let format_module = options.format_module.filter(format_holds).map(|module| {
    (
      module,
      s!(
        "{}.{}",
        file_stem(trimmed),
        options.extension.as_deref().unwrap_or_default()
      ),
    )
  });
  let _substituted = routed_copy.as_ref().map(|_| {
    let ext = options.extension.as_deref().unwrap_or_default();
    SubstitutedRead::enter(s!("{}.{ext}", file_stem(trimmed)))
  });
  let name = load_once::plain_path(
    routed_copy
      .as_deref()
      .or(currname_request.as_deref())
      .unwrap_or(trimmed),
  );
  let name: &str = &name;
  // A re-read (`input`) is raw-only, but not a binding loading its own name.
  if options.reread {
    options.noltxml = true;
  }

  // Guard: prevent infinite recursion from circular or runaway package loading.
  // When a binding is missing, raw TeX loading can trigger macro loops.
  let depth = INPUT_DEPTH.with(|d| {
    let current = d.get();
    d.set(current + 1);
    current + 1
  });
  if depth > MAX_INPUT_DEPTH {
    INPUT_DEPTH.with(|d| d.set(d.get() - 1));
    Fatal!(
      Stomach,
      Recursion,
      s!(
        "Package loading depth exceeded {} (loading '{}').\
        This usually means a missing binding causes infinite recursion.",
        MAX_INPUT_DEPTH,
        name
      )
    );
  }

  // Ensure depth cleanup on all exit paths via a guard
  struct InputDepthGuard;
  impl Drop for InputDepthGuard {
    fn drop(&mut self) { INPUT_DEPTH.with(|d| d.set(d.get() - 1)); }
  }
  let _guard = InputDepthGuard;

  // (A directory-prefixed package name — `\usepackage{DIR/pkg}` — that dispatches
  // to a basename-keyed binding is resolved above by rewriting `name` to the
  // `\@currname` request, so the binding's own raw-load targets `DIR/pkg`
  // directly, as Perl does. No SEARCHPATHS injection is needed.)

  // Note: we always need a gullet to expand, and we sometimes need a stomach to load_definitions...
  // so let's make stomach a mandatory option.
  //
  // Snapshot \@currname/\@currext only when handleoptions=true. Perl
  // Package.pm:2549-2550 does the same — both prevname and prevext are
  // gated on options{handleoptions}. The handleoptions=false branch
  // does NOT mutate \@currname/\@currext (mirrors plain LaTeX `\input`
  // semantics; Perl L2580 likewise only mutates them inside its
  // handleoptions=true branch).
  let prevname = if options.handleoptions && lookup_definition(&T_CS!("\\@currname"))?.is_some() {
    do_expand(T_CS!("\\@currname"))?.to_string()
  } else {
    String::new()
  };
  let prevext = if options.handleoptions && lookup_definition(&T_CS!("\\@currext"))?.is_some() {
    do_expand(T_CS!("\\@currext"))?.to_string()
  } else {
    String::new()
  };
  // This file will be treated somewhat as if it were a class
  // IF as_class is true
  // OR if it is loaded by such a class, and has withoptions true!!! (yikes)
  if options.handleoptions && options.withoptions.is_some() {
    with_vecdeque("@masquerading@as@class", |vdq_opt| {
      if let Some(vdq) = vdq_opt
        && vdq.iter().any(|x| {
          if let Stored::String(v) = x {
            arena::with(*v, |str| str == prevname)
          } else {
            false
          }
        })
      {
        options.as_class = true;
      }
    });
  }
  if options.noltxml {
    options.raw = true; // so it will be read as raw by Gullet.
  }
  let as_type = if options.as_class {
    Cow::Borrowed("cls")
  } else {
    options
      .extension
      .as_ref()
      .cloned()
      .unwrap_or(Cow::Borrowed(""))
  };

  // If loading the document class, record its options as the global ones
  // (Perl Package.pm:2578-2581). latex.ltx sets `\@classoptionslist` and
  // `\@raw@classoptionslist` only while `\@classoptionslist` is `\relax`
  // (latex.ltx:18716-18718): at the first class load, `\documentclass`. A class
  // that class loads keeps its options to itself (`\opt@<name>.cls`).
  //
  // DIVERGENCE from Perl (#334, KPE #304): Rust models "first" as the
  // outermost `load_class` (`nested_class`). Perl pushes every cls load's
  // options, so a class's `\LoadClass[fleqn]{article}` handed amsmath a global
  // `fleqn` and replaced `\@classoptionslist` (webofc 2605.12407, USG
  // 2605.00042; pdflatex centres their equations and keeps the document's
  // list). A binding's base class (amsart → ams_core, loaded with no options)
  // is nested as well, so it cannot empty the list either: babel reads a
  // global language from it (`\bbl@foreach`, babel.sty L4270; witness
  // 1911.07001, `[oneside,french,titlepage]{amsart}` + bare
  // `\usepackage{babel}` → french.ldf must load).
  //
  // DIVERGENCE retained from Perl: still define `\@classoptionslist` as EMPTY
  // for an option-less document class so babel's
  // `\csname\ds@\@classoptionslist\endcsname` doesn't run away (the kernel
  // default `\let\@classoptionslist\relax`; witness 2504.00009). The "no class
  // options recorded yet" gate keeps a later outermost load without options
  // (an unbound class's alternate, a class after a `--preload`ed one) from
  // emptying a populated list.
  if as_type == "cls" && !options.nested_class {
    // (stored space-zapped, latex.ltx:18717 `\protected@xdef\@classoptionslist{\zap@space#2 \@empty}`; the raw list
    // is `\@raw@classoptionslist`, below)
    let zapped: Vec<String> = options.options.iter().map(|opt| option_key(opt)).collect();
    for opt in &zapped {
      push_value("class_options", arena::pin(opt))?;
    }
    let class_opts_str = zapped.join(",");
    let have_recorded_opts = lookup_vecdeque("class_options")
      .map(|v| !v.is_empty())
      .unwrap_or(false);
    // Both lists are STRING-tokenized with standard catcodes (letters 11),
    // as Perl's `DefMacroI('\@classoptionslist', undef, join(',', …))`
    // (Package.pm L2564 → TokenizeInternal) and as `\documentclass`'s real
    // argument read. `Explode!` (every char OTHER) broke every `\ifx` value
    // match downstream: tudapub.cls L173/L358 forwards an unknown class
    // option (`parskip=half-`) verbatim to `\KOMAoption`, and scrbase.sty
    // L2354 `\FamilySetNumerical` `\ifx`-compares it against the literal
    // `half-` from scrbook.cls L825 → "unknown value" (witness
    // DEMO-TUDaPhD/TUDaThesis; guard
    // `perfect_kernel_batch53::classoptionslist_has_letter_catcodes`).
    if !class_opts_str.is_empty() || !have_recorded_opts {
      def_macro(
        T_CS!("\\@classoptionslist"),
        None,
        crate::mouth::tokenize_internal(TeXString::assembled(class_opts_str.clone())),
        None,
      )?;
    }
    // OXIDIZED_DESIGN #164 (class half): the kernel ALSO records the raw,
    // unprocessed option text of the DOCUMENT class in
    // `\@raw@classoptionslist` (latex.ltx L18718, guarded to the first
    // `\documentclass` via `\ifx\@classoptionslist\relax`). Modern babel
    // (babel.sty L4199 `\bbl@foreach\@raw@classoptionslist`) reads THAT — not
    // `\@classoptionslist` — to pick up global language options, so without
    // it `\documentclass[french]{article}` + `\usepackage{babel}` loads
    // nil.ldf and every French shorthand (`\og`/`\fg`) is undefined (TL doc
    // corpus: 4+ French bundles; Perl 0.8.8 records it nowhere either).
    // (`class_options` was pushed just above, so `have_recorded_opts` cannot
    // gate this — use a dedicated once-flag for the kernel's
    // first-`\documentclass`-only semantics.)
    if options.handleoptions && !lookup_bool("@raw@classoptionslist_recorded") {
      assign_value("@raw@classoptionslist_recorded", true, Some(Scope::Global));
      def_macro(
        T_CS!("\\@raw@classoptionslist"),
        None,
        crate::mouth::tokenize_internal(TeXString::assembled(options.options.join(","))),
        Some(ExpandableOptions {
          scope: Some(Scope::Global),
          ..ExpandableOptions::default()
        }),
      )?;
    }
  }

  // Compute the exact name based on the type
  let filename = match &options.extension {
    None => name.to_string(),
    Some(ext) => s!("{}.{}", name, ext),
  };
  // Store the document class filename for xkeyval's isInClassFile check
  if as_type == "cls" && options.handleoptions {
    assign_value(
      "document_class_filename",
      filename.clone(),
      Some(Scope::Global),
    );
  }
  // (the options as LaTeX stores and compares them, space-zapped: `option_key`)
  let current_options = options
    .options
    .iter()
    .map(|opt| option_key(opt))
    .collect::<Vec<_>>()
    .join(",");
  let mut clash_logged = false;
  if !current_options.is_empty()
    && !lookup_bool(&s!("{filename}_unmarks_itself"))
    && let Some(Stored::String(prevoptions)) = lookup_value(&s!("{filename}_loaded_with_options"))
    && arena::with(prevoptions, |prev_str| current_options != prev_str)
  {
    clash_logged = true;
    let message = s!(
      "Option clash for file {} with options {:?}, previously loaded with {:?}",
      filename,
      current_options,
      arena::to_string(prevoptions)
    );
    Info!("unexpected", "options", message);
  }

  // TODO: This needs reorganization, bindings are not found as "files" in rust,
  // we need to have a registry (we don't yet)

  // Perl: early-stop if already loaded (checks request_loaded, name_loaded, etc.)
  // This prevents double-loading and breaks circular loading chains.
  // IMPORTANT: check BEFORE printing "Loading..." message to avoid spurious output.
  //
  // Per OXIDIZED_DESIGN #23: gate on the flag matching the load path
  // we'll actually take. CRITICAL invariant: a binding `<file>.rs` is
  // allowed to call `InputDefinitions(noltxml=>1)` for its same-named
  // raw .sty/.cls/.def AFTER its own `_loaded` flag was set — the raw
  // load gates on `_raw_loaded`, not `_loaded`. Examples: babel_sty
  // → raw babel.sty; cite_sty → raw cite.sty.
  let opt_noltxml = options.noltxml;
  let opt_notex = options.notex;
  // Rust-only `_load_attempted` flag: set in the miss-handler below to
  // prevent retry loops while keeping `_loaded` reserved for genuine
  // binding success. Without this split the `_loaded`-on-miss hack
  // shadowed `require_package`'s `!_loaded && !_raw_loaded`
  // post-call check, disabling `maybe_require_dependencies` for any
  // package that had no binding (e.g. paper-local `jinstpub.sty`).
  let already_handled = |fkey: &str| -> bool {
    // A file that un-marks itself loaded at its end (fontenc.sty tail:
    // `\global\let\ver@fontenc.sty\relax`, `\let\opt@fontenc.sty\relax`)
    // is loaded afresh by every request, each time with the new options —
    // its binding declares that with `<file>_unmarks_itself` (fontenc_sty.rs).
    if lookup_bool(&s!("{fkey}_unmarks_itself")) {
      return false;
    }
    if opt_noltxml {
      lookup_bool(&s!("{fkey}_raw_loaded"))
    } else if opt_notex {
      lookup_bool(&s!("{fkey}_loaded")) || lookup_bool(&s!("{fkey}_load_attempted"))
    } else {
      lookup_bool(&s!("{fkey}_loaded"))
        || lookup_bool(&s!("{fkey}_raw_loaded"))
        || lookup_bool(&s!("{fkey}_load_attempted"))
    }
  };
  // Modern-kernel repeat-load option semantics (OXIDIZED_DESIGN #43).
  // Classic \DeclareOption packages: after ProcessOptions the `\ds@<opt>`
  // handlers are \relax, so digesting them on a repeat load is a NO-OP —
  // i.e. LaTeX's own clash-and-drop outcome (and Perl's silent skip; the
  // Info above is the shared diagnostic). Packages using the key-value
  // option processor (\ProcessKeyOptions, LaTeX kernel 2022-06+; e.g.
  // xcolor v3.02 whose `table` key loads colortbl) raise NO clash in real
  // LaTeX — the repeat load PROCESSES the new keys. A binding models that
  // by re-asserting a durable `\ds@<opt>` after ProcessOptions! (first
  // adopter: xcolor's `table`; witness 2605.00310 — \usepackage{xcolor}
  // then \usepackage[table]{xcolor} builds cleanly under pdflatex, and a
  // ~483-paper \cellcolor error cluster in sandbox-arxiv-2605). For each
  // option of a repeat load that the first load did not have, digest the
  // surviving handler.
  //
  // A key-value package whose binding names its setter in `<file>_keyval_setter` (hyperref's
  // `\hypersetup`) takes the new options of a repeat load through that setter, as its keys. This is the
  // load a document makes after a class binding has loaded the package where the real class does not:
  // revtex4_support, elsarticle, PoS, jmlr and sagej load hyperref, so the author's
  // `\usepackage[colorlinks]{hyperref}` is the first hyperref load real LaTeX sees, and colorlinks loads
  // color (hyperref.sty:4532-4537). Witnesses 2609.24844, 2609.13110, 1711.02465 (`\textcolor`).
  //
  // (`<file>_first_load_due`, a binding's own: the command that stands while only a part of the package is loaded,
  // caption's after subfig's `caption=false`. The next load is then TeX's first, and its handler runs without options too)
  // (`passed`: what `\PassOptionsToPackage` gave since, where TeX reads it at this request, `passed_options_due`)
  let apply_repeat_options = |fkey: &str, passed: Vec<String>| -> Result<()> {
    let first_load_due = first_load_is_due(fkey);
    if !options.handleoptions
      || (options.options.is_empty() && passed.is_empty() && !first_load_due)
    {
      return Ok(());
    }
    let mut prev: HashSet<String> =
      if let Some(Stored::String(prevoptions)) = lookup_value(&s!("{fkey}_loaded_with_options")) {
        arena::with(prevoptions, |p| p.split(',').map(option_key).collect())
      } else {
        HashSet::default()
      };
    // (and, for the classic clash test, latex.ltx `\@onefilewithoptions@clashchk`, the options passed to it after the
    // load, `pass_options_with_raw`: a key-value package, one with an `\opt@handler@<file>`, takes a repeat's options
    // with no such test, latex.ltx:18752-18762 — `\PassOptionsToPackage{table}{xcolor}` after the load, then
    // `\usepackage[table]{xcolor}`, loads colortbl)
    if lookup_bool(&s!("{fkey}_repeat_clash")) {
      prev.extend(
        lookup_string(&s!("{fkey}_passed_after_load"))
          .split(',')
          .map(option_key)
          .filter(|o| !o.is_empty()),
      );
    }
    // (and the options passed to it, `\opt@<file>`, which LaTeX's clash test reads, latex.ltx `\@if@ptions`:
    // 2110.14346's `\PassOptionsToPackage{numbers, compress}{natbib}` before neurips_2020.sty's load, then
    // `\usepackage[numbers]{natbib}` — no clash in pdflatex)
    if let Ok(Some(defn)) = lookup_definition(&T_CS!(s!("\\opt@{fkey}")))
      && let Some(ExpansionBody::Tokens(body)) = defn.get_expansion()
    {
      prev.extend(
        body
          .to_string()
          .split(',')
          .map(option_key)
          .filter(|o| !o.is_empty()),
      );
    }
    // A repeat load's options are compared and taken space-zapped, as latex.ltx's clash test reads them
    // (`\@if@pti@ns` :18431) and as a first load's `\ProcessOptions` reads `\opt@<file>` (:18517): `margin=1 in` is
    // the `margin=1in` of the first load (geometry loaded twice, 2605.07806).
    // (the passed ones first: latex.ltx:18514 `\@pass@ptions` appends the request's own to them)
    let own_options = options.options.iter().map(|opt| option_key(opt));
    let new_options: Vec<String> = passed.into_iter().chain(own_options).collect();
    if let Some(Stored::String(setter)) = lookup_value(&s!("{fkey}_keyval_setter")) {
      let new_options: Vec<&str> = new_options
        .iter()
        .map(String::as_str)
        .filter(|opt| !opt.is_empty() && !prev.contains(*opt))
        .collect();
      // A package with classic options whose binding opts in (`<file>_repeat_clash`, natbib) takes a repeat load's
      // new options only where TeX would see them: the first load was a compiled binding's own (`<file>:requested_by_
      // binding`; a class binding loading natbib where the real class loads it later with options, jheppub.sty:37's
      // `[numbers,sort&compress]`: 2112.14648, 2607.20603), or the request carries a renamed copy's own options
      // (`<file>:options_of_a_renamed_copy`: NJDnatbib, whose own `\ProcessOptions` runs in TeX; 2506.14995). Otherwise
      // the first load was the document's world's, and LaTeX keeps its options and stops with "Option clash"
      // (latex.ltx `\@onefilewithoptions` → `\@if@ptions`), an Error here as there; the new options are dropped.
      // A class binding that loads the package where the real class does too (jmlr.cls:150, acmart.cls:300,
      // elsarticle.cls:1243, jheppub.sty:37) records its load as the class's own (`<file>:requested_by_binding` false,
      // `record_load_as_the_files_own`: not where the paper ships a copy loading it otherwise);
      // a raw file's own repeat ends the early-load state (`apply_new_options_on_reload` below).
      // A stand-in's copy that loads the package its binding loaded on the copy's behalf (`<file>:loaded_by_stand_in`,
      // the first load made while a stand-in binding loaded) makes the load the binding stands in for: TeX sees the
      // copy's only, so its options apply (a renamed elsarticle.cls copy's `\RequirePackage[square]{natbib}`,
      // 1811.10063).
      let copys_own_load = is_copys_own_load(fkey, &requested_by_copy);
      let clash = !new_options.is_empty()
        && lookup_bool(&s!("{fkey}_repeat_clash"))
        && !lookup_bool(&s!("{fkey}:requested_by_binding"))
        && !lookup_bool(&s!("{fkey}:options_of_a_renamed_copy"))
        && !copys_own_load;
      // A compiled binding's own repeat is no load TeX sees, only the binding's guess at what its file loads: no clash,
      // its options dropped; the file read raw after it decides (cvpr_sty.rs's `[numbers,sort&compress]` after the
      // document's `\usepackage[numbers]{natbib}`, where the paper's cvpr.sty loads no natbib: 2109.08809, 2408.02054).
      if clash && requested_by_binding {
        Info!(
          "unexpected",
          "options",
          s!(
            "Options '{}' of a binding's repeat load of {fkey} dropped: the document loaded it first",
            new_options.join(",")
          )
        );
        return Ok(());
      }
      if clash {
        let package = fkey.rsplit_once('.').map_or(fkey, |(stem, _)| stem);
        Error!(
          "latex",
          "options",
          s!(
            "Option clash for package {package}: options '{}' of a repeat load dropped, as LaTeX keeps the first \
             load's",
            new_options.join(",")
          )
        );
        return Ok(());
      }
      if !new_options.is_empty() || first_load_due {
        let keyvals = new_options.join(",");
        if !keyvals.is_empty() {
          Info!(
            "unexpected",
            "options",
            s!(
              "Applying options '{}' from a repeat load of {}",
              keyvals,
              fkey
            )
          );
        }
        let mut tokens = vec![T_CS!(arena::to_string(setter)), T_BEGIN!()];
        tokens.extend(crate::mouth::tokenize_internal(TeXString::assembled(keyvals)).unlist());
        tokens.push(T_END!());
        digest(Tokens::new(tokens))?;
      }
      return Ok(());
    }
    let mut ignored: Vec<&str> = Vec::new();
    for opt in &new_options {
      let opt = opt.as_str();
      // (an option given twice is handled once, as `\ProcessOptions` runs each declared option once)
      if opt.is_empty() || !prev.insert(opt.to_string()) {
        continue;
      }
      // A binding's handler of its own, for a package whose options are keys that outlive its load (xcolor,
      // `\lx@repeat@xcolor@<opt>`; latexml.sty's tabular-header guess, read per tabular: issue 1393), before the
      // classic `\ds@<opt>`, which `\ProcessOptions` clears and which is any package's name. Handlers that recover a
      // classic option (`<file>_repeat_only_after_unseen_load`, latexml.sty) apply only after a first load TeX never
      // saw, a binding's or a `--preload`'s; after the document's own its options stand (latex.ltx:18594, as Perl).
      let own_handler_applies = !lookup_bool(&s!("{fkey}_repeat_only_after_unseen_load"))
        || lookup_bool(&s!("{fkey}:requested_by_binding"))
        || lookup_bool(&s!("{fkey}:loaded_by_preload"));
      let own_handler = repeat_handler(fkey, opt)?.filter(|_| own_handler_applies);
      let handler = match own_handler {
        Some(handler) => handler,
        None => T_CS!(s!("\\ds@{}", opt)),
      };
      // A handler `\ProcessOptions` consumed (`\relax`, or `\@empty` while it runs; latex.ltx:18568, :18594), or
      // none, applies nothing: the first load's options stand, as in LaTeX and Perl.
      if lookup_definition(&handler)?.is_none()
        || x_equals(&handler, &T_RELAX!())
        || x_equals(&handler, &T_CS!("\\@empty"))
      {
        ignored.push(opt);
        continue;
      }
      Info!(
        "unexpected",
        "options",
        s!("Applying option '{}' from a repeat load of {}", opt, fkey)
      );
      digest(Tokens!(handler))?;
    }
    // An Info of ours for the options a repeat load drops, in Perl's wording; Perl logs it only after a first load with
    // options (Package.pm:2586-2590, :2629), which the Info above already covers.
    if !ignored.is_empty() && !clash_logged {
      Info!(
        "unexpected",
        "options",
        s!(
          "Option clash for file {fkey} with options '{}': the options of its first load are kept",
          ignored.join(",")
        )
      );
    }
    Ok(())
  };
  // A raw file's own repeat of a package whose binding opts in (`<file>_repeat_clash`, natbib) after a compiled
  // binding's early load is the load TeX sees: a stand-in's copy that loads natbib itself (neurips_2024.sty:71
  // `\RequirePackage{natbib}`, icml2024.sty:95; the reviewer's probes neurips_rep, icml_rep). Its options apply as
  // above and join the first load's, and the early-load state ends (`<file>:requested_by_binding` false): a later
  // `\usepackage[numbers]{natbib}` of the document is LaTeX's "Option clash", as pdflatex reports it, while a copy that
  // comments its load out leaves the binding's early load in place (2506.00573, 2506.01987, 2506.08967, 2506.17103,
  // 2506.18071, 2506.22567: the document's options apply).
  let apply_new_options_on_reload = |fkey: &str| -> Result<()> {
    let passed = if options.handleoptions {
      let passed = passed_options_due(fkey, is_copys_own_load(fkey, &requested_by_copy));
      if requested_by_binding {
        note_requesters(fkey);
      }
      passed
    } else {
      Vec::new()
    };
    // (a package only our binding loaded so far, french's xspace: for TeX this request is the load, which empties
    // `\CurrentOption`; once, a later request is a repeat there too)
    let asked = s!("{fkey}:requested_by_document");
    if options.handleoptions
      && requested_by_documents_world
      && (lookup_bool(&s!("{fkey}:requested_by_binding"))
        || lookup_bool(&s!("{fkey}:loaded_by_preload")))
      && !lookup_bool(&asked)
    {
      assign_value(&asked, true, Some(Scope::Global));
      empty_current_option();
    }
    let file_repeat = options.handleoptions
      && requested_by_file
      && lookup_bool(&s!("{fkey}_repeat_clash"))
      && lookup_bool(&s!("{fkey}:requested_by_binding"));
    // (and of a package whose handlers wait for an unseen first load, `apply_repeat_options`, the document world's
    // first repeat after a binding's or a preload's load: the first load TeX sees, whose options later repeats keep)
    let unseen = s!("{fkey}:loaded_by_preload");
    let first_seen_load = options.handleoptions
      && requested_by_documents_world
      && lookup_bool(&s!("{fkey}_repeat_only_after_unseen_load"))
      && (lookup_bool(&s!("{fkey}:requested_by_binding")) || lookup_bool(&unseen));
    apply_repeat_options(fkey, passed)?;
    if first_seen_load {
      assign_value(&unseen, false, Some(Scope::Global));
    }
    if file_repeat || first_seen_load {
      let key = s!("{fkey}_loaded_with_options");
      let mut loaded: Vec<String> = match lookup_value(&key) {
        Some(Stored::String(prev)) => arena::with(prev, |p| {
          p.split(',')
            .map(option_key)
            .filter(|o| !o.is_empty())
            .collect()
        }),
        _ => Vec::new(),
      };
      for opt in options.options.iter().map(|opt| option_key(opt)) {
        if !opt.is_empty() && !loaded.contains(&opt) {
          loaded.push(opt);
        }
      }
      if !loaded.is_empty() {
        assign_value(&key, loaded.join(","), Some(Scope::Global));
      }
      assign_value(
        &s!("{fkey}:requested_by_binding"),
        false,
        Some(Scope::Global),
      );
    }
    Ok(())
  };
  // A file a class binding marked loaded on its class's behalf (`<file>:class_marked`, amsart's amsthm) and the
  // document then unloaded (`\let\ver@<file>\relax`, `state::unmarked_by_document`) loads afresh, as LaTeX's
  // `\@ifl@aded` finds it not loaded; from then on it is the document's load, no longer the class's mark.
  if options.handleoptions && unmarked_by_document(&filename) {
    mark_unloaded(&filename);
    assign_value(&s!("{filename}:class_marked"), false, Some(Scope::Global));
  }
  if !options.reloadable && already_handled(&filename) {
    // A request our records skip leaves the file loaded, as LaTeX's load would: a mark the document took back since
    // (`\let\ver@<file>\relax`) is restored, so `state::file_loaded` answers as the loader did (OD #1015).
    if options.handleoptions && load_recorded(&filename) && !file_loaded(&filename) {
      mark_version(&filename)?;
    }
    apply_new_options_on_reload(&filename)?;
    return Ok(());
  }
  // (loaded as `./macros/gm`, asked for as `macros/gm`)
  if !options.reloadable
    && let Some(spelling) =
      load_once::other_spelling(&filename).filter(|file| already_handled(file))
  {
    apply_new_options_on_reload(&spelling)?;
    return Ok(());
  }
  // Also check without extension (Perl checks name_loaded too)
  if !options.reloadable && name != filename && already_handled(name) {
    apply_new_options_on_reload(&filename)?;
    return Ok(());
  }

  // LaTeX kernel package disablement: \disable@package@load{<name>}{<action>}
  // stores the action in `\@pkg-disable@<name>.<ext>` (latex.ltx:18771, 19829-19837).
  // If defined, execute the action (warning/error) and ignore the load request.
  let disable_cs = T_CS!(s!("\\@pkg-disable@{}", filename));
  let fallback_cs = T_CS!(s!("\\@pkg-disable@{}", name));
  let target = if lookup_definition(&disable_cs)?.is_some() {
    Some(disable_cs)
  } else if lookup_definition(&fallback_cs)?.is_some() {
    Some(fallback_cs)
  } else {
    None
  };
  if let Some(cs) = target {
    digest(Tokens!(cs))?;
    Info!(
      "latex",
      "disable@package",
      s!("Package '{filename}' has been disabled. Load request ignored")
    );
    // latex.ltx:18771 skips the load without setting `\ver@<file>`, so the
    // package stays NOT loaded (`\@ifpackageloaded` false; `\reenable@package@load`
    // + a later request loads it). The hook itself answers every repeat request.
    return Ok(());
  }

  // The per-file load note is emitted ONLY when a load is attempted, so
  // CorTeX's `loaded_file` extraction (which parses the log) counts genuine
  // loads and nothing else — a binding whose load then fails (a `.rhai` with a
  // syntax error) keeps its note, as Perl's `Binding->new` prints before `do`:
  //   * a NATIVE BINDING load announces `(Loading <name>…` around its load
  //     (`_load_binding`; Perl loadLTXML "(Loading <path>…)" analog);
  //   * a RAW .sty/.cls/.def load is announced by its Mouth's
  //     `(Processing definitions <path>…)` (fires only on a real read);
  //   * the early-return paths — already-loaded skip and missing-file — reach
  //     NEITHER, so they emit no note (matching Perl, whose loadLTXML returns
  //     before its note when the binding was already loaded).
  // (Previously a `(Loading …)` banner was emitted unconditionally here,
  // before those early-returns — over-reporting already-loaded/missing files.)

  // Snapshot options.after / options.options BEFORE handleoptions consumes
  // them so the fallback-binding recursive call (Step 3 below) can forward
  // both to the fallback. Without this snapshot, mn1 → mn.cls.ltxml fallback
  // ran with empty options/after and the user's `[epsfig]` was lost (see
  // astro-ph0002213 root cause).
  let original_after = options.after.clone();
  let original_options = options.options.clone();
  // Snapshot the GRANDPARENT's expl3 state BEFORE `\@pushfilename`'s
  // `\ExplSyntaxOff` flips `_` to SUB. The post-load cleanup hook in
  // load_tex_definitions uses this to know whether the calling context
  // was in expl3 mode (so it can skip the `\ExplSyntaxOff` cleanup that
  // would otherwise stick post-`\@popfilename`). Witness cluster:
  // arXiv:2509.05997 / .07893 / .02344, 2510.13206/.13942/.17317
  // (xsavebox + sys_load_backend + l3backend-dvips.def chain — minimal
  // repro: \usepackage{xsavebox}).
  let self_snapshot = lookup_catcode('_') == Some(Catcode::LETTER);
  // Inherit the immediate parent frame's flag only when the parent WAS in expl3 but
  // our own fresh read is false — the double-nested same-file case (an outer
  // `\RequirePackage{X}` whose X-binding force-raw-loads its own expl3 .sty, so this
  // inner call snapshots after the outer `\@pushfilename` already flipped `_` to SUB).
  // Never overrides a correct fresh read, so xsavebox/tcolorbox/lipsum are unaffected.
  let grandparent_in_expl3 = INPUT_DEF_EXPL3
    .with(|s| {
      s.borrow()
        .last()
        .copied()
        .filter(|&parent| parent && !self_snapshot)
    })
    .unwrap_or(self_snapshot);
  INPUT_DEF_EXPL3.with(|s| s.borrow_mut().push(grandparent_in_expl3));
  struct Expl3FrameGuard;
  impl Drop for Expl3FrameGuard {
    fn drop(&mut self) {
      INPUT_DEF_EXPL3.with(|s| {
        s.borrow_mut().pop();
      });
    }
  }
  let _expl3_frame = Expl3FrameGuard;
  // Strict-LaTeX-kernel order (latex.ltx `\@onefilewithoptions`, L15518-L15519):
  //   \@pushfilename                        % capture OLD \@currname / \@currext
  //   \xdef\@currname{ <new name> }         % then update to NEW
  //
  // We previously set \@currname/\@currext to the new file's name BEFORE
  // calling `before_input_handle_options` (which performs the push). That
  // captured the NEW name in the pushed triple, so `\@currnamestack` never
  // held the empty `{}{}{<catcode>}` initial-state triple that
  // expl3-code.tex's `\__file_tmp:w` recursion uses as its termination
  // sentinel. Result: under raw expl3-code.tex load (LATEXML_NODUMP=1),
  // the recursion ate past `\group_end:` into subsequent
  // `\seq_new:N` / `\cs_new:Npn …` lines, producing the cs_end:
  // cascade documented in .investigation/cs_end_bisect_round22/.
  //
  // Now: push first (uses current/OLD \@currname), then update inside
  // before_input_handle_options (line 756-757). For the
  // `handleoptions == false` path no push happens, so set the names
  // directly here.
  // Perl Package.pm:2578 computes `$pushpop` ONCE, before the push, and reuses it
  // for the pop (:2637). A load that itself brings in the LaTeX pool + dump (a
  // `--preload` package, `expl3_sty.rs`'s `LoadPool!("LaTeX")`) pushes with the
  // native `\lx@pushfilename` (no `\@pushfilename` yet) but, re-checked after the
  // load, would pop with the dump's `\@popfilename` → `\__hook_curr_name_pop:` on
  // an empty `\g__hook_name_stack_seq` → "Extra \PopDefaultHookLabel" (counted
  // `\errmessage` since batch 56g). Witness: every `[luatex]` profile run.
  // Guard: `perfect_kernel_batch56::preload_that_pulls_in_the_format_pops_with_the_native_stack`.
  let mut pushpop = false;
  let mut file_stack_pushed = false;
  // A package or class read in the body (Perl's recovery, a binding's load) reads latex.ltx's preamble commands,
  // `\@pushfilename` first; they are `\@notprerr` again after it (latex.ltx:9521).
  let _reopened = options
    .handleoptions
    .then(crate::binding::preamble_commands::ReopenedForLoad::new);
  // (a binding's read of its own raw file, geometry_sty.rs's, is part of the load that called the binding)
  let read_by_its_binding = options.noltxml
    && requested_by_binding
    && binding_request().as_deref() == Some(filename.as_str());
  if options.handleoptions {
    pushpop = before_input_handle_options(&mut options, &prevname, &prevext, name, &as_type)?;
    def_macro(
      T_CS!(s!("\\{}.{}-h@@k", name, as_type)),
      None,
      options.after,
      None,
    )?;
    // `\@raw@opt@<name>.<ext>` (OXIDIZED_DESIGN #164) is written by
    // `pass_options`, which `before_input_handle_options` just called for the
    // explicit `[…]` list, as the kernel's `\load@onefile@withoptions` calls
    // `\@pass@ptions` (latex.ltx:18832).
    file_stack_pushed = push_load_file_stack(name)?;
    use_load_hooks(name, &as_type, "before")?;
  }
  // No `else` branch: Perl Package.pm L2580-2611 only mutates
  // \@currname/\@currext inside the handleoptions=true block. The
  // handleoptions=false path mirrors plain LaTeX `\input`, which leaves
  // them untouched. Mutating them here breaks \@currnamestack
  // discipline: a subsequent inner \RequirePackage's \@pushfilename
  // captures the leaked name instead of the empty initial-state value,
  // and expl3-code.tex's \__file_tmp:w stack walk over-reads.
  // Witnesses: 0805.4519 (inputenc+ansinew), 1705.00041
  // (\usetikzlibrary{calligraphy}+spath3+expl3).

  if !current_options.is_empty() {
    assign_value(
      &s!("{}_loaded_with_options", filename),
      current_options,
      Some(Scope::Global),
    );
  }
  if options.handleoptions && !read_by_its_binding {
    // Who asked for the first load: a compiled binding's own code (its `RequirePackage!`, where the real class may load
    // the package later, or with options, or not at all) or the document's world (a raw file, the document). A repeat
    // load's options read it (`apply_new_options_on_reload`).
    assign_value(
      &s!("{filename}:requested_by_binding"),
      requested_by_binding,
      Some(Scope::Global),
    );
    if requested_by_binding {
      note_requesters(&filename);
    }
    // (and whether a `--preload` made it, before the main source: a load TeX never sees, `apply_repeat_options`)
    assign_value(
      &s!("{filename}:loaded_by_preload"),
      lookup_bool("InitialPreloads"),
      Some(Scope::Global),
    );
    // (and which stand-in binding was loading, the innermost: its copy's own load of the package is that load, and
    // no other copy's, `apply_repeat_options`)
    let stand_in = if crate::definition::origin::stand_in_loading() {
      STAND_IN_BINDINGS.with(|names| names.borrow().last().cloned().unwrap_or_default())
    } else {
      String::new()
    };
    assign_value(
      &s!("{filename}:loaded_by_stand_in"),
      stand_in,
      Some(Scope::Global),
    );
  }

  // Track loaded files in \@filelist BEFORE loading (Perl: Package.pm calls
  // \@addtofilelist before reading the file, so \@filelist is available inside)
  //
  // OXIDIZED_DESIGN #166: latex.ltx's `\string@makeletter` (L1784-1795) stores the name's ASCII letters as LETTER,
  // which hep-font.sty's `\def\hepfont@get@class#1.cls#2\relax` over `\@filelist` needs (the hep-* `expected:\fi` cluster).
  if options.handleoptions && lookup_definition(&T_CS!("\\@addtofilelist"))?.is_some() {
    let name_tokens = ExplodeText!(filename);
    digest(Tokens!(
      T_CS!("\\@addtofilelist"),
      T_BEGIN!(),
      name_tokens,
      T_END!()
    ))?;
  }

  // Skip loading entirely if already loaded (unless reloadable)
  // This prevents double-loading when e.g. smfart calls load_class("amsart")
  // after the binding already set the _loaded flag.
  // Per OXIDIZED_DESIGN #23: gate by the load path's flag — same
  // path-aware logic as the early-skip above. Allows a binding to
  // load its same-named raw counterpart via `noltxml=>1`.
  if !options.reloadable && already_handled(&filename) {
    // Already-loaded early return: emit no load note (nothing was loaded).
    if options.handleoptions {
      pop_load_frame(pushpop, file_stack_pushed, &prevname, &prevext)?;
    }
    return Ok(());
  }

  // Catch Fatal errors during binding loading (e.g., token limit exceeded during
  // expl3 kernel loading). Convert to non-fatal so document processing continues.
  // `Some(source)` = a binding was loaded, carrying its on-disk source path
  // when it is a runtime file binding (`.rhai`) or `None` for a compiled-in one;
  // outer `None` = no binding loaded. The two `_load_binding` attempts (extra
  // slot, then the main resolving chain) short-circuit on the first that loads.
  // K11 (`latexml_engine/src/frontmatter_stores.rs`) tells a binding's own title-page setters from
  // a raw class's stores by what changed during the binding's load (`store_setters`).
  let setters_before = if options.noltxml {
    None
  } else {
    Some(crate::binding::store_setters::snapshot()?)
  };
  // (the classes a binding loaded now reads raw itself, for K11 at this load's end)
  let raw_class_reads_before = UNCLAIMED_RAW_CLASS_READS.get();
  let loading_mark = (options.handleoptions && !options.noltxml)
    .then(|| mark_loading(&filename))
    .flatten();
  // (a copy is read after this binding: a stand-in's, or the paper's own copy of a file on `PAPER_COPIES_READ` — asked
  // once, here, for the binding's ownership below and the copy's read after it)
  let reads_papers_copy = crate::binding::author_files::reads_the_papers_copy(&filename);
  // (a binding of an author file that answers only in its absence, and only to the class option asking for it: the file
  // found is read, as TeX reads it, `author_files::BOUND_WHERE_ABSENT`)
  // (and a file of the paper's own that shares only the name with the binding's is read instead of it; a binding's own
  // request is for the binding. Asked before the load, which could not be undone; where no raw class or package may be
  // read, `--noincludestyles`, the binding answers: 1805.03728's own cecs.cls was a missing file)
  let routed = loading_for_a_provides_route(name);
  let raw_is_refused = options.notex && raw_reads_are_off(&as_type);
  let asks_for_its_own = !options.noltxml && !requested_by_binding && !routed && !raw_is_refused;
  // (`load_class` has told already that the class is the paper's own)
  let mut own_file = match &options.shipped_route {
    Some(ShippedRoute {
      file: Some(DeclaredFile::Extension(why)),
      ..
    }) if asks_for_its_own => Some(why.clone()),
    _ => None,
  };
  let stood_in = (reads_papers_copy && !options.noltxml && !routed && own_file.is_none())
    .then(|| super::own_file::stood_in_file(&stand_in_copy_request(name), name, &as_type))
    .flatten();
  if own_file.is_none() && asks_for_its_own {
    own_file = super::own_file::own_file_beside(stood_in.as_ref(), name, &as_type);
  }
  load_once::take_repeat();
  let loaded = if options.noltxml
    || own_file.is_some()
    || crate::binding::author_files::binding_stands_aside(&filename)
  {
    None
  } else {
    // (what a binding standing in for an author's file defines is its own, which the paper's copy read after it only
    // provides: `read_stand_in_copy`)
    // (and so does the binding a shipped copy's declaration routed its request to, `provided_binding`, or a binding on
    // `PAPER_COPIES_READ` whose file the paper ships; where it ships none, the load is the binding's alone)
    let stands_in = reads_papers_copy || routed;
    let _stand_in = stands_in.then(|| {
      crate::definition::origin::StandInLoadGuard::loaded_by(
        crate::definition::origin::stand_in_loader_own_code(),
      )
    });
    // (its name, for the packages its load loads first: `<file>:loaded_by_stand_in`)
    let _stand_in_name = stands_in.then(|| StandInBindingName::enter(file_stem(&filename)));
    // (a binding a stand-in's copy reaches by `\input` is a load of its own, not the copy's code: `input_definitions`)
    let _copy_suspended = (crate::definition::origin::copy_provides() != 0)
      .then(|| crate::definition::origin::CopyProvidesGuard::new(0));
    // (a binding is LaTeXML's, whichever file requires it: xkeyval_sty.rs under acmcopyright.sty, whose `\XKV@s@tkeys` a
    // `\setcopyright{acmlicensed}` calls, 2105.13838; a raw file it reads says for itself)
    let _not_own_file = OwnFileGuard::new(false);
    match _load_binding(false, &filename, options.reloadable).and_then(|ext| match ext {
      Some(source) => Ok(Some(source)),
      None => _load_binding(true, &filename, options.reloadable),
    }) {
      Ok(v) => v,
      Err(e) if get_status(LogStatus::Fatal) > 0 => {
        // A binding that raised a Fatal (ajmacros.sty's pTeX bail, a
        // resource cap) aborts the conversion; the top level logs it once.
        return Err(e);
      },
      // (a runtime binding names its own failure: `Error:script:<file>.rhai`, located in that file)
      Err(e) if matches!(e.target, ErrorTarget::Named(_)) => {
        Error!(
          e.target.log_name(),
          e.category.log_name(),
          e.message.clone()
        );
        assign_value(&s!("{filename}_loaded"), true, Some(Scope::Global));
        None
      },
      Err(e) => {
        Error!(
          "unexpected",
          &filename,
          s!("Error loading binding for '{}': {}", filename, e)
        );
        // Mark as loaded even on error to prevent re-loading via raw path
        assign_value(&s!("{filename}_loaded"), true, Some(Scope::Global));
        None
      },
    }
  };
  if let Some(before) = setters_before {
    crate::binding::store_setters::mark_bound(&before)?;
  }
  // (an earlier load of the binding's own file answered: this request's options are a repeat load's; those of a file of
  // another name, TeX's own load of it, clash with none)
  if let Some(earlier) = load_once::take_repeat()
    && options.handleoptions
    && !original_options.is_empty()
    && lookup_bool(&s!("{earlier}_loaded"))
    && let Some((stem, ext)) = earlier.rsplit_once('.')
  {
    let renamed_key = s!("{earlier}:options_of_a_renamed_copy");
    let was_renamed = lookup_bool(&renamed_key);
    if file_stem(name) != stem {
      assign_value(&renamed_key, true, Some(Scope::Global));
    }
    let applied = input_definitions(stem, InputDefinitionOptions {
      extension: Some(Cow::Owned(ext.to_string())),
      options: original_options.clone(),
      handleoptions: true,
      noerror: true,
      notex: true,
      ..InputDefinitionOptions::default()
    });
    assign_value(&renamed_key, was_renamed, Some(Scope::Global));
    applied?;
  }
  // (no binding: the raw read below marks its own)
  if loaded.is_none() && still_loading_mark(&filename, &loading_mark) {
    let was = loading_mark.as_ref().and_then(|(_, was)| was.clone());
    assign_meaning(
      &T_CS!(s!("\\ver@{filename}")),
      was.unwrap_or(Stored::None),
      Some(Scope::Global),
    );
  }
  let mut is_found_raw = false;
  // Retain the "a binding loaded" fact for the later hook-firing check.
  let is_binding = loaded.is_some();
  if is_binding {
    // (its `(Loading …` note was logged around the load: `_load_binding`)
    // We found and loaded a binding successfully, mark it as such.
    // Perl Package.pm::loadLTXML L2315-2316 sets TWO flags: `$request`_loaded
    // (e.g. `color.sty_loaded`) AND `$ltxname`_loaded (`color.sty.ltxml_loaded`),
    // where `.ltxml` is the suffix of the Perl binding file. Rust's port
    // keeps only the former — `.ltxml` is not a suffix in the Rust world, so
    // binding-vs-raw-tex distinction is queryable via `*_loaded` directly.
    // See OXIDIZED_DESIGN.md. Callers of the legacy `.ltxml_loaded` form
    // must be migrated to `_loaded`.
    // Per OXIDIZED_DESIGN #23: binding success → `<filename>_loaded`.
    // Raw load tracks separately via `<filename>_raw_loaded` (see
    // load_tex_definitions). The `_found_loaded` Rust-only flag is
    // dropped — read sites check `_loaded || _raw_loaded` instead.
    let loaded_flag = format!("{filename}_loaded");
    assign_value(&loaded_flag, true, Some(Scope::Global));
    // Also set the Perl-equivalent `<filename>.ltxml_loaded` flag —
    // some callers (e.g. require_package's deps-scan gate) need to
    // distinguish binding-loaded from raw-loaded. Without this,
    // paper-bundled .sty files that load natbib (which has a
    // binding) re-trigger deps-scan on natbib.sty, which re-finds
    // \usepackage{natbib} in natbib.sty's own warning text, looping
    // infinitely. Witness 2111.01269 (TIMEOUT from natbib deps loop).
    assign_value(&s!("{filename}.ltxml_loaded"), true, Some(Scope::Global));
    // Perl L2326: Let(T_CS('\ver@'.$trequest), T_CS('\fmtversion'), 'global');
    // Set \ver@name.ext to \fmtversion so LaTeX's \RequirePackage guard works.
    // Without this, \RequirePackage date checks fail and packages get re-loaded.
    // OXIDIZED_DESIGN #169 sibling: a BINDING declares no version, but the
    // real file's `\ProvidesPackage{x}[<date> <version> <info>]` is what
    // documents read back — setspace-doc.tex:60-64
    // `\def\pkginfo#1 #2 #3\relax{…}` `\expandafter\pkginfo\csname
    // ver@setspace.sty\endcsname\relax` splits it at spaces (a
    // space-free `\fmtversion` ran to EOF: `Until:\relax`), `\@ifpackagelater`
    // compares its date. Read it from the installed file when there is one
    // (`provides_version_of`); `\fmtversion` stays the fallback.
    if options.handleoptions {
      let ver_cs = T_CS!(s!("\\ver@{}", filename));
      // (`\relax` is not loaded: a query before the load leaves it, `\ifx\csname ver@X.sty\endcsname\relax`)
      if !file_loaded(&filename) || still_loading_mark(&filename, &loading_mark) {
        mark_version(&filename)?;
      }
      // fontenc.sty:tail `\global\let\ver@fontenc.sty\relax` — the file
      // reports itself NOT loaded (`\@ifpackageloaded{fontenc}` is false in
      // real LaTeX), so the next request loads it again.
      if lookup_bool(&s!("{filename}_unmarks_itself")) {
        let_i(&ver_cs, &T_CS!("\\relax"), Some(Scope::Global));
      }
    }
    // A stand-in binding is followed by the paper's copy of the file it stands in for, which only provides
    // (OXIDIZED_DESIGN_DIVERGENCES #731): inside this load, so the copy's `\AtEndOfClass`/`\AtEndOfPackage` code runs
    // at its end with the binding's. So is the binding a shipped copy's declaration routed its request to
    // (`provided_binding`), and a TeX Live file's binding whose paper ships its own copy (`PAPER_COPIES_READ`).
    if reads_papers_copy || routed {
      read_stand_in_copy(
        &stand_in_copy_request(name),
        name,
        &as_type,
        grandparent_in_expl3,
        stood_in,
        options.handleoptions || requested_by_binding,
      )?;
    }
  } else {
    // We're inverting the control flow, because it is near-instant to check whether we have an
    // available binding dispatcher, in both contributed and core binding names
    // Now that we have ensured there is no compiled target of this name, we can start the file
    // system search dance, call to kpsewhich, etc.
    //
    // Perl Package.pm FindFile search order (L2109-2139):
    //   1. .ltxml binding (handled above by load_binding/load_external_binding)
    //   2. Raw TeX in search paths, BUT only if INTERPRETING_DEFINITIONS is true (i.e. we're inside
    //      recursive loading from another raw TeX file)
    //   3. FindFile_fallback — strip version suffixes, find generic .ltxml binding (e.g.
    //      icml2024.sty → icml.sty.ltxml)
    //   4. Raw TeX in search paths (without INTERPRETING_DEFINITIONS gate)
    //   5. kpsewhich
    //
    // This ordering ensures versioned-package fallback bindings take priority
    // over raw .sty files that may contain layout checks (like ICML's \ifdim
    // page-margin checks) that produce spurious warnings.
    let interpreting = lookup_bool_sym(crate::pin!("INTERPRETING_DEFINITIONS"));
    // Perl Package.pm:FindFile_aux L2107: `$interpretable =
    // LookupMapping('INTERPRETABLE_SOURCES', $file)`. A binding may
    // register specific raw sources (keyed by `name.ext`) that MUST be
    // raw-loaded directly rather than version-stripped to a fallback
    // binding. Driver: xparse.sty.ltxml registers `xparse-2018-04-12.sty`
    // so the rollback `\file_input` from the real xparse.sty loads the
    // actual definitions (`\NewDocumentCommand`) — WITHOUT this, the
    // version-suffix fallback strips `xparse-2018-04-12` → `xparse`, which
    // re-enters the in-progress xparse binding (short-circuited) and the
    // rollback file is never loaded (`\NewDocumentCommand` undefined →
    // xparse/l3 cascade; canvas witness 2309.17288, tests xparse/regex_match).
    let interpretable = lookup_mapping("INTERPRETABLE_SOURCES", &filename).is_some();

    // Step 2: If we're interpreting raw TeX definitions (or this file is
    // explicitly INTERPRETABLE), look for the file directly.
    // Perl L2115: `(!notex && ($interpreting || $interpretable) && pathname_find)`.
    // Perl Package.pm L2117-2119: `pathname_find($file, paths => $paths)` —
    // LOCAL PATHS ONLY, no kpsewhich. Rust must mirror this: kpsewhich
    // here would short-circuit Step 3 (fallback ltxml) for any TeX-Live-
    // shipped raw file. Witness: `\RequirePackage{caption3}` from raw
    // floatrow.sty — Perl finds caption3.sty NOT in user paths, falls
    // through to Step 3 → caption.sty.ltxml. Rust with kpsewhich here
    // returned the real caption3.sty from TL, raw-loading it and
    // triggering the `\DeclareCaptionFormat{hang}[#1#2#3\par]{...}`
    // PARAM-leak cascade (arXiv:2506.19291: Rust=30 vs Perl=2).
    // A shipped file declaring itself a bound file is that binding's request, read after it as its stand-in's copy
    // ([`provided_binding`]; OXIDIZED_DESIGN_DIVERGENCES #731): ahead of every raw read, as a binding always wins over
    // a shipped copy (user rulings 2026-10-17, 2026-10-20), and of the versioned fallback, which reads no copy.
    // (a file that loads what it declares is an extension of that file, read raw as itself, never routed to a fallback)
    // (its name alone decides only where a binding of a similar name would answer: a raw file's own request reads the
    // file, below, unless the file says what it is, `what_it_says_it_is`)
    let (provides, extension) = match (!options.noltxml && !interpretable)
      .then(|| {
        let by_declaration_only = interpreting && !options.notex;
        match options.shipped_route.take() {
          Some(route) => route
            .file
            .filter(|_| route.by_declaration || !by_declaration_only),
          None if by_declaration_only => what_it_says_it_is(name, &as_type),
          None => {
            let own = || super::own_file::own_file_of_a_bound_name(name, &as_type);
            shipped_file_route(name, &as_type, own).file
          },
        }
      })
      .flatten()
      .or_else(|| own_file.take().map(DeclaredFile::Extension))
    {
      Some(DeclaredFile::Copy(binding, why)) => (Some((binding, why)), false),
      // (where no raw file may be read, `INCLUDE_STYLES` unset, the binding still answers)
      Some(DeclaredFile::Extension(_)) if raw_is_refused => (None, false),
      Some(DeclaredFile::Extension(why)) => {
        Info!("provide", name, s!("The paper's {filename} {why}"));
        (None, true)
      },
      None => (None, false),
    };
    let found_raw =
      if provides.is_none() && (interpreting || interpretable || extension) && !options.notex {
        find_file(
          &filename,
          Some(FindFileOptions {
            forbid_ltxml:      options.noltxml,
            notex:             false,
            ext_type:          options.extension.as_ref().cloned(),
            search_paths_only: true,
          }),
        )
      } else {
        None
      };

    // Step 3: Try fallback (strip version suffixes / dir prefix) before raw TeX.
    // Perl Package.pm L2118-2121: FindFile_fallback.
    //
    // Design policy: a binding wins over a local raw .sty/.cls file, unless
    // the file is another one than the binding stands for (`shipped_file_route`,
    // OXIDIZED_DESIGN_DIVERGENCES #1560). Raw TeX is the last-resort path (Step 4).
    //
    // Two flavors are recorded via [`FallbackKind`] for informational
    // log messages only — both always fire when the binding exists:
    //   - Versioned: suffix/prefix actually stripped (Perl-faithful). Drivers: 1206.0536 (mysvjour3
    //     → svjour3), astro-ph0005021 (./aaspp4 → ./aaspp — aaspp4.sty ships locally with plain-TeX
    //     `\startdata`; the engine's alignment-aware binding still wins, matching Perl).
    //   - BasenameOnly: only directory prefix removed. Rust-specific extension keyed to our
    //     contrib-binding registry. Drivers: 2105.02087 (misc/ieeetran → IEEEtran binding);
    //     2405.18387's assets/equations is its own file (`own_file::own_file_of_a_bound_name`).
    let found_raw = if found_raw.is_some() {
      found_raw
    } else if extension && options.notex {
      // (asked for as a binding only: `\input myunits.sty` reads the file itself next, 1209.0482, 1612.00620)
      None
    } else if !options.noltxml && !interpretable {
      // Perl L2119: `(!noltxml && !$interpretable && FindFile_fallback)` —
      // an INTERPRETABLE source must NOT be version-stripped to a fallback
      // binding; it falls through to the raw-TeX/kpsewhich path below.
      let route = match &provides {
        Some((binding, why)) => {
          let fallback = s!("{binding}.{as_type}");
          // (where the binding reads its file raw, the copy is read there: `routed_copy_request`'s Info)
          let action = if lookup_bool(&s!("{fallback}_loaded")) {
            s!("the {fallback} binding is loaded already, not loaded again; the copy is read")
          } else {
            s!("loading the {fallback} binding")
          };
          Info!(
            "fallback",
            name,
            s!("The paper's {filename} {why}: {action}")
          );
          Some(fallback)
        },
        None => find_file_fallback(name, &as_type).map(|(fallback, _kind)| {
          Info!(
            "fallback",
            name,
            s!("Interpreted as versioned package, falling back to {fallback}")
          );
          fallback
        }),
      };
      if let Some(fallback) = route {
        // Load the fallback binding once: a binding the document already loaded under its own name is not run again
        // (Perl `loadLTXML`, Package.pm:2328-2330).
        let fallback_name = fallback.trim_end_matches(&s!(".{as_type}")).to_string();
        // The request the fallback answers, for a binding that reads its version from its name: Perl's `\@currname`
        // holds the request while the fallback loads (Package.pm:2618 defines it from `$name`), ours the fallback's
        // name. neurips_sty.rs reads the year of `Styles/neurips_2026` here (2609.20831).
        // `fallback_target`: the binding answering it, so a binding tells its own request from an outer load's
        // (shipped_class.rs).
        // `fallback_provides`: the binding a shipped copy's declaration routed to, which reads the copy after it
        // (`loading_for_a_provides_route`); with the copy's options, which its own `\ProcessOptions` takes in TeX, even
        // after the binding loaded already (`<file>:options_of_a_renamed_copy`, `apply_repeat_options`)
        let outer_request = lookup_string("fallback_request");
        let outer_target = lookup_string("fallback_target");
        let outer_provides = lookup_string("fallback_provides");
        assign_value("fallback_request", name.to_string(), Some(Scope::Global));
        assign_value(
          "fallback_target",
          fallback_name.clone(),
          Some(Scope::Global),
        );
        let renamed_copy_key = s!("{fallback}:options_of_a_renamed_copy");
        let outer_renamed_copy = lookup_bool(&renamed_copy_key);
        if provides.is_some() {
          assign_value("fallback_provides", fallback.clone(), Some(Scope::Global));
          assign_value(&renamed_copy_key, true, Some(Scope::Global));
        } else {
          assign_value("fallback_provides", String::new(), Some(Scope::Global));
        }
        // Forward the original options + after-hook so fallback bindings see
        // user-supplied class/package options (Perl-faithful: in Perl FindFile
        // returns a path and the caller's options/after stay attached to the
        // ORIGINAL `\@currname`-frame). Without this, `\documentstyle[epsfig]{mn1}`
        // fell back to mn.cls.ltxml with empty options → mn.cls's option-handler
        // never saw `epsfig` → `\compat@loadpackages` after-hook never fired
        // → `\psfig` undefined. Witness: astro-ph0002213.
        let fb_result = input_definitions(&fallback_name, InputDefinitionOptions {
          extension: Some(Cow::Owned(as_type.to_string())),
          options: original_options,
          after: original_after,
          handleoptions: options.handleoptions,
          noerror: true,
          reloadable: false,
          ..InputDefinitionOptions::default()
        });
        // (a binding loaded already, or a file of its name read raw, is not loaded again, but the copy is still read
        // whole, as TeX reads it: 2304.14243's packages/pictures.sty `\ProvidesPackage{packages/graphics}` after
        // graphicx, its commands lost silently; a copy the binding's load read is not read again)
        if provides.is_some() && fb_result.is_ok() {
          read_stand_in_copy(
            name,
            &fallback_name,
            &as_type,
            grandparent_in_expl3,
            None,
            options.handleoptions || requested_by_binding,
          )?;
        }
        assign_value("fallback_request", outer_request, Some(Scope::Global));
        assign_value("fallback_target", outer_target, Some(Scope::Global));
        assign_value("fallback_provides", outer_provides, Some(Scope::Global));
        if provides.is_some() {
          assign_value(&renamed_copy_key, outer_renamed_copy, Some(Scope::Global));
        }
        if fb_result.is_ok() {
          assign_value(&s!("{filename}_loaded"), true, Some(Scope::Global));
          // latex.ltx:18484-18486 `\@pr@videpackage`: the requested name takes the
          // loaded file's version (`\ver@\@currpkg@reqd`), so a date test on it
          // reads the substitute's: floatrow.sty:40 `\@ifpackagelater{caption3}
          // {2007/04/11 v3.0q}` after caption3 fell back to caption (iaria,
          // iaria-lite, langscibook, letgut; TeX Live class census 2026-09-24).
          // (not where the paper's copy recorded its own version under the request, `\ProvidesPackage`)
          if !file_loaded(&filename) {
            let_i(
              &T_CS!(s!("\\ver@{filename}")),
              &T_CS!(s!("\\ver@{fallback_name}.{as_type}")),
              Some(Scope::Global),
            );
          }
          // NOTE: do NOT set `{filename}.ltxml_loaded` here. The
          // fallback name is a DIFFERENT binding (e.g. article for
          // myclass); the original `{filename}` (myclass.cls) has
          // no binding. Setting it would suppress the downstream
          // deps-scan check that picks up myclass's
          // \RequirePackage{caption}.
        }
        None // fallback handled the loading; no raw file to load
      } else {
        None
      }
    } else {
      None
    };

    // Step 4: Raw TeX in search paths (without INTERPRETING_DEFINITIONS gate)
    // Perl Package.pm L2122-2125
    //
    // Per OXIDIZED_DESIGN #23: gate by `_raw_loaded` only — when a binding
    // explicitly loads its raw counterpart via `noltxml=>1`, the binding's
    // own `_loaded` flag is already set, but we MUST still proceed.
    //
    // EXCEPTION: if Step 3 (fallback ltxml binding) just succeeded, Perl's
    // `if/elsif` flow (Package.pm:2118-2125) RETURNS on success and skips
    // the raw-tex branch entirely. Rust's port uses sequential `let`
    // bindings, so we must explicitly check `_loaded` here. Without this
    // gate, `\RequirePackage{caption2}` (before caption2_sty.rs bound it by
    // name) loaded `caption.sty.ltxml` via
    // `find_file_fallback` (caption2 → caption strips trailing digit) AND
    // then ALSO loads raw `caption2.sty`, which fires its
    // `\@ifpackageloaded{caption}` mutual-exclusivity error. Same pattern
    // applies to any package whose name ends in `[vV]?[-_.\d]+` and whose
    // unsuffixed form has its own .ltxml binding.
    let found_raw = if found_raw.is_some() {
      found_raw
    } else if lookup_bool(&s!("{filename}_loaded")) {
      // Fallback ltxml binding already loaded — don't double-load the raw.
      None
    } else if !options.notex && (options.reloadable || !lookup_bool(&s!("{filename}_raw_loaded"))) {
      // Perl Package.pm L2121-2125 + L2131-2136: combined raw-search
      // step. Tries local paths first, then kpsewhich. Mirrors Perl's
      // Step 4 (`!interpreting` local raw) PLUS Step 5 (kpsewhich
      // unconditionally — note Perl's kpsewhich block lacks the
      // interpreting gate). The previous `!interpreting` guard here
      // was wrong: Step 2 now uses `search_paths_only=true`, so
      // under interpreting=true we still need kpsewhich for raw
      // files that have no fallback ltxml binding.
      find_file(
        &filename,
        Some(FindFileOptions {
          forbid_ltxml:      options.noltxml,
          notex:             false,
          ext_type:          options.extension.as_ref().cloned(),
          search_paths_only: options.searchpaths_only,
        }),
      )
    } else {
      None
    };

    let found_raw = match &format_module {
      Some((module, file)) => {
        found_raw.map(|path| format_module_path(&filename, file, path, module))
      },
      None => found_raw,
    };
    if let Some(file) = found_raw {
      is_found_raw = true;
      // The raw load itself sets `<filename>_raw_loaded` via
      // load_tex_definitions (per OXIDIZED_DESIGN #23). Read sites
      // check `_loaded || _raw_loaded` to detect "any load happened".
      // The title-page setters the file defines are its own, even when a binding reads it
      // (`store_setters::mark_raw`).
      // (a class read raw for want of a binding, which carries a binding's interface: the binding first)
      let routed_marks = if as_type == "cls" && !options.noltxml {
        route_inlined_bindings(&filename, &file)?
      } else {
        Vec::new()
      };
      // (the class's own marks of a binding it was routed to are its own while it is read: `SignatureRoutedRead`)
      let routed_read =
        (!routed_marks.is_empty()).then(|| SignatureRoutedRead::begin(&file, &routed_marks));
      let setters_before = crate::binding::store_setters::snapshot()?;
      let class_read = (as_type == "cls").then(crate::binding::store_setters::RawClassRead::begin);
      // (a binding's own raw read of a file is a request of its own, which TeX's `\RequirePackage` would make)
      let own_request =
        options.noltxml && requested_by_binding && !options.handleoptions && !options.reread;
      load_tex_definitions(
        &filename,
        &file,
        options.reloadable,
        options.at_letter,
        grandparent_in_expl3,
        options.handleoptions,
        own_request,
      )?;
      drop(class_read);
      drop(routed_read);
      crate::binding::store_setters::mark_raw(&setters_before)?;
      if as_type == "cls" && !options.handleoptions {
        UNCLAIMED_RAW_CLASS_READS.set(UNCLAIMED_RAW_CLASS_READS.get() + 1);
      }
    } else if options.reloadable
      && options.notex
      && options.noerror
      && !lookup_bool(&s!("{filename}_loaded"))
    {
      // A binding-only (`notex`) RELOADABLE probe that loaded nothing in THIS
      // call: the file is `_raw_loaded` from an earlier `\usepackage`, so the
      // not-loaded branch below is skipped (a Step-3 fallback binding loaded
      // in this call sets `_loaded`, so it is excluded) — but a silent `Ok` made
      // `\input{pkg.sty}` (`input()`, the only such caller) a no-op for any
      // already-loaded package, where real TeX's `\input` always reads the
      // file and Perl (Package.pm:2270 `loadTeXDefinitions(reloadable=>1)`)
      // re-reads it too. tikzlings-doc.tex:69-70 `\tex_input:D` re-reads each
      // animal `.sty` under `\c_other_cctab` to harvest its comment lines;
      // the skipped read left `\__tikzlings_process_line:w #1^^M` scanning
      // the enclosing document to its end. Guard:
      // `perfect_kernel_batch52::input_rereads_loaded_sty`.
      if options.handleoptions {
        pop_load_frame(pushpop, file_stack_pushed, &prevname, &prevext)?;
      }
      return Err(s!("Not loaded by this call: {}", filename).into());
    } else if !lookup_bool(&s!("{filename}_loaded")) && !lookup_bool(&s!("{filename}_raw_loaded")) {
      if options.noerror {
        // With noerror: don't mark as loaded and return Err so callers can
        // try fallback names (e.g. tikzlibrary → pgflibrary). Matches Perl's
        // InputDefinitions which returns undef on not-found even with noerror=>1.
        // Nothing loaded → emit no load note; undo the push (a missing class's OmniBus fallback kept `\@currext` `cls`).
        if options.handleoptions {
          pop_load_frame(pushpop, file_stack_pushed, &prevname, &prevext)?;
        }
        return Err(s!("File not found: {}", filename).into());
      }
      // Perl Package.pm L2679 / L2715: maybeRequireDependencies($name, $type)
      // is invoked when InputDefinitions returned undef ($success false).
      // We mirror that here in the miss-handler, which is the only point
      // where we know neither binding nor raw load occurred. Doing the
      // dependency-scan BEFORE marking `_load_attempted` keeps the call
      // exactly once-per-package and lets paper-local `.sty` files
      // (e.g. jinstpub.sty bundling natbib + amsmath dependencies) wire
      // up their transitively-bound prerequisites even when raw .sty
      // loading is disabled (`INCLUDE_STYLES=false`, the default).
      let scan_type =
        options
          .extension
          .as_deref()
          .unwrap_or(if options.as_class { "cls" } else { "sty" });
      maybe_require_dependencies(name, scan_type);
      // Rust-only retry guard: prevents re-attempting a missing file in
      // a loop (raw TeX repeatedly calling \RequirePackage). Use a
      // dedicated `_load_attempted` flag — NOT `_loaded` — so the
      // post-input_definitions success check in `require_package`
      // remains honest about whether anything actually loaded.
      //
      // Gate the guard on raw-loading having actually been POSSIBLE
      // (INCLUDE_STYLES on, or noltxml forced). A miss while raw `.sty` loading
      // was OFF is a deliberate DEFERRAL, not a genuine "file absent" — and must
      // NOT block a later load once INCLUDE_STYLES turns on (e.g. inside another
      // package's raw read). Otherwise a bare `\RequirePackage{pgfcore}` (no
      // binding, INCLUDE_STYLES off) permanently STARVES tcolorbox's `skins`
      // library, which raw-loads pgfcore under INCLUDE_STYLES=true — whereas
      // pdflatex loads pgfcore fine in any order. The guard still fires exactly
      // where it is needed: the loop it prevents happens DURING a raw read,
      // which is itself INCLUDE_STYLES=true. Witness: nicematrix-then-
      // tcolorbox[most] (fairmeta.cls, ar5iv #520/#567/#576): 49 → 0 pgf errors.
      if lookup_bool("INCLUDE_STYLES") || options.noltxml {
        assign_value(&s!("{filename}_load_attempted"), true, Some(Scope::Global));
      }
      // Say which of the two things actually happened. `notex` (the DEFAULT
      // whenever `INCLUDE_STYLES` is off — see `require_package`, Perl
      // `Package.pm` L2671-2672) gates the raw-search branch above, so in that
      // case NO disk lookup was performed at all. Claiming "no raw file found
      // on disk" there asserts a search that never ran, and the package is
      // usually installed and findable: `\usepackage{xstring}` on arXiv
      // 2607.21760 warned exactly that while `kpsewhich xstring.sty` resolved
      // it fine, sending a reader hunting a file-resolution bug that does not
      // exist. A diagnostic must not overclaim what it checked.
      let why = if options.notex {
        "no dispatcher entry, and raw TeX loading is off (latexml.sty's rawstyles turns it on)"
      } else {
        "no dispatcher entry, and no raw file found on disk"
      };
      Warn!(
        "missing_file",
        name,
        s!("Can't find binding or file for '{filename}'. {why}.")
      );
    }
  }

  if options.handleoptions {
    if is_binding || is_found_raw {
      // latex.ltx:18856 runs `\<name>.<ext>-h@@k` inside `\@onefilewithoptions`,
      // BEFORE `\@popfilename` (L18801) restores `\catcode`\@`, so
      // `\AtEndOfPackage` code sees `@` as a letter: europecv.cls:27
      // `\AtEndOfPackage{\InputIfFileExists{ecven.def}…}` reads `\ecv@utf`
      // names from the .def, and a `\ecv` + `@utf` split loops the title
      // row to the pushback limit (europecv manual, KNOWN_PERL_ERRORS #132 —
      // Perl digests the hook after the raw Mouth's catcode restore too).
      // Guard: `perfect_kernel_batch54::at_end_of_package_hook_runs_with_at_letter`.
      let saved_at = lookup_catcode('@');
      assign_catcode('@', Catcode::LETTER, None);
      let hook = use_load_hooks(name, &as_type, "file/after")
        .and_then(|_| digest(T_CS!(s!("\\{name}.{as_type}-h@@k"))))
        .and_then(|_| unprocessed_options(name, &as_type))
        .and_then(|_| use_load_hooks(name, &as_type, "after"));
      assign_catcode('@', saved_at.unwrap_or(Catcode::OTHER), None);
      hook?;
      // K11 (`latexml_engine/src/frontmatter_stores.rs`): a class loaded RAW
      // keeps its title page in stores that only its discarded `\@maketitle`
      // reads; the kernel reroutes the ones it knows to the frontmatter API.
      // One rule for every class read raw on the class-load path: the class
      // itself (the rawclasses lever, a raw `\LoadClass`), or the class a
      // binding reads raw (apa6.cls, apa.cls, beilstein.cls, lni.cls, memoir.cls,
      // …), whose stores reach the frontmatter as under the lever (68u: lni
      // lost `\subtitle`; apa6 its `\shorttitle`/`\affiliation`/`\authornote`).
      // A binding's read is rerouted here, after the binding loaded: a setter
      // the binding defined after its read, or before it and the class left
      // alone, is the binding's (`store_setters::mark_bound` above), never a
      // store; one the raw class redefined after the binding defined it is the
      // class's, and rerouted as the class's store.
      let binding_read_a_class =
        is_binding && UNCLAIMED_RAW_CLASS_READS.get() > raw_class_reads_before;
      if binding_read_a_class {
        UNCLAIMED_RAW_CLASS_READS.set(raw_class_reads_before);
      }
      if ((is_found_raw && !is_binding) || binding_read_a_class)
        && as_type == "cls"
        && lookup_definition(&T_CS!("\\lx@class@loaded@raw"))?.is_some()
      {
        digest(crate::mouth::tokenize_internal(TeXString::assembled(s!(
          "\\lx@class@loaded@raw{{{name}}}"
        ))))?;
      }
      // A package loaded raw: its in-place contact setters reach the frontmatter API as a raw class's do
      // (`frontmatter_stores.rs` `reroute_in_place_contact_setters`; 11lomcon.sty, hep-ph0312288).
      if is_found_raw
        && !is_binding
        && as_type == "sty"
        && lookup_definition(&T_CS!("\\lx@package@loaded@raw"))?.is_some()
      {
        digest(crate::mouth::tokenize_internal(TeXString::assembled(s!(
          "\\lx@package@loaded@raw{{{name}}}"
        ))))?;
      }
    }
    pop_load_frame(pushpop, file_stack_pushed, &prevname, &prevext)?;
    reset_options()?;
    // (our binding's own load, where the file it stands for may make none: what this one left is not that file's)
    if !requested_by_documents_world && !read_by_its_binding {
      empty_current_option();
    }
  }
  // No handleoptions=false cleanup needed: we never mutated
  // \@currname/\@currext on that path (matching Perl).
  Ok(())
}

/// The end of a `handleoptions` load (Package.pm:2652-2654): pop what `before_input_handle_options` pushed and restore
/// `\@currname`/`\@currext`, also when the load found nothing to read (Perl pushes only once the file is found; TeX pops a
/// missing file too, latex.ltx:18363 and :18801).
fn pop_load_frame(
  pushpop: bool,
  file_stack_pushed: bool,
  prevname: &str,
  prevext: &str,
) -> Result<()> {
  if file_stack_pushed {
    digest(T_CS!("\\@expl@@@filehook@file@pop@@"))?;
  }
  // Perl-faithful: Package.pm:2654 —
  //   Digest(($pushpop ? T_CS('\@popfilename') : T_CS('\lx@popfilename')));
  // Pair with the dispatched push above: the SAME `$pushpop` decision, taken
  // before the push (see the declaration at the `handleoptions` branch), so a
  // load that defines `\@popfilename` mid-way still pops the stack it pushed.
  if pushpop {
    digest(T_CS!("\\@popfilename"))?;
  } else {
    digest(T_CS!("\\lx@popfilename"))?;
  }
  // Restore @currname/@currext as a FALLBACK — AFTER the pop above, since
  // latex.ltx's `\@popfilename` (and a package's patched copy, e.g.
  // afterpackage.sty:20-28 firing `\<pkg>.sty-@dd` hooks) reads
  // `\@currname` as the file being FINISHED and restores from its own
  // stack. Restoring first made a nested load's hook look up the PARENT's
  // name (ncclatex → nccsect: ncc's `\openrightorany` never defined).
  // Guard: `perfect_kernel_batch54::afterpackage_hook_fires_for_a_nested_load`.
  if !prevname.is_empty() {
    def_macro(
      T_CS!("\\@currname"),
      None,
      Tokens!(ExplodeText!(prevname)),
      None,
    )?;
  }
  if !prevext.is_empty() {
    def_macro(
      T_CS!("\\@currext"),
      None,
      Tokens!(ExplodeText!(prevext)),
      None,
    )?;
  }
  // Verify @currname was correctly restored, and force-fix if not
  let restored_name = if lookup_definition(&T_CS!("\\@currname"))?.is_some() {
    do_expand(T_CS!("\\@currname"))?.to_string()
  } else {
    String::new()
  };
  if !prevname.is_empty() && restored_name != prevname {
    // @popfilename may have popped a stale entry; force correct value
    def_macro(
      T_CS!("\\@currname"),
      None,
      Tokens!(ExplodeText!(prevname)),
      Some(ExpandableOptions {
        scope: Some(Scope::Global),
        ..ExpandableOptions::default()
      }),
    )?;
  }
  if !prevext.is_empty() {
    let restored_ext = if lookup_definition(&T_CS!("\\@currext"))?.is_some() {
      do_expand(T_CS!("\\@currext"))?.to_string()
    } else {
      String::new()
    };
    if restored_ext != prevext {
      def_macro(
        T_CS!("\\@currext"),
        None,
        Tokens!(ExplodeText!(prevext)),
        Some(ExpandableOptions {
          scope: Some(Scope::Global),
          ..ExpandableOptions::default()
        }),
      )?;
    }
  }
  Ok(())
}

/// loads a binding from the main binding dispatcher, if available+found.
/// `Ok(Some(source))` on load — `source` is the on-disk path for a runtime
/// `.rhai` file binding, `None` for a compiled-in one; `Ok(None)` = not loaded.
pub fn load_binding(file: &str) -> Result<Option<BindingSource>> {
  _load_binding(true, file, false)
}
/// loads a binding from an external binding dispatcher, if available+found
pub fn load_external_binding(file: &str) -> Result<Option<BindingSource>> {
  _load_binding(false, file, false)
}
/// The binding a `(Loading …` note names. A runtime `.rhai` file binding is named by its on-disk path (`source`,
/// threaded through the dispatch result: converter.rs `rhai_dispatch`, #560), as Perl names the `.ltxml` file. A
/// compiled-in one has no file, so it is named by its module proxy — `tcolorbox.sty` → `tcolorbox_sty.rs`, `aa.cls` →
/// `aa_cls.rs` — which keeps it apart from the raw twin's `(Processing definitions <path>…` when a binding raw-loads its
/// same-named file, so cortex's `loaded_file` stats count two artifacts, not one file twice (user, 2026-07-04).
fn binding_note_name(request: &str, source: Option<&String>) -> String {
  if let Some(path) = source {
    path.clone()
  } else if let Some(stem) = request.strip_suffix(".sty") {
    s!("{stem}_sty.rs")
  } else if let Some(stem) = request.strip_suffix(".cls") {
    s!("{stem}_cls.rs")
  } else {
    request.to_string()
  }
}

/// Name the binding now loading by the file a dispatcher found (a runtime `.rhai` binding), before it runs: its
/// `(Loading …` note names that path even when the binding logs inside it (#560, #945).
pub fn name_loading_binding(path: &str) { rename_deferred_note(&s!("Loading {path}")); }

// in the spirit of Perl's Package::loadLTXML
fn _load_binding(internal: bool, request: &str, reloadable: bool) -> Result<Option<BindingSource>> {
  // Perl loadLTXML L2311-2313: skip if already loaded, unless reloadable
  // (e.g. `\inputencoding{cp1251}` re-invokes cp1251.def to re-register
  // DeclareInputText mappings after `set_input_encoding` reset them).
  // OXIDIZED_DESIGN #23: binding load gates ONLY on the binding-specific
  // `_loaded` flag (set on success below). A prior raw load
  // (`_raw_loaded`) does NOT preclude the binding from loading — they
  // are independent paths. Mirrors Perl `loadLTXML` (Package.pm L2311).
  let loaded_key = s!("{request}_loaded");
  // A file that un-marks itself loaded (fontenc.sty tail; see `already_handled`)
  // is loaded afresh on every request.
  let unmarks_itself = lookup_bool(&s!("{request}_unmarks_itself"));
  if !reloadable && !unmarks_itself && lookup_bool(&loaded_key) {
    // Already loaded; the source path is not retained across loads, and the
    // announce site short-circuits on `already_handled` before reaching here,
    // so reporting an unknown (`None`) source is correct.
    return Ok(Some(None));
  }

  // Re-entrance guard for binding loads: track which bindings are
  // currently mid-load on this thread, so that if a binding body
  // transitively calls require_package(SAME_NAME) (e.g. via
  // \citet → OmniBus closure → require_package(natbib) firing
  // during natbib's own ProcessOptions chain), we short-circuit
  // instead of re-entering the dispatcher and looping. Task #260.
  thread_local! {
    static IN_PROGRESS: std::cell::RefCell<rustc_hash::FxHashSet<String>> =
      std::cell::RefCell::new(rustc_hash::FxHashSet::default());
  }
  let request_key = request.to_string();
  let already_loading = IN_PROGRESS.with(|s| s.borrow().contains(&request_key));
  if already_loading {
    // A package or class that requires a package which requires it back (thmtools.sty:47-49
    // `\RequirePackage{thm-restate}`, thm-restate.sty:26 `\RequirePackage{thmtools}`) ends the cycle
    // silently in LaTeX: `\ProvidesPackage` defines `\ver@<file>` before the body runs, so the inner
    // `\RequirePackage` finds it loaded. Perl does the same by marking `<request>_loaded` before `do
    // $pathname` (Package.pm:2332). So a re-entrant .sty/.cls request is an Info; any other re-entrance (a
    // pool, task #260's natbib loop) keeps the Warning.
    let message = s!(
      "Binding-load re-entrance for '{}' (transitive require_package \
       during its own LoadDefinitions). Short-circuiting to break the \
       loop; binding's pending side-effects (DefMacro, Let, etc.) \
       will still complete in the outer frame.",
      request_key
    );
    if request_key.ends_with(".sty") || request_key.ends_with(".cls") {
      Info!("recursion", &request_key, message);
    } else {
      Warn!("recursion", &request_key, message);
    }
    return Ok(Some(None));
  }

  // Normalize both dispatcher slots to one resolving closure so the shared
  // unlock / in-progress guards wrap a single call. The main slot already
  // reports a `BindingSource`; the extra (compiled) slot never has one, so its
  // success maps to `None`.
  type Resolver = Box<dyn Fn(&str) -> Option<Result<BindingSource>>>;
  let taken_dispatcher: Option<Resolver> = if internal {
    get_bindings_dispatch().map(|d| Box::new(move |r: &str| d(r)) as Resolver)
  } else {
    get_extra_bindings_dispatch()
      .map(|d| Box::new(move |r: &str| d(r).map(|res| res.map(|()| None))) as Resolver)
  };
  match taken_dispatcher {
    Some(ref dispatcher) => {
      // Perl `Package.pm:loadLTXML L2318` wraps the binding-load body in
      // `local $UNLOCKED = 1`, allowing bindings to override prior
      // (locked) definitions. The guard auto-pops on drop.
      let _unlock_guard = local_state_unlocked_guard(true);
      // Mark in-progress for the duration of this dispatcher call.
      IN_PROGRESS.with(|s| {
        s.borrow_mut().insert(request_key.clone());
      });
      struct InProgressGuard(String);
      impl Drop for InProgressGuard {
        fn drop(&mut self) {
          let key = self.0.clone();
          IN_PROGRESS.with(|s| {
            s.borrow_mut().remove(&key);
          });
        }
      }
      let _in_progress_guard = InProgressGuard(request_key);
      let _request_guard = BindingRequestGuard::enter(request);
      let _once = load_once::Request::enter(request, reloadable);
      // Perl loadLTXML's `(Loading <path>...` opens before the binding runs (Core/Mouth/Binding.pm:31), so what it
      // loads nests inside; the dispatcher both finds and runs the binding, so the note waits to know (#945).
      let note = DeferredNote::begin(&s!("Loading {}", binding_note_name(request, None)));
      let result_opt = dispatcher(request);
      if let Some(Ok(Some(source))) = &result_opt {
        rename_deferred_note(&s!("Loading {}", binding_note_name(request, Some(source))));
      }
      let answered = load_once::take_answered();
      note.end(result_opt.is_some() && answered.is_none());
      if let Some(earlier) = answered {
        Info!(
          "ignore",
          request,
          s!("The binding of {earlier} answers {request}: it is loaded already, not run again")
        );
        load_once::note_repeat(earlier);
      }
      match result_opt {
        Some(result) => {
          // Here and only here we are certain we have binding support.
          // Preemptively mark as loaded to avoid recursion.

          // Mark binding as loaded (raw `<request>_raw_loaded` is tracked
          // separately by load_tex_definitions). Per OXIDIZED_DESIGN #23.
          assign_value(&loaded_key, true, Some(Scope::Global));
          // `result` is `Result<BindingSource>`; wrap the success in `Some` to
          // signal "a binding loaded" (carrying its source path, if any).
          result.map(Some)
        },
        None => Ok(None),
      }
    },
    None => Ok(None),
  }
}

thread_local! {
  /// The requests the bindings now loading answer, innermost last (`epsf.sty`, `epsf.tex`): [`binding_request`].
  static BINDING_REQUESTS: std::cell::RefCell<Vec<String>> =
    const { std::cell::RefCell::new(Vec::new()) };
}

/// [`BINDING_REQUESTS`]' entry for one binding load, popped when the load ends however it ends.
struct BindingRequestGuard;
impl BindingRequestGuard {
  fn enter(request: &str) -> Self {
    BINDING_REQUESTS.with(|requests| requests.borrow_mut().push(request.to_string()));
    FILE_READS.with(|reads| reads.borrow_mut().push(FileRead::Binding));
    BindingRequestGuard
  }
}
impl Drop for BindingRequestGuard {
  fn drop(&mut self) {
    let _ = BINDING_REQUESTS.try_with(|requests| requests.borrow_mut().pop());
    let _ = FILE_READS.try_with(|reads| reads.borrow_mut().pop());
  }
}

/// What is being read ([`FILE_READS`]), for [`provides_request`].
#[derive(Clone)]
enum FileRead {
  /// A binding's code.
  Binding,
  /// A file read raw under the request of the load around it (`\@currname`): a `\usepackage`'s, an `\input`'s.
  Current,
  /// A file the loader reads raw as a request of its own (`load_tex_definitions`'s `own_request`), by that request.
  Own(String),
}

thread_local! {
  /// What is being read now, innermost last ([`FileRead`]).
  static FILE_READS: std::cell::RefCell<Vec<FileRead>> =
    const { std::cell::RefCell::new(Vec::new()) };
}

/// [`FILE_READS`]' entry for one raw read, popped when the read ends however it ends.
struct RawReadGuard;
impl RawReadGuard {
  fn enter(own_request: Option<&str>) -> Self {
    let read = own_request.map_or(FileRead::Current, |request| {
      FileRead::Own(request.to_string())
    });
    FILE_READS.with(|reads| reads.borrow_mut().push(read));
    RawReadGuard
  }
}
impl Drop for RawReadGuard {
  fn drop(&mut self) { let _ = FILE_READS.try_with(|reads| reads.borrow_mut().pop()); }
}

/// The file request the innermost binding now loading answers, with its extension (`epsf.sty` for `\usepackage{epsf}`
/// and for `\input epsf.sty`, `epsf.tex` for `\input epsf`): the file TeX would read, which a binding serving several
/// spellings of one file may need to tell apart where `\@currname`/`\@currext` cannot, an `\input` leaving them unset
/// (epsf_sty.rs `epsf_resets_globally`; 0906.1361, astro-ph0006390, astro-ph0109126, astro-ph0410051,
/// astro-ph9701125). `None` outside a binding's load.
pub fn binding_request() -> Option<String> {
  BINDING_REQUESTS.with(|requests| requests.borrow().last().cloned())
}

/// Whether a class binding now loads under another class's binding (`LoadClass`: ieeeaccess.cls's binding loading
/// IEEEtran's): the innermost `.cls` request is a TeX class file other than the outermost (a binding's own helper
/// class, `ams_core`, is no file).
pub fn binding_class_is_derived() -> bool {
  let (first, last) = BINDING_REQUESTS.with(|requests| {
    let requests = requests.borrow();
    let mut classes = requests.iter().filter(|request| request.ends_with(".cls"));
    (classes.next().cloned(), classes.next_back().cloned())
  });
  first.is_some()
    && last.is_some_and(|last| Some(&last) != first.as_ref() && find_file(&last, None).is_some())
}

/// Whether the class binding now loading stands for a class file the paper ships (`papers_own_copy`): its page may be
/// another than the tree's the binding states (2107.09731's mnras.cls of 2015, 504pt in two of 240pt; TL's 508/244).
/// The file is the one the `\documentclass` argument names (`stand_in_copy_request`): `cls/mnras` is the paper's own
/// unless byte-identical to the tree's `mnras.cls`, as is any request with a directory part, found or not.
pub fn binding_class_is_papers_copy() -> bool {
  let last = BINDING_REQUESTS.with(|requests| {
    let requests = requests.borrow();
    requests
      .iter()
      .rev()
      .find(|request| request.ends_with(".cls"))
      .cloned()
  });
  last.is_some_and(|class| {
    let request = stand_in_copy_request(file_stem(&class));
    let request = if request.ends_with(".cls") {
      request
    } else {
      s!("{request}.cls")
    };
    let name = request.rsplit(['/', '\\']).next().unwrap_or(&request);
    match papers_own_copy(&request) {
      Some(copy) => !same_as_the_trees(name, &copy),
      None => name != request,
    }
  })
}

/// Is the paper's `copy` of `name` byte-identical to the tree's file (2308.00113's IEEEtran.cls v1.8b)? Then it is the
/// tree's. Without a tree file outside the paper's source (`kpsewhich`), or where either is no regular file, it is not.
pub fn same_as_the_trees(name: &str, copy: &str) -> bool {
  let Some(tree) = pathname::kpsewhich(&[name]).filter(|tree| !shipped_with_paper(tree)) else {
    return false;
  };
  let read = |path: &str| {
    std::fs::metadata(path)
      .is_ok_and(|meta| meta.is_file())
      .then(|| std::fs::read(path).ok())
      .flatten()
  };
  let copy = crate::binding::virtual_files::vfs_read(copy)
    .map(String::into_bytes)
    .or_else(|| read(copy));
  copy.is_some_and(|copy| read(&tree).is_some_and(|text| text == copy))
}

// Factor out handling and passing loading options from input_content,
// to simplify main routine
fn before_input_handle_options(
  options: &mut InputDefinitionOptions,
  prevname: &str,
  prevext: &str,
  name: &str,
  as_type: &str,
) -> Result<bool> {
  // Perl-faithful translation of Package.pm:2578-2591:
  //
  //   my $pushpop = LookupDefinition(T_CS('\@pushfilename'))
  //              && LookupDefinition(T_CS('\@popfilename'));
  //   if ($pushpop) {
  //     Digest(Tokens(T_CS('\@pushfilename'),
  //         T_BEGIN, T_END, T_BEGIN, T_END, T_BEGIN, Explode($name), T_END));
  //   } else {
  //     Digest(T_CS('\lx@pushfilename'));
  //   }
  //
  // The 3 trailing brace-arg pairs `{}{}{name}` feed
  // `\@expl@push@filename@aux@@` (which the dump's `\@pushfilename`
  // body chains into) — that aux takes 3 args. Without them it reads
  // 3 garbage tokens from the input stream, corrupting the
  // `\g__hook_name_stack_seq` push. Subsequent `\@popfilename`
  // then sees an empty/corrupt seq, fires `\msg_error:nn{hooks}{extra-pop-label}`,
  // whose `\use:e` (=`\edef`) chain expands `\q_no_value` and triggers
  // recursion-detect. See docs/sandbox_failures_SYNC_STATUS.md
  // "\q_no_value cascade" for the full investigation.
  let push_defined = lookup_definition(&T_CS!("\\@pushfilename"))?.is_some();
  let pop_defined = lookup_definition(&T_CS!("\\@popfilename"))?.is_some();
  let pushpop = push_defined && pop_defined;
  if pushpop {
    let mut pushtoks = vec![
      T_CS!("\\@pushfilename"),
      T_BEGIN!(),
      T_END!(),
      T_BEGIN!(),
      T_END!(),
      T_BEGIN!(),
    ];
    pushtoks.extend(Explode!(name));
    pushtoks.push(T_END!());
    digest(Tokens::new(pushtoks))?;
  } else {
    digest(T_CS!("\\lx@pushfilename"))?;
  }

  // For \RequirePackageWithOptions, pass the options from the outer class/style to the inner one.
  if let Some(with_options_to_pass) = options.withoptions.take()
    && !prevname.is_empty()
    && has_value(&s!("opt@{}.{}", prevname, prevext))
  {
    // Only pass those class options that are declared by the package!
    let mut topass = Vec::new();
    with_vecdeque("@declaredoptions", |vdq_opt| {
      if let Some(declared_options) = vdq_opt {
        for op in with_options_to_pass.into_iter() {
          if declared_options.iter().any(|x| {
            if let Stored::String(val) = x {
              arena::with(*val, |str| str == op)
            } else {
              false
            }
          }) {
            topass.push(op)
          }
        }
      }
    });
    if !topass.is_empty() {
      pass_options(name, as_type, topass)?;
    }
  }
  // Use letter-catcode (`ExplodeText`) for `\@currext` / `\@currname` so
  // they match `\@pkgextension`-style build-time-tokenized macros under
  // `\ifx`. Without this the catcodes diverge — `\@pkgextension` from a
  // compile-time `DefMacro!("\\@pkgextension", "sty")` tokenizes "sty"
  // as letters (default LaTeX catcode 11), but the previous `Explode!`
  // used here produces OTHER catcode tokens, so kvoptions's
  // `\ifx\@currext\@pkgextension` always returned false — vendor
  // `\PackageError{kvoptions}{\ProcessLocalKeyvalOptions is intended
  // for packages only}` then fired on every package that uses kvoptions
  // (rerunfilecheck reaches this via the hyperref backend `.def` chain).
  // Witnesses: arXiv:cond-mat/9611206, math/9904040, math/9904041.
  def_macro(
    T_CS!("\\@currname"),
    None,
    Tokens!(ExplodeText!(name)),
    None,
  )?;
  def_macro(
    T_CS!("\\@currext"),
    None,
    Tokens!(ExplodeText!(as_type)),
    None,
  )?;
  // latex.ltx:18829, at the start of a package's or class's load only: babel names a language file's language by it
  // (french.ldf:33 `\LdfInit\CurrentOption`). Not in `reset_options`, which also ends a load (:18801): what the file
  // left stands there.
  if matches!(as_type, "sty" | "cls") {
    empty_current_option();
  }
  // reset options (Note reset & pass were in opposite order in LoadClass ????)
  reset_options()?;
  pass_options(name, as_type, options.options.clone())?;

  // Note which packages are pretending to be classes.
  if options.as_class {
    push_value("@masquerading@as@class", arena::pin(name))?;
  }
  let current_opt_val = with_vecdeque(&s!("opt@{}.{}", name, as_type), |vdq_opt| match vdq_opt {
    Some(vdq) => {
      // Both item shapes the option list carries: `String` (one option) and
      // `Strings` (a `--preload='[a,b]pkg'` / batched pass). The latter used to
      // be skipped, leaving `\opt@<pkg>` EMPTY for preload options — harmless
      // while `process_options` read the list, fatal once it reads the macro
      // (latex.ltx `\@ptionlist`): `rawstyles` silently off.
      let mut pieces: Vec<String> = Vec::new();
      for x in vdq.iter() {
        match x {
          Stored::String(val) => pieces.push(arena::with(*val, |str| str.to_string())),
          Stored::Strings(vals) => {
            for val in vals.iter() {
              pieces.push(arena::with(*val, |str| str.to_string()));
            }
          },
          _ => {},
        }
      }
      pieces.join(",")
    },
    None => String::new(),
  });
  // Standard-catcode tokenization for the stored option list (as the
  // `\@raw@opt@` sibling above): real LaTeX stores the `\usepackage[...]`
  // ARGUMENT tokens, so alphabetic chars are LETTER (catcode 11) and `{`/`}`
  // group. kvoptions/keyval `\setkeys` then binds a `\DeclareString-Option`
  // value (e.g. `\axp@bibliography`) from these tokens, and packages
  // validate it with the catcode-SENSITIVE `ifthen` `\equal` (or `\ifx`):
  // `Explode!` (all OTHER) made `\equal{\axp@bibliography}{common}`
  // spuriously fail and apxproof raised `unsupported option
  // bibliography=common` (witness docs/known_crashes — gdsm.tex, apxproof +
  // biblatex). `ExplodeText!` fixed the letters but left `{`/`}` as OTHER,
  // so a braced value with commas fell apart in every brace-aware consumer:
  // l3clist split `thesis={type=dr,dr=rernat}` at its inner comma
  // (URspecialopts `\clist_set:cx {…}{\@ptionlist{…}}`; witness
  // DEMO-TUDaPhD, `\department`/`\affidavit` undefined because
  // tudathesis.cfg was never input) and xkeyval's `\ProcessOptionsX` read
  // `stylemods={mcols,bookindex}` as the style `glossary-{mcols.sty`
  // (glossaries-extra.sty:811 `\@for`; witness glossaries-user). Guard:
  // `perfect_kernel_batch53::opt_macro_keeps_braced_option_values`.
  def_macro(
    T_CS!(s!("\\opt@{}.{}", name, as_type)),
    None,
    zapped_options(current_opt_val)?,
    None,
  )?;
  Ok(pushpop)
}

/// The option list stored in `\opt@<file>`: latex.ltx:18514-18517 `\protected@xdef` of `\zap@space#2 \@empty`. Under
/// the kernel's `\zap@space` (sect01.rs keeps a copy, `\lx@kernel@zap@space`) that is `zap_space`; a package that lets
/// its own `\zap@space` around a load is honored by expanding the list as latex.ltx does: tikz-timing.sty:2331-2341
/// `\let\zap@space\tikztiming@zap@space` (`#1 \@empty{#1}`, the list as given) around `\RequirePackage[…]{tikz-timing-…}`,
/// so `\usetikztiminglibrary[rising arrows]{clockarrows}` stores `rising arrows`, the key the library declares (witness
/// 2409.18120; the zapped `risingarrows` was an unknown key). Guard
/// `perfect_kernel_batch79x::a_package_zap_space_keeps_the_option_spaces`. `\ExecuteOptions` zaps its list too (:18610).
pub fn zapped_options(options: String) -> Result<Tokens> {
  if options.is_empty() || x_equals(&T_CS!("\\zap@space"), &T_CS!("\\lx@kernel@zap@space")) {
    return Ok(crate::mouth::tokenize_internal(TeXString::assembled(
      zap_space(&options),
    )));
  }
  let mut list = vec![T_CS!("\\zap@space")];
  list.extend(crate::mouth::tokenize_internal(TeXString::assembled(options)).unlist());
  list.extend([T_SPACE!(), T_CS!("\\@empty")]);
  do_expand(Tokens::new(list))
}

/// The options `file` was given, each as its `\ProcessOptions` reads it, without its spaces (`option_key`): `11 pt` is
/// `11pt` (1710.06327, 2112.08222). The State list keeps them as given, for the bindings that read a key's value from it.
pub fn processed_options(file: &str) -> Vec<String> {
  with_vecdeque(&s!("opt@{file}"), |list| {
    let mut options = Vec::new();
    for item in list.into_iter().flatten() {
      match item {
        Stored::String(option) => options.push(arena::with(*option, option_key)),
        Stored::Strings(all) => options.extend(all.iter().map(|o| arena::with(*o, option_key))),
        _ => {},
      }
    }
    options
  })
}

/// latex.ltx:18695-18698 `\zap@space`, as latex.ltx:18517/18757 apply it to the option list stored in `\opt@<file>`
/// (`\zap@space#2 \@empty`): every space outside braces goes — the delimiter `#1 ` does not see a space inside a
/// group — so `share counter=true` is stored `sharecounter=true`, the name l3keys2e looks up for a key an expl3 package
/// declared as `share counter` (spaces are ignored under `\ExplSyntaxOn`; witness 2607.15530, its pomegranate.sty).
/// `\@raw@opt@<file>` keeps the list as given. A control space (`\ `) is a control sequence, not a space, and stays, as
/// does the space ending a control word (no token: it keeps the word apart when the list is tokenized again).
/// Guard `perfect_kernel_batch70b::opt_macro_drops_spaces_as_zap_space`.
fn zap_space(options: &str) -> String {
  let mut zapped = String::with_capacity(options.len());
  let mut depth = 0usize;
  let mut escaped = false;
  let mut control_word = false;
  for c in options.chars() {
    if escaped {
      escaped = false;
      control_word = c.is_ascii_alphabetic();
      zapped.push(c);
      continue;
    }
    if control_word && c.is_ascii_alphabetic() {
      zapped.push(c);
      continue;
    }
    let ends_word = std::mem::take(&mut control_word);
    match c {
      '\\' => escaped = true,
      '{' => depth += 1,
      '}' => depth = depth.saturating_sub(1),
      ' ' | '\t' | '\n' | '\r' if depth == 0 && !ends_word => continue,
      _ => {},
    }
    zapped.push(c);
  }
  zapped
}

/// One option as latex.ltx stores and compares it: space-zapped ([`zap_space`]), as `\@pass@ptions` stores
/// `\opt@<file>` (latex.ltx:18517), `\@if@pti@ns` reads a repeat load's list (:18431) and `\documentclass` stores
/// `\@classoptionslist` (:18717). Perl compares the text as given (Package.pm:2580-2590). Guard
/// `perfect_kernel_batchgeomzap::a_repeat_load_compares_options_space_zapped`.
fn option_key(option: &str) -> String { zap_space(&trim_option(option)) }

/// An option without the blanks around it. A control space at its end is no blank: siunitx's `range-phrase = \ --\ `
/// kept a lone backslash, which took the comma after it (2409.01376).
pub fn trim_option(option: &str) -> String {
  let option = option.trim_start();
  let trimmed = option.trim_end();
  if trimmed.len() < option.len() && escapes_next(trimmed) {
    s!("{trimmed} ")
  } else {
    trimmed.to_string()
  }
}

/// Whether the character after `text` belongs to a control symbol: an odd number of backslashes ends it.
pub fn escapes_next(text: &str) -> bool {
  (text.len() - text.trim_end_matches('\\').len()) % 2 == 1
}

/// configuration for input of a TeX source (content files mostly)
#[derive(Debug, Default, Clone)]
pub struct InputOptions {
  pub noerror:    bool,
  pub reloadable: bool,
  pub file_type:  Option<String>,
  /// LaTeX's `\input{…}` (`\@iinput`, `\InputIfFileExists`): a content file runs the file hooks around it
  /// (`input_content_with_file_hooks`); TeX's `\@@input` runs none.
  pub file_hooks: bool,
}

/// Input for cases when the file (or data)
/// is plain TeX material that is expected to contribute content
/// to the document (as opposed to pure definitions).
///
/// A Mouth is opened onto the file, and subsequent reading
/// and/or digestion will pull Tokens from that Mouth until it is
/// exhausted, or closed.
///
/// In some circumstances it may be useful to provide a string containing
/// the TeX material explicitly, rather than referencing a file.
/// In this case, the `literal` pseudo-protocal may be used.
pub fn input_content(request: &str, options: InputOptions) -> Result<()> {
  let filepath = find_file(request, None);
  match filepath {
    // TODO: type => $options{type}, noltxml => 1
    Some(path) => load_tex_content(&path, options),
    None => {
      // Perl Package.pm L2227-2233: `if (FindFile(...)) { loadTeXContent(...); }
      // elsif (!$options{noerror}) { Error('missing_file', $request, ..., ...); }`
      // Recoverable Error, NOT Fatal. Pre-fix, the Rust port emitted a
      // `fatal!(Package, MissingFile)` that terminated the conversion on any
      // missing-but-non-critical input — over-fatal-izing relative to Perl.
      if !options.noerror {
        Error!(
          "missing_file",
          request,
          format!("Can't find TeX file {request}")
        );
      }
      Ok(())
    },
  }
}

/// LaTeX file substitution (latex.ltx:19677-19716 `\declare@file@substitution`,
/// applied by `\set@curr@file` → `\__filehook_file_subst_begin:nnn`,
/// latex.ltx:19785-19810): `\input`, `\InputIfFileExists` and friends read
/// the REPLACEMENT when a `\@file-subst@<name><ext>` macro exists. The key
/// is the request's basename (the directory is dropped on both sides,
/// `\use_ii_iii:nnn`) with `.tex` supplied for a missing extension
/// (`\__filehook_subst_empty_name_chk:NN`); the value is the composed
/// replacement name. A chain that comes back to a name it has met is the
/// kernel's "File loop!" (latex.ltx:19808-19816), and the request's own file is
/// read (pdflatex errs and reads none). Perl has no such step (its `\input` binding
/// bypasses `\set@curr@file`, Package.pm:2248-2270), so it re-reads the
/// ORIGINAL file: tikzlings-doc.tex:73-75 substitutes each animal `.sty` by
/// the `\jobname.cif` its comment harvester just wrote and `\input`s it —
/// without the substitution the raw `.sty` re-executes in the document body
/// (`\RequirePackage` "only in the preamble", `@threeD` text leaks) and the
/// per-animal documentation is lost. Guard:
/// `perfect_kernel_batch52::input_honors_file_substitution`.
pub fn substitute_file_request(request: &str) -> Result<Option<String>> {
  // (the request's directory is dropped, a replacement's is part of the next name: `src/x.sty` for `x.sty` ends there,
  // 2610.38972)
  let with_extension = |name: &str| {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    if base.contains('.') {
      name.to_string()
    } else {
      s!("{name}.tex")
    }
  };
  let mut met = vec![with_extension(
    request.rsplit(['/', '\\']).next().unwrap_or(request),
  )];
  let mut result = None;
  loop {
    let key = &met[met.len() - 1];
    let cs = T_CS!(s!("\\@file-subst@{key}"));
    if lookup_definition(&cs)?.is_none() {
      return Ok(result);
    }
    let next = do_expand(cs)?.to_string().trim().to_string();
    if next.is_empty() {
      return Ok(result);
    }
    let next_key = with_extension(&next);
    if met.contains(&next_key) {
      Error!(
        "unexpected",
        "file_loop",
        s!("File loop! {key} replaced by {next}")
      );
      return Ok(None);
    }
    met.push(next_key);
    result = Some(next);
  }
}

/// The ten extensions whose every file an `\input` sends on the binding route (`input_definitions`: the binding ladder
/// and its version-strip fallback, Package.pm:2109-2135; `@` a letter in definitions, Package.pm:2287-2288); a request
/// splits at its last dot, so `pgfmath.code.tex` is a `tex`.
const BINDING_ROUTE_EXTENSIONS: &[&str] = &[
  "cls", "def", "fontmap", "ldf", "ltx", "lua", "plus", "pool", "sty", "tex",
];

/// Does an `\input{<stem>.<ext>}` take the binding route? Of another binding extension only an exactly bound name
/// does: a new extension's bindings reroute no other file of it (a class's `\makeatother\input{myopt.clo}` reads
/// under its catcodes, a missing `svcmp2.clo` is no `svcmp.clo`), and svjour's option files only for the class option
/// asking for them (`author_files::bound_only_for_a_copy`; guards `perfect_kernel_batchsvjourclo::*`).
fn takes_the_binding_route(stem: &str, ext: &str) -> bool {
  is_binding_extension(ext)
    && (BINDING_ROUTE_EXTENSIONS.contains(&ext)
      || (binding_exists(stem, ext)
        && !crate::binding::author_files::bound_only_for_a_copy(&s!("{stem}.{ext}"))))
}

/// This is essentially the `\input` equivalent
///
/// we are most likely expecting to get actual content,
/// (possibly with definitions included, as well)
/// but might actually be getting pure definitions,
/// (like a proper style file)
/// in which case we may really want to load a binding.
/// Note that generic style files (non-latex) often have a .tex extension.
pub fn input(request: &str, options: InputOptions) -> Result<()> {
  // A `"` quotes and is no part of a name, and then a name's surrounding blanks are no part of it either: l3file's
  // `\__kernel_file_name_sanitize:n` strips the quotes, then trims (expl3-code.tex:12431-12438), so pdflatex reads
  // `x;y.tex` for `\input{" x;y"}`, `\input{ x.tex}` and `\input{dir/x }` (tex.web §526 skips leading blanks too).
  // Perl's `Input` strips only a wrapping run of quotes and keeps the blanks (2109.01356 `\input{ data_table.tex}`,
  // 2509.24347 `\input{paper/encoding }`; KNOWN_PERL_ERRORS #1151, #425).
  let unquoted = request.replace('"', "");
  let clean_req: Cow<str> = Cow::Borrowed(unquoted.trim());
  let clean_req: Cow<str> = match substitute_file_request(&clean_req)? {
    Some(subst) => Cow::Owned(subst),
    None => clean_req,
  };
  // HEURISTIC! First check if equivalent style file, but only under very specific circumstances
  // if pathname_is_literaldata(request) {
  //   let (dir, name, ftype) = pathname_split(request);
  //   let file = name;
  //   if !ftype.is_empty() {
  //     file += format!(".{}",ftype);
  //   }
  //   let path;
  //   // Firstly, check if we are going to OVERRIDE the requested raw .tex file
  //   // with a latexml binding to a style file.
  //   if ((dir.is_empty() && (ftype.is_empty() || (ftype == "tex"))  // No SPECIFIC directory, but
  // a raw tex file.       // AND, in preamble; SHOULD be style file, OR also if we can't find the
  // raw file.     && (LookupValue!("inPreamble") || !FindFile(file))
  //     && (path = FindFile(name, type => 'sty', notex => 1))) { // AND there IS such a style file
  //     Info!("ignore", request, stomach.get_gullet(),
  //       s!("Ignoring input of tex {}, using package {} instead", request, name));
  //     RequirePackage!(name); // Then override, assuming we'll find name as a package file!
  //     return;
  //   }
  // }
  // // Next special case: If we were currently reading a "known" style or binding file,
  // // then this file, even if .tex, must also be definitions rather than content.!!(?)
  // Check for *.latexml source-level bindings first — these are always handled
  // as definitions regardless of INTERPRETING_DEFINITIONS state.
  // Mirrors Perl's automatic .latexml file loading mechanism.
  if clean_req.ends_with(".latexml") {
    return input_definitions(&clean_req, InputDefinitionOptions::default());
  }
  if lookup_bool_sym(crate::pin!("INTERPRETING_DEFINITIONS")) {
    // A reader that set `\everyeof` takes the file as a token list (eTeX §362; expl3's `\file_get:nnN`), not a
    // definitions load: OXIDIZED_DESIGN_DIVERGENCES #1029 (the TL 2026 format build's glyphtounicode.tex).
    if everyeof_is_set()
      && let Some(path) = find_file(&clean_req, None)
    {
      return read_as_token_list(&path);
    }
    // TeX's `\input` reads the file on every call; only `\usepackage` /
    // `\RequirePackage` load once (latex.ltx `\@ifl@aded`). Perl routes an
    // `\input` met while reading definitions to InputDefinitions
    // (Package.pm:2287-2288), whose loadTeXDefinitions skips a file already
    // read (:2363 `return if LookupValue($request.'_loaded') && !reloadable`).
    // tuenc-greek.def:126 re-inputs greek-fontenc.def with `\LastDeclaredEncoding`
    // = TU after lgrenc.def read it for LGR (`\usepackage[LGR,TU]{fontenc}`);
    // the skipped read left `\TU\greekscript` and `\TU\LGR@hiatus` undeclared,
    // so babel-greek's `\greekscript` fell back to textalpha's switch to LGR
    // (`\MakeUppercase{\'u}` → ϒ) and the uppercase hiatus lost its dialytika
    // (ΑΥΛΟΣ; greek-fontenc test-tuenc-greek, lualatex ΑΫΛΟΣ). A file read RAW
    // before is therefore read again; a binding stands for the whole package
    // and runs once per document, however often its file is `\input` (Perl
    // `loadLTXML`, Package.pm:2326-2328; the re-read never reaches the binding
    // dispatch, `reread` not `noltxml`: no `\@currname` directory
    // resolution). Guard: `greek_text::input_rereads_a_raw_definitions_file`.
    let reread_raw = |filename: &str| {
      lookup_bool(&s!("{filename}_raw_loaded")) && !lookup_bool(&s!("{filename}_loaded"))
    };
    // Split a binding extension off the request so input_definitions sees
    // (name, extension) — matches Perl Package.pm `FindFile` / `Input`
    // semantics. Without the split, `find_file_fallback` runs with
    // `ext_type=""` and reconstructs `"<base>."` (no extension), which
    // never matches a registered binding. Witness: hep-ph9911514 — the
    // raw-loaded `elsartwb.sty` issues `\input elsart12\@ptsize.sty` →
    // `\input{elsart12.sty}`; the version-strip fallback (elsart12 →
    // elsart) needs `ext_type="sty"` to reconstruct `"elsart.sty"` for
    // the binding lookup. Perl recovers `\ack` cleanly via this path; the
    // earlier Rust port dropped the extension and the fallback never
    // resolved.
    let has_dir = clean_req.contains('/') || clean_req.contains('\\');
    // (a file whose binding answers only in its absence, found, is read on the content route below as before its
    // binding existed: svjour.cls's `\InputIfFileExists{svepj.clo}`, `author_files::BOUND_WHERE_ABSENT`)
    if !has_dir
      && let Some((stem, ext)) = clean_req.rsplit_once('.')
      && takes_the_binding_route(stem, ext)
      && !crate::binding::author_files::file_replaces_binding(&clean_req)
    {
      let reread = reread_raw(&clean_req);
      return input_definitions(stem, InputDefinitionOptions {
        extension: Some(Cow::Owned(ext.to_string())),
        // A raw `.tex` is read again every time (see below); one whose binding has run is not, or pst-coil.tex's
        // second `\input pst-node.tex` ran pst-node's binding again, which then saved its own `\fnode@ii` wrapper:
        // "Infinite digestion loop" at the first `\fnode` (1211.4706, 1212.1021, 1302.5734, 1608.04872).
        reloadable: (ext == "tex" && !lookup_bool(&s!("{clean_req}_loaded"))) || reread,
        reread,
        ..InputDefinitionOptions::default()
      });
    }
    // A plain content `.tex` (no binding extension) is `\input` material
    // even while a `.sty`/`.cls` is being read: TeX re-reads it every time
    // (Perl `Input`/`loadTeXContent` likewise), so the once-only PACKAGE
    // guard (`already_handled`) must not apply. babel.sty:4210-4227 inputs
    // `babel-<lang>.tex` once per language occurrence; with french as BOTH a
    // class option and `main=french` the second read was skipped, its
    // `\BabelBeforeIni` descriptor never recorded, and french.ldf (→ `\og`,
    // `\ieme`) never loaded (paresse-fra; `\documentclass[french]{…}` +
    // `main=french`). Guard: `perfect_kernel_batch54::content_tex_reinput_during_definitions_rereads`.
    // It is read under the current catcodes, as TeX's `\input` reads. Only a request with a directory, with no binding
    // extension (`.txt`, none) or not bound (`.clo`, [`takes_the_binding_route`]) comes here: the branch above still
    // forces `@` to letter. The definitions mouth's forced `@`-letter broke CoverPage.sty:58-70, which makes `@` the
    // escape character and inputs `\jobname.BibTeX.txt` so that `@article{…}` runs `\article` — the cover page printed
    // "title undefined" (coverpage SimpleSample; Perl Package.pm:2287-2288 + Mouth.pm:98-100 alike). Inside a package
    // `@` is already a letter, so only a package that changed it sees the difference.
    // Guard: `perfect_kernel_batch61::input_from_a_package_keeps_the_catcodes`.
    let is_plain_tex = clean_req.ends_with(".tex") || !clean_req.contains('.');
    let reread = reread_raw(&clean_req);
    return input_definitions(&clean_req, InputDefinitionOptions {
      reloadable: is_plain_tex || reread,
      reread,
      at_letter: false,
      ..InputDefinitionOptions::default()
    });
  }
  // Perl Package.pm L2109-2113: FindFile_aux checks for `"$file.ltxml"` in
  // $ltxml_paths BEFORE consulting raw TeX paths. In Rust the bindings are
  // compile-time dispatch tables rather than on-disk .ltxml files, so the
  // equivalent check is: if a binding dispatcher responds to `<name>.tex`,
  // load it (matching `\input harvmac` → `harvmac.tex.ltxml` preference
  // over a local `harvmac.tex`). Skip when the request carries a directory
  // (explicit local path).
  // Under `\everyeof` the file itself is read, never a binding (#1029; `\file_get:nnN{ltluatex}`, revWIN1).
  let binding_loaded = !everyeof_is_set() && {
    let has_dir = clean_req.contains('/') || clean_req.contains('\\');
    // Perl Package.pm:2109-2113 + 2255-2270: when `\input{name}` or
    // `\input{name.<ext>}` resolves to a known binding extension AND a
    // binding for `(name, ext)` is reachable, route to the binding
    // instead of the on-disk raw file. Without this, papers using
    // literal `\input{psfig.sty}` (common 1996-2005 idiom) fail because
    // TL2025 dropped the on-disk file even though Rust has the binding.
    //
    // Extensions handled dynamically via `is_binding_extension`: any
    // extension registered by `latexml_package` or `latexml_contrib`
    // (cls / sty / def / fontmap / ldf / ltx / lua / pool / tex /
    // code.tex / ...) is admitted, gating out `\input{foo.eps}`-style
    // content paths.
    //
    // For .tex / no-extension paths we still use `load_binding` (exact
    // dispatch lookup on `<name>.tex`) — a `<name>.tex` request is
    // semantically "include this content", so suffix-stripping fallback
    // (e.g. `mysetup.tex` → `setup.tex.ltxml`) would surprise more than
    // it helps.
    //
    // For .sty / .cls / .def / etc — the binding-extension cases — we
    // route through `input_definitions`, which gives us the full Step
    // 1 → Step 3 → Step 4 ladder including `find_file_fallback`'s
    // version-suffix strip. This is what makes `\input{psfig.sty}`
    // pick up `psfig_sty.rs` AND a versioned `\input{<pkg>2.sty}` fall back to
    // `<pkg>_sty.rs` exactly as Perl Package.pm:2266 does via
    // `RequirePackage($name)`.
    if !has_dir {
      let ext = clean_req.rsplit('.').next().unwrap_or("");
      let no_ext = ext == clean_req.as_ref();
      if no_ext || ext == "tex" {
        let tex_name = if ext == "tex" {
          clean_req.to_string()
        } else {
          s!("{}.tex", clean_req)
        };
        let stand_in = crate::binding::author_files::stands_in_for_an_author_file(&tex_name);
        let stem = tex_name.strip_suffix(".tex").unwrap_or(&tex_name);
        let stood_in = stand_in
          .then(|| super::own_file::stood_in_file(stem, stem, "tex"))
          .flatten();
        let own_file = super::own_file::own_file_beside(stood_in.as_ref(), stem, "tex");
        if let Some(why) = &own_file {
          Info!("provide", &tex_name, s!("The paper's {tex_name} {why}"));
        }
        let loaded = own_file.is_none() && {
          let _stand_in = stand_in.then(crate::definition::origin::StandInLoadGuard::new);
          // (its name, for the packages its load loads first, as a package or class stand-in's: mssymb.tex's
          // amsfonts and amssymb, `<file>:loaded_by_stand_in`; guard
          // `perfect_kernel_batch77w::tex_stand_in_names_its_package_loads`)
          let _stand_in_name = stand_in.then(|| StandInBindingName::enter(file_stem(stem)));
          load_binding(&tex_name)?.is_some() || load_external_binding(&tex_name)?.is_some()
        };
        if loaded && stand_in {
          read_stand_in_copy(stem, stem, "tex", false, stood_in, false)?;
        }
        loaded
      } else if takes_the_binding_route(
        clean_req.rsplit_once('.').map_or("", |(stem, _)| stem),
        ext,
      ) && !(lookup_catcode('%') != Some(Catcode::COMMENT)
        && find_file(&clean_req, None).is_some())
      {
        // Not while `%` is ignored or other: doc.sty:895-897 `\DocInput{#1}` is
        // `\MakePercentIgnore\input{#1}\MakePercentComment`, reading the raw
        // file as its documentation, which a binding (standing in for the
        // package's definitions) does not carry. frankenstein/newclude.tex:65
        // `\DocInput{newclude.sty}` came out empty (recall 1.1 %) because the
        // Rust-only newclude_sty.rs answered, where its binding-less siblings
        // typeset (attrib 93 %, compsci 98 %, sweep 120). `\usepackage` does not
        // come here, so the binding still serves the package.
        // Route through input_definitions for fallback-aware dispatch.
        // The `name` arg expects no extension, so split it off.
        let name = clean_req
          .strip_suffix(&format!(".{}", ext))
          .unwrap_or(&clean_req)
          .to_string();
        // `notex: true` — only BINDING dispatch here (compiled, external,
        // version-strip fallback). A raw on-disk file must instead fall
        // through to the content path below, which reads it under the
        // CURRENT catcodes like real TeX's `\input`. The definitions
        // mouth forces `@`=letter (mouth.rs at_letter), which corrupted
        // doc.sty's `\CharacterTable` self-check on every
        // `\DocInput{<name>.sty}` re-read: the stored table (built after
        // doc.sty L834 \makeatother) has `\@` as control SYMBOL + space,
        // the @-letter re-read tokenizes `\@` as a control WORD that
        // swallows the spaces, and the L827 \ifx fails — "Character
        // table corrupted" ×11 docs (frankenstein bundle, pkgloader,
        // whose own log had the A/B: definitions-path load corrupted,
        // content-path load of the SAME file correct). Perl passes only
        // by skipping the re-read entirely (Package.pm L2265
        // reloadable=false) and thereby drops the documentation body.
        let result = input_definitions(&name, InputDefinitionOptions {
          extension: Some(Cow::Owned(ext.to_string())),
          noerror: true,
          reloadable: true,
          notex: true,
          ..InputDefinitionOptions::default()
        });
        // input_definitions returns Err on not-found with noerror=true;
        // treat that as "binding not loaded, fall through to raw".
        result.is_ok()
      } else {
        false
      }
    } else {
      false
    }
  };
  if binding_loaded {
    Ok(())
  } else if let Some(path) = find_file(&clean_req, None) {
    // Found something plausible. Perl Package.pm:2289-2302 routes a
    // `pathname_is_raw` non-`.tex` file (sty/cls/def/…) to
    // `loadTeXDefinitions` — `@`=letter, text suppressed and, because
    // `\input` passes no `reloadable`, a SECOND `\input`/`\DocInput` of the
    // same file is a no-op (its `_loaded` gate). Real TeX's `\input` always
    // reads the file as CONTENT under the current catcodes, and that is what
    // we do (batches 7/52): tikzlings-doc.tex:60-72 harvests each animal
    // `.sty` line-by-line through `\tex_input:D` under `\c_other_cctab`, and
    // doc.sty's `\DocInput{X.sty}` typesets X's documentation body — both
    // are content in pdflatex and nothing in Perl. The frankenstein manuals'
    // doc bodies (`\cs\attrib` examples, attrib.tex:43/63) do run here and
    // still error (PLANS P66) where Perl skips the whole body. Guards:
    // `input_routing_and_bbx::document_body_sty_input_is_content_catcodes`,
    // `perfect_kernel_batch52::input_rereads_loaded_sty`.
    input_content_with_file_hooks(&clean_req, &path, options)
  } else {
    // Perl heuristic: if the file has no directory, and is a .tex or no extension,
    // try loading it as definitions (which checks for binding dispatchers).
    // This handles cases like \input tcilatex where tcilatex.tex.ltxml exists.
    let has_dir = clean_req.contains('/') || clean_req.contains('\\');
    let ext = clean_req.rsplit('.').next().unwrap_or("");
    let is_tex_like = ext == clean_req.as_ref() || ext == "tex"; // no extension or .tex
    if !has_dir && is_tex_like {
      // Try loading as a .tex binding (e.g. tcilatex → tcilatex.tex)
      let tex_name = if ext == "tex" {
        clean_req.to_string()
      } else {
        s!("{}.tex", clean_req)
      };
      if load_binding(&tex_name)?.is_some() {
        return Ok(());
      }
    }
    // Couldn't find anything?
    note_status(LogStatus::Missing, Some(request));
    Error!(
      "missing_file",
      request,
      s!("Can't find TeX file {}", request)
    );
    Ok(())
  }
}

/// The assignment of a file's names (`\CurrentFile`, `\CurrentFilePath` and their `Used` twins) for `request`, and its
/// name: `\__filehook_file_parse_full_name:nN`, the directory without its last `/`, the name with `.tex` when the
/// request has no extension, each a string as `\file_parse_full_name:nN` makes it (`outer_text.tex`'s `_` no
/// subscript).
pub fn file_hook_names(request: &str) -> (Vec<Token>, String) {
  let (dir, base) = match request.rsplit_once('/') {
    Some((dir, base)) => (dir, base),
    None => ("", request),
  };
  let name = if base.contains('.') {
    base.to_string()
  } else {
    s!("{base}.tex")
  };
  let mut set = vec![T_CS!("\\@expl@@@filehook@file@pop@assign@@nnnn")];
  for part in [dir, &name, dir, &name] {
    set.push(T_BEGIN!());
    set.extend(Explode!(part));
    set.push(T_END!());
  }
  (set, name)
}

/// `code` read with the internal catcodes, `\@`-letter (as the code above is written).
fn internal_tokens(code: String) -> Vec<Token> {
  crate::mouth::tokenize_internal(TeXString::assembled(code)).unlist()
}

/// latex.ltx:19646-19673 `\InputIfFileExists`, around a content file LaTeX's `\input{…}` reads (`\@iinput`; TeX's
/// `\@@input` runs no hooks): the file's names are pushed on ltfilehook's stack and set (`\CurrentFile`,
/// `\CurrentFilePath` and their `Used` twins), `file/before` and `file/<name>/before` run, the file is read, its names
/// are set again for `file/<name>/after` and `file/after`, and the stack pops back to the enclosing file's. The before
/// part runs ahead of the file's tokens in its own input level, the after part where the file ends
/// ([`input_file_ended`]). Package and class loads run the same hooks (`use_load_hooks`). Perl fires none (Package.pm
/// `Input`), so filehook's `file/before` code never ran and currfile's `\currfiledir` stayed the main file's inside an
/// `\input` file: 2110.08325's `\edef\path{\currfiledir}` + `\input{\path/settings}` read `/settings` (missing; its
/// TikZ figures undefined).
fn input_content_with_file_hooks(request: &str, path: &str, options: InputOptions) -> Result<()> {
  let assign = T_CS!("\\@expl@@@filehook@file@pop@assign@@nnnn");
  if !options.file_hooks || !load_hooks_active(request)? || lookup_definition(&assign)?.is_none() {
    return load_tex_content(path, options);
  }
  let (set, name) = file_hook_names(request);
  let pop = lookup_definition(&T_CS!("\\@expl@@@filehook@file@pop@@"))?.is_some();
  let push = lookup_definition(&T_CS!("\\@expl@@@filehook@file@push@@"))?.is_some() && pop;
  load_tex_content(path, options)?;
  gullet::mark_file_hooks_mouth(gullet::FileHooksEnd {
    request: request.to_string(),
    pop:     push,
  });
  let mut before = Vec::new();
  if push {
    before.push(T_CS!("\\@expl@@@filehook@file@push@@"));
  }
  before.extend(set);
  before.extend(internal_tokens(s!(
    "{}{}",
    use_hook("file/before", false),
    use_hook(&s!("file/{name}/before"), false)
  )));
  gullet::unread_expansion(Tokens::new(before));
  Ok(())
}

/// `\InputIfFileExists`' code after `\@@input` (latex.ltx:19670-19673, :19655), where a content file read with the
/// hooks ends ([`gullet::close_mouth`]): its names set again, `file/<name>/after`, `file/after`, the stack's pop. With
/// both hooks empty and the file at a real end, the names are popped here and no token is left
/// (OXIDIZED_DESIGN_DIVERGENCES #1196, DG D-48): as LaTeX before 2020-10 read `\InputIfFileExists`, nothing follows
/// the file, so a file ending a row (`a & b \\`) leaves the next `\hline`, `\toprule` or `\cline` at the row's start
/// (0908.0798, 1106.3602, 1710.05930); TL 2025's non-expandable pop opens a row there ("Misplaced \noalign"). Code in
/// a hook keeps TL 2025's reading.
pub fn input_file_ended(end: &gullet::FileHooksEnd, forced: bool) -> Result<()> {
  let (mut code, name) = file_hook_names(&end.request);
  let named = s!("file/{name}/after");
  let hooks_empty = [named.as_str(), "file/after"]
    .iter()
    .all(|hook| crate::binding::def::dialect::hook_use_tokens(hook, false).is_empty());
  let digest_now =
    hooks_empty && !forced && gullet::scanner_status() == gullet::ScannerStatus::Normal;
  if !digest_now {
    code.extend(internal_tokens(s!(
      "{}{}",
      use_hook(&named, false),
      use_hook("file/after", false)
    )));
  }
  if end.pop {
    code.push(T_CS!("\\@expl@@@filehook@file@pop@@"));
  }
  if digest_now {
    digest(Tokens::new(code))?;
  } else {
    gullet::unread_expansion(Tokens::new(code));
  }
  Ok(())
}

thread_local! {
  /// The files read raw as definitions in this conversion ([`load_tex_definitions`]), by canonical path: kept out of
  /// the state's tables, which the format dumps record (a host path there would tie a dump to its tree).
  static RAW_READ_PATHS: std::cell::RefCell<HashSet<String>> =
    std::cell::RefCell::new(HashSet::default());
}

/// The canonical form of `pathname` for [`RAW_READ_PATHS`].
fn canonical_path(pathname: &str) -> String {
  std::fs::canonicalize(pathname)
    .map(|path| path.to_string_lossy().into_owned())
    .unwrap_or_else(|_| pathname.to_string())
}

/// Has the file at `pathname` been read raw as definitions in this conversion ([`load_tex_definitions`])?
pub(crate) fn read_raw_already(pathname: &str) -> bool {
  let path = canonical_path(pathname);
  RAW_READ_PATHS.with(|paths| paths.borrow().contains(&path))
}

/// The files read raw as definitions in this conversion (`RAW_READ_PATHS`), canonical: the title-page check reads
/// them for the words the author wrote and the words a loaded class or package writes (latexml_engine
/// `base_utilities::frontmatter::title_page_check`). Rust-only.
pub fn raw_read_paths() -> Vec<String> {
  RAW_READ_PATHS.with(|paths| paths.borrow().iter().cloned().collect())
}

/// Is `pathname`, read raw as definitions, a class or a file of the document's own directory (a `filecontents` one too)?
fn is_own_raw_file(pathname: &str) -> bool {
  if pathname::is_literaldata(pathname) {
    return false;
  }
  if pathname.ends_with(".cls") || super::virtual_files::vfs_exists(pathname) {
    return true;
  }
  let directory = lookup_string("SOURCEDIRECTORY");
  !directory.is_empty()
    && std::fs::canonicalize(&directory).is_ok_and(|directory| {
      std::fs::canonicalize(pathname).is_ok_and(|path| path.starts_with(directory))
    })
}

/// [`crate::definition::origin::note_reading_own_file`] for a raw load, put back when it ends.
struct OwnFileGuard(bool);
impl OwnFileGuard {
  fn new(own: bool) -> Self { Self(crate::definition::origin::note_reading_own_file(own)) }
}
impl Drop for OwnFileGuard {
  fn drop(&mut self) { crate::definition::origin::note_reading_own_file(self.0); }
}

/// Forget the files read raw: a new conversion starts with none (`reset_thread_engine`).
pub fn reset_raw_read_paths() { RAW_READ_PATHS.with(|paths| paths.borrow_mut().clear()); }

/// The file a stand-in binding loaded as `name` answers, as the paper asked for it: the request a fallback answers
/// with this binding (`fallback_request` while `fallback_target` names it: `icml2026` → icml2025.sty, `mysvjour3` →
/// svjour3.cls, a path-prefixed class), else `name` (with the directory a basename-keyed binding's request had).
fn stand_in_copy_request(name: &str) -> String {
  let fallback_request = lookup_string("fallback_request");
  let fallback_target = lookup_string("fallback_target");
  let stem = |file: &str| file.rsplit(['/', '\\']).next().unwrap_or(file).to_string();
  if !fallback_request.is_empty() && stem(&fallback_target).eq_ignore_ascii_case(&stem(name)) {
    fallback_request
  } else {
    name.to_string()
  }
}

/// "A stand-in's copy provides" (OXIDIZED_DESIGN_DIVERGENCES #731; user ruling 2026-10-17): after a binding that
/// stands in for an author's file ([`crate::binding::author_files`]), or one a shipped file's declaration routed its
/// request to ([`provided_binding`]; user ruling 2026-10-20), has loaded, the copy of that file the paper ships
/// is read too, raw, at the same `\documentclass`/`\usepackage`/`\RequirePackage`/`\input` point, origin `File`. Its
/// definitions of names the binding owns hold only inside its own code ([`crate::state::note_copy_provides_assignment`]),
/// so for the document they act as `\providecommand`; the rest stand as TeX makes them — the copy's extras: 1309.5950's
/// aas_macros.sty `\kms`, `\lya`; 1805.06442 `\prx`; 2001.05519 `\cac`; 1406.5372's `\plotone`. Its
/// `\AtEndOfClass`/`\AtEndOfPackage` code runs at this load's end under the same rule
/// ([`crate::state::copy_provides_wrap`]), its document-time hooks are not registered
/// ([`crate::state::copy_provides_defers`]), a package or class it loads is a real load, the mode suspended for it
/// ([`input_definitions`]: bmvc2k.cls:139 `tabularx`, ws-rv9x6.cls's `ws-crop9x6`), a file it `\input`s is part of it
/// (svjour.cls's `.clo`, OXIDIZED_DESIGN_DIVERGENCES #744), its expl3 syntax ends with its load, and an Error in its own code stays
/// an Error (user ruling 2026-10-17). The copy is the file `request`.`ext` in the paper's source (the
/// document's directory, or a `{filecontents}` virtual file), never one of TeX Live's; one read raw already (by its
/// binding: arxiv.sty, cvpr.sty, pasj00.cls, … `InputDefinitions!`) is not read again. Perl never reads it: `FindFile`
/// prefers the `.ltxml` (Package.pm:2113-2133).
/// `stood_in`: what the copy is ([`super::own_file::stood_in_file`], asked before the binding was loaded).
/// `own_request`: a `\usepackage` or class load asked for it, not an `\input`, which leaves `\@currname` (2608.05601).
fn read_stand_in_copy(
  request: &str,
  binding: &str,
  ext: &str,
  in_expl3: bool,
  stood_in: Option<super::own_file::StoodIn>,
  own_request: bool,
) -> Result<()> {
  if request.is_empty() || ext.is_empty() {
    return Ok(());
  }
  let file = if request.ends_with(&s!(".{ext}")) {
    request.to_string()
  } else {
    s!("{request}.{ext}")
  };
  let Some(path) = papers_copy_requested(&file) else {
    return Ok(());
  };
  if read_raw_already(&path) || lookup_bool(&s!("{file}_raw_loaded")) {
    return Ok(());
  }
  // (a copy whose declaration routed its request here is the file by that declaration: [`provided_binding`]; the
  // text names its binding declares are its own, as the real class's: `state::routed_copy_text_name_yields`,
  // OXIDIZED_DESIGN_DIVERGENCES #731 rule 14, 1402.7103)
  let routed = loading_for_a_provides_route(binding);
  if !routed
    && super::author_files::is_a_paper_copy_read(file.rsplit(['/', '\\']).next().unwrap_or(&file))
    && lookup_bool(&s!("{}.{ext}:copy_unread", file_stem(binding)))
  {
    return Ok(());
  }
  if !routed {
    use super::own_file::StoodIn;
    match stood_in {
      Some(StoodIn::Copy(why)) => Info!(
        "provide",
        &file,
        s!("The paper's {file} {why}: read as the file its binding stands in for")
      ),
      Some(StoodIn::Unread(why) | StoodIn::Own(why)) => {
        Info!(
          "provide",
          &file,
          s!("The paper's {file} {why}: not the file its binding stands in for, not read")
        );
        return Ok(());
      },
      None => return Ok(()),
    }
  }
  let original = s!("{}.{ext}", file_stem(binding));
  if routed && lookup_bool(&s!("{original}:renamed_copy_unread")) {
    Info!(
      "provide",
      &file,
      s!("The paper's {file} is not read: the {original} binding reads the TeX tree's own file")
    );
    return Ok(());
  }
  if routed
    && let Some(text) = source_text(&path)
    && super::own_file::adds_nothing(&text, &original)
  {
    Info!(
      "provide",
      &file,
      s!(
        "The paper's {path} has the code lines of {original}: the binding answers for it, it is not read"
      )
    );
    // (the records of its read: a later request, or a search for what it requires, finds it loaded)
    assign_value(&s!("{file}_raw_loaded"), true, Some(Scope::Global));
    let _declared = RawReadGuard::enter(own_request.then_some(&file));
    return run_declaration_of(&text);
  }
  if routed && ext == "cls" && is_latex_base_class(binding) {
    return read_standard_class_derivative(&file, &path, in_expl3);
  }
  if routed {
    Info!(
      "provide",
      &file,
      s!("The paper's {file} is read after the {binding}.{ext} binding, as its stand-in's copy")
    );
  }
  let id = new_copy_provides_record(
    file.rsplit(['/', '\\']).next().unwrap_or(&file),
    file_stem(binding),
    routed,
  );
  use crate::definition::origin::{CopyProvidesGuard, DefinitionOrigin, OriginGuard};
  // (not a raw class read for K11, `\lx@class@loaded@raw`: the binding owns the title page)
  let _origin = OriginGuard::new(DefinitionOrigin::File);
  let _provides = CopyProvidesGuard::new(id);
  // (a class or package copy ends as a real class or package load ends: latex.ltx's `\@popfilename` restores the
  // syntax a `\ProvidesExplClass` turned on — fcs.cls:70, whose expl3 catcodes stayed on for the document and ate its
  // spaces, `\theta_` undefined: 2606.16349, 2308.11432; an `\input` copy restores nothing, as TeX's `\input`)
  load_tex_definitions(
    &file,
    &path,
    false,
    ext != "tex",
    in_expl3,
    ext != "tex",
    own_request,
  )
}

/// Is `class` one of LaTeX's own document classes — its file in the format's base distribution (TeX Live's
/// `tex/latex/base/`: article, report, book, letter, proc, slides, minimal), whose binding is LaTeXML's model of that
/// class: its text names and its structural markup?
///
/// Looked up in the TeX tree by its directory there (kpathsea's `latex/base/<class>.cls`), not by `find_file`, which
/// searches the paper's directory first: a paper that ships a self-named `article.cls` beside its derivative still
/// declares a LaTeX class (guard `perfect_kernel_batch77w::standard_class_derivative_beside_a_self_named_article`).
fn is_latex_base_class(class: &str) -> bool {
  let file = s!("latex/base/{}.cls", file_stem(class));
  pathname::kpsewhich(&[file.as_str()]).is_some_and(|path| {
    !shipped_with_paper(&path) && path.replace('\\', "/").contains("/tex/latex/base/")
  })
}

/// "A standard-class derivative is read as a raw class over its binding" (OXIDIZED_DESIGN_DIVERGENCES #731 rule 13;
/// user rulings 2026-10-20: the route stays, the bindings lose nothing). A class the paper ships that declares itself
/// one of LaTeX's own classes ([`is_latex_base_class`]: aip-cp.cls:24 `\ProvidesClass{article}`, 1506.04050,
/// 1604.08112; mf.cls, 0709.4467; antonio.cls, 1808.10740; HERON.cls, 1903.06504; mbook.cls, nucl-th0703058) is not
/// that class but a derivative of it: what it redefines patches the kernel's class. So after the binding has loaded
/// (its defaults: counters and their ids, the class options, `ltx-article.css`), the copy is read as a raw class is,
/// not in provides mode: an unlocked name it redefines stands as TeX makes it (its size file's `\normalsize`, so the
/// nominal font size; its `\thesection`; its contact setters); its `\newcommand` of a name the binding defined takes
/// over only a text name (`\refname`; `state::standard_class_binding_name`), never the binding's structural commands
/// (`\appendix`, book's `\frontmatter`: hep-ex0405054, math0301023), and its `\newcounter` of a counter the binding
/// declared keeps the binding's ids (`S1.F1`; `counter::dialect::new_counter`); a locked name is refused with the
/// records a raw class's takeover leaves — `\lx@dropped@<name>` and `<name>:redefined` — so the kernel's `\author`
/// appends each call (OXIDIZED_DESIGN #253) and replays the class's own setter (#482), its `\maketitle` deposits what
/// the frontmatter does not carry (#265), and the title-page stores reach the frontmatter (K11,
/// `\lx@class@loaded@raw` at the binding load's end). Under provides mode aip-cp's accumulating `\author[aff1]{…}`
/// kept only the last author (5 → 1) and its `\affil` list was lost, silently.
fn read_standard_class_derivative(file: &str, path: &str, in_expl3: bool) -> Result<()> {
  use crate::definition::origin::{CopyProvidesGuard, DefinitionOrigin, OriginGuard};
  Info!(
    "provide",
    file,
    s!("The paper's {file} derives from a LaTeX class: read as a raw class over its binding")
  );
  let _origin = OriginGuard::new(DefinitionOrigin::File);
  let _not_a_copy = CopyProvidesGuard::new(0);
  let setters_before = crate::binding::store_setters::snapshot()?;
  // (the binding loaded last is the standard class's, whose load just ended: its own names are the class's)
  let class_names = stand_in_last_load_names();
  let derivative = StandardClassDerivativeRead::enter(class_names);
  let class_read = crate::binding::store_setters::RawClassRead::begin();
  let read = load_tex_definitions(file, path, false, true, in_expl3, true, true);
  drop(class_read);
  drop(derivative);
  read?;
  crate::binding::store_setters::mark_raw(&setters_before)?;
  UNCLAIMED_RAW_CLASS_READS.set(UNCLAIMED_RAW_CLASS_READS.get() + 1);
  Ok(())
}

/// A standard-class derivative's read (`STANDARD_CLASS_DERIVATIVE`), popped however it ends: a panic a worker catches
/// would leave its class's names for the next paper's reads.
struct StandardClassDerivativeRead;

impl StandardClassDerivativeRead {
  fn enter(class_names: HashSet<SymStr>) -> Self {
    STANDARD_CLASS_DERIVATIVE.with(|reads| reads.borrow_mut().push(class_names));
    StandardClassDerivativeRead
  }
}

impl Drop for StandardClassDerivativeRead {
  fn drop(&mut self) {
    let _ = STANDARD_CLASS_DERIVATIVE.try_with(|reads| reads.borrow_mut().pop());
  }
}

/// A stand-in binding's name while its load runs (`STAND_IN_BINDINGS`): a package its load loads first records it
/// (`<file>:loaded_by_stand_in`), so that only the copy read after this binding takes that load as its own (a renamed
/// elsarticle.cls copy's `\RequirePackage[square]{natbib}`, 1811.10063).
struct StandInBindingName;

impl StandInBindingName {
  fn enter(name: &str) -> Self {
    STAND_IN_BINDINGS.with(|names| names.borrow_mut().push(name.to_string()));
    StandInBindingName
  }
}

impl Drop for StandInBindingName {
  fn drop(&mut self) { let _ = STAND_IN_BINDINGS.try_with(|names| names.borrow_mut().pop()); }
}

/// Is a standard-class derivative (`read_standard_class_derivative`) being read now, its own code (a file the paper
/// ships, `reading_author_file`) rather than a TeX Live file it loads? Its `\newcommand` of a name the standard class's
/// binding assigned defines it (`state::standard_class_binding_name`).
pub fn reading_standard_class_derivative() -> bool {
  STANDARD_CLASS_DERIVATIVE.with(|reads| !reads.borrow().is_empty()) && reading_author_file()
}

/// Is a standard-class derivative being read now ([`reading_standard_class_derivative`]), and did its standard class's
/// binding assign the name `key` in its own load (`state::stand_in_last_load_names` when the derivative's read began)?
/// Not a name a stand-in the derivative loads assigned, which LaTeX finds defined (guard
/// `perfect_kernel_batch77w::standard_class_derivative_defines_only_its_class_names`).
pub fn standard_class_binding_assigned(key: SymStr) -> bool {
  reading_standard_class_derivative()
    && STANDARD_CLASS_DERIVATIVE.with(|reads| {
      reads
        .borrow()
        .last()
        .is_some_and(|names| names.contains(&key))
    })
}

/// Is TeX's first load of `file` still due, only a part of it loaded: does the command its binding names in
/// `<file>_first_load_due` stand (caption's, after caption3 alone)?
fn first_load_is_due(file: &str) -> bool {
  // (`is_defined("")` is true: no mark, no first load due)
  let due = lookup_string(&s!("{file}_first_load_due"));
  !due.is_empty() && is_defined(&due)
}

/// Is a stand-in's copy `copy`'s request of `file` the load its binding made on the copy's behalf
/// (`<file>:loaded_by_stand_in`)?
fn is_copys_own_load(file: &str, copy: &str) -> bool {
  !copy.is_empty() && lookup_string(&s!("{file}:loaded_by_stand_in")).eq_ignore_ascii_case(copy)
}

/// A binding's own handler of the option `option` of a repeat load of `file` (`\lx@repeat@xcolor@table`), if it has one.
fn repeat_handler(file: &str, option: &str) -> Result<Option<Token>> {
  let package = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
  let handler = T_CS!(s!("\\lx@repeat@{package}@{option}"));
  Ok(lookup_definition(&handler)?.map(|_| handler))
}

/// The options passed to `file` since our load of it, where this request is TeX's first load, which reads `\opt@<file>`
/// (latex.ltx:18509-18526): all where its first load is due, else those with a handler. TeX throws them away at a true
/// repeat (:18752-18762): after the document's request, or where a file a binding stands for surely made the load.
fn passed_options_due(file: &str, copys_own_load: bool) -> Vec<String> {
  let key = s!("{file}_passed_after_load");
  let passed = lookup_string(&key);
  let mut passed: Vec<String> = passed.split(',').map(str::to_string).collect();
  let first_load_due = first_load_is_due(file);
  if !first_load_due {
    passed.retain(|option| matches!(repeat_handler(file, option), Ok(Some(_))));
  }
  if passed.iter().all(String::is_empty) {
    return Vec::new();
  }
  assign_value(&key, String::new(), Some(Scope::Global));
  let ours = ["requested_by_binding", "loaded_by_preload"];
  let unseen = first_load_due
    || (ours.iter().any(|by| lookup_bool(&s!("{file}:{by}")))
      && !lookup_bool(&s!("{file}:requested_by_document"))
      && (copys_own_load
        || !{
          let mut seen = HashSet::default();
          let requesters = lookup_string(&s!("{file}:requesters"));
          requesters
            .split(',')
            .any(|requester| surely_loads(requester, file, &mut seen))
        }));
  if unseen { passed } else { Vec::new() }
}

/// Keep the files the bindings now loading stand for as requesters of `file` (`<file>:requesters`), which
/// [`passed_options_due`] asks whether TeX made the load too.
fn note_requesters(file: &str) {
  let key = s!("{file}:requesters");
  let known = lookup_string(&key);
  let mut all: Vec<&str> = known.split(',').filter(|name| !name.is_empty()).collect();
  let requests = BINDING_REQUESTS.with(|requests| requests.borrow().clone());
  let requests: Vec<String> = requests
    .iter()
    .filter_map(|request| {
      let (stem, ext) = request.rsplit_once('.')?;
      let asked = stand_in_copy_request(stem);
      Some(s!(
        "{}.{ext}",
        asked.strip_suffix(&s!(".{ext}")).unwrap_or(&asked)
      ))
    })
    .collect();
  for request in &requests {
    if !all.contains(&request.as_str()) {
      all.push(request);
    }
  }
  assign_value(&key, all.join(","), Some(Scope::Global));
}

/// Does TeX load `package` wherever it reads `file`, whatever the options: a load outside every group and conditional of
/// its code, or of a file so loaded (beamer.cls by pgfcore.sty:13)? Not aa.cls's `\ifaa@referee\RequirePackage{xcolor}`
/// (2207.06442's copy:158).
fn surely_loads(file: &str, package: &str, seen: &mut HashSet<String>) -> bool {
  static LOAD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
      r"\\(RequirePackage|usepackage|LoadClass)(?:WithOptions)?\s*(?:\[[^\]]*\])?\s*\{([^\}]*)\}",
    )
    .unwrap()
  });
  if file.is_empty() || !seen.insert(file.to_string()) {
    return false;
  }
  let text = match papers_copy_requested(file) {
    Some(path) => source_text(&path),
    None => super::own_file::tree_text(file),
  };
  let Some(text) = text else { return false };
  let code = code_to_scan(&text);
  let loads: Vec<(usize, String)> = LOAD_RE
    .captures_iter(&code)
    .flat_map(|load| {
      let at = load.get(0).map_or(0, |load| load.start());
      let ext = if &load[1] == "LoadClass" {
        "cls"
      } else {
        "sty"
      };
      let names = load[2]
        .split(',')
        .map(|name| (at, s!("{}.{ext}", name.trim())));
      names.collect::<Vec<_>>()
    })
    .collect();
  let mut always_read = AlwaysRead::new(&code);
  let (own, others): (Vec<_>, Vec<_>) = loads.iter().partition(|(_, load)| load == package);
  own.iter().any(|(at, _)| always_read.holds(*at))
    || others
      .iter()
      .any(|(at, load)| always_read.holds(*at) && surely_loads(load, package, seen))
}

/// The code of a class or package file's `text` whose loads are looked for by their spelling, without what TeX skips.
fn code_to_scan(text: &str) -> String {
  // Perl L2776: `s/%[^\n]*\n//gs` — drop comment AND its trailing newline,
  // replacement is the empty string.
  // A comment on a last line without its newline is one too (Perl's pattern keeps it): a `{filecontents}` copy is
  // stored without that newline, so an edited-out `%\RequirePackage{algorithmic}` ending one was loaded (batch 67l,
  // repro icml_style_copy_without_algorithmic.tex).
  let without_comments = |text: &str| {
    let mut code = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, comment)) = rest.split_once('%') {
      code.push_str(before);
      rest = comment.split_once('\n').map_or("", |(_, next)| next);
    }
    code + rest
  };
  // `comment`-package block: `\begin{comment}…\end{comment}` is a verbatim-SKIP
  // environment, so a `\usepackage`/`\RequirePackage` inside it is NEVER loaded
  // by LaTeX. The dep-scan must not anticipate it. Same "more-robust than Perl"
  // rationale as the macro-def-body skip below. Witness 1901.05713: thesis.sty
  // has a commented-out `\usepackage{hyperref}` inside `\begin{comment}`, which
  // the scan otherwise loaded — tripping cleveref's "must be loaded after
  // hyperref" `\AtBeginDocument` order-check (hyperref appears loaded though the
  // author commented it out). `comment` doesn't nest, so a non-greedy match to
  // the first `\end{comment}` is correct.
  static COMMENT_ENV_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\\begin\s*\{comment\}.*?\\end\s*\{comment\}").unwrap());
  // BEYOND PERL (DIVERGENCES #333): a class written with CR-only line ends
  // (2402.17342's sn-jnl.cls) is one line to the comment pattern, which
  // needs `\n` — Perl's identical regex then strips no comment and loads every
  // commented-out `\usepackage`. TeX ends a line at either (web2c), so read it
  // as `\n`-ended first.
  let text = if text.contains('\r') {
    Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
  } else {
    Cow::Borrowed(text)
  };
  let code = without_comments(&text);
  without_iffalse(COMMENT_ENV_RE.replace_all(&code, ""))
}

/// What opens and closes groups and conditionals in the text of a file that is not run.
#[derive(Clone, Copy, PartialEq)]
enum Structure {
  Group,
  GroupEnd,
  Conditional,
  /// (a literal `\iffalse`)
  Skipped,
  Else,
  Fi,
}

/// What a command begins with, in text that is read by its characters.
const ESCAPE: char = '\\';

fn in_name(c: char) -> bool { c.is_ascii_alphabetic() || c == '@' }

/// Does `before` end in a command that takes the next one as a name: `\newif`, `\def`, `\string`, `\let`, `\let\a=`?
fn makes_a_name(before: &str) -> bool {
  fn last_command(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_end();
    let (rest, name) = text.split_at(text.trim_end_matches(in_name).len());
    Some((rest.strip_suffix(ESCAPE)?, name))
  }
  let before = before.trim_end();
  match last_command(before.strip_suffix('=').unwrap_or(before)) {
    Some((_, "newif" | "def" | "edef" | "gdef" | "xdef" | "string" | "let" | "endcsname")) => true,
    Some((rest, _)) => last_command(rest).is_some_and(|(_, name)| name == "let"),
    None => false,
  }
}

/// The [`Structure`] of `code` from `from` on, each piece with where it starts and ends. No conditional: the name another
/// command makes or copies (`\newif\ifx`, `\let\ifx\iffalse`), and a command with its branches in braces (`\ifthenelse{`).
fn structure_of(code: &str, from: usize) -> impl Iterator<Item = (usize, usize, Structure)> {
  let mut next = from;
  std::iter::from_fn(move || {
    loop {
      let at = next + code[next..].find([ESCAPE, '{', '}'])?;
      next = at + 1;
      match &code[at..next] {
        "{" => return Some((at, next, Structure::Group)),
        "}" => return Some((at, next, Structure::GroupEnd)),
        _ => {},
      }
      let rest = &code[next..];
      let name = &rest[..rest.find(|c| !in_name(c)).unwrap_or(rest.len())];
      // (a control symbol, `\{`: its one character)
      next += if name.is_empty() {
        rest.chars().next().map_or(0, char::len_utf8)
      } else {
        name.len()
      };
      let structure = match name {
        "else" => Structure::Else,
        "fi" => Structure::Fi,
        _ if !name.starts_with("if") => continue,
        _ => {
          let skipped = name == "iffalse";
          if makes_a_name(&code[..at]) || !skipped && code[next..].trim_start().starts_with('{') {
            continue;
          }
          if skipped {
            Structure::Skipped
          } else {
            Structure::Conditional
          }
        },
      };
      return Some((at, next, structure));
    }
  })
}

/// `code` without the branches of its literal `\iffalse`s, which TeX skips to their `\else` or `\fi` (tex.web §494, §500).
/// A branch that is no whole one here (braces not balanced, no end) stays.
fn without_iffalse(code: Cow<str>) -> String {
  let Some(last) = code.rfind(r"\iffalse") else {
    return code.into_owned();
  };
  let mut kept = String::with_capacity(code.len());
  let mut copied = 0;
  for (at, start, piece) in structure_of(&code, 0).take_while(|(at, ..)| *at <= last) {
    if at < copied || piece != Structure::Skipped {
      continue;
    }
    let (mut groups, mut conditionals) = (0i32, 0u32);
    let end = structure_of(&code, start).find(|(_, _, piece)| {
      match piece {
        Structure::Group => groups += 1,
        Structure::GroupEnd => groups -= 1,
        Structure::Fi | Structure::Else if conditionals == 0 => return true,
        Structure::Fi => conditionals -= 1,
        Structure::Else => {},
        Structure::Conditional | Structure::Skipped => conditionals += 1,
      }
      groups < 0
    });
    if let Some((end, ..)) = end
      && groups == 0
    {
      kept.push_str(&code[copied..start]);
      copied = end;
    }
  }
  kept.push_str(&code[copied..]);
  kept
}

/// Where TeX reads `code` ([`code_to_scan`]'s) whatever the options: outside every group and every conditional but an
/// `\iffalse`'s own `\else`. One walk, as far as the last place asked for, notes where that ends and begins again.
struct AlwaysRead<'a> {
  pieces:  Box<dyn Iterator<Item = (usize, usize, Structure)> + 'a>,
  open:    Vec<Structure>,
  /// (in order: the first ends what the file's start begins)
  changes: Vec<usize>,
  walked:  usize,
}

impl<'a> AlwaysRead<'a> {
  fn new(code: &'a str) -> Self {
    AlwaysRead {
      pieces:  Box::new(structure_of(code, 0)),
      open:    Vec::new(),
      changes: Vec::new(),
      walked:  0,
    }
  }

  /// Is the place `at` such a one?
  fn holds(&mut self, at: usize) -> bool {
    while self.walked < at {
      let Some((place, _, piece)) = self.pieces.next() else {
        self.walked = usize::MAX;
        break;
      };
      self.walked = place;
      let was_read = self.is_read();
      self.pass(piece);
      if self.is_read() != was_read {
        self.changes.push(place);
      }
    }
    self.changes.partition_point(|change| *change < at) % 2 == 0
  }

  fn is_read(&self) -> bool { self.open.iter().all(|piece| *piece == Structure::Else) }

  /// (a `}` closes what was opened in its group)
  fn pass(&mut self, piece: Structure) {
    let open = &mut self.open;
    match piece {
      Structure::GroupEnd => while open.pop().is_some_and(|last| last != Structure::Group) {},
      Structure::Fi if open.last().is_some_and(|last| *last != Structure::Group) => {
        open.pop();
      },
      Structure::Fi => {},
      Structure::Else if open.last() == Some(&Structure::Skipped) => {
        open.pop();
        open.push(Structure::Else);
      },
      Structure::Else => {},
      Structure::Group | Structure::Conditional | Structure::Skipped => open.push(piece),
    }
  }
}

/// A compiled binding's load of `file` that the real file it stands for makes too (elsarticle.cls:1243, acmart.cls:300,
/// jmlr.cls:150, jheppub.sty:37): the file's own, so a document's later repeat with other options is LaTeX's "Option
/// clash" (`apply_repeat_options`). The binding records it only where the paper ships no copy of that file or one
/// that makes the same load (`shipped_class::shipped_copy_makes_load`): a copy loading it otherwise or not at all
/// leaves the binding's early load, and the document's options apply (elsarticle.cls copies: 2105.06643
/// `[authoryear]`, 2206.02837 none, 2402.13480 `[numbers,sort&compress]`; 2209.10785's cidr.cls, an acmart.cls copy
/// without natbib).
pub fn record_load_as_the_files_own(file: &str) {
  assign_value(
    &s!("{file}:requested_by_binding"),
    false,
    Some(Scope::Global),
  );
}

/// The copy of `file` the paper ships, met before TeX Live's own: a `{filecontents}` file or one in the document's
/// directory; never one kpathsea finds (a `TEXMFHOME` beside the paper) nor one only `\input@path` reaches, which LaTeX
/// tries last (expl3-code.tex:12589-12603).
pub fn papers_own_copy(file: &str) -> Option<String> {
  if crate::binding::virtual_files::vfs_exists(file) {
    return Some(file.to_string());
  }
  pathname::find(file, PathnameFindOptions {
    paths: Some(get_search_paths()),
    ..PathnameFindOptions::default()
  })
  .filter(|path| shipped_with_paper(path))
}

/// Does the paper ship the file asked for, which the binding of `file` answers, in the folder named (`style/aastex`)?
pub(super) fn ships_requested_copy(file: &str) -> bool {
  let request = stand_in_copy_request(file_stem(file));
  let ext = file.rsplit('.').next().unwrap_or_default();
  let stem = request.strip_suffix(&s!(".{ext}")).unwrap_or(&request);
  papers_own_copy(&s!("{stem}.{ext}")).is_some()
}

/// The class binding now loading does not model the copy the paper ships under its TeX Live name (`PAPER_COPIES_READ`), or
/// models it for another class built on it: aastex.cls as a 6+ class (1810.04684) or as emulateapj's base is not read.
pub fn leave_papers_copy_unread() {
  if let Some(request) = binding_request() {
    assign_value(&s!("{request}:copy_unread"), true, Some(Scope::Global));
  }
}

/// The binding now loading reads the tree's file whatever name a copy of it has: one whose declaration routes its request
/// here ([`provided_binding`]) is read neither in that file's place nor after the binding, then or later (2502.02724).
pub fn leave_renamed_copy_unread() {
  if let Some(request) = binding_request() {
    assign_value(
      &s!("{request}:renamed_copy_unread"),
      true,
      Some(Scope::Global),
    );
  }
}

/// The paper's copy a request for `file` takes: an author's file wherever TeX finds it, under `\input@path` too
/// (1112.0840's `style/arxstspdf.cls`), TeX Live's own only as [`papers_own_copy`].
pub(super) fn papers_copy_requested(file: &str) -> Option<String> {
  if crate::binding::author_files::is_a_paper_copy_read(file) {
    return papers_own_copy(file);
  }
  // (by its exact name, as TeX opens a `.cls` or a `.sty`; without the type `find_file` tries `wlpeerj.cls.tex` first,
  // a stray file of 2110.11418)
  let ext = file.rsplit_once('.').map(|(_, ext)| ext);
  let options = FindFileOptions {
    forbid_ltxml: true,
    ext_type: ext
      .filter(|ext| !ext.contains(['/', '\\']))
      .map(|ext| Cow::Owned(ext.to_string())),
    ..FindFileOptions::default()
  };
  find_file(file, Some(options)).filter(|path| shipped_with_paper(path))
}

/// Is the file at `path` one the paper ships: a `{filecontents}` virtual file, or one under the document's own source
/// directory (`SOURCEDIRECTORY`), not TeX Live's?
pub(super) fn shipped_with_paper(path: &str) -> bool {
  crate::binding::virtual_files::vfs_read(path).is_some() || {
    let dir = lookup_string("SOURCEDIRECTORY");
    let canonical =
      |p: &str| std::fs::canonicalize(p).unwrap_or_else(|_| Path::new(p).to_path_buf());
    !dir.is_empty() && canonical(path).starts_with(canonical(&dir))
  }
}

/// Does the LaTeX format hold `module` — is its marker a definition of the format's own layer (the dump, or a raw
/// format file read for it), not one a file or the document made? Recorded once held, so a later read of another
/// file of the module still sees it after the tree's file redefines the marker (babel.sty:481 `\bbl@version`).
fn format_holds(module: &FormatModule) -> bool {
  use crate::definition::origin::DefinitionOrigin;
  let key = s!("format_module:{}", module.marker);
  if lookup_bool(&key) {
    return true;
  }
  let held = lookup_definition(&T_CS!(module.marker))
    .ok()
    .flatten()
    .is_some_and(|defn| {
      matches!(
        defn.get_origin(),
        DefinitionOrigin::LatexDump | DefinitionOrigin::Format | DefinitionOrigin::Plain
      )
    });
  if held {
    assign_value(&key, true, Some(Scope::Global));
  }
  held
}

/// The file the raw read of `request` takes when it reads `file`, a module the format holds, and found `path`
/// (OXIDIZED_DESIGN_DIVERGENCES #1142; DG ruling 2026-11-23): `path` when it is the TeX tree's, or a copy byte-identical
/// to the tree's; else the tree's, the copy — `\usepackage{dir/babel}`'s, or a renamed one a declaration routed here
/// ([`routed_copy_request`]) — skipped with a Warning. An older babel or expl3 a paper ships fights the one in the
/// format: babel 3.9l's `\ifx\bbl@version\bbl@tempa\else\input switch.def` meets TL's switch.def, now `\input
/// babel.def`, which finds the copy again (1408.3933, 1410.2241, 1511.02101, 1511.05750, 1602.08358, 1601.02763); expl3
/// 2012's l3bootstrap.sty:201-241 re-wraps the file stack expl3.ltx:180-186 wraps (1207.4642, 1211.3724, 1211.6751,
/// 1304.5586). A tree without the file leaves the copy.
fn format_module_path(request: &str, file: &str, path: String, module: &FormatModule) -> String {
  if !shipped_with_paper(&path) {
    return path;
  }
  // (by the module's directory: kpathsea's `.`, first in TEXINPUTS, would find a copy in the current directory)
  let Some(tree) = pathname::kpsewhich(&[&s!("{}/{file}", module.tree_dir)])
    .filter(|tree| !shipped_with_paper(tree))
  else {
    return path;
  };
  let copy = crate::binding::virtual_files::vfs_read(&path)
    .map(String::into_bytes)
    .or_else(|| std::fs::read(&path).ok());
  if copy.is_some_and(|copy| std::fs::read(&tree).is_ok_and(|text| text == copy)) {
    return path;
  }
  Warn!(
    "shipped_copy",
    request,
    s!(
      "The paper's copy of {file}, a module the LaTeX format holds, is not read; the format's own is"
    )
  );
  tree
}

/// "A shipped file that `\Provides` a bound name loads that binding" (OXIDIZED_DESIGN_DIVERGENCES #731, the
/// declaration route; user ruling 2026-10-20): the binding that answers a request with no binding of its own (`name`,
/// a `.sty` or `.cls`) because the file the paper ships under that name declares itself another file a binding stands
/// for — `\ProvidesPackage{natbib}` in natbib_vw.sty (0802.4100, 1003.3017, astro-ph0512042), modnatbib.sty,
/// natbib_jrm.sty; `\ProvidesClass{revtex4}` in qm2008_abs.cls and snp.cls (0805.2253, 0806.0481, 0805.4759);
/// `\ProvidesPackage{aistats2023}` in a renamed aistats style; `\ProvidesPackage{everyshi}` in cvpr_eso.sty. The
/// declaration is [`file_declaration`]'s (the declared-macro form included); its kind is the request's (a `.sty`'s
/// `\ProvidesPackage` or `\ProvidesFile{X.sty}`, a `.cls`'s `\ProvidesClass` or `\ProvidesFile{X.cls}`: a `.sty`
/// that `\ProvidesClass{X}` is not routed); the name is another (a copy declaring its own name, in any case, is that
/// file); and the name has a binding of that kind — the registry's, matched as a request is without regard to case,
/// or the one its versioned fallback reaches (`aistats2023` → aistats, [`find_file_fallback`]). Only the paper's own
/// files are read ([`shipped_with_paper`]): a TeX Live file is its own name's. Returns the binding's name and the
/// declared one. In TeX the copy is read whole, redefining everything the package defines; the binding's markup for it
/// is the ruled answer, the copy read after it as the stand-in's copy (`read_stand_in_copy`), its own commands added —
/// or, where the binding reads its own file raw, read there instead ([`routed_copy_request`]), and read even when the
/// binding is loaded already (OXIDIZED_DESIGN_DIVERGENCES #1118). One rule for what were per-name stand-ins (72a's
/// renamed natbib copies, 77o's renamed aistats styles, 68v's revtex4 copies).
///
/// A file that loads the file it declares, with a load of its own kind ([`loads_itself`]), is its extension, read raw
/// as itself (#731 rule 12): aalongtable.sty (1406.2868, 1412.3469); imsart-altered.cls stays a copy (2405.11676), and a
/// file restating a base TeX Live lacks is one ([`super::own_file::loads_its_base`]: cond-mat0605515's elsart_TL.cls).
pub(super) fn provided_binding(name: &str, ext: &str) -> Option<DeclaredFile> {
  // (a `.def` too, by its `\ProvidesFile{<name>.def}`: tufte-common-tai.def, issue 1027, 2004.05631)
  if !matches!(ext, "sty" | "cls" | "def") {
    return None;
  }
  // (the search paths only, no kpsewhich: a file the paper ships is in its source directory or a `{filecontents}` one)
  let path = find_file(
    name,
    Some(FindFileOptions {
      ext_type: Some(Cow::Owned(ext.to_string())),
      forbid_ltxml: true,
      search_paths_only: true,
      ..FindFileOptions::default()
    }),
  )?;
  if !shipped_with_paper(&path) {
    return None;
  }
  let text = source_text(&path)?;
  let declarations = file_declarations(&text);
  // (a file that declares three files or more is a bundle of them, not a copy of the first: cauchy.sty carries
  // theorem, exscale, epsfig and apacite, and routed to the theorem binding the rest was lost after theorem.sty's load
  // guard, 1312.3078; two may be a class and a package it embeds, qm2008_abs.cls's textcase)
  let mut distinct: Vec<String> = Vec::new();
  for (_, name) in &declarations {
    let stem = file_stem(name).to_ascii_lowercase();
    if !distinct.contains(&stem) {
      distinct.push(stem);
    }
  }
  if distinct.len() >= 3 {
    return None;
  }
  let (kind, declared) = declarations.into_iter().next()?;
  let declared = declared.rsplit(['/', '\\']).next().unwrap_or(&declared);
  let dotted = s!(".{ext}");
  let declared = match (kind, ext) {
    ("Class", "cls") | ("Package", "sty") => declared.strip_suffix(&dotted).unwrap_or(declared),
    ("File", _) => declared.strip_suffix(&dotted)?,
    _ => return None,
  };
  let request = name.rsplit(['/', '\\']).next().unwrap_or(name);
  if declared.is_empty() || declared.starts_with('\\') || declared.eq_ignore_ascii_case(request) {
    return None;
  }
  let binding = match registered_binding(declared, ext) {
    Some(binding) => binding,
    None => {
      let (fallback, _) = find_file_fallback(declared, ext)?;
      fallback
        .strip_suffix(&dotted)
        .unwrap_or(&fallback)
        .to_string()
    },
  };
  // (never the request itself: a declared name whose versioned fallback is the request's name)
  if binding.eq_ignore_ascii_case(request) {
    return None;
  }
  if loads_itself(&text, declared, ext) || loads_itself(&text, &binding, ext) {
    // (never a copy by its declaration alone: elsart3-1.cls declares elsart3 and only adds to elsart, 1605.04019)
    return Some(
      match super::own_file::loads_its_base(&text, &s!("{binding}.{ext}")) {
        Some((true, why)) => DeclaredFile::Copy(
          binding,
          s!("declares itself {declared}, loads it, and {why}"),
        ),
        _ => DeclaredFile::Extension(s!(
          "declares itself {declared} and loads it: an extension of {declared}, read as itself"
        )),
      },
    );
  }
  Some(DeclaredFile::Copy(
    binding,
    s!("declares itself {declared}"),
  ))
}

/// The registered name of the compiled binding `name`.`ext`, matched as a request is, without regard to case.
pub fn registered_binding(name: &str, ext: &str) -> Option<String> {
  get_binding_names().iter().find_map(|names| {
    names
      .iter()
      .find(|(known, kind)| known.eq_ignore_ascii_case(name) && *kind == ext)
      .map(|(known, _)| (*known).to_string())
  })
}

/// What the shipped file behind a request says it is, in its declaration ([`provided_binding`]) or else its docstrip header
/// ([`super::own_file::header_route`]): asked of a raw file's request too (1501.03461's puthesis.cls loads pulongtable.sty).
fn what_it_says_it_is(name: &str, ext: &str) -> Option<DeclaredFile> {
  provided_binding(name, ext).or_else(|| super::own_file::header_route(name, ext))
}

/// What the shipped file behind a request with no binding of its own is: what it says ([`what_it_says_it_is`]), else by the
/// binding of a similar name ([`super::own_file`]); `own`: is it the paper's own, sharing only the name?
fn shipped_file_route(name: &str, ext: &str, own: impl FnOnce() -> Option<String>) -> ShippedRoute {
  let said = what_it_says_it_is(name, ext);
  ShippedRoute {
    by_declaration: said.is_some(),
    file:           said
      .or_else(|| super::own_file::route_by_name(name, ext))
      .or_else(|| own().map(DeclaredFile::Extension)),
  }
}

/// What the shipped file behind a request is (`shipped_file_route`). [`load_class`] hands it to the one load it asks
/// for; it is kept nowhere, so a file written later in the run, or another document's, is read anew.
#[derive(Debug)]
pub struct ShippedRoute {
  file:           Option<DeclaredFile>,
  by_declaration: bool,
}

/// What a shipped file's declaration of a bound file makes of its request ([`provided_binding`]).
#[derive(Debug)]
pub(super) enum DeclaredFile {
  /// The binding that answers the request, and why, for the log: the file is read after it as its stand-in's copy.
  Copy(String, String),
  /// The file loads the file it declares, an extension of it, or is one of its own ([`super::own_file`]): read raw as
  /// the requested file; with the reason, for the log.
  Extension(String),
}

/// Is the binding `name` loading now the one a shipped copy's declaration routed its request to
/// ([`provided_binding`]; `fallback_provides` names it while the route's load runs)?
fn loading_for_a_provides_route(name: &str) -> bool {
  let target = lookup_string("fallback_provides");
  !target.is_empty() && file_stem(&target).eq_ignore_ascii_case(file_stem(name))
}

/// The paper's copy a binding's own raw read of `file` (of type `ext`) reads instead, while a shipped copy's declaration
/// routed its request to that binding ([`provided_binding`]): the request, when `file` is the binding's own name and
/// type (`fallback_provides`, `<binding>.<ext>`) and the paper ships the request's file. As in TeX, the copy is read
/// once, where the real file would be: fsmfart.cls `\ProvidesClass{smfart}` (1401.0915; smfartVS.cls 1110.1467,
/// 1404.0804) under smfart_cls.rs, tikzcd.sty `\ProvidesPackage{tikz-cd}` (1201.4414, 1512.05388) under tikz_cd_sty.rs,
/// pdfplots.sty (2105.12769) under pgfplots_sty.rs. Read after TeX Live's file, the copy's first-load code ran over
/// state TeX never builds (fsmfart.cls:365-370's `\fi` unmatched; "Arrow tip 'cm to' was already defined"). While the
/// copy is read, its own request for the file reads the real file ([`SubstitutedRead`]); a self-named copy is the file
/// the raw read finds already (OXIDIZED_DESIGN_DIVERGENCES #1110, #1118).
fn routed_copy_request(file: &str, ext: Option<&str>) -> Option<String> {
  let target = lookup_string("fallback_provides");
  let (binding, route_ext) = target.rsplit_once('.')?;
  let ext = ext?;
  if !file_stem(file).eq_ignore_ascii_case(binding)
    || lookup_bool(&s!("{target}:renamed_copy_unread"))
  {
    return None;
  }
  let request = lookup_string("fallback_request");
  let shipped = |ext: &str| {
    find_file(
      &request,
      Some(FindFileOptions {
        ext_type: Some(Cow::Owned(ext.to_string())),
        forbid_ltxml: true,
        search_paths_only: true,
        ..FindFileOptions::default()
      }),
    )
    .filter(|path| shipped_with_paper(path))
  };
  let copy = shipped(route_ext)?;
  let text = source_text(&copy)?;
  if ext == route_ext {
    // (not a wrapper, which loads the file it declares itself — an extension, read as itself before any route
    // ([`loads_itself`]); a load of another kind stays out here: a `\ProvidesPackage{tikz-cd}\RequirePackage{tikz-cd}`
    // read here hit the binding still loading, TeX Live's file never read; nor an author's own file that defines none
    // of the file's names, whose request for it TeX still reads. A request the text tests miss, made while the copy is
    // read, reads TeX Live's file: [`SubstitutedRead`])
    let file = s!("{}.{ext}", file_stem(file));
    if loads_file(&text, binding) || !reads_as_the_file(&text, &file) {
      return None;
    }
    // (a copy that adds nothing is no other file than the one the binding reads, `read_stand_in_copy`, unless that is another
    // of the paper's: a changed algorithmic.sty beside a verbatim copy of TeX Live's)
    if papers_own_copy(&file).is_none() && super::own_file::adds_nothing(&text, &file) {
      return None;
    }
    Info!(
      "provide",
      &request,
      s!("The paper's {request}.{ext} is read as {file}, the file the {target} binding reads")
    );
    return Some(request);
  }
  // (a file of the binding's other type is the copy's own of that name, where the copy loads one: imsart.cls:149
  // `\RequirePackage{imsart}`, imsart_cls.rs's imsart.sty, is 2405.11676's imsart-altered.cls:149
  // `\RequirePackage{imsart-altered}`)
  shipped(ext)?;
  loads_file(&text, file_stem(&request)).then_some(request)
}

/// Does the TeX source `text` load the package or class `name` — a `\RequirePackage`, `\usepackage` or `\LoadClass` of
/// it, outside a comment, the name in any case?
fn loads_file(text: &str, name: &str) -> bool {
  let Ok(load) = Regex::new(&s!(
    r"\\(?:RequirePackage|usepackage|LoadClass)\s*(?:\[[^\]]*\])?\s*\{{(?:[^}}]*,)?\s*(?i:{})\s*[,}}]",
    regex::escape(name)
  )) else {
    return false;
  };
  source_code_lines(text).any(|code| load.is_match(code))
}

/// Does the TeX source `text` load `name` as a file of its own kind `ext` — a `.sty`'s `\RequirePackage`,
/// `\RequirePackageWithOptions` or `\usepackage`, a `.cls`'s `\LoadClass` or `\LoadClassWithOptions` — in the code TeX
/// reads ([`read_code_lines`]), the name in any case? A `.cls`'s `\RequirePackage{name}` loads the package of that
/// name, not the class (imsart.cls:149). A load's options and name may run over lines. A load after `\protect`,
/// `\string`, `\token_to_str:N` or `\cs_to_str:N` is text, a message's, not code: natbib.sty:171 and :283's
/// `\PackageError`s, which renamed natbib copies carry; `\noexpand` defers a load an `\edef` still makes.
pub(super) fn loads_itself(text: &str, name: &str, ext: &str) -> bool {
  let commands = match ext {
    "sty" => "RequirePackageWithOptions|RequirePackage|usepackage",
    "cls" => "LoadClassWithOptions|LoadClass",
    _ => return false,
  };
  let Ok(load) = Regex::new(&s!(
    concat!(
      r"(\\(?:protect|string|token_to_str:N|cs_to_str:N)\s*)?",
      r"\\(?:{})\s*(?:\[[^\]]*\])?\s*\{{(?:[^}}]*,)?\s*(?i:{})\s*[,}}]"
    ),
    commands,
    regex::escape(name)
  )) else {
    return false;
  };
  let code = read_code_lines(text).join("\n");
  load.captures_iter(&code).any(|load| load.get(1).is_none())
}

/// Does a paper's copy (its source `text`) read as `file`, the file its binding reads raw: the paper's own of that name by
/// [`reads_as`], or TeX Live's by that and half its lines, as a copy may stand beside a file of the paper's that only has the name?
/// With no such file, the copy is the only one there is.
fn reads_as_the_file(text: &str, file: &str) -> bool {
  let found = find_file(
    file,
    Some(FindFileOptions {
      forbid_ltxml: true,
      ..FindFileOptions::default()
    }),
  )
  .and_then(|path| source_text(&path));
  found.is_none_or(|found| {
    reads_as(text, &found)
      || super::own_file::tree_text(file).is_some_and(|original| {
        reads_as(text, &original) && super::own_file::shares_its_lines(text, &original)
      })
  })
}

/// Does `text` define a quarter of `original`'s names, or the reverse ([`names_read_as`])? What it loads is no sign (`\mytcd` beside
/// tikz is no tikz-cd). Cut-down copies pass: smfcopy's first-load test, 1 of 2; tikzcd.sty 1201.4414, 1512.05388, 14 of 18;
/// pdfplots.sty 2105.12769, 2 of 2; smfartVS.cls 1110.1467, 237 of 237. A misdeclared author's file (0) does not.
fn reads_as(text: &str, original: &str) -> bool {
  let (copy, names) = (names_read_as(text), names_read_as(original));
  // (files that define their commands by another's declarators have no name to compare: 1410.4725's myalgpseudocode.sty)
  if copy.is_empty() && names.is_empty() {
    return super::own_file::shares_its_lines(text, original);
  }
  let shared = copy.intersection(&names).count();
  shared > 0 && shared * 4 >= copy.len().min(names.len())
}

/// The names the TeX source `text` defines ([`defined_names`]); for a file that defines none itself, those of the
/// files it reads with `\input` or `\usetikzlibrary`, one level: tikz-cd.sty's are tikzlibrarycd.code.tex's (`\tikzcd`,
/// `\arrow`, …). A `\usetikzlibrary{X}` reads tikzlibraryX.code.tex, else pgflibraryX.code.tex (tikz.code.tex
/// `\use@@tikzlibrary`).
fn names_read_as(text: &str) -> HashSet<String> {
  static READ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\(usetikzlibrary|input)(?:\s*\{([^}]*)\}|\s+([^\s{}\\]+))").unwrap()
  });
  let mut names = defined_names(text);
  if !names.is_empty() {
    return names;
  }
  for code in source_code_lines(text) {
    for cap in READ.captures_iter(code) {
      let items = cap.get(2).or_else(|| cap.get(3)).map_or("", |m| m.as_str());
      for item in items
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
      {
        let candidates = if &cap[1] == "input" {
          vec![item.to_string()]
        } else {
          vec![
            s!("tikzlibrary{item}.code.tex"),
            s!("pgflibrary{item}.code.tex"),
          ]
        };
        let read = candidates.iter().find_map(|name| {
          find_file(
            name,
            Some(FindFileOptions {
              forbid_ltxml: true,
              ext_type: Some(Cow::Borrowed("tex")),
              ..FindFileOptions::default()
            }),
          )
        });
        if let Some(read) = read.and_then(|path| source_text(&path)) {
          names.extend(defined_names(&read));
        }
      }
    }
  }
  names
}

thread_local! {
  /// The files a shipped copy is read in place of now ([`SubstitutedRead`]), innermost last.
  static SUBSTITUTED_READS: std::cell::RefCell<Vec<String>> =
    const { std::cell::RefCell::new(Vec::new()) };
}

/// A shipped copy's read in place of `file` ([`routed_copy_request`]). While it is open, a request for `file` the text
/// test ([`loads_file`]) does not see — the copy's `\RequirePackageWithOptions{csquotes}`, `\LoadClassWithOptions{smfart}`
/// — reads the real file raw, the binding not entered again ([`substituting_for`]): TeX reads the wrapper, then the file.
struct SubstitutedRead;

impl SubstitutedRead {
  fn enter(file: String) -> Self {
    SUBSTITUTED_READS.with(|reads| reads.borrow_mut().push(file));
    SubstitutedRead
  }
}

impl Drop for SubstitutedRead {
  fn drop(&mut self) { let _ = SUBSTITUTED_READS.try_with(|reads| reads.borrow_mut().pop()); }
}

/// Is a shipped copy being read in place of `file` (`<name>.<ext>`, [`SubstitutedRead`])?
fn substituting_for(file: &str) -> bool {
  SUBSTITUTED_READS.with(|reads| {
    reads
      .borrow()
      .iter()
      .any(|read| read.eq_ignore_ascii_case(file))
  })
}

/// One class slot (OXIDIZED_DESIGN_DIVERGENCES #736): does the base class a stand-in class binding loaded stand for the
/// class `name` its copy's own `\LoadClass` names? A document has one class: latex.ltx:18800 lets a class file
/// `\LoadClass` once (a second is `\@twoloadclasserror`, :18938-18942), and the binding has already loaded the base
/// class it models the copy on. A binding loads the class its real file loads (r9: ceurart_cls.rs scrartcl,
/// atlasdoc_cls.rs its KOMA class, jgcc_cls.rs amsart), so the copy's `\LoadClass` is a repeat; this is the net for a
/// binding still out of step (svmult's book where svmult.cls loads article; daj's tocbase emulation). When the bindings
/// loaded OmniBus → article, loading the copy's class too put a second class on top of the first: ceurart.cls:62 `\LoadClass{scrartcl}` raw-read scrartcl, scrkbase and typearea over article,
/// whose `\@ptsize` of 0 sends typearea.sty:1400-1413 off its path ("DIV for 0.0pt", then "Conditional limit of
/// 48000000 exceeded": 2509.11496, 2608.23214, 2310.02658, 2505.16276); atlasdoc.cls `\LoadClass{\ADOC@mainclass}`
/// (scrartcl) redefined `\@startsection` and `\@sect` under the binding (2509.01219, "Bad type area settings"). So
/// when the copy's own code (provides-mode on: a file it loads is a real load, [`input_definitions`]) loads a class
/// that is not loaded yet (`\ver@<name>.cls` undefined; the binding's own base class is a repeat load, cimart.cls
/// `\LoadClass{article}`), the binding's load loaded a class, and the paper does not ship the class (a class the author
/// ships is read: the reviewer's nc_chain `\LoadClass{mybase}`), the class is not loaded: the binding's classes are the
/// copy's base classes (`state::note_copy_base_classes`; a copy's `\newcommand` of a name they define errs, as over
/// the real class), with an Info. Perl never reads the copy (Package.pm:2113-2133 prefers the `.ltxml`).
fn binding_base_class_stands_for(name: &str) -> Result<bool> {
  // (the copy read now, or the copy whose own `\LoadClass` is open: a class a shipped intermediate class loads, copy →
  // mybase.cls → `\LoadClass{scrartcl}`, is the copy's too — 72a review r7 NIT 8)
  let id = match crate::definition::origin::copy_provides() {
    0 => open_copy_class_load().unwrap_or(0),
    id => id,
  };
  if id == 0 || name.is_empty() {
    return Ok(false);
  }
  let file = class_file_name(name);
  if file_loaded(&file) {
    return Ok(false);
  }
  let classes = open_class_load_classes();
  if classes.is_empty() {
    return Ok(false);
  }
  if find_file(
    name,
    Some(FindFileOptions {
      ext_type: Some(Cow::Borrowed("cls")),
      forbid_ltxml: true,
      ..FindFileOptions::default()
    }),
  )
  .is_some_and(|path| shipped_with_paper(&path))
  {
    return Ok(false);
  }
  note_copy_base_classes(id, &classes);
  Info!(
    "provide",
    &file,
    s!(
      "the binding's base class ({}) stands for the copy's \\LoadClass{{{}}}: not loaded",
      classes.join(", "),
      name
    )
  );
  Ok(true)
}

/// Load a binding ahead of the raw read of a class (`request`, the file at `path`) whose code carries that binding's
/// interface, read against the bindings' registered signatures ([`get_copy_signatures`]): amsthm.sty's, inlined by
/// icmart.cls:929-1375 (math0512035), emsprocart.cls (math0612455) and, its `{proof}` alone, ap-jnmp.cls:1109-1118
/// (1209.0223), each with its own declaration commented out. The copy is routed to the binding whose command set it
/// defines (FIDELITY_CHARTER §5), whose locks then keep its markup against the copy's definitions. Perl never reads
/// such a class (OmniBus, Package.pm:2702-2733); `\@ifpackageloaded{<binding>}` holds where LaTeX's does not
/// (OXIDIZED_DESIGN_DIVERGENCES #1279). Returns the marks of the bindings loaded (`CopySignature::marks`).
fn route_inlined_bindings(request: &str, path: &str) -> Result<Vec<&'static str>> {
  let mut marks = Vec::new();
  let signatures = get_copy_signatures();
  if signatures.is_empty() || pathname::is_literaldata(path) {
    return Ok(marks);
  }
  let Some(text) = source_text(path) else {
    return Ok(marks);
  };
  for signature in signatures {
    let binding = signature.binding;
    if load_recorded(&s!("{binding}.sty")) || !signature.may_match(&text) {
      continue;
    }
    let Some(regex) = signature.regex() else {
      continue;
    };
    if !source_code_lines(&text).any(|code| regex.is_match(code)) {
      continue;
    }
    Info!(
      "provide",
      request,
      s!(
        "The class {request} carries the {binding} binding's interface: the binding is loaded first"
      )
    );
    require_package(binding, RequireOptions {
      notex: Some(true),
      ..RequireOptions::default()
    })?;
    marks.extend_from_slice(signature.marks);
  }
  Ok(marks)
}

/// The text of the file at `path`: a `{filecontents}` virtual file, else the file on disk, each byte a character.
pub(super) fn source_text(path: &str) -> Option<String> {
  crate::binding::virtual_files::vfs_read(path).or_else(|| {
    std::fs::read(path)
      .ok()
      .map(|bytes| bytes.iter().map(|&b| b as char).collect::<String>())
  })
}

/// The code of each line of `text`, its `%` comment dropped (`\%` begins none); a line ends at CR or LF, as in TeX
/// (2402.17342's sn-jnl.cls has CR-only ends).
pub(super) fn source_code_lines(text: &str) -> impl Iterator<Item = &str> {
  let escaped = |code: &str| code.bytes().rev().take_while(|&b| b == b'\\').count() % 2 == 1;
  text.split(['\n', '\r']).map(move |line| {
    let mut codes = line.match_indices('%').map(|(at, _)| &line[..at]);
    codes.find(|code| !escaped(code)).unwrap_or(line)
  })
}

/// The request a `\ProvidesPackage`/`\ProvidesClass` answers, as `(\@currpath\@currname, \@currext)`
/// (latex.ltx:18471-18486). Where our loader reads a `.sty`/`.cls` without making it the request — a binding's raw read
/// of a file, a copy read in a binding's place (`routed_copy_request`, `read_stand_in_copy`) — the request is the file
/// read, as TeX's `\RequirePackage` of it would make it. `None` in a binding's code, which declares its own name
/// (xcolor_sty.rs `\ProvidesPackage{xcolor}`), and with no request (an `\input` of a `.sty` in the document's preamble,
/// where TeX's `\@currname` is empty: the declared name is kept).
pub fn provides_request() -> Option<(String, String)> {
  let read = FILE_READS.with(|reads| reads.borrow().last().cloned());
  let name = expand_if_defined(T_CS!("\\@currname")).unwrap_or_default();
  let ext = expand_if_defined(T_CS!("\\@currext")).unwrap_or_default();
  match read {
    Some(FileRead::Binding) => None,
    Some(FileRead::Own(read)) => read
      .rsplit_once('.')
      .filter(|(_, ext)| matches!(*ext, "sty" | "cls"))
      .map(|(stem, ext)| (stem.to_string(), ext.to_string())),
    Some(FileRead::Current) | None => {
      (!name.is_empty()).then(|| (file_substitution::requested_name(name, &ext), ext))
    },
  }
}

/// `name` without its directory and its `.cls`/`.sty`/`.tex`/`.clo`/`.def` extension.
pub(super) fn file_stem(name: &str) -> &str {
  let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
  base
    .rsplit_once('.')
    .filter(|(_, ext)| matches!(*ext, "cls" | "sty" | "tex" | "clo" | "def"))
    .map_or(base, |(stem, _)| stem)
}

/// What a file declares itself, read as text: its first `\ProvidesClass`/`\ProvidesPackage`/`\ProvidesFile` (or the
/// `\ProvidesExpl…` form) outside a comment, as the kind (`Class`, `Package`, `File`) and the name. A declaration naming
/// a macro reads its expansion, as `\ProvidesClass` does: cimart.cls:13-14
/// `\def\ClassName@CiM{cimart}\ProvidesClass{\ClassName@CiM}`, 2412.00032. The file's first parameterless `\def` or
/// `\newcommand` of the name is taken, wherever it stands, not the one in force at the declaration; a name defined
/// with parameters or in another file is not found, and the macro's own name is returned. Later declarations do not
/// count: a class may carry the packages it is built on (qm2008_abs.cls, a REVTeX 4 copy, embeds textcase.sty's
/// `\ProvidesPackage{textcase}`, :3680).
pub(super) fn file_declaration(text: &str) -> Option<(&'static str, String)> {
  file_declarations(text).into_iter().next()
}

/// Every declaration of [`file_declaration`]'s kind in `text`, in order, up to the file's first top-level `\endinput`
/// — a code line of it alone, outside any brace group — where TeX stops reading the file: a declaration in the
/// documentation after it (a `.dtx`-style trailer) is not the file's (77w review 8).
fn file_declarations(text: &str) -> Vec<(&'static str, String)> {
  static PROVIDES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\Provides(?:Expl)?(Class|Package|File)\s*\{\s*([^}\s]+)\s*\}").unwrap()
  });
  let mut declarations = Vec::new();
  for code in read_code_lines(text) {
    for cap in PROVIDES.captures_iter(code) {
      let kind = match &cap[1] {
        "Class" => "Class",
        "Package" => "Package",
        _ => "File",
      };
      let name = &cap[2];
      let name = if name.starts_with('\\') {
        macro_in_text(text, name).unwrap_or_else(|| name.to_string())
      } else {
        name.to_string()
      };
      declarations.push((kind, name));
    }
  }
  declarations
}

/// The body of the first parameterless definition of the macro `name` in `text`, where it is one word.
fn macro_in_text(text: &str, name: &str) -> Option<String> {
  let def = Regex::new(&s!(
    r"\\[egx]?def\s*{}\s*\{{\s*([^{{}}\s]+)\s*\}}|\\(?:re)?newcommand\*?\s*\{{?\s*{}\s*\}}?\s*\{{\s*([^{{}}\s]+)\s*\}}",
    regex::escape(name),
    regex::escape(name)
  ))
  .ok()?;
  source_code_lines(text).find_map(|code| {
    def
      .captures(code)
      .and_then(|cap| cap.get(1).or_else(|| cap.get(2)))
      .map(|value| value.as_str().to_string())
  })
}

/// The code lines of `text` ([`source_code_lines`]) TeX reads: up to its first top-level `\endinput`, a code line of it
/// alone outside any brace group and any conditional, after which a `.dtx`-style trailer documents the file. An
/// `\endinput` between an `\if…` and its `\fi` may not run, and the code after it is read: a file's load guard,
/// `\ifx\x\undefined\else` `\endinput` `\fi` (tex.web §378, §362: `\endinput` ends the file at its line's end).
pub(super) fn read_code_lines(text: &str) -> Vec<&str> {
  let lines: Vec<&str> = source_code_lines(text).collect();
  let (mut braces, mut conditionals) = (0_i64, 0_i64);
  for (index, code) in lines.iter().enumerate() {
    if braces == 0 && code.trim() == "\\endinput" {
      // (a conditional open before it that a `\fi` after it closes)
      let mut open = 0_i64;
      let closed = lines[index + 1..]
        .iter()
        .flat_map(|code| conditional_steps(code))
        .any(|step| {
          open += step;
          open < 0
        });
      if conditionals == 0 || !closed {
        return lines[..index].to_vec();
      }
    }
    // (the braces of the line's code, an escaped one not counted)
    let mut escaped = false;
    for c in code.chars() {
      match c {
        '{' if !escaped => braces += 1,
        '}' if !escaped => braces -= 1,
        _ => {},
      }
      escaped = c == '\\' && !escaped;
    }
    conditionals = conditional_steps(code).fold(conditionals, |open, step| (open + step).max(0));
  }
  lines
}

/// The conditionals the code line `code` opens and closes, in order: `1` for an `\if…`, not one a `\newif`, `\let` or
/// `\def` names, and `-1` for a `\fi`.
fn conditional_steps(code: &str) -> impl Iterator<Item = i64> + '_ {
  static CONTROL_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\\(?:newif|let|[egx]?def)\s*)?\\([A-Za-z@]+)").unwrap());
  CONTROL_WORD
    .captures_iter(code)
    .filter_map(|word| match &word[2] {
      _ if word.get(1).is_some() => None,
      "fi" => Some(-1),
      name if name.starts_with("if") => Some(1),
      _ => None,
    })
}

/// The names the TeX source `text` defines, read as text: a `\def`, `\let`, `\newcommand`, `\newif`, register or
/// environment, theorem or counter declaration of a name of letters ([`super::own_file`]).
pub(super) fn defined_names(text: &str) -> HashSet<String> {
  static DEFINED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
      r"\\(?:[egx]?def|let|(?:re|provide)?newcommand\*?|DeclareRobustCommand\*?|(?:New|Renew|Provide|Declare)DocumentCommand|newif|chardef|mathchardef|newlength|newcount|newdimen|newskip|newtoks|newbox)\s*\{?\s*(\\[A-Za-z]+)(?:[^A-Za-z@]|$)|\\(?:(?:re)?newenvironment\*?|(?:New|Renew|Provide|Declare)DocumentEnvironment)\s*\{([A-Za-z]+)\}|\\newtheorem\*?\s*\{([A-Za-z]+)\}|\\newcounter\s*\{([A-Za-z]+)\}",
    )
    .unwrap()
  });
  let mut defined: HashSet<String> = HashSet::default();
  for code in source_code_lines(text) {
    for cap in DEFINED.captures_iter(code) {
      // (the names a declaration makes: `\newif\ifX` also `\Xtrue`/`\Xfalse`, an environment `\X` and `\endX`, a
      // counter `\theX`)
      if let Some(name) = cap.get(1) {
        let name = name.as_str();
        // (`\expandafter\def\csname…`, `\noexpand\def\noexpand\x`: an expansion primitive after `\def` names no
        // definee, so it is no evidence a file shares names with another)
        if matches!(name, "\\csname" | "\\expandafter" | "\\noexpand") {
          continue;
        }
        if let Some(flag) = name.strip_prefix("\\if")
          && code[cap.get(0).map_or(0, |m| m.start())..].starts_with("\\newif")
        {
          defined.insert(s!("\\{flag}true"));
          defined.insert(s!("\\{flag}false"));
        }
        defined.insert(name.to_string());
      } else if let Some(env) = cap.get(2).or_else(|| cap.get(3)) {
        defined.insert(s!("\\{}", env.as_str()));
        defined.insert(s!("\\end{}", env.as_str()));
      } else if let Some(counter) = cap.get(4) {
        defined.insert(s!("\\the{}", counter.as_str()));
      }
    }
  }
  defined
}

/// Read the file at `pathname`, requested as `request`, raw as definitions. `own_request`: the loader reads it as a
/// request of its own, not under the `\@currname` of the load around it ([`provides_request`]).
fn load_tex_definitions(
  request: &str,
  pathname: &str,
  reloadable: bool,
  at_letter: bool,
  grandparent_in_expl3: bool,
  handleoptions: bool,
  own_request: bool,
) -> Result<()> {
  // Perl Package.pm L2334: $STATE->getStomach->leaveHorizontal_internal;
  // Defensive cleanup before reading definitions — if we're somehow in
  // horizontal mode while bound to vertical (e.g. after \par-less inline
  // text), repack and flip MODE in-place. No-op in the common case but
  // matches Perl's pre-load state hygiene.
  leave_horizontal_internal();

  // Snapshot expl3-state at load entry. The cleanup hook below should
  // only restore catcodes if THIS load activated expl3; if the calling
  // context was already in expl3 mode (e.g. tasks.sty has run
  // `\ExplSyntaxOn` and is now `\file_input:n` ing a child file like
  // tasks.cfg), we must preserve the active state for the caller.
  // Without this guard, the nested cleanup would reset `_` and `:` to
  // OTHER/SUB inside the parent's processing, breaking everything past
  // the nested load (e.g. tasks.sty line 817's `\file_input_stop:`).
  // Witness for this exact failure: arXiv:2602.21210, 2604.21347,
  // 2604.22630, 2604.23234, 2604.22528 (tasks.sty + expl3 cluster,
  // Task #20).

  if !pathname::is_literaldata(pathname) {
    // We can't analyze literal data's pathnames!
    // let (dir, name, extension) = pathname::split(pathname);

    // Don't load if we've already loaded it before.
    // Note that we'll still load it if we've already loaded only the ltxml version
    // since someone's presumably asking _explicitly_ for the raw TeX version.
    // It's probably even the ltxml version is asking for it!!
    // Of course, now it will be marked and wont get reloaded!
    // Per OXIDIZED_DESIGN #23: raw .sty/.cls/.def load tracks
    // `<request>_raw_loaded`, separate from the binding `<request>_loaded`.
    // This lets a binding .rs load the raw file of the same name without
    // the flags clobbering each other.
    if lookup_bool(&s!("{request}_raw_loaded")) && !reloadable && !pathname::is_reloadable(pathname)
    {
      return Ok(());
    }
    assign_value(&s!("{request}_raw_loaded"), true, Some(Scope::Global));
    // (the file itself, by its path: a stand-in binding that reads the paper's copy raw has read it,
    // `read_stand_in_copy`. A speculative run's read is undone with it, `<request>_raw_loaded` too: the document's own read of
    // that copy is still to come, `\author{First\input{aas_macros.sty}}\author{Ann}\maketitle \input{aas_macros.sty}\kms`)
    if !gullet::in_speculative_digestion() {
      let path = canonical_path(pathname);
      RAW_READ_PATHS.with(|paths| paths.borrow_mut().insert(path));
    }
  }
  // (what it defines is a raw class's or an own-directory file's: the title-page check's third source, whose setters
  // these are, `Expandable::watched_call`; a raw TeX Live package is neither)
  let _own_file = OwnFileGuard::new(is_own_raw_file(pathname));
  let ver_cs = T_CS!(s!("\\ver@{request}"));
  let loading_mark = handleoptions.then(|| mark_loading(request)).flatten();
  let ver_before = lookup_meaning(&ver_cs);

  // Note that we are reading definitions (and recursive input is assumed also definitions)
  // (both saved as they are and put back unchanged, unset included, as Perl Package.pm:2369-2392 does:
  // `localrawstyles`' "searchpaths" survives the load, and the format build's raw load dumps no `0` for either,
  // OD #449)
  let was_interpreting = lookup_value("INTERPRETING_DEFINITIONS").unwrap_or_default();
  // And that if we're interpreting this TeX file of definitions,
  // we probably should interpret any TeX files IT loads.
  let was_including_styles = lookup_value("INCLUDE_STYLES").unwrap_or_default();
  assign_value_sym(crate::pin!("INTERPRETING_DEFINITIONS"), true, None);
  // If we're reading in these definitions, probaly will accept included ones?
  // (but not forbid ltxml ?)
  assign_value("INCLUDE_STYLES", true, None);
  // When set, this variable allows redefinitions of locked defns.
  // It is set in before/after methods to allow local rebinding of commands
  // but loading of sources & bindings is typically done in before/after methods of constructors!
  // This re-locks defns during reading of TeX packages.
  local_state_unlocked(false);
  // An EMPTY virtual file still exists (`\tcbwritetemp` over an empty
  // `posterboxenv` body, tcbposter.code.tex:168-171) — `Some("")` keeps the
  // mouth off the disk; only `None` falls through to a real file.
  let content = crate::binding::virtual_files::vfs_read(pathname);
  let pathname_mouth = Mouth::create(pathname, MouthOptions {
    fordefinitions: true,
    at_letter,
    notes: true,
    content,
    ..MouthOptions::default()
  })?;

  let read = RawReadGuard::enter(own_request.then_some(request));
  gullet::reading_from_mouth(pathname_mouth, move || -> Result<()> {
    // (a resource Fatal a binding caught while the file is read ends it, as Perl's input ended on the gullet its
    // `Fatal` emptied: `stomach::fatal_stashed`)
    let stashed_before = fatal_stashed();
    while let Some(token) = gullet::read_x_token(Some(false), false, None)? {
      if stashed_while_read(stashed_before)? {
        break;
      }
      if token != T_SPACE!() {
        invoke_token(&token)?;
      }
      if stashed_while_read(stashed_before)? {
        break;
      }
    }
    Ok(())
  })?;
  drop(read);

  // Expl3 scope-exit cleanup: if a raw .sty load activated expl3 catcodes
  // via `\ProvidesExplPackage` or explicit `\ExplSyntaxOn` and forgot to
  // pair it with `\ExplSyntaxOff` (e.g. lipsum.sty, which relies on an
  // `\AtEndOfPackage`-style hook the autoload chain doesn't register),
  // digest `\ExplSyntaxOff` now so the pending `\group_begin:` frame pops
  // and catcodes restore before the next package loads.
  //
  // Perl's `TeX.pool.ltxml` L44-47 acknowledges this as a known edge-
  // case of the `\ProvidesExplPackage` autoload pattern.
  //
  // Skip expl3 / xparse / l3keys2e / expl3-code — those legitimately
  // leave expl3 active for their callers.
  {
    let (_, base, _ext) = pathname::split(pathname);
    let is_expl3_core = matches!(
      base.as_str(),
      "expl3" | "xparse" | "l3keys2e" | "expl3-code"
    );
    // Use grandparent_in_expl3 (snapshotted before `\@pushfilename`)
    // rather than entered_expl3 (snapshotted after the push flipped `_`
    // to SUB). Without this, sub-loads inside an active expl3 frame
    // saw entered_expl3=false (because of the push's `\ExplSyntaxOff`)
    // and over-fired `\ExplSyntaxOff` at exit, which then leaks SUB
    // into the grandparent's continued reading once `\@popfilename`
    // pops the status stack and would otherwise restore `\ExplSyntaxOn`.
    // Witness: `\usepackage{xsavebox}` minimal repro (xsavebox →
    // sys_load_backend → l3backend-dvips.def); arXiv:2509.05997/.07893/
    // .02344, 2510.13206/.13942/.17317.
    // One-directional cleanup (grandparent-guarded, as before — the real
    // `\@pushfilename` expl3 hook runs BEFORE our entry snapshot, so a
    // bidirectional entry/exit restore mis-reads a grandparent-ON chain as
    // OFF and re-breaks the xsavebox witness):
    if std::env::var("LATEXML_EXPL_TRACE").is_ok() {
      eprintln!(
        "EXPL-EXIT request={request:?} is_core={is_expl3_core} grandparent={grandparent_in_expl3} handleopts={handleoptions} us_letter={} expl_on={} off_defined={}",
        lookup_catcode('_') == Some(Catcode::LETTER),
        expl_syntax_on(),
        lookup_definition(&T_CS!("\\ExplSyntaxOff"))?.is_some()
      );
    }
    // Fire ONLY for handleoptions frames (\usepackage/\documentclass —
    // where the real kernel's \@popfilename restores the expl status).
    // A PLAIN \input (handleoptions=false: ctex's `\file_input:n` of
    // ctex-engine-pdftex.def, .cfg, .spa sub-files) restores NOTHING in
    // real TeX — the loading code manages its own state (ctexhook's
    // \ctex_push_file:/\ctex_pop_file: expl-status stack). Firing here
    // mid-class fought that machinery and leaked FULL expl3 state past
    // `\documentclass{ctexart}` (space=9/`:`=11/`_`=11 at document
    // level), garbling pgfutil-common's space-trick and cascading 1001
    // errors in every ctex+tikz doc (hfutexam ×4, beautybook, gckanbun).
    // Only when the file left expl3 syntax ON, by expl3's own flag (`\l__kernel_expl_bool`, which `\ExplSyntaxOn`
    // sets and the `\ExplSyntaxOff` it arms clears, expl3-code.tex:242-272), not by `_`'s catcode: etextools.sty:35-56
    // makes `_` a letter for its own code and restores it in its own `\AtEndOfPackage` (:55); firing here left `/`
    // catcode 8 after the load and broke siunitx's `\AtBeginDocument` code (2606.06323).
    if !is_expl3_core
      && handleoptions
      && !grandparent_in_expl3
      && expl_syntax_on()
      && lookup_definition(&T_CS!("\\ExplSyntaxOff"))?.is_some()
    {
      let _ = invoke_token(&T_CS!("\\ExplSyntaxOff"));
    }
    // PARTIAL-leak normalization: space=catcode 9 (ignored) while `_` is
    // NOT a letter is an invalid half-ExplSyntax state no legitimate flow
    // produces (`\ExplSyntaxOn` sets both, `Off` clears both). l3backend-
    // *.def loaded nested under a raw class (jlreq/ctex → expl3.sty →
    // l3backend) left exactly this state, and every later raw file then
    // lost its space tokens: pgfkeys' space-delimited `\def\: {…}` idiom
    // broke and its .code/.style handler bodies EXECUTED, leaking `#1`
    // to the stomach (misdefined:# — gckanbun/ctex/jlreq tail; Perl
    // clean; ctex+tikz min-repro 1001→101 errors with this fix).
    if lookup_catcode(' ') == Some(Catcode::IGNORE) && lookup_catcode('_') != Some(Catcode::LETTER)
    {
      assign_catcode(' ', Catcode::SPACE, None);
    }
  }

  assign_value_sym(
    crate::pin!("INTERPRETING_DEFINITIONS"),
    was_interpreting,
    None,
  );
  assign_value("INCLUDE_STYLES", was_including_styles, None);
  expire_state_unlocked();

  // Perl Package.pm L2376/L2393 Lets \ver@<file> to \fmtversion
  // UNCONDITIONALLY — clobbering the version string the file's own
  // \ProvidesPackage just recorded, so every date guard downstream
  // (\GetFileInfo, \@ifpackagelater, toptesi.cls L44-73's version
  // comparison) reads the format date instead of the package's. Real LaTeX
  // keeps the declared string. OXIDIZED_DESIGN #169 (surpass-Perl,
  // user-approved 2026-08-31): apply \fmtversion only as a FALLBACK when
  // the file declared nothing — the same guarded idiom the LTXML-binding
  // loader above already uses. Witnesses: the 12-doc toptesi cluster
  // ("the sty file you are using has a date of <empty>" abort). Guard:
  // cluster_package_guards::raw_provides_version_survives.
  // (not when the file set the macro itself, fontenc.sty:123's `\relax`: only a query's `\relax` from before the read)
  if still_loading_mark(request, &loading_mark)
    || (!file_loaded(request) && lookup_meaning(&ver_cs) == ver_before)
  {
    let_i(&ver_cs, &T_CS!("\\fmtversion"), Some(Scope::Global));
  }

  Ok(())
}

/// The state mapping of the files read as the document's content ([`load_tex_content`]: the main file, each
/// `\input`/`\include` of content, a `literal:` source as its text) to their reading order: the document's own text,
/// which the title-page check reads for the words the document wrote (latexml_engine
/// `base_utilities::frontmatter::title_page_check`). Rust-only. A mapping, so a book of thousands of files interns each
/// path once (issue 1011: a list re-interned whole per file filled the arena).
pub const CONTENT_FILES: &str = "lx_content_files";

/// The document's content files ([`CONTENT_FILES`]), in the order they were first read.
pub fn content_files() -> Vec<String> {
  let mut files: Vec<(i64, SymStr)> = with_value(CONTENT_FILES, |files| match files {
    Some(Stored::HashStored(files)) => files
      .0
      .iter()
      .filter_map(|(path, order)| match order {
        Stored::Int(order) => Some((*order, *path)),
        _ => None,
      })
      .collect(),
    _ => Vec::new(),
  });
  files.sort_unstable();
  files
    .into_iter()
    .map(|(_, path)| arena::to_string(path))
    .collect()
}

/// Note `path` as one of the document's content files ([`CONTENT_FILES`]), once.
fn note_content_file(path: &str) {
  if lookup_mapping(CONTENT_FILES, path).is_some() {
    return;
  }
  let order = with_value(CONTENT_FILES, |files| match files {
    Some(Stored::HashStored(files)) => files.len(),
    _ => 0,
  });
  assign_mapping(
    CONTENT_FILES,
    path,
    Some(Stored::Int(i64::try_from(order).unwrap_or(i64::MAX))),
  );
}

/// Whether `\everyeof` holds tokens: an `\input` under it feeds a reader of the file's tokens, so no binding answers
/// it (see [`input`]).
fn everyeof_is_set() -> bool {
  matches!(
    lookup_register("\\everyeof", Vec::new()),
    Ok(Some(crate::definition::register::RegisterValue::Tokens(tokens))) if !tokens.is_empty()
  )
}

/// TeX's `\input` of `path` while definitions are read and `\everyeof` is set: the file's text joins the input
/// stream under the current catcodes and ends with the `\everyeof` tokens, for the reader that set them. Neither
/// content of the document (no [`CONTENT_FILES`] entry, no binding) nor a definitions file (no loaded mark).
fn read_as_token_list(path: &str) -> Result<()> {
  let content = crate::binding::virtual_files::vfs_read(path);
  gullet::open_mouth(
    Mouth::create(path, MouthOptions {
      notes: true,
      content,
      ..MouthOptions::default()
    })?,
    true,
  );
  gullet::mark_everyeof_mouth()
}

pub fn load_tex_content(path: &str, _options: InputOptions) -> Result<()> {
  // If there is a file-specific declaration file (name_tex.rs), load it first!
  // TODO: is this `.latexml` variation still relevant in the Rust port?
  let _has_binding = if !pathname::is_literaldata(path) {
    let (_dir, base, _ext) = pathname::split(path);
    load_external_binding(&base)?.is_some() || load_binding(&base)?.is_some()
  } else {
    false
  };

  note_content_file(path);
  // Open a mouth for that TeX content
  // Empty virtual files exist too (see load_definitions above).
  let cached_opt = crate::binding::virtual_files::vfs_read(path);
  gullet::open_mouth(
    Mouth::create(path, MouthOptions {
      notes: true,
      content: cached_opt,
      ..MouthOptions::default()
    })?,
    true,
  );
  // eTeX inserts the CURRENT `\everyeof` token list at the end of EVERY
  // `\input` file, not only a `\scantokens` pseudo-file (etex.web §362: the
  // list is begun before `end_file_reading`, so a delimited scan may consume
  // it and no more). Line-reader idioms depend on that terminator: tikzlings'
  // `\CommentInput` (tikzmarmots-doc.tex:44-105, `\tex_everyeof:D{\q_nil^^M}`
  // + `\tex_input:D`, one `\__tikzlings_process_line:w #1^^M` per line),
  // stex.sty:2633 smsmode, expl3 `\file_get:nnN` (expl3-code.tex:12530-12551,
  // `\__file_get_do:Nw #1#2 \c__file_marker_tl` scanning across the file).
  // Without the mark the reader ran into the enclosing document and looped at
  // its true end (tikzmarmots-doc 0→501 errors + Fatal, tikzlings-doc 35→536,
  // sweep 28). Guard: `perfect_kernel_batch51::input_file_end_inserts_everyeof`.
  gullet::mark_everyeof_mouth()
}

/// Pass the sequence of @options to the package $name (if $ext is 'sty'),
/// or class $name (if $ext is 'cls').
/// Perl Package.pm: PassOptions($name, $ext, @options)
/// Stores options to be processed when the package/class is loaded.
///
/// The raw record is the options re-read with standard catcodes
/// ([`option_argument_tokens`]): these lists come from the loader's explicit
/// `[…]` or from a binding, already expanded. `\PassOptionsToPackage` /
/// `\PassOptionsToClass` keep their argument tokens instead, through
/// [`pass_options_with_raw`].
pub fn pass_options(name: &str, ext: &str, options: Vec<String>) -> Result<()> {
  let raw = option_argument_tokens(&options.join(","));
  pass_options_with_raw(name, ext, options, raw)
}

/// latex.ltx:18509-18526 `\@pass@ptions`, the single writer of both option
/// records. `\opt@<name>.<ext>` is the `\protected@xdef`ed list the loader
/// and `\ProcessOptions` read (here a State list of strings). `\@raw@opt@<name>.<ext>`
/// holds the unprocessed argument tokens, accumulated comma-separated
/// (:18521-18525): `\gdef` on the first pass, `\g@addto@macro{,#2}` after.
/// ltkeys' `\ProcessKeyOptions` reads only this record (:19398, :19457-19470).
///
/// OXIDIZED_DESIGN #164. LaTeXML's binding-level loader bypasses the kernel's,
/// so the record was never made and every `\ProcessKeyOptions` package dropped
/// its options (codedescribe `[strict,infograb]`, 10 TL-doc bundles). It is
/// written from `\PassOptionsTo*` too, so tudapub.cls:194's `\exp_args:Nx
/// \PassOptionsToPackage{paper=…}{tudarules}` reaches tudarules
/// (DEMO-TUDaPhD). It is written at pass time, so it exists before the load and
/// holds the tokens themselves: fduthesis.cls:193-202 and hustthesis.cls:197
/// pass `linespread = \c__fdu_line_spread_fp` to ctexbook, whose
/// x-expanded, re-tokenized spelling fell apart into `\s`, `__fp`… at
/// ctexbook.cls:336 `\ProcessKeyOptions` (TeX Live class census 2026-09-24).
/// It is defined for every load, an option-less one included (the empty
/// explicit list): scrhack.sty:284-293 forwards `\use:c{@raw@opt@setspace.sty}`
/// as an option of setspaceenhanced (ijsra, sweep 72; batch 56bq). Guards:
/// `perfect_kernel_batch53::process_key_options_sees_passed_options`,
/// `class_census::passed_options_keep_their_tokens`.
pub fn pass_options_with_raw(
  name: &str,
  ext: &str,
  options: Vec<String>,
  raw: Tokens,
) -> Result<()> {
  let key = s!("opt@{}.{}", name, ext);
  let raw_opt_cs = T_CS!(s!("\\@raw@opt@{}.{}", name, ext));
  // (a class's copy, read after its binding, passes its own: what the binding passed to `name` is dropped, and with it
  // what the document passed before both; no paper does, row PAGECOPYLATE)
  let copy = i64::from(crate::definition::origin::copy_provides());
  let passed_by_copy = s!("{key}:copy");
  if copy != 0 && ext == "cls" && lookup_int(&passed_by_copy) != copy {
    assign_value(&passed_by_copy, copy, Some(Scope::Global));
    assign_value(&key, Stored::None, Some(Scope::Global));
    let_i(&raw_opt_cs, &T_RELAX!(), Some(Scope::Global));
  }
  // (`\opt@<file>` is the list itself, latex.ltx:18514-18517: a pass after the load extends it, which a repeat load's
  // classic clash test, `\@if@ptions`, reads — a neurips_2022.sty copy's `\PassOptionsToPackage{numbers}{natbib}` after
  // the binding's natbib load, then the document's `\usepackage[numbers]{natbib}`: no clash, 2403.07005. Kept apart
  // from our `\opt@<file>`, which bindings read after the load as the load's own options: babel's main language.)
  if !options.is_empty() && file_loaded(&s!("{name}.{ext}")) {
    let passed_key = s!("{name}.{ext}_passed_after_load");
    let mut passed = lookup_string(&passed_key);
    for opt in &options {
      if !passed.is_empty() {
        passed.push(',');
      }
      passed.push_str(&option_key(opt));
    }
    assign_value(&passed_key, passed, Some(Scope::Global));
  }
  for opt in options {
    push_value(&key, arena::pin(&opt))?;
  }
  // `\@ifundefined`: a macro is a record, anything else (`\relax`) is not.
  let previous = match lookup_meaning(&raw_opt_cs) {
    Some(Stored::Expandable(defn)) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(tokens)) => Some(tokens.clone().unlist()),
      None => Some(Vec::new()),
      Some(_) => None,
    },
    _ => None,
  };
  let body = match previous {
    Some(mut tokens) => {
      tokens.push(T_OTHER!(","));
      tokens.extend(raw.unlist());
      Tokens::new(tokens)
    },
    None => raw,
  };
  def_macro(
    raw_opt_cs,
    None,
    body,
    Some(ExpandableOptions {
      scope: Some(Scope::Global),
      ..ExpandableOptions::default()
    }),
  )?;
  Ok(())
}

/// latex.ltx:18854-18867, after a package's end hook: options its `\ProcessOptions` marked processed (or the legacy
/// `\@unprocessedoptions` flag, `\relax` after kvoptions' `\ProcessKeyvalOptions`, kvoptions.sty:739) are done with;
/// otherwise `\@@unprocessedoptions` (:18923-18928) leaves the package's own options in `\@curroptions` — so a package
/// required with none sees what the last one left (epstopdf-base.sty:151). Its unknown-option errors are not raised here.
fn unprocessed_options(name: &str, ext: &str) -> Result<()> {
  let processed = remove_value(&s!("lx@options@processed@{name}.{ext}")).is_some();
  let legacy_relax = lookup_meaning(&T_CS!("\\@unprocessedoptions"))
    .is_some_and(|meaning| lookup_meaning(&T_RELAX!()).is_some_and(|relax| meaning == relax));
  if legacy_relax {
    let_i(
      &T_CS!("\\@unprocessedoptions"),
      &T_CS!("\\@undefined"),
      None,
    );
  }
  if processed || legacy_relax || ext != "sty" {
    return Ok(());
  }
  let opt_cs = T_CS!(s!("\\opt@{name}.{ext}"));
  let options = if lookup_definition(&opt_cs)?.is_some() {
    do_expand(opt_cs)?
  } else {
    Tokens::default()
  };
  def_macro(T_CS!("\\@curroptions"), None, options, None)
}

/// The control sequence a binding's `DeclareOption` defines, its name recorded as declared: Perl Package.pm:2421-2423,
/// `\ds@<option>` whole, and an empty name (Perl's false `$option`, as undef) is the default handler `\default@ds`.
pub fn declare_option_cs(option: &str) -> Result<Token> {
  if option.is_empty() {
    return Ok(T_CS!("\\default@ds"));
  }
  push_value("@declaredoptions", arena::pin(option))?;
  Ok(T_CS!(s!("\\ds@{option}")))
}

/// Perl Package.pm L2430-2465: ProcessOptions / ProcessOptions*
/// `inorder=false` (\ProcessOptions) — execute in declared order, default handler for undeclared
/// `inorder=true` (\ProcessOptions*) — execute in order passed, class options silently skipped
pub fn process_options(inorder: bool, keysets: &[&str]) -> Result<()> {
  process_options_by(inorder, keysets, true)
}

/// The options run as [`process_options`] runs them, for a package whose own options a key=value processor reads:
/// the kernel's `\ProcessKeyOptions` (latex.ltx:19379), kvoptions (kvoptions.sty:739), xkeyval (xkeyval.sty:132),
/// pgfopts (pgfopts.sty:32), l3keys2e (l3keys2e.sty:67), caption3 (caption3.sty:399). Each marks the options processed
/// at the package's end and leaves `\@curroptions` as it was.
pub fn process_key_options(inorder: bool, keysets: &[&str]) -> Result<()> {
  process_options_by(inorder, keysets, false)
}

/// A key=value processor's mark without running options here ([`process_key_options`]): the current package's
/// options are processed, and `\@curroptions` stays as it was at its end.
pub fn key_options_processed() -> Result<()> {
  let name = expand_if_defined(T_CS!("\\@currname"))?;
  let ext = expand_if_defined(T_CS!("\\@currext"))?;
  assign_value(
    &s!("lx@options@processed@{name}.{ext}"),
    true,
    Some(Scope::Global),
  );
  Ok(())
}

fn expand_if_defined(token: Token) -> Result<String> {
  Ok(if lookup_definition(&token)?.is_some() {
    do_expand(token)?.to_string()
  } else {
    String::new()
  })
}

fn process_options_by(inorder: bool, keysets: &[&str], sets_curroptions: bool) -> Result<()> {
  let currname_token = T_CS!("\\@currname");
  let currext_token = T_CS!("\\@currext");
  let name = if lookup_definition(&currname_token)?.is_some() {
    do_expand(currname_token)?.to_string()
  } else {
    String::new()
  };
  let ext = if lookup_definition(&currext_token)?.is_some() {
    do_expand(currext_token)?.to_string()
  } else {
    String::new()
  };
  let declared_options: VecDeque<Stored> = lookup_vecdeque("@declaredoptions").unwrap_or_default();
  let opt_key = s!("opt@{}.{}", name, ext);
  // latex.ltx:18557 `\ProcessOptions` reads `\@curroptions` from `\@ptionlist
  // {\@currname.\@currext}` (:18393) — the MACRO `\opt@<name>.<ext>`, which a
  // package may rewrite before processing: babel.sty:316-347 strips the
  // `language.modifier` syntax (`greek.polutoniko` → `greek`, the modifier
  // kept in `\bbl@mod@greek`) by redefining `\opt@babel.sty`. Perl
  // (Package.pm:2430-2465) and the former Rust read the State list the loader
  // stored, so babel still saw `greek.polutoniko` and raised "Unknown option"
  // (alphabeta-doc, hyperref-with-greek; SHARED). The macro is the source of
  // truth when it exists (the loader defines it from the same list, so they
  // agree unless a package rewrote it); the list is the fallback. Guard:
  // `perfect_kernel_batch54::processoptions_reads_the_rewritten_opt_macro`.
  // The read is :18557's `\protected@edef\@curroptions{…}`: a robust or protected command in an option value stands
  // (`\usepackage[figurename=\textsc{Fig}]{caption}` names the figures "Fig", not `\textsc`'s expansion; a full
  // expansion gave two undefined-command errors). Guard: `perfect_kernel_batch68h::caption_option_values_unexpanded`.
  let opt_cs = T_CS!(s!("\\{opt_key}"));
  let current_options: VecDeque<Stored> = if lookup_definition(&opt_cs)?.is_some() {
    let mut items: VecDeque<Stored> = VecDeque::new();
    let mut cur: Vec<Token> = Vec::new();
    let mut depth: i32 = 0;
    let push_item = |cur: &mut Vec<Token>, items: &mut VecDeque<Stored>| {
      let text = Tokens::new(std::mem::take(cur)).to_string();
      let text = text.trim();
      if !text.is_empty() {
        items.push_back(Stored::String(arena::pin(text)));
      }
    };
    let protect_regime = T_CS!("\\@unexpandable@protect");
    let read = || gullet::do_expand_partially(opt_cs);
    let expanded = if lookup_meaning(&protect_regime).is_some() {
      with_let(&T_CS!("\\protect"), &protect_regime, read)?
    } else {
      read()?
    };
    for t in expanded.unlist() {
      match t.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => depth -= 1,
        _ => {},
      }
      if depth == 0 && t.get_catcode() == Catcode::OTHER && t.with_str(|s| s == ",") {
        push_item(&mut cur, &mut items);
      } else {
        cur.push(t);
      }
    }
    push_item(&mut cur, &mut items);
    items
  } else {
    lookup_vecdeque(&opt_key).unwrap_or_default()
  };
  let class_options = lookup_vecdeque("class_options").unwrap_or_default();

  let collect_syms = |vdq: &VecDeque<Stored>| -> Vec<SymStr> {
    let mut list = Vec::new();
    for item in vdq.iter() {
      match item {
        Stored::String(s) => {
          list.push(*s);
        },
        Stored::Strings(ss) => {
          for s in ss.iter() {
            list.push(*s);
          }
        },
        _ => {},
      }
    }
    list
  };
  let cur_options_list = collect_syms(&current_options);
  let cls_options_list = collect_syms(&class_options);
  // latex.ltx:18555-18558: `\ProcessOptions` leaves the options it reads in `\@curroptions` (a key=value processor
  // does not), and at the package's end (:18597-18599) marks them processed, so the loader's `\@@unprocessedoptions`
  // does not reset it (`unprocessed_options`). epstopdf-base.sty:151 reads it.
  let cur_options_text = cur_options_list
    .iter()
    .map(|option| arena::with(*option, |o| o.to_string()))
    .collect::<Vec<_>>()
    .join(",");
  if sets_curroptions {
    def_macro(
      T_CS!("\\@curroptions"),
      None,
      Tokens!(ExplodeText!(cur_options_text)),
      None,
    )?;
  }
  assign_value(
    &s!("lx@options@processed@{name}.{ext}"),
    true,
    Some(Scope::Global),
  );

  if inorder {
    // Perl L2447-2453: ProcessOptions* — execute in the order passed
    // Class options: try executeOption_internal only (no default fallback)
    for option in &cls_options_list {
      let _ = execute_option_internal(*option, keysets)?;
    }
    // Current options: try executeOption, then default handler
    for option in &cur_options_list {
      if !execute_option_internal(*option, keysets)? {
        execute_default_option_internal(*option)?;
      }
    }
  } else {
    // Perl L2454-2461: ProcessOptions — execute in declared order
    let mut cur_set: HashSet<SymStr> = cur_options_list.iter().copied().collect();
    let mut cls_set: HashSet<SymStr> = cls_options_list.iter().copied().collect();

    for option in declared_options.iter() {
      match option {
        Stored::String(content) if cur_set.remove(content) || cls_set.remove(content) => {
          execute_option_internal(*content, keysets)?;
        },
        Stored::Strings(contents) => {
          for content in contents.iter() {
            if cur_set.remove(content) || cls_set.remove(content) {
              execute_option_internal(*content, keysets)?;
            }
          }
        },
        _ => {},
      }
    }
    // Only undeclared CURRENT options go to default handler (not class options).
    // Perl L2460-2461: "foreach my $option (@curroptions)" — class options excluded.
    // Iterate cur_options_list (Vec, ordered) instead of cur_set (HashSet,
    // unordered) so unknown options enter `@unusedoptionlist` in source
    // order. Otherwise `\documentstyle[a,b,c]` produces an arbitrary
    // dispatch order, which breaks paper-local option chains that depend
    // on left-to-right evaluation (e.g. `[aaspp4,tighten]` requires
    // aaspp4's bindings — \tightenlines — to be defined before tighten.sty
    // body fires; driver: astro-ph9707180).
    // latex.ltx:18587-18592 `\@process@pti@ns`: such an option still runs its `\ds@<option>` when one is defined
    // (`\@ifundefined`: not `\relax`) — a 2.09-style class `\def`s its handlers without `\DeclareOption` (gji.cls:61-70,
    // 2605.19951; biom.cls:48 `\def\ds@usenatbib`, 2606.12015) — and `\default@ds` only otherwise. Perl
    // (Package.pm:2476-2478) sends every one to the default handler (KNOWN_PERL_ERRORS #657). Only for the kernel's
    // `\ProcessOptions` (`sets_curroptions`): the key=value processors (`ProcessKeyOptions!`: kvoptions, xkeyval,
    // l3keys) do not look an undeclared option up as `\ds@<option>`.
    for option in &cur_options_list {
      if cur_set.contains(option) && !(sets_curroptions && execute_option_internal(*option, &[])?) {
        execute_default_option_internal(*option)?;
      }
    }
  }
  // Now, undefine the handlers
  for option in declared_options.iter() {
    let_i(&T_CS!(s!("\\ds@{}", option)), &T_RELAX!(), None);
  }
  // (latex.ltx:18595; its `\ProcessKeyOptions` leaves the last option standing, :19361)
  if sets_curroptions {
    empty_current_option();
  }
  Ok(())
}

/// latex.ltx `\let\CurrentOption\@empty`.
fn empty_current_option() { let_i(&T_CS!("\\CurrentOption"), &T_CS!("\\@empty"), None); }

thread_local! {
  /// Is an option's code (`\ds@<option>`, `\default@ds`) running, outside any load it makes?
  // tl: guard
  static RUNNING_OPTION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Run `body` as an option's code, or as none.
fn with_option_code<R>(running: bool, body: impl FnOnce() -> Result<R>) -> Result<R> {
  struct Before(bool);
  impl Drop for Before {
    fn drop(&mut self) { RUNNING_OPTION.set(self.0); }
  }
  let _before = Before(RUNNING_OPTION.replace(running));
  body()
}

/// Whether expl3 syntax is on, by expl3's own flag: expl3-code.tex:242 `\chardef\l__kernel_expl_bool`, set to 1 by
/// `\ExplSyntaxOn` and back to 0 by the `\ExplSyntaxOff` it arms (:243-272). False before expl3 is loaded.
fn expl_syntax_on() -> bool {
  lookup_definition(&T_CS!("\\l__kernel_expl_bool"))
    .ok()
    .flatten()
    .filter(|defn| defn.is_register())
    .and_then(|defn| defn.value_of(Vec::new()))
    .is_some_and(|value| crate::common::numeric_ops::NumericOps::value_of(value) == 1)
}

fn execute_option_internal(option: SymStr, keysets: &[&str]) -> Result<bool> {
  if let Some((qname, value)) = keyval_option_qname(option, keysets) {
    // Perl Package.pm handles `key=value` package options before normal
    // `\ds@...` lookup when ProcessOptions was given keysets. It digests
    // `\KV@<keyset>@<key>{<value>}`. Rust DefKeyVal entries without code
    // are ordinary macros, so also store the value under the qname for
    // package bindings that apply keyvals after ProcessOptions.
    assign_value(
      &qname,
      Stored::String(arena::pin(trim_option(&value))),
      Some(Scope::Global),
    );
    // The value is the option's ARGUMENT tokens (latex.ltx:18514 stores them
    // by `\protected@xdef`): standard catcodes, braces group, and keyval
    // strips one brace level (`\KV@@sp@def`) — `vmargin={0mm,0mm}` hands
    // `0mm,0mm` to the key, not `{0mm,0mm}` with OTHER braces (geometry
    // package options gave "Missing number" ×4; elzcards root-causer).
    let bare = value
      .strip_prefix('{')
      .and_then(|v| v.strip_suffix('}'))
      .unwrap_or(&value);
    let mut call = vec![T_CS!(s!("\\{qname}")), T_BEGIN!()];
    call.extend(option_argument_tokens(bare).unlist());
    call.push(T_END!());
    digest(Tokens::new(call))?;
    return Ok(true);
  }

  let cs = T_CS!(arena::with(option, |opt| s!("\\ds@{opt}")));
  // latex.ltx `\@use@ption`: `\@ifundefined{ds@<option>}` — a handler
  // `\let` to `\relax` (the class's `landscape`/`a4paper` after its own
  // `\ProcessOptions`, cleared below) counts as UNDEFINED, so the package's
  // `\DeclareOption*` default runs for it (geometry's `landscape,a4paper`
  // were silently swallowed as "declared"; Perl Package.pm:2481-2486 retains
  // the swallow — Rust matches `\@ifundefined`, OXIDIZED_DESIGN_DIVERGENCES
  // #223).
  if lookup_definition(&cs)?.is_some() && !x_equals(&cs, &T_RELAX!()) {
    // Perl Package.pm L2482: `DefMacroI('\CurrentOption', undef, $option)` —
    // tokenizes `$option` via Tokens(Explode($option)) so letters get
    // catcode LETTER and others OTHER. Babel's `\ifx\CurrentOption\bbl@tempa`
    // (where `\bbl@tempa{frenchb}` produces LETTER tokens) only matches when
    // our `\CurrentOption` body has the same catcodes. Real LaTeX's
    // `\CurrentOption` is the ARGUMENT tokens (latex.ltx:18514), so braces
    // GROUP: geometry's `\DeclareOption*{…\CurrentOption}` → `\setkeys*{Gm}
    // {vmargin={0mm,0mm}}` needs them (OTHER braces split the pair at its
    // comma: "Missing number" ×4). Standard-catcode tokenization keeps
    // babel's LETTER match and the braces.
    def_macro(
      T_CS!("\\CurrentOption"),
      None,
      option_argument_tokens(&arena::to_string(option)),
      None,
    )?;

    let unused = match remove_vecdeque("@unusedoptionlist") {
      Some(list) => list
        .into_iter()
        .filter(|item| {
          if let Stored::String(content) = item {
            *content != option
          } else {
            false
          }
        })
        .collect(),
      None => VecDeque::new(),
    };
    assign_value("@unusedoptionlist", Stored::VecDequeStored(unused), None);
    with_option_code(true, || digest(cs))?;
    Ok(true)
  } else {
    Ok(false)
  }
}

/// An option's ARGUMENT tokens (latex.ltx:18514 `\@pass@ptions` stores them by
/// `\protected@xdef`): letters LETTER (babel's `\ifx\CurrentOption\bbl@tempa`
/// match), braces GROUP (`vmargin={0mm,0mm}` is one pair for `\setkeys`), and
/// `@` a LETTER too — the list crossed a string, and a control word in it
/// came from package/class code where `@` is a letter (xebaposter.cls passes
/// `paperwidth=\xebaposter@finalpaperwidth`, a register token, to geometry;
/// re-read with `@` OTHER it split into the undefined `\xebaposter`; the
/// `\@raw@opt@` writer makes the same choice) — without the tokenizer's
/// end-of-line space, which is not part of the argument (`landscape␣` matched
/// no key).
pub fn option_argument_tokens(text: &str) -> Tokens {
  let mut toks = crate::mouth::tokenize_internal(TeXString::assembled(text.to_string())).unlist();
  while toks
    .last()
    .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
  {
    toks.pop();
  }
  Tokens::new(toks)
}

fn keyval_option_qname(option: SymStr, keysets: &[&str]) -> Option<(String, String)> {
  if keysets.is_empty() {
    return None;
  }
  let (key, value) = arena::with(option, |opt| {
    opt
      .split_once('=')
      .map(|(key, value)| (key.trim().to_string(), trim_option(value)))
  })?;
  if key.is_empty() {
    return None;
  }
  for keyset in keysets {
    let qname = crate::keyval::keyval_qname("KV", keyset, &key);
    if crate::keyval::keyval_get(&qname, "type").is_some() {
      return Some((qname, value));
    }
  }
  None
}

fn execute_default_option_internal(option: SymStr) -> Result<bool> {
  // Perl Package.pm L2494: `DefMacroI('\CurrentOption', undef, $option)`.
  // Same argument-token spelling as execute_option_internal.
  def_macro(
    T_CS!("\\CurrentOption"),
    None,
    option_argument_tokens(&arena::to_string(option)),
    None,
  )?;
  // (a class's `\DeclareOption*` code may ask for svjour's journal option files, which only it finds bound:
  // `author_files::bound_only_for_a_copy`)
  let _class_option = do_expand(T_CS!("\\@currext"))?
    .eq_text("cls")
    .then(crate::binding::author_files::ClassDefaultOptionGuard::new);
  with_option_code(true, || digest(T_CS!("\\default@ds")))?;
  Ok(true)
}

fn reset_options() -> Result<()> {
  assign_value(
    "@declaredoptions",
    Stored::VecDequeStored(VecDeque::new()),
    None,
  );
  let opt_unused_cs = if do_expand(T_CS!("\\@currext"))?.eq_text("cls") {
    "\\OptionNotUsed"
  } else {
    "\\@unknownoptionerror"
  };
  let_i(&T_CS!("\\default@ds"), &T_CS!(opt_unused_cs), None);
  Ok(())
}

/// Execute a list of options (Perl: ExecuteOptions).
/// Tries each option's \ds@{option} definition; logs unexpected ones.
pub fn execute_options(options: &[&str]) -> Result<()> {
  let mut unhandled = Vec::new();
  // (latex.ltx:18609-18615 puts the option it found back: an option's code may run others)
  let current_option = T_CS!("\\CurrentOption");
  with_let(&current_option, &current_option, || {
    for option in options {
      let sym = arena::pin(*option);
      if !execute_option_internal(sym, &[])? {
        unhandled.push(*option);
      }
    }
    Ok(())
  })?;
  for option in &unhandled {
    Info!(
      "unexpected",
      *option,
      s!("Unexpected options passed to ExecuteOptions '{option}'")
    );
  }
  Ok(())
}

pub struct RequireOptions {
  pub options:          Vec<String>,
  pub withoptions:      Option<Vec<String>>,
  pub extension:        Option<Cow<'static, str>>,
  pub searchpaths_only: bool,
  pub as_class:         bool,
  pub noltxml:          Option<bool>,
  pub notex:            Option<bool>,
  pub after:            Tokens,
}
impl Default for RequireOptions {
  fn default() -> Self {
    RequireOptions {
      options:          Vec::new(),
      withoptions:      None,
      extension:        None,
      notex:            None,
      noltxml:          None,
      as_class:         false,
      searchpaths_only: false,
      after:            Tokens!(),
    }
  }
}

/// An opinionated binding for \RequirePackage.
///
/// This (and `FindFile`) needs to evolve a bit to support reading raw .sty (.def, etc) files from
/// the standard texmf directories.  Maybe even use kpsewhich itself (INSTEAD of `pathname_find`
/// ???) Another potentially useful option might be that if we are reading a raw file,
/// perhaps it should just get digested immediately, since it shouldn't contribute any boxes.
/// OXIDIZED_DESIGN #177: a package requested by a source-tree relative path
/// (`\usepackage{../tex/tikzpingus}` — the CTAN layout where `doc/` and
/// `tex/` are siblings; 61 TL doc manuals) falls back to its basename when
/// the literal path resolves nowhere but the basename does. pdflatex and
/// Perl both fail in the installed tree (kpathsea misses `../tex/`), and the
/// whole manual's error mass follows from the package never loading. Only a
/// MISS is rerouted: a path that resolves (a paper's own `./mypkg`,
/// arXiv 0906.3507) still loads the local file. Guard:
/// `perfect_kernel_batch54::relative_package_path_falls_back_to_basename`.
/// A path that resolves to the very file its basename does (`\usepackage{graphics/graphicx}`, kpathsea's
/// `tex/latex/graphics/graphicx.sty`) is that package, and loads through the basename's binding when it has one:
/// the raw graphicx.sty over our graphics binding exhausted memory at the first `\rotatebox` (2309.12794).
fn source_tree_basename<'a>(name: &'a str, ext: &str) -> Cow<'a, str> {
  if !name.contains('/') {
    return Cow::Borrowed(name);
  }
  let base = name.rsplit('/').next().unwrap_or(name);
  if let Some(path) = find_file(&s!("{name}.{ext}"), None) {
    if !base.is_empty()
      && binding_exists(base, ext)
      && find_file(&s!("{base}.{ext}"), None).as_deref() == Some(path.as_str())
    {
      Info!(
        "loading",
        name,
        s!("'{name}.{ext}' is the installed '{base}.{ext}'; loading it as '{base}'")
      );
      return Cow::Owned(base.to_string());
    }
    return Cow::Borrowed(name);
  }
  if base.is_empty() || find_file(&s!("{base}.{ext}"), None).is_none() {
    return Cow::Borrowed(name);
  }
  Info!(
    "loading",
    name,
    s!("'{name}.{ext}' is not on disk; loading the installed '{base}.{ext}' instead")
  );
  Cow::Owned(base.to_string())
}

pub fn require_package(name: &str, mut options: RequireOptions) -> Result<()> {
  let ext = options.extension.as_deref().unwrap_or("sty").to_string();
  // A `"` quotes spaces in a file name and is not part of it (tex.ch `more_name`, as `tex_file_name` reads `\input`):
  // `\usepackage{"mydefs"}` opens `mydefs.sty` (2407.00688: not found, its `\r`/`\b`/`\g` kept their accent meanings).
  let unquoted: Cow<str> = if name.contains('"') {
    Cow::Owned(name.replace('"', ""))
  } else {
    Cow::Borrowed(name)
  };
  let name = source_tree_basename(&unquoted, &ext);
  let name = name.as_ref();
  if let Some((stem, target_ext)) = file_substitution::substitute(name, &ext)? {
    options.extension = Some(target_ext.clone().into());
    let loaded = require_package_file(&stem, &target_ext, options);
    file_substitution::share_load(&s!("{name}.{ext}"), &s!("{stem}.{target_ext}"));
    return loaded;
  }
  require_package_file(name, &ext, options)
}

/// [`require_package`] of the file itself: a substitute is not looked up again (latex.ltx:18740 resolves the name once;
/// 2610.38972's `src/x.sty` for `x.sty`).
fn require_package_file(name: &str, ext: &str, mut options: RequireOptions) -> Result<()> {
  // A stand-in's copy read after its binding (`read_stand_in_copy`) runs the very `\usepackage`/`\RequirePackage`
  // lines the binding's dependency scan stands in for, so they take the scan's test (`marked_loaded_unrecorded`,
  // latex.ltx:18750 `\@ifl@aded`): a package the document marked loaded is skipped (sn-jnl.cls:311
  // `\usepackage{program}` under sn-jnl-setup.sty's `\AddToHook{class/sn-jnl/before}`, 2201.11056).
  if crate::definition::origin::copy_provides() != 0 && marked_loaded_unrecorded(name, ext) {
    return Ok(());
  }
  // Perl Package.pm L2671-2672: notex defaults to true unless the user
  // explicitly set it, or INCLUDE_STYLES is true, or noltxml was passed
  // (a raw-only load explicitly requests raw TeX).
  // A source registered in `INTERPRETABLE_SOURCES` is one a binding (or the
  // kernel) has vouched for as safe to interpret — that is the point of the
  // registration — so it is raw-loaded even without `--includestyles`
  // (physics2.sty and its `phy-*` modules, fontawesome7.sty:
  // latex_constructs_rust_only.rs §10; the alternative was the wrong
  // glued-suffix fallback binding). Perl gates it on `notex` too, and so
  // misloads physics2 under its default configuration.
  if options.notex.is_none()
    && !lookup_bool("INCLUDE_STYLES")
    && !matches!(options.noltxml, Some(true))
    && lookup_mapping("INTERPRETABLE_SOURCES", &s!("{name}.{ext}")).is_none()
  {
    options.notex = Some(true);
  }
  // Perl Package.pm L2674: top-level \RequirePackage can be limited to
  // local sources via searchpaths_only. Triggered by the `localrawstyles`
  // option to latexml.sty (sets `INCLUDE_STYLES => 'searchpaths'`).
  // Only applies when raw TeX is allowed (notex==false); otherwise the
  // gate is moot since find_file won't search on-disk anyway.
  if !options.searchpaths_only
    && !matches!(options.notex, Some(true))
    && lookup_string("INCLUDE_STYLES") == "searchpaths"
  {
    options.searchpaths_only = true;
  }
  if options.extension.is_none() {
    options.extension = Some("sty".into());
  }
  // OXIDIZED_DESIGN #65 (#311): a package loaded inside a bracket LaTeXML ITSELF
  // opened must still end up defined at the outermost level, so hoist the load's
  // meaning-delta past it. Real LaTeX has no such bracket — `\@fileswithoptions`
  // (latex.ltx L18700) refuses to load at `\currentgrouplevel > 0` — but we
  // execute a subfile preamble the real `standalone.sty` gobbles (divergence
  // #63), which splits the package in half: frame-local definitions, global
  // hooks. Witness: `pgfcoreexternal.code.tex` L152
  // `\newif\ifpgf@external@grabshipout` popped with the child while its L171-179
  // `\AtEndDocument` reaches the parent's `\end{document}`. `tex.rs::def_autoload`
  // already used this snapshot/hoist pair for the mirror-image autoload failure
  // (witness 1711.11576).
  //
  // `subfile:<depth>`, not a bare depth test: a group the AUTHOR wrote must keep real
  // LaTeX's verdict — `{\usepackage{amsthm}}` leaves `\theoremstyle` undefined in
  // pdflatex and Perl alike, and rescuing it would emit fewer errors than Perl on
  // an authoring mistake (guards
  // `06_cluster_regressions::author_written_group_around_usepackage_still_loses_the_package`,
  // and `100_stale_autoload_no_runaway` from a fresh process). The
  // two cases are indistinguishable by anything cheaper: both are a group opened
  // inside the current file, while `inPreamble` is true, at `\currentgrouplevel`
  // 1. Refuted alternatives in #65 — dropping the brackets, and `\globaldefs=1`.
  let pre_keys = if is_scope_active(subfile_scope_here()) {
    Some(snapshot_top_frame_meaning_keys())
  } else {
    None
  };
  let subfile_load = SubfilePackageLoad::enter(pre_keys.is_some());
  let mode = lookup_mode();
  let result = input_definitions(name, InputDefinitionOptions {
    extension: options.extension,
    handleoptions: true,
    // Pass classes options if we have NONE!
    withoptions: if options.options.is_empty() {
      Some(Vec::new())
    } else {
      None
    }, // fake boolean use, multi-type in latexml... refactor?
    options: options.options,
    as_class: options.as_class,
    noltxml: options.noltxml.unwrap_or(false),
    notex: options.notex.unwrap_or(false),
    searchpaths_only: options.searchpaths_only,
    after: options.after,
    ..InputDefinitionOptions::default()
  });
  drop(subfile_load);
  if let Some(pre_keys) = pre_keys {
    hoist_top_frame_conditional_delta(&pre_keys);
    // (the load digests the file's name as text, `before_input_handle_options`, which begins a paragraph)
    if arena::with(mode, |mode| mode.ends_with("vertical")) && lookup_mode() != mode {
      assign_value_inplace_sym(crate::pin!("MODE"), mode);
    }
  }
  // Perl Package.pm L2679 maybeRequireDependencies is invoked from
  // input_definitions's miss-handler. But that handler only runs when
  // the file was NOT found at all. For paper-bundled .sty files that
  // raw-load successfully without a .sty.ltxml binding, we still need
  // to scan transitive \RequirePackage so that bound deps fire too.
  // Mirrors the same fix for load_class (search "cls.ltxml_loaded").
  // Witness 2208.07400 (paper-bundled emnlp2022.sty has
  // \RequirePackage{caption} + others; without scan, \captionsetup
  // and similar are undefined).
  if ext == "sty" && !lookup_bool(&s!("{name}.sty.ltxml_loaded")) {
    maybe_require_dependencies(name, "sty");
  }
  super::additions::note_package_asked(&s!("{name}.{ext}"));
  result
}

/// Load the binding of package `name` for another binding to build on, without the package counting as loaded — a
/// binding's way of borrowing a package the real one does not load (theorem.sty's and ntheorem.sty's bindings
/// borrow amsthm's theorem machinery; neither real package loads amsthm). Unless the document had loaded `name`
/// already, it is then marked unloaded ([`crate::state::mark_unloaded`]), and so is every file first loaded during the
/// borrow (amsthm's amsgen, [`crate::state::end_borrow`]): `\@ifpackageloaded{name}` is false, as in LaTeX, and the
/// document's own later `\usepackage{name}` loads the binding again, whose definitions then take over (amsthm.sty:77's
/// `\newtheorem`, amsthm_sty.rs `\lx@amsthm@newtheorem`); `"{name}.sty:borrowed"` tells that load it follows a
/// borrow. What the borrow defines carries `DefinitionOrigin::Borrowed`: in LaTeX those names do not exist, so they
/// yield to any later definition — the document's, or any raw file's, TeX Live's or the author's (`\newcommand`,
/// `\newenvironment`, `\providecommand`; latex_constructs `is_definable_latex`) — and the binding sets no lock while
/// `"{name}.sty:borrowing"` is set (amsthm's proof lock), except that natbib's locks (`\citet`, `\citep`, its
/// `\bibitem` internals) stay, and the ijcai binding lifts those on `\citet`/`\citep` (unless natbib was loaded
/// first), over its own IJCAI `\cite` and `\shortcite` (2107.13646). The names the borrowing package's real file
/// defines too the binding claims as its own ([`crate::state::claim_borrowed_meanings`]: ntheorem's `[amsthm]` proof,
/// theorem.sty's skips), and they do not yield. Not covered: a conditional (`\@ifundefined{proof}`) still
/// sees a borrowed name defined, and a local assignment of a borrowed name clears its mark for good
/// (`fallback_meanings`). Witnesses 2211.14033, 2512.06733 (ifacconf), 1507.02955 (cc.cls's ccproof.sty:56). Guards
/// `perfect_kernel_batch67p::{theorem_then_amsthm_takes_over, amsthm_before_theorem_stays_loaded}`,
/// `perfect_kernel_batch67ps::*`.
pub fn require_package_borrowed(name: &str) -> Result<()> {
  use crate::definition::origin::{DefinitionOrigin, OriginGuard};
  let file = s!("{name}.sty");
  let was_loaded = lookup_bool(&s!("{file}_loaded"));
  if was_loaded {
    return require_package(name, RequireOptions::default());
  }
  /// Clears `"{file}:borrowing"` and ends the borrow's file tracking on every path out of the load.
  struct Borrowing(String, Option<Vec<String>>);
  impl Drop for Borrowing {
    fn drop(&mut self) {
      assign_value(&s!("{}:borrowing", self.0), false, Some(Scope::Global));
      if let Some(outer) = self.1.take() {
        end_borrow(outer);
      }
    }
  }
  assign_value(&s!("{file}:borrowing"), true, Some(Scope::Global));
  let borrowing = Borrowing(file.clone(), Some(begin_borrow()));
  let result = {
    let _origin = OriginGuard::new(DefinitionOrigin::Borrowed);
    require_package(name, RequireOptions::default())
  };
  drop(borrowing);
  // (the borrowed package itself, also when it was tracked under another name)
  mark_unloaded(&file);
  assign_value(&s!("{file}:borrowed"), true, Some(Scope::Global));
  result
}

thread_local! {
  /// How many package loads in a standalone subfile bracket ([`require_package`]) are running.
  static SUBFILE_PACKAGE_LOAD: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// One package load's place in [`SUBFILE_PACKAGE_LOAD`]: entering counts the load when it runs in a
/// standalone subfile bracket, and dropping restores the outer count — also when the load unwinds (a
/// panic caught per paper by a reused worker thread), so a later conversion's `AddToMacro` is not
/// left local.
struct SubfilePackageLoad {
  outer: usize,
}

impl SubfilePackageLoad {
  fn enter(in_bracket: bool) -> Self {
    let outer = SUBFILE_PACKAGE_LOAD.with(|depth| {
      let outer = depth.get();
      if in_bracket {
        depth.set(outer + 1);
      }
      outer
    });
    SubfilePackageLoad { outer }
  }
}

impl Drop for SubfilePackageLoad {
  fn drop(&mut self) { let _ = SUBFILE_PACKAGE_LOAD.try_with(|depth| depth.set(self.outer)); }
}

/// Clears the count of package loads in a standalone subfile bracket, for a thread that starts over
/// ([`crate::reset_thread_engine`]).
pub fn reset_subfile_package_load() { SUBFILE_PACKAGE_LOAD.with(|depth| depth.set(0)); }

/// The scope of a binding's `AddToMacro`: global (Perl Package.pm:2545-2547), except in a package
/// loaded inside a standalone subfile bracket (OXIDIZED_DESIGN #63/#65), where the package's own
/// definitions are local to the bracket: a global addition outlived them, and every later table of
/// the main document called xcolor's undefined `\@xcolor@tabular@before` (2512.09430; Perl the
/// same, KNOWN_PERL_ERRORS #614). The addition then lives as long as the package does — and as in
/// pdflatex, where standalone.sty skips the sub-file's preamble, the main document's tables carry
/// no hook of a package only a sub-file loaded. OXIDIZED_DESIGN #543.
pub fn add_to_macro_scope() -> Scope {
  if SUBFILE_PACKAGE_LOAD.with(std::cell::Cell::get) > 0 {
    Scope::Local
  } else {
    Scope::Global
  }
}

/// Perl `AddToMacro($cs, @tokens)` (Package.pm:2534): append to a macro's expansion, unlocked, in
/// [`add_to_macro_scope`]; an undefined `cs` is an Error and is defined with the tokens, as latex.ltx's `\g@addto@macro`
/// does (OD #1036). One implementation for the `AddToMacro!` macro and Rhai's `AddToMacro`.
pub fn add_to_macro(cs: Token, tokens: Tokens) -> Result<()> {
  // Package.pm:2547 `locked => $$defn{locked}`: the addition keeps the macro's lock.
  let locked = lookup_bool(&format!("{cs}:locked"));
  let options = || {
    Some(ExpandableOptions {
      scope: Some(add_to_macro_scope()),
      nopack_parameters: true,
      locked,
      ..ExpandableOptions::default()
    })
  };
  match lookup_definition(&cs)? {
    // TeX's `\g@addto@macro` and Perl both err on an undefined cs (OD #1036); latex.ltx still defines it with the addition.
    None => {
      let message = s!("{cs} is not defined");
      Error!("undefined", cs, message, "Defining it with the addition");
      def_macro(cs, None, ExpansionBody::Tokens(tokens), options())
    },
    // (a macro in TeX, native here: the addition follows the native command, as in TeX, `expand_native_once`)
    Some(defn)
      if !defn.is_expandable()
        && let Some(native) = expand_native_once(&cs) =>
    {
      let _unlock_guard = local_state_unlocked_guard(true);
      let mut expansion = vec![native];
      expansion.extend(tokens.unlist());
      def_macro(
        cs,
        None,
        ExpansionBody::Tokens(Tokens::new(expansion)),
        options(),
      )
    },
    Some(defn) if !defn.is_expandable() => {
      let message = s!("{cs} is not an expandable control sequence");
      Warn!("unexpected", cs, message, "Ignoring addition");
      Ok(())
    },
    Some(defn) => {
      let expansion = match defn.get_expansion() {
        Some(ExpansionBody::Tokens(old)) if defn.get_parameters().is_none() => {
          let mut expansion = old.clone().unlist();
          expansion.extend(tokens.unlist());
          Tokens::new(expansion)
        },
        None if defn.get_parameters().is_none() => tokens,
        // (Perl drops the parameters and keeps the body, `#1` and all: KNOWN_PERL_ERRORS #1672)
        _ => expand_once_before(&cs, &defn, tokens)?,
      };
      // Package.pm:2545 `local $UNLOCKED = 1`: an addition may extend a `:locked` macro.
      let _unlock_guard = local_state_unlocked_guard(true);
      def_macro(cs, None, ExpansionBody::Tokens(expansion), options())
    },
  }
}

/// The calling file's option list — latex.ltx:18637 `\@loadwithoptions`
/// `\let`s `\opt@<callee>` to `\opt@\@currname.\@currext`, the shared half
/// of `\RequirePackageWithOptions` and `\LoadClassWithOptions` (Perl
/// `withoptions => 1`, Package.pm:2610 `opt@prevname.prevext`). Empty when no
/// file is being loaded.
pub fn calling_file_options() -> Result<Vec<String>> {
  let currname = if lookup_definition(&T_CS!("\\@currname"))?.is_some() {
    do_expand(T_CS!("\\@currname"))?.to_string()
  } else {
    String::new()
  };
  let currext = if lookup_definition(&T_CS!("\\@currext"))?.is_some() {
    do_expand(T_CS!("\\@currext"))?.to_string()
  } else {
    String::new()
  };
  Ok(if !currname.is_empty() {
    let key = s!("opt@{}.{}", currname, currext);
    lookup_vecdeque(&key)
      .unwrap_or_default()
      .iter()
      .filter_map(|item| match item {
        Stored::String(s) => Some(arena::to_string(*s)),
        _ => None,
      })
      .collect()
  } else {
    Vec::new()
  })
}

/// Perl: `RequirePackage($name, withoptions => 1)` — forward the calling
/// package/class's options ([`calling_file_options`]) to the required child
/// package as its explicit options list. Mirrors `load_class_with_options`
/// for the package path.
pub fn require_package_with_options(name: &str) -> Result<()> {
  let options = calling_file_options()?;
  require_package(name, RequireOptions {
    options,
    ..RequireOptions::default()
  })
}

/// Perl Package.pm L2759-2796: maybeRequireDependencies
/// When a package/class file has no binding AND raw TeX loading is disabled,
/// scan the raw file for \RequirePackage/\usepackage/\LoadClass declarations
/// and load any dependencies that DO have bindings. This is a "best effort"
/// fallback that gives us the dependency chain without interpreting raw TeX.
// Strict translation of Perl `Package.pm:maybeRequireDependencies`
// (L2759-L2796). Scan a raw .sty/.cls file for transitive
// `\RequirePackage`, `\usepackage`, and (for classes) `\LoadClass`
// declarations and route them through `require_package` / `load_class`
// so the corresponding bindings get pulled in even when the original
// file has no .ltxml binding.
/// The `\addbibresource` names declared in a raw `.sty`/`.cls` body.
///
/// Split out of [`maybe_require_dependencies`] so the extraction is testable
/// without state: it is the whole of the BEYOND-PERL behaviour described there.
/// A comma-separated argument declares several resources at once, as biblatex
/// allows.
fn scan_bib_resources(code: &str) -> Vec<String> {
  use regex::Regex;
  static BIBRES_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\addbibresource\s*(?:\[[^\]]*\])?\s*\{([^\}]*)\}").unwrap());
  let mut out = Vec::new();
  for cap in BIBRES_RE.captures_iter(code) {
    for part in cap[1].split(',') {
      let name = part.trim();
      // A name holding a control sequence (`\jobname.bib`, incgraph-doc.sty:58;
      // `\gitLog@bibfile`, gitlog.sty:111; cleanthesis `\cthesis@bibfile`) is
      // resolvable only at runtime, where the native `\addbibresource[]
      // Expanded` (biblatex_sty.rs) already pushes its expansion; the literal
      // can never name a file, and `\biblatex@printbibliography`'s exact-string
      // dedup kept both, so MakeBibliography reported the literal as a
      // missing bibliography (`Error:missing_file:\jobname.bib`; batch 56ga).
      if !name.is_empty() && !name.contains('\\') && !out.iter().any(|o: &String| o == name) {
        out.push(name.to_string());
      }
    }
  }
  out
}

#[cfg(test)]
mod bib_resource_scan_tests {
  use super::scan_bib_resources;

  /// A resource named through a control sequence is left to the runtime path.
  #[test]
  fn unexpanded_macro_names_are_skipped() {
    assert_eq!(
      scan_bib_resources(
        "\\addbibresource{\\jobname.bib}\n\\addbibresource{\\gitLog@bibfile}\n\\addbibresource{refs.bib}"
      ),
      vec!["refs.bib".to_string()]
    );
  }

  /// A journal class shipped with the paper declares the bibliography itself —
  /// `journaleducation.cls` (witness 2605.23724, 0 -> 35 entries),
  /// `cai26.cls` (2605.00270, 0 -> 25), `tau.cls` (2605.02720, 0 -> 31) — and
  /// the document then only writes `\printbibliography`. We never interpret
  /// that class, so this scan is the only place the declaration is visible.
  #[test]
  fn harvests_addbibresource_from_a_shipped_class() {
    assert_eq!(
      scan_bib_resources(r"\addbibresource{references.bib}"),
      vec!["references.bib"]
    );
    // A path, as journaleducation.cls writes it.
    assert_eq!(
      scan_bib_resources(r"\addbibresource{letters/refs.bib}"),
      vec!["letters/refs.bib"]
    );
    // biblatex's optional argument is skipped, not treated as the resource.
    assert_eq!(
      scan_bib_resources(r"\addbibresource[location=local]{tau.bib}"),
      vec!["tau.bib"]
    );
    // Several resources, and repeats collapse — naming a `.bib` twice would
    // make `\lx@bibliography` read it twice and double every entry.
    assert_eq!(
      scan_bib_resources("\\addbibresource{a.bib, b.bib}\n\\addbibresource{a.bib}"),
      vec!["a.bib", "b.bib"]
    );
    // Nothing to harvest is the common case and must stay empty.
    assert!(scan_bib_resources(r"\RequirePackage{biblatex}").is_empty());
  }
}

#[cfg(test)]
mod code_to_scan_tests {
  use super::{AlwaysRead, code_to_scan};

  /// What is left of a file's code for the scan, and whether TeX reads the `\X` in it whatever the options.
  #[test]
  fn skipped_branches_go_and_conditional_places_are_told() {
    for (code, left, always) in [
      (r"\iffalse\a\fi\X", r"\iffalse\fi\X", true),
      (
        r"\iffalse\a\ifx b c\else\fi\else\X\fi",
        r"\iffalse\else\X\fi",
        true,
      ),
      (
        r"\ifa\iffalse\else\b\fi\X\fi",
        r"\ifa\iffalse\else\b\fi\X\fi",
        false,
      ),
      (
        r"\let\ifa\iffalse \X \ifa\b\fi",
        r"\let\ifa\iffalse \X \ifa\b\fi",
        true,
      ),
      (r"\let\ifa=\iffalse \X", r"\let\ifa=\iffalse \X", true),
      (r"\iffalse{\fi\X}", r"\iffalse{\fi\X}", false),
      (r"\iffalse {\a}\X\fi\X", r"\iffalse\fi\X", true),
      (r"{\iffalse}\X\fi", r"{\iffalse}\X\fi", true),
      (
        r"\newif\ifa\ifa\b\else\c\fi\X",
        r"\newif\ifa\ifa\b\else\c\fi\X",
        true,
      ),
      (
        r"\expandafter\let\csname a\endcsname = \iffalse\X",
        r"\expandafter\let\csname a\endcsname = \iffalse\X",
        true,
      ),
      (r"\let\a b\ifa\X\fi", r"\let\a b\ifa\X\fi", false),
      (r"\ifa\X\fi", r"\ifa\X\fi", false),
      (
        r"\ifthenelse{\a}{\b}{\c}\X",
        r"\ifthenelse{\a}{\b}{\c}\X",
        true,
      ),
      (r"\DeclareOption{a}{\X}", r"\DeclareOption{a}{\X}", false),
      (r"{\ifa}\X", r"{\ifa}\X", true),
      ("é\\iffalse é%\\fi\n\\fi\\X", r"é\iffalse\fi\X", true),
    ] {
      let scanned = code_to_scan(code);
      assert_eq!(scanned, left, "{code}");
      let place = scanned.find(r"\X").expect("the place asked for");
      let mut always_read = AlwaysRead::new(&scanned);
      assert_eq!(always_read.holds(place), always, "{code}");
      // (the same after a later place was asked for, as the scan asks: `\RequirePackage`s, then `\usepackage`s)
      always_read.holds(scanned.len());
      assert_eq!(always_read.holds(place), always, "{code}");
    }
  }
}

fn maybe_require_dependencies(file: &str, ext_type: &str) {
  require_dependencies_except(file, ext_type, &[]);
}

/// Perl's `maybeRequireDependencies` (Package.pm:2776-2813) for `file` — load
/// the classes and packages its source names that have a binding — except the
/// classes and packages in `except`, for a binding that stands in for an
/// unbound class and chooses or has already loaded those itself.
pub fn require_dependencies_except(file: &str, ext_type: &str, except: &[&str]) {
  require_dependencies_filtered(file, ext_type, &|name| !except.contains(&name));
}

/// The same scan kept to the classes and packages in `only`: a binding that stands in for a file it does not
/// interpret, and loads its own choice of that file's packages, leaves to the paper's copy of the file the ones
/// whose choice differs between copies (the algorithm packages: icml2017.sty:72-73, which a paper edits to drop
/// `algorithmic` for `algpseudocode`; bmvc2k.cls, `algorithmic` or `algpseudocode` by year). The copy's
/// `\addbibresource` files are registered as by every scan (the bibliography deduplicates them). `false` when the
/// source has no such file (or it cannot be read), or when another scan is running (the re-entrancy guard), so the
/// binding takes its own default.
pub fn require_dependencies_only(file: &str, ext_type: &str, only: &[&str]) -> bool {
  require_dependencies_filtered(file, ext_type, &|name| only.contains(&name))
}

/// [`require_dependencies_except`] / [`require_dependencies_only`]: scan `file` and load the classes and packages
/// it names for which `keep` holds; `false` when there is no file to scan.
fn require_dependencies_filtered(file: &str, ext_type: &str, keep: &dyn Fn(&str) -> bool) -> bool {
  use regex::Regex;

  // Rust-only re-entrancy guard. Perl avoids this case by other means
  // (the call-site of `maybeRequireDependencies` is the only entry).
  thread_local! { static SCANNING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
  if SCANNING.with(|s| s.get()) {
    return false;
  }
  SCANNING.with(|s| s.set(true));
  struct ResetGuard;
  impl Drop for ResetGuard {
    fn drop(&mut self) { SCANNING.with(|s| s.set(false)); }
  }
  let _guard = ResetGuard;

  // EXECUTED-SET GATE (Rust-only, more-robust-than-Perl). When this file was
  // actually RAW-LOADED, its `\usepackage`/`\RequirePackage` constructors ran
  // for every require the load REACHED — recording `<pkg>.usepackage_executed`.
  // A candidate the regex finds in the text but that is NOT in that set is one
  // whose `\usepackage` never executed — i.e. it sits inside a FALSE `\if…\fi`
  // the raw-load already skipped (e.g. `\ifpdf … \usepackage{hyperref} … \fi`
  // with `\ifpdf` false). Perl never dep-scans a raw-loaded file, so it never
  // anticipates such a package; mirror that by skipping it. The gate applies
  // ONLY when the file raw-loaded (key `<file>.<ext>_raw_loaded`): in the
  // miss-handler / `INCLUDE_STYLES=false` path no constructor ran, so the set
  // is empty and we must NOT filter (keep the anticipation). The flag is
  // cumulative+global, so a candidate that DID execute anywhere is kept — only
  // never-executed ones are dropped, which can never be a false skip.
  // Witnesses 1910.05586 (hyperref in false `\ifpdf` → cleveref "must be loaded
  // after hyperref"), 1804.09301 (xcolor in false `\ifacl@hyperref`).
  let raw_loaded = lookup_bool(&s!("{file}.{ext_type}_raw_loaded"));

  // Perl L2777-2779 runs two separate substitutions, in this order:
  // first `\RequirePackage`, then `\usepackage`. Use two regexes so that
  // collected order matches Perl's call order to `$collect`.
  static REQ_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\RequirePackage\s*(?:\[([^\]]*)\])?\s*\{([^\}]*)\}").unwrap());
  static USE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\usepackage\s*(?:\[([^\]]*)\])?\s*\{([^\}]*)\}").unwrap());
  static CLS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\LoadClass\s*(?:\[([^\]]*)\])?\s*\{([^\}]*)\}").unwrap());
  // Matches a `\newcommand`/`\def`-family DEFINITION HEADER ending exactly at a
  // `{` — i.e. the brace that follows opens the macro BODY. Used to detect a
  // `\usepackage` that lives in a deferred macro body (loads only when the
  // macro is later expanded) vs one inside a load-time conditional.
  static DEF_BODY_HEADER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
      r"(?s)(?:\\(?:re|provide)?newcommand|\\DeclareRobustCommand)\*?\s*(?:\{\s*\\[A-Za-z@]+\s*\}|\\[A-Za-z@]+)\s*(?:\[[^\]]*\]\s*)*$|\\[egx]?def\s*\\[A-Za-z@]+[^{}]*$",
    )
    .unwrap()
  });
  // The `\def`-family sub-case of DEF_BODY_HEADER_RE, capturing the defined
  // macro NAME (without backslash). A `\def\<m>{… \RequirePackage{P} …}` body
  // is only truly deferred if `\<m>` is never invoked; the AMS-class idiom
  // `\def\@tempa{\RequirePackage{amsmath}}…\@tempa` invokes it immediately and
  // so DOES load P (witness ijnam.cls → amsmath → `{aligned}`, 1911.03415).
  static DEF_NAME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\\[egx]?def\s*\\([A-Za-z@]+)[^{}]*$").unwrap());
  // A require inside a `\DeclareOption{<opt>}{…}` (or `\DeclareOption*{…}`)
  // code-arm is CONDITIONAL on the option being selected (resolved later by
  // `\ProcessOptions`), so the dep-scan must not eagerly load it. Matches when a
  // group's preceding window ends at `…\DeclareOption{<opt>}` / `…\DeclareOption*`
  // — i.e. the `{` it precedes opens the option's code arm. (Does NOT match
  // `\DeclareOptionX`/`\ExecuteOptions`/`\ProcessOptions`.)
  static DECLARE_OPTION_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\\DeclareOption\*?\s*(?:\{[^{}]*\})?\s*$").unwrap());

  // Perl L2761: `FindFile($file, type => $type, noltxml => 1)`. `$file`
  // is BARE — `FindFile` glues on `.$type` itself per L2073-2076.
  let raw_path = find_file(
    file,
    Some(FindFileOptions {
      ext_type: Some(Cow::Owned(ext_type.to_string())),
      forbid_ltxml: true, // Perl `noltxml => 1`
      ..FindFileOptions::default()
    }),
  );
  let Some(path) = raw_path else { return false };

  // Perl L2762-2766: slurp file. Check filecontents-cache first for the
  // inline-cls/sty case (e.g. `\begin{filecontents}{alggeom.cls}`), then
  // fall through to disk. Without the cache check, papers that bundle
  // their .cls inline via filecontents miss the dep-scan and downstream
  // CSes that the (now-cached) cls would have hand-loaded stay
  // undefined. Witness: arXiv:2604.09738.
  let code = if let Some(cached) = crate::binding::virtual_files::vfs_read(&path) {
    cached
  } else {
    // Use read (bytes) + UTF-8 conversion so non-UTF-8 cls/sty files
    // (ISO-8859 with vendor copyright headers, e.g. cpc-hepnp.cls with
    // Chinese comments) still get scanned. read_to_string strict UTF-8
    // validation would error out, leaving \RequirePackage{fancyhdr} and
    // friends silently undiscovered. Witness 2203.16500.
    //
    // Fast path for valid UTF-8 (the overwhelming majority): `str::from_utf8`
    // SIMD-validates the whole slice in one pass, where `from_utf8_lossy`
    // walks it through the grapheme-aware `Utf8Chunks` iterator hunting for
    // invalid bytes — measurable on a 197 KB class file like ieeeconf.cls.
    // Byte-identical to the lossy path for valid UTF-8; fall back to lossy
    // only on invalid bytes. Same pattern as the per-line reader in `mouth.rs`.
    match std::fs::read(&path) {
      Ok(bytes) => match str::from_utf8(&bytes) {
        Ok(s) => s.to_string(),
        Err(_) => String::from_utf8_lossy(&bytes).into_owned(),
      },
      Err(_) => {
        Warn!(
          "I/O",
          "read",
          s!("Couldn't open {} to scan dependencies, $!", path)
        );
        return false;
      },
    }
  };

  // Perl L2776: strip comments (replacement empty); `\begin{comment}` and `\iffalse` blocks go too.
  let code = code_to_scan(&code);

  // DIVERGENCE FROM PERL (deliberate, more-robust): do NOT dep-load a
  // `\usepackage` / `\RequirePackage` that sits in a DEFERRED macro-definition
  // body (a `\newcommand` / `\def`-family body) — it loads only if that macro
  // is later expanded, which the dep-scan must not eagerly force. Requires
  // inside LOAD-TIME conditionals (`\IfFileExists{X.sty}{\usepackage{X}}`,
  // `\@ifundefined{..}{..}`, `\if…\usepackage…\fi`) DO execute during raw-load
  // and MUST still be picked up. (Perl never force-loads the deferred ones: for
  // a normally raw-loaded file it doesn't dep-scan at all, and the bundled deps
  // it wants in the binding-bypass case run at load.) Witnesses:
  //   - 1506.06200 — categorytheory.sty `\newcommand{\usediagrams}{\usepackage {diagrams}}` (never
  //     invoked) must be SKIPPED (else the `diagrams` stub's `locked` `\begin{diagram}` shadows the
  //     paper's tikz `{diagram}`).
  //   - 1703.03673 — iau.cls `\IfFileExists{amssymb.sty}{…\usepackage{amssymb}…}` must be KEPT
  //     (else `\bigstar` is undefined). An earlier brace-DEPTH filter wrongly skipped this
  //     conditional; the def-body check is precise.
  // A `\usepackage` is deferred iff ANY enclosing `{…}` group is opened directly
  // by a `\newcommand`/`\def` definition header.
  // Is `\<name>` INVOKED (not merely defined) somewhere in the file? A bare
  // control-sequence occurrence not directly preceded by a `\…def`/`\let`
  // introducer counts as an invocation. Used to tell an executed deferred-load
  // idiom (`\def\@tempa{…\RequirePackage{P}…}\@tempa`) from a never-called one.
  let is_invoked = |name: &str| -> bool {
    let pat = s!("\\{name}");
    let mut from = 0usize;
    while let Some(rel) = code[from..].find(&pat) {
      let at = from + rel;
      from = at + pat.len();
      // Full control sequence: next char must not extend the name.
      let after_ok = code[at + pat.len()..]
        .chars()
        .next()
        .is_none_or(|c| !c.is_ascii_alphabetic() && c != '@');
      if !after_ok {
        continue;
      }
      // Not a (re)definition: the chars just before `\name` aren't `…def`/`…let`.
      // Back up to a char boundary: a multi-byte char within 8 bytes of
      // `\name` would split a byte slice.
      let mut start = at.saturating_sub(8);
      while !code.is_char_boundary(start) {
        start -= 1;
      }
      let before = code[start..at].trim_end();
      if before.ends_with("def") || before.ends_with("let") {
        continue;
      }
      return true;
    }
    false
  };
  let in_macro_def_body = |start: usize| -> bool {
    let bytes = code.as_bytes();
    let mut stack: Vec<usize> = Vec::new();
    let mut i = 0usize;
    while i < start {
      match bytes[i] {
        b'\\' => {
          i += 2;
          continue;
        },
        b'{' => stack.push(i),
        b'}' => {
          stack.pop();
        },
        _ => {},
      }
      i += 1;
    }
    stack.iter().any(|&ob| {
      let lo = ob.saturating_sub(400);
      let window = code.get(lo..ob).unwrap_or(&code[..ob]);
      // A require inside a `\DeclareOption` code-arm is conditional (only the
      // option-selected arm runs, via `\ProcessOptions`) → defer it, even when
      // the arm `\def`s an INVOKED macro: aa/myaa.cls have
      //   \DeclareOption{ascii}{\def\aa@inputenc{\RequirePackage[ascii]{inputenc}}}
      //   …\DeclareOption{utf8}{…[utf8]…}  …  \aa@inputenc
      // where the single `\aa@inputenc` call would otherwise un-defer the FIRST
      // (ascii) arm via the `is_invoked` rule below and wrongly force
      // inputenc[ascii] (→ UTF-8 `ç` rejected). Perl defers all such (loads no
      // inputenc; the actual `utf8` default is the right answer and `ç` passes
      // through either way). Witness 1504.05963 (Perl 0 / Rust 1, now parity).
      if DECLARE_OPTION_RE.is_match(window) {
        return true;
      }
      // A `\def\<m>{…}` body only defers if `\<m>` is never invoked; an invoked
      // scratch macro (`\@tempa`) runs its body at load, so its require loads.
      if let Some(caps) = DEF_NAME_RE.captures(window) {
        return !is_invoked(&caps[1]);
      }
      // `\newcommand`/`\DeclareRobustCommand` user-command bodies stay deferred
      // (witness 1506.06200 `\newcommand{\usediagrams}{\usepackage{diagrams}}`).
      DEF_BODY_HEADER_RE.is_match(window)
    })
  };
  let top_level = |cap: &regex::Captures| -> bool {
    cap
      .get(0)
      .map(|m| !in_macro_def_body(m.start()))
      .unwrap_or(true)
  };

  // NOTE — a former Rust-only "conflicting option sets" heuristic was REMOVED
  // here (was: drop a package `\RequirePackage`'d / `\usepackage`'d with two or
  // more DIFFERENT option sets, as the signature of a deferred require inside a
  // `\def`/`\DeclareOption` body, e.g. aa.cls's
  // `\DeclareOption{ascii}{\def\aa@inputenc{\RequirePackage[ascii]{inputenc}}}`
  // …`{utf8}{…[utf8]…}`). It over-fired on a package required in BOTH arms of a
  // load-time `\if…\else…\fi` with different options — mutually exclusive, so
  // exactly one branch loads and the package MUST be kept. Witness: rist.cls's
  // `\ifpdf \RequirePackage[pdftex,…]{hyperref} \else \RequirePackage[dvipdfm,…]
  // {hyperref} \fi` (1912.00781: hyperref dropped → `\url` undefined). The
  // heuristic was also provably REDUNDANT: it only ever saw TOP-LEVEL requires
  // (the captures feeding it were `top_level`-filtered), but aa.cls's inputenc
  // lives in a `\def`/`\DeclareOption` BODY — already dropped by the def-body
  // `top_level` skip below, so it never entered the conflicting set at all. Perl
  // has no such gate (L2767-2774 is a plain dedup); the def-body `top_level` skip
  // plus the executed-set gate cover the legitimate cases faithfully.
  static OPT_SPLIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*,\s*").unwrap());
  // Perl Package.pm:2806/2810 `options => [split(/\s*,\s*/, $options)]`. An option naming a
  // macro undefined at the scan (easychair.cls:365 `\LoadClass[\@PaperFormat,…]{article}`)
  // names the scanned file's own definitions, which never run (the file is not executed,
  // OmniBus stands in): Perl keeps it an inert string, where the loaded class's option
  // processing here expands it, "undefined" for each. An option whose macros are defined
  // (`headheight=\baselineskip`) passes. Witnesses 2011.11995, 2211.09353, 2607.12736.
  static OPTION_CS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\([A-Za-z@]+|.)").unwrap());
  let scanned_options = |raw_opts: &Option<String>| -> Vec<String> {
    raw_opts
      .as_deref()
      .map(|s| {
        OPT_SPLIT
          .split(s)
          .filter(|option| {
            OPTION_CS
              .captures_iter(option)
              .all(|cs| has_meaning(&crate::T_CS!(format!("\\{}", &cs[1]))))
          })
          .map(|x| x.to_string())
          .collect()
      })
      .unwrap_or_default()
  };

  // Perl L2767-2774: shared `%dups` map, $collect closure splits on
  // `\s*,\s*` and only enrolls a package once, AND only if its
  // `.sty.ltxml_loaded` flag is unset.
  // (and, beyond Perl, the options of a package loaded already, by a binding or by an earlier line, where TeX surely reads
  // the line: a package that takes options at a repeat gets them, `repeat_handler`)
  let mut packages: Vec<(String, Option<String>)> = Vec::new();
  let mut repeats: Vec<(String, String, usize)> = Vec::new();
  let mut dups: rustc_hash::FxHashSet<String> = rustc_hash::FxHashSet::default();
  let mut collect = |pkg_csv: &str, raw_options: Option<&str>, at: usize| {
    for p in OPT_SPLIT.split(pkg_csv) {
      if p.is_empty() || !keep(p) {
        continue;
      }
      // Executed-set gate (see top of fn): when this file raw-loaded, drop a
      // candidate whose `\usepackage` never executed anywhere — it was inside a
      // false conditional the raw-load skipped.
      if raw_loaded && !lookup_bool(&s!("{p}.usepackage_executed")) {
        continue;
      }
      // Perl L2773: `!$dups{$p} && !LookupValue($p . '.sty.ltxml_loaded')`
      if !dups.contains(p) && !lookup_bool(&s!("{p}.sty.ltxml_loaded")) {
        packages.push((p.to_string(), raw_options.map(|s| s.to_string())));
        dups.insert(p.to_string());
      } else if let Some(options) = raw_options {
        repeats.push((p.to_string(), options.to_string(), at));
      }
    }
  };

  // Perl L2777: `\RequirePackage` first.
  for cap in REQ_RE.captures_iter(&code) {
    if !OPT_SPLIT.split(&cap[2]).any(keep) || !top_level(&cap) {
      continue;
    }
    let at = cap.get(0).map_or(0, |load| load.start());
    collect(&cap[2], cap.get(1).map(|m| m.as_str()), at);
  }
  // Perl L2778-2779: `\usepackage` second.
  for cap in USE_RE.captures_iter(&code) {
    if !OPT_SPLIT.split(&cap[2]).any(keep) || !top_level(&cap) {
      continue;
    }
    let at = cap.get(0).map_or(0, |load| load.start());
    collect(&cap[2], cap.get(1).map(|m| m.as_str()), at);
  }

  // Perl L2767/L2781-2782: `@classes` is class-only, NO dup-check.
  let mut classes: Vec<(String, Option<String>)> = Vec::new();
  if ext_type == "cls" {
    for cap in CLS_RE.captures_iter(&code) {
      if !top_level(&cap) {
        continue;
      }
      let class = cap[2].to_string();
      if !class.is_empty() && keep(&class) {
        classes.push((class, cap.get(1).map(|m| m.as_str().to_string())));
      }
    }
  }

  // BEYOND PERL: harvest `\addbibresource` too.
  //
  // A journal class shipped with the paper routinely declares the bibliography
  // itself — `journaleducation.cls` has `\addbibresource{letters/refs.bib}`,
  // `cai26.cls` has `references.bib`, `tau.cls` has `tau.bib` — and the
  // document then only writes `\printbibliography`. We do not interpret that
  // class (no binding, OmniBus fallback), so the resource was never registered
  // and `\printbibliography` had nothing to print: no `MakeBibliography` line
  // at all and an empty References section, even though the `.bib` ships with
  // the paper. This scanner is already reading the file for its dependencies,
  // so it is the one place that can see the declaration.
  //
  // Registering the name is enough — `\biblatex@printbibliography` pops the
  // list and routes it through `\lx@bibliography`, which resolves the file (and
  // deduplicates, so a document that ALSO declares the same resource does not
  // get a doubled bibliography). Papers that never load biblatex simply leave
  // the value unread. Audit family F4(c); witnesses 2605.23724, 2605.00270,
  // 2605.02720.
  for res in scan_bib_resources(&code) {
    let _ = push_value("biblatex_resources", Stored::String(arena::pin(res)));
  }

  // Perl L2784-2785: Info iff EITHER list is non-empty; message lists
  // class names then package names, separated by ',' (no space).
  if !classes.is_empty() || !packages.is_empty() {
    let names: Vec<&str> = classes
      .iter()
      .map(|(n, _)| n.as_str())
      .chain(packages.iter().map(|(n, _)| n.as_str()))
      .collect();
    Info!(
      "dependencies",
      "dependencies",
      s!("Loading dependencies for {}: {}", path, names.join(","))
    );
  }

  // Perl L2786-2789: foreach class — gate by `FindFile($class, type=>'cls',
  // notex=>1)`, then `LoadClass(..., options=>[split ...])`.
  for (class, raw_opts) in classes {
    if marked_loaded_unrecorded(&class, "cls") {
      continue;
    }
    if find_file(
      &class,
      Some(FindFileOptions {
        ext_type: Some(Cow::Borrowed("cls")),
        notex: true, // Perl `notex => 1`
        ..FindFileOptions::default()
      }),
    )
    .is_some()
    {
      let _ = load_class(&class, scanned_options(&raw_opts), Tokens::default());
    }
  }

  // Perl L2790-2793: foreach package — gate by `FindFile($pkg, type=>'sty',
  // notex=>1)`, then `RequirePackage(..., options=>[split ...])`.
  for (pkg, raw_opts) in packages {
    if marked_loaded_unrecorded(&pkg, "sty") {
      continue;
    }
    if find_file(
      &pkg,
      Some(FindFileOptions {
        ext_type: Some(Cow::Borrowed("sty")),
        notex: true, // Perl `notex => 1`
        ..FindFileOptions::default()
      }),
    )
    .is_some()
    {
      let _ = require_package(&pkg, RequireOptions {
        options: scanned_options(&raw_opts),
        ..RequireOptions::default()
      });
    }
  }
  // (the handlers are asked for first, now that the packages above have theirs; most files are never walked)
  let mut always_read = AlwaysRead::new(&code);
  for (pkg, raw_opts, at) in repeats {
    let mut options = scanned_options(&Some(raw_opts));
    options.retain(|option| matches!(repeat_handler(&s!("{pkg}.sty"), option), Ok(Some(_))));
    if !options.is_empty() && always_read.holds(at) {
      let _ = require_package(&pkg, RequireOptions {
        options,
        ..RequireOptions::default()
      });
    }
  }
  true
}

/// Is a dependency-scan candidate marked loaded while our records say it is not? The scan stands in for the scanned
/// file's own `\usepackage`/`\RequirePackage`/`\LoadClass` lines, and LaTeX skips such a line when `\ver@<name>.<ext>`
/// is defined and not `\relax` (latex.ltx:18750 `\@onefilewithoptions` → `\@ifl@aded`, latex.ltx:18397-18402): a
/// document that sets the marker before the class runs (`\AddToHook{class/sn-jnl/before}{…\gdef\csname
/// ver@program.sty\endcsname{9999/12/31}}`, sn-jnl-setup.sty of 2201.11056 — program.sty's active `|` breaks pgf)
/// suppresses the class's load. The marker can also come from a class or package read raw (memoir's
/// `\EmulatedPackage`, imakeidx.sty:61 `ver@makeidx.sty`, xcolor.sty:315 `ver@color.sty`) or from a binding
/// (biblatex's); LaTeX skips the line for each of them alike. Our own records (`_loaded`/`_raw_loaded`) say it is not
/// loaded, so without this the scan loads it (Perl Package.pm:2328-2330 consults only those records; KNOWN_PERL_ERRORS
/// #780, DIVERGENCES #605). Scan-only, by ruling (2026-10-16): `\usepackage`/`\RequirePackage` themselves keep the
/// records-only test (ruling 2026-10-14, no general loader `\ver@` rule). Guard:
/// `perfect_kernel_batch68f::scan_skips_a_package_the_document_marked_loaded`.
fn marked_loaded_unrecorded(name: &str, ext: &str) -> bool {
  let file = s!("{name}.{ext}");
  if lookup_bool(&s!("{file}_loaded")) || lookup_bool(&s!("{file}_raw_loaded")) {
    return false;
  }
  if !crate::binding::def::dialect::is_defined_token(&crate::T_CS!(s!("\\ver@{file}"))) {
    return false;
  }
  Info!(
    "dependencies",
    file.as_str(),
    s!("Skipping dependency {file}: it is marked loaded (\\ver@{file} is defined)")
  );
  true
}

/// Attach a resource (CSS, JavaScript, …) to the document being built.
///
/// Port of Perl `Package.pm:RequireResource` L3139-3158. A resource needs
/// either a pathname or inline content, and a mime-type: an absent type is
/// inferred from the pathname's extension (case-sensitively, as Perl's
/// `$resource_types{$ext}` lookup is), and a resource still lacking one after
/// that is skipped with a warning rather than emitted untyped.
///
/// The resource is queued as *pending* and folded into the document later,
/// covering Perl's `$LaTeXML::DOCUMENT ? addResource : PushValue(PENDING_RESOURCES)`
/// split — bindings routinely call this from a preamble, before any document
/// exists.
pub fn require_resource(mut resource: Resource) {
  if resource.name.is_empty() && resource.content.is_empty() {
    Warn!(
      "expected",
      "resource",
      "Resource must have a resource pathname or content; skipping"
    );
    return;
  }
  if resource.mimetype.is_empty() && !resource.name.is_empty() {
    // Perl Package.pm L3129: `my $ext = pathname_type($resource);` — no
    // case-folding; `$resource_types{$ext}` is a case-sensitive lookup.
    let ext = pathname::extension(&resource.name);
    resource.mimetype = resource_type(&ext);
  }
  if resource.mimetype.is_empty() {
    Warn!(
      "expected",
      "mime-type",
      "Resource must have a mime-type; skipping"
    );
    return;
  }

  // If we've got a document, go ahead & put the resource in.
  // if (document.is_some()) {
  //   document.as_mut().unwrap().add_resource(resource, resource);
  // } else {
  push_pending_resource(resource);
  // }
}

/// The options [`require_resource_with`] takes, Perl Package.pm:3134 `$resource_options`.
pub const RESOURCE_OPTIONS: [&str; 3] = ["type", "media", "content"];

/// Perl `RequireResource($resource, %options)` (Package.pm:3139-3158): `name` (empty for Perl's `undef`) with the
/// options `type`, `media` and `content`. Any other option is the Error Perl's `CheckOptions` raises
/// (Package.pm:1062-1067), and the resource is still required. An absolute URL (`https://…`) is kept as the link's
/// target: post-processing neither reads nor copies it (Perl Post/XSLT.pm:93). `origin` is who asks (OD #1249).
pub fn require_resource_with<K: AsRef<str>, V: Into<String>>(
  name: &str,
  options: impl IntoIterator<Item = (K, V)>,
  origin: ResourceOrigin,
) -> Result<()> {
  let mut resource = Resource {
    name: name.to_string(),
    origin,
    ..Resource::default()
  };
  let mut bad: Vec<String> = Vec::new();
  for (key, value) in options {
    match key.as_ref() {
      "type" => resource.mimetype = value.into(),
      "media" => resource.media = value.into(),
      "content" => resource.content = value.into(),
      other => bad.push(other.to_string()),
    }
  }
  if !bad.is_empty() {
    bad.sort();
    Error!(
      "misdefined",
      "RequireResource",
      s!("RequireResource does not accept options:{}", bad.join(", "))
    );
  }
  require_resource(resource);
  Ok(())
}

/// Does the class `name` resolve to a file of the TeX distribution, neither beside the document (its own directory or
/// below it, a `filecontents` one) nor beside `binding`'s own class?
pub(super) fn is_unrelated_distribution_class(name: &str, binding: &str) -> bool {
  let Some(path) = find_file(
    name,
    Some(FindFileOptions {
      ext_type: Some(Cow::Borrowed("cls")),
      forbid_ltxml: true,
      ..FindFileOptions::default()
    }),
  ) else {
    return false;
  };
  if pathname::is_literaldata(&path) || super::virtual_files::vfs_exists(&path) {
    return false;
  }
  let Ok(path) = std::fs::canonicalize(&path) else {
    return false;
  };
  if path.with_file_name(format!("{binding}.cls")).exists() {
    return false;
  }
  let directory = lookup_string("SOURCEDIRECTORY");
  directory.is_empty()
    || std::fs::canonicalize(&directory).is_ok_and(|directory| !path.starts_with(directory))
}

/// Perl: `LoadClass($name, withoptions => 1)` — load a class passing the
/// caller's class options through to the child. Reads `class_options` from
/// state (populated by the outer `\documentclass` invocation) and forwards
/// those as the child's options list, matching Perl Package.pm LoadClass's
/// `withoptions` branch.
/// `\LoadClassWithOptions` — the calling class's options go to the loaded
/// class (latex.ltx:18637 `\@loadwithoptions`, [`calling_file_options`]);
/// with no file on the load stack (a class binding delegating directly, e.g.
/// amsart → ams_core) the document class's recorded options stand in. The
/// `\LoadClassWithOptions` constructor once passed an EMPTY list, so a raw
/// class delegating its options (oblivoir.cls → oblivoir-utf.cls:77
/// `\if@AMSmath\RequirePackage{amsmath}`) never saw `[amsmath]` (istgame-doc).
pub fn load_class_with_options(name: &str, after: Tokens) -> Result<()> {
  let mut options = calling_file_options()?;
  if options.is_empty() {
    let class_opts = lookup_vecdeque("class_options").unwrap_or_default();
    options = class_opts
      .iter()
      .filter_map(|item| match item {
        Stored::String(s) => Some(arena::to_string(*s)),
        _ => None,
      })
      .collect();
  }
  load_class(name, options, after)
}
/// The format the class file `name` (the one a raw read would take: [`find_file`], no binding) declares, when it is
/// not LaTeX2e: its first `\NeedsTeXFormat{…}` outside a comment names another (`pLaTeX2e`: jarticle.cls:16 and the
/// other 18 pLaTeX/upLaTeX classes of TeX Live 2025). Read as text, the class is not run: each line up to its first
/// `%` not escaped by a backslash, the braced argument of the first `\NeedsTeXFormat` given one, its spaces trimmed. LaTeX
/// compares it with `\fmtname` and, when they differ, raises an error and stops reading the file
/// (latex.ltx:18663-18674 `\NeedsTeXFormat`: "The current input file will not be processed further, because it was
/// written for some other flavor of TeX"). A file without the declaration, or without a readable one, is LaTeX's (`None`).
fn declared_other_format(name: &str) -> Option<String> {
  let path = find_file(
    name,
    Some(FindFileOptions {
      ext_type: Some(Cow::Borrowed("cls")),
      forbid_ltxml: true,
      ..FindFileOptions::default()
    }),
  )?;
  let text = match crate::binding::virtual_files::vfs_read(&path) {
    Some(cached) => cached,
    None => match std::fs::read(&path) {
      Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
      Err(_) => return None,
    },
  };
  for line in text.split(['\n', '\r']) {
    let mut code_end = line.len();
    let mut escaped = false;
    for (at, c) in line.char_indices() {
      match c {
        '\\' => escaped = !escaped,
        '%' if !escaped => {
          code_end = at;
          break;
        },
        _ => escaped = false,
      }
    }
    // (a use without an argument is not the declaration: `\ifx\NeedsTeXFormat\undefined`, a LaTeX 2.09 test)
    for (at, _) in line[..code_end].match_indices("\\NeedsTeXFormat") {
      let rest = line[at + "\\NeedsTeXFormat".len()..code_end].trim_start();
      if let Some((arg, _)) = rest.strip_prefix('{').and_then(|r| r.split_once('}')) {
        let format = arg.trim();
        return (format != "LaTeX2e").then(|| format.to_string());
      }
    }
  }
  None
}

/// The binding a class without one of its own is read with: Perl's step (Package.pm:2711-2716), the longest binding
/// name the class starts with (`mysvjour3` → `svjour3`, `mn2ebis` → `mn2e`, `IEEEtranTCOM` → `IEEEtran`), then a
/// Rust-only step: one equal to it but for case (2406.08163); `None` → OmniBus. A path-prefixed class whose basename
/// names a binding (`misc/ieeetran` → `IEEEtran`, 2105.02087) never gets here: [`class_binding_for_path`] loads that
/// binding first.
pub(super) fn class_binding_alternate(name: &str) -> Option<&'static str> {
  let mut sorted: Vec<&'static str> = get_class_binding_names()
    .into_iter()
    .filter(|n| *n != "OmniBus" && *n != name)
    .collect();
  sorted.sort_by_key(|n| std::cmp::Reverse(n.len()));
  // Strict-case prefix first (Perl-faithful: `$class =~ /^\Q$_\E/`), then
  // a case-insensitive fallback for binding entries that differ from the
  // class name ONLY in capitalization (e.g. `WileyNJDv5` class vs a
  // `wileyNJDv5` binding entry, witness 2406.08163). The ci fallback uses
  // FULL equality, NOT prefix: a ci-PREFIX match wrongly fired
  // `AAAI-Std` → `aa` (the 2-char A&A astronomy binding) because
  // `"aaai-std".starts_with("aa")` — but Perl's case-SENSITIVE `/^aa/`
  // against `AAAI-Std` finds nothing, so Perl falls back to OmniBus
  // (which defines `\address`). Full ci-equality keeps the
  // capitalization-only Wiley case while matching Perl's no-match →
  // OmniBus for AAAI-Std. Witness 2008.08548.
  sorted
    .iter()
    .copied()
    .find(|candidate| name.starts_with(candidate))
    .or_else(|| {
      sorted
        .iter()
        .copied()
        .find(|candidate| name.eq_ignore_ascii_case(candidate))
    })
}

/// The class binding a path-prefixed class names by its basename (`lib-acm/acmart` → `acmart`, `misc/ieeetran` →
/// `IEEEtran`, `JINST-Sample-files/JINST` → `JINST`): exact case first, then a case-insensitive full match, as
/// `pathname_find` matches (Util/Pathname.pm:383-389). Perl finds that binding directly, as the request's own file:
/// `FindFile_aux` looks `<class>.cls.ltxml` up in the installation's `Package` directory, which `candidate_pathnames`
/// adds WITHOUT the request's directory (Package.pm:2125-2128, Util/Pathname.pm:340-341) — so it loads it silently, with
/// no missing status, no warning and no dependency scan of the shipped class (`LoadClass`'s alternate branch,
/// Package.pm:2715-2733, is never reached). A full match only, never a prefix (`AAAI-Std` is not `aa`). Witnesses
/// 2605.00109, 2605.25901, 2606.20651 (`lib-acm/acmart`, 43 such tasks in 2605+2606), 1504.01965 (JINST),
/// 2105.02087 (misc/ieeetran).
fn class_binding_for_path(name: &str) -> Option<&'static str> {
  let basename = name.rsplit(['/', '\\']).next().unwrap_or(name);
  if basename == name || basename.is_empty() {
    return None;
  }
  let names = get_class_binding_names();
  names
    .iter()
    .copied()
    .find(|candidate| *candidate == basename)
    .or_else(|| {
      names
        .iter()
        .copied()
        .find(|candidate| basename.eq_ignore_ascii_case(candidate))
    })
}

/// Is a class loading now ([`load_class`] entered and not yet returned)? A class's own tests are answered by what it
/// has defined so far (`state::class_defines_chapter`).
pub fn class_loading() -> bool { CLASS_LOAD_DEPTH.with(|d| d.get()) > 0 }

/// Load a document class — the `\documentclass` / `\LoadClass` implementation,
/// port of Perl `Package.pm:LoadClass` L2702-2730.
///
/// Resolution runs [`input_definitions`] for `<name>.cls`, then Perl's
/// three-step fallback when that yields no binding: the longest known
/// `.cls.ltxml` binding whose name PREFIXES the requested class (so an
/// author-renamed `IEEEtranTCOM.cls` still gets the `IEEEtran` binding), and
/// failing that `OmniBus`, the generic class supplying frontmatter, counter and
/// theorem definitions. Whether the raw `.cls` may be read at all is the
/// `INCLUDE_CLASSES` value's call (`searchpaths` restricts it to local
/// sources); by default it may not, because a raw load that "succeeds" would
/// suppress the OmniBus fallback while providing none of its bindings.
///
/// See [`load_class_with_options`] for Perl's `withoptions => 1` variant. The
/// per-branch reasoning, and the arXiv witnesses behind it, are in the body
/// comments.
pub fn load_class(name: &str, options: Vec<String>, after: Tokens) -> Result<()> {
  if let Some((stem, ext)) = file_substitution::substitute(name, "cls")? {
    let loaded = load_class_file(&stem, options, after);
    file_substitution::share_load(&s!("{name}.cls"), &s!("{stem}.{ext}"));
    return loaded;
  }
  load_class_file(name, options, after)
}

/// [`load_class`] of the file itself: a substitute is not looked up again.
fn load_class_file(name: &str, options: Vec<String>, after: Tokens) -> Result<()> {
  // (a stand-in class's copy has one class slot, which its binding's base class fills: OXIDIZED_DESIGN_DIVERGENCES
  // #736)
  if binding_base_class_stands_for(name)? {
    return Ok(());
  }
  // A class loaded while another class loads — `\LoadClass`, a binding's
  // base class, the dependency scan's harvest — is nested: its options are
  // its own, never global options (`InputDefinitionOptions::nested_class`,
  // KPE #304). Only the outermost load is the document class.
  let nested_class = CLASS_LOAD_DEPTH.with(|d| d.get()) > 0;
  CLASS_LOAD_DEPTH.with(|d| d.set(d.get() + 1));
  struct ClassLoadDepthGuard<'a>(&'a str);
  impl Drop for ClassLoadDepthGuard<'_> {
    fn drop(&mut self) {
      CLASS_LOAD_DEPTH.with(|d| d.set(d.get() - 1));
      super::additions::note_base_class(self.0);
    }
  }
  let _guard = ClassLoadDepthGuard(name);

  // Perl Package.pm LoadClass: $options{notex}=1 unless LookupValue('INCLUDE_CLASSES').
  // Defaults to NOT loading raw .cls. Only .cls.ltxml bindings are considered;
  // if the binding is missing, fall through to OmniBus (below). Allowing raw
  // .cls to "succeed" the load prevents the OmniBus fallback that provides
  // generic frontmatter / counter / theorem bindings.
  //
  // PERL-FAITHFUL (2026-05-30): a directory prefix does NOT force a raw .cls
  // load. Perl resolves a path-prefixed class to its basename BINDING when one
  // exists, else OmniBus — it loads `IEEEtran.cls.ltxml` for
  // `\documentclass{misc/ieeetran}` and falls to OmniBus for
  // `\documentclass{JINST-Sample-files/JINST}`. The basename→binding match is
  // handled in the `alternate` search below (it strips the path). Forcing a raw
  // load for any path-prefixed name (the old `&& !has_path_prefix` exception)
  // broke bundled classes whose raw load is semantically incomplete — JINST's
  // begin-document `\author`/`\abstract` checks fire and `\abstract@cs` is left
  // undefined, where Perl (OmniBus) is clean. Witness 1504.01965; the
  // misc/ieeetran case (2105.02087) now matches Perl via the basename binding.
  // That holds under `notex` (INCLUDE_CLASSES off). The arXiv profile's raw classes (`localrawclasses` since 62k,
  // `rawclasses` since 67v; DIVERGENCES #444) interpret a class with no binding route raw, path-prefixed or not. JINST's begin-document checks,
  // which then fired (1504.01965, 1011.5969, 1310.6454), are met by its binding since 64k (OXIDIZED_DESIGN #482).
  // A path-prefixed class whose basename names a binding is that binding, loaded as the request's own file
  // ([`class_binding_for_path`]; Perl Package.pm:2125-2128): ahead of any raw read of the shipped copy, as Perl's
  // `FindFile_aux` prefers the `.ltxml`. It is loaded under its own name, as LaTeX names a path-prefixed class by its
  // basename (`\@currname` = `acmart`; latex.ltx:18740-18748 `\@onefilewithoptions`, whose `\@currpath` =
  // `lib-acm/` is not set here), so `\@ifclassloaded{acmart}` holds (OXIDIZED_DESIGN #444); `fallback_request` keeps the path for a family binding that reads the shipped
  // copy (`shipped_class::requested_shipped_class`: JINST, 1504.01965).
  // (not where the paper's file there is a class of its own, which only shares the name: [`super::own_file`])
  let notex_default = !lookup_bool("INCLUDE_CLASSES");
  let own = (!notex_default)
    .then(|| super::own_file::own_file_of_a_bound_name(name, "cls"))
    .flatten();
  if let Some(binding) = class_binding_for_path(name).filter(|_| own.is_none()) {
    let outer_request = lookup_string("fallback_request");
    let outer_target = lookup_string("fallback_target");
    assign_value("fallback_request", name.to_string(), Some(Scope::Global));
    assign_value("fallback_target", binding.to_string(), Some(Scope::Global));
    let loaded = input_definitions(binding, InputDefinitionOptions {
      extension: Some(Cow::Borrowed("cls")),
      options,
      after,
      notex: true,
      handleoptions: true,
      noerror: true,
      nested_class,
      ..InputDefinitionOptions::default()
    });
    assign_value("fallback_request", outer_request, Some(Scope::Global));
    assign_value("fallback_target", outer_target, Some(Scope::Global));
    return loaded;
  }
  // Perl Package.pm:2705-2707: LoadClass can be limited to local SEARCHPATHS when
  // `localrawclasses` option sets `INCLUDE_CLASSES => 'searchpaths'`.
  let searchpaths_only = !notex_default && lookup_string("INCLUDE_CLASSES") == "searchpaths";
  // With raw classes on — `rawclasses` (the arXiv profile since 67v) or `localrawclasses` (62k) — a raw class stands
  // in for OmniBus only: every binding route comes first — the basename binding of a path-prefixed class above, the
  // exact and versioned ones inside `input_definitions`, the prefix/case alternate here — so a shipped
  // `IEEEtranTCOM.cls`, `IEEEtran4PSCC.cls` or `misc/ieeetran.cls` keeps the IEEEtran binding (2105.02087) instead of
  // loading raw (OXIDIZED_DESIGN_DIVERGENCES #444).
  // Nor is a class written for another format read raw (`\NeedsTeXFormat{pLaTeX2e}`, jarticle.cls:16; TeX Live's 19
  // pLaTeX and upLaTeX classes, [`declared_other_format`]): LaTeX reads the declaration and processes the file no
  // further (latex.ltx:18663-18674), and a raw read of the rest met the other format's primitives (jarticle.cls:26-28
  // `\hour`, `\minute` registers; a Fatal, 1203.0762) where OmniBus kept the paper's text. The declaration itself is
  // read, so the format's input profile is the document's (K12: `\NeedsTeXFormat{pLaTeX2e}` letters kanji in
  // control-word names, sect05.rs), and the class falls to OmniBus.
  // A name's prefix marks an author's renamed copy beside the document, or a sibling shipped with the binding's class
  // (`jmlrbook` beside `jmlr.cls`, `acmart-tagged` beside `acmart.cls`), not any other published class of the TeX
  // distribution, which is a class of its own, read raw as LaTeX reads it: `bookest` ("Extension for the book class"),
  // `bookcover`, `beamerswitch`, `bookshelf`, `postcards`, `aalok`, `anima` took `book`, `beamer`, `pos`, `aa`, `an` and
  // lost their commands (sweep #150; docs/perfect_kernel/MANUAL_REGRESSIONS.md cluster A). Perl reads the file first,
  // too (Package.pm:2700-2716: the prefix scan is the no-file branch).
  // A class the paper ships that only shares the binding's name, or loads the class it extends, is read as itself
  // ([`super::own_file`]).
  let shipped_route = (!notex_default
    && (registered_binding(name, "cls").is_none() || own.is_some()))
  .then(|| shipped_file_route(name, "cls", || own));
  let its_own = shipped_route
    .as_ref()
    .is_some_and(|route| matches!(route.file, Some(DeclaredFile::Extension(_))));
  let alternate = class_binding_alternate(name)
    .filter(|binding| !its_own && !is_unrelated_distribution_class(name, binding));
  let other_format = (!notex_default && alternate.is_none())
    .then(|| declared_other_format(name))
    .flatten();
  if let Some(format) = &other_format {
    digest(crate::mouth::tokenize_internal(TeXString::assembled(s!(
      "\\NeedsTeXFormat{{{format}}}"
    ))))?;
  }
  let raw_excluded = !notex_default && (alternate.is_some() || other_format.is_some());
  let notex_first = notex_default || raw_excluded;

  let result = input_definitions(name, InputDefinitionOptions {
    extension: Some(Cow::Borrowed("cls")),
    options: options.clone(),
    after: after.clone(),
    notex: notex_first,
    searchpaths_only: searchpaths_only && !raw_excluded,
    handleoptions: true,
    noerror: true,
    nested_class,
    shipped_route,
    ..InputDefinitionOptions::default()
  });
  // A Fatal raised while the class loaded (an unbalanced expansion, a bail)
  // is not a missing class: it aborts the conversion (Perl dies), and the top
  // level logs it once. Falling to OmniBus hid the Fatal line (jarticle.cls:94
  // `\ds@tate`; `unbalanced_expansion_is_fatal`).
  if result.is_err() && get_status(LogStatus::Fatal) > 0 {
    return result;
  }
  // Perl Package.pm L2700-2716: if no direct binding, try a prefix-match fallback.
  // Scan all known cls bindings (longest-first), pick the first whose name is a
  // prefix of the requested class. This catches author-renamed classes like
  //   mysvjour3.cls → ProvidesClass{svjour3} → binding: svjour3
  //   mn2ebis.cls   → starts with "mn2e"   → binding: mn2e
  //   IEEEtranTCOM.cls → starts with "IEEEtran" → binding: IEEEtran
  // Fall through to OmniBus only when nothing matches.
  // (a class not found is warned of and the alternate asked for even where OmniBus, loaded already, answers with nothing
  // new: Package.pm:2715-2733; its Err ended the conversion, astro-ph9704037, 2402.09201)
  let will_fallback = name != "OmniBus"
    && name != "article"
    && (result.is_err()
      || (!lookup_bool(&format!("{name}.cls_loaded"))
        && !lookup_bool(&format!("{name}.cls_raw_loaded"))
        && !lookup_bool("OmniBus.cls_loaded")
        && !lookup_bool("OmniBus.cls_raw_loaded")));

  // Perl Package.pm L2679 (LoadClass branch): scan the raw .cls for
  // \usepackage/\RequirePackage/\LoadClass dependencies when no .cls.ltxml
  // binding was found. This matters for unknown classes that nonetheless
  // pull in well-known packages (e.g. ijms-preprint.cls loads amsmath);
  // without it, downstream code like `\eqref{foo_bar}` sees `\eqref` as
  // undefined and the `_` characters then reach the stomach as subscript
  // catcodes, triggering runaway error recovery (arxiv 1003.0934 OOM).
  // Skip deps-scan only when a real `.cls.ltxml` binding has been
  // loaded — that binding is responsible for its own
  // `\RequirePackage` calls. The `cls_loaded` flag is set even for
  // a successful raw .cls load (no binding), so we MUST check the
  // binding-specific `cls.ltxml_loaded` flag instead. Without
  // this, paper-bundled .cls files (e.g. myclass.cls bundling
  // caption + many others, witness 2202.11535) raw-load
  // successfully but their `\RequirePackage` calls do NOT trigger
  // our binding loaders, leaving \captionsetup / \href / \affil
  // undefined.
  //
  // PERL-FAITHFUL ORDER: when we will fall through to an alternate
  // class binding (OmniBus or a prefix-match), DEFER the deps-scan
  // until AFTER the alternate is loaded. Otherwise the deps-scan
  // pulls natbib (et al.) ahead of OmniBus, and OmniBus's later
  // `Let('\lx@OmniBus@saved@bibitem', '\bibitem')` +
  // `DefMacro('\bibitem', ...)` clobbers natbib's `\lx@nat@bibitem`
  // binding — infinite-loop chain on
  // `\bibitem[\protect\citeauthoryear{...}{...}{...}]{key}`.
  // Witness: 1001.1919, 1001.5004, 0809.4358 (statsoc.cls),
  // 0904.3132, 0912.1617 (ectj.cls), 0904.3938 (compositio.cls),
  // 0908.3882 (third-input timeout), 0911.1590 (\tag\textsc cascade).
  // Perl's load order in this branch: warn missing-binding → load
  // alternate (OmniBus) → deps-scan pulls natbib LAST → natbib's Let
  // overrides OmniBus correctly.
  // ALSO skip the deps-scan after a SUCCESSFUL raw .cls load: Perl only ever
  // scans in the missing-binding branch, after loading the ALTERNATE
  // (Package.pm L2731-2733; a successful InputDefinitions returns at L2713-14
  // with no scan). An executed raw `\RequirePackage` triggers our binding
  // loaders directly (verified: bundled myclass.cls → caption_sty.rs loads,
  // \captionsetup/\eqref clean), so the scan only ADDS the harvest of
  // `\LoadClass`/`\RequirePackage` lines from UNEXECUTED branches — the
  // beamerswitch witness: its article branch ran, but the scan saw the three
  // `\LoadClass{beamer}` in never-taken branches and loaded beamer_cls.rs
  // AFTER raw beamerarticle, clobbering the correct raw `\mode`/`\only`
  // (perfect-kernel; Perl converts the same doc with 0 errors).
  if !lookup_bool(&s!("{name}.cls.ltxml_loaded"))
    && !lookup_bool(&s!("{name}.cls_raw_loaded"))
    && !will_fallback
  {
    maybe_require_dependencies(name, "cls");
  }
  if will_fallback {
    note_status(LogStatus::Missing, Some(&format!("{name}.cls")));

    // Perl: @classes = sort { -(length($a) <=> length($b)) } available_cls_names
    //       my ($alternate) = grep { $class =~ /^\Q$_\E/ } @classes;
    // Flatten across ALL registered binding crates (latexml_package +
    // latexml_contrib + any future extensions) so contrib classes like
    // `memoir`, `siamltex`, `scrbook` are eligible alternates too.
    let alternate = class_binding_alternate(name);

    let target = alternate.unwrap_or("OmniBus");
    Warn!(
      "missing_file",
      name,
      format!("Can't find binding for class {name} (using {target})"),
      "Anticipate undefined macros or environments"
    );
    // The request the alternate answers, as for a versioned fallback (`fallback_request` in
    // `input_definitions`): a binding serving a family of classes reads which one was asked for
    // (informs_cls.rs: `informs3noheader` prints no blind-review notice, 2609.04127).
    let outer_request = lookup_string("fallback_request");
    let outer_target = lookup_string("fallback_target");
    assign_value("fallback_request", name.to_string(), Some(Scope::Global));
    assign_value("fallback_target", target.to_string(), Some(Scope::Global));
    let loaded = input_definitions(target, InputDefinitionOptions {
      extension: Some(Cow::Borrowed("cls")),
      options,
      after,
      notex: true,
      handleoptions: true,
      noerror: true,
      nested_class,
      ..InputDefinitionOptions::default()
    });
    assign_value("fallback_request", outer_request, Some(Scope::Global));
    assign_value("fallback_target", outer_target, Some(Scope::Global));
    // Perl Package.pm L2715: after loading the alternate class binding, scan
    // the raw class file for \usepackage/\RequirePackage/\LoadClass — the
    // alternate rarely covers all dependencies the renamed class adds.
    // Run for BOTH a real prefix-match alternate AND the pure-OmniBus
    // fallback (the deps were deferred above so their require_package
    // calls fire AFTER OmniBus is in place).
    maybe_require_dependencies(name, "cls");
    return loaded;
  }
  result
}

/// configuration for searching for a file in the local filesystem
#[derive(Default)]
pub struct FindFileOptions {
  // TODO: this is no longer used in find_file, rather a level earlier
  pub forbid_ltxml:      bool,
  pub notex:             bool,
  pub ext_type:          Option<Cow<'static, str>>,
  pub search_paths_only: bool,
}

/// search for a file as prescribed by a `FindFileOptions` configuration
pub fn find_file(file: &str, options: Option<FindFileOptions>) -> Option<String> {
  // (a lookup of a type looks for the name with that extension, the file a refusal names: `\usepackage{x}` and
  // `\bibliography{x}` ask for `x.sty` and `x.bib` more than once)
  let requested = match options.as_ref().and_then(|o| o.ext_type.as_deref()) {
    Some(ext) if pathname::is_confined() && !ext.is_empty() && !file.ends_with(&s!(".{}", ext)) => {
      Cow::Owned(s!("{}.{}", file, ext))
    },
    _ => Cow::Borrowed(file),
  };
  pathname::requested_as(&requested, || find_file_requested(file, options))
}

fn find_file_requested(file: &str, options: Option<FindFileOptions>) -> Option<String> {
  let file = pathname::dot_relative(file);
  let options = options.unwrap_or_default();
  if pathname::is_literaldata(file) {
    // If literal protocol return immediately (unless notex!)
    if options.notex {
      None
    } else {
      // TODO: Consider returning a Cow<str> instead to optimize
      Some(file.to_string())
    }
  } else if pathname::is_literaldata(file) || pathname::is_url(file) {
    // If a known special protocol return immediately
    Some(file.to_string())
  } else if let Some(ref ext) = options.ext_type {
    // Otherwise, it's some kind of "real" file, and we might have to search for it
    // Specific type requested? Search for it.
    // Add the extension, if it isn't already there. Perl tests with the DOT
    // (`/\.\Q$type\E$/`): a bare `\bibliography{mybib}` must retry
    // `mybib.bib` — the dotless ends_with("bib") matched the basename itself
    // and searched the literal `mybib`, silently disabling the .bib fallback
    // (PR_READINESS must-fix 6).
    let dotted = s!(".{}", ext);
    let aux_file = if file.ends_with(&dotted) {
      file.to_string()
    } else {
      s!("{}.{}", file, ext)
    };
    find_file_aux(&aux_file, &options)
  } else if file.ends_with(".tex") {
    // If no type given, we MAY expect .tex, or maybe NOT!!
    // No requested type, then .tex; Of course, it may already have it!
    find_file_aux(file, &options)
  } else {
    match find_file_aux(&s!("{}.tex", file), &options) {
      None => find_file_aux(file, &options),
      Some(f) => Some(f),
    }
  }
}

/// Does a compiled binding answer an existence test (`\IfFileExists`, `\InputIfFileExists`) for `file`, as the file
/// itself? Perl's `\IfFileExists` asks `FindFile` (latex_constructs.pool.ltxml:5692-5697), which takes a `.ltxml`
/// binding for the file (Package.pm:2125-2128): pgf's `\IfFileExists{pgfsys-latexml.def}` (LaTeXML's own driver) and
/// babel's `\InputIfFileExists{italian.ldf}` on a tree without it find their bindings. A binding standing in for an
/// author's file is not that file ([`crate::binding::author_files`]): TeX finds `arxiv.sty` only where the paper ships
/// it, and so do we, by the disk search the caller makes first (2606.27281; Perl answers true for its own such
/// bindings, `neurips.sty`, KNOWN_PERL_ERRORS #770). Nor is a binding of svjour's option files outside the class option
/// asking for it ([`crate::binding::author_files::bound_only_for_a_copy`]).
pub fn binding_counts_as_file(file: &str) -> bool {
  !crate::binding::author_files::stands_in_for_an_author_file(file)
    && !crate::binding::author_files::bound_only_for_a_copy(file)
    && find_file(
      file,
      Some(FindFileOptions {
        notex: true,
        ..Default::default()
      }),
    )
    .is_some()
}

/// Suffixes with separator (Perl @find_fallback_suffixes).
static FALLBACK_SUFFIX: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"(?i)[._-](arx|arxiv|conference|workshop|tmp|alternate|preprint|fixed|[vV]?[-_.\d]+|old|new|final|clean|mine|priv|rev|mod|modified|edited|custom|altered|rtx)$").unwrap()
});
/// Glued suffixes without separator.
static FALLBACK_GLUED: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?i)([vV]?[-_.\d]+|arxiv)$").unwrap());
/// Prefixes. Perl Package.pm L2182: `^((?:rw|my|preprint)[-_.]?)` — separator is OPTIONAL, so `mysvjour3` strips to
/// `svjour3` (not just `mysvjour`). Caught on arxiv 1206.0536 (\documentclass{mysvjour3}).
static FALLBACK_PREFIX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?i)^((?:rw|my|preprint)[-_.]?)").unwrap());

/// Perl Package.pm L2141-2210: FindFile_fallback
/// Pure-check variant of [`find_file_fallback`]: strips the same
/// suffix/prefix patterns and reports whether the fallback name has a
/// registered binding, but DOES NOT eagerly invoke the binding's
/// `load_definitions`. Use this from pre-flight existence checks (e.g.
/// `class_cls_via_fallback` in tex_job.rs) where firing the binding's
/// body has side effects (\LoadClass, \RequirePackage) that contaminate
/// the subsequent real load. Witness: astro-ph0002213 — the `\psfig`
/// cluster fix (mn1 → mn fallback was eagerly running mn.cls's
/// `\LoadClass{article}` before the `\documentstyle[epsfig]{mn1}`
/// option-pass-through machinery had a chance to enqueue `epsfig` into
/// `opt@article.cls`).
pub fn find_file_fallback_exists(name: &str, ext_type: &str) -> bool {
  version_stripped_name(name).is_some_and(|base| binding_exists(&base, ext_type))
}

/// The generic name Perl's `FindFile_fallback` asks for (Package.pm:2191-2226): `name`'s basename with its version
/// suffixes, glued suffixes and `rw`/`my`/`preprint` prefixes stripped, or `None` when nothing was stripped
/// (`aastex631` → `aastex`, `neurips_2026` → `neurips`, `mysvjour3` → `svjour3`).
pub fn version_stripped_name(name: &str) -> Option<String> {
  let (suffix_rx, glued_rx, prefix_rx) = (&*FALLBACK_SUFFIX, &*FALLBACK_GLUED, &*FALLBACK_PREFIX);
  // Strip a leading directory path (Perl Package.pm L2167-2170: FindFile_fallback
  // calls `pathname_name($name)` first, so e.g. `\documentclass{./sty/IEEEtran}`
  // routes the basename `IEEEtran` through the binding-name registry. Without
  // this, `IEEEtran.cls.ltxml` is missed because `./sty/IEEEtran.cls.ltxml`
  // never matches the @ltxml_paths registry. Driver paper: arXiv:1308.6663.
  let basename = pathname::file_name(name);
  let mut base = if basename.is_empty() {
    name.to_string()
  } else {
    basename
  };
  let dir_stripped = base != name;
  let mut suffix_stripped = false;
  // Iteratively strip suffixes, then glued, then prefixes.
  //
  // Perl's FindFile_fallback (Package.pm:2174) version-strips the FULL `$file`
  // *with its directory prefix intact*, so the prefix regex `^(rw|my|preprint)`
  // — anchored at the very START of the string — never matches a name that
  // begins with a directory (e.g. `sty/myunits` starts with `sty/`, not `my`).
  // We strip the directory FIRST (to allow a basename-exact binding match like
  // `misc/ieeetran` → IEEEtran), so we must NOT then apply the `^`-anchored
  // prefix strip to the basename, or `sty/myunits` wrongly becomes `units` and
  // loads the stock units.sty instead of the paper-local myunits.sty (which
  // defines `\T`/`\fC`/`\Cm` via its `\defUnit` mechanism). Witness 1702.05093.
  // The suffix/glued strips ARE `$`-anchored, so they still match the tail of a
  // dir-prefixed name in Perl (`./aaspp4` → `./aaspp`); keep applying them.
  loop {
    if let Some(m) = suffix_rx.find(&base) {
      base = base[..m.start()].to_string();
      suffix_stripped = true;
      continue;
    }
    if let Some(m) = glued_rx.find(&base) {
      base = base[..m.start()].to_string();
      suffix_stripped = true;
      continue;
    }
    if !dir_stripped && let Some(m) = prefix_rx.find(&base) {
      base = base[m.end()..].to_string();
      suffix_stripped = true;
      continue;
    }
    break;
  }

  // A directory strip ALONE no longer triggers a fallback: `subdir/<name>` is a PATH, not a
  // version, so it must not name-match `<name>`'s binding (that shadowed paper-local subdir
  // packages, e.g. `utils/mathenv` -> the unrelated CTAN mathenv binding, leaving the local
  // file — and its cleveref/theorem defs — unloaded). Only a real VERSION suffix/prefix strip
  // (neurips_2026->neurips, mysvjour3->svjour3) qualifies, matching Perl's FindFile_fallback
  // (which never strips a directory). The retired `BasenameOnly` convenience (2105.02087
  // misc/ieeetran, 2405.18387 assets/equations) now falls to raw-load/OmniBus like Perl.
  if !suffix_stripped || base.is_empty() || base == name {
    return None;
  }
  Some(base)
}

/// Kind of fallback that matched, returned by [`find_file_fallback`].
///
/// `Versioned` — suffix/prefix stripping changed the basename (Perl
/// FindFile_fallback's core function). Drivers: 1206.0536 (mysvjour3
/// → svjour3), astro-ph0005021 (./aaspp4 → ./aaspp).
///
/// `BasenameOnly` — the *only* change was directory-prefix removal,
/// matching the binding registry by leaf name. This is a Rust-specific
/// extension on top of Perl's FindFile_fallback that exists because
/// our contrib-binding registry is keyed by basename. Drivers:
/// 2105.02087 (misc/ieeetran → IEEEtran binding); 2405.18387's
/// assets/equations is the paper's own file ([`super::own_file`]).
///
/// Both kinds win over local raw `.sty`/`.cls` files at the call site (see
/// `input_definitions` Step 3), which asks first whether the shipped file is
/// its own (OXIDIZED_DESIGN_DIVERGENCES #1560). The variant is preserved for
/// diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallbackKind {
  Versioned,
  BasenameOnly,
}

/// Strip version/arxiv suffixes from package names to find existing bindings.
/// Returns the fallback filename (with extension) and which kind of fallback fired.
pub fn find_file_fallback(name: &str, ext_type: &str) -> Option<(String, FallbackKind)> {
  let base = version_stripped_name(name)?;
  let kind = FallbackKind::Versioned;

  let fallback_filename = format!("{base}.{ext_type}");
  // Whether a binding answers to the stripped name, asked of the registry without running it, as Perl's
  // `FindFile_fallback` asks `pathname_find("$fallback_query.ltxml")` (Package.pm:2221-2226) — case-insensitively, as
  // the dispatchers match (`jhep…` → `JHEP.cls`). Running it here as the probe ran it twice with the caller's load: a
  // binding that saves a command before redefining it saved its own redefinition the second time —
  // `\usepackage{hyperref.2.0}` made `\H@refstepcounter` expand to itself, and every `\section` looped (Fatal;
  // 2606.14467). A binding the registry cannot name (a runtime binding) is probed by loading it; the caller's load of
  // the same name is then skipped (`reloadable: false`), so it still runs once.
  let registered = get_binding_names().iter().any(|names| {
    names
      .iter()
      .any(|(n, e)| n.eq_ignore_ascii_case(&base) && e.eq_ignore_ascii_case(ext_type))
  });
  if registered
    || matches!(load_binding(&fallback_filename), Ok(Some(_)))
    || matches!(load_external_binding(&fallback_filename), Ok(Some(_)))
  {
    Some((fallback_filename, kind))
  } else {
    None
  }
}

fn find_file_aux(file: &str, options: &FindFileOptions) -> Option<String> {
  // If cached, return simple path (it's a key into the cache). An empty
  // virtual file is still a file: tcolorbox's `\tcbwritetemp` over an empty
  // `posterboxenv` body stores "" and `\tcbusetemp` then `\input`s it —
  // falling through to disk raised `missing_file:<job>.tcbtemp` ×7 on
  // tcolorbox/tcolorbox-tutorial-poster (+ the bfh-ci/tuda-ci poster demos).
  // expl3's `\file_full_name:n` (and `\input{./x}`) hand a `./`-prefixed
  // name to `\openin`; the cache key is the name `filecontents` was given.
  let vkey = file.strip_prefix("./").unwrap_or(file);
  // A NUL makes the system open another file (pdflatex reads `n^^@x` as `n.tex`); a CR or LF is refused with it, so
  // the finder and the confinement's `allows` apply one rule (OXIDIZED_DESIGN_DIVERGENCES #1193). Every other character
  // is looked for as pdflatex and Perl's FindFile_aux look for it (`\input{a>b/part}`; `|cmd.tex` a file's name).
  if file.contains(['\0', '\r', '\n']) {
    return None;
  }
  if crate::binding::virtual_files::vfs_exists(vkey) {
    return Some(vkey.to_string());
  }
  if pathname::is_absolute(file) {
    // Perl Package.pm L2089-2093:
    //   if pathname_is_absolute($file) {
    //     if (!$options{noltxml}) {
    //       return $file . '.ltxml' if -f ($file . '.ltxml'); }
    //     return $file if -f $file;
    //     return; }
    // No `<file>.ltxml` lookup (Perl checked one here): a `.ltxml` is a Perl
    // LaTeXML binding latexml-oxide can never read. Binding availability is
    // decided by the DISPATCHER (compiled + Rhai) in the relative-path branch's
    // `notex` fast-path, not by a file on disk.
    if pathname::read_allowed(file) {
      pathname::is_readable_file(file).then(|| file.to_string())
    } else {
      if pathname::refused_exists(file) {
        pathname::refuse(file);
        pathname::pass_over([file.to_string()]);
      }
      None
    }
  } else {
    // Note that the strategy is complicated by the fact that
    // (1) we prefer .ltxml bindings, if present
    // (2) those MAY be present in kpsewhich's DB (although our searchpaths take precedence!)
    // (3) BUT we want to avoid kpsewhich if we can, since it's slower
    // (4) depending on switches we may EXCLUDE .ltxml OR raw tex OR allow both.
    let paths: Vec<String> = get_search_paths();
    // let _urlbase = state!().lookup_value("URLBASE");
    // let _nopaths = lookup_bool("REMOTE_REQUEST");
    // let _ltxml_paths: Vec<String> = if nopaths { vec![] } else { paths.clone() };

    // Rust equivalent of Perl's ".ltxml" check: if the binding dispatcher
    // has an entry for this file, consider it "found". This is how Perl's
    // FindFile discovers pgfsys-latexml.def.ltxml etc.
    //
    // Two registry kinds are consulted (in order of cost):
    //  1. The per-call `{file}_binding_available` runtime flag, which packages can set to
    //     pre-announce their availability (used by pgf_sty for `pgfsys-latexml.def`).
    //  2. The compile-time class registry (latexml_package's `BINDINGS`) surfaced via
    //     `state::get_class_binding_names()`. Without this, `find_file("revtex4-1.cls",
    //     notex=true)` returned None for compiled-in bindings — so AIAA.cls's
    //     `\LoadClass{revtex4-1}` was silently skipped, breaking the eager natbib transitive load
    //     (1709.05096 / AIAA → 60s wall-clock SIGABRT in the autoload- trapped-by-abstract loop).
    // Binding-marker fast paths. ONLY fire when caller has requested
    // `notex=true` (i.e. caller wants binding-only search, not a real
    // disk path). Without this gate, raw `\openin` /`\IfFileExists`
    // calls (notex=false) get a literal binding name back as if it were
    // a path — `Mouth::open_file` then fails / produces an empty mouth
    // and `\ifeof` returns true, masking the file as missing. Mirrors
    // Perl `pathname_find`: only `noltxml=>0,notex=>1` returns binding
    // names; the disk-search variant only resolves real files.
    // Triggered by 2026-04-26 t1enc.def-cascade investigation: raw
    // fonttext.ltx's `\input  {t1enc.def}` opens via raw `\openin` /
    // `\IfFileExists`; without this gate find_file returned literal
    // "t1enc.def" → empty mouth → kernel's `\@missingfileerror` → 1M
    // TooManyErrors during latex.ltx dump-build.
    if !options.forbid_ltxml && options.notex {
      if lookup_bool(&s!("{file}_binding_available")) {
        return Some(file.to_string());
      }
      // Check the compile-time binding registries from latexml_package and
      // latexml_contrib for ANY (name, ext) pair that matches `file`.
      // Matches both multi-dot extensions (e.g. pgfmath.code.tex -> ("pgfmath", "code.tex"))
      // and multi-dot package names (e.g. phy-ab.braket.sty -> ("phy-ab.braket", "sty")).
      if file.contains('.') {
        // Perl pathname_find L383-389: strict-case first, then case-insensitive
        // fallback (mirrors the dispatcher's lookup). Without this, requests
        // like `find_file("jhep.cls", notex=true)` would miss `("JHEP","cls")`
        // entries that derive from Perl's `JHEP.cls.ltxml` filename.
        let exact = get_binding_names()
          .iter()
          .any(|slice| slice.iter().any(|(n, e)| binding_entry_matches(file, n, e)));
        let nocase = exact
          || get_binding_names().iter().any(|slice| {
            slice
              .iter()
              .any(|(n, e)| binding_entry_matches_nocase(file, n, e))
          });
        if nocase {
          return Some(file.to_string());
        }
      }
    } else if !options.forbid_ltxml {
      // Narrow notex=false (disk-search) fallback: ONLY honor explicit
      // `<file>_binding_available` runtime flags, NOT the broad compile-time
      // registry. Mirrors Perl `\openin` calling default-args FindFile —
      // see `TeX_FileIO.pool.ltxml:50-64` "we SHOULD find an .ltxml version!"
      //
      // Use case: pgf.sty's pgfsys.code.tex `\pgfutil@InputIfFileExists{\pgfsysdriver}`
      // → `\pgfutil@IfFileExists{pgfsys-latexml.def}` → `\openin` with notex=false.
      // The openin impl in tex_file_io.rs creates an empty Mouth on
      // Mouth::create failure, so \ifeof=false → pgf inputs the driver.
      // pgf_sty.rs sets `pgfsys-latexml.def_binding_available=true` to
      // enable this; without the flag we don't fake-find arbitrary binding
      // names (which would re-introduce the t1enc.def `\@missingfileerror`
      // cascade documented above the notex=true branch).
      if lookup_bool(&s!("{file}_binding_available")) {
        return Some(file.to_string());
      }
    }
    // Perl L2123-2125: `elsif !notex && !interpreting && pathname_find($file,
    // paths=>$paths)` — search local paths for raw TeX.
    // (Rust does not yet honour `INTERPRETING_DEFINITIONS` — minor TODO,
    //  acknowledged in the audit.)
    if !options.notex
      && let Some(path) = pathname::find(file, PathnameFindOptions {
        paths: Some(paths),
        ..PathnameFindOptions::default()
      })
    {
      return Some(path);
    }
    // Perl L2131-2136: build kpsewhich candidate list:
    //   @candidates = ( "$file.ltxml" if !noltxml && !nopaths,
    //                   $file        if !notex );
    //   if (!searchpaths_only) && pathname_kpsewhich(@candidates) → -f $result
    // Perl gates the kpsewhich call only on `!searchpaths_only`; `notex`
    // and `noltxml` instead control which candidate names are tried.
    if options.search_paths_only {
      return (!options.notex).then(|| find_on_input_path(file)).flatten();
    }
    // NB: we do NOT add a `<file>.ltxml` candidate. That was Perl's logic —
    // a `.ltxml` is a Perl LaTeXML binding, and latexml-oxide can never read
    // one (as TeX or otherwise). The Rust equivalent of "is there a binding for
    // this name?" is the BINDING DISPATCHER (the `get_binding_names()` /
    // `{file}_binding_available` fast-path above, gated on `notex`), not a
    // `.ltxml` on disk. Otherwise kpsewhich returns e.g. `stex.sty.ltxml` (it
    // ships in TeX Live) ahead of the raw `stex.sty`, and the raw-loader
    // tokenizes the Perl source as TeX (`$out =~ s/^\s+//;` → "Script ^…",
    // `\DefMacroI` undefined, …). A missing binding falls through to the raw
    // `.sty`, matching pdflatex.
    let mut candidates: Vec<String> = Vec::new();
    if !options.notex {
      candidates.push(file.to_string());
    }
    if candidates.is_empty() {
      return None;
    }
    let refs: Vec<&str> = candidates.iter().map(|s| s.as_str()).collect();
    match pathname::kpsewhich(&refs) {
      // Perl L2136: `(-f $result ? $result : undef)` — re-confirm existence.
      Some(p) if Path::new(&p).exists() => Some(p),
      _ => find_on_input_path(file),
    }
  }
}

/// l3file's `\file_full_name:n` (expl3-code.tex:12585-12612), which `\IfFileExists` asks (latex.ltx:9667-9696): a
/// file kpathsea does not find is looked for under each entry of `\input@path`, in order, a `/` added to an entry
/// lacking one (`\__file_full_name_slash:n`). Perl's FindFile has no such step, so a paper keeping its style files in a
/// subdirectory (`\def\input@path{{styles/}}`, 71 papers in 2609; 2609.02998's class style, whose natbib every
/// `\citep` needed) loaded none of them.
fn find_on_input_path(file: &str) -> Option<String> {
  let entries = input_path_entries();
  if entries.is_empty() {
    return None;
  }
  let paths = get_search_paths();
  entries.into_iter().find_map(|dir| {
    if !input_path_entry_allowed(&dir, &paths) {
      return None;
    }
    // (l3file makes an empty entry `/`, the filesystem root; the local paths, searched already, stand in for it)
    let candidate = if dir.is_empty() || dir.ends_with('/') {
      s!("{dir}{file}")
    } else {
      s!("{dir}/{file}")
    };
    if crate::binding::virtual_files::vfs_exists(&candidate) {
      return Some(candidate);
    }
    pathname::find(&candidate, PathnameFindOptions {
      paths: Some(paths.clone()),
      ..PathnameFindOptions::default()
    })
  })
}

/// Whether a confined conversion searches the `\input@path` entry `dir` (absolute, or under one of `paths`); one
/// Warning per entry outside every root, which is then dropped.
pub fn input_path_entry_allowed(dir: &str, paths: &[String]) -> bool {
  if dir.is_empty() || !pathname::is_confined() {
    return true;
  }
  if pathname::is_absolute(dir) {
    return pathname::search_dir_allowed(dir, dir);
  }
  paths
    .iter()
    .any(|path| pathname::read_allowed(&pathname::concat(path, dir)))
    || pathname::search_dir_allowed(dir, &pathname::absolute(dir))
}

/// The entries of `\input@path` (each brace group one directory, as `\tl_map_tokens:Nn` takes them; latex.ltx's
/// `\@iffileonpath` and l3file's `\file_full_name:n` look a file up under each in turn); none where it is undefined.
/// Each is read as at the lookup: expanded (`{\outpath/}`, 2610.06827; expl3-code.tex:12600-12611) and without its
/// quotes (LyX's `{\string"my figs/\string"/}`, 0811.2123).
pub fn input_path_entries() -> Vec<String> {
  let Some(Stored::Expandable(defn)) = lookup_meaning(&T_CS!("\\input@path")) else {
    return Vec::new();
  };
  let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() else {
    return Vec::new();
  };
  let mut entries: Vec<String> = Vec::new();
  let mut depth = 0usize;
  let mut entry: Vec<Token> = Vec::new();
  for token in body.unlist_ref() {
    match token.get_catcode() {
      Catcode::BEGIN => {
        if depth > 0 {
          entry.push(*token);
        }
        depth += 1;
      },
      Catcode::END if depth > 0 => {
        depth -= 1;
        if depth == 0 {
          entries.push(input_path_entry(std::mem::take(&mut entry)));
        } else {
          entry.push(*token);
        }
      },
      _ if depth > 0 => entry.push(*token),
      // a bare token is an entry of its own, a directory only when it is a macro (`\def\input@path{\mydir}`)
      _ if matches!(lookup_meaning(token), Some(Stored::Expandable(_))) => {
        entries.push(input_path_entry(vec![*token]));
      },
      _ => {},
    }
  }
  entries
}

/// One entry of `\input@path` as the directory it names now ([`input_path_entries`]).
fn input_path_entry(tokens: Vec<Token>) -> String {
  let tokens = Tokens::new(tokens);
  let tokens = if tokens.unlist_ref().iter().any(Token::is_active_or_cs) {
    do_expand(tokens.clone()).unwrap_or(tokens)
  } else {
    tokens
  };
  tokens.to_string().replace('"', "")
}

//======================================================================
// Declaring and Adjusting the Document Model.
//======================================================================

/// Declare document-model properties for one element tag — Perl's `Tag`
/// (`Package.pm` L2015-2030).
///
/// Merges `properties` into the tag's existing entry rather than replacing it,
/// which is what lets a class, a package and the engine each contribute to the
/// same tag. How a property merges depends on the property: `auto_open` /
/// `auto_close` overwrite when given, while the accumulating properties
/// (`afterOpen`, `afterClose`, …) prepend or append per
/// [`TagOptionName::is_prepend`]/[`TagOptionName::is_append`] — Perl's
/// `$tag_prepend_options` / `$tag_append_options` tables, whose order decides
/// whether a late binding's hook runs before or after the engine's.
pub fn install_tag(tag: &str, mut properties: TagOptions) {
  let tag_ticket = arena::pin(tag);
  with_tag_property_mut(tag_ticket, |options| {
    if properties.auto_open.is_some() {
      options.auto_open = properties.auto_open;
    }
    if properties.auto_close.is_some() {
      options.auto_close = properties.auto_close;
    }
    for name in &TagOptionName::all() {
      if name.is_prepend() {
        options.prepend(name, properties.remove(name));
      } else if name.is_append() {
        options.append(name, properties.remove(name));
      } else {
        // we'll handle the regular ones out of the loop
      }
    }
  });
}

/// Selects the RelaxNG schema defining the XML output language
pub fn select_relaxng_schema(schema: &str, namespaces: Option<HashMap<String, String>>) {
  // What verb here? Set, Choose,...
  model::set_relaxng_schema(schema);
  if let Some(namespaces) = namespaces {
    for (prefix, value) in namespaces {
      model::register_document_namespace(&prefix, Some(&value));
    }
  }
}

/// Merge font attributes into the current font, **locally** — the change
/// reverts with the enclosing TeX group.
///
/// Port of Perl `Package.pm:MergeFont` L441-444
/// (`AssignValue(font => LookupValue('font')->merge(@kv), 'local')`). Only the
/// attributes `font` actually specifies are taken; the rest are inherited from
/// the font in force. See [`merge_font_ref`] to merge without moving the font.
///
/// In text, NFSS's font state follows the merge (`sync_nfss_font_state`).
pub fn merge_font(font: Font) { merge_font_ref(&font); }

/// Like `merge_font` but borrows the font. Saves a clone when the caller
/// has a shared reference (e.g. via Rc) to the font being merged.
pub fn merge_font_ref(font: &Font) {
  let current = lookup_font().unwrap();
  let mut new_font = current.merge_ref(font);
  // In a formula a family is a `\fam`, so it ends the one in force, encoding and all: `{\cal L_{\rm eff}}` sets "eff" in
  // cmr, not in cmsy's slots, `{\fam\scrfam X\rm Y}` a roman Y (latex.ltx:14309-14321, plain.tex:478; 1310.0277,
  // 1304.0772, 2103.14234, cond-mat0406386).
  if font.family.is_some() && font.name.is_none() && lookup_bool_sym(pin!("IN_MATH")) {
    if font.encoding.is_none() {
      new_font.encoding = None;
    }
    if lookup_int_sym(pin!("fontfamily")) >= 0 {
      assign_value("fontfamily", Stored::Int(-1), Some(Scope::Local));
    }
  }
  if font.name.is_some() {
    // A `\font` identifier changes `cur_font` only (tex.web §1217): NFSS's codes stay, and
    // the font they name is kept for the next selection to return to (`Font::nfss_font`).
    new_font.nfss_font = current
      .nfss_font
      .clone()
      .or_else(|| Some(std::sync::Arc::new((*current).clone())));
  } else {
    sync_nfss_font_state(&current, font, &new_font);
  }
  assign_font(Rc::new(new_font), Some(Scope::Local));
}

/// Merge the font `\selectfont` chose from the NFSS codes (sect13.rs): those
/// codes are the state already, so nothing is written back — a family whose
/// table entry also carries a shape (`cmsltt`) must not overwrite the
/// `\f@shape` the next step selects.
pub fn merge_selected_font(font: &Font) {
  let new_font = lookup_font().unwrap().merge_ref(font);
  assign_font(Rc::new(new_font), Some(Scope::Local));
}

/// Name `font` in `\f@family`, `\f@series`, `\f@shape` and `\f@size`, every
/// component as if selected: the NFSS half of a font reset that assigns the
/// font directly (base_utilities.rs `neutralize_font`), as `\reset@font` —
/// `\normalfont`, latex.ltx:14122 — does in `\@footnotetext`
/// (latex.ltx:17658-17659 `\reset@font\footnotesize`).
pub fn sync_nfss_font_codes(font: &Font) { sync_nfss_font_state(font, font, font); }

/// Keep LaTeX's text-font state — `\f@family`, `\f@series`, `\f@shape`,
/// `\f@size` — naming the font a merge puts in force.
///
/// In LaTeX every text font change goes through those macros: `\bfseries` is
/// `\fontseries\bfdefault\selectfont`, `\tt` is `\normalfont\ttfamily`
/// (article.cls:490-493), `\small` is `\@setfontsize`, whose `\fontsize`
/// records `\f@size` (latex.ltx:12587, 14103-14107). The class and package
/// bindings switch the font directly, so a later `\selectfont` — a raw class's
/// `\small`, a size switch (dialect.rs) — re-selected stale codes: under
/// scrartcl `{\tt\small \foo}` came out roman (repro
/// `fonts-nfss/old_font_switch_then_size.tex`).
///
/// A component the merge specifies, or changes, is written back as an NFSS
/// code unless the code in force already denotes it, so `pcr` or `zi4`
/// survives a `\ttfamily`. A family with no NFSS code (`nullfont`, `graphic`,
/// `math`, and binding-only ones such as `oldstyle`) leaves `\f@family`
/// alone, as a raw TeX font switch leaves LaTeX's. A `\font`-defined
/// identifier writes no code (`merge_font_ref`), as in TeX, so
/// `\font\x=cmtt10 \x\small` is roman again. Math fonts are not
/// NFSS's text font (`\mathbf` leaves `\f@series`), so in math only an
/// explicit size is recorded, as `\@setfontsize`'s `\fontsize` does there
/// (latex.ltx:14103-14107). The writes are local, like the font assignment.
fn sync_nfss_font_state(current: &Font, merged: &Font, new_font: &Font) {
  if lookup_bool_sym(pin!("IN_MATH")) {
    if let Some(points) = merged.size {
      sync_nfss_size(points);
    }
    return;
  }
  let touched = |specified: bool, old: Option<&str>, new: Option<&str>| specified || old != new;
  if touched(
    merged.family.is_some(),
    current.family.as_deref(),
    new_font.family.as_deref(),
  ) && let Some(family) = new_font.family.as_deref()
  {
    sync_nfss_code(
      T_CS!("\\f@family"),
      family,
      |code| font::lookup_font_family(code).and_then(|f| f.family.as_deref()),
      font::nfss_family_code,
    );
  }
  if touched(
    merged.series.is_some() || merged.forcebold == Some(true),
    current.series.as_deref(),
    new_font.series.as_deref(),
  ) && let Some(series) = new_font.series.as_deref()
  {
    sync_nfss_code(
      T_CS!("\\f@series"),
      series,
      |code| font::lookup_font_series(code).and_then(|f| f.series.as_deref()),
      font::nfss_series_code,
    );
  }
  if touched(
    merged.shape.is_some() || merged.emph == Some(true),
    current.shape.as_deref(),
    new_font.shape.as_deref(),
  ) && let Some(shape) = new_font.shape.as_deref()
  {
    sync_nfss_code(
      T_CS!("\\f@shape"),
      shape,
      |code| font::lookup_font_shape(code).and_then(|f| f.shape.as_deref()),
      font::nfss_shape_code,
    );
  }
  let size_touched =
    merged.size.is_some() || merged.scale.is_some() || current.size != new_font.size;
  if size_touched && let Some(points) = new_font.size {
    sync_nfss_size(points);
  }
}

/// In a `{picture}`, whose text has TeX's size: how many TeX points a point of the bindings' size commands is
/// (latexml_engine `enter_picture_text`).
pub const PICTURE_TEXT_SCALE: &str = "lx@picture@text@scale";

/// [`PICTURE_TEXT_SCALE`] in force: 1 outside a picture.
pub fn picture_text_scale() -> f64 { lookup_float(PICTURE_TEXT_SCALE).map_or(1.0, |scale| scale.0) }

/// Beside the font, as local: did `\fontsize` state its size, in real points, after the last of the bindings' size
/// commands, whose sizes are the 10pt class's?
const SIZE_IN_POINTS: &str = "lx@size@in@points";

/// Records `SIZE_IN_POINTS` for the size now in force.
pub fn note_size_in_points(in_points: bool) {
  if lookup_bool(SIZE_IN_POINTS) != in_points {
    assign_value(SIZE_IN_POINTS, in_points, Some(Scope::Local));
  }
}

/// Is the text size in force one in real points, `\fontsize`'s or a `\font`'s, and not one of the bindings' own?
pub fn size_is_in_points() -> bool {
  lookup_bool(SIZE_IN_POINTS) || lookup_font().is_some_and(|font| font.nfss_font.is_some())
}

/// Write `points` into `\f@size` unless it already holds that size.
fn sync_nfss_size(points: f64) {
  if points > 0.0
    && let Some(in_force) = nfss_code_text(T_CS!("\\f@size"))
    && !in_force
      .trim()
      .parse::<f64>()
      .is_ok_and(|p| (p - points).abs() < 0.005)
  {
    define_nfss_code(T_CS!("\\f@size"), &font::format_points(points));
  }
}

/// Write `value`'s NFSS code into `cs` unless the code there already denotes
/// `value` (`denotes`) or `value` has none (`code_of`).
fn sync_nfss_code(
  cs: Token,
  value: &str,
  denotes: impl Fn(&str) -> Option<&'static str>,
  code_of: fn(&str) -> Option<&'static str>,
) {
  // A value with no code leaves the macro alone; plain TeX has no NFSS state.
  let Some(code) = code_of(value) else {
    return;
  };
  let Some(in_force) = nfss_code_text(cs) else {
    return;
  };
  if denotes(&in_force) != Some(value) {
    define_nfss_code(cs, code);
  }
}

/// `\edef`-like local definition of an NFSS state macro to `code`.
fn define_nfss_code(cs: Token, code: &str) {
  let body = ExpansionBody::Tokens(crate::mouth::tokenize_internal(TeXString::assembled(
    code.to_string(),
  )));
  let options = ExpandableOptions {
    scope: Some(Scope::Local),
    ..ExpandableOptions::default()
  };
  // Only an unbalanced body can fail to define; a code is characters.
  let _ = def_macro(cs, None, Some(body), Some(options));
}

/// The text families whose metrics are the engine's own (`standard_metrics.rs`): Computer Modern, Latin Modern the same.
const MEASURED_FAMILIES: [&str; 7] = ["cm", "cmr", "cmss", "cmtt", "lmr", "lmss", "lmtt"];

/// Whether the em, ex and spaces of the text font in force are TeX's: the font `\font` named has a standard metric, or
/// `\f@family` names a family of `MEASURED_FAMILIES`, in a size and shape of `Font::has_design_metric`. `\rmdefault` &
/// co. are locked at Computer Modern's names, so a family of theirs is the one the refused definition kept
/// (`\lx@dropped@rmdefault`: times.sty's `ptm`).
pub fn text_metrics_known() -> bool {
  match lookup_font() {
    Some(font) => match font.name.as_deref() {
      Some(name) => font::has_standard_metric(name),
      None => text_font_measured(&font),
    },
    None => true,
  }
}

/// [`text_metrics_known`] of `font`, the one `\selectfont` would choose, whatever font is in force (a picture's
/// `\nullfont`).
pub fn text_font_measured(font: &Font) -> bool {
  let Some(family) = nfss_code_text(T_CS!("\\f@family")) else {
    return true;
  };
  let default = match family.as_str() {
    "cm" | "cmr" => Some(T_CS!("\\lx@dropped@rmdefault")),
    "cmss" => Some(T_CS!("\\lx@dropped@sfdefault")),
    "cmtt" => Some(T_CS!("\\lx@dropped@ttdefault")),
    _ => None,
  };
  // (its text as it stands: a macro of the package's in it names no family of ours)
  let kept = default.and_then(|cs| {
    with_meaning(&cs, |meaning| match meaning {
      Some(Stored::Expandable(e)) => match &e.expansion {
        Some(ExpansionBody::Tokens(body)) => Some(body.to_string()),
        _ => Some(String::new()),
      },
      _ => None,
    })
  });
  let family = kept.as_deref().unwrap_or(&family).trim();
  // (an EC font is a design of its own at 17.28pt, 2.4% off; at 10.95pt 0.6%, row CMSIZES)
  let ec_font =
    || !family.starts_with("lm") && nfss_code_text(T_CS!("\\f@encoding")).as_deref() == Some("T1");
  MEASURED_FAMILIES.contains(&family)
    // (a picture's `\nullfont` has no metric of its own: the document's font is what its lengths are read in)
    && (font.get_family().is_some_and(|f| f == "nullfont") || font.has_design_metric())
    && !(font.get_size().is_some_and(|size| size > 12.0) && ec_font())
}

/// The text an NFSS state macro (`\f@family`, …) holds, `None` while it is
/// undefined (plain TeX). An `\edef` leaves a parameterless list of
/// characters, read directly; anything else is expanded, as `\selectfont`
/// reads it.
pub fn nfss_code_text(cs: Token) -> Option<String> {
  let direct = with_meaning(&cs, |meaning| match meaning {
    None => Some(None),
    Some(Stored::Expandable(e)) if e.paramlist.is_none() => match &e.expansion {
      None => Some(Some(String::new())),
      Some(ExpansionBody::Tokens(body))
        if body
          .unlist_ref()
          .iter()
          .all(|t| matches!(t.get_catcode(), Catcode::LETTER | Catcode::OTHER)) =>
      {
        Some(Some(body.to_string()))
      },
      _ => None,
    },
    _ => None,
  });
  match direct {
    Some(text) => text,
    None => Some(do_expand(Tokens::from(cs)).map_or_else(|_| String::new(), |t| t.to_string())),
  }
}

/// Define a named color (Perl: DefColor).
/// Stores as color_{name} and also defines \\color@{name} macro.
pub fn def_color(
  name: &str,
  color: &crate::common::color::Color,
  scope: Option<Scope>,
) -> Result<()> {
  use crate::common::color;
  // Check ifglobalcolors — Perl: $scope='global' if lookupDefinition(\ifglobalcolors) &&
  // IfCondition(\ifglobalcolors) Guard with lookup first: xcolor may not be loaded (e.g.
  // colordvi-only documents).
  //
  // ALSO force global when `color_force_global` is set: color_sty.rs's lazy
  // dvipsnam.def loader (recovering a dropped `\usepackage[dvipsnames]{color}`
  // option, e.g. when hyperref preloaded `color` first) fires from WITHIN a
  // grouped digestion (`\textcolor{Blue}{…}` / a listings keywordstyle), so the
  // 68 dvips colors would otherwise be defined in that local group and revert
  // before the next `\color{…}` — making only the FIRST color resolve. Perl
  // loads dvipsnam at the preamble (top level), so its colors persist; the flag
  // reproduces that global effect. Witness 1705.06183.
  let effective_scope = if (lookup_definition(&T_CS!("\\ifglobalcolors"))?.is_some()
    && if_condition(&T_CS!("\\ifglobalcolors"))? == Some(true))
    || lookup_bool("color_force_global")
  {
    Some(Scope::Global)
  } else {
    scope
  };
  // Store in state as "model c1 c2 ..."
  let stored = color.to_stored();
  // The lookup side (`color_sty::color_key`) trims; store under the same key.
  let name = name.trim();
  assign_value(
    &s!("color_{name}"),
    Stored::String(arena::pin(stored)),
    effective_scope,
  );
  // Define \\color@{name} macro for reversion
  // Perl: DefMacroI('\\color@'.$name, undef,
  //   '\relax\relax{model spec}{model}{spec_commas}')
  let model = color.model();
  let comps = color.components();
  let spec_parts: Vec<String> = comps.iter().map(|c| color::format_component(*c)).collect();
  let spec_space = spec_parts.join(" ");
  let spec_comma = spec_parts.join(",");
  let drv_spec = match model {
    "cmyk" => s!("{spec_space} k {spec_space} K"),
    "rgb" => s!("{spec_space} rg {spec_space} RG"),
    "gray" => s!("{spec_space} g {spec_space} G"),
    _ => s!("{model} {spec_space}"),
  };
  let model_spec = if lookup_definition(&T_CS!("\\xcolor@"))?.is_some() {
    s!("\\xcolor@{{}}{{{drv_spec}}}{{{model}}}{{{spec_comma}}}")
  } else {
    s!("\\relax\\relax{{{model} {spec_space}}}{{{model}}}{{{spec_comma}}}")
  };
  def_macro(
    T_CS!(s!("\\\\color@{name}")),
    None,
    crate::mouth::tokenize_internal(TeXString::assembled(model_spec)),
    Some(ExpandableOptions {
      scope: effective_scope,
      ..Default::default()
    }),
  )?;
  Ok(())
}

/// Define a derived color model (Perl: DefColorModel).
/// Stores conversion functions for a derived color model.
pub fn def_color_model(model: &str, coremodel: &str) {
  assign_value(
    &s!("derived_color_model_{model}"),
    Stored::String(arena::pin(coremodel)),
    Some(Scope::Global),
  );
}

/// Perl `Digest` (Package.pm:393-402): digest with side effects and mode changes, then leave a horizontal mode the
/// digestion entered (`leaveHorizontal_internal`), as [`crate::parameter::Parameter::digest`] does for an argument.
pub fn binding_digest<T: Into<Tokens>>(tokens: T) -> Result<Digested> {
  let mode = lookup_mode();
  let value = digest(tokens)?;
  let nmode = lookup_mode();
  if mode != nmode && nmode == crate::pin!("horizontal") {
    leave_horizontal_internal();
  }
  Ok(value)
}

/// Digest tokens in text mode, whatever mode the caller is in.
///
/// Port of Perl `Package.pm:DigestText` L405-411: brackets the digestion in
/// `beginMode`/`endMode` so that material which must come out as text — a
/// title, a caption, an alt string — does so even when it is being read from
/// inside math. Compare [`digest_literal`], which additionally forces an ASCII
/// encoding and leaves the mode's other side-effects out.
pub fn digest_text(stuff: Tokens) -> Result<Digested> {
  begin_mode("text")?;
  let value = digest(stuff);
  end_mode("text")?;
  value
}

pub fn digest_literal<T: Into<Tokens>>(stuff: T) -> Result<Digested> {
  let stuff: Tokens = stuff.into();
  // Perhaps should do StartSemiverbatim, but is it safe to push a frame? (we might cover over
  // valid changes of state!)
  begin_mode("text")?;

  // Fall back to the global text default if no font is currently assigned —
  // avoids a panic at this hot path (called from e.g. RefStepID / label
  // digestion) when the state's "font" slot hasn't been initialised. Matches
  // the same fallback `assign_value("font", Font::text_default(), …)` that
  // stomach::init uses at startup.
  let font = lookup_font().unwrap_or_else(|| Rc::new(Font::text_default()));
  assign_font(
    Rc::new(font.merge(fontmap!(encoding => "ASCII"))),
    Some(Scope::Local),
  ); // try to stay as ASCII as possible

  let value = digest(stuff);
  assign_font(font, None);
  end_mode("text")?;
  value
}

pub fn digest_if(token: Token) -> Result<Option<Digested>> {
  if lookup_definition(&token)?.is_some() {
    match digest(Tokens!(token)) {
      Ok(t) => Ok(Some(t)),
      Err(e) => Err(e),
    }
  } else {
    Ok(None)
  }
}

/// A name macro a heading is set from (`\contentsname`, `\refname`, `\indexname`, `\acknowledgmentsname`, …)
/// digested in a group of its own, `{\name}`, as a class's `\section*{\name}` sets it: a font switch it makes
/// unbraced stays in the heading (RecipeBook.cls:207-209 `\renewcommand{\contentsname}{\hypertarget{contents}{\bfseries
/// \fontsize{…}{…}\selectfont Recipes}}` leaked into every later heading and paragraph; recipebook/LongSample), and a
/// `\centering` in it, applied at the group's end, still centres the heading (tidyres-doc.tex:9). Perl digests the
/// list names as text (`DigestText`, latex_constructs.pool.ltxml:734; Package.pm:405-411, a restricted-horizontal
/// mode frame that scopes the font but drops the `\centering`; the port's bare digest leaked, Rust-only) and
/// `\refname`/`\bibname`/`\indexname` bare (`DigestIf`, :3885, :4523), which leaks the font in Perl too.
/// OXIDIZED_DESIGN #528, KNOWN_PERL_ERRORS #606.
/// A name a class made a one-argument field setter ([`name_reads_arguments`]) is not read: the heading has no name.
pub fn digest_in_group(token: Token) -> Result<Digested> {
  if name_reads_arguments(&token) {
    return digest(Tokens::new(vec![T_BEGIN!(), T_END!()]));
  }
  digest(Tokens::new(vec![T_BEGIN!(), token, T_END!()]))
}

/// [`digest_in_group`] for a name that may be undefined (Perl's `DigestIf`), or a field setter: the caller's default.
pub fn digest_in_group_if(token: Token) -> Result<Option<Digested>> {
  if lookup_definition(&token)?.is_some() && !name_reads_arguments(&token) {
    digest_in_group(token).map(Some)
  } else {
    Ok(None)
  }
}

/// Does the name macro `token` read an undelimited argument (`#1`, `#1#{`) after its optional ones, which a heading
/// set from it would take from the `}` after it? cimart.cls:133-143 `\def\abstractname#1{\@namedef{…}{#1}}`
/// (2606.20584). An optional-only name is read; a delimited or matched first argument errs in TeX too, so it is read.
pub fn name_reads_arguments(token: &Token) -> bool {
  matches!(lookup_definition_stored(token), Ok(Some(Stored::Expandable(defn)))
    if defn.get_parameters().is_some_and(|ps| ps.get_parameters().iter().find(|p| !p.optional)
      .is_some_and(|p| p.name == pin!("Plain") || p.name == pin!("UntilBrace"))))
}

/// Test a conditional `\ifXXX` and return its boolean result (Perl: IfCondition).
pub fn if_condition(if_token: &Token) -> Result<Option<bool>> {
  if_condition_args(if_token, Vec::new())
}

/// Perl's `IfCondition($if, @args)` (Package.pm:1238): the test runs on the caller's arguments, never reading the
/// input; an argument not given is Perl's undef.
pub fn if_condition_args(if_token: &Token, args: Vec<ArgWrap>) -> Result<Option<bool>> {
  use crate::definition::conditional::ConditionalType;
  if let Some(defn) = conditional_of(if_token)
    && defn.conditional_type == ConditionalType::If
    && let Some(test) = defn.get_test()
  {
    return Ok(Some(test(args)?));
  }
  if x_equals(if_token, &T_CS!("\\iftrue")) {
    return Ok(Some(true));
  }
  if x_equals(if_token, &T_CS!("\\iffalse")) {
    return Ok(Some(false));
  }
  Error!(
    "expected",
    "conditional",
    s!("Expected a conditional, got '{}'", if_token) // Perl's ToString($if), Package.pm:1251
  );
  Ok(None)
}

/// Set the boolean value of a `\newif`-type conditional (Perl: SetCondition, Package.pm:1256).
/// This is only for simple conditionals taking no arguments.
pub fn set_condition(if_token: &Token, value: bool, scope: Option<Scope>) {
  use crate::definition::conditional::ConditionalType;
  if let Some(defn) = conditional_of(if_token)
    && defn.conditional_type == ConditionalType::If
    && defn.get_parameters().is_none()
  {
    let target = if value {
      T_CS!("\\iftrue")
    } else {
      T_CS!("\\iffalse")
    };
    let_i(if_token, &target, scope);
    return;
  }
  emit_error(
    "expected",
    "conditional",
    &format!("Expected a conditional defined by \\newif, got '{if_token}'"),
  );
}

/// Creates a single `Tokens` representing a TeX invocation of the lead `token` over a list of
/// arguments.
///
/// Note: currently this is near the `Mouth` representation of data, and deals purely with tokens.
/// A more generic version of this method may be able to support `ArgWrap` for the argument list.
/// Indeed, the return type may also be lifted to a new generic ArgWrap::Invocation, if there was
/// benefit.
pub fn build_invocation<T: Into<Token>>(token: T, args: Vec<Option<Tokens>>) -> Result<Tokens> {
  let token: Token = token.into();
  build_invocation_token(token, args)
}

/// String entry point for `Invocation` (Perl: `Invocation($token,@args)` with a string
/// first argument). The string is tokenized via `TokenizeInternal`; if it yields a single
/// token, this reduces to `build_invocation` on that token. Otherwise the tokens are
/// treated as an "anonymous macro" containing parameter markers like `#1`, and the
/// arguments are substituted in.
pub fn build_invocation_str(
  spec: impl Into<TeXString>,
  args: Vec<Option<Tokens>>,
) -> Result<Tokens> {
  let spec = spec.into();
  let tokens = crate::mouth::tokenize_internal(spec.clone());
  let mut list = tokens.unlist();
  if list.len() > 1 {
    // Treat as anonymous macro
    let cow_args: Vec<Option<Cow<Tokens>>> = args.into_iter().map(|a| a.map(Cow::Owned)).collect();
    return Ok(
      Tokens::new(list)
        .pack_parameters()?
        .substitute_parameters(&cow_args),
    );
  }
  match list.pop() {
    Some(cs) => build_invocation_token(cs, args), // reduce to single token.
    None => {
      Error!(
        "unexpected",
        "invocation",
        s!("Can't invoke empty token spec '{}'", spec)
      );
      Ok(Tokens::default())
    },
  }
}

fn build_invocation_token(token: Token, args: Vec<Option<Tokens>>) -> Result<Tokens> {
  // Note: token may have been \let to another defn!
  match lookup_definition(&token)? {
    Some(defn) => {
      let mut invoked_tokens = vec![token];
      if let Some(params) = defn.get_parameters() {
        invoked_tokens.extend(params.revert_arguments(args)?);
      }
      Ok(Tokens::new(invoked_tokens))
    },
    _ => {
      let message = s!("Can't invoke {:?}; it is undefined", token.stringify());
      token.with_cs_name(|csname| {
        Error!("undefined", csname, message);
        Ok(())
      })?;
      let mut invoked_tokens = vec![token];
      // DefConstructor!(token, convert_latex_args(args.len(), 0),
      // sub { LaTeXML::Core::Stomach::makeError($_[0], 'undefined', token); });
      let wrapped_args: Vec<Token> = args
        .into_iter()
        .flat_map(|arg_opt| {
          let mut wrapped = vec![T_BEGIN!()];
          if let Some(arg) = arg_opt {
            wrapped.extend(arg.unlist());
          }
          wrapped.push(T_END!());
          wrapped
        })
        .collect();
      invoked_tokens.extend(wrapped_args);
      Ok(Tokens::new(invoked_tokens))
    },
  }
}

/// latex.ltx:18840 `\@onefilewithoptions`: `\global\let\ver@<file>\@empty` before the read, so the file and what it loads
/// hear `\@ifpackageloaded` true while it loads (1411.7188's l3names.sty asks for expl3; Perl marks `<file>_loaded`
/// before the read, Package.pm:2328, :2363). Returns the mark and what it replaced, unless `filename` is loaded already.
fn mark_loading(filename: &str) -> Option<(Stored, Option<Stored>)> {
  if file_loaded(filename) {
    return None;
  }
  let ver_cs = T_CS!(s!("\\ver@{filename}"));
  let was = lookup_meaning(&ver_cs);
  let_i(&ver_cs, &T_CS!("\\@empty"), Some(Scope::Global));
  lookup_meaning(&ver_cs).map(|mark| (mark, was))
}

/// Is `\ver@<filename>` still the very `\@empty` [`mark_loading`] set (the read declared no version)?
fn still_loading_mark(filename: &str, mark: &Option<(Stored, Option<Stored>)>) -> bool {
  match (mark, lookup_meaning(&T_CS!(s!("\\ver@{filename}")))) {
    (Some((Stored::Expandable(mark), _)), Some(Stored::Expandable(ver))) => Rc::ptr_eq(mark, &ver),
    _ => false,
  }
}

/// Mark `filename` loaded as its load does (Perl Package.pm:2326 `\fmtversion`): `\ver@<filename>` is the version its
/// installed file declares ([`provides_version_of`]), so a date test reads the package's date, else `\fmtversion`.
fn mark_version(filename: &str) -> Result<()> {
  let ver_cs = T_CS!(s!("\\ver@{filename}"));
  match provides_version_of(filename) {
    Some(version) => def_macro(
      ver_cs,
      None,
      crate::mouth::tokenize(TeXString::assembled(version)),
      Some(ExpandableOptions {
        scope: Some(Scope::Global),
        ..ExpandableOptions::default()
      }),
    ),
    None => {
      let_i(&ver_cs, &T_CS!("\\fmtversion"), Some(Scope::Global));
      Ok(())
    },
  }
}

/// Run the declaration of `text`, a package not read, as its read would: it records the version and warns where the name is
/// another's (latex.ltx:18463-18486).
fn run_declaration_of(text: &str) -> Result<()> {
  if let Some((kind, name)) = file_declaration(text)
    && let Some(version) = version_in_text(text)
  {
    digest(crate::mouth::tokenize_internal(TeXString::assembled(s!(
      "\\Provides{kind}{{{name}}}[{version}]"
    ))))?;
  }
  Ok(())
}

/// The text the file `text` declares itself with ([`provided_text`]), whatever its name.
pub(super) fn declared_text(text: &str) -> Option<String> {
  file_declaration(text).and_then(|(_, name)| provided_text(text, &s!("{name}.sty")))
}

/// The version the package `text` declares, the file's own macros in it read from `text` (listings.sty:19-23 `\filedate`), empty
/// where it gives none; `None` where only its run can tell (a conditional).
pub(super) fn version_in_text(text: &str) -> Option<String> {
  static MACRO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\\[A-Za-z@]+) *").expect("a valid pattern"));
  let Some(declared) = declared_text(text).filter(|declared| !declared.is_empty()) else {
    return Some(String::new());
  };
  // (another macro keeps a space, so that no letter after it lengthens its name: beton.sty's `\space\fileversion`)
  expand_declared(&MACRO.replace_all(&declared, |cs: &regex::Captures| {
    macro_in_text(text, &cs[1]).unwrap_or_else(|| s!("{} ", &cs[1]))
  }))
}

/// The `[<date> <version> <info>]` a package or class declares with
/// `\ProvidesPackage{name}[…]` / `\ProvidesClass{name}[…]` (ltclass:
/// `\ver@name.ext` is that text), or the `date v<version> <info>` that
/// `\ProvidesExplPackage{name}{date}{version}{info}` makes of its groups
/// (expl3.sty:35-48), read from the installed file so a binding exposes the
/// same string as the raw file would. latex.ltx `\xdef`s the text, so the
/// kernel's `\space` and `\ ` read as spaces; `None` when no file is on disk,
/// it declares nothing, or the text holds any other control sequence — the
/// file's own macros (listings.sty:19-23 `\filedate\space\fileversion`, set by
/// a prologue a binding never runs), whose expansion a static read cannot know.
pub fn provides_version_of(filename: &str) -> Option<String> {
  let path = find_file(filename, None)?;
  let text = std::fs::read(&path).ok()?;
  provided_text(&String::from_utf8_lossy(&text), filename)
    .and_then(|declared| expand_declared(&declared))
}

/// The text the file declares with `\Provides…{name}`, its source lines joined
/// with `%` comments dropped, as TeX reads them.
fn provided_text(text: &str, filename: &str) -> Option<String> {
  let name = filename.rsplit_once('.').map_or(filename, |(n, _)| n);
  let mut rest: &str = text;
  while let Some(idx) = rest.find("\\Provides") {
    rest = &rest[idx + 9..];
    let Some(kw) = ["ExplPackage", "ExplClass", "Package", "Class", "File"]
      .into_iter()
      .find(|k| rest.starts_with(k))
    else {
      continue;
    };
    let Some((arg, tail)) = leading_brace_group(&rest[kw.len()..]) else {
      continue;
    };
    if arg.trim() != name {
      continue;
    }
    // expl3.sty:35-48 `\ProvidesExpl…{name}{date}{version}{description}` stores
    // `date v<version> description` (the `v` kept once, left out with no version).
    if kw.starts_with("Expl") {
      let mut groups = Vec::with_capacity(3);
      let mut rest_groups = tail;
      for _ in 0..3 {
        let Some((group, after)) = leading_brace_group(rest_groups) else {
          break;
        };
        groups.push(group.split_whitespace().collect::<Vec<_>>().join(" "));
        rest_groups = after;
      }
      if groups.len() < 3 {
        continue;
      }
      let (date, version, description) = (&groups[0], &groups[1], &groups[2]);
      let version = if version.is_empty() {
        String::new()
      } else if version.starts_with('v') {
        s!("{version} ")
      } else {
        s!("v{version} ")
      };
      return Some(s!("{date} {version}{description}"));
    }
    // A `%` comment may stand between the name and the bracket (multirow.sty:25-27, fourier.sty:5-6).
    let Some(bracket) = skip_space_and_comments(tail).strip_prefix('[') else {
      continue;
    };
    let Some(end) = bracket.find(']') else {
      continue;
    };
    return Some(
      bracket[..end]
        .lines()
        .map(|l| l.split('%').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" "),
    );
  }
  None
}

/// `declared` as `\xdef` leaves it when its only control sequences are the
/// kernel's `\space` and `\ ` (a space after a control word is skipped);
/// `None` for an empty text or any other control sequence.
fn expand_declared(declared: &str) -> Option<String> {
  let mut out = String::with_capacity(declared.len());
  let mut chars = declared.chars().peekable();
  while let Some(c) = chars.next() {
    if c != '\\' {
      out.push(c);
      continue;
    }
    let mut word = String::new();
    while let Some(&l) = chars.peek()
      && l.is_ascii_alphabetic()
    {
      word.push(l);
      chars.next();
    }
    match word.as_str() {
      // tex.web §354: the spaces after a control space are skipped too.
      "" if chars.next() == Some(' ') => {
        while chars.next_if_eq(&' ').is_some() {}
        out.push(' ');
      },
      "space" => {
        while chars.next_if_eq(&' ').is_some() {}
        out.push(' ');
      },
      _ => return None,
    }
  }
  let out = out.trim();
  (!out.is_empty()).then(|| out.to_string())
}

/// `text` past leading whitespace and whole `%` comment lines.
fn skip_space_and_comments(text: &str) -> &str {
  let mut text = text.trim_start();
  while let Some(comment) = text.strip_prefix('%') {
    text = comment
      .split_once('\n')
      .map_or("", |(_, next)| next)
      .trim_start();
  }
  text
}

/// The leading `{…}` group of `text` (after optional whitespace and `%`
/// comments; nested braces balanced) and the text after it.
fn leading_brace_group(text: &str) -> Option<(&str, &str)> {
  // Whitespace and `%` comments may separate the groups (fontspec.sty:
  // `\ProvidesExplPackage{fontspec}%` then the date group on the next line).
  let body = skip_space_and_comments(text).strip_prefix('{')?;
  let mut depth = 0usize;
  for (i, c) in body.char_indices() {
    match c {
      '{' => depth += 1,
      '}' if depth == 0 => return Some((&body[..i], &body[i + 1..])),
      '}' => depth -= 1,
      _ => {},
    }
  }
  None
}

/// One `\def`-body reading of a token list's parameter characters: `##`
/// (two PARAM tokens) becomes one PARAM token; a lone PARAM before a digit is
/// TeX's "Illegal parameter number" (kept as is here, no error).
fn halve_param_tokens(tks: &Tokens) -> Tokens {
  let toks = tks.clone().unlist();
  let mut out: Vec<Token> = Vec::with_capacity(toks.len());
  let mut i = 0;
  while i < toks.len() {
    let t = toks[i];
    if t.code == Catcode::PARAM && i + 1 < toks.len() && toks[i + 1].code == Catcode::PARAM {
      out.push(t);
      i += 2;
      continue;
    }
    out.push(t);
    i += 1;
  }
  Tokens::new(out)
}

/// LaTeX's argument count `[n]`, 0 to 9: latex.ltx:1276-1283 `\@yargd@f` writes `#1`…`#9` and then the count, so a
/// count outside is tex.web §476's "You already have nine parameters". An Error, then the count clamped into range.
pub fn latex_arg_count(nargs: i64) -> Result<usize> {
  let count = nargs.clamp(0, 9);
  if count != nargs {
    Error!(
      "misdefined",
      s!("[{nargs}]"),
      "You already have nine parameters",
      s!("a LaTeX command takes 0 to 9 arguments; [{nargs}] is read as [{count}]")
    );
  }
  Ok(count as usize)
}

/// Convert a LaTeX-style argument spec to our Package form.
/// Ie. given $nargs and $optional, being the two optional arguments to
/// something like \newcommand, convert it to the form we use
pub fn convert_latex_args(nargs: i64, optional: Option<Tokens>) -> Result<Option<Parameters>> {
  let mut nargs = latex_arg_count(nargs)?;
  let mut params = Vec::new();
  if let Some(tks) = optional {
    // The kernel stores an optional default through TWO `\def` bodies —
    // `\@xargdef`'s `\def\foo{\@protected@testopt\foo\\foo{<default>}}`
    // (latex.ltx:1249, `\@xargdef` 1245-1258) and `\kernel@ifnextchar`'s `\def\reserved@b{#3}`
    // (:14131) — each of which reads `##` as one parameter character, so
    // `\newcommand{\x}[4][########1]` hands `\\x` a default of `##1`
    // (pdflatex-probed `\detokenize{#1}` = `####1`). etoolbox's
    // `\patchcmd` idiom relies on exactly that (biditools.sty:769
    // `\newcommand{\bidi@@patchcmd}[4][########1]` — the raw `#`s reached
    // the stomach and every biditools-loading manual errored `misdefined:#`,
    // 7 docs). Perl's convertLaTeXArgs stores the default raw (KNOWN_PERL_ERRORS
    // #134). Guard: `perfect_kernel_batch54::newcommand_default_halves_param_tokens_twice`.
    let tks = halve_param_tokens(&halve_param_tokens(&tks));
    params.push(
      Parameter {
        name: pin!("Optional"),
        spec: arena::pin(s!("[Default:{}]", tks.clone().untex())),
        extra: vec![tks],
        // `\@protected@testopt`'s peek: a number scan ends at the macro
        // (tex.web §445; `\cc=1\foo` assigns 1, pdflatex).
        testopt: true,
        ..Parameter::default()
      }
      .init()?,
    );
    // Perl `convertLaTeXArgs` does `$nargs-- if $optional`; with `$nargs==0`
    // that just yields an empty `1..$nargs` range. Saturate so the malformed
    // `\newcommand\foo[0][d]{}` (0 args yet an optional default — outside
    // LaTeX's 0..9 domain) can't underflow `usize` to ~2^64 and spin the loop
    // below. Mirrors the sibling `convert_twoopt_args`.
    nargs = nargs.saturating_sub(1);
  }

  for _ in 1..=nargs {
    params.push(
      Parameter {
        name: pin!("Plain"),
        spec: pin!("{}"),
        ..Parameter::default()
      }
      .init()?,
    );
  }
  if params.is_empty() {
    Ok(None)
  } else {
    Ok(Some(Parameters::new(params)))
  }
}

/// Two-optional variant of `convert_latex_args` — mirrors Perl's
/// `convert2optArgs` helper in twoopt.sty.ltxml. `\newcommandtwoopt{\cs}[n][d1][d2]{…}`
/// builds a signature of `[Default d1][Default d2]{…}…` where the remaining
/// `n - 2` args are plain required.
pub fn convert_twoopt_args(
  nargs: i64,
  opt1: Option<Tokens>,
  opt2: Option<Tokens>,
) -> Result<Option<Parameters>> {
  let mut nargs = latex_arg_count(nargs)?;
  let mut params = Vec::new();
  if let Some(tks) = opt1 {
    params.push(
      Parameter {
        name: pin!("Optional"),
        spec: arena::pin(s!("[Default:{}]", tks.clone().untex())),
        extra: vec![tks],
        // twoopt.sty:49-53 defines the command with `\newcommand#2#3[1][{#5}]`.
        testopt: true,
        ..Parameter::default()
      }
      .init()?,
    );
    nargs = nargs.saturating_sub(1);
  }
  if let Some(tks) = opt2 {
    params.push(
      Parameter {
        name: pin!("Optional"),
        spec: arena::pin(s!("[Default:{}]", tks.clone().untex())),
        extra: vec![tks],
        ..Parameter::default()
      }
      .init()?,
    );
    nargs = nargs.saturating_sub(1);
  }
  for _ in 1..=nargs {
    params.push(
      Parameter {
        name: pin!("Plain"),
        spec: pin!("{}"),
        ..Parameter::default()
      }
      .init()?,
    );
  }
  if params.is_empty() {
    Ok(None)
  } else {
    Ok(Some(Parameters::new(params)))
  }
}

/// Decode a codepoint using the fontmap for a given font and/or encoding (Perl: FontDecode).
/// Returns the decoded glyph (if any) and the possibly-adjusted font.
pub fn font_decode(
  code: i32,
  encoding_opt: Option<&str>,
  font_opt: Option<Rc<Font>>,
) -> (Option<char>, Option<Rc<Font>>) {
  if code < 0 {
    return (None, font_opt);
  }
  let font = font_opt.unwrap_or_else(|| lookup_font().unwrap());
  let encoding = match encoding_opt {
    Some(enc) => enc.to_string(),
    None => font
      .get_encoding()
      .map_or_else(|| "OT1".to_string(), |c| c.to_string()),
  };
  let map = load_font_map(&encoding);
  // Check for family-specific map. Use with_value to avoid cloning the
  // Stored envelope when the From<&Stored>→Option<Fontmap> impl only
  // needs the enum variant discriminant + an Rc bump.
  let (effective_map, _effective_enc) = if let Some(family) = font.get_family() {
    let fam_key = s!("{}_{}_fontmap", encoding, family);
    let fam_map: Option<Fontmap> = with_value(&fam_key, |v| v.and_then(|s| s.into()));
    if let Some(fm) = fam_map {
      (Some(fm), s!("{}_{}", encoding, family))
    } else {
      (map, encoding)
    }
  } else {
    (map, encoding)
  };
  let glyph = effective_map
    .as_ref()
    .and_then(|m| m.get(code as usize).copied().flatten());
  // (Perl keeps a letter whose map has a `mathstyle` here; ours does where a formula's character is decoded,
  // `font::decode_math_slot`.)
  (glyph, Some(font))
}

/// The whole string at `code` in the font (Perl `FontDecode`, Package.pm:2871-2891, returns the map slot's string):
/// the map's multichar entry where the slot holds more than one character — the family's own table when the family has
/// a map (`<encoding>_<family>_fontmap_multichar`: symbolsC's `\colonapprox` ":≈", msbm's `\nleqq` ≦̸), else the
/// encoding's — and otherwise [`font_decode`]'s character. Witness 2206.07470 (kpfonts' `U/jkpsyc`).
pub fn font_decode_str(
  code: i32,
  encoding_opt: Option<&str>,
  font_opt: Option<Rc<Font>>,
) -> (Option<String>, Option<Rc<Font>>) {
  let (glyph, font) = font_decode(code, encoding_opt, font_opt);
  let Ok(slot) = u8::try_from(code) else {
    return (glyph.map(String::from), font);
  };
  let encoding = encoding_opt.map(str::to_string).or_else(|| {
    font.as_ref().map(|font| {
      font
        .get_encoding()
        .map_or_else(|| "OT1".to_string(), |e| e.to_string())
    })
  });
  let multichar =
    encoding.and_then(|encoding| font::multichar_in_font(slot, &encoding, font.as_deref()));
  (multichar.or_else(|| glyph.map(String::from)), font)
}

/// Decode a string using the fontmap for a given encoding (Perl: FontDecodeString).
/// If `implicit` is true, codepoints missing from the map decode to themselves.
pub fn font_decode_string(string: &str, encoding_opt: Option<&str>, implicit: bool) -> String {
  let font = lookup_font().unwrap();
  let encoding = match encoding_opt {
    Some(enc) => enc.to_string(),
    None => font
      .get_encoding()
      .map_or_else(|| "OT1".to_string(), |c| c.to_string()),
  };
  let map = load_font_map(&encoding);
  // Check for family-specific map — same with_value motivation as above.
  let effective_map = if let Some(family) = font.get_family() {
    let fam_key = s!("{}_{}_fontmap", encoding, family);
    let fam_map: Option<Fontmap> = with_value(&fam_key, |v| v.and_then(|s| s.into()));
    fam_map.or(map)
  } else {
    map
  };
  let input_enc = lookup_string("INPUT_ENCODING");
  let map_max: usize = if input_enc == "utf8" { 128 } else { 256 };
  // Also limit for short font maps
  let map_max = if let Some(ref m) = effective_map {
    if m.len() < map_max { m.len() } else { map_max }
  } else {
    map_max
  };

  let mut result = String::new();
  for ch in string.chars() {
    let code = ch as usize;
    if implicit {
      if let Some(ref m) = effective_map {
        if code < map_max {
          if let Some(Some(glyph)) = m.get(code) {
            result.push(*glyph);
          }
        } else {
          result.push(ch);
        }
      } else {
        result.push(ch);
      }
    } else if let Some(ref m) = effective_map
      && let Some(Some(glyph)) = m.get(code)
    {
      result.push(*glyph);
    }
  }
  result
}

// Memoized key symbols for the per-encoding fontmap Value-table entries.
// `decode_string` runs per digested character run and used to rebuild (format!
// + arena probe) the `"{encoding}_fontmap"`-family keys on every call — ~1M
// allocations on a 1.3 s paper (2026-08-23 audit R6, dhat). Encodings are few
// (OT1/T1/OML/…), so the (encoding → key syms) maps stay tiny. Value lookups
// still go through the state tables — only the key STRINGS are memoized.
// Keyed by arena SymStr, so MUST be cleared with `arena::reset()`
// (`reset_fontmap_key_memo`, called from `reset_thread_engine`).
thread_local! {
  static FONTMAP_KEY_MEMO: std::cell::RefCell<HashMap<String, FontmapKeySyms>> =
    std::cell::RefCell::new(HashMap::default());
  static FONTMAP_FAMILY_KEY_MEMO: std::cell::RefCell<HashMap<(String, String), FamilyKeySyms>> =
    std::cell::RefCell::new(HashMap::default());
  /// The last answers of the two memos: text decodes glyph after glyph in one font, a few probes per glyph
  /// (2103.04797, 1704.02085), and a string compare is cheaper than a hash probe (the family one built two keys).
  static FONTMAP_KEY_LAST: std::cell::RefCell<Option<(String, FontmapKeySyms)>> =
    const { std::cell::RefCell::new(None) };
  static FONTMAP_FAMILY_KEY_LAST: std::cell::RefCell<Option<(String, String, FamilyKeySyms)>> =
    const { std::cell::RefCell::new(None) };
}

/// `fontmap_family_key_syms`' answer.
#[derive(Clone, Copy)]
pub struct FamilyKeySyms {
  /// `"{encoding}_{family}_fontmap"`
  pub map:       SymStr,
  /// `"{encoding}_{family}_fontmap_multichar"`
  pub multichar: SymStr,
  /// `"{encoding}_{family}_{category}_mathstyle"`
  pub mathstyle: [SymStr; 3],
}

/// The keys of the fonts a map's capitals, small letters and digits take in math (Perl Package.pm:2857, `DeclareFontMap`).
fn mathstyle_key_syms(layout: &str) -> [SymStr; 3] {
  ["uppercase", "lowercase", "digit"]
    .map(|category| arena::pin(s!("{layout}_{category}_mathstyle")))
}

#[derive(Clone, Copy)]
pub struct FontmapKeySyms {
  /// `"{encoding}_fontmap"`
  pub map:       SymStr,
  /// `"{encoding}_fontmap_failed_to_load"`
  pub fail:      SymStr,
  /// `"{encoding}_fontmap_multichar"`
  pub multichar: SymStr,
  /// `"{encoding}_{category}_mathstyle"`
  pub mathstyle: [SymStr; 3],
}

/// The memoized key symbols for `encoding`'s fontmap Value-table entries.
pub fn fontmap_key_syms(encoding: &str) -> FontmapKeySyms {
  if let Some(keys) = FONTMAP_KEY_LAST.with_borrow(|last| {
    last
      .as_ref()
      .filter(|(e, _)| e == encoding)
      .map(|(_, keys)| *keys)
  }) {
    return keys;
  }
  let keys = FONTMAP_KEY_MEMO.with(|m| {
    if let Some(keys) = m.borrow().get(encoding) {
      return *keys;
    }
    let keys = FontmapKeySyms {
      map:       arena::pin(s!("{encoding}_fontmap")),
      fail:      arena::pin(s!("{encoding}_fontmap_failed_to_load")),
      multichar: arena::pin(s!("{encoding}_fontmap_multichar")),
      mathstyle: mathstyle_key_syms(encoding),
    };
    m.borrow_mut().insert(encoding.to_string(), keys);
    keys
  });
  FONTMAP_KEY_LAST.with_borrow_mut(|last| match last {
    // Reuse the buffer: text and math glyphs alternate encodings (OT1, OML).
    Some((e, k)) => {
      e.clear();
      e.push_str(encoding);
      *k = keys;
    },
    None => *last = Some((encoding.to_string(), keys)),
  });
  keys
}

/// The memoized key symbols for the map of `family` in `encoding`.
pub fn fontmap_family_key_syms(encoding: &str, family: &str) -> FamilyKeySyms {
  if let Some(syms) = FONTMAP_FAMILY_KEY_LAST.with_borrow(|last| {
    last
      .as_ref()
      .filter(|(e, f, _)| e == encoding && f == family)
      .map(|(_, _, syms)| *syms)
  }) {
    return syms;
  }
  let syms = FONTMAP_FAMILY_KEY_MEMO.with(|m| {
    if let Some(syms) = m.borrow().get(&(encoding.to_string(), family.to_string())) {
      return *syms;
    }
    let syms = FamilyKeySyms {
      map:       arena::pin(s!("{encoding}_{family}_fontmap")),
      multichar: arena::pin(s!("{encoding}_{family}_fontmap_multichar")),
      mathstyle: mathstyle_key_syms(&s!("{encoding}_{family}")),
    };
    m.borrow_mut()
      .insert((encoding.to_string(), family.to_string()), syms);
    syms
  });
  FONTMAP_FAMILY_KEY_LAST.with_borrow_mut(|last| match last {
    Some((e, f, k)) => {
      e.clear();
      e.push_str(encoding);
      f.clear();
      f.push_str(family);
      *k = syms;
    },
    None => *last = Some((encoding.to_string(), family.to_string(), syms)),
  });
  syms
}

/// Clear the fontmap key-symbol memos. Companion to `arena::reset()` — the
/// cached `SymStr`s dangle after a reset renumbers the arena.
pub fn reset_fontmap_key_memo() {
  FONTMAP_KEY_MEMO.with(|m| m.borrow_mut().clear());
  FONTMAP_FAMILY_KEY_MEMO.with(|m| m.borrow_mut().clear());
  FONTMAP_KEY_LAST.set(None);
  FONTMAP_FAMILY_KEY_LAST.set(None);
}

pub fn load_font_map(encoding: &str) -> Option<Fontmap> {
  let keys = fontmap_key_syms(encoding);
  let _ = preload_font_map_keyed(encoding, keys); // infallible in practice; swallow Result
  // with_value avoids the Stored::clone; the Fontmap extraction is a cheap
  // Rc bump on the inner slice regardless.
  with_value_sym(keys.map, |v| v.and_then(|s| s.into()))
}
pub fn preload_font_map(encoding: &str) -> Result<()> {
  preload_font_map_keyed(encoding, fontmap_key_syms(encoding))
}
fn preload_font_map_keyed(encoding: &str, keys: FontmapKeySyms) -> Result<()> {
  // This check is done as a "preload" step for mutability reasons.
  if has_value_sym(keys.map) {
    return Ok(());
  }
  let failed_flag = lookup_bool_sym(keys.fail);
  if !failed_flag {
    assign_value_sym(keys.fail, true, None); // Stop recursion?
    let _ = input_definitions(&encoding.to_lowercase(), InputDefinitionOptions {
      extension: Some(Cow::Borrowed("fontmap")),
      noerror: true,
      ..InputDefinitionOptions::default()
    });
    if has_value_sym(keys.map) {
      // Got map?
      assign_value_sym(keys.fail, false, None);
    } else {
      assign_value_sym(keys.fail, true, Some(Scope::Global));
    }
  }
  Ok(())
}

#[cfg(test)]
mod content_files_tests {
  use super::*;

  /// A content file costs the string arena its path once, however many came before (issue 1011: the list, re-interned
  /// whole at every `\input`, grew with the square of the files, 61 MB at 1,000), and is noted once, in reading order.
  #[test]
  fn each_content_file_costs_the_arena_its_path_once() {
    set_state(State::new(StateOptions::default()));
    let path = |i: usize| s!("/book/chapters/chapter_{i:05}/sections/section_body.tex");
    let before = arena::buffer_len();
    for i in 0..200 {
      note_content_file(&path(i));
    }
    note_content_file(&path(7));
    let grown = arena::buffer_len() - before;
    let each = path(0).len() + 1;
    assert!(
      grown <= 2 * 200 * each,
      "{grown} bytes for 200 paths of {each}"
    );
    // The whole reading order, every path once.
    assert_eq!(content_files(), (0..200).map(path).collect::<Vec<_>>());
  }
}

#[cfg(test)]
mod declared_info_tests {
  use super::*;

  /// A standard-class derivative's read a panic unwinds out of leaves no entry: the next read is no derivative's.
  #[test]
  fn a_derivative_read_a_panic_ends_is_popped() {
    let unwound = std::panic::catch_unwind(|| {
      let _read = StandardClassDerivativeRead::enter(HashSet::default());
      panic!("a binding's bug");
    });
    assert!(unwound.is_err());
    assert!(STANDARD_CLASS_DERIVATIVE.with(|reads| reads.borrow().is_empty()));
  }

  /// `\Provides…` text as latex.ltx's `\xdef` leaves it: the kernel's `\space` and `\ ` read as spaces
  /// (cite.sty `[2015/02/27 \space v 5.5]`); a file's own macros (listings.sty:22-23 `\filedate\space\fileversion`,
  /// vmargin's `\Vmargin`) give nothing.
  #[test]
  fn declared_text_expands_like_xdef() {
    assert_eq!(
      expand_declared("2015/02/27 \\space v 5.5").as_deref(),
      Some("2015/02/27  v 5.5")
    );
    assert_eq!(
      expand_declared("2015/02/27\\ v5.5").as_deref(),
      Some("2015/02/27 v5.5")
    );
    assert_eq!(
      expand_declared("2015/02/27\\  v5.5").as_deref(),
      Some("2015/02/27 v5.5")
    );
    assert_eq!(
      expand_declared("2024/11/12 v2.9 Span multiple rows").as_deref(),
      Some("2024/11/12 v2.9 Span multiple rows")
    );
    assert_eq!(
      expand_declared("\\filedate\\space\\fileversion\\space(Carsten Heinz)"),
      None
    );
    assert_eq!(expand_declared("\\Vmargin"), None);
    assert_eq!(expand_declared(""), None);
  }

  /// A `%` comment between the name and the bracket (multirow.sty:25-27); a match without a bracket goes on to the
  /// next `\Provides`.
  #[test]
  fn provided_text_skips_comments_before_the_bracket() {
    let multirow =
      "\\ProvidesPackage{multirow}%\n  % note\n  [2024/11/12 v2.9 Span multiple rows of a table]\n";
    assert_eq!(
      provided_text(multirow, "multirow.sty").as_deref(),
      Some("2024/11/12 v2.9 Span multiple rows of a table")
    );
    let twice = "\\ProvidesPackage{x}\n\\ProvidesPackage{x}[2020/01/01 v1]";
    assert_eq!(
      provided_text(twice, "x.sty").as_deref(),
      Some("2020/01/01 v1")
    );
  }
}
