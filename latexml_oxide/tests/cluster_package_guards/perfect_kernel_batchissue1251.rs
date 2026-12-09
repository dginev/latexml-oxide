//! Issue 1251: a standalone sub-file's preamble is skipped on every route, as standalone.sty's `\sa@documentclass`
//! gobbles it to the sub-file's `\begin{document}` (standalone.sty:602-704), unless the parent loads standalone with
//! `subpreambles`, `sort` or `print`. Each row is one route or one shape of the sub-file, checked against pdflatex (its
//! oracle); the sub-files are in the repro directory loader/standalone_subfile_preamble/kid.
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The sub-file of the issue: an `article` that sets `\standalonetrue` in its preamble.
const CHILD: (&str, &str) = (
  "kid/child.tex",
  include_str!(
    "../../../tools/perfect_kernel/repros/loader/standalone_subfile_preamble/kid/child.tex"
  ),
);

/// A row: name, oracle, the parent, the sub-files beside it, (errors, warnings), the first lines of the diagnostics
/// (each as often as it occurs), the parent's whole `<p xml:id="p1.1">`.
type Row = (
  &'static str,
  &'static str,
  &'static str,
  &'static [(&'static str, &'static str)],
  (usize, usize),
  &'static [&'static str],
  &'static str,
);

const ROWS: &[Row] = &[
  (
    "issue 1251: `\\subimport*` and `\\input` (repro loader/standalone_subfile_preamble/issue1251_subimport_and_input; \
     red on MAINDEC09c: CHILDSTANDALONETEXT twice)",
    "pdflatex 0 `!`, \"this is parent this is child this is child parent after PARENTMAIN\"; Perl 4 errors \
     (`\\standalonetrue`, `\\ifstandalone` undefined)",
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/standalone_subfile_preamble/issue1251_subimport_and_input.tex"
    ),
    &[CHILD],
    (0, 0),
    &[],
    "<p xml:id=\"p1.1\">this is parent this is child this is child parent after PARENTMAIN</p>",
  ),
  (
    "import.sty's `\\import` (red on MAINDEC09c: CHILDSTANDALONETEXT)",
    "pdflatex 0 `!`, \"this is parent this is child parent after PARENTMAIN\"",
    "\\documentclass{article}\n\\usepackage{standalone}\n\\usepackage{import}\n\\begin{document}\nthis is parent\n\
     \\import{kid/}{child}\nparent after \\ifstandalone PARENTSTANDALONE\\else PARENTMAIN\\fi\n\\end{document}\n",
    &[CHILD],
    (0, 0),
    &[],
    SKIPPED_P,
  ),
  (
    "`\\include` (red on MAINDEC09c: CHILDSTANDALONETEXT)",
    "pdflatex 0 `!`, \"this is parent | this is child | parent after PARENTMAIN\" (a page each)",
    "\\documentclass{article}\n\\usepackage{standalone}\n\\begin{document}\nthis is parent\n\\include{kid/child}\n\
     parent after \\ifstandalone PARENTSTANDALONE\\else PARENTMAIN\\fi\n\\end{document}\n",
    &[CHILD],
    (0, 0),
    &[],
    SKIPPED_P,
  ),
  (
    "a sub-file nested in a sub-file (red on MAINDEC09c: OUTERSTANDALONE, CHILDSTANDALONETEXT, OUTERAFTERSTANDALONE)",
    "pdflatex 0 `!`, \"this is parent outer child this is child outer after parent after PARENTMAIN\"",
    "\\documentclass{article}\n\\usepackage{standalone}\n\\begin{document}\nthis is parent\n\\input{kid/outer}\n\
     parent after \\ifstandalone PARENTSTANDALONE\\else PARENTMAIN\\fi\n\\end{document}\n",
    &[
      CHILD,
      (
        "kid/outer.tex",
        include_str!(
          "../../../tools/perfect_kernel/repros/loader/standalone_subfile_preamble/kid/outer.tex"
        ),
      ),
    ],
    (0, 0),
    &[],
    "<p xml:id=\"p1.1\">this is parent outer child this is child outer after parent after PARENTMAIN</p>",
  ),
  (
    "a `\\begin{document}` in a brace group of the preamble is not its end, and `\\begin {document}` is (red on \
     MAINDEC09c: BRACEDSTANDALONE)",
    "pdflatex 0 `!`, \"this is parent braced child parent after PARENTMAIN\" (`\\sa@gobble#1\\begin#2` delimits \
     outside braces)",
    "\\documentclass{article}\n\\usepackage{standalone}\n\\begin{document}\nthis is parent\n\\input{kid/braced}\n\
     parent after \\ifstandalone PARENTSTANDALONE\\else PARENTMAIN\\fi\n\\end{document}\n",
    &[(
      "kid/braced.tex",
      include_str!(
        "../../../tools/perfect_kernel/repros/loader/standalone_subfile_preamble/kid/braced.tex"
      ),
    )],
    (0, 0),
    &[],
    "<p xml:id=\"p1.1\">this is parent braced child parent after PARENTMAIN</p>",
  ),
  (
    "a `{standalone}` sub-file's package is not loaded (red on MAINDEC09c: 0 errors)",
    "pdflatex 1 `!` (Undefined control sequence \\xspace), \"this is parent standalone childR parent after PARENTMAIN\"",
    "\\documentclass{article}\n\\usepackage{standalone}\n\\begin{document}\nthis is parent\n\\input{kid/sa}\n\
     parent after \\ifstandalone PARENTSTANDALONE\\else PARENTMAIN\\fi\n\\end{document}\n",
    &[(
      "kid/sa.tex",
      include_str!(
        "../../../tools/perfect_kernel/repros/loader/standalone_subfile_preamble/kid/sa.tex"
      ),
    )],
    (1, 0),
    &[XSPACE],
    XSPACE_P,
  ),
  (
    "a sub-file's `\\newcommand` of the parent's macro does not run (no-regression: MAINDEC09c the same)",
    "pdflatex 0 `!`, \"clash child says PARENTFOO parent says PARENTFOO\"",
    "\\documentclass{article}\n\\usepackage{standalone}\n\\newcommand{\\foo}{PARENTFOO}\n\\begin{document}\n\
     \\input{kid/clash} parent says \\foo\n\\end{document}\n",
    &[(
      "kid/clash.tex",
      include_str!(
        "../../../tools/perfect_kernel/repros/loader/standalone_subfile_preamble/kid/clash.tex"
      ),
    )],
    (0, 0),
    &[],
    "<p xml:id=\"p1.1\">clash child says PARENTFOO parent says PARENTFOO</p>",
  ),
  (
    "a sub-file with no `\\documentclass` is read whole (no-regression: MAINDEC09c the same)",
    "pdflatex 0 `!`, \"no documentclass child\"",
    "\\documentclass{article}\n\\usepackage{standalone}\n\\begin{document}\n\\input{kid/nodc}\n\\end{document}\n",
    &[(
      "kid/nodc.tex",
      include_str!(
        "../../../tools/perfect_kernel/repros/loader/standalone_subfile_preamble/kid/nodc.tex"
      ),
    )],
    (0, 0),
    &[],
    "<p xml:id=\"p1.1\">no documentclass child</p>",
  ),
  (
    "`[subpreambles]`: the preamble runs in place, scoped to the sub-file (no-regression: MAINDEC09c the same; DG \
     2026-12-09)",
    "pdflatex run 2 0 `!`, \"this is child CHILDSTANDALONETEXT parent after PARENTSTANDALONE\" (the preambles run \
     globally at `\\begin{document}`, standalone.sty:558-574: row SUBPREAMBLEGLOBAL)",
    "\\documentclass{article}\n\\usepackage[subpreambles]{standalone}\n\\begin{document}\nthis is parent\n\
     \\input{kid/child}\nparent after \\ifstandalone PARENTSTANDALONE\\else PARENTMAIN\\fi\n\\end{document}\n",
    &[CHILD],
    (0, 0),
    &[],
    SCOPED_P,
  ),
  (
    "`[sort]` implies `subpreambles` (standalone.sty:136-141; red with the key read as `*subpreambles`)",
    "pdflatex run 2 0 `!`, \"this is child CHILDSTANDALONETEXT parent after PARENTSTANDALONE\" (row SUBPREAMBLEGLOBAL)",
    "\\documentclass{article}\n\\usepackage[sort]{standalone}\n\\begin{document}\nthis is parent\n\
     \\input{kid/child}\nparent after \\ifstandalone PARENTSTANDALONE\\else PARENTMAIN\\fi\n\\end{document}\n",
    &[CHILD],
    (0, 0),
    &[],
    SCOPED_P,
  ),
  (
    "`[subpreambles=false]` skips (red on MAINDEC09c: CHILDSTANDALONETEXT)",
    "pdflatex 0 `!`, \"this is parent this is child parent after PARENTMAIN\"",
    "\\documentclass{article}\n\\usepackage[subpreambles=false]{standalone}\n\\begin{document}\nthis is parent\n\
     \\input{kid/child}\nparent after \\ifstandalone PARENTSTANDALONE\\else PARENTMAIN\\fi\n\\end{document}\n",
    &[CHILD],
    (0, 0),
    &[],
    SKIPPED_P,
  ),
  (
    "`\\standaloneconfig{subpreambles}` after the load is a disabled key (red on MAINDEC09c: CHILDSTANDALONETEXT, 0 \
     warnings)",
    "pdflatex 0 `!`, \"Package xkeyval Warning: key `subpreambles' has been disabled\" (standalone.sty:256), \"this is \
     parent this is child parent after PARENTMAIN\"",
    "\\documentclass{article}\n\\usepackage{standalone}\n\\standaloneconfig{subpreambles}\n\\begin{document}\n\
     this is parent\n\\input{kid/child}\nparent after \\ifstandalone PARENTSTANDALONE\\else PARENTMAIN\\fi\n\
     \\end{document}\n",
    &[CHILD],
    (0, 1),
    &[DISABLED],
    SKIPPED_P,
  ),
];

/// The parent's paragraph when the sub-file's preamble is skipped.
const SKIPPED_P: &str =
  r#"<p xml:id="p1.1">this is parent this is child parent after PARENTMAIN</p>"#;
/// The parent's paragraph when it runs in place, scoped to the sub-file.
const SCOPED_P: &str = r#"<p xml:id="p1.1">this is parent this is child CHILDSTANDALONETEXT parent after PARENTMAIN</p>"#;
const XSPACE_P: &str = r#"<p xml:id="p1.1">this is parent standalone child<ERROR class="undefined" xml:id="p1.1.1">\xspace</ERROR>R parent after PARENTMAIN</p>"#;
const XSPACE: &str = "Error:undefined:\\xspace The token T_CS[\\xspace] is not defined.";
const DISABLED: &str = "Warning:undefined:keyval key `subpreambles' has been disabled";

/// Every row converted once, in-process: the exact counts, each named diagnostic as often as listed, the paragraph.
#[test]
fn standalone_subfile_preamble_is_skipped_on_every_route() {
  for (name, oracle, tex, files, (errors, warnings), messages, p) in ROWS {
    let (log, xml) = convert_files_with(tex, files, Some("ar5iv.sty"));
    assert_eq!(error_count(&log), *errors, "{name} ({oracle}):\n{log}");
    assert_eq!(warning_count(&log), *warnings, "{name} ({oracle}):\n{log}");
    for message in *messages {
      let wanted = messages.iter().filter(|m| *m == message).count();
      let found = log.lines().filter(|line| line == message).count();
      assert_eq!(found, wanted, "{name}: {message}:\n{log}");
    }
    assert_element(&xml, "p", &["xml:id=\"p1.1\""], p);
  }
}
