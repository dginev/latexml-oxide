//! Guards for ISSUE1133: listings' delimiters read as listings reads them. An `[m]` string (Ada, Matlab, Octave,
//! Scilab, Comsol) opens only where lstmisc.sty:117-125 `\lst@StringDM@m` lets it, so Ada's `Time'Min` and Matlab's
//! transpose `A'` are code (user issue 1133); a string the listing ends inside prints no close delimiter; `[bd]` quotes
//! `\"` and `""`; a new language drops the old one's delimiters, a derived language selects its base first, `[f]`
//! comments keep to their column, and `deletestring`/`deletecomment`/`string=`/`comment=` delete; LSTFOLLOW: an
//! invisible comment prints nothing and a delete key compares the whole entry. Each guard converts its repro under
//! `tools/perfect_kernel/repros/listings-algorithms/` and asserts every listing line whole.

use latexml::util::test::{convert_with, error_count, warning_count};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/",
      $name,
      ".tex"
    ))
  };
}

/// Each listing (block or inline) as its lines' text, a string as `«…»`, a comment as `‹…›`, a keyword as `⟦…⟧`, a
/// tag as `⟨…⟩`, a line's number as `<n>|`.
fn listing_lines(xml: &str) -> Vec<Vec<String>> {
  fn render(node: roxmltree::Node, out: &mut String) {
    if node.is_text() {
      out.push_str(node.text().unwrap_or_default());
      return;
    }
    if node.has_tag_name("tags") {
      let number = node
        .children()
        .find(|tag| tag.has_tag_name("tag") && tag.attribute("role").is_none());
      out.push_str(number.and_then(|tag| tag.text()).unwrap_or_default());
      out.push('|');
      return;
    }
    let classes = node.attribute("class").unwrap_or_default();
    let mark = [
      ("ltx_lst_string", ('«', '»')),
      ("ltx_lst_comment", ('‹', '›')),
      ("ltx_lst_keyword", ('⟦', '⟧')),
      ("ltx_lst_tag", ('⟨', '⟩')),
    ]
    .into_iter()
    .find(|(class, _)| classes.split(' ').any(|c| c == *class))
    .map(|(_, mark)| mark);
    if let Some((open, _)) = mark {
      out.push(open);
    }
    for child in node.children() {
      render(child, out);
    }
    if let Some((_, close)) = mark {
      out.push(close);
    }
  }
  let doc = roxmltree::Document::parse(xml).expect("well-formed XML");
  let line = |node| {
    let mut out = String::new();
    render(node, &mut out);
    out
  };
  doc
    .descendants()
    .filter_map(|node| match node.tag_name().name() {
      "listing" => Some(
        node
          .descendants()
          .filter(|n| n.has_tag_name("listingline"))
          .map(line)
          .collect(),
      ),
      "text"
        if node
          .attribute("class")
          .is_some_and(|c| c.split(' ').any(|c| c == "ltx_lstlisting")) =>
      {
        Some(vec![line(node)])
      },
      _ => None,
    })
    .collect()
}

fn lines(listings: &[&[&str]]) -> Vec<Vec<String>> {
  listings
    .iter()
    .map(|lines| lines.iter().map(ToString::to_string).collect())
    .collect()
}

/// listings_sty.rs `lst_delimiter_opens`: Ada's `[m]'` after the letter of `Time` opens no string, so `Time'Min` and
/// the lines after it are code and no `'` is added after `end if;`; `X := 'a';` holds the string `'a'`, its `'` after a
/// space. Red (base 19d14f7db83): a string from `'Min` to the end, closed by an invented `'`. Repro
/// listings_ada_attribute_tick_opens_no_string (user issue 1133).
#[test]
fn an_ada_attribute_tick_opens_no_string() {
  let (log, xml) = convert_with(
    repro!("listings_ada_attribute_tick_opens_no_string"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    listing_lines(&xml),
    lines(&[&[
      "Time_Difference := Time’Min (Time_Difference, Max_Sleep);",
      "",
      "⟦if⟧ Alarm < Pending_Alarm ⟦then⟧",
      "   Set_Hw_Alarm (Clock_Interval (Time_Difference));",
      "   Pending_Alarm := Alarm;",
      "⟦end⟧ ⟦if⟧;",
      "X := «’a’»;",
    ]]),
    "{xml}"
  );
}

/// `lst_delimiter_opens` on Matlab's `[m]'`: after a letter, a digit, `)`, `]`, `.` or `}` the `'` is a transpose;
/// after `(`, `=`, a line start or a closed string it opens a string (`'it''s'` is two). The inline listing reads alike.
/// Red (base): `B = A';` opens a string and every later string is flipped. Repro
/// listings_matlab_transpose_opens_no_string.
#[test]
fn a_matlab_transpose_opens_no_string() {
  let (log, xml) = convert_with(
    repro!("listings_matlab_transpose_opens_no_string"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    listing_lines(&xml),
    lines(&[
      &[
        "B = A’;",
        "⟦disp⟧(«’hi’»)",
        "x=«’a’»; f(«’b’»)",
        "f(x)’ + [1 2]’ + A.’ + 3’ + x2’ + c{1}’",
        "«’it’»«’s’»",
      ],
      &["B = A’; s = «’q’»"],
    ]),
    "{xml}"
  );
}

/// `lst_class_end_with`: a string the listing ends inside (`[b]`, `[d]`, `[bd]`, `[s]`) prints no close delimiter,
/// and the `bd` arm quotes `\"` (Prolog's `"a\"b"` is one string). One conversion for both: the unclosed `[bd]` string
/// needs the quoting to end where pdflatex ends it. Red (base): `x = 1;"`, `'abc'`, `"a\"` closed at `\"`, `/+ b c+/`.
/// Repro listings_unterminated_string_prints_no_close.
#[test]
fn a_string_the_listing_ends_inside_prints_no_close() {
  let (log, xml) = convert_with(
    repro!("listings_unterminated_string_prints_no_close"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    listing_lines(&xml),
    lines(&[
      &["printf(«”abc»", "x␣=␣1;"],
      &["⟦select⟧ «’abc»"],
      &["X = «”a\\”b”», Y = «”c»"],
      &["a «/+␣b␣c»"],
    ]),
    "{xml}"
  );
}

/// The delimiter keys around a language: `language=Matlab` after `\lstset{language=C}` drops C's `"` and `//`
/// (`lst_delete_delimiters_if` reads the delimiter list token by token); C++ and Fortran 95 select their base first
/// (`lst_activate_language`), so `class` is a keyword and `!` a comment while `deletecomment=[f]` removes Fortran 77's
/// fixed-column comments, which in Fortran 77 open only in column 0 (the `f` arm); `deletestring`, `string=`,
/// `comment=` and `deletecomment` delete. Each listing is one form; one conversion holds them all. Red (base): C's
/// string and comment in Matlab, `class` an identifier, `‹CALL FOO(A*B, C›)`, `X = A*BC`, the delete keys ignored.
/// Repro listings_language_keys_select_and_delete_delimiters.
#[test]
fn language_keys_select_and_delete_delimiters() {
  let (log, xml) = convert_with(
    repro!("listings_language_keys_select_and_delete_delimiters"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    listing_lines(&xml),
    lines(&[
      &["x = ”q” // r"],
      &["⟦class⟧ T { ⟦int⟧ x; }; ‹// c›"],
      &["⟦CALL⟧ FOO(A*B, C)", "⟦call⟧ c(1) ‹! c›"],
      &["‹C     a comment›", "      X = A*B"],
      &["s = «”x”»; c = ’y’;"],
      &["s = ”x”; c = «’y’»;"],
      &["a; // b", "c; ‹# d›"],
      &["a; // b ‹/* c */› e"],
    ]),
    "{xml}"
  );
}

/// `lst_delete_delimiters_of_kind` and `lst_delete_delimiter_of`: `string=`, `comment=`, `deletestring` and
/// `deletecomment` delete by the delimiter's kind, so a `moredelim` styled `[commentstyle]` or `[stringstyle]` stays,
/// and test the type as a prefix (listings.sty:1266-1288's handler-name test): `deletestring=[b]` also deletes `[bd]`,
/// `[d]` also `[db]`, `[b]` keeps `[db]`; with a delimiter only the exact type goes. Red (d09dbb78994): the styled
/// `moredelim`s deleted, the `[bd]`/`[db]` strings kept. Repro listings_delete_keys_match_the_delimiter_kind.
#[test]
fn delete_keys_match_the_delimiter_kind() {
  let (log, xml) = convert_with(
    repro!("listings_delete_keys_match_the_delimiter_kind"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    listing_lines(&xml),
    lines(&[
      &["a ‹<b>› c ‹// d›"],
      &["a «<b>» c «”d”»"],
      &["a ‹<b>› c"],
      &["a ‹# b›", "c // d"],
      &["s = ”x”; c = ’y’;"],
      &["s = ”x”"],
      &["s = «”x”»"],
      &["s = «”x”»"],
    ]),
    "{xml}"
  );
}

/// `escapechar`, `escapeinside` and `mathescape` replace the whole delimiter entry (`lst_clear_delimiter`), so an
/// escape character that also opens an `[f]` comment or an `[m]` string escapes in any column and after a letter.
/// Red (d09dbb78994): `!\textbf{Y}!` and `'\textbf{Y}'` printed as code. Repro
/// listings_escape_char_shared_with_a_delimiter_escapes.
#[test]
fn an_escape_char_shared_with_a_delimiter_escapes() {
  let (log, xml) = convert_with(
    repro!("listings_escape_char_shared_with_a_delimiter_escapes"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    listing_lines(&xml),
    lines(&[&["x = 1 Y"], &["AY"], &["AY"]]),
    "{xml}"
  );
}

/// `lst_clear_language` on `language=Pascal`, `language={}` and `language=` (lstmisc.sty:910's empty language): every
/// delimiter goes, the escape stays (listings.sty:1178). Red (base 255e914601c): `⟦#define⟧ a b c Y`; (b618afb03e1):
/// `⟦for⟧ a b`. Repro listings_language_drops_every_delimiter (row LSTLANGDELIM; arXiv 2608.09874, 1807.06702).
#[test]
fn a_new_language_drops_every_delimiter() {
  let (log, xml) = convert_with(
    repro!("listings_language_drops_every_delimiter"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    listing_lines(&xml),
    lines(&[
      &["#define a @b@ c Y"],
      &["a b c"],
      &["⟦#define⟧ a b c"],
      &["for a @b@"],
      &["int a @b@"],
    ]),
    "{xml}"
  );
}

/// `lst_process_internal`'s invisible comment prints nothing, its line breaks included; `[il]` drops the rest of the
/// listing; an escape inside prints; `texcl` leaves it unread (lstmisc.sty:185-190). Red (base): `begin ‹ hidden › end`.
/// Repro listings_invisible_comment_prints_nothing (row LSTINVIS).
#[test]
fn an_invisible_comment_prints_nothing() {
  let (log, xml) = convert_with(
    repro!("listings_invisible_comment_prints_nothing"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    listing_lines(&xml),
    lines(&[
      &["begin  end"],
      &["1|a  b", "2|c"],
      &["a b c"],
      &["a "],
      &["a "],
      &["x // y"],
      &["1|a Z r", "2|a       b"],
      &["a "],
    ]),
    "{xml}"
  );
}

/// `lst_delete_delimiter_of` compares the whole entry (listings.sty:1258-1265), `deletedelim` too; plain `delim=` and
/// `tag=` delete their own kind first. Red (base): three of four comments deleted, `deletedelim` unknown (1 Warning).
/// Repro listings_delete_key_compares_the_whole_entry (rows LSTDELEXACT, LSTDELDELIM).
#[test]
fn a_delete_key_compares_the_whole_entry() {
  let (log, xml) = convert_with(
    repro!("listings_delete_key_compares_the_whole_entry"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    listing_lines(&xml),
    lines(&[
      &["a  c"],
      &["a ‹<b]› c"],
      &["a /* b */ c"],
      &["‹C kept›"],
      &["C deleted"],
      &["a <b> c"],
      &["a b c"],
      &["a <b> c"],
      &["a @b@ c d"],
      &["<x> ⟨[y]⟩"],
      &["⟨<x>⟩ y"],
    ]),
    "{xml}"
  );
}
