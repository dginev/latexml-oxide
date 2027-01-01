//! Arguments TeX sets in a box of their own, met inside a formula: the author's `$…$` in one is a formula of its own.
//!
//! A binding declares such an argument by its type: `HBoxArgContents` (`\mbox`; a macro has `\mbox`/`\nfss@text` in
//! its body) for an `\hbox`'s text, `HBoxMathContents` for an `\hbox{$…$}`'s math. Material typeset elsewhere is
//! digested with [`digest_stored_entry`]. Where the reading depends on the argument, [`holds_formula`] decides it.

use crate::prelude::*;

/// Whether `arg` holds a formula of its own: a `$` (or a name let to it), as written or in the body of a macro in it
/// (`\math{\phi}` with `\def\math#1{$#1$}`, 1103.0995). The bodies are read, nothing is expanded or run.
pub fn holds_formula(arg: &Tokens) -> bool {
  arg.unlist_ref().iter().any(|t| t.defined_as(&T_MATH!()))
    || holds_shift_in_macro(arg, &mut Vec::new())
}

/// [`holds_formula`]'s macros, each looked at once. A robust command (`\verb`, `\footnote`) is not opened; a declared
/// character, `\protected` without arguments, is.
fn holds_shift_in_macro(tokens: &Tokens, seen: &mut Vec<Token>) -> bool {
  tokens.unlist_ref().iter().any(|token| {
    if seen.contains(token) {
      return false;
    }
    seen.push(*token);
    let Ok(Some(defn)) = lookup_definition(token) else {
      return token.defined_as(&T_MATH!());
    };
    match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) if !defn.is_protected() || defn.get_num_args() == 0 => {
        body.unlist_ref().iter().any(|t| t.defined_as(&T_MATH!()))
          || holds_shift_in_macro(body, seen)
      },
      _ => false,
    }
  })
}

/// Digest `entry`, which LaTeX writes to a list and typesets there (a `\nomenclature`, a glossary entry), where it is
/// made: in a formula as text of its own, in an alignment as no part of the cell (an `&` in its macros ends none;
/// 1111.0266).
pub fn digest_stored_entry(entry: Tokens) -> Result<Digested> {
  increment_align_group_count();
  let digested = if lookup_bool_sym(pin!("IN_MATH")) {
    begin_mode("restricted_horizontal")?;
    // (its `$` is the text's, not the enclosing alignment's)
    reenter_text_mode(false);
    let digested = digest(entry);
    end_mode("restricted_horizontal")?;
    digested
  } else {
    digest(entry)
  };
  decrement_align_group_count();
  digested
}

/// The commands whose body opens with `{` in text as in a formula (latex.ltx:17639-17650), constructors here.
const SCRIPT_COMMANDS: [&str; 3] = ["\\textsuperscript", "\\@textsuperscript", "\\textsubscript"];

/// A box opened by a command that TeX expands to its `{` (tex.web §403): `{\textsuperscript{…}}` for a script command, by
/// any name it was let to (2403.12851, 2406.01188); in a formula `{…}` for a math alphabet (latex.ltx:12641
/// `\math@bgroup`), `{\textbf{…}}` for a text font (`\hbox \mathrm{for}`: hep-ph9907295, physics9808029, 0903.3397);
/// `None` for any other token.
pub fn font_command_as_box(command: &Token) -> Result<Option<Tokens>> {
  let Some(defn) = lookup_definition(command)? else {
    return Ok(None);
  };
  if !defn.is_expandable() && SCRIPT_COMMANDS.contains(&defn.get_cs_name().as_ref()) {
    let argument = read_arg(ExpansionLevel::Off)?;
    let mut boxed = vec![T_BEGIN!(), *command, T_BEGIN!()];
    boxed.extend(argument.unlist());
    boxed.extend([T_END!(), T_END!()]);
    return Ok(Some(Tokens::new(boxed)));
  }
  // (the box's own mode has begun: a font to come back to says that a formula encloses it)
  if hbox_font_in_math().is_none() {
    return Ok(None);
  }
  let one_argument = defn
    .get_parameters()
    .is_some_and(|p| p.get_parameters().len() == 1);
  let Some(mode) = defn
    .declared_mode()
    .filter(|_| one_argument && defn.declared_font().is_some())
  else {
    return Ok(None);
  };
  let alphabet = mode.require_math;
  if !alphabet && mode.mode != Some(pin!("restricted_horizontal")) {
    return Ok(None);
  }
  let argument = read_arg(ExpansionLevel::Off)?;
  let mut boxed = vec![T_BEGIN!()];
  if alphabet {
    boxed.extend(argument.unlist());
  } else {
    boxed.extend([*command, T_BEGIN!()]);
    boxed.extend(argument.unlist());
    boxed.push(T_END!());
  }
  boxed.push(T_END!());
  Ok(Some(Tokens::new(boxed)))
}

/// In a box a text font command (`\textrm`, `\emph`, `\eqref`'s `\textup`) opens in a formula: `\nfss@text`
/// (latex.ltx:14203), which with amstext is `\text` (amstext.sty:30) and follows the script, else an `\mbox`.
pub fn follow_nfss_text_size() {
  if x_equals(&T_CS!("\\nfss@text"), &T_CS!("\\text")) {
    follow_script_size();
  }
}

/// On the whatsit of a box sized by the style around it: that style.
const SIZED_BY: &str = "sized_by_mathstyle";

/// The properties of a `\text`'s whatsit: the style it is sized by ([`follow_script_size`]), for [`restyle_text_box`].
pub fn text_box_properties() -> Result<SymHashMap<Stored>> {
  let mut properties = SymHashMap::default();
  if let Some(style) = followed_style() {
    properties.insert(SIZED_BY, Stored::String(pin(style)));
  }
  Ok(properties)
}

/// Where the numerator of an `\over` becomes one, after its boxes are made: a text box in it keeps its size, as TeX's
/// `\hbox` in any style, and a `\text` takes the size of the style `restyled` makes of its own (amstext.sty:28-39, a
/// `\mathchoice`). False for what is no text box.
pub fn restyle_text_box(boxed: &Digested, restyled: impl Fn(&str) -> &'static str) -> bool {
  let is_text = match boxed.data() {
    DigestedData::Whatsit(whatsit) => matches!(
      whatsit.borrow().properties.get("isMath"),
      Some(Stored::Bool(false))
    ),
    DigestedData::List(_) => {
      let mode = boxed.get_property_string("mode");
      mode.ends_with("horizontal") || mode.ends_with("vertical")
    },
    _ => false,
  };
  if is_text && let Some(style) = boxed.get_property(SIZED_BY) {
    let style = style.to_string();
    let style_now = restyled(&style);
    let size_in = |style: &str| {
      Font::math_default()
        .merge(fontmap!(mathstyle => style.to_string()))
        .size
    };
    if let (Some(size), Some(before), Some(after)) = (
      boxed.get_font().ok().flatten().and_then(|font| font.size),
      size_in(&style),
      size_in(style_now),
    ) && before != after
    {
      scale_text(boxed, size, after / before);
      if let DigestedData::Whatsit(whatsit) = boxed.data() {
        // (`{{\text{a}\over b}\over k}`: twice a part)
        let mut whatsit = whatsit.borrow_mut();
        whatsit
          .properties
          .insert(SIZED_BY, Stored::String(pin(style_now)));
      }
    }
  }
  is_text
}

/// Scales what stands in a text of `size`, its formulas' scripts too; what has a size of its own keeps it.
fn scale_text(boxed: &Digested, size: f64, factor: f64) {
  let scaled = |font: &Font| {
    let text_size = font.text_style_size()?;
    ((text_size - size).abs() < 1e-6 * size).then(|| {
      let size = font.size.map(|size| (size * factor * 1e6).round() / 1e6);
      Rc::new(Font { size, ..font.clone() })
    })
  };
  let parts: Vec<Digested> = match boxed.data() {
    DigestedData::TBox(tbox) => {
      let mut tbox = tbox.borrow_mut();
      if let Some(font) = scaled(&tbox.font) {
        tbox.font = font;
      }
      return;
    },
    DigestedData::List(list) => list.borrow().boxes.clone(),
    DigestedData::Whatsit(whatsit) => {
      let mut whatsit = whatsit.borrow_mut();
      if let Some(Stored::Font(font)) = whatsit.properties.get("font")
        && let Some(font) = scaled(font)
      {
        whatsit.properties.insert("font", Stored::Font(font));
      }
      let args = whatsit.get_args().iter().flatten().cloned();
      let properties = whatsit
        .properties
        .iter()
        .filter_map(|(_, value)| match value {
          Stored::Digested(part) => Some(part.clone()),
          _ => None,
        });
      args.chain(properties).collect()
    },
    _ => return,
  };
  for part in parts {
    scale_text(&part, size, factor);
  }
}
