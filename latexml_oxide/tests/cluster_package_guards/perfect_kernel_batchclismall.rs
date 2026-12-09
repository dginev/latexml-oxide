//! CLISMALL: latexml.sty's `tokenlimit` holds past a file open, as `--token-limit` does (Perl latexml.sty.ltxml
//! L97-99 sets `$LaTeXML::TOKEN_LIMIT`, which nothing raises).

use std::path::Path;

use super::perfect_kernel_batchcliwire::run_in;

const DIR: &str = concat!(
  env!("CARGO_MANIFEST_DIR"),
  "/../tools/perfect_kernel/repros/cli-options"
);

/// `\usepackage[tokenlimit=1000000]{latexml}`, an `\input`, then a loop reading about 2.4M tokens: the loop trips
/// the limit, as in Perl's latexmlc. Any later file open (l3backend's at `\begin{document}`, the `\input`'s) used to
/// raise the option's limit to the 20G default (`gullet::scale_token_limit_to_source`): no Fatal.
#[test]
fn batchclismall_tokenlimit_option_holds_past_an_input() {
  let dir = tempfile::tempdir().expect("tempdir");
  let name = "tokenlimit_option_after_input.tex";
  std::fs::copy(Path::new(DIR).join(name), dir.path().join(name)).expect("stage the repro");
  std::fs::create_dir(dir.path().join("tokenlimit_input")).expect("stage the input's directory");
  std::fs::copy(
    Path::new(DIR).join("tokenlimit_input/sub.tex"),
    dir.path().join("tokenlimit_input/sub.tex"),
  )
  .expect("stage the input");
  let r = run_in(dir, &[name, "--dest=out.xml"], &[]);
  let fatals: Vec<&str> = r
    .stderr
    .lines()
    .filter(|l| l.starts_with("Fatal:"))
    .collect();
  assert_eq!(
    fatals,
    ["Fatal:Timeout:TokenLimit Token limit of 1000000 exceeded, infinite loop?"],
    "{}",
    r.stderr
  );
  // The Fatal alone: no Error before it.
  assert_eq!(super::error_count(&r.stderr), 1, "{}", r.stderr);
}
