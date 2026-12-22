//! NESTPARSE: a formula in the text box of another formula is parsed by its nearest enclosing parse, and again only
//! while another reading could change it (`latexml_math_parser::parser::nested`), not by every enclosing one.
use latexml::util::test::{convert_with, convert_with_then};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";
const ROWS: &str =
  include_str!("../../../tools/perfect_kernel/repros/math-parse/nested_formulas_are_read_once.tex");

/// `depth` boxes around `a+b`, each as `around` writes it: the log's counts and the formulas parsed.
fn reads(depth: usize, around: fn(&str) -> String) -> (usize, usize, usize) {
  let formula = (0..depth).fold(String::from("a+b"), |inner, _| around(&inner));
  let tex =
    format!("\\documentclass{{article}}\\begin{{document}}\n${formula}$\n\\end{{document}}\n");
  let (log, _, reads) = convert_with_then(&tex, Some(PRELOAD), |_| {
    latexml_math_parser::formula_reads()
  });
  (error_count(&log), warning_count(&log), reads)
}

/// The bound is on the parses, not on time: one a formula, where the box stands in the formula's own list and where it
/// stands in an argument (whose parse and whose formula's both met it: 758 parses at depth 8, prftree's shape).
#[test]
fn the_parses_grow_with_the_depth() {
  for depth in [4, 12, 20] {
    let boxed = |inner: &str| format!("P\\vdash\\hbox{{a ${inner}$ b}}");
    assert_eq!(reads(depth, boxed), (0, 0, depth + 1), "\\hbox, {depth}");
    let subscript = |inner: &str| format!("P_{{\\hbox{{a ${inner}$ b}}}}");
    assert_eq!(
      reads(depth, subscript),
      (0, 0, depth + 1),
      "a script, {depth}"
    );
  }
  // One that never parses is read again by the parses around it, four times at the most.
  let failed = |inner: &str| format!("\\mathrel{{\\hbox{{a ${inner}$ b}}P\\vdash)+)(}}");
  let (errors, _, reads) = reads(12, failed);
  assert_eq!(errors, 0);
  assert!(reads <= 4 * 13, "{reads} parses of 13 formulas");
}

/// Each formula of a paragraph, in order: `!` when it is flagged unparsed, and its reading (`-`: none); then the
/// XMWraps left in the paragraph.
fn readings(paragraph: &str) -> (Vec<String>, usize) {
  let formulas = paragraph
    .split("<Math ")
    .skip(1)
    .map(|formula| {
      let tag = &formula[..formula.find('>').expect("a start tag")];
      let flag = if tag.contains("ltx_math_unparsed") {
        "!"
      } else {
        ""
      };
      let text = tag
        .split_once(" text=\"")
        .map_or("-", |(_, text)| &text[..text.find('"').expect("a value")]);
      format!("{flag}{text}")
    })
    .collect();
  (formulas, paragraph.matches("<XMWrap").count())
}

/// The readings base 7b4bed3162d gave, byte for byte: B, C and D nest formulas that fail to parse, E's middle one shows
/// its nested one's second reading, F has two side by side, G `\text`, `\mbox` and a tabular. H's innermost never
/// settles: the base put five invisible times into it, now three.
#[test]
fn nested_formulas_keep_their_readings() {
  let (log, xml) = convert_with(ROWS, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 4), "{log}");
  let rows: Vec<_> = xml.split("<para ").skip(1).map(readings).collect();
  assert_eq!(rows.len(), 8, "{xml}");
  assert_eq!((rows[0].0.len(), rows[0].1), (13, 0), "A: {xml}");
  let expected: [(&[&str], usize); 7] = [
    (&["!-", "!-", "!-"], 3),
    (&["!-", "[b P⊢)+)( c] / 2", "-"], 2),
    (
      &[
        "![a \u{2062}b \u{2062}c (a,b dP⊢)+)( eP⊢)+)( f]@P@proves@)@+@)@(",
        "!delimited-)@(limit-from@([b \u{2062}c (a,b dP⊢)+)( e]@P@proves@), +)) * list@()",
        "!delimited-)@(limit-from@([c (a,b d]@P@proves@), +)) * list@()",
        "delimited-(@(list@(a, b))",
      ],
      9,
    ),
    (
      &[
        "[on =a a,b.\u{2062}P⊢)+)( b] / 2",
        "[a a,b.\u{2062}P⊢)+)( b] = absent",
        "!formulae@(list@(a, b), delimited-)@(limit-from@(P@proves@), +)) * list@())",
      ],
      5,
    ),
    (
      &[
        "[a +ab and (c,d)] / [b [a,b)] + [c +cd]",
        "a + b",
        "vector@(c, d)",
        "closed-open-interval@(a, b)",
        "c + d",
      ],
      2,
    ),
    (
      &[
        "x = [if =yon &gt;a0 or =zt &gt;b0c]",
        "y = [on &gt;a0]",
        "a &gt; 0",
        "z = Array[[[t &gt;b0]], [c]]",
        "b &gt; 0",
      ],
      0,
    ),
    (
      &[
        "square-root@([on on on on on \u{2062})+)\u{2062}\u{2062}(c])",
        "square-root@([on on on on \u{2062})+)\u{2062}\u{2062}(c])",
        "square-root@([on on on \u{2062})+)\u{2062}\u{2062}(c])",
        "square-root@([on on \u{2062})+)\u{2062}\u{2062}(c])",
        "square-root@([on \u{2062})+)\u{2062}\u{2062}(c])",
        "delimited-)@(limit-from@(list@(), +)) * delimited-(@(Array[[c]])",
      ],
      2,
    ),
  ];
  for ((row, expected), name) in rows[1..]
    .iter()
    .zip(expected)
    .zip(["B", "C", "D", "E", "F", "G", "H"])
  {
    let formulas: Vec<&str> = row.0.iter().map(String::as_str).collect();
    assert_eq!((formulas.as_slice(), row.1), expected, "{name}");
  }
}

/// A formula left behind by its enclosing formula's second reading is not read: read, in a phantom, it dropped the ids
/// its copy in the document holds (`No node found with id=…`, and an Error in post).
#[test]
fn a_formula_left_behind_is_not_read() {
  let tex = "\\documentclass{article}\\begin{document}\n\
             $\\phantom{\\hbox{k $\\hbox{a $a,b.$ b}+y$}}+b$\n\\end{document}\n";
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let references: Vec<&str> = xml
    .split("<XMRef idref=\"")
    .skip(1)
    .map(|reference| &reference[..reference.find('"').expect("a value")])
    .collect();
  assert!(!references.is_empty(), "{xml}");
  for id in references {
    assert!(xml.contains(&format!("xml:id=\"{id}\"")), "{id}: {xml}");
  }
}
