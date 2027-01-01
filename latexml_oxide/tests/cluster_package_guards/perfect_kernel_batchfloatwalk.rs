//! FLOATWALK: what a float needs to know of a paragraph (which of its images have words beside them) is read once for
//! all its images, not once for each (`latex_constructs::ParagraphLines`): 1211.2024 and math0701084, PiCTeX curves of
//! ten thousand `{picture}`s in one paragraph, timed out.
use latexml::util::test::convert_with_then;

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch64::post_with,
};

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

/// The alternatives of an XSLT `match` pattern, as the name of the last step and the count of its predicates.
fn last_steps(pattern: &str) -> Vec<(String, usize)> {
  let mut steps = vec![(String::new(), 0)];
  let (mut depth, mut quote) = (0, None);
  for c in pattern.chars() {
    let step = steps.last_mut().expect("a step");
    match c {
      _ if quote.is_some() => quote = quote.filter(|&q| q != c),
      '\'' | '"' => quote = Some(c),
      '[' => {
        step.1 += usize::from(depth == 0);
        depth += 1;
      },
      ']' => depth -= 1,
      _ if depth > 0 || c.is_whitespace() => {},
      '|' => steps.push((String::new(), 0)),
      '/' => *step = (String::new(), 0),
      _ => step.0.push(c),
    }
  }
  steps
}

/// For a pattern with a predicate libxslt counts the node's siblings again whenever the last one of its name had another
/// parent: each picture of a PiCTeX curve whose dot is a text (math0701084: 136 G of 181 G instructions). The rule is on
/// the sheets, as libxslt tells no count. A pattern of two predicates it looks up in a list of all its matches.
#[test]
fn no_pattern_of_the_page_counts_the_siblings_of_a_text() {
  let sheets = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../latexml_post/resources/XSLT"
  );
  let mut queue: Vec<String> = ["html5", "html4", "xhtml5", "xhtml", "epub3"]
    .map(|name| format!("LaTeXML-{name}.xsl"))
    .to_vec();
  let (mut next, mut found) = (0, Vec::new());
  while let Some(sheet) = queue.get(next).cloned() {
    next += 1;
    let text = std::fs::read_to_string(format!("{sheets}/{sheet}")).expect("a sheet");
    let parsed = roxmltree::Document::parse(&text).expect("a stylesheet");
    for node in parsed.descendants() {
      let attribute = |name| node.attribute(name).unwrap_or_default();
      match node.tag_name().name() {
        "import" | "include" if !queue.iter().any(|q| q == attribute("href")) => {
          queue.push(attribute("href").to_string());
        },
        "template" => found.extend(
          last_steps(attribute("match"))
            .into_iter()
            .filter(|(name, count)| {
              *count > 0 && ["ltx:text", "ltx:*", "*", "node()"].contains(&name.as_str())
            })
            .map(|(name, count)| (sheet.clone(), name, count)),
        ),
        _ => {},
      }
    }
  }
  assert!(
    queue.iter().any(|sheet| sheet == "LaTeXML-common.xsl"),
    "the imports are followed: {queue:?}"
  );
  let known = [
    // (a \parbox among the boxes of its width, and a text that holds a table: few on a page)
    ("LaTeXML-common.xsl", "ltx:*", 2),
    ("LaTeXML-structure-xhtml.xsl", "ltx:text", 2),
  ];
  found.sort();
  assert_eq!(
    found,
    known.map(|(sheet, name, count)| (sheet.to_string(), name.to_string(), count)),
    "put the test in the template, as the sheets' `ltx:text` does"
  );
}

/// The first words after each `<name …>` tag of a page that `has` the text given, in order.
fn words_after(page: &str, name: &str, has: &str) -> Vec<String> {
  page
    .match_indices(&format!("<{name} "))
    .filter_map(|(at, _)| {
      let (tag, rest) = page[at..].split_once('>')?;
      let words = rest
        .split('<')
        .map(|run| run.split_once('>').map_or(run, |(_, text)| text).trim())
        .find(|text| !text.is_empty())?;
      tag.contains(has).then(|| words.to_string())
    })
    .collect()
}

/// A control of both answers in every place a small picture or a box 0pt wide can have: the drawings of a float, the
/// phantoms and the boxes that keep to one line, the same when each is asked once a line.
#[test]
fn small_pictures_and_zero_width_texts_on_the_page() {
  if !latexml::util::test::check_requirements(&["wrapfig.sty"]) {
    return;
  }
  let (log, xml, ()) = convert_with_then(
    include_str!(
      "../../../tools/perfect_kernel/repros/captions-floats/small_pictures_and_zero_width_texts_everywhere.tex"
    ),
    Some("ar5iv.sty"),
    |_| (),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let page = post_with(&xml, "resources/XSLT/LaTeXML-html5.xsl");
  assert_eq!(
    words_after(&page, "svg", "class=\"ltx_picture").join(" "),
    "a1 a2 a3 a4 a5 a6 a7 a8 a9 d1 d2 d3 c8 d5 d6 d7 d8 d9 e1 e2 e3 e4 e5 e6",
    "the drawings of a float"
  );
  assert_eq!(
    words_after(&page, "svg", "").len(),
    38,
    "every picture, those of c8 in one"
  );
  assert_eq!(
    words_after(&page, "span", "visibility:hidden").join(" "),
    "g1 g2 g3 g4 g5 g6 g8",
    "the phantoms"
  );
  assert_eq!(
    words_after(&page, "span", "white-space:nowrap"),
    [
      "d7", "h1", "h2", "h3 h3", "h4 h4", "h5 h5", "g4", "g5", "h8 h8"
    ],
    "the boxes 0pt wide"
  );
}

/// A control: a text nests 400 deep in the page, as with Perl's two templates. A level of templates more in each (a named
/// template, an `xsl:choose`) ends the page at 245 or 327, libxslt's depth limit being 1,000 (`set_xslt_max_depth`).
#[test]
fn a_text_nests_as_deep_as_with_a_phantom_template() {
  let xml = format!(
    r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><para><p>{}deep{}</p></para></document>"#,
    "<text>".repeat(400),
    "</text>".repeat(400)
  );
  let page = post_with(&xml, "resources/XSLT/LaTeXML-html5.xsl");
  assert!(
    page.contains(&format!("deep{}</p>", "</span>".repeat(400))),
    "{page}"
  );
}
