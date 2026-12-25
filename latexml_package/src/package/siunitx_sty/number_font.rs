//! A number or a unit in the font axes of the surrounding text and math that siunitx's keys keep, for both versions.
use crate::prelude::*;

/// Defines `\lx@six@font{flags}{ink}`: `s` keeps the text's series, `f` its family, `h` its shape; `n` is the normal math
/// version, `r` no math alphabet, `p` the math alphabet in force; `u` marks a unit, whose letters `\mathrm` sets; `S`,
/// `F`, `H` are the axes a text in the ink keeps (without any of them, a text keeps all).
pub(super) fn define() -> Result<()> {
  // In the formula of a number or a unit (`\lxs_math:n`), which TeX sets as text, `$` has nothing to begin or end
  // (`output-exponent-marker = $\mathrm{E}$`, 2212.03469). In a text box in it (`\mbox{keV${}_{ee}$}`, 2108.09405;
  // `\scalebox{0.75}[1.0]{$-$}`, 1909.09378) it is TeX's `$`, for as long as the group it stands in.
  DefPrimitive!("\\lx@six@dollar", {
    if lookup_bool_sym(pin!("IN_MATH")) {
      let open = !lookup_bool("lx@six@dollar@open");
      assign_value("lx@six@dollar@open", open, Some(Scope::Local));
      return Ok(Vec::new());
    }
    let_i(&T_MATH!(), &T_CS!("\\lx@dollar@default"), None);
    invoke_token(&T_CS!("\\lx@dollar@default"))
  });
  DefPrimitive!("\\lx@six@own@formula", {
    let_i(&T_MATH!(), &T_CS!("\\lx@six@dollar"), None);
    assign_value("lx@six@dollar@open", false, Some(Scope::Local));
  });
  DefPrimitive!("\\lx@six@own@formula@end", {
    if lookup_bool("lx@six@dollar@open") {
      Error!(
        "expected",
        "$",
        "Missing $ in a number, a unit or an option of siunitx"
      );
    }
  });
  // `six_font_number`'s wrapper, met in the number's math: the axes its flags keep, read from the text font the math
  // began in (`savedfont`; siunitx reads `\f@series`, `\f@family`, `\f@shape`), go on the number through a bounded
  // constructor that reverts to the number alone. Witness 2402.01753 (`detect-weight, mode=text`, bold table cells).
  DefMacro!("\\lx@six@font{}{}", sub[(flags, number)] {
    let current = lookup_font().unwrap_or_default();
    let in_math = lookup_bool("IN_MATH");
    let text_font = match lookup_value("savedfont") {
      Some(Stored::Font(font)) if in_math => font,
      _ => Rc::clone(&current),
    };
    let flags = flags.to_string();
    let mut font = Font::default();
    // siunitx.sty:4802-4805: series `b`, `bx` print in the `bold` math version, the rest in `normal`
    if flags.contains('s') && text_font.series.as_deref() == Some("bold") {
      font.forcebold = Some(true);
    } else if flags.contains('n')
      && lookup_mathfont().is_some_and(|version| version.series.as_deref() == Some("bold"))
    {
      font.forcebold = Some(false);
    }
    // the ink in the letters of the math itself, not of the `\mathbf` around it
    let alphabet = in_math && current.family.as_deref() != Some("math");
    if alphabet && flags.contains('r') {
      font.family = Some("math".into());
      font.series = Some("medium".into());
      font.shape = Some("italic".into());
      font.encoding = Some("".into());
    }
    // A digit in math takes the default family and shape unless a family is set, then the math font's italic shape
    // unless one is set (`Font::specialize`): a family goes with a shape, upright as `\mathsf`'s.
    if flags.contains('f')
      && let Some(family @ ("sansserif" | "typewriter")) = text_font.family.as_deref()
    {
      font.family = Some(family.to_string().into());
      font.shape = Some("upright".into());
    }
    if flags.contains('h')
      && let Some(shape @ ("italic" | "slanted" | "smallcaps")) = text_font.shape.as_deref()
    {
      font.shape = Some(shape.to_string().into());
      font.family = Some(text_font.family.clone().unwrap_or("serif".into()));
    }
    // a unit's own `\mathrm` gives way to the alphabet of that font
    let letters = if flags.contains('u') {
      let kept = if flags.contains('p') && alphabet { &current } else { &font };
      match (kept.family.as_deref(), kept.shape.as_deref(), kept.series.as_deref()) {
        (Some("sansserif"), ..) => Some(T_CS!("\\mathsf")),
        (Some("typewriter"), ..) => Some(T_CS!("\\mathtt")),
        (Some("serif"), Some("italic" | "slanted"), _) => Some(T_CS!("\\mathit")),
        (Some("serif"), _, Some("bold")) => Some(T_CS!("\\mathbf")),
        _ => None,
      }
    } else {
      None
    };
    let mut inner_text = (*text_font).clone();
    if flags.contains(['r', 'p']) && in_math {
      if !flags.contains('S') {
        inner_text.series = Some("medium".into());
      }
      if !flags.contains('F') {
        inner_text.family = Some("serif".into());
      }
      if !flags.contains('H') {
        inner_text.shape = Some("upright".into());
      }
    }
    if font == Font::default() && letters.is_none() && inner_text == *text_font {
      return Ok(number);
    }
    assign_value("lx@six@font", Stored::Font(Rc::new(font)), Some(Scope::Local));
    assign_value("lx@six@text@font", Stored::Font(Rc::new(inner_text)), Some(Scope::Local));
    let mut ink = vec![T_CS!("\\lx@six@font@set"), T_BEGIN!()];
    if let Some(letters) = letters {
      ink.extend([T_CS!("\\lx@six@unit@letters"), letters]);
    }
    ink.extend(number.unlist());
    ink.push(T_END!());
    Ok(Tokens::new(ink))
  });
  DefConstructor!("\\lx@six@font@set{}", "#1", bounded => true, reversion => "#1",
  before_digest => {
    if let Some(font) = lookup_value("lx@six@text@font") {
      assign_value("savedfont", font, Some(Scope::Local));
    }
  },
  font => sub[_f] {
    Ok(match lookup_value("lx@six@font") {
      Some(Stored::Font(font)) => (*font).clone(),
      _ => Font::default(),
    })
  });
  Ok(())
}
