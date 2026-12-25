//! Read confinement (OXIDIZED_DESIGN_DIVERGENCES #1183): a confined conversion reads only from its roots — the source
//! directory, the destination and site directories, the operator's `--path` directories and the TeX installation
//! (kpathsea's `$TEXMF` trees and `OSFONTDIR`). Every other name is never read; it is refused when it names a file
//! ([`refused_exists`]), else it is missing as before. `pathname::find`, `pathname::kpsewhich` and the image searches
//! ask [`read_allowed`] of the name they open, after every case fold, join or added extension; a conversion is
//! confined while a [`ConfinementGuard`] from [`confine`] lives on its thread.

use std::{
  cell::{Cell, RefCell},
  path::{Component, Path},
  rc::Rc,
  sync::OnceLock,
};

use rustc_hash::{FxHashMap, FxHashSet};

use super::{absolute, canonical, is_absolute, is_contained, is_contained_resolved, is_nasty};

mod spelling;

/// The roots a confined conversion reads from besides the TeX installation, as the front end knows them.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InputConfinement {
  /// The source directory: the unpacked archive, or the input's own folder (`--paranoid-input`).
  pub source:      Option<String>,
  /// The destination directory; none when the output goes to standard output.
  pub destination: Option<String>,
  /// The site directory (`--sitedirectory`, else the destination's).
  pub site:        Option<String>,
  /// The `--path` directories given on the command line or in the fleet's configuration.
  pub paths:       Vec<String>,
  /// The source's other directories: `--sourcedirectory`, and the folder of the file that holds standard input.
  pub also_source: Vec<String>,
}

struct Active {
  /// The roots as the front end gave them (a render worker is confined to them again, [`resume`]).
  given:        InputConfinement,
  /// The document and operator roots, absolute and canonical.
  roots:        Vec<String>,
  /// Names already refused (one Error each) and search directories already dropped (one Warning each).
  refused:      RefCell<FxHashSet<String>>,
  dropped_dirs: RefCell<FxHashSet<String>>,
  /// Whether a directory, every link followed, lies in the root it is lexically under.
  resolved:     RefCell<FxHashMap<String, bool>>,
  /// Whether a file that is a link leads to an existing file in that root.
  linked_files: RefCell<FxHashMap<String, bool>>,
  /// The installation's files kpathsea found, and their directories: the files are admitted without asking
  /// `kpsewhich` for `$TEXMF`, the rest of a directory unless it lies only in a dropped tree ([`TexTrees`]).
  installed:    RefCell<FxHashSet<String>>,
  installed_in: RefCell<FxHashSet<String>>,
}

/// A lookup that tries variants of one name (`x.tex`, `x`).
#[derive(Default)]
struct Lookup {
  /// Whether a variant was refused.
  refused:     bool,
  /// The files refused, for a lookup that asks which ([`passed_over`]).
  passed_over: Option<Vec<String>>,
}

thread_local! {
  static ACTIVE: RefCell<Option<Rc<Active>>> = const { RefCell::new(None) };
  static OWN_BEHALF: Cell<u32> = const { Cell::new(0) };
  /// The lookup in progress.
  static REQUESTED: RefCell<Option<Lookup>> = const { RefCell::new(None) };
  /// Inside a test of whether a file exists ([`probing`]).
  static PROBING: Cell<u32> = const { Cell::new(0) };
}

/// Keeps a conversion confined on this thread; dropping it restores what was there before.
#[must_use = "the conversion is confined only while the guard lives"]
pub struct ConfinementGuard {
  previous: Option<Rc<Active>>,
}

impl Drop for ConfinementGuard {
  fn drop(&mut self) {
    let previous = self.previous.take();
    ACTIVE.with(|active| *active.borrow_mut() = previous);
  }
}

/// Confine this thread's reads to `roots` and the TeX installation until the guard drops. An environment `TEXINPUTS`
/// directory outside them is not read; the session says so once per directory, pointing to `--path`.
pub fn confine(roots: InputConfinement) -> ConfinementGuard {
  let (active, guard) = install(roots, Vec::new());
  for dir in env_texinputs_dirs() {
    if !active.allows(&dir) {
      crate::common::error::warn_at_session_start(
        "refused_file",
        &dir,
        format!(
          "TEXINPUTS directory '{dir}' lies outside the TeX installation; a confined conversion does not read it \
           (give it with --path)"
        ),
      );
    }
  }
  guard
}

/// A confined conversion as a render worker takes it over: its roots, the names refused and the search directories
/// dropped already (each reported once for the run).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConfinementSnapshot {
  pub roots:        InputConfinement,
  pub refused:      Vec<String>,
  pub dropped_dirs: Vec<String>,
}

/// This thread's confinement, to carry into a render worker; `None` unconfined.
pub fn confinement_snapshot() -> Option<ConfinementSnapshot> {
  let sorted = |set: &RefCell<FxHashSet<String>>| {
    let mut list: Vec<String> = set.borrow().iter().cloned().collect();
    list.sort();
    list
  };
  // (the thread's, whatever own-behalf read is in progress)
  ACTIVE
    .with(|active| active.borrow().clone())
    .map(|active| ConfinementSnapshot {
      roots:        active.given.clone(),
      refused:      sorted(&active.refused),
      dropped_dirs: sorted(&active.dropped_dirs),
    })
}

/// Confine a render worker's thread as its parent was ([`confinement_snapshot`]): a refusal its parent reported is
/// not reported again, and the session's notices are the parent's.
pub fn resume(snapshot: ConfinementSnapshot) -> ConfinementGuard {
  let (active, guard) = install(snapshot.roots, snapshot.refused);
  active
    .dropped_dirs
    .borrow_mut()
    .extend(snapshot.dropped_dirs);
  guard
}

fn install(roots: InputConfinement, refused: Vec<String>) -> (Rc<Active>, ConfinementGuard) {
  let mut dirs: Vec<String> = Vec::new();
  for dir in roots
    .source
    .iter()
    .chain(&roots.destination)
    .chain(&roots.site)
    .chain(&roots.paths)
    .chain(&roots.also_source)
  {
    let dir = dir.strip_suffix("//").unwrap_or(dir);
    if dir.is_empty() {
      continue;
    }
    // As written and as the system names it (a temp dir under a linked `/tmp`, macOS's `/var` → `/private/var`).
    for dir in [absolute(&canonical(dir)), super::resolved(dir)] {
      if !dirs.contains(&dir) {
        dirs.push(dir);
      }
    }
  }
  let active = Rc::new(Active {
    given:        roots,
    roots:        dirs,
    refused:      RefCell::new(refused.into_iter().collect()),
    dropped_dirs: RefCell::default(),
    resolved:     RefCell::default(),
    linked_files: RefCell::default(),
    installed:    RefCell::default(),
    installed_in: RefCell::default(),
  });
  let previous = ACTIVE.with(|slot| slot.borrow_mut().replace(active.clone()));
  (active, ConfinementGuard { previous })
}

/// A confined conversion's read roots (absolute, canonical): its document and operator roots, whose links must stay
/// inside them, and the TeX installation's, matched by spelling; `None` unconfined.
pub fn read_roots() -> Option<(Vec<String>, Vec<String>)> {
  current().map(|active| (active.roots.clone(), tex_roots().to_vec()))
}

/// Whether a conversion on this thread is confined.
pub fn is_confined() -> bool { ACTIVE.with(|active| active.borrow().is_some()) }

/// Run `f` with confinement lifted: the engine's own reads on its own behalf (the compiled schema, its resources),
/// never a name a document gave.
pub fn own_behalf<T>(f: impl FnOnce() -> T) -> T {
  OWN_BEHALF.with(|depth| depth.set(depth.get() + 1));
  struct Restore;
  impl Drop for Restore {
    fn drop(&mut self) { OWN_BEHALF.with(|depth| depth.set(depth.get().saturating_sub(1))); }
  }
  let _restore = Restore;
  f()
}

fn current() -> Option<Rc<Active>> {
  if OWN_BEHALF.with(Cell::get) > 0 {
    return None;
  }
  ACTIVE.with(|active| active.borrow().clone())
}

/// Whether this conversion may read `path` (relative to the working directory, as the system opens it). Always true
/// when unconfined. A name is judged by where it lies, as written, and by its root's links; one with a `..` part,
/// where it lands.
pub fn read_allowed(path: &str) -> bool { current().is_none_or(|active| active.allows(path)) }

/// Whether this conversion may read `found`, a file kpathsea found. An absolute hit is the installation's (kpathsea
/// searches only its trees, `.` and the environment's path overrides) unless an override is set; a relative one is
/// kpathsea's `.`, the working directory. An admitted hit's directory is the installation's from then on, but in a
/// tree that holds the home directory (`TEXMFHOME=~`) the hit alone is.
#[cfg_attr(not(feature = "kpathsea"), allow(dead_code))]
pub(super) fn kpse_hit_allowed(name: &str, found: &str) -> bool {
  let Some(active) = current() else {
    return true;
  };
  // (kpathsea opens an absolute name in its own directory, a letter case folded: that hit is no installation's)
  if !is_absolute(found) || is_absolute(name) || env_path_overrides() {
    return active.allows(found);
  }
  let found = absolute(found);
  if let Some(dir) = Path::new(&found).parent() {
    active
      .installed_in
      .borrow_mut()
      .insert(dir.to_string_lossy().into_owned());
  }
  active.installed.borrow_mut().insert(found);
  true
}

/// The operator's own directories (`--path`), where a confined conversion looks for a script again when the one it
/// found lies in a folder of the document's ([`script_allowed`]); none unconfined.
pub fn operator_paths() -> Vec<String> {
  ACTIVE.with(|active| {
    active
      .borrow()
      .as_ref()
      .map(|active| active.given.paths.clone())
      .unwrap_or_default()
  })
}

/// Whether this conversion may load the script `path` (a runtime `.rhai` binding), a file it found: confined, only one
/// from a `--path` directory or the TeX installation. One it passes over is named by [`warn_scripts_passed_over`].
pub fn script_allowed(path: &str) -> bool {
  ACTIVE
    .with(|active| active.borrow().clone())
    .is_none_or(|active| active.allows(path) && !active.lies_with_document(path))
}

/// One Warning for the scripts of one name a confined conversion looked at and did not load, each file once a run:
/// `beside` lies in a folder of the document's ([`script_allowed`]), the `refused` are not read ([`passed_over`]).
pub fn warn_scripts_passed_over(beside: Option<&str>, refused: &[String]) {
  let Some(active) = ACTIVE.with(|active| active.borrow().clone()) else {
    return;
  };
  let (mut name, mut reasons) = (None, Vec::new());
  let beside = beside.map(|script| (script, "lies in the source or output folder"));
  let refused = refused.iter().map(|script| {
    let reason = if refused_inside(script) {
      "is a link that leads out of its folder (put the script itself, under this name, in a --path folder)"
    } else {
      "lies outside the folders this conversion reads"
    };
    (script.as_str(), reason)
  });
  for (script, reason) in beside.into_iter().chain(refused) {
    let file = super::resolved_directory_of(script);
    if !active.refused.borrow_mut().insert(format!("S{file}")) {
      continue;
    }
    name.get_or_insert_with(|| {
      active
        .roots
        .iter()
        .find_map(|root| is_contained(script, root))
        .unwrap_or_else(|| script.to_string())
    });
    if !reasons.contains(&reason) {
      reasons.push(reason);
    }
  }
  let Some(name) = name else {
    return;
  };
  crate::common::error::emit_warn(
    "refused_file",
    &name,
    &format!(
      "The script '{name}' was passed over: it {}; a confined conversion loads scripts only from --path directories \
       and the TeX installation",
      reasons.join(", another ")
    ),
  );
}

/// Whether a confined conversion passes over `path` for the folder `dir` by its spelling, before any link on its way is
/// followed: its way leads through a folder that is neither `dir` nor one above it. Never unconfined.
pub fn leaves_by_name(path: &str, dir: &str) -> bool { is_confined() && !named_inside(path, dir) }

/// Whether `path`, a name searched for in the folder `place`, leads out of the source of a confined conversion that
/// holds this folder: `../x.css` beside an unpacked archive is a stranger's file in the temporary folder, whoever gave
/// the name. Never unconfined.
pub fn leaves_source(path: &str, place: &str) -> bool {
  let source = ACTIVE.with(|active| active.borrow().as_ref()?.given.source.clone());
  source.is_some_and(|source| {
    is_contained_resolved(place, &source).is_some() && !named_inside(path, &source)
  })
}

/// Whether `path`, by its spelling alone, lies in `dir` (as written, or as the system names it) and passes on its way
/// only through `dir` and the folders above it: nothing is asked of any other folder.
pub fn named_inside(path: &str, dir: &str) -> bool {
  let windows = cfg!(windows);
  let (Some((mut written, _)), Some((dir_written, _))) =
    (Active::as_opened(path), Active::as_opened(dir))
  else {
    return false;
  };
  let root = absolute(dir);
  // (`dir` may be written with a `..` itself: `../paper/main.tex` in `../paper`)
  if let Some(rest) = spelling::below(&written, &dir_written, windows) {
    written = format!("{root}/{rest}");
  }
  let inside = |root: &str| spelling::stays_inside(&written, root, windows);
  inside(&root) || inside(&super::resolved(dir))
}

/// Whether this conversion may search the working directory: only when it lies in a document or operator root.
pub fn cwd_allowed() -> bool {
  current().is_none_or(|active| {
    std::env::current_dir().is_ok_and(|cwd| {
      let cwd = cwd.to_string_lossy();
      active
        .roots
        .iter()
        .any(|root| is_contained(&cwd, root).is_some())
    })
  })
}

/// Whether kpathsea may be asked for `name`: a plain relative name (no `..`, no `~` or `$`, no leading `-`), or an
/// absolute one [`read_allowed`] admits. kpathsea's `p` mode judges the name by its spelling too (kpathsea.info "Safe
/// filenames": `..`, absolute names), kpathsea expands a name's `~` and `$VAR` (`kpsewhich '$TEXMFDIST/…'`), and a
/// subprocess `kpsewhich` reads a leading `-` as an option (`-var-value=HOME`). The rest of [`is_nasty`]'s characters
/// are refused besides, harmlessly: the source's own files are found by the directory search first.
pub(super) fn kpse_name_ok(name: &str) -> bool {
  let Some(active) = current() else {
    return true;
  };
  if is_nasty(name) || name.starts_with(['~', '-']) {
    return false;
  }
  if is_absolute(name) {
    return active.allows(name);
  }
  !name.split(['/', '\\']).any(|part| part == "..")
}

/// Run `f`, a lookup of the document's `name` under whatever variants it tries (`x.tex`, then `x`): a variant refused
/// on the way is reported, as `name`, only when the lookup finds nothing (`\IfFileExists{/dev/null}` tries
/// `/dev/null.tex` first). An enclosing lookup's name wins.
pub fn requested_as<T>(name: &str, f: impl FnOnce() -> Option<T>) -> Option<T> {
  let outermost = is_confined() && REQUESTED.with(|r| r.borrow().is_none());
  if !outermost {
    return f();
  }
  REQUESTED.with(|r| *r.borrow_mut() = Some(Lookup::default()));
  struct Restore;
  impl Drop for Restore {
    fn drop(&mut self) { REQUESTED.with(|r| *r.borrow_mut() = None); }
  }
  let restore = Restore;
  let found = f();
  let refused = REQUESTED.with(|r| r.borrow().as_ref().is_some_and(|lookup| lookup.refused));
  drop(restore);
  if found.is_none() && refused {
    refuse(name);
  }
  found
}

/// Run `f`, a lookup LaTeXML makes for itself, of a name the document's TeX did not ask for: a refusal is no message.
pub fn unreported<T>(f: impl FnOnce() -> T) -> T { looked_up(Lookup::default(), f).0 }

/// [`unreported`], with the files refused before the one found, or all where none is.
pub fn passed_over<T>(f: impl FnOnce() -> T) -> (T, Vec<String>) {
  looked_up(
    Lookup {
      refused:     false,
      passed_over: Some(Vec::new()),
    },
    f,
  )
}

fn looked_up<T>(lookup: Lookup, f: impl FnOnce() -> T) -> (T, Vec<String>) {
  struct Restore(Option<Lookup>);
  impl Drop for Restore {
    fn drop(&mut self) { REQUESTED.with(|r| *r.borrow_mut() = self.0.take()); }
  }
  let _restore = Restore(REQUESTED.with(|r| r.replace(Some(lookup))));
  let found = f();
  let files = REQUESTED.with(|r| r.borrow_mut().as_mut().and_then(|l| l.passed_over.take()));
  (found, files.unwrap_or_default())
}

/// Note those of `paths`, names the roots refuse, that name a file, when the lookup in progress asks for them
/// ([`passed_over`]). A network name is never looked for ([`refused_exists`]), so it is none.
pub fn pass_over(paths: impl IntoIterator<Item = String>) {
  let asked =
    |r: &RefCell<Option<Lookup>>| r.borrow().as_ref().is_some_and(|l| l.passed_over.is_some());
  let Some(active) = current().filter(|_| REQUESTED.with(asked)) else {
    return;
  };
  let files: Vec<String> = paths
    .into_iter()
    .filter(|path| !active.elsewhere_by_spelling(path) && refused_exists(path))
    .collect();
  REQUESTED.with(|r| {
    if let Some(noted) = r.borrow_mut().as_mut().and_then(|l| l.passed_over.as_mut()) {
      noted.extend(files);
    }
  });
}

/// Run `f`, a test of whether a file exists (`\IfFileExists`, `\openin`, `\pdffilesize`): a name refused on the way
/// is a Warning and the document takes its not-found branch; a refused read stays an Error (DG 2026-11-26). The
/// severity follows the construct, never whether the file exists.
pub fn probing<T>(f: impl FnOnce() -> T) -> T {
  PROBING.with(|depth| depth.set(depth.get() + 1));
  struct Restore;
  impl Drop for Restore {
    fn drop(&mut self) { PROBING.with(|depth| depth.set(depth.get().saturating_sub(1))); }
  }
  let _restore = Restore;
  f()
}

/// `Error:refused_file` for `name`, once per name looked for (a Warning, once, inside [`probing`]): it names a file
/// outside every root. Inside a lookup ([`requested_as`]) the refusal waits for the lookup's outcome and is the
/// lookup's name, whatever variants (`x.tex`, `x`) it tried.
pub fn refuse(name: &str) {
  let Some(active) = current() else {
    return;
  };
  let pending = REQUESTED.with(|r| match r.borrow_mut().as_mut() {
    Some(lookup) => {
      lookup.refused = true;
      true
    },
    None => false,
  });
  if pending {
    return;
  }
  let probe = PROBING.with(Cell::get) > 0;
  if !active
    .refused
    .borrow_mut()
    .insert(format!("{}{name}", if probe { 'P' } else { 'R' }))
  {
    return;
  }
  let roots = "a confined conversion reads only from its source, destination, site and --path directories and the \
               TeX installation";
  if probe {
    crate::common::error::emit_warn(
      "refused_file",
      name,
      &format!("Refused to look for '{name}' (taken as not found): {roots}"),
    );
  } else {
    crate::common::error::emit_error(
      "refused_file",
      name,
      &format!("Refused to read '{name}': {roots}"),
    );
  }
}

/// Whether `path`, a name the roots refuse as the system opens it, names a file: a refusal is an Error (or a test's
/// Warning) only for a file that exists, and a missing one keeps the missing file's outcome. Any letter case counts,
/// for every refused name alike (most lookups fall back to a case-insensitive match, kpathsea's casefold; an absolute
/// name has none, and is refused the same way so that a refusal never depends on the file system's case
/// sensitivity). Only "a file" or "none" is learnt of outside, in the log. A network name outside the roots is always
/// refused, existing or not, and never looked for (`Active::elsewhere_by_spelling`); a device is no file.
pub fn refused_exists(path: &str) -> bool {
  if spelling::is_device_name(path, cfg!(windows)) {
    return false;
  }
  if current().is_some_and(|active| active.elsewhere_by_spelling(path)) {
    return true;
  }
  Path::new(path).is_file() || super::in_another_case(path).is_some()
}

/// Whether `path` lies in a document or operator root but is refused there: it, or a directory on its way, is a link
/// leading out of the root or dangling (the root's own contents, so this tells nothing of what lies outside).
pub fn refused_inside(path: &str) -> bool {
  current().is_some_and(|active| {
    Active::as_opened(path).is_some_and(|(_, squeezed)| {
      active
        .roots
        .iter()
        .any(|root| is_contained(&squeezed, root).is_some())
    }) && !active.allows(path)
  })
}

/// Whether a search directory a document names `dir` (`\graphicspath`, `\input@path`), at `path`, may be searched:
/// when not, one Warning per directory and the caller drops it.
pub fn search_dir_allowed(dir: &str, path: &str) -> bool {
  let Some(active) = current() else {
    return true;
  };
  if active.allows(path) {
    return true;
  }
  if active.dropped_dirs.borrow_mut().insert(dir.to_string()) {
    crate::common::error::emit_warn(
      "refused_file",
      dir,
      &format!(
        "Search directory '{dir}' lies outside the source, destination, site and --path directories and the TeX \
         installation; a confined conversion drops it"
      ),
    );
  }
  false
}

impl Active {
  /// `path` absolute as the system opens it, and that with `.`, `dir/..` and repeated separators squeezed out, each
  /// `..` taken lexically (`.//x` is `./x` there, 1801.09240).
  fn as_opened(path: &str) -> Option<(String, String)> {
    let os_path = Path::new(path);
    let written = if os_path.is_absolute() || os_path.has_root() {
      path.to_string()
    } else if path.starts_with('~') {
      canonical(path)
    } else {
      std::env::current_dir()
        .ok()?
        .join(path)
        .to_string_lossy()
        .into_owned()
    };
    let mut squeezed = std::path::PathBuf::new();
    for part in Path::new(&written).components() {
      match part {
        Component::CurDir => {},
        Component::ParentDir => {
          squeezed.pop();
        },
        part => squeezed.push(part),
      }
    }
    Some((written, canonical(&squeezed.to_string_lossy())))
  }

  fn allows(&self, path: &str) -> bool {
    // Judged by where it lies, not by its spelling: a source's `pics/CAE_>2shapes_test/` is read (2204.02075,
    // 2112.09412). A NUL would cut the name at the system call; a CR or LF is refused with it, one rule with the file
    // finder (OXIDIZED_DESIGN_DIVERGENCES #1193).
    if path.is_empty() || path.contains(['\0', '\r', '\n']) {
      return false;
    }
    if spelling::is_device_name(path, cfg!(windows)) || self.elsewhere_by_spelling(path) {
      return false;
    }
    let Some((written, squeezed)) = Self::as_opened(path) else {
      return false;
    };
    let lexically = self.allows_squeezed(path, &squeezed);
    // The system opens a `..` where the directory before it really leads, every link followed (`texmf/doc/../x` under
    // a linked `doc`): a name with one is judged where it lands, a missing one too (a case-insensitive lookup lists
    // that directory), unless that is where the squeezed name lands.
    if !Path::new(&written)
      .components()
      .any(|part| part == Component::ParentDir)
    {
      return lexically;
    }
    landing(&written).is_some_and(|target| {
      (lexically && landing(&squeezed).is_some_and(|squeezed| squeezed == target)) || {
        let target = target.to_string_lossy();
        !Path::new(target.as_ref())
          .components()
          .any(|part| part == Component::ParentDir)
          && self.allows(&target)
      }
    })
  }

  /// [`Active::allows`] for `squeezed` ([`Active::as_opened`]): lexically under a root, and under a document or
  /// operator root with every link followed.
  fn allows_squeezed(&self, path: &str, squeezed: &str) -> bool {
    // The null device reads as an empty file: packages probe it (`\IfFileExists{/dev/null}`, 2606.05098, 2108.08086).
    if squeezed == "/dev/null" {
      return true;
    }
    if let Some(root) = self
      .roots
      .iter()
      .find(|root| is_contained(squeezed, root).is_some())
    {
      // The document's and operator's trees: lexically, then with every link followed.
      self.resolves_inside(squeezed, root)
    } else {
      self.is_installed(squeezed)
        // (a name relative to the working directory, no root, is never the installation's)
        || is_absolute(path)
          && tex_roots()
            .iter()
            .any(|root| is_contained(squeezed, root).is_some())
    }
  }

  /// Whether `path` is a network or device name (`//host/share/x`) that by its spelling starts at no root and lies in
  /// none (a source, a `--path` or a TeX tree may be on a share): refused before any disk or network access.
  fn elsewhere_by_spelling(&self, path: &str) -> bool {
    let windows = cfg!(windows);
    let at = |root: &String| spelling::starts_at(path, root, windows);
    spelling::is_network_name(path, windows)
      && !(self.roots.iter().any(at)
        || (!windows && spelling::starts_at(path, "/dev/null", windows))
        || self.installed.borrow().iter().any(at)
        || self.installed_in.borrow().iter().any(at)
        || tex_roots().iter().any(at))
  }

  /// Whether `path` is a file kpathsea found, or lies in the directory of one (or below it); not a neighbour whose
  /// only tree is a dropped one.
  fn is_installed(&self, path: &str) -> bool {
    if self.installed.borrow().contains(path) {
      return true;
    }
    let dirs = self.installed_in.borrow();
    Path::new(path)
      .ancestors()
      .skip(1)
      .any(|dir| dirs.contains(dir.to_string_lossy().as_ref()))
      && !(near_home(path) && tex_trees().only_dropped(path))
  }

  /// Whether the innermost root that holds `path`, every link followed, is the document's (its source, destination or
  /// site directory), not the operator's (a `--path` directory, a TeX tree): `--path` may name a folder inside the
  /// source, the source itself, or one above it.
  fn lies_with_document(&self, path: &str) -> bool {
    let path = super::resolved(path);
    let innermost = |dirs: &mut dyn Iterator<Item = &String>| {
      dirs
        .map(|dir| super::resolved(dir.strip_suffix("//").unwrap_or(dir)))
        .filter(|dir| is_contained(&path, dir).is_some())
        .map(|dir| Path::new(&dir).components().count())
        .max()
    };
    let given = &self.given;
    let document = innermost(
      &mut given
        .source
        .iter()
        .chain(&given.also_source)
        .chain(&given.destination)
        .chain(&given.site),
    );
    document.is_some() && document > innermost(&mut given.paths.iter().chain(tex_roots()))
  }

  fn resolves_inside(&self, path: &str, root: &str) -> bool {
    let dir = Path::new(path)
      .parent()
      .map_or_else(|| path.to_string(), |p| p.to_string_lossy().into_owned());
    let key = format!("{dir}\x1f{root}");
    let known = self.resolved.borrow().get(&key).copied();
    let inside = known.unwrap_or_else(|| {
      let inside = is_contained_resolved(path, root).is_some();
      self.resolved.borrow_mut().insert(key, inside);
      inside
    });
    inside && self.file_link_inside(path, root)
  }

  /// Whether `path`, when itself a symbolic link (a `--paranoid-input` folder's `leak.tex -> ../secret.tex`), leads to
  /// an existing file in `root`: a link out to a regular file is refused with an Error, a dangling one keeps the
  /// missing file's outcome ([`refused_exists`]).
  fn file_link_inside(&self, path: &str, root: &str) -> bool {
    // (a directory named with a trailing `/`, `\graphicspath{{gdir/}}`, is the link itself, not what it leads to)
    let path = match path.trim_end_matches(std::path::is_separator) {
      "" => path,
      trimmed => trimmed,
    };
    let is_link = std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink());
    if !is_link {
      return true;
    }
    let key = format!("{path}\x1f{root}");
    if let Some(&known) = self.linked_files.borrow().get(&key) {
      return known;
    }
    let inside = super::canonicalize(path).is_ok_and(|target| {
      is_contained(&target.to_string_lossy(), &super::resolved(root)).is_some()
    });
    self.linked_files.borrow_mut().insert(key, inside);
    inside
  }
}

/// Where the system opens `path`, an absolute name: its deepest existing ancestor with every link followed, the rest
/// joined as written. `None` when nothing on its way exists or a `..` follows a missing directory (no file is opened
/// through one).
fn landing(path: &str) -> Option<std::path::PathBuf> {
  let parts: Vec<Component> = Path::new(path).components().collect();
  (1..=parts.len()).rev().find_map(|depth| {
    let real = super::canonicalize(parts[..depth].iter().collect::<std::path::PathBuf>()).ok()?;
    let rest = &parts[depth..];
    Some(
      (!rest.contains(&Component::ParentDir))
        .then(|| rest.iter().fold(real, |path, part| path.join(part))),
    )
  })?
}

/// The TeX installation's trees: kpathsea's brace-expanded `$TEXMF` (user trees included, as kpathsea gives them) and
/// `OSFONTDIR`, the existing absolute directories among them.
struct TexTrees {
  /// Read-only roots of every confined conversion, matched by spelling, not resolved: a distribution's tree links to
  /// files outside it.
  kept:    Vec<String>,
  /// The file-system root and the trees that hold the user's home directory, no roots: only the files kpathsea finds in
  /// them are read ([`kpse_hit_allowed`]). Each as written and with its links followed.
  dropped: Vec<String>,
}

impl TexTrees {
  /// Whether `path` lies in a dropped tree and in no kept one, as written (`~/texmf` may be a link to a folder beside
  /// it).
  fn only_dropped(&self, path: &str) -> bool {
    let within = |trees: &[String]| trees.iter().any(|tree| is_contained(path, tree).is_some());
    within(&self.dropped) && !within(&self.kept)
  }
}

/// The [`TexTrees::kept`] trees.
fn tex_roots() -> &'static [String] { &tex_trees().kept }

/// [`TexTrees`], asked of `kpsewhich` once per process.
fn tex_trees() -> &'static TexTrees {
  static TREES: OnceLock<TexTrees> = OnceLock::new();
  TREES.get_or_init(|| {
    let mut trees = TexTrees {
      kept:    Vec::new(),
      dropped: Vec::new(),
    };
    let Ok(out) = super::tex_tool_command("kpsewhich")
      .args(["-expand-braces=$TEXMF", "-var-value=OSFONTDIR"])
      .output()
    else {
      return trees;
    };
    let homes = home_directories();
    for entry in String::from_utf8_lossy(&out.stdout).split(['\n', list_separator()]) {
      let entry = entry.trim().trim_start_matches("!!");
      let entry = match entry.trim_end_matches('/') {
        // (the file-system root, a drive)
        root if entry != root && (root.is_empty() || root.ends_with(':')) => &entry[..=root.len()],
        entry => entry,
      };
      if entry.is_empty() || !Path::new(entry).is_absolute() || !Path::new(entry).is_dir() {
        continue;
      }
      let root = canonical(entry);
      let spellings = [root.clone(), super::resolved(&root)];
      if spellings.iter().any(|tree| {
        Path::new(tree).parent().is_none()
          || homes.iter().any(|home| is_contained(home, tree).is_some())
      }) {
        trees.dropped.extend(spellings);
      } else if !trees.kept.contains(&root) {
        trees.kept.push(root);
      }
    }
    trees
  })
}

/// Whether `path`, as written or with its links followed, shares its top directory with the user's home: a tree that
/// holds both holds that too, so elsewhere no `kpsewhich` run (~311M instructions) is spent on the question.
fn near_home(path: &str) -> bool {
  let top = |path: &str| {
    Path::new(path)
      .components()
      .find(|part| matches!(part, Component::Normal(_)))
      .map(|part| part.as_os_str().to_os_string())
  };
  let homes = home_directories();
  [path, &super::resolved(path)]
    .into_iter()
    .any(|path| homes.iter().any(|home| top(home) == top(path)))
}

/// The user's home directory as `HOME` writes it and as the system gives it (with no `HOME` the user database's, on
/// Windows `USERPROFILE`), each also with its links followed.
fn home_directories() -> Vec<String> {
  std::env::var_os("HOME")
    .map(std::path::PathBuf::from)
    .into_iter()
    .chain(std::env::home_dir())
    .filter(|home| !home.as_os_str().is_empty())
    .map(|home| absolute(&home.to_string_lossy()))
    .flat_map(|home| [super::resolved(&home), home])
    .collect()
}

/// Whether `name` is an environment variable that sets a kpathsea search path: every variable of kpathsea's format
/// table (`kpsewhich --help-formats`: the `…INPUTS` and `…FONTS` families, `TEXBIB`, `TEXPICTS`, `TEXPSHEADERS`, …),
/// `TEXMFDOTDIR` and `VARTEXFONTS` (which the format paths expand outside the `$TEXMF` trees), and each of them in
/// kpathsea's per-program form (`TEXINPUTS_latex`, `TEXINPUTS.latex`). `TEXMFCNF`, `OSFONTDIR` and the `TEXMF…` tree
/// variables are the installation's own configuration, trusted as the installation (docs/release/SAFETY.md).
pub fn is_kpse_path_var(name: &str) -> bool {
  const OTHER: &[&str] = &[
    "TEXBIB",
    "TEXPICTS",
    "TEXPKS",
    "TEXMFINI",
    "TEXINDEXSTYLE",
    "INDEXSTYLE",
    "TEXPSHEADERS",
    "PSHEADERS",
    "DVIPSHEADERS",
    "TEXMFSCRIPTS",
    "TEXCONFIG",
    "PDFTEXCONFIG",
    "TEXDOCS",
    "TEXSOURCES",
    "TEXFONTMAPS",
    "FONTCIDMAPS",
    "FONTFEATURES",
    "MFBASES",
    "TEXFORMATS",
    "MPMEMS",
    "MPSUPPORT",
    "MFPOOL",
    "TEXPOOL",
    "MPPOOL",
    "TEXMFDBS",
    "WEB2C",
    "TEXMFDOTDIR",
    "VARTEXFONTS",
  ];
  let base = name.split(['_', '.']).next().unwrap_or(name);
  [name, base]
    .iter()
    .any(|n| n.ends_with("INPUTS") || n.ends_with("FONTS") || OTHER.contains(n))
}

/// Whether the environment overrides a kpathsea search path ([`is_kpse_path_var`]): a hit may then come from a
/// directory outside the installation.
#[cfg_attr(not(feature = "kpathsea"), allow(dead_code))]
fn env_path_overrides() -> bool {
  static OVERRIDES: OnceLock<bool> = OnceLock::new();
  *OVERRIDES.get_or_init(|| {
    std::env::vars_os()
      .any(|(name, value)| !value.is_empty() && is_kpse_path_var(&name.to_string_lossy()))
  })
}

fn list_separator() -> char { if cfg!(windows) { ';' } else { ':' } }

/// The directories of an environment `TEXINPUTS` (kpathsea's `!!` and `//` marks dropped; an empty entry, kpathsea's
/// default path, is the installation's).
fn env_texinputs_dirs() -> Vec<String> {
  let Some(value) = std::env::var_os("TEXINPUTS") else {
    return Vec::new();
  };
  value
    .to_string_lossy()
    .split(list_separator())
    .map(|entry| entry.trim().trim_start_matches("!!").trim_end_matches('/'))
    .filter(|entry| !entry.is_empty() && *entry != ".")
    .map(|entry| absolute(&canonical(entry)))
    .collect()
}
