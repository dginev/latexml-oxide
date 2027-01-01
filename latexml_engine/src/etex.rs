//! eTeX — enhanced TeX enhancements.
//!
//! Mirrors `LaTeXML/blib/lib/LaTeXML/Engine/eTeX.pool.ltxml` line-by-line
//! (re-ordered 2026-04-26 to match Perl exactly per the pool parity audit).
//! Manual: <http://texdoc.net/texmf-dist/doc/etex/base/etex_man.pdf>
//!
//! Section numbering in comments below references that manual.

use latexml_core::common::{
  error::approximated_measure,
  glue::FillCode,
  numeric_ops::{MAX_DIMEN, MAX_INTEGER},
};

use crate::{prelude::*, tex_tables::ALIGN_GROUP};

mod last_node;

/// tex.web's `cur_group`: `align_group` (6) in an alignment's own group (§774) and in its rows' and cells' (§791; §785
/// reads a cell's first token before its group opens); a plain LaTeX cell's text says 1 in TeX (row CURRENTGROUPTYPE).
/// Any other group answers 0, as Perl does for all (eTeX.pool.ltxml:77). 2208.14314, 2304.06226, 2512.16645.
fn current_group_type() -> i64 {
  // (a frame without `groupInitiator` is a bare `push_frame`, no TeX group)
  let group = (0..get_frame_depth()).find(|n| is_value_bound("groupInitiator", Some(*n)));
  let is_align_group =
    |n| is_value_bound(ALIGN_GROUP, Some(n)) || is_value_bound("alignmentStartColumn", Some(n));
  if group.is_some_and(is_align_group) {
    6
  } else {
    0
  }
}

/// Resolve a FontDef token to an Rc<Font>: look up fontinfo via definition CS name, fall back to
/// current font. Perl: `$font = $STATE->lookupValue('font')->merge(%$fontinfo);`
fn fontchar_lookup_font(font_tok: &Token) -> Option<Rc<Font>> {
  // The null font has no characters (tex.web §552): `\fontcharwd\nullfont`A` is 0pt, as after "Missing font
  // identifier".
  if crate::tex_fonts::is_null_font(*font_tok) {
    return None;
  }
  // Resolve through definition to get actual CS name (e.g. \font -> \tenrm)
  let key = match lookup_definition(font_tok) {
    Ok(Some(defn)) => {
      s!("fontinfo_{}", defn.get_cs_name())
    },
    _ => {
      s!("fontinfo_{}", font_tok)
    },
  };
  with_value(&key, |v| {
    if let Some(Stored::Font(f)) = v {
      Some(Rc::clone(f))
    } else {
      None
    }
  })
  .or_else(lookup_font)
}

/// The glyph coverage of the font a `\iffontchar` font token names, when
/// its file can be resolved: the current font (`\font`) selected by
/// fontspec carries `FONTSPEC_FONTFILE` (locally scoped by
/// `\lx@fontspec@usefile`), any `\font`-declared font carries its TFM name.
fn fontchar_coverage(
  font_tok: &Token,
) -> Option<Rc<::latexml_core::common::font::coverage::GlyphCoverage>> {
  use ::latexml_core::common::font::coverage::{coverage_for_file, font_file_path};
  // `\font` itself, or a `\let` alias of it (`\tex_font:D`).
  let is_current_font = font_tok.defined_as(&T_CS!("\\font"));
  if is_current_font {
    let file = lookup_string("FONTSPEC_FONTFILE");
    if !file.is_empty() {
      return coverage_for_file(&file);
    }
  }
  let font = fontchar_lookup_font(font_tok)?;
  let name = font.name.as_deref()?.trim().to_string();
  if name.is_empty() || name.contains('/') {
    return None;
  }
  let tfm = font_file_path(&format!("{name}.tfm"))?;
  coverage_for_file(&tfm)
}

/// `\iffontchar<font><code>`'s answer: the font file's coverage, true when the file cannot be resolved. The Lua
/// bridge's `font.fonts[id].characters` mirror asks it for the current font (`lua_bridge.rs`, `fontchar` query).
pub(crate) fn font_has_char(font_tok: &Token, code: i64) -> bool {
  match u32::try_from(code) {
    Ok(code) => fontchar_coverage(font_tok).is_none_or(|cov| cov.contains(code)),
    Err(_) => false,
  }
}

LoadDefinitions!({
  // Helpers used by definitions below. Defined first so all defs can refer.

  // Perl L153-193: etex_readexpr / etex_readexpr_i for \numexpr/\dimexpr/etc.
  fn is_relax_meaning(token: &Token) -> bool {
    if *token == *TOKEN_RELAX {
      return true;
    }
    if token.get_catcode() != Catcode::CS {
      return false;
    }
    matches!(lookup_meaning(token),
      Some(Stored::Primitive(ref p)) if *p.get_cs() == *TOKEN_RELAX)
  }

  fn etex_readexpr(rtype: RegisterType) -> Result<RegisterValue> {
    // etex.ch `scan_expr`: an alignment tab/row end met between operands is
    // unexpandable (batch 56bi, `gullet::NumberScan`).
    let _scan = NumberScan::begin();
    let value = etex_readexpr_i(rtype, 0)?;
    if let Some(token) = read_token()? {
      // Skip \relax or token with \relax meaning (\__int_eval_end: etc.)
      if !is_relax_meaning(&token) {
        unread_one(token);
      }
    }
    // eTeX fixes the result type by the command (\dimexpr→Dimension, etc.), not
    // by the operands. The evaluator's "missing number, treated as zero"
    // recovery / LHS-typed arithmetic can return a mismatched variant (e.g.
    // Number(0) for \dimexpr), which then panics the register getter's
    // expect_dimension(). Coerce to the declared type so the getter stays total.
    let value = value.coerce_to(rtype);
    // etex.ch `scan_expr`: a result past `infinity` (2^31 − 1, an integer) or
    // `max_dimen` (any other type) is "Arithmetic overflow", and the
    // expression's value is zero (pdfTeX: `\dimexpr-16383pt*3\relax` = 0.0pt).
    // An Error, as TeX's: the zero is not the author's value (OXIDIZED_DESIGN #519); a Warning in a box measured by
    // our approximation (`approximated_measure`).
    let ceiling = if matches!(rtype, RegisterType::Number) {
      MAX_INTEGER
    } else {
      MAX_DIMEN
    };
    if value.clone().value_of().abs() > ceiling {
      let detail = "the expression's value is out of range, so it is zero (etex.ch scan_expr)";
      match approximated_measure() {
        Some((ours, true)) => Warn!("expected", "<number>", "Arithmetic overflow.", detail, ours),
        Some((ours, false)) => Info!("expected", "<number>", "Arithmetic overflow.", detail, ours),
        None => Error!("expected", "<number>", "Arithmetic overflow.", detail),
      }
      return Ok(RegisterValue::default().coerce_to(rtype));
    }
    Ok(value)
  }

  fn etex_readexpr_i(rtype: RegisterType, prec: usize) -> Result<RegisterValue> {
    let operand = OperandRead::begin();
    let token = read_x_non_space()?;
    drop(operand);
    let token = match token {
      Some(t) => t,
      None => return Ok(RegisterValue::default()),
    };
    let mut value = if token == T_OTHER!("(") {
      let i_value = etex_readexpr_i(rtype, 0)?;
      let close = read_x_token(None, false, None)?;
      if close.is_none() || close != Some(T_OTHER!(")")) {
        let got = close
          .map(|t| t.stringify())
          .unwrap_or_else(|| "EOF".to_string());
        let message = format!("Missing close parenthesis in {:?} expr. Got {}", rtype, got);
        Error!("expected", ")", message);
      }
      i_value
    } else {
      // etex.ch `scan_expr` ("Scan a factor f of type o or start a
      // subexpression"): the `(` probe is `get_x_token` + `back_input`, and
      // `back_input` re-inserts `cur_tok = cs_token_flag + cur_cs` — the PLAIN
      // control sequence (tex.web §358 keeps `cur_cs` under `no_expand_flag`).
      // So a `\noexpand`'d macro heading a factor loses its protection and the
      // following `scan_int` expands it: `\edef…{\the\numexpr\noexpand\@nameuse
      // {sectiontocdepth}+\@ne\relax}` (tocbasic.sty:2688) yields 2, not
      // "Missing number" (pdfTeX-probed). Strip the `\special_relax` family
      // back to the shadowed token before unreading. Guard:
      // `perfect_kernel_batch53::numexpr_factor_reexpands_noexpanded_macro`.
      let token = token.noexpand_shadowed().unwrap_or(token);
      unread_one(token);
      read_value(rtype)?
    };

    while let Some(next) = read_x_non_space()? {
      if next == *TOKEN_RELAX {
        unread_one(next);
        break;
      } else if next == T_OTHER!("+") && prec < 1 {
        value = value.add(etex_readexpr_i(rtype, 1)?);
      } else if next == T_OTHER!("-") && prec < 1 {
        value = value.subtract(etex_readexpr_i(rtype, 1)?);
      } else if next == T_OTHER!("*") && prec < 2 {
        value = value.multiply(etex_readexpr_i(RegisterType::Number, 2)?);
      } else if next == T_OTHER!("/") && prec < 2 {
        value = value.divideround(etex_readexpr_i(RegisterType::Number, 2)?);
      } else {
        unread_one(next);
        break;
      }
    }
    Ok(value)
  }

  // Perl L275-288: eTeXPenaltiesGetter / eTeXPenaltiesSetter
  fn etex_penalties_getter(name: &str) -> Option<RegisterValue> {
    let n = read_number().unwrap_or_default().value_of();
    let n = if n < 0 { 0i64 } else { n } as usize;
    if n == 0 {
      return Some(RegisterValue::Number(Number::new(0)));
    }
    with_value(name, |v| {
      if let Some(Stored::VecDequeStored(p)) = v {
        let idx = n - 1;
        let item = if idx < p.len() { p.get(idx) } else { p.back() };
        item
          .and_then(|s| {
            if let Stored::Number(num) = s {
              Some(*num)
            } else {
              None
            }
          })
          .map(RegisterValue::Number)
          .or_else(|| Some(RegisterValue::Number(Number::new(0))))
      } else {
        Some(RegisterValue::Number(Number::new(0)))
      }
    })
  }

  fn etex_penalties_setter(name: &str, value: RegisterValue) {
    let n = value.value_of();
    let n = if n < 0 { 0i64 } else { n } as usize;
    let mut penalties = VecDeque::new();
    for _ in 0..n {
      let p = read_number().unwrap_or_default();
      penalties.push_back(Stored::Number(p));
    }
    assign_value(
      name,
      if n > 0 {
        Stored::VecDequeStored(penalties)
      } else {
        Stored::None
      },
      None,
    );
  }

  //======================================================================
  // 3.3 Tracing and Diagnostics — Perl L39-43
  DefRegister!("\\tracingassigns"    => Number::new(0));
  DefRegister!("\\tracinggroups"     => Number::new(0));
  DefRegister!("\\tracingifs"        => Number::new(0));
  DefRegister!("\\tracingscantokens" => Number::new(0));
  DefRegister!("\\tracingnesting"    => Number::new(0));

  // Perl L46: \showgroups
  def_primitive_noop("\\showgroups")?;

  // Perl L49-52: \showtokens — logs the token text (no document output)
  DefPrimitive!("\\showtokens GeneralText", sub[(tokens)] {
    let text = s!("> {}", writable_tokens(&tokens));
    match crate::tex_debugging::show_stream_file()? {
      Some(file) => crate::tex_debugging::show_to_stream(&file, &[&text]),
      None => Note!(text),
    }
  });

  //======================================================================
  // 3.4 Status Enquiries — Perl L57-80
  DefMacro!("\\eTeXrevision", { Explode!(".6") });
  DefRegister!("\\eTeXversion" => Number::new(2));

  DefRegister!("\\interactionmode" => Number::new(0));

  DefRegister!("\\currentiflevel",  Number!(0), readonly => true);
  DefRegister!("\\currentifbranch", Number!(0), readonly => true);
  DefRegister!("\\currentiftype",   Number!(0), readonly => true);

  DefRegister!("\\currentgrouplevel", Number!(0), readonly => true,
    getter => { get_frame_depth() });

  DefRegister!("\\currentgrouptype", Number!(0), readonly => true,
    getter => { Number::new(current_group_type()) });

  // Perl keeps it 0 (eTeX.pool.ltxml:80), so a loop that empties a list with it never ended (algcom.sty:55-108,
  // 1703.08658).
  DefRegister!("\\lastnodetype", Number::new(0), readonly => true,
    getter => { Number::new(last_node::last_node_type()) });

  // \fontcharht / \fontcharwd / \fontchardp / \fontcharic — Perl L86-113
  // The font is a `<font>` (etex_man "\fontcharwd"), read by tex.web §577 `scan_font_ident` as `FontToken` reads it:
  // a family register gives its font, `\fontcharwd\textfont5`A` (Perl's FontDef reads one token unexpanded,
  // TeX_Fonts.pool.ltxml:33-45).
  DefParameterType!(FontDef, sub[_inner, _extra] {
    crate::tex_fonts::read_font_ident()?
  });
  DefRegister!("\\fontcharht FontDef Number", Dimension::new(0),
  readonly => true,
  getter => sub[args] {
    let font_tok = args.remove(0).expected_token();
    let code = args.remove(0).expect_number().value_of();
    let font_rc = fontchar_lookup_font(&font_tok);
    if let Some(font) = font_rc
      && let Some(ch) = char::from_u32(code as u32) {
        let mut buf = [0u8; 4];
        let key = ch.encode_utf8(&mut buf);
        let (_, h, _) = font.compute_string_size(key, SymHashMap::default());
        return Some(RegisterValue::Dimension(h));
      }
    Some(RegisterValue::Dimension(Dimension::new(0)))
  });
  DefRegister!("\\fontcharwd FontDef Number", Dimension::new(0),
  readonly => true,
  getter => sub[args] {
    let font_tok = args.remove(0).expected_token();
    let code = args.remove(0).expect_number().value_of();
    let font_rc = fontchar_lookup_font(&font_tok);
    if let Some(font) = font_rc
      && let Some(ch) = char::from_u32(code as u32) {
        let mut buf = [0u8; 4];
        let key = ch.encode_utf8(&mut buf);
        let (w, _, _) = font.compute_string_size(key, SymHashMap::default());
        return Some(RegisterValue::Dimension(w));
      }
    Some(RegisterValue::Dimension(Dimension::new(0)))
  });
  DefRegister!("\\fontchardp FontDef Number", Dimension::new(0),
  readonly => true,
  getter => sub[args] {
    let font_tok = args.remove(0).expected_token();
    let code = args.remove(0).expect_number().value_of();
    let font_rc = fontchar_lookup_font(&font_tok);
    if let Some(font) = font_rc
      && let Some(ch) = char::from_u32(code as u32) {
        let mut buf = [0u8; 4];
        let key = ch.encode_utf8(&mut buf);
        let (_, _, d) = font.compute_string_size(key, SymHashMap::default());
        return Some(RegisterValue::Dimension(d));
      }
    Some(RegisterValue::Dimension(Dimension::new(0)))
  });
  // Perl notes "Not actually computed here (yet)"
  DefRegister!("\\fontcharic FontDef Number", Dimension::new(0),
  readonly => true,
  getter => sub[args] {
    let _font_tok = args.remove(0);
    let _code     = args.remove(0);
    Some(RegisterValue::Dimension(Dimension::new(0)))
  });

  // \parshapeindent / \parshapelength / \parshapedimen — Perl L119-142
  DefRegister!("\\parshapeindent Number", Dimension::new(0),
  readonly => true,
  getter => sub[args] {
    let n = {
      let v = args.remove(0).value_of();
      if v < 0 { 0usize } else { v as usize }
    };
    if n == 0 {
      return Some(RegisterValue::Dimension(Dimension::new(0)));
    }
    with_value("parshape", |v| {
      if let Some(Stored::VecDequeStored(shape)) = v {
        let idx = 2 * n - 2;
        let d = if idx < shape.len() {
          shape.get(idx)
        } else {
          shape.get(shape.len().saturating_sub(2))
        };
        d.and_then(|s| if let Stored::Dimension(dim) = s { Some(*dim) } else { None })
          .map(RegisterValue::Dimension)
          .or_else(|| Some(RegisterValue::Dimension(Dimension::new(0))))
      } else {
        Some(RegisterValue::Dimension(Dimension::new(0)))
      }
    })
  });
  DefRegister!("\\parshapelength Number", Dimension::new(0),
  readonly => true,
  getter => sub[args] {
    let n = {
      let v = args.remove(0).value_of();
      if v < 0 { 0usize } else { v as usize }
    };
    if n == 0 {
      return Some(RegisterValue::Dimension(Dimension::new(0)));
    }
    with_value("parshape", |v| {
      if let Some(Stored::VecDequeStored(shape)) = v {
        let idx = 2 * n - 1;
        let d = if idx < shape.len() {
          shape.get(idx)
        } else {
          shape.back()
        };
        d.and_then(|s| if let Stored::Dimension(dim) = s { Some(*dim) } else { None })
          .map(RegisterValue::Dimension)
          .or_else(|| Some(RegisterValue::Dimension(Dimension::new(0))))
      } else {
        Some(RegisterValue::Dimension(Dimension::new(0)))
      }
    })
  });
  DefRegister!("\\parshapedimen Number", Dimension::new(0),
  readonly => true,
  getter => sub[args] {
    let n = {
      let v = args.remove(0).value_of();
      if v < 0 { 0usize } else { v as usize }
    };
    if n == 0 {
      return Some(RegisterValue::Dimension(Dimension::new(0)));
    }
    with_value("parshape", |v| {
      if let Some(Stored::VecDequeStored(shape)) = v {
        let primary_idx = n - 1;
        let d = if primary_idx < shape.len() {
          shape.get(primary_idx)
        } else {
          let fallback_idx = if (n - 1) % 2 == 0 {
            shape.len().saturating_sub(2)
          } else {
            shape.len().saturating_sub(1)
          };
          shape.get(fallback_idx)
        };
        d.and_then(|s| if let Stored::Dimension(dim) = s { Some(*dim) } else { None })
          .map(RegisterValue::Dimension)
          .or_else(|| Some(RegisterValue::Dimension(Dimension::new(0))))
      } else {
        Some(RegisterValue::Dimension(Dimension::new(0)))
      }
    })
  });

  //======================================================================
  // 3.5 Expressions — Perl L195-213
  DefParameterType!(NumExpr, sub[_inner, _extra] {
    etex_readexpr(RegisterType::Number)?
  });
  DefParameterType!(DimExpr, sub[_inner, _extra] {
    etex_readexpr(RegisterType::Dimension)?
  });
  DefParameterType!(GlueExpr, sub[_inner, _extra] {
    etex_readexpr(RegisterType::Glue)?
  });
  DefParameterType!(MuExpr, sub[_inner, _extra] {
    etex_readexpr(RegisterType::MuGlue)?
  });

  // Asked without their expression (pgfmath's register lookup of `\dimexpr…` in a pgf-calc coordinate, 2302.02182)
  // these have no value: `Register::lacks_arguments` answers before a getter runs.
  DefRegister!("\\numexpr NumExpr", Number::new(0), getter => sub[args] {
    args.remove(0).expect_number()
  });
  DefRegister!("\\dimexpr DimExpr", Dimension::new(0), getter => sub[args] {
    args.remove(0).expect_dimension()
  });
  DefRegister!("\\glueexpr GlueExpr", Glue::new(0), getter => sub[args] {
    args.remove(0).expect_glue()
  });
  DefRegister!("\\muexpr MuExpr", MuGlue::new(0), getter => sub[args] {
    args.remove(0).expect_mu_glue()
  });

  // Parts of Glue — Perl L207-214
  DefRegister!("\\gluestretchorder Glue", Number::new(0),
  getter => sub[args] {
    let g = args.remove(0).expect_glue();
    let order: i64 = match g.pfill {
      None                  => 0,
      Some(FillCode::Fil)   => 1,
      Some(FillCode::Fill)  => 2,
      Some(FillCode::Filll) => 3,
    };
    Some(RegisterValue::Number(Number::new(order)))
  });
  DefRegister!("\\glueshrinkorder Glue", Number::new(0),
  getter => sub[args] {
    let g = args.remove(0).expect_glue();
    let order: i64 = match g.mfill {
      None                  => 0,
      Some(FillCode::Fil)   => 1,
      Some(FillCode::Fill)  => 2,
      Some(FillCode::Filll) => 3,
    };
    Some(RegisterValue::Number(Number::new(order)))
  });
  DefRegister!("\\gluestretch Glue", Dimension::new(0),
  getter => sub[args] {
    let g = args.remove(0).expect_glue();
    Some(RegisterValue::Dimension(Dimension::new(g.plus.unwrap_or(0))))
  });
  DefRegister!("\\glueshrink Glue", Dimension::new(0),
  getter => sub[args] {
    let g = args.remove(0).expect_glue();
    Some(RegisterValue::Dimension(Dimension::new(g.minus.unwrap_or(0))))
  });

  //======================================================================
  // 3.6 Additional Registers and Marks — Perl L221-226
  // Its text is eTeX's `scan_toks(false, true)`, as `\mark`'s (Perl reads a
  // `GeneralText`, eTeX.pool.ltxml:221).
  def_mark("\\marks Number XGeneralText")?;
  def_macro_noop("\\topmarks Number")?;
  def_macro_noop("\\firstmarks Number")?;
  def_macro_noop("\\botmarks Number")?;
  def_macro_noop("\\splitfirstmarks Number")?;
  def_macro_noop("\\splitbotmarks Number")?;

  //======================================================================
  // 3.7 Input Handling — Perl L233-258
  // e-TeX's `\readline` is an unexpandable assignment of `\read`'s class
  // (etex.ch `read_to_cs`; `\read` is `tex_file_io.rs`'s primitive). Perl's
  // `DefMacro` (eTeX.pool.ltxml:233) read the line as it expanded, inside a
  // number scan's look-ahead: `{\endlinechar=-1%` + a newline + `\readline\f to
  // \x` (latexgit.sty:53-54, shdoc.sty:210-211) read it before `\endlinechar`
  // was set, with a trailing `^^M` (KNOWN_PERL_ERRORS #286). Guard:
  // `sweep125_roots::readline_is_an_assignment`.
  DefPrimitive!("\\readline Number SkipKeyword:to RedefinableToken", sub[(port, token)] {
    if let Some(mouth) = input_stream_to_change(&format!("input_file:{port}")) {
      let mut raw_line = mouth.borrow_mut().read_raw_line(false).unwrap_or_default();
      // As `\read`'s: a line read is progress to the cycle guards (OD #538), a read past the end none.
      if !mouth.borrow().at_eof() {
        cycle_guard::note_input_line(port.value_of() as u64, mouth.borrow().line_number() as u64);
      }
      match lookup_definition(&T_CS!("\\endlinechar"))? { Some(eol) => {
        let eolv   = eol.value_of(Vec::new()).unwrap_or_default().value_of();
        if (eolv > 0) && (eolv <= 255) {
          raw_line.push(eolv as u8 as char);
        }
      } _ => {
        raw_line.push('\r');
      }}
      DefMacro!(token, None, Tokens!(Explode!(raw_line)));
    }
  });

  DefMacro!("\\scantokens GeneralText", sub[(tokens)] {
    // eTeX: when the pseudo-file ends, the `\everyeof` token list is read AS
    // THE FILE'S LAST TOKENS (tex.web §362 + etex.ch `every_eof`/`eof_seen`:
    // the list is begun above the still-open file level, once). The mouth is
    // marked and `read_internal_token_checked` inserts the payload at the
    // mouth's own level the first time it runs dry — so a delimited scan
    // started inside the pseudo-file sees its terminator (spreadtab.sty:1493
    // `\ST_scan_func_arg` ends on `\everyeof{\ST_nil}`; 420 s runaways
    // without it) and never crosses into the enclosing stream. Settled
    // dead-ends (2026-09-01, ×3): inserting the payload into the PARENT
    // after the close, unbounded or payload-bounded in the delimited
    // readers — both let a nested scan inside the pseudo-file consume the
    // enclosing rescan's close + payload (l3doc `\tl_replace_all` 5-token
    // loop, witnesses spath3/litetable-zh/zref-check), which the file-level
    // insertion cannot do.
    // The text's lines are TeX's where `\newlinechar` or `\endlinechar` is off (etoolbox.sty:1219-1234 sets both to -1).
    // Where both name a character they stay Perl's, cut at every LF and CR (cprotect's verbatim keeps its lines by it).
    let text = writable_tokens(&tokens);
    let newline = mouth::newline_char();
    let pseudo_file = if newline.is_some() && mouth::endline_char().is_some() {
      Mouth::new(&text, None)?
    } else {
      Mouth::pseudo_file(&text, newline)?
    };
    open_mouth(pseudo_file, true);
    mark_everyeof_mouth()?;
    Tokens!()
  });

  DefRegister!("\\everyeof", Tokens!());

  //======================================================================
  // 3.8 Breaking Paragraphs into Lines — Perl L264, L290-301
  DefRegister!("\\lastlinefit", Number::new(0));

  DefRegister!("\\interlinepenalties", Number::new(0),
    getter => sub[_args] { etex_penalties_getter("interlinepenalties") },
    setter => sub[value, _scope, _args] { etex_penalties_setter("interlinepenalties", value) });
  DefRegister!("\\clubpenalties", Number::new(0),
    getter => sub[_args] { etex_penalties_getter("clubpenalties") },
    setter => sub[value, _scope, _args] { etex_penalties_setter("clubpenalties", value) });
  DefRegister!("\\widowpenalties", Number::new(0),
    getter => sub[_args] { etex_penalties_getter("widowpenalties") },
    setter => sub[value, _scope, _args] { etex_penalties_setter("widowpenalties", value) });
  DefRegister!("\\displaywidowpenalties", Number::new(0),
    getter => sub[_args] { etex_penalties_getter("displaywidowpenalties") },
    setter => sub[value, _scope, _args] { etex_penalties_setter("displaywidowpenalties", value) });

  //======================================================================
  // 3.9 Math Formulas — Perl L306
  // `\middle` (eTeX) emits a separator delimiter inside a balanced
  // `\left/\right` pair, e.g. `\left\{ x \middle| x<0 \right\}` for a
  // set-comprehension. The delimiter inherits the role MIDDLE
  // (already distinct from VERTBAR), so the math grammar's middle_bar
  // / middle rules can pair it without ambiguity. We also stamp
  // `role_side="middle"` on the emitted XMTok — symmetry with
  // \left's `role_side="left"` and \right's `role_side="right"` set
  // in tex_math.rs:\lx@delim@left and :\lx@delim@right, giving a uniform 3-way side
  // discriminator on side-aware fence-pair delimiters. Task #263.
  //
  // `\middle` is TeX's `left_right` command (tex.web §1188), unexpandable; §1191-1192 require the `math_left_group` a
  // `\left` opened, and without one ("Extra \middle.") the delimiter is still typeset
  // (`tex_math::left_right_group`). Perl's `\middle` is the constructor itself (`DefConstructor('\middle Token')`,
  // eTeX.pool.ltxml:306); here it dispatches to `\lx@delim@middle`, which reverts as `\middle`, as `\right` dispatches
  // to `\lx@right` (TeX_Math.pool.ltxml:782-791), so that a `\middle` retried after an inserted closer (§1064
  // `off_save`) is typeset once. OXIDIZED_DESIGN #530. Guard
  // `perfect_kernel_batch65d::extra_right_and_middle_without_left`.
  DefPrimitive!("\\middle", sub[_args] {
    use crate::tex_math::LeftRightGroup;
    // An "Extra \middle." keeps its delimiter too, as `\right`'s does (user ruling 2026-10-12).
    if !matches!(crate::tex_math::left_right_group("middle")?, LeftRightGroup::Retried) {
      unread(Tokens!(T_CS!("\\lx@delim@middle")));
    }
  });
  DefConstructor!("\\lx@delim@middle DelimiterToken", "#1",
  alias => "\\middle",
  // Sized as tex.web §762 sizes it, by its subformula (`Font::left_right_sizes`).
  after_digest => sub[whatsit] {
    whatsit.set_property("inmath", lookup_bool("IN_MATH"));
    crate::tex_math::note_delimiter_code(whatsit);
    crate::tex_math::mark_left_right(whatsit, "middle");
    Ok(Vec::new())
  },
  after_construct => sub[document, _whatsit] {
    let current = document.get_node().clone();
    let delim_opt = current.get_child_nodes()
      .into_iter()
      .filter(|n| n.get_type() == Some(NodeType::ElementNode))
      .last();
    let mut delim = delim_opt.unwrap_or_else(|| current.clone());
    document.set_attribute(&mut delim, "role", "MIDDLE")?;
    document.set_attribute(&mut delim, "stretchy", "true")?;
    document.set_attribute(&mut delim, "role_side", "middle")?;
  });

  //======================================================================
  // 3.10 Hyphenation — Perl L318
  DefRegister!("\\savinghyphcodes" => Number::new(0));

  //======================================================================
  // 3.11 Discarded Items — Perl L322-324
  DefRegister!("\\savingvdiscards" => Number::new(0));
  def_primitive_noop("\\pagediscards")?;
  def_primitive_noop("\\splitdiscards")?;

  //======================================================================
  // 3.12 Expandable Commands — Perl L330-357
  DefConditional!("\\ifdefined NormalToken", sub[(t)] {
    has_meaning(&t)
  });
  // The kernel's own `\ifdefined`, for the tests LaTeXML's macros make (`\lx@latin@name`, the frontmatter stores'
  // nulls, `\makeindex`, `\makeglossary`): a document may redefine `\ifdefined` (amams.sty:1099
  // `\def\ifdefined#1#2#3`, a three-argument test), which left those tests reading `\latinencoding` as its argument and
  // their `\else`, `\fi` extra. `\loggingall` and `\tracingnone` keep the public `\ifdefined`, as latex.ltx:662/:679
  // and Perl plain_base.pool.ltxml:40/:56 do. Witness math0402285.
  Let!("\\lx@ifdefined", "\\ifdefined");

  // \ifcsname stuff \endcsname — the name is read as `\csname` reads it (pdftex.web `if_cs_code`): the first
  // non-character token that is not `\endcsname` ends it with "Missing \endcsname inserted" and is read again, so a
  // `\fi` in the name no longer loops (witnesses 1912.08447, 2008.11631, 2406.19914; OD #1260, KPE #1414).
  DefConditional!("\\ifcsname CSName", sub[(t)] {
    has_meaning(&t) || crate::latex_constructs::bibcite_defines(&t)?
  });

  // \iffontchar <font><charcode> — eTeX (etex_man §3.7): true iff the
  // font has a character in that slot. Perl eTeX.pool.ltxml L335 leaves it a
  // COMMENT (undefined) and every kernel consumer desyncs (the dump's
  // `\tex_iffontchar:D` LETs to it). The answer is the font FILE's coverage
  // (`latexml_core::common::font::coverage`): a TFM's populated `char_info`
  // slots for a `\font`-declared font, an OpenType `cmap` for a fontspec-
  // selected font (`FONTSPEC_FONTFILE`, fontspec_sty.rs). A constant TRUE
  // made unicodefonttable's `\displayfonttable` emit one cell per code
  // point of the requested range instead of one per covered glyph —
  // 262k cells, `Fatal:Timeout:MemoryBudget` (unicodefonttable-samples);
  // a constant FALSE would skip every row. Fonts whose file cannot be
  // resolved (NFSS families without a recorded file) keep TRUE, the old
  // behaviour. Guards: `perfect_kernel_batch56::iffontchar_reads_tfm_coverage`,
  // `iffontchar_bounds_unicodefonttable_to_font_coverage`.
  DefConditional!("\\iffontchar Token Number", sub[(font, code)] {
    font_has_char(&font, code.value_of())
  });

  // \ifincsname — eTeX: true while a `\csname…\endcsname` name is being
  // scanned (`gullet::in_csname`). Perl LaTeXML leaves it constantly false,
  // so utf8.def's `\ifincsname` guard never kept a non-ASCII character
  // literal in a name (clefval `\TheValue{a§b}`: "`\textsection` should not
  // appear between \csname and \endcsname"; pdflatex clean). Guard:
  // `perfect_kernel_batch54::ifincsname_keeps_utf8_chars_literal_in_names`.
  DefConditional!("\\ifincsname", { ::latexml_core::gullet::in_csname() });

  DefConditional!("\\unless Token", sub[(if_token)] {
    if let Some(defn) = conditional_in_use(&if_token)?
      && defn.conditional_type == ConditionalType::If
        && let Some(ref test) = defn.test {
          // The inverted test is still the test (pdftex.web:11885): a `\fi` or `\else` met reading its arguments
          // gets TeX's `\relax` (tex.web:9898), as without `\unless`; Perl reads them after the test (KPE #1414).
          let frame = ::latexml_core::state::top_if_frame();
          frame.iter().for_each(|f| f.borrow_mut().parsing = true);
          let args = defn.read_arguments();
          frame.iter().for_each(|f| f.borrow_mut().parsing = false);
          return Ok(!(test(args?)?));
        }
    let msg = s!("\\unless should not be followed by {}", if_token.stringify());
    Error!("unexpected", if_token, msg);
    false
  });

  DefMacro!("\\unexpanded GeneralText", "#1");

  DefMacro!("\\detokenize GeneralText", sub[(text)] {
    Explode!(writable_tokens(&text))
  });

  //======================================================================
  // 4.1 Mixed-Direction Typesetting — Perl L367-386
  DefRegister!("\\TeXXeTstate" => Number::new(0));

  def_macro_noop("\\beginL")?;
  def_macro_noop("\\beginR")?;
  def_macro_noop("\\endL")?;
  def_macro_noop("\\endR")?;

  DefRegister!("\\predisplaydirection" => Number::new(0));

  //======================================================================
  // 3.1 Additional control over expansion (positioned after section 4 in
  // the Perl source) — Perl L393
  DefPrimitive!("\\protected", {
    set_prefix("protected");
  },
  is_prefix => true);

  //======================================================================
  // X.X Orphans / pdfTeX-leftover entries — Perl L399-407
  def_primitive_noop("\\pdftexcmds@directlua{}")?;
  DefRegister!("\\synctex", Number::new(0));
  def_macro_noop("\\reserveinserts{}")?;

  // The etex.sty register-allocator macros (`\globcount` … `\loctoks` …)
  // live in `etex_sty.rs`: they are PACKAGE macros (etex.sty:332-348), not
  // eTeX-format primitives, and Perl's eTeX.pool.ltxml defines none of them.
  // Defining them in the always-on pool made expl3's l3sort freeze the
  // `\cs_if_exist:NT \loctoks` branch of `\__sort_compute_range:`
  // (expl3-code.tex:23356-23364, `\count265`/`\count275` bounds) into the
  // dump instead of the base `\count15` branch (Perl latex_dump.pool:8589),
  // and once a package load left `\count265` > 0 every `\seq_sort`/`\clist_sort`
  // ran an inverted range to the TokenLimit (spath3, tabularray, testidx,
  // randintlist-l3, cistercian, circularglyphs … manuals).
});
