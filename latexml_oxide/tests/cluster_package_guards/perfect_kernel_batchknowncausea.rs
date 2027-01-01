//! Guard of batch KNOWNCAUSEA: a class binding loads the table packages its class loads. `\extrarowheight` is array's
//! (array.sty:248), not the kernel's, so a paper that relies on the class for it needs the binding to load array.
use latexml::util::test::{assert_element, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Each class without its file (none is in TeX Live), with the line of the class that loads array and the warnings the
/// class gives of its own. `iucr`, `vmsta`, `rmaa` and `copernicus` have a copy in most papers, which loads its own.
#[test]
fn a_class_binding_loads_the_table_packages_of_its_class() {
  let classes = [
    ("copernicus", 1),     // 1212.3100's copy:953, 977
    ("optica-article", 0), // 2208.11826:170
    ("pnas-new", 1),       // 1706.06282:115
    ("ptephy", 0),         // 1211.6214:50
    ("vmsta", 1),          // 1806.03850:152
    ("ieeeoj", 0),         // 2608.19980:4908
    ("ieeetj", 0),         // 2510.05542:4892
    ("IEEEojcsys", 0),     // 2206.03535:4886
    ("iucr", 1),           // 1707.09045:539
    ("MRM", 0),            // 2202.01479:293, 525
    ("rmaa", 1),           // 0802.0849:142
  ];
  for (class, warnings) in classes {
    let (log, xml) = convert_with(
      &format!(
        "\\documentclass{{{class}}}\n\\newcolumntype{{L}}{{>{{\\bfseries}}l}}\n\\begin{{document}}\n\
         \\setlength\\extrarowheight{{2pt}}\n\\the\\extrarowheight:\n\
         \\begin{{tabular}}{{Ll}}a&b\\\\c&d\\end{{tabular}}\n\\end{{document}}\n"
      ),
      None,
    );
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, warnings),
      "{class}: {log}"
    );
    assert_element(
      &xml,
      "para",
      &[r#"xml:id="p1""#],
      r#"<para xml:id="p1"><p>2.0pt:<tabular vattach="middle"><tbody><tr><td align="left"><text font="bold">a</text></td><td align="left">b</td></tr><tr><td align="left"><text font="bold">c</text></td><td align="left">d</td></tr></tbody></tabular></p></para>"#,
    );
  }
}
