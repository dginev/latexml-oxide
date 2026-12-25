//! The boxes of a row `\lastbox` took off an `\halign` (tex.web §799, §808-§810).

use latexml_core::alignment::RowItem;

use crate::prelude::*;

/// What the box `row` holds where it is such a row: each cell a box as wide as its column and as high and deep as the
/// row, the `\tabskip` glue before, between and after them.
pub(crate) fn row_boxes(row: &Digested) -> Option<Vec<Digested>> {
  if !row.get_property_bool(TAKEN_AS_BOX) {
    return None;
  }
  let items = match row.get_property("alignment").as_deref() {
    Some(Stored::Digested(alignment)) => alignment.alignment_cell()?.borrow().row_items()?,
    _ => return None,
  };
  let (_, height, depth, ..) = row.clone().get_size(None).ok()?;
  let hbox = lookup_definition(&T_CS!("\\hbox")).ok().flatten()?;
  let hskip = lookup_definition(&T_CS!("\\hskip")).ok().flatten()?;
  let font = lookup_font().unwrap_or_default();
  let item = |item: RowItem| {
    let (definition, args, width) = match item {
      RowItem::Skip(skip) => {
        let glue = RegisterValue::Glue(Glue::new(skip.value_of()));
        (Rc::clone(&hskip), vec![Some(Digested::from(glue))], skip)
      },
      RowItem::Cell { contents, width } => {
        let contents = contents.unwrap_or_else(|| List::default().into());
        (Rc::clone(&hbox), vec![None, Some(contents)], width)
      },
    };
    let mut item = Whatsit {
      definition,
      args,
      ..Whatsit::default()
    };
    item.set_property("font", Stored::Font(Rc::clone(&font)));
    item.set_property("isMath", false);
    item.set_property("width", Stored::Dimension(width));
    if item.args.len() == 1 {
      item.set_property("isSpace", true);
      item.set_property("isSkip", true);
    } else {
      item.set_property("mode", "restricted_horizontal");
      item.set_property("height", Stored::Dimension(height));
      item.set_property("depth", Stored::Dimension(depth));
      item.set_property("content_box", item.get_arg(2).cloned());
    }
    Digested::from(item)
  };
  Some(items.into_iter().map(item).collect())
}
