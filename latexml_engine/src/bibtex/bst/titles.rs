//! The titles in the case the style prints them in: `change.case$` keeps each byte's place in its field.

use std::ops::Range;

use latexml_core::mouth::decode_input_bytes;

use super::{
  Titles,
  limits::{Budget, Limit},
  run::Output,
  string::Span,
};

/// One print of a title: where its spans stand among the text's, and how many bytes of the field they hold.
#[derive(Debug, Clone, Default)]
struct Print {
  spans: Range<usize>,
  held:  u32,
}

/// The titles `output` prints ([`Titles`]), from the field `title`. The print that holds most of a title
/// counts, the last of two that hold as much: a label or a citation stands before the text, and apacite's
/// `\APACrefatitle{..}{..}` typesets its second argument. What the style leaves out of it stays as entered.
pub(super) fn printed(output: &Output, title: u32, budget: &mut Budget) -> Result<Titles, Limit> {
  let (text, entries) = (&output.text, &output.database.entries);
  budget.spend_text(text.size())?;
  let mut prints = vec![Print::default(); entries.len()];
  let mut print = Print::default();
  let mut last: Option<Span> = None;
  for (i, span) in text.spans().iter().enumerate() {
    if span.tag.field != title {
      continue;
    }
    // (a print starts where the place in the field goes back)
    let goes_on =
      |last: Span| last.tag.entry == span.tag.entry && last.at + (last.end - last.start) <= span.at;
    if !last.is_some_and(goes_on) {
      print = Print { spans: i..i, held: 0 };
    }
    last = Some(*span);
    print.spans.end = i + 1;
    print.held += span.end - span.start;
    if let Some(most) = prints.get_mut(span.tag.entry as usize)
      && print.held >= most.held
    {
      *most = print.clone();
    }
  }
  let mut titles = Vec::new();
  let mut size = 0;
  for (entry, print) in entries.iter().zip(prints) {
    let Some(entered) = entry.fields.get(title as usize).and_then(Option::as_ref) else {
      continue;
    };
    // (a label's `#3 text.prefix$` is no print of the title)
    if 2 * print.held as usize <= entered.len() {
      continue;
    }
    let mut recased: Option<Vec<u8>> = None;
    for span in &text.spans()[print.spans] {
      let printed = &text.bytes()[span.start as usize..span.end as usize];
      let place = span.at as usize..span.at as usize + printed.len();
      if span.tag.field == title
        && let Some(as_entered) = entered.bytes().get(place.clone())
        && printed != as_entered
        && printed.eq_ignore_ascii_case(as_entered)
      {
        let whole = recased.get_or_insert_with(|| entered.bytes().to_vec());
        whole[place].copy_from_slice(printed);
      }
    }
    // (TeX reads them, as it reads the heads)
    size += recased.as_ref().map_or(0, Vec::len);
    budget.limits.check_heads(size)?;
    titles.push((decode_input_bytes(entry.key.bytes()), recased));
  }
  Ok(titles)
}
