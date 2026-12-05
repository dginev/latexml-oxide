//! Guards for QAPRELOAD: a class binding loads xcolor with the options its class does. quantumarticle.cls:337 loads it
//! without `table`, so colortbl and array stay unloaded until the paper asks for them, and ltxgrid's ltxutil, read
//! from a paper's copy of the class, sets its tabulars as in pdflatex (ltxutil.sty:910 `\switch@tabular`).

use latexml::util::test::{
  convert_files_with_setup_then, error_count, warning_count, xml_elements,
};

use super::perfect_kernel_batch84b::text;

/// The cells of `xml`'s one tabular, row by row: a cell's text, or the `tex` of the formula it holds.
fn tabular_cells(xml: &str) -> Vec<Vec<String>> {
  let tabulars = xml_elements(xml, "tabular", &[]);
  assert_eq!(tabulars.len(), 1, "{xml}");
  let cell = |td: &String| match xml_elements(td, "Math", &[]).first() {
    Some(math) => format!(
      "${}$",
      math
        .split("tex=\"")
        .nth(1)
        .and_then(|tex| tex.split('"').next())
        .unwrap_or("")
    ),
    None => text(td),
  };
  xml_elements(&tabulars[0], "tr", &[])
    .iter()
    .map(|row| xml_elements(row, "td", &[]).iter().map(cell).collect())
    .collect()
}

/// Each `Warning:` line of `log`, its first line, trailing space trimmed.
fn warnings(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter(|line| line.starts_with("Warning:"))
    .map(str::trim_end)
    .collect()
}

/// LaTeX's, as pdflatex (latex.ltx `\@onefilewithoptions`: the copy declares `quantumarticle`).
const PROVIDES: &str = "Warning:latex:provides You have requested document class `quantumarticle2', but the document \
                        class provides `quantumarticle'";
/// ltxutil.sty:89's, as pdflatex: the copy sets no `\class@name`.
const CLASS_NAME: &str = "Warning:latex:(\\class@name)  Class ltxutil Warning: You should define the class name \
                          before reading in this package. Using default";
/// ltxgrid.sty:2579's, which pdflatex does not print: our `\@vspace` family is not latex.ltx's (note LTXGRIDVSPACE).
const VSPACE: &str = "Warning:latex:(\\class@name)  Class ltxutil Warning: Failed to recognize \\@vspace, \
                      \\@vspacer, \\@no@pgbk, \\@newline, and \\\\; no patches applied. Please get a more \
                      up-to-date class,";

/// A paper's quantumarticle copy that loads ltxgrid (2502.03242; 2603.11285 and 2510.09575 the same root): one 2x2
/// tabular, no error, as pdflatex (its cells' alignment is row LTXUTILTAB's). The binding's `[table]` preload put
/// array before ltxutil, whose `\@addtopreamble` (ltxutil.sty:1499) then left `\the@toks` and `\@sharp` in every
/// cell's template.
#[test]
fn a_quantumarticle_copy_with_ltxgrid_sets_its_tabular() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/quantumarticle_copy_ltxgrid_tabular.tex"
  );
  let (log, xml, ()) =
    convert_files_with_setup_then(tex, &[], Some("ar5iv.sty"), move || {}, |_| ());
  assert_eq!((error_count(&log), warning_count(&log)), (0, 3), "{log}");
  assert_eq!(warnings(&log), [PROVIDES, CLASS_NAME, VSPACE], "{log}");
  assert!(!xml.contains("<ERROR"), "{xml}");
  assert_eq!(
    tabular_cells(&xml),
    [["Code", "Generator"], ["$[[15,7,3]]$", r"$\mathrm{0x9AF}$"]],
    "{xml}"
  );
}
