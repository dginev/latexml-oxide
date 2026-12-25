//! LaTeX's symbol fonts are math families: `\DeclareSymbolFont` takes a family number for `\sym<name>` and gives the
//! family its font, `\SetSymbolFont` names a math version's font, and `\mathversion` puts a version's fonts in force
//! (latex.ltx:13124-13252). `decode_math_char` then reads every `\mathchar`, `\mathcode` and `\fam` that names one.
use latexml_core::common::mathchar::decode_math_char;

use crate::prelude::*;

/// The families fontmath.ltx:59-62 declares (`operators`, `letters`, `symbols`, `largesymbols`) keep the format's fonts:
/// their `\mathcode`s are the kernel's, and a font package redeclares them in layouts and styles LaTeXML does not model
/// (newtxsf's `LMS` minus is slot 0, 2406.11942; a Times `letters` joins `kT` into a name, 1711.06425).
const LAST_KERNEL_FAMILY: i64 = 3;
/// latex.ltx:13138 `\ifnum\count18<15`.
const LAST_FAMILY: i64 = 15;

/// The family number `\sym<name>` holds; `None` when it is undefined or something else.
pub(crate) fn symbol_font_family(name: &str) -> Option<i64> {
  match lookup_meaning(&T_CS!(s!("\\sym{name}")))? {
    Stored::Register(defn) if defn.register_type == RegisterType::CharDef => {
      defn.value.clone().map(NumericOps::value_of)
    },
    _ => None,
  }
}

/// `\DeclareSymbolFont`: a new name takes the next family, a known one a new font in every math version.
pub(crate) fn declare_symbol_font(name: &str, codes: [&str; 4]) -> Result<()> {
  record_declaration(name, codes);
  let symbol = T_CS!(s!("\\sym{name}"));
  if !IsDefined!(&symbol) {
    // `\new@mathgroup` (latex.ltx:379): `\count18` is the last family given out.
    let last = lookup_number("\\count18").map_or(LAST_KERNEL_FAMILY, NumericOps::value_of);
    if last >= LAST_FAMILY {
      unread(TokenizeInternal!(
        r"\@latex@error{Too many symbol fonts declared}\@eha"
      ));
      return Ok(());
    }
    let number = Number::new(last + 1);
    assign_value("\\count18", number, Some(Scope::Global));
    install_definition(
      Register::new_chardef(symbol, Some(number.into())),
      Some(Scope::Global),
    );
  }
  let Some(number) = symbol_font_family(name).filter(|number| *number > LAST_KERNEL_FAMILY) else {
    return Ok(());
  };
  let identifier = symbol_font_identifier(codes)?;
  let mut versions = SymHashMap::default();
  versions.insert("normal", Stored::Token(identifier));
  assign_value(
    &s!("symbolfont_{number}"),
    Stored::HashStored(versions),
    Some(Scope::Global),
  );
  assign_family_font(number, identifier, Scope::Global);
  Ok(())
}

/// The codes a symbol font is declared with, by which `\DeclareMathSymbol` and `\DeclareMathAccent` decode a slot.
fn record_declaration(name: &str, [encoding, family, series, shape]: [&str; 4]) {
  assign_value(
    &s!("fontdeclaration@{name}"),
    fontmap!(family => family.to_string(), series => series.to_string(), shape => shape.to_string(),
      encoding => encoding.to_string()),
    Some(Scope::Global),
  );
}

/// `\SetSymbolFont`: the font a symbol font has in one math version. In the normal one it is the font's declaration
/// (mathtime's `symbols` is `MY2`, whose slot "44 is `=`, not cmsy's 𝒟; 2310.12571).
pub(crate) fn set_symbol_font(name: &str, version: &str, codes: [&str; 4]) -> Result<()> {
  if version == "normal" {
    record_declaration(name, codes);
  }
  let Some(number) = symbol_font_family(name) else {
    return Ok(());
  };
  let key = s!("symbolfont_{number}");
  let Some(Stored::HashStored(mut versions)) = lookup_value(&key) else {
    return Ok(());
  };
  let identifier = symbol_font_identifier(codes)?;
  versions.insert(version, Stored::Token(identifier));
  assign_value(&key, Stored::HashStored(versions), Some(Scope::Global));
  if version == "normal" {
    assign_family_font(number, identifier, Scope::Global);
  }
  Ok(())
}

/// The part of `\mathversion` that concerns the symbol fonts: each family takes its font of `version`, the normal one
/// where `\SetSymbolFont` named none (`\mv@<version>`, `\getanddefine@fonts`, latex.ltx:12647). `\math@version` names it
/// (latex.ltx:10554), which siunitx asks (siunitx.sty:4811).
pub(crate) fn select_symbol_fonts(version: &str) -> Result<()> {
  let name = T_CS!("\\math@version");
  if IsDefined!(&name) {
    let options = ExpandableOptions {
      scope: Some(Scope::Local),
      ..ExpandableOptions::default()
    };
    def_macro(
      name,
      None,
      Tokens::new(ExplodeText!(version)),
      Some(options),
    )?;
  }
  let last = lookup_number("\\count18").map_or(LAST_KERNEL_FAMILY, NumericOps::value_of);
  for number in LAST_KERNEL_FAMILY + 1..=last.min(LAST_FAMILY) {
    let identifier = with_value(&s!("symbolfont_{number}"), |fonts| match fonts {
      Some(Stored::HashStored(versions)) => {
        match versions.get(version).or_else(|| versions.get("normal")) {
          Some(Stored::Token(identifier)) => Some(*identifier),
          _ => None,
        }
      },
      _ => None,
    });
    if let Some(identifier) = identifier {
      assign_family_font(number, identifier, Scope::Local);
    }
  }
  Ok(())
}

/// `\textfont`, `\scriptfont` and `\scriptscriptfont` of a family. One identifier serves the three sizes: the size of a
/// math character is that of its style.
fn assign_family_font(number: i64, identifier: Token, scope: Scope) {
  for size in ["textfont", "scriptfont", "scriptscriptfont"] {
    assign_value(
      &s!("{size}_{number}"),
      Stored::Token(identifier),
      Some(scope),
    );
  }
}

/// The font identifier of a symbol font, `\<encoding>/<family>/<series>/<shape>/math`: not the size-named one
/// `\selectfont` defines, whose encoding is the text's.
fn symbol_font_identifier(codes: [&str; 4]) -> Result<Token> {
  let [encoding, family, series, shape] = codes;
  let identifier = T_CS!(s!("\\{encoding}/{family}/{series}/{shape}/math"));
  if !IsDefined!(&identifier) {
    let mut font = font::lookup_tex_font(family, series, shape);
    if font.encoding.is_none() {
      // A family with a layout of its own (`U_txsyc`) decodes through it; a font without a map is named, `U/stmry`.
      let encoding_map = load_font_map(encoding);
      let own = s!("{encoding}_{family}");
      let layout = if has_value(&s!("{own}_fontmap")) {
        own
      } else if encoding_map.is_some() {
        encoding.to_string()
      } else {
        s!("{encoding}/{family}")
      };
      font.encoding = Some(Cow::Owned(layout));
    }
    // A bold font draws every glyph bold, lowercase Greek and signs too, and an upright text face its Greek upright (Euler
    // Roman; the shape `n` of a font of signs says nothing of its `\varkappa`), where `Font::specialize` has defaults.
    if font.get_series().is_some_and(|series| series == "bold") {
      font.forceseries = Some(true);
    }
    if font.is_sticky() && font.get_shape().is_some_and(|shape| shape == "upright") {
      font.forceshape = Some(true);
    }
    crate::tex_fonts::define_math_font(
      identifier,
      font,
      &s!("{encoding}/{family}/{series}/{shape}"),
    )?;
  }
  Ok(identifier)
}

/// `\set@mathchar`: the `\mathcode` of a character, unless the font its number names draws another glyph at the slot than
/// the declared font — a kernel family keeps its font (newtxsf's `-` is slot 0 of `LMS`), an unmapped font has none —
/// and the character prints as itself.
pub(crate) fn declare_mathcode(character: char, number: u16, declared: Option<&str>) -> Result<()> {
  let Some(glyph) = decode_math_char(number, None)?.slot_glyph else {
    return Ok(());
  };
  if glyph == character || declared.is_some_and(|declared| declared.chars().eq([glyph])) {
    assign_mathcode(character, number, Some(Scope::Global));
  }
  Ok(())
}

/// The digits a font package declares `\mathalpha` (euler.sty:37-46, stix.sty:159-168, eulervm's `euler-digits`): a math
/// alphabet sets them again after a package that made them `\mathord` (sansmath.sty:114-123; 1808.06649).
pub fn declare_alphabet_digits() {
  for digit in '0'..='9' {
    assign_mathcode(digit, 0x7000 + digit as u16, Some(Scope::Global));
  }
}
