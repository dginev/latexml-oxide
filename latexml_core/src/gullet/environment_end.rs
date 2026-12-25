//! Whether the input still ends an environment that is open: a look ahead, nothing read.

use super::*;
use crate::definition::ExpansionBody;

/// Does the unread input hold the `\end{name}` of an environment `name` open now, before `\end{document}`? The current
/// input and those around it, each read by a dry run over a copy ([`DryInput`]); a `\begin{name}` on the way takes one
/// `\end{name}`. An undecided run (its budget, the deadline) says yes, as does an input that cannot be copied whole.
pub fn environment_end_ahead(name: &str) -> bool {
  let _quiet = IgnoreDiagnosticsScope::new();
  let mut open = 0usize;
  for level in 0.. {
    let Some(mut dry) = DryInput::at_level(level) else {
      return false;
    };
    match end_in(&mut dry, name, &mut open) {
      Some(found) => return found,
      None if dry.undecided => return true,
      None => {},
    }
  }
  false
}

/// Whether `dry` ends the environment (`true`) or the document (`false`); `None` when it runs out first.
fn end_in(dry: &mut DryInput, name: &str, open: &mut usize) -> Option<bool> {
  let (begin, end) = (T_CS!("\\begin"), T_CS!("\\end"));
  let mut next = dry.read_token();
  while let Some(token) = next {
    next = dry.read_token();
    // (by meaning: a `\let\oldend\end` ends environments too)
    let ends = token.defined_as(&end);
    if !ends && !token.defined_as(&begin) {
      if let Some(body) = short_form(&token, &begin, &end) {
        dry.pushback.extend(next.take());
        dry.unread(body.unlist());
        next = dry.read_token();
      }
      continue;
    }
    if next.is_none_or(|t| t.get_catcode() != Catcode::BEGIN) {
      continue;
    }
    let mut called = String::new();
    next = dry.read_token();
    while let Some(t) = next
      && t.get_catcode() != Catcode::END
    {
      t.with_str(|s| called.push_str(s));
      next = dry.read_token();
    }
    if ends && called == "document" {
      return Some(false);
    }
    if called != name {
      continue;
    }
    if !ends {
      *open += 1;
    } else if *open == 0 {
      return Some(true);
    } else {
      *open -= 1;
    }
  }
  None
}

/// The body of an author's short form for a `\begin` or `\end` (`\def\ea{\end{abstract}}`): a macro without arguments.
fn short_form(token: &Token, begin: &Token, end: &Token) -> Option<Tokens> {
  if !token.is_active_or_cs() {
    return None;
  }
  with_meaning(token, |meaning| {
    let Some(Stored::Expandable(defn)) = meaning else {
      return None;
    };
    match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body))
        if defn.get_parameters().is_none()
          && !defn.origin.is_latexml_owned()
          && body
            .unlist_ref()
            .iter()
            .any(|t| t.defined_as(begin) || t.defined_as(end)) =>
      {
        Some(body.clone())
      },
      _ => None,
    }
  })
}

impl DryInput {
  /// The input `level` files or token lists out from the current one (0), as it stands; `None` past the outermost.
  fn at_level(level: usize) -> Option<DryInput> {
    let mut g = gullet_mut!();
    let rt = if level == 0 {
      g.runtime.as_mut()?
    } else {
      g.mouthstack.get_mut(level - 1)?
    };
    Some(DryInput {
      name:          T_CS!("\\end"),
      met_undefined: false,
      pushback:      rt.pushback.clone(),
      mouth:         rt.mouth.copy_for_a_rollback(),
      everyeof:      false,
      count:         0,
      depth:         None,
      reads:         0,
      undecided:     false,
    })
  }
}
