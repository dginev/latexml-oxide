//! What the name of a counter's type does when typeset. TeX typesets it once, in the head of a theorem or the label of a
//! caption (latex.ltx `\@begintheorem`, amsthm.sty:154, article.cls:480 `\@makecaption`, which sets a caption longer than
//! a line twice); each of a target's tags typesets it again.

use super::*;

/// What typesetting a name can do besides printing words.
#[derive(Default)]
pub struct NameEffects {
  /// It may assign for good, or make a note, a destination or an index entry: its tags are copies.
  pub acts:          bool,
  /// It prints the type's own number, `\the<type>`.
  pub prints_number: bool,
}

/// The macros a name is followed through before it is taken to act.
const NAME_MACROS: usize = 64;

/// The effects of the name in the head of a target of type `ttype`, read where its tags are made (a wrapper fills
/// `\thistheoremname` at each use); none for a type without a head, whose role-less tag is the printed label
/// (an equation, an item, a footnote, an algorithm's line).
pub fn head_name_effects(ttype: &str) -> NameEffects {
  let mut effects = NameEffects::default();
  // (`\format@title@<type>`: a theorem, a caption; `\ftype@<type>`: a float of float.sty, newfloat)
  if !has_meaning(&T_CS!(s!("\\format@title@{ttype}")))
    && !has_meaning(&T_CS!(s!("\\ftype@{ttype}")))
  {
    return effects;
  }
  let numbers = [
    T_CS!(s!("\\the{ttype}")),
    T_CS!(s!("\\the{}", counter_for_type(ttype))),
  ];
  // the names `\lx@fnum@@` and `\lx@typerefnum@@` read (tags_refnums.rs)
  let own = T_CS!(s!("\\lx@name@{ttype}"));
  let name = if has_meaning(&own) {
    own
  } else {
    T_CS!(s!("\\{ttype}name"))
  };
  read_name(&[name], &numbers, &mut Vec::new(), &mut effects);
  // (an `\fnum@<type>` prints the number too, beside the name)
  let prints_number = effects.prints_number;
  let label = [T_CS!(s!("\\fnum@{ttype}"))];
  read_name(&label, &numbers, &mut Vec::new(), &mut effects);
  effects.prints_number = prints_number;
  effects
}

/// `form`, a tag of a theorem or caption, as a copy of the name in the head: digested speculatively (`\lx@name@copy`), its notes,
/// labels and index entries neutralized (one `\index` in a name made three; math9502218 declares such a name).
pub fn name_copy(form: Tokens) -> Result<Tokens> {
  let mut copy = vec![T_CS!("\\lx@reread@copy"), T_CS!("\\lx@toc@copy@neutralize")];
  copy.extend(form.unlist());
  Ok(Invocation!(T_CS!("\\lx@name@copy"), vec![Tokens::new(
    copy
  )]))
}

/// Follows the macros `tokens` names into `effects`. A command neither known to print only ([`only_prints`]) nor read
/// as a macro's body is taken to act: that costs time, never a word.
fn read_name(
  tokens: &[Token],
  numbers: &[Token],
  seen: &mut Vec<Token>,
  effects: &mut NameEffects,
) {
  for token in tokens {
    if !token.is_active_or_cs() || seen.contains(token) {
      continue;
    }
    if numbers.contains(token) {
      effects.prints_number = true;
      continue;
    }
    if seen.len() >= NAME_MACROS {
      effects.acts = true;
      return;
    }
    seen.push(*token);
    let Ok(Some(defn)) = lookup_definition(token) else {
      continue;
    };
    if only_prints(token, &defn) {
      continue;
    }
    if let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() {
      read_name(body.unlist_ref(), numbers, seen, effects);
    } else if defn.is_register() {
      // (`\the\nt`: a token list runs; an assignment here ends with the tag's group. A register that reads an argument
      // holds no list of its own to follow, `\lccode`\A=`\a`, `\catcode`, `\textfont`: 1309.3899, 2104.02038, 2608.11301)
      if defn
        .get_parameters()
        .is_none_or(|parameters| parameters.get_num_args() == 0)
        && let Some(RegisterValue::Tokens(list)) = lookup_register_quiet(&token.to_string())
      {
        read_name(list.unlist_ref(), numbers, seen, effects);
      }
    } else {
      effects.acts = true;
    }
  }
}

/// Whether `token` only typesets, or changes what its group ends: a conditional, a font switch, a math symbol, or one of
/// [`PRINTS`] as the engine defines it.
fn only_prints(token: &Token, defn: &Rc<dyn Definition>) -> bool {
  let listed = || PRINTS.contains(&defn.get_cs_name().trim_end());
  defn.get_conditional_type().is_some()
    || defn.declared_font().is_some()
    || with_meaning(token, |meaning| match meaning {
      Some(Stored::MathPrimitive(_)) => true,
      Some(Stored::Expandable(d)) => d.origin.is_latexml_owned() && listed(),
      Some(Stored::Primitive(d)) => d.origin.is_latexml_owned() && listed(),
      Some(Stored::Constructor(d)) => d.origin.is_latexml_owned() && listed(),
      _ => false,
    })
}

/// The engine's commands papers' names hold, besides the font switches; their arguments are read as part of the name.
/// The list saves time only: a command left out is taken to act, and the tags are the same. Written without the space a
/// robust command's inner name ends in (`\cs␣`), so the control space is a lone backslash.
const PRINTS: &[&str] = &[
  // (the default label: the name and number read here)
  "\\lx@@fnum@@",
  // accents and letters
  "\\`",
  "\\'",
  "\\^",
  "\\\"",
  "\\~",
  "\\=",
  "\\.",
  "\\u",
  "\\v",
  "\\H",
  "\\c",
  "\\k",
  "\\r",
  "\\d",
  "\\b",
  "\\i",
  "\\j",
  "\\o",
  "\\O",
  "\\l",
  "\\L",
  "\\ae",
  "\\AE",
  "\\oe",
  "\\OE",
  "\\aa",
  "\\AA",
  "\\ss",
  "\\&",
  // spaces and paragraph shape
  "\\",
  "\\,",
  "\\;",
  "\\:",
  "\\!",
  "\\/",
  "\\lx@NBSP",
  "\\lx@nobreakspace",
  "\\thinspace",
  "\\lx@thinspace",
  "\\enspace",
  "\\quad",
  "\\qquad",
  "\\hspace",
  "\\hskip",
  "\\kern",
  "\\penalty",
  "\\unskip",
  "\\ignorespaces",
  "\\indent",
  "\\noindent",
  "\\leavevmode",
  // text in a font, a box, a colour, a case
  "\\textbf",
  "\\textit",
  "\\textsc",
  "\\textsl",
  "\\textrm",
  "\\textsf",
  "\\texttt",
  "\\textup",
  "\\textmd",
  "\\textnormal",
  "\\emph",
  "\\normalfont",
  "\\selectfont",
  "\\underline",
  "\\mbox",
  "\\text",
  "\\textcolor",
  "\\color",
  "\\uppercase",
  "\\MakeUppercase",
  "\\boldsymbol",
  "\\mathbf",
  "\\mathbb",
  "\\ensuremath",
  // numbers and references
  "\\the",
  "\\number",
  "\\arabic",
  "\\roman",
  "\\Roman",
  "\\alph",
  "\\Alph",
  "\\ref",
  "\\relax",
  "\\lx@empty",
  "\\expandafter",
];

#[cfg(test)]
mod tests {
  use latexml_core::{
    definition::origin::{DefinitionOrigin, OriginGuard},
    state::{State, StateOptions, set_state},
  };

  use super::*;

  fn define() -> Result<()> {
    let _ours = OriginGuard::new(DefinitionOrigin::Pool);
    DefPrimitive!("\\quad", {});
    DefPrimitive!("\\lx@acts", {});
    DefMath!("\\alpha", "\u{3b1}");
    DefConstructor!("\\textbf", "<ltx:text font='bold'/>");
    DefConstructor!("\\lx@builds", "<ltx:text/>");
    DefMacro!("\\thmname", "Theorem");
    DefRegister!("\\lx@toks", Tokens!());
    Ok(())
  }

  /// A math symbol prints whatever its name; one of ours prints when [`PRINTS`] lists it; a macro and a register are
  /// read through (`read_name`), so they answer no here.
  #[test]
  fn only_prints_truth_table() {
    set_state(State::new(StateOptions::default()));
    define().unwrap();
    let answer = |cs: &str| {
      let token = T_CS!(cs);
      let defn = lookup_definition(&token).unwrap().unwrap();
      only_prints(&token, &defn)
    };
    assert!(answer("\\quad"), "a listed text primitive");
    assert!(!answer("\\lx@acts"), "an unlisted primitive");
    assert!(answer("\\alpha"), "a math primitive");
    assert!(answer("\\textbf"), "a listed constructor");
    assert!(!answer("\\lx@builds"), "an unlisted constructor");
    assert!(!answer("\\thmname"), "a macro");
    assert!(!answer("\\lx@toks"), "a register");
  }
}
