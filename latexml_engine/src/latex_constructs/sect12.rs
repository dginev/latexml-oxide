//! `latex_constructs` section 12: C.12-C.13 Line/Page Breaking, Boxes
//!
//! Split verbatim from the single `LoadDefinitions!` body (2026-09-03); the
//! definitions run in the original order from `super::load_definitions`.

use latexml_core::{
  common::font::vlist::VSet,
  definition::{
    SizingClosure,
    origin::{DefinitionOrigin, with_origin},
  },
  parameter::within_tempboxa,
};

use super::*;
use crate::tex_penalties::{line_penalty, listed_in_float, penalty_props, stated_priority};

/// The type TeX scans for an assignment to a register of `register` type
/// (`\setlength#1#2{#1 #2\relax}`, latex.ltx:10253): its own, a `\chardef`'s
/// being a number. A register of no numeric type falls back to a dimension,
/// Perl's `{Dimension}`.
fn length_register_type(register: Option<RegisterType>) -> RegisterType {
  match register {
    Some(
      kind @ (RegisterType::Number
      | RegisterType::Dimension
      | RegisterType::Glue
      | RegisterType::MuDimension
      | RegisterType::MuGlue),
    ) => kind,
    Some(RegisterType::CharDef) => RegisterType::Number,
    _ => RegisterType::Dimension,
  }
}

thread_local! {
  /// The `Variable` reader, parsed once per conversion (cleared on conversion
  /// reset so `Parameters`'s embedded `SymStr`s never outlive `arena::reset()`).
  static VARIABLE_READER: std::cell::RefCell<Option<Option<Parameters>>> =
    const { std::cell::RefCell::new(None) };
}

pub(super) fn reset_conversion_caches() { VARIABLE_READER.with(|c| *c.borrow_mut() = None); }

/// `\setlength`/`\addtolength` as latex.ltx:10253-10254 define them — `\def\setlength#1#2{#1 #2\relax}`,
/// `\def\addtolength#1#2{\advance#1 #2\relax}`: TeX scans the register from `#1` and its value from what follows it
/// there, the rest of `#1`, a space, then `#2`; what the scan leaves is read after the assignment. So
/// `\setlength{\oddsidemargin 0.5cm}\setlength{\evensidemargin 0.5cm}` (the second `\setlength` its `#2`) sets
/// 0.5cm and the second runs next: read as two arguments, `#1`'s rest went back after `#2` was taken and the next
/// `\setlength` read "0" as its register ("A <variable> was supposed to be here", 2605.02145, 2605.06074,
/// 2605.08367, 2605.24444, 2605.29037, 2606.03162; Perl drops the rest, KNOWN_PERL_ERRORS #275). The register is
/// read by the `Variable` reader (prefixes, a braced `\relax` and spaces skipped; a non-register is reported and
/// skipped, as Perl), its value by its own type (OXIDIZED_DESIGN #317; guards `braced_quantity_tail`,
/// `perfect_kernel_batch61::setlength_reads_its_register_and_value_as_one_stream`). A `\setlength` whose
/// `#1` begins with no register is TeX's code `#1 #2\relax`, run as it stands (OXIDIZED_DESIGN #746; guard
/// `perfect_kernel_batch73b::setlength_on_a_non_register_runs_its_code`).
fn assign_braced_length(target: Tokens, length: Tokens, add: bool) -> Result<()> {
  let Some(variable) = VARIABLE_READER.with(|cell| {
    let mut slot = cell.borrow_mut();
    slot
      .get_or_insert_with(|| {
        parse_parameters("Variable", &T_CS!("\\setlength"), true)
          .ok()
          .flatten()
      })
      .clone()
  }) else {
    return Ok(());
  };
  let length_tokens = length.clone();
  let mut stream = target.unlist();
  stream.push(T_SPACE!());
  stream.extend(length.unlist());
  let code = stream.clone();
  let mut executed = false;
  let (assignment, tail) = read_braced(Tokens::new(stream), || {
    // `\setlength`'s `#1 #2\relax` is code TeX executes: what `#1` begins with, past spaces and `\relax`, when it is
    // neither a register nor a prefix, is simply run (`\setlength` before an `\item`, IEEEtran templates' empty
    // `\setlength` line: 2201.08831, 2401.09168), where the `Variable` read reported "A <variable> was supposed to be
    // here" and dropped it. `\addtolength`'s `\advance` reads a variable, and errs as TeX does. The preamble runs it
    // too: what it typesets there starts a paragraph, whose `\everypar{\@nodocument}` (latex.ltx:9137) is TeX's
    // "Missing \begin{document}" (fancyheadings' `\headrulewidth`, a macro since 2.0: `\setlength{\headrulewidth}{0pt}`
    // prints "0.4pt 0pt"; `\lx@setlength@nodocument` below; guard
    // `perfect_kernel_batch73b::setlength_on_a_macro_in_the_preamble_errs_as_tex`).
    if !add {
      loop {
        match read_x_token(None, false, None)? {
          Some(token) if token.get_catcode() == Catcode::SPACE || token == T_CS!("\\relax") => {},
          Some(token) => {
            let assignable = lookup_register_definition(&token).is_some()
              || (token.get_catcode().is_active_or_cs()
                && lookup_definition(&token)?.is_some_and(|defn| defn.is_prefix()));
            unread_vec(vec![token]);
            if !assignable {
              executed = true;
              return Ok(None);
            }
            break;
          },
          None => {
            executed = true;
            return Ok(None);
          },
        }
      }
    }
    let Some(ArgWrap::RegisterDefinition(dbox)) = variable.read_arguments(None)?.into_iter().next()
    else {
      return Ok(None);
    };
    let (rtoken, params) = *dbox;
    let Some(defn) = rtoken.to_register() else {
      return Ok(None);
    };
    let reads = length_reads();
    let value = read_length_value(length_register_type(defn.register_type()))?;
    Ok(Some((defn, params, value, reads)))
  })?;
  if executed {
    let mut code = code;
    code.push(T_CS!("\\relax"));
    // In the preamble a paragraph the code starts runs `\@nodocument` (LaTeXML fires no preamble `\everypar`,
    // stomach.rs `pending_everypar`): tested once the code has run, from the mode it began in.
    if !x_equals(&T_CS!("\\@nodocument"), &T_CS!("\\relax"))
      && lookup_string("MODE").ends_with("vertical")
    {
      code.push(T_CS!("\\lx@setlength@nodocument"));
    }
    unread_vec(code);
    return Ok(());
  }
  if let Some((defn, params, value, reads)) = assignment {
    if add {
      advance_register(&defn, params, value, reads)?;
    } else {
      // What it states, for a float's width read through the register (the panel grid rule, `note_setlength`).
      if params.is_empty() {
        note_setlength(
          &defn.get_cs_name(),
          &length_tokens,
          value.clone().value_of(),
        );
      }
      note_length_assigned(defn.mark_name(), value.clone().value_of(), reads);
      defn.set_value(value, None, params)?;
    }
  }
  unread_vec(tail);
  Ok(())
}

/// The whatsit property of a box set to a stated height: where its contents stand in it (`VSet::from_position`).
const STATED_POSITION: &str = "stated_position";
/// True where the next `\@framebox` is `\frame`'s (sect13.rs), which it reverts to.
pub(super) const FRAMED_BY_FRAME: &str = "lx@by@frame";
/// The same, kept by the box itself while its content is read, and its property then.
const FRAME_IS_FRAME: &str = "lx@is@frame";

/// The size of a `\@framebox`'s content (its pads are added to it). `\frame` skips back over its rules, and the last
/// skip leaves its `\vbox` no depth: the content's stands in the height (latex.ltx:16166-16178, tex.web §671).
fn framebox_sizer() -> Option<SizingClosure> {
  let content: Option<SizingClosure> = "#3".into_option();
  let content = content?;
  Some(Rc::new(move |whatsit| {
    let (width, height, depth) = content(whatsit)?;
    Ok(if whatsit.get_property_bool(FRAME_IS_FRAME) {
      (
        width,
        Dimension::new(height.value_of() + depth.value_of()),
        Dimension::default(),
      )
    } else {
      (width, height, depth)
    })
  }))
}

/// The `[height]` (argument 2) and `[inner-pos]` (3, else the box's own, 1) of a `\parbox` or minipage: `body`, packed as
/// a `\vbox` that `\height` measures, is set `to` that height (latex.ltx:16247-16274 `\@iiiparbox`), whatever it holds.
/// Perl only grows a `\parbox` to it, and reads no minipage's (KNOWN_PERL_ERRORS #1585).
fn set_to_stated_height(whatsit: &mut Whatsit, body: Option<Digested>) -> Result<()> {
  let stated = match whatsit.get_arg(2) {
    Some(height) => height.revert()?,
    None => return Ok(()),
  };
  // (`\ifx\relax#2`, latex.ltx:16254: `[\relax]` states none)
  let states_none = |first: &Token| first.defined_as(&T_CS!("\\relax"));
  let Some(body) = body.filter(|_| !stated.unlist_ref().first().is_none_or(states_none)) else {
    return Ok(());
  };
  let mut vbox = match body.data() {
    DigestedData::List(list) => list.borrow().clone(),
    _ => List::new(vec![body.clone()]),
  };
  vbox.set_property("mode", "internal_vertical");
  vbox.set_property("vattach", "bottom");
  let kind = RegisterType::Dimension;
  let height = within_tempboxa(Some(&Digested::from(vbox.clone())), || {
    let (height, _) = read_braced(stated, || match read_through_redefined_setlength(kind)? {
      Some(height) => Ok(height),
      None => read_length_value(kind),
    })?;
    Ok(Dimension::new(height.value_of()))
  })?;
  let letter = |n| {
    let position = whatsit.get_arg(n).map(|arg| arg.to_string());
    position.filter(|position| !position.is_empty())
  };
  let position = Stored::from(letter(3).or_else(|| letter(1)).unwrap_or_default());
  if let Some(vattach) = whatsit.get_property("vattach").map(|v| v.into_owned()) {
    vbox.set_property("vattach", vattach);
  }
  let options = stored_map!("totalheight" => height, "inner_position" => position.clone());
  let (_, height, depth) = vbox.compute_size(options)?;
  whatsit.set_height(height);
  whatsit.set_depth(depth);
  whatsit.set_property(STATED_POSITION, position);
  Ok(())
}

/// In a picture, whose boxes stand at TeX's places, a box that is a node's own content keeps its height, its text where `\vss` puts
/// them and running over it where they are higher (2609.33213 Fig. 1). On a page the browser's text sets the height.
fn note_stated_height(
  document: &Document,
  props: &SymHashMap<Stored>,
  attr: &mut HashMap<String, String>,
) {
  let Some(position) = props.get(STATED_POSITION).filter(|_| in_svg(document)) else {
    return;
  };
  let size = |key: &str| match props.get(key) {
    Some(Stored::Dimension(size)) => size.value_of(),
    _ => 0,
  };
  let height = Dimension::new(size("height") + size("depth")).px_value(Some(2));
  let place = match VSet::from_position(&position.to_string()) {
    VSet::Middle => ";align-content:unsafe center",
    VSet::Bottom => ";align-content:unsafe end",
    VSet::Top | VSet::Spread => "",
  };
  let given = attr
    .remove("cssstyle")
    .map_or_else(String::new, |style| style + ";");
  attr.insert(
    "cssstyle".to_string(),
    s!("{given}height:{height}px{place}"),
  );
}

/// `\@arrayparboxrestore`'s `\let\-\@dischyph` and `\let\'\@acci\let\`\@accii\let\=\@acciii` (latex.ltx:16276-16277): in
/// a paragraph box or a note on a tabbing line they are no tab commands (2211.11139, 2304.01357, 2305.17753, 1302.3399,
/// 2310.06994, 2509.09493).
pub(super) fn restore_accents_in_parbox() {
  Let!("\\-", "\\@dischyph");
  Let!("\\'", "\\@acci");
  Let!("\\`", "\\@accii");
  Let!("\\=", "\\@acciii");
}

#[rustfmt::skip]
pub(crate) fn load() -> Result<()> {
  // ======================================================================
  // C.12-C.13 Line/Page Breaking, Boxes
  // ======================================================================

  //======================================================================
  // C.12.1 Line Breaking
  //======================================================================
  // A preamble `\setlength` whose code started a paragraph (`assign_braced_length`): latex.ltx:9137
  // `\everypar{\@nodocument}`, "Missing \begin{document}".
  DefMacro!("\\lx@setlength@nodocument", sub[_args] {
    if lookup_string("MODE").ends_with("horizontal") && is_defined_token(&T_CS!("\\@nodocument")) {
      Ok(Tokens!(T_CS!("\\@nodocument")))
    } else {
      Ok(Tokens!())
    }
  });
  DefPrimitive!("\\linebreak[Number]", sub[args] {
    let priority = stated_priority(&args);
    Ok(line_penalty(T_CS!("\\linebreak"), -1, priority))
  });
  Let!("\\lx@kernel@linebreak", "\\linebreak");
  DefPrimitive!("\\nolinebreak[Number]", sub[args] {
    let priority = stated_priority(&args);
    Ok(line_penalty(T_CS!("\\nolinebreak"), 1, priority))
  });
  // A float's `\linebreak` and `\allowbreak`, let to these by its begin: the penalty, and the row end a forced
  // `\linebreak` is (`\lx@panel@linebreak`, sect09.rs).
  DefPrimitive!("\\lx@float@linebreak[Number]", sub[args] {
    let priority = stated_priority(&args);
    let mut row_end = vec![T_CS!("\\lx@panel@linebreak"), T_OTHER!("[")];
    row_end.extend(ExplodeText!(&priority.unwrap_or(4).to_string()));
    row_end.push(T_OTHER!("]"));
    unread_vec(row_end);
    Ok(line_penalty(T_CS!("\\linebreak"), -1, priority))
  });
  Let!("\\lx@kernel@allowbreak", "\\allowbreak");
  DefPrimitive!("\\lx@float@allowbreak", {
    Ok(vec![listed_in_float(Tokens!(T_CS!("\\allowbreak")), penalty_props(0))])
  });
  // We don't do hyphenation; in a float a line can end at it (`line_breaks`).
  DefPrimitive!("\\-", {
    let props = stored_map!(line_breaks::DISCRETIONARY => true);
    Ok(vec![listed_in_float(Tokens!(T_CS!("\\-")), props)])
  });
  // (robust, latex.ltx:1801: an `\edef\-#1{…\-#1…}` holds the hyphen and no call of itself, 2504.06493, 1704.00410)
  make_robust(T_CS!("\\-"))?;
  // (latex.ltx `\let\@dischyph=\-`: ours, not the format's, for `restore_accents_in_parbox`)
  Let!("\\@dischyph", "\\-");
  // \hyphenation in TeX.pool
  DefPrimitive!("\\sloppy");
  DefPrimitive!("\\fussy");
  // sloppypar can be used as an environment, or by itself.
  DefMacro!("\\sloppypar", "\\par\\sloppy");
  DefMacro!("\\endsloppypar", "\\par");
  DefMacro!("\\nobreakdashes", "-", robust => true);
  def_macro_identity("\\showhyphens{}")?;
  //======================================================================
  // C.12.2 Page Breaking
  //======================================================================
  // Robust, as latex.ltx:9214-9215 `\DeclareRobustCommand\pagebreak`/`\nopagebreak`: one expansion step gives
  // `\protect\pagebreak␣`, so lineno's `\@tempa\@LN@changevadjust\pagebreak` (lineno.sty:3167-3169, and its renamed
  // copies linenoaa.sty/linenofb.sty, 2605.29149, 2606.13758) reads no argument while it builds its `\def` body.
  DefMacro!("\\pagebreak[Default:4]", sub[(arg_opt)] {
      let arg : u32 = if let Some(arg_t) = arg_opt {
        arg_t.to_string().parse::<u32>().unwrap_or(0)
      } else { 0 };
      if arg <= 2 {
        Ok(Tokens!()) }
      else {
        Ok(Tokens::new(vec![T_CS!("\\vadjust"), T_BEGIN!(), T_CS!("\\clearpage"), T_END!()]))
      }
  }, robust => true);
  DefPrimitive!("\\nopagebreak[]", None, robust => true, alias => "\\nopagebreak");
  DefPrimitive!("\\columnbreak"); // latex? or multicol?
  DefPrimitive!("\\enlargethispage OptionalMatch:* {}");

  DefMacro!("\\clearpage", "\\lx@newpage");
  DefMacro!("\\cleardoublepage", "\\lx@newpage");
  DefPrimitive!("\\samepage");

  //======================================================================
  // C.13.1 Length
  //======================================================================
  // \fill
  DefMacro!("\\stretch{}", "0pt plus #1fill\\relax");

  // \@check@length helper (used by \newlength below) lives in
  // `latex_constructs_rust_only.rs` (Rust-only addition).

  DefPrimitive!("\\newlength DefToken", sub[(cs)] {
    // (the document's register, the panel grid rule: `note_length_allocated`)
    note_length_allocated(&cs);
    DefRegister!(cs, None, Glue::new(0), allocate => "\\skip");
    Ok(vec![])
  });

  // Perl parity: `return unless $defn && ($defn ne 'missing');` — silently
  // skip when the target variable has no register definition (e.g. undefined
  // length register). Matches calc_sty.rs's \setlength/\addtolength fallback.
  //
  // The value is read the way latex.ltx:10253-10254 reads it — `\setlength#1#2{#1
  // #2\relax}`, `\addtolength#1#2{\advance#1 #2\relax}`: by the register's own
  // type (a skip keeps its `plus`/`minus`, where Perl's `{Dimension}` read the
  // natural width only), and what follows the value in the braces stays in the
  // input, read after the assignment (`\setlength{\parindent}{2pt\foo}G` with
  // `\def\foo{x}` typesets "xG"; Perl drops it, KNOWN_PERL_ERRORS #275).
  // OXIDIZED_DESIGN #317; guard `braced_quantity_tail`.
  DefPrimitive!("\\setlength {}{}", sub[(target, length)] {
    assign_braced_length(target, length, false)?;
    Ok(Vec::new())
  });
  DefPrimitive!("\\addtolength {}{}", sub[(target, length)] {
    assign_braced_length(target, length, true)?;
    Ok(Vec::new())
  });

  DefMacro!(
    "\\@settodim{}{}{}",
    "\\setbox\\@tempboxa\\hbox{{#3}}#2#1\\@tempboxa\\setbox\\@tempboxa\\box\\voidb@x"
  );
  DefMacro!("\\settoheight", "\\@settodim\\ht", robust => true);
  DefMacro!("\\settodepth", "\\@settodim\\dp", robust => true);
  DefMacro!("\\settowidth", "\\@settodim\\wd", robust => true);
  // \settototalheight sets its register to \ht+\dp of the box. Perl
  // calc.sty.ltxml L73-77 models it as a DefPrimitive that directly
  // sums getHeight+getDepth; we follow the same trampoline shape as
  // the sibling \setto* macros and use \advance to add the depth.
  DefMacro!(
    "\\settototalheight{}{}",
    "\\setbox\\@tempboxa\\hbox{{#2}}\
     #1\\ht\\@tempboxa\
     \\advance#1\\dp\\@tempboxa\
     \\setbox\\@tempboxa\\box\\voidb@x"
  );
  DefMacro!(r"\@settopoint{}", r"\divide#1\p@\multiply#1\p@");

  DefRegister!("\\fill", Glue!("0pt plus 1fill"));

  //======================================================================
  // C.13.2 Space
  //======================================================================

  // The length is a skip: latex.ltx:9425 `\@hspace#1{\setlength\sp@ce@skip{#1}…}`,
  // `\sp@ce@skip` a `\newskip` (:9424). Perl's `{Dimension}` stopped before a
  // `plus`/`minus`, which then passed for text after the value (OXIDIZED_DESIGN
  // #317): `\hspace{0pt plus 1fil}`, `\hspace{\stretch{1}}`. The space is the
  // natural width, as `\hskip`'s.
  DefPrimitive!("\\hspace OptionalMatch:* {SetlengthGlue}", sub[(star,skip)] {
    let skip: Glue = skip;
    let length = Dimension::new(skip.value_of());
    // Perl `latex_constructs.pool.ltxml:4686-4691` always emits a Box once
    // `DimensionToSpaces` returns a defined value — and `''` is defined,
    // so a literal `\hspace{0pt}` still yields an `isSpace` whatsit. In
    // math mode that Box becomes an `<ltx:XMHint>` atom that anchors a
    // following script (`\hspace{0mm}^c`), preventing the false
    // `unexpected:double-superscript` reported on 1603.08690 and similar
    // papers. Do NOT gate on `!s.is_empty()`.
    let s = dimension_to_spaces(length);
    let length_tokens = skip.revert()?;
    let tokens = Invocation!(T_CS!("\\hskip"), vec![length_tokens]);
    // Glue (latex.ltx:9425 `\hskip`): `\unskip` removes it. `\hspace*` puts a zero-width rule and a penalty
    // before its glue and `\z@skip` after it (latex.ltx:9427-9428), so `\unskip` takes the `\z@skip`.
    // (`glue`: the skip stated, stretch and shrink too — a zero one prints no gap, `util_text::is_blank_item`)
    Tbox::new(pin(&s), None, None, tokens,
      stored_map!("width" => length, "glue" => skip, "isSpace" => true, "isSkip" => star.is_none(),
        line_breaks::TIED_GLUE => star.is_some()))
  });

  Let!("\\lx@kernel@hspace", "\\hspace");
  // Directly in a float's own group (or a `{center}`'s in it), the glue `\hspace` states between two panels counts towards their row (the panel
  // grid rule, `note_panel_separator`): the float's begin lets `\hspace` to `\lx@panel@hspace` while it has this
  // meaning, which there is `\lx@panel@hskip` — the same glue, absorbed as the kernel's box is, whose absorption notes
  // the separator, so `\unskip` removes both (`Left\hspace{3em}\unskip Right` is `LeftRight`) — and the kernel's
  // `\hspace` elsewhere: an environment, a box, a cell or math, whose material a separator would join (an alignment
  // cell's `@{\hspace{…}}`, 2602.02905; a listing line's indentation, 1908.05655; algorithm2e's `\hspace{1.5mm}Compute`,
  // 1610.04467, 1712.10197, 1901.07422, 1901.07434, 2009.06170, 2011.13396, 2405.17108, 2410.15995, 2605.09653). Its
  // stated glue is evaluated at the class's real geometry too (`PANEL_GLUE_DELTA`; 2311.18531 Fig 1). Review rev78x
  // findings 3, 4; OXIDIZED_DESIGN_DIVERGENCES #885.
  DefPrimitive!("\\lx@panel@hspace", {
    // (the float's own group, or a `{center}`-like environment's directly in it, whose lines are the float's rows as
    // they are for `\hskip` and `\quad`, `note_panel_separator`; review rev78x2 finding 6)
    let float_frame = match lookup_value("lx@float@frame") {
      Some(Stored::Number(n)) => Some(n.0 as u64),
      _ => None,
    };
    let frame_id = |frame: usize| match value_in_frame("lx@frame@id", frame) {
      Some(Stored::Number(n)) => Some(n.0 as u64),
      _ => None,
    };
    let in_aligning_environment = || {
      matches!(lookup_string("current_environment").as_str(), "center" | "flushleft" | "flushright")
        && frame_of_binding("current_environment", 0) == Some(0)
        && float_frame.is_some()
        && frame_id(1) == float_frame
    };
    let panel_glue = !lookup_bool("IN_MATH")
      && (float_frame == Some(current_frame_id()) || in_aligning_environment());
    unread_vec(vec![if panel_glue { T_CS!("\\lx@panel@hskip") } else { T_CS!("\\lx@kernel@hspace") }]);
  });
  DefConstructor!("\\lx@panel@hskip OptionalMatch:* {SetlengthGlue}", sub[document, args, props] {
    let length = match args.get(1).and_then(|a| a.as_ref()).map(|d| d.data()) {
      Some(DigestedData::RegisterValue(v)) => Dimension::new(v.clone().value_of()),
      _ => Dimension::default(),
    };
    let delta = match props.get(PANEL_GLUE_DELTA) {
      Some(Stored::Dimension(d)) => d.value_of(),
      _ => 0,
    };
    let starred = args.first().is_some_and(|a| a.is_some());
    note_panel_glue(document, starred, length.value_of() + delta, prop_bool!(props, line_breaks::FILL_GLUE))?;
    // The spaces of the font it was digested in, as the kernel's box has them (`dimension_to_spaces` at digestion; a
    // construction-time read took the document's last font: 2011.13396's svjour3 listing lines).
    let font = match props.get("font") {
      Some(Stored::Font(f)) => Rc::clone(f),
      _ => Rc::new(Font::text_default()),
    };
    let s = crate::tex_glue::dimension_to_spaces(length, Some(&font));
    if !s.is_empty() {
      document.open_text(&s, &font)?;
    }
  },
  sizer => sub[whatsit] {
    let width = match whatsit.get_property("width").as_deref() {
      Some(Stored::Dimension(d)) => *d,
      _ => Dimension::default(),
    };
    match whatsit.get_property("font").as_deref() {
      Some(Stored::Font(f)) => {
        let s = crate::tex_glue::dimension_to_spaces(width, Some(f));
        Ok(f.compute_string_size(&s, SymHashMap::default()))
      },
      _ => Ok((Dimension::default(), Dimension::default(), Dimension::default())),
    }
  },
  reversion => sub[_whatsit, args] {
    let skip = match args.get(1).and_then(|a| a.as_ref()).map(|d| d.data()) {
      Some(DigestedData::RegisterValue(v)) => v.revert()?,
      _ => Tokens!(),
    };
    Ok(Invocation!(T_CS!("\\hskip"), vec![skip]))
  },
  properties => sub[args] {
    let length = match args.get(1).and_then(|a| a.as_ref()).map(|d| d.data()) {
      Some(DigestedData::RegisterValue(v)) => Dimension::new(v.clone().value_of()),
      _ => Dimension::default(),
    };
    Ok(stored_map!("width" => length, "isSpace" => true, "isSkip" => args.first().is_none_or(|a| a.is_none()),
      line_breaks::TIED_GLUE => args.first().is_some_and(|a| a.is_some()),
      line_breaks::FILL_GLUE => args.get(1).and_then(|a| a.as_ref()).is_some_and(fills_a_line),
      PANEL_GLUE_DELTA => Stored::Dimension(Dimension::default())))
  });
  declare_panel_width("\\lx@panel@hskip", 2, &[], &[]);
  // A binding that sizes a box of its own accord, not by a width the source states, keeps none (the panel grid rule,
  // `KEEP_STATED_LENGTHS`): `\lx@panel@unstated` stops keeping them in the current group, `\lx@panel@stated` keeps them
  // again as before it (subcaption's `\subfloat`, `\begingroup\lx@panel@unstated\begin{subfigure}{\columnwidth}
  // \lx@panel@stated…`).
  // A constructor in between is marked as stating none (`WITHHOLD_STATED_LENGTHS`): its given width is the binding's,
  // not unknown (review rev78x4 finding 3, n6 F1: two `\subfloat`s of 4.5cm graphics in a REVTeX twocolumn float,
  // two lines in the PDF).
  DefPrimitive!("\\lx@panel@unstated", {
    assign_value("lx@keep@stated@saved", lookup_bool(KEEP_STATED_LENGTHS), Some(Scope::Local));
    assign_value(KEEP_STATED_LENGTHS, false, Some(Scope::Local));
    assign_value(WITHHOLD_STATED_LENGTHS, true, Some(Scope::Local));
  });
  DefPrimitive!("\\lx@panel@stated", {
    assign_value(KEEP_STATED_LENGTHS, lookup_bool("lx@keep@stated@saved"), Some(Scope::Local));
    assign_value(WITHHOLD_STATED_LENGTHS, false, Some(Scope::Local));
  });
  // The end of a sub-float command that ends in `\ignorespaces`.
  DefPrimitive!("\\lx@panel@ignorespaces", { panel_rows::note_ignored_spaces()?; });
  // A class's one- and two-column regions (REVTeX's and AASTeX's `\onecolumngrid`, `\twocolumngrid`,
  // `\restorecolumngrid`, revtex4_support_sty.rs): the page a float's panels are set in rows against
  // (`declare_panel_page`) is in one or two columns from here on.
  DefPrimitive!("\\lx@panel@page@onecolumn", { turn_panel_page(false)?; });
  DefPrimitive!("\\lx@panel@page@twocolumn", { turn_panel_page(true)?; });
  DefPrimitive!("\\lx@panel@page@restore", { restore_panel_page_twocolumn()?; });
  DefPrimitive!("\\lx@column@turned", { note_twocolumn_grid(); });
  DefPrimitive!("\\lx@column@untracked", { note_column_untracked(); });
  // A binding's page is not TeX's from here on (`declare_page_unknown`: savetrees' tight margins); acmart's two-column
  // page is from `\maketitle` on (`declare_page_before_title`, `declare_twocolumn_at_maketitle`).
  DefPrimitive!("\\lx@page@unknown", { declare_page_unknown(); });
  DefPrimitive!("\\lx@page@known", {
    if lookup_bool(TWOCOLUMN_AT_MAKETITLE) {
      assign_value(TWOCOLUMN_AT_MAKETITLE, false, Some(Scope::Global));
      digest(TokenizeInternal!(r"\global\@twocolumntrue"))?; // latex.ltx:20461, with the lengths
      set_panel_page_twocolumn(true)?;
    }
    declare_page_before_title(false);
  });
  // The line registers the page gives (`set_column_registers`), locally: what changepage's `\ch@ngetext` sets after
  // a changed `\textwidth` (changepage.sty:80-88), the column halved in two (OXIDIZED_DESIGN_DIVERGENCES #1329).
  DefPrimitive!("\\lx@column@registers", { set_column_registers(None)?; });
  // Around package code that reads or sets the page the registers are TeX's (`layout_page`), and in one column a picture
  // at the full column takes that page; whether the page is in two columns now.
  DefPrimitive!("\\lx@page@open", { layout_page::open_page()?; });
  DefPrimitive!("\\lx@page@close", { layout_page::close_page()?; });
  DefPrimitive!("\\lx@page@picture", { layout_page::set_picture_page()?; });
  DefConditional!("\\iflx@page@twocolumn", { page_is_twocolumn() });
  // (a one-column passage, REVTeX's `{widetext}`: its end puts back the setting it began with)
  DefPrimitive!("\\lx@panel@page@push@onecolumn", {
    let twocolumn = lookup_bool("lx@panel@page@twocolumn");
    push_value("lx@panel@page@stack", Stored::Bool(twocolumn))?;
    turn_panel_page(false)?;
    // (in a one-column REVTeX class `{widetext}` is a list, revtex4-1.cls:7440-7446: `\twocolumngrid`'s page stays)
    if twocolumn && !lookup_bool("lx@panel@page@twocolumn@class") {
      note_column_untracked();
    }
  });
  DefPrimitive!("\\lx@panel@page@pop", {
    if let Some(Stored::Bool(twocolumn)) = pop_value("lx@panel@page@stack")? {
      turn_panel_page(twocolumn)?;
    }
  });

  // Perl: DefMacro('\vspace OptionalMatch:* {}', '\vskip #2\relax');
  //
  // Restored Perl-faithful expansion 2026-04-28. The earlier no-op
  // DefPrimitive stub (kept as `WISDOM #44`) was retained to dodge a
  // moderncv cascade, but the no-op breaks `\bigskip\hrule` paragraph
  // separation (latex.ltx defines `\bigskip` as `\vspace\bigskipamount`,
  // which our no-op silently swallowed — no `\vskip` reached, so
  // `<ltx:para>` stayed open and `<rule>` landed inside it).
  // ntheorem_test, plus the simpler `bigskip_test`, both confirm the
  // Perl-faithful expansion produces the expected sibling layout.
  // Its `\vskip` is marked (`\lx@vspace@mark`): outside vertical mode a `\vspace` is a `\vadjust` (latex.ltx:9361-9370
  // `\@vspace`), which breaks no line where a `\vskip` ends the paragraph. Between a float's panels it is no row break
  // (the panel grid rule, `note_panel_separator`); in a paragraph, glue between two paragraphs only when a `\par`
  // follows (tex_glue.rs `note_skip_after_para`).
  // Robust, as latex.ltx:9361 `\DeclareRobustCommand\vspace`: one expansion step is `\protect\vspace␣`, the argument
  // read only by the inner `\vspace␣` (lineno's `\@LN@changevadjust`, lineno.sty:3167; 2605.29149, 2606.13758;
  // KNOWN_PERL_ERRORS 1496).
  DefMacro!("\\vspace OptionalMatch:* {}", "\\lx@vspace@mark\\vskip #2\\relax", robust => true);
  DefPrimitive!("\\lx@vspace@mark", { assign_value("lx@vspace@mark", true, None); });
  def_primitive_noop("\\addvspace {}")?;
  def_primitive_noop("\\addpenalty {}")?;
  def_primitive_noop("\\@endparenv")?;

  //======================================================================
  // C.13.3 Boxes
  //======================================================================
  // Kernel stubs (`DefinitionOrigin::Stub`): latex.ltx binds them only inside `\@begin@tempboxa` (16085-16093, here
  // `\lx@tempboxa@sizes`), so a document's `\newcommand{\width}` defines it (2311.03307, 1912.04925, 2003.05183).
  with_origin(DefinitionOrigin::Stub, || -> Result<()> {
    DefMacro!("\\height", "0pt");
    DefMacro!("\\totalheight", "0pt");
    DefMacro!("\\depth", "0pt");
    DefMacro!("\\width", "0pt");
    Ok(())
  })?;

  // Perl latex_constructs.pool.ltxml L4709-4714:
  //   beforeDigest => sub { Let(T_MATH, T_CS('\lx@dollar@default')); }
  // Rebinds `$` to the default text-mode toggle (so `\mbox{$x$}` opens
  // inline math). Match Perl literally rather than via reenter_text_mode.
  // BOX CONTENT IS A LIVE HBOX BODY (batch 54n; OXIDIZED_DESIGN #188). latex.ltx
  // `\mbox{#1}` = `\leavevmode\hbox{#1}` and `\@imakebox` = `\hb@xt@w{…#3…}`:
  // the pre-scanned argument is re-inserted and read as an `\hbox{` body in
  // the SAME list, so a group closed inside it from another macro closes the
  // box — ulem's `\hss` (`\let\hskip\UL@hskip`, `\afterassignment\UL@reskip`
  // → `\UL@stop` = `\egroup\egroup` … `\UL@start`) inside `\makebox[.5in][r]
  // {\hss}` (examdesign.cls:1210, the truefalse answer key) ends the makebox
  // at ulem's first `\egroup` and the makebox's own `}` later closes the box
  // ulem reopened. Digesting the `{}` argument in an isolated mouth under a
  // mode frame met that `\egroup` with the frame instead (Perl
  // latex_constructs.pool:4709-4724 shares it; examdesign examplea/b/c). So
  // the content parameter is `HBoxArgContents`: `read_box_arg_contents` reads
  // ONE macro argument — the `{` of a braced one, or a single token wrapped
  // as its own group (`\mbox\qquad` = `\hbox{\qquad}`, latex.ltx:16082; the
  // `\hbox`-style forward scan of `HBoxContents` swallowed an enclosing
  // group's `}` there, ltnews issue 40) — and the one-frame `readBoxContents`
  // loop digests from the live gullet until the frame closes. `bounded`
  // stays to scope the `$` rebind. Guards:
  // `perfect_kernel_batch54::box_constructor_content_is_a_live_hbox_body`,
  // `mbox_argument_is_bounded::unbraced_box_argument_is_one_token`.
  DefConstructor!("\\mbox HBoxArgContents", "<ltx:text _noautoclose='1'>#1</ltx:text>",
    // `mode` stays, as on `\\hbox` (tex_box.rs): the constructor's own font is
    // the TEXT font, so a box in math carries no `font="italic"` (golden
    // 81_babel numprints).
    mode => "restricted_horizontal",
    // latex.ltx:16082 `\leavevmode\hbox{#1}`: the box starts the paragraph, so
    // the space after it is read in horizontal mode and kept (`\mbox{A} b` at a
    // paragraph's or an item's start; fancyvrb's `\Verb` ends in `\mbox`,
    // matapli-doc `\item \Verb+FiraSans+ et`; the biblatex manual's ltxdockit
    // `\sty` is an `\mbox`). Perl's `\mbox` has no
    // enterHorizontal (latex_constructs.pool.ltxml:4649-4654) and drops the
    // space too. Repro `tools/perfect_kernel/repros/boxes-groups/mbox_leavevmode_space.tex`.
    enter_horizontal => true,
    bounded => true,
    sizer => "#1",
    before_digest => {
      Let!(T_MATH!(), "\\lx@dollar@default");
    }
  );

  // Perl #2829: %makebox_alignment = (l=>'left', r=>'right', c=>'center',
  // s=>'stretched'); a width with no explicit alignment defaults to 'c'
  // (center). We map `s` to schema-valid `justified` instead of Perl's
  // `stretched` (not in the align enum) — OXIDIZED_DESIGN #239, makebox_alignment
  // in mod.rs.
  // Perl latex_constructs.pool.ltxml L4717: `robust => 1` so \makebox
  // survives \write/\edef contexts (e.g. captions, moving arguments).
  DefMacro!("\\makebox", "\\@ifnextchar(\\pic@makebox\\@makebox",
    robust => true);
  // Perl latex_constructs.pool.ltxml:4658-4667: `\@makebox` has NO
  // beforeDigest — the outer T_MATH binding persists — and enterHorizontal => 1
  // (latex.ltx:16077-16078 `\leavevmode`), which the mode alone does not give:
  // the space after a box starting a paragraph was dropped (batch 54n's mode
  // change; arXiv 2605.21322's `\makebox[0pt][c]` figure panels).
  DefConstructor!("\\@makebox[TempboxaDimension] OptionalPosition HBoxArgContents:\\lx@box@text@end",
    "<ltx:text width='#width' align='#align' _noautoclose='1'>#3</ltx:text>",
    mode => "restricted_horizontal", enter_horizontal => true, bounded => true,
    alias => "\\makebox", sizer => "#3",
    after_digest => sub[whatsit] { line_box::note_line_box(whatsit); },
    properties   => sub[args] {
      let mut props = stored_map!();
      let mut has_width = false;
      if let Some(ref dim_d) = args[0]
        && let DigestedData::RegisterValue(v) = dim_d.data() {
          let dim: Dimension = v.into();
          props.insert("width", Stored::from(dim));
          has_width = true;
        }
      let mut align_str = args[1].as_ref().map(|a| a.to_string()).unwrap_or_default();
      // Perl #2829: `$align = 'c' if !$align && $width;`
      if align_str.is_empty() && has_width {
        align_str = "c".to_string();
      }
      let align = makebox_alignment(&align_str);
      if !align.is_empty() {
        props.insert("align", Stored::from(align));
      }
      Ok(props)
    }
  );
  // The width it states is a float panel's (the panel grid rule, `declare_panel_width`).
  declare_panel_width("\\@makebox", 1, &[], &[]);

  DefRegister!("\\fboxrule", Dimension!(".4pt"));
  DefRegister!("\\fboxsep", Dimension!("3pt"));

  // Peculiar special case!
  //  These are nominally text mode macros. However, there is a somewhat common idiom:
  //     $ ... \framebox{$operator$} ... $
  // in which case the operator gets boxed and really should be treated as a math object.
  // (and ultimately converted to mml:menclose)
  // So, we need to switch to text mode, as usual, but FIRST note whether we started in math mode!
  // Afterwards, if we were in math mode, and the content is math, we'll convert the whole thing
  // to a framed math object.
  // Second special issue:
  //   Although framebox doesn't allow flowed content inside, it is also somewhat common
  // to put a vbox or some other block construct inside.
  // Seemingly, the ultimate html gets somewhat tangled (browser bugs?)
  // At any rate, since we're wrapping with an ltx:text, we'll try to unwrap it,
  // if the contents are a single child that can handle the framing.

  // Perl latex_constructs.pool.ltxml L4744-4745: both \fbox and
  // \framebox are defined with `robust => 1` so they survive
  // \write/\edef moving-argument contexts.
  DefMacro!("\\fbox{}", "\\@framebox{#1}", robust => true);
  DefMacro!("\\framebox", "\\@ifnextchar(\\pic@framebox\\@framebox",
    robust => true);
  // Perl: DefConstructor('\@framebox[Dimension][]{}', ...)
  // Perl uses restricted_horizontal mode, saves IN_MATH, unwraps single children
  // When in math mode, produces <ltx:XMArg enclose='box'> instead of <ltx:text framed='rectangle'>
  DefConstructor!("\\@framebox[TempboxaDimension] OptionalPosition HBoxArgContents:\\lx@box@text@end",
    "?#mathframe(<ltx:XMArg enclose='box'>#inner</ltx:XMArg>)\
     (<ltx:text ?#width(width='#width') ?#align(align='#align') ?#cssstyle(cssstyle='#cssstyle') framed='rectangle' framecolor='#framecolor' _noautoclose='1'>#3</ltx:text>)",
    alias => "\\framebox",
    sizer => framebox_sizer(),
    // `\fbox` (latex.ltx:16182-16183) and `\framebox`'s `\@iframebox`
    // (16196-16197) open with `\leavevmode` (Perl's `\@framebox` has no
    // enterHorizontal, pool:4689-4699): `\fbox{A} b` keeps its space (titlesec
    // manual's `\fbox{2.9}` version marks).
    enter_horizontal => true,
    before_digest => {
      // Perl: $wasmath = LookupValue('IN_MATH') — uses boolean value, not key existence.
      // IN_MATH is initialized to false at startup, so is_some() would always be true.
      let wasmath = lookup_bool_sym(pin!("IN_MATH"));
      begin_mode("restricted_horizontal")?;
      assign_value("FRAME_IN_MATH", wasmath, None);
      let by_frame = lookup_bool(FRAMED_BY_FRAME);
      assign_value(FRAME_IS_FRAME, by_frame, None);
      if by_frame {
        assign_value(FRAMED_BY_FRAME, false, None); // a box in it is its own
      } },
    properties => sub[args] {
      // Perl #2829: framedProperties(margin => '\fboxsep', rule =>
      // '\fboxrule') supplies framecolor, cssstyle padding (border-width
      // only when \fboxrule differs from the 0.4pt default) and the four
      // pad* Dimension properties for size computation. This REPLACES the
      // old hand-rolled block (including the faithful mirror of Perl's
      // `$sep ne '3.0pt'` object-stringification bug — upstream fixed it
      // via this refactor). Width/align keep their args, with align
      // defaulting to 'c' (center) when a width is given.
      // `\frame` has no separation and its rule is `\@wholewidth`, whatever the `\fbox` lengths are, macros too
      // (latex.ltx:16166-16178; 2211.05932).
      let is_frame = lookup_bool(FRAME_IS_FRAME);
      let (margin, rule) = if is_frame {
        ("\\z@", "\\@wholewidth")
      } else {
        ("\\fboxsep", "\\fboxrule")
      };
      let mut props = framed_properties(FramedOptions {
        margin: Some(margin.to_string()),
        rule: Some(rule.to_string()),
        ..FramedOptions::default()
      });
      if is_frame {
        // the rule is drawn, not measured (`framebox_sizer`)
        for side in ["padtop", "padbottom", "padleft", "padright"] {
          props.remove(side);
        }
        props.insert(FRAME_IS_FRAME, Stored::Bool(true));
      }
      // A typed width, as `\@makebox`'s: the size code reads only a Dimension
      // (an attribute string was ignored, so `\framebox[1em]` measured its
      // content plus padding, 12.08pt; latex.ltx:16196-16229 puts the frame
      // inside the width; witness: the bxcalc manual, batch 56kf). The template
      // renders it as before.
      let mut has_width = false;
      if let Some(ref dim_d) = args[0]
        && let DigestedData::RegisterValue(v) = dim_d.data()
      {
        let dim: Dimension = v.into();
        props.insert("width", Stored::from(dim));
        has_width = true;
      }
      let mut align_str = args[1].as_ref().map(|a| a.to_string()).unwrap_or_default();
      if align_str.is_empty() && has_width {
        align_str = "c".to_string();
      }
      let align = makebox_alignment(&align_str);
      if !align.is_empty() {
        props.insert("align", Stored::from(align));
      }
      Ok(props)
    },
    after_digest => sub[whatsit] {
      let wasmath = lookup_bool("FRAME_IN_MATH");
      let arg = whatsit.get_arg(3).cloned();
      line_box::note_line_box(whatsit);
      end_mode("restricted_horizontal")?;
      if lookup_bool(FRAMED_BY_FRAME) {
        let reversion = Tokens!(T_CS!("\\frame"), T_BEGIN!(), T_ARG!(3), T_END!());
        whatsit.set_property("reversion", reversion);
      }
      // a TeX box (latex.ltx `\@frameb@x`'s `\hbox`), its `ltx:text` marked for a frontmatter field's print
      // (OXIDIZED_DESIGN #715); the math frame is a formula's
      if !wasmath {
        document::field_box_whatsit(whatsit);
      }
      if wasmath
        && let Some(ref a) = arg {
          // Perl: $arg->isMath checks mode property =~ /math$/
          // For \fbox{$...$}, the body is a List in restricted_horizontal mode
          // containing a math whatsit. Check if any child has isMath.
          let is_math = a.get_property_bool("isMath")
            || a.unlist().iter().any(|child| child.get_property_bool("isMath"));
          if is_math {
            whatsit.set_property("mathframe", true);
            // Extract inner body for the XMArg template
            // For \fbox{$...$}, get the math body from the inner whatsit
            match a.get_body() { Ok(Some(body)) => {
              whatsit.set_property("inner", body);
            } _ => {
              // Fallback: use the entire arg
              whatsit.set_property("inner", a.clone());
            }}
          }
        }
    },
    after_construct => sub[document, whatsit] {
      // Perl afterConstruct: if the <ltx:text> has a single non-text child
      // that can have 'framed', unwrap the text and copy attributes to the child.
      // #2829: NOT when an explicit width was given — \framebox shouldn't
      // lose its width (the child can't carry it).
      if whatsit.get_property("width").is_some() {
        return Ok(());
      }
      let current = document.get_node().clone();
      if let Some(node) = current.get_last_child() {
        if document::get_node_qname(&node) != pin!("ltx:text") {
          return Ok(());
        }
        // Filter to non-whitespace children
        let children: Vec<Node> = node.get_child_nodes().into_iter().filter(|n| {
          if n.get_type() == Some(NodeType::ElementNode) {
            true
          } else {
            // text node — keep only if non-whitespace
            n.get_content().chars().any(|c| !c.is_whitespace())
          }
        }).collect();
        if children.len() == 1
          && children[0].get_type() == Some(NodeType::ElementNode)
          && document::can_node_have_attribute(&children[0], "framed")
          && !children[0].has_attribute("framed")
        {
          // Copy attributes from ltx:text to child, then unwrap
          for attr in ["width", "align", "framed"] {
            if let Some(v) = node.get_attribute(attr) {
              document.set_attribute(&mut children[0].clone(), attr, &v)?;
            }
          }
          // the child is the frame now, and the box (OXIDIZED_DESIGN #715)
          if node.has_attribute(document::FIELD_BOX_ATTRIBUTE) {
            document.mark_field_box(&mut children[0].clone());
          }
          document.unwrap_nodes(node)?;
        }
      }
    }
  );
  // The width it states is a float panel's (the panel grid rule, `declare_panel_width`).
  declare_panel_width("\\@framebox", 1, &[], &[]);

  AssignValue!("SAVEBOX", 100);
  TeX!(
    r#"""\def\newsavebox#1{\@ifdefinable{#1}{\newbox#1}}
  \DeclareRobustCommand\savebox[1]{%
    \@ifnextchar(%)
      {\@savepicbox#1}{\@ifnextchar[{\@savebox#1}{\sbox#1}}}%
  \DeclareRobustCommand\sbox[2]{\setbox#1\hbox{%
    \color@setgroup#2\color@endgroup}}
  \def\@savebox#1[#2]{%
    \@ifnextchar [{\@isavebox#1[#2]}{\@isavebox#1[#2][c]}}
  \long\def\@isavebox#1[#2][#3]#4{%
    \sbox#1{\@imakebox[#2][#3]{#4}}}
  \def\@savepicbox#1(#2,#3){%
    \@ifnextchar[%]
      {\@isavepicbox#1(#2,#3)}{\@isavepicbox#1(#2,#3)[]}}
  \long\def\@isavepicbox#1(#2,#3)[#4]#5{%
    \sbox#1{\@imakepicbox(#2,#3)[#4]{#5}}}
  \def\lrbox#1{%
    \edef\reserved@a{%
      \endgroup
      \setbox#1\hbox{%
        \begingroup\aftergroup}%
          \def\noexpand\@currenvir{\@currenvir}%
          \def\noexpand\@currenvline{\on@line}}%
    \reserved@a
      \@endpefalse
      \color@setgroup
        \ignorespaces}
  \def\endlrbox{\unskip\color@endgroup}
  \DeclareRobustCommand\usebox[1]{\leavevmode\copy #1\relax}
  """#
  );

  // DefMacro!(T_CS!("\\begin{lrbox}"), '{Token}', "\@begin@lrbox #1");
  // DefPrimitive!("\\end{lrbox}", primtiveproc!( args, {stomach.egroup()?; }));
  // DefPrimitive!("\\@begin@lrbox Token", sub {
  //     my ($stomach, $token) = @_;
  //     $stomach->bgroup;
  //     my $box = List($stomach->digestNextBody());
  //     AssignValue('box' . ToString($token), $box); });

  // DefPrimitive!("\\usebox {Register}", sub {
  //     my ($defn) = @{ $_[1] };
  //     return Box() unless $defn && ($defn ne 'missing');
  //     my $value = $defn->valueOf()->valueOf;
  //     LookupValue('box' . $value) || Box(); });

  // A soft sorta \par that only closes an ltx:p, but not ltx:para
  DefConstructor!("\\lx@parboxnewline[]", sub[document, _args, _props] {
    document.maybe_close_element("ltx:p")?;
  });

  // Perl: latex_constructs.pool.ltxml lines 4795-4818
  Let!("\\lx@parboxnewline", "\\lx@newline");
  // NOTE: There are 2 extra arguments (See LaTeX Companion, p.866)
  // for height and inner-pos. We're ignoring inner-pos, for now, though.
  // The box sets `\hsize` and, by `\@parboxrestore`, `\linewidth` and `\@totalleftmargin` (latex.ltx:16253,
  // :16280-16281); `\textwidth` and `\columnwidth` stay the page's, which Perl's macro set too (:4746,
  // KNOWN_PERL_ERRORS #1273; witnesses 1412.0314, 1711.09469); a minipage sets them (`set_minipage_width`). Its interline
  // values too (latex.ltx:16284-16286), restored inside a table cell where
  // `\@array` zeroed them (60l, `\lx@begin@alignment`).
  // (an empty height told by `\detokenize`: `\ifx.#2.` is true for `[.4cm]`, and "4cm." was printed; 0710.0528,
  // 0709.0987, 1405.7700, KNOWN_PERL_ERRORS #1661)
  // The dispatch closes BEFORE the box body is digested
  // (`\@firstoftwo`/`\@secondoftwo`): real `\@iiiparbox` wraps the body in
  // no conditional, so a body that leaves an `\if` open (jourcl.cls:145
  // `\RecommendedPerson` — three `\if`, two `\fi`; pdflatex only warns
  // "incomplete \ifx") must not meet the wrapper's own `\else` — Perl's
  // form (:4748) raised `Extra \else` (SHARED). Guard:
  // `perfect_kernel_batch56::parbox_body_dangling_conditional_is_not_the_wrappers`.
  // The width is read as the source states it, at the registers outside the box, as latex.ltx:16252 reads it
  // (`\setlength\@tempdima{#4}` before the `\vbox`), and the box's own registers are set inside it (`\hsize\@tempdima`,
  // :16253), where `\lx@parbox@restore` reads the width again: `\lx@parbox` keeps the tokens a float's panel states
  // (`declare_panel_parbox_line`), so a `\parbox{\linewidth}` table note against a two-column class's declared page
  // is a whole column, not the 345pt Perl's registers give it over the real 229.5pt (`perfect_kernel_batch79f`;
  // Perl's `{Dimension}` macro, latex_constructs.pool.ltxml:4745, handed `\lx@parbox` the value).
  // latex.ltx's body ends `#5\@@par` (:16253), so a one-token body `\caption` reads that, not the box's `}` (tex.web
  // §395; astro-ph0107461); the box ends its own paragraph here, so `\lx@box@text@end` stands in for it.
  DefMacro!(
    "\\parbox[] [] [] {}{}",
    r"\lx@hidden@bgroup\if\relax\detokenize{#2}\relax\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi{\lx@parbox[#1]{#4}{\lx@parbox@restore{#4}#5\lx@box@text@end}}{\lx@parbox[#1][#2][#3]{#4}{\lx@parbox@restore{#4}#5\lx@box@text@end}}\lx@hidden@egroup", robust => true);
  DefMacro!(
    "\\lx@parbox@restore{}",
    r"\setlength\hsize{#1}\linewidth\hsize\@totalleftmargin\z@\parindent\z@\parskip\z@skip\everypar{}\lx@restore@interline"
  );
  DefConstructor!("\\lx@parbox OptionalPosition OptionalUndigested OptionalPosition {SetlengthDimension} VBoxContents",
    sub[document, args, props] {
      let body = args[4].as_ref().unwrap();
      let mut attr = string_map!("class" => "ltx_parbox");
      if let Some(w) = props.get("width") { attr.insert("width".to_string(), w.to_attribute()); }
      if let Some(v) = props.get("vattach") { attr.insert("vattach".to_string(), v.to_string()); }
      note_stated_height(document, props, &mut attr);
      note_panel_width(props, &mut attr);
      // Between paragraphs the parbox starts one (`enter_horizontal` below).
      insert_block_in_paragraph(document, body, attr, props)?;
    },
    alias => "\\parbox",
    properties => sub[args] {
      let attachment = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
      // Typed sizes, as Perl's (pool.ltxml:4758-4761): a width rendered to its
      // 0.1pt attribute and parsed back measured `\parbox{5em}` 50.0pt, not
      // 50.00008pt; the constructor renders the attribute.
      let mut props = stored_map!("vattach" => translate_attachment(&attachment));
      if let Some(width) = args[3].as_ref().and_then(|w| w.get_dimension()) {
        props.insert("width", Stored::Dimension(width));
      }
      Ok(props)
    },
    // Perl: sizer => '#5' + Box::computeSizeStore (Box.pm L267-287): size the
    // BODY through font computeBoxesSize with the whatsit's own sizing
    // properties riding in the options — `vattach` the stack split (its
    // [height] is `set_to_stated_height`'s); the body list breaks its lines at its
    // own width (Font.pm:683, never an option's); the REQUESTED width wins
    // while computed height/depth are adopted. (The previous hand-rolled estimate here — unwrapped-width /
    // width, ceil, × baselineskip — predated the #2798 computeBoxesSize port
    // and over-counted: an fvextra breaklines one-liner measured 2
    // baselineskips, inflating every prompt-box budget ~2× into a bottom
    // whitespace river, witness 2605.00468.)
    sizer => sub[whatsit] {
      let w_req: Option<Dimension> = match whatsit.get_property("width").as_deref() {
        Some(Stored::Dimension(d)) => Some(*d),
        _ => None,
      };
      let mut opts: SymHashMap<Stored> = SymHashMap::default();
      if let Some(v) = whatsit.get_property("vattach")
        && let Stored::String(s) = &*v
      {
        opts.insert("vattach", Stored::String(*s));
      }
      if let Some(body) = whatsit.get_arg(5) {
        let (bw, h, d) = body.compute_size(opts)?;
        Ok((w_req.unwrap_or(bw), h, d))
      } else {
        Ok((w_req.unwrap_or_default(), Dimension::default(), Dimension::default()))
      }
    },
    // Perl latex_constructs.pool.ltxml:4763 `mode => 'inline_internal_vertical'`
    // — the INLINE flavour, as `{minipage}` below: a plain `internal_vertical`
    // made `begin_mode` end the enclosing paragraph (stomach.rs `begin_mode_opt`
    // leaves horizontal mode for any non-inline vertical mode), so a `\parbox`
    // in running text closed its `<p>` and `insert_block` chose `logical-block`
    // for a multi-paragraph body in `<para>` context — schema-invalid (the KOMA
    // letter demos; 54 documents, 381 jing lines, sweep 86). Perl keeps the
    // `<p>` and emits `inline-logical-block`.
    mode => "inline_internal_vertical",
    // latex.ltx:16249-16250 `\@iiiparbox` begins with `\leavevmode`: a parbox met between
    // paragraphs starts one, and the text after it continues that paragraph, as `\mbox` and
    // `\makebox` do (56kb). Perl's `\lx@parbox` has no enterHorizontal, so the box became a
    // block of its own and the following text a new paragraph (KNOWN_PERL_ERRORS #309,
    // DIVERGENCES #338; found by the K13 binding-conformance audit). The whatsit's
    // `in_paragraph` records where that `\leavevmode` left TeX; `insert_block_in_paragraph` opens
    // the paragraph from it — not inside a restricted box (arXiv 2605.20645's
    // `\rotatebox{90}{\parbox…}`) nor among a float's panels (2605.27134); a line of nothing but
    // boxes that are floats (`\captionof`) gives way to them once the document is built (57g). Repros
    // `tools/perfect_kernel/repros/boxes-groups/parbox_starts_the_paragraph.tex`,
    // `parbox_in_a_restricted_box_starts_no_paragraph.tex`.
    enter_horizontal => true,
    before_digest => {
      // Perl `\@parboxrestore` does `\let\\\@normalcr` (latex_dump L2310): a parbox
      // restores `\\` to the STABLE newline alias, not to the `\lx@newline` CS.
      // `\@normalcr` holds the original newline constructor directly, so it is
      // immune to `\shortstack`'s `\let\lx@newline\@shortstack@cr` rebinding. Using
      // `\lx@newline` here meant that inside `\shortstack{…\parbox{…}{… \\ …}…}`
      // the parbox's `\\` resolved to the shortstack row-break `\@shortstack@cr`,
      // which then tried to close the surrounding alignment from inside a nested
      // `itemize` → "Attempt to close a group that switched to mode … due to
      // \begin{itemize}" (witness 1904.00943). In the non-shortstack case
      // `\@normalcr` equals `\lx@newline`'s original meaning, so behavior is
      // unchanged.
      Let!("\\\\", "\\@normalcr");
      restore_accents_in_parbox();
      // `\@parboxrestore`'s `\let\label\ltx@label` under amsmath (amsmath.sty:1237-1238): a label in the box is
      // made at once, not as the enclosing display's (`leave_display_for_parbox`; repro
      // `cross-references/math_box_label_climbs_to_the_display.tex`, its m:f row; review probe rev78g3 pb2.tex y2).
      leave_display_for_parbox();
      cr_ends_paragraph(false);
      // A caption in the parbox is its own (`begin_caption_box`).
      begin_caption_box()?;
    },
    after_digest => sub[whatsit] {
      end_caption_box(whatsit)?;
      set_to_stated_height(whatsit, whatsit.get_arg(5).cloned())?;
    },
    // A Fatal in its body ends the caption box there too (OD #251).
    salvage_close => sub[whatsit] {
      end_caption_box(whatsit)?;
    }
  );
  // The width it states is a float panel's (the panel grid rule, `declare_panel_width`).
  declare_panel_parbox_line("\\lx@parbox", 4);
  // INTENTIONAL DIVERGENCE from Perl (empty stub, latex_constructs.pool
  // L4767): the kernel's \@parboxrestore = \@arrayparboxrestore (see
  // latex_base.rs for the ported body and rationale — the load-bearing
  // effect is `\linewidth\hsize` for nested raw-loaded boxes) followed by
  // restoring `\\`. We restore `\\` to \@normalcr exactly as the parbox
  // constructor's before_digest does above (stable against \shortstack's
  // \lx@newline rebinding; witness 1904.00943).
  TeX!(r"\def\@parboxrestore{\@arrayparboxrestore\let\\\@normalcr}");

  DefConditional!("\\if@minipage");
  def_macro_noop("\\@setminipage")?;
  // Perl: latex_constructs.pool.ltxml lines 4769-4796 (DefEnvironment at 4771)
  DefEnvironment!("{minipage} OptionalPosition OptionalUndigested OptionalPosition {SetlengthDimension}",
    sub[document, args, props] {
      let attachment = args
        .first()
        .and_then(|a| a.as_ref())
        .map(|a| a.to_string())
        .unwrap_or_default();
      let vattach = translate_attachment(&attachment);
      let width = match props.get("width") {
        Some(Stored::Dimension(d)) => d.to_attribute(),
        Some(w) => w.to_string(),
        None => args.get(3).and_then(|a| a.as_ref()).map(|a| a.to_attribute())
          .unwrap_or_default(),
      };
      let mut attr = string_map!("class" => "ltx_minipage");
      if !width.is_empty() { attr.insert("width".to_string(), width); }
      // A varwidth's `width` is its widest line; the HTML sizes it as varwidth does, its content's width up to the
      // width given, so a browser font wider than the metrics does not wrap it (2507.12476's Table 1, OD #1014).
      if let Some(Stored::Dimension(given)) = props.get("declared_width") {
        attr.insert("cssstyle".to_string(),
          format!("width:max-content;max-width:{}", given.to_attribute()));
      }
      attr.insert("vattach".to_string(), vattach.to_string());
      note_stated_height(document, props, &mut attr);
      note_panel_width(props, &mut attr);
      if let Some(Stored::Digested(body)) = props.get("body") {
        // Between paragraphs the minipage starts one (`enter_horizontal` below).
        insert_block_in_paragraph(document, body, attr, props)?;
      }
      Ok(())
    },
    // Perl #2798: minipage is an inline block — internal_vertical, no leaveHorizontal.
    // The begin code opens a TeX group of its own: latex.ltx:16305-16310
    // `\@iiiminipage` `\setbox\@tempboxa\vbox\bgroup`.
    tex_group => { TexGroup::Box },
    mode => "inline_internal_vertical",
    // latex.ltx:16305-16306 `\@iiiminipage` begins with `\leavevmode`, as `\@iiiparbox` does
    // (57d): a minipage met between paragraphs starts one, and the text after it continues that
    // paragraph. Perl's `{minipage}` (latex_constructs.pool.ltxml:4771) has no enterHorizontal
    // (KNOWN_PERL_ERRORS #309, DIVERGENCES #338). Repro
    // `tools/perfect_kernel/repros/boxes-groups/minipage_starts_the_paragraph.tex`.
    enter_horizontal => true,
    before_digest => {
      digest(Tokens!(T_CS!("\\@minipagetrue")))?;
    },
    after_digest_begin => sub[whatsit] {
      // `\@parboxrestore`'s `\let\label\ltx@label` under amsmath (amsmath.sty:1237-1238): a label in the minipage
      // is made at once, not as the enclosing display's (`leave_display_for_parbox`; repro
      // `cross-references/amsmath_row_label_names_the_display_step.tex`, its z:a row).
      leave_display_for_parbox();
      cr_ends_paragraph(false);
      // A caption in the minipage is its own (`begin_caption_box`).
      begin_caption_box()?;
      // Perl: afterDigestBegin sets \hsize, \textwidth, \columnwidth from width arg
      let vattach = whatsit.get_arg(1)
        .map(|a| translate_attachment(a.to_string()))
        .unwrap_or("middle");
      if let Some(width_arg) = whatsit.get_arg(4) {
        let width_val = width_arg.value_of();
        let dim = Dimension::new(width_val);
        // Perl assigns `\hsize`, `\textwidth`, `\columnwidth`; real LaTeX's \@parboxrestore also sets
        // `\linewidth\hsize`, which raw-loaded packages read back (INTENTIONAL DIVERGENCE): tcolorbox wraps box
        // content in \minipage (tcb@lrbox), and a NESTED tcolorbox takes `width=\linewidth` — with \linewidth stale
        // at the page width, the inner box drew itself full-outer-width, overflowing the parent frame (arXiv
        // 2605.02240; pdflatex INNER linewidth=282.40pt vs stale 345.0pt). See OXIDIZED_DESIGN and
        // `set_minipage_width`.
        set_minipage_width(dim)?;
        whatsit.set_property("width", Stored::Dimension(dim));
      }
      // A varwidth (varwidth.sty:48 `\varwidth`): the box's own, not a nested minipage's.
      let varwidth = lookup_bool(MINIPAGE_NATURAL_WIDTH);
      if varwidth {
        whatsit.set_property("natural_width", true);
        assign_value(MINIPAGE_NATURAL_WIDTH, false, Some(Scope::Local));
      }
      // `\\@parboxrestore`'s `\\parindent\\z@\\parskip\\z@skip` and `\\everypar{}` (latex.ltx:16278-16279): the box's
      // paragraphs do not run the enclosing one's, whose `\\everypar` holding this box would otherwise recurse (plweb's
      // pl.sty:121, a `\\parbox`; `\\lx@parbox@restore` has it too), and its interline values (:16284-16286): lines
      // set as the document's, though an enclosing `\\@array` zeroed `\\baselineskip` (`\\lx@begin@alignment`).
      digest(TokenizeInternal!(r"\parindent\z@\parskip\z@skip\everypar{}\lx@restore@interline"))?;
      // latex.ltx:16323: the minipage's own footnotes, lettered from "a" (latex_constructs `footnote_tag`)
      digest(TokenizeInternal!(r"\def\@mpfn{mpfootnote}\def\thempfn{\thempfootnote}\c@mpfootnote\z@"))?;
      whatsit.set_property("vattach", Stored::from(vattach.to_string()));
      Let!("\\\\", "\\lx@newline");
      restore_accents_in_parbox();
      // Its `\@vwid@setup`, which a paper adds to (2208.14314), begins the body, after all the minipage sets
      // (latex.ltx:16322-16326 `\@minipagerestore`, which `\varwidth` lets to it), but before `\@setminipage`'s `\everypar`.
      if varwidth {
        unread_vec(TokenizeInternal!(r"\@vwid@setup\everypar{}").unlist());
      }
    },
    // (run by the salvage too when a Fatal ends its body: the box claims its own caption, as its end would, OD #251)
    after_digest_body => sub[whatsit] {
      end_caption_box(whatsit)?;
      // Perl: afterDigestBody copies vattach from whatsit to body
      if let Some(vattach) = whatsit.get_property("vattach").map(|v| v.into_owned())
        && let Some(Stored::Digested(body)) = whatsit.properties.get("body").cloned() {
          let mut body = body;
          body.set_property("vattach", vattach);
        }
      if let Some(Stored::Digested(body)) = whatsit.properties.get("body").cloned() {
        set_to_stated_height(whatsit, Some(body))?;
      }
      if whatsit.get_property_bool("natural_width") {
        assign_value(MINIPAGE_NATURAL_WIDTH, false, Some(Scope::Local));
        minipage_takes_natural_width(whatsit)?;
      }
    }
  );
  // The width it states is a float panel's (the panel grid rule, `declare_panel_width`).
  declare_panel_parbox_width("\\begin{minipage}", 4);
  // Locked against the class and package files (`:locked@files`, state.rs `is_name_locked`), as Perl locks `\tabular`
  // and `\endtabular` against everyone (latex_constructs.pool.ltxml:3666-3671). A raw file's own `\endminipage` closes
  // the kernel minipage's `\setbox\@tempboxa\vbox\bgroup\color@begingroup` and `\@iiiparbox\@mpargs` (latex.ltx:
  // 16303-16341), which this environment does not open: iucr.cls:3303-3315 redefines it only to drop the footnote rule,
  // and every later minipage (tikz's `text width` nodes, `\pgfutil@minipage`) ended in mode errors (2609.07722, Fatal
  // TooManyErrors); memoir.cls:8811's left a later `[…]` swallowed by `\@iiiparbox`'s scan (biblatex-oxref/oxalph-doc,
  // 983 errors and Fatal). The document's own `\renewenvironment{minipage}`, which builds on the environment, stays
  // its own, as in LaTeX and Perl.
  AssignValue!("\\minipage:locked@files" => true, Some(Scope::Global));
  AssignValue!("\\endminipage:locked@files" => true, Some(Scope::Global));

  // The box takes its size from Dimensions, as Perl stores them (latex_constructs
  // .pool.ltxml:4797-4799). The attribute strings were stored instead, so the
  // box measured 0×0: bfhsciposter.cls:171 `\hbox_gset:Nn … {\rule{0pt}{1cm}}`
  // then `\box_gresize_to_ht_plus_dp` divided by 0 and raised 11 l3 `\???`
  // errors (bfh-ci DEMO-BFHSciPoster). The raise follows latex.ltx:16360-16368
  // `\@rule`: height h + raise, depth -raise, each floored at 0 by hpack
  // (tex.web §653; Perl ignores the raise; DIVERGENCES #298). Guard:
  // `perfect_kernel_batch56::rule_box_has_its_size`.
  DefConstructor!("\\rule[SetlengthDimension]{SetlengthDimension}{SetlengthDimension}",
    "<ltx:rule ?#offset(yoffset='#offset') width='#rwidth' height='#rheight' ?#color(color='#color')/>",
    enter_horizontal => true,
    properties => sub[args] {
      let dim = |i: usize| args[i].as_ref().and_then(|a| a.get_dimension()).unwrap_or_default();
      let (raise, width, height) = (dim(0), dim(1), dim(2));
      let depth = Dimension::new((-raise.value_of()).max(0));
      Ok(stored_map!(
        "offset" => args[0].as_ref().map(|a| a.to_attribute()).unwrap_or_default(),
        "rwidth" => args[1].as_ref().map(|a| a.to_attribute()).unwrap_or_default(),
        "rheight" => args[2].as_ref().map(|a| a.to_attribute()).unwrap_or_default(),
        "width" => width,
        "height" => Dimension::new((height.value_of() + raise.value_of()).max(0)),
        "depth" => depth,
        // (a `\vrule`, latex.ltx:16371, in the text's colour: 2003.04755; Perl's `\rule` paints black. Not a strut.)
        "color" => (width.value_of() > 0 && height.value_of() > 0)
          .then(crate::tex_box::rule_color)
          .flatten()
          .filter(|color| color != "#000000")
          .unwrap_or_default()
      ))
    }
  );
  // The width it states is a float panel's (the panel grid rule, `declare_panel_width`).
  declare_panel_width("\\rule", 2, &[], &[]);
  // Perl latex_constructs.pool.ltxml:4800-4802: `\raisebox` has NO
  // beforeDigest — the outer T_MATH binding persists — and enterHorizontal => 1
  // (latex.ltx:16373-16374 `\leavevmode`).
  DefConstructor!("\\raisebox{TempboxaDimension}[TempboxaDimension][TempboxaDimension] HBoxArgContents:\\lx@box@text@end",
    "<ltx:text yoffset='#1' ?#2(height='#2') ?#3(depth='#3') _noautoclose='1'>#4</ltx:text>",
    mode => "restricted_horizontal", enter_horizontal => true, bounded => true,
    // Perl: sizer => raisedSizer($_[0]->getArg(4), $_[0]->getArg(1)). latex.ltx
    // `\@irsbox`/`\@iirsbox` (16378-16393) set the box first, then read the raise
    // (`\setlength\@tempdima{#1}`), [height] and [depth] with `\height` etc.
    // measuring it (`TempboxaDimension`): `\raisebox{-.5\height}{icon}` centres
    // the icon on the baseline (2605.18894, 2605.03941; with calc the raise read
    // before the box errored, 2606.06643 ×54, 2606.05044 ×10, 2605.28956,
    // 2606.06288), and siamart's `\raisebox{0pt}[\height][0pt]` keeps the box's
    // height (2605.00332, 2605.01276, 2605.00859). Perl reads the raise first.
    // The raise renders as TeX's `\raise` does, the line growing to hold the box
    // (`vertical-align`, LaTeXML-common.xsl; DIVERGENCES #438); a box given its
    // height or depth has its content shifted without the line growing. Repro
    // `boxes-groups/raisebox_raise_measures_the_box.tex`; user ruling 2026-10-04.
    sizer => sub[whatsit] { crate::tex_kern::raisebox_sizer(whatsit) }
  );

  // Perl: latex_constructs.pool.ltxml L4857 — \@finalstrut emits a
  // zero-dimension strut taking depth from box #1. Used by tabular-cell
  // end-of-row spacing (\@arstrutbox + \@finalstrut\@arstrutbox idiom).
  DefMacro!(
    "\\@finalstrut{}",
    r"\unskip\ifhmode\nobreak\fi\vrule\@width\z@\@height\z@\@depth\dp#1"
  );

  Ok(())
}
