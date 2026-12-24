use latexml_core::common::color::{
  BLACK, Color, WHITE, color_from_model_spec, from_model_components,
};

use crate::{
  package::{
    color_sty::{
      is_declared_color, lookup_color_obj, report_unconverted_model, report_unrecognized_model,
      trim_color_spec,
    },
    colortbl_sty,
  },
  prelude::*,
};

/// Perl: sub delta { my ($v, $n) = @_; ($v <= ($n+1)/2 ? $v/($n+1) : ($v+1)/($n+1)) }
fn delta(v: f64, n: f64) -> f64 {
  if v <= (n + 1.0) / 2.0 {
    v / (n + 1.0)
  } else {
    (v + 1.0) / (n + 1.0)
  }
}

/// Perl: sub fixedpt { int($value*10000+0.5)/10000 }
fn fixedpt(value: f64) -> f64 { (value * 10000.0 + 0.5).floor() / 10000.0 }

/// Perl: sub rangeReduction — perverse rotation of value back into [0..1]
fn range_reduction(value: f64) -> f64 {
  if value > 1.0 {
    if value > 1.00001 {
      value - (value as i64) as f64
    } else {
      1.0
    }
  } else if value < 0.0 {
    if value < -0.0001 {
      value - (value as i64) as f64 + 1.0
    } else {
      0.0
    }
  } else {
    value
  }
}

/// Convert from extended model to core model.
/// Perl: RGB→rgb, HTML→rgb, Hsb→hsb, HSB→hsb, Gray→gray
pub(crate) fn convert_extended_to_core(model: &str, spec: &str) -> Color {
  // NOTE: lowercase core models (rgb/cmy/cmyk/hsb/gray) use 0..1 components, while
  // uppercase extended models (RGB, HTML, HSB, Gray, ...) use 0..255 / 0..240 etc.
  // Match CASE-SENSITIVELY: do NOT lowercase `model` before dispatching.
  match model {
    "rgb" | "cmy" | "cmyk" | "hsb" | "gray" => color_from_model_spec(model, spec),
    _ => convert_ext_model(model, spec),
  }
}

fn convert_ext_model(model: &str, spec: &str) -> Color {
  let comps: Vec<f64> = spec
    .split(|c: char| c == ',' || c.is_whitespace())
    .filter(|s| !s.is_empty())
    .filter_map(|s| s.trim().parse::<f64>().ok())
    .collect();
  match model {
    "RGB" => {
      let l = 255.0; // default \rangeRGB
      Color::Rgb(
        delta(comps.first().copied().unwrap_or(0.0), l),
        delta(comps.get(1).copied().unwrap_or(0.0), l),
        delta(comps.get(2).copied().unwrap_or(0.0), l),
      )
    },
    "HTML" => {
      // RRGGBB hex string
      let hex = spec.trim();
      if hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
        Color::Rgb(
          delta(r as f64, 255.0),
          delta(g as f64, 255.0),
          delta(b as f64, 255.0),
        )
      } else {
        BLACK
      }
    },
    "Hsb" => {
      let h_range = 360.0; // default \rangeHsb
      Color::Hsb(
        comps.first().copied().unwrap_or(0.0) / h_range,
        comps.get(1).copied().unwrap_or(0.0),
        comps.get(2).copied().unwrap_or(0.0),
      )
    },
    "HSB" => {
      let m = 240.0;
      Color::Hsb(
        delta(comps.first().copied().unwrap_or(0.0), m),
        delta(comps.get(1).copied().unwrap_or(0.0), m),
        delta(comps.get(2).copied().unwrap_or(0.0), m),
      )
    },
    // xcolor.sty.ltxml:131-142: `\rangetHsb`'s tuned hue to hsb's.
    "tHsb" => {
      let h_range = 360.0; // default \rangeHsb
      Color::Hsb(
        thsb_to_hsb(comps.first().copied().unwrap_or(0.0), h_range) / h_range,
        comps.get(1).copied().unwrap_or(0.0),
        comps.get(2).copied().unwrap_or(0.0),
      )
    },
    "Gray" => {
      let n = 15.0;
      Color::Gray(delta(comps.first().copied().unwrap_or(0.0), n))
    },
    "wave" => {
      let lambda = comps.first().copied().unwrap_or(500.0);
      let h = if lambda < 440.0 {
        4.0 + ((lambda - 440.0) / (-60.0)).clamp(0.0, 1.0)
      } else if lambda < 490.0 {
        4.0 - ((lambda - 440.0) / 50.0).clamp(0.0, 1.0)
      } else if lambda < 510.0 {
        2.0 + ((lambda - 510.0) / (-20.0)).clamp(0.0, 1.0)
      } else if lambda < 580.0 {
        2.0 - ((lambda - 510.0) / 70.0).clamp(0.0, 1.0)
      } else if lambda < 645.0 {
        ((lambda - 645.0) / (-65.0)).clamp(0.0, 1.0)
      } else {
        0.0
      };
      let bb = if lambda < 420.0 {
        (0.3 + 0.7 * (lambda - 380.0) / 40.0).clamp(0.0, 1.0)
      } else if lambda < 700.0 {
        1.0
      } else {
        (0.3 + 0.7 * (lambda - 780.0) / (-80.0)).clamp(0.0, 1.0)
      };
      Color::Hsb(h / 6.0, 1.0, bb).to_rgb()
    },
    _ => {
      // A model neither core nor one of xcolor.sty.ltxml's `DefColorModel`s (:85-168: RGB HTML Hsb HSB tHsb Gray wave) is
      // Perl's Color.pm:61 Error, unless raw code defined it, as xcolor.sty:565 tests a model
      // (`\@ifundefined{XC@mod@<model>}`): colorspace.sty's `\spc@mix@*` set `\XC@mod@<name>` for its
      // `\definecolorspace` models and :59 `\XC@mod@&spot` (the colorspace manual; Perl errs, KNOWN_PERL_ERRORS #958).
      // That one is known, and its colour is lost: a counted Warning, the recovery black. xcolor.sty's own `natural`,
      // `ignore` and `ps` (:140, :564, :1131) are its internals, on which pdflatex errs too: they stay the Error.
      if !matches!(model, "natural" | "ignore" | "ps")
        && is_defined_token(&T_CS!(s!("\\XC@mod@{model}")))
      {
        report_unconverted_model(model);
      } else {
        report_unrecognized_model(model);
      }
      color_from_model_spec(model, spec)
    },
  }
}

/// Perl: LookupXColor — lookup name with complement support via '-' prefix
fn lookup_xcolor(name: &str) -> Color {
  if name.is_empty() {
    return WHITE;
  }
  if name == "." {
    // Current color
    return match lookup_value("color_.") {
      Some(Stored::String(sym)) => with(sym, Color::from_stored).unwrap_or(BLACK),
      _ => BLACK,
    };
  }
  // Handle complement prefix
  let stripped = name.trim_start_matches('-');
  let dash_count = name.len() - stripped.len();
  let color = lookup_color_obj(stripped);
  if dash_count % 2 == 1 {
    color.complement()
  } else {
    color
  }
}

/// Perl: DecodeColor — decode color expressions
/// Handles: names, mix expressions (!pct!color), complements, extended expressions (model:...)
fn decode_color(expression: &str) -> Color {
  let expression = expression.trim();
  if expression.is_empty() {
    return WHITE;
  }

  // Check for extended expression: core_model(,div)?:expr1,dec1;...
  if let Some(colon_pos) = expression.find(':') {
    let before_colon = &expression[..colon_pos];
    // Check if before colon is a core model (possibly with ,div)
    let (model_part, div_part) = if let Some(comma_pos) = before_colon.find(',') {
      (
        &before_colon[..comma_pos],
        before_colon[comma_pos + 1..].trim(),
      )
    } else {
      (before_colon, "")
    };
    let model_trimmed = model_part.trim();
    if matches!(model_trimmed, "rgb" | "cmy" | "cmyk" | "hsb" | "gray") {
      let exprs_str = &expression[colon_pos + 1..];
      return decode_extended_color(model_trimmed, div_part, exprs_str);
    }
  }

  // Standard color expression: prefix name mix_expr postfix
  // Handle functional expressions (>wheel, >twheel)
  let (base_expr, func_expr) = if let Some(gt_pos) = expression.find('>') {
    (&expression[..gt_pos], Some(&expression[gt_pos..]))
  } else {
    (expression, None)
  };

  // Parse the base: optional - prefix, name, optional !mix
  let (name_part, mix_part, postfix) = parse_standard_expr(base_expr);

  // Perl L328-331: lookup name (WITHOUT complement — complement applied after mix)
  // Count and strip dash prefixes for later complement application
  let stripped_name = name_part.trim_start_matches('-');
  let dash_count = name_part.len() - stripped_name.len();

  let mut color = if let Some(pf) = &postfix {
    if pf.starts_with("!![") {
      let n_str = pf.trim_start_matches("!![").trim_end_matches(']');
      let n: usize = n_str.parse().unwrap_or(0);
      index_color_series(stripped_name, n)
    } else {
      lookup_color_obj(stripped_name)
    }
  } else {
    lookup_color_obj(stripped_name)
  };

  // Apply mix expressions: !pct!name...
  if !mix_part.is_empty() {
    color = apply_mix_expr(color, &mix_part);
  }
  // Then the `\blendcolors` blend (xcolor.sty `\XC@blendcolors`: the blend is
  // a mix applied to the RESOLVED color). Perl (xcolor.sty.ltxml:337) string-
  // concatenated it onto the local mix — `black!75` + `!60!white` became
  // `black!75!60!white`, "mix with color 60" (iodhbwm via ydoc-desc.sty:125;
  // SHARED, pdflatex clean). Guard:
  // `perfect_kernel_batch56::xcolor_blend_applies_after_the_local_mix`.
  let blend = match lookup_value("color_blend") {
    Some(Stored::String(blend_sym)) => with(blend_sym, |b| b.to_string()),
    _ => String::new(),
  };
  if !blend.is_empty() {
    color = apply_mix_expr(color, &blend);
  }

  // Perl L343: complement applied AFTER mix, not before
  if dash_count % 2 == 1 {
    color = color.complement();
  }

  // Handle postfix stepping: !!+ or !!++
  if let Some(pf) = &postfix
    && pf.starts_with("!!")
    && pf.contains('+')
  {
    let plus_count = pf.chars().filter(|c| *c == '+').count();
    step_color_series(&name_part, plus_count);
  }

  // Apply function expressions (>wheel, >twheel)
  if let Some(func) = func_expr {
    color = apply_func_expr(color, func);
  }

  color
}

fn parse_standard_expr(expr: &str) -> (String, String, Option<String>) {
  // Split off postfix !!... if present
  let (main, postfix) = if let Some(pp) = expr.find("!!") {
    (&expr[..pp], Some(expr[pp..].to_string()))
  } else {
    (expr, None)
  };

  // Split name from mix expression at first !
  if let Some(bang_pos) = main.find('!') {
    let name = main[..bang_pos].to_string();
    let mix = main[bang_pos..].to_string();
    (name, mix, postfix)
  } else {
    (main.to_string(), String::new(), postfix)
  }
}

/// Apply mix expressions: !pct!name!pct!name...
fn apply_mix_expr(mut color: Color, mix_str: &str) -> Color {
  let mut remaining = mix_str;
  while remaining.starts_with('!') {
    remaining = &remaining[1..]; // skip leading !
    // Read percentage
    let (pct_str, rest) = split_at_bang(remaining);
    let pct_str_clean = pct_str.replace("--", "");
    let pct: f64 = if pct_str_clean.is_empty() || pct_str_clean == "." {
      if pct_str_clean.is_empty() { 100.0 } else { 0.0 }
    } else {
      pct_str_clean.parse().unwrap_or(100.0)
    };

    if rest.is_empty() {
      // No second color specified, mix with white. xcolor/pgf allow
      // pct > 100 (extrapolation past the base = darker than the base);
      // Color::mix clamps the resulting components to [0,1].
      color = color.mix(&WHITE, pct / 100.0);
      break;
    }
    // Skip the ! before the name
    let after_bang = if let Some(stripped) = rest.strip_prefix('!') {
      stripped
    } else {
      rest
    };
    // Read the name (up to next !)
    let (name, next_rest) = split_at_bang(after_bang);
    let other = if name.is_empty() {
      WHITE
    } else {
      lookup_xcolor(name)
    };
    color = color.mix(&other, pct / 100.0);
    remaining = next_rest;
  }
  color
}

fn split_at_bang(s: &str) -> (&str, &str) {
  if let Some(pos) = s.find('!') {
    (&s[..pos], &s[pos..])
  } else {
    (s, "")
  }
}

/// Decode extended color expression: model(,div)?:expr1,dec1;...
fn decode_extended_color(model: &str, div_str: &str, exprs_str: &str) -> Color {
  let mut color = BLACK.convert(model);
  let mut dectot: f64 = 0.0;
  let mut palette: Vec<(Color, f64)> = Vec::new();

  for part in exprs_str.split(';') {
    let part = part.trim();
    if part.is_empty() {
      continue;
    }
    // Split at last comma to get (expr, dec)
    if let Some(comma_pos) = part.rfind(',') {
      let expr_part = part[..comma_pos].trim();
      let dec_str = part[comma_pos + 1..].trim().replace("--", "");
      if dec_str.is_empty() || dec_str == "." {
        continue;
      }
      let dec: f64 = dec_str.parse().unwrap_or(0.0);
      if dec == 0.0 {
        continue;
      }
      dectot += dec;
      palette.push((decode_color(expr_part), dec));
    }
  }

  let div: f64 = if !div_str.is_empty() {
    div_str.trim().parse().unwrap_or(dectot)
  } else {
    dectot
  };

  if div == 0.0 {
    return color;
  }

  for (c, dec) in &palette {
    let converted = c.convert(model);
    color = color.add(&converted.scale(*dec / div));
  }
  color
}

/// Apply function expressions: >wheel,angle or >wheel,angle,full or >twheel,...
fn apply_func_expr(mut color: Color, func_str: &str) -> Color {
  let mut remaining = func_str;
  while remaining.starts_with('>') {
    remaining = &remaining[1..];
    let (func_part, rest) = if let Some(gt) = remaining.find('>') {
      (&remaining[..gt], &remaining[gt..])
    } else {
      (remaining, "")
    };
    let parts: Vec<&str> = func_part.split(',').collect();
    if parts.len() >= 2 {
      let func = parts[0].trim();
      let angle: f64 = parts[1].trim().parse().unwrap_or(0.0);
      let full: Option<f64> = parts.get(2).and_then(|s| s.trim().parse().ok());
      let is_twheel = func == "twheel";
      // Convert to hsb (internal [0,1] range)
      let hsb = color.to_hsb();
      let (h, s, b_val) = if let Color::Hsb(h, s, b) = hsb {
        (h, s, b)
      } else {
        (0.0, 0.0, 0.0)
      };
      let h_range = 360.0; // \rangeHsb default
      let circle = if let Some(f) = full { h_range / f } else { 1.0 };
      // Perl: Color($model, $h_scaled + $angle * $circle, $s, $b)
      // h is in [0,1] internally, scale to [0, h_range] for computation
      let h_scaled = h * h_range;
      let new_h_scaled = h_scaled + angle * circle;
      // Convert back to [0,1] — for Hsb, just divide by h_range
      // For tHsb, apply piecewise-linear mapping first
      let new_h = if is_twheel {
        thsb_to_hsb(new_h_scaled, h_range) / h_range
      } else {
        new_h_scaled / h_range
      };
      color = Color::Hsb(new_h, s, b_val);
    }
    remaining = rest;
  }
  color
}

/// Convert tHsb hue to hsb hue using piecewise-linear mapping.
/// Perl: \rangetHsb = '60,30;120,60;180,120;210,180;240,240'
/// Input: tHsb h in [0, h_range], output: hsb h in [0, h_range]
fn thsb_to_hsb(h: f64, h_range: f64) -> f64 {
  // Piecewise linear map: tHsb→hsb breakpoints (x→y)
  // Perl: "60,30;120,60;180,120;210,180;240,240" + ";360,360"
  let breakpoints: &[(f64, f64)] = &[
    (60.0, 30.0),
    (120.0, 60.0),
    (180.0, 120.0),
    (210.0, 180.0),
    (240.0, 240.0),
    (h_range, h_range),
  ];
  let (mut x0, mut y0) = (0.0, 0.0);
  for &(xn, yn) in breakpoints {
    if h <= xn {
      return y0 + (yn - y0) / (xn - x0) * (h - x0);
    }
    x0 = xn;
    y0 = yn;
  }
  h // fallback: identity for h > h_range
}

/// Step the color series
fn step_color_series(name: &str, n: usize) {
  let color_key = color_sty::color_key(name);
  let step_key = s!("color_series_{name}_step");
  if let (Some(Stored::String(c_sym)), Some(Stored::String(s_sym))) =
    (lookup_value(&color_key), lookup_value(&step_key))
  {
    let color = Color::from_stored(&to_string(c_sym)).unwrap_or(BLACK);
    let step = Color::from_stored(&to_string(s_sym)).unwrap_or(BLACK);
    let comps = color.components();
    let step_comps = step.components();
    let new_comps: Vec<f64> = comps
      .iter()
      .zip(step_comps.iter())
      .map(|(c, s)| range_reduction(c + n as f64 * s))
      .collect();
    let new_color = from_model_components(color.model(), &new_comps);
    def_color(name, &new_color, Some(Scope::Global)).ok();
  }
}

/// Index into color series (but don't step)
fn index_color_series(name: &str, p: usize) -> Color {
  let base_key = s!("color_series_{name}_base");
  let step_key = s!("color_series_{name}_step");
  match (lookup_value(&base_key), lookup_value(&step_key)) {
    (Some(Stored::String(b_sym)), Some(Stored::String(s_sym))) => {
      let base = Color::from_stored(&to_string(b_sym)).unwrap_or(BLACK);
      let step = Color::from_stored(&to_string(s_sym)).unwrap_or(BLACK);
      let comps = base.components();
      let step_comps = step.components();
      let new_comps: Vec<f64> = comps
        .iter()
        .zip(step_comps.iter())
        .map(|(c, s)| range_reduction(c + p as f64 * s))
        .collect();
      from_model_components(base.model(), &new_comps)
    },
    _ => BLACK,
  }
}

/// xcolor.sty:104-120 `\XC@edef`/`\XC@mdef`: a colour name, model or
/// expression is expanded with each of its separators (`! : - + ; " >`, and a
/// model list's `/`) that is currently active standing for itself. A table that makes `!` an active `\itshape`
/// (`\catcode`!=13 \def!{\itshape}`) otherwise expands `red!100!black` into
/// font switches (arXiv 2605.30133: 101 "Can't find color named", Fatal; Perl's
/// binding expands unprotected too, xcolor.sty.ltxml:561).
fn xc_expand<T: Into<Tokens>>(tokens: T) -> Result<Tokens> {
  let active: Vec<char> = ['!', ':', '-', '+', ';', '"', '>', '/']
    .into_iter()
    .filter(|&c| lookup_catcode(c) == Some(Catcode::ACTIVE))
    .collect();
  if active.is_empty() {
    return do_expand(tokens);
  }
  push_frame();
  for c in active {
    let_i(&T_ACTIVE!(c), &T_OTHER!(c.to_string().as_str()), None);
  }
  let expanded = do_expand(tokens);
  pop_frame()?;
  expanded
}

/// Perl xcolor.sty.ltxml L403-409: if the optional `[type]` argument
/// equals "ps", emit an Info and return false. `\colorlet`/`\definecolorset`
/// then skip the definition as Perl does; `\XC@definecolor`/`\providecolor`
/// instead register the model-white fallback real xcolor keeps
/// (xcolor.sty:531-533). Non-"ps" types (empty, "named", "ful", ...) all
/// pass through.
fn check_no_postscript(type_opt: Option<Tokens>, macro_name: &str) -> Result<bool> {
  if let Some(t) = type_opt {
    let s = xc_expand(t)?.to_string();
    if s == "ps" {
      Info!(
        "ignored",
        macro_name,
        s!("Ignoring definition of postscript color in {macro_name}")
      );
      return Ok(false);
    }
  }
  Ok(true)
}

/// xcolor.sty:535-537 — when a non-`natural` target model is selected
/// (`\ifconvertcolorsD`), a color being DEFINED is converted to
/// `\XC@tgt@mod{<its model>}` before it is stored. `\XC@tgt@mod` is the
/// identity for `natural` and a constant otherwise (xcolor.sty:141/145), so
/// expanding it on the color's own model yields the model to store. See the
/// `\selectcolormodel` definition for the pgf witness.
fn convert_to_target_model(color: Color) -> Result<Color> {
  if if_condition(&T_CS!("\\ifconvertcolorsD"))? != Some(true) {
    return Ok(color);
  }
  let target = do_expand(mouth::tokenize_internal(TeXString::assembled(s!(
    "\\XC@tgt@mod{{{}}}",
    color.model()
  ))))?
  .to_string();
  Ok(color.convert(target.trim()))
}

/// The colour a colour command sets. xcolor.sty:790-808 `\@declaredcolor`: `\color{pearDark!20}` is the colour defined
/// under that whole name, if one is and no blend is on, before any mixing (2409.15259; Perl always mixes). A colour
/// being defined (`\colorlet{a}{red!20}`, `\XC@split`) is always the mix: `parse_xcolor_expression`.
pub(crate) fn parse_xcolor(models: Option<&str>, specs: &str, tomodel: Option<&str>) -> Color {
  if specs.contains('!')
    && tomodel.is_none()
    && models.is_none_or(|models| models.trim().is_empty())
    && is_declared_color(specs)
    && !lookup_value("color_blend").is_some_and(|blend| !blend.to_string().is_empty())
  {
    return lookup_color_obj(specs);
  }
  parse_xcolor_expression(models, specs, tomodel)
}

/// Perl: ParseXColor($models, $specs, $tomodel)
fn parse_xcolor_expression(models: Option<&str>, specs: &str, tomodel: Option<&str>) -> Color {
  // Perl ParseXColor (xcolor.sty.ltxml L218-241) has NO entry trim at all;
  // keep only whitespace normalization here.
  let specs = specs.trim();
  let color = if let Some(models_str) = models {
    let models_str = models_str.trim();
    if models_str.is_empty() {
      decode_color(specs)
    } else {
      // Check for tomodel prefix: "tomodel:model/model/..."
      let (effective_tomodel, models_str) = if let Some(colon_pos) = models_str.find(':') {
        let tm = &models_str[..colon_pos];
        (Some(tm.to_string()), &models_str[colon_pos + 1..])
      } else {
        (tomodel.map(|s| s.to_string()), models_str)
      };
      // Split by /
      let model_list: Vec<&str> = models_str.split('/').collect();
      let spec_list: Vec<&str> = specs.split('/').collect();
      if model_list.len() != spec_list.len() {
        // Perl xcolor.sty.ltxml L228-231:
        // `Error('unexpected', $specs, ..., "Length of color model_list must
        //  be same as spec_list.", "models is '$models'; specs is '$specs'");
        // return Black();`
        let _ = (|| -> Result<()> {
          Error!(
            "unexpected",
            specs,
            format!(
              "Length of color model_list must be same as spec_list (models is '{models_str}'; specs is '{specs}')"
            )
          );
          Ok(())
        })();
        return BLACK;
      }
      // Choose first model (target model matching is TODO)
      let model = model_list[0].trim();
      // Perl L240-242: balanced-pair trim only (see trim_color_spec).
      let spec = trim_color_spec(spec_list[0]);
      let mut c = if model == "named" {
        lookup_color_obj(spec)
      } else {
        convert_extended_to_core(model, spec)
      };
      if let Some(tm) = effective_tomodel {
        c = c.convert(&tm);
      }
      c
    }
  } else {
    decode_color(specs)
  };
  if let Some(tm) = tomodel {
    color.convert(tm)
  } else {
    color
  }
}

#[rustfmt::skip]
LoadDefinitions!({
  // Conditionals — Perl uses undef (newif-style), creating \...true/\...false macros
  DefConditional!("\\ifglobalcolors");
  DefConditional!("\\ifdefinecolors");
  DefConditional!("\\ifconvertcolorsD");
  DefConditional!("\\ifconvertcolorsU");
  DefConditional!("\\ifblendcolors");
  DefConditional!("\\ifmaskcolors");
  DefConditional!("\\ifxglobal@");
  RawTeX!("\\globalcolorsfalse\\definecolorstrue");
  // Announce package version for \@ifpackagelater checks (e.g. pstricks.sty:156)
  RawTeX!(r"\ProvidesPackage{xcolor}[2024/09/29 v3.02 LaTeX color extensions (UK)]");
  // xcolor.sty:168 `\let\XC@@names\relax` (and `\XC@names`): the name-list
  // hook that `xcolor-patches-tmp-ltx.sty:83` (raw-loaded by pdfmanagement's
  // `package/xcolor/after` first-aid hook) calls last. Witness doc-use-newpax.
  RawTeX!("\\let\\XC@names\\relax\\let\\XC@@names\\relax");
  // xcolor.sty:603 — the stored-colour selector `\XC@typ@` below tests
  // against and expands (iodhbwm, newpax; Perl's binding omits it too).
  RawTeX!("\\def\\xcolor@#1#2#3#4{#2}");

  // Real xcolor is a STANDALONE color package: for
  // `\documentclass[dvipsnames]{article}` + `\usepackage{xcolor}`, pdflatex
  // reads only `xcolor.sty` + `dvipsnam.def` (color.sty is never loaded), so
  // xcolor's own dvipsnames handling defines the 68 dvips names in xcolor's DB.
  // Our binding instead layers xcolor ON TOP of `color`. A GLOBAL `dvipsnames`
  // class option is therefore seen by `color` FIRST (during the RequirePackage
  // below): color's eager `\ds@dvipsnames` pulls `dvipsnam.def` into color's DB
  // (usenames-inactive → plain names not exposed) and the `input_definitions`
  // load-dedup then makes xcolor's own (authoritative) `\ds@dvipsnames` load a
  // no-op, leaving xcolor's DB without the dvips names → `\textcolor{OliveGreen}`
  // fails. Flag xcolor as the driver so color DEFERS its eager dvips-name load;
  // xcolor's `\ds@dvipsnames` (declared below, run at ProcessOptions) then
  // performs the single DB-correct load — matching pdflatex's one-load outcome.
  // Reset immediately after so a later standalone `\usepackage[dvips]{color}`
  // still loads. Witness: 2405.04517 (`\documentclass[dvipsnames]{article}`,
  // 912 × `unexpected:OliveGreen` → 0; ar5iv #503/#495/#474).
  assign_value("xcolor_driving", true, Some(Scope::Global));
  // Nor may color's options processing leave `\@curroptions` where pdflatex, loading no color.sty, has the previous
  // package's (xcolor's own keeps it, `ProcessKeyOptions!` below).
  let curroptions = lookup_meaning(&T_CS!("\\@curroptions"));
  RequirePackage!("color");
  if let Some(meaning) = curroptions {
    assign_meaning(&T_CS!("\\@curroptions"), meaning, None);
  }
  assign_value("xcolor_driving", false, Some(Scope::Global));

  // xcolor.sty L1035: \def\@ifundefinedcolor#1{\@ifundefined{\@backslashchar color@#1}}
  // Used by menukeys and other downstream packages to test if a color
  // name is already defined. We don't materialize color@<name> CSes;
  // always take the "undefined" branch (allows downstream packages to
  // (re)define their own color themes without "already defined" errors).
  // Witnesses 2405.19976, 2406.12553.
  DefMacro!("\\@ifundefinedcolor{}", "\\@firstoftwo");

  // xcolor.sty:819 `\InputIfFileExists{mathcolor.ltx}` — pulls in
  // `\mathcolor[<model>]{<color>}{<expr>}`, a math-mode color wrap
  // (witness 2402.00349: Error:undefined without it). mathcolor.ltx:20-29
  // pushes the current color (`\g__mathcolor_seq`), sets the new one,
  // typesets #3 with NO group around it, and restores the color it found
  // (`\seq_gpop:NN … \current@color` + `\reset@color`), so a `\left` in #3
  // pairs with a `\right` in another call (nlo-shower.sty:802
  // `\mathcolor{red}{\left[}…\mathcolor{red}{\right]}`, 2605.11792: a group
  // here made it "Attempt to close boxing group"). The scripts that follow
  // take the surrounding color, as `\__mathcolor_handle_scripts:Nw` sets the
  // pushed one on them (mathcolor.ltx:71-72). The restore is by TeX group,
  // LaTeX's by the driver's color stack: a `\left` in one call and its
  // `\right` outside one leave the text after `\right` in the new color.
  DefMacro!(
    "\\mathcolor[]{}{}",
    "\\lx@mathcolor@push\\color[#1]{#2}#3\\lx@mathcolor@pop"
  );
  DefPrimitive!("\\lx@mathcolor@push", {
    let current = lookup_font()
      .and_then(|font| font.get_color().map(Color::to_stored))
      .unwrap_or_default();
    push_value("lx@mathcolor@stack", Stored::String(pin(current)))?;
  });
  DefPrimitive!("\\lx@mathcolor@pop", {
    let saved = match pop_value("lx@mathcolor@stack")? {
      Some(Stored::String(sym)) => with(sym, Color::from_stored),
      _ => None,
    };
    let color = saved.unwrap_or(BLACK);
    def_color(".", &color, None)?;
    merge_font(fontmap!(color => color));
  });

  // Target-model options — xcolor.sty:149-153 declares one option per core /
  // extended model whose code is `\selectcolormodel{<model>}` (below).
  for model in &["natural", "rgb", "cmy", "cmyk", "hsb", "gray", "RGB", "HTML", "HSB", "Gray"] {
    let select = Tokenize!(TeXString::assembled(s!("\\selectcolormodel{{{model}}}")));
    DeclareOption!(*model, select);
  }
  // Ignorable options
  for option in &[
    "monochrome", "showerrors", "hideerrors", "fixpdftex", "prologue", "epilogue",
    "noprologue", "kernelfbox", "xcdraw", "noxcdraw", "fixinclude",
    "dviwindo", "oztex", "xdvi", "usenames",
  ] {
    DeclareOption!(option, None);
  }

  // Loading sets of names. xcolor reads the names file whether or not it was read before (xcolor.sty:193
  // `\XC@declarenames`, an `\input`, not a package load): a `color` loaded first by the paper or its class
  // (lipics-v2021's `\RequirePackage{color}`, then xcolor at `\begin{document}`) has read `dvipsnam.def` for a global
  // `dvipsnames` into its own names, and the load-dedup left xcolor without them ("Can't find color named
  // 'RoyalBlue'", 2407.14159; pdflatex 0 errors).
  for option in &["dvipsnames", "dvipsnames*"] {
    DeclareOption!(*option, {
      InputDefinitions!("dvipsnam", extension => Some(Cow::Borrowed("def")), reloadable => true);
    });
  }
  DeclareOption!("svgnames", {
    InputDefinitions!("svgnam", extension => Some(Cow::Borrowed("def")), reloadable => true);
  });
  DeclareOption!("svgnames*", {
    InputDefinitions!("svgnam", extension => Some(Cow::Borrowed("def")), reloadable => true);
  });
  DeclareOption!("x11names", {
    InputDefinitions!("x11nam", extension => Some(Cow::Borrowed("def")), reloadable => true);
  });
  DeclareOption!("x11names*", {
    InputDefinitions!("x11nam", extension => Some(Cow::Borrowed("def")), reloadable => true);
  });
  // table option — loads colortbl
  DeclareOption!("table", {
    RequirePackage!("colortbl");
  });
  DeclareOption!("hyperref", None);

  def_macro_noop("\\GetGinDriver")?;
  DefMacro!("\\GinDriver", "LaTeXML");

  DefRegister!("\\tracingcolors", Number!(0));
  DefMacro!("\\XC@tracing", "0");

  // Current color. xcolor.sty L1461 ends its load with `\color{black}`, whose
  // `\XC@display` (L1010) materializes `\color@.` — so in real LaTeX the
  // current-color CS exists from document start. pgf's `/tikz/.unknown`
  // handler probes `\csname\string\color@.\endcsname` (pgfutil-latex.def
  // L52) for the bare `.` "current color" key (twoxtwogame.sty L493
  // `row player color=.` → `\draw[…,.,]`, 417 "I do not know the key
  // '/tikz/.'" errors), so define it here, not only on the first explicit
  // `\color{…}`. Perl leaves it undefined until then (SHARED failure).
  def_color(".", &BLACK, Some(Scope::Global))?;

  // Color model ranges
  DefMacro!("\\rangeRGB", "255");
  DefMacro!("\\rangeHsb", "360");
  DefMacro!("\\rangeHSB", "240");
  DefMacro!("\\rangetHsb", "60,30;120,60;180,120;210,180;240,240");
  DefMacro!("\\rangeGray", "15");
  DefMacro!("\\adjustUCRBG", "1,1,1,1");
  DefMacro!("\\paperquality", "1");

  // Selecting the target color model — xcolor.sty:137-150 verbatim. A
  // non-`natural` target sets `\ifconvertcolorsD` so every `\definecolor`
  // (and `\colorlet`/`\providecolor`, which share the definition path) is
  // converted to `\XC@tgt@mod{<model>}` BEFORE it is stored (xcolor.sty:535-537,
  // `convert_to_target_model` below); `\extractcolorspec` then reports the
  // target model. Perl stubs this as a no-op (its colors are opaque objects, so
  // the model only surfaces through `\extractcolorspec`). pgf's stroke/fill
  // setters accept only rgb/cmy/cmyk/gray (`\pgfsys@color@<model>@stroke`,
  // pgfsys-common-pdf.def:58-61; pgfcoregraphicstate.code.tex:133-137 errors
  // "Unsupported color model" otherwise), so tikzlings-doc.tex:36
  // `\selectcolormodel{rgb}` is exactly what lets tikzlings-bears.sty:124
  // `\definecolor{bear@bright}{hsb}{…}` reach pgf as rgb — pdflatex-probed:
  // the same document WITHOUT `\selectcolormodel{rgb}` errors in pdflatex too.
  // Witness tikzlings-doc (29× "Unsupported color model `hsb'", sweep 28).
  // Guard: `perfect_kernel_batch52::selectcolormodel_converts_definecolor`.
  // `\c@lor@error` is color.sty:41-42.
  TeX!(r"
  \def\c@lor@error#1{\@latex@error{Undefined color #1}\@ehd}
  \def\selectcolormodel#1{\@ifundefined{XC@mod@#1}%
    {\c@lor@error{target model `#1'}}%
    {\expandafter\ifx\csname XC@mod@#1\endcsname\XC@mod@natural
       \def\XC@tgt@mod##1{##1}\convertcolorsDfalse\convertcolorsUfalse
     \else\expandafter\ifx\csname XC@mod@#1\endcsname\XC@mod@named
       \c@lor@error{target model `#1'}%
     \else
       \edef\XC@tgt@mod##1{#1}\convertcolorsDtrue\convertcolorsUtrue
     \fi\fi}}
  \@tfor\@@tmp:={Hsb}{tHsb}{ignore}{named}{ps}{wave}{natural}{rgb}{cmy}{cmyk}{hsb}{gray}{RGB}{HTML}{HSB}{Gray}\do
    {\expandafter\edef\csname XC@mod@\@@tmp\endcsname{\@@tmp}}
  \def\XC@tgt@mod#1{#1}\convertcolorsDfalse\convertcolorsUfalse");
  def_macro_noop("\\substitutecolormodel{}{}")?;

  // \xglobal@list and \xglobal mechanism
  // Perl: DefMacroI('\xglobal@list', undef, '\definecolor\definecolors\definecolorset\colorlet...')
  DefMacro!("\\colornameprefix", "XC@");
  DefMacro!("\\xglobal@list",
    "\\definecolor\\definecolors\\definecolorset\\colorlet\\providecolor\
     \\providecolors\\providecolorset\\blendcolors\\maskcolors");

  // Perl: DefMacro('\xglobal Token', sub { check if token in xglobal@list; if yes set xglobal@;
  //   else emit \global token }).
  // Rust uses DefPrimitive with gullet::unread_one for token reinject.
  // WISDOM #44: DefMacro↔DefPrimitive is NOT universally equivalent —
  // expansion-context (\edef, \ifx, \expandafter) observes a
  // different CS identity. Safe here because `\xglobal` is only
  // invoked at stomach time ahead of a color-defining primitive.
  DefPrimitive!("\\xglobal Token", sub[(token)] {
    // Check if token is one of the color-defining commands
    const COLOR_CMDS: &[&str] = &[
      "\\definecolor", "\\definecolors", "\\definecolorset", "\\colorlet",
      "\\providecolor", "\\providecolors", "\\providecolorset",
      "\\blendcolors", "\\maskcolors",
    ];
    let is_color_cmd = token.with_str(|s| COLOR_CMDS.contains(&s));
    if is_color_cmd {
      assign_value_sym(pin!("xglobal@"), true, Some(Scope::Local));
      unread_one(token);
    } else {
      // Fallback: emit \global <token> (Perl: (T_CS('\global'), $token))
      unread_one(token);
      unread_one(T_CS!("\\global"));
    }
    Ok(())
  });

  // \definecolor[type]{name}{model_list}{spec_list}
  // Perl: DefMacro('\definecolor[]{}{}{}', '\XC@definecolor[#1]{#2}[\colornameprefix]{#3}{#4}').
  // xcolor.sty:519-522 reads an optional `[prefix]` after the name (`\XC@definec@lor[#1]#2[#3]#4#5`,
  // default `\colornameprefix`); Perl's binding read its `[` as the model. `\preparecolor`,
  // `\xdefinecolor` and `\DefineNamedColor` are `\definecolor`'s.
  DefMacro!("\\definecolor[]{}[Default:\\colornameprefix]{}{}", "\\XC@definecolor[#1]{#2}[#3]{#4}{#5}");

  // Perl: DefPrimitive('\XC@definecolor[]{}[]{}{}', sub { ... });
  DefPrimitive!("\\XC@definecolor[]{}[]{}{}", sub[(type_opt, name, _prefix, models, specs)] {
    let is_ps = !check_no_postscript(type_opt, "\\XC@definecolor")?;
    let name_str = xc_expand(name)?.to_string();
    // xcolor.sty:531-533: a `ps` color still REGISTERS — its driver spec is
    // the raw PostScript, and its ordinary color value is the model's white
    // (`\XC@clr@<model>@white`, :510-516 — white in every model). Perl's
    // binding drops the definition altogether, so `\color{lambda}` later
    // errors 101× → Fatal (xcolor/xcolor2 figure 5, xcolor2.tex:143/134;
    // KNOWN_PERL_ERRORS #111).
    let mut bridge_specs = None;
    let color = if is_ps {
      WHITE
    } else {
      let models_str = xc_expand(models)?.to_string();
      let specs_str = xc_expand(specs)?.to_string();
      let color = convert_to_target_model(parse_xcolor(Some(&models_str), &specs_str, None))?;
      bridge_specs = Some((models_str, specs_str));
      color
    };
    let scope = if lookup_bool_sym(pin!("xglobal@")) { Some(Scope::Global) } else { None };
    def_color(&name_str, &color, scope)?;
    // Under `\DocumentMetadata`, pdfmanagement-firstaid's xcolor-patches-tmp-
    // ltx.sty:56 appends `\color_set:nnn{name}{model}{spec}` to every
    // `\definecolor`, so raw l3color code (`\color_select:n{alert}`,
    // ltx-talk.cls:201 after :212 `\DeclareColor`) finds the color; without
    // the bridge it raised "Unknown color" (SHARED, pdflatex clean with
    // `\DocumentMetadata`). Mirror the bridge when the kernel flag is set.
    // Guard: `perfect_kernel_batch56::xcolor_definecolor_bridges_to_l3color_under_documentmetadata`.
    if let Some((models_str, specs_str)) = bridge_specs
      && lookup_meaning(&T_CS!("\\IfDocumentMetadataTF")) == lookup_meaning(&T_CS!("\\@firstoftwo"))
      && lookup_meaning(&T_CS!("\\color_set:nnn")).is_some()
    {
      let model = models_str.split('/').next().unwrap_or("").trim().to_string();
      let spec = specs_str.split('/').next().unwrap_or("").trim().to_string();
      let mut inv = vec![T_CS!("\\color_set:nnn"), T_BEGIN!()];
      inv.extend(ExplodeText!(&name_str));
      inv.push(T_END!());
      inv.push(T_BEGIN!());
      inv.extend(ExplodeText!(&model));
      inv.push(T_END!());
      inv.push(T_BEGIN!());
      inv.extend(ExplodeText!(&spec));
      inv.push(T_END!());
      let _ = digest(Tokens::new(inv));
    }
    assign_value_sym(pin!("xglobal@"), false, Some(Scope::Local));
    Ok(Vec::new())
  });

  Let!("\\preparecolor", "\\definecolor");
  Let!("\\xdefinecolor", "\\definecolor");

  // \providecolor[type]{name}{model_list}{spec_list}.
  // Perl's DefMacro routes through \XC@providecolor[#1]{#2}[\colornameprefix]
  // {#3}{#4}, a 2-layer alias that ultimately calls the providecolor
  // primitive. Rust collapses directly to the primitive (WISDOM #40 —
  // direct-call simplification of an expand-to-alias indirection).
  // xcolor.sty:594-597: an optional `[prefix]` after the name, as `\definecolor`'s (unused here).
  DefPrimitive!("\\providecolor[]{}[]{}{}", sub[(type_opt, name, _prefix, models, specs)] {
    let is_ps = !check_no_postscript(type_opt, "\\XC@providecolor")?;
    let name_str = xc_expand(name)?.to_string();
    let key = color_sty::color_key(&name_str);
    if with_value(&key, |v| v.is_some()) {
      return Ok(Vec::new()); // Already defined
    }
    // `ps` → model white, as in \XC@definecolor above (xcolor.sty:531-533).
    let color = if is_ps {
      WHITE
    } else {
      let models_str = xc_expand(models)?.to_string();
      let specs_str = xc_expand(specs)?.to_string();
      convert_to_target_model(parse_xcolor(Some(&models_str), &specs_str, None))?
    };
    let scope = if lookup_bool_sym(pin!("xglobal@")) { Some(Scope::Global) } else { None };
    def_color(&name_str, &color, scope)?;
    assign_value_sym(pin!("xglobal@"), false, Some(Scope::Local));
    Ok(Vec::new())
  });

  // \DefineNamedColor{type}{name}{model_list}{spec_list}
  DefMacro!("\\DefineNamedColor{}{}{}{}", "\\definecolor[#1]{#2}{#3}{#4}");

  // \colorlet[type]{name}[tomodel]{color_expr}
  // Perl: DefPrimitive('\colorlet[]{}[]{}', sub { ... ParseXColor(undef, $colordesc, $tomodel) ... })
  DefPrimitive!("\\colorlet[]{}[]{}", sub[(type_opt, name, tomodel_opt, colordesc)] {
    if !check_no_postscript(type_opt, "\\colorlet")? { return Ok(Vec::new()); }
    let name_str = xc_expand(name)?.to_string();
    let colordesc_str = xc_expand(colordesc)?.to_string();
    let tomodel_str = tomodel_opt.and_then(|m| xc_expand(m).ok()).map(|t| t.to_string());
    // xcolor.sty:625-628: a `\colorlet` that is not a plain alias re-enters
    // `\XC@definecolor`, so the target-model conversion applies here too.
    let color =
      convert_to_target_model(parse_xcolor_expression(None, &colordesc_str, tomodel_str.as_deref()))?;
    let scope = if lookup_bool_sym(pin!("xglobal@")) { Some(Scope::Global) } else { None };
    def_color(&name_str, &color, scope)?;
    assign_value_sym(pin!("xglobal@"), false, Some(Scope::Local));
    Ok(Vec::new())
  });

  // \definecolorset[type]{model_list}{head}{tail}{set_spec}
  DefPrimitive!("\\definecolorset[]{}{}{}{}", sub[(type_opt, models, head, tail, specset)] {
    if !check_no_postscript(type_opt, "\\definecolorset")? { return Ok(Vec::new()); }
    let models_str = xc_expand(models)?.to_string();
    let head_str = xc_expand(head)?.to_string();
    let tail_str = xc_expand(tail)?.to_string();
    let specset_str = xc_expand(specset)?.to_string();
    let scope = if lookup_bool_sym(pin!("xglobal@")) { Some(Scope::Global) } else { None };
    for spec in specset_str.split(';') {
      let spec = spec.trim();
      if let Some(comma_pos) = spec.find(',') {
        let name = spec[..comma_pos].trim();
        let specs = spec[comma_pos+1..].trim();
        let color = parse_xcolor(Some(&models_str), specs, None);
        let full_name = s!("{head_str}{name}{tail_str}");
        def_color(&full_name, &color, scope)?;
      }
    }
    assign_value_sym(pin!("xglobal@"), false, Some(Scope::Local));
    Ok(Vec::new())
  });

  Let!("\\preparecolorset", "\\definecolorset");

  // \providecolorset
  DefPrimitive!("\\providecolorset[]{}{}{}{}", sub[(type_opt, models, head, tail, specset)] {
    if !check_no_postscript(type_opt, "\\providecolorset")? { return Ok(Vec::new()); }
    let models_str = xc_expand(models)?.to_string();
    let head_str = xc_expand(head)?.to_string();
    let tail_str = xc_expand(tail)?.to_string();
    let specset_str = xc_expand(specset)?.to_string();
    let scope = if lookup_bool_sym(pin!("xglobal@")) { Some(Scope::Global) } else { None };
    for spec in specset_str.split(';') {
      let spec = spec.trim();
      if let Some(comma_pos) = spec.find(',') {
        let name = spec[..comma_pos].trim();
        let specs = spec[comma_pos+1..].trim();
        let full_name = s!("{head_str}{name}{tail_str}");
        let key = color_sty::color_key(&full_name);
        if with_value(&key, |v| v.is_some()) { continue; }
        let color = parse_xcolor(Some(&models_str), specs, None);
        def_color(&full_name, &color, scope)?;
      }
    }
    assign_value_sym(pin!("xglobal@"), false, Some(Scope::Local));
    Ok(Vec::new())
  });

  // \definecolors{name_pairs}
  DefPrimitive!("\\definecolors{}", sub[(idpairs)] {
    let pairs_str = xc_expand(idpairs)?.to_string();
    define_colors_impl(&pairs_str, false)?;
    Ok(Vec::new())
  });

  // \providecolors{name_pairs}
  DefPrimitive!("\\providecolors{}", sub[(idpairs)] {
    let pairs_str = xc_expand(idpairs)?.to_string();
    define_colors_impl(&pairs_str, true)?;
    Ok(Vec::new())
  });

  // Default color definitions via definecolorset (Perl uses RawTeX)
  // We call the Rust function directly for efficiency
  {
    fn define_colorset(models: &str, specset: &str) -> Result<()> {
      for spec in specset.split(';') {
        let spec = spec.trim();
        if spec.is_empty() { continue; }
        if let Some(comma_pos) = spec.find(',') {
          let name = spec[..comma_pos].trim();
          let specs = spec[comma_pos+1..].trim();
          let color = parse_xcolor(Some(models), specs, None);
          def_color(name, &color, Some(Scope::Global))?;
        }
      }
      Ok(())
    }
    // rgb set
    define_colorset("rgb/hsb/cmyk/gray",
      "red,1,0,0/0,1,1/0,1,1,0/.3;\
       green,0,1,0/.33333,1,1/1,0,1,0/.59;\
       blue,0,0,1/.66667,1,1/1,1,0,0/.11;\
       brown,.75,.5,.25/.083333,.66667,.75/0,.25,.5,.25/.5475;\
       lime,.75,1,0/.20833,1,1/.25,0,1,0/.815;\
       orange,1,.5,0/.083333,1,1/0,.5,1,0/.595;\
       pink,1,.75,.75/0,.25,1/0,.25,.25,0/.825;\
       purple,.75,0,.25/.94444,1,.75/0,.75,.5,.25/.2525;\
       teal,0,.5,.5/.5,1,.5/.5,0,0,.5/.35;\
       violet,.5,0,.5/.83333,1,.5/0,.5,0,.5/.205")?;
    // cmyk set
    define_colorset("cmyk/rgb/hsb/gray",
      "cyan,1,0,0,0/0,1,1/.5,1,1/.7;\
       magenta,0,1,0,0/1,0,1/.83333,1,1/.41;\
       yellow,0,0,1,0/1,1,0/.16667,1,1/.89;\
       olive,0,0,1,.5/.5,.5,0/.16667,1,.5/.39")?;
    // gray set
    define_colorset("gray/rgb/hsb/cmyk",
      "black,0/0,0,0/0,0,0/0,0,0,1;\
       darkgray,.25/.25,.25,.25/0,0,.25/0,0,0,.75;\
       gray,.5/.5,.5,.5/0,0,.5/0,0,0,.5;\
       lightgray,.75/.75,.75,.75/0,0,.75/0,0,0,.25;\
       white,1/1,1,1/0,0,1/0,0,0,0")?;
  }

  // \color[model]{spec} — xcolor override
  // Perl: DefPrimitive('\color[]{}', sub { ... ParseXColor($models, $colororspecs) ... });
  // Note: must override color.sty's \color because xcolor uses ParseXColor instead of ParseColor
  // We keep color.sty's \color[]{} definition intact, which already uses ParseColor.
  // We only need to override it if ParseXColor gives different results than ParseColor.
  // For now, DON'T override \color — the color.sty version handles simple cases and
  // xcolor's named colors are stored the same way. The xcolor parse only matters for
  // color expressions (e.g. "red!50!blue") which the color.sty version handles via lookup.
  //
  // HOWEVER: color.sty's parse_color does NOT handle xcolor expressions like "red!50!blue".
  // So we must override, but do it carefully to match Perl's behavior.
  DefPrimitive!("\\color[]{}", sub[(model_opt, spec)] {
    let model_str = model_opt
      .and_then(|m| {
        let expanded = xc_expand(m).ok()?;
        let s = expanded.to_string();
        if s.is_empty() { None } else { Some(s) }
      });
    let spec_str = xc_expand(spec)?.to_string();
    let color = parse_xcolor(model_str.as_deref(), &spec_str, None);
    // Set current color
    def_color(".", &color, None)?;
    if lookup_bool_sym(pin!("inPreamble")) {
      assign_value("preambleTextcolor", Stored::String(pin(color.to_stored())), None);
    }
    merge_font(fontmap!(color => color));

    // Perl L569: digest \XC@mcolor (triggers \pgfsetcolor{.} when pgf is loaded,
    // synchronizing the PGF stroke/fill color system with xcolor)
    digest(Tokens!(T_CS!("\\XC@mcolor")))?;

    // Perl: Box(undef,undef,undef, Invocation(\color, T_OTHER('rgb'), T_OTHER(comps)))
    // Return a reversion-only Tbox so \color appears in tex= attributes
    let rgb = color.to_rgb();
    let comps = rgb.components().iter()
      .map(|c| {
        let v = (*c * 10000.0).round() / 10000.0;
        if v == v.floor() { format!("{}", v as i64) } else { format!("{v}") }
      })
      .collect::<Vec<_>>().join(",");
    let reversion_tokens = Invocation!("\\color",
      vec![Some(Tokens::from(T_OTHER!("rgb"))),
           Some(Tokens::from(T_OTHER!(&*comps)))]);
    Ok(vec![Digested::from(Tbox::new(pin!(""), None, None,
      reversion_tokens, SymHashMap::default()))])
  });

  // \set@color
  DefPrimitive!("\\set@color", {
    if let Some(Stored::String(sym)) = lookup_value("color_.")
      && let Some(color) = with(sym, Color::from_stored) {
        if lookup_bool_sym(pin!("inPreamble")) {
          assign_value("preambleTextcolor", Stored::String(pin(color.to_stored())), None);
        }
        merge_font(fontmap!(color => color));
      }
  });

  // \pagecolor[model]{spec}
  DefPrimitive!("\\pagecolor[]{}", sub[(model_opt, spec)] {
    let model_str = model_opt.and_then(|m| xc_expand(m).ok()).map(|t| t.to_string());
    let spec_str = xc_expand(spec)?.to_string();
    let color = parse_xcolor(model_str.as_deref(), &spec_str, None);
    merge_font(fontmap!(bg => color));
    // Perl returns Box(undef,undef,undef, Invocation(\pagecolor, $model, $spec))
    let reversion_tokens = Invocation!("\\pagecolor",
      vec![model_str.as_deref().map(|s| Tokens::from(T_OTHER!(s))),
           Some(Tokens::from(T_OTHER!(&*spec_str)))]);
    Ok(vec![Digested::from(Tbox::new(pin!(""), None, None,
      reversion_tokens, SymHashMap::default()))])
  });

  // \boxframe{width}{height}{depth}
  DefConstructor!("\\boxframe{Dimension}{Dimension}{Dimension}",
    "<ltx:rule width='#1' height='#2' depth='#3' color='#color' framed='rectangle' framecolor='#framecolor'/>",
    after_digest => sub[whatsit] {
      let font = lookup_font().unwrap();
      let bg_color = font.bg.unwrap_or(WHITE);
      let fg_color = font.color.unwrap_or(BLACK);
      whatsit.set_property("color", bg_color.to_attribute());
      whatsit.set_property("framecolor", fg_color.to_attribute());
      Ok(Vec::new())
    });

  // \blendcolors and \blendcolors*
  DefPrimitive!("\\blendcolors OptionalMatch:* {}", sub[(star, mix)] {
    let mix_str = xc_expand(mix)?.to_string();
    let scope = if lookup_bool_sym(pin!("xglobal@")) { Some(Scope::Global) } else { None };
    let new_blend = if star.is_some() {
      // Starred: append to existing blend
      match lookup_value("color_blend") { Some(Stored::String(old_sym)) => {
        with(old_sym, |old| format!("{old}{mix_str}"))
      } _ => {
        mix_str
      }}
    } else {
      mix_str
    };
    assign_value("color_blend", Stored::String(pin(new_blend)), scope);
    assign_value_sym(pin!("xglobal@"), false, Some(Scope::Local));
    Ok(Vec::new())
  });

  def_macro_noop("\\colorblend")?; // stub

  // \maskcolors (ignored per Perl)
  DefPrimitive!("\\maskcolors[]{}", sub[(_model, _color)] {
    Ok(Vec::new())
  });
  def_macro_noop("\\colormask")?;

  // Color series — full 7-arg form, mirroring Perl xcolor.sty.ltxml L651:
  //   DefPrimitive('\definecolorseries{}{}{}[]{}[]{}', sub { ... });
  // The two optional [] are the base-model and step-model. PGF data-
  // visualization invokes via `\definecolorseries{...}{...}{step}[hsb]{...}{...}`
  // (line 2403 of tikzlibrarydatavisualization.code.tex); without the
  // optional in our parameter list, `[hsb]` was being read as a single-
  // char `[` token for the 4th `{}` argument, then `parse_xcolor`
  // looked up `[` as a color name → "Can't find color named '['".
  // Witness: 1904.03581 (`\usetikzlibrary{datavisualization}` → 1 error,
  // Perl 0 errors).
  DefPrimitive!("\\definecolorseries{}{}{}[]{}[]{}",
                sub[(name, model, method, bmodel_opt, bspec, smodel_opt, sspec)] {
    let name_str = xc_expand(name)?.to_string();
    let model_str = xc_expand(model)?.to_string();
    let method_str = xc_expand(method)?.to_string();
    let bspec_str = xc_expand(bspec)?.to_string();
    let sspec_str = xc_expand(sspec)?.to_string();
    let bmodel_str = bmodel_opt.and_then(|m| xc_expand(m).ok()).map(|t| t.to_string());
    let smodel_str = smodel_opt.and_then(|m| xc_expand(m).ok()).map(|t| t.to_string());

    let base = parse_xcolor(bmodel_str.as_deref(), &bspec_str, Some(&model_str));
    // Perl L658-660: 'step'/'grad' use Color($model, split(/,/, ToString($sspec)))
    // for the delta; 'last' uses ParseXColor($smodel, $sspec, $model).
    let delta = if method_str == "step" || method_str == "grad" {
      color_from_model_spec(&model_str, &sspec_str)
    } else {
      parse_xcolor(smodel_str.as_deref(), &sspec_str, Some(&model_str))
    };

    assign_value(&s!("color_series_{name_str}_base"),
      Stored::String(pin(base.to_stored())), Some(Scope::Global));
    assign_value(&s!("color_series_{name_str}_method"),
      Stored::String(pin(method_str)), Some(Scope::Global));
    assign_value(&s!("color_series_{name_str}_delta"),
      Stored::String(pin(delta.to_stored())), Some(Scope::Global));
    Ok(Vec::new())
  });


  // \resetcolorseries[div]{name}
  // reset/initialize the color series <name> for <div> steps.
  DefPrimitive!("\\resetcolorseries[]{}", sub[(div_opt, name)] {
    let name_str = xc_expand(name)?.to_string();
    let div_str = div_opt.and_then(|d| xc_expand(d).ok()).map(|t| t.to_string())
      .unwrap_or_else(|| "16".to_string());
    let div: f64 = div_str.parse().unwrap_or(16.0);

    let base_key = s!("color_series_{name_str}_base");
    let method_key = s!("color_series_{name_str}_method");

    if let (Some(Stored::String(b_sym)), Some(Stored::String(m_sym))) =
      (lookup_value(&base_key), lookup_value(&method_key))
    {
      let base = with(b_sym, Color::from_stored).unwrap_or(BLACK);
      let method = to_string(m_sym);

      // For "last" method, we need the delta color
      // The delta was stored when definecolorseries was called
      // But our 5-arg version didn't store delta — the test uses
      // \definecolorseries{foo}{rgb}{last}{.}{-.}
      // That means: base = current color ".", delta/last = complement of current "-."
      // Let me handle this specially

      // Look for delta if stored
      let delta_key = s!("color_series_{name_str}_delta");
      let step = match method.as_str() {
        "step" => {
          // delta is the step itself
          match lookup_value(&delta_key) { Some(Stored::String(d_sym)) => {
            with(d_sym, Color::from_stored).unwrap_or(BLACK)
          } _ => { BLACK }}
        },
        "grad" => {
          match lookup_value(&delta_key) { Some(Stored::String(d_sym)) => {
            with(d_sym, Color::from_stored).unwrap_or(BLACK).scale(1.0 / div)
          } _ => { BLACK }}
        },
        "last" => {
          // For "last": step = (last - base) / div
          match lookup_value(&delta_key) { Some(Stored::String(d_sym)) => {
            let last = with(d_sym, Color::from_stored).unwrap_or(BLACK);
            let base_comps = base.components();
            let last_comps = last.components();
            let step_comps: Vec<f64> = base_comps.iter().zip(last_comps.iter())
              .map(|(b, l)| (l - b) / div)
              .collect();
            from_model_components(base.model(), &step_comps)
          } _ => { BLACK }}
        },
        other => {
          Warn!("unknown","xcolor_step",format!("the step '{other}' was not step/grad/last"));
          BLACK
        }
      };

      // Reset color to base
      def_color(&name_str, &base, Some(Scope::Global))?;
      // Store step
      assign_value(&s!("color_series_{name_str}_step"),
        Stored::String(pin(step.to_stored())), Some(Scope::Global));
    }
    Ok(Vec::new())
  });

  DefMacro!("\\colorseriescycle", "16");

  // Arithmetic
  Let!("\\rmultiply", "\\multiply");
  Let!("\\rdivide", "\\divide");

  // \lshift, \rshift etc: xcolor's register scaling ops.
  // These multiply/divide register values by powers of 10.
  // Use the same pattern as \multiply.
  DefPrimitive!("\\lshift Variable", sub[(var)] {
    if let ArgWrap::RegisterDefinition(dbox) = var {
      let (varname, inner) = *dbox;
      if let Some(defn) = lookup_register_definition(&varname) {
        let defn_args: Vec<ArgWrap> = inner.clone();
        let defn_value = defn.value_of(inner).unwrap_or_default();
        defn.set_value(defn_value.multiply(Number::new(10)), None, defn_args)?;
      }
    }
    Ok(())
  });

  DefPrimitive!("\\llshift Variable", sub[(var)] {
    if let ArgWrap::RegisterDefinition(dbox) = var {
      let (varname, inner) = *dbox;
      if let Some(defn) = lookup_register_definition(&varname) {
        let defn_args: Vec<ArgWrap> = inner.clone();
        let defn_value = defn.value_of(inner).unwrap_or_default();
        defn.set_value(defn_value.multiply(Number::new(100)), None, defn_args)?;
      }
    }
    Ok(())
  });

  DefPrimitive!("\\rshift Variable", sub[(var)] {
    // Divide by 10 using integer truncation (TeX semantics)
    if let ArgWrap::RegisterDefinition(dbox) = var {
      let (varname, inner) = *dbox;
      if let Some(defn) = lookup_register_definition(&varname) {
        let defn_args: Vec<ArgWrap> = inner.clone();
        let defn_value = defn.value_of(inner).unwrap_or_default();
        defn.set_value(defn_value.divide(Number::new(10)), None, defn_args)?;
      }
    }
    Ok(())
  });

  DefPrimitive!("\\rrshift Variable", sub[(var)] {
    if let ArgWrap::RegisterDefinition(dbox) = var {
      let (varname, inner) = *dbox;
      if let Some(defn) = lookup_register_definition(&varname) {
        let defn_args: Vec<ArgWrap> = inner.clone();
        let defn_value = defn.value_of(inner).unwrap_or_default();
        defn.set_value(defn_value.divide(Number::new(100)), None, defn_args)?;
      }
    }
    Ok(())
  });

  DefMacro!("\\lshiftnum {}", sub[(num)] {
    let n: f64 = xc_expand(num)?.to_string().parse().unwrap_or(0.0);
    let result = (10.0 * n) as i64;
    Ok(mouth::tokenize_internal(TeXString::assembled(result.to_string())))
  });

  DefMacro!("\\llshiftnum {}", sub[(num)] {
    let n: f64 = xc_expand(num)?.to_string().parse().unwrap_or(0.0);
    let result = (100.0 * n) as i64;
    Ok(mouth::tokenize_internal(TeXString::assembled(result.to_string())))
  });

  // \lshiftset and \llshiftset: set register = 10*n or 100*n
  // These take a Variable and a number argument
  DefPrimitive!("\\lshiftset Variable {}", sub[(var, num)] {
    if let ArgWrap::RegisterDefinition(dbox) = var {
      let (varname, inner) = *dbox;
      if let Some(defn) = lookup_register_definition(&varname) {
        let n: f64 = xc_expand(num)?.to_string().parse().unwrap_or(0.0);
        // Perl: setValue((10 * num) . 'pt') — stores as dimension string
        let dim = Dimension::from_str(&s!("{}pt", 10.0 * n))?;
        defn.set_value(RegisterValue::Dimension(dim), None, inner)?;
      }
    }
    Ok(())
  });

  DefPrimitive!("\\llshiftset Variable {}", sub[(var, num)] {
    if let ArgWrap::RegisterDefinition(dbox) = var {
      let (varname, inner) = *dbox;
      if let Some(defn) = lookup_register_definition(&varname) {
        let n: f64 = xc_expand(num)?.to_string().parse().unwrap_or(0.0);
        // Perl: setValue((100 * num) . 'pt') — stores as dimension string
        let dim = Dimension::from_str(&s!("{}pt", 100.0 * n))?;
        defn.set_value(RegisterValue::Dimension(dim), None, inner)?;
      }
    }
    Ok(())
  });

  // xcolor.sty:824 `\color@fb@x{[model]}{frame}{[bgmodel]}{bg}`, the internal realboxes' `\Fcolorbox` calls
  // (realboxes.sty:277-279): the user-level `\fcolorbox` below it stands for.
  DefMacro!("\\color@fb@x{}{}{}{}", "\\fcolorbox#1{#2}#3{#4}");

  // \fcolorbox — xcolor version with ParseXColor.
  // Perl xcolor.sty.ltxml has `mode=>'internal_vertical', enterHorizontal=>1`; the box is an
  // `\hbox` (xcolor.sty:827-829 `\color@b@x`), so its body is restricted horizontal: in
  // `internal_vertical` it split the running paragraph and lost the spaces around it (KPE #336,
  // #293). enter_horizontal still opens a paragraph for a box between paragraphs.
  // The frame and background specs are color NAMES (xcolor's name grammar
  // `[a-zA-Z0-9@*_.']`, xcolor.sty `\XC@edef`/`\extractcolorspec`), read here
  // undigested and expanded to a string like `\color`/`\extractcolorspec` do.
  // Perl's `{}` (xcolor.sty.ltxml:878) DIGESTS them in text mode, so a name
  // with `_` (hobete_doc `Hohenheim_glow_lightblue`) raised "Script _ can only
  // appear in math mode" before the spec was ever parsed — SHARED, surpassed
  // (batch 56at; the `\color` primitive expands, never digests, its spec).
  // xcolor.sty:822-826 `\fcolorbox#1#{\color@fbox{#1}}`, `\color@fbox#1#2#3#{…}`: the background
  // takes its own `[model]` after the frame's spec, else the frame's (`\@ifxempty{#3}{\color#1}
  // {\color#3}`; xcolor.dtx `\fcolorbox[gray]{0.5}[wave]{580}{test}`). Perl's `[]{}{} Undigested`
  // (xcolor.sty.ltxml:878) read `[` as the background colour.
  DefConstructor!("\\fcolorbox[] Undigested [] Undigested Undigested",
    "<ltx:text framed='rectangle' framecolor='#framecolor' cssstyle='#cssstyle' _noautoclose='1'>#text</ltx:text>",
    mode => "restricted_horizontal", enter_horizontal => true,
    properties => sub[_args] {
      Ok(framed_properties(FramedOptions { margin: Some(s!("\\fboxsep")), ..FramedOptions::default() }))
    },
    after_digest => sub[whatsit] {
      let model_str = whatsit.get_arg(1).map(|m| m.to_string());
      let fspec_str = match whatsit.get_arg(2) {
        Some(f) => xc_expand(f.revert()?)?.to_string(),
        None => String::new(),
      };
      let bmodel_str = whatsit.get_arg(3).map(|m| m.to_string()).or_else(|| model_str.clone());
      let bspec_str = match whatsit.get_arg(4) {
        Some(b) => xc_expand(b.revert()?)?.to_string(),
        None => String::new(),
      };
      let text_tokens = whatsit.get_arg(5).map(|t| t.revert()).transpose()?;

      let framecolor = parse_xcolor(model_str.as_deref(), &fspec_str, None);
      whatsit.set_property("framecolor", Stored::String(pin(framecolor.to_attribute())));

      let bgcolor = parse_xcolor(bmodel_str.as_deref(), &bspec_str, None);
      merge_font(fontmap!(bg => bgcolor));

      if let Some(tokens) = text_tokens {
        let digested = digest(tokens)?;
        whatsit.set_property("text", Stored::Digested(digested));
      }
    }
  );

  // \extractcolorspec{color}{cmd}: the command is `cmd`'s first non-space token (xcolor.sty:1032 `\aftergroupdef#2`).
  DefPrimitive!("\\extractcolorspec{}{}", sub[(colordesc, cmd)] {
    let color_str = xc_expand(colordesc)?.to_string();
    let Some((cmd_cs, _)) = defined_cs(&cmd)? else {
      return Ok(Vec::new());
    };
    let color = parse_xcolor(None, &color_str, None);
    let model = color.model();
    let comps: Vec<String> = color.components().iter().map(|c| format!("{}", fixedpt(*c))).collect();
    let value = s!("{{{model}}}{{{}}}", comps.join(","));
    def_macro(cmd_cs, None, Some(ExpansionBody::from(value.as_str())), None)?;
    Ok(())
  });

  // \extractcolorspecs{color}{modelcmd}{speccmd}
  DefPrimitive!("\\extractcolorspecs{}{}{}", sub[(colordesc, modelcmd, speccmd)] {
    let color_str = xc_expand(colordesc)?.to_string();
    let Some((modelcmd_cs, _)) = defined_cs(&modelcmd)? else {
      return Ok(Vec::new());
    };
    let Some((speccmd_cs, _)) = defined_cs(&speccmd)? else {
      return Ok(Vec::new());
    };
    let color = parse_xcolor(None, &color_str, None);
    let model = color.model();
    let comps: Vec<String> = color.components().iter().map(|c| format!("{}", fixedpt(*c))).collect();
    def_macro(modelcmd_cs, None, Some(ExpansionBody::from(model)), None)?;
    // xcolor.sty:1033-1036 `\extractcolorspecs` stores the BARE spec
    // (`0.5,0.2,0.1`), unlike the singular `\extractcolorspec`, which stores
    // `{model}{spec}`. Perl xcolor.sty.ltxml:808 wraps the plural spec in
    // braces too, so `\definecolor{x}{\mod}{\spec}` on a re-extracted color
    // fails to parse (pgfPT.colorSchemes.info, KNOWN_PERL_ERRORS #117). Guard:
    // `perfect_kernel_batch52::extractcolorspecs_plural_is_unbraced`.
    let spec_val = comps.join(",");
    def_macro(speccmd_cs, None, Some(ExpansionBody::from(spec_val.as_str())), None)?;
    Ok(())
  });

  // \convertcolorspec{model}{spec}{tomodel}{cmd}
  // Perl: converts color from one model to another, storing result in \cmd
  // Extended models (HTML, RGB, Hsb, HSB, Gray) use their native ranges.
  DefPrimitive!("\\convertcolorspec{}{}{}{}", sub[(fmodel, spec, tomodel, cmd)] {
    let model_str = xc_expand(fmodel)?.to_string();
    let spec_str = xc_expand(spec)?.to_string();
    let tomodel_str = xc_expand(tomodel)?.to_string();
    let Some((cmd_cs, _)) = defined_cs(&cmd)? else {
      return Ok(Vec::new());
    };
    let color = parse_xcolor(Some(&model_str), &spec_str, None);
    // Perl: convert to target model and get components in target range
    let comps = color.components_for_model(&tomodel_str);
    let formatted: Vec<String> = if tomodel_str == "HTML" {
      // HTML components as 2-digit uppercase hex
      comps.iter().map(|c| format!("{:02X}", *c as u32)).collect()
    } else {
      comps.iter().map(|c| format!("{}", fixedpt(*c))).collect()
    };
    // HTML: join without separator (produces "00FF00" not "00,FF,00")
    let joined = if tomodel_str == "HTML" {
      formatted.join("")
    } else {
      formatted.join(",")
    };
    def_macro(cmd_cs, None, Some(ExpansionBody::from(joined.as_str())), None)?;
    Ok(())
  });

  // Row colors
  DefConditional!("\\if@rowcolors");
  RawTeX!("\\@rowcolorstrue");

  // Perl L723-726: hook xcolor row commands into tabular lifecycle
  def_macro_noop("\\@xcolor@tabular@before")?;
  def_macro_noop("\\@xcolor@row@after")?;
  {
    let cs = T_CS!("\\@tabular@row@after");
    let tokens = Tokens!(T_CS!("\\@xcolor@row@after"));
    AddToMacro!(cs, tokens);
  }
  {
    let cs = T_CS!("\\@tabular@before");
    let tokens = Tokens!(T_CS!("\\@xcolor@tabular@before"));
    AddToMacro!(cs, tokens);
  }

  DefPrimitive!("\\rowcolors OptionalMatch:* []{Number}{}{}", sub[(_star, commands, first, oddcolor, evencolor)] {
    let first_val = first.value_of();
    let odd_str = xc_expand(oddcolor)?.to_string();
    let even_str = xc_expand(evencolor)?.to_string();
    // Perl L731-732: DefMacroI('\@xcolor@row@after', undef, $commands);
    //               DefMacroI('\@xcolor@tabular@before', undef, $commands);
    let cmd_toks = Tokens::new(commands.map(|t| t.revert()).unwrap_or_default());
    def_macro(T_CS!("\\@xcolor@row@after"), None, cmd_toks.clone(), None)?;
    def_macro(T_CS!("\\@xcolor@tabular@before"), None, cmd_toks, None)?;
    assign_value("tabular_row_color_first", Stored::Number(Number::new(first_val)), None);
    assign_value("tabular_row_colors_cell", false, None);
    // Perl: AssignValue(odd => IsEmpty ? undef : ParseXColor(...))
    // Must ALWAYS assign — empty colors clear previous values
    if !odd_str.is_empty() {
      let odd = parse_xcolor(None, &odd_str, None);
      assign_value("tabular_row_color_odd", Stored::String(pin(odd.to_stored())), None);
    } else {
      assign_value("tabular_row_color_odd", Stored::None, None);
    }
    if !even_str.is_empty() {
      let even = parse_xcolor(None, &even_str, None);
      assign_value("tabular_row_color_even", Stored::String(pin(even.to_stored())), None);
    } else {
      assign_value("tabular_row_color_even", Stored::None, None);
    }
    Ok(Vec::new())
  });

  DefMacro!("\\showrowcolors", "\\lx@hidden@noalign{\\global\\@rowcolorstrue}");
  DefMacro!("\\hiderowcolors", "\\lx@hidden@noalign{\\global\\@rowcolorsfalse}");

  // Perl xcolor L751: AddToMacro('\@tabular@row@before', '\@tabular@row@before@xcolor');
  {
    let cs = T_CS!("\\@tabular@row@before");
    let tokens = Tokens!(T_CS!("\\@tabular@row@before@xcolor"));
    AddToMacro!(cs, tokens);
  }

  // colortbl.sty:35: every cell empties `\everycr` (`\CT@everycr{}`, local), so a `\rowcolors` in force outside a cell
  // cycles no row of a tabular nested in it; one issued in the cell does (issue 1131).
  DefPrimitive!("\\lx@rowcolors@cell", sub[_args] {
    assign_value("tabular_row_colors_cell", true, None);
    Ok(Vec::new())
  });
  {
    let cs = T_CS!("\\@tabular@column@before");
    let tokens = Tokens!(T_CS!("\\lx@rowcolors@cell"));
    AddToMacro!(cs, tokens);
  }

  // Perl xcolor L757-778: \@tabular@row@before@xcolor — handles \rowcolors cycling
  // During digestion: checks \if@rowcolors, computes alternating color from row number
  // During absorption: sets backgroundcolor attribute on ancestor <tr>
  DefConstructor!("\\lx@tabular@row@before@xcolor",
    sub[document, _args, props] {
      if let Some(Stored::String(bg_sym)) = props.get("background") {
        let bg_str = with(*bg_sym, |s| s.to_string());
        if !bg_str.is_empty() {
          let current = document.get_node().clone();
          // The nearest row, where Perl L760 takes the outermost (issue 1131).
          if let Some(mut tr_node) = document.findnode(colortbl_sty::NEAREST_ROW, Some(&current))
            && !tr_node.has_attribute("backgroundcolor") {
              document.set_attribute(&mut tr_node, "backgroundcolor", &bg_str)?;
            }
        }
      }
    },
    after_digest => sub[whatsit] {
      // The row's number, set by `AlignmentSteps::start_row` before it digests the row hook.
      let n = lookup_value("alignmentRowNumber")
        .and_then(|v| match v {
          Stored::Int(i) => Some(i as usize),
          Stored::Number(num) => Some(num.value_of() as usize),
          _ => None,
        })
        .unwrap_or(0);
      // colortbl.sty:261 `\@rowc@lors`: under a `\rowcolors` every row steps colortbl's count `\rownum`
      // (`\global\advance\rownum\@ne`, from the `\global\rownum=\z@` of :238), so a row reads its own number
      // (`\number\rownum`, `\therownum`), as the binding's macro gives it where `\rownum` is no count.
      let in_outer_cell = matches!(lookup_value("tabular_row_colors_cell"), Some(Stored::Bool(true)));
      if !in_outer_cell
        && lookup_value("tabular_row_color_first").is_some()
        && let Some(rownum) = lookup_definition(&T_CS!("\\rownum"))?
        && rownum.is_register()
      {
        let n = i64::try_from(n).unwrap_or(i64::MAX);
        rownum.set_value(RegisterValue::Number(Number::new(n)), Some(Scope::Global), Vec::new())?;
      }
      if !in_outer_cell && if_condition(&T_CS!("\\if@rowcolors"))?.unwrap_or(false) {
        let first = match lookup_value("tabular_row_color_first") {
          Some(Stored::Number(num)) => num.value_of() as usize,
          _ => 1,
        };
        let odd = lookup_value("tabular_row_color_odd");
        let even = lookup_value("tabular_row_color_even");
        if n >= first {
          // Perl: $n % 2 ? $odd : $even — Perl row numbers are 1-based
          // Row 1 is odd, row 2 is even, etc.
          let bg_stored = if n % 2 == 1 { &odd } else { &even };
          if let Some(Stored::String(sym)) = bg_stored {
            let color_str = with(*sym, |s| s.to_string());
            if let Some(c) = Color::from_stored(&color_str) {
              merge_font(fontmap!(bg => c));
              let bg_hex = c.to_attribute();
              whatsit.set_property("background", Stored::String(pin(&bg_hex)));
            }
          } else {
            // Color is None (from \rowcolors1{}{}) — clear any inherited bg
            if let Some(font) = lookup_font()
              && font.get_background().is_some() {
                let mut cleared = (*font).clone();
                cleared.bg = None;
                assign_value("font", Stored::from(cleared), None);
              }
          }
        }
      } else {
        // \hiderowcolors: clear any inherited background from prior \rowcolor.
        // The alignment scope may carry font bg that cycling rows override but
        // non-cycling rows inherit. Clear it at the current scope.
        if let Some(font) = lookup_font()
          && font.get_background().is_some() {
            let mut cleared = (*font).clone();
            cleared.bg = None;
            assign_value("font", Stored::from(cleared), None);
          }
      }
      Ok(Vec::new())
    },
    reversion => "",
    properties => { Ok(stored_map!("alignmentSkippable" => true)) });
  RawTeX!(r"\let\@tabular@row@before@xcolor\lx@tabular@row@before@xcolor");

  // Perl xcolor L744-748: \rownum returns current row number from alignment. Kept as `\lx@xcolor@rownum`, which
  // `\rownum` is let to unless colortbl's count is already there: xcolor.sty defines no `\rownum` (colortbl.sty:269-274
  // does), so the colortbl binding knows this macro for the binding's own and allocates its count in its place
  // (`[table]`, any load order).
  def_macro(
    T_CS!("\\lx@xcolor@rownum"),
    None,
    Some(ExpansionBody::Closure(Rc::new(|_args: Vec<ArgWrap>| {
      match lookup_alignment() { Some(alignment) => {
        if let DigestedData::Alignment(cell) = alignment.data() {
          let row_num = cell.borrow().current_row_number();
          let num_str = row_num.to_string();
          let toks: Vec<Token> = num_str.chars().map(|c| {
            CharToken!(c)
          }).collect();
          Ok(Tokens::new(toks))
        } else {
          Ok(Tokens!(T_OTHER!("0")))
        }
      } _ => {
        Ok(Tokens!(T_OTHER!("0")))
      }}
    }))),
    None,
  )?;
  if !has_meaning(&T_CS!("\\rownum")) {
    Let!("\\rownum", "\\lx@xcolor@rownum");
  }

  // \rowcolor — only define stub if colortbl not loaded
  if !has_meaning(&T_CS!("\\rowcolor")) {
    DefPrimitive!("\\rowcolor[]{}", sub[(model_opt, spec)] {
      let model_str = model_opt.and_then(|m| xc_expand(m).ok()).map(|t| t.to_string());
      let spec_str = xc_expand(spec)?.to_string();
      let color = parse_xcolor(model_str.as_deref(), &spec_str, None);
      merge_font(fontmap!(bg => color));
      Ok(Vec::new())
    });
  }

  // \columncolor — only define stub if colortbl not loaded.
  // When colortbl IS loaded, its \columncolor definition handles \@setcellcolor.
  // xcolor's stub only sets font background, missing td attribute propagation.
  if !has_meaning(&T_CS!("\\columncolor")) {
    DefPrimitive!("\\columncolor[]{}", sub[(model_opt, spec)] {
      let model_str = model_opt.and_then(|m| xc_expand(m).ok()).map(|t| t.to_string());
      let spec_str = xc_expand(spec)?.to_string();
      let color = parse_xcolor(model_str.as_deref(), &spec_str, None);
      merge_font(fontmap!(bg => color));
      Ok(Vec::new())
    });
  }

  // TeX internals via RawTeX
  RawTeX!(r##"
\let\XC@bcolor\relax
\let\XC@mcolor\relax
\let\XC@ecolor\relax

\def\XC@append#1#2%
{\ifx#1\@undefined\def#1{#2}\else\ifx#1\relax\def#1{#2}\else
  \toks@\expandafter{#1#2}\edef#1{\the\toks@}\fi\fi}
\def\XC@let@cc#1{\expandafter\XC@let@Nc\csname#1\endcsname}
\providecommand*\@namelet[1]{\expandafter\XC@let@Nc\csname#1\endcsname}
\def\XC@let@Nc#1#2{\expandafter\let\expandafter#1\csname#2\endcsname}
\def\XC@let@cN#1{\expandafter\let\csname#1\endcsname}
\def\@namexdef#1{\expandafter\xdef\csname #1\endcsname}
\def\aftergroupdef#1#2%
 {\expandafter\endgroup\expandafter\def\expandafter#1\expandafter{#2}}
\def\aftergroupedef#1#2%
 {\edef\@@tmp{\def\noexpand#1{#2}}\expandafter\endgroup\@@tmp}
"##);

  // \XC@edef and \XC@mdef need special catcode handling — use RawTeX
  RawTeX!(r##"
\begingroup
\catcode`\!=13 \catcode`\:=13 \catcode`\-=13 \catcode`\+=13
\catcode`\;=13 \catcode`\/=13 \catcode`\"=13 \catcode`\>=13
\gdef\XC@edef#1#2%
 {\begingroup
  \ifnum\catcode`\!=13 \edef!{\string!}\fi
  \ifnum\catcode`\:=13 \edef:{\string:}\fi
  \ifnum\catcode`\-=13 \edef-{\string-}\fi
  \ifnum\catcode`\+=13 \edef+{\string+}\fi
  \ifnum\catcode`\;=13 \edef;{\string;}\fi
  \ifnum\catcode`\"=13 \edef"{\string"}\fi
  \ifnum\catcode`\>=13 \edef>{\string>}\fi
  \edef#1{#2}\@onelevel@sanitize#1\aftergroupdef#1#1}
\gdef\XC@mdef#1#2%
 {\begingroup
  \ifnum\catcode`\/=13 \edef/{\string/}\fi
  \ifnum\catcode`\:=13 \edef:{\string:}\fi
  \edef#1{#2}\@onelevel@sanitize#1\aftergroupdef#1#1}
\endgroup
\def\XC@sdef#1#2{\edef#1{#2}\@onelevel@sanitize#1}
\def\@ifxempty#1{\@@ifxempty#1\@@ifxempty\XC@@}
\def\@@ifxempty#1#2\XC@@
 {\ifx#1\@@ifxempty
  \expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi}
\def\XC@getcolor#1#2{\XC@getcolor@#1\XC@@#2}
\def\XC@getcolor@#1#2\XC@@{\@ifxempty{#2}{\expandafter\XC@getc@l@r#1\XC@@{#1}}{\XC@getc@lor#1#2\XC@@}}
\def\XC@getc@l@r#1#2\XC@@#3#4{\ifx#1\xcolor@\def#4{#1#2}\else\XC@getcolor@name{#3}#4\fi}
\def\XC@getcolor@name#1{\extractcolorspec{#1}\XC@@lxtmp\expandafter\XC@getcolor@lx\XC@@lxtmp}
\def\XC@getc@lor#1#2\XC@@#3{\ifx#1\xcolor@\def#3{#1#2}\else\ifx#1[\XC@getcolor@lxmodel#1#2\XC@@#3\else\XC@getcolor@name{#1#2}#3\fi\fi}
\def\XC@getcolor@lxmodel[#1]#2\XC@@#3{\edef#3{\noexpand\xcolor@{}{#2}{#1}{#2}}}
\def\XC@getcolor@lx#1#2#3{\edef#3{\noexpand\xcolor@{}{#2}{#1}{#2}}}
\def\XC@undeclaredcolor#1#2{\color[#1]{#2}}
\def\XC@usecolor#1{}
\let\pst@getcolor\XC@getcolor
\let\pst@usecolor\XC@usecolor
"##);

  // xcolor's internal colour API, with THIS binding's colour model behind it
  // xcolor.sty:1373-1390 expands an argument of one token once, to see whether it is a spec `\pst@getcolor` stored
  // (pst-plot.tex:2385 `linecolor=\psk@xsubtickcolor`), else takes the token for a name, and dispatches on the FIRST token of the argument: an
  // `\xcolor@` token is a resolved spec (kept), a leading `[` is a
  // model-prefixed `[model]{spec}` (parsed directly, `\@undeclaredcolor`), and
  // only a bare name goes through the declared-colour lookup. Batch 56al: the
  // `[` case had been handed to `\extractcolorspec` as a colour NAME
  // (pst-3dplot.tex:245 `SegmentColor={[cmyk]{0.2,0.6,1,0}}` via pstricks.sty:155
  // `\let\pst@getcolor\XC@getcolor`; witness neoschool-fr).
  // (xcolor.sty:1373-1396 `\XC@getcolor{spec}\cs` leaves `\cs` =
  // `\xcolor@{}{<driver>}{<model>}{<spec>}` = `\XC@current@color`, produced
  // by :786 `\XC@undeclaredcolor{model}{spec}`, which also SETS the colour;
  // `\XC@usecolor` emits driver code). Announcing an xcolor version
  // (`\ProvidesPackage` above) means supplying this contract: lua-ul.sty:82-100
  // switches to it whenever `\XC@getcolor` exists (`\XC@getcolor{#1}\l_tmpa_tl`,
  // strips the leading `\xcolor@{}{drv}`, later `\XC@undeclaredcolor{model}{spec}`)
  // — a `\XC@getcolor` with a private shape and no `\XC@undeclaredcolor` broke
  // every lua-ul document (gckanbun kanshi/whole-vert samples, sweep 50); pstricks
  // aliases `\pst@getcolor` to it (pstricks.sty:150-156). Guard:
  // `perfect_kernel_batch56::xcolor_internal_api_matches_the_real_contract`.
  // XC@strip@comma, XC@replace, XC@type
  RawTeX!(r##"
\def\XC@strip@comma#1,#2%
 {\ifx,#2%
    #1\expandafter\remove@to@nnil\else#1 \expandafter\XC@strip@comma\fi
  #2}
"##);

  // Use begingroup/endgroup with catcode Q=3 for XC@replace
  RawTeX!(r##"
{\catcode`Q=3
 \gdef\XC@replace#1#2#3%
  {\begingroup
   \def\XC@repl@ce##1#2##2Q##3%
    {\@ifxempty{##2}{\XC@r@pl@ce##1Q}{\XC@repl@ce##1##3##2Q{##3}}}%
   \def\XC@r@pl@ce##1\@empty Q%
    {\expandafter\endgroup\expandafter\def\expandafter#1\expandafter{##1}}%
   \expandafter\XC@repl@ce\expandafter\@empty #1\@empty#2Q{#3}}
}
"##);

  RawTeX!(r##"
\def\XC@type#1%
 {\expandafter\expandafter\expandafter\XC@typ@
  \csname\string\color@#1\endcsname\@empty\@empty\@empty\XC@@}
\def\XC@typ@#1#2#3#4\XC@@
 {\ifx#1\relax 0\else
    \ifx#1\xcolor@
      \ifx$#2$%
        \ifx$#3$4\else3\fi\@gobbletwo
      \else2\fi\@gobbletwo
    \else1\fi
  \fi}
"##);

  // testcolors environment and \testcolor
  DefMacro!("\\testcolor", "\\@testopt{\\@testcolor}{}");

  RawTeX!(r##"
\newenvironment*{testcolors}[1][rgb,cmyk,hsb,HTML,gray]%
 {\let\@@nam\@empty\count@\z@
  \@for\@@tmp:=#1\do
    {\advance\count@\@ne
     \XC@sdef\@@tmp{\@@tmp}\edef\@@nam{\@@nam{\@@tmp}}}%
  \edef\@@num{\the\count@}%
  \def\XC@@gt{\textgreater}\def\@@tmp{OT1}%
  \ifx\f@encoding\@@tmp
    \@expandtwoargs\in@{,\f@family,}{,cmtt,pcr,}%
    \ifin@\def\XC@@gt{>}\fi
  \fi
  \def\XC@@xcp@{-1}\ifnum\XC@tracing>1 \def\XC@tracing{1}\fi
  \def\@testcolor[##1]##2%
   {\XC@mdef\@@mod{##1}\XC@edef\@@clr{##2}%
    \ifx\@@mod\@empty
      \let\@@arg\@@clr\XC@replace\@@arg>\XC@@gt\else
      \edef\@@arg{[\@@mod]{\@@clr}}\XC@definecolor[]{*}\@@mod\@@clr
      \def\@@clr{*}\fi
    \XC@append\@@arg{&}\extractcolorspecs\@@clr\@@mod\@@clr
    \@testc@lor}%
  \def\@testc@lor
   {\count@\z@
    \expandafter\@tfor\expandafter\@@tmp\expandafter:\expandafter=\@@nam\do
     {\ifx\@@clr\@empty
        \edef\@@cmd{\noexpand\textbf{\@@tmp}}%
      \else
        \convertcolorspec\@@mod\@@clr\@@tmp\@@cmd
        \edef\@@cmd
         {\noexpand\@testc@l@r{\@@tmp}{\@@cmd}%
          \ifx\@@mod\@@tmp\noexpand\underline\fi
          {\expandafter\XC@strip@comma\@@cmd,,\@nnil}}%
      \fi
      \expandafter\XC@append\expandafter\@@arg\expandafter{\@@cmd}%
      \advance\count@\@ne
      \ifnum\count@=\@@num\XC@append\@@arg{\\}\else\XC@append\@@arg{&}\fi}%
    \@@arg}%
  \def\@testc@l@r##1##2%
   {\fboxsep\z@\fbox{\colorbox[##1]{##2}{\phantom{XX}}} }%
  \tabular{@{}l*{\@@num}{l}@{}}%
  \def\@@arg{\textbf{color}& }\let\@@clr\@empty\@testc@lor}%
 {\endtabular\ignorespacesafterend}
"##);

  //========================
  // xcolor.sty:265 reads its options with `\ProcessKeyOptions`: `\@curroptions` stays as it was.
  ProcessKeyOptions!();

  // Real xcolor v3.02+ (TL2024) processes options as PERSISTENT l3 keys, so
  // `\usepackage{xcolor}` followed by `\usepackage[table]{xcolor}` raises no
  // option clash — the repeat load processes the new `table` key and loads
  // colortbl (`table .code = {\AddToHook{package/xcolor/after}
  // {\RequirePackage{colortbl}}}`). The keys are xcolor's alone, so the handler keeps
  // a name of its own, `\lx@repeat@xcolor@<opt>`, which the loader's repeat-load recovery
  // (`apply_repeat_options`, OXIDIZED_DESIGN #43) digests for options the first load
  // didn't have; a `\ds@table` would be any later package's option `table`, its
  // `\DeclareOption*` never run (ndsu-thesis-2022's `\usepackage[figure,table]{totalcount}`,
  // `\iftotaltables` undefined; guard `perfect_kernel_batchm3::a_repeat_option_of_xcolor_is_xcolors_alone`).
  // Witness 2605.00310 (\cellcolor via `[table]` on a second \usepackage).
  DefMacro!("\\lx@repeat@xcolor@table", "\\RequirePackage{colortbl}");
  // Likewise the colour-name sets (xcolor.sty:171-193 `\XC@declarenames`: each
  // is a key whose code inputs its `.def` after the load, first or repeated).
  // `\usepackage[dvipsnames]{xcolor}` after tcolorbox had loaded xcolor dropped
  // the option, so tikz's `\fill[Maroon]` found no `\color@Maroon`
  // (arXiv 2605.28926: `/tikz/Maroon` unknown key, Fatal; Perl the same).
  DefPrimitive!("\\lx@xcolor@names{}", sub[(file)] {
    let file = file.to_string();
    InputDefinitions!(&file, extension => Some(Cow::Borrowed("def")));
  });
  for (option, file) in [
    ("dvipsnames", "dvipsnam"), ("dvipsnames*", "dvipsnam"),
    ("svgnames", "svgnam"), ("svgnames*", "svgnam"),
    ("x11names", "x11nam"), ("x11names*", "x11nam"),
  ] {
    let mut body = vec![T_CS!("\\lx@xcolor@names"), T_BEGIN!()];
    body.extend(ExplodeText!(file));
    body.push(T_END!());
    def_macro(T_CS!(s!("\\lx@repeat@xcolor@{option}")), None, Tokens::new(body), None)?;
  }
});

/// Perl: sub defineColors — define colors from "name=from,name=from,..." pairs
fn define_colors_impl(id_pairs: &str, if_undef: bool) -> Result<()> {
  for pair in id_pairs.split(',') {
    let pair = pair.trim();
    if pair.is_empty() {
      continue;
    }
    let (name, from) = if let Some(eq_pos) = pair.find('=') {
      (pair[..eq_pos].trim(), pair[eq_pos + 1..].trim())
    } else {
      (pair, pair)
    };
    if if_undef {
      let key = color_sty::color_key(name);
      if with_value(&key, |v| v.is_some()) {
        continue;
      }
    }
    let from_key = color_sty::color_key(from);
    if let Some(stored) = lookup_value(&from_key) {
      assign_value(&color_sty::color_key(name), stored, None);
      // Also copy the \color@name macro via Let
      let from_cs = T_CS!(s!("\\color@{from}"));
      let to_cs = T_CS!(s!("\\color@{name}"));
      if lookup_definition(&from_cs)?.is_some() {
        let_i(&to_cs, &from_cs, None);
      }
    }
  }
  Ok(())
}
