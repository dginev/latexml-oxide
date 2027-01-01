//! TeX File IO
//!
//! Core TeX Implementation for LaTeXML
use crate::prelude::*;
// A `psfile=` special's keys (Perl TeX_FileIO.pool.ltxml:181, :186), read where dvips reads a keyword: at the start
// or after a space, with spaces allowed around `=` (Perl `\bpsfile=`). A value also ends at the end of the text, which
// arrives without its braces: Perl's `(?:\s|\})` misses a last key (KNOWN_PERL_ERRORS #1431).
// `\s` also takes a catcode-12 tab as a blank, which dvips does not (synthetic: a tab needs a changed catcode).
static PSFILE_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?:^|\s)psfile\s*=\s*(.+?)(?:\s|\}|$)").unwrap());
static PSFILE_KEY_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?:^|\s)psfile\s*=").unwrap());
static PSFILE_PROP_REGEXES: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
  [
    "voffset", "hoffset", "hscale", "vscale", "hsize", "vsize", "angle", "llx", "lly", "urx",
    "ury", "rwi", "rhi",
  ]
  .into_iter()
  .map(|prop| {
    (
      prop,
      Regex::new(&format!(r"(?:^|\s){prop}\s*=\s*(.+?)(?:\s|\}}|$)")).unwrap(),
    )
  })
  .collect()
});
/// dvips's bare `clip` key (special.pro `@clip`: `/CLIP 2`).
static PSFILE_CLIP_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?:^|\s)clip(?:\s|=|\}|$)").unwrap());
/// The specials dvips passes on as PostScript (`ps:`, `"`, `!`, `header=`): a `psfile=` in their text is no figure.
const DVIPS_LITERAL_PREFIXES: [&str; 4] = ["ps:", "\"", "!", "header="];
/// A `psfile=` key's value as dvips reads it, its leading number (`sscanf %f`: `50,vscale=40` is 50, `50.5` is 50.5);
/// Perl's `int` drops the fraction (KNOWN_PERL_ERRORS #1431).
static DVIPS_NUMBER_REGEX: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^\s*[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?").unwrap());
fn dvips_number(value: &str) -> Option<f64> {
  DVIPS_NUMBER_REGEX
    .find(value)
    .and_then(|m| m.as_str().trim().parse().ok())
}
/// An `hsize`/`vsize` value written with a unit (`3in`): its leading number and the unit, copied as Perl copies the
/// string to a scaling size; dvips reads 3 bp of its clip window. `None` for a bare number, dvips's own form.
fn dvips_size_with_unit(value: &str) -> Option<String> {
  let number = DVIPS_NUMBER_REGEX.find(value)?;
  let rest = &value[number.end()..];
  let unit = &rest[..rest
    .find(|c: char| !c.is_ascii_alphabetic())
    .unwrap_or(rest.len())];
  (!unit.is_empty()).then(|| format!("{}{unit}", number.as_str().trim()))
}

/// The `viewport` (bp from `bbox`'s lower-left) of dvips's window `0 0 hs vs` (default 612 × 792), clipped before
/// `ho vo TR hsc vsc scale ang rotate` (special.pro `@setspecial`). `None` keeps the figure whole: the window cuts no
/// ink, all of it, or (an angle not a multiple of 90) no axis-parallel rectangle.
fn dvips_clip_viewport(
  bbox: (f64, f64, f64, f64),
  window: (Option<f64>, Option<f64>),
  scale: (f64, f64),
  offset: (f64, f64),
  angle: f64,
) -> Option<[f64; 4]> {
  let (llx, lly, urx, ury) = bbox;
  let (hs, vs) = (window.0.unwrap_or(612.0), window.1.unwrap_or(792.0));
  let (hsc, vsc) = scale;
  if hsc == 0.0 || vsc == 0.0 {
    return None;
  }
  let (sin, cos) = angle.to_radians().sin_cos();
  let to_page = |(x, y): (f64, f64)| {
    (
      offset.0 + hsc * (x * cos - y * sin),
      offset.1 + vsc * (x * sin + y * cos),
    )
  };
  const EPS: f64 = 1e-6;
  let inside = |(x, y): (f64, f64)| x >= -EPS && x <= hs + EPS && y >= -EPS && y <= vs + EPS;
  let corners = [(llx, lly), (urx, lly), (urx, ury), (llx, ury)];
  if corners.into_iter().map(to_page).all(inside) || angle.rem_euclid(90.0) != 0.0 {
    return None;
  }
  // The window's corners in the figure's own coordinates.
  let to_figure = |(x, y): (f64, f64)| {
    let (u, v) = ((x - offset.0) / hsc, (y - offset.1) / vsc);
    (u * cos + v * sin, v * cos - u * sin)
  };
  let window = [(0.0, 0.0), (hs, 0.0), (hs, vs), (0.0, vs)].map(to_figure);
  let fold = |pick: fn(f64, f64) -> f64, coord: fn(&(f64, f64)) -> f64| {
    window.iter().map(coord).reduce(pick).unwrap_or_default()
  };
  let x0 = fold(f64::min, |p| p.0).max(llx);
  let y0 = fold(f64::min, |p| p.1).max(lly);
  let x1 = fold(f64::max, |p| p.0).min(urx);
  let y1 = fold(f64::max, |p| p.1).min(ury);
  (x1 > x0 + EPS && y1 > y0 + EPS).then_some([x0 - llx, y0 - lly, x1 - llx, y1 - lly])
}
/// A numeric constant a dvips header special defines: `/Ldensity {0.25} def`, `/Tdensity {0.10}def`, `/x 3 def`.
static PS_HEADER_NUMBER_REGEX: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"/([A-Za-z][A-Za-z0-9_.]*)\s*(?:\{\s*([-+]?(?:\d+\.?\d*|\.\d+))\s*\}\s*|([-+]?(?:\d+\.?\d*|\.\d+))\s+)def\b")
    .unwrap()
});

LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // File I/O Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  // Technically LaTeX, but Package also does file bookkeeping
  DefMacro!(T_CS!("\\@currnamestack"), None, Tokens!());
  Let!("\\@currname", "\\lx@empty");
  Let!("\\@currext", "\\lx@empty");
  // ltfilehook's `\CurrentFile` family is NOT defined here: latex.ltx:19582-19585
  // `\tl_new:N`s it, and a Base definition made every format build log "already
  // defined". The dump carries it; `latex.rs` covers NODUMP
  // (witnesses 2204.03209, 2205.10749, 2311.06870).
  DefMacro!(
    "\\lx@pushfilename",
    r"\xdef\@currnamestack{{\@currname}{\@currext}{\the\catcode`\@}\@currnamestack}"
  );
  DefMacro!(
    "\\lx@popfilename",
    r"\expandafter\lx@p@pfilename\@currnamestack\@nil"
  );
  DefMacro!(
    "\\lx@p@pfilename {}{}{} Until:\\@nil",
    r"\gdef\@currname{#1}\gdef\@currext{#2}\catcode`\@#3\relax\gdef\@currnamestack{#4}"
  );

  //======================================================================
  // Low-level input
  //----------------------------------------------------------------------
  // \openin           c  opens an auxiliary file for reading.
  // \closein          c  closes an auxiliary file opened for reading.
  // \read             c  reads one or more lines from an auxiliary file.
  // \endinput         c  stops input from a file at the end of the current line.
  // \inputlineno      iq holds the line number of the line last read in the current input file.

  // TeX I/O primitives
  // The optional `=` is scanned with expansion (tex.web §1275, §405; KNOWN_PERL_ERRORS #398).
  DefPrimitive!("\\openin Number SkipKeyword:= SkipSpaces TeXFileName",
  sub[(port, filename)] {
    let port = port.to_string();
    let (filename, _) = tex_file_name(&filename.unlist());
    // tex.web §1275: `\openin` first closes the stream, so a name that cannot be opened leaves it closed (`\ifeof`
    // true) instead of still reading the previous file. pinlabel.sty:607-623 leaves a figure's EPS open after finding
    // its `%%BoundingBox`, then probes the next figure's `.ps` (:567): the stale stream answered, so every later
    // figure read the previous EPS, found no box and printed its file name ("summ\_2 not found", a stray `_`), its
    // labels lost (1010.6236). Perl alike (TeX_FileIO.pool.ltxml:52,60; KNOWN_PERL_ERRORS #520).
    close_input_stream(&port);
    // Rely on FindFile to enforce any access restrictions
    // Perl: NOT noltxml! \openin is often used to check file existence,
    // and we SHOULD find .ltxml (binding) versions too.
    // (confined, a refused name is a probe's Warning, OXIDIZED_DESIGN_DIVERGENCES #1183)
    if let Some(path) = ::latexml_core::util::pathname::probing(|| find_file(&filename, None)) {
      // `\openin` is a PROBE (tex.web §1275: a file that cannot be opened
      // just leaves the stream closed, `\ifeof` true) — it must never reach
      // the mouth's open-failure diagnostics. A virtual file that `\openout`
      // registered and has not been written yet is a real, EMPTY file (Perl
      // parity: the raw name resolves to an empty mouth), so `Some("")` is kept
      // as content; a path that is neither virtual nor on disk (a binding-only
      // name find_file admits) gets an empty mouth WITHOUT touching the disk —
      // minitoc's `\openin\@inputcheck\jobname.mtc0`, frenchle's `.aux_LE`,
      // chapterbib's `.cb` made `Fatal:Mouth:MissingFile` in sweep s108 once
      // the open-failure `fatal!` logged at the raise (cahierprof-doc,
      // fepslatex, pst-eucl-docBG, ArsClassica-de; 0 diagnostics in Perl).
      // Guard: `perfect_kernel_batch56::openin_of_a_missing_or_unwritten_file_is_silent`.
      let content = match vfs_read(&path) {
        Some(virtual_content) => Some(virtual_content),
        None if std::path::Path::new(&path).is_file() => None,
        None => Some(String::new()),
      };
      let mouth = Mouth::create(&path, MouthOptions {
        content,
        .. MouthOptions::default()
      })?;
      AssignValue!(&s!("input_file:{}", port), mouth, Some(Scope::Global));
    }
  });
  DefPrimitive!("\\closein Number", sub[(port)] {
    close_input_stream(&port.to_string());
  });

  DefPrimitive!("\\read Number SkipKeyword:to RedefinableToken", sub[(port, token)] {
    // (the Rc of the mouth, not a clone of the Stored envelope around it, and a copy under a speculative run's journal)
    if let Some(mouth_obj) = input_stream_to_change(&format!("input_file:{port}")) {
      bgroup();
      // Special EOL/EOF treatment for \read — bookkeeping for THIS read, undone by
      // the `egroup` below. Explicitly local: a `\global` prefix is still live here
      // (prefixes clear after the primitive), and an unscoped assignment would take
      // it — `\global\read` (csvsimple-legacy.sty:296 `\csvreadnext`) then left the
      // MAIN mouth in read mode for the rest of the document, and its stray `\par`
      // tokens landed in every later label and id (`labels="LABEL:x\par\par"`,
      // `xml:id="S2par"`; RUST-ONLY, Perl clean). The prefix still globalizes the
      // target macro below. Guard `perfect_kernel_batch56::global_read_leaves_the_main_mouth_alone`.
      AssignValue!("PRESERVE_NEWLINES", 2, Some(Scope::Local));
      AssignValue!("INCLUDE_COMMENTS", false, Some(Scope::Local));
      let mut tokens = Vec::new();
      let mut level: i32 = 0;
      let mut discard = false;
      let mut mouth = mouth_obj.borrow_mut();
      while let Some(t) = mouth.read_token() {
        let cc = t.get_catcode();
        if cc == Catcode::BEGIN { level += 1; }
        if cc == Catcode::END   { level -= 1; }
        if level < 0            { discard = true; } // silently discard extra } & read till EOL
        if !discard && cc != Catcode::MARKER {
          tokens.push(t);
        }
        if (level == 0 || discard) && mouth.is_eol() {
          break;
        }
      }
      // tex.web §485-486 `input_ln`: the physical line is consumed whole,
      // whatever catcode its `\endlinechar` had (`Mouth::finish_physical_line`).
      // Guard: `perfect_kernel_batch54::read_consumes_the_physical_line_across_catcode_regimes`.
      mouth.finish_physical_line();
      // A line read is progress to the cycle guards, however equal the lines (OD #538); a read past the end reads
      // none (the Mouth still counts lines there). Repro expansion-primitives/cycle_guard_read_loop_lines.
      if !mouth.at_eof() {
        cycle_guard::note_input_line(port.value_of() as u64, mouth.line_number() as u64);
      }
      egroup()?;
      if level > 0 {
        Error!("unexpected", "unbalanced",
          s!("Runaway definition? File ended within \\read with unbalanced {{"));
        // Append T_END tokens to balance (non-TeX patch to avoid Fatal)
        for _ in 0..level {
          tokens.push(T_END!());
        }
      }
      DefMacro!(token, None, Tokens::new(tokens), nopack_parameters => true);
    } else {
      // tex.web §484: a stream that is not open reads from the terminal, and
      // "if interaction > nonstop_mode" TeX prompts — otherwise
      // `fatal_error("*** (cannot \read from terminal in nonstop modes)")`.
      // That is the deliberate halt of iftex.sty:51 (`\RequireXeTeX` & co.)
      // and expl3's `\__msg_fatal_exit:` (`\batchmode\read -1 to …`): a
      // wrong-engine package stops loading HERE instead of running its body on
      // undefined engine primitives (the 23-doc `alloc_failed` cluster of sweep
      // 57: bidi/ucharclasses looping on `\XeTeXcharclass`). In scroll/
      // errorstop mode (no terminal here) the read stays a no-op, as in Perl.
      let interaction = lookup_value("INTERACTION_MODE")
        .and_then(|v| match v { Stored::Number(n) => Some(n.0), _ => None })
        .unwrap_or(2);
      if interaction <= 1 {
        Fatal!(Mouth, EoF, s!("*** (cannot \\read from terminal in nonstop modes) — \\read{port} to {token} under \\batchmode/\\nonstopmode (tex.web §484)"));
      }
    }
  });
  // Note that TeX doesn't actually close the mouth;
  // it just flushes it so that it will close the next time it's read!
  DefMacro!(T_CS!("\\endinput"), None, {
    flush_mouth();
  });
  // The input level's line, past a token mouth an `Expand` opened (`\edef\@currenvline{\on@line}`, dialect.rs
  // `set_currenvir`); `\scantokens`' own line inside it.
  DefRegister!("\\inputlineno",Number!(0), readonly => true, getter=> {
    Number::new(get_input_locator().from_line as i64)
  });

  //======================================================================
  // Low-level output
  //----------------------------------------------------------------------
  // \openout          c  opens an auxiliary file for writing.
  // \closeout         c  closes an auxiliary file opened for writing.
  // \write            c  writes material to an auxiliary file.
  // \immediate        c  performs the following output command without waiting for \shipout.

  // For output files, we'll write the data to a cached internal copy
  // rather than to the actual file system.
  // The optional `=` is scanned with expansion (tex.web §1351, §405; KNOWN_PERL_ERRORS #398).
  DefPrimitive!("\\openout Number SkipKeyword:= SkipSpaces TeXFileName",
    sub[(port, filename)] {
    let port = port.to_string();
    // tex.web §1374: a name without an extension is written as `<name>.tex`
    // (`output_file_name`; Perl stores the bare name, KNOWN_PERL_ERRORS #279).
    // Witness latex4wp (latexdemo's `{filecontents*}{democode}`).
    let filename = output_file_name(&tex_file_name(&filename.unlist()).0);
    AssignValue!(&s!("output_file:{}",port)  => filename.clone(),  Some(Scope::Global));
    vfs_store(&filename, "");
  });

  // Perl TeX_FileIO.pool.ltxml:136 assigns undef: the stream is closed, and `\write` to it goes to the log.
  DefPrimitive!("\\closeout Number", sub[(port)] {
    AssignValue!(&s!("output_file:{}",port), Stored::None, Some(Scope::Global));
  });
  // Perl: DefPrimitive('\write Number XGeneralText', sub { … UnTeX($tokens,1) … })
  // XGeneralText is the TeX <general text> — balanced group read with PARTIAL
  // expansion (respects `\the`, `\showthe`, `\unexpanded`, `\detokenize`).
  // Using a raw `{}` followed by `Expand!` over-expands active chars like `~`
  // → `\lx@NBSP`, whose untex leaks the literal string `"\lx@NBSP"` to the
  // aux file; when `\input` reads it back with `@` in OTHER catcode, the CS
  // splits into `\lx`+`@NBSP` — an "undefined \lx" error. arxiv 1112.4846
  // (harvmac `\listrefs`) triggered this.
  DefPrimitive!("\\write Number XGeneralText", sub[(port_n, tokens)] {
    let port = port_n.value_of();
    // Only an open stream names a file (Perl :142 tests the value's truth): a closed or never-opened one goes to the
    // terminal and the log, a negative one to the log only (tex.web §1370 `write_out`). A dump from before `\closeout`
    // cleared the stream holds `false` at port 15 (latex.ltx `\immediate\closeout15`), which is no file either.
    let target = with_value(&s!("output_file:{}", port), |val_opt| match val_opt {
      Some(filename @ Stored::String(_)) => filename.to_string(),
      _ => String::new(),
    });
    if !target.is_empty() {
      let text = tokens.untex();
      vfs_append_line(&target, &text);
      // An `.aux` file's labels and style are read back as they are written: LaTeX reads the file at the next run's
      // `\begin{document}`, BibTeX between the runs (sect11.rs `read_back_aux_text`).
      if target.ends_with(".aux") {
        crate::latex_constructs::read_back_aux_text(&target, &text)?;
      }
    } else if diagnostics_ignored() {
      // A scope that drops its diagnostics whole (Perl `IGNORE_ERRORS`) — a trial digested again where it is used,
      // the muted no-dump expl3 reload — drops what it writes to the terminal and the log too: the blank line
      // LaTeX's `\GenericError` writes ahead of each error (`\immediate\write\@unused{}`) printed 2,415 empty lines
      // over the reload's 5,015 dropped errors, scrolling away why the run had no dump (issue 988; OD #1148).
    } else if port < 0 {
      NoteLog!(tokens.untex());
    } else {
      Note!(tokens.untex());
    }
  });

  // Since we don't paginate, we're effectively always "shipping out",
  // so all operations are \immediate (`{}`: it makes no box, so none in a formula's `tex`)
  DefPrimitive!("\\immediate", {});

  //======================================================================
  // High-level input
  //----------------------------------------------------------------------
  // \input            c  inserts a file at the current position in the source file.
  DefMacro!("\\input TeXFileName", sub[(name)] {
    let (file, braced) = tex_file_name(&name.unlist());
    if braced {
      // A LaTeX-style argument: load LaTeX.pool if not already.
      //
      // Skip this auto-load during dump-build (`--init=latex.ltx`).
      // We ARE in the process of dumping LaTeX itself — calling
      // `LoadPool!("LaTeX")` recursively from inside fonttext.ltx's
      // `\input {ot1enc.def}` would re-input latex.ltx, exhaust the
      // gullet, and short-circuit the dump (the cascade observed in
      // Task #28's secondary symptoms). Mirrors Perl iniTeX
      // `mode='Base'`, which never auto-loads LaTeX.pool from
      // `\input` during dump-build.
      if !lookup_bool("LaTeX.pool_loaded")
         && !lookup_bool("INI_TEX_MODE") {
        LoadPool!("LaTeX");
      }
    }
    let reloadable_opts = InputOptions { reloadable: true, ..InputOptions::default() };
    input(&file, reloadable_opts)?;
  });
  //======================================================================
  // Special output
  //----------------------------------------------------------------------
  // \special          c  sends material to the dvi file for special processing.
  // The text is tex.web §1354 `scan_toks(false, true)`, expanded as it is read
  // (Perl `\special XGeneralText`, TeX_FileIO.pool.ltxml:177).
  DefPrimitive!("\\special XGeneralText", sub[(arg)] {
    let special_str = arg.to_string();
    // recognize one special graphics inclusion case
    // The name as `\lx@special@graphics` reads it (trimmed, its quotes stripped); none makes no graphic.
    let literal = DVIPS_LITERAL_PREFIXES.iter().any(|p| special_str.trim_start().starts_with(p));
    let named = PSFILE_REGEX
      .captures(&special_str)
      .filter(|_| !literal)
      .map(|cap| cap.get(1).unwrap().as_str())
      .filter(|graphic| !graphic.trim().trim_matches('"').trim().is_empty());
    if let Some(graphic) = named {
      RequirePackage!("graphicx", searchpaths_only => true);
      let mut kv = Vec::new();
      for (prop, prop_regex) in PSFILE_PROP_REGEXES.iter() {
        let prop = *prop;
        if let Some(cap) = prop_regex.captures(&special_str) {
          let prop_val = cap.get(1).unwrap().as_str();
          if !kv.is_empty() {
            kv.push(T_OTHER!(","));
          }
          kv.push(T_OTHER!(prop));
          kv.push(T_OTHER!("="));
          kv.push(T_OTHER!(prop_val));
        }
      }
      // dvips's CLIP is set by the last of `hsize`/`vsize`/`clip` (special.pro `@hsize`, `@vsize`: 1; `@clip`: 2).
      let last = |re: &Regex| re.find_iter(&special_str).last().map(|m| m.start());
      let window_at = PSFILE_PROP_REGEXES
        .iter()
        .filter(|(key, _)| matches!(*key, "hsize" | "vsize"))
        .filter_map(|(_, re)| last(re))
        .max();
      if last(&PSFILE_CLIP_REGEX).is_some_and(|clip_at| window_at.is_none_or(|w| clip_at > w)) {
        if !kv.is_empty() {
          kv.push(T_OTHER!(","));
        }
        kv.push(T_OTHER!("clip"));
      }
      if !kv.is_empty() {
        let mut wrapped = vec![T_OTHER!("[")];
        wrapped.extend(kv);
        wrapped.push(T_OTHER!("]"));
        kv = wrapped;
      }

      unread_vec(vec![T_BEGIN!(), T_OTHER!(graphic), T_END!()]);
      unread_vec(kv);
      unread_one(T_CS!("\\lx@special@graphics"));
    } else if !literal && PSFILE_KEY_REGEX.is_match(&special_str) {
      // dvips would include a figure here; a lost figure is counted (Perl: an Info).
      Warn!("expected", "special", s!("A psfile= special without a file name makes no graphic: {arg}"));
    } else if crate::tpic::tpic_op(&special_str).is_some() {
      // A tpic drawing special (eepic's `\path`, `\arc`, `\ellipse`, its `\circle`), which a DVI driver draws where it
      // is shipped out; Perl drops it as below (OXIDIZED_DESIGN_DIVERGENCES #1313).
      let mut tokens = vec![T_CS!("\\lx@tpic@special"), T_BEGIN!()];
      tokens.extend(ExplodeText!(&special_str));
      tokens.push(T_END!());
      unread_vec(tokens);
    } else {
      // A dvips header (`\special{! …}`) is PostScript run before the page; its numeric constants are recorded as
      // `dvips_header:<name>`, as PostScript drawing commands may name them in their arguments (axodraw's,
      // axodraw_sty.rs: 1701.01554 `/Ldensity {0.25} def`, 0901.1195 `/Tdensity {0.10} def`). Nothing is drawn.
      if special_str.trim_start().starts_with('!') {
        for cap in PS_HEADER_NUMBER_REGEX.captures_iter(&special_str) {
          if let Some(value) = cap.get(2).or_else(|| cap.get(3)) {
            assign_value(&s!("dvips_header:{}", &cap[1]), value.as_str().to_string(), Some(Scope::Global));
          }
        }
      }
      Info!("ignored", "special", s!("Unrecognized TeX Special: {arg}"));
      // It prints nothing, but is an item of the list (tex.web §1354): `\unskip` after it finds no glue.
      if !lookup_bool_sym(pin!("IN_MATH")) {
        let props = stored_map!("isEmpty" => true, "isWhatsit" => true);
        return Ok(vec![Digested::from(Tbox::new(pin!(""), None, None, Invocation!(T_CS!("\\special"), vec![Some(arg)]), props))]);
      }
    }
  });
  // A tpic special, acting where it is shipped out: absorbed, it changes the driver's pen, path or shade, or draws the
  // object it ends (crate::tpic; OXIDIZED_DESIGN_DIVERGENCES #1313). It takes no room, as a special does not.
  DefConstructor!("\\lx@tpic@special Undigested", sub[document, _args, props] {
    let text = |key: &str| props.get(key).map(|v| v.to_string()).unwrap_or_default();
    crate::tpic::absorb_tpic_special(document, &text("special"), &text("color"))?;
  },
    alias      => "\\special",
    sizer      => 0,
    properties => sub[args] {
      let special = args.first().and_then(Option::as_ref);
      let special = special.map(|a| a.to_string()).unwrap_or_default();
      Ok(stored_map!("special" => special, "color" => crate::tpic::pic_color()))
    });

  // Adapted from graphicx.sty.ltxml — handles \special{psfile=…} graphics
  DefKeyVal!("SpecialPS", "angle", "");
  DefKeyVal!("SpecialPS", "voffset", "");
  DefKeyVal!("SpecialPS", "hoffset", "");
  DefKeyVal!("SpecialPS", "hsize", "");
  DefKeyVal!("SpecialPS", "vsize", "");
  DefKeyVal!("SpecialPS", "hscale", "");
  DefKeyVal!("SpecialPS", "vscale", "");
  DefKeyVal!("SpecialPS", "llx", "");
  DefKeyVal!("SpecialPS", "lly", "");
  DefKeyVal!("SpecialPS", "urx", "");
  DefKeyVal!("SpecialPS", "ury", "");
  DefKeyVal!("SpecialPS", "rwi", "");
  DefKeyVal!("SpecialPS", "rhi", "");
  DefKeyVal!("SpecialPS", "clip", "");
  // Perl `tex_file_io.pool.ltxml` (the `\lx@special@graphics`
  // DefConstructor in the commented block below): strip surrounding
  // quotes from the path, search GRAPHICSPATHS for candidates, map
  // psfile-style options (hscale/vscale/hsize/vsize/angle/h+voffset)
  // to graphicx-style options (xscale/yscale/width/height/angle/trim
  // +clip). The prior Rust port was a one-liner emitting
  // `<ltx:graphics graphic='#2'/>` with the raw quoted path and no
  // candidates, so the post-processor couldn't find the source even
  // when it was present in the source directory. Driver:
  // astro-ph0002170 (8 `\special{psfile="figN.ps" angle=… hsize=…}`
  // invocations, all emitting `expected:source` warnings before this
  // fix).
  DefConstructor!(
    "\\lx@special@graphics OptionalKeyValsWhole:SpecialPS Semiverbatim",
    "<ltx:graphics graphic='#path' candidates='#candidates' options='#options'/>",
    properties => sub[args] {
      // arg 0: keyvals, arg 1: graphic path (Semiverbatim)
      let raw = args[1].as_ref().map(|a| a.to_attribute()).unwrap_or_default();
      // Perl L276: `$path =~ s/("+)(.+)\g1/$2/;` — strip matched pairs
      // of double-quotes around the value (`\special{psfile="fig.ps"}`
      // arrives with the quotes in the argument string).
      let path_trimmed = raw.trim().trim_matches('"').to_string();
      let candidates = util::image::image_candidates(&path_trimmed);
      // Map psfile-style options to graphicx-style. Perl L282-311.
      let mut options_vec: Vec<String> = Vec::new();
      let (mut window, mut scales, mut sizes) = ((None, None), (None, None), (None, None));
      let (mut offset, mut angle, mut clip) = ((0.0, 0.0), None, false);
      let (mut special_box, mut fit_size) = ([None; 4], (None, None));
      if let Some(ref kv_digested) = args[0]
        && let DigestedData::KeyVals(kv) = kv_digested.data() {
          for (key, value) in kv.get_pairs() {
            let s = value.to_string();
            // `clip` (passed only when it is the last of `hsize`/`vsize`/`clip`) is dvips's `CLIP 2`, with no number.
            clip |= key == "clip";
            // dvips reads every key as a number (Perl `int` for the scales and offsets, a string for the rest).
            let Some(n) = dvips_number(&s) else { continue };
            match key.as_str() {
              "hscale" => scales.0 = Some(n / 100.0),
              "vscale" => scales.1 = Some(n / 100.0),
              // A bare `hsize`/`vsize` is dvips's clip window (special.pro `@hsize`: `/hs X/CLIP 1 N`), no scaling
              // size (Perl :225-232 makes it `width`/`height`; astro-ph0112082, row PSFILEHSIZECLIP); one with a unit
              // (`hsize=3in`, dvips's `3 @hsize`) is copied as Perl copies it.
              "hsize" => match dvips_size_with_unit(&s) {
                Some(v) => sizes.0 = Some(v),
                None => window.0 = Some(n),
              },
              "vsize" => match dvips_size_with_unit(&s) {
                Some(v) => sizes.1 = Some(v),
                None => window.1 = Some(n),
              },
              "angle" => angle = Some(n),
              // dvips only moves the figure by its offsets (special.pro `@setspecial`: `ho vo TR`); an offset
              // alone clips nothing, so they make no `trim`/`clip` (Perl :237-245 crops; hep-ph0309202, OD #1282).
              "hoffset" => offset.0 = n,
              "voffset" => offset.1 = n,
              "llx" => special_box[0] = Some(n),
              "lly" => special_box[1] = Some(n),
              "urx" => special_box[2] = Some(n),
              "ury" => special_box[3] = Some(n),
              "rwi" => fit_size.0 = Some(n / 10.0),
              "rhi" => fit_size.1 = Some(n / 10.0),
              _ => {},
            }
          }
        }
      // `rwi`/`rhi` (tenths of bp) fit the special's box to that width/height, one alone keeping its aspect, then
      // `llx neg lly neg TR` (special.pro `@setspecial`; astro-ph9712142, row PSFILEBBOX).
      let span = |size: Option<f64>, lo: Option<f64>, hi: Option<f64>| Some(size? / (hi? - lo?));
      let fit_w = span(fit_size.0, special_box[0], special_box[2]);
      let fit_h = span(fit_size.1, special_box[1], special_box[3]);
      // A fit that collapses the figure (`rwi=0`: dvips draws nothing) or lacks its box keeps it whole.
      let positive = |&(x, y): &(f64, f64)| x > 0.0 && y > 0.0 && (x * y).is_finite();
      let fit = fit_w.or(fit_h).zip(fit_h.or(fit_w)).filter(positive);
      let fit = fit.zip(special_box[0].zip(special_box[1]));
      let ((fx, fy), (ox, oy)) = fit.unwrap_or(((1.0, 1.0), (0.0, 0.0)));
      let scale = (scales.0.unwrap_or(1.0), scales.1.unwrap_or(1.0));
      let scale_option = |v: f64| ((v * 1e9).round() / 1e9).to_string();
      if scales.0.is_some() || fx != 1.0 {
        options_vec.push(format!("xscale={}", scale_option(scale.0 * fx)));
      }
      if scales.1.is_some() || fy != 1.0 {
        options_vec.push(format!("yscale={}", scale_option(scale.1 * fy)));
      }
      options_vec.extend(sizes.0.map(|v| format!("width={v}")));
      options_vec.extend(sizes.1.map(|v| format!("height={v}")));
      options_vec.extend(angle.map(|n| format!("angle={n}")));
      // The window, laid at the reference point before the offset moves the figure, is a clip where it cuts ink;
      // `CLIP 2` clips to the special's own box instead (no window).
      let bbox = util::image::postscript_boxes_of_candidates(&candidates)
        .and_then(|boxes| boxes.bounding_box.or(boxes.hires_bounding_box));
      let viewport = bbox.and_then(|bbox @ (llx, lly, urx, ury)| {
        if clip {
          let [Some(x0), Some(y0), Some(x1), Some(y1)] = special_box else { return None };
          dvips_clip_viewport(bbox, (Some(x1 - x0), Some(y1 - y0)), (1.0, 1.0), (-x0, -y0), 0.0)
        } else if window.0.is_some() || window.1.is_some() {
          let fitted = ((llx - ox) * fx, (lly - oy) * fy, (urx - ox) * fx, (ury - oy) * fy);
          let v = dvips_clip_viewport(fitted, window, scale, offset, angle.unwrap_or(0.0))?;
          Some([v[0] / fx, v[1] / fy, v[2] / fx, v[3] / fy])
        } else {
          None
        }
      });
      if let Some(viewport) = viewport {
        let viewport = viewport.map(|v| ((v * 1e4).round() / 1e4).to_string()).join(" ");
        options_vec.push(format!("viewport={viewport}"));
        options_vec.push("clip=true".to_string());
      }
      let options = options_vec.join(",");
      Ok(stored_map!("path" => path_trimmed, "candidates" => candidates, "options" => options))
    },
    // (its `hsize`/`vsize` are numbers of big points: no float's relative chain reads them, FIGURE_MODEL.md rule 14)
    after_digest => sub[whatsit] {
      note_panel_size_unstated(whatsit);
    },
    mode => "text"
  );
  Let!("\\ltx@special@graphics", "\\lx@special@graphics");
  // Original Perl (more complete):
  // DefConstructor('\ltx@special@graphics OptionalKeyVals:SpecialPS Semiverbatim',
  //   "<ltx:graphics graphic='#path' candidates='#candidates' options='#options'/>",
  //   sizer      => \&image_graphicx_sizer,
  //   properties => sub {
  //     my ($stomach, $kv, $path) = @_;
  //     $path = ToString($path); $path =~ s/^\s+//; $path =~ s/\s+$//;
  //     $path =~ s/("+)(.+)\g1/$2/;
  //     my $searchpaths = LookupValue('GRAPHICSPATHS');
  //     my @candidates  = pathname_findall($path, types => ['*'], paths => $searchpaths);
  //     if (my $base = LookupValue('SOURCEDIRECTORY')) {
  //       @candidates = map { pathname_relative($_, $base) } @candidates; }
  //     my $options = '';
  //     if ($kv) {    # remap psfile options to includegraphics options:
  //       if (my $hscale = $kv->getValue('hscale')) {
  //         $hscale = $hscale && int(ToString($hscale)) / 100;
  //         $options .= ',' if $options;
  //         $options .= "xscale=$hscale"; }
  //       if (my $vscale = $kv->getValue('vscale')) {
  //         $vscale = $vscale && int(ToString($vscale)) / 100;
  //         $options .= ',' if $options;
  //         $options .= "yscale=$vscale"; }
  //       if (my $hsize = $kv->getValue('hsize')) {
  //         $hsize = ToString($hsize);
  //         $options .= ',' if $options;
  //         $options .= "width=$hsize"; }
  //       if (my $vsize = $kv->getValue('vsize')) {
  //         $vsize = ToString($vsize);
  //         $options .= ',' if $options;
  //         $options .= "height=$vsize"; }
  //       if (my $angle = $kv->getValue('angle')) {
  //         $angle = ToString($angle);
  //         $options .= ',' if $options;
  //         $options .= "angle=$angle"; }
  //       my $voffset = $kv->getValue('voffset') || 0;
  //       $voffset = $voffset && int(ToString($voffset));
  //       my $hoffset = $kv->getValue('hoffset') || 0;
  //       $hoffset = $hoffset && int(ToString($hoffset));
  //       if ($voffset || $hoffset) {
  //         my $left   = -$hoffset;
  //         my $bottom = -$voffset;
  //         $options .= "," if $options;
  //         $options .= "trim=$left $bottom 0 0,clip=true"; } }
  //     (options => $options, path => $path, candidates => join(',', @candidates)); },
  //   mode => 'text');
  // Since these ultimately generate external resources, it can be useful to have a handle on them.
  Tag!("ltx:graphics", after_open => sub[document, node] {
    document.generate_id(node, "g")?;
  });

  //======================================================================
  // output processing
  //----------------------------------------------------------------------
  // \shipout          c  sends the contents of a box to the dvi file.
  // \output           pt holds the token list used to typeset one page.

  // `\shipout` scans its box operand as `\setbox` does (tex.web §1073
  // `leader_ship` with `ship_out_flag`, §1084 `scan_box`) and hands the box to
  // `ship_out` (§1075 `box_end`, §638). LaTeXML has no pages: the shipped-out
  // box is emitted in place, where `\box` would put it in the current mode.
  // Perl defines no `\shipout` (TeX_FileIO.pool.ltxml:257 is a placeholder);
  // LaTeX's `\shipout` is `\__shipout_execute:` (latex.ltx:19911-19917), whose
  // `\setbox\l_shipout_box` + `\afterassignment` chain ends in
  // `\tex_shipout:D \box_use:N \l_shipout_box` (latex.ltx:19986), the
  // expl3-code.tex:531 copy of this primitive. With a braced operand
  // (`\shipout\vbox{…}`) Perl parks the `\afterassignment` token for the box
  // body (TeX_Box.pool.ltxml:170-172), so it reaches `\tex_shipout:D`, reports
  // it undefined and typesets the box in place; with a register operand
  // (`\shipout\box255`) the token never fires (KNOWN_PERL_ERRORS #253) and the
  // box is lost silently. Rust fires it for both since batch 56ir, so both
  // errored until the primitive existed.
  // Witness: coverpage/SimpleSample (the cover page `\shipout\box255`).
  // Guard: `shipout_parskip::shipout_emits_the_box_in_place`.
  DefPrimitive!("\\shipout", {
    match crate::tex_box::read_box_operand()? {
      Some(xtoken) => invoke_token(&xtoken)?,
      None => Vec::new(),
    }
  });
  DefRegister!("\\output", Tokens!());
});

/// Close input stream `port` (`\closein`): finish its mouth, if one is open, and clear it.
fn close_input_stream(port: &str) {
  let file_key = s!("input_file:{}", port);
  if let Some(mouth) = input_stream_to_change(&file_key) {
    mouth.borrow_mut().finish();
    // Perl TeX_FileIO.pool.ltxml:72 assigns undef, as `\closeout` does.
    AssignValue!(&file_key, Stored::None, Some(Scope::Global));
  }
}
