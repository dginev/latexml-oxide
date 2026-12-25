//! Where a heading or a table of contents inside an open abstract or keywords body stands: at the body's own level,
//! where it ends the body, or in a group or an environment opened inside it, which it leaves open as TeX does when the
//! body's `\end`, or that environment's, is seen ahead (`gullet::environment_end_ahead`). A body begun as a command
//! without braces (`\abstract …`) and ims_support's `{keyword}`, which sets no `\@currenvir`, end at the heading.

use latexml_core::gullet::environment_end_ahead;

use super::*;

/// What is open inside the open until-body.
enum Inside {
  /// Nothing: the body's own level (the `{` of `\abstract{…}` is the body's own, `\lx@abstract@own@group`).
  Nothing,
  /// Environments, whatever their `\begin` opened: a box's group (`{center}`) or `\begingroup` alone
  /// (`\newenvironment{keywords}`: 1112.2254, 2306.11996).
  Environments(Vec<String>),
  /// A group `{…}` of the author's (2509.16361, 2102.07045, 2103.13804).
  Group,
  /// A bare `\begingroup`.
  Begingroup,
}

fn inside() -> Inside {
  if lookup_token("lx@until@terminal").is_none() {
    return Inside::Nothing;
  }
  let body = body_frame();
  let names = environments(0..body);
  if !names.is_empty() {
    Inside::Environments(names)
  } else if body == 0 {
    Inside::Nothing
  } else if until_body_at_own_level() || abstract_own_group() {
    Inside::Begingroup
  } else {
    Inside::Group
  }
}

/// The frame that is the until-body's own, or the one the `{` of its `\abstract{…}` opened.
fn body_frame() -> usize {
  (0..get_frame_depth())
    .find(|frame| {
      is_value_bound("lx@until@terminal", Some(*frame))
        || is_value_bound("lx@abstract@own@group", Some(*frame))
    })
    .unwrap_or_else(get_frame_depth)
}

/// The environments begun in these frames, the innermost first, `{document}` left out.
fn environments(frames: std::ops::Range<usize>) -> Vec<String> {
  frames
    .flat_map(|frame| ["lx@until@begun", "current_environment"].map(|key| (frame, key)))
    .filter(|(frame, key)| is_value_bound(key, Some(*frame)))
    .filter_map(|(frame, key)| match value_in_frame(key, frame) {
      Some(Stored::String(name)) => Some(to_string(name)),
      _ => None,
    })
    .filter(|name| !name.is_empty() && name != "document")
    .collect()
}

/// The environments whose `\end` ends the open body, the innermost first: `{abstract}` or a keywords environment
/// (`{IEEEkeywords}`), then each around it whose end code holds that `\end`. A body begun as a command has only the
/// ones whose end code holds `\endabstract`.
pub(super) fn begun_body() -> Vec<String> {
  let keywords = lookup_token("lx@until@terminal")
    .is_some_and(|terminal| terminal.defined_as(&T_CS!("\\lx@end@keywords")));
  let mut ends = match lookup_value("lx@until@begun") {
    Some(_) => vec![],
    // (the second: a raw class's own keywords environment, frontmatter_stores.rs)
    None if keywords => vec![s!("\\lx@end@keywords"), s!("\\lx@class@keywords@end")],
    None => vec![s!("\\endabstract")],
  };
  let mut names = Vec::new();
  for name in environments(body_frame()..get_frame_depth()) {
    let code = note_script_mark::macro_body(&T_CS!(s!("\\end{name}"))).unwrap_or_default();
    let code = code.to_string();
    // (one that does not end it, `{small}` between the two, is passed over)
    if !ends.is_empty() && !ends.iter().any(|end| code.contains(end)) {
      continue;
    }
    ends = vec![s!("\\end{{{name}}}")];
    names.push(name);
  }
  names
}

/// Does what is open around the heading keep it in the open body? As in TeX, while the body still ends: the `\end` of
/// `begun` ([`begun_body`]) comes, or, for a body in braces or one whose `\end` a macro may hide, that of an
/// environment opened in it; else the whole paper would go into the abstract. A `{…}` group waits for a begun body's
/// `\end`; a runaway `\abstract{…{…` ends at the heading (batch 65c).
pub(super) fn heading_stays_in_group(begun: &[String]) -> bool {
  let any_ends = |names: &[String]| names.iter().any(|name| environment_end_ahead(name));
  match inside() {
    Inside::Nothing => false,
    Inside::Environments(names) => {
      let braced = lookup_value("lx@abstract@own@group").is_some();
      any_ends(begun) || ((braced || !begun.is_empty()) && any_ends(&names))
    },
    Inside::Group => !begun.is_empty(),
    Inside::Begingroup => any_ends(begun),
  }
}

/// [`heading_stays_in_group`] for the hook an `\abstract` command queued, which a table of contents runs too: one in
/// any group stays, as in Perl (1704.06807).
pub(super) fn hook_leaves_abstract_open() -> bool {
  matches!(inside(), Inside::Group) || heading_stays_in_group(&begun_body())
}

/// Whether the current group is the one the `{` of `\abstract{…}` opened (`\lx@abstract@own@group`), a `\begingroup`
/// in it included.
pub(super) fn abstract_own_group() -> bool {
  matches!(lookup_value("lx@abstract@own@group"),
    Some(Stored::Number(n)) if n.0 as usize == boxing_depth())
}
