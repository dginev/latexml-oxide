//! Test requirements: Perl's `check_requirements` (`LaTeXML/lib/LaTeXML/Util/Test.pm:82-117`), shared by the
//! `tex_tests!` fixture harness and the guard tests. A test whose requirement the host TeX tree does not meet is
//! skipped VISIBLY: Perl's `Skip:` message on stderr and one `<test>\t<reason>` line in the skip log.

use std::{io::Write, path::PathBuf};

use latexml_core::util::pathname;

/// What a test needs from the host: Perl's `requires` value, in any of its three forms (a file, a list of files,
/// or `{packages => …, texlive_min => N, env => VAR}`), plus programs on `PATH` (a Rust addition: `jing`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Requirements<'a> {
  /// Files found through the engine's own kpathsea lookup, else a find from the working directory. `siunitx.sty+layer`:
  /// a release our layer over it can be laid on ([`layer_missing`]); `siunitx.sty:\duration`: one whose text holds that
  /// (`siunitx.sty:!\duration`: does not).
  pub packages:       &'a [&'a str],
  /// Programs found on `PATH`.
  pub programs:       &'a [&'a str],
  /// The minimal TeX Live year (0: any); the host year is `LATEXML_TEST_TEXLIVE` or the engine's detected year.
  pub texlive_min:    u32,
  /// An environment variable that must be set (Perl's CI-only tests, `env => 'CI'`).
  pub env:            Option<&'a str>,
  /// A latex kernel dump on disk ([`super::dump_available`]): without one the engine raw-loads the kernel and the
  /// error landscape is the raw load's, not the test's.
  pub format_dump:    bool,
  /// The fixture's golden for a newer package ([`GoldenVariant`]).
  pub golden_variant: Option<GoldenVariant<'a>>,
}

/// A fixture's golden `<name>.<variant>.xml`, compared instead of `<name>.xml` where the installed `file`'s text
/// satisfies `applies`: a package release whose output really changed (pdflatex agrees), not a code divergence.
#[derive(Debug, Clone, Copy)]
pub struct GoldenVariant<'a> {
  pub variant: &'a str,
  pub file:    &'a str,
  pub applies: fn(&str) -> bool,
}

impl<'a> Requirements<'a> {
  /// The files `packages` (Perl's scalar and list forms).
  pub const fn packages(packages: &'a [&'a str]) -> Self {
    Requirements {
      packages,
      programs: &[],
      texlive_min: 0,
      env: None,
      format_dump: false,
      golden_variant: None,
    }
  }
  /// Also require the programs `programs` on `PATH`.
  pub const fn programs(self, programs: &'a [&'a str]) -> Self { Requirements { programs, ..self } }
  /// Also require TeX Live `year` or later.
  pub const fn texlive_min(self, year: u32) -> Self { Requirements { texlive_min: year, ..self } }
  /// Also require the environment variable `var` to be set.
  pub const fn env(self, var: &'a str) -> Self { Requirements { env: Some(var), ..self } }
  /// Also require a latex kernel dump on disk.
  pub const fn format_dump(self) -> Self { Requirements { format_dump: true, ..self } }
  /// Compare the golden `<name>.<variant>.xml` where the installed `file`'s text satisfies `applies`.
  pub const fn golden_variant(
    self,
    variant: &'a str,
    file: &'a str,
    applies: fn(&str) -> bool,
  ) -> Self {
    Requirements {
      golden_variant: Some(GoldenVariant { variant, file, applies }),
      ..self
    }
  }

  /// Why `test` cannot run here, in Perl's words; `None` when every requirement is met. Perl's order: the packages,
  /// (the programs,) then `texlive_min`, then `env`.
  pub fn unmet(&self, test: &str) -> Option<String> {
    for file in self.packages {
      if let Some((name, code)) = file.split_once(':') {
        let (code, wanted) = code
          .strip_prefix('!')
          .map_or((code, true), |code| (code, false));
        assert!(!code.is_empty(), "`{file}` names no code");
        let Some(text) = super::kpse_text(name) else {
          return Some(format!("Missing requirement {name} for {test}"));
        };
        if text.contains(code) != wanted {
          let has = if wanted { "lacks" } else { "has" };
          return Some(format!("The installed {name} {has} {code}, for {test}"));
        }
        continue;
      }
      let name = file.strip_suffix(LAYER).unwrap_or(file);
      assert!(
        !name.contains('+'),
        "`{file}` is no requirement: a file, or a file with {LAYER}"
      );
      if !file_available(name) {
        return Some(format!("Missing requirement {name} for {test}"));
      }
      if name != *file
        && let Some(why) = layer_missing(name)
      {
        return Some(format!("No layer over {name} for {test}: {why}"));
      }
    }
    if let Some(program) = self
      .programs
      .iter()
      .find(|program| !program_available(program))
    {
      return Some(format!("Missing program {program} for {test}"));
    }
    if self.texlive_min > 0 && texlive_version() < self.texlive_min {
      return Some(format!(
        "Minimal texlive {} requirement not met for {test}",
        self.texlive_min
      ));
    }
    if let Some(var) = self.env
      && std::env::var_os(var).is_none_or(|value| value.is_empty())
    {
      return Some(format!(
        "{test} is only checked in continuous integration. (set {var}=true)"
      ));
    }
    if self.format_dump && !super::dump_available() {
      return Some(format!(
        "No latex kernel dump for {test} (run tools/make_formats.sh)"
      ));
    }
    None
  }

  /// True when `test` may run; otherwise records the skip ([`skip`]) and returns false.
  pub fn check(&self, test: &str) -> bool {
    match self.unmet(test) {
      None => true,
      Some(reason) => {
        skip(test, &reason);
        false
      },
    }
  }

  /// [`Requirements::check`] for the running `#[test]`, named by its thread.
  pub fn met(&self) -> bool { self.check(&current_test_name()) }
}

/// The guard form: `if !check_requirements(&["tcolorbox.sty"]) { return; }` skips the running test, visibly, when a file
/// is missing from the host TeX tree.
pub fn check_requirements(files: &[&str]) -> bool { Requirements::packages(files).met() }

/// [`check_requirements`] for a test that needs several load sets ([`loads`]): `check_all_requirements(&[loads::PSTRICKS, &["x.sty"]])`.
pub fn check_all_requirements(sets: &[&[&str]]) -> bool {
  let files: Vec<&str> = sets.iter().flat_map(|set| set.iter().copied()).collect();
  check_requirements(&files)
}

/// The jing program the schema guards validate with ([`super::rng_error_count`]).
pub const JING: Requirements<'static> = Requirements::packages(&[]).programs(&["jing"]);

/// The fixture directories' `requires` tables that more than one harness reads: the `tex_tests!` binary and the
/// streaming sweep (`tests/streaming_sweep`) of the same directory, keyed by the directory.
pub mod fixtures {
  use super::{RequirementTable, Requirements, loads};

  /// Perl t/50_structure.t, without glossary's `env => 'CI'`: the local gates run it too.
  pub static STRUCTURE: &RequirementTable = &[
    ("amsarticle", Requirements::packages(&["amsart.cls"])),
    ("csquotes", Requirements::packages(&["csquotes.sty"])),
    (
      "figure_grids",
      Requirements::packages(&["graphicx.sty"]).texlive_min(2021),
    ),
    (
      "glossary",
      Requirements::packages(loads::GLOSSARIES).texlive_min(2016),
    ),
  ];

  /// `tests/cluster_regressions`, whose fixtures 06_cluster_regressions and its guards convert one by one.
  pub static CLUSTER_REGRESSIONS: &RequirementTable = &[
    (
      "glossaries_field_markup",
      Requirements::packages(loads::GLOSSARIES),
    ),
    (
      "newpsobject_forward",
      Requirements::packages(loads::PSTRICKS),
    ),
  ];

  /// `tests/fonts` (Perl t/22_fonts.t): tipa with its tone and extraipa options (LaTeXML PR 2896's t/fonts/tipa).
  pub static FONTS: &RequirementTable = &[(
    "tipa",
    Requirements::packages(&[
      "tipa.sty",
      "t3enc.def",
      "tone.sty",
      "extraipa.sty",
      "tipx.sty",
    ]),
  )];

  /// The table of fixture directory `dir` (`tests/structure`), if it has one here.
  pub fn table(dir: &str) -> Option<&'static RequirementTable> {
    match dir.trim_end_matches('/') {
      "tests/fonts" => Some(FONTS),
      "tests/structure" => Some(STRUCTURE),
      "tests/cluster_regressions" => Some(CLUSTER_REGRESSIONS),
      _ => None,
    }
  }
}

/// Load sets the guards share: a package's own file and the files it loads from other distribution packages, so a
/// partial TeX Live (Debian's split `texlive-*` packages, CI's apt set) that ships one without the other skips the
/// test instead of failing it (CIF0, 2026-11-13).
pub mod loads {
  /// glossaries (texlive-latex-extra) loads tracklang (texlive-plain-generic).
  pub const GLOSSARIES: &[&str] = &["glossaries.sty", "tracklang.sty"];
  /// glossaries-extra over [`GLOSSARIES`].
  pub const GLOSSARIES_EXTRA: &[&str] =
    &["glossaries-extra.sty", "glossaries.sty", "tracklang.sty"];
  /// datatool (texlive-latex-extra) loads tracklang (texlive-plain-generic).
  pub const DATATOOL: &[&str] = &["datatool.sty", "tracklang.sty"];
  /// pstricks.sty and the generic core it inputs (texlive-pstricks).
  pub const PSTRICKS: &[&str] = &["pstricks.sty", "pstricks.tex", "pst-xkey.tex"];
  /// tipa and its T3 encoding (tipa).
  pub const TIPA: &[&str] = &["tipa.sty", "t3enc.def"];
  /// expkv (texlive-plain-generic).
  pub const EXPKV: &[&str] = &["expkv.sty"];
  /// listofitems (texlive-plain-generic).
  pub const LISTOFITEMS: &[&str] = &["listofitems.sty", "listofitems.tex"];
  /// The LY1 encoding (texlive-fonts-extra).
  pub const LY1: &[&str] = &["ly1enc.def"];
  /// The T4 encoding (texlive-lang-other).
  pub const T4: &[&str] = &["t4enc.def"];
  /// The T5 encoding (texlive-lang-other).
  pub const T5: &[&str] = &["t5enc.def"];
  /// The LAE encoding (texlive-lang-arabic).
  pub const LAE: &[&str] = &["laeenc.def"];
  /// fourier (texlive-fonts-extra) loads fourier-orns.
  pub const FOURIER: &[&str] = &["fourier.sty", "fourier-orns.sty"];
  /// newtxsf (texlive-fonts-extra).
  pub const NEWTXSF: &[&str] = &["newtxsf.sty"];
  /// feynmf and feynmp (Debian's separate `feynmf` package).
  pub const FEYNMF: &[&str] = &["feynmf.sty", "feynmp.sty"];
}

/// `% requires: siunitx.sty+layer`: the package, and our layer over its own code.
const LAYER: &str = "+layer";

/// What keeps our layer off the installed release of `package`, naming what the layer uses and it lacks.
fn layer_missing(package: &str) -> Option<String> {
  match package {
    "siunitx.sty" => latexml_package::package::siunitx_sty::missing_in_the_tree(),
    _ => panic!("no layer of ours stands over {package}"),
  }
}

/// Perl's `pathname_kpsewhich($reqmt) || pathname_find($reqmt)`, through the lookup the conversion itself uses.
pub fn file_available(file: &str) -> bool {
  pathname::kpsewhich(&[file]).is_some()
    || pathname::find(file, pathname::PathnameFindOptions::default()).is_some()
}

/// An executable `program` (or `program.exe`) in a `PATH` directory.
pub fn program_available(program: &str) -> bool {
  let Some(path) = std::env::var_os("PATH") else {
    return false;
  };
  std::env::split_paths(&path).any(|dir| {
    [program.to_string(), format!("{program}.exe")]
      .iter()
      .any(|name| dir.join(name).is_file())
  })
}

/// Perl's `texlive_version`: `LATEXML_TEST_TEXLIVE`, else the host TeX Live year the engine resolves its dumps by,
/// else 0.
pub fn texlive_version() -> u32 {
  std::env::var("LATEXML_TEST_TEXLIVE")
    .ok()
    .and_then(|year| year.trim().parse().ok())
    .or_else(latexml_engine::dump_paths::detect_ambient_texlive_year)
    .unwrap_or(0)
}

/// Record a skipped test: Perl's `diag("Skip: …")` on stderr and one line in [`skip_log_path`]. The only writer of
/// the skip log.
pub fn skip(test: &str, reason: &str) {
  eprintln!("Skip: {reason}");
  let line = format!("{test}\t{reason}\n");
  let path = skip_log_path();
  // One `write_all` of one line on an O_APPEND file: nextest's concurrent test processes do not interleave.
  let written = std::fs::OpenOptions::new()
    .create(true)
    .append(true)
    .open(&path)
    .and_then(|mut log| log.write_all(line.as_bytes()));
  if let Err(err) = written {
    eprintln!("Skip log {}: {err}", path.display());
  }
}

/// `LATEXML_TEST_SKIP_LOG`, else `test-skips.log` in the cargo target directory of the running test binary
/// (`<target>/<profile>/deps/<binary>`), else in the temporary directory.
pub fn skip_log_path() -> PathBuf {
  #[cfg(test)]
  if let Some(path) = tests::LOG_OVERRIDE.with(|cell| cell.borrow().clone()) {
    return path;
  }
  if let Some(path) = std::env::var_os("LATEXML_TEST_SKIP_LOG") {
    return PathBuf::from(path);
  }
  std::env::current_exe()
    .ok()
    .and_then(|exe| {
      let deps = exe.parent()?;
      (deps.file_name()? == "deps").then(|| {
        deps
          .parent()?
          .parent()
          .map(|target| target.join("test-skips.log"))
      })?
    })
    .unwrap_or_else(|| std::env::temp_dir().join("latexml-test-skips.log"))
}

/// The running `#[test]`'s path (`module::test`): libtest names each test's thread after it.
pub fn current_test_name() -> String {
  std::thread::current()
    .name()
    .unwrap_or("<unnamed test>")
    .to_string()
}

/// The fixture harness's table: Perl's `requires => {name => …, '*' => …}`, a test's own key and `'*'` (every
/// test of the directory).
pub type RequirementTable = [(&'static str, Requirements<'static>)];

/// The golden variant fixture `name` of `table` compares here ([`Requirements::golden_variant`]), if any.
pub fn golden_variant(name: &str, table: Option<&RequirementTable>) -> Option<&'static str> {
  table
    .into_iter()
    .flatten()
    .filter(|(key, _)| *key == "*" || *key == name)
    .filter_map(|(_, reqs)| reqs.golden_variant)
    .find(|golden| super::kpse_text(golden.file).is_some_and(|text| (golden.applies)(&text)))
    .map(|golden| golden.variant)
}

/// The local directory of the third-party files the guards read but the repository does not hold (whole or large
/// copies of packages and classes, a full paper: DG 2026-12-17), each at its repository path beneath it.
pub const VENDORED_FIXTURES_VAR: &str = "LATEXML_VENDORED_FIXTURES";

/// The texts of the third-party fixture files at repository paths `paths` (`tools/perfect_kernel/repros/…`), read from
/// `$LATEXML_VENDORED_FIXTURES/<path>`, else `<workspace>/background/vendored-fixtures/<path>`. With neither directory
/// (CI, a fresh checkout) the running test is skipped visibly ([`skip`]) and None is returned; a chosen directory
/// missing a file fails the test with the path, as it was meant to run.
pub fn vendored_fixtures<const N: usize>(paths: [&str; N]) -> Option<[String; N]> {
  let default = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../background/vendored-fixtures");
  read_vendored(
    vendored_root(std::env::var_os(VENDORED_FIXTURES_VAR), default),
    paths,
  )
}

/// [`vendored_fixtures`]'s directory: `var` when set and not empty, else `default` when it is a directory.
fn vendored_root(var: Option<std::ffi::OsString>, default: PathBuf) -> Option<PathBuf> {
  var
    .filter(|dir| !dir.is_empty())
    .map(PathBuf::from)
    .or_else(|| default.is_dir().then_some(default))
}

/// [`vendored_fixtures`] from the directory `root`, if any.
fn read_vendored<const N: usize>(root: Option<PathBuf>, paths: [&str; N]) -> Option<[String; N]> {
  let Some(root) = root else {
    skip(
      &current_test_name(),
      &format!(
        "local third-party fixture {} not here: set {VENDORED_FIXTURES_VAR} or provide \
         background/vendored-fixtures/ (docs/ENVIRONMENT.md)",
        paths.join(", ")
      ),
    );
    return None;
  };
  Some(paths.map(|path| {
    let file = root.join(path);
    std::fs::read_to_string(&file).unwrap_or_else(|err| {
      panic!(
        "third-party fixture {path} in {}: {}: {err}",
        root.display(),
        file.display()
      )
    })
  }))
}

/// The texts of the TeX tree's documentation files `names` (`kpsewhich -format=doc`), when it has every one; else
/// [`vendored_fixtures`] of `<vendored_dir>/<name>`, which skips the test visibly without the local directory.
pub fn doc_fixtures<const N: usize>(names: [&str; N], vendored_dir: &str) -> Option<[String; N]> {
  let found: Vec<String> = names
    .iter()
    .filter_map(|name| {
      let out = pathname::tex_tool_command("kpsewhich")
        .args(["-format=doc", name])
        .output()
        .ok()?;
      let path = String::from_utf8(out.stdout).ok()?.trim().to_string();
      std::fs::read_to_string(path).ok()
    })
    .collect();
  if let Ok(texts) = <[String; N]>::try_from(found) {
    return Some(texts);
  }
  let paths = names.map(|name| format!("{vendored_dir}/{name}"));
  vendored_fixtures(paths.each_ref().map(String::as_str))
}

/// Perl's `check_requirements($test, 1, $$requires{'*'}, $$requires{$name})` for fixture `name` of `dirpath`.
pub fn check_table(dirpath: &str, name: &str, table: Option<&RequirementTable>) -> bool {
  let test = format!("{dirpath}/{name}");
  table
    .into_iter()
    .flatten()
    .filter(|(key, _)| *key == "*" || *key == name)
    .all(|(_, reqs)| reqs.check(&test))
}

#[cfg(test)]
mod tests {
  use std::cell::RefCell;

  use super::*;

  // Each row writes its skips to its own log, so the rows run in parallel.
  fn with_log(tag: &str, run: impl FnOnce() -> bool) -> (bool, String) {
    let path =
      std::env::temp_dir().join(format!("latexml-req-test-{}-{tag}.log", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let ran = LOG_OVERRIDE.with(|cell| {
      *cell.borrow_mut() = Some(path.clone());
      let ran = run();
      *cell.borrow_mut() = None;
      ran
    });
    let log = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    (ran, log)
  }

  thread_local! {
    pub(super) static LOG_OVERRIDE: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
  }

  #[test]
  fn requirement_forms() {
    const PRESENT: &str = "article.cls";
    const ABSENT: &str = "no-such-package-req1.sty";
    let (present, absent) = (PRESENT, ABSENT);
    if !file_available(present) {
      skip(
        "requirement_forms",
        "Missing requirement article.cls (no TeX tree)",
      );
      return;
    }
    let year = texlive_version();
    let rows: &[(&str, Requirements, Option<String>)] = &[
      ("file present", Requirements::packages(&[PRESENT]), None),
      (
        "file absent",
        Requirements::packages(&[ABSENT]),
        Some(format!("Missing requirement {absent} for t")),
      ),
      (
        "list, first absent wins",
        Requirements::packages(&[PRESENT, ABSENT, "also-absent.sty"]),
        Some(format!("Missing requirement {absent} for t")),
      ),
      (
        "texlive_min met",
        Requirements::packages(&[PRESENT]).texlive_min(year),
        None,
      ),
      (
        "texlive_min unmet",
        Requirements::packages(&[PRESENT]).texlive_min(year + 1),
        Some(format!(
          "Minimal texlive {} requirement not met for t",
          year + 1
        )),
      ),
      ("env set", Requirements::default().env("PATH"), None),
      (
        "program present",
        Requirements::default().programs(&["cargo"]),
        None,
      ),
      (
        "program absent",
        Requirements::packages(&[PRESENT]).programs(&["no-such-program-req1"]),
        Some("Missing program no-such-program-req1 for t".into()),
      ),
      (
        "env unset",
        Requirements::default().env("LATEXML_REQ1_UNSET_VAR"),
        Some(
          "t is only checked in continuous integration. (set LATEXML_REQ1_UNSET_VAR=true)".into(),
        ),
      ),
      (
        "packages before texlive_min",
        Requirements::packages(&[ABSENT]).texlive_min(year + 1),
        Some(format!("Missing requirement {absent} for t")),
      ),
    ];
    for (label, reqs, expected) in rows {
      assert_eq!(&reqs.unmet("t"), expected, "{label}");
    }
  }

  #[test]
  fn a_skip_is_logged_and_a_met_requirement_runs() {
    const ABSENT: &str = "no-such-package-req1.sty";
    let absent = ABSENT;
    let (ran, log) = with_log("skip", || {
      Requirements::packages(&[ABSENT]).check("dir/name")
    });
    assert!(!ran);
    assert_eq!(
      log,
      format!("dir/name\tMissing requirement {absent} for dir/name\n")
    );

    let (ran, log) = with_log("met", || Requirements::default().check("dir/name"));
    assert!(ran);
    assert_eq!(log, "");

    // The table: `'*'` and the test's own key both apply; another test's key does not.
    let table: &RequirementTable = &[
      ("*", Requirements::packages(&[])),
      (
        "other",
        Requirements::packages(&["no-such-package-req1.sty"]),
      ),
      (
        "name",
        Requirements::default().env("LATEXML_REQ1_UNSET_VAR"),
      ),
    ];
    let (ran, log) = with_log("table", || check_table("dir", "name", Some(table)));
    assert!(!ran);
    assert_eq!(
      log,
      "dir/name\tdir/name is only checked in continuous integration. (set LATEXML_REQ1_UNSET_VAR=true)\n"
    );
    let (ran, _) = with_log("table-other", || check_table("dir", "third", Some(table)));
    assert!(ran);
  }

  /// The variable wins over the workspace directory; without either the test is skipped visibly; a chosen directory
  /// missing the file fails with its path.
  #[test]
  fn vendored_fixtures_resolve_skip_or_fail() {
    let dir = tempfile::tempdir().expect("tempdir");
    let (var_dir, default_dir) = (dir.path().join("var"), dir.path().join("default"));
    for (root, text) in [
      (&var_dir, "from the variable"),
      (&default_dir, "the default"),
    ] {
      std::fs::create_dir_all(root.join("tools/x")).expect("mkdir");
      std::fs::write(root.join("tools/x/a.sty"), text).expect("write");
    }
    let absent = dir.path().join("absent");
    let rows = [
      (
        Some(var_dir.clone().into_os_string()),
        default_dir.clone(),
        Some(&var_dir),
      ),
      (Some("".into()), default_dir.clone(), Some(&default_dir)),
      (None, default_dir.clone(), Some(&default_dir)),
      (None, absent.clone(), None),
    ];
    for (var, default, expected) in rows {
      assert_eq!(vendored_root(var, default).as_ref(), expected);
    }
    let mut texts = None;
    let (_, log) = with_log("vendored", || {
      texts = read_vendored(Some(var_dir.clone()), ["tools/x/a.sty"]);
      true
    });
    assert_eq!(texts, Some(["from the variable".to_string()]));
    assert_eq!(log, "");
    let (_, log) = with_log("vendored-skip", || {
      texts = read_vendored(None, ["tools/x/a.sty"]);
      true
    });
    assert_eq!(texts, None);
    assert!(
      log.ends_with(
        "\tlocal third-party fixture tools/x/a.sty not here: set LATEXML_VENDORED_FIXTURES or provide \
         background/vendored-fixtures/ (docs/ENVIRONMENT.md)\n"
      ),
      "{log}"
    );
    let wrong = std::panic::catch_unwind(|| read_vendored(Some(absent.clone()), ["tools/x/a.sty"]))
      .expect_err("a chosen directory missing the file fails");
    let message = wrong.downcast_ref::<String>().expect("panic message");
    assert!(
      message.contains(&absent.join("tools/x/a.sty").display().to_string()),
      "{message}"
    );
  }
}
