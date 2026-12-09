//! Guards for IFCSNAMEEND that a `% row:` line cannot state: the class of each error (OD #1260).

use latexml::util::test::convert_files_with;

/// Every `Error:`/`Fatal:` line's `<class>:<object>`, in log order.
fn diagnostics(log: &str) -> Vec<String> {
  let re = regex::Regex::new(r"(?:Error|Fatal):([^:\s]+):(\S+)").unwrap();
  log
    .lines()
    .filter_map(|line| re.captures(line).map(|c| format!("{}:{}", &c[1], &c[2])))
    .collect()
}

/// A `\noexpand`ed control sequence ends a `\csname`/`\ifcsname` name as "Missing \endcsname" (tex.web §372-373),
/// defined or not; only the plain re-read (§358, §325) reports an undefined one as undefined. pdflatex: 4 "Missing
/// \endcsname inserted", 2 "Undefined control sequence", 3 "Extra \endcsname" (the repro's oracle line).
#[test]
fn a_noexpanded_undefined_cs_ends_the_name_as_missing_endcsname() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/expansion-primitives/csname_noexpand_ends_the_name.tex"
  );
  let (log, _xml) = convert_files_with(tex, &[], Some("[rawstyles,rawclasses]latexml.sty"));
  assert_eq!(
    diagnostics(&log),
    [
      r"unexpected:\bar",
      r"unexpected:\foo",
      r"unexpected:\endcsname",
      r"unexpected:\undefinedzz",
      r"undefined:\undefinedzz",
      r"unexpected:\endcsname",
      r"unexpected:\undefinedyy",
      r"undefined:\undefinedyy",
      r"unexpected:\endcsname",
    ],
    "{log}"
  );
}
