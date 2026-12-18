//! tpic specials (tpic 2.2's drawing set: `pn pa fp ip da dt sp ar ia sh wh bk`), drawn as picture elements.
//!
//! eepic.sty (and so xfig's `fig2dev -L eepic` figures) draws through these specials; a DVI driver
//! (dvips, dvisvgm) draws them, pdftex drops them ("Non-PDF special ignored!", pdftex.web:16431-16444), and so does
//! Perl's `\special` (TeX_FileIO.pool.ltxml:177-193). Our persona is DVI (`\pdfoutput=0`), so we draw them
//! (OXIDIZED_DESIGN_DIVERGENCES #1313). A special acts when it is shipped out (tex.web §1354 makes a whatsit,
//! §1368 `special_out` writes it at `ship_out`), so the driver's state — pen, path, shade — changes as each special
//! is absorbed, in output order: a box copied twice (eepic's `\copy\@filltype` before every `\circle*`) acts twice,
//! a box set and never used (eepic.sty:472's `\setbox\@filltype\hbox{\special{bk}}`) never. The semantics are
//! dvisvgm's tpic handler, measured with dvisvgm 3.4.3 and 3.6 and checked against dvips -R2, whose pen and arcs we
//! follow. Witnesses math/0606318, 1611.00763, math0104090, 0811.0075.
use latexml_core::state::DocumentState;

pub(crate) use crate::latex_constructs::pic_color;
use crate::{
  latex_constructs::{fmt_px, px_value},
  prelude::*,
};

/// The tpic operations drawn here; `tx` (a texture, which dvisvgm fills gray 0.5) stays an Info (row TPICTX).
const TPIC_OPS: [&str; 12] = [
  "pn", "pa", "fp", "ip", "da", "dt", "sp", "ar", "ia", "sh", "wh", "bk",
];

/// The tpic operation a special's text names: its first word, if it is one of [`TPIC_OPS`].
pub(crate) fn tpic_op(special: &str) -> Option<&'static str> {
  let word = special.split_whitespace().next()?;
  TPIC_OPS.iter().copied().find(|op| *op == word)
}

/// A milli-inch, the tpic unit, in TeX points.
const MILLI_INCH_PT: f64 = 0.07227;
/// The pen before any `pn`: dvisvgm's 1 bp, in milli-inches (dvips sets no line width until a `pn`, so it strokes at
/// PostScript's default of one device dot, about 0.12pt at 600 dpi).
const DEFAULT_PEN: f64 = 1000.0 / 72.0;
/// tpic's default shade (`sh` without a level).
const DEFAULT_SHADE: f64 = 0.5;

/// The DVI driver's tpic state. A drawing object consumes the path and the shade; the pen stays until the next `pn`, as
/// dvips keeps its `setlinewidth` (dvisvgm 3.4.3 and 3.6 put it back to the default). Each outermost picture starts at
/// the default pen, where dvips carries it across the page (eepic sends `pn` before every object, so its output is
/// the same).
#[derive(Clone, Default)]
struct Tpic {
  /// The outermost `ltx:picture` the state belongs to (its id).
  picture: Option<String>,
  /// `pn`, in milli-inches; `None` is the default pen.
  pen:     Option<f64>,
  /// The `pa` points, in milli-inches, y down.
  path:    Vec<(f64, f64)>,
  /// The gray level `sh`/`wh`/`bk` asked the next object to be filled with (0 white, 1 black).
  shade:   Option<f64>,
}

static TPIC: DocumentState<Tpic> = DocumentState::new("tpic_driver");

/// How a drawing object is painted.
struct Paint {
  /// Its outline is drawn (`fp`, `da`, `dt`, `sp`, `ar`; not `ip`, `ia`).
  stroke: bool,
  /// `stroke-dasharray`, in px.
  dash:   Option<String>,
}

/// A point in milli-inches, y down, as picture coordinates: px, y up.
fn point_px((x, y): (f64, f64)) -> String {
  format!(
    "{},{}",
    fmt_px(px_value(x * MILLI_INCH_PT)),
    fmt_px(px_value(-y * MILLI_INCH_PT))
  )
}

fn length_px(milli_inches: f64) -> String { fmt_px(px_value(milli_inches * MILLI_INCH_PT)) }

/// A pen's width as the picture elements state one: its number of points (`\line`'s `stroke-width`, sect13.rs).
fn pen_points(milli_inches: f64) -> f64 { (milli_inches * MILLI_INCH_PT * 1000.0).round() / 1000.0 }

fn pen_width(milli_inches: f64) -> String { s!("{}", pen_points(milli_inches)) }

/// A gray level as tpic shades it: `1 − level` of white.
fn gray(level: f64) -> String {
  let v = ((1.0 - level.clamp(0.0, 1.0)) * 255.0).round() as u8;
  format!("#{v:02x}{v:02x}{v:02x}")
}

/// The numbers after the operation word, up to the first word that is not a finite number (`x`, `nan`, `inf`): the
/// scan stops there and the rest are missing (0, or `sh`'s default level), as dvisvgm 3.6 reads `pa nan 100` as (0,0)
/// (dvips copies the word into its PostScript, an error there).
fn numbers(special: &str) -> Vec<f64> {
  special
    .split_whitespace()
    .skip(1)
    .map_while(|word| word.parse().ok().filter(|n: &f64| n.is_finite()))
    .collect()
}

/// Absorb the tpic special `special` (its operation is one of [`TPIC_OPS`]) at the current insertion point: change
/// the driver's state, or draw the object it ends with the pen and the shade in force, relative to where the special
/// stands, in `color`.
pub(crate) fn absorb_tpic_special(
  document: &mut Document,
  special: &str,
  color: &str,
) -> Result<()> {
  let Some(op) = tpic_op(special) else {
    return Ok(());
  };
  // Outside a picture the special is dropped as Perl drops it (TeX_FileIO.pool.ltxml:177-193); placing it there, a
  // zero-size picture (painted since ZEROPICPAINT, OD #1314), is row TPICOUTSIDE.
  let Some(picture) = outermost_picture(document) else {
    Info!(
      "ignored",
      "special",
      s!("A tpic special outside a picture is not drawn: {special}")
    );
    return Ok(());
  };
  TPIC.update(|tpic| {
    if tpic.picture.as_ref() != Some(&picture) {
      *tpic = Tpic {
        picture: Some(picture),
        ..Tpic::default()
      };
    }
  });
  let args = numbers(special);
  let arg = |i: usize| args.get(i).copied().unwrap_or(0.0);
  match op {
    "pn" => TPIC.update(|tpic| tpic.pen = Some(arg(0))),
    "pa" => TPIC.update(|tpic| tpic.path.push((arg(0), arg(1)))),
    "sh" => TPIC.update(|tpic| tpic.shade = Some(args.first().copied().unwrap_or(DEFAULT_SHADE))),
    "wh" => TPIC.update(|tpic| tpic.shade = Some(0.0)),
    "bk" => TPIC.update(|tpic| tpic.shade = Some(1.0)),
    _ => {
      let (pen, path, shade) = TPIC.update(|tpic| {
        let pen = tpic.pen.unwrap_or(DEFAULT_PEN);
        (pen, std::mem::take(&mut tpic.path), tpic.shade.take())
      });
      // `da`/`dt` dash or dot the path, `sp`'s optional length dashes (> 0) or dots (< 0) the spline.
      let dashing = match op {
        "da" => Some(arg(0)),
        "dt" => Some(-arg(0)),
        "sp" => args.first().copied().filter(|d| *d != 0.0),
        _ => None,
      };
      // A dash is as long as its gap; a dot is as long as the pen is wide, and the dots are `d` apart: dvips writes
      // `[pen d−pen] 0 setdash` for `pn 8`, `dt 0.1` (dvisvgm puts `d` between the dots).
      let dash = dashing.map(|d| {
        if d > 0.0 {
          length_px(d * 1000.0)
        } else {
          let dot = pen_points(pen);
          let gap = (px_value(-d * 1000.0 * MILLI_INCH_PT) - dot).max(0.0);
          s!(
            "{} {}",
            pen_width(pen),
            fmt_px((gap * 100.0).round() / 100.0)
          )
        }
      });
      let paint = Paint {
        stroke: !matches!(op, "ip" | "ia"),
        dash,
      };
      match op {
        "ar" | "ia" => draw_arc(document, &args, pen, shade, &paint, color, special)?,
        "sp" => draw_points(document, &spline(&path), pen, shade, &paint, color, special)?,
        _ => draw_points(document, &path, pen, shade, &paint, color, special)?,
      }
    },
  }
  Ok(())
}

/// The id of the outermost `ltx:picture` around the insertion point.
fn outermost_picture(document: &Document) -> Option<String> {
  let picture = pin("ltx:picture");
  let mut outermost = None;
  let mut node = Some(document.get_node().clone());
  while let Some(current) = node {
    if document::get_node_qname(&current) == picture {
      outermost = current.get_attribute_ns("id", XML_NS);
    }
    node = current.get_parent();
  }
  outermost
}

/// The attributes every object shares: the outline (none for `ip`/`ia`, or a zero pen) and the fill.
fn paint_attributes(
  pen: f64,
  shade: Option<f64>,
  paint: &Paint,
  color: &str,
) -> HashMap<String, String> {
  let mut attrs = HashMap::default();
  let stroked = paint.stroke && pen > 0.0;
  attrs.insert(
    s!("stroke"),
    if stroked {
      color.to_string()
    } else {
      s!("none")
    },
  );
  if stroked {
    attrs.insert(s!("stroke-width"), pen_width(pen));
    if let Some(dash) = &paint.dash {
      attrs.insert(s!("stroke-dasharray"), dash.clone());
    }
  }
  attrs.insert(s!("fill"), shade.map(gray).unwrap_or_else(|| s!("none")));
  attrs
}

/// A path's points as one `ltx:line`, closed when filled. Nothing is drawn where nothing would show.
fn draw_points(
  document: &mut Document,
  points: &[(f64, f64)],
  pen: f64,
  shade: Option<f64>,
  paint: &Paint,
  color: &str,
  special: &str,
) -> Result<()> {
  let visible = shade.is_some() || (paint.stroke && pen > 0.0);
  if points.len() < 2 || !visible {
    return Ok(());
  }
  let mut points = points.to_vec();
  if shade.is_some() && points.first() != points.last() {
    points.push(points[0]);
  }
  let mut attrs = paint_attributes(pen, shade, paint, color);
  attrs.insert(
    s!("points"),
    points
      .iter()
      .copied()
      .map(point_px)
      .collect::<Vec<_>>()
      .join(" "),
  );
  insert_drawing(document, "ltx:line", attrs, special)
}

/// Insert the drawing element `qname` where the special stands, inside a picture: in the picture (or its `ltx:g`), else,
/// where the insertion point holds text (a `\put` box after `AB`), in a zero-size picture of its own, closed at once,
/// so the text after the special stays where it was. Where it holds no text (a minipage's list in a `\put`) the drawing
/// is dropped with an Info, as whitespace is there (Perl Document.pm:747-749): a picture would open a paragraph that
/// TeX's vertical-list whatsit, taking no room, does not make.
fn insert_drawing(
  document: &mut Document,
  qname: &str,
  attrs: HashMap<String, String>,
  special: &str,
) -> Result<()> {
  if document::can_contain(document.get_node(), qname) {
    document.insert_element(qname, Vec::new(), Some(attrs))?;
    return Ok(());
  }
  if document.drops_whitespace_here() {
    Info!(
      "ignored",
      "special",
      s!("A tpic drawing outside a picture and a paragraph is not drawn: {special}")
    );
    return Ok(());
  }
  let size = HashMap::from_iter([(s!("width"), s!("0")), (s!("height"), s!("0"))]);
  document.open_element("ltx:picture", Some(size), None)?;
  document.insert_element(qname, Vec::new(), Some(attrs))?;
  document.close_element("ltx:picture")?;
  Ok(())
}

/// `ar`/`ia x y rx ry s e`: an arc of the ellipse centred at (x, y) from angle s to e (radians, clockwise on the page,
/// as y points down); a whole turn is an `ltx:circle` or an `ltx:ellipse`, a part a sampled `ltx:line`.
fn draw_arc(
  document: &mut Document,
  args: &[f64],
  pen: f64,
  shade: Option<f64>,
  paint: &Paint,
  color: &str,
  special: &str,
) -> Result<()> {
  let arg = |i: usize| args.get(i).copied().unwrap_or(0.0);
  let (cx, cy, rx, ry) = (arg(0), arg(1), arg(2).abs(), arg(3).abs());
  let (start, mut end) = (arg(4), arg(5));
  if (end - start).abs() + 1e-4 >= std::f64::consts::TAU {
    let visible = shade.is_some() || (paint.stroke && pen > 0.0);
    if !visible {
      return Ok(());
    }
    let mut attrs = paint_attributes(pen, shade, paint, color);
    attrs.insert(s!("x"), length_px(cx));
    attrs.insert(s!("y"), length_px(-cy));
    if (rx - ry).abs() < f64::EPSILON {
      attrs.insert(s!("r"), length_px(rx));
      insert_drawing(document, "ltx:circle", attrs, special)?;
    } else {
      attrs.insert(s!("rx"), length_px(rx));
      attrs.insert(s!("ry"), length_px(ry));
      insert_drawing(document, "ltx:ellipse", attrs, special)?;
    }
    return Ok(());
  }
  while end < start {
    end += std::f64::consts::TAU;
  }
  let sweep = end - start;
  let steps = ((sweep / 10f64.to_radians()).ceil() as usize).max(1);
  let points: Vec<(f64, f64)> = (0..=steps)
    .map(|i| {
      let a = start + sweep * (i as f64) / (steps as f64);
      (cx + rx * a.cos(), cy + ry * a.sin())
    })
    .collect();
  draw_points(document, &points, pen, shade, paint, color, special)
}

/// `sp`: the quadratic B-spline the points control, sampled: a straight start to the first midpoint, a parabola
/// through each inner point's neighbouring midpoints, a straight end (tpic 2.2; dvisvgm draws it as `M L Q T… L`).
fn spline(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
  if points.len() < 3 {
    return points.to_vec();
  }
  let mid = |a: (f64, f64), b: (f64, f64)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
  let mut out = vec![points[0]];
  for i in 1..points.len() - 1 {
    let (from, control, to) = (
      mid(points[i - 1], points[i]),
      points[i],
      mid(points[i], points[i + 1]),
    );
    out.push(from);
    for step in 1..8 {
      let t = f64::from(step) / 8.0;
      let u = 1.0 - t;
      out.push((
        u * u * from.0 + 2.0 * u * t * control.0 + t * t * to.0,
        u * u * from.1 + 2.0 * u * t * control.1 + t * t * to.1,
      ));
    }
  }
  out.push(mid(points[points.len() - 2], points[points.len() - 1]));
  out.push(points[points.len() - 1]);
  out
}
