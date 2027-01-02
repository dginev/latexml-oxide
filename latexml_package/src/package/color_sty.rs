use latexml_core::{
  common::{
    color::{self, Color, color_from_model_spec, is_core_model},
    error::emit_error,
  },
  definition::ExpansionBody,
};

use crate::prelude::*;

/// Perl-faithful spec trim (color.sty.ltxml ParseColor L36-39): strip ONE
/// balanced outer `{…}` pair — only when the spec both starts with `{` AND
/// ends with `}` — then whitespace. The former `trim_matches('{','}')`
/// stripped any number of braces from EITHER end independently, so a color
/// NAME whose mangled form ends in `}` (T1 active `é` → `…\lx@applyaccent…{e}`,
/// witness couleurs-fr-doc `xFuchsiaFoncé`) lost its tail at LOOKUP while the
/// DEFINE side stored it intact — a define/lookup key asymmetry. Both sides
/// must be the same pure function of the name tokens.
pub(crate) fn trim_color_spec(spec: &str) -> &str {
  let spec = spec.trim();
  if spec.len() >= 2 && spec.starts_with('{') && spec.ends_with('}') {
    spec[1..spec.len() - 1].trim()
  } else {
    spec
  }
}

/// Parse a color from an optional model name and a spec string.
/// If model is given, constructs the Color directly.
/// If no model, looks up the named color from state.
/// Perl: ParseColor($model, $spec) in color.sty.ltxml
pub fn parse_color(model: Option<&str>, spec: &str) -> Color {
  let spec = trim_color_spec(spec);
  // Under xcolor, a model is xcolor's to read (xcolor.sty.ltxml ParseXColor): its
  // derived models (`HTML`, `RGB`, `Gray`, …) are no unknown model here (nicematrix
  // `\cellcolor[HTML]{…}` in a `\CodeBefore`: the nicematrix manual, 64zf review probe col/nm.tex).
  if let Some(model) = model
    && !model.trim().is_empty()
    && package_loaded("xcolor")
  {
    return xcolor_sty::parse_xcolor(Some(model), spec, None);
  }
  if let Some(model) = model {
    // `RGB`, components 0-255, is no `rgb`: every driver file defines it (pdftex.def:50 `\color@RGB`; 2409.15259).
    if model.trim() == "RGB" {
      return xcolor_sty::convert_extended_to_core("RGB", spec);
    }
    let model_lc = model.to_lowercase();
    if model_lc == "named" {
      let key = format!("named_{spec}");
      // The `named` color model's values are the dvips predefined colors
      // (Red, Green, RubineRed, …) defined in dvipsnam.def via
      // `\DefineNamedColor`. color.sty only loads dvipsnam.def when its
      // `dvips`/`dvipsnames` *option* is processed — but if `color` was
      // already pulled in earlier without that option (e.g. our hyperref
      // binding's unconditional `RequirePackage("color")`), a later
      // `\usepackage[dvips]{color}` is a no-op and the option never fires,
      // leaving `named_Red` undefined. Since the `named` model inherently
      // means a dvips named color, lazily load dvipsnam.def on first miss.
      // Perl reaches the same end-state (it loads dvipsnam for this paper);
      // witness 2005.01533 (revtex4-2 → hyperref preloads color →
      // `\definecolor{red}{named}{Red}` → `named_Red` undefined).
      if lookup_value(&color_key(&key)).is_none() {
        load_dvips_names();
      }
      return lookup_color_obj(&key);
    }
    // color.sty.ltxml:44 `Color($model, …)`, whose constructor reports a model
    // that is neither core nor derived (Color.pm:59-61); the recovery is Black,
    // as LaTeX's "Undefined color model" leaves the current color alone. A package's
    // driver model is known (`driver_color_model`): the alternate its binding gives,
    // else no colour, said by a Warning.
    if driver_color_model(model) {
      let spec_tokens = mouth::tokenize_internal(TeXString::assembled(spec.to_string()));
      if let Ok(Some((alternate, alternate_spec))) = driver_alternate_color(model, &spec_tokens) {
        return parse_color(Some(&alternate), &alternate_spec);
      }
      report_unconverted_model(model.trim());
    } else if !is_core_model(&model_lc) {
      report_unrecognized_model(&model_lc);
    }
    color_from_model_spec(&model_lc, spec)
  } else {
    lookup_color_obj(spec)
  }
}

/// Reads dvipsnam.def once, at a colour's first use, which may be in a group: its 68 colours are defined globally (as the
/// preamble's read, color.sty:59, :82, :152), one the document has defined since kept (`\DefineNamedColor`). Witnesses
/// 1705.06183 (plain names); 1209.4959, 1607.04954, 2003.09587, hep-ph0009352, hep-ph0101261 (`named`).
fn load_dvips_names() {
  assign_value("color_force_global", true, Some(Scope::Global));
  let _ = input_definitions("dvipsnam", InputDefinitionOptions {
    extension: Some(Cow::Borrowed("def")),
    noerror: true,
    ..InputDefinitionOptions::default()
  });
  assign_value("color_force_global", false, Some(Scope::Global));
}

/// Defines `name`; in the late read ([`load_dvips_names`]) a colour the document has defined stays, perhaps for the
/// current group only, and dvips' own value waits under `dvips_<name>` for a miss after it ([`lookup_color_obj`]).
fn def_dvips_color(name: &str, color: &Color) -> Result<()> {
  if lookup_bool("color_force_global") && has_value(&color_key(name)) {
    def_color(&s!("dvips_{name}"), color, None)
  } else {
    def_color(name, color, None)
  }
}

/// Is `model` none of LaTeXML's colour models but one a package's driver code defines, `\color@<model>` (color.sty:118's
/// test of a model, `\@ifundefined{color@#2}`; spotcolor.sty:71)?
fn driver_color_model(model: &str) -> bool {
  let model_lc = model.trim().to_lowercase();
  !model_lc.is_empty()
    && model_lc != "named"
    && !is_core_model(&model_lc)
    && !package_loaded("xcolor")
    && has_meaning(&T_CS!(s!("\\color@{}", model.trim())))
}

/// The alternate colour, as a model and a spec, that a driver model's binding gives for `spec`: its
/// `\lx@color@alternate@<model>{<spec>}` expands to `{<model>}{<spec>}`, or to nothing when it has none (the
/// spotcolor binding: the CMYK of the spot colour's `\AddSpotColor`, spotcolor.sty:31-41).
fn driver_alternate_color(model: &str, spec: &Tokens) -> Result<Option<(String, String)>> {
  let alternate = T_CS!(s!("\\lx@color@alternate@{}", model.trim()));
  if !has_meaning(&alternate) {
    return Ok(None);
  }
  let mut call = vec![alternate, T_BEGIN!()];
  call.extend(spec.unlist_ref().iter().copied());
  call.push(T_END!());
  let expanded = do_expand(Tokens::new(call))?;
  let mut groups: Vec<String> = Vec::new();
  let (mut depth, mut group) = (0usize, String::new());
  for t in expanded.unlist_ref() {
    match t.get_catcode() {
      Catcode::BEGIN => {
        if depth > 0 {
          group.push('{');
        }
        depth += 1;
      },
      Catcode::END => {
        depth = depth.saturating_sub(1);
        if depth == 0 {
          groups.push(std::mem::take(&mut group));
        } else {
          group.push('}');
        }
      },
      _ if depth > 0 => t.with_str(|s| group.push_str(s)),
      _ => {},
    }
  }
  Ok(match groups.as_slice() {
    [model, spec] if !model.trim().is_empty() => {
      Some((model.trim().to_string(), spec.trim().to_string()))
    },
    _ => None,
  })
}

/// Perl Color.pm:61 `Error('unexpected', $model, undef, "Unrecognized color
/// model '$model'")`, raised by `Color::new` for a model that is neither core
/// nor registered by `DefColorModel`.
pub(crate) fn report_unrecognized_model(model: &str) {
  // `emit_error` (no `Error!`: the callers return a `Color`), with the locator.
  emit_error(
    "unexpected",
    model,
    &latexml_core::generate_message!(format!("Unrecognized color model '{model}'")),
  );
}

/// The empty box a text colour leaves, reverting to `\color[rgb]{r,g,b}` for the `tex` attribute.
pub(crate) fn color_box(color: &Color) -> Result<Digested> {
  let rgb = color.to_rgb();
  let comps = rgb
    .components()
    .iter()
    .map(|c| {
      let v = (*c * 10000.0).round() / 10000.0;
      if v == v.floor() {
        format!("{}", v as i64)
      } else {
        format!("{v}")
      }
    })
    .collect::<Vec<_>>()
    .join(",");
  colour_command_box("\\lx@color", "\\color", Some("rgb"), &comps)
}

/// The empty box a background leaves, reverting to the `\pagecolor[model]{spec}` of the real packages.
pub(crate) fn pagecolor_box(model: Option<&str>, spec: &str) -> Result<Digested> {
  colour_command_box("\\lx@pagecolor", "\\pagecolor", model, spec)
}

/// An empty box reverting to `user[model]{spec}`, its arguments written by the signature of `ours`: the document's own
/// command may have another (beamer's `\color` reads an `<overlay>`, pagecolor.sty's `\pagecolor` no model).
fn colour_command_box(ours: &str, user: &str, model: Option<&str>, spec: &str) -> Result<Digested> {
  let mut reversion = Invocation!(T_CS!(ours), vec![
    model.map(|model| Tokens::from(T_OTHER!(model))),
    Some(Tokens::from(T_OTHER!(spec)))
  ])
  .unlist();
  reversion[0] = T_CS!(user);
  Ok(Digested::from(Tbox::new(
    pin!(""),
    None,
    None,
    Tokens::new(reversion),
    SymHashMap::default(),
  )))
}

/// A model raw code defines (xcolor's `\XC@mod@<model>`, xcolor.sty:565; color's `\color@<model>`, color.sty:118) is
/// known, as pdflatex takes it, and LaTeXML has no conversion for it: colorspace.sty's `\definecolorspace` models
/// (:316, :325, :335, :346) and its `&spot` (:59), whose tint transforms only the PDF driver computes. The words stay
/// and the colour is lost (the recovery is black), so say so: one counted `Warning:color_model:<model>` per model, in
/// a global state value, so a repeat in a title or a heading stays quiet and a rehearsal's rollback takes it back with
/// its record. KNOWN_PERL_ERRORS #958. Perl errs on every use (Color.pm:59-61).
pub(crate) fn report_unconverted_model(model: &str) {
  let reported = s!("color_model_reported_{model}");
  if !lookup_bool(&reported) {
    assign_value(&reported, true, Some(Scope::Global));
    Warn!(
      "color_model",
      model,
      s!(
        "The color model '{model}' is defined by raw code and has no conversion here; its colors are not rendered (black)"
      )
    );
  }
}

/// Parse xcolor's color-algebra `!` operator. Supports:
///   * `<color>!<pct>`            → mix(<color>, pct%, white)
///   * `<color>!<pct>!<color2>`   → mix(<color>, pct%, <color2>)
///   * chained `c1!p1!c2!p2!c3`   → left-to-right reduction
///
/// Returns Some(Color) if `name` contains `!` and parses cleanly,
/// else None (caller treats `name` as a plain named color).
fn try_color_algebra(name: &str) -> Option<Color> {
  if !name.contains('!') || is_declared_color(name) {
    return None;
  }
  let parts: Vec<&str> = name.split('!').map(str::trim).collect();
  if parts.len() < 2 || parts[0].is_empty() {
    return None;
  }
  let mut current = lookup_color_obj_no_algebra(parts[0]);
  let mut i = 1;
  while i < parts.len() {
    let pct_str = parts[i];
    let pct: f64 = pct_str.parse().ok()?;
    let pct_frac = (pct / 100.0).clamp(0.0, 1.0);
    let other =
      if i + 1 < parts.len() && !parts[i + 1].is_empty() && parts[i + 1].parse::<f64>().is_err() {
        let o = lookup_color_obj_no_algebra(parts[i + 1]);
        i += 2;
        o
      } else {
        i += 1;
        color::WHITE
      };
    // xcolor `c!p!c2` = p% of c mixed with (100-p)% of c2 (`c!p` alone → c2=white).
    // `Color::mix(self, other, fraction)` = fraction*self + (1-fraction)*other, i.e.
    // fraction IS the weight of `self` (=c) — which is exactly xcolor's `p`. So pass
    // pct_frac directly: `blue!15` → 15% blue + 85% white (light), not 85% blue.
    current = current.mix(&other, pct_frac);
  }
  Some(current)
}

/// Look up a named color from state WITHOUT trying xcolor's `!` algebra.
/// Used as the recursive base case from `try_color_algebra` to avoid
/// infinite descent when neither half of a `!` expression is a base
/// named color.
/// The state key of a named color (one spelling per name: `Tokens`' Display
/// is the token→string boundary that normalizes it).
pub fn color_key(name: &str) -> String { s!("color_{}", name.trim()) }

/// Whether a colour of exactly this name is defined, `!` and all (`\definecolor{pearDark!20}{…}`, 2409.15259, 1908.11728).
pub fn is_declared_color(name: &str) -> bool {
  has_value(&color_key(name)) || is_defined_token(&T_CS!(s!("\\\\color@{}", name.trim())))
}

fn lookup_color_obj_no_algebra(name: &str) -> Color {
  let name = name.trim();
  if name.is_empty() {
    return color::BLACK;
  }
  let key = color_key(name);
  match lookup_value(&key) {
    Some(Stored::String(sym)) => {
      let stored_str = with(sym, |s| s.to_string());
      Color::from_stored(&stored_str).unwrap_or(color::BLACK)
    },
    _ => color::BLACK,
  }
}

/// Look up a named color from state, returning a Color object.
/// Perl: LookupColor($name) in Package.pm
pub fn lookup_color_obj(name: &str) -> Color {
  // Empty or whitespace-only name: silently return BLACK (expression-decode
  // paths invoke us with `""` or `" "` when parsing malformed input; no
  // error needed here because the decoder already surfaces its own).
  if name.trim().is_empty() {
    return color::BLACK;
  }
  // xcolor color algebra: `red!20`, `red!20!blue`, etc. Try this first
  // before falling through to the named-color table. Witness 2311.09262
  // (\sethlcolor{red!20}\hl{...} pattern in tables).
  if let Some(mixed) = try_color_algebra(name) {
    return mixed;
  }
  let key = color_key(name);
  match lookup_value(&key) {
    Some(Stored::String(sym)) => {
      let stored_str = with(sym, |s| s.to_string());
      Color::from_stored(&stored_str).unwrap_or_else(|| {
        Info!("undefined", name, &s!("color '{}' is undefined...", name));
        color::BLACK
      })
    },
    _ => {
      // Lazy-load the dvips named colors (Blue, Purple, Red, RubineRed, …) on
      // first miss. The user's `\usepackage[usenames,dvipsnames]{color}` can be
      // a no-op when `color` was already pulled in WITHOUT those options
      // (hyperref's eager `RequirePackage("color")` for the colorlinks cluster
      // loads it first), so the options never fire and the dvips names stay
      // undefined → `\color{Blue}` inside e.g. `\lstset{keywordstyle=…}` errors.
      // Activate `usenames` (so `\DefineNamedColor` ALSO exposes the plain name)
      // + load dvipsnam.def ONCE, then re-look-up. Same end-state Perl reaches:
      // its hyperref does NOT preload color, so the user's option-bearing load
      // wins. Witness 1705.06183 (revtex4-1 + hyperref + `\lstset{…\color{Blue}}`).
      // The `named`-model path (parse_color above) already does the analogous
      // lazy-load; this covers the plain `\color{Blue}` (no model) path.
      // dvipsnam.def is a list of `\DefineNamedColor`s: read it only once a colour package defined that.
      if !lookup_bool("color_dvipsnam_lazy_loaded")
        && is_defined_token(&T_CS!("\\DefineNamedColor"))
      {
        assign_value("color_dvipsnam_lazy_loaded", true, Some(Scope::Global));
        assign_value("color_usenames_active", true, Some(Scope::Global));
        load_dvips_names();
      }
      for key in [&key, &color_key(&s!("dvips_{name}"))] {
        if let Some(Stored::String(sym)) = lookup_value(key)
          && let Some(c) = with(sym, Color::from_stored)
        {
          return c;
        }
      }
      // Raw-interop fallback: real xcolor stores colors as
      // `\csname\string\color@<name>\endcsname` → `\xcolor@{}{}{<model>}{<spec>}`,
      // and raw packages create colors by defining that macro DIRECTLY —
      // ydoc-desc.sty L22-24 defines `\color@none` = `\xcolor@{}{}{}{}` (an
      // intentionally EMPTY color, so `\colorlet{cls}{none}` "uncolors")
      // — the `wisdom_latexml_reimpl_internal_name_mismatch` shape. Read the
      // raw storage before assuming Black (5-bundle `'none'` cluster,
      // macros2e/ydoc family; real pdflatex is clean on these docs).
      let storage_cs = T_CS!(s!("\\\\color@{name}"));
      // The REPLACEMENT TEXT, not an expansion: `\xcolor@` is a real macro
      // (xcolor.sty:603 `\def\xcolor@#1#2#3#4{#2}`, the "type" slot), so
      // `do_expand` collapsed the payload to `#2` = "" and the textual guard
      // below fell through to "Can't find color named 'none'" (iodhbwm 147
      // errors, ydoc-desc.sty:22; Perl identical). Guard:
      // `perfect_kernel_batch54::xcolor_storage_macro_is_read_as_a_body`.
      if let Ok(Some(defn)) = lookup_definition(&storage_cs)
        && let Some(ExpansionBody::Tokens(payload)) = defn.get_expansion()
      {
        // Payload shape: `\xcolor@ {}{}{<model>}{<spec>}` — grab the last
        // two braced groups textually.
        let text = payload.to_string();
        let parts: Vec<&str> = text.split('{').collect();
        if parts.len() >= 5 {
          let model = parts[parts.len() - 2].trim_end_matches('}').trim();
          let spec = parts[parts.len() - 1].trim_end_matches('}').trim();
          if model.is_empty() && spec.is_empty() {
            // Empty color = "no color": inherit (render as default ink),
            // silently — matching real xcolor's behavior for this storage.
            return color::BLACK;
          }
          // A model raw code defined is read as any other: colorspace.sty:78's spot colours are stored
          // `\xcolor@{}{/&<name> cs …}{&spot}{1}` (a `\definespotcolor` in a group leaves only that behind), and
          // their colour is lost with a Warning, not silently (`report_unconverted_model`). Any other model keeps this
          // read: a payload saying `named` would come back here through `lookup_color_obj`, and one no code defined
          // (`{foo}{1}`) has its PDF literal for pdflatex and no Error (the review of M2 r2's `rawstore`).
          return if model != "named" && is_defined_token(&T_CS!(s!("\\XC@mod@{model}"))) {
            xcolor_sty::parse_xcolor(Some(model), spec, None)
          } else {
            color_from_model_spec(model, spec)
          };
        }
      }
      // Perl color.sty.ltxml L50-53:
      //   AssignValue('color_'.$spec => Black);
      //   Error('unexpected', $spec, $STATE->getStomach,
      //     "Can't find color named '$spec'; assuming Black");
      // Persist Black under this name so subsequent lookups resolve it
      // without repeating the diagnostic, then surface an Error-status
      // diagnostic. We inline the bookkeeping from the `Error!` macro
      // because that macro is return-based (`Fatal!` at threshold) and
      // `lookup_color_obj` returns `Color`, not `Result<Color>`.
      assign_value(
        &color_key(name),
        Stored::String(pin(color::BLACK.to_stored())),
        None,
      );
      emit_error(
        "unexpected",
        name,
        &latexml_core::generate_message!(format!(
          "Can't find color named '{name}'; assuming Black"
        )),
      );
      color::BLACK
    },
  }
}

/// Look up a named color from state. Returns hex string.
/// Perl: LookupColor($name) in Package.pm
pub fn lookup_color(name: &str) -> String { lookup_color_obj(name).to_attribute() }

/// color.sty's default colours (Perl color.sty.ltxml L136-145).
const BASE_COLORS: [(&str, &str, &str); 8] = [
  ("black", "rgb", "0,0,0"),
  ("white", "rgb", "1,1,1"),
  ("red", "rgb", "1,0,0"),
  ("green", "rgb", "0,1,0"),
  ("blue", "rgb", "0,0,1"),
  ("cyan", "cmyk", "1,0,0,0"),
  ("magenta", "cmyk", "0,1,0,0"),
  ("yellow", "cmyk", "0,0,1,0"),
];

/// A font's colour by name (Font.pm `merge`'s `color`/`background`, a binding's `MergeFont`): [`lookup_color_obj`],
/// and with no colour package loaded a base name is color.sty's colour of that name (Perl keeps the name, 0 E).
pub fn lookup_font_color(name: &str) -> Color {
  let base = BASE_COLORS.iter().find(|(base, ..)| *base == name.trim());
  match base {
    Some((_, model, spec)) if lookup_value(&color_key(name)).is_none() => {
      color_from_model_spec(model, spec)
    },
    _ => lookup_color_obj(name),
  }
}

LoadDefinitions!({
  // color.sty:26 `\newif\ifcolors@ \colors@true` (the `monochrome` option
  // clears it): raw packages test it (beamer themes under the luatex profile:
  // neoschool, beamerthemeCelestia). The binding stands in for color.sty.
  RawTeX!(r"\newif\ifcolors@ \colors@true");

  //======================================================================
  // Ignorable options (mostly drivers)
  for option in &[
    "monochrome",
    "debugshow",
    "dvipdf",
    "dvipdfm",
    "dvipdfmx",
    "pdftex",
    "xetex",
    "dvipsone",
    "dviwindo",
    "emtex",
    "dviwin",
    "textures",
    "pctexps",
    "pctexwin",
    "pctexhp",
    "pctex32",
    "truetex",
    "tcidvi",
    "vtex",
    "nodvipsnames",
  ] {
    DeclareOption!(option, None);
  }
  // `usenames` makes `\DefineNamedColor` ALSO expose the color under
  // the plain name (no `named_` prefix), so `\color{Blue}` after
  // `\usepackage[usenames,dvipsnames]{color}` resolves to the
  // dvipsnam.def-loaded `Blue`. LaTeX color.sty L84-87 implements this
  // by redefining `\c@lor@usename` to actually register the lookup; we
  // emulate by setting a flag the `\DefineNamedColor` primitive
  // honors. Mirrors Perl `color.sty.ltxml` (which silently relied on
  // the listings.sty option-deferral path; this is the more direct
  // fix). Driver: 1205.2217 (`\lstset{keywordstyle=...\color{Blue}}`
  // 16 × `unexpected:Blue` → 0 errors).
  DeclareOption!("usenames", {
    assign_value("color_usenames_active", true, Some(Scope::Global));
  });
  // Options that want the dvipsnam definitions
  for option in &["dvips", "xdvi", "oztex", "dvipsnames"] {
    DeclareOption!(*option, {
      // Defer to xcolor when it is the driving package: xcolor requires us and
      // then loads dvipsnam.def into ITS color DB. Loading here first would win
      // the input_definitions load-dedup and leave xcolor's DB without the dvips
      // names (see xcolor_sty.rs `xcolor_driving`; witness 2405.04517). Stays
      // eager for a standalone `\usepackage[dvipsnames]{color}` (flag unset).
      if !lookup_bool("xcolor_driving") {
        InputDefinitions!("dvipsnam", extension => Some(Cow::Borrowed("def")));
      }
    });
  }

  //======================================================================
  // \definecolor{name}{model}{spec}
  // Perl L59-63:
  //   ($name, $model, $spec) = map { $_ && Expand($_) } $name, $model, $spec;
  //   DefColor(ToString($name), ParseColor($model, $spec));
  //   Box(undef, undef, undef,
  //       Invocation(T_CS('\definecolor'), $name, $model, $spec));
  DefPrimitive!("\\definecolor{}{}{}", sub[(name, model, spec)] {
    let name_expanded = do_expand(name)?;
    let model_expanded = do_expand(model)?;
    let spec_expanded = do_expand(spec)?;
    let name_str = name_expanded.to_string();
    let model_str = model_expanded.to_string();
    let spec_str = spec_expanded.to_string();
    // color.sty:117-122 accepts any model whose driver macro `\color@<model>` exists, as a package defines one for its
    // own model (spotcolor.sty:71 `\color@spotcolor`): such a colour is the driver's, which LaTeXML does not render, so
    // the name keeps the colour it had (ieeeaccess.cls:131 `\definecolor{accessblue}{spotcolor}{PANTONE3015C,1.0}` after
    // the binding's CMYK `accessblue`; 2007.03025, 2009.04554, 2011.07807, 2209.03883, 2209.12464, 2609.20467). Perl
    // Color.pm:61 errs (KNOWN_PERL_ERRORS #958).
    if driver_color_model(&model_str) {
      if has_value(&color_key(&name_str)) {
        Info!("color", model_str, s!("Color {name_str} of the driver's model '{model_str}' is not rendered; its earlier definition stands"));
      } else {
        // (a name defined first here: the driver's alternate where its binding gives one, else black, which loses it)
        let color = match driver_alternate_color(&model_str, &spec_expanded)? {
          Some((model, spec)) => {
            Info!("color", model_str, s!("Color {name_str} of the driver's model '{model_str}' is not rendered; defined as its alternate {model} {spec}"));
            parse_color(Some(&model), &spec)
          },
          None => {
            report_unconverted_model(model_str.trim());
            color::BLACK
          },
        };
        def_color(&name_str, &color, None)?;
      }
      let reversion_tokens = Invocation!("\\definecolor",
        vec![Some(name_expanded), Some(model_expanded), Some(spec_expanded)]);
      return Ok(vec![Digested::from(Tbox::new(pin!(""), None, None,
        reversion_tokens, SymHashMap::default()))]);
    }
    // Use parse_color to handle all models including "named" lookups
    let color = parse_color(Some(&model_str), &spec_str);
    def_color(&name_str, &color, None)?;
    // Perl L63: Box with reversion Invocation so \definecolor round-trips
    // into tex= attributes.
    let reversion_tokens = Invocation!("\\definecolor",
      vec![Some(name_expanded), Some(model_expanded), Some(spec_expanded)]);
    Ok(vec![Digested::from(Tbox::new(pin!(""), None, None,
      reversion_tokens, SymHashMap::default()))])
  });

  // \DefineNamedColor{dmodel}{name}{model}{spec}
  // Perl L69-73:
  //   ($dmodel, $name, $model, $spec) = map { $_ && Expand($_) } ...;
  //   DefColor('named_'.ToString($name), ParseColor($model, $spec));
  //   Box(undef, undef, undef,
  //       Invocation(T_CS('\DefineNamedColor'), $dmodel, $name, $model, $spec));
  DefPrimitive!("\\DefineNamedColor{}{}{}{}", sub[(dmodel, name, model, spec)] {
    let dmodel_expanded = do_expand(dmodel)?;
    let name_expanded = do_expand(name)?;
    let model_expanded = do_expand(model)?;
    let spec_expanded = do_expand(spec)?;
    let name_str = name_expanded.to_string();
    let model_str = model_expanded.to_string();
    let spec_str = spec_expanded.to_string();
    let color = parse_color(Some(&model_str), &spec_str);
    let named_key = format!("named_{}", name_str);
    def_dvips_color(&named_key, &color)?;
    // Perl color.sty L84-87 + L133 `\c@lor@usename`: with the
    // `usenames` package option, ALSO expose the plain name so
    // `\color{Blue}` works after `\DefineNamedColor{named}{Blue}...`.
    // Driver: 1205.2217 dvipsnam.def's 68 named colors used directly.
    if lookup_bool("color_usenames_active") {
      def_dvips_color(&name_str, &color)?;
    }
    // Perl L73: Box with reversion Invocation preserving all four args.
    let reversion_tokens = Invocation!("\\DefineNamedColor",
      vec![Some(dmodel_expanded), Some(name_expanded),
           Some(model_expanded), Some(spec_expanded)]);
    Ok(vec![Digested::from(Tbox::new(pin!(""), None, None,
      reversion_tokens, SymHashMap::default()))])
  });

  // \color[model]{spec} or \color{name}
  // Perl: returns Box(undef,undef,undef, Invocation(\color, T_OTHER('rgb'), T_OTHER(components)))
  // `\lx@color` is ours for what our bindings digest again, as `\lx@pagecolor` below: beamerbaseoverlay.sty:597 or the
  // paper may give `\color` other arguments.
  DefPrimitive!("\\lx@color[]{}", sub[(model_opt, spec)] {
    let model_str = model_opt.and_then(|m| do_expand(m).ok()).map(|t| t.to_string());
    let spec_str = do_expand(spec)?.to_string();
    let color = parse_color(model_str.as_deref(), &spec_str);

    // If in preamble, store for \normalcolor
    if lookup_bool_sym(pin!("inPreamble")) {
      assign_value("preambleTextcolor", Stored::String(pin(color.to_stored())), None);
    }
    merge_font(fontmap!(color => color));

    // Perl: Box(undef,undef,undef, Invocation(\color, T_OTHER('rgb'), T_OTHER(comps)))
    // Return an empty Tbox whose reversion produces \color[rgb]{r,g,b} for the tex attribute.
    Ok(vec![color_box(&color)?])
  });
  Let!("\\color", "\\lx@color");
  // xcolor.sty:762-763 `\color` = `\@ifnextchar[\@undeclaredcolor\@declaredcolor`:
  // the named-color branch `\@declaredcolor#1` (:792) and the modelled branch
  // `\@undeclaredcolor[#1]#2` (:764) are called DIRECTLY by fancyqr.sty:20-22
  // (`\@declaredcolor{tl!50!br}`); both engines bind `\color` monolithically
  // and lacked them (KPE #177). Guard:
  // `perfect_kernel_batch54::color_switch_branches_are_defined`.
  DefMacro!("\\@declaredcolor{}", "\\lx@color{#1}");
  DefMacro!("\\@undeclaredcolor[]{}", "\\lx@color[#1]{#2}");

  // \pagecolor[model]{spec}
  // Perl: returns Box(undef,undef,undef, Invocation(\pagecolor, $model, $spec))
  // `\lx@pagecolor` is what our bindings call, as no real package calls `\pagecolor` for a cell or a box
  // (colortbl.sty:89, color.sty:163): pagecolor.sty:123, bclogo.sty:35 or the paper may give that one
  // argument (2309.17333, 2211.00056, 2112.02405, 2209.12982, 2503.19860, 2601.12196).
  DefPrimitive!("\\lx@pagecolor[]{}", sub[(model_opt, spec)] {
    let model_str = model_opt.and_then(|m| do_expand(m).ok()).map(|t| t.to_string());
    let spec_str = do_expand(spec)?.to_string();
    let color = parse_color(model_str.as_deref(), &spec_str);
    merge_font(fontmap!(bg => color));
    Ok(vec![pagecolor_box(model_str.as_deref(), &spec_str)?])
  });
  Let!("\\pagecolor", "\\lx@pagecolor");

  // color.sty:110-112 `\protected\def\nopagecolor{\@ifundefined{no@page@color}
  // {\PackageInfo{color}{nopagecolor not supported}}{\no@page@color}}` — a driver
  // capability (pdftex.def:141 `\no@page@color` = `\global\GPT@pagecolorfalse`):
  // page-level paint only, nothing to carry into the document. Perl has no binding
  // (color.sty.ltxml); xcolor inherits it. Witness: ffslides-doc.
  // Guard: `perfect_kernel_batch56::beamer_transitions_and_nopagecolor_are_noops`.
  def_macro_noop("\\nopagecolor")?;

  // \normalcolor — restores color from preamble
  DefPrimitive!("\\normalcolor", {
    let color = match lookup_value("preambleTextcolor") {
      Some(Stored::String(sym)) => {
        let stored_str = with(sym, |s| s.to_string());
        Color::from_stored(&stored_str).unwrap_or(color::BLACK)
      },
      _ => color::BLACK,
    };
    merge_font(fontmap!(color => color));
  });

  // \textcolor[model]{spec}{text}; color.sty:104 `\@textcolor` is
  // `\protect\leavevmode{\color#1{#2}#3}`: the paragraph starts before the colour
  // group, so `\everypar` material stays uncoloured and a leading `\hbox` is in
  // horizontal mode (Perl color.sty.ltxml has no `\leavevmode`). `\protected` (:103, :157; xcolor.sty:809, :820): the
  // look at a cell's head stops there (pdftex.web:23645 `get_x_or_protected`), so a `&` ends the cell (2605.02247).
  DefMacro!(
    "\\textcolor[]{}{}",
    "\\protect\\leavevmode{\\ifx.#1.\\color{#2}\\else\\color[#1]{#2}\\fi#3}",
    protected => true
  );

  // \colorbox[model]{spec}{text}; color.sty:163-164 `\color@b@x` opens with
  // `\leavevmode`, so the box starts the paragraph (Perl color.sty.ltxml:105 is the
  // bare `\hbox`, which does not, and the space after it was dropped; arXiv
  // 2605.21713 appendix_a.tex:186). `\protect` for an `\if` (`gullet::is_protected_behind_protect`): TeX's reads `\unhbox` there.
  DefMacro!(
    "\\colorbox[]{}{}",
    "\\protect\\leavevmode\\hbox{\\ifx.#1.\\lx@pagecolor{#2}\\else\\lx@pagecolor[#1]{#2}\\fi#3}",
    protected => true
  );
  // color.sty:158 (xcolor.sty:821) `\color@box{[model]}{spec}`, the internal realboxes' `\Colorbox` calls
  // (realboxes.sty:268-270; witness 2411.07667): the user-level `\colorbox` it stands for.
  DefMacro!("\\color@box{}{}", "\\colorbox#1{#2}");

  // \fcolorbox[model]{framespec}{bgspec}{text} — the two color names are read
  // undigested and expanded to strings (batch 56at, the xcolor twin; Perl
  // color.sty.ltxml:108 digests them and errors on a `_` in a name). It starts the
  // paragraph as color.sty's `\color@b@x` does (163-164 `\leavevmode`), like the
  // xcolor twin, and its body is the `\hbox`'s: restricted horizontal, not Perl's
  // `internal_vertical`, which split the paragraph around it (KPE #336, #293).
  // `\fboxsep` pads it as `\fbox` (color.sty `\color@b@x` draws `\fbox`'s frame; Perl #2820).
  // Its size is the text's (Perl states none here, color.sty.ltxml:108, but in xcolor.sty.ltxml:881) and the frame's.
  DefConstructor!("\\fcolorbox[] Undigested Undigested Undigested",
    "<ltx:text framed='rectangle' framecolor='#framecolor' cssstyle='#cssstyle' _noautoclose='1'>#text</ltx:text>",
    mode => "restricted_horizontal", enter_horizontal => true,
    sizer => "#text",
    properties => sub[_args] {
      Ok(framed_properties(FramedOptions {
        margin: Some(s!("\\fboxsep")),
        rule: Some(s!("\\fboxrule")),
        ..FramedOptions::default()
      }))
    },
    after_digest => sub[whatsit] {
      let model_str = whatsit.get_arg(1).map(|m| m.to_string());
      let fspec_str = match whatsit.get_arg(2) {
        Some(f) => do_expand(f.revert()?)?.to_string(),
        None => String::new(),
      };
      let bspec_str = match whatsit.get_arg(3) {
        Some(b) => do_expand(b.revert()?)?.to_string(),
        None => String::new(),
      };
      let text_tokens = whatsit.get_arg(4).map(|t| t.revert()).transpose()?;

      let framecolor = parse_color(model_str.as_deref(), &fspec_str);
      whatsit.set_property("framecolor", Stored::String(pin(framecolor.to_attribute())));

      let bgcolor = parse_color(model_str.as_deref(), &bspec_str);
      merge_font(fontmap!(bg => bgcolor));

      if let Some(tokens) = text_tokens {
        let digested = digest(tokens)?;
        whatsit.set_property("text", Stored::Digested(digested));
      }
    }
  );

  // NOTE: Perl color.sty.ltxml does NOT define \ifglobalcolors — only
  // xcolor.sty does (Perl xcolor.sty.ltxml L29). `def_color` in
  // latexml_core::binding::content guards its ifglobalcolors check with
  // `lookup_definition(\ifglobalcolors).is_some()`, so leaving the CS
  // undefined here is the faithful behavior; the global-scope branch
  // short-circuits naturally.

  //========================
  // Low-level stuff; redefined from LaTeX stubs (Perl color.sty.ltxml L122-132)
  // \current@color / \default@color hold the current/default color spec for the
  // DVI driver; \reset@color clears it. LaTeXML gives them safe defaults so that
  // packages using them (pgf/tikz color processing) don't error — the value must
  // NOT contain braces (it may appear inside \csname...\endcsname). Faithful to
  // Perl color.sty.ltxml (#2783, cb455179): DefMacroI(..., '0 0 0'/'0 0 0'/'').
  DefMacro!("\\current@color", "0 0 0");
  DefMacro!("\\default@color", "0 0 0");
  DefMacro!("\\reset@color", None);
  // Similarly, not sure what \set@color needs to do that isn't redundant.
  DefMacro!("\\set@color", None);
  DefMacro!("\\color@begingroup", "\\begingroup");
  DefMacro!("\\color@endgroup", "\\endgroup");
  DefMacro!("\\color@setgroup", "\\begingroup\\set@color");
  DefMacro!("\\color@hbox", "\\hbox\\bgroup\\color@begingroup");
  DefMacro!("\\color@vbox", "\\vbox\\bgroup\\color@begingroup");
  DefMacro!("\\color@endbox", "\\color@endgroup\\egroup");
  // color.sty:155-156 (xcolor.sty:886-887 the same): a block of the current colour the size of a box, set before
  // it — what `\colorbox` lays under its text, and what textpos.sty:328-331 lays under a coloured `{textblock}`
  // (`\textblockcolour`; 2305.15117, 2206.12186, 2407.11064, adsphd.cls). Perl's color.sty.ltxml lacks it
  // (KNOWN_PERL_ERRORS #849).
  RawTeX!(
    r"\def\color@block#1#2#3{{\set@color\rlap{\ifcolors@\vrule\@width#1\@height#2\@depth#3\fi}}}"
  );

  //========================
  // Default defined colors — Perl L136-145 runs these through RawTeX as
  // ordinary `\definecolor` invocations with no explicit scope; they
  // inherit the scope active at RawTeX-expansion time (the package-load
  // group). Match that by passing `None` rather than forcing Global.
  for (name, model, spec) in &BASE_COLORS {
    let c = color_from_model_spec(model, spec);
    def_color(name, &c, None)?;
  }

  //========================
  ProcessOptions!();
});
