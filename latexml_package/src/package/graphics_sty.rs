use latexml_core::common::{
  dimension::attribute_format,
  float::{floatformat, perl_g15},
  numeric_ops::kround,
};

use crate::prelude::*;

/// The size of a box of nothing, kept off its element: without one the box would be measured as its arguments' text.
fn zero_size() -> Vec<(&'static str, Stored)> {
  ["cached_width", "cached_height", "cached_depth"]
    .map(|key| (key, Stored::Dimension(Dimension::default())))
    .to_vec()
}

/// Perl: graphics_scaledbox_props($box, $xscale, $yscale) in graphics.sty.ltxml L63-81
/// Computes scaled dimensions and translation offsets for \scalebox.
pub fn scaled_properties(
  mut body: Digested,
  xscale: f64,
  yscale: f64,
) -> Result<Vec<(&'static str, Stored)>> {
  let (w_dim, h_dim, d_dim, ..) = body.get_size(None)?;
  let w = w_dim.value_of() as f64;
  let h = h_dim.value_of() as f64;
  let d = d_dim.value_of() as f64;
  if w == 0.0 && h == 0.0 && d == 0.0 {
    return Ok(zero_size());
  }
  let sw = w * xscale;
  let sh = h * yscale;
  let sd = d * yscale;
  let total_h = h + d;
  let s_total_h = sh + sd;
  let xtranslate = (sw - w) * 0.5;
  let ytranslate = (s_total_h - total_h) * (-0.5);

  let dim_attr = |v: f64| attribute_format(kround(v), None);

  // The box's size is typed (Perl graphics.sty.ltxml:63-81 stores Dimensions,
  // truncated to sp by `multiply`, Number.pm:107-109): the size code reads only a Dimension, and a
  // rendered string made `\wd` sum the arguments as text (`\resizebox{1em}`
  // measured 49.7pt). The template renders it to the same attribute.
  let mut properties = vec![
    ("width", Stored::Dimension(Dimension::new(sw as i64))),
    ("height", Stored::Dimension(Dimension::new(sh as i64))),
    ("depth", Stored::Dimension(Dimension::new(sd as i64))),
    ("xtranslate", Stored::from(dim_attr(xtranslate))),
    ("ytranslate", Stored::from(dim_attr(ytranslate))),
    // (scaled points, for a box of graphics that folds into their sizes: `fold_scaled_box`)
    ("contentwidth", Stored::from(s!("{}", w as i64))),
  ];
  // (what of it is not TeX's: all of it, the spaces of a font whose metrics are not the engine's, or a page's length)
  let page_length = content_read_page_length();
  if !lengths_read_exactly() {
    properties.push(("inexact", Stored::from("content")));
  } else if !text_metrics_known() {
    properties.push(("inexact", Stored::from("glue")));
  } else if page_length {
    properties.push(("inexact", Stored::from("page")));
  }
  Ok(properties)
}

/// The scale that makes a box `size` long `wanted`, 1 for a box of none: `\Gscale@div`'s "Division by 0" (graphics.sty
/// :580-585), where Perl divides by 1sp (`|| 1`, graphics.sty.ltxml:131).
fn length_ratio(wanted: f64, size: f64) -> f64 { if size == 0.0 { 1.0 } else { wanted / size } }

/// The length a digested argument is, in sp; `None` for a `!`. `\resizebox`'s is the text `GraphixDimension` spells.
fn length_of(argument: Option<&Digested>) -> Option<f64> {
  let argument = argument?;
  let length = match argument.get_dimension() {
    Some(length) => length,
    None => {
      let spelled = argument.to_string();
      if spelled.is_empty() || !Dimension::is_spec(&spelled) {
        return None;
      }
      spelled.parse().ok()?
    },
  };
  Some(length.value_of() as f64)
}

/// Whether a `\Gscale@@box`'s first argument is the star's `\totalheight`.
fn is_total_height(height_type: &Digested) -> bool {
  height_type
    .raw_tokens()
    .is_some_and(|h| h.equals(Tokens!(T_CS!("\\totalheight"))))
}

/// Whether `body` holds a graphic whose size could not be read (`image_graphicx_sizer`: a width of 0).
fn holds_unread_graphic(body: &Digested) -> bool {
  match body.data() {
    DigestedData::List(list) => list.borrow().boxes.iter().any(holds_unread_graphic),
    DigestedData::Whatsit(whatsit) => {
      let whatsit = whatsit.borrow();
      let unread = whatsit.has_property("candidates")
        && matches!(whatsit.get_property("cached_width").as_deref(),
          Some(Stored::Dimension(width)) if width.value_of() == 0);
      unread
        || matches!(whatsit.get_body(), Ok(Some(body)) if holds_unread_graphic(&body))
        || whatsit
          .get_args()
          .iter()
          .flatten()
          .any(holds_unread_graphic)
    },
    _ => false,
  }
}

/// The state values a `\Gscale@@box` reads its sizes' exactness from (`RESIZED_UNKNOWN`): a size read of a length that
/// is not TeX's, and an adjustbox key the binding drops (`\lx@resize@unread`).
const RESIZE_INEXACT: &str = "lx@resize@inexact";
const RESIZE_UNREAD: &str = "lx@resize@unread";
/// What a box is resized to where that is not known.
const RESIZED_UNKNOWN: &str = "?";

/// One `Grot` key of `\\rotatebox[…]`, in the order given (`\\setkeys{Grot}`).
#[derive(Clone, Debug)]
pub enum RotationKey {
  /// `origin=<letters>`: `l`/`r` set x, `t`/`b`/`B` set y, the last per axis
  /// winning; `c` (the default value) changes nothing.
  Origin(String),
  /// `x=<length>`, in sp.
  X(f64),
  /// `y=<length>`, in sp.
  Y(f64),
}

/// The point a box turns about, and `smash` (a zero width, rotating.sty).
/// Without `[…]` it is the reference point (graphicx `\\Grot@box@std`,
/// rotating.sty's environments: `\\Grot@x\\z@ \\Grot@y\\z@`). With `[…]`,
/// graphicx's `\\Grot@box@kv` (graphicx.sty:226-242) starts at the box's
/// centre, `\\width/2` and `(\\height-\\depth)/2` (truncating `\\divide`),
/// then applies the keys in order. Perl's `rotatedProperties`
/// (graphics.sty.ltxml:159-169) starts at the reference point and reads `c` as
/// the centre, so a single-axis origin (`origin=r`) turned about the wrong
/// point (OXIDIZED_DESIGN_DIVERGENCES #329). Witnesses 2605.02583 (`valign=m`
/// label), 2605.30813, 2605.25220 (`origin=l`/`r`).
#[derive(Clone, Debug, Default)]
pub struct RotationOptions {
  pub keys:  Option<Vec<RotationKey>>,
  pub smash: bool,
}

impl RotationOptions {
  /// `\\rotatebox`'s optional `Grot` keyvals, `None` when there are none (Perl
  /// passes `$kv->getHash`, graphics.sty.ltxml:219-225).
  pub fn from_keyvals(keyvals: Option<&Digested>) -> Self {
    let Some(arg) = keyvals else {
      return Self::default();
    };
    let DigestedData::KeyVals(ref keyvals) = *arg.data() else {
      return Self::default();
    };
    let mut taken: HashMap<&str, usize> = HashMap::default();
    let mut keys = Vec::new();
    for (key, _) in keyvals.get_pairs() {
      let index = taken.entry(key.as_str()).or_default();
      let value = keyvals
        .get_values_digested(key)
        .and_then(|values| values.get(*index));
      *index += 1;
      let length = || {
        value
          .and_then(|value| value.get_dimension())
          .map(|value| value.value_of() as f64)
      };
      match key.as_str() {
        "origin" => keys.push(RotationKey::Origin(
          value.map_or_else(String::new, |value| value.to_string()),
        )),
        "x" => keys.extend(length().map(RotationKey::X)),
        "y" => keys.extend(length().map(RotationKey::Y)),
        _ => {},
      }
    }
    RotationOptions {
      keys:  Some(keys),
      smash: false,
    }
  }
}

/// Perl: rotatedProperties($box, $angle, %options) in graphics.sty.ltxml L152-202,
/// turning about the reference point.
pub fn rotated_properties(
  body: Digested,
  angle: f64,
  smash: bool,
) -> Result<Vec<(&'static str, Stored)>> {
  rotated_properties_with(body, angle, &RotationOptions {
    smash,
    ..RotationOptions::default()
  })
}

/// Perl: rotatedProperties($box, $angle, %options) in graphics.sty.ltxml L152-202:
/// the bounding box and translation of `body` turned by `angle` degrees about
/// the point `options` names.
pub fn rotated_properties_with(
  mut body: Digested,
  angle: f64,
  options: &RotationOptions,
) -> Result<Vec<(&'static str, Stored)>> {
  let (w_dim, h_dim, d_dim, ..) = body.get_size(None)?;
  let w = w_dim.value_of() as f64;
  let h = h_dim.value_of() as f64;
  let d = d_dim.value_of() as f64;
  if w == 0.0 && h == 0.0 && d == 0.0 {
    return Ok(zero_size());
  }
  let (mut x0, mut y0) = (0.0, 0.0);
  if let Some(keys) = &options.keys {
    x0 = (w / 2.0).trunc();
    y0 = ((h - d) / 2.0).trunc();
    for key in keys {
      match key {
        RotationKey::Origin(letters) => {
          for letter in letters.chars() {
            match letter {
              'l' => x0 = 0.0,
              'r' => x0 = w,
              't' => y0 = h,
              'b' => y0 = -d,
              'B' => y0 = 0.0,
              _ => {},
            }
          }
        },
        RotationKey::X(x) => x0 = *x,
        RotationKey::Y(y) => y0 = *y,
      }
    }
  }

  let total_h = h + d;
  #[allow(clippy::approx_constant)]
  let rad = angle * 3.1415926 / 180.0; // Perl uses this approximation
  let s = rad.sin();
  let c = rad.cos();
  let wp = (w * c).abs() + (total_h * s).abs();
  let corners = [
    (-d - y0) * c + (0.0 - x0) * s + y0, // bottom-left
    (-d - y0) * c + (w - x0) * s + y0,   // bottom-right
    (h - y0) * c + (w - x0) * s + y0,    // top-right
    (h - y0) * c + (0.0 - x0) * s + y0,  // top-left
  ];
  let hp = corners.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
  let dp = -corners.iter().cloned().fold(f64::INFINITY, f64::min);
  let xsh = (wp - w) / 2.0;
  let ysh = (h + d - hp - dp) / 2.0;

  let dim_attr = |v: f64| attribute_format(kround(v), None);
  // Typed, as `scaled_properties`', but rounded: Perl builds these with
  // `Dimension($float)`, which rounds (Dimension.pm:40-47; graphics.sty.ltxml:183-188).
  let width_val = if options.smash { 0 } else { kround(wp) };

  Ok(vec![
    ("angle", Stored::from(s!("{angle}"))),
    ("width", Stored::Dimension(Dimension::new(width_val))),
    ("height", Stored::Dimension(Dimension::new(kround(hp)))),
    ("depth", Stored::Dimension(Dimension::new(kround(dp)))),
    ("innerwidth", Stored::from(dim_attr(w))),
    ("innerheight", Stored::from(dim_attr(h))),
    ("innerdepth", Stored::from(dim_attr(d))),
    ("xtranslate", Stored::from(dim_attr(xsh))),
    ("ytranslate", Stored::from(dim_attr(ysh))),
  ])
}

LoadDefinitions!({
  // Perl: graphics.sty.ltxml — base graphics package
  // Package options: draft, final, hiderotate, hidescale, hiresbb
  // (most are no-ops for LaTeXML)

  // == Scaling boxes ==

  // A scale factor, Perl's `Float` read in the factor's own braces, whose rest is dropped with a Warning, as Perl's
  // forced `closeMouth` drops it silently (Gullet.pm:57-69): not read after the box (OXIDIZED_DESIGN #317), where
  // TeX's scale arithmetic would not put it either (`\scalebox{1 -1}`: pdflatex "Illegal unit", no output). Dia's
  // pstricks export writes old pstricks' `\scalebox{1.000000 -1.000000}{label}` (cs0606057).
  DefParameterType!(GraphixFloat, sub[_inner, _extra] {
    let factor = read_float()?;
    if in_braced_read() {
      drop_argument_tail(&T_CS!("\\scalebox"), take_rest_of_mouth(), "graphics.sty's scale arithmetic errs on it");
    }
    factor
  });

  // \scalebox{xscale}[yscale]{content} — Perl graphics.sty.ltxml:93 `\Gscale@box {Float} [Float] {}`: the scales are
  // quantities, which no text reader prints (a `\scalebox{0.75}{\Letter}` mark read "0.75🖂", 2606.29928, 2605.23320).
  // Every box here is `HBoxPlain`, set in an `\hbox` (`{{#3}}` at graphics.sty:448, 519; `{#n}` at :556, 563): an `&`
  // a macro re-reads in it ends no alignment cell around the box (1908.02166).
  DefConstructor!("\\scalebox{GraphixFloat}[GraphixFloat] HBoxPlain", "<ltx:inline-block xscale='#xscale' yscale='#yscale' width='#width' height='#height' depth='#depth' xtranslate='#xtranslate' ytranslate='#ytranslate' _contentwidth='#contentwidth' _resizedto='#resizedto' _inexact='#inexact'>#3</ltx:inline-block>",
  mode => "restricted_horizontal", enter_horizontal => true,
  before_digest => { begin_length_reads(); },
  properties => sub[args] {
    // (Perl's Float prints by `floatformat`: 3 → "3.0", 0.75 → "0.75")
    let xs = args[0].as_ref().map(|a| a.to_attribute()).unwrap_or_default();
    let xscale_f: f64 = xs.parse().unwrap_or(1.0);
    let xscale_str = floatformat(xscale_f);
    // (Perl's `$yscale || $xscale`, graphics.sty.ltxml:99: an empty or zero `[yscale]` is the x-scale's; REVMARKSCALE)
    let yscale_f: f64 = args[1]
      .as_ref()
      .and_then(|a| a.to_attribute().parse::<f64>().ok())
      .filter(|y| *y != 0.0)
      .unwrap_or(xscale_f);
    let yscale_str = floatformat(yscale_f);
    Ok(stored_map!("xscale" => xscale_str, "yscale" => yscale_str))
  },
  after_digest => sub[whatsit] {
    let xscale = whatsit.get_arg(1)
      .map(|a| a.to_attribute().parse::<f64>().unwrap_or(1.0)).unwrap_or(1.0);
    let yscale = whatsit.get_arg(2)
      .and_then(|a| a.to_attribute().parse::<f64>().ok())
      .filter(|y| *y != 0.0)
      .unwrap_or(xscale);
    if let Some(body) = whatsit.get_arg(3) {
      let scaled = scaled_properties(body.clone(), xscale, yscale);
      if let Ok(props) = scaled {
        for (k, v) in props {
          whatsit.set_property(k, v);
        }
      }
    }
  });
  Let!("\\Gscale@box", "\\scalebox");

  // \Gscale@box@dd {Dimension}{Dimension} {body}  — Perl L103-110.
  // Two Dimension args express scale as their RATIO (num/denom). LaTeX's
  // graphics emits this internally for `\scalebox{0.5}` when the .5 came
  // from a register lookup that resolved to a Dimension/Dimension form.
  // Without a Rust port, papers using these intermediate CSes (rare but
  // present in some templates) would error with undefined CS.
  // Its lengths are `\setlength` operands (graphics.sty:555-568): read through a
  // redefined `\setlength` (OXIDIZED_DESIGN #325), with the box set, so that
  // `\width` etc. measure it (`\Gscale@box@dd` sets `\@tempboxa` first).
  DefConstructor!("\\Gscale@box@dd {TempboxaDimension}{TempboxaDimension} HBoxPlain",
  "<ltx:inline-block xscale='#xscale' yscale='#yscale' width='#width' height='#height' depth='#depth' xtranslate='#xtranslate' ytranslate='#ytranslate' _contentwidth='#contentwidth' _resizedto='#resizedto' _inexact='#inexact'>#3</ltx:inline-block>",
  mode => "restricted_horizontal", enter_horizontal => true,
  before_digest => { begin_length_reads(); },
  after_digest => sub[whatsit] {
    let length = |at: usize| length_of(whatsit.get_arg(at)).unwrap_or(0.0);
    let scale = length_ratio(length(1), length(2));
    whatsit.set_property("xscale", Stored::from(perl_g15(scale)));
    whatsit.set_property("yscale", Stored::from(perl_g15(scale)));
    whatsit.set_property("resizedto", Stored::from(if lengths_read_exactly() { "!" } else { RESIZED_UNKNOWN }));
    if let Some(body) = whatsit.get_arg(3).cloned()
      && let Ok(props) = scaled_properties(body, scale, scale) {
        for (k, v) in props { whatsit.set_property(k, v); }
      }
  });

  // \Gscale@box@dddd {xnum}{xdenom}{ynum}{ydenom}{body} — Perl L112-118.
  // Same idea, but separate xscale/yscale ratios.
  DefConstructor!("\\Gscale@box@dddd {TempboxaDimension}{TempboxaDimension}{TempboxaDimension}{TempboxaDimension} HBoxPlain",
  "<ltx:inline-block xscale='#xscale' yscale='#yscale' width='#width' height='#height' depth='#depth' xtranslate='#xtranslate' ytranslate='#ytranslate' _contentwidth='#contentwidth' _resizedto='#resizedto' _inexact='#inexact'>#5</ltx:inline-block>",
  mode => "restricted_horizontal", enter_horizontal => true,
  before_digest => { begin_length_reads(); },
  after_digest => sub[whatsit] {
    let length = |at: usize| length_of(whatsit.get_arg(at)).unwrap_or(0.0);
    let (xscale, yscale) = (length_ratio(length(1), length(2)), length_ratio(length(3), length(4)));
    whatsit.set_property("xscale", Stored::from(perl_g15(xscale)));
    whatsit.set_property("yscale", Stored::from(perl_g15(yscale)));
    whatsit.set_property("resizedto", Stored::from(if lengths_read_exactly() { "!" } else { RESIZED_UNKNOWN }));
    if let Some(body) = whatsit.get_arg(5).cloned()
      && let Ok(props) = scaled_properties(body, xscale, yscale) {
        for (k, v) in props { whatsit.set_property(k, v); }
      }
  });

  // Perl: DefParameterType('GraphixDimension', sub { skipSpaces, readXToken,
  //   if ! or undef → undef, else unread + readDimension }, optional => 1)
  // Read with the box set, as `\Gscale@box@dd`/`@dddd` read them in `\@begin@tempboxa` (graphics.sty:555-569):
  // `\resizebox{2\width}{!}{x}` doubles the box.
  DefParameterType!(GraphixDimension, sub[_inner, _extra] {
    skip_spaces()?;
    let other_decides = |t: &Option<Token>| t.as_ref().is_some_and(|t| t.text == pin!("!"));
    let mut next = read_token()?;
    if let Some(unread) = next.filter(|_| !other_decides(&next)) {
      unread_one(unread);
      next = read_x_token(Some(false), false, None)?;
    }
    if next.is_none() || other_decides(&next) {
      // ! or end-of-input: "let other dimensions determine size". (The `!` stays, for the reversion; no length.)
      // Of any category, unexpanded (graphics.sty:537-541 compares `\string#2`): an active one is never typeset (2203.13209).
      Ok(next.map(|_| Tokens!(T_OTHER!("!"))).unwrap_or_default())
    } else {
      // Unread and read a Dimension
      if let Some(tok) = next {
        unread_one(tok);
      }
      end_content_length_reads();
      let reads = inexact_length_reads();
      // graphics.sty:555-568 `\Gscale@box@dd`/`\Gscale@box@dddd` read the
      // lengths with `\setlength`, which calc redefines (calc.sty:86): with
      // calc loaded, `\resizebox{\width}{\ht\cut@boxi+\dp\cut@boxi}` is
      // one expression (perfectcut.sty:119), whose `+\dp\cut@boxi` came
      // back as text since 56jr (OXIDIZED_DESIGN #317). A package's own
      // `\setlength` (bxcalc's units) reads it first (OXIDIZED_DESIGN #325).
      let dim: Dimension = match read_through_redefined_setlength(RegisterType::Dimension)? {
        Some(value) => value.into(),
        None => match braced_length_evaluator() {
          Some(evaluate) if in_braced_read() => evaluate(RegisterType::Dimension)?.into(),
          _ => read_dimension()?,
        },
      };
      if inexact_length_reads() != reads {
        // (global: the lengths are read in a group of their own, after the box)
        assign_value(RESIZE_INEXACT, true, Some(Scope::Global));
      }
      // Tokens, "368.57141pt" (five digits keep every sp), for the reversion: a typed length would be compared with the
      // author's tokens where a float folds the box, and a `\figwidth` of the paper's own withheld (astro-ph0102008).
      Ok(Tokenize!(TeXString::assembled(dim.to_string())))
    }
  }, optional => true, after_box => true);

  // Perl graphics.sty.ltxml L40-57: DefParameterType('GraphixDimensions', ...)
  //   A sequence of up to 4 dimensions (for `trim=` / `viewport=`). They
  //   MUST be space-separated but trailing commas are tolerated between
  //   entries. Each entry tries a register value first, else reads a
  //   factor + unit (defaulting to bp). Returns a space-separated token
  //   sequence of the raw sp values.
  DefParameterType!(GraphixDimensions, sub[_inner, _extra] {
    skip_spaces()?;
    let mut dims: Vec<i64> = Vec::new();
    while dims.len() < 4 {
      if !dims.is_empty() {
        // Optionally consume a single comma between entries (Perl: if
        // the next token isn't T_OTHER(','), unread it).
        if let Some(t) = read_token()?
          && t.text != pin!(",") {
            unread_one(t);
          }
      }
      let is_negative = read_optional_signs()?;
      // Try register value (Dimension) first, allowing coercion.
      let register_dim = read_register_value_coerce(
        RegisterType::Dimension,
        true,
      )?;
      if let Some(RegisterValue::Dimension(d)) = register_dim {
        let v = d.value_of();
        dims.push(if is_negative { -v } else { v });
        continue;
      }
      // Otherwise try factor + unit. If the unit is missing, fall back
      // to `bp` (big points) per Perl L52-54.
      if let Some(factor) = read_factor()? {
        let (num, den) = match read_unit()? {
          Some(ratio) => ratio,
          None => convert_unit_ratio("bp"),
        };
        let signed = if is_negative { -factor } else { factor };
        let sp = common::numeric_ops::fixpoint_unit(signed, num, den);
        dims.push(sp);
      } else {
        break;
      }
    }
    if dims.is_empty() {
      Ok(Tokens!())
    } else {
      // Perl returns `LaTeXML::Core::Array->new(values => \@dims, ...)` where
      // each `@dims` entry is a `Dimension` object; its ToString (and so the
      // recorded `options="…trim=10.0pt 20.0pt…"` attribute) is the standard
      // pt form. Emit the same `Dimension` formatting (`10.0pt`), NOT the raw
      // sp integer — the post-processor's image-trim parser, like Perl's
      // `Util::Image` to_bp, reads the pt-suffixed value.
      let joined = dims
        .iter()
        .map(|d| Dimension(*d).to_string())
        .collect::<Vec<_>>()
        .join(" ");
      Ok(Tokenize!(TeXString::assembled(joined)))
    }
  }, optional => true);

  // \resizebox{width}{height}{content}
  // Perl: \Gscale@@box computes xscale/yscale, wraps in inline-block.
  // `\protected` (graphics.sty:534): expanded in an `\edef`, `\@ifstar` would read the wrong token.
  DefMacro!(
    "\\resizebox",
    "\\leavevmode\\@ifstar{\\Gscale@@box\\totalheight}{\\Gscale@@box\\height}",
    protected => true
  );
  // graphics.sty passes the flag `\height`/`\totalheight` on as a length evaluated inside `\@begin@tempboxa` (555-569):
  // read as a token, an author's own `\newcommand{\height}` never runs here (1603.09055, 2001.00783). Perl digests it,
  // so its star is never total.
  DefConstructor!("\\Gscale@@box Undigested {GraphixDimension}{GraphixDimension} HBoxPlain", "<ltx:inline-block xscale='#xscale' yscale='#yscale' width='#width' height='#height' depth='#depth' xtranslate='#xtranslate' ytranslate='#ytranslate' _contentwidth='#contentwidth' _resizedto='#resizedto' _inexact='#inexact'>#4</ltx:inline-block>",
  mode => "restricted_horizontal", enter_horizontal => true,
  // Perl L124: reversion => '\resizebox{#2}{#3}{#4}', the author's command; the star too, which Perl drops: a mark read
  // again would be scaled by `\height` (2611.19830).
  reversion => sub[_whatsit, args] {
    let total = args.first().and_then(Option::as_ref).is_some_and(is_total_height);
    let mut tokens = vec![T_CS!("\\resizebox")];
    if total {
      tokens.push(T_OTHER!("*"));
    }
    for arg in args.iter().skip(1) {
      tokens.push(T_BEGIN!());
      if let Some(arg) = arg {
        tokens.extend(arg.revert()?.unlist());
      }
      tokens.push(T_END!());
    }
    Ok(Tokens::new(tokens))
  },
  before_digest => {
    begin_length_reads();
    assign_value(RESIZE_INEXACT, false, Some(Scope::Global));
  },
  after_digest => sub[whatsit] {
    let use_totalheight = whatsit.get_arg(1).is_some_and(is_total_height);
    if let Some(body) = whatsit.get_arg(4).cloned() {
      let (w_dim, h_dim, d_dim, _, _, _) = body.clone().get_size(None)?;
      let w = w_dim.value_of() as f64;
      let mut h = h_dim.value_of() as f64;
      let d = d_dim.value_of() as f64;
      if use_totalheight { h += d; }
      let (tw, th) = (length_of(whatsit.get_arg(2)), length_of(whatsit.get_arg(3)));
      let mut xscale = 1.0_f64;
      let mut yscale = 1.0_f64;
      if let Some(tw_val) = tw { xscale = length_ratio(tw_val, w); }
      if let Some(th_val) = th { yscale = length_ratio(th_val, h); }
      if tw.is_some() && th.is_none() { yscale = xscale; }
      if th.is_some() && tw.is_none() { xscale = yscale; }
      whatsit.set_property("xscale", Stored::from(perl_g15(xscale)));
      whatsit.set_property("yscale", Stored::from(perl_g15(yscale)));
      // (adjustbox's `width=`, `height=` and `angle=` reach no box: scale 1, neither size read)
      let unread = tw.is_none() && th.is_none() && lookup_bool(RESIZE_UNREAD);
      let inexact = lookup_bool(RESIZE_INEXACT);
      assign_value(RESIZE_INEXACT, false, Some(Scope::Global));
      let resized_to = match tw {
        _ if unread || inexact => RESIZED_UNKNOWN.to_string(),
        Some(width) => s!("{}", width as i64),
        None => "!".to_string(),
      };
      whatsit.set_property("resizedto", Stored::from(resized_to));
      // (its graphic's size is not known, the box's is: 1007.0328, 2408.00175)
      if (w, h, d) == (0.0, 0.0, 0.0) && holds_unread_graphic(&body) {
        for (key, stated) in [("width", tw), ("height", th)] {
          if let Some(stated) = stated {
            whatsit.set_property(key, Stored::Dimension(Dimension::new(stated as i64)));
          }
        }
      }
      if let Ok(props) = scaled_properties(body, xscale, yscale) {
        for (k, v) in props {
          whatsit.set_property(k, v);
        }
      }
    }
  });
  // The width it states is a float panel's (the panel grid rule, `declare_panel_width`).
  declare_panel_width("\\Gscale@@box", 2, &[], &[]);

  DefPrimitive!("\\lx@resize@unread", {
    assign_value(RESIZE_UNREAD, true, Some(Scope::Local));
  });
  // (the lengths a scale is computed from before its box, adjustbox.sty:1106 `\@minmaxsizebox`)
  DefPrimitive!("\\lx@hold@length@reads", {
    hold_length_reads();
  });

  // == Rotation ==

  // Rotation keyvals
  DefKeyVal!("Grot", "origin", "");
  DefKeyVal!("Grot", "x", "Dimension");
  DefKeyVal!("Grot", "y", "Dimension");
  DefKeyVal!("Grot", "units", "");

  // ORDER MATTERS: define `{rotatebox}` environment FIRST, then the
  // `\rotatebox` DefConstructor. DefEnvironment auto-registers a bare
  // `\rotatebox` CS (Perl Package.pm L1949-1969 hook-pipeline parity)
  // with the environment's signature `{Float}` and the env's mode setup.
  // If the env def runs AFTER the DefConstructor, the env's bare form
  // clobbers the constructor — users writing `\rotatebox{0}{…}` then get
  // the ENV semantics (single `{Float}` arg, `restricted_horizontal` body
  // that never unwinds on the outer `\end{figure}`). arxiv 1007.3314 hit
  // this: `graphicx.sty` happens to re-register `\rotatebox` AFTER the
  // env, so graphicx-loading papers worked, but bare `graphics`-only
  // papers (revtex4 with `\usepackage[dvips]{graphics}`) left the env
  // bare form active and tripped `\end{figure} in restricted_horizontal`.
  // DefEnvironment form — used as `\begin{rotatebox}{90}…\end{rotatebox}`.
  DefEnvironment!("{rotatebox}{Float}",
  "<ltx:inline-block angle='#angle' width='#width' height='#height' depth='#depth' innerwidth='#innerwidth' innerheight='#innerheight' innerdepth='#innerdepth' xtranslate='#xtranslate' ytranslate='#ytranslate'>#body</ltx:inline-block>",
  after_digest_body => sub[whatsit] {
    let angle = whatsit.get_arg(1)
      .map(|a| a.to_attribute().parse::<f64>().unwrap_or(0.0))
      .unwrap_or(0.0);
    if let Ok(Some(body)) = whatsit.get_body()
      && let Ok(props) = rotated_properties(body, angle, false) {
        for (k, v) in props {
          whatsit.set_property(k, v);
        }
      }
  },
  // An LR body, as `\rotatebox`'s (graphics.sty:445-451 `\setbox\z@\hbox{{#2}}`).
  mode => "restricted_horizontal");

  // Now re-register the bare `\rotatebox` as a DefConstructor, overriding
  // the env's auto-registered bare form. `\rotatebox[keys]{angle}{body}`
  // needs the OptionalKeyVals + Float + group signature that the env
  // cannot express.
  DefConstructor!("\\rotatebox OptionalKeyVals:Grot {Float} HBoxPlain",
  "<ltx:inline-block angle='#angle' width='#width' height='#height' depth='#depth' innerwidth='#innerwidth' innerheight='#innerheight' innerdepth='#innerdepth' xtranslate='#xtranslate' ytranslate='#ytranslate'>#3</ltx:inline-block>",
  mode => "restricted_horizontal", enter_horizontal => true,
  after_digest => sub[whatsit] {
    let angle = whatsit.get_arg(2)
      .map(|a| a.to_attribute().parse::<f64>().unwrap_or(0.0))
      .unwrap_or(0.0);
    if let Some(body) = whatsit.get_arg(3) {
      let options = RotationOptions::from_keyvals(whatsit.get_arg(1));
      let rotated = rotated_properties_with(body.clone(), angle, &options);
      if let Ok(props) = rotated {
        for (k, v) in props {
          whatsit.set_property(k, v);
        }
      }
    }
  });

  DefMacro!("\\Grot@erotate", "\\rotatebox[]");
  // graphics.sty:445-460 rotation internals reached by isorot.sty's own
  // `\sideways`/`\turn`: `\Grot@setangle` records the angle, `\Grot@x`/
  // `\Grot@y` are the origin shifts (no XML meaning), and `\Grot@box`
  // rotates `\box\z@` through the constructor above (isorot/rotman,
  // newpax/doc-use-newpax; Perl errs the same way).
  RawTeX!(
    r"\def\Grot@setangle#1{\edef\Grot@angle{#1}}
\newdimen\Grot@x \newdimen\Grot@y
\def\Grot@box{\expandafter\rotatebox\expandafter{\Grot@angle}{\box\z@}}"
  );

  // Perl: DefConstructor('\reflectbox {}', ...) with properties callback
  // Returns width/height/depth from box size, xscale=-1, yscale=1
  DefConstructor!("\\reflectbox HBoxPlain", "<ltx:inline-block xscale='#xscale' yscale='#yscale' width='#width' height='#height' depth='#depth'>#1</ltx:inline-block>",
  mode => "restricted_horizontal", enter_horizontal => true,
  after_digest => sub[whatsit] {
    if let Some(mut body) = whatsit.get_arg(1).cloned()
      && let Ok((w, h, d, _, _, _)) = body.get_size(None) {
        if w.value_of() == 0 && h.value_of() == 0 && d.value_of() == 0 {
          for (key, value) in zero_size() {
            whatsit.set_property(key, value);
          }
        } else {
          whatsit.set_property("width", Stored::Dimension(w));
          whatsit.set_property("height", Stored::Dimension(h));
          whatsit.set_property("depth", Stored::Dimension(d));
          whatsit.set_property("xscale", Stored::from("-1".to_string()));
          whatsit.set_property("yscale", Stored::from("1".to_string()));
        }
      }
  });

  // == Graphics path and inclusion ==

  // Perl graphics.sty.ltxml L248-260: \graphicspath DirectoryList.
  //   properties: for each dir → PushValue(GRAPHICSPATHS => pathname_absolute(…))
  //   body: for each path in props{paths} → insertPI('latexml', graphicspath=>$path)
  //
  // DirectoryList reads the arg ToString-first so `_` in path names never
  // becomes a SUB-catcode during digestion.
  // graphics.sty:157-159's test (`\let\Ginput@path\input@path` there; empty here). Not
  // `\providecommand`: a plain document (`\input psfig.sty`, 1409.5819) would autoload
  // LaTeX mid-document, which Perl never loads.
  RawTeX!(r"\ifx\Ginput@path\@undefined \def\Ginput@path{}\fi");
  DefConstructor!("\\graphicspath DirectoryList",
  sub[document, _args, props] {
    if let Some(Stored::String(paths_sym)) = props.get("paths") {
      let paths = with(*paths_sym, |s| s.to_string());
      for path in paths.split('\x1e').filter(|p| !p.is_empty()) {
        let mut attrs = HashMap::default();
        attrs.insert(String::from("graphicspath"), path.to_string());
        document.insert_pi("latexml", Some(attrs))?;
      }
    }
  },
  properties => sub[args] {
    let arg = args.first()
      .and_then(|a| a.as_ref())
      .map(|a| a.to_string())
      .unwrap_or_default();
    // graphics.sty:156 `\def\graphicspath#1{\def\Ginput@path{#1}}` — the
    // TeX-visible search-path macro (upmethodology reads it back), each directory in its braces
    // (`{nonexist/}{figs/}`; the DirectoryList hands them over joined by `,`).
    let root = with_value("SOURCEDIRECTORY",
      |v| v.map(|s| s.to_string()).unwrap_or_default());
    // A confined conversion drops a directory outside its roots, with one Warning (OXIDIZED_DESIGN_DIVERGENCES #1183).
    let allowed = |dir: &str| {
      let dir = dir.trim().trim_matches('"').trim();
      if dir.is_empty() || !pathname::is_confined() {
        return true;
      }
      let path = if pathname::is_absolute(dir) || root.is_empty() {
        pathname::canonical(dir)
      } else {
        s!("{}/{}", root, dir)
      };
      pathname::search_dir_allowed(dir, &path)
    };
    let mut input_path: Vec<Token> = Vec::new();
    for dir in arg.split(',').filter(|d| !d.is_empty() && allowed(d)) {
      input_path.push(T_BEGIN!());
      input_path.extend(ExplodeText!(dir));
      input_path.push(T_END!());
    }
    def_macro(T_CS!("\\Ginput@path"), None, Tokens::new(input_path), None)?;
    let mut collected: Vec<String> = Vec::new();
    for dir in arg.split(',').filter(|d| allowed(d)) {
      // Beyond-Perl (OXIDIZED_DESIGN #55): strip surrounding double-quotes
      // from each directory entry. pdflatex/kpathsea tolerate quoted paths
      // such as `\graphicspath{{"./figures"}}` — the quotes guard embedded
      // spaces and are removed before any filesystem lookup. Perl LaTeXML
      // keeps the literal quotes here (it strips them only in
      // `\lx@special@graphics`), so the quoted directory joins to
      // `<root>/"./figures"` and no `\includegraphics` ever resolves —
      // every one emits `expected:source`. This mirrors the existing quote
      // strip on the includegraphics FILENAME side (`image_candidates`,
      // `image.rs:53` `path.trim_matches('"')`). Witness: arXiv 2606.22880
      // (acmart, 9 figures, all lost under both Perl and Rust-before).
      let dir = dir.trim().trim_matches('"').trim();
      if !dir.is_empty() {
        // Perl: pathname_absolute(pathname_canonical($dir), $root) — absolute as this platform reads it (`C:/figs/` on
        // Windows, `~/figs/`), never by a leading `/`, which joined a drive-letter entry under the root.
        let path = if pathname::is_absolute(dir) {
          pathname::canonical(dir)
        } else if root.is_empty() {
          dir.to_string()
        } else {
          s!("{}/{}", root, dir)
        };
        // Perl: PushValue(GRAPHICSPATHS => $path)
        let _ = push_value("GRAPHICSPATHS",
          Stored::String(pin(&path)));
        collected.push(path);
      }
    }
    Ok(stored_map!("paths" => collected.join("\x1e")))
  });

  // Perl: DefMacro('\includegraphics OptionalMatch:* [][] Semiverbatim',
  //   '\@includegraphics#1[#2][#3]{#4}');
  // `\protected` (graphics.sty:119): an `\edef` keeps it, and expl3's text functions step over it.
  DefMacro!(
    "\\includegraphics OptionalMatch:* [][] Semiverbatim",
    "\\@includegraphics#1[#2][#3]{#4}",
    protected => true
  );

  DefConstructor!("\\@includegraphics OptionalMatch:* [][] Semiverbatim",
    "<ltx:graphics graphic='#graphic' candidates='#candidates' options='#options'/>",
    enter_horizontal => true,
    properties => sub[args] {
      let path = args[3].as_ref().map(|a| a.to_attribute()).unwrap_or_default();
      let path = path.trim().to_string();
      let candidates = util::image::image_candidates(&path);
      // Perl graphicS_options (graphics.sty.ltxml:266-273). The corners `[llx,lly][urx,ury]`, or `[urx,ury]` from 0,0,
      // are the bounding box (graphics.sty `\Gin@iii`), which the star clips to; Perl writes them as a `viewport`.
      let given = |at: usize| args[at].as_ref().map(|a| a.to_string().replace(',', " "));
      let corner = |at: usize| given(at).filter(|corner| !corner.trim().is_empty());
      let star = args[0].as_ref().is_some_and(|star| !star.to_string().is_empty());
      let options = match (star, corner(1), corner(2)) {
        (true, Some(low), Some(high)) => format!("bb={low} {high}, clip"),
        (true, Some(high), None) => format!("bb=0 0 {high}, clip"),
        _ => String::new(),
      };
      Ok(stored_map!("graphic" => path, "candidates" => candidates, "options" => options))
    },
    // Perl `sizer => \&image_graphicx_sizer` (graphics.sty.ltxml:295): without it the box is the file name's text
    // (0808.0693, 1503.05333, cond-mat0306438, math0112263, math/0411343). Corners without a star give no size, as in Perl:
    // the whole picture is drawn, and a box of the corners' size would misplace it (1103.3534, hep-ph9908511).
    after_digest => sub[whatsit] {
      util::image::image_graphicx_sizer(whatsit);
      psfrag_sty::psfrag_graphic(whatsit);
    },
    alias => "\\includegraphics");

  // graphics.sty:189 `\Ginclude@graphics#1` is the driver-level include that
  // `\includegraphics` reaches after its keyval pass (graphicx.sty:87 only
  // re-points it for `type=`). Classes call it directly — pagelayout.cls:1494
  // `\Ginclude@graphics#6` inside `\pal@putgraphic`'s crop probe. Perl's
  // graphics.sty.ltxml has no internal either (SHARED, pdflatex clean); route it
  // to the constructor `\includegraphics` itself expands to. Witness:
  // pagelayout/example-grid (1→0), example-graphic, quickstart.
  // Guard: `perfect_kernel_batch56::ginclude_graphics_internal_routes_to_the_constructor`.
  DefMacro!("\\Ginclude@graphics{}", "\\@includegraphics{#1}");

  // graphics.sty:116-117 `\DeclareGraphicsExtensions#1{\edef\Gin@extensions{\zap@space#1 \@empty}}`: a macro that records
  // the list and typesets nothing. As a constructor its argument was digested, so `.pdf_tex` erred (1810.02483; Perl's
  // constructor the same, graphics.sty.ltxml:306, KNOWN_PERL_ERRORS #966). Guard:
  // `perfect_kernel_batch73a::declare_graphics_extensions_is_not_typeset`.
  DefMacro!(
    "\\DeclareGraphicsExtensions{}",
    r"\edef\Gin@extensions{\zap@space#1 \@empty}"
  );
  // graphics.sty:150-154 `\DeclareGraphicsRule{<ext>}{<type>}{<read-file>}{<command>}` records the rule as
  // `\Gin@rule@<ext>#1` → `{<type>}{<read-file>}{<command>, or #1 the file when empty}` and typesets nothing: a
  // macro, so its arguments are not digested — figlatex.sty:120's `\DeclareGraphicsRule{.pdftex_t}{rawtex}{.pdftex}{}`
  // typeset `.pdftex_t`, a math error (1605.08743; Perl's constructor the same, graphics.sty.ltxml:307,
  // KNOWN_PERL_ERRORS #858). The rule is kept, as graphicx's `\includegraphics` reads it (`\lx@Gin@include`: a TeX
  // source given as a graphic, gincltex.sty:43's `.tex`, is read as TeX). One divergence: `<command>` is kept
  // `\unexpanded`, where graphics.sty's `\edef` would expand a converter's macros (`\OutputFile`) that only the
  // driver defines — no converter runs here (OXIDIZED_DESIGN_DIVERGENCES #701).
  RawTeX!(
    r"\def\DeclareGraphicsRule#1#2#3#4{\edef\@tempa{\string *}\def\@tempb{#3}\expandafter\edef\csname Gin@rule@#1\endcsname##1{{#2}{\ifx\@tempa\@tempb\noexpand\Gin@ext\else#3\fi}{\ifx\indent#4\indent##1\else\unexpanded{#4}\fi}}}"
  );
  // graphics.sty:109-112 the bounding box a graphic's reader (`\Gread@<type>`) sets, and :141-148 `\Gin@defaultbp`,
  // which it sets them with (gincltex.sty:85-86 `\Gin@defaultbp\Gin@urx{\wd\gincltex@box}`).
  RawTeX!(r"\def\Gin@llx{0}\let\Gin@lly\Gin@llx\let\Gin@urx\Gin@llx\let\Gin@ury\Gin@llx");
  RawTeX!(
    r"\def\Gin@defaultbp#1#2{\afterassignment\Gin@def@bp\dimen@#2bp\relax{#1}{#2}}\def\Gin@def@bp#1\relax#2#3{\if!#1!\def#2{#3}\else\dimen@.99626\dimen@\edef#2{\strip@pt\dimen@}\fi}"
  );

  // == Gin internal macros (Perl: RawTeX block, lines 311-324) ==

  // \Gin@extensions — the extensions a name without one is tried with, in turn (graphics.sty:206-224), as pdftex.def
  // sets it (pdftex.def:597-600), the order of `GRAPHICS_EXTENSIONS` (util/image.rs), which reads the list to order an
  // image's candidates. It is pdftex.def's list under any driver option, where TeX's is the named driver's:
  // `[dvips]` loads dvips.def, whose list is `.eps,.ps,.eps.gz,.ps.gz,.eps.Z,.mps` (dvips.def:202; pdflatex with
  // `\usepackage[dvips]{graphicx}` takes `q.eps` beside `q.png`, review rev79a2 finding 3), though `\Gin@driver`
  // below names that file (`graphics_driver`) — an open row (SYNC_STATUS "`\Gin@extensions` is seeded with
  // pdftex.def's list"). `.eps` joins it at `\begin{document}`, or
  // when epstopdf loads (`\lx@graphics@eps@last`). So grfext's `\AppendGraphicsExtensions{.gif}` (1711.06128) puts
  // `.gif` after the driver's, its `\Prepend…` before, as in TeX; started `\@empty`, an appended `.eps` alone was the
  // list and ranked first (review rev79a finding 3). `\@for` loops in third-party packages iterate over it
  // (2103.04594: defined, no "undefined" cascade).
  DefMacro!(
    "\\Gin@extensions",
    ".pdf,.png,.jpg,.mps,.jpeg,.jbig2,.jb2,.PDF,.PNG,.JPG,.JPEG,.JBIG2,.JB2"
  );
  // epstopdf-base.sty:498-505 `\AppendGraphicsExtensions{.eps}` (grfext.sty:153-158, :187-193: every `.eps` removed,
  // one appended), when epstopdf-base loads and grfext is loaded: `.eps` goes last, after what the document declared
  // before — `\DeclareGraphicsExtensions{.pdf,.eps,.png}\usepackage{epstopdf}` tries `.png` first.
  DefPrimitive!("\\lx@graphics@eps@last", {
    let list = match lookup_meaning(&T_CS!("\\Gin@extensions")) {
      Some(Stored::Expandable(defn)) => match defn.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => body.to_string(),
        _ => String::new(),
      },
      _ => String::new(),
    };
    let mut kept: Vec<&str> = list
      .split(',')
      .map(str::trim)
      .filter(|ext| !ext.is_empty() && *ext != ".eps")
      .collect();
    kept.push(".eps");
    DefMacro!(
      T_CS!("\\Gin@extensions"),
      None,
      Tokens!(Explode!(kept.join(",")))
    );
  });
  Let!("\\Gin@decode", "\\@empty");
  DefMacro!("\\Gin@exclamation", "!");
  Let!("\\Gin@page", "\\@empty");
  DefMacro!("\\Gin@pagebox", "cropbox");
  // Real graphics.sty boolean state, ported as the actual \newif lines so
  // the \Gin@<name>true/false setters exist — raw packages drive them
  // directly and through graphicx's \Gin@boolkey dispatcher (sweep-11
  // clusters: `\Gin@boolkey` 34 docs incl. hvfloat.sty L411
  // `\Gin@boolkey{true}{iso}`; `\Gin@draftfalse` 9 docs, e.g. bohr,
  // pagelayout). Sources: graphics.sty L55 (draft), L63 (setpagesize,
  // default true), L253 (Gread@, default true), L307 (interpolate),
  // L319 (bbox), L579 (iso). Guard:
  // cluster_package_guards::graphicx_internals.
  RawTeX!(r"\newif\ifGin@draft");
  RawTeX!(r"\newif\ifGin@setpagesize\Gin@setpagesizetrue");
  RawTeX!(r"\newif\ifGread@\Gread@true");
  RawTeX!(r"\newif\ifGin@interpolate");
  RawTeX!(r"\newif\ifGin@bbox");
  RawTeX!(r"\newif\ifGin@iso");
  Let!("\\Gin@log", "\\wlog");
  Let!("\\Gin@req@sizes", "\\relax");
  DefMacro!("\\Gin@scalex", "1");
  Let!("\\Gin@scaley", "\\Gin@exclamation");
  // graphics.sty:113-114 lets these to `\leftmarginv` and `\leftmarginvi`, 10pt outside an include in article; plain TeX
  // lacks both (`\input epsfig.sty`), so they are registers of 0 here
  DefRegister!("\\Gin@nat@width" => Dimension::new(0));
  DefRegister!("\\Gin@nat@height" => Dimension::new(0));
  Let!("\\Gin@req@height", "\\Gin@nat@height");
  Let!("\\Gin@req@width", "\\Gin@nat@width");
  Let!("\\Gin@viewport@code", "\\relax");

  // graphics.sty L115 (\newif form, so \Gin@cliptrue/false exist too;
  // was DefConditional per Perl, which lacks the setters raw code calls).
  RawTeX!(r"\newif\ifGin@clip");
  // Beyond Perl (`DefMacro('\Gin@i [][]{}', '')`, graphics.sty.ltxml:327): `\Gin@i` is the body of
  // `\includegraphics` (graphics.sty:119-124), its `[llx,lly][urx,ury]{file}`; graphicx redefines it with the keyval
  // form (graphicx_sty.rs), which adjustbox's `\adjustimage` and `\adjincludegraphics` call (adjustbox.sty:275-280
  // `\adjustbox{#1}{\Gin@clipfalse\Gin@i{#2}}`): read as nothing, their image was lost (2410.09019, 2405.10928,
  // 2404.05726, 2306.17837, 2410.02073; OXIDIZED_DESIGN_DIVERGENCES #475).
  DefMacro!("\\Gin@i [][]{}", "\\@includegraphics[#1][#2]{#3}");

  // Perl: DefPrimitive('\Gscale@div DefToken Dimension Dimension', sub {
  //   my $n = $num->valueOf; my $d = $denom->valueOf;
  //   DefMacro($cs, Tokens(Explode(($n == 0 ? 1 : $n / $d)))); });
  // \Gscale@div{\cs}{\dima}{\dimb} : \cs = \dima / \dimb.
  // Port matches the multido_sty \multido@step@d pattern (DefToken {Dimension}
  // arg + runtime DefMacro! install). Perl tests the dividend, not the divisor, for 0.
  DefPrimitive!("\\Gscale@div DefToken {Dimension} {Dimension}",
    sub[(cs, num, denom)] {
    let ratio = length_ratio(num.value_of() as f64, denom.value_of() as f64);
    DefMacro!(cs, None, Tokens!(Explode!(format!("{ratio}"))));
  });

  // graphics.sty:66-107: the driver file the options or graphics.cfg chose (`graphics_driver`), which packages read to
  // choose their own drivers: trimclip's `tc-\Gin@driver` (trimclip.sty:24, :252-258), eso-pic, crop, pgfplots,
  // epstopdf-base. Left empty (latex_constructs_rust_only.rs), trimclip fell back to tc-pgf.def and read pgf where
  // pdflatex reads tc-pdftex.def and no pgf (2202.10115, 2507.09618, 2306.09847); epstopdf-base warned "Drivers other
  // than `pdftex' and `luatex' are not supported". The driver file itself is not read: its drawing is the binding's.
  // A token body, as `\def\Gin@driver{pdftex.def}`: packages compare it with `\ifx` (epstopdf-base.sty:193-196).
  def_macro(
    T_CS!("\\Gin@driver"),
    None,
    mouth::tokenize(TeXString::assembled(graphics_driver().to_string())),
    None,
  )?;
  // Perl: \set@color defined elsewhere but referenced by graphics
  // Provide a no-op fallback if not already defined
  def_macro_noop("\\set@color")?;

  // The pdftex driver's begin-document load (pdftex.def:681-701; luatex.def:681-700 alike): unless
  // `\DoNotLoadEpstopdf` is defined, with `\includegraphics` defined and neither pst-pdf nor pdftricks loaded, it
  // requires epstopdf-base. Its conversion rules mean nothing here, but one branch does: when `\@curroptions` (what
  // the last package's options processing left) is not empty, it requires pdftexcmds (epstopdf-base.sty:151-182),
  // and that iftex, which defines `\ifpdf` afresh when it loads first. A paper's earlier `\let\ifpdf\relax` is then
  // undone in TeX; kept, JINST's `\label` (JINST.cls:328-334, `\ifpdf…\fi` inside its own conditional) left a stray
  // `\fi` that ended the caption's argument scan in a Fatal (1310.6454). Before it, pdftex.def:695 adds `.eps` to
  // `\Gin@extensions`, and epstopdf-base, loaded now, moves it last when grfext is loaded — which that branch loads,
  // :178-181 — (`\lx@graphics@eps@last`): a document's `\PrependGraphicsExtensions{.eps}` in the preamble, with
  // epstopdf not loaded, is undone, as pdflatex prints the png beside the eps.
  DefMacro!("\\lx@graphics@if@epstopdf@driver", sub[_args] {
    Ok(Tokens!(if graphics_driver_loads_epstopdf() {
      T_CS!("\\@firstoftwo")
    } else {
      T_CS!("\\@secondoftwo")
    }))
  });
  // Loaded as a package loads it: the driver's load is no `\RequirePackage` of the document's, and leaves no
  // `<?latexml package?>` for one.
  DefPrimitive!("\\lx@graphics@require@pdftexcmds", {
    RequirePackage!("pdftexcmds");
  });
  // pdftex.def's guards as it writes them: the `\csname` tests leave both names undefined (`\begingroup` …
  // `\endgroup`), and with no `\AtEndOfPackage` — graphics read by plain TeX through miniltx, whose `\AtBeginDocument`
  // runs its argument at once (miniltx.tex:477) — there is no load at all. Unguarded, that `\@ifpackageloaded` was an
  // undefined LaTeX command in a plain document (1710.04722, 1802.06281: miniltx + graphicx + pictex).
  RawTeX!(
    r"\begingroup\expandafter\expandafter\expandafter\endgroup
    \expandafter\ifx\csname DoNotLoadEpstopdf\endcsname\relax
      \begingroup\expandafter\expandafter\expandafter\endgroup
      \expandafter\ifx\csname AtEndOfPackage\endcsname\relax
      \else
        \AtEndOfPackage{\AtBeginDocument{\ifx\includegraphics\@undefined\else\lx@graphics@if@epstopdf@driver{%
          \@ifpackageloaded{pst-pdf}{}{\@ifpackageloaded{pdftricks}{}{%
            \edef\Gin@extensions{\Gin@extensions,.eps}%
            \@ifpackageloaded{epstopdf}{}{\@ifpackageloaded{epstopdf-base}{}{%
              \ifx\@curroptions\@empty
                \ifx\AppendGraphicsExtensions\@undefined\else\lx@graphics@eps@last\fi
              \else\lx@graphics@require@pdftexcmds\lx@graphics@eps@last\fi}}}}}{}\fi}}%
      \fi
    \fi"
  );
});

/// graphics.sty's driver options in declaration order (graphics.sty:67-88), with the driver file each names
/// (`xdvi` and `oztex` are `dvips`, `dviwindo` is `dvipsone`, `dvipdfm` is `dvipdfmx`).
const GRAPHICS_DRIVER_OPTIONS: [(&str, &str); 22] = [
  ("dvips", "dvips.def"),
  ("xdvi", "dvips.def"),
  ("dvipdf", "dvipdf.def"),
  ("dvipdfm", "dvipdfmx.def"),
  ("dvipdfmx", "dvipdfmx.def"),
  ("xetex", "xetex.def"),
  ("pdftex", "pdftex.def"),
  ("luatex", "luatex.def"),
  ("dvisvgm", "dvisvgm.def"),
  ("dvipsone", "dvipsone.def"),
  ("dviwindo", "dvipsone.def"),
  ("emtex", "emtex.def"),
  ("dviwin", "dviwin.def"),
  ("oztex", "dvips.def"),
  ("textures", "textures.def"),
  ("pctexps", "pctexps.def"),
  ("pctexwin", "pctexwin.def"),
  ("pctexhp", "pctexhp.def"),
  ("pctex32", "pctex32.def"),
  ("truetex", "truetex.def"),
  ("tcidvi", "tcidvi.def"),
  ("vtex", "vtex.def"),
];

/// graphics.sty's driver file (`\Gin@driver`): `\ProcessOptions` runs the declared driver options that the package
/// or the class was given in declaration order, so the last one listed wins; graphicx passes its own options on
/// (graphicx.sty:29). With none, graphics.cfg picks xetex.def under XeTeX, pdftex.def for PDF output (`\pdfoutput` >
/// 0, as K6 sets it), else dvips.def (graphics.cfg:24-68).
fn graphics_driver() -> &'static str {
  let mut given: Vec<String> = Vec::new();
  for key in ["opt@graphics.sty", "opt@graphicx.sty", "class_options"] {
    for item in lookup_vecdeque(key).unwrap_or_default() {
      match item {
        Stored::String(s) => given.push(with(s, |s| s.trim().to_string())),
        Stored::Strings(ss) => given.extend(ss.iter().map(|s| with(*s, |s| s.trim().to_string()))),
        _ => {},
      }
    }
  }
  match GRAPHICS_DRIVER_OPTIONS
    .iter()
    .rev()
    .find(|(name, _)| given.iter().any(|g| g == name))
  {
    Some((_, driver)) => driver,
    None if lookup_bool("XETEX_PROFILE") => "xetex.def",
    None => {
      if lookup_register("\\pdfoutput", Vec::new())
        .ok()
        .flatten()
        .is_some_and(|value| Number::from(&value).value_of() > 0)
      {
        "pdftex.def"
      } else {
        "dvips.def"
      }
    },
  }
}

/// Does graphics.sty's driver load epstopdf-base at `\begin{document}`? Only pdftex.def and luatex.def do.
fn graphics_driver_loads_epstopdf() -> bool {
  matches!(graphics_driver(), "pdftex.def" | "luatex.def")
}
