//! What `\lst@BeginWriteFile` writes: a listing's characters as `\lst@Append` gets them (lstmisc.sty:44-64), so without the
//! invisible delimiters (forest-doc.sty:33, `moredelim=[is][\pstyle]{~}{~}`). Repro
//! `listings-algorithms/lstwritefile_leaves_out_invisible_delimiters`.
use std::sync::LazyLock;

use rustc_hash::FxHashMap;

use super::lst_delimiter_patterns;
use crate::prelude::*;

static LINE_END_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new("(?m)$").unwrap());
static WORD_BOUNDARY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b").unwrap());

pub(super) fn written(text: &str) -> String {
  let key = |open: &str, key: &str| lookup_value(&s!("LST_DELIM@{open}@{key}"));
  let mut out = String::with_capacity(text.len());
  let mut rest = text;
  let mut close_cache: FxHashMap<String, Option<Regex>> = FxHashMap::default();
  if let Ok(opens) = Regex::new(&lst_delimiter_patterns().join("|")) {
    while let Some(open) = opens.find(rest).filter(|open| !open.is_empty()) {
      let body = &rest[open.end()..];
      let close_re = match key(open.as_str(), "close").map(|close| close.to_string()) {
        Some(close) if close == "__NEWLINE__" => Some(&*LINE_END_RE),
        Some(close) if close == "__NONWORD__" => Some(&*WORD_BOUNDARY_RE),
        close => close_cache
          .entry(close.unwrap_or_default())
          .or_insert_with_key(|pat| Regex::new(pat).ok())
          .as_ref(),
      };
      let (end, after) = close_re
        .and_then(|close| close.find(body))
        .map_or((body.len(), body.len()), |close| {
          (close.start(), close.end())
        });
      out.push_str(&rest[..open.start()]);
      out.push_str(match key(open.as_str(), "invisible") {
        Some(Stored::Bool(true)) => &body[..end],
        _ => &rest[open.start()..open.end() + after],
      });
      rest = &body[after..];
    }
  }
  out.push_str(rest);
  out
}
