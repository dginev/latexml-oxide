//! Where TeX can end a line between two boxes of a horizontal list: at glue after an item that is no glue, kern or
//! penalty, at a kern before glue, at a penalty below 10000, at a discretionary (tex.web §148 `precedes_break`,
//! §866-§869). `Document` states it between the pieces of a float's line.

use crate::{
  BoxOps, Digested, DigestedData,
  common::{arena, dimension::Dimension, numeric_ops::NumericOps, store::Stored},
  pin,
  stomach::is_list_tail_transparent,
};

/// The box property of glue no line ends at: `\hspace*`'s, between a penalty of 10000 and more glue (latex.ltx:9427).
pub const TIED_GLUE: &str = "tiedGlue";
/// The box property of a discretionary, which lists nothing else.
pub const DISCRETIONARY: &str = "isDiscretionary";
/// The property of a paragraph's list the paragraph's first box stands before (a minipage begins it, `\leavevmode`; its
/// own mode is vertical, so it is no item of the list).
pub const AFTER_A_BOX: &str = "after_a_box";

/// The box property of a box of a float, digested outside its paragraph's list, that glue without limit follows
/// (`stomach::repack_paragraph`).
pub const FILL_AFTER: &str = "fill_after";

/// The box property of a sub-float another box follows with no glue between them that a line ends at.
pub const NO_GLUE_AFTER: &str = "no_glue_after";
/// The box property of a sub-float: how wide the glue after it is that is no item of its own ([`note_dropped_glue`]).
pub const GLUE_AFTER: &str = "glue_after";
/// The box property of a sub-float after which a line can end: at a space, which is skipped here, as in vertical mode
/// (`stomach`), or at other glue or a penalty that no paragraph keeps.
pub const MAY_END_AFTER: &str = "may_end_after";

/// The box property of a `\hskip`'s or `\hspace`'s glue that stretches without limit (a table reads `isFill`).
pub const FILL_GLUE: &str = "fillGlue";

/// The worst badness TeX accepts of a line in a float (latex.ltx:16287 `\sloppy`: `\tolerance` 9999).
const TOLERANCE: i64 = 9999;

/// tex.web §108: how bad a line is that falls short by `t` and can stretch by `s` (scaled points), 10000 at worst.
pub fn badness(t: i64, s: i64) -> i64 {
  if t == 0 {
    return 0;
  }
  if s <= 0 {
    return 10_000;
  }
  let ratio = if t <= 7_230_584 {
    (t * 297) / s
  } else if s >= 1_663_497 {
    t / (s / 297)
  } else {
    t
  };
  if ratio > 1290 {
    10_000
  } else {
    (ratio * ratio * ratio + 0x20000) / 0x40000
  }
}

/// Whether TeX could end a line that falls short by `shortfall` (scaled points), in a float: it has only
/// `\emergencystretch` (`\sloppy`'s 3em) to stretch by.
pub fn may_fall_short(shortfall: i64, emergency: i64) -> bool {
  badness(shortfall, emergency) <= TOLERANCE
}

/// Whether glue stretches without limit: `\hfil`, `\hss`, `\hspace{\fill}`.
pub fn is_fill(item: &Digested) -> bool {
  item.get_property_bool("isFill")
    || item.get_property_bool(FILL_GLUE)
    || matches!(item.get_property("glue").as_deref(), Some(Stored::Glue(glue)) if glue.pfill.is_some())
}

/// What an item of a horizontal list is to a line break.
enum Item {
  /// what TeX lists nothing for
  Nothing,
  /// a character, a box, a rule of some width
  Solid,
  Glue(i64),
  Kern(i64),
  /// glue after a penalty of 10000 (`~`)
  TiedGlue(i64),
  Penalty(i64),
  /// what the engine cannot say of: a line may end beside it
  Unknown,
}

impl Item {
  fn of(item: &Digested) -> Self {
    let width = || match item.get_property("width").as_deref() {
      Some(Stored::Dimension(width)) => width.0,
      _ => item
        .get_width(None)
        .ok()
        .flatten()
        .map_or(0, |width| width.value_of()),
    };
    if let Some(Stored::Int(value)) = item.get_property("penalty").as_deref() {
      return Item::Penalty(*value);
    }
    let space = item.get_property_bool("isSpace");
    if space && item.get_property_bool("isKern") {
      return Item::Kern(width());
    }
    match item.data() {
      DigestedData::Comment(_) => Item::Nothing,
      DigestedData::TBox(_) if item.get_property_bool(DISCRETIONARY) => Item::Unknown,
      DigestedData::TBox(tbox) => {
        let text = arena::to_string(tbox.borrow().text);
        // (`\ ` is written with U+00A0 too, and is plain glue)
        let tie = !text.is_empty()
          && text.chars().all(|c| c == '\u{a0}')
          && !matches!(item.get_property("name").as_deref(), Some(Stored::String(name)) if *name == pin!("space"));
        if tie || space && item.get_property_bool(TIED_GLUE) {
          Item::TiedGlue(width())
        } else if space {
          Item::Glue(width())
        } else if text.is_empty() {
          Item::Nothing
        } else {
          Item::Solid
        }
      },
      DigestedData::Whatsit(_) if is_list_tail_transparent(item) => Item::Nothing,
      DigestedData::Whatsit(_) if space && item.get_property_bool(TIED_GLUE) => {
        Item::TiedGlue(width())
      },
      DigestedData::Whatsit(_) if space && item.get_property_bool("isSkip") => Item::Glue(width()),
      // (`\hrulefill`, and a `\phantom`, a space here)
      DigestedData::Whatsit(_) if space || item.get_property("hfill_leader").is_some() => {
        Item::Unknown
      },
      DigestedData::Whatsit(_) | DigestedData::Alignment(_) if shows_ink(item) || width() > 0 => {
        Item::Solid
      },
      _ => Item::Unknown,
    }
  }
}

/// Is `item` negative glue or a negative kern?
pub fn moves_back(item: &Digested) -> bool {
  matches!(Item::of(item), Item::Glue(width) | Item::TiedGlue(width) | Item::Kern(width) if width < 0)
}

/// Has an item some width, as its first character or stated width tells? False says nothing: its size does. (Measuring
/// a caption or a table breaks its paragraphs into lines, 1 % of a paper with figures: 1911.10800.)
fn shows_ink(item: &Digested) -> bool {
  let whatsit = match item.data() {
    DigestedData::TBox(tbox) => {
      return !item.get_property_bool("isSpace")
        && arena::with(tbox.borrow().text, |text| {
          text.chars().any(char::is_alphanumeric)
        });
    },
    DigestedData::List(list) => return list.borrow().boxes.iter().any(shows_ink),
    DigestedData::Whatsit(whatsit) => whatsit.borrow(),
    _ => return false,
  };
  if let Some(Stored::Dimension(width)) = whatsit.get_property("width").as_deref() {
    return width.0 > 0;
  }
  // (what `Whatsit::compute_size` measures: the body, else the arguments)
  whatsit.get_definition().get_sizer().is_none()
    && !whatsit.has_property("cached_width")
    && match whatsit.get_property("body").as_deref() {
      Some(Stored::Digested(body)) => shows_ink(body),
      _ => whatsit.get_args().iter().flatten().any(shows_ink),
    }
}

/// Keep on `before`, a sub-float, what `items` after it say of the line; false if one is a box.
pub fn note_between(before: &Digested, items: &[Digested]) -> bool {
  let Some(junction) = LineWalk::between(items) else {
    return false;
  };
  if junction.fill {
    before.try_set_property(FILL_AFTER, true);
  }
  if !junction.joined {
    before.try_set_property(MAY_END_AFTER, true);
  }
  true
}

/// [`note_between`] for glue alone in a paragraph, which makes none here (`stomach::repack_paragraph`): its skips' width
/// stays too, `\quad`'s between two `{subfigure}`s.
pub fn note_dropped_glue(before: &Digested, items: &[Digested]) {
  note_between(before, items);
  let width: i64 = items
    .iter()
    .filter(|item| item.get_property_bool("isSkip"))
    .filter_map(|item| match item.get_property("width").as_deref() {
      Some(Stored::Dimension(width)) => Some(width.0),
      _ => None,
    })
    .sum();
  if width != 0 {
    before.try_set_property(GLUE_AFTER, Dimension::new(width));
  }
}

/// What stands between a box of a line and the one before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Junction {
  /// TeX can end no line there.
  pub joined: bool,
  /// How far (scaled points) negative glue and kerns move the box back over the one before it.
  pub back:   i64,
  /// Glue that stretches without limit is between them.
  pub fill:   bool,
  /// That glue, or an `\hspace*{…}`, stays on the line of the second where a line ends between them: a box that prints
  /// nothing or the `\hspace*`'s rule stands before it (tex.web §879 drops glue only up to one).
  pub kept:   bool,
}

/// What a walk has passed since the last box.
#[derive(Clone, Copy, Default)]
struct Gap {
  breakable: bool,
  shift:     i64,
  fill:      bool,
  /// a box or a rule that no element tells of stands after a place a line can end
  held:      bool,
  kept:      bool,
}

impl Gap {
  fn glue(&mut self, item: &Digested, width: i64) {
    self.shift += width;
    if is_fill(item) {
      self.fill = true;
      self.kept |= self.held;
    }
  }
}

/// A walk along a horizontal list, one item after the other.
pub struct LineWalk {
  /// an `\hbox`'s list, which no line ends in
  restricted: bool,
  begun:      bool,
  /// the last item precedes a break at the glue after it (§148)
  solid:      bool,
  after_kern: bool,
  gap:        Gap,
  /// the gap before the box just taken
  before_box: Option<Gap>,
  /// no box of the line has left an element yet
  opening:    bool,
}

impl LineWalk {
  /// Walk an `\hbox`'s list (`restricted`) or a paragraph's, one a box of the paragraph stands before (`after_a_box`).
  pub fn new(restricted: bool, after_a_box: bool) -> Self {
    LineWalk {
      restricted,
      begun: after_a_box,
      solid: after_a_box,
      after_kern: false,
      gap: Gap::default(),
      before_box: None,
      opening: !after_a_box,
    }
  }

  /// What `items`, no box among them, puts between the boxes around them; `None` if one is a box.
  pub fn between(items: &[Digested]) -> Option<Junction> {
    let mut walk = LineWalk::new(false, true);
    for item in items {
      if matches!(Item::of(item), Item::Solid | Item::Unknown) {
        return None;
      }
      walk.step(item);
    }
    Some(walk.junction())
  }

  /// What stands before a box here.
  fn junction(&self) -> Junction {
    Junction {
      joined: self.restricted || !self.gap.breakable,
      back:   (-self.gap.shift).max(0),
      fill:   self.gap.fill,
      kept:   self.gap.kept,
    }
  }

  /// The box just taken, if one was, left no element: the gap before it goes on, the box in it.
  pub fn left_nothing(&mut self) -> bool {
    let Some(before) = self.before_box.take() else {
      return false;
    };
    self.gap = Gap {
      held: before.held || before.breakable,
      ..before
    };
    true
  }

  /// Whether the box just taken, which left an element, is the line's first and stands moved back by the glue and kerns
  /// before it (`\null\hspace{-1cm}`), which TeX keeps there.
  pub fn opens_back(&mut self) -> bool {
    self
      .before_box
      .is_some_and(|before| std::mem::take(&mut self.opening) && before.shift < 0)
  }

  /// Take the next item: for a box after another, what stands between the two.
  pub fn step(&mut self, item: &Digested) -> Option<Junction> {
    let after_kern = std::mem::take(&mut self.after_kern);
    let solid = std::mem::take(&mut self.solid);
    self.before_box = None;
    match Item::of(item) {
      Item::Nothing => {
        self.after_kern = after_kern;
        self.solid = solid;
      },
      Item::Glue(width) => {
        self.gap.breakable |= solid || after_kern;
        self.gap.glue(item, width);
      },
      Item::TiedGlue(width) => {
        // (`\hspace*`'s rule, latex.ltx:9427; `~` has none)
        self.gap.held |= self.gap.breakable && item.get_property_bool(TIED_GLUE);
        self.gap.glue(item, width);
        self.gap.kept |= self.gap.held && width != 0;
      },
      Item::Kern(width) => {
        self.after_kern = true;
        self.gap.shift += width;
      },
      Item::Penalty(value) => self.gap.breakable |= value < 10_000,
      Item::Unknown => {
        self.gap.held |= self.gap.breakable;
        self.gap.breakable = true;
        self.solid = true;
      },
      Item::Solid => {
        self.solid = true;
        let junction = self.junction();
        self.before_box = Some(std::mem::take(&mut self.gap));
        return std::mem::replace(&mut self.begun, true).then_some(junction);
      },
    }
    None
  }
}

#[cfg(test)]
mod tests {
  use super::{badness, may_fall_short};

  const PT: i64 = 65536;

  /// What TeX reports of an `\hbox to` (`\badness`), in each branch of tex.web §108 and at its limits.
  #[test]
  fn badness_is_texs() {
    for (short, stretch, bad) in [
      (0, 0, 0),
      (1, 0, 10_000),
      (PT, PT, 100),
      (2 * PT, PT, 800),
      (PT, 3 * PT, 4),
      (4 * PT, PT, 6396),
      (283_989, PT, 8113),
      (5 * PT, PT, 10_000),
      (100 * PT, 30 * PT, 3701),
      (130 * PT, 30 * PT, 8132),
      (131 * PT, 30 * PT, 10_000),
      (7_230_584, 1_663_497, 8189),
      (7_230_585, 1_663_497, 8189),
      (7_230_585, 1_663_496, 10_000),
    ] {
      assert_eq!(badness(short, stretch), bad, "badness({short}, {stretch})");
    }
  }

  #[test]
  fn a_line_of_a_float_falls_short_by_no_more_than_emergencystretch_fills() {
    assert!(may_fall_short(130 * PT, 30 * PT));
    assert!(!may_fall_short(131 * PT, 30 * PT));
  }
}
