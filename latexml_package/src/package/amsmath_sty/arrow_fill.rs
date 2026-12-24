//! amsmath.sty:983-1006 `\overarrow@`/`\underarrow@{<fill>}{<style>}{<body>}`, on which papers build their own arrows
//! (`\newcommand\overrightharpoon{\mathpalette{\overarrow@\rightharpoonfill@}}`) and which halloweenmath.sty:851 reads.
//! TeX stacks the fill over the body; the accent that says the same is the fill's own arrow: the end of its
//! `\arrowfill@{<left>}{<middle>}{<right>}{<style>}` (:971) that is no `<middle>`. Perl's binding lacks them.
use crate::prelude::*;

/// The three arguments of the last `\arrowfill@` a fill called ([`fill_ends`]).
const FILL_ENDS: &str = "lx@arrowfill@ends";

/// Where the arrow stands: the operator role and the kernel's name prefix.
const SIDES: [(&str, &str); 2] = [("OVERACCENT", "over"), ("UNDERACCENT", "under")];

/// What the end of a fill shows. Two ends that are no arrows are a segment's feet (`\overlinesegment`,
/// mnsymbol.sty:1795: 1909.08382, 2102.05632).
enum End {
  /// Nothing but the fill's own line.
  Line,
  /// A symbol without a character we know (font U/MnSymbolA, read raw: 2501.12113, 2601.08749): an arrowhead.
  Unknown,
  Glyph(char),
}

/// Is `glyph` an arrow or a harpoon (the Unicode arrow blocks)?
fn is_arrow(glyph: char) -> bool {
  matches!(glyph,
    '\u{2190}'..='\u{21FF}' | '\u{27F0}'..='\u{27FF}' | '\u{2900}'..='\u{297F}' | '\u{2B00}'..='\u{2BFF}')
}

/// Does the arrow `glyph` point right (`Some(true)`), left, or neither? Unicode orders its arrows by shape, so the
/// horizontal ones a fill is written with are listed: plain, tailed, hooked, wavy, harpoon, double, triple, long.
fn points_right(glyph: char) -> Option<bool> {
  match glyph {
    '→' | '↛' | '↝' | '↠' | '↣' | '↦' | '↪' | '↬' | '⇀' | '⇁' | '⇉' | '⇏' | '⇒' | '⇛' | '⇝'
    | '⇢' | '⇥' | '⇨' | '⇾' | '⟶' | '⟹' | '⟼' | '⟾' | '⟿' | '⤇' | '⤍' | '⤏' | '⤐' | '⤖' => {
      Some(true)
    },
    '←' | '↚' | '↜' | '↞' | '↢' | '↤' | '↩' | '↫' | '↼' | '↽' | '⇇' | '⇍' | '⇐' | '⇚' | '⇜'
    | '⇠' | '⇤' | '⇦' | '⇽' | '⟵' | '⟸' | '⟻' | '⟽' | '⤆' | '⤌' | '⤎' => {
      Some(false)
    },
    _ => None,
  }
}

/// The characters `printed` holds; none when it is more than characters (a stack, a rule, a box).
fn characters(printed: &Digested) -> Option<String> {
  match printed.data() {
    DigestedData::TBox(tbox) => tbox.borrow().get_string().ok().map(|s| s.to_string()),
    DigestedData::List(list) => list.borrow().boxes.iter().map(characters).collect(),
    // (`\lhook\joinrel\relbar`: the kern between its two symbols)
    DigestedData::Whatsit(joined)
      if joined.borrow().get_definition().get_cs_name() == "\\@@joinrel" =>
    {
      joined
        .borrow()
        .get_args()
        .iter()
        .flatten()
        .map(characters)
        .collect()
    },
    _ => None,
  }
}

/// The one character `symbol` prints, the line of a composed one (`\mapstochar\relbar`) left out.
fn glyph_of(symbol: Tokens) -> Result<Option<char>> {
  let printed = characters(&digest(symbol)?).unwrap_or_default();
  let mut glyphs = printed
    .chars()
    .filter(|c| !c.is_whitespace() && !matches!(c, '-' | '=' | '\u{2212}'));
  Ok(match (glyphs.next(), glyphs.next()) {
    (Some(glyph), None) if glyph != char::REPLACEMENT_CHARACTER => Some(glyph),
    _ => None,
  })
}

fn end_of(end: &Tokens, middle: &Tokens) -> Result<End> {
  let is_line = end.is_empty()
    || end == middle
    || matches!(end.unlist_ref().as_slice(), [token]
      if x_equals(token, &T_CS!("\\relbar")) || x_equals(token, &T_CS!("\\Relbar")));
  if is_line {
    return Ok(End::Line);
  }
  Ok(glyph_of(end.clone())?.map_or(End::Unknown, End::Glyph))
}

/// The arguments `fill` gives `\arrowfill@`, if it is written with it: the fill is set in a box that is not kept, where
/// `\arrowfill@` notes them.
fn fill_ends(fill: Tokens) -> Result<Option<[Tokens; 3]>> {
  assign_value(FILL_ENDS, Stored::None, Some(Scope::Global));
  let mut set = vec![
    T_CS!("\\hbox"),
    T_BEGIN!(),
    T_CS!("\\let"),
    T_CS!("\\arrowfill@"),
    T_CS!("\\lx@arrowfill@ends"),
  ];
  set.extend(fill.unlist());
  set.push(T_END!());
  digest(Tokens::new(set))?;
  let Some(Stored::VecDequeStored(ends)) = lookup_value(FILL_ENDS) else {
    return Ok(None);
  };
  let mut ends = ends.into_iter().map(|end| match end {
    Stored::Tokens(tokens) => tokens,
    _ => Tokens!(),
  });
  Ok(match (ends.next(), ends.next(), ends.next()) {
    (Some(left), Some(middle), Some(right)) => Some([left, middle, right]),
    _ => None,
  })
}

/// The character that stands for `fill`, and the symbol it is written with where that is a name.
fn arrow_of(fill: &Tokens, style: &Tokens) -> Result<(char, Option<Token>)> {
  // (no `\arrowfill@` in our amsmath and amscd bindings)
  if let [name] = fill.unlist_ref().as_slice() {
    for (named, glyph) in [
      ("\\rightarrowfill@", '→'),
      ("\\leftarrowfill@", '←'),
      ("\\leftrightarrowfill@", '↔'),
      ("\\Rightarrowfill@", '⇒'),
      ("\\Leftarrowfill@", '⇐'),
      ("\\Leftrightarrowfill@", '⇔'),
    ] {
      if x_equals(name, &T_CS!(named)) {
        return Ok((glyph, Some(T_CS!(named.replace("fill@", "")))));
      }
    }
  }
  let mut whole = fill.clone().unlist();
  whole.extend(style.clone().unlist());
  let Some([left, middle, right]) = fill_ends(Tokens::new(whole))? else {
    // (a fill of rules and leaders of its own)
    return Ok(('→', None));
  };
  let symbol = |end: &Tokens| match end.unlist_ref().as_slice() {
    [token] if token.get_catcode() == Catcode::CS => Some(*token),
    _ => None,
  };
  Ok(match (end_of(&left, &middle)?, end_of(&right, &middle)?) {
    (End::Glyph(glyph), End::Line) => (glyph, symbol(&left)),
    (End::Line, End::Glyph(glyph)) => (glyph, symbol(&right)),
    (End::Unknown, End::Line) => ('←', None),
    (End::Line, End::Unknown) => ('→', None),
    (End::Line, End::Line) => ('\u{00AF}', None),
    (End::Glyph(a), End::Glyph(b)) if !is_arrow(a) && !is_arrow(b) => ('\u{00AF}', None),
    // (a hook or a bar at the tail)
    (End::Glyph(tail), End::Glyph(glyph)) if !is_arrow(tail) => (glyph, symbol(&right)),
    (End::Glyph(glyph), End::Glyph(tail)) if !is_arrow(tail) => (glyph, symbol(&left)),
    (End::Glyph('⇐'), End::Glyph('⇒')) => ('⇔', Some(T_CS!("\\Leftrightarrow"))),
    (End::Glyph('↼'), End::Glyph('⇀')) => ('⥎', None),
    (End::Glyph('↽'), End::Glyph('⇁')) => ('⥐', None),
    (End::Glyph('↦'), End::Glyph('→')) => ('↦', Some(T_CS!("\\mapsto"))),
    // (a tail and a head: `\arrowfill@\rightarrowtail\relbar\rightarrow`)
    (End::Glyph(tail), End::Glyph(glyph))
      if points_right(tail) == Some(true) && points_right(glyph) == Some(true) =>
    {
      (glyph, symbol(&right))
    },
    (End::Glyph(glyph), End::Glyph(tail))
      if points_right(tail) == Some(false) && points_right(glyph) == Some(false) =>
    {
      (glyph, symbol(&left))
    },
    _ => ('↔', None),
  })
}

/// The accent command that prints `glyph` on `side`: the kernel's or amsmath's own, which no document's
/// `\overrightarrow` replaces, or one made for this glyph.
fn accent_command(glyph: char, symbol: Option<Token>, (role, side): (&str, &str)) -> Result<Token> {
  let named = match glyph {
    '→' => Some("rightarrow"),
    '←' => Some("leftarrow"),
    '↔' => Some("leftrightarrow"),
    '\u{00AF}' => Some("line"),
    _ => None,
  };
  if let Some(name) = named {
    return Ok(T_CS!(s!("\\lx@math@{side}{name}")));
  }
  let command = T_CS!(s!("\\lx@math@{side}@{glyph}"));
  if !has_meaning(&command) {
    let name = symbol.map_or_else(
      || s!("{side}arrow"),
      |symbol| s!("{side}{}", symbol.to_string().trim_start_matches('\\')),
    );
    let symbol = symbol.unwrap_or_else(|| T_OTHER!(&glyph.to_string()));
    let set = T_CS!(s!("\\{side}set"));
    let params = parse_parameters("{}", &command, true)?;
    def_math(command, params, glyph.to_string(), MathPrimitiveOptions {
      name: Some(name),
      operator_role: Some(role.to_string()),
      operator_stretchy: Some(true),
      // (what a reader may type, as `\overarrow@` is no user's command)
      reversion: Some(Reversion::Tokens(Tokens!(
        set,
        T_BEGIN!(),
        symbol,
        T_END!(),
        T_BEGIN!(),
        T_ARG!(1),
        T_END!()
      ))),
      scope: Some(Scope::Global),
      ..MathPrimitiveOptions::default()
    })?;
  }
  Ok(command)
}

/// Defines `\overarrow@` and `\underarrow@`, after amsmath's own two-headed arrows, which they keep under private names
/// beside the kernel's (tex_math.rs).
pub fn define_arrow_accents() -> Result<()> {
  for name in ["overleftrightarrow", "underleftrightarrow"] {
    Let!(T_CS!(s!("\\lx@math@{name}")), T_CS!(s!("\\{name}")));
  }
  DefPrimitive!("\\lx@arrowfill@ends{}{}{}{}", sub[(left, middle, right, _style)] {
    let ends = [left, middle, right].into_iter().map(Stored::Tokens).collect();
    assign_value(FILL_ENDS, Stored::VecDequeStored(ends), Some(Scope::Global));
  });
  DefPrimitive!("\\overarrow@{}{}{}", sub[(fill, style, body)] {
    let (glyph, symbol) = arrow_of(&fill, &style)?;
    unread(Invocation!(accent_command(glyph, symbol, SIDES[0])?, vec![body]));
  });
  DefPrimitive!("\\underarrow@{}{}{}", sub[(fill, style, body)] {
    let (glyph, symbol) = arrow_of(&fill, &style)?;
    unread(Invocation!(accent_command(glyph, symbol, SIDES[1])?, vec![body]));
  });
  Ok(())
}
