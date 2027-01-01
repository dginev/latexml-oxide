//! Guards for batch SVGNEST: pictures nested in the labels of pictures, on the HTML page.
use latexml::util::test::{check_requirements, loads};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchoverpicsvg::html_of,
};

/// The HTML page of a document without a diagnostic.
fn clean_page(tex: &str) -> String {
  let (stderr, html) = html_of(tex);
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  html
}

/// Each svg of a page: the element it stands in, by name and first class, and the first word it draws, if any.
fn places(page: &str) -> Vec<String> {
  let (mut open, mut found): (Vec<(String, usize)>, Vec<String>) = (Vec::new(), Vec::new());
  for (at, _) in page.match_indices('<') {
    let Some((tag, _)) = page[at + 1..].split_once('>') else {
      continue;
    };
    let name = tag.split([' ', '/']).next().unwrap_or_default();
    if let Some(closed) = tag.strip_prefix('/') {
      if let Some(i) = open.iter().rposition(|(name, _)| name == closed) {
        open.truncate(i);
      }
      continue;
    }
    if name == "svg" {
      let (parent, from) = open.last().expect("a parent");
      let class = page[*from..]
        .split_once('>')
        .and_then(|(tag, _)| tag.split_once("class=\""))
        .map_or("", |(_, class)| {
          class.split([' ', '"']).next().unwrap_or("")
        });
      let drawing = page[at..]
        .split_once("</svg>")
        .map_or("", |(drawn, _)| drawn);
      let word = drawing
        .split('<')
        .skip(1)
        .filter_map(|run| Some(run.split_once('>')?.1.trim()))
        .find(|text| !text.is_empty())
        .unwrap_or_default();
      found.push(format!("{parent}.{class} {word}"));
    }
    if !tag.starts_with('!') && !["br", "img", "hr", "meta", "link", "input"].contains(&name) {
      open.push((name.to_string(), at));
    }
  }
  found
}

/// Sixty levels build their page, each drawing in an svg of its own; 38 levels did since a label's picture is set in a
/// `foreignObject`.
#[test]
fn sixty_pictures_deep() {
  if !check_requirements(loads::PSTRICKS) {
    return;
  }
  let page = clean_page(include_str!(
    "../../../tools/perfect_kernel/repros/graphics-post/picture_text_before_each_line_sixty_deep.tex"
  ));
  assert_eq!(page.matches("<svg ").count(), 61, "one svg a level");
  assert_eq!(page.matches("<path ").count(), 60, "every line");
  let words = super::perfect_kernel_batch84b::text(&page);
  let drawn: Vec<&str> = words
    .split_whitespace()
    .filter(|word| word.starts_with('t') && word[1..].parse::<usize>().is_ok())
    .collect();
  let texts: Vec<String> = (0..60).map(|i| format!("t{i}")).collect();
  assert_eq!(drawn, texts);
}

/// A control, the same before: the element each picture stands in. The last svgs hold e6 in an outer picture, and the lines
/// after y1, y2 and y3.
#[test]
fn a_picture_in_every_place() {
  if !check_requirements(loads::PSTRICKS) {
    return;
  }
  let page = clean_page(include_str!(
    "../../../tools/perfect_kernel/repros/graphics-post/pictures_in_every_place_and_in_pictures.tex"
  ));
  assert_eq!(places(&page), [
    "h2.ltx_title a1",
    "p.ltx_p a2",
    "span.ltx_note_content a3",
    "span.ltx_text a4",
    "span.ltx_inline-block a5",
    "span.ltx_inline-block a6",
    "span.ltx_inline-block a7",
    "p.ltx_p a8",
    "span.ltx_text a9",
    "span.ltx_text b1",
    "div.ltx_para b2",
    "div.ltx_para b3",
    "span.ltx_tag b4",
    "div.ltx_para b5",
    "blockquote.ltx_quote b6",
    "blockquote.ltx_quote b7",
    "span.ltx_picture_line b8",
    "span.ltx_picture_line b9",
    "mtext. c1",
    "mtext. c2",
    "td.ltx_td c3",
    "td.ltx_td c4",
    "td.ltx_td c5",
    "div.ltx_flex_cell c6",
    "div.ltx_flex_cell c7",
    "figcaption.ltx_caption c8",
    "figure.ltx_figure c9",
    "div.ltx_flex_cell d1",
    "div.ltx_flex_cell d2",
    "p.ltx_p e1",
    "span.ltx_text e2",
    "span.ltx_text e3",
    "td.ltx_td e4",
    "td.ltx_td e5",
    "span.ltx_text e6",
    "span.ltx_text e6",
    "span.ltx_text e7",
    "span.ltx_text y2",
    "span.ltx_text y3",
    "span.ltx_text ",
  ]);
}

/// The ids of the clip paths run without a gap, a label's picture after the outer ones, and each clips the group that
/// follows it.
#[test]
fn each_clip_has_an_id_of_its_own() {
  if !check_requirements(loads::PSTRICKS) {
    return;
  }
  let page = clean_page(include_str!(
    "../../../tools/perfect_kernel/repros/graphics-post/clips_in_nested_pictures.tex"
  ));
  let numbers = |before: &str| -> Vec<String> {
    page
      .split(before)
      .skip(1)
      .map(|rest| rest.chars().take_while(char::is_ascii_digit).collect())
      .collect()
  };
  let ids = numbers("<clipPath id=\"ltx_clip");
  assert_eq!(ids, ["1", "4", "5", "2", "3"]);
  assert_eq!(numbers("clip-path=\"url(#ltx_clip"), ids);
}

/// Past 69 levels there is still no page (row PICNEST): one Fatal, which says how deep the tree is.
#[test]
fn a_hundred_and_twenty_pictures_deep() {
  if !check_requirements(loads::PSTRICKS) {
    return;
  }
  let lines: String = (0..120)
    .map(|i| format!("t{i}\\psline(0,0)({},1)\n", i % 4))
    .collect();
  let (stderr, page) = html_of(&format!(
    "\\documentclass{{article}}\n\\usepackage{{pstricks}}\n\\begin{{document}}\n\\begin{{pspicture}}(0,0)(4,2)\n\
     {lines}\\end{{pspicture}}\n\\end{{document}}\n"
  ));
  assert_eq!((error_count(&stderr), warning_count(&stderr)), (1, 0));
  assert!(
    stderr.contains(
      "Fatal:post:convert Post-processing failed: Post-processing error: XSLT transformation failed: Unknown error \
       applying stylesheet (the tree's elements nest 605 deep; libxslt stops a transformation at 1000 nested steps, \
       several to an element)"
    ),
    "{stderr}"
  );
  assert_eq!(page, "");
}
