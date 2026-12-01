//! Guards for NASTYFIND: the file finder (`content::find_file_aux`) looks for a name holding `` ` $ ; | < > " `` as
//! pdflatex and Perl's `FindFile_aux` (Package.pm:2100-2140) look for it, and only a name with a NUL, CR or LF is never
//! looked for (repro loader/odd_character_file_names). A `|`-led name is a file's name, as in TeX without shell escape:
//! nothing runs, confined or not. Each test is skipped visibly off Unix (`<>"|` and controls are no Windows file
//! names).
use std::{fs, path::Path, process::Command};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::text,
};

const REPRO: &str =
  include_str!("../../../tools/perfect_kernel/repros/loader/odd_character_file_names.tex");

/// The repro's files (name, text) beside `main.tex`, and its decoy `../o>d/secret.tex` outside the source.
const FILES: &[(&str, &str)] = &[
  ("a>b/part.tex", "PARTTEXT\n"),
  ("a>b/chap.tex", "CHAPTEXT\n"),
  ("a>b/v.txt", "VERBTEXT\n"),
  ("a>b.sty", "\\def\\ABPKG{ABPKG-LOADED}\n"),
  ("|touch PWN3.tex", "PIPEFILE\n"),
  ("|touchPWN6.tex", "OPENINTEXT\n"),
  ("x;y.tex", "SEMITEXT\n"),
  ("x`y.tex", "BTTEXT\n"),
  ("x$y.tex", "DOLTEXT\n"),
  ("x<y.tex", "LTTEXT\n"),
  ("l\nf.tex", "LFTEXT\n"),
  ("c\rr.tex", "CRTEXT\n"),
  ("n.tex", "NULTRUNC\n"),
  ("main.tex", REPRO),
];

/// `<root>/src` holding the repro's files, the decoy beside it, and an empty `<root>/dest`.
fn tree(root: &Path) -> std::path::PathBuf {
  let src = root.join("src");
  for (name, body) in FILES {
    let path = src.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
  }
  fs::create_dir_all(root.join("o>d")).unwrap();
  fs::write(root.join("o>d/secret.tex"), "OUTSECRET\n").unwrap();
  fs::create_dir_all(root.join("dest")).unwrap();
  src
}

/// Convert `input` (with `args` first) in `root`, writing `<root>/dest/main.xml`: the log and the rows' text.
fn convert(root: &Path, args: &[&str], input: &Path) -> (String, String) {
  let log = root.join("dest/main.log");
  let run = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(args)
    .arg(input)
    .arg(format!("--dest={}", root.join("dest/main.xml").display()))
    .arg(format!("--log={}", log.display()))
    .args(["--nocomments", "--timeout=170"])
    .current_dir(root)
    .output()
    .expect("spawn latexml_oxide");
  let log = fs::read_to_string(&log)
    .unwrap_or_else(|_| panic!("no log: {}", String::from_utf8_lossy(&run.stderr)));
  let xml = fs::read_to_string(root.join("dest/main.xml")).unwrap_or_default();
  let words = text(&xml);
  let rows = words
    .find("R1[")
    .map(|start| words[start..].replace("[ ", "[").replace(" ]", "]"))
    .unwrap_or_default();
  (log, rows)
}

/// Every path below `dir` whose name holds `PWN` (a file a `touch` would have made), and whether a file outside the
/// decoy's directory holds the decoy's text.
fn traces(dir: &Path) -> (Vec<String>, bool) {
  let (mut pwn, mut leak) = (Vec::new(), false);
  for entry in fs::read_dir(dir).unwrap().flatten() {
    let path = entry.path();
    let name = entry.file_name().to_string_lossy().into_owned();
    if name.contains("PWN") && !name.ends_with(".tex") {
      pwn.push(path.display().to_string());
    }
    if path.is_dir() {
      let (inner, inner_leak) = traces(&path);
      pwn.extend(inner);
      leak |= inner_leak;
    } else if path.parent().and_then(Path::file_name) != Some("o>d".as_ref()) {
      leak |= String::from_utf8_lossy(&fs::read(&path).unwrap()).contains("OUTSECRET");
    }
  }
  (pwn, leak)
}

/// Whether this platform can hold the repro's file names; off Unix, a visible SKIP line for `test`.
fn unix_names(test: &str) -> bool {
  if cfg!(not(unix)) {
    eprintln!("SKIP {test}: the repro's file names hold characters Windows forbids");
  }
  cfg!(unix)
}

/// The rows a confined or unconfined run reads: every name inside the source is read as pdflatex reads it (a quoted
/// name with blanks inside its quotes too, R16); R12 is `dist`, R15 `r15`.
fn rows(dist: &str, r15: &str) -> String {
  format!(
    "R1[PARTTEXT] R2[Y] R3[ABPKG-LOADED] R4[PIPEFILE] R5[] R6[OPENINTEXT] R7[] R8[SEMITEXT][BTTEXT][DOLTEXT][LTTEXT] \
     R9[PARTTEXT] R10[CHAPTEXT] R11[VERBTEXT] R12[{dist}] R13[Y] R14[N][N][N] R15{r15} \
     R16[Y][Y][PARTTEXT][SEMITEXT][SEMITEXT] end"
  )
}

/// Whether kpathsea's `$TEXMFDIST` holds the LaTeX base, which R12 asks for (Y in a TeX Live tree).
fn texmfdist_has_base() -> bool {
  Command::new("kpsewhich")
    .arg("-var-value=TEXMFDIST")
    .output()
    .ok()
    .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
    .is_some_and(|dist| {
      !dist.is_empty() && Path::new(&dist).join("tex/latex/base/article.cls").exists()
    })
}

/// Unconfined, every odd name is read as pdflatex reads it (the repro's oracle line): `\input`, `\IfFileExists` (a
/// quoted name too), `\usepackage`, `\InputIfFileExists`, `\include`, `\verbatiminput`, a `|`-led `\input` and
/// `\openin` read as files, a `$TEXMFDIST` name kpathsea expands, and a quoted name whose quotes hold a leading or
/// trailing blank (R16: l3file strips the quotes, then trims); only the LF, NUL and CR names (R14) are not looked for.
/// No error, no warning, and no `touch` ran.
#[test]
fn batchnastyfind_odd_character_names_are_found_as_pdflatex_finds_them() {
  if !unix_names("batchnastyfind_odd_character_names_are_found_as_pdflatex_finds_them") {
    return;
  }
  let root = tempfile::tempdir().unwrap();
  let r = root.path();
  let src = tree(r);
  let (log, rows) = convert(r, &[], &src.join("main.tex"));
  let dist = if texmfdist_has_base() { "Y" } else { "N" };
  assert_eq!(rows, self::rows(dist, "[Y][OUTSECRET]"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(traces(r).0, Vec::<String>::new(), "{log}");
}

/// Confined (an archive input, `--paranoid-input`), every odd name inside the source is read as unconfined
/// (`confinement::read_allowed` judges a name by its place, not its spelling), nothing runs, kpathsea is not asked for
/// the `$TEXMFDIST` name (R12, `confinement::kpse_name_ok`), the LF, NUL and CR names are not looked for, and the odd
/// `../` name is refused — a test with a Warning, a read with an Error and the read's `missing_file` — with no other
/// diagnostic and no decoy text in any output.
#[test]
fn batchnastyfind_confined_odd_names_run_nothing_and_stay_in_the_roots() {
  if !unix_names("batchnastyfind_confined_odd_names_run_nothing_and_stay_in_the_roots") {
    return;
  }
  for mode in ["archive", "paranoid"] {
    let root = tempfile::tempdir().unwrap();
    let r = root.path();
    let src = tree(r);
    // (an archive is unpacked into a temp dir of its own: its `../` reaches the decoy through the system root)
    let up = if mode == "archive" {
      format!(
        "{}{}/",
        "../".repeat(16),
        r.to_string_lossy().trim_start_matches('/')
      )
    } else {
      "../".to_string()
    };
    let (input, args): (_, &[&str]) = if mode == "archive" {
      let zip = r.join("paper.zip");
      let mut out = zip::ZipWriter::new(fs::File::create(&zip).unwrap());
      for (name, body) in FILES {
        let body = body.replace("../o>d/", &format!("{up}o>d/"));
        out
          .start_file(*name, zip::write::SimpleFileOptions::default())
          .unwrap();
        std::io::Write::write_all(&mut out, body.as_bytes()).unwrap();
      }
      out.finish().unwrap();
      fs::remove_dir_all(&src).unwrap();
      (zip, &[])
    } else {
      (src.join("main.tex"), &["--paranoid-input"])
    };
    let (log, rows) = convert(r, args, &input);
    assert_eq!(rows, self::rows("N", "[N][]"), "{mode}:\n{log}");
    let diagnostics: Vec<&str> = log
      .lines()
      .filter(|line| {
        ["Error:", "Warning:", "Fatal:"]
          .iter()
          .any(|kind| line.starts_with(kind))
      })
      .map(|line| line.split(' ').next().unwrap())
      .collect();
    assert_eq!(
      diagnostics,
      [
        format!("Warning:refused_file:{up}o>d/secret.tex"),
        format!("Error:refused_file:{up}o>d/secret"),
        format!("Error:missing_file:{up}o>d/secret")
      ],
      "{mode}:\n{log}"
    );
    assert_eq!(traces(r).0, Vec::<String>::new(), "{mode}:\n{log}");
    assert!(!traces(&r.join("dest")).1, "{mode}:\n{log}");
  }
}
