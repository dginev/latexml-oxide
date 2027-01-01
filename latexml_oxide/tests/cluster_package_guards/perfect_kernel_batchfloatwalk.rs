//! FLOATWALK: what a float needs to know of a paragraph (which of its images have words beside them) is read once for
//! all its images, not once for each (`latex_constructs::ParagraphLines`): 1211.2024 and math0701084, PiCTeX curves of
//! ten thousand `{picture}`s in one paragraph, timed out.
use latexml::util::test::convert_with_then;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// A figure of `count` times `thing` in one `\mbox`, after `before`: Errors, Warnings, pictures and the paragraphs read.
fn reads(count: usize, before: &str, thing: &str) -> (usize, usize, usize, usize) {
  let tex = format!(
    "\\documentclass{{article}}\\usepackage{{graphicx}}\\begin{{document}}\n\\begin{{figure}}\\mbox{{{before}{}}}\
     \\caption{{Dots.}}\\end{{figure}}\n\\end{{document}}\n",
    thing.repeat(count)
  );
  let (log, xml, reads) = convert_with_then(&tex, Some("ar5iv.sty"), |_| {
    latexml_engine::latex_constructs::paragraph_reads()
  });
  let pictures = xml.matches("<picture ").count();
  (error_count(&log), warning_count(&log), pictures, reads)
}

/// The bound is on the reads, not on time: they do not grow with the pictures (two walks: whether the float is sized, and
/// what each thing in it states).
#[test]
fn a_float_reads_a_paragraph_once_a_walk() {
  const DOT: &str = "\\begin{picture}(4,4)\\put(2,2){\\circle*{1}}\\end{picture}";
  let turned = format!("\\rotatebox{{90}}{{{DOT}}}");
  for count in [10, 200] {
    assert_eq!(reads(count, "", DOT), (0, 0, count, 2), "{count} dots");
    assert_eq!(
      reads(count, "Word ", DOT),
      (0, 0, count, 1),
      "{count} dots after a word"
    );
    assert_eq!(
      reads(count, "", &turned),
      (0, 0, count, 1),
      "{count} turned dots"
    );
  }
}
