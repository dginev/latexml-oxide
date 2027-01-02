//! `before` runs in the list's `\list` setup (enumitem.sty:1395, :1435, :1478 `\enit@before`), ahead of its first item,
//! so what it prints stands before the list and a box it opens holds the whole list (2308.07061, 2504.01349).

use super::*;

/// The attributes of a list that waits for its `before` code, for `\lx@enit@open@list` to open it.
const WAITING_LIST: &str = "enumitem_waiting_list";
/// Bound in the list's own frame: a frame above it at `\lx@enit@open@list` is a group `before` opened.
const LIST_FRAME: &str = "enumitem_list_frame";
/// The attribute a list with `before` code is known by: the id it asked for. Its `xml:id` may differ, renamed because
/// a restarted section counter gave the id before (2605.10491, 2605.20541).
const ASKED_ID: &str = "_asked_id";

/// The input a block list with `before` code starts with, and its mark in the list's properties.
pub(super) fn before_list(
  before: Tokens,
  enit_type: i64,
  props: &mut SymHashMap<Stored>,
) -> Vec<Token> {
  let element = match enit_type {
    0 => "ltx:enumerate",
    1 => "ltx:itemize",
    _ => "ltx:description",
  };
  let mut waiting = attributes(props);
  waiting.insert("element".into(), element.into());
  assign_value(WAITING_LIST, Stored::HashString(waiting), None);
  assign_value(LIST_FRAME, true, None);
  props.insert("before_list", true.into());
  let mut input = before.unlist();
  input.push(T_CS!("\\lx@enit@open@list"));
  input
}

fn attributes(props: &SymHashMap<Stored>) -> HashMap<String, String> {
  [
    ("xml:id", "id"),
    (ASKED_ID, "id"),
    ("class", "class"),
    ("cssstyle", "cssstyle"),
  ]
  .into_iter()
  .filter_map(|(attribute, property)| {
    props
      .get(property)
      .map(|value| (attribute.to_string(), value.to_string()))
  })
  .collect()
}

/// A block list's element: opened at once, or by `\lx@enit@open@list` where `before` code that prints something ends.
pub(super) fn construct_list(
  document: &mut Document,
  element: &str,
  props: &SymHashMap<Stored>,
) -> Result<()> {
  let body = match props.get("body") {
    Some(Stored::Digested(body)) => Some(body),
    _ => None,
  };
  let waits = props.get("before_list").is_some()
    && body.is_some_and(|body| prints_before_list(body) != Some(false));
  let list = if waits {
    None
  } else {
    Some(document.open_element(element, Some(attributes(props)), None)?)
  };
  if let Some(body) = body {
    document.absorb(body, None)?;
  }
  if let Some(list) = list {
    return close_opened_list(document, &list);
  }
  // (else the box `before` opened, closed by `after`, closed the list)
  if let Some(id) = props.get("id")
    && let Some(list) = open_list(document, &id.to_string())
  {
    document.close_node(&list)?;
  }
  // (latex.ltx `\endtrivlist`'s `\par`: the paragraph of the box `before` opened, or of `after`'s text)
  document.maybe_close_element("ltx:p")?;
  Ok(())
}

/// Closes the list `\begin` or a bare `\itemize` opened, and no other of its name: what follows a bare one in an
/// environment (`\begin{pf}\itemize{…}\end{pf}`, 1609.02104) may have closed it already.
pub(super) fn close_opened_list(document: &mut Document, list: &Node) -> Result<()> {
  let mut open = Some(document.get_node().clone());
  while let Some(node) = open {
    if &node == list {
      return document.close_node(list);
    }
    open = node.get_parent();
  }
  Ok(())
}

/// Whether anything printed stands before the `\lx@enit@open@list` of this body (inside a box counts); None: it has none.
fn prints_before_list(body: &Digested) -> Option<bool> {
  match body.data() {
    DigestedData::List(list) => {
      let mut prints = false;
      for item in &list.borrow().boxes {
        match prints_before_list(item) {
          Some(inside) => return Some(prints || inside),
          None => prints = prints || !leaves_no_ink(item),
        }
      }
      None
    },
    DigestedData::Whatsit(whatsit) => whatsit
      .borrow()
      .get_property("waiting")
      .is_some()
      .then_some(false),
    _ => None,
  }
}

/// The list that asked for this id, if still open.
fn open_list(document: &Document, id: &str) -> Option<Node> {
  let mut node = Some(document.get_node().clone());
  while let Some(open) = node {
    if open.get_type() == Some(NodeType::ElementNode)
      && open.get_attribute(ASKED_ID).as_deref() == Some(id)
    {
      return Some(open);
    }
    node = open.get_parent();
  }
  None
}

pub(super) fn load_definitions() -> Result<()> {
  DefConstructor!("\\lx@enit@open@list", sub[document, _args, props] {
    let Some(Stored::HashString(mut attributes)) = props.get("waiting").cloned() else {
      return Ok(());
    };
    let Some(element) = attributes.remove("element") else {
      return Ok(());
    };
    if attributes.get(ASKED_ID).is_some_and(|id| open_list(document, id).is_some()) {
      return Ok(());
    }
    document.open_element(&element, Some(attributes), None)?;
  },
  properties => sub[_args] {
    let mut props = SymHashMap::default();
    if let Some(Stored::HashString(mut waiting)) = lookup_value(WAITING_LIST) {
      // (the end of a box `before` opened closes the list in it)
      if !is_value_bound(LIST_FRAME, Some(0)) {
        waiting.extend(string_map!("_autoclose" => "true"));
      }
      props.insert("waiting", Stored::HashString(waiting));
    }
    Ok(props)
  },
  sizer => 0,
  reversion => "");
  Ok(())
}
