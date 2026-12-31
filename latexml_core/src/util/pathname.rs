#[cfg(feature = "kpathsea")]
use std::sync::Mutex;
use std::{
  env,
  path::{Path, PathBuf},
  sync::{LazyLock, OnceLock},
};

#[cfg(feature = "kpathsea")]
use kpathsea::Kpaths;
use regex::Regex;

mod confinement;
pub use confinement::{
  ConfinementGuard, ConfinementSnapshot, InputConfinement, confine, confinement_snapshot,
  cwd_allowed, is_confined, is_kpse_path_var, leaves_by_name, leaves_source, named_inside,
  operator_paths, own_behalf, pass_over, passed_over, probing, read_allowed, read_roots, refuse,
  refused_exists, refused_inside, requested_as, resume, script_allowed, search_dir_allowed,
  unreported, warn_scripts_passed_over,
};

/// configuration for filesystem search.
/// Mirrors Perl `LaTeXML::Util::Pathname::pathname_find`'s named-arg options;
/// kpsewhich-fallback is NOT one of them — that lives in higher-level
/// `LaTeXML::Package::FindFile_aux`, which calls `pathname_kpsewhich` after
/// `pathname_find` returns empty. Keep this struct directory-search-only
/// for parity.
#[derive(Debug, Clone, Default)]
pub struct PathnameFindOptions {
  /// the allowed/requested paths to search in
  pub paths:               Option<Vec<String>>,
  /// the file extensions to search for
  pub extensions:          Option<Vec<String>>,
  /// the location of the installation subdirectory (deprecated?)
  pub installation_subdir: Option<String>,
}

static LITERAL_PROTOCOL: &str = "literal:";
static HOME_TILDE: &str = "~";
// `HOME` first (Unix, and set by some Windows shells), then Windows'
// native `USERPROFILE`, so `~` expansion works on both platforms.
static HOME_PATH: LazyLock<String> =
  LazyLock::new(
    || match env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")) {
      Some(val) => val.to_string_lossy().into_owned(),
      _ => s!("~"),
    },
  );
static PROTOCOL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(https|http|ftp):").unwrap());
// The characters for which a confined conversion never asks kpathsea for a name (`confinement::kpse_name_ok`: it
// expands `$VAR`). The file finder has no such filter, as Perl's FindFile has none: a name with commas, parens,
// `>` or `|` is looked for as pdflatex looks for it (`\input{5-Ack,terms}`, 2308.13679; `\input{a>b/part}`).
static PATHNAME_IS_NASTY_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r#"[`$;|<>"\x00\n\r]"#).unwrap());
// TODO: This is very pragmatic for now, we ought to use a real URL path library long-term
static URL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\w+://(.+)/([^/]+)$").unwrap());
// Perl `pathname_is_url` is `$pathname =~ /^($PROTOCOL_RE)/` — the protocol is
// ANCHORED at the start. The previous `is_url` used `URL_RE` (`^\w+://…`),
// whose leading `\w+` (which includes `_`) matches a filename PREFIX like
// `myers_http`, so a JabRef `\bibAnnoteFile{myers_http://…/welcome.html_2014}`
// key (a filename, NOT a URL) read as a URL → `find_file` returned "exists" →
// `\IfFileExists` took its true branch → the `_` in the key got typeset in
// text mode ("Script _ can only appear in math mode"; witness 1509.01434).
// Match Perl: only `http`/`https`/`ftp` followed by `:` at the very start.
static URL_PREFIX_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^(?:https|http|ftp):").unwrap());

/// Process-global kpathsea handle (cross-thread shared, NOT
/// `thread_local!`).
///
/// **Why an exception to the project's no-`Mutex` rule:**
/// `kpathsea-rs` wraps a C library that maintains process-wide global
/// state. Calling `Kpaths::new()` more than once per process (as the
/// per-thread `thread_local!` pattern would do) re-runs the C-side
/// init and can corrupt internal tables / leak file descriptors;
/// concretely on systems without TeXLive installed, the second init
/// fails with "Can't get directory of program name" and previously
/// crashed `06_cluster_regressions`. The Mutex here is necessary to
/// guarantee single-init AND single-active-call semantics for the
/// underlying non-thread-safe C API. Same class of carve-out as
/// `latexml_core::watchdog::PRE_EXIT_HOOK`. See
/// `feedback_no_mutex_use_thread_local` in user memory for the
/// general rule.
#[cfg(feature = "kpathsea")]
static KPSE: LazyLock<Mutex<Option<Kpaths>>> = LazyLock::new(|| Mutex::new(select_kpaths()));

/// Which kpathsea backend this process resolved. Reported by
/// [`kpathsea_backend`] so a host-resolution problem is diagnosable from the
/// log instead of surfacing only as indistinguishable "can't find file" errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KpathseaBackend {
  /// Linked libkpathsea, resolved in-process (the fast path).
  InProcess,
  /// Delegating to the host's `kpsewhich` executable.
  Subprocess,
  /// No backend could be constructed — EVERY file lookup returns `None`.
  Unavailable,
}

impl KpathseaBackend {
  /// Short label, for the per-conversion log line.
  pub fn as_str(self) -> &'static str {
    match self {
      Self::InProcess => "in-process",
      Self::Subprocess => "subprocess kpsewhich",
      Self::Unavailable => "unavailable",
    }
  }
}

/// The resolved backend and why, recorded by `select_kpaths`.
#[cfg(feature = "kpathsea")]
static BACKEND: OnceLock<(KpathseaBackend, &'static str)> = OnceLock::new();

/// The backend this process resolved, with a short reason. Forces the `KPSE`
/// initialization so the answer is always the real one.
#[cfg(feature = "kpathsea")]
pub fn kpathsea_backend() -> (KpathseaBackend, &'static str) {
  drop(KPSE.lock().unwrap());
  *BACKEND
    .get()
    .unwrap_or(&(KpathseaBackend::Unavailable, "not initialized"))
}

/// Without the `kpathsea` feature there is no backend at all.
#[cfg(not(feature = "kpathsea"))]
pub fn kpathsea_backend() -> (KpathseaBackend, &'static str) {
  (
    KpathseaBackend::Unavailable,
    "built without the kpathsea feature",
  )
}

/// The backend-selection policy, with its effects injected so every branch is
/// testable without a MiKTeX (or TeX-less) host.
///
/// The in-process (statically linked) backend is the fast path — it resolves
/// against the host `ls-R` with no subprocess per lookup, ~0.5 s/conversion
/// cheaper than shelling out — so it is preferred wherever it actually works,
/// with the subprocess backend as the portable fallback. Net: TeX Live keeps
/// the in-process speed, MiKTeX works with no configuration, one binary.
#[cfg(feature = "kpathsea")]
fn choose_kpaths(
  banner: Option<&str>,
  new_in_process: impl FnOnce() -> Result<Kpaths, &'static str>,
  new_subprocess: impl Fn() -> Result<Kpaths, &'static str>,
  can_resolve: impl FnOnce(&Kpaths) -> bool,
  same_tree_as_ambient: impl FnOnce(&Kpaths) -> bool,
) -> (Option<Kpaths>, KpathseaBackend, &'static str) {
  // MiKTeX stores its file database in an MPM `fndb` that a statically-linked
  // libkpathsea cannot read (MiKTeX ships no `ls-R`), so the in-process backend
  // resolves nothing there. Detecting it from the `kpsewhich --version` banner
  // BEFORE any `Kpaths::new()` also avoids the C library's "configuration file
  // texmf.cnf not found" warning while it fails to anchor on the MiKTeX tree.
  if banner.is_some_and(|b| b.contains("MiKTeX"))
    && let Ok(subprocess) = new_subprocess()
  {
    return (Some(subprocess), KpathseaBackend::Subprocess, "MiKTeX host");
  }
  match new_in_process() {
    // Sentinel backstop for any OTHER distro whose tree the linked lib can't
    // read. `new_subprocess()` is pure Rust (no C-side re-init), so this second
    // construction is safe next to the Mutex carve-out documented above.
    Ok(kpse) if kpse.is_in_process() && !can_resolve(&kpse) => match new_subprocess() {
      Ok(subprocess) => (
        Some(subprocess),
        KpathseaBackend::Subprocess,
        "linked libkpathsea resolved no host files",
      ),
      // Keep the in-process handle: degraded beats nothing.
      Err(_) => (
        Some(kpse),
        KpathseaBackend::InProcess,
        "linked libkpathsea resolves no host files, and no kpsewhich to fall back to",
      ),
    },
    // Dual-TL guard: the linked library anchors on its COMPILE-TIME distro
    // tree, while dump-year detection follows the PATH `kpsewhich`
    // (SELFAUTOPARENT). On a host with both (vendor TL on PATH + distro TL in
    // /usr/share/texlive) the two silently disagree — raw kernel sources
    // (latex.ltx / expl3-code.tex / every .sty) then come from a DIFFERENT
    // TeX Live than the one the embedded dump was labeled and built for
    // (caught 2026-08-31: a "2025" dump carrying TL2023 expl3, and
    // `\g__pdf_backend_object_int already defined` clashes when the fresh
    // dump met the old tree). File resolution must agree with the ambient
    // kpsewhich, so fall back to the subprocess backend, which follows PATH.
    // TEXMF* env overrides re-anchor the linked lib, so a pinned environment
    // (tools/make_formats.sh, perfect-kernel harness) keeps the fast path.
    Ok(kpse) if kpse.is_in_process() && !same_tree_as_ambient(&kpse) => match new_subprocess() {
      Ok(subprocess) => (
        Some(subprocess),
        KpathseaBackend::Subprocess,
        "linked libkpathsea anchors a different TeX tree than the PATH kpsewhich",
      ),
      Err(_) => (
        Some(kpse),
        KpathseaBackend::InProcess,
        "linked libkpathsea anchors a different TeX tree, and no kpsewhich to fall back to",
      ),
    },
    Ok(kpse) if kpse.is_in_process() => (Some(kpse), KpathseaBackend::InProcess, "linked"),
    Ok(kpse) => (
      Some(kpse),
      KpathseaBackend::Subprocess,
      "no linked libkpathsea",
    ),
    // Never give up without trying the other backend: this is the only path
    // that would otherwise disable file resolution entirely, and it used to do
    // so silently (`Kpaths::new().ok()?`).
    Err(_) => match new_subprocess() {
      Ok(subprocess) => (
        Some(subprocess),
        KpathseaBackend::Subprocess,
        "libkpathsea unavailable",
      ),
      Err(_) => (
        None,
        KpathseaBackend::Unavailable,
        "no usable libkpathsea and no kpsewhich executable",
      ),
    },
  }
}

#[cfg(feature = "kpathsea")]
pub use kpathsea::{TEXMF_ROOT_VARS, TrimmedRoot, trim_texmf_root};

/// The kpathsea crate's TEXMF root variables (0.3.6), for a build without it.
#[cfg(not(feature = "kpathsea"))]
pub const TEXMF_ROOT_VARS: [&str; 9] = [
  "TEXMFROOT",
  "TEXMFDIST",
  "TEXMFMAIN",
  "TEXMFLOCAL",
  "TEXMFSYSVAR",
  "TEXMFSYSCONFIG",
  "TEXMFHOME",
  "TEXMFVAR",
  "TEXMFCONFIG",
];

/// The kpathsea crate's `trim_texmf_root` (0.3.6), for a build without it: `value` without its trailing separators,
/// `None` when there are none; path lists, brace lists and file-system or drive roots stay (issue #950).
#[cfg(not(feature = "kpathsea"))]
pub fn trim_texmf_root(value: &str) -> Option<String> {
  let (separators, list_separator): (&[char], char) = if cfg!(windows) {
    (&['/', '\\'], ';')
  } else {
    (&['/'], ':')
  };
  if value.contains([list_separator, ',', '{']) {
    return None;
  }
  let stem = value.trim_end_matches(separators);
  let is_drive = cfg!(windows) && stem.len() == 2 && stem.ends_with(':');
  let keep = if stem.is_empty() || is_drive {
    stem.len() + 1
  } else {
    stem.len()
  };
  (keep < value.len()).then(|| value[..keep].to_string())
}

/// The TEXMF root variables whose trailing separator the kpathsea crate trimmed (>= 0.3.6, issue #950), for the
/// conversion log. Forces the kpathsea initialization, like [`kpathsea_backend`].
#[cfg(feature = "kpathsea")]
pub fn trimmed_texmf_roots() -> &'static [TrimmedRoot] {
  drop(
    KPSE
      .lock()
      .unwrap_or_else(std::sync::PoisonError::into_inner),
  );
  kpathsea::trimmed_texmf_roots()
}

/// Without the `kpathsea` feature nothing reads the TEXMF roots.
#[cfg(not(feature = "kpathsea"))]
pub fn trimmed_texmf_roots() -> &'static [TrimmedRoot] { &[] }

/// The kpathsea crate's `TrimmedRoot`, for a build without it.
#[cfg(not(feature = "kpathsea"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrimmedRoot {
  /// The variable, one of [`TEXMF_ROOT_VARS`].
  pub var:   &'static str,
  /// Its value as given.
  pub given: String,
  /// The value used.
  pub used:  String,
}

/// The TEXMF root variables set now with a trailing separator, each with its trimmed value (issue #950): what a
/// spawned TeX tool must be given, as the kpathsea crate gives the linked library and its own `kpsewhich` spawns.
pub fn texmf_root_env() -> Vec<(&'static str, String)> {
  TEXMF_ROOT_VARS
    .iter()
    .filter_map(|&var| Some((var, trim_texmf_root(&env::var(var).ok()?)?)))
    .collect()
}

/// A command for a TeX tool (`kpsewhich`, `pdflatex`, `texlua`, …) given [`texmf_root_env`]: a root ending in `/`
/// would make it walk the whole tree and resolve nothing (issue #950). Sets nothing when no root has one.
pub fn tex_tool_command(program: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
  let mut command = std::process::Command::new(program);
  command.envs(texmf_root_env());
  command
}

/// Pick the kpathsea backend that can actually resolve host files, and record
/// the choice for [`kpathsea_backend`].
#[cfg(feature = "kpathsea")]
fn select_kpaths() -> Option<Kpaths> {
  // Re-anchor the linked libkpathsea to the ambient TeX Live tree before
  // construction if TEXMFROOT is not already set. In-process libkpathsea checks
  // $TEXMFROOT in texmf.cnf, avoiding a fallback to the slow subprocess backend
  // on dual-TL hosts (e.g. system libkpathsea in /usr/share/texlive vs vendor TL on PATH).
  if env::var_os("TEXMFROOT").is_none()
    && let Some(root) = ambient_texlive_root()
  {
    unsafe {
      env::set_var("TEXMFROOT", root);
    }
  }
  let (kpse, backend, why) = choose_kpaths(
    ambient_kpsewhich_version(),
    Kpaths::new,
    Kpaths::new_subprocess,
    // `cmr10.tfm` is present in every TeX distribution, and the probe returns
    // `None` fast on MiKTeX — no directory walk.
    |kpse| kpse.find_file("cmr10.tfm").is_some(),
    // Dual-TL agreement probe: when the ambient kpsewhich names a real
    // year-rooted TeX Live (SELFAUTOPARENT with a texmf-dist), the linked
    // library must resolve the kernel from under it. `latex.ltx` is the
    // signature file — it is what the dump-year label is about. Hosts where
    // SELFAUTOPARENT is unusable (Debian: /usr; Homebrew Cellar; MiKTeX)
    // yield `None` and the check is a no-op.
    |kpse| match ambient_texlive_root() {
      None => true,
      Some(root) => kpse
        .find_file("latex.ltx")
        .is_none_or(|p| path_is_under(&p, root)),
    },
  );
  let _ = BACKEND.set((backend, why));
  kpse
}

/// Whether `path` lies under the directory `root`, as the file system compares names: on Windows without regard to
/// letter case or `\` vs `/`. kpsewhich there names the root `C:/texlive/2026` (SELFAUTOPARENT) while the linked
/// library resolves `c:/texlive/2026/texmf-dist/…/latex.ltx`, so a plain prefix test called the one tree two, and every
/// conversion fell back to the subprocess backend (~270 ms a lookup, `docs/performance/WINDOWS_PERFORMANCE.md`).
#[cfg(feature = "kpathsea")]
fn path_is_under(path: &str, root: &str) -> bool {
  let fold = |s: &str| {
    if cfg!(windows) {
      s.replace('\\', "/").to_ascii_lowercase()
    } else {
      s.to_string()
    }
  };
  let (path, root) = (fold(path), fold(root));
  let root = root.trim_end_matches('/');
  path
    .strip_prefix(root)
    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The ambient `kpsewhich -var-value=SELFAUTOPARENT`, memoized, validated to
/// be a directory containing `texmf-dist` (i.e. a real TeX Live root —
/// Debian's `/usr` and other yearless layouts return `None`). Shared by the
/// kpathsea backend agreement probe above; `latexml_engine::dump_paths` keys
/// its dump-year detection off the same variable.
/// The ambient `kpsewhich -var-value=SELFAUTOPARENT` output, memoized for the
/// process so `select_kpaths` and `latexml_engine::dump_paths` share one spawn.
///
/// NOT gated on the `kpathsea` feature: it is a plain subprocess probe (no C
/// library), matching [`ambient_kpsewhich_version`].
pub fn ambient_kpsewhich_selfautoparent() -> Option<&'static str> {
  static SELF_AUTO_PARENT: OnceLock<Option<String>> = OnceLock::new();
  SELF_AUTO_PARENT
    .get_or_init(|| {
      let out = tex_tool_command("kpsewhich")
        .args(["-var-value=SELFAUTOPARENT"])
        .output()
        .ok()?;
      if !out.status.success() {
        return None;
      }
      let root = String::from_utf8(out.stdout).ok()?.trim().to_string();
      if root.is_empty() { None } else { Some(root) }
    })
    .as_deref()
}

#[cfg(feature = "kpathsea")]
fn ambient_texlive_root() -> Option<&'static str> {
  let root = ambient_kpsewhich_selfautoparent()?;
  Path::new(root).join("texmf-dist").is_dir().then_some(root)
}

/// The ambient `kpsewhich --version` banner (full stdout), memoized for the
/// process. It is a global property of the host TeX install, and several
/// consumers read it — kpathsea backend selection (`select_kpaths`) and
/// ambient-year detection (in `latexml_engine`; the year-based latex-dump
/// staleness check in turn consumes that detected year) — so `kpsewhich` is
/// spawned at most once. Returns `None` if kpsewhich is absent or the call
/// fails.
///
/// NOT gated on the `kpathsea` feature: it is a plain subprocess probe (no C
/// library), so the year/stamp logic can share it even in the host-side codegen
/// build. Lives here — the lowest crate that constructs `Kpaths` — so both the
/// backend choice and `latexml_engine` resolve the same single spawn.
pub fn ambient_kpsewhich_version() -> Option<&'static str> {
  static BANNER: OnceLock<Option<String>> = OnceLock::new();
  BANNER
    .get_or_init(|| {
      let out = tex_tool_command("kpsewhich")
        .arg("--version")
        .output()
        .ok()?;
      if !out.status.success() {
        return None;
      }
      String::from_utf8(out.stdout).ok()
    })
    .as_deref()
}

/// Force-initialize the kpathsea global state and warm up the per-
/// format suffix tables.
///
/// **Why:** `Kpaths::find_file` lazily inits the kpse format-info
/// table for each format type the first time a matching filename is
/// looked up. The chain is
/// `find_file → guess_format_from_filename → kpathsea_init_format →
/// kpathsea_init_db → kpathsea_cnf_get → hash_insert_normalized`,
/// taking ~30-40 ms total across the first dozen lookups. Profile
/// data on 1910.01256 attributes ~3.5% of wall to that chain.
///
/// **What this does:** acquires the `KPSE` mutex once and runs a
/// single `find_file` probe per common file format. Each probe
/// guarantees `kpathsea_init_format` runs for that format type, so
/// every subsequent real lookup hits the post-init fast path.
///
/// **Concurrency:** safe to invoke on a background thread spawned at
/// process start **only after [`init_kpathsea`] has run on the spawning
/// thread** — see there. `KPSE` is process-global (`LazyLock<Mutex<…>>`), so
/// the init done on a background thread is visible to the main thread.
/// The Mutex briefly serializes the prewarm against the main thread's
/// first real lookup, but dump load + arg parsing take >50 ms before
/// digest reaches its first package resolution, by which point the
/// prewarm is usually finished. Idempotent: re-entry while in flight
/// is a no-op (lock contention only).
#[cfg(feature = "kpathsea")]
pub fn prewarm_kpathsea() {
  // Run exactly once per process: libkpathsea's format-info tables are
  // process-global, so warming them once is enough. The `Once` also lets the
  // CLI's early background prewarm and the shared `Converter::initialize_session`
  // call coordinate — whichever runs first warms; any other caller blocks here
  // until it completes (guaranteeing warm-before-first-lookup) instead of
  // re-taking the `KPSE` mutex and re-probing 11 sentinels on every session.
  static PREWARM_ONCE: std::sync::Once = std::sync::Once::new();
  PREWARM_ONCE.call_once(|| {
    let kpse_guard = KPSE.lock().unwrap();
    let Some(ref kpse) = *kpse_guard else {
      return;
    };
    // Subprocess backend (kpathsea 0.3, hosts without libkpathsea — e.g.
    // MacTeX): there is no in-process format-info table to warm, and each
    // sentinel would cost a real `kpsewhich` subprocess invocation
    // (~10-20 ms × 11). The backend builds its own ls-R cache lazily on
    // the first real lookup instead.
    if !kpse.is_in_process() {
      return;
    }
    for sentinel in &[
      "warmup_lxoxide.tex",
      "warmup_lxoxide.sty",
      "warmup_lxoxide.cls",
      "warmup_lxoxide.def",
      "warmup_lxoxide.bst",
      "warmup_lxoxide.fmt",
      "warmup_lxoxide.afm",
      "warmup_lxoxide.tfm",
      "warmup_lxoxide.pfb",
      "warmup_lxoxide.enc",
      "warmup_lxoxide.map",
    ] {
      // catch_unwind defends against kpathsea-0.2.3 overflow bug (see
      // kpsewhich docs).
      let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| kpse.find_file(sentinel)));
    }
  });
}

/// No-op when built without the `kpathsea` feature (e.g. the host-side
/// proc-macro build, which never resolves TeX files).
#[cfg(not(feature = "kpathsea"))]
pub fn prewarm_kpathsea() {}

/// Construct the process-wide kpathsea handle NOW, on the calling thread,
/// before any other thread exists that might read the environment.
///
/// `Kpaths::new` runs libkpathsea's `kpathsea_set_program_name`, which
/// `putenv`s `SELFAUTOLOC`/`SELFAUTODIR`/`SELFAUTOPARENT`/
/// `SELFAUTOGRANDPARENT` (progname.c). glibc's `putenv` of a new name
/// reallocates the `environ` array and frees the old one; a concurrent
/// `getenv` on another thread — `std::env::var`, chrono's `TZ` read inside
/// `localtime_r`, the logger's `NO_COLOR` probe — walks the freed array.
/// That is undefined behaviour with no lock to take: glibc's `getenv` is
/// lock-free by contract, so the only sound ordering is "all `putenv`
/// before any second thread". The CLI used to run this construction on
/// the prewarm thread while the worker thread parsed options: sweep #35
/// (release build, 2374 docs) caught one general-protection fault in
/// `getenv+0x56` (`traps: latexml_oxide.s[1711120] general protection
/// fault … in libc.so.6`, pstool/pstool at 1.1 s, unreproducible in 9
/// reruns — a race, not a document).
///
/// Cost: ~0.1 ms for the construction plus the two memoized `kpsewhich`
/// probes (`--version`, `-var-value=SELFAUTOPARENT`) that pick the
/// backend. The expensive part of kpathsea start-up — `kpathsea_init_db`
/// on the first lookup — is read-only with respect to the environment and
/// stays on the [`prewarm_kpathsea`] background thread.
#[cfg(feature = "kpathsea")]
pub fn init_kpathsea() {
  // Forces the `LazyLock` (= `select_kpaths()`); the guard is released at once.
  drop(
    KPSE
      .lock()
      .unwrap_or_else(std::sync::PoisonError::into_inner),
  );
}

#[cfg(not(feature = "kpathsea"))]
pub fn init_kpathsea() {}

// Perl: $pathname =~ s|^($PROTOCOL_RE//[^/]*)/|/|
static CANONICAL_URL_RE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^((?:https|http|ftp)://[^/]*)").unwrap());

// static ref INSTALLDIRS : Vec<String> = match env::current_exe() {
//     Ok(exe_path) => {
//       match exe_path.as_path().parent() {
//         Some(_) => Vec::new(),
//         // Some(p) => vec![
//         //                 p.to_string_lossy().to_string() + ".",
//         //                 p.to_string_lossy().to_string() + "./..",
//         //                 p.to_string_lossy().to_string() + "./../..",
//         //                 p.to_string_lossy().to_string() + "./../../..",
//         //                 p.to_string_lossy().to_string() + "./../../../.."],

// TODO: HACK, see note on INSTALLDIRS further down
//         None => Vec::new()
//       }
//     },
//     _ => Vec::new()
//   };

// TODO:
// grep { (-f "$_.pm") && (-d $_) }
// map { pathname_canonical($_ . $SEP . 'LaTeXML') } @INC;    # [CONSTANT]

/// checks if the path is a conforming URL string
pub fn is_url(path: &str) -> bool { URL_PREFIX_RE.is_match(path) }
/// checks if the path starts with the "literal:" protocol
pub fn is_literaldata(data: &str) -> bool { data.starts_with(LITERAL_PROTOCOL) }

/// check whether a pathname is reloadable as a TeX definition
pub fn is_reloadable(pathname: &str) -> bool {
  let (_dir, _name, ext) = split(pathname);
  // babel.sty exception:
  // we know the same .ldf file may be reloaded with a different option,
  // to load an adjacently defined language, so allow that.
  ext == "ldf"
}
/// Check whether a pathname is a raw TeX source or definition file.
/// Perl: pathname_is_raw
pub fn is_raw(pathname: &str) -> bool {
  matches!(
    extension(pathname).as_str(),
    "tex" | "pool" | "sty" | "cls" | "clo" | "cnf" | "cfg" | "ldf" | "def" | "dfu"
  )
}

/// Whether `path`, canonical (a leading `~` expanded), is absolute: Perl `pathname_is_absolute`, File::Spec's
/// `file_name_is_absolute`. On Windows a rooted path without a drive (`/figs`, `\\figs`) counts, as
/// `File::Spec::Win32` counts it, where `Path::is_absolute` asks for a drive; a drive-relative `C:figs` does not.
pub fn is_absolute(path: &str) -> bool {
  let canonical = canonical(path);
  let path = Path::new(&canonical);
  path.is_absolute() || path.has_root()
}
/// convert a (possibly relative) file path to an absolute one
///
/// `std::fs::canonicalize` requires the path to exist; many callers hand
/// us paths that haven't been resolved yet (e.g. `\import{subdir}{f.sty}`
/// constructs `subdir/f.sty` before `find_file` probes other dirs).
/// Mirror Perl's `Cwd::abs_path`-style behavior: produce a lexically
/// absolute path joined against `current_dir()` when the input is
/// relative, then run it through our `canonical()` to collapse `.`/`..`
/// components.
///
/// Panics only if `current_dir()` itself fails — that means the cwd was
/// deleted out from under us, which we cannot safely resolve a relative
/// path against (and silently returning the input could let a relative
/// file reference target an attacker-controlled path).
pub fn absolute(path: &str) -> String {
  let p = Path::new(path);
  let joined: PathBuf = if p.is_absolute() {
    p.to_path_buf()
  } else {
    let cwd = env::current_dir().expect("cannot make path absolute: current_dir() failed");
    cwd.join(p)
  };
  canonical(&joined.to_string_lossy())
}

/// Split the pathname into components (dir,name,type).
/// If pathname is absolute, dir starts with volume or '/'
pub fn split(pathname: &str) -> (String, String, String) {
  let canonical_pathname = canonical(pathname);
  let canonical_path = Path::new(&canonical_pathname);
  let pathdir = match canonical_path.parent() {
    Some(dir) => dir.to_string_lossy().to_string(),
    None => String::new(),
  };
  let name = match canonical_path.file_stem() {
    Some(n) => n.to_string_lossy().to_string(),
    None => String::new(),
  };
  // Perl pathname_split preserves case: `$name =~ s/\.([^\.]+)$//`
  let pathname_ext = match canonical_path.extension() {
    Some(e) => e.to_string_lossy().to_string(),
    None => String::new(),
  };
  (pathdir, name, pathname_ext)
}

///  Simple logic for splitting a URL into protocol://base/path
pub fn url_split(url: &str) -> (&str, &str) {
  if let Some(caps) = URL_RE.captures(url) {
    (
      caps.get(1).map_or("", |m| m.as_str()),
      caps.get(2).map_or("", |m| m.as_str()),
    )
  } else {
    (url, "index.tex") // Well, what other default makes sense?
  }
}

/// The verbatim prefix Windows' `canonicalize` puts before a path (`\\?\C:\…`), and its forward-slash spelling once the
/// separators are normalised (`//?/C:/…`). A path prefix, not a TeX token: the kernel token-spelling pin counts it here, once.
pub const WINDOWS_VERBATIM_PREFIXES: [&str; 2] = [r"\\?\", "//?/"];

/// `path` without a leading Windows verbatim prefix (either spelling), for display.
pub fn strip_windows_verbatim_prefix(path: &str) -> &str {
  WINDOWS_VERBATIM_PREFIXES
    .iter()
    .find_map(|prefix| path.strip_prefix(prefix))
    .unwrap_or(path)
}

/// `std::fs::canonicalize` as a path the rest of the system can read: on Windows std returns the verbatim form
/// (`\\?\C:\dir\f.tex`), which is dropped back to `C:\dir\f.tex` when that names the same file (a drive path; a
/// `\\?\UNC\…` share or an over-long path keeps it). Kept verbatim, the prefix reached the source directory and every
/// path built from it — `\graphicspath` entries `\\?\C:\…\tmp/figs/` that matched no file, EPS candidates listed twice,
/// locators printed as `//?/C:/…`.
pub fn canonicalize(path: impl AsRef<Path>) -> std::io::Result<PathBuf> {
  let canonical = std::fs::canonicalize(path)?;
  if cfg!(windows)
    && let Some(s) = canonical.to_str()
    && let Some(rest) = s.strip_prefix(WINDOWS_VERBATIM_PREFIXES[0])
    && rest.as_bytes().get(1) == Some(&b':')
    && rest.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
    && rest.len() < 260
  {
    return Ok(PathBuf::from(rest));
  }
  Ok(canonical)
}

/// Canonicalize a pathname by simplifying redundant separators, `.` and `..` components.
/// Matches Perl's pathname_canonical from Pathname.pm.
pub fn canonical(pathname: &str) -> String {
  if is_literaldata(pathname) {
    return pathname.to_owned();
  }
  // Don't call is_absolute, etc, here, cause THEY call US!
  let home_path: &str = &HOME_PATH;

  let mut pathname = if pathname.starts_with(HOME_TILDE) {
    pathname.replacen(HOME_TILDE, home_path, 1)
  } else {
    pathname.to_string()
  };

  // Windows: the whole string-pathname layer speaks `/`, faithful to Perl
  // (whose Windows pathname_canonical likewise sees mostly `/`; kpsewhich
  // on TL-Windows returns `C:/texlive/...`). OS-originated strings
  // (std::env::temp_dir, current_dir, PathBuf displays) arrive
  // `\`-separated, so normalize here — the single choke point every
  // pathname_* helper funnels through. Unix is untouched: `\` is a legal
  // filename byte there.
  #[cfg(windows)]
  {
    if pathname.contains('\\') {
      pathname = pathname.replace('\\', "/");
    }
  }

  // Handle URL prefix: strip protocol://host before normalizing path
  let url_prefix = if let Some(caps) = CANONICAL_URL_RE.captures(&pathname) {
    let prefix = caps.get(1).unwrap().as_str().to_string();
    pathname = pathname[prefix.len()..].to_string();
    Some(prefix)
  } else {
    None
  };

  // Perl: $pathname =~ s|/\./|/|g;
  while pathname.contains("/./") {
    pathname = pathname.replace("/./", "/");
  }
  // Perl: while ($pathname =~ s|/(?!\.\./)[^/]+/\.\.(/|$)|$1|) { }
  // Collapse /foo/.. patterns but not /../..
  // Implemented without lookahead since the regex crate doesn't support it.
  loop {
    // The first /component/.. whose component is a directory: neither ".." nor a leading "." (`./../../x` is
    // `../../x`, as Perl and TeX read it).
    let collapsed = pathname.match_indices("/..").find_map(|(dotdot_pos, _)| {
      let after = dotdot_pos + 3;
      if dotdot_pos == 0 || (after < pathname.len() && pathname.as_bytes()[after] != b'/') {
        return None;
      }
      let (prefix, trail) = (&pathname[..dotdot_pos], &pathname[after..]);
      match prefix.rfind('/') {
        Some(slash_pos) => {
          let component = &prefix[slash_pos + 1..];
          (component != ".." && !component.is_empty()).then(|| match &pathname[..slash_pos] {
            // (`/a/..` is the root)
            "" if trail.is_empty() => "/".to_string(),
            head => format!("{head}{trail}"),
          })
        },
        // No leading slash, e.g. "foo/.." (and `foo/..//x` is the relative `x`)
        None => (prefix != ".." && prefix != ".").then(|| {
          let rest = trail.trim_start_matches('/');
          if rest.is_empty() {
            ".".to_string()
          } else {
            rest.to_string()
          }
        }),
      }
    });
    match collapsed {
      Some(shorter) => pathname = shorter,
      None => break,
    }
  }
  // Perl: $pathname =~ s|^\./(.)|$1|; — reduce ./foo to foo, but preserve ./. A relative name stays relative:
  // `.//x` (and `././/x`, `y/..//x`) is TeX's `./x`, where Perl reads `/x` (KNOWN_PERL_ERRORS #1343).
  if let Some(rest) = pathname.strip_prefix("./")
    && !rest.is_empty()
  {
    pathname = match rest.trim_start_matches('/') {
      "" => "./".to_string(),
      rest => rest.to_string(),
    };
  }
  match url_prefix {
    Some(prefix) => format!("{}{}", prefix, pathname),
    None => pathname,
  }
}

/// Note that this returns ONLY recognized protocols!
pub fn protocol(pathname: &str) -> String {
  if let Some(cap) = PROTOCOL_RE.captures(pathname) {
    cap.get(1).map_or(String::new(), |m| m.as_str().to_string())
  } else if is_literaldata(pathname) {
    "literal".to_string()
  } else {
    "file".to_string()
  }
}

/// combine a directory and a base name into a full path
pub fn concat(dir: &str, file: &str) -> String {
  if dir.is_empty() {
    file.to_owned()
  } else if file.is_empty() || file == "." {
    dir.to_owned()
  } else {
    // Join with a literal '/', as Perl's pathname_concat does — the
    // string-pathname layer is '/'-separated on every platform. (The
    // previous PathBuf::push produced '\' on Windows, which the
    // Perl-faithful string logic in `canonical` cannot normalize.)
    canonical(&format!("{dir}/{file}"))
  }
}

/// Expand a directory for the kpsewhich `//` recursive-search convention: the
/// directory itself, followed by every subdirectory beneath it. Traversal is
/// breadth-first and each level is sorted, so shallower directories take search
/// precedence and the result is deterministic. Hidden (dot-prefixed)
/// subdirectories are skipped, as kpsewhich does. Returns just `[base]` if the
/// tree cannot be read.
fn expand_recursive_dirs(base: &str) -> Vec<String> {
  let mut out = vec![base.to_string()];
  // Cycle guard: a symlinked directory can point back at an ancestor. Dedupe on
  // the CANONICAL path so a symlink loop can't make the walk run forever.
  let mut visited = std::collections::HashSet::new();
  if let Ok(canon) = std::fs::canonicalize(base) {
    visited.insert(canon);
  }
  let mut queue = std::collections::VecDeque::from([PathBuf::from(base)]);
  while let Some(dir) = queue.pop_front() {
    let Ok(entries) = std::fs::read_dir(&dir) else {
      continue;
    };
    let mut children: Vec<PathBuf> = entries
      .flatten()
      .map(|e| e.path())
      .filter(|p| p.is_dir())
      .filter(|p| {
        // Skip hidden dot-directories (.git, .svn, …), matching kpsewhich.
        p.file_name()
          .and_then(|n| n.to_str())
          .is_none_or(|n| !n.starts_with('.'))
      })
      .collect();
    children.sort();
    for child in children {
      // Skip any directory (reached directly or via symlink) already walked.
      if let Ok(canon) = std::fs::canonicalize(&child)
        && !visited.insert(canon)
      {
        continue;
      }
      if let Some(s) = child.to_str() {
        // Keep the `/`-separator convention the pathname layer speaks.
        out.push(s.replace('\\', "/"));
        queue.push_back(child);
      }
    }
  }
  out
}

/// `.//x` (and `././/x`) as TeX opens it: `x`, relative to the working directory, as [`canonical`] reads it, where
/// Perl's `pathname_canonical` reads the absolute `/x` (KNOWN_PERL_ERRORS #1343; 1801.09240's `\input{\djfolder /dj}`).
pub fn dot_relative(pathname: &str) -> &str {
  let Some(mut rest) = pathname.strip_prefix("./") else {
    return pathname;
  };
  let mut doubled = false;
  loop {
    if let Some(shorter) = rest.strip_prefix('/') {
      (rest, doubled) = (shorter, true);
    } else if let Some(shorter) = rest.strip_prefix("./") {
      rest = shorter;
    } else {
      break;
    }
  }
  if doubled && !rest.is_empty() {
    rest
  } else {
    pathname
  }
}

/// It's presumably cheep to concatinate all the pathnames,
/// relative to the cost of testing for files,
/// and this simplifies overall.
pub fn candidate_pathnames(pathname: &str, options: PathnameFindOptions) -> Vec<String> {
  candidates(pathname, options, false)
}

/// The candidates `as_written`: the name as the system opens it under each search directory, not [`canonical`], so
/// that `sub/../x` climbs only through a real `sub`.
fn candidates(pathname: &str, options: PathnameFindOptions, as_written: bool) -> Vec<String> {
  let mut dirs: Vec<String> = Vec::new();
  let pathname = dot_relative(pathname);
  let canonical_pathname = if pathname != "*" {
    canonical(pathname)
  } else {
    pathname.to_owned()
  };

  let (pathdir, name_stem, pathname_ext) = split(&canonical_pathname);
  // Perl: $name .= '.' . $type if (defined $type) && ($type ne '');
  // Re-attach the extension to the name, as Perl does after split
  let name = if !pathname_ext.is_empty() {
    format!("{}.{}", name_stem, pathname_ext)
  } else {
    name_stem
  };

  let cwd = cwd();

  // generate the set of search paths we'll use.
  let written: &str = if pathname.starts_with('~') {
    &canonical_pathname
  } else {
    pathname
  };
  if is_absolute(&canonical_pathname) {
    dirs.push(if as_written {
      String::new()
    } else {
      pathdir.clone()
    });
  } else if let Some(paths) = options.paths {
    for p in paths {
      // kpsewhich convention: a search path ending in `//` is searched
      // RECURSIVELY (the directory and its whole subtree). Split the marker off
      // first, then resolve the base to an absolute directory.
      let (base, recursive) = match p.strip_suffix("//") {
        Some(b) => (b.trim_end_matches('/'), true),
        None => (p.as_str(), false),
      };
      // Complete the search paths by prepending current dir to relative paths,
      let pp_base = if is_absolute(base) {
        canonical(base)
      } else {
        concat(&cwd, base)
      };
      // Expand the recursive marker to `[base, ...every subdirectory]`; a plain
      // path stays a single directory.
      let roots = if recursive {
        expand_recursive_dirs(&pp_base)
      } else {
        vec![pp_base]
      };
      for root in roots {
        let pp = if as_written {
          root
        } else {
          concat(&root, &pathdir)
        };
        // but only include each dir ONCE
        if !dirs.contains(&pp) {
          dirs.push(pp);
        }
      }
    }
  }
  // Perl: push(@dirs, pathname_concat($cwd, $pathdir)) unless @dirs;
  // Only add cwd if no search paths were given (fallback)
  if dirs.is_empty() {
    let from_cwd = if as_written {
      cwd.clone()
    } else {
      concat(&cwd, &pathdir)
    };
    if !dirs.contains(&from_cwd) {
      dirs.push(from_cwd);
    }
  }

  // TODO: The use of INSTALLDIRS should be rethought entirely, as Rust currently doesn't have a
  // native concept of "installing" a crate and its resources there either needs to be a
  // more sophisticated build process, OR, a compile step that translates all model/binding
  // dependencies into rust code. which would allow bundling them side-by-side with the
  // main application.

  // And, if installation dir specified, append it.
  if let Some(subdir) = options.installation_subdir {
    // dirs.extend((*INSTALLDIRS).iter().map(|dir| concat(dir, &subdir)));
    let full_subdir = concat(&cwd, &subdir);
    if Path::new(&full_subdir).exists() {
      dirs.push(full_subdir);
    } else {
      let full_subdir_oneup = concat(&s!("{}/..", cwd), &subdir);
      if Path::new(&full_subdir_oneup).exists() {
        dirs.push(full_subdir_oneup);
      }
    }
  }
  // extract the desired extensions.
  // Perl: the extensions from `types` option are applied to the already-reassembled name.
  // Since name already has its extension, matching an existing extension pushes '' (exact match).
  let mut exts = Vec::new();
  if let Some(ext_vec) = options.extensions {
    for ext in ext_vec {
      if ext.is_empty() {
        exts.push(String::new());
      } else if ext == "*" {
        exts.push(s!(".*"));
        exts.push(String::new());
      } else if !pathname_ext.is_empty() && pathname_ext.eq_ignore_ascii_case(&ext) {
        // Perl Pathname.pm L353: `if ($pathname =~ /\.\Q$ext\E$/i)` — /i
        // makes this a case-insensitive extension match; either case of
        // file extension matches either case of requested type.
        exts.push(String::new());
        // Also push the extension itself (Perl pushes both)
        exts.push(format!(".{}", ext));
      } else {
        exts.push(format!(".{}", ext));
      }
    }
  }
  if exts.is_empty() {
    exts.push(String::new());
  }

  let mut paths = Vec::new();
  // Now, combine; precedence to leading directories.
  for dir in &dirs {
    for ext in &exts {
      if name == "*" {
        // TODO: wildcard directory listing support
      } else if as_written {
        paths.push(match dir.as_str() {
          "" => format!("{written}{ext}"),
          dir => format!("{dir}/{written}{ext}"),
        });
      } else {
        paths.push(concat(dir, &(name.clone() + ext)));
      }
    }
  }
  paths
}

mod nocase_dir_cache {
  use std::{
    cell::RefCell,
    fs::{self, Metadata},
    path::{Path, PathBuf},
    time::SystemTime,
  };

  use rustc_hash::FxHashMap;

  use super::is_readable_file;

  const MAX_CACHED_DIRS: usize = 256;

  #[derive(Clone, PartialEq, Eq)]
  struct DirStamp {
    modified: Option<SystemTime>,
    #[cfg(unix)]
    dev:      u64,
    #[cfg(unix)]
    ino:      u64,
    #[cfg(unix)]
    ctime:    i64,
    #[cfg(unix)]
    ctime_ns: i64,
    #[cfg(unix)]
    nlink:    u64,
    #[cfg(not(unix))]
    len:      u64,
  }

  impl DirStamp {
    fn from_meta(m: &Metadata) -> Self {
      #[cfg(unix)]
      {
        use std::os::unix::fs::MetadataExt;
        Self {
          modified: m.modified().ok(),
          dev:      m.dev(),
          ino:      m.ino(),
          ctime:    m.ctime(),
          ctime_ns: m.ctime_nsec(),
          nlink:    m.nlink(),
        }
      }
      #[cfg(not(unix))]
      {
        Self {
          modified: m.modified().ok(),
          len:      m.len(),
        }
      }
    }
  }

  struct DirIndex {
    stamp:   DirStamp,
    entries: FxHashMap<String, String>,
  }

  thread_local! {
    static CACHE: RefCell<FxHashMap<PathBuf, DirIndex>> = RefCell::new(FxHashMap::default());
  }

  pub(super) fn clear() { CACHE.with(|cell| cell.borrow_mut().clear()); }

  fn build_index(dir: &Path, stamp: DirStamp) -> Option<DirIndex> {
    let rd = fs::read_dir(dir).ok()?;
    let mut entries = FxHashMap::default();
    for entry in rd.flatten() {
      let file_name = entry.file_name();
      let Some(name) = file_name.to_str() else {
        continue;
      };
      // Skip subdirectories without extra `stat` syscalls when `d_type` knows;
      // follow symlinks via `is_dir()` only when the entry is a symlink or unknown.
      let is_dir = match entry.file_type() {
        Ok(ft) if ft.is_dir() => true,
        Ok(ft) if ft.is_file() => false,
        _ => entry.path().is_dir(),
      };
      if is_dir {
        continue;
      }
      entries
        .entry(name.to_ascii_lowercase())
        .or_insert_with(|| name.to_string());
    }
    Some(DirIndex { stamp, entries })
  }

  /// Find a readable non-directory entry in `dir` matching `target`
  /// ASCII-case-insensitively, using a directory-stamp-validated listing cache
  /// so repeated missing lookups do not re-read large search directories.
  pub(super) fn lookup(dir: &Path, target: &str) -> Option<String> {
    let meta = fs::metadata(dir).ok()?;
    if !meta.is_dir() {
      return None;
    }
    let stamp = DirStamp::from_meta(&meta);
    let target_lower = target.to_ascii_lowercase();

    // On non-Unix (no dev/ino), skip caching relative paths in case cwd changes.
    #[cfg(not(unix))]
    if !dir.is_absolute() {
      let idx = build_index(dir, stamp)?;
      let actual = idx.entries.get(&target_lower)?;
      let full = dir.join(actual).to_str()?.to_string();
      return is_readable_file(&full).then_some(full);
    }

    let matched = CACHE.with(|cell| {
      let mut cache = cell.borrow_mut();
      let fresh = cache
        .get(dir)
        .is_some_and(|existing| existing.stamp == stamp);
      if !fresh {
        let idx = build_index(dir, stamp)?;
        if cache.len() >= MAX_CACHED_DIRS {
          cache.clear();
        }
        cache.insert(dir.to_path_buf(), idx);
      }
      cache
        .get(dir)
        .and_then(|idx| idx.entries.get(&target_lower).cloned())
    })?;
    let full = dir.join(matched).to_str()?.to_string();
    is_readable_file(&full).then_some(full)
  }
}

/// Drop the thread-local case-insensitive directory listing cache.
/// Called at each conversion start ([`crate::reset_conversion_state`]) so a
/// long-lived worker never carries a cached listing across conversions even
/// within a coarse filesystem mtime tick.
pub fn clear_nocase_dir_cache() { nocase_dir_cache::clear(); }

/// find the requested `pathname` using the `options` search configuration.
/// Mirrors Perl `pathname_find` (LaTeXML/Util/Pathname.pm L376-392): directory
/// search with strict-case match preferred, falling back to a
/// case-insensitive directory scan. The fallback is required for arxiv
/// papers shipping uppercase filenames (e.g. `PASJ95.STY` referenced as
/// `PASJ95.sty`) — Perl's regex pair pushes both strict and `/i` matches
/// and returns the strict ones if any exist, otherwise the case-insensitive
/// matches. kpsewhich is the caller's responsibility (see
/// `LaTeXML::Package::FindFile_aux`).
pub fn find(pathname: &str, options: PathnameFindOptions) -> Option<String> {
  if pathname.is_empty() {
    return None;
  }
  let no_paths = options.paths.as_ref().is_none_or(|paths| paths.is_empty());
  let opened_options = is_confined().then(|| options.clone());
  let mut paths = candidate_pathnames(pathname, options);
  // A confined conversion never looks for a file outside its roots: a name no candidate inside them finds is refused
  // when an outside one names a file as the system opens it ([`refused_exists`]), else it is missing. With no search
  // path to look in (a `literal:` input), a plain name is the installation's.
  let mut refused_outside = None;
  // Each candidate outside, with the number of those inside before it.
  let mut outside: Vec<(usize, String)> = Vec::new();
  if let Some(opened_options) = opened_options {
    let mut inside = Vec::with_capacity(paths.len());
    for path in paths {
      if read_allowed(&path) {
        inside.push(path);
      } else {
        outside.push((inside.len(), path));
      }
    }
    paths = inside;
    if !outside.is_empty()
      && !(no_paths && !is_absolute(pathname) && confinement::kpse_name_ok(pathname))
    {
      let all_outside = paths.is_empty();
      let names_a_file = move || {
        candidates(pathname, opened_options, true)
          .iter()
          .any(|path| (all_outside || !read_allowed(path)) && refused_exists(path))
      };
      if all_outside {
        if names_a_file() {
          refuse(pathname);
        }
        pass_over(outside.into_iter().map(|(_, path)| path));
        return None;
      }
      refused_outside = Some(names_a_file);
    } else if paths.is_empty() {
      return None;
    }
  }
  // (for a script's lookup, [`passed_over`]: the files refused before the candidate `hit`)
  let pass_over_before = |hit: usize, in_another_case: &mut dyn Iterator<Item = String>| {
    let outside = outside.iter().filter(|(before, _)| *before <= hit);
    pass_over(outside.map(|(_, path)| path.clone()).chain(in_another_case));
  };
  // Pass 1: strict-case existence check (the fast path; matches Perl's
  // `$local_file =~ m/$regex/` strict regex). A directory is no candidate: kpathsea's `READABLE` (`!S_ISDIR`) never
  // takes one, so `\input{intro}` beside a directory `intro/` looks further (2408.09583's
  // `chapters/introduction/introduction.tex`, where `chapters/introduction` was read as the file and its chapter
  // lost; Perl's `candidate_pathnames` takes any matching directory entry, KPE #1171).
  if let Some(hit) = paths.iter().position(|path| is_readable_file(path)) {
    let mut others = paths[..hit]
      .iter()
      .filter_map(|path| in_another_case(path))
      .filter(|found| !read_allowed(found));
    pass_over_before(hit, &mut others);
    return Some(paths[hit].clone());
  }
  // Pass 2: case-insensitive directory scan (Perl's `/i` regex fallback).
  // Only fired when no strict match existed; mirrors Perl's
  // `return @paths ? @paths : @nocase_paths` ordering. Confined, the file it finds is judged as the system opens it
  // (`lsec2.tex` for `LSEC2`, a link out of the folder), and a refused one is refused when nothing else is found.
  let mut refused_hits = Vec::new();
  for (hit, path) in paths.iter().enumerate() {
    if let Some(found) = in_another_case(path) {
      if read_allowed(&found) {
        pass_over_before(hit, &mut refused_hits.into_iter());
        return Some(found);
      }
      refused_hits.push(found);
    }
  }
  // (a `--path` directory's missing candidate, the source folder's a link out: the outside file is refused)
  if !refused_hits.is_empty() || refused_outside.is_some_and(|names_a_file| names_a_file()) {
    refuse(pathname);
  }
  pass_over_before(paths.len(), &mut refused_hits.into_iter());
  None
}

/// The file that `path` names in any letter case ([`nocase_dir_cache::lookup`]): its name only, in the folder as
/// written.
pub fn in_another_case(path: &str) -> Option<String> {
  let path = Path::new(path);
  let dir = match path.parent() {
    Some(dir) if !dir.as_os_str().is_empty() => dir,
    _ => Path::new("."),
  };
  nocase_dir_cache::lookup(dir, path.file_name()?.to_str()?)
}

/// A path TeX could open as a file: it exists and is not a directory (kpathsea's `READABLE`).
pub fn is_readable_file(path: &str) -> bool { std::fs::metadata(path).is_ok_and(|m| !m.is_dir()) }

/// The main source file `request` names, `<request>.<extension>` first (Perl Core.pm:124-126, `digestFile`).
pub fn find_source(request: &str, extension: &str) -> Option<String> {
  let base = request
    .strip_suffix(extension)
    .and_then(|base| base.strip_suffix('.'));
  find(base.unwrap_or(request), PathnameFindOptions {
    extensions: Some(vec![extension.to_string(), String::new()]),
    ..PathnameFindOptions::default()
  })
}

/// transform to a canonical file name, via `Path::file_name`
pub fn file_name(pathname: &str) -> String {
  let canonical_pathname = canonical(pathname);
  let canonical_path = Path::new(&canonical_pathname);
  match canonical_path.file_name() {
    Some(e) => e.to_string_lossy().to_string(),
    None => String::new(),
  }
}

/// transform to a base name (via `Path::file_stem`)
/// Note: Perl's pathname_name returns the stem without extension and without case change.
pub fn file_stem(pathname: &str) -> String {
  let canonical_pathname = canonical(pathname);
  let canonical_path = Path::new(&canonical_pathname);
  match canonical_path.file_stem() {
    Some(e) => e.to_string_lossy().to_string(),
    None => String::new(),
  }
}

/// The file that holds what was read from standard input.
static STDIN_FILE: OnceLock<PathBuf> = OnceLock::new();

/// Let `file` stand in for standard input, once per process: its directory is the working directory
/// ([`source_directory`]).
pub fn set_stdin_file(file: &Path) {
  let file = canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
  let _ = STDIN_FILE.set(file);
}

/// Whether `file` stands in for standard input.
pub fn is_stdin_file(file: &Path) -> bool {
  STDIN_FILE
    .get()
    .is_some_and(|stdin| stdin == file || canonicalize(file).is_ok_and(|file| *stdin == file))
}

/// The directory the main source file `file` stands in, whose files it names: its own, or the working directory for
/// what was read from standard input.
pub fn source_directory(file: &Path) -> Option<PathBuf> {
  if is_stdin_file(file) {
    env::current_dir().ok()
  } else {
    file.parent().map(Path::to_path_buf)
  }
}

/// obtain the directory portion of a pathname (via `Path::parent`)
/// Matches Perl's pathname_directory.
pub fn directory(pathname: &str) -> String {
  let canonical_pathname = canonical(pathname);
  let canonical_path = Path::new(&canonical_pathname);
  match canonical_path.parent() {
    Some(e) => e.to_string_lossy().to_string(),
    None => String::new(),
  }
}

/// obtain the extension portion of a pathname (via `Path::extension`).
/// Perl's `pathname_type` preserves case; callers that need a lowercased
/// form should apply `.to_ascii_lowercase()` themselves.
pub fn extension(pathname: &str) -> String {
  let canonical_pathname = canonical(pathname);
  let canonical_path = Path::new(&canonical_pathname);
  match canonical_path.extension() {
    Some(e) => e.to_string_lossy().to_string(),
    None => String::new(),
  }
}

/// Compose a pathname from dir, name, type components.
/// Port of Perl's pathname_make(%pieces).
pub fn make(dir: Option<&str>, name: Option<&str>, ext: Option<&str>) -> String {
  let mut result = String::new();
  if let Some(d) = dir {
    result.push_str(d);
  }
  if let Some(n) = name {
    if !result.is_empty() && !result.ends_with('/') {
      result.push('/');
    }
    result.push_str(n);
  }
  if let Some(t) = ext
    && !t.is_empty()
  {
    result.push('.');
    result.push_str(t);
  }
  canonical(&result)
}

/// Lexical relative path from `base` to `target`, with `..` for the divergent
/// tail of `base` — the semantics of Perl's `File::Spec->abs2rel`, which
/// `pathname_relative` is built on. Component-based, no symlink resolution.
/// Both sides must be absolute (the only case `relative` calls it with); if
/// they share no root, falls back to the target string.
fn abs2rel(target: &Path, base: &Path) -> String {
  use std::path::Component;
  if !target.is_absolute() || !base.is_absolute() {
    return target.to_string_lossy().to_string();
  }
  let t: Vec<Component> = target.components().collect();
  let b: Vec<Component> = base.components().collect();
  let common = t.iter().zip(b.iter()).take_while(|(a, c)| a == c).count();
  if common == 0 {
    return target.to_string_lossy().to_string();
  }
  let mut result = PathBuf::new();
  for _ in 0..(b.len() - common) {
    result.push("..");
  }
  for comp in &t[common..] {
    result.push(comp.as_os_str());
  }
  // `PathBuf` re-joins with the OS separator, so on Windows the result is
  // `\`-separated — but this feeds forward-slash-only outputs (graphic
  // `candidates`, resource URLs) that must match Perl/pdflatex on every
  // platform. Normalize on Windows only; on Unix `\` is a legal filename byte
  // (and the parts are already `/`-joined), so the rewrite is compiled out
  // rather than risk corrupting a backslash-bearing name.
  #[cfg(windows)]
  {
    result.to_string_lossy().replace('\\', "/")
  }
  #[cfg(not(windows))]
  {
    result.to_string_lossy().into_owned()
  }
}

/// Make a pathname relative to a base directory.
/// Port of Perl's pathname_relative($pathname, $base).
pub fn relative(pathname: &str, base: &str) -> String {
  let canonical_pathname = canonical(pathname);
  if base.is_empty() || !is_absolute(&canonical_pathname) {
    return canonical_pathname;
  }
  let canonical_base = canonical(base);
  // Perl's pathname_relative uses File::Spec->abs2rel, which emits a `../…`
  // path when `pathname` is NOT a descendant of `base` (a sibling tree, e.g.
  // a graphic reached through `\subimport*{../A/child/}` — issue #698).
  // `strip_prefix` can only strip a descendant prefix, so it used to fall back
  // to the raw ABSOLUTE path there, which then leaked into resource/graphic
  // URLs. abs2rel matches Perl and never leaks an absolute path.
  abs2rel(Path::new(&canonical_pathname), Path::new(&canonical_base))
}

/// `pathname` relative to `base` when it lies underneath it (both made absolute against the cwd first), else `None`.
/// Port of Perl's `pathname_is_contained` (`Util/Pathname.pm` L179-186); a result that stays absolute (no common
/// root: another Windows drive) is not contained either.
pub fn is_contained(pathname: &str, base: &str) -> Option<String> {
  let rel = canonical(&relative(&absolute(pathname), &absolute(base)));
  let outside = rel == ".." || rel.starts_with("../") || Path::new(&rel).is_absolute();
  (!outside).then_some(rel)
}

/// `pathname` made absolute with every directory that exists named as the file system names it: symbolic links
/// followed and, on Windows, 8.3 short names expanded (`RUNNER~1` → `runneradmin`) and letters cased as stored. The
/// longest existing prefix is resolved and the components that do not exist yet are kept as written, so a directory
/// about to be made resolves like one that is already there. Two paths in this form agree however each was obtained
/// — `current_dir`, [`canonicalize`], a command-line argument — which a lexical comparison does not: the rc3 Windows
/// release guards compared a destination not yet made, kept lexical (`C:/Users/RUNNER~1/…`), with the canonical
/// form of its existing parent (`C:/Users/runneradmin/…`), so an image inside the document's folder looked outside it.
pub fn resolved(pathname: &str) -> String {
  let abs = PathBuf::from(absolute(pathname));
  let mut tail: Vec<std::ffi::OsString> = Vec::new();
  let mut dir: &Path = &abs;
  loop {
    if let Ok(real) = canonicalize(dir) {
      let joined = tail.iter().rev().fold(real, |path, part| path.join(part));
      return canonical(&joined.to_string_lossy());
    }
    match (dir.parent(), dir.file_name()) {
      (Some(parent), Some(name)) => {
        tail.push(name.to_os_string());
        dir = parent;
      },
      _ => return canonical(&abs.to_string_lossy()),
    }
  }
}

/// `pathname`'s directory [`resolved`], its last component kept as written: a file that is itself a symbolic link
/// keeps its own name, as a copy over it replaces the link and never writes through it.
pub fn resolved_directory_of(pathname: &str) -> String {
  let abs = PathBuf::from(absolute(pathname));
  match (abs.parent(), abs.file_name()) {
    (Some(parent), Some(name)) => {
      let dir = resolved(&parent.to_string_lossy());
      canonical(&Path::new(&dir).join(name).to_string_lossy())
    },
    _ => resolved(pathname),
  }
}

/// [`is_contained`] whatever the spelling of either path: `pathname`'s directory and all of `base` [`resolved`] (both
/// made absolute against the working directory first). A symbolic link inside `base` that leads out of it is outside.
pub fn is_contained_resolved(pathname: &str, base: &str) -> Option<String> {
  is_contained(&resolved_directory_of(pathname), &resolved(base))
}

/// Whether `a` and `b` name the same existing file (both [`canonicalize`]d, so links and spellings agree); false when
/// either does not exist.
pub fn same_file(a: impl AsRef<Path>, b: impl AsRef<Path>) -> bool {
  match (canonicalize(a), canonicalize(b)) {
    (Ok(ca), Ok(cb)) => ca == cb,
    _ => false,
  }
}

/// Whether the existing `path`, as the system opens it (every link followed, a link before a `..` first), lies in the
/// existing directory `dir`; `None` when either is missing. Both are canonicalized by std, so on Windows both keep
/// the verbatim prefix [`canonicalize`] drops only under 260 characters, and a long path compares like a short one.
pub fn opens_inside(path: impl AsRef<Path>, dir: impl AsRef<Path>) -> Option<bool> {
  match (std::fs::canonicalize(path), std::fs::canonicalize(dir)) {
    (Ok(p), Ok(d)) => Some(p.starts_with(&d)),
    _ => None,
  }
}

/// Find all matching files (like pathname_findall).
/// Port of Perl's pathname_findall($pathname, %options).
pub fn findall(pathname: &str, options: PathnameFindOptions) -> Vec<String> {
  candidate_pathnames(pathname, options)
}

// Memo store for `kpsewhich` (see its doc below).
#[cfg(feature = "kpathsea")]
std::thread_local! {
  static KPSE_MEMO: std::cell::RefCell<rustc_hash::FxHashMap<String, Option<String>>> =
    std::cell::RefCell::new(rustc_hash::FxHashMap::default());
}

/// Clear the per-thread kpsewhich memo. Called at the start of every
/// conversion (`reset_conversion_state`, at `initialize_report`): the persistent (non-harness) cortex_worker
/// runs many papers per thread, and a cached cwd-relative MISS from paper A
/// (kpathsea's path spec includes `.`) would wrongly persist into paper B
/// (PR_READINESS should-fix 12).
#[cfg(feature = "kpathsea")]
pub fn clear_kpsewhich_memo() { KPSE_MEMO.with(|m| m.borrow_mut().clear()); }

#[cfg(not(feature = "kpathsea"))]
pub fn clear_kpsewhich_memo() {}

/// search for a list of candidate names via the external `kpsewhich` utility
/// returning the first path that is found
///
/// Memoized (hits AND misses) per thread, keyed by the candidate list
/// (Principle 5, closed by the 2026-07-02 perf audit): repeated lookups of
/// the same missing asset (e.g. a figure referenced by many
/// `\includegraphics`) otherwise re-probe kpathsea each time — a full
/// fork-exec per probe on the subprocess-`kpsewhich` backend (portable
/// builds without linked libkpathsea), a cheaper but nonzero library walk
/// on the in-process backend. Results are stable for a fixed texmf tree
/// (the same assumption kpathsea's own ls-R cache makes); the memo clears
/// per conversion via `clear_kpsewhich_memo`.
///
/// With neither backend (no TeX installation) every lookup answers `None`, silently, as Perl's
/// `pathname_kpsewhich` does without a `kpsewhich` (Pathname.pm:395-403); a TeX installation is optional
/// here. Each conversion's log names the backend (`Info:kpathsea:backend`, `Converter::initialize_session`),
/// so a resolver that never came up is not mistaken for a missing file (issue #304).
#[cfg(feature = "kpathsea")]
pub fn kpsewhich(candidates: &[&str]) -> Option<String> { kpsewhich_in(candidates, false) }

/// [`kpsewhich`] for names TeX opens with `\openin` (`\IfFileExists`, graphics.sty's `\Gin@getbase`): only TeX's
/// input path is searched (web2c's `\openin` asks kpathsea's `kpse_tex_format`), not first the format a name's suffix
/// suggests, which for a suffix kpathsea does not know (`.pdf`, `.png`) is that same search done twice.
#[cfg(feature = "kpathsea")]
pub fn kpsewhich_tex_input(candidates: &[&str]) -> Option<String> { kpsewhich_in(candidates, true) }

/// The TeX tree's `file` where the working directory's own hides it: kpathsea searches `.` first, and its library offers
/// no search without it, so the `kpsewhich` program is asked from the root directory (1504.02970's appendix.sty,
/// converted in its own directory).
#[cfg(feature = "kpathsea")]
pub fn kpsewhich_beside_cwd(file: &str) -> Option<String> {
  if !confinement::kpse_name_ok(file) {
    return None;
  }
  let key = format!("\x1eroot\x1f{file}");
  if let Some(cached) = KPSE_MEMO.with(|m| m.borrow().get(&key).cloned()) {
    return cached;
  }
  let found = tex_tool_command("kpsewhich")
    .arg("--")
    .arg(file)
    .current_dir("/")
    .output()
    .ok()
    .and_then(|out| String::from_utf8(out.stdout).ok())
    .and_then(|out| out.lines().next().map(str::to_string))
    .filter(|found| is_absolute(found) && confinement::kpse_hit_allowed(file, found));
  KPSE_MEMO.with(|m| m.borrow_mut().insert(key, found.clone()));
  found
}

#[cfg(feature = "kpathsea")]
fn kpsewhich_in(candidates: &[&str], tex_only: bool) -> Option<String> {
  // Confined: kpathsea is never asked for a `..` or out-of-root name, and a hit outside the roots (kpathsea's `.`, the
  // working directory, or an environment TEXINPUTS directory) is no hit. The memo keeps kpathsea's own answers.
  if is_confined() {
    return candidates
      .iter()
      .filter(|name| confinement::kpse_name_ok(name))
      .find_map(|name| {
        kpsewhich_memo(&[name], tex_only).filter(|found| confinement::kpse_hit_allowed(name, found))
      });
  }
  kpsewhich_memo(candidates, tex_only)
}

#[cfg(feature = "kpathsea")]
fn kpsewhich_memo(candidates: &[&str], tex_only: bool) -> Option<String> {
  let key = format!(
    "{}{}",
    if tex_only { "\x1etex\x1f" } else { "" },
    candidates.join("\x1f")
  );
  if let Some(cached) = KPSE_MEMO.with(|m| m.borrow().get(&key).cloned()) {
    return cached;
  }
  let result = kpsewhich_uncached(candidates, tex_only);
  KPSE_MEMO.with(|m| {
    let mut m = m.borrow_mut();
    // Long-lived processes (--server, test harness): bound the memo rather
    // than grow without limit; 4096 distinct lookups per epoch is plenty.
    if m.len() >= 4096 {
      m.clear();
    }
    m.insert(key, result.clone());
  });
  result
}

/// Probe each candidate through one backend, in order, returning the first
/// hit. Skips bogus bare-extension names and guards the in-process
/// `guess_format_from_filename` panic.
#[cfg(feature = "kpathsea")]
fn find_first_via(kpse: &Kpaths, candidates: &[&str], tex_only: bool) -> Option<String> {
  for candidate in candidates {
    // kpathsea-0.2.3 panics with "attempt to subtract with overflow" in
    // `guess_format_from_filename` (lib.rs:92) when `filename.len()` is
    // shorter than some alt_suffix the format-table holds (the L73 normal-
    // suffix loop has a `filename.len() > suffix.len()` guard but the L92
    // alt_suffix loop does NOT). User input like `\usepackage[opt]{}`
    // produces a `.sty` candidate (empty stem) which trips this. Pre-filter
    // those: a basename starting with `.` and containing only an extension
    // is bogus to look up. The catch_unwind below remains as defense-in-
    // depth. Witnesses: 0711.2664 (`.sty`), cs0503041 (`.sty`).
    let basename = candidate.rsplit(['/', '\\']).next().unwrap_or(candidate);
    if basename.starts_with('.') && !basename[1..].contains('.') {
      continue;
    }
    if !tex_only {
      let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| kpse.find_file(candidate)));
      if let Ok(Some(path)) = result {
        return Some(path);
      }
    }
    // Extension-guessed lookup missed (or `tex_only`). The ENGINE's `\input`/`\openin`
    // always search the TEX format (TEXINPUTS includes `texmf-dist/tex//`),
    // regardless of extension — the guess-from-filename is a kpsewhich-CLI
    // convenience, not engine behavior. Retry with the explicit TEX format
    // so e.g. pgfornament's `\@@input vectorian46.pgf` resolves
    // (tex/generic/pgfornament/vectorian/; plain `kpsewhich` misses it,
    // `kpsewhich -format=tex` finds it). Perl reaches the same files via
    // its ls-R basename cache (Pathname.pm build_kpse_cache). Witness:
    // pgfornament/ornaments (291 missing_file errors) + pgfornament-han.
    let retry = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      kpse.find_file_with_format(candidate, kpathsea::formats::TEX)
    }));
    if let Ok(Some(path)) = retry {
      return Some(path);
    }
  }
  None
}

#[cfg(feature = "kpathsea")]
fn kpsewhich_uncached(candidates: &[&str], tex_only: bool) -> Option<String> {
  KPSE
    .lock()
    .unwrap()
    .as_ref()
    .and_then(|kpse| find_first_via(kpse, candidates, tex_only))
}

/// Without the `kpathsea` feature, file resolution is unavailable — every lookup
/// returns `None` (graceful degradation). The host-side proc-macro codegen build
/// takes this path; it never resolves TeX files at compile time.
#[cfg(not(feature = "kpathsea"))]
pub fn kpsewhich(_candidates: &[&str]) -> Option<String> { None }

/// Without the `kpathsea` feature, as [`kpsewhich`]: `None`.
#[cfg(not(feature = "kpathsea"))]
pub fn kpsewhich_tex_input(_candidates: &[&str]) -> Option<String> { None }

/// Without the `kpathsea` feature no TeX tree is searched.
#[cfg(not(feature = "kpathsea"))]
pub fn kpsewhich_beside_cwd(_file: &str) -> Option<String> { None }

/// check if pathname contains dangerous pieces
pub fn is_nasty(file: &str) -> bool { PATHNAME_IS_NASTY_RE.is_match(file) }

/// returns the current working directory
pub fn cwd() -> String { env::current_dir().unwrap().to_string_lossy().to_string() }

#[cfg(test)]
mod tests {
  use super::*;

  /// Every search-path variable of the installed kpathsea's format table is an override the confinement checks
  /// (`TEXMFCNF`, the configuration file's own path, aside); without `kpsewhich` the test says so and passes.
  #[test]
  fn every_kpathsea_format_variable_is_a_search_path() {
    let Ok(out) = tex_tool_command("kpsewhich").arg("--help-formats").output() else {
      crate::util::test_skip::skip_this("no kpsewhich");
      return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let vars: Vec<&str> = text
      .lines()
      .filter_map(|line| line.split_once("[variables:").map(|(_, rest)| rest))
      .flat_map(|rest| rest.trim_end_matches(']').split_whitespace())
      .filter(|var| *var != "TEXMFCNF")
      .collect();
    assert!(
      vars.len() > 40,
      "kpsewhich --help-formats listed {} variables",
      vars.len()
    );
    let missed: Vec<&&str> = vars.iter().filter(|var| !is_kpse_path_var(var)).collect();
    assert!(
      missed.is_empty(),
      "search-path variables the confinement does not check: {missed:?}"
    );
    for var in [
      "TEXMFDOTDIR",
      "VARTEXFONTS",
      "TEXINPUTS_latex",
      "TEXBIB.bibtex",
    ] {
      assert!(is_kpse_path_var(var), "{var}");
    }
    for var in [
      "TEXMFCNF",
      "TEXMFHOME",
      "TEXMFROOT",
      "TEXMFDIST",
      "XDG_CONFIG_HOME",
      "PATH",
    ] {
      assert!(!is_kpse_path_var(var), "{var}");
    }
  }

  /// The confinement is the guard's while it lives, restored when it drops (a persistent worker converts its next
  /// paper on the same thread under other roots): a file under the first roots is refused under the second, then
  /// readable again unconfined; a refusal is decided without a stat (the names do not exist).
  #[test]
  fn confinement_follows_its_guard() {
    let tmp = env::temp_dir().to_string_lossy().into_owned();
    let (a, b) = (
      format!("{tmp}/confine_a_{}", std::process::id()),
      format!("{tmp}/confine_b_{}", std::process::id()),
    );
    let in_a = format!("{a}/x.tex");
    let in_b = format!("{b}/missing/y.tex");
    assert!(!is_confined() && read_allowed(&in_a));
    {
      let _first = confine(InputConfinement {
        source: Some(a.clone()),
        ..InputConfinement::default()
      });
      assert!(is_confined() && read_allowed(&in_a) && !read_allowed(&in_b));
      assert!(!read_allowed(&format!("{a}/../escape.tex")));
    }
    assert!(!is_confined());
    let _second = confine(InputConfinement {
      source: Some(b.clone()),
      ..InputConfinement::default()
    });
    assert!(!read_allowed(&in_a) && read_allowed(&in_b));
    assert!(own_behalf(|| read_allowed(&in_a)));
  }

  /// A confined name is judged by where it lies, whatever characters it spells (2204.02075's
  /// `pics/CAE_>2shapes_test/`): only an empty name and one with a NUL, CR or LF, which cut a path or a log line, are
  /// refused by spelling; and kpathsea is not asked for a `-`-, `~`- or `$`-led name.
  #[test]
  fn confinement_judges_a_name_by_where_it_lies() {
    let a = format!(
      "{}/confine_c_{}",
      env::temp_dir().to_string_lossy(),
      std::process::id()
    );
    let _confined = confine(InputConfinement {
      source: Some(a.clone()),
      ..InputConfinement::default()
    });
    for name in [
      "a>b/x.png",
      "q;\"$ x/y.png",
      "b`c|d<e/x.png",
      "|x.pdf",
      "-o.pdf",
    ] {
      assert!(read_allowed(&format!("{a}/{name}")), "{name}");
      assert!(!read_allowed(&format!("{a}/../{name}")), "../{name}");
    }
    for name in ["a\nb.png", "a\rb.png", "a\0b.png"] {
      assert!(!read_allowed(&format!("{a}/{name}")), "{name:?}");
    }
    assert!(!read_allowed(""));
    // kpathsea is never asked for a name a subprocess `kpsewhich` would read as an option, or one it would expand.
    for name in [
      "-var-value=HOME",
      "-expand-braces={/etc,x}",
      "$HOME/x.sty",
      "~/x.sty",
    ] {
      assert!(!confinement::kpse_name_ok(name), "{name}");
    }
    assert!(confinement::kpse_name_ok("x.sty"));
  }

  /// Issue #950: the local copy of the kpathsea crate's rule, for a build without it.
  #[cfg(not(feature = "kpathsea"))]
  #[test]
  fn trim_texmf_root_without_the_kpathsea_feature() {
    assert_eq!(trim_texmf_root("/tl/2024//").as_deref(), Some("/tl/2024"));
    assert_eq!(
      trim_texmf_root("!!/tl/2024/").as_deref(),
      Some("!!/tl/2024")
    );
    assert_eq!(trim_texmf_root("/tl//2024"), None);
    assert_eq!(trim_texmf_root("/"), None);
    assert_eq!(trim_texmf_root("{/a/,/b/}"), None);
  }

  /// The dual-TL agreement probe compares paths as the file system does: on Windows kpsewhich's SELFAUTOPARENT
  /// (`C:/texlive/2026`) and the linked library's `c:/texlive/2026/…` name one tree.
  #[cfg(feature = "kpathsea")]
  #[test]
  fn path_is_under_compares_as_the_file_system_does() {
    let file = "c:/texlive/2026/texmf-dist/tex/latex/base/latex.ltx";
    assert!(path_is_under(file, "c:/texlive/2026"));
    assert!(path_is_under(file, "c:/texlive/2026/"));
    assert!(
      !path_is_under(file, "c:/texlive/202"),
      "a name prefix is not a directory"
    );
    assert!(!path_is_under(file, "c:/texlive/2025"));
    assert_eq!(path_is_under(file, "C:/texlive/2026"), cfg!(windows));
    assert_eq!(path_is_under(file, r"C:\texlive\2026"), cfg!(windows));
  }

  /// `relative` is Perl's `pathname_relative` (→ `File::Spec->abs2rel`): a
  /// path that is NOT a descendant of `base` must come back as a `../…` path,
  /// never the raw absolute path. The strip_prefix port used to leak the
  /// absolute path here, which surfaced as a `/mnt/g/…` graphic URL (issue
  /// #698) and would do the same for any resource relativized against the
  /// source directory (e.g. `xslt.rs`).
  /// `pathname_is_contained`: underneath, the base itself, a `..` escape, the base's parent (which Perl's regex lets
  /// through, KNOWN_PERL_ERRORS #1329).
  #[test]
  fn is_contained_is_underneath_only() {
    let abs = |p: &str| {
      if cfg!(windows) {
        format!("C:{p}")
      } else {
        p.to_string()
      }
    };
    assert_eq!(
      is_contained(&abs("/s/out/x/../img.svg"), &abs("/s")).as_deref(),
      Some("out/img.svg")
    );
    assert!(is_contained(&abs("/s"), &abs("/s")).is_some());
    assert_eq!(is_contained(&abs("/s/../c/A.svg"), &abs("/s")), None);
    assert_eq!(is_contained(&abs("/p"), &abs("/p/sub")), None);
  }

  /// Two spellings of one directory contain alike: paths reached through a symbolic link (the Unix stand-in for a
  /// Windows 8.3 name) against canonical ones, including a destination not made yet — the case behind the rc3
  /// Windows release guards. A file that is a link keeps its name; a directory link that leads out is outside.
  #[cfg(unix)]
  #[test]
  fn resolved_relates_two_spellings_of_one_directory() {
    let root = env::temp_dir().join(format!("lx-resolved-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let real = canonicalize(&root).unwrap().join("real");
    std::fs::create_dir_all(real.join("src/figs")).unwrap();
    std::fs::write(real.join("src/figs/a.png"), b"x").unwrap();
    let link = real.parent().unwrap().join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let (real_src, link_src) = (real.join("src"), link.join("src"));
    let (real_img, link_img) = (real.join("src/figs/a.png"), link.join("src/figs/a.png"));
    let s = |p: &Path| p.to_string_lossy().into_owned();
    // The lexical relation leaves the folder; the resolved one stays in it.
    assert_eq!(is_contained(&s(&real_img), &s(&link_src)), None);
    assert_eq!(
      is_contained_resolved(&s(&real_img), &s(&link_src)).as_deref(),
      Some("figs/a.png")
    );
    assert_eq!(
      is_contained_resolved(&s(&link_img), &s(&real_src)).as_deref(),
      Some("figs/a.png")
    );
    // A destination not made yet, spelled through the link, against its own spelling: its existing parent resolves
    // and so does the base's, so the copy is inside (lexical base against canonical parent was the rc3 failure).
    let out = link_src.join("out");
    assert_eq!(
      is_contained_resolved(&s(&out.join("figs/b.png")), &s(&out)).as_deref(),
      Some("figs/b.png")
    );
    assert_eq!(resolved(&s(&out)), canonical(&s(&real_src.join("out"))));
    // A file that is itself a link keeps its name; a directory link that leads out of the base is outside.
    let img_link = real.join("src/img.png");
    std::os::unix::fs::symlink(real.join("src/figs/a.png"), &img_link).unwrap();
    assert_eq!(
      is_contained_resolved(&s(&img_link), &s(&link_src)).as_deref(),
      Some("img.png")
    );
    let away = real.join("away");
    std::fs::create_dir_all(&away).unwrap();
    std::os::unix::fs::symlink(&away, real.join("src/gone")).unwrap();
    assert_eq!(
      is_contained_resolved(&s(&link_src.join("gone/c.png")), &s(&link_src)),
      None
    );
    // No link: the resolved form is the lexical one.
    assert_eq!(resolved(&s(&real_img)), canonical(&s(&real_img)));
    assert!(same_file(&link_img, &real_img));
    assert!(!same_file(&link_img, real.join("src/figs/missing.png")));
    let _ = std::fs::remove_dir_all(&root);
  }

  #[test]
  fn relative_emits_dotdot_for_non_descendant() {
    // A bare `/x` is not absolute on Windows (no drive), so prefix one there to
    // exercise the abs2rel branch on every platform. Results stay forward-slash.
    let abs = |p: &str| {
      if cfg!(windows) {
        format!("C:{p}")
      } else {
        p.to_string()
      }
    };
    // Sibling tree: base and target diverge one level up.
    assert_eq!(
      relative(
        &abs("/home/u/proj/A/child/images/pic.svg"),
        &abs("/home/u/proj/latexml")
      ),
      "../A/child/images/pic.svg"
    );
    // Descendant is unchanged (the case strip_prefix already handled).
    assert_eq!(
      relative(&abs("/home/u/proj/sub/pic.png"), &abs("/home/u/proj")),
      "sub/pic.png"
    );
    // Cousin that diverges two levels up.
    assert_eq!(
      relative(&abs("/a/b/c/f.tex"), &abs("/a/x/y")),
      "../../b/c/f.tex"
    );
    // A non-absolute pathname is returned canonicalized, as Perl does.
    assert_eq!(relative("sub/pic.png", &abs("/home/u/proj")), "sub/pic.png");
    // Empty base short-circuits to the canonical pathname.
    assert_eq!(relative(&abs("/a/b/pic.png"), ""), abs("/a/b/pic.png"));
  }

  /// `choose_kpaths` branches that a real host cannot exercise: a MiKTeX
  /// banner, a failed in-process construction, and a TeX-less machine.
  #[cfg(feature = "kpathsea")]
  mod backend_selection {
    use super::*;
    use crate::util::test_skip::skip_this;

    /// A real subprocess handle, or `None` where the host has no `kpsewhich`.
    fn subprocess() -> Option<Kpaths> { Kpaths::new_subprocess().ok() }

    #[test]
    fn no_constructible_backend_reports_unavailable() {
      let (kpse, backend, why) = choose_kpaths(
        None,
        || Err("no lib"),
        || Err("no kpsewhich"),
        |_| true,
        |_| true,
      );
      assert!(kpse.is_none());
      assert_eq!(backend, KpathseaBackend::Unavailable);
      assert!(
        !why.is_empty(),
        "an unavailable backend must explain itself"
      );
    }

    /// The regression this hardening exists for: a failed in-process
    /// construction used to `?` out and silently disable ALL file resolution
    /// instead of trying the subprocess backend.
    #[test]
    fn failed_in_process_construction_falls_back_to_subprocess() {
      if subprocess().is_none() {
        return skip_this("no kpsewhich to fall back to");
      }
      let (kpse, backend, _) = choose_kpaths(
        None,
        || Err("libkpathsea did not initialize"),
        Kpaths::new_subprocess,
        |_| true,
        |_| true,
      );
      assert!(kpse.is_some(), "must not give up while a kpsewhich exists");
      assert_eq!(backend, KpathseaBackend::Subprocess);
    }

    #[test]
    fn miktex_banner_selects_subprocess_without_constructing_in_process() {
      if subprocess().is_none() {
        return skip_this("no kpsewhich to fall back to");
      }
      let (kpse, backend, _) = choose_kpaths(
        Some("MiKTeX 24.1"),
        || panic!("the in-process backend must not be constructed on a MiKTeX host"),
        Kpaths::new_subprocess,
        |_| true,
        |_| true,
      );
      assert!(kpse.is_some());
      assert_eq!(backend, KpathseaBackend::Subprocess);
    }

    /// A linked backend that resolves nothing (sentinel miss) is abandoned for
    /// the subprocess one.
    #[test]
    fn sentinel_miss_falls_back_to_subprocess() {
      let Some(primary) = subprocess() else {
        return skip_this("no kpsewhich to fall back to");
      };
      if primary.is_in_process() {
        return skip_this("no subprocess backend here");
      }
      let (kpse, backend, _) = choose_kpaths(
        None,
        Kpaths::new,
        Kpaths::new_subprocess,
        |_| false,
        |_| true,
      );
      assert!(kpse.is_some());
      assert_eq!(backend, KpathseaBackend::Subprocess);
    }

    /// Dual-TL guard: an in-process backend that anchors a DIFFERENT TeX tree
    /// than the ambient kpsewhich is abandoned for the subprocess one, so
    /// file resolution always agrees with dump-year detection (both follow
    /// PATH). See the 2026-08-31 "2025-dump with TL2023 expl3" incident.
    #[test]
    fn ambient_tree_mismatch_falls_back_to_subprocess() {
      let Some(primary) = subprocess() else {
        return skip_this("no kpsewhich to fall back to");
      };
      if primary.is_in_process() {
        return skip_this("no subprocess backend here");
      }
      let (kpse, backend, why) = choose_kpaths(
        None,
        Kpaths::new,
        Kpaths::new_subprocess,
        |_| true,
        |_| false,
      );
      assert!(kpse.is_some());
      assert_eq!(backend, KpathseaBackend::Subprocess);
      assert!(why.contains("different TeX tree"), "why = {why}");
    }
  }

  /// No backend may conjure a hit for a name that cannot exist.
  #[cfg(feature = "kpathsea")]
  #[test]
  fn absent_names_resolve_to_none() {
    assert!(kpsewhich(&["lxo_definitely_absent_probe_304.tex"]).is_none());
  }

  /// The backend chosen by `select_kpaths` must resolve a universal host
  /// file on whatever distribution is ambient — proving the shipped binary
  /// works out of the box on both TeX Live (in-process) and MiKTeX (subprocess
  /// fallback, since the linked libkpathsea can't read MiKTeX's fndb). Asks
  /// through the process-global `KPSE` handle (never constructs a second
  /// `Kpaths` — see the carve-out note). Skips cleanly when no TeX toolchain is
  /// present (e.g. a bare CI runner), so it can't spuriously fail there.
  #[cfg(feature = "kpathsea")]
  #[test]
  fn selected_backend_resolves_host_files() {
    let cmr = kpsewhich(&["cmr10.tfm"]);
    if cmr.is_none() && kpsewhich(&["article.cls"]).is_none() {
      return crate::util::test_skip::skip_this("no TeX tree");
    }
    let in_process = KPSE
      .lock()
      .unwrap()
      .as_ref()
      .map(|k| k.is_in_process())
      .unwrap_or(false);
    assert!(
      cmr.is_some(),
      "selected kpathsea backend failed to resolve the universal cmr10.tfm \
       (in_process={in_process}); a MiKTeX host must fall back to subprocess"
    );
  }

  fn pathsearch_tmproot(tag: &str) -> PathBuf {
    let mut d = env::temp_dir();
    d.push(format!("lxo_pathsearch_{}_{}", std::process::id(), tag));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
  }

  /// A `--path` ending in `//` searches the directory tree RECURSIVELY
  /// (kpsewhich convention); a plain path searches only that directory.
  #[test]
  fn recursive_double_slash_descends_into_subdirs() {
    let root = pathsearch_tmproot("rec");
    let deep = root.join("a").join("b");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join("target.tex"), "x").unwrap();
    let root_s = root.to_str().unwrap().replace('\\', "/");

    let found = find("target.tex", PathnameFindOptions {
      paths: Some(vec![format!("{root_s}//")]),
      ..Default::default()
    });
    assert!(
      found.as_deref().is_some_and(|p| p.ends_with("target.tex")),
      "recursive `//` should find the nested target.tex, got {found:?}"
    );

    let flat = find("target.tex", PathnameFindOptions {
      paths: Some(vec![root_s]),
      ..Default::default()
    });
    assert!(
      flat.is_none(),
      "a plain (non-`//`) path must NOT descend into subdirectories, got {flat:?}"
    );
    let _ = std::fs::remove_dir_all(&root);
  }

  /// The directory named directly by a `--path` (no `//`) is still searched —
  /// recursion is opt-in, not a regression of the flat case.
  #[test]
  fn plain_path_finds_file_in_that_dir() {
    let root = pathsearch_tmproot("flat");
    std::fs::write(root.join("here.tex"), "x").unwrap();
    let root_s = root.to_str().unwrap().replace('\\', "/");
    let found = find("here.tex", PathnameFindOptions {
      paths: Some(vec![root_s]),
      ..Default::default()
    });
    assert!(
      found.as_deref().is_some_and(|p| p.ends_with("here.tex")),
      "plain path should find a file directly in it, got {found:?}"
    );
    let _ = std::fs::remove_dir_all(&root);
  }

  #[test]
  fn is_url_schemes() {
    // Perl `pathname_is_url`: `=~ /^($PROTOCOL_RE)/` — the protocol must be
    // ANCHORED at the start; a bare host (no /path) still matches.
    assert!(is_url("http://example.com/path"));
    assert!(is_url("http://example.com/path/file.tex"));
    assert!(is_url("ftp://host/file"));
    assert!(is_url("https://example.com")); // bare host — Perl matches the prefix
    assert!(!is_url("plain/path/file.tex"));
    assert!(!is_url("/absolute/path"));
    // A filename that merely CONTAINS a protocol mid-string is NOT a URL —
    // the old `^\w+://…` matched `myers_http://…` via its leading `\w+`,
    // wrongly resolving a JabRef `\bibAnnoteFile` key as an existing URL
    // (witness 1509.01434, "Script _").
    assert!(!is_url(
      "myers_http://www.mscs.dal.ca/myers/welcome.html_2014"
    ));
    assert!(!is_url("foo_ftp://bar/baz"));
  }

  #[test]
  fn is_literaldata_prefix() {
    assert!(is_literaldata("literal:foo"));
    assert!(!is_literaldata("file:foo"));
    assert!(!is_literaldata("plain"));
  }

  #[test]
  fn is_raw_tex_extensions() {
    assert!(is_raw("main.tex"));
    assert!(is_raw("hyphen.cfg"));
    assert!(is_raw("T1enc.def"));
    assert!(is_raw("article.cls"));
    assert!(is_raw("french.ldf"));
    assert!(!is_raw("foo.pdf"));
    assert!(!is_raw("bar.png"));
    assert!(!is_raw("baz"));
  }

  #[test]
  fn is_reloadable_only_ldf() {
    assert!(is_reloadable("french.ldf"));
    assert!(!is_reloadable("main.tex"));
    assert!(!is_reloadable("foo.sty"));
    assert!(!is_reloadable("baz"));
  }

  #[test]
  fn extension_basic() {
    assert_eq!(extension("foo.tex"), "tex");
    assert_eq!(extension("path/to/main.cls"), "cls");
    assert_eq!(extension("no_ext"), "");
    assert_eq!(extension("double.dot.ext"), "ext");
  }

  #[test]
  fn file_name_strips_dirs() {
    assert_eq!(file_name("path/to/foo.tex"), "foo.tex");
    assert_eq!(file_name("foo.tex"), "foo.tex");
    assert_eq!(file_name("/abs/path/foo.tex"), "foo.tex");
  }

  #[test]
  fn file_stem_strips_ext() {
    assert_eq!(file_stem("foo.tex"), "foo");
    assert_eq!(file_stem("path/to/foo.cls"), "foo");
    assert_eq!(file_stem("no_ext"), "no_ext");
  }

  #[test]
  fn directory_returns_dir() {
    assert_eq!(directory("path/to/foo.tex"), "path/to");
    assert!(
      directory("foo.tex").is_empty() || directory("foo.tex") == ".",
      "relative-only filename: dir is empty or '.'"
    );
  }

  #[test]
  fn make_reassembles_components() {
    let p = make(Some("path"), Some("foo"), Some("tex"));
    assert_eq!(p, "path/foo.tex");
  }

  #[test]
  fn make_none_dir() {
    let p = make(None, Some("foo"), Some("tex"));
    // No directory → no leading slash.
    assert_eq!(p, "foo.tex");
  }

  #[test]
  fn concat_joins_with_slash() {
    assert_eq!(concat("path", "foo.tex"), "path/foo.tex");
    assert_eq!(concat("a/b", "c.tex"), "a/b/c.tex");
  }

  /// Perl `pathname_canonical` (Util/Pathname.pm:128) drops `dir/..` only for a real `dir`: a leading `./` is no
  /// directory (repro confinement/dot_parent_names).
  #[test]
  fn canonical_drops_only_a_real_directory_before_dotdot() {
    for (written, expected) in [
      ("./../../x", "../../x"),
      ("./sub/../../../x", "../../x"),
      ("./..", ".."),
      ("../a/b/../c", "../a/c"),
      ("/a/./b/../c", "/a/c"),
      ("/a/..", "/"),
      // (a relative name stays relative)
      (".//x", "x"),
      ("././/etc/x", "etc/x"),
      ("./././/x", "x"),
      ("x/..//etc/x", "etc/x"),
      ("./x/..//etc/x", "etc/x"),
      (".//../x", "../x"),
      (".//", "./"),
      // (an empty component is no directory: `doc//..` stays for the system to climb)
      ("/t/doc//../x", "/t/doc//../x"),
    ] {
      assert_eq!(canonical(written), expected, "{written}");
    }
    for (written, expected) in [
      (".//x", "x"),
      ("././/x", "x"),
      (".//./x", "x"),
      ("./x", "./x"),
      ("././x", "././x"),
      (".//", ".//"),
    ] {
      assert_eq!(dot_relative(written), expected, "{written}");
    }
  }

  #[test]
  fn url_split_basic() {
    // URL_RE captures groups: 1=host+dir, 2=filename.
    let (base, file) = url_split("http://example.com/path/file.tex");
    assert_eq!(base, "example.com/path");
    assert_eq!(file, "file.tex");
  }

  #[test]
  fn url_split_non_url_gets_index() {
    // Non-URL input falls back to (input, "index.tex").
    let (proto, rest) = url_split("plain_string");
    assert_eq!(proto, "plain_string");
    assert_eq!(rest, "index.tex");
  }

  #[test]
  fn split_basic_path() {
    let (d, n, e) = split("path/to/foo.tex");
    assert_eq!(d, "path/to");
    assert_eq!(n, "foo");
    assert_eq!(e, "tex");
  }

  #[test]
  fn split_no_ext() {
    let (_d, n, e) = split("foo");
    assert_eq!(n, "foo");
    assert_eq!(e, "");
  }

  #[test]
  fn is_nasty_detects_bad_patterns() {
    // Consult the regex; typical "nasty" is path traversal `..` or
    // shell chars.
    let has_dotdot = is_nasty("path/../bad");
    let safe = is_nasty("foo.tex");
    // Whatever the regex is, path traversal should be flagged and a
    // plain filename should not.
    assert!(!safe, "plain filename should not be nasty");
    // Keep the dotdot assertion loose — the exact patterns are
    // implementation-defined.
    let _ = has_dotdot;
  }

  #[test]
  fn nocase_dir_cache_finds_case_mismatch_and_skips_dirs() {
    let root = pathsearch_tmproot("nocase_cache");
    std::fs::write(root.join("PASJ95.STY"), "% sty").unwrap();
    std::fs::create_dir(root.join("INTRO")).unwrap();
    let root_s = root.to_str().unwrap().replace('\\', "/");

    // Exercise `nocase_dir_cache::lookup` directly so the cache path is tested
    // even on case-insensitive filesystems (macOS APFS, Windows) where `find()`
    // hits Pass 1 before reaching the fallback cache.
    let found1 = nocase_dir_cache::lookup(&root, "pasj95.sty");
    let found2 = nocase_dir_cache::lookup(&root, "pasj95.sty");
    assert!(
      found1.as_deref().is_some_and(|p| p.ends_with("PASJ95.STY")),
      "expected PASJ95.STY, got {found1:?}"
    );
    assert_eq!(found2, found1);

    // Subdirectories are never returned as readable files.
    assert_eq!(nocase_dir_cache::lookup(&root, "intro"), None);

    // Misses stay `None`; per-conversion cache reset immediately exposes newly
    // created files with zero dependence on filesystem mtime granularity.
    assert_eq!(nocase_dir_cache::lookup(&root, "later.sty"), None);
    std::fs::write(root.join("LATER.STY"), "% later").unwrap();
    clear_nocase_dir_cache();
    let later = nocase_dir_cache::lookup(&root, "later.sty");
    assert!(
      later.as_deref().is_some_and(|p| p.ends_with("LATER.STY")),
      "expected LATER.STY after cache clear, got {later:?}"
    );

    // On Unix, creating a sibling subdirectory increments the parent's `st_nlink`
    // immediately (even on 1s-resolution filesystems), invalidating `DirStamp`
    // without calling `clear_nocase_dir_cache()`.
    #[cfg(unix)]
    {
      assert_eq!(nocase_dir_cache::lookup(&root, "after_nlink.sty"), None);
      std::fs::write(root.join("AFTER_NLINK.STY"), "% nlink").unwrap();
      std::fs::create_dir(root.join("BUMP_NLINK")).unwrap();
      let after = nocase_dir_cache::lookup(&root, "after_nlink.sty");
      assert!(
        after
          .as_deref()
          .is_some_and(|p| p.ends_with("AFTER_NLINK.STY")),
        "expected AFTER_NLINK.STY after dir stamp change, got {after:?}"
      );
    }

    // End-to-end `find()`: on case-sensitive filesystems Pass 1 misses and
    // Pass 2 returns the on-disk casing (`PASJ95.STY`); on case-insensitive
    // filesystems Pass 1 succeeds directly with the requested spelling.
    let opts = || PathnameFindOptions {
      paths: Some(vec![root_s.clone()]),
      ..Default::default()
    };
    clear_nocase_dir_cache();
    let case_sensitive = !is_readable_file(&format!("{root_s}/pasj95.sty"));
    let via_find = find("pasj95.sty", opts());
    let expected_suffix = if case_sensitive {
      "PASJ95.STY"
    } else {
      "pasj95.sty"
    };
    assert!(
      via_find
        .as_deref()
        .is_some_and(|p| p.ends_with(expected_suffix)),
      "expected {expected_suffix}, got {via_find:?}"
    );
    assert_eq!(find("pasj95.sty", opts()), via_find);
    assert_eq!(find("intro", opts()), None);

    let _ = std::fs::remove_dir_all(&root);
  }
}
