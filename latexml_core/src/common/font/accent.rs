//! TeX's size, in scaled points, of a math accent (tex.web §738-742 `make_math_accent`), of a line over or under a
//! formula (§734-735), and of the braces and arrows LaTeX draws there (fontmath.ltx:424-456, amsmath.sty:971-1021).
//! Perl measures the accent's glyph alone (KNOWN_PERL_ERRORS #1694).
use std::rc::Rc;

use super::{
  Font, defsize,
  delimiter::{self, MathSize},
  tfm::{Tfm, tfm_for},
};
use crate::{
  BoxOps, Digested, DigestedData, Result,
  common::{
    arena,
    dimension::Dimension,
    numeric_ops::{NumericOps, UNITY, UNITY_F64},
    store::Stored,
  },
  definition::{Definition, ExpansionBody, SizingClosure},
  pin,
  state::with_meaning,
  whatsit::Whatsit,
};

/// A whatsit's property: the math code whose family and slot hold its accent, as `\mathaccent` takes it (§1165).
pub const ACCENT_CODE: &str = "accent_code";

/// `(width, height, depth)`.
type Size = (i64, i64, i64);

/// A character of a font: the font, its size and the slot.
type Character = (Rc<Tfm>, i64, u32);

/// What an accent command draws at its argument.
enum Accent {
  /// One character of a font, `\mathaccent`'s; without its math code, the glyph.
  Character(Option<u32>, Option<char>),
  /// Several characters (the dots of `\dddot`), which no package sets with one `\mathaccent`.
  Characters(Option<char>),
  /// `\overline`, `\underline`.
  Rule,
  /// `\downbracefill`, `\upbracefill`.
  Brace,
  /// A fill between two characters of these math codes: `\arrowfill@`, `\rightarrowfill`.
  Fill([u32; 2]),
}

/// `\relbar`, the smashed minus an arrow's shaft is made of, and `\Relbar` (fontmath.ltx).
const RELBAR: u32 = 0x200;
const RELBAR_DOUBLE: u32 = 0x03D;

/// The two ends of the fill that draws `arrow`, as amsmath.sty:976-981 and mathtools' harpoons write them.
fn fill_ends(arrow: char) -> Option<[u32; 2]> {
  Some(match arrow {
    '→' => [RELBAR, 0x221],
    '←' => [0x220, RELBAR],
    '↔' => [0x220, 0x221],
    '⇒' => [RELBAR_DOUBLE, 0x229],
    '⇐' => [0x228, RELBAR_DOUBLE],
    '⇔' => [0x228, 0x229],
    '⇀' => [RELBAR, 0x12A],
    '⇁' => [RELBAR, 0x12B],
    '↼' => [0x128, RELBAR],
    '↽' => [0x129, RELBAR],
    _ => return None,
  })
}

/// What `whatsit` draws, if it is an accent command's.
fn accent_of(whatsit: &Whatsit) -> Option<Accent> {
  let property = whatsit.get_property("accent");
  let glyphs = match property.as_deref() {
    Some(Stored::String(glyphs)) => Some(*glyphs),
    _ => None,
  };
  if let Some(Stored::Int(code)) = whatsit.get_property(ACCENT_CODE).as_deref() {
    let glyph = glyphs.and_then(|glyphs| arena::with(glyphs, |glyphs| glyphs.chars().next()));
    return Some(Accent::Character(Some(*code as u32), glyph));
  }
  arena::with(glyphs?, |glyphs| {
    let mut glyphs = glyphs.chars();
    Some(match (glyphs.next(), glyphs.next()) {
      (glyph, Some(_)) => Accent::Characters(glyph),
      (Some('\u{AF}'), _) if whatsit.get_property_bool("operator_stretchy") => Accent::Rule,
      (Some('\u{23DE}' | '\u{23DF}'), _) => Accent::Brace,
      (glyph, _) => glyph
        .and_then(fill_ends)
        .map_or(Accent::Character(None, glyph), Accent::Fill),
    })
  })
}

/// The font sizes an accent is set at: its math style's.
struct Sizes {
  pt:   f64,
  size: MathSize,
  k:    f64,
}

impl Sizes {
  fn of(font: Option<&Font>) -> Sizes {
    let pt = font.and_then(Font::get_size).unwrap_or_else(defsize);
    let style = font
      .and_then(Font::get_mathstyle)
      .map_or("text", |s| s.as_ref());
    Sizes {
      pt,
      size: delimiter::math_size_of_style(style),
      k: delimiter::design_scale(pt, style),
    }
  }

  /// The sizes of the text around the formula, whatever its style: a `$…$` or `\setbox` inside a command sets its
  /// material so (fontmath.ltx:441-456).
  fn of_text(font: Option<&Font>) -> Sizes {
    let pt = font.and_then(Font::text_style_size).unwrap_or_else(defsize);
    Sizes {
      pt,
      size: 0,
      k: delimiter::design_scale(pt, "text"),
    }
  }

  /// A length the fonts give in ems, of a font this large.
  fn ems(&self, em: f64) -> i64 { (em * self.pt * UNITY_F64).round() as i64 }

  /// Family 3, as `\OMX/cmex/m/n` declares its sizes: the kernel's cmex10 at 10pt whatever the size (omxcmex.fd:52,
  /// plain.tex), or, where amsmath, amsfonts or exscale has declared it anew, one that follows the size.
  fn extension_font(&self) -> Option<(Rc<Tfm>, i64)> {
    let kernels = with_meaning(&T_CS!("\\OMX/cmex/m/n"), |meaning| match meaning {
      Some(Stored::Expandable(shape)) => match shape.get_expansion() {
        Some(ExpansionBody::Tokens(list)) => list
          .unlist_ref()
          .first()
          .is_none_or(|sizes| sizes.with_str(|sizes| sizes.starts_with("\\<->sfixed"))),
        _ => true,
      },
      _ => true,
    });
    if kernels {
      return Some((tfm_for("cmex10")?, 10 * UNITY));
    }
    let name = match self.pt as i64 {
      ..8 => "cmex7",
      8 => "cmex8",
      9 => "cmex9",
      _ => "cmex10",
    };
    Some((tfm_for(name)?, self.ems(1.0)))
  }

  /// Character `code`'s font, its size and the slot.
  fn character(&self, code: u32) -> Option<Character> {
    let (font, at) = match (code >> 8) & 15 {
      3 => self.extension_font()?,
      family => delimiter::family_font(family, self.size, self.k)?,
    };
    Some((font, at, code & 255))
  }

  fn dims(&self, code: u32) -> Option<Size> {
    let (font, at, slot) = self.character(code)?;
    font.char_dims(slot, at)
  }

  /// The height of an accent that has no slot of family 0 to 3: its glyph's in the standard metrics, else `\hat`'s.
  fn glyph_height(&self, glyph: Option<char>) -> i64 {
    let mut buf = [0u8; 4];
    let height = glyph.and_then(|glyph| {
      let metric = Font::math_default()
        .get_metric(Some(glyph))
        .sizes
        .get(glyph.encode_utf8(&mut buf) as &str)
        .copied();
      metric.map(|(_, height, ..)| height)
    });
    height.map_or_else(
      || {
        self
          .dims(0x05E)
          .map_or(self.ems(0.694), |(_, height, _)| height)
      },
      |height| (height * self.pt) as i64,
    )
  }

  /// §738-740: how much an accent adds to a base `width` wide and `height` high: the widest variant of its charlist no
  /// wider than the base, its foot at the x-height standing on the base. Without its font it is as high as `glyph`.
  fn accent_adds(
    &self,
    character: Option<Character>,
    glyph: Option<char>,
    (width, height): (i64, i64),
    under: bool,
  ) -> i64 {
    let set = character.and_then(|(font, at, mut slot)| {
      let (_, mut h, mut d) = font.char_dims(slot, at)?;
      while let Some((2, larger)) = font.char_tag_rem(slot) {
        slot = u32::from(larger);
        match font.char_dims(slot, at) {
          Some(variant) if variant.0 <= width => (_, h, d) = variant,
          _ => break,
        }
      }
      Some((h + d, font.parameters_at(at).get(4).copied()?))
    });
    let (accent, x_height) = set.unwrap_or_else(|| {
      (
        self.glyph_height(glyph),
        delimiter::mathsy(5, self.size, self.k),
      )
    });
    let sinks = if under {
      x_height
    } else {
      height.min(x_height)
    };
    (accent - sinks).max(0)
  }

  /// `\arrowfill@`: the least width of a fill (its ends drawn together by 7mu each) and its height and depth.
  fn fill(&self, ends: [u32; 2]) -> Size {
    let mut fill = (-14 * delimiter::mathsy(6, self.size, self.k) / 18, 0, 0);
    for end in ends {
      let (w, h, d) = self.dims(end).unwrap_or((self.ems(1.0), 0, 0));
      fill.0 += w;
      if end != RELBAR {
        fill = (fill.0, fill.1.max(h), fill.2.max(d));
      }
    }
    fill
  }

  /// `\braceld`…`\braceru`, the four pieces of a brace (cmex "7A-"7D), 3pt of space on either side.
  fn brace(&self) -> Size {
    let pieces = (0x37A..=0x37D).map(|piece| {
      self
        .dims(piece)
        .unwrap_or((self.ems(0.45), self.ems(0.12), 0))
    });
    pieces.fold((0, 0, 0), |(w, h, d), piece| {
      (w + piece.0, h.max(piece.1 + 6 * UNITY), d.max(piece.2))
    })
  }
}

/// The size of what the accent command `whatsit` stands at, its last argument.
fn base_size(whatsit: &Whatsit) -> Result<Size> {
  Ok(match whatsit.get_args().last() {
    Some(Some(base)) => {
      let (w, h, d, ..) = base.clone().get_size(None)?;
      (w.value_of(), h.value_of(), d.value_of())
    },
    _ => (0, 0, 0),
  })
}

fn is_under(whatsit: &Whatsit) -> bool {
  matches!(whatsit.get_property("operator_role").as_deref(),
    Some(Stored::String(role)) if *role == pin!("UNDERACCENT"))
}

/// The size of the accent command `whatsit` over or under its last argument, at the size and style in force there.
pub fn accent_size(whatsit: &Whatsit) -> Result<(Dimension, Dimension, Dimension)> {
  let font = whatsit.get_font()?;
  accent_size_at(whatsit, &Sizes::of(font.as_deref()))
}

fn accent_size_at(whatsit: &Whatsit, sizes: &Sizes) -> Result<(Dimension, Dimension, Dimension)> {
  let (mut width, mut height, mut depth) = base_size(whatsit)?;
  let under = is_under(whatsit);
  // what is added over (under) the base, and the least width
  let (added, least) = match accent_of(whatsit) {
    Some(Accent::Rule) => {
      let rule = sizes
        .extension_font()
        .and_then(|(font, at)| font.parameters_at(at).get(7).copied())
        .unwrap_or_else(|| sizes.ems(0.04));
      (5 * rule, 0)
    },
    Some(Accent::Brace) => {
      let (w, h, d) = Sizes::of_text(whatsit.get_font()?.as_deref()).brace();
      (h + d, w)
    },
    Some(Accent::Fill(ends)) => {
      let (w, h, d) = sizes.fill(ends);
      // (amsmath.sty:1011 `\kern1.3\ex@`)
      (h + d + if under { 13 * UNITY / 10 } else { 0 }, w)
    },
    Some(Accent::Character(code, glyph)) => {
      let character = code.and_then(|code| sizes.character(code));
      let added = sizes.accent_adds(character, glyph, (width, height), under);
      (added, 0)
    },
    Some(Accent::Characters(glyph)) => {
      let added = sizes.accent_adds(None, glyph, (width, height), under);
      (added, 0)
    },
    None => (0, 0),
  };
  width = width.max(least);
  *if under { &mut depth } else { &mut height } += added;
  Ok((
    Dimension::new(width),
    Dimension::new(height),
    Dimension::new(depth),
  ))
}

/// The sizer of an arrow that is one of the text size whatever the style, and stands `nearer` its argument than amsmath's:
/// the kernel's `\overrightarrow`, 1pt (fontmath.ltx:424-429), and the one of `\varinjlim`, 0.8pt (amsopn.sty:92-97).
pub fn text_arrow_sizer(nearer: i64) -> Option<SizingClosure> {
  Some(Rc::new(move |whatsit: &Whatsit| {
    let sizes = Sizes::of_text(whatsit.get_font()?.as_deref());
    let (width, height, depth) = accent_size_at(whatsit, &sizes)?;
    Ok(if is_under(whatsit) {
      (width, height, Dimension::new(depth.value_of() - nearer))
    } else {
      (width, Dimension::new(height.value_of() - nearer), depth)
    })
  }))
}

/// The sizer of amsfonts' `\widehat` and `\widetilde` (amsfonts.sty:79-90): over a base wider than 2em the accent is
/// msbm's character `slot`.
pub fn amsfonts_wide_sizer(slot: u32) -> Option<SizingClosure> {
  Some(Rc::new(move |whatsit: &Whatsit| {
    let font = whatsit.get_font()?;
    let (width, height, depth) = base_size(whatsit)?;
    if width <= Sizes::of_text(font.as_deref()).ems(2.0) {
      return accent_size(whatsit);
    }
    let sizes = Sizes::of(font.as_deref());
    let msbm = tfm_for(["msbm10", "msbm7", "msbm5"][sizes.size.min(2)]);
    let wide = msbm.map(|msbm| (msbm, sizes.ems(1.0), slot));
    let height = height + sizes.accent_adds(wide, None, (width, height), false);
    Ok((
      Dimension::new(width),
      Dimension::new(height),
      Dimension::new(depth),
    ))
  }))
}

/// `boxed` without the groups around it that hold nothing else.
fn alone(boxed: &Digested) -> Digested {
  match boxed.data() {
    DigestedData::List(list) => {
      let list = list.borrow();
      // (a group's braces are boxes without text)
      let mut printed = list.boxes.iter().filter(|inner| {
        !matches!(inner.data(), DigestedData::TBox(brace) if arena::with(brace.borrow().text, str::is_empty))
      });
      match (printed.next(), printed.next()) {
        (Some(only), None) => alone(only),
        _ => boxed.clone(),
      }
    },
    _ => boxed.clone(),
  }
}

/// How much closer a subscript stands to `base` than its measured width says: a `\mathaccent` over one character takes
/// the scripts to the character (§742), whose italic correction a subscript removes (§755): `\hat V_1`.
pub fn subscript_closer_by(base: &Digested) -> Result<i64> {
  let base = alone(base);
  let DigestedData::Whatsit(accent) = base.data() else {
    return Ok(0);
  };
  let accent = accent.borrow();
  let (Some(Accent::Character(..)), Some(Some(nucleus))) =
    (accent_of(&accent), accent.get_args().last())
  else {
    return Ok(0);
  };
  let nucleus = alone(nucleus);
  let DigestedData::TBox(tbox) = nucleus.data() else {
    return Ok(0);
  };
  let character = arena::with(tbox.borrow().text, |text| {
    let mut characters = text.chars();
    characters.next().filter(|_| characters.next().is_none())
  });
  Ok(match (character, nucleus.get_font()?) {
    (Some(character), Some(font)) => font.measured_italic(character),
    _ => 0,
  })
}

impl Font {
  /// The italic correction `compute_string_size` counts in the width of `ch`.
  fn measured_italic(&self, ch: char) -> i64 {
    if self.get_family().is_none_or(|family| family != "math")
      || (self.mathstyle.is_some() && self.symbol_font_char(ch).is_some())
    {
      return 0;
    }
    let mut buf = [0u8; 4];
    let entry = self
      .get_metric(Some(ch))
      .sizes
      .get(ch.encode_utf8(&mut buf) as &str);
    entry.map_or(0, |(.., italic)| {
      (italic * self.get_size().unwrap_or_else(defsize)) as i64
    })
  }
}
