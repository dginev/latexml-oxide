//! Red/green guards for batch OVERFLOWWRAP: lines the PDF wraps that the HTML page scrolled sideways (ar5iv issues 341,
//! 130, 277) — spverbatim's breakable obeyed spaces, a listings `breaklines` listing, acmart's `\showeprint` link.
use latexml::util::test::{assert_element, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The XML of `tex` converted under ar5iv, which must give no error and no warning.
fn convert_clean(tex: &str) -> String {
  let (log, xml) = latexml::util::test::convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  xml
}

/// The obeyed space is `\@xobeysp` (latex.ltx:15431): spverbatim's `\mbox{}\space` (spverbatim.sty:43) is a plain,
/// breakable space and marks its verbatim `ltx_verbatim_breakspaces`; an obeyed space after `\penalty\@M` stays
/// unmarked (2302.04761). Each empty `<text/>` is spverbatim's `\mbox{}` (row EMPTYMBOXTEXT, pinned as it stands).
/// Distinct: the obeyed-space binding. Repro string-mouth/spverbatim_breakable_spaces.
#[test]
fn spverbatim_spaces_break_where_tex_breaks() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/string-mouth/spverbatim_breakable_spaces.tex"
  ));
  assert_element(
    &xml,
    "verbatim",
    &["xml:id=\"p1.1\""],
    "<verbatim class=\"ltx_verbatim_breakspaces\" font=\"typewriter\" xml:id=\"p1.1\">a<text xml:id=\"p1.1.1\"/> \
     b<text xml:id=\"p1.1.2\"/> <text xml:id=\"p1.1.3\"/> c</verbatim>",
  );
  assert_element(
    &xml,
    "verbatim",
    &["xml:id=\"p2.1\""],
    "<verbatim font=\"typewriter\" xml:id=\"p2.1\">d e</verbatim>",
  );
}

/// The obeyed space is read as the items TeX appends (tex.web §866-868): a box and its group is one item, never read
/// inside (`\hbox{\ }`, `\mbox{\space}`), glue after glue (`\nobreakspace\space`) and a kern are no breakpoint, a
/// number eats the one space after it (`\kern0pt\space`, `\penalty10000\space`), a `\penalty` below 10000 is a
/// breakpoint (`\penalty0`, `\penalty\z@`), and `\hskip` after a character is one. pdflatex's Overfull lines decide
/// each. Distinct: the breakability reader, apart from the binding guarded above. Repro
/// string-mouth/obeyed_space_items_break_as_tex_breaks.
#[test]
fn obeyed_space_reads_boxes_glue_and_penalties_as_tex_does() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/string-mouth/obeyed_space_items_break_as_tex_breaks.tex"
  ));
  let marked: Vec<bool> = xml_elements(&xml, "verbatim", &[])
    .iter()
    .map(|verbatim| {
      verbatim[..verbatim.find('>').unwrap()].contains("class=\"ltx_verbatim_breakspaces\"")
    })
    .collect();
  assert_eq!(
    marked,
    [false, false, false, false, false, true, true, true],
    "{xml}"
  );
}

/// listings' `breaklines` (lstmisc.sty:1308-1326) marks the listing `ltx_lst_breaklines`, set through a style here;
/// a listing without it is unmarked (2203.13474). Distinct: the listing constructor's class. Repro
/// listings-algorithms/lstlisting_breaklines_class.
#[test]
fn lstlisting_breaklines_marks_the_listing() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/lstlisting_breaklines_class.tex"
  ));
  let classes: Vec<String> = xml_elements(&xml, "listing", &[])
    .iter()
    .map(|listing| {
      let start = &listing[..listing.find('>').unwrap()];
      let class = &start[start.find("class=\"").unwrap() + 7..];
      class[..class.find('"').unwrap()].to_string()
    })
    .collect();
  assert_eq!(
    classes,
    ["ltx_lstlisting ltx_lst_breaklines", "ltx_lstlisting"],
    "{xml}"
  );
}

/// The raw markup of the first `<div>` whose start tag begins `<div{start}`, nested divs included, unnormalized: the
/// whitespace between its children is what the test reads.
pub(super) fn raw_div<'a>(html: &'a str, start: &str) -> &'a str {
  let begin = html.find(&format!("<div{start}")).expect(start);
  let mut depth = 0;
  let mut at = begin;
  loop {
    let open = html[at..].find("<div").map(|i| at + i);
    let close = at + html[at..].find("</div>").expect("closed div");
    match open {
      Some(open) if open < close => {
        depth += 1;
        at = open + 4;
      },
      _ => {
        depth -= 1;
        at = close + 6;
        if depth == 0 {
          return &html[begin..at];
        }
      },
    }
  }
}

/// A numbered `breaklines` listing's lines wrap (`white-space:pre-wrap`), so each line holds its number and its code
/// only: the XSLT drops the whitespace of its `ltx:tags`, the XML's indentation, which showed as blank rows (90 px a
/// line at 1280 px, not 18; ar5iv issue 344 under ar5iv.css's `pre`; 2203.13474). Distinct: the post-processor's
/// listing line. Repro listings-algorithms/lstlisting_breaklines_numbered_lines.
#[test]
fn numbered_breaklines_listing_lines_hold_no_indentation() {
  let html = latexml::util::test::convert_to_html_page(include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/lstlisting_breaklines_numbered_lines.tex"
  ))
  .expect("HTML");
  let space = r#"<span class="ltx_text ltx_lst_space"> </span>"#;
  let id = |name: &str| format!(r#"<span class="ltx_text ltx_lst_identifier">{name}</span>"#);
  let expected = [
    r#"<div class="ltx_listing ltx_lst_breaklines ltx_lst_language_Python ltx_lst_numbers_left ltx_lstlisting ltx_listing">"#,
    r#"<div class="ltx_listing_data"><a href="data:text/plain;base64,ZGVmIGYoeCk6CiAgICByZXR1cm4gc29tZV9yZWFsbHlfbG9uZ19mdW5jdGlvbl9uYW1lKGFyZ3VtZW50X29uZSwgYXJndW1lbnRfdHdvLCBhcmd1bWVudF90aHJlZSwgYXJndW1lbnRfZm91ciwgYXJndW1lbnRfZml2ZSk=" download="">⬇</a></div>"#,
    "\n",
    r#"<div id="lstnumberx1" class="ltx_listingline"><span class="ltx_tag ltx_tag_listingline">1</span>"#,
    r#"<span class="ltx_text ltx_lst_keyword ltx_font_bold">def</span>"#,
    space,
    &id("f"),
    "(",
    &id("x"),
    "):\n</div>\n",
    r#"<div id="lstnumberx2" class="ltx_listingline"><span class="ltx_tag ltx_tag_listingline">2</span>"#,
    r#"<span class="ltx_text ltx_lst_space">    </span><span class="ltx_text ltx_lst_keyword ltx_font_bold">return</span>"#,
    space,
    &id("some_really_long_function_name"),
    "(",
    &[&id("argument_one"), &id("argument_two"), &id("argument_three"), &id("argument_four"), &id("argument_five")]
      .map(|arg| arg.as_str())
      .join(&format!(",{space}")),
    ")\n</div>\n</div>",
  ]
  .concat();
  assert_eq!(raw_div(&html, " class=\"ltx_listing "), expected, "{html}");
}

/// acmart.cls:3595-3608 `\showeprint`: an arXiv eprint (the default archive) is linked to its abstract page, another
/// archive's is `#1:#2`; the `.bbl`'s `\providecommand` fallback is not used (2108.07258). Distinct: the acmart
/// binding. Repro class-bindings/acmart_showeprint.
#[test]
fn acmart_showeprint_links_arxiv_eprints() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/acmart_showeprint.tex"
  ));
  assert_eq!(
    xml_elements(&xml, "bibblock", &[]),
    [
      "<bibblock> One. arXiv:<ref class=\"ltx_href\" href=\"https://arxiv.org/abs/2107.06955\">2107.06955</ref></bibblock>",
      "<bibblock> Two. arXiv:<ref class=\"ltx_href\" href=\"https://arxiv.org/abs/https://doi.org/10.1/x\">\
       https://doi.org/10.1/x</ref></bibblock>",
      "<bibblock> Three. hal:hal-01234567</bibblock>",
    ],
    "{xml}"
  );
}
