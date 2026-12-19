//! Red/green guards for batch DTL1: the two pgfmath parser bugs behind pgfplots' "Dimension too large" (52,200
//! Warnings on 2010.05701, 2205.15714, 2311.08887, 2604.09771, 2311.02367, which pdflatex compiles cleanly). One
//! table of the values pdflatex prints, each row's oracle (pdflatex `!` count and value, Perl's count) in its repro
//! header; the error side ("Dimension too large") is a row of `error_boundary`. Mechanism B's pure-parser values are
//! rows of `pgfmath_golden_tests` (latexml_package). QA11A's row: when the natives compute (2606.14412).
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// One repro: its source, the files beside it, its exact (errors, warnings), whole elements `(tag, attributes,
/// element)` and start tags the output holds.
struct Row {
  name:     &'static str,
  tex:      &'static str,
  files:    &'static [(&'static str, &'static str)],
  counts:   (usize, usize),
  elements: &'static [(&'static str, &'static str, &'static str)],
  holds:    &'static [&'static str],
}

const ROWS: &[Row] = &[
  // A (value side): `\wd`/`\ht`/`\dp` of a box named by a register or by digits, scaled, summed, negated — the
  // pdflatex values (Perl pgfmath.code.tex.ltxml:696-701; `\wd0` beyond Perl, OXIDIZED_DESIGN_DIVERGENCES #1004).
  Row {
    name:     "pgfmath_box_dimensions",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_box_dimensions.tex"
    ),
    files:    &[],
    counts:   (0, 0),
    elements: &[
      (
        "para",
        "xml:id=\"p1\"",
        r#"<para xml:id="p1"><p xml:id="p1.1">[100.0][7.0][3.0]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p2\"",
        r#"<para xml:id="p2"><p xml:id="p2.1">[50.0][4.0][2.0][50.0]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p3\"",
        r#"<para xml:id="p3"><p xml:id="p3.1">[200.0][45.0][2.0][-1.0]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p4\"",
        r#"<para xml:id="p4"><p xml:id="p4.1">[30.0][25.0]</p></para>"#,
      ),
    ],
    holds:    &[],
  },
  // A (safe twin): tikzscale sizes a pgfplots axis to 5cm by `\wd` of its measuring box (tikzscale.sty:392,
  // 522-524); pdflatex 142.26459pt, 0 `!` (ours 142.26471pt and the scale 0.77832 until pgfmath computed on scaled
  // points, PGFMATHSP). Read as 0 the scale clamped: 2 Errors, 104 "Dimension too large".
  Row {
    name:     "pgfmath_tikzscale_width",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_tikzscale_width.tex"
    ),
    files:    &[(
      "pgfmath_tikzscale_width.tikz",
      include_str!(
        "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_tikzscale_width.tikz"
      ),
    )],
    counts:   (0, 0),
    elements: &[(
      "para",
      "xml:id=\"p1\"",
      r#"<para xml:id="p1"><p xml:id="p1.1">[142.26459pt]</p></para>"#,
    )],
    holds:    &[
      r#"<picture height="137.12" width="196.85" xml:id="p2.pic1">"#,
      "matrix(0.77834 0.0 0.0 0.77834 -12.78 -14.34)",
    ],
  },
  // B (safe twin): unary minus binds below `^` (pgf's `neg` 500, pgfmathfunctions.basic.code.tex:46-49), so the
  // Gaussian `exp(-(\y)^2)` stays below 1 and the plot is 1.6cm wide (2311.02367); pdflatex 0 `!`, [-4.0]; Perl 0.
  // Read as (-2)^2: [4.0], 2 "Dimension too large", a 22606.82 px picture.
  // Its 20 points are pdflatex's (its PDF) since pgfmath computes on scaled points (PGFMATHSP; 8 were 0.01-0.02 off).
  Row {
    name:     "pgfmath_neg_binds_below_power",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_neg_binds_below_power.tex"
    ),
    files:    &[],
    counts:   (0, 0),
    elements: &[(
      "para",
      "xml:id=\"p1\"",
      r##"<para xml:id="p1"><p xml:id="p1.1">[-4.0]<picture height="213.15" width="62.26" xml:id="p1.pic1"><svg:svg height="15.405em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 62.26 213.15" width="4.5em"><svg:g fill="#000000" stroke="#000000" stroke-width="0.4pt" transform="translate(0,213.15) matrix(1 0 0 -1 0 0) translate(0.23,0) translate(0,106.58)"><svg:path d="M 0.04 -106.3 L 0.18 -95.11 L 0.67 -83.92 L 2.07 -72.73 L 5.47 -61.54 L 12.27 -50.35 L 23.42 -39.16 L 38.03 -27.97 L 52.54 -16.78 L 61.75 -5.59 L 61.75 5.59 L 52.54 16.78 L 38.03 27.97 L 23.42 39.16 L 12.27 50.35 L 5.47 61.54 L 2.07 72.73 L 0.67 83.92 L 0.18 95.11 L 0.04 106.3" style="fill:none"/></svg:g></svg:svg></picture></p></para>"##,
    )],
    holds:    &[],
  },
  // A (value side, DTL1e): a box named by an expl3 register, `\wd\l_my_box*2`, read by its token's name (revDTL1b
  // S2; `cs_at`, PGR1b); pdflatex 0 `!`, A[80.0]. Read as `\l` then box 0: A[30.0], 1 Warning.
  Row {
    name:     "pgfmath_box_named_by_expl3",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_box_named_by_expl3.tex"
    ),
    files:    &[],
    counts:   (0, 0),
    elements: &[(
      "para",
      "xml:id=\"p1\"",
      r#"<para xml:id="p1"><p xml:id="p1.1">A[80.0]</p></para>"#,
    )],
    holds:    &[],
  },
  // The tokens-to-text hand-off (DTL1e): a control word's skipped space is kept before a letter, so `\mydim r` and
  // `\wd\mybox r` read the register and the box, then `r` (revDTL1b P1); pdflatex 0 `!`. Welded to `\mydimr`: [0.0]
  // three times, silently.
  Row {
    name:     "pgfmath_space_after_control_word",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_space_after_control_word.tex"
    ),
    files:    &[],
    counts:   (0, 0),
    elements: &[(
      "para",
      "xml:id=\"p1\"",
      r#"<para xml:id="p1"><p xml:id="p1.1">[114.59155][2291.83105][229.1831]</p></para>"#,
    )],
    holds:    &[],
  },
  // One parse for `\pgfmathparse` and `\pgfmathsetmacro` (DTL1f, revDTL1e B1): pdflatex [114.59155] on both sides
  // (our last digit was f64 arithmetic, 114.59156, until pgfmath computed on scaled points, PGFMATHSP); read apart,
  // [0.0].
  // The `\widthof` twins err in TeX: `pgfmath_calc_names_err.tex`, pgf's Error each (revDTL1f S1, EB1, PGF1007).
  Row {
    name:     "pgfmath_setmacro_parses_as_pgfmathparse",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_setmacro_parses_as_pgfmathparse.tex"
    ),
    files:    &[],
    counts:   (0, 0),
    elements: &[(
      "para",
      "xml:id=\"p1\"",
      r#"<para xml:id="p1"><p xml:id="p1.1">[114.59155][114.59155]</p></para>"#,
    )],
    holds:    &[],
  },
  // pgf expands, then lets calc's names (revDTL1f B1): a user's `\ratio`/`\real` at every entry point, the `+` path
  // unparsed; the pdflatex values. Letting first: DTL1f [0.0][1][0.0pt][0][0.0] /[345.0pt][345.0pt]… (0 E); Perl
  // [0][1][0.0pt][0][0] (4 E) /[345.0pt][345.0pt]… (4 E).
  Row {
    name:     "pgfmath_expands_before_calc_lets",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_expands_before_calc_lets.tex"
    ),
    files:    &[],
    counts:   (0, 0),
    elements: &[
      (
        "para",
        "xml:id=\"p1\"",
        r#"<para xml:id="p1"><p xml:id="p1.1">[5.0][4.0][5.0pt][5][5.0]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p2\"",
        r#"<para xml:id="p2"><p xml:id="p2.1">[172.5pt][177.5pt][5.0pt][0.5pt]</p></para>"#,
      ),
    ],
    holds:    &[],
  },
  // Every parse sets both units flags globally (revDTL1f P1): the pdflatex flags; DTL1f [N][Y][N][Y] [N][Y][N].
  Row {
    name:     "pgfmath_parse_sets_units_flags_globally",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_parse_sets_units_flags_globally.tex"
    ),
    files:    &[],
    counts:   (0, 0),
    elements: &[
      (
        "para",
        "xml:id=\"p1\"",
        r#"<para xml:id="p1"><p xml:id="p1.1">[Y][N][Y][N]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p2\"",
        r#"<para xml:id="p2"><p xml:id="p2.1">[Y][N][Y]</p></para>"#,
      ),
    ],
    holds:    &[],
  },
  // PGR1: pgf's number and control-sequence operands (pgfmathparser.code.tex:426-600) — `0bp`, a space inside a
  // number, `\dimexpr` and its siblings, a count in place of a number before it (1106.3771, 1711.06128, 1612.03043);
  // the pure-parser shapes are rows of `pgfmath_golden_tests`.
  Row {
    name:     "pgfmath_grammar_gaps",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_grammar_gaps.tex"
    ),
    files:    &[],
    counts:   (0, 0),
    elements: &[
      (
        "para",
        "xml:id=\"p1\"",
        r#"<para xml:id="p1"><p xml:id="p1.1">[1.0u][2.0u][-4.5-]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p2\"",
        r#"<para xml:id="p2"><p xml:id="p2.1">[5-][31-][9.0-][150.0-][2.0u]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p3\"",
        r#"<para xml:id="p3"><p xml:id="p3.1">[8.0u][4.0u][4.0u][12-][13.0-][4.0-]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p4\"",
        r#"<para xml:id="p4"><p xml:id="p4.1">[4-][4-][12.0u][6.0u]</p></para>"#,
      ),
    ],
    holds:    &[],
  },
  // PGR1b: a register whose name is no letters run (`\pal@data1H` from `\csname`, `\l_x_dim`) is one token, bare and
  // in an e-TeX operand TeX re-reads (pagelayout's manuals: 165 + 9 Errors on int163a); the pdflatex values.
  // int163a: [0.0u]×6 … 2 E, 15 W; Perl 24 E, 82 W (KNOWN_PERL_ERRORS #1226).
  Row {
    name:     "pgfmath_csname_register_operands",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_csname_register_operands.tex"
    ),
    files:    &[],
    counts:   (0, 0),
    elements: &[
      (
        "para",
        "xml:id=\"p1\"",
        r#"<para xml:id="p1"><p xml:id="p1.1">[6-][6-][1-][3.0u][6.0u][7.0u]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p2\"",
        r#"<para xml:id="p2"><p xml:id="p2.1">[1.0u][19.0u][12-][-2.0u]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p3\"",
        r#"<para xml:id="p3"><p xml:id="p3.1">[6.0pt][2.0pt][9.0pt]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p4\"",
        r#"<para xml:id="p4"><p xml:id="p4.1">[4.0u][3.0u]</p></para>"#,
      ),
      (
        "para",
        "xml:id=\"p5\"",
        r#"<para xml:id="p5"><p xml:id="p5.1">[6.0u][6.0-][a-][1.5]</p></para>"#,
      ),
    ],
    holds:    &[],
  },
  // QA11A: the natives compute when digested, after the assignment whose optional-space scan expanded them (2606.14412:
  // 55 Errors); main 03ec8caaf70: [1:0.5] [2:6.0] [3:3.0] [4:1.0] [5:5] [7:0.0,0.06976] [8:91.0] [9:91.0], and two
  // spaces before rows 10 and 11 (no `\ignorespaces`), which only `holds` sees; Perl the same values (KPE #1274).
  Row {
    name:     "pgfmath_natives_compute_when_digested",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_natives_compute_when_digested.tex"
    ),
    files:    &[],
    counts:   (0, 0),
    elements: &[(
      "para",
      "xml:id=\"p1\"",
      r#"<para xml:id="p1"><p xml:id="p1.1">[1:0.2] [2:3.0] [3:5.0] [4:6.0] [5:7] [6:5.0] [7:0.0,1.0] [8:5.0]
        [9:5.0] [10:5.0] [11:3.0pt]</p></para>"#,
    )],
    holds:    &["[9:5.0]\n[10:5.0]\n[11:3.0pt]</p>"],
  },
];

/// Every row converted once, in-process: exact counts, the whole elements.
#[test]
fn batchdtl1_pgfmath_rows() {
  for row in ROWS {
    let (log, xml) = convert_files_with(row.tex, row.files, Some("ar5iv.sty"));
    let name = row.name;
    assert_eq!(error_count(&log), row.counts.0, "{name}: errors\n{log}");
    assert_eq!(warning_count(&log), row.counts.1, "{name}: warnings\n{log}");
    for (tag, attrs, element) in row.elements {
      assert_element(&xml, tag, &[attrs], element);
    }
    for start in row.holds {
      assert!(xml.contains(start), "{name}: no {start:?}\n{xml}");
    }
  }
}
