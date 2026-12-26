//! Red/green guards for batch ALGXRETURNEND: in algorithmicx's noEnd style the text after a hidden `\End…` starts its
//! own unnumbered line, as the hidden end's `\item[]\nointerlineskip` does in TeX (algorithmicx.sty:193-198); the
//! hidden end's empty line takes no space, a `\label` on an unnumbered line names the last numbered one, and
//! algpseudocodex's right `\Comment` after a hidden end stays on the line above. Each guard asserts whole listings (one
//! its children in order) and the diagnostics by count.
use super::perfect_kernel_batch57::assert_elements;

/// The block indentation (`\hskip\ALG@tlm`, algpseudocode's 1.5em a level) of one level and of two: an em and an en
/// space, three em spaces.
const ONE_LEVEL: &str = "\u{2003}\u{2002}";
const TWO_LEVELS: &str = "\u{2003}\u{2003}\u{2003}";

/// The indentation the line of `body` states for the page (`--ltx-line-indent`), as an attribute; it may stand in the
/// line's coloured text.
fn stated(body: &str) -> &'static str {
  let body = match body.split_once('>') {
    Some((tag, inside)) if tag.starts_with("<text") => inside,
    _ => body,
  };
  if body.starts_with(TWO_LEVELS) {
    r#" cssstyle="--ltx-line-indent:3em""#
  } else if body.starts_with(ONE_LEVEL) {
    r#" cssstyle="--ltx-line-indent:1.5em""#
  } else {
    ""
  }
}

/// The lines of the hidden-end listings: line 1 "while c do", line 2 "a" indented, in `code` (algpseudocodex's line
/// box, or none), then "return b" on an untagged line of its own.
fn while_return_lines(code: Option<&str>) -> String {
  let a = match code {
    Some(class) => format!(r#"{ONE_LEVEL}<text class="{class}" xml:id="algx1.l2.2">a</text>"#),
    None => format!("{ONE_LEVEL}a"),
  };
  [
    r#"<listingline xml:id="algx1.l1"><tags><tag><text fontsize="80%" xml:id="algx1.l1.1">1:</text></tag><tag role="refnum">1</tag></tags><text font="bold" xml:id="algx1.l1.2">while</text> c <text font="bold" xml:id="algx1.l1.3">do</text></listingline>"#,
    r#"<listingline cssstyle="--ltx-line-indent:1.5em" xml:id="algx1.l2"><tags><tag><text fontsize="80%" xml:id="algx1.l2.1">2:</text></tag><tag role="refnum">2</tag></tags>"#,
    &a,
    r#"</listingline><listingline xml:id="algx1.l2a"><text font="bold" xml:id="algx1.l2a.1">return</text> b</listingline>"#,
  ]
  .concat()
}

/// algpseudocodex's default noEnd (`\algtext*{EndWhile}`, algpseudocodex.sty:756-766): `\EndWhile\Return b` sets
/// "return b" on its own unnumbered line under "a" (pdflatex); it was appended to line 2, "2: a return b", as Perl's
/// binding opens no line for the hidden end (algorithmicx.sty.ltxml:48-52, KNOWN_PERL_ERRORS #1471). Witness
/// 2405.03553. Distinct: the algpseudocodex line box and its own `\lx@algorithmicx@endlist`, which closes the hidden
/// line. Repro listings-algorithms/algorithmicx_hidden_end_text_starts_its_own_line.
#[test]
fn hidden_end_text_starts_its_own_line() {
  let listing = [
    r#"<listing class="ltx_algpx_indlines" xml:id="p1.1"><listingline xml:id="algx1.l0"><tags><tag><text font="bold" xml:id="algx1.l0.1">Require:</text></tag></tags><text class="ltx_algpx_code" xml:id="algx1.l0.2">data</text></listingline>"#,
    &while_return_lines(Some("ltx_algpx_code")),
    "</listing>",
  ]
  .concat();
  assert_elements(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/algorithmicx_hidden_end_text_starts_its_own_line.tex"
    ),
    "ar5iv.sty",
    (0, 0),
    &[("listing", "p1.1", &listing)],
  );
}

/// The same with algpseudocode `[noend]` (algpseudocode.sty:18, :66; pdflatex "return b" on its own line, Perl and
/// the base "2: a return b"). Distinct: the algorithmicx binding's own line close, no line box.
#[test]
fn algpseudocode_noend_text_starts_its_own_line() {
  let listing = [
    "<listing xml:id=\"p1.1\">",
    &while_return_lines(None),
    "</listing>",
  ]
  .concat();
  assert_elements(
    r"\documentclass{article}
\usepackage[noend]{algpseudocode}
\begin{document}
\begin{algorithmic}[1]
\While{c}
\State a
\EndWhile
\Return b
\end{algorithmic}
\end{document}",
    "ar5iv.sty",
    (0, 0),
    &[("listing", "p1.1", &listing)],
  );
}

/// No-regression guard (green on the base, where a hidden end opened no line; red without the removal of an empty
/// hidden line): hidden ends in a row, before a `\State` and last in the listing leave no line, and a `\label` after
/// one names the last numbered line before it, as `\ref` prints "3" in pdflatex (Perl the same). Distinct: the removal path, and the
/// label it moves. Repro listings-algorithms/algpseudocode_noend_hidden_ends_leave_no_line.
#[test]
fn hidden_ends_leave_no_empty_line() {
  let line = |n: usize, labels: &str, text: &str| {
    format!(
      r#"<listingline{}{labels} xml:id="algx1.l{n}"><tags><tag><text fontsize="80%" xml:id="algx1.l{n}.1">{n}:</text></tag><tag role="refnum">{n}</tag></tags>{text}</listingline>"#,
      stated(text)
    )
  };
  let keyword = |n: usize, k: &str, c: &str, d: &str| {
    format!(
      r#"<text font="bold" xml:id="algx1.l{n}.2">{k}</text> {c} <text font="bold" xml:id="algx1.l{n}.3">{d}</text>"#
    )
  };
  let listing = [
    "<listing xml:id=\"p1.1\">".to_string(),
    line(1, "", &keyword(1, "while", "c", "do")),
    line(
      2,
      "",
      &format!("{ONE_LEVEL}{}", keyword(2, "for", "i", "do")),
    ),
    line(3, " labels=\"LABEL:w\"", &format!("{TWO_LEVELS}a")),
    line(4, "", "x"),
    line(5, "", &keyword(5, "while", "d", "do")),
    line(6, "", &format!("{ONE_LEVEL}y")),
    "</listing>".to_string(),
  ]
  .concat();
  assert_elements(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/algpseudocode_noend_hidden_ends_leave_no_line.tex"
    ),
    "ar5iv.sty",
    (0, 0),
    &[("listing", "p1.1", &listing)],
  );
}

/// A numbered line of listing `alg`: its tag, its number and `body`; `labels` is the attribute's value or "".
fn numbered_line(alg: usize, n: usize, labels: &str, body: &str) -> String {
  let labels = if labels.is_empty() {
    String::new()
  } else {
    format!(r#" labels="{labels}""#)
  };
  format!(
    r#"<listingline{}{labels} xml:id="algx{alg}.l{n}"><tags><tag><text fontsize="80%" xml:id="algx{alg}.l{n}.1">{n}:</text></tag><tag role="refnum">{n}</tag></tags>{body}</listingline>"#,
    stated(body)
  )
}

/// A block opener's text, "while c do": keyword, condition, keyword, the keywords bold, numbered from `.2` in line
/// `n` of listing `alg`.
fn opener(alg: usize, n: usize, (k, c, d): (&str, &str, &str)) -> String {
  format!(
    r#"<text font="bold" xml:id="algx{alg}.l{n}.2">{k}</text> {c} <text font="bold" xml:id="algx{alg}.l{n}.3">{d}</text>"#
  )
}

/// A `\label` on an unnumbered line names the last numbered line before it, as `\@currentlabel` is the last
/// `\ALG@step` (algorithmicx.sty:77) and pdflatex prints "See 2, 3 and 1.": a hidden end's line kept by the text after
/// it (`\EndWhile\label{w}` then `\Return b`), a hidden end's empty line after a kept untagged one (the walk passes
/// it), and the second of two `\Statex` lines (pre-existing: the label stayed on the `\Statex` line and `\ref` printed
/// its id). Distinct: the label move from any unnumbered line, kept or removed, and the `\ref` it gives. Repro
/// listings-algorithms/algorithmicx_label_names_the_last_numbered_line.
#[test]
fn a_label_on_an_unnumbered_line_names_the_last_numbered_one() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/algorithmicx_label_names_the_last_numbered_line.tex"
  );
  let return_b = |alg: usize, n: &str, indent: &str| {
    format!(
      r#"<listingline{} xml:id="algx{alg}.l{n}">{indent}<text font="bold" xml:id="algx{alg}.l{n}.1">return</text> b</listingline>"#,
      stated(indent)
    )
  };
  let first = [
    r#"<listing xml:id="p1.1">"#.to_string(),
    numbered_line(1, 1, "", &opener(1, 1, ("while", "c", "do"))),
    numbered_line(1, 2, "LABEL:w", &format!("{ONE_LEVEL}a")),
    return_b(1, "2a", ""),
    "</listing>".to_string(),
  ]
  .concat();
  let second = [
    r#"<listing xml:id="p1.2">"#.to_string(),
    numbered_line(2, 1, "", &opener(2, 1, ("while", "c", "do"))),
    numbered_line(
      2,
      2,
      "",
      &format!("{ONE_LEVEL}{}", opener(2, 2, ("while", "d", "do"))),
    ),
    numbered_line(2, 3, "LABEL:v", &format!("{TWO_LEVELS}a")),
    return_b(2, "3a", ONE_LEVEL),
    numbered_line(2, 4, "", "z"),
    "</listing>".to_string(),
  ]
  .concat();
  let third = [
    r#"<listing xml:id="p1.3">"#.to_string(),
    numbered_line(3, 1, "LABEL:s", "a"),
    r#"<listingline xml:id="algx3.l1a">b</listingline><listingline xml:id="algx3.l1b">c</listingline>"#.to_string(),
    numbered_line(3, 2, "", "z"),
    "</listing>".to_string(),
  ]
  .concat();
  assert_elements(tex, "ar5iv.sty", (0, 0), &[
    ("listing", "p1.1", &first),
    ("listing", "p1.2", &second),
    ("listing", "p1.3", &third),
  ]);
  let html = super::perfect_kernel_batch78j::html_of(tex);
  let reference = |id: &str, n: &str| {
    format!(
      r##"<a href="#{id}" title="" class="ltx_ref"><span class="ltx_text ltx_ref_tag">{n}</span></a>"##
    )
  };
  latexml::util::test::assert_element(
    &html,
    "p",
    &[r#"id="p1.4""#],
    &format!(
      r#"<p class="ltx_p" id="p1.4">See {}, {} and {}.</p>"#,
      reference("algx1.l2", "2"),
      reference("algx2.l3", "3"),
      reference("algx3.l1", "1")
    ),
  );
}

/// algpseudocodex's right `\Comment` right after a hidden end, the hidden end's line still empty, continues the line
/// above, as tabto's display (`\abovedisplayskip=-\baselineskip`, tabto.sty:101-143; algpseudocodex.sty:896-909)
/// sets it there in pdflatex: `\EndIf\Comment{tail}` on "b"'s line 4; after two hidden ends and a `\color` (which
/// sets no ink) on line 3, the text after it with it; a hidden end's line holding "return b" keeps its comment.
/// Distinct: the comment's own path (`resume_line_before_empty_hidden_end`), at the hidden line's open state rather
/// than its close. Row ALGXENDCOMMENT. Repro listings-algorithms/algpseudocodex_comment_after_hidden_end_stays_on_its_line.
#[test]
fn a_right_comment_after_a_hidden_end_continues_the_line_above() {
  // algpseudocodex's `\algpx@beginComment` is `$\triangleright$~`.
  let nbsp = '\u{a0}';
  let comment = |alg: usize, n: &str, k: usize, color: &str, text: &str| {
    format!(
      r##"<text class="ltx_algpx_comment"{color} cssstyle="float:right" xml:id="algx{alg}.l{n}.{k}"><Math mode="inline" tex="\triangleright" text="triangleright" xml:id="algx{alg}.l{n}.m1"><XMath xml:id="algx{alg}.l{n}.m1.1"><XMTok color="#808080" name="triangleright" role="ADDOP">▹</XMTok></XMath></Math><text color="#808080" font="italic" xml:id="algx{alg}.l{n}.{k}.1">{nbsp}{text}</text></text>"##
    )
  };
  let code = |alg: usize, n: usize, color: &str, text: &str| {
    format!(r#"<text class="ltx_algpx_code"{color} xml:id="algx{alg}.l{n}.2">{text}</text>"#)
  };
  let red = r##" color="#FF0000""##;
  let first = [
    r#"<listing class="ltx_algpx_indlines" xml:id="p1.1">"#.to_string(),
    numbered_line(1, 1, "", &opener(1, 1, ("if", "c", "then"))),
    numbered_line(1, 2, "", &format!("{ONE_LEVEL}{}", code(1, 2, "", "a"))),
    numbered_line(
      1,
      3,
      "",
      r#"<text font="bold" xml:id="algx1.l3.2">else</text>"#,
    ),
    numbered_line(
      1,
      4,
      "",
      &format!(
        "{ONE_LEVEL}{}{}",
        code(1, 4, "", "b"),
        comment(1, "4", 3, "", "tail")
      ),
    ),
    numbered_line(1, 5, "", &code(1, 5, "", "z")),
    "</listing>".to_string(),
  ]
  .concat();
  let second = [
    r#"<listing class="ltx_algpx_indlines" xml:id="p1.2">"#.to_string(),
    numbered_line(2, 1, "", &opener(2, 1, ("while", "c", "do"))),
    numbered_line(
      2,
      2,
      "",
      &format!("{ONE_LEVEL}{}", opener(2, 2, ("for", "i", "do"))),
    ),
    numbered_line(
      2,
      3,
      "",
      &format!(
        r#"{TWO_LEVELS}{}{}<text{red} xml:id="algx2.l3.4">x</text>"#,
        code(2, 3, "", "a"),
        comment(2, "3", 3, red, "more")
      ),
    ),
    numbered_line(2, 4, "", &code(2, 4, red, "z")),
    "</listing>".to_string(),
  ]
  .concat();
  let third = [
    r#"<listing class="ltx_algpx_indlines" xml:id="p1.3">"#.to_string(),
    numbered_line(3, 1, "", &opener(3, 1, ("if", "c", "then"))),
    numbered_line(3, 2, "", &format!("{ONE_LEVEL}{}", code(3, 2, "", "a"))),
    format!(
      r#"<listingline xml:id="algx3.l2a"><text font="bold" xml:id="algx3.l2a.1">return</text> b{}</listingline>"#,
      comment(3, "2a", 2, "", "kept")
    ),
    "</listing>".to_string(),
  ]
  .concat();
  assert_elements(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/algpseudocodex_comment_after_hidden_end_stays_on_its_line.tex"
    ),
    "ar5iv.sty",
    (0, 0),
    &[
      ("listing", "p1.1", &first),
      ("listing", "p1.2", &second),
      ("listing", "p1.3", &third),
    ],
  );
}

/// A hidden end's line holding no ink leaves no line, its marks joining the line above; ink, in a mark or a frame
/// too, keeps it (pdflatex; KNOWN_PERL_ERRORS #1471). Distinct: the weighing (`sets`) and the fold. Repros
/// listings-algorithms/algpseudocode_noend_hidden_end_without_ink_leaves_no_line, algpseudocodex_hidden_end_marks_*.
#[test]
fn a_hidden_end_holding_no_ink_leaves_no_line() {
  let red = |id: &str, font: &str, text: &str| {
    format!(r##"<text color="#FF0000"{font} xml:id="algx1.{id}">{text}</text>"##)
  };
  let bold = r#" font="bold""#;
  let red_opener = |n: usize, c: &str| {
    format!(
      "{}{}{}",
      red(&format!("l{n}.2"), bold, "while"),
      red(&format!("l{n}.3"), "", &format!(" {c} ")),
      red(&format!("l{n}.4"), bold, "do")
    )
  };
  let first = [
    r#"<listing xml:id="p1.1">"#.to_string(),
    numbered_line(1, 1, "", &opener(1, 1, ("while", "c", "do"))),
    numbered_line(1, 2, "", &format!("{ONE_LEVEL}a")),
    numbered_line(
      1,
      3,
      "",
      &format!("{}{}", red_opener(3, "d"), red("l3.5", "", "")),
    ),
    numbered_line(1, 4, "", &red("l4.2", "", &format!("{ONE_LEVEL}b"))),
    numbered_line(
      1,
      5,
      "",
      &format!("{}{}", red_opener(5, "e"), red("l5.5", "", "")),
    ),
    numbered_line(
      1,
      6,
      "",
      &format!(
        r##"{}<picture height="1" width="1" xml:id="algx1.l6a.pic1"><svg:svg color="#FF0000" height="0.072em" overflow="visible" style="font-size:1rem" version="1.1" viewBox="0 0 1 1" width="0.072em"><svg:g transform="translate(0,1) matrix(1 0 0 -1 0 0)"/></svg:svg></picture>"##,
        red("l6.2", "", &format!("{ONE_LEVEL}c"))
      ),
    ),
    numbered_line(1, 7, "", &red("l7.2", "", "z")),
    "</listing>".to_string(),
  ]
  .concat();
  let second = [
    r#"<listing xml:id="p1.2">"#.to_string(),
    numbered_line(2, 1, "", &opener(2, 1, ("while", "c", "do"))),
    numbered_line(2, 2, "", &format!("{ONE_LEVEL}a")),
    r#"<listingline xml:id="algx2.l2a"><rule height="1.0pt" width="10.0pt"/></listingline>"#
      .to_string(),
    numbered_line(2, 3, "", "z"),
    "</listing>".to_string(),
  ]
  .concat();
  assert_elements(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/algpseudocode_noend_hidden_end_without_ink_leaves_no_line.tex"
    ),
    "ar5iv.sty",
    (0, 0),
    &[("listing", "p1.1", &first), ("listing", "p1.2", &second)],
  );
  // hyperref adds each line's `autoref` tag; the code is algpseudocodex's line box.
  let line = |n: usize, body: &str| {
    format!(
      r#"<listingline{} xml:id="algx1.l{n}"><tags><tag><text fontsize="80%" xml:id="algx1.l{n}.1">{n}:</text></tag><tag role="autoref">{n}<text xml:id="algx1.l{n}.2"/></tag><tag role="refnum">{n}</tag></tags>{body}</listingline>"#,
      stated(body)
    )
  };
  let keywords = |n: usize, (k, c, d): (&str, &str, &str)| {
    format!(
      r#"<text font="bold" xml:id="algx1.l{n}.3">{k}</text> {c} <text font="bold" xml:id="algx1.l{n}.4">{d}</text>"#
    )
  };
  let code = |n: usize, text: &str| {
    format!(r#"<text class="ltx_algpx_code" xml:id="algx1.l{n}.3">{text}</text>"#)
  };
  let marks = [
    r#"<listing class="ltx_algpx_indlines" xml:id="p1.1">"#.to_string(),
    line(1, &keywords(1, ("if", "c", "then"))),
    line(2, &format!(r#"{ONE_LEVEL}{}<anchor xml:id="t"/>"#, code(2, "a"))),
    line(3, &code(3, "z")),
    line(4, &keywords(4, ("if", "d", "then"))),
    line(
      5,
      &format!(
        r##"{ONE_LEVEL}{}<anchor xml:id="u"/><text class="ltx_algpx_comment" cssstyle="float:right" xml:id="algx1.l5.4"><Math mode="inline" tex="\triangleright" text="triangleright" xml:id="algx1.l5.m1"><XMath xml:id="algx1.l5.m1.1"><XMTok color="#808080" name="triangleright" role="ADDOP">▹</XMTok></XMath></Math><text color="#808080" font="italic" xml:id="algx1.l5.4.1">{}tail</text></text>"##,
        code(5, "b"),
        '\u{a0}'
      ),
    ),
    line(6, &keywords(6, ("while", "e", "do"))),
    line(7, &format!("{ONE_LEVEL}{}", code(7, "c"))),
    r#"<listingline xml:id="algx1.l7a"><picture fill="none" height="30.0pt" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="algx1.l7a.pic1"/></listingline>"#.to_string(),
    line(8, &code(8, "y")),
    "</listing>".to_string(),
  ]
  .concat();
  assert_elements(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/algpseudocodex_hidden_end_marks_join_the_line_above.tex"
    ),
    "ar5iv.sty",
    (0, 0),
    &[
      ("listing", "p1.1", &marks),
      (
        "p",
        "p1.2",
        r#"<p xml:id="p1.2">See <ref idref="t">there</ref> and <ref idref="u">here</ref>.</p>"#,
      ),
    ],
  );
  // An anchor holding text, the same before the right `\Comment`, and an empty `\fbox` keep their line.
  let ink = [
    r#"<listing class="ltx_algpx_indlines" xml:id="p1.1">"#.to_string(),
    line(1, &keywords(1, ("if", "c", "then"))),
    line(2, &format!("{ONE_LEVEL}{}", code(2, "a"))),
    r#"<listingline xml:id="algx1.l2a"><anchor xml:id="t">more</anchor></listingline>"#.to_string(),
    line(3, &code(3, "z")),
    line(4, &keywords(4, ("if", "d", "then"))),
    line(5, &format!("{ONE_LEVEL}{}", code(5, "b"))),
    format!(
      r##"<listingline xml:id="algx1.l5a"><anchor xml:id="u">x</anchor><text class="ltx_algpx_comment" cssstyle="float:right" xml:id="algx1.l5a.1"><Math mode="inline" tex="\triangleright" text="triangleright" xml:id="algx1.l5a.m1"><XMath xml:id="algx1.l5a.m1.1"><XMTok color="#808080" name="triangleright" role="ADDOP">▹</XMTok></XMath></Math><text color="#808080" font="italic" xml:id="algx1.l5a.1.1">{}tail</text></text></listingline>"##,
      '\u{a0}'
    ),
    line(6, &keywords(6, ("while", "e", "do"))),
    line(7, &format!("{ONE_LEVEL}{}", code(7, "c"))),
    r##"<listingline xml:id="algx1.l7a"><text cssstyle="padding:3.0pt" framecolor="#000000" framed="rectangle" xml:id="algx1.l7a.1"/></listingline>"##.to_string(),
    line(8, &code(8, "y")),
    "</listing>".to_string(),
  ]
  .concat();
  assert_elements(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/algpseudocodex_hidden_end_ink_in_a_mark_keeps_its_line.tex"
    ),
    "ar5iv.sty",
    (0, 0),
    &[
      ("listing", "p1.1", &ink),
      (
        "p",
        "p1.2",
        r#"<p xml:id="p1.2">See <ref idref="t">there</ref> and <ref idref="u">here</ref>.</p>"#,
      ),
    ],
  );
}

/// Under `--comments` a source comment after a hidden end stays, between the lines, when the empty line goes (it went
/// with the line). Distinct: the removal's non-element nodes. The listing's children, in order (the comment's text is
/// repeated by the comment path, a pre-existing defect this does not pin).
#[test]
fn a_comment_after_a_hidden_end_stays_when_its_line_goes() {
  let dir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(
    dir.path().join("t.tex"),
    r"\documentclass{article}
\usepackage[noend]{algpseudocode}
\begin{document}
\begin{algorithmic}[1]
\While{c}
\State a
\EndWhile % end of the loop
\State z
\end{algorithmic}
\end{document}
",
  )
  .expect("write t.tex");
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "t.tex",
      "--dest",
      "t.xml",
      "--comments",
      "--timeout=110",
      "--preload=ar5iv.sty",
    ])
    .current_dir(dir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  use super::perfect_kernel_batch46::{error_count, warning_count};
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let xml = std::fs::read_to_string(dir.path().join("t.xml")).expect("read t.xml");
  let doc = roxmltree::Document::parse(&xml).expect("parse t.xml");
  let listing = doc
    .descendants()
    .find(|n| n.has_tag_name("listing"))
    .expect("a listing");
  let children: Vec<String> = listing
    .children()
    .filter(|n| !(n.is_text() && n.text().is_some_and(|t| t.trim().is_empty())))
    .map(|n| {
      if n.is_comment() {
        format!(
          "comment {}",
          n.text()
            .unwrap_or_default()
            .split_whitespace()
            .take(4)
            .collect::<Vec<_>>()
            .join(" ")
        )
      } else {
        format!(
          "{} {}",
          n.tag_name().name(),
          n.attribute(("http://www.w3.org/XML/1998/namespace", "id"))
            .unwrap_or_default()
        )
      }
    })
    .collect();
  assert_eq!(
    children,
    [
      "listingline algx1.l1",
      "listingline algx1.l2",
      "comment %end of the loop",
      "listingline algx1.l3"
    ],
    "{xml}"
  );
}
