use std::{borrow::Cow, fmt, rc::Rc};

use libxml::tree::Node;

use crate::{
  BoxOps, Digested,
  common::{
    arena::{self, SymHashMap as HashMap, SymStr},
    dimension::Dimension,
    error::*,
    font::{self, Font},
    locator::Locator,
    object::Object,
    store::Stored,
  },
  document::Document,
  gullet, pin,
  state::{lookup_font, with_value},
  token::{Catcode, Token},
  tokens::Tokens,
};

/// Box is a Rust keyword, so we use "Tbox" instead, as in "TeX Box"
#[derive(Debug, Clone)]
pub struct Tbox {
  /// plain-text content
  pub text:         SymStr,
  /// associated font for `text`
  pub font:         Rc<Font>,
  /// source location where the box originated (`None` = unknown)
  pub locator:      Option<Locator>,
  /// misc properties, such as sizing information
  pub properties:   HashMap<Stored>,
  /// a Tokens list containing the TeX that created (or could have) the Tbox.
  pub tokens:       Tokens,
  /// `isEmpty`, lifted off the property map. The `{`/`}` group markers
  /// (`tex_box.rs`) and the no-op primitive box carry exactly one property,
  /// `isEmpty => true`; as a map entry it cost a heap-allocated hashbrown
  /// table per marker — 1.24 M tables / 421 MB, 16 % of the Rust-heap peak on
  /// pgf-spectra LSE (dhat, 2026-09-20). `Tbox::new` drains the key into this
  /// field, so a text-mode marker's map stays empty (no allocation); the
  /// `isEmpty` readers below consult the field first.
  pub empty_marker: bool,
}

impl Default for Tbox {
  fn default() -> Self {
    Tbox {
      text:         pin!(""),
      font:         Rc::new(Font::text_default()),
      locator:      None,
      properties:   HashMap::default(),
      tokens:       Tokens!(),
      empty_marker: false,
    }
  }
}

impl PartialEq for Tbox {
  // Should this compare fonts too?
  fn eq(&self, other: &Self) -> bool { self.text == other.text && *self.font == *other.font }
}

//======================================================================
// Exported constructors
impl fmt::Display for Tbox {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    arena::with(self.text, |text| write!(f, "{}", text))
  }
}
impl Object for Tbox {
  fn get_locator(&self) -> Option<Locator> { self.locator }
  fn revert(&self) -> Result<Tokens> { Ok(self.tokens.clone()) }
  fn stringify(&self) -> String { format!("{self:?}") }
}
impl Tbox {
  /// creates a new Tbox.
  /// If `font_opt` or `locator_opt` are None, they are obtained from the
  /// currently active state? Note that `text` can
  /// be empty, which contributes nothing to the generated document,
  /// but does record the TeX code (in the tokens).
  pub fn new(
    text: SymStr,
    font_opt: Option<Rc<Font>>,
    locator_opt: Option<Locator>,
    tokens_opt: Tokens,
    mut properties: HashMap<Stored>,
  ) -> Self {
    // A text box always has a source position (Perl parity): use the passed
    // locator, else the gullet's current one. Stored as `Some`.
    let locator = Some(locator_opt.unwrap_or_else(gullet::get_locator));
    let mut font = match font_opt {
      Some(f) => f,
      None => lookup_font().unwrap(),
    };
    let empty_sym = pin!("");
    let tokens = if text != empty_sym && tokens_opt.is_empty() {
      Tokens!(Token!(sym text, Catcode::OTHER))
    } else {
      tokens_opt
    };

    // Perl: if ((!defined $properties{isSpace}) && (defined $string) && ($string =~ /^\s*$/)) {
    //         $properties{isSpace} = 1; }
    // Auto-mark all-whitespace text as isSpace (matches Perl Box() behavior)
    if !properties.contains_key("isSpace") && text != empty_sym {
      let is_all_ws = arena::with(text, |s| {
        !s.is_empty() && s.chars().all(|c| c.is_whitespace())
      });
      if is_all_ws {
        properties.insert("isSpace", Stored::Bool(true));
      }
    }

    if properties.contains_key("isSpace")
      && (properties.contains_key("width")
        || properties.contains_key("height")
        || properties.contains_key("depth"))
    {
      properties
        .entry("width")
        .or_insert_with(|| Stored::Dimension(Dimension::default()));
      properties
        .entry("height")
        .or_insert_with(|| Stored::Dimension(Dimension::default()));
      properties
        .entry("depth")
        .or_insert_with(|| Stored::Dimension(Dimension::default()));
    }
    if crate::state::lookup_bool_sym(crate::pin!("IN_MATH")) {
      properties.insert("mode", Stored::String(pin!("math")));
      if text != empty_sym {
        with_value(
          &arena::with(text, |text_str| s!("math_token_attributes_{}", text_str)),
          |value_opt| {
            if let Some(Stored::HashString(attr)) = value_opt {
              for (key, value) in attr.iter() {
                properties
                  .entry(key)
                  .or_insert_with(|| Stored::String(arena::pin(value)));
              }
            }
          },
        );
      }
      font = Rc::new(arena::with(text, |text_str| font.specialize(text_str)));
    }
    // Lift `isEmpty` off the map (see the field doc); every writer keeps
    // passing it as a property, so no call site changes.
    let empty_marker = matches!(properties.get("isEmpty"), Some(Stored::Bool(true)));
    if empty_marker {
      properties.remove("isEmpty");
    }
    Tbox {
      text,
      font,
      locator,
      properties,
      tokens,
      empty_marker,
    }
  }
  /// Records the font slot `code` this character box was typeset from, when its font is
  /// measured by its TFM (`Font::measuring_tfm`): the decoded Unicode character no longer
  /// names the slot (witness 2605.02221). A slot the TFM lacks is measured by its decoded
  /// character as before (TeX: a missing character, 0pt).
  pub fn with_tfm_slot(mut self, code: u32) -> Self {
    if code <= 255 && self.font.measuring_tfm().is_some() {
      self
        .properties
        .insert("tfm_code", Stored::Int(i64::from(code)));
    }
    self
  }
  /// checks if the text content is empty
  pub fn is_empty(&self) -> bool {
    // 1. A space-like thing
    // 2. empty (or whitespace) text content
    self.empty_marker
      || self.get_property_bool("isSpace")
      || arena::with(self.text, |text| text.trim().is_empty())
  }

  /// Whether this box is in math mode.
  /// Perl: Box.pm::isMath (L79-81): `($mode || 'restricted_horizontal') =~ /math$/`.
  /// Matches "math", "inline_math", "display_math".
  pub fn is_math(&self) -> bool {
    match self.properties.get("mode") {
      Some(Stored::String(s)) => arena::with(*s, |m| m.ends_with("math")),
      _ => false,
    }
  }

  /// Batch-insert properties. Equivalent to calling `set_property` for each
  /// entry, but avoids re-looking up the properties map per call.
  /// Perl: Box.pm::setProperties (L171-175).
  pub fn set_properties<I>(&mut self, entries: I)
  where I: IntoIterator<Item = (&'static str, Stored)> {
    for (key, value) in entries {
      self.properties.insert(key, value);
    }
  }

  /// height + depth of this box (the TeX "total height").
  /// Returns Dimension::default() (0pt) when either component is absent.
  /// Perl: Box.pm::getTotalHeight (L202-210).
  pub fn total_height(&self) -> Dimension {
    let h = match self.properties.get("height") {
      Some(Stored::Dimension(d)) => d.0,
      _ => 0,
    };
    let d = match self.properties.get("depth") {
      Some(Stored::Dimension(d)) => d.0,
      _ => 0,
    };
    Dimension(h + d)
  }

  /// Perl `Box::beAbsorbed`'s text: a math token in math, else text.
  fn absorb_text(&self, text: &str, document: &mut Document) -> Result<Vec<Node>> {
    let font = &self.font;
    let mode = match self.properties.get("mode") {
      Some(Stored::String(s)) => *s,
      _ => pin!("text"),
    };

    if !text.is_empty() {
      // Perl Box::isMath: `mode =~ /math$/` matches "math" / "inline_math" / "display_math".
      let mode_is_math = arena::with(mode, |m| m.ends_with("math"));
      if mode_is_math {
        // Perl: DefMath ?#isMath — in text context, produce plain text.
        // Check if we're inside a math element by walking up the DOM.
        // This handles \And in author frontmatter (text) while preserving
        // \times inside XMText within math.
        let in_math_context = {
          let mut node = document.node.clone();
          let mut found = false;
          loop {
            let qname = crate::document::get_node_qname(&node);
            let hit = arena::with(qname, |s| s.contains("XM") || s.contains("Math"));
            if hit {
              found = true;
              break;
            }
            match node.get_parent() {
              Some(parent) => node = parent,
              None => break,
            }
          }
          found
        };
        if in_math_context {
          Ok(vec![document.insert_math_token(
            text,
            Stored::cast_to_string_hash(&self.properties),
            Some(font),
          )?])
        } else {
          // Text fallback: produce plain text (Perl's ?#isMath else branch)
          match document.open_text(text, font)? {
            None => Ok(Vec::new()),
            Some(node) => Ok(vec![node]),
          }
        }
      } else {
        match document.open_text(text, font)? {
          None => Ok(Vec::new()),
          Some(node) => Ok(vec![node]),
        }
      }
    } else {
      Ok(Vec::new())
    }
  }
}

impl BoxOps for Tbox {
  fn get_tokens(&self) -> Option<&Tokens> { Some(&self.tokens) }
  fn get_properties(&self) -> &HashMap<Stored> { &self.properties }
  fn get_property(&self, key: &str) -> Option<Cow<'_, Stored>> {
    let props = &self.properties;
    if key == "isEmpty" && self.empty_marker {
      Some(Cow::Owned(Stored::Bool(true)))
    } else if key == "isSpace" {
      match props.get(key) {
        Some(value) => Some(Cow::Owned(value.clone())),
        None => {
          let tex = self
            .get_tokens()
            .map(|tks| tks.clone().untex())
            .unwrap_or_default(); // !
          if !tex.is_empty() && tex.chars().all(char::is_whitespace) {
            // Check the TeX code, not (just) the string!
            Some(Cow::Owned(Stored::Bool(true)))
          } else {
            None
          }
        },
      }
    } else {
      props.get(key).map(|v| Cow::Owned(v.clone()))
    }
  }
  fn with_properties<R, FnR>(&self, caller: FnR) -> R
  where FnR: FnOnce(&HashMap<Stored>) -> R {
    caller(&self.properties)
  }
  fn get_properties_mut(&mut self) -> &mut HashMap<Stored> { &mut self.properties }
  fn has_property(&self, key: &str) -> bool {
    (key == "isEmpty" && self.empty_marker) || self.properties.contains_key(key)
  }
  fn get_property_bool(&self, key: &str) -> bool {
    (key == "isEmpty" && self.empty_marker)
      || matches!(self.properties.get(key), Some(Stored::Bool(true)))
  }
  fn get_string(&self) -> Result<Cow<'_, str>> {
    // TODO: Should we switch these to symbols? are they used often?
    Ok(Cow::Owned(arena::with(self.text, |text| text.to_string())))
  }

  fn be_absorbed(&self, document: &mut Document) -> Result<Vec<Node>> {
    // The text lent from the arena, not copied into a new String per box (MEM1 L4b).
    arena::with(self.text, |text| self.absorb_text(text, document))
  }

  fn get_font(&self) -> Result<Option<Rc<Font>>> { Ok(Some(Rc::clone(&self.font))) }

  fn compute_size(&self, options: HashMap<Stored>) -> Result<(Dimension, Dimension, Dimension)> {
    match self.get_property("body") {
      Some(body_stored) => {
        if let Stored::Digested(ref body) = *body_stored {
          body.compute_size(options)
        } else {
          panic!("the stored 'body' property should always be a Stored::Digested enum case.");
        }
      },
      _ => {
        if let Some(Stored::Int(code)) = self.properties.get("tfm_code")
          && let Some(tfm) = self.font.measuring_tfm()
        {
          let at = (self.font.get_size().unwrap_or_else(font::defsize) * 65536.0).round() as i64;
          if let Some((w, h, d)) = tfm.char_dims(*code as u32, at) {
            return Ok((Dimension(w), Dimension(h), Dimension(d)));
          }
        }
        let mut text = self.get_string()?;
        // `\mapsto` is `\mapstochar\rightarrow` (fontmath.ltx:340-341): the glyph's cmsy slot is its bar alone, 0pt wide,
        // and the arrow has the size of ← (→ alone is measured as `\vec`'s accent, cmmi's slot "7E).
        let is_bar = || {
          matches!(self.properties.get("name"),
            Some(Stored::String(name)) if arena::with(*name, |name| name == "mapstochar"))
        };
        if text == "\u{21A6}" && !is_bar() {
          text = "\u{2190}".into();
        }
        let (w, h, d) = self.font.compute_string_size(&text, options);
        if let Some(Stored::String(role)) = self.properties.get("role") {
          let size = (w.0, h.0, d.0);
          let (w, h, d) = arena::with(*role, |role| {
            arena::with(self.text, |text| {
              font::op_char_on_axis(&self.font, role, text, size)
            })
          });
          return Ok((Dimension(w), Dimension(h), Dimension(d)));
        }
        Ok((w, h, d))
      },
    }
  }
}

impl From<Tbox> for Result<Vec<Digested>> {
  fn from(tbox: Tbox) -> Result<Vec<Digested>> { Ok(vec![Digested::from(tbox)]) }
}
impl From<Tbox> for Option<Digested> {
  fn from(tbox: Tbox) -> Option<Digested> { Some(Digested::from(tbox)) }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn tbox_default_has_empty_text() {
    let t = Tbox::default();
    assert_eq!(arena::to_string(t.text), "");
    assert_eq!(t.properties.len(), 0);
    assert_eq!(t.tokens.len(), 0);
  }

  #[test]
  fn tbox_display_of_default_is_empty() {
    let t = Tbox::default();
    assert_eq!(format!("{t}"), "");
  }

  #[test]
  fn tbox_display_of_text_content() {
    let t = Tbox {
      text: arena::pin("hello"),
      ..Default::default()
    };
    assert_eq!(format!("{t}"), "hello");
  }

  #[test]
  fn tbox_partial_eq_same_text_same_font() {
    let a = Tbox::default();
    let b = Tbox::default();
    assert_eq!(
      a, b,
      "two default Tboxes have same text '' and same text_default font"
    );
  }

  #[test]
  fn tbox_partial_eq_different_text() {
    let a = Tbox::default();
    let b = Tbox {
      text: arena::pin("X"),
      ..Default::default()
    };
    assert_ne!(a, b);
  }

  #[test]
  fn tbox_default_font_is_text_default() {
    let t = Tbox::default();
    // Font::text_default is the Rc backing the default.
    assert_eq!(*t.font, Font::text_default());
  }

  #[test]
  fn tbox_default_locator_is_default() {
    let t = Tbox::default();
    // A Default locator points at the crate source file/line where
    // Default::default was called; just verify it's not nonsense.
    let _ = t.locator;
  }
}

#[cfg(test)]
mod empty_marker_tests {
  use super::*;

  /// A `{`/`}` group marker carries `isEmpty` as a field, not as a one-entry
  /// heap map (the 421 MB class on pgf-spectra LSE), and every reader still
  /// sees the property.
  #[test]
  fn is_empty_marker_lives_off_the_property_map() {
    arena::force_init();
    // A bare unit test has no engine: supply the font and locator the
    // constructor would otherwise read from State/gullet.
    let font = Some(Rc::new(Font::text_default()));
    let here = Some(Locator::default());
    let t = Tbox::new(
      pin!(""),
      font.clone(),
      here,
      Tokens!(),
      stored_map!("isEmpty" => true),
    );
    assert!(
      t.properties.is_empty(),
      "no heap map for the marker: {:?}",
      t.properties
    );
    assert!(t.empty_marker);
    assert!(t.is_empty());
    assert!(t.get_property_bool("isEmpty"));
    assert!(t.has_property("isEmpty"));
    assert!(matches!(
      t.get_property("isEmpty").as_deref(),
      Some(Stored::Bool(true))
    ));
    let plain = Tbox::new(pin!("x"), font, here, Tokens!(), HashMap::default());
    assert!(!plain.empty_marker && !plain.is_empty() && !plain.has_property("isEmpty"));
  }
}
