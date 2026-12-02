//! Red/green guards for batch WRCLINC: a `\write` to a stream that is not open reaches the log, and a raw definitions
//! load puts `INCLUDE_STYLES` back exactly as it found it. Repros `tools/perfect_kernel/repros/{expansion-primitives,
//! loader/localrawstyles_raw_load,rhai-bindings}/`; pdflatex-checked.
use latexml::util::test::{assert_element, check_requirements, convert_files_with_setup_then};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The log's lines that are exactly one of `words`, in order.
fn logged(log: &str, words: &[&str]) -> Vec<String> {
  log
    .lines()
    .map(str::trim_end)
    .filter(|line| words.contains(line))
    .map(String::from)
    .collect()
}

/// `\closeout` closes the stream (Perl TeX_FileIO.pool.ltxml:136 assigns undef), so a later `\write` to it goes to the
/// terminal and the log, as to a stream never opened, 16 or 15, and a negative one to the log only (tex.web §1370;
/// pdflatex logs all five, 0 errors). Red (WRCLINCBASE): `\closeout` stored `false`, and `\write` wrote AFTERCLOSE to a
/// virtual file named `false`. A stream reopened after its `\closeout` writes to its new file.
#[test]
fn write_to_a_closed_stream_goes_to_the_log() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/expansion-primitives/write_to_a_closed_stream_goes_to_the_log.tex"
  );
  let (log, xml, files) = convert_files_with_setup_then(
    tex,
    &[],
    None,
    || {},
    |_| {
      use latexml_core::binding::virtual_files::{vfs_exists, vfs_read};
      (
        vfs_exists("false"),
        vfs_read("wcloseaux.txt"),
        vfs_read("wcloseaux2.txt"),
      )
    },
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let words = [
    "INFILE",
    "AFTERCLOSE",
    "NEVEROPENED",
    "NEGATIVE",
    "SIXTEEN",
    "TOFIFTEEN",
    "REOPENED",
  ];
  assert_eq!(
    logged(&log, &words),
    [
      "AFTERCLOSE",
      "NEVEROPENED",
      "NEGATIVE",
      "SIXTEEN",
      "TOFIFTEEN"
    ],
    "{log}"
  );
  assert_eq!(
    files,
    (
      false,
      Some("INFILE\n".to_string()),
      Some("REOPENED\n".to_string())
    )
  );
  assert_element(&xml, "p", &[], "<p>INFILE\n\nREOPENED\n\nBody.</p>");
}

/// A latex dump built before `\closeout` cleared its stream holds `output_file:15 B 0` (latex.ltx's
/// `\immediate\closeout15`), which the dump apply now applies: `\write` takes only a file name for a stream (Perl's
/// truth test, TeX_FileIO.pool.ltxml:142), so `\write15` still reaches the log (pdflatex: STALE logged, 0 errors). The
/// Rhai binding stores that `false` as the stale dump would. Red (WRCLINCBASE): STALE went to a virtual file `false`.
#[test]
fn write_to_a_stale_false_stream_goes_to_the_log() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/rhai-bindings/write_to_a_stale_closed_stream_goes_to_the_log.tex"
  );
  let rhai =
    include_str!("../../../tools/perfect_kernel/repros/rhai-bindings/lxstalewrite.sty.rhai");
  let (log, _xml, false_file) = convert_files_with_setup_then(
    tex,
    &[("lxstalewrite.sty.rhai", rhai)],
    None,
    || {},
    |_| latexml_core::binding::virtual_files::vfs_exists("false"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(logged(&log, &["STALE"]), ["STALE"], "{log}");
  assert!(!false_file, "a virtual file `false` was written");
}

/// latexml.sty's `localrawstyles` stores "searchpaths" in `INCLUDE_STYLES`; the raw load of a local `.sty` sets it to
/// `true` and puts back what it found (Perl Package.pm:2369-2392), so a TeX Live package without a binding is refused
/// after it as before it. Perl 0.8.8, same host: 2 Warning:missing_file (nextpage, tocvsec2), "LOCFOO UNDEFINED". Red
/// (WRCLINCBASE): the value came back as `true`, and tocvsec2 was read raw ("DEFINED", 1 warning).
#[test]
fn localrawstyles_refuses_a_tex_live_package_after_a_raw_load() {
  if !check_requirements(&["nextpage.sty", "tocvsec2.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/loader/localrawstyles_raw_load/localrawstyles_after_a_raw_load.tex"
  );
  let locfoo =
    include_str!("../../../tools/perfect_kernel/repros/loader/localrawstyles_raw_load/locfoo.sty");
  let (log, xml, ()) =
    convert_files_with_setup_then(tex, &[("locfoo.sty", locfoo)], None, || {}, |_| ());
  assert_eq!((error_count(&log), warning_count(&log)), (0, 2), "{log}");
  let refused: Vec<&str> = log
    .lines()
    .filter(|line| line.starts_with("Warning:missing_file:"))
    .map(|line| line.split([' ', '\t']).next().unwrap_or(line))
    .collect();
  assert_eq!(
    refused,
    [
      "Warning:missing_file:nextpage",
      "Warning:missing_file:tocvsec2"
    ],
    "{log}"
  );
  assert_element(&xml, "p", &[], "<p>LOCFOO UNDEFINED</p>");
}
