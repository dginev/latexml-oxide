//! The vertical list as it is measured: what stands on it, and the glue between its lines (tex.web §679
//! `append_to_vlist`), for a `\vbox`'s lines (`Font::compute_boxes_size`) and an alignment's rows (alignment/normalize.rs).

/// The interline values in force where a line is appended. A `None` is the list's own, else `\lineskip` where it is
/// measured and a `\lineskiplimit` of 0pt (OXIDIZED_DESIGN_DIVERGENCES #421).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InterlineSkips {
  pub baselineskip:  i64,
  pub lineskip:      Option<i64>,
  pub lineskiplimit: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VListKind {
  /// A box, set below the last one by its interline glue.
  Line(InterlineSkips),
  /// Glue or a kern: `\prevdepth` stays the last box's.
  Skip,
  /// A rule: no interline glue before or after it (`\prevdepth` is `ignore_depth`, tex.web §1056).
  Rule,
  /// `\prevdepth` is set: to none by `\nointerlineskip`, so that no interline glue stands before the next box, and back
  /// to what it was by the end of a list `\unvbox` put in.
  PrevDepth(Option<i64>),
}

/// One item of a vertical list, its sizes in sp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VListItem {
  pub kind:   VListKind,
  pub width:  i64,
  pub height: i64,
  pub depth:  i64,
}

impl VListItem {
  pub fn line(baselineskip: i64, width: i64, height: i64, depth: i64) -> Self {
    let skips = InterlineSkips {
      baselineskip,
      ..InterlineSkips::default()
    };
    Self::line_with(skips, width, height, depth)
  }
  pub fn line_with(skips: InterlineSkips, width: i64, height: i64, depth: i64) -> Self {
    VListItem {
      kind: VListKind::Line(skips),
      width,
      height,
      depth,
    }
  }
  pub fn skip(size: i64) -> Self {
    VListItem {
      kind:   VListKind::Skip,
      width:  0,
      height: size,
      depth:  0,
    }
  }
  pub fn prevdepth(prevdepth: Option<i64>) -> Self {
    VListItem {
      kind: VListKind::PrevDepth(prevdepth),
      ..Self::skip(0)
    }
  }
  pub fn is_line(&self) -> bool { matches!(self.kind, VListKind::Line(_)) }
}

/// The glue tex.web §679 puts above `item`, `prevdepth` being `\prevdepth` (`None`: none is put): `\baselineskip` less the
/// depth above and the height below, `\lineskip` when that is under `\lineskiplimit`.
pub fn interline_glue(
  prevdepth: Option<i64>,
  item: &VListItem,
  lineskip: impl Fn() -> i64,
  lineskiplimit: i64,
) -> Option<i64> {
  let (above, VListKind::Line(skips)) = (prevdepth?, item.kind) else {
    return None;
  };
  let gap = skips.baselineskip - above - item.height;
  Some(if gap >= skips.lineskiplimit.unwrap_or(lineskiplimit) {
    gap
  } else {
    skips.lineskip.unwrap_or_else(lineskip)
  })
}

/// `\prevdepth` below `item`, `prevdepth` being the one above it.
fn depth_below(item: &VListItem, prevdepth: Option<i64>) -> Option<i64> {
  // DIVERGENCE from Perl #2798, which resets `\prevdepth` at glue too: only a box sets it, only a rule disables it.
  match item.kind {
    VListKind::Line(_) => Some(item.depth),
    VListKind::Skip => prevdepth,
    VListKind::Rule => None,
    VListKind::PrevDepth(set) => set,
  }
}

/// `\prevdepth` below `items`: the depth of the last box, past the glue after it; none below a rule or an empty list.
pub fn prevdepth(items: &[VListItem]) -> Option<i64> {
  let last = items.iter().rfind(|item| item.kind != VListKind::Skip)?;
  depth_below(last, None)
}

/// Each item's top, measured from the list's, and the list's total height. `lineskip` answers for a line without its
/// own, asked only where one needs it.
pub fn stack(
  items: &[VListItem],
  lineskip: impl Fn() -> i64,
  lineskiplimit: i64,
) -> (Vec<i64>, i64) {
  let mut tops = Vec::with_capacity(items.len());
  let mut total = 0;
  let mut prevdepth: Option<i64> = None;
  for item in items {
    total += interline_glue(prevdepth, item, &lineskip, lineskiplimit).unwrap_or(0);
    tops.push(total);
    total += item.height + item.depth;
    prevdepth = depth_below(item, prevdepth);
  }
  (tops, total)
}

/// The height and depth of the box a list `total` high is packed into: `\vcenter` (`middle`, about the math axis), `\vbox`
/// (`bottom`, as deep as its last box or rule), `\vtop` (`top`, as high as its first item when that is a box or rule,
/// else 0pt: tex.web §1087), or its first line's baseline.
pub fn attach(vattach: &str, mathaxis: i64, items: &[VListItem], total: i64) -> (i64, i64) {
  let boxed = |item: &VListItem| !matches!(item.kind, VListKind::Skip);
  let mut set = items
    .iter()
    .filter(|item| !matches!(item.kind, VListKind::PrevDepth(_)));
  match vattach {
    "middle" => (total / 2 + mathaxis, total / 2 - mathaxis),
    "bottom" => {
      let depth = set
        .next_back()
        .filter(|item| boxed(item))
        .map_or(0, |item| item.depth);
      (total - depth, depth)
    },
    _ => {
      let height = set
        .next()
        .filter(|item| vattach != "top" || boxed(item))
        .map_or(0, |item| item.height);
      (height, total - height)
    },
  }
}

/// Where the list of a box set `to` a height stands in it, by the `\vss` beside it (latex.ltx:16105-16108 `\bm@t`,
/// `\bm@c`, `\bm@b`, `\bm@s`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VSet {
  Top,
  Middle,
  Bottom,
  /// No `\vss`: the list's own glue stretches or shrinks.
  Spread,
}

impl VSet {
  /// The `[inner-pos]` of a `\parbox` or minipage; `\bm@l` and `\bm@r` are `\bm@t` and `\bm@b`, any other `\bm@c`.
  pub fn from_position(position: &str) -> Self {
    match position.trim() {
      "t" | "l" => VSet::Top,
      "b" | "r" => VSet::Bottom,
      "s" => VSet::Spread,
      _ => VSet::Middle,
    }
  }
}

/// [`attach`] for a box set `to` a `height`: exactly that high, whatever it holds (tex.web §668-§679 `vpack`), and as deep as
/// its last box where no `\vss` follows it. A `\vtop` is as high as its first box, 0pt under a `\vss` (§1087); a `\vcenter`
/// has its height and depth together about the math axis (§736).
pub fn attach_to(
  vattach: &str,
  mathaxis: i64,
  items: &[VListItem],
  height: i64,
  set: VSet,
) -> (i64, i64) {
  let boxed = |item: &&VListItem| !matches!(item.kind, VListKind::Skip);
  let mut listed = items
    .iter()
    .filter(|item| !matches!(item.kind, VListKind::PrevDepth(_)));
  let depth = match set {
    VSet::Bottom | VSet::Spread => listed
      .clone()
      .next_back()
      .filter(boxed)
      .map_or(0, |item| item.depth),
    VSet::Top | VSet::Middle => 0,
  };
  let total = height + depth;
  match vattach {
    "middle" => (total / 2 + mathaxis, total - total / 2 - mathaxis),
    "bottom" => (height, depth),
    _ => {
      let first = match set {
        VSet::Top | VSet::Spread => listed.next().filter(boxed).map_or(0, |item| item.height),
        VSet::Bottom | VSet::Middle => 0,
      };
      (first, total - first)
    },
  }
}
