//! Red/green guards for ENUMNEXTLINE: enumitem's description `style=nextline` and `style=multiline`
//! (enumitem.sty:456-482) are kept as a class on the list, which the bundled CSS lays out (issue 1210,
//! OXIDIZED_DESIGN_DIVERGENCES #1264). The XML rows are the repros' `% row:` lines (list-structure); this guard is the
//! HTML end: the class reaches each `<dl>`, beside the list's `leftmargin` style, and the bundled stylesheet written
//! with the page lays it out.
use std::process::Command;

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Each `<dl>`'s `id`, `class` and `style`, in document order.
fn description_lists(html: &str) -> Vec<(String, String, String)> {
  let open = regex::Regex::new(r"<dl\b[^>]*>").unwrap();
  let attr = |tag: &str, name: &str| {
    regex::Regex::new(&format!(r#"\s{name}="([^"]*)""#))
      .unwrap()
      .captures(tag)
      .map(|c| c[1].to_string())
      .unwrap_or_default()
  };
  open
    .find_iter(html)
    .map(|m| {
      let tag = m.as_str();
      (attr(tag, "id"), attr(tag, "class"), attr(tag, "style"))
    })
    .collect()
}

/// A `\setlist[description]{style=nextline}` list (and its nested list), a list's own `style=multiline` with
/// `leftmargin=*`, its `style=nextline` with `leftmargin=2cm`, and a `sameline` list: the `<dl>`s carry the style's
/// class beside `ltx_description` and the margin's class or style; `LaTeXML.css`, written beside the page, lays
/// out both classes. Repros list-structure/enumitem_description_style_{nextline_setlist,list_keys}.
#[test]
fn description_style_class_reaches_the_html() {
  let tex = r"\documentclass{article}
\usepackage{enumitem}
\setlist[description]{style=nextline}
\begin{document}
\begin{description}
\item[A label much longer than the margin] outer text.
  \begin{description}\item[Inner] inner text.\end{description}
\end{description}
\begin{description}[leftmargin=*,style=multiline]\item[Flush multiline label] flush text.\end{description}
\begin{description}[leftmargin=2cm]\item[Margined] margined text.\end{description}
\begin{description}[style=sameline]\item[Same line] sameline text.\end{description}
\end{document}
";
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join("t.tex"), tex).expect("write t.tex");
  let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["t.tex", "--dest", "t.html", "--timeout=110"])
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  let html = std::fs::read_to_string(workdir.path().join("t.html")).expect("t.html");
  let lists = description_lists(&html);
  let expected = [
    ("S0.I1", "ltx_description ltx_description_nextline", ""),
    (
      "S0.I1.ix1.I1",
      "ltx_description ltx_description_nextline",
      "",
    ),
    (
      "S0.I2",
      "ltx_description ltx_leftmargin_flush ltx_description_multiline",
      "",
    ),
    (
      "S0.I3",
      "ltx_description ltx_description_nextline",
      "--ltx-enum-leftmargin:2cm;",
    ),
    ("S0.I4", "ltx_description", ""),
  ];
  let expected: Vec<(String, String, String)> = expected
    .iter()
    .map(|(id, class, style)| (id.to_string(), class.to_string(), style.to_string()))
    .collect();
  assert_eq!(lists, expected, "{html}");
  let css = std::fs::read_to_string(workdir.path().join("LaTeXML.css")).expect("LaTeXML.css");
  for selector in [
    "dl.ltx_description.ltx_description_nextline > dt.ltx_item",
    "dl.ltx_description.ltx_description_nextline > dd.ltx_item",
    "dl.ltx_description.ltx_description_multiline > dd.ltx_item",
  ] {
    assert!(css.contains(selector), "LaTeXML.css lacks {selector}");
  }
  // The multiline label column is at least the indent and grows to the label's longest word, up to the room the
  // body column's floor leaves (half the list, or all but the indent): a longer word breaks there, never
  // hyphenating; the label keeps the item spacing (`dd.ltx_item`'s 0.5em) below it.
  assert_eq!(
    css_rule(&css, "dl.ltx_description.ltx_description_multiline"),
    [
      "display:grid",
      "grid-template-columns:minmax(var(--ltx-desc-indent),min-content) \
       minmax(min(50%,100% - var(--ltx-desc-indent)),1fr)",
      "align-items:baseline",
    ]
  );
  assert_eq!(
    css_rule(
      &css,
      "dl.ltx_description.ltx_description_multiline > dt.ltx_item"
    ),
    [
      "grid-column:1",
      "float:none",
      "text-align:left",
      "margin-right:0",
      "margin-bottom:0.5em",
      "padding-right:0.5em",
      "overflow-wrap:break-word",
      "hyphens:manual",
      "white-space:normal",
    ]
  );
}

/// Each `<dl>`'s `id` and `class`, the classes of the `<ul>`/`<ol>`/`<dl>` lists enclosing it (outermost first), and
/// the classes of its own `<dt>`s, in document order.
fn description_contexts(html: &str) -> Vec<(String, String, Vec<String>, Vec<String>)> {
  let tag = regex::Regex::new(concat!(
    r#"<(/?)(ul|ol|dl|dt)\b"#,
    r#"(?:[^>]*?\sid="([^"]*)")?(?:[^>]*?\sclass="([^"]*)")?"#
  ))
  .unwrap();
  let mut open: Vec<(String, Option<usize>)> = Vec::new();
  let mut lists: Vec<(String, String, Vec<String>, Vec<String>)> = Vec::new();
  for c in tag.captures_iter(html) {
    let class = c.get(4).map_or("", |m| m.as_str()).to_string();
    match (&c[1], &c[2]) {
      ("/", "dt") => {},
      ("/", _) => {
        open.pop();
      },
      (_, "dt") => {
        if let Some(&(_, Some(at))) = open.last() {
          lists[at].3.push(class);
        }
      },
      (_, "dl") => {
        let id = c.get(3).map_or("", |m| m.as_str()).to_string();
        let enclosing = open.iter().map(|(class, _)| class.clone()).collect();
        open.push((class.clone(), Some(lists.len())));
        lists.push((id, class, enclosing, Vec::new()));
      },
      _ => open.push((class, None)),
    }
  }
  lists
}

/// A `style=multiline` description (and the one nested in it) inside an `itemize` item, one inside an `enumerate`
/// item, and a `style=nextline` one inside an `itemize` item: each label is a `dt.ltx_item` inside the
/// `.ltx_itemize .ltx_item, .ltx_enumerate .ltx_item` rule's `white-space:nowrap`, so the description's label rules
/// set `white-space:normal` (else the label never wraps: it runs over the body and off a narrow page). Repro
/// list-structure/enumitem_description_style_inside_an_item_list.
#[test]
fn description_label_wraps_inside_an_item_list() {
  let tex = r"\documentclass{article}
\usepackage{enumitem}
\begin{document}
\begin{itemize}
\item Outer item.
  \begin{description}[style=multiline]
  \item[Antidisestablishmentarianismcharacteristically] Inner body text.
  \item[Short] Second inner body.
    \begin{description}[style=multiline]
    \item[Pneumonoultramicroscopicsilicovolcanoconiosis] Doubly nested body text.
    \end{description}
  \end{description}
\end{itemize}
\begin{enumerate}
\item Outer item.
  \begin{description}[style=multiline]
  \item[Responsibilities and duties of the team] Short body.
  \end{description}
\end{enumerate}
\begin{itemize}
\item Outer item.
  \begin{description}[style=nextline]
  \item[A rather long label of several words that is wider than a phone screen] Inner body text.
  \end{description}
\end{itemize}
\end{document}
";
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join("t.tex"), tex).expect("write t.tex");
  let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["t.tex", "--dest", "t.html", "--timeout=110"])
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  let html = std::fs::read_to_string(workdir.path().join("t.html")).expect("t.html");
  let multiline = "ltx_description ltx_description_multiline";
  let nextline = "ltx_description ltx_description_nextline";
  let strings = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
  let expected = vec![
    (
      "S0.I1.i1.I1".to_string(),
      multiline.to_string(),
      strings(&["ltx_itemize"]),
      strings(&["ltx_item", "ltx_item"]),
    ),
    (
      "S0.I1.i1.I1.ix2.I1".to_string(),
      multiline.to_string(),
      strings(&["ltx_itemize", multiline]),
      strings(&["ltx_item"]),
    ),
    (
      "S0.I2.i1.I2".to_string(),
      multiline.to_string(),
      strings(&["ltx_enumerate"]),
      strings(&["ltx_item"]),
    ),
    (
      "S0.I3.i1.I1".to_string(),
      nextline.to_string(),
      strings(&["ltx_itemize"]),
      strings(&["ltx_item"]),
    ),
  ];
  assert_eq!(description_contexts(&html), expected, "{html}");
  let css = std::fs::read_to_string(workdir.path().join("LaTeXML.css")).expect("LaTeXML.css");
  assert_eq!(
    css_rule(&css, ".ltx_itemize .ltx_item,\n.ltx_enumerate .ltx_item"),
    ["display: list-item", "white-space:nowrap"]
  );
  assert_eq!(
    css_rule(
      &css,
      "dl.ltx_description.ltx_description_nextline > dt.ltx_item"
    ),
    [
      "clear:left",
      "box-sizing:border-box",
      "min-width:var(--ltx-desc-indent)",
      "max-width:100%",
      "margin-right:0",
      "padding-right:0.5em",
      "white-space:normal",
    ]
  );
  // The multiline label's whole rule, `white-space:normal` last, is pinned by
  // `description_style_class_reaches_the_html`.
}

/// The declarations of the rule whose selector list is exactly `selector`, whitespace-trimmed, in order.
fn css_rule(css: &str, selector: &str) -> Vec<String> {
  let at = css
    .match_indices(selector)
    .map(|(at, _)| at)
    .find(|&at| {
      let line_start = css[..at].rfind(['\n', '}']).map_or(0, |i| i + 1);
      css[line_start..at].trim().is_empty()
        && css[at + selector.len()..].trim_start().starts_with('{')
    })
    .unwrap_or_else(|| panic!("no rule `{selector} {{…}}`"));
  let body = &css[at..];
  let open = body.find('{').unwrap() + 1;
  let close = body.find('}').unwrap();
  body[open..close]
    .split(';')
    .map(str::trim)
    .filter(|d| !d.is_empty())
    .map(str::to_string)
    .collect()
}
