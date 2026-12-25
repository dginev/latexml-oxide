//! A number in the font axes of the surrounding text that siunitx's keys keep, for both versions.
use crate::prelude::*;

/// Defines `\lx@six@font{flags}{number}`: `s` keeps the text's series, `f` its family, `h` its shape.
pub(super) fn define() -> Result<()> {
  // `six_font_number`'s wrapper, met in the number's math: the axes its flags keep, read from the text font the math
  // began in (`savedfont`; siunitx reads `\f@series`, `\f@family`, `\f@shape`), go on the number through a bounded
  // constructor that reverts to the number alone. Witness 2402.01753 (`detect-weight, mode=text`, bold table cells).
  DefMacro!("\\lx@six@font{}{}", sub[(flags, number)] {
    let text_font = match lookup_value("savedfont") {
      Some(Stored::Font(font)) if lookup_bool("IN_MATH") => font,
      _ => lookup_font().unwrap_or_default(),
    };
    let flags = flags.to_string();
    let mut font = Font::default();
    // siunitx.sty:5175-5179: series `b`, `bx` print in the `bold` math version, the rest in `normal`
    if flags.contains('s') && text_font.series.as_deref() == Some("bold") {
      font.series = Some("bold".into());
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
      font.family.get_or_insert_with(|| text_font.family.clone().unwrap_or("serif".into()));
    }
    if font == Font::default() {
      return Ok(number);
    }
    assign_value("lx@six@font", Stored::Font(Rc::new(font)), Some(Scope::Local));
    Ok(Tokens::new([T_CS!("\\lx@six@font@set"), T_BEGIN!()].into_iter()
      .chain(number.unlist())
      .chain([T_END!()])
      .collect()))
  });
  DefConstructor!("\\lx@six@font@set{}", "#1", bounded => true, reversion => "#1",
  font => sub[_f] {
    Ok(match lookup_value("lx@six@font") {
      Some(Stored::Font(font)) => (*font).clone(),
      _ => Font::default(),
    })
  });
  Ok(())
}
