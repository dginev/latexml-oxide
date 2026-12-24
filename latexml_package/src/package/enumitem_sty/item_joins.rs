//! The text enumitem prints between the items of an inline list: `itemjoin`, `itemjoin*` and `afterlabel`
//! (enumitem.sty:617-625). Perl reads the three keys and prints nothing (enumitem.sty.ltxml:50-51 "Not done").

use latexml_core::list::List;
use rustc_hash::FxHashMap;

use super::{argwrap_to_tokens, key_value};
use crate::prelude::*;

/// The box of the last `itemjoin` set, which `finish` may still turn into `itemjoin*`.
const LAST_JOIN: &str = "enumitem_last_join";

/// Has the inline list just begun print its joins: its `\item` first sets the one before it.
pub(super) fn install(keys: &FxHashMap<String, ArgWrap>) -> Result<()> {
  let code = |key: &str| keys.get(key).and_then(argwrap_to_tokens);
  let (join, after_label) = (code("itemjoin"), code("afterlabel"));
  let mut last_join = code("itemjoin*");
  // enumitem.sty:1217-1221: only the default `mode=boxed`, which holds an item back until the next begins, knows the
  // last one.
  if last_join.is_some() && key_value(keys, "mode").as_deref() == Some("unboxed") {
    Warn!(
      "ignored",
      "itemjoin*",
      "itemjoin* discarded in mode unboxed"
    );
    last_join = None;
  }
  // (an outer inline list's own are not this list's)
  assign_value(LAST_JOIN, Stored::None, None);
  if join.is_none() && last_join.is_none() && after_label.is_none() {
    return Ok(());
  }
  let define = |name: &str, code: Option<Tokens>| match code {
    Some(code) => def_macro(T_CS!(name), None, code, None),
    None => {
      let_i(&T_CS!(name), &TOKEN_RELAX, None);
      Ok(())
    },
  };
  let join = match (join, &last_join) {
    // `\enit@itemjoin` is a space unless set (enumitem.sty:953)
    (None, Some(_)) => Some(Tokens!(T_SPACE!())),
    (join, _) => join,
  };
  define("\\enit@itemjoin", join)?;
  define("\\enit@itemjoin@s", last_join)?;
  define("\\enit@afterlabel", after_label)?;
  let_i(&T_CS!("\\lx@enit@item"), &T_CS!("\\lx@current@item"), None);
  let_i(
    &T_CS!("\\lx@current@item"),
    &T_CS!("\\lx@enit@joined@item"),
    None,
  );
  Ok(())
}

/// The end of an inline list, in its group: the join before the last item is `itemjoin*` (enumitem.sty:1242-1246), so
/// the box that holds the last `itemjoin` takes it. A list of one item has none.
pub(super) fn finish() -> Result<Vec<Digested>> {
  if let Some(Stored::Digested(held)) = lookup_value(LAST_JOIN) {
    let last_join = T_CS!("\\enit@itemjoin@s");
    if !x_equals(&last_join, &TOKEN_RELAX)
      && let DigestedData::List(list) = held.data()
    {
      let last_join = digest(Tokens!(last_join))?;
      list.borrow_mut().boxes = vec![last_join];
    }
  }
  Ok(Vec::new())
}

pub(super) fn load_definitions() -> Result<()> {
  // The join ends the item before it, as `ltx:inline-enumerate` holds nothing but items.
  DefMacro!("\\lx@enit@joined@item", sub[_args] {
    let set = |name: &str| !x_equals(&T_CS!(name), &TOKEN_RELAX);
    let mut out = Vec::new();
    if lookup_int("itemization_items") > 0 && set("\\enit@itemjoin") {
      out.extend([T_CS!("\\unskip"), T_CS!("\\lx@enit@join")]);
    }
    out.push(if set("\\enit@afterlabel") {
      T_CS!("\\lx@enit@labelled@item")
    } else {
      T_CS!("\\lx@enit@item")
    });
    Ok(Tokens::new(out))
  });
  RawTeX!(
    r"\def\lx@enit@labelled@item{\@ifnextchar[\lx@enit@labelled@item@i{\lx@enit@item\lx@enit@afterlabel}}
\def\lx@enit@labelled@item@i[#1]{\lx@enit@item[{#1}]\lx@enit@afterlabel}"
  );
  DefPrimitive!("\\lx@enit@join", sub[_args] {
    let join = digest(Tokens!(T_CS!("\\enit@itemjoin")))?;
    let held = Digested::from(List::new(vec![join]));
    assign_value(LAST_JOIN, Stored::Digested(held.clone()), None);
    Ok(vec![held])
  });
  // The label's tag sets its own space: only an `afterlabel` with words prints.
  DefPrimitive!("\\lx@enit@afterlabel", sub[_args] {
    let after_label = digest(Tokens!(T_CS!("\\enit@afterlabel")))?;
    Ok(if after_label.to_string().trim().is_empty() {
      Vec::new()
    } else {
      vec![after_label]
    })
  });
  Ok(())
}
