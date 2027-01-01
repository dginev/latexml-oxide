//! The size of an `\includegraphics[keys]{file}` by graphicx.sty's own steps (`\Gin@ii`, :203-215): keys run left to right
//! over the `\setkeys{Gin}` defaults; `\Gin@esetsize` (:139-187) applies the sizes at an `angle` and after the last key. TeX
//! nests a box for each; the converter reads one size and one turn, so the size that decides is written at its place.

use latexml_core::{
  common::numeric_ops::NumericOps, definition::register::RegisterType, util::image,
};

use crate::{key_lists::split_outside_braces, prelude::*};

/// graphics.sty:113-114, :270-273: the image's natural size while its keys are read.
const NATURAL_SIZE: [&str; 2] = ["\\Gin@nat@width", "\\Gin@nat@height"];

/// The `keys` of `file`, with the sizes that `\Gin@ii` applies.
pub(super) fn applied_keys(keys: &Tokens, file: &str) -> Result<Tokens> {
  let given: Vec<Item> = split_outside_braces(keys.unlist_ref(), ",", usize::MAX)
    .into_iter()
    .map(Item::read)
    .collect();
  let mut image = Image {
    file,
    given: &given,
    natural: None,
    scale: 1.0,
  };
  let aspect = given.iter().rfind(|item| item.key == "keepaspectratio");
  let mut applied = Applied {
    keeps_aspect:  match aspect {
      Some(item) => !item.value.to_string().trim().eq_ignore_ascii_case("false"),
      None => if_condition(&T_CS!("\\ifGin@iso"))?.unwrap_or(false),
    },
    states_aspect: aspect.is_some(),
    pending:       [None, None],
    list:          Vec::with_capacity(given.len()),
    sized:         0,
  };
  for (slot, cs) in ["\\Gin@ewidth", "\\Gin@eheight"].iter().enumerate() {
    if let Some(value) = macro_body(&T_CS!(*cs)) {
      applied.pending[slot] = Some(Size { value, default: true });
    }
  }
  for item in &given {
    match (item.slot(), item.key.as_str()) {
      (Some(slot), key) => {
        let value = image.stated(item.value.clone())?;
        // (graphicx.sty:65-68 only stores the value: one replaced before the next `\Gin@esetsize` is never evaluated;
        // 1602.04721, 1808.09560, 2105.09584, 2212.00799, 2307.13371, 2312.16292, 2601.10831)
        let mut since = applied.list.split_off(applied.sized);
        since.retain(|item| item.slot() != Some(slot));
        applied.list.extend(since);
        if let Some(value) = &value {
          applied.list.push(if *value == item.value {
            item.clone()
          } else {
            Item::new(key, value.clone())
          });
        }
        applied.pending[slot] = value.map(|value| Size { value, default: false });
      },
      (_, "angle") => {
        applied.set_size(&mut image)?;
        applied.list.push(item.clone());
      },
      (_, "scale") if applied.sized > 0 => applied.scale(&item.value),
      (_, "scale") => {
        let by = Expand!(item.value.clone()).to_string();
        image.scale *= by.trim().parse().unwrap_or(1.0);
        // (TeX nests a box for each `scale`; the converter reads one)
        if let Some(before) = applied.list.iter_mut().find(|item| item.key == "scale") {
          *before = Item::new("scale", Tokens!(Explode!(image.scale.to_string())));
        } else {
          applied.list.push(item.clone());
        }
      },
      _ => applied.list.push(item.clone()),
    }
  }
  applied.set_size(&mut image)?;
  Ok(join(&applied.list))
}

/// A key as given: its name, its value without its braces, and its tokens.
#[derive(Clone)]
struct Item {
  key:   String,
  value: Tokens,
  whole: Vec<Token>,
}

impl Item {
  fn read(whole: &[Token]) -> Self {
    let pieces = split_outside_braces(whole, "=", 2);
    Item {
      key:   Tokens::new(pieces[0].to_vec())
        .to_string()
        .trim()
        .to_string(),
      value: Tokens::new(pieces.get(1).map_or(&[][..], |value| value).to_vec()).strip_braces(),
      whole: whole.to_vec(),
    }
  }

  fn new(key: &str, value: Tokens) -> Self {
    let mut whole = Explode!(s!("{key}="));
    whole.push(T_BEGIN!());
    whole.extend(value.unlist_ref());
    whole.push(T_END!());
    Item {
      key: key.to_string(),
      value,
      whole,
    }
  }

  /// Which size it states: `\Gin@ewidth`'s or `\Gin@eheight`'s.
  fn slot(&self) -> Option<usize> {
    match self.key.as_str() {
      "width" => Some(0),
      "height" | "totalheight" => Some(1),
      _ => None,
    }
  }
}

fn join<'a>(items: impl IntoIterator<Item = &'a Item>) -> Tokens {
  let mut tokens = Vec::new();
  for (n, item) in items.into_iter().enumerate() {
    if n > 0 {
      tokens.push(T_OTHER!(","));
    }
    tokens.extend(&item.whole);
  }
  Tokens::new(tokens)
}

/// `\Gin@ewidth` or `\Gin@eheight`: its length, and whether `\setkeys{Gin}` set it before the include.
struct Size {
  value:   Tokens,
  default: bool,
}

/// `\Gin@ii`'s state.
struct Applied {
  /// `\ifGin@iso`, as `\Gin@req@sizes` finds it after the last key, and whether a key of the include states it.
  keeps_aspect:  bool,
  states_aspect: bool,
  /// `\Gin@ewidth` and `\Gin@eheight`, `None` for `!`.
  pending:       [Option<Size>; 2],
  list:          Vec<Item>,
  /// How much of `list` stands before the last `\Gin@esetsize` that had a size to apply.
  sized:         usize,
}

impl Applied {
  /// `\Gin@esetsize`. A default joins the list where it decides the size: with the aspect ratio kept, the bound the image
  /// does not reach is no size of it (a figure's row would take it for one that does not follow the line).
  fn set_size(&mut self, image: &mut Image) -> Result<()> {
    let mut sizes = std::mem::take(&mut self.pending);
    for size in &mut sizes {
      if let Some(Size { value, default: true }) = size {
        *size = image
          .stated(std::mem::take(value))?
          .map(|value| Size { value, default: true });
      }
    }
    if sizes.iter().all(Option::is_none) {
      return Ok(());
    }
    if let [Some(width), Some(height)] = &sizes
      && self.keeps_aspect
    {
      if (width.default || height.default)
        && let Some([natural_width, natural_height]) = image.natural()?
      {
        let scale = |size: &Size, natural: Dimension| -> Result<f64> {
          let (value, _) = read_braced_value(size.value.clone(), RegisterType::Dimension)?;
          Ok(value.value_of() as f64 / natural.value_of() as f64)
        };
        let loose = usize::from(scale(width, natural_width)? <= scale(height, natural_height)?);
        if sizes[loose].as_ref().is_some_and(|size| size.default) {
          sizes[loose] = None;
        }
      }
      if !self.states_aspect && sizes.iter().all(Option::is_some) {
        self
          .list
          .push(Item::new("keepaspectratio", Tokens!(Explode!("true"))));
        self.states_aspect = true;
      }
    }
    // (a size after the turn sizes the turned image, whatever it was sized to before)
    let since = self.list.split_off(self.sized);
    self.list.retain(|item| item.slot().is_none());
    self.list.extend(since);
    // (a `scale` before the turn goes with them: the converter would turn the image after it is sized)
    if let Some(turn) = self.list.iter().rposition(|item| item.key == "angle") {
      let after = self.list.split_off(turn);
      self.list.retain(|item| item.key != "scale");
      self.list.extend(after);
    }
    for (key, size) in ["width", "height"].iter().zip(sizes) {
      if let Some(Size { value, default: true }) = size {
        self.list.push(Item::new(key, value));
      }
    }
    self.sized = self.list.len();
    Ok(())
  }

  /// `\Gscale@box{by}` round the image sized before its turn. (A mirroring `-` is dropped: the size keeps its length.)
  fn scale(&mut self, by: &Tokens) {
    let by = by
      .unlist_ref()
      .iter()
      .skip_while(|t| **t == T_OTHER!("-") || **t == T_SPACE!());
    let by: Vec<Token> = by.copied().collect();
    for item in &mut self.list[..self.sized] {
      if item.slot().is_some() {
        let mut value = by.clone();
        value.push(T_CS!("\\dimexpr"));
        value.extend(item.value.unlist_ref());
        value.push(T_CS!("\\relax"));
        *item = Item::new(&item.key, Tokens::new(value));
      }
    }
  }
}

/// The image the keys are for.
struct Image<'a> {
  file:    &'a str,
  given:   &'a [Item],
  /// Its natural size, once asked for (`Some(None)`: not known).
  natural: Option<Option<[Dimension; 2]>>,
  /// What a `scale` before every size makes of it: a `\maxwidth` read later is that of the image as it stands. (There
  /// TeX's `\Gin@nat@width` is a font length, 10pt: no author's intent.)
  scale:   f64,
}

impl Image<'_> {
  /// graphics.sty:265-273: the box the file states, or `bb`, cut by `viewport` or `trim`.
  fn natural(&mut self) -> Result<Option<[Dimension; 2]>> {
    if let Some(natural) = self.natural {
      return Ok(natural);
    }
    // (the keys the walk reads itself are no part of the file's box)
    let boxed = self.given.iter().filter(|item| {
      item.slot().is_none() && !matches!(item.key.as_str(), "angle" | "scale" | "keepaspectratio")
    });
    let mut keys = KeyVals::new(KeyvalsConfig {
      keysets: vec!["Gin".to_string()],
      ..KeyvalsConfig::default()
    });
    reading_from_mouth(Mouth::default(), || {
      unread_one(T_END!());
      unread(join(boxed));
      unread_one(T_BEGIN!());
      keys.read_from(T_END!(), true)
    })?;
    let mut graphic = Whatsit::default();
    graphic.set_property("candidates", image::image_candidates(self.file.trim()));
    // (a `bb` is the natural size without `clip` too; the converter reads one only with it)
    // (a comma of an `alt` text separates no options)
    let mut options: String = keys
      .get_pairs()
      .map(|(key, value)| s!("{key}={},", value.to_string().replace(',', " ")))
      .collect();
    options.push_str("clip=true");
    graphic.set_property("options", options);
    image::image_graphicx_sizer(&mut graphic);
    let size = |key: &str| match graphic.get_property(key).as_deref() {
      Some(Stored::Dimension(size)) if size.value_of() > 0 => Some(*size),
      _ => None,
    };
    let natural = size("cached_width")
      .zip(size("cached_height"))
      .map(|(w, h)| [w, h]);
    self.natural = Some(natural);
    Ok(natural)
  }

  /// The length a size key states, `None` for `!`. One that reads the natural size (pandoc's and knitr's `\maxwidth`) is
  /// what it expands to at this image, for it is read again where there is none (a float's rows); `None` for an image of
  /// unknown size. (1508.00225, 1904.12765, 1508.00510)
  fn stated(&mut self, value: Tokens) -> Result<Option<Tokens>> {
    if value.to_string().trim() == "!" {
      return Ok(None);
    }
    if !reads_natural_size(&value, &mut Vec::new()) {
      return Ok(Some(value));
    }
    let Some(natural) = self.natural()? else {
      return Ok(None);
    };
    let natural = natural.map(|size| Dimension::new((size.value_of() as f64 * self.scale) as i64));
    begingroup();
    let expanded = (|| {
      for (name, size) in NATURAL_SIZE.iter().zip(natural) {
        assign_register(name, size.into(), None, Vec::new())?;
      }
      do_expand(value)
    })();
    endgroup()?;
    let mut value = Vec::new();
    for token in expanded?.unlist() {
      match NATURAL_SIZE.iter().position(|name| token == T_CS!(*name)) {
        Some(at) => value.extend(
          mouth::tokenize_internal(TeXString::assembled(s!("\\dimexpr{}\\relax", natural[at])))
            .unlist(),
        ),
        None => value.push(token),
      }
    }
    Ok(Some(Tokens::new(value)))
  }
}

/// Whether `value`, or a macro it runs, names the image's natural size.
fn reads_natural_size(value: &Tokens, seen: &mut Vec<Token>) -> bool {
  value.unlist_ref().iter().any(|token| {
    if NATURAL_SIZE.iter().any(|name| *token == T_CS!(*name)) {
      return true;
    }
    if !token.get_catcode().is_active_or_cs() || seen.contains(token) {
      return false;
    }
    seen.push(*token);
    macro_body(token).is_some_and(|body| reads_natural_size(&body, seen))
  })
}

/// The tokens a macro stands for.
fn macro_body(cs: &Token) -> Option<Tokens> {
  match lookup_meaning(cs) {
    Some(Stored::Expandable(defn)) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => Some(body.clone()),
      _ => None,
    },
    _ => None,
  }
}
