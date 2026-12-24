//! Bibliography entries a document sets inside boxes: `\bibitem` is the `\item` of `{thebibliography}`'s list
//! (latex.ltx:17745-17755), so a `\parbox`, a minipage, a `{center}`, a frame or a `{tabular}` around it only places it
//! on the page, and the entry goes in the list (the ruling of OXIDIZED_DESIGN_DIVERGENCES #250 for a `\section`).

use super::*;

/// The constructors that open an entry of the list: the kernel's `\bibitem` and `\item[label]`, natbib's `\bibitem`.
const ENTRY_COMMANDS: &[&str] = &["\\lx@bibitem", "\\lx@bibitem@item", "\\lx@NAT@lbibitem"];
/// The constructor that opens the list.
const BIBLIOGRAPHY: &str = "\\thebibliography";

/// Replaces each box of the open `{thebibliography}` that holds an entry by its contents (2108.09224, 2203.08105 a
/// minipage each; 2208.06233 `\parbox`es; astro-ph0006390 a table's cells). Other boxes stay.
pub(super) fn unbox_entries() { with_box_list_mut_vec(unbox_after_start) }

fn unbox_after_start(list: &mut Vec<Digested>) {
  let Some(start) = list.iter().rposition(holds_start) else {
    return;
  };
  // (the paragraph the bibliography began in, already packed)
  if let DigestedData::List(paragraph) = list[start].data() {
    unbox_after_start(&mut paragraph.borrow_mut().boxes);
  }
  if list[start + 1..].iter().any(holds_boxed_entry) {
    for item in list.split_off(start + 1) {
      unbox_into(item, list);
    }
  }
}

fn holds_start(item: &Digested) -> bool {
  match item.data() {
    DigestedData::List(list) => list.borrow().boxes.iter().any(holds_start),
    _ => is_command(item, &[BIBLIOGRAPHY]),
  }
}

fn is_command(item: &Digested, commands: &[&str]) -> bool {
  matches!(item.data(), DigestedData::Whatsit(w)
    if commands.contains(&w.borrow().get_definition().get_cs().to_string().as_str()))
}

/// Whether `item` is a box with an entry inside, at any depth; a whole bibliography in a box is that box's own.
fn holds_boxed_entry(item: &Digested) -> bool {
  let parts = contents(item);
  !parts.iter().any(|part| is_command(part, &[BIBLIOGRAPHY]))
    && parts
      .iter()
      .any(|part| is_command(part, ENTRY_COMMANDS) || holds_boxed_entry(part))
}

fn unbox_into(item: Digested, list: &mut Vec<Digested>) {
  if holds_boxed_entry(&item) {
    // (a command's other arguments place its box: a width, a position, a table's columns)
    let command = matches!(item.data(), DigestedData::Whatsit(_));
    for part in contents(&item) {
      if !command || is_command(&part, ENTRY_COMMANDS) || holds_boxed_entry(&part) {
        unbox_into(part, list);
      }
    }
  } else {
    list.push(item);
  }
}

fn space() -> Digested {
  Digested::from(Tbox::new(
    pin!(" "),
    None,
    None,
    Tokens!(T_SPACE!()),
    SymHashMap::default(),
  ))
}

/// Whether a command only places its contents: a float, a note or a link is a thing of its own, which its number, its
/// target or its place in the margin tells, and stays whole.
fn is_box(w: &Whatsit) -> bool {
  let own = ["id", "tags", "href"]
    .iter()
    .any(|key| w.get_property(key).is_some());
  !own && *w.get_definition().get_cs() != T_CS!("\\lx@marginpar")
}

/// What a box is made of: a list's items, a whatsit's arguments and body, an alignment's cells, a space between two.
fn contents(item: &Digested) -> Vec<Digested> {
  match item.data() {
    DigestedData::List(list) => list.borrow().boxes.clone(),
    DigestedData::Whatsit(w) => {
      let w = w.borrow();
      if !is_box(&w) {
        return Vec::new();
      }
      if let Some(Stored::Digested(alignment)) = w.get_property("alignment").as_deref() {
        return vec![alignment.clone()];
      }
      let mut parts: Vec<Digested> = w.get_args().iter().flatten().cloned().collect();
      parts.extend(w.get_body().ok().flatten());
      parts
    },
    DigestedData::Alignment(a) => a
      .borrow()
      .rows()
      .iter()
      .flat_map(|row| row.get_columns())
      .filter_map(|cell| cell.boxes.clone())
      .flat_map(|cell| [cell, space()])
      .collect(),
    _ => Vec::new(),
  }
}
