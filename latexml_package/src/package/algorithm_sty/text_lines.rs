//! Text in an `{algorithmic}` before its first `\item` (`\STATE`, `\State`, `\REQUIRE`): TeX sets it as the paragraphs
//! it is, an `ltx:listing` holds only lines (Perl: `<ltx:text> isn't allowed in <ltx:listing>`, once per piece).
//! Such text opens a line of its own, untagged and uncounted, and a paragraph end closes it. Witnesses 1604.02499,
//! 2305.17505, 2401.13933, 2405.06963, 2508.07067, 2605.01764. Repros listings-algorithms/algorithmic_text_first_*.
use super::super::algorithmicx_sty::{fold_unprinted_text_lines, open_line};
use crate::prelude::*;

/// Bound in an `{algorithmic}`'s group until its first `\item`: whether that `\item` errs once a paragraph has begun.
const FIRST_ITEM: &str = "lx@algorithm@first@item";
/// How many lists have begun: each saves the `\par` it finds under its number.
const LISTS: &str = "lx@algorithm@lists";
/// The constructors that begin the two packages' lists.
const LIST_BEGINS: [&str; 2] = ["\\lx@algorithmic@beginlist", "\\lx@algorithmicx@beginlist@"];

/// What both pseudocode packages' lists use: `\lx@algorithm@begin@lines` before the list begins,
/// `\lx@algorithm@first@item` before each `\item` and the list's end.
pub(crate) fn declare_text_lines() -> Result<()> {
  // As `ltx:item` in a list (latex_constructs.pool.ltxml:1277). It is a paragraph, which the page wraps (2012.07283,
  // 2508.07067, 2405.06963).
  Tag!("ltx:listingline", auto_open => true, after_open => sub[document, line] {
    if line.has_attribute("_autoopened") {
      document.add_class(line, "ltx_listingline_paragraph")?;
    }
  });
  Tag!("ltx:listing", after_close => sub[document, listing] {
    fold_unprinted_text_lines(document, listing)?;
  });
  // (an `{algorithmic}` that comes first in another stands in a line of it)
  DefConstructor!("\\lx@algorithm@begin@lines", sub[document] {
      if document
        .get_element()
        .is_some_and(|node| document::get_node_qname(&node) == pin!("ltx:listing"))
      {
        document.open_element("ltx:listingline", Some(string_map!("_autoopened" => "true")), None)?;
      }
    },
    before_digest => { begin_lines()?; },
    reversion => "",
    properties => { stored_map!("isSpace" => true) });
  DefPrimitive!("\\lx@algorithm@first@item", {
    first_item()?;
  });
  DefConstructor!("\\lx@algorithm@end@par", sub[document] {
      if open_line(document).is_some_and(|line| line.has_attribute("_autoopened")) {
        document.maybe_close_element("ltx:listingline")?;
      }
    },
    reversion => "",
    properties => { stored_map!("isSpace" => true) });
  Ok(())
}

/// latex.ltx `\@trivlist` ends the paragraph (:15877), asks whether an enclosing item waits (:15879) and sets the
/// list's `\par` (:15892).
fn begin_lines() -> Result<()> {
  leave_horizontal()?;
  let errs = lookup_mode() != pin!("horizontal") && !in_waiting_item();
  assign_value(FIRST_ITEM, errs, Some(Scope::Local));
  // The `\par` it finds runs first: algorithm2e's, whose lines these are too, ends every line (2502.20927). It is saved
  // under a name no other list has, as it may be a wrapper of an outer list's `\par`. What is written to a file has `\par`.
  let lists = lookup_int(LISTS) + 1;
  assign_value(LISTS, lists, Some(Scope::Global));
  let found = T_CS!(s!("\\lx@algorithm@outer@par@{lists}"));
  let_i(&found, &T_CS!("\\par"), Some(Scope::Global));
  def_macro(
    T_CS!("\\par"),
    None,
    Tokens!(found, T_CS!("\\lx@algorithm@end@par")),
    Some(ExpandableOptions {
      protected: true,
      ..ExpandableOptions::default()
    }),
  )
}

/// The first `\item` (latex.ltx `\@item`, `\if@newlist … \addvspace`) or the list's end (`\endtrivlist`, :15920) after
/// a paragraph no `\item` began, `\if@newlist` still true: "Something's wrong--perhaps a missing \item".
fn first_item() -> Result<()> {
  let Some(Stored::Bool(errs)) = lookup_value(FIRST_ITEM) else {
    return Ok(());
  };
  assign_value_inplace(FIRST_ITEM, Stored::None);
  if errs && only_paragraphs_in_list() {
    Error!(
      "unexpected",
      "\\item",
      "Something's wrong--perhaps a missing \\item"
    );
  }
  Ok(())
}

/// Whether the list begins in a list item whose paragraph has not begun (latex.ltx `\if@inlabel`: `{center}`,
/// `{quote}`, a theorem, after an `\item`). That item's `\everypar` clears `\if@newlist` at the first paragraph, so TeX
/// goes on without an error; a paragraph begun inside a group gives it back (2405.06963's `{\raggedright …\par}`).
/// A list binds `\itemindent` (:15909); a box in the item is not told from an environment that is none (`{multicols}`,
/// `{spacing}`), nor an `{abstract}` set in a `{quotation}` from one under a heading: no Error there.
fn in_waiting_item() -> bool {
  let Some(itemindent) = lookup_register_definition(&T_CS!("\\itemindent")) else {
    return false;
  };
  // (the outermost frame holds the document's settings; `lx@until@begun`: sect05.rs `\begin{abstract}`)
  let in_item = (0..undo_depth().saturating_sub(1))
    .any(|frame| is_value_bound(&itemindent.address, Some(frame)))
    || lookup_value("lx@until@begun").is_some();
  in_item
    && with_box_list(|list| {
      list
        .iter()
        .rev()
        .find_map(|item| match item.data() {
          // (`\lx@itemize@item@` and its kin, sect06.rs)
          DigestedData::Whatsit(whatsit)
            if whatsit
              .borrow()
              .get_definition()
              .get_cs_name()
              .ends_with("@item@") =>
          {
            Some(true)
          },
          _ if is_paragraph(item) && !begins_with_group(item) => Some(false),
          _ => None,
        })
        .unwrap_or(true)
    })
}

/// Whether TeX has begun a paragraph since the list began, and nothing else: a listing or a float there may have cleared
/// `\if@newlist` (1604.02499, 1510.06263), which is not followed.
fn only_paragraphs_in_list() -> bool {
  with_box_list(|list| {
    let mut paragraph = lookup_mode() == pin!("horizontal");
    for item in list.iter().rev() {
      if is_paragraph(item) {
        paragraph = true;
      } else if let DigestedData::Whatsit(whatsit) = item.data() {
        let whatsit = whatsit.borrow();
        let name = whatsit.get_definition().get_cs_name().into_owned();
        if LIST_BEGINS.contains(&name.as_str()) {
          return paragraph;
        }
        if name != "\\lx@normal@par"
          && !whatsit.get_property_bool("isSpace")
          && !whatsit.get_property_bool("alignmentSkippable")
        {
          return false;
        }
      }
    }
    false
  })
}

/// A finished paragraph, a construct in the one being built, or a display, which begins one.
fn is_paragraph(item: &Digested) -> bool {
  let mode = match item.data() {
    DigestedData::List(list) => list.borrow().properties.get("mode").cloned(),
    DigestedData::Whatsit(whatsit) => whatsit
      .borrow()
      .get_property("mode")
      .map(|mode| mode.into_owned()),
    _ => None,
  };
  matches!(mode, Some(Stored::String(mode)) if mode == pin!("horizontal") || mode == pin!("display_math"))
}

/// Whether a paragraph was begun inside a group that opens it.
fn begins_with_group(paragraph: &Digested) -> bool {
  match paragraph.data() {
    DigestedData::List(list) => list
      .borrow()
      .unlist_ref()
      .first()
      .is_some_and(|first| matches!(first.data(), DigestedData::List(_))),
    _ => false,
  }
}
