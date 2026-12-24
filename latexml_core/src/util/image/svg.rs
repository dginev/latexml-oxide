//! An SVG's root start tag: found in the file's own bytes, its attributes read, and written back.

use std::{ops::Range, path::Path};

use super::svg_root_lengths_px;

/// The bytes of an XML text as code units: one byte each (UTF-8, Latin-1), or two (UTF-16, by its byte order mark or its
/// first `<`). The markup read here is ASCII in all of them.
#[derive(Clone, Copy)]
struct Units<'a> {
  bytes: &'a [u8],
  /// Bytes per unit, and the place of the low one.
  width: usize,
  low:   usize,
}

impl<'a> Units<'a> {
  fn of(bytes: &'a [u8]) -> Self {
    let (width, low) = match bytes {
      [0xFF, 0xFE, ..] | [b'<', 0, ..] => (2, 0),
      [0xFE, 0xFF, ..] | [0, b'<', ..] => (2, 1),
      _ => (1, 0),
    };
    Units { bytes, width, low }
  }

  /// The unit at `at`; one outside ASCII is `0xFF`.
  fn at(&self, at: usize) -> Option<u8> {
    let unit = self
      .bytes
      .get(at * self.width..(at + 1) * self.width)
      .map(|unit| (unit[self.low], unit[self.width - 1 - self.low]))?;
    Some(match unit {
      (low, high) if low < 0x80 && (self.width == 1 || high == 0) => low,
      _ => 0xFF,
    })
  }

  fn starts_with(&self, at: usize, text: &str) -> bool {
    text
      .bytes()
      .enumerate()
      .all(|(i, b)| self.at(at + i) == Some(b))
  }

  /// The place after the next `text` from `at`.
  fn after(&self, mut at: usize, text: &str) -> Option<usize> {
    while self.at(at).is_some() {
      if self.starts_with(at, text) {
        return Some(at + text.len());
      }
      at += 1;
    }
    None
  }

  /// The `>` that ends the tag at `at`: none in a quoted value.
  fn tag_end(&self, mut at: usize) -> Option<usize> {
    let mut quote = None;
    while let Some(unit) = self.at(at) {
      match quote {
        Some(q) if unit == q => quote = None,
        Some(_) => {},
        None if unit == b'"' || unit == b'\'' => quote = Some(unit),
        None if unit == b'>' => return Some(at),
        None => {},
      }
      at += 1;
    }
    None
  }

  /// The place after the DOCTYPE at `at`: its internal subset may hold comments and quoted entities.
  fn after_doctype(&self, mut at: usize) -> Option<usize> {
    let (mut quote, mut subset) = (None, false);
    while let Some(unit) = self.at(at) {
      if quote.is_none() && self.starts_with(at, "<!--") {
        at = self.after(at, "-->")?;
        continue;
      }
      match quote {
        Some(q) if unit == q => quote = None,
        Some(_) => {},
        None => match unit {
          b'"' | b'\'' => quote = Some(unit),
          b'[' => subset = true,
          b']' => subset = false,
          b'>' if !subset => return Some(at + 1),
          _ => {},
        },
      }
      at += 1;
    }
    None
  }

  fn ascii(&self, range: Range<usize>) -> String {
    range
      .filter_map(|at| self.at(at))
      .map(|unit| if unit < 0x80 { char::from(unit) } else { '?' })
      .collect()
  }

  /// The ASCII `text` in these units.
  fn write(&self, text: &str) -> Vec<u8> {
    text
      .bytes()
      .flat_map(|b| {
        let mut unit = vec![0; self.width];
        unit[self.low] = b;
        unit
      })
      .collect()
  }
}

/// What the start of a file says of its root element.
enum Root {
  /// An `svg` start tag, from its `<` to before its `>` (in units).
  Svg(Range<usize>),
  /// The bytes end before the root's start tag does.
  Unfinished,
  /// No SVG.
  Other,
}

/// The root start tag of an XML text: after the prolog, comments and the DOCTYPE, with or without a prefix
/// (`<ns0:svg>`).
fn find_root(units: Units) -> Root {
  let mut at = 0;
  loop {
    let Some(unit) = units.at(at) else {
      return Root::Unfinished;
    };
    if unit != b'<' {
      // White space, or a byte order mark.
      if unit.is_ascii_whitespace() || unit == 0xFF {
        at += 1;
        continue;
      }
      return Root::Other;
    }
    let after = if units.starts_with(at, "<!--") {
      units.after(at + 4, "-->")
    } else if units.starts_with(at, "<?") {
      units.after(at, "?>")
    } else if units.starts_with(at, "<!") {
      units.after_doctype(at + 2)
    } else {
      let ends = |unit: u8| unit.is_ascii_whitespace() || unit == b'/' || unit == b'>';
      let Some(name_end) = (at + 1..)
        .map_while(|i| Some((i, units.at(i)?)))
        .find(|(_, unit)| ends(*unit))
        .map(|(i, _)| i)
      else {
        return Root::Unfinished;
      };
      let name = units.ascii(at + 1..name_end);
      return if name.rsplit(':').next() != Some("svg") {
        Root::Other
      } else {
        units
          .tag_end(name_end)
          .map_or(Root::Unfinished, |end| Root::Svg(at..end))
      };
    };
    match after {
      Some(after) => at = after,
      None => return Root::Unfinished,
    }
  }
}

/// The root `<svg …>` start tag of an SVG's text, up to (not including) its `>`.
pub fn svg_root_tag(text: &str) -> Option<&str> {
  match find_root(Units {
    bytes: text.as_bytes(),
    width: 1,
    low:   0,
  }) {
    Root::Svg(range) => Some(&text[range]),
    _ => None,
  }
}

/// The root `<svg …>` start tag of the file at `path`, what is not ASCII in it as `?`. The file is read to the tag's end
/// and no further: draw.io keeps the whole diagram in the root (2506.19539; 6 MB in 2603.08645, 2504.20545, 2512.16687).
pub fn read_svg_root_tag(path: &Path) -> Option<String> {
  use std::io::Read;
  let mut file = std::fs::File::open(path).ok()?;
  let mut bytes = Vec::new();
  let mut more = 8192;
  loop {
    let read = file.by_ref().take(more).read_to_end(&mut bytes).ok()?;
    let units = Units::of(&bytes);
    match find_root(units) {
      Root::Svg(range) => return Some(units.ascii(range)),
      Root::Unfinished if read > 0 => more = bytes.len() as u64,
      _ => return None,
    }
  }
}

/// The start tag that `text` begins with, up to (not including) its `>`, quote-aware.
pub fn xml_start_tag(text: &str) -> Option<&str> {
  let units = Units {
    bytes: text.as_bytes(),
    width: 1,
    low:   0,
  };
  units.tag_end(0).map(|end| &text[..end])
}

/// Value of the `name="…"` / `name='…'` attribute in an XML start tag. The attributes are walked, so neither
/// `stroke-width` nor the text of another value (`content='… width="850"'`, draw.io) is read as `width`.
pub fn svg_attr_value<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
  let mut rest = &tag[tag.find(char::is_whitespace)?..];
  loop {
    let (attr, value) = rest.split_once('=')?;
    let value = value.trim_start();
    let quote = value.chars().next().filter(|q| ['"', '\''].contains(q))?;
    let (value, after) = value[1..].split_once(quote)?;
    if attr.trim() == name {
      return Some(value);
    }
    rest = after;
  }
}

/// An SVG's bytes with its root start tag given `attrs` (ASCII): each value replaced, or added when absent. Every other
/// byte stays, whatever the encoding.
pub fn with_svg_root_attrs(bytes: &[u8], attrs: &[(&str, String)]) -> Option<Vec<u8>> {
  let units = Units::of(bytes);
  let Root::Svg(range) = find_root(units) else {
    return None;
  };
  let mut tag = units.ascii(range.clone());
  let mut out = bytes.to_vec();
  for (name, value) in attrs {
    let (at, written) = match svg_attr_value(&tag, name) {
      Some(old) => {
        let start = old.as_ptr() as usize - tag.as_ptr() as usize;
        (start..start + old.len(), value.clone())
      },
      None => {
        let end = tag.trim_end().trim_end_matches('/').trim_end().len();
        (end..end, format!(r#" {name}="{value}""#))
      },
    };
    out.splice(
      (range.start + at.start) * units.width..(range.start + at.end) * units.width,
      units.write(&written),
    );
    tag.replace_range(at, &written);
  }
  Some(out)
}

/// `v` to four decimals, as an attribute states it.
pub fn svg_number(v: f64) -> String {
  let v = format!("{v:.4}");
  v.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The `viewBox` that an SVG root without one means, `0 0 width height`: without it a browser cuts the drawing to the
/// box it is shown in and does not scale it. `None` when it has one (an empty one is none), or no absolute size.
pub fn svg_implied_view_box(tag: &str) -> Option<String> {
  if svg_attr_value(tag, "viewBox").is_some_and(|view_box| !view_box.trim().is_empty()) {
    return None;
  }
  let (w, h) = svg_root_lengths_px(tag)?;
  (w > 0.0 && h > 0.0).then(|| format!("0 0 {} {}", svg_number(w), svg_number(h)))
}

#[cfg(test)]
mod tests {
  use super::*;

  fn utf16(text: &str, little: bool) -> Vec<u8> {
    format!("\u{feff}{text}")
      .encode_utf16()
      .flat_map(|u| {
        if little {
          u.to_le_bytes()
        } else {
          u.to_be_bytes()
        }
      })
      .collect()
  }

  /// The root is the first element, whatever stands before it, of any length, in any encoding.
  #[test]
  fn the_root_tag_is_found_and_only_its_attributes_change() {
    let long = "x".repeat(20_000);
    let rows = [
      (r#"<svg width="3" height="2"><rect/></svg>"#.to_string(), true),
      ("<!-- <svg viewBox='0 0 1 1'> --><svg\n width='3'\n height='2'/>".to_string(), true),
      (
        r#"<?xml version="1.0"?><!DOCTYPE svg [<!-- it's ]> --><!ENTITY a "<svg>]>">]><ns0:svg width="3" height="2"/>"#
          .to_string(),
        true,
      ),
      (
        format!(r#"<svg width="3" height="2" content='<mx viewBox="1" width="850">{long}'><g/></svg>"#),
        true,
      ),
      (r#"<html><svg width="3" height="2"/></html>"#.to_string(), false),
      (r#"<svgs width="3" height="2"/>"#.to_string(), false),
      ("no svg here".to_string(), false),
      (r#"<svg width="3" height="2""#.to_string(), false),
    ];
    let path = std::env::temp_dir().join(format!("latexml_core_svg_root_{}", std::process::id()));
    for (text, found) in rows {
      for bytes in [
        text.clone().into_bytes(),
        utf16(&text, true),
        utf16(&text, false),
      ] {
        std::fs::write(&path, &bytes).unwrap();
        let tag = read_svg_root_tag(&path);
        assert_eq!(tag.is_some(), found, "{text:.80}");
        let given = tag.and_then(|tag| svg_implied_view_box(&tag));
        assert_eq!(given.as_deref(), found.then_some("0 0 3 2"), "{text:.80}");
        let Some(view_box) = given else { continue };
        let out = with_svg_root_attrs(&bytes, &[("viewBox", view_box)]).unwrap();
        let added = Units::of(&bytes).write(r#" viewBox="0 0 3 2""#);
        let at = (0..out.len())
          .find(|&i| out[i..].starts_with(&added))
          .unwrap();
        assert_eq!([&out[..at], &out[at + added.len()..]].concat(), bytes);
      }
    }
    std::fs::remove_file(path).unwrap();
  }

  /// Latin-1 text stays as it is; a value is replaced in place.
  #[test]
  fn bytes_outside_ascii_stay() {
    assert_eq!(
      with_svg_root_attrs(b"<svg id=\"\xe9\" width=\"3\"><text>\xe9</text></svg>", &[
        ("width", "10".to_string()),
        ("height", "2".to_string()),
      ])
      .unwrap(),
      b"<svg id=\"\xe9\" width=\"10\" height=\"2\"><text>\xe9</text></svg>"
    );
  }

  /// Only an absolute size gives a `viewBox`.
  #[test]
  fn a_view_box_comes_from_an_absolute_size() {
    for (attrs, view_box) in [
      (r#"width="254mm" height="127mm""#, Some("0 0 960 480")),
      (r#"width="72pt" height="1in""#, Some("0 0 96 96")),
      (r#"width="2.54cm" height="10.5px""#, Some("0 0 96 10.5")),
      (r#"width="100%" height="200""#, None),
      (r#"width="300""#, None),
      (r#"width="0" height="200""#, None),
      (r#"width="300" height="200" viewBox="0 0 1 1""#, None),
      (
        r#"width="300" height="200" viewBox="""#,
        Some("0 0 300 200"),
      ),
    ] {
      let tag = format!("<svg {attrs}");
      assert_eq!(svg_implied_view_box(&tag).as_deref(), view_box, "{attrs}");
    }
  }
}
