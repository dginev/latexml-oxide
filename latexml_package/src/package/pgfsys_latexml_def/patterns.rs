//! Patterns of the SVG driver (Perl pgfsys-latexml.def.ltxml:487-553; pgfsys-common-svg.def:677-731). A declaration is
//! digested and kept under its number (`patterns.meta` declares in the preamble); each picture that uses it holds one
//! copy, so none depends on a picture that is measured and dropped, in a `toccaption`, or on another page.
use super::*;

/// The state key of pattern `name`'s digested declaration.
fn pattern_key(name: &str) -> String { s!("lx@pgf@pattern@{name}") }

/// The bookkeeping attribute of an outermost `svg:svg`: the numbers of the patterns it holds.
const HELD_PATTERNS: &str = "_pgfpatterns";

/// The graphics state a PDF pattern's code starts from (PDF 32000-1 §8.7.3.1: the page's initial one), for what an SVG
/// pattern inherits from the picture around it: a dashed or translucent path has neither dashed nor paler hatching.
const INITIAL_STATE: [(&str, &str); 4] = [
  ("fill-opacity", "1"),
  ("stroke-dasharray", "none"),
  ("stroke-opacity", "1"),
  ("stroke-width", "1pt"),
];

fn string_arg(args: &[Option<Digested>], i: usize) -> String {
  args
    .get(i)
    .and_then(|a| a.as_ref())
    .map(|a| a.to_string().trim().to_string())
    .unwrap_or_default()
}

fn dimension_arg(args: &[Option<Digested>], i: usize) -> Dimension {
  args
    .get(i)
    .and_then(|a| a.as_ref())
    .and_then(|a| a.get_dimension())
    .unwrap_or_default()
}

/// The attributes of a declared `svg:pattern`, from `{name}{x1}{y1}{x2}{y2}{x step}{y step}` and the matrix. A tile that
/// holds the whole bounding box starts at its corner, so a line along the box's middle is drawn whole (`Lines`, `dots`);
/// a larger box overlaps its neighbours, which SVG cannot say, and starts at the origin as in pgf's own driver.
fn pattern_attributes(args: &[Option<Digested>]) -> HashMap<String, String> {
  let [x1, y1, x2, y2, x_step, y_step] = [1, 2, 3, 4, 5, 6].map(|i| dimension_arg(args, i));
  let mut attributes = string_map!(
    "id" => s!("pgfpat{}", string_arg(args, 0)),
    "patternUnits" => "userSpaceOnUse".to_string(),
    "width" => fmt_px(dim_to_px(x_step)),
    "height" => fmt_px(dim_to_px(y_step))
  );
  let holds = |from: Dimension, to: Dimension, step: Dimension| {
    to.value_of() - from.value_of() <= step.value_of()
  };
  if (x1.value_of() != 0 || y1.value_of() != 0) && holds(x1, x2, x_step) && holds(y1, y2, y_step) {
    let [x, y] = [x1, y1].map(|corner| fmt_px(dim_to_px(corner)));
    // (without a viewBox, browsers count the content's coordinates from the tile's corner)
    attributes.insert(
      "viewBox".to_string(),
      s!("{x} {y} {} {}", attributes["width"], attributes["height"]),
    );
    attributes.insert("x".to_string(), x);
    attributes.insert("y".to_string(), y);
  }
  // The matrix's last two entries are lengths (`\pgfsys@patternmatrix`, pgfcorepatterns.code.tex:126).
  let turn = [7, 8, 9, 10].map(|i| string_arg(args, i).parse::<f64>().unwrap_or(0.0));
  let shift = [11, 12].map(|i| dim_to_px(dimension_arg(args, i)));
  if turn != [1.0, 0.0, 0.0, 1.0] || shift != [0.0, 0.0] {
    let [a, b, c, d] = turn.map(floatformat);
    let [e, f] = shift.map(fmt_px);
    attributes.insert(
      "patternTransform".to_string(),
      s!("matrix({a} {b} {c} {d} {e} {f})"),
    );
  }
  attributes
}

/// `<svg:defs><svg:pattern …>` with the code in it, or in the `svg:symbol` an uncoloured pattern's uses colour
/// (`\lxSVG@setpatternuncolored@`).
fn insert_pattern(document: &mut Document, args: &[Option<Digested>], colored: bool) -> Result<()> {
  let mut attributes = pattern_attributes(args);
  let mut initial = string_map!();
  for (name, value) in INITIAL_STATE {
    initial.insert(name.to_string(), value.to_string());
  }
  document.open_element("svg:defs", None, None)?;
  if colored {
    attributes.extend(initial);
    for paint in ["fill", "stroke"] {
      attributes.insert(paint.to_string(), "#000000".to_string());
    }
    document.open_element("svg:pattern", Some(attributes), None)?;
  } else {
    document.open_element("svg:pattern", Some(attributes), None)?;
    initial.insert("id".to_string(), s!("pgfsym{}", string_arg(args, 0)));
    // (a browser clips a symbol to its own positive quadrant)
    initial.insert("overflow".to_string(), "visible".to_string());
    document.open_element("svg:symbol", Some(initial), None)?;
  }
  if let Some(Some(code)) = args.get(13) {
    document.absorb(code, None)?;
  }
  if !colored {
    document.close_element("svg:symbol")?;
  }
  document.close_element("svg:pattern")?;
  document.close_element("svg:defs")?;
  Ok(())
}

/// Whether the picture being built holds pattern `name` already; it does from now on. The picture is the outermost
/// `svg:svg`, within which `Document::record_svg_ids` binds a reference to its definition.
fn picture_holds_pattern(document: &Document, name: &str) -> Result<bool> {
  let picture = std::iter::successors(Some(document.get_node().clone()), Node::get_parent)
    .filter(|node| {
      with(document::get_node_qname(node), |qname| {
        qname.starts_with("svg:")
      })
    })
    .last();
  let Some(mut picture) = picture else {
    return Ok(false);
  };
  let held = picture.get_attribute(HELD_PATTERNS).unwrap_or_default();
  if held.split(' ').any(|h| h == name) {
    return Ok(true);
  }
  picture.set_attribute(HELD_PATTERNS, s!("{held} {name}").trim_start())?;
  Ok(false)
}

#[rustfmt::skip]
LoadDefinitions!({
  // pgf 3.1 added six matrix entries before the code (pgfcorepatterns.code.tex:126, :159-164); a paper that ships an
  // older pgf passes nine arguments (1611.01788).
  DefMacro!("\\pgfsys@declarepattern", sub[_args] {
    Ok(Tokens!(if is_defined("\\pgfsys@patternmatrix") {
      T_CS!("\\lxSVG@declarepattern")
    } else {
      T_CS!("\\lxSVG@declarepattern@nomatrix")
    }))
  });
  DefMacro!("\\lxSVG@declarepattern@nomatrix{}{}{}{}{}{}{}{}{}",
    "\\lxSVG@declarepattern{#1}{#2}{#3}{#4}{#5}{#6}{#7}{1.0}{0.0}{0.0}{1.0}{0.0pt}{0.0pt}{#8}{#9}");

  // Perl L491-497, but not in `\pgfsysprotocol@literal`: `patterns.meta` declares while the protocol still holds the
  // pattern's code, which was then drawn in the picture, or before the document (2507.22541, 2507.16475, 2607.05183,
  // 2607.08568, 2608.11358, 2609.19713).
  DefMacro!("\\lxSVG@declarepattern{}{}{}{}{}{}{}{}{}{}{}{}{}{}{Number}", sub[args] {
    let texts: Vec<Tokens> = args[..14].iter().map(|a| a.revert().unwrap_or_default()).collect();
    let group = |toks: &mut Vec<Token>, text: &Tokens| {
      toks.push(T_BEGIN!());
      toks.extend_from_slice(text.unlist_ref());
      toks.push(T_END!());
    };
    let mut toks = vec![T_CS!("\\lxSVG@setpattern")];
    texts[1..7].iter().for_each(|text| group(&mut toks, text));
    toks.push(T_CS!("\\lxSVG@keeppattern"));
    group(&mut toks, &texts[0]);
    toks.push(T_BEGIN!());
    toks.push(if args[14].value_of() == 1 {
      T_CS!("\\lxSVG@coloredpattern")
    } else {
      T_CS!("\\lxSVG@uncoloredpattern")
    });
    texts.iter().for_each(|text| group(&mut toks, text));
    toks.push(T_END!());
    toks
  });

  // Perl L499-505: the pattern's box and steps, in pgf's registers
  DefPrimitive!("\\lxSVG@setpattern{Dimension}{Dimension}{Dimension}{Dimension}{Dimension}{Dimension}",
    sub[(x1, y1, x2, y2, x_step, y_step)] {
    AssignRegister!("\\pgf@xa", x1.into());
    AssignRegister!("\\pgf@ya", y1.into());
    AssignRegister!("\\pgf@xb", x2.into());
    AssignRegister!("\\pgf@yb", y2.into());
    AssignRegister!("\\pgf@xc", x_step.into());
    AssignRegister!("\\pgf@yc", y_step.into());
  });

  // The declaration digested and kept. Its paths take no colour from the picture around it, which would beat `pattern
  // color` (pgfsys-common-svg.def:717-723; 1905.00863, 2506.22962, 2510.27017, 2212.00846); a colour the code sets is
  // in the code (1904.04628, 2001.10240, 2011.11016).
  DefPrimitive!("\\lxSVG@keeppattern{}{}", sub[(name, declaration)] {
    bgroup();
    for color in ["pgf@svg@fillcolor", "pgf@svg@strokecolor"] {
      assign_value(color, Stored::String(pin("")), None);
    }
    let declaration = digest(declaration)?;
    egroup()?;
    assign_value(&pattern_key(name.to_string().trim()), Stored::Digested(declaration), Some(Scope::Global));
  });

  // Perl L514-524: a pattern with colours of its own
  DefConstructor!("\\lxSVG@coloredpattern{}{Dimension}{Dimension}{Dimension}{Dimension}{Dimension}{Dimension}{}{}{}{}{Dimension}{Dimension}{}",
    sub[document, args, _props] { insert_pattern(document, args, true)?; },
    sizer => 0
  );

  // Perl L526-537: a pattern coloured where it is used
  DefConstructor!("\\lxSVG@uncoloredpattern{}{Dimension}{Dimension}{Dimension}{Dimension}{Dimension}{Dimension}{}{}{}{}{Dimension}{Dimension}{}",
    sub[document, args, _props] { insert_pattern(document, args, false)?; },
    sizer => 0
  );

  // pgf's `\pgf@sys@svg@ref@defs`: the picture's own copy of the declaration, before its first use there.
  DefConstructor!("\\lxSVG@refpattern{}",
    sub[document, args, props] {
      if let Some(Stored::Digested(declaration)) = props.get("declaration") {
        ensure_svg_context(document)?;
        if !picture_holds_pattern(document, &string_arg(args, 0))? {
          document.absorb(declaration, None)?;
        }
      }
    },
    properties => sub[args] {
      Ok(match lookup_value(&pattern_key(&string_arg(args, 0))) {
        Some(declaration) => stored_map!("declaration" => declaration),
        None => stored_map!(),
      })
    },
    sizer => 0
  );

  // Perl L507-509
  DefMacro!("\\pgfsys@setpatternuncolored{}{}{}{}",
    "\\pgfsysprotocol@literal{\\lxSVG@refpattern{#1}\\lxSVG@setpatternuncolored@{#1}{#2}{#3}{#4}}");

  // Perl L511-512: `\lxSVG@setcolor{fill}{url(\#pgfpat#1)}`, the `#` a character
  DefMacro!("\\pgfsys@setpatterncolored{}", sub[(name)] {
    let name = name.unlist();
    let mut toks = mouth::tokenize_internal("\\ifpgfpicture\\pgfsysprotocol@literal").unlist();
    toks.extend([T_BEGIN!(), T_CS!("\\lxSVG@refpattern"), T_BEGIN!()]);
    toks.extend_from_slice(&name);
    toks.extend([T_END!(), T_END!(), T_CS!("\\fi")]);
    toks.extend(mouth::tokenize_internal("\\lxSVG@setcolor{fill}").unlist());
    toks.push(T_BEGIN!());
    toks.extend(mouth::tokenize_internal("url(").unlist());
    toks.push(T_OTHER!("#"));
    toks.extend(mouth::tokenize_internal("pgfpat").unlist());
    toks.extend(name);
    toks.extend([T_OTHER!(")"), T_END!()]);
    toks
  });

  // Perl L539-549: the pattern in a colour, and an svg:g filled with it
  DefConstructor!("\\lxSVG@setpatternuncolored@{}{}{}{}",
    sub[document, args, props] {
      let name = string_arg(args, 0);
      let obj = props.get("obj").map(|v| v.to_string()).unwrap_or_default();
      let color = props.get("color").map(|v| v.to_string()).unwrap_or_else(|| "#000000".to_string());
      document.open_element("svg:defs", None, None)?;
      document.open_element("svg:pattern", Some(string_map!(
        "id" => format!("pgfupat{}", obj),
        "xlink:href" => format!("#pgfpat{}", name)
      )), None)?;
      document.open_element("svg:g", Some(string_map!(
        "stroke" => color,
        "fill" => color
      )), None)?;
      document.insert_element("svg:use", Vec::new(), Some(string_map!(
        "xlink:href" => format!("#pgfsym{}", name)
      )))?;
      document.close_element("svg:g")?;
      document.close_element("svg:pattern")?;
      document.close_element("svg:defs")?;
      document.open_element("svg:g", Some(string_map!(
        "fill" => format!("url(#pgfupat{})", obj),
        "_autoclose" => "1".to_string()
      )), None)?;
    },
    properties => sub[args] {
      let obj = svg_next_object();
      let [r, g, b] = [1, 2, 3].map(|i| string_arg(args, i).parse::<f64>().unwrap_or(0.0));
      let color = format!("#{:02X}{:02X}{:02X}",
        (r * 255.0).round().clamp(0.0, 255.0) as u8,
        (g * 255.0).round().clamp(0.0, 255.0) as u8,
        (b * 255.0).round().clamp(0.0, 255.0) as u8);
      // The pattern is now the fill a path inherits: `\lxSVG@drawpath@unclipped`
      // wraps a path whose `pgf@svg@fillcolor` differs from the enclosing fill in
      // a group of that colour, which painted a pattern-filled path solid (the
      // colour pgf set before the pattern; tikz/unit_tests_by_silviu).
      assign_value("pgf@svg@fillcolor", Stored::String(pin(format!("url(#pgfupat{obj})"))), None);
      Ok(stored_map!("obj" => obj, "color" => color))
    },
    sizer => 0
  );
});
