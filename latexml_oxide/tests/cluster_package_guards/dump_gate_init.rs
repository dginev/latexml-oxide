//! The format-dump gate (CLAUDE.md parity rule 4; release-dumps.yml runs each
//! init under `LATEXML_INIT_DEBUG=1` and fails on any `Error:`/`Fatal:`):
//! `--init=plain.tex` and `--init=latex.ltx` complete with ZERO errors. Six
//! `\errmessage`s always fired in the latex init and surfaced once
//! `\errmessage` became an Error (batch 56g, KPE #195):
//! - latex.ltx:98-101 (ltdirchk) "LaTeX must be made using an initex with no
//!   format preloaded" — `{` was at catcode 1, where initex has 12 (tex.web §232);
//!   `ini_tex.rs` now reads the format with both braces at 12;
//! - fontmath.ltx:423 "Command `\sqrtsign' already defined" — `\radical` was
//!   undefined (Perl TeX_Math.pool.ltxml:28), so `\DeclareMathRadical`'s
//!   `\let\sqrtsign\radical` + `\meaning` test failed; `tex_math.rs` defines it,
//!   building the radical through the private `\lx@radical@sqrt`;
//! - latex.ltx:19582-19585 "Control sequence \CurrentFile… already defined" ×4 —
//!   Base defined the `\CurrentFile` family (RUST-ONLY); latex.ltx owns it now.
//!
//! The latex init takes ~23 s in the `test` profile (~28 s in `ci`, ~160 s at
//! opt-level 0 throughout). Repros:
//! `tools/perfect_kernel/repros/singletons/radical_{is_a_primitive_radical,let_sqrt}.tex`,
//! `tools/perfect_kernel/repros/loader/current_file_*.tex`,
//! `tools/perfect_kernel/repros/loader/nodump_latex_branch.tex`.
use std::{path::Path, process::Command};

use latexml::util::test::assert_element;
use latexml_core::util::pathname::same_file;

use super::perfect_kernel_batch46::{convert, error_count, warning_count};

/// release-dumps.yml's gate: `grep -acE '^(Error|Fatal):'` over the init log.
fn init_error_count(log: &str) -> usize {
  log
    .lines()
    .filter(|l| l.starts_with("Error:") || l.starts_with("Fatal:"))
    .count()
}

/// A catcode record for `{` or `}` in a dump (`C<TAB>{<TAB>CC<TAB>n`): the
/// format is read with both at 12, so any record would mean they leaked.
fn brace_catcode_records(dump: &str) -> Vec<&str> {
  dump
    .lines()
    .filter(|l| l.starts_with("C\t{\t") || l.starts_with("C\t}\t"))
    .collect()
}

/// Run `latexml_oxide --init=<init>` in a tempdir, as release-dumps.yml does
/// (`LATEXML_INIT_DEBUG=1` keeps every diagnostic visible), writing the dump to
/// `--dest`. Returns (ANSI-stripped stderr+stdout, dump text).
fn run_init(init: &str) -> (String, String) { run_init_with(init, &[]) }

/// [`run_init`] with extra child-process environment (a `TEXINPUTS` shadow).
fn run_init_with(init: &str, env: &[(&str, String)]) -> (String, String) {
  let workdir = tempfile::tempdir().expect("create tempdir");
  let (success, log, dump) = run_init_in(workdir.path(), init, env);
  assert!(success, "--init={init} failed\n{log}");
  (log, dump.unwrap_or_default())
}

/// `latexml_oxide --init=<init>` in `workdir` under `LATEXML_INIT_DEBUG=1`, the dump to `workdir/format.dump.txt`.
/// Returns (exit success, ANSI-stripped stderr+stdout, the dump file's text if there is one).
fn run_init_in(
  workdir: &Path,
  init: &str,
  env: &[(&str, String)],
) -> (bool, String, Option<String>) {
  let bin = env!("CARGO_BIN_EXE_latexml_oxide");
  assert!(Path::new(bin).is_file(), "binary not staged at {bin}");
  let dest = workdir.join("format.dump.txt");
  let output = Command::new(bin)
    .arg(format!("--init={init}"))
    .arg(format!("--dest={}", dest.display()))
    .env("LATEXML_INIT_DEBUG", "1")
    .envs(env.iter().map(|(key, value)| (key, value)))
    .current_dir(workdir)
    .output()
    .expect("spawn latexml_oxide --init");
  let log = format!(
    "{}{}",
    String::from_utf8_lossy(&output.stderr),
    String::from_utf8_lossy(&output.stdout)
  )
  .replace('\u{1b}', "");
  (
    output.status.success(),
    log,
    std::fs::read_to_string(&dest).ok(),
  )
}

/// The `Error:` and `Fatal:` lines of an init log, counted apart.
fn errors_and_fatals(log: &str) -> (usize, Vec<&str>) {
  let errors = log.lines().filter(|l| l.starts_with("Error:")).count();
  (
    errors,
    log.lines().filter(|l| l.starts_with("Fatal:")).collect(),
  )
}

/// Convert `tex` with the CLI binary in a tempdir, with no preload (so a document without `\documentclass` stays plain
/// TeX), the given `--timeout` and extra child-process environment: a process of its own for the `LATEXML_NODUMP`
/// caller, as the dump-or-raw `LoadFormat` branch is chosen once per process (a process-once `LazyLock`, plain_dump.rs,
/// latex.rs). Returns (exit success, ANSI-stripped stderr, XML).
fn convert_cli(tex: &str, timeout: u32, env: &[(&str, &str)]) -> (bool, String, String) {
  let bin = env!("CARGO_BIN_EXE_latexml_oxide");
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join("t.tex"), tex).expect("write t.tex");
  let output = Command::new(bin)
    .args(["t.tex", "--dest", "t.xml", "--nocomments"])
    .arg(format!("--timeout={timeout}"))
    .envs(env.iter().copied())
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  let xml = std::fs::read_to_string(workdir.path().join("t.xml")).unwrap_or_default();
  (output.status.success(), stderr, xml)
}

fn has_record(dump: &str, record: &str) -> bool { dump.lines().any(|line| line == record) }

/// The latex init: zero errors, and the dump carries latex.ltx's own state —
/// `\sqrtsign` as `\DeclareMathRadical` builds it (latex.ltx:13683, what
/// pdflatex's `\meaning` shows), expl3's `\tex_radical:D` alias, and the four
/// `\CurrentFile` token lists empty (Perl blib latex_dump.pool.ltxml:2716-2719)
/// — and no brace catcode, which latex.ltx:102-103 restores.
#[test]
fn latex_ltx_init_has_zero_errors() {
  let (log, dump) = run_init("latex.ltx");
  assert_eq!(init_error_count(&log), 0, "{log}");
  assert!(!dump.is_empty(), "no dump written\n{log}");
  assert_eq!(brace_catcode_records(&dump), Vec::<&str>::new());
  for record in [
    "M\t\\sqrtsign\tE\t\\sqrtsign\t0\t\t16:\\radical,12:\",12:2,12:7,12:0,12:3,12:7,12:0,16:\\relax\t\t",
    "M\t\\tex_radical:D\tPA\t\\radical",
    "M\t\\CurrentFile\tE\t\\CurrentFile\t0\t\t\t\t",
    "M\t\\CurrentFilePath\tE\t\\CurrentFilePath\t0\t\t\t\t",
    "M\t\\CurrentFileUsed\tE\t\\CurrentFileUsed\t0\t\t\t\t",
    "M\t\\CurrentFilePathUsed\tE\t\\CurrentFilePathUsed\t0\t\t\t\t",
  ] {
    assert!(has_record(&dump, record), "dump lacks record {record:?}");
  }
}

/// The tree's path of `name`, by `kpsewhich`.
fn kpsewhich(name: &str) -> Option<String> {
  Command::new("kpsewhich")
    .arg(name)
    .output()
    .ok()
    .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
    .filter(|path| !path.is_empty())
}

/// A tree whose glyphtounicode.tex ends with `\input glyphtounicode-cmex` (TeX Live configured for pdfTeX's math-text
/// extraction, issue 1277) builds the latex format: `\pdftexrevision` is the tree's pdfTeX, so latex.ltx:22153-22166
/// reads the file by `\input`, not inside the `\edef` of its pre-1.40.22 branch, where LaTeX's `\input` breaks (pdftex
/// at revision 19 errs the same). Red (MAINDEC09d): Errors from "Argument of \@iinput has an extra }", then
/// Fatal:oom. The file is a copy ahead of the tree's on `TEXINPUTS`; skipped where the tree has none of the two files.
#[test]
fn latex_ltx_init_reads_a_glyphtounicode_that_inputs_another() {
  let (Some(glyphs), Some(_)) = (
    kpsewhich("glyphtounicode.tex"),
    kpsewhich("glyphtounicode-cmex.tex"),
  ) else {
    latexml::util::test::skip_this(
      "this TeX tree has no glyphtounicode.tex or glyphtounicode-cmex.tex",
    );
    return;
  };
  let shadow = tempfile::tempdir().expect("create tempdir");
  let mut text = std::fs::read_to_string(&glyphs).expect("read glyphtounicode.tex");
  text.push_str("\\input glyphtounicode-cmex\n");
  std::fs::write(shadow.path().join("glyphtounicode.tex"), text).expect("write the copy");
  // kpathsea's path separator: `;` on Windows, where `:` follows the drive letter.
  let sep = if cfg!(windows) { ';' } else { ':' };
  let texinputs = format!("{}{sep}", shadow.path().display());
  let (log, dump) = run_init_with("latex.ltx", &[("TEXINPUTS", texinputs)]);
  assert_eq!(init_error_count(&log), 0, "{log}");
  assert!(!dump.is_empty(), "no dump written\n{log}");
  // (the copy is read, then the file its last line inputs, inside it; compared as files, for kpathsea spells a path
  // its own way: on Windows `/`, a lower-case drive and the long name of the temporary directory's `RUNNER~1`)
  let copy = shadow.path().join("glyphtounicode.tex");
  let cmex = kpsewhich("glyphtounicode-cmex.tex").unwrap_or_default();
  let processed: Vec<&str> = log
    .split("(Processing definitions ")
    .skip(1)
    .filter_map(|rest| rest.split_once("...").map(|(path, _)| path))
    .collect();
  let read = |file: &Path| processed.iter().position(|path| same_file(path, file));
  let (Some(outer), Some(inner)) = (read(&copy), read(Path::new(&cmex))) else {
    panic!("the copy or glyphtounicode-cmex.tex was not read\n{log}");
  };
  assert!(outer < inner, "{log}");
  assert!(has_record(&dump, "V\tglyphtounicode-cmex_raw_loaded\tB\t1"));
}

/// A latex init that errs on and on stops at the error cap and writes no format (DG 2026-12-09, issue 1277): Perl's
/// `MAX_ERRORS` of 100 (State.pm:96) ends it in `Fatal:TooManyErrors` at the 101st Error, as initex stops at "That
/// makes 100 errors" (tex.web §82) and never reaches `\dump`. The shape is latex.ltx's pre-1.40.22 reader, kept by a
/// shadow glyphtounicode.tex, around a file whose LaTeX `\input` an `\edef` cannot run. Red (c035b642c5b): 533,271
/// Errors, then `Fatal:Timeout:PushbackLimit`, and the dump written. Skipped where latex.ltx reads no glyphtounicode.tex.
#[test]
fn latex_ltx_init_stops_at_the_error_cap_and_writes_no_format() {
  let reads_glyphs = kpsewhich("latex.ltx")
    .and_then(|path| std::fs::read_to_string(path).ok())
    .is_some_and(|ltx| ltx.contains("glyphtounicode"));
  if !reads_glyphs {
    latexml::util::test::skip_this("this tree's latex.ltx reads no glyphtounicode.tex");
    return;
  }
  let shadow = tempfile::tempdir().expect("create tempdir");
  std::fs::write(
    shadow.path().join("glyphtounicode.tex"),
    "\\begingroup\\everyeof{\\noexpand}\\endlinechar-1 \
     \\edef\\x{\\endgroup\\everyjob{\\the\\everyjob\\@@input zzgtu }}\\x\n",
  )
  .expect("write the shadow");
  std::fs::write(
    shadow.path().join("zzgtu.tex"),
    "\\pdfglyphtounicode{A}{0041}\n\\input glyphtounicode-cmex\n",
  )
  .expect("write zzgtu.tex");
  let sep = if cfg!(windows) { ';' } else { ':' };
  let texinputs = format!("{}{sep}", shadow.path().display());
  let workdir = tempfile::tempdir().expect("create tempdir");
  let (success, log, dump) = run_init_in(workdir.path(), "latex.ltx", &[("TEXINPUTS", texinputs)]);
  assert!(!success, "{log}");
  assert_eq!(
    errors_and_fatals(&log),
    (101, vec![
      "Fatal:TooManyErrors:MaxLimit(100) Too many errors (> 100)!"
    ]),
    "{log}"
  );
  assert!(
    log.contains("Format dump failed: latex.ltx ended in a Fatal error; no format written"),
    "{log}"
  );
  assert_eq!(dump, None, "a format was written\n{log}");
}

/// An init that ends in a Fatal writes no format and leaves the file already at its destination as it was (Perl's
/// `Fatal` dies before `DumpFile` opens it, TeX_Job.pool.ltxml:142, :207): the error cap on a plain-kind init of its
/// own, needing no TeX tree, and a Fatal of another kind, the pushback limit of a macro that doubles its argument. Red
/// (c035b642c5b): exit 1 with the dump written over the old file, the cap's run at 501 Errors (the consecutive limit).
#[test]
fn an_init_that_ends_in_a_fatal_writes_no_format() {
  let preamble = "\\catcode`\\{=1 \\catcode`\\}=2 \\catcode`\\#=6\n";
  for (name, body, errors, fatal) in [
    (
      "plaincap.tex",
      "\\def\\a{\\errmessage{again}\\a}\\a\n",
      101,
      "Fatal:TooManyErrors:MaxLimit(100) Too many errors (> 100)!",
    ),
    (
      "plaindouble.tex",
      "\\def\\a#1{\\a{#1#1}}\\a x\n",
      0,
      "Fatal:Timeout:PushbackLimit Pushback limit of 5000000 exceeded, infinite loop?",
    ),
  ] {
    let workdir = tempfile::tempdir().expect("create tempdir");
    std::fs::write(
      workdir.path().join(name),
      format!("{preamble}{body}\\def\\kept{{yes}}\n"),
    )
    .expect("write the init file");
    let old = "an earlier format\n";
    std::fs::write(workdir.path().join("format.dump.txt"), old).expect("write the earlier format");
    let (success, log, dump) = run_init_in(workdir.path(), name, &[]);
    assert!(!success, "{name}\n{log}");
    assert_eq!(
      errors_and_fatals(&log),
      (errors, vec![fatal]),
      "{name}\n{log}"
    );
    assert!(
      log.contains(&format!(
        "Format dump failed: {name} ended in a Fatal error; no format written"
      )),
      "{name}\n{log}"
    );
    assert_eq!(
      dump.as_deref(),
      Some(old),
      "{name}: the earlier format changed\n{log}"
    );
  }
}

/// An init that logs Errors and no Fatal writes its format and fails (DG 2026-12-09): the dump is there to be diffed
/// against a clean one, and the exit is nonzero, where Perl's is 0. Red (c035b642c5b): exit 0.
#[test]
fn an_init_with_errors_writes_its_format_and_fails() {
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(
    workdir.path().join("plainerrs.tex"),
    "\\catcode`\\{=1 \\catcode`\\}=2\n\\errmessage{one}\n\\errmessage{two}\n\\errmessage{three}\n\\def\\kept{yes}\n",
  )
  .expect("write the init file");
  let (success, log, dump) = run_init_in(workdir.path(), "plainerrs.tex", &[]);
  assert!(!success, "{log}");
  assert_eq!(errors_and_fatals(&log), (3, vec![]), "{log}");
  assert!(
    log.contains("Format dump written with 3 error(s)\n"),
    "{log}"
  );
  let dump = dump.unwrap_or_default();
  assert!(
    has_record(&dump, "M\t\\kept\tE\t\\kept\t0\t\t11:y,11:e,11:s\t\t"),
    "dump lacks \\kept\n{dump}"
  );
}

/// The plain init: zero errors, no brace catcode (plain.tex:11-12 restores
/// them), and plain.tex's `\def\sqrt{\radical"270370 }` dumped as written.
#[test]
fn plain_tex_init_has_zero_errors() {
  let (log, dump) = run_init("plain.tex");
  assert_eq!(init_error_count(&log), 0, "{log}");
  assert_eq!(brace_catcode_records(&dump), Vec::<&str>::new());
  assert!(
    has_record(
      &dump,
      "M\t\\sqrt\tE\t\\sqrt\t0\t\t16:\\radical,12:\",12:2,12:7,12:0,12:3,12:7,12:0,10: \t\t"
    ),
    "dump lacks plain.tex's \\sqrt"
  );
}

/// `\radical` is the primitive (pdflatex `\meaning` = `\radical`), and a radical
/// takes its math field — braced, or a single token after `\relax` (tex.web
/// §1151 `scan_math`) — as a square root; `\sqrtsign` is latex.ltx's macro.
/// RED: `undefined:\radical`, and `\ERROR " 270370 x` in the math.
#[test]
fn radical_is_a_primitive_radical() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/singletons/radical_is_a_primitive_radical.tex"
  );
  let (stderr, xml) = convert(tex, true);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_element(
    &xml,
    "text",
    &["font=\"typewriter\""],
    r#"<text font="typewriter">[\radical][macro:-&gt;\radical "270370\relax ]</text>"#,
  );
  assert_element(
    &xml,
    "XMath",
    &[],
    r#"<XMath>
      <XMApp>
        <XMTok meaning="plus" role="ADDOP">+</XMTok>
        <XMApp>
          <XMTok meaning="square-root"/>
          <XMTok font="italic" role="UNKNOWN">x</XMTok>
        </XMApp>
        <XMApp>
          <XMTok meaning="square-root"/>
          <XMTok font="italic" role="UNKNOWN">y</XMTok>
        </XMApp>
        <XMApp>
          <XMTok meaning="square-root"/>
          <XMTok font="italic" role="UNKNOWN">z</XMTok>
        </XMApp>
      </XMApp>
    </XMath>"#,
  );
}

/// `\let\sqrt\sqrtsign` (mathfixs.sty:139's shape): the lock on `\sqrt` does not
/// stop a `\let`, so a `\radical` building through `\sqrt` looped `\sqrt` →
/// `\sqrtsign` → `\radical` → `\sqrt` to `Fatal:Timeout`. It builds through
/// `\lx@radical@sqrt`; a `\mathchar` field carries its number (tex.web §1151).
/// pdflatex: three square roots, 0 errors. Tip: `undefined:\radical`.
#[test]
fn radical_survives_a_let_sqrt() {
  let tex = include_str!("../../../tools/perfect_kernel/repros/singletons/radical_let_sqrt.tex");
  let (stderr, xml) = convert(tex, true);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_element(
    &xml,
    "XMath",
    &[],
    r#"<XMath>
      <XMApp>
        <XMTok meaning="plus" role="ADDOP">+</XMTok>
        <XMApp>
          <XMTok meaning="square-root"/>
          <XMTok font="italic" role="UNKNOWN">x</XMTok>
        </XMApp>
        <XMApp>
          <XMTok meaning="square-root"/>
          <XMTok font="italic" role="UNKNOWN">x</XMTok>
        </XMApp>
        <XMApp>
          <XMTok meaning="square-root"/>
          <XMTok font="italic" role="UNKNOWN">z</XMTok>
        </XMApp>
      </XMApp>
    </XMath>"#,
  );
}

/// `\CurrentFile` is a LaTeX kernel token list: undefined in plain TeX (pdftex
/// `[undefined]`, Perl alike). RED: `[macro:-¿]` — Base defined it.
#[test]
fn current_file_comes_from_latex_not_plain() {
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/loader/current_file_is_latex_not_plain.tex");
  let (stderr, xml) = latexml::util::test::convert_with(tex, None);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_element(&xml, "p", &[], "<p>[undefined]</p>");
}

/// `\CurrentFile` and `\CurrentFilePathUsed` empty, and `\CurrentFile` equal to
/// `\CurrentFileUsed`: what pdflatex typesets for the repro's `\texttt` line.
const CURRENT_FILE_EMPTY: &str = r#"<text font="typewriter">[macro:-&gt;][macro:-&gt;]
same</text>"#;

/// Under LaTeX the family is defined and empty (pdflatex `[macro:->]`, `same`):
/// from the dump, and — without one — from `latex.rs`'s fallback, made before
/// `latex_constructs` (witnesses 2204.03209, 2205.10749, 2311.06870). The NODUMP
/// half is `nodump_latex_branch_converts_healthily`, which shares one raw kernel
/// load with the other NODUMP guards.
#[test]
fn current_file_is_defined_empty_under_latex() {
  let tex =
    include_str!("../../../tools/perfect_kernel/repros/loader/current_file_defined_by_latex.tex");
  let (stderr, xml) = convert(tex, true);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_element(&xml, "text", &["font=\"typewriter\""], CURRENT_FILE_EMPTY);
}

/// The degraded `LoadFormat('latex')` branch (no dump: bootstrap → base →
/// constructs, CLAUDE.md parity rule 1). Every NODUMP conversion raw-loads
/// expl3-code.tex (~24 s in `ci`, 2.6 min at opt-level 0), so the NODUMP
/// guards share this ONE conversion, with a
/// timeout far over the 60 s CLI default (which is calibrated for the dump path)
/// and under nextest's 20 min terminate-after, so a genuine hang still surfaces:
/// - issue #651 (witness: a bare `\usepackage{fvextra}` reported "Conversion
///   failed: 1 fatal error"): the symptom — an expl3-using document converts,
///   exits 0 and keeps its body; `expl3_sty.rs` mutes `expl3.sty`'s raw expl3-code.tex
///   re-load (its raw-load-only cascade, L33074-33180) and, since issue #825, counts
///   what it muted in one `Warning:expl3:raw-load`;
/// - issue #719 (witness: user MWE): under `\parindent=0pt` the FIRST paragraph
///   is `ltx_noindent`. The first landing keyed the stamp on a one-shot that a
///   begin-document `\par` consumed first on this branch only; the stamp is now
///   structural (first `ltx:para` of its parent). Dump half:
///   `06_cluster_regressions::cluster_first_para_noindent_719`;
/// - the `\CurrentFile` family is defined and empty from `latex.rs`'s fallback
///   (dump half: `current_file_is_defined_empty_under_latex`), and the branch
///   warns for its `recursion:LaTeX.pool` re-entrance;
/// - `\@@underline` is latex.ltx:16368's saved `\underline` without a dump too
///   (KNOWN_PERL_ERRORS #987; dump half:
///   `perfect_kernel_batch77g::kernel_primitive_standins_mean_their_primitive`);
/// - the opening `\IfFileExists` loads the format with no catalogue to ask
///   (`latex_kernel::autoload_latex_kernel`), and its FALSE branch picks the
///   class (dump half: `preclass_kernel_autoload::latex_route_pre_documentclass_kernel_cs_autoloads`);
/// - hyperref's binding loads clean (its document-properties store needs the
///   dump's `\NewDocumentCommand`), and the kernel commands our constructs call
///   where Perl's do not are in the base (`latex_base.rs`): `\@stpelt` for
///   `\stepcounter`, `\if@ignore` for the text after a list, `\@ensuredmath`
///   for `\ensuremath`, `\IfDocumentMetadataTF` (tikz) — the body is the dump
///   branch's, byte for byte (OXIDIZED_DESIGN_DIVERGENCES #1095);
/// - an insert has latex.ltx's number (KNOWN_PERL_ERRORS #1529; dump half:
///   `macro-state/newinsert_takes_a_register_of_its_own.tex`).
#[test]
fn nodump_latex_branch_converts_healthily() {
  let tex = include_str!("../../../tools/perfect_kernel/repros/loader/nodump_latex_branch.tex");
  let (ok, stderr, xml) = convert_cli(tex, 900, &[("LATEXML_NODUMP", "1")]);
  assert!(ok, "the NODUMP conversion exited non-zero:\n{stderr}");
  assert!(!stderr.contains("fatal error"), "{stderr}");
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 2, "{stderr}");
  assert!(stderr.contains("Warning:recursion:LaTeX.pool"), "{stderr}");
  // (the muted re-load, counted: 5015 Error records on TL 2025, a count that varies with the tree, #825)
  assert!(
    stderr.contains(
      "Warning:expl3:raw-load The raw expl3-code.tex reload (no kernel dump) completed with "
    ),
    "{stderr}"
  );
  // What the muted reload's dropped error reports write to the terminal is dropped with them: the blank
  // line LaTeX's `\GenericError` writes ahead of each error ran to 2,415 empty lines on TL 2025,
  // scrolling away why a run had no dump (issue 988).
  let longest_blank_run = stderr
    .lines()
    .scan(0, |run, line| {
      *run = if line.trim().is_empty() { *run + 1 } else { 0 };
      Some(*run)
    })
    .max()
    .unwrap_or(0);
  assert!(
    longest_blank_run <= 2,
    "{longest_blank_run} blank lines in a row:\n{stderr}"
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para class="ltx_noindent" xml:id="p1"><p>First line</p></para>"#,
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p2\""],
    r#"<para class="ltx_noindent" xml:id="p2"><p>second lines</p></para>"#,
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p3\""],
    &format!(r#"<para class="ltx_noindent" xml:id="p3"><p>{CURRENT_FILE_EMPTY}</p></para>"#),
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p4\""],
    r#"<para class="ltx_noindent" xml:id="p4"><p>degraded-body-text</p></para>"#,
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p5\""],
    r#"<para class="ltx_noindent" xml:id="p5"><p><text font="typewriter">U:\underline</text></p></para>"#,
  );
  assert!(
    xml.contains(r#"<?latexml class="article" options="12pt"?>"#),
    "{xml}"
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p6\""],
    r#"<para class="ltx_noindent" xml:id="p6"><p>S:1</p></para>"#,
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p7\""],
    "<para class=\"ltx_noindent\" xml:id=\"p7\"><itemize xml:id=\"S1.I1\"><item xml:id=\"S1.I1.i1\"><tags>\
     <tag>\u{2022}</tag><tag role=\"autoref\">item\u{a0}</tag><tag role=\"typerefnum\">1st item</tag></tags>\
     <para xml:id=\"S1.I1.i1.p1\"><p>listed</p></para></item></itemize><p>after-the-list</p></para>",
  );
  assert!(
    xml.contains(r#"<p>E:<Math mode="inline" tex="x^{2}" text="x ^ 2" xml:id="p8.m1">"#),
    "{xml}"
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p9\""],
    r#"<para class="ltx_noindent" xml:id="p9"><p>no-metadata</p></para>"#,
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p10\""],
    r#"<para class="ltx_noindent" xml:id="p10"><p>I:500 1000 252 251</p></para>"#,
  );
  // (`\prim@s` was defined by the dumps alone; OD #1585)
  for prime in [
    r#"<p>P:<Math mode="inline" tex="f^{\prime\prime}" text="f ^ prime2" xml:id="p11.m1">"#,
    r#"<Math mode="inline" tex="g^{\prime 2}" text="g ^ (prime@(absent, 2))" xml:id="p11.m2">"#,
  ] {
    assert!(xml.contains(prime), "{prime}:\n{xml}");
  }
}

/// The dump a TeX tree older than this one would have built: its recorded sources are another
/// tree's files, and its L3 kernel is dated 2000-01-01 (`\c__kernel_expl_date_tl`, the date
/// expl3.sty:64-78 checks a format's against its own).
fn older_tree_dump(dump: &str) -> String {
  let older_date = "12:2,12:0,12:0,12:0,12:-,12:0,12:1,12:-,12:0,12:1";
  dump
    .lines()
    .map(|line| {
      if let Some(source) = line.strip_prefix("# source\t") {
        let name = source.split('\t').next().unwrap_or_default();
        format!("# source\t{name}\t1\t00000000\t/older/texlive/{name}")
      } else if line.starts_with("M\t\\c__kernel_expl_date_tl\t") {
        line
          .split('\t')
          .map(|field| {
            if field.starts_with("12:") && field.contains("12:-") {
              older_date
            } else {
              field
            }
          })
          .collect::<Vec<_>>()
          .join("\t")
      } else {
        line.to_string()
      }
    })
    .collect::<Vec<_>>()
    .join("\n")
}

/// Convert `tex` with the CLI binary in a tempdir that also holds `local_files` (a document's own
/// files), with the given `--timeout` and child-process environment. Returns (exit success,
/// ANSI-stripped stderr, XML). A child process, not the internal convert API: the dump locations and
/// the format cache are read once per process, and building a format changes the process's working
/// directory.
fn convert_cli_beside(
  tex: &str,
  local_files: &[(&str, &str)],
  timeout: u32,
  env: &[(&str, String)],
) -> (bool, String, String) {
  let bin = env!("CARGO_BIN_EXE_latexml_oxide");
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join("t.tex"), tex).expect("write t.tex");
  for (name, content) in local_files {
    std::fs::write(workdir.path().join(name), content).expect("write a local file");
  }
  let output = Command::new(bin)
    .args(["t.tex", "--dest", "t.xml", "--nocomments"])
    .arg(format!("--timeout={timeout}"))
    .envs(env.iter().map(|(key, value)| (*key, value.as_str())))
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  let xml = std::fs::read_to_string(workdir.path().join("t.xml")).unwrap_or_default();
  (output.status.success(), stderr, xml)
}

/// REGRESSION 2026-10-05 (2609 release): the worker's dumps were built from `/usr/local/texlive/2025`
/// (L3 kernel 2025-11-06) while it read packages from `/usr/share/texlive` (2026-01-19), and every
/// paper loading `expl3.sty` ended as Error — "Mismatched LaTeX support files detected" and
/// "Cannot run piped system commands" (expl3.sty:64-78) — 12,144 of 38,624. A dump records the files
/// it was built from (`# source` lines, ini_tex.rs) and one this TeX tree does not have them for is
/// passed over (`dump_paths::dump_matches_tree`). Here an older tree's dumps, forged from the dumps
/// built on whatever TeX Live runs the test, are the only ones the conversion may use
/// (`LATEXML_DUMP_DIR_ONLY`, no embedded dumps): on the old engine they are loaded and expl3 refuses
/// the format; now both formats are built for this tree into the cache (`latexml::format_dumps`),
/// recording this tree's sources, and loaded from there. The document ships its own
/// `expl3-code.tex`, which neither the tree's stamps nor the build may read (kpathsea searches `.`
/// first). With the dumps that do match, the same document loads them and builds nothing, as before
/// (62s11). Witnesses 2607.28725 (mnras + xparse), 2609.40175.
#[test]
fn a_dump_built_from_another_tree_is_not_used() {
  let building = std::time::Instant::now();
  let (log, latex_dump) = run_init("latex.ltx");
  assert_eq!(init_error_count(&log), 0, "{log}");
  assert!(
    latex_dump
      .lines()
      .any(|line| line.starts_with("# source\tlatex.ltx\t")),
    "the dump records no sources"
  );
  let (log, plain_dump) = run_init("plain.tex");
  assert_eq!(init_error_count(&log), 0, "{log}");
  let build_time = building.elapsed().as_secs();
  let year = latexml_engine::dump_paths::detect_ambient_texlive_year().unwrap_or(2000);
  let older = older_tree_dump(&latex_dump);
  let date_line = |dump: &str| {
    dump
      .lines()
      .find(|line| line.starts_with("M\t\\c__kernel_expl_date_tl\t"))
      .map(str::to_string)
  };
  assert!(
    date_line(&latex_dump).is_some(),
    "the dump has no L3 kernel date"
  );
  assert_ne!(
    date_line(&older),
    date_line(&latex_dump),
    "the L3 kernel date was not rewritten"
  );
  let forged = tempfile::tempdir().expect("create tempdir");
  std::fs::write(forged.path().join(format!("latex.{year}.dump.txt")), older)
    .expect("write latex dump");
  std::fs::write(
    forged.path().join(format!("plain.{year}.dump.txt")),
    older_tree_dump(&plain_dump),
  )
  .expect("write plain dump");
  let cache = tempfile::tempdir().expect("create tempdir");
  let tex =
    "\\documentclass{article}\n\\usepackage{expl3}\n\\begin{document}\nText.\n\\end{document}\n";
  let own_copy = [(
    "expl3-code.tex",
    "\\errmessage{the document's own expl3-code.tex was read}\n",
  )];
  let forced = [
    ("LATEXML_DUMP_DIR", forged.path().display().to_string()),
    ("LATEXML_DUMP_DIR_ONLY", String::from("1")),
    ("LATEXML_NO_EMBEDDED_DUMP", String::from("1")),
    ("LATEXML_FORMAT_CACHE", cache.path().display().to_string()),
  ];
  // The builds run off the conversion's `--timeout` (`watchdog::off_the_clock`), which they outlast: it is a third of
  // what the two builds above took on this machine. Red (0.8.0-rc4, Windows): the watchdog killed a build that did
  // (exit 124) and counted it towards marking it failed.
  let timeout = u32::try_from(build_time / 3).unwrap_or(u32::MAX).max(2);
  let started = std::time::Instant::now();
  let (ok, stderr, xml) = convert_cli_beside(tex, &own_copy, timeout, &forced);
  assert!(ok, "the conversion exited non-zero:\n{stderr}");
  assert!(
    started.elapsed().as_secs() >= u64::from(timeout),
    "the builds did not outlast the timeout of {timeout} s (built in {build_time} s before)"
  );
  assert!(
    !stderr.contains("Mismatched LaTeX support files"),
    "{stderr}"
  );
  assert!(!stderr.contains("own expl3-code.tex was read"), "{stderr}");
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert!(
    stderr.contains(&format!(
      "Info:dump:other_tree latex dump {} was built from another TeX tree: latex.ltx (built from /older/texlive/latex.ltx;",
      // The engine names the dump by `Path::join`: `\` on Windows.
      forged
        .path()
        .join(format!("latex.{year}.dump.txt"))
        .display()
    )),
    "{stderr}"
  );
  for kind in ["plain", "latex"] {
    assert!(
      stderr.contains(&format!(
        "[format_dumps] no {kind} dump matches this TeX tree; building one into"
      )),
      "{stderr}"
    );
  }
  let (bookkeeping, built_into): (Vec<_>, Vec<_>) = std::fs::read_dir(cache.path())
    .expect("read the cache")
    .flatten()
    .map(|entry| entry.path())
    .partition(|path| {
      path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with('.'))
    });
  assert_eq!(built_into.len(), 1, "{built_into:?}");
  // Beside it, the executable's digest and the pruning's stamp and lock, in `.binaries` (issue 1023).
  let bookkeeping: Vec<_> = bookkeeping
    .iter()
    .filter_map(|path| path.file_name())
    .map(|name| name.to_string_lossy().into_owned())
    .collect();
  assert_eq!(bookkeeping, [".binaries"]);
  // The directory holds only the files a pruner removes with it (`format_dumps::is_cache_file`).
  let mut held: Vec<String> = std::fs::read_dir(&built_into[0])
    .expect("read the cache directory")
    .flatten()
    .map(|entry| entry.file_name().to_string_lossy().into_owned())
    .collect();
  held.sort();
  assert_eq!(held, [
    ".inuse".to_string(),
    ".last_used".to_string(),
    ".lock".to_string(),
    format!("latex.{year}.dump.txt"),
    format!("plain.{year}.dump.txt"),
  ]);
  let notes: Vec<String> = std::fs::read_dir(&built_into[0])
    .expect("read the cache directory")
    .flatten()
    .map(|entry| entry.file_name().to_string_lossy().into_owned())
    .filter(|name| name.starts_with(".attempts.") || name.starts_with(".failed."))
    .collect();
  assert!(notes.is_empty(), "a build counted as failed: {notes:?}");
  // The built dumps record this tree's sources, what the loaders compare (the discriminating check
  // that the build read the tree's files, not the document's, is the own `expl3-code.tex` above).
  for kind in ["plain", "latex"] {
    let dump = std::fs::read_to_string(built_into[0].join(format!("{kind}.{year}.dump.txt")))
      .expect("read a built dump");
    let sources = latexml_engine::dump_paths::runtime_source_stamps(kind).expect("this tree");
    assert_eq!(
      latexml_engine::dump_paths::recorded_source_stamps(&dump),
      sources.to_vec()
    );
  }
  let loaded_from_cache = stderr.lines().any(|line| {
    line.starts_with("Info:dump_reader:loaded")
      && line.contains(&cache.path().display().to_string())
      && line.contains(&format!("latex.{year}.dump.txt"))
  });
  assert!(loaded_from_cache, "{stderr}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para xml:id="p1"><p>Text.</p></para>"#,
  );
  // A cached dump another user could have written is not loaded: it is built again — here after a
  // build that died with its process, which is tried once more and, succeeding, forgotten.
  let key = &built_into[0];
  let plain_cached = key.join(format!("plain.{year}.dump.txt"));
  let attempts = key.join(".attempts.plain");
  let failed = key.join(".failed.plain");
  #[cfg(unix)]
  {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&plain_cached, std::fs::Permissions::from_mode(0o666))
      .expect("make the cached dump writable by all");
    std::fs::write(&attempts, "1\tthe plain format build died with its process")
      .expect("record a dead build");
    let (ok, stderr, _) = convert_cli_beside(tex, &own_copy, 600, &forced);
    assert!(ok, "the conversion exited non-zero:\n{stderr}");
    assert!(
      stderr.contains("[format_dumps] no plain dump matches this TeX tree; building one into"),
      "{stderr}"
    );
    assert!(!stderr.contains("[format_dumps] no latex dump"), "{stderr}");
    let mode = std::fs::metadata(&plain_cached)
      .expect("the rebuilt dump")
      .permissions()
      .mode();
    assert_eq!(mode & 0o777, 0o644);
    assert!(
      !attempts.exists(),
      "a successful build keeps its failed attempts"
    );
  }
  // A build that fails (here a `plain.tex` ahead of the tree's on TEXINPUTS raises an error) is
  // counted, not marked; the second failure in a row marks the format failed, with its reason, and
  // the format loads from the engine's definitions, which each conversion's log says.
  std::fs::remove_file(&plain_cached).expect("remove the cached plain dump");
  let shadow = tempfile::tempdir().expect("create tempdir");
  std::fs::write(
    shadow.path().join("plain.tex"),
    // (initex reads a format with the braces at 12, plain.tex:11-12)
    "\\catcode`\\{=1 \\catcode`\\}=2 \\errmessage{a plain.tex that fails}\n",
  )
  .expect("write a failing plain.tex");
  let mut failing = forced.to_vec();
  // kpathsea's path separator: `;` on Windows, where `:` follows the drive letter.
  let sep = if cfg!(windows) { ';' } else { ':' };
  failing.push(("TEXINPUTS", format!("{}{sep}", shadow.path().display())));
  let plain_tex = "Text.\n\\bye\n";
  let failure = "building the plain format logged 1 error(s)";
  let (ok, stderr, _) = convert_cli_beside(plain_tex, &[], 600, &failing);
  assert!(ok, "the conversion exited non-zero:\n{stderr}");
  assert!(stderr.contains("building one into"), "{stderr}");
  assert_eq!(
    std::fs::read_to_string(&attempts).expect("the counted failure"),
    format!("1\t{failure}")
  );
  assert!(!failed.exists(), "one failed build marks the format failed");
  let (ok, stderr, xml) = convert_cli_beside(plain_tex, &[], 600, &failing);
  assert!(ok, "the conversion exited non-zero:\n{stderr}");
  assert_eq!(
    std::fs::read_to_string(&failed).expect("the failed mark"),
    failure
  );
  let reported = format!(
    "no dump matches this TeX tree and none could be built ({failure}; remove {} to retry)",
    failed.display()
  );
  assert!(
    stderr.contains(&format!(
      "[format_dumps] {reported}: the format loads from the engine's own definitions instead of a dump"
    )),
    "{stderr}"
  );
  assert!(
    stderr.contains(&format!("Warning:dump:build_failed No format dump matches this TeX tree and none could be built ({reported})")),
    "{stderr}"
  );
  assert_element(&xml, "para", &[], "<para><p>Text.</p></para>");
  assert!(!attempts.exists(), "the mark keeps the count beside it");
  assert_eq!(warning_count(&stderr), 1, "{stderr}");
  // The failing build's own `\errmessage`, on the build thread: not the conversion's.
  assert_eq!(error_count(&stderr), 1, "{stderr}");
  // Removing the mark, as it says, builds the format again.
  std::fs::remove_file(&failed).expect("remove the failed mark");
  let (ok, stderr, _) = convert_cli_beside(plain_tex, &[], 600, &forced);
  assert!(ok, "the conversion exited non-zero:\n{stderr}");
  assert!(stderr.contains("building one into"), "{stderr}");
  assert!(!stderr.contains("Warning:dump:build_failed"), "{stderr}");
  assert!(plain_cached.exists(), "the plain dump was not rebuilt");
  // Builds that died with their process twice mark the format without a third build (counted
  // before each build).
  std::fs::remove_file(&plain_cached).expect("remove the cached plain dump");
  std::fs::write(&attempts, "2\tthe plain format build died with its process")
    .expect("record two dead builds");
  let (ok, stderr, _) = convert_cli_beside(plain_tex, &[], 600, &forced);
  assert!(ok, "the conversion exited non-zero:\n{stderr}");
  assert!(!stderr.contains("building one into"), "{stderr}");
  assert_eq!(
    std::fs::read_to_string(&failed).expect("the failed mark"),
    "the plain format build died with its process"
  );
  assert!(!attempts.exists(), "the mark keeps the count beside it");
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 1, "{stderr}");
  // A mark lapses after a day: the format is built again, and succeeding, forgets its failures.
  let two_days_ago =
    std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 24 * 60 * 60);
  std::fs::File::options()
    .write(true)
    .open(&failed)
    .and_then(|file| file.set_modified(two_days_ago))
    .expect("age the failed mark");
  let (ok, stderr, _) = convert_cli_beside(plain_tex, &[], 600, &forced);
  assert!(ok, "the conversion exited non-zero:\n{stderr}");
  assert!(stderr.contains("building one into"), "{stderr}");
  assert!(!stderr.contains("Warning:dump:build_failed"), "{stderr}");
  assert!(
    !failed.exists() && !attempts.exists(),
    "a lapsed mark is kept"
  );
  assert!(plain_cached.exists(), "the plain dump was not rebuilt");

  // `latexmlmath_oxide` has no `Converter` session: it finds the formats in the cache as well (it raw-loaded them for
  // every formula).
  let output = Command::new(env!("CARGO_BIN_EXE_latexmlmath_oxide"))
    .arg("a^2+b^2=c^2")
    .envs(forced.iter().map(|(key, value)| (*key, value.as_str())))
    .output()
    .expect("spawn latexmlmath_oxide");
  let stderr = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert!(output.status.success(), "{stderr}");
  let from_cache = |from: &&str| from.starts_with(&cache.path().display().to_string());
  assert_eq!(
    loaded_dumps(&stderr).into_iter().filter(from_cache).count(),
    2,
    "{stderr}"
  );
  assert_eq!(warning_count(&stderr), 0, "{stderr}");

  let matching = tempfile::tempdir().expect("create tempdir");
  std::fs::write(
    matching.path().join(format!("latex.{year}.dump.txt")),
    &latex_dump,
  )
  .expect("write latex dump");
  std::fs::write(
    matching.path().join(format!("plain.{year}.dump.txt")),
    &plain_dump,
  )
  .expect("write plain dump");
  let unused_cache = tempfile::tempdir().expect("create tempdir");
  let (ok, stderr, xml) = convert_cli_beside(tex, &own_copy, 600, &[
    ("LATEXML_DUMP_DIR", matching.path().display().to_string()),
    ("LATEXML_DUMP_DIR_ONLY", String::from("1")),
    ("LATEXML_NO_EMBEDDED_DUMP", String::from("1")),
    (
      "LATEXML_FORMAT_CACHE",
      unused_cache.path().display().to_string(),
    ),
  ]);
  assert!(ok, "the conversion exited non-zero:\n{stderr}");
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert!(!stderr.contains("[format_dumps]"), "{stderr}");
  let loaded_from_matching = stderr.lines().any(|line| {
    line.starts_with("Info:dump_reader:loaded")
      && line.contains(
        &matching
          .path()
          .join(format!("latex.{year}.dump.txt"))
          .display()
          .to_string(),
      )
  });
  assert!(loaded_from_matching, "{stderr}");
  assert_eq!(
    std::fs::read_dir(unused_cache.path())
      .expect("read the cache")
      .count(),
    0
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para xml:id="p1"><p>Text.</p></para>"#,
  );
}

/// The TeX Live year of the formats embedded in the engine under test; `None`, said once, where it was built without any.
fn embedded_year_or_skip() -> Option<u32> {
  let year = latexml_engine::embedded_dumps::embedded_year(None);
  if year.is_none() {
    latexml::util::test::skip_this(
      "this build embeds no format dumps (run tools/make_formats.sh before building)",
    );
  }
  year
}

/// The dumps a conversion loaded, plain then latex, as `Info:dump_reader:loaded` names them.
fn loaded_dumps(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter_map(|line| line.strip_prefix("Info:dump_reader:loaded Loaded "))
    .filter_map(|rest| {
      rest
        .split_once(" entries from ")?
        .1
        .split_once(" (")
        .map(|(from, _)| from)
    })
    .collect()
}

/// The embedded formats serve only a machine whose TeX tree cannot supply them (DG 2026-11-27): with a tree that has
/// `plain.tex` and `latex.ltx`, neither is offered, whatever its stamps say, so both are built and cached (the build:
/// `a_dump_built_from_another_tree_is_not_used`). Asked in process, as a conversion here finds the checkout's own dumps
/// first; `tools/artifact_check.sh tex` runs the CLI. Red (MAIN1453): both offered to the tree they were built from.
#[test]
fn the_embedded_formats_are_not_offered_to_a_tree_that_has_its_own() {
  use latexml_engine::{dump_paths::runtime_source_stamps, embedded_dumps};
  if embedded_year_or_skip().is_none() {
    return;
  }
  if runtime_source_stamps("plain").is_none() || runtime_source_stamps("latex").is_none() {
    latexml::util::test::skip_this("no TeX tree with plain.tex and latex.ltx here");
    return;
  }
  for prefer in [
    latexml_engine::dump_paths::detect_ambient_texlive_year(),
    None,
  ] {
    let offered = [
      embedded_dumps::embedded_plain_dump(prefer).is_some(),
      embedded_dumps::embedded_latex_dump(prefer).is_some(),
    ];
    assert_eq!(offered, [false, false], "{prefer:?}");
  }
}

/// Without a TeX tree both formats still load from the binary, with no Error or Warning (from the checkout's own dumps
/// where it has some: they come first). A no-regression guard; `tools/artifact_check.sh notex` runs the release's.
#[cfg(unix)]
#[test]
fn without_a_tex_tree_the_embedded_formats_load() {
  if embedded_year_or_skip().is_none() {
    return;
  }
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(
    workdir.path().join("t.tex"),
    "\\documentclass{article}\n\\begin{document}\nHello World!\n\\end{document}\n",
  )
  .expect("write t.tex");
  let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["t.tex", "--dest", "t.xml", "--nocomments"])
    .env_clear()
    .envs([
      ("PATH", "/nonexistent"),
      ("TEXMFCNF", "/nonexistent"),
      ("NO_COLOR", "1"),
    ])
    .env("HOME", workdir.path())
    .env("TMPDIR", workdir.path())
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&output.stderr);
  assert!(output.status.success(), "{stderr}");
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  let loaded = loaded_dumps(&stderr);
  assert_eq!(loaded.len(), 2, "{stderr}");
  for from in loaded {
    assert!(
      from.starts_with("<embedded TL") || from.contains("resources/dumps"),
      "{stderr}"
    );
  }
  assert!(!stderr.contains("[format_dumps]"), "{stderr}");
  let xml = std::fs::read_to_string(workdir.path().join("t.xml")).unwrap_or_default();
  assert_element(&xml, "p", &[], "<p>Hello World!</p>");
}

/// A `latex.ltx` that ends before its `\dump` makes no format, as initex writes none (tex.web §1335), though nothing in
/// it errs. Red (MAIN1453): exit 0 and a dump of one macro; a conversion building one took it for the LaTeX format, 28
/// Errors on a hello. By `--path`: a `TEXINPUTS` copy of `latex.ltx` changes the kpathsea backend (`select_kpaths`).
#[test]
fn a_latex_ltx_cut_short_of_its_dump_writes_no_format() {
  let shadow = tempfile::tempdir().expect("create tempdir");
  std::fs::write(
    shadow.path().join("latex.ltx"),
    "\\catcode`\\{=1 \\catcode`\\}=2 \\def\\kept{yes}\n",
  )
  .expect("write the truncated latex.ltx");
  let workdir = tempfile::tempdir().expect("create tempdir");
  let dest = workdir.path().join("format.dump.txt");
  let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .arg("--init=latex.ltx")
    .arg(format!("--path={}", shadow.path().display()))
    .arg(format!("--dest={}", dest.display()))
    .env("LATEXML_INIT_DEBUG", "1")
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide --init");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert!(!output.status.success(), "{log}");
  assert_eq!(errors_and_fatals(&log), (0, vec![]), "{log}");
  assert!(
    log.contains(
      "Format dump failed: latex.ltx ended before its \\dump (a truncated file?); no format written"
    ),
    "{log}"
  );
  assert!(!dest.exists(), "a format was written\n{log}");
}

/// A TeX tree that does not build its LaTeX format still converts (here its `expl3-code.tex` is all but empty): the
/// embedded format serves and one Warning says so, also from the failure's mark (the third run, which builds nothing).
/// Red (MAIN1453): two Warnings and the degraded raw load, a Fatal at the 101st Error on this hello.
#[test]
fn a_tree_that_does_not_build_its_format_takes_the_embedded_one() {
  let Some(newest) = embedded_year_or_skip() else {
    return;
  };
  let ambient = latexml_engine::dump_paths::detect_ambient_texlive_year();
  let year = latexml_engine::embedded_dumps::embedded_year(ambient).unwrap_or(newest);
  // At the shadow's root for `\input`, and under the path its stamp is looked up by.
  let shadow = tempfile::tempdir().expect("create tempdir");
  std::fs::create_dir(shadow.path().join("l3kernel")).expect("create l3kernel");
  for name in ["expl3-code.tex", "l3kernel/expl3-code.tex"] {
    std::fs::write(shadow.path().join(name), "\\relax\n").expect("write expl3-code.tex");
  }
  let sep = if cfg!(windows) { ';' } else { ':' };
  let dir = shadow.path().display();
  let cache = tempfile::tempdir().expect("create tempdir");
  let env = [
    ("TEXINPUTS", format!("{dir}{sep}{dir}//{sep}")),
    ("LATEXML_DUMP_DIR", cache.path().display().to_string()),
    ("LATEXML_FORMAT_CACHE", cache.path().display().to_string()),
  ];
  let tex = "\\documentclass{article}\n\\begin{document}\nHello World!\n\\end{document}\n";
  for run in 1..=3 {
    let (ok, stderr, xml) = convert_cli_beside(tex, &[], 600, &env);
    assert!(ok, "run {run}: the conversion exited non-zero:\n{stderr}");
    // (a failing build's own Errors are on stderr too, not in the conversion's count)
    assert!(
      stderr.contains("Conversion complete: 1 warning\n"),
      "run {run}: {stderr}"
    );
    assert_eq!(warning_count(&stderr), 1, "run {run}: {stderr}");
    let warning = stderr
      .lines()
      .find(|line| line.starts_with("Warning:dump:build_failed"))
      .unwrap_or_default();
    assert!(
      warning.ends_with(&format!(
        "the format was loaded from the TeX Live {year} format embedded in this binary"
      )),
      "run {run}: {stderr}"
    );
    assert_eq!(
      loaded_dumps(&stderr).last().copied(),
      Some(format!("<embedded TL{year}>").as_str()),
      "run {run}: {stderr}"
    );
    assert_eq!(
      stderr.contains("[format_dumps] no latex dump matches this TeX tree; building one into"),
      run < 3,
      "run {run}: {stderr}"
    );
    if run == 3 {
      assert_eq!(error_count(&stderr), 0, "{stderr}");
    }
    assert_element(&xml, "p", &[], "<p>Hello World!</p>");
  }
  // A bibliography digested while post-processing a finished `.xml` is the process's first format load, and takes the
  // same way. Red (MAIN1453): the degraded raw load, on every tree without a dump on disk (`bib_session` built none).
  let workdir = tempfile::tempdir().expect("create tempdir");
  for (name, content) in [
    (
      "r.bib",
      "@article{k, author={A. Author}, title={A \\emph{Kept} Title}, journal={J}, year={2020}}\n",
    ),
    (
      "d.xml",
      "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<?latexml class=\"article\"?>\n\
       <document xmlns=\"http://dlmf.nist.gov/LaTeXML\"><para xml:id=\"p1\"><p><cite><bibref bibrefs=\"k\"/></cite></p>\
       </para><bibliography bibstyle=\"plain\" files=\"r\" xml:id=\"bib\"><title>References</title></bibliography>\
       </document>\n",
    ),
  ] {
    std::fs::write(workdir.path().join(name), content).expect("write a file");
  }
  let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["--whatsin=xml", "--dest=o.html", "d.xml"])
    .envs(env.iter().map(|(key, value)| (*key, value.as_str())))
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert!(output.status.success(), "{stderr}");
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 1),
    "{stderr}"
  );
  assert!(stderr.contains("Warning:dump:build_failed"), "{stderr}");
  assert_eq!(
    loaded_dumps(&stderr).last().copied(),
    Some(format!("<embedded TL{year}>").as_str()),
    "{stderr}"
  );
  let html = std::fs::read_to_string(workdir.path().join("o.html")).unwrap_or_default();
  assert!(html.contains("Kept"), "{html}");
}

/// plain.tex's `\newinsert` on the NODUMP branch: each insert, `\footins` and `\topins` among them, has registers of
/// its own (KNOWN_PERL_ERRORS #1529). Red (MAIN1444, NODUMP): 1 error, "\topins =3 BAD 4 4 KEEP 4 \topins 4".
#[test]
fn nodump_plain_inserts_have_registers_of_their_own() {
  let tex = include_str!("../../../tools/perfect_kernel/repros/loader/newinsert_nodump_plain.tex");
  let (ok, stderr, xml) = convert_cli(tex, 300, &[("LATEXML_NODUMP", "1")]);
  assert!(ok, "the NODUMP conversion exited non-zero:\n{stderr}");
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_element(&xml, "p", &[], "<p>distinct 500 1000 KEEP 34</p>");
}

/// plain.tex's `\ialign` (`\everycr{}\tabskip\z@skip\halign`) on the NODUMP branch too: an `\everycr` set before it
/// does not run (pdftex "count: 0"; the dump branch reads plain.tex's own). Red (78b r1, NODUMP): "count: 2", from
/// plain_base.rs's `\let\ialign\halign` (Perl plain_base.pool.ltxml:118), right only while `\halign` inserted no
/// `\everycr` (KNOWN_PERL_ERRORS #1019). Repro kernel-alignment/ialign_clears_everycr_nodump (the rev78b review's
/// finding 3).
#[test]
fn nodump_plain_ialign_clears_everycr() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/kernel-alignment/ialign_clears_everycr_nodump.tex"
  );
  let (ok, stderr, xml) = convert_cli(tex, 300, &[("LATEXML_NODUMP", "1")]);
  assert!(ok, "the NODUMP conversion exited non-zero:\n{stderr}");
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_element(&xml, "p", &[], "<p>count: 0</p>");
}
