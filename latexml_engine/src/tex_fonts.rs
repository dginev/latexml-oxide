//! TeX Fonts
//!
//! Core TeX Implementation for LaTeXML

use crate::{base_utilities::already_reported, prelude::*};

LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Fonts Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  //======================================================================
  // Font declaration
  //----------------------------------------------------------------------
  // \font             iq loads information about a font into TeX's memory.
  // \fontname         c  returns the system file name for a font.
  // \fontdimen        iq holds font parameters.
  // \nullfont         iq is a predefined font with no characters.

  // # 2nd arg is <font> = <fontdef token> | \font | <family member>
  // #  <family member> = <font range><4bit number>
  // #  <font range> = \textfont | \scriptfont | \scriptscriptfont
  // Perl: FontDef param type — for \textfont/\scriptfont/\scriptscriptfont, reads family
  // number and looks up the stored font CS token.  For \font, returns current_FontDef.
  DefParameterType!(FontToken, sub[_inner, _extra] { read_font_ident()? });

  // Perl TeX_Fonts.pool.ltxml L77-78: default skew/hyphen registers
  // before \font.
  DefRegister!("\\defaultskewchar", Number!(-1));
  DefRegister!("\\defaulthyphenchar", Number!(45)); // ord('-') = 45

  // Perl: \font SkipSpaces Token SkipSpaces SkipMatch:= SkipSpaces TeXFileName
  // (TeX_Fonts.pool.ltxml:82). The name is tex.web §1257's `get_r_token`
  // (`RedefinableToken`), which skips the spaces before it (`\font  \foo  =
  // cmr10`) and crosses the end of an input file. The optional `=` is scanned with expansion
  // (tex.web §1257, §405; KNOWN_PERL_ERRORS #398).
  DefPrimitive!("\\font RedefinableToken SkipSpaces SkipKeyword:= SkipSpaces TeXFileName",
  sub[(cs, name_arg)] {
    let (name, _) = tex_file_name(&name_arg.unlist());
    // tex.web §1257 `new_font`: `define(u, set_font, null_font)` before the size is scanned, so
    // `\font\y=cmr10 \y` finds a font, not an undefined `\y`, while looking for "at" (Perl
    // reads the keywords first: KPE #411). A plain meaning assignment: no `\afterassignment`
    // token may fire before the size is read (tex.web §1269 fires it after the whole `\font`),
    // and a locked name (the old papers' `\font\abstract=cmr8`, below) keeps its binding.
    // Guards `perfect_kernel_batch58::{font_name_is_defined_before_its_size,
    // font_keeps_a_locked_name}`.
    if !is_definition_locked(&cs) {
      let scope = if get_prefix("global") { Scope::Global } else { Scope::Local };
      let nullfont = lookup_meaning(&T_CS!("\\nullfont")).unwrap_or(Stored::None);
      assign_meaning(&cs, nullfont, Some(scope));
    }
    // Read optional "at <dimen>" or "scaled <number>" — Perl: TeX_Fonts.pool.ltxml L88-94
    //   if    ($gullet->readKeyword('at'))     { $at = $gullet->readDimension; }
    //   elsif ($gullet->readKeyword('scaled')) { $scaled = $gullet->readNumber/1000; }
    // The `elsif` is load-bearing: only one branch fires. Without it, an
    // `at <dim> scaled <n>` input would have BOTH consumed instead of leaving
    // `scaled <n>` in the stream as Perl does.
    let mut at_pt = None;
    let mut at_sp = None;  // raw sp value, needed for shared-key precision
    let mut scaled = None;
    if read_keyword(&["at"])?.is_some() {
      let d = read_dimension()?;
      at_sp = Some(d.value_of());            // exact sp count, lossless
      at_pt = Some(d.pt_value(None));        // ≈2-decimal pt for display
    } else if read_keyword(&["scaled"])?.is_some() {
      scaled = Some(read_number()?.value_of() as f64 / 1000.0);
    }
    let props_opt = if let Some(mut props) = font::decode_fontname(&name, at_pt, scaled) {
      props.name = Some(Cow::Owned(name.clone()));
      // tex.web §568: without `at`, TeX loads the font at its TFM design size (times `scaled`);
      // the name's digits only approximate it (bbm17 is 17.28pt) and a name without digits gives
      // Perl's 1pt (manfnt; KPE #409).
      if at_pt.is_none()
        && let Some(design) = font::tfm::tfm_for(&name).and_then(|tfm| tfm.design_size)
      {
        props.size = Some(design * scaled.unwrap_or(1.0));
      }
      Some(props)
    } else { // Failed?
      let message = s!("Unrecognized font name {:?} Font switch macro {:?}
      will have no effect", name, cs.stringify());
      Info!("unexpected", name, message);
      None
    };
    skip_spaces()?;
    // When `scaled <N>` was used, derive `at_sp` from the resolved size
    // so two `\font` declarations resolving to the same effective size
    // (e.g. `at 5pt` vs `scaled 500` of cmr10) share the same shared
    // key — without this, hyphenchar/fontdimen writes through one are
    // invisible from the other. plainfonts_test L42 catches this.
    if at_sp.is_none()
      && let Some(sz_pt) = props_opt.as_ref().and_then(|p| p.size) {
        at_sp = Some((sz_pt * 65536.0).round() as i64);
      }
    // `at_str_opt` is used only for the `\meaning` display ("at 5.0pt").
    let at_str_opt = if let Some(at_val) = at_pt {
      Some(s!("{at_val:.1}pt"))
    } else if let Some(_sc) = scaled {
      props_opt.as_ref().and_then(|p| p.size).map(|sz| s!("{sz:.1}pt"))
    } else {
      None
    };
    install_font_def(cs, &name, props_opt, at_sp, at_str_opt, None)?;
    // tex.web §1269: the `\afterassignment` token follows the whole assignment (Perl never fires
    // it, DIVERGENCES #394).
    after_assignment()?;
  });

  // Perl: DefMacro('\fontname FontDef', sub { Explode($fontinfo && $$fontinfo{name}
  //       || "fontname not available") })
  // Perl's FontDef param type: for \font, looks up current_FontDef, falls back to \lx@default@font
  DefMacro!("\\fontname FontToken", sub[args] {
    let token = args.into_iter().next().unwrap().expected_token();
    let cs_str = token.to_string();
    // Determine which font CS to look up
    let lookup_cs = if cs_str == "\\font" {
      // The current font (Perl: current_FontDef, else \lx@default@font).
      current_font_identifier()?
    } else {
      token
    };
    // The identifier's own fontinfo, which a `\let` alias shares (Perl's FontDef `fontID`; `\DeclareFixedFont`'s
    // `\let#1\the\font`). tex.web §1261: the null font's name is "nullfont" (the recovery of a missing font identifier).
    let key = s!("fontinfo_{}", font_identifier_cs(lookup_cs));
    // Same pattern for the font-name read — we only need the owned name
    // String, never the Rc<Font>.
    let name = if is_null_font(token) {
      Some(s!("nullfont"))
    } else {
      with_value(&key, |v| match v {
        Some(Stored::Font(f)) => f.name.as_ref().map(|n| n.to_string()),
        _ => None,
      })
    };
    Tokens::new(Explode!(name.unwrap_or_else(|| s!("fontname not available"))))
  });
  DefRegister!("\\fontdimen Number FontToken", Dimension::new(0),
    getter => sub[args] {
      // `\fontdimen` is a parametrized register (Number FontToken). A bare
      // register lookup with no args — e.g. pgfmath's `pgfmath_register_lookup`
      // (tikz-cd 1908.10358, 1910.04182) — supplies none. Degrade to the 0pt
      // default instead of panicking on `args.remove(0)` (pgfmath maps both
      // None and 0pt to 0.0 anyway).
      if args.len() < 2 {
        return Some(Dimension::new(0).into());
      }
      let p = args.remove(0).expect_number().value_of();
      let key = font_parameters_key(args.remove(0).expected_token());
      // A parameter the font lacks, or a font with none, reads 0 (Perl
      // TeX_Fonts.pool.ltxml:131-137).
      let sp = usize::try_from(p).map_or(0, |p| font_parameter(&key, p).unwrap_or(0));
      Dimension::new(sp)
    },
    setter => sub[value, _scope, args] {
      // Same parametrized-register guard as the getter: skip a no-arg write
      // rather than panic on `args.remove(0)`.
      if args.len() < 2 {
        return Ok(());
      }
      let p = args.remove(0).expect_number().value_of();
      let key = font_parameters_key(args.remove(0).expected_token());
      let value: Dimension = value.into();
      match usize::try_from(p) {
        // tex.web §580 stops the job here; the write is dropped instead.
        Ok(p) if p > font::FONT_MEM_SIZE => {
          emit_error("capacity", "\\fontdimen", &s!(
            "TeX capacity exceeded, sorry [font memory={}]: \\fontdimen{p} is not assigned",
            font::FONT_MEM_SIZE
          ));
        },
        Ok(p) => {
          set_font_parameter(&key, p, value.value_of());
        },
        Err(_) => {},
      }
    }
  );
  // \defaultskewchar / \defaulthyphenchar moved up to mirror Perl
  // L77-78 (right before \font).

  // Not sure what this should be...
  DefPrimitive!("\\nullfont", None, font => {family => "nullfont"});

  //======================================================================
  // Italic correction
  //----------------------------------------------------------------------
  // / (italic corr.)  c  inserts an italic correction.
  DefPrimitive!("\\/", {
    Tbox::new(
      pin!(""),
      None,
      None,
      Tokens!(T_CS!("\\/")),
      // An italic correction is a kern (tex.web §1113).
      stored_map!("isSpace" => true, "isKern" => true, "name" => "italiccorr", "width" => Dimension::default()),
    )
  });
  DefPrimitive!("\\lx@fontencoding{}", sub[(encoding)] {
    let encoding = Expand!(encoding).to_string();
    MergeFont!(encoding => decoding_encoding(encoding.clone()));
    // latex.ltx:10490-10516: a `\fontencoding` that changes the encoding arms
    // `\@@enc@update`, which the next `\selectfont` runs. Here the switch is
    // complete at once (the font is merged above; `\selectfont` never reads
    // `\f@encoding`), so the step of it that concerns us runs now, its last line
    // `\let\cf@encoding\f@encoding` (:10515), when `\cf@encoding` does not name
    // the encoding just selected (:10495 `\ifx\cf@encoding\f@encoding`); the
    // `-cmd` rebinds and `\T@<enc>`/`\D@<enc>` never ran here. The kernel's own
    // `\cf@encoding` reads the font and always matches; a concrete one — babel's
    // language switch (babel_support_sty.rs, Perl babel_support.sty.ltxml:151)
    // — did not move, so after `\usepackage[english]{babel}` every text command
    // inside `\ensuregreek`, `\textgreek` or `{\fontencoding{LGR}\selectfont …}`
    // dispatched to T1: `\T1\accpsili` and `\T1\textepsilon` are undefined, the
    // `?` defaults too, and the letters vanished (UTF-8 ἐ is
    // `\ensuregreek{\accpsili\textepsilon}`, lgrenc.dfu:220). After the `\let`
    // `\cf@encoding` is the live macro again: right through the merges that
    // bypass this primitive (fontenc, Semiverbatim's ASCII), but not
    // `\ifx`-equal to a name (babel.sty:1694 `\allowhyphens`) until the next
    // language switch makes it concrete again. Perl shares the loss
    // (KNOWN_PERL_ERRORS #290). Witness: greek-fontenc hyperref-with-greek.
    // Guard: `greek_text::babel_keeps_text_commands_in_the_selected_encoding`.
    let cf_encoding = T_CS!("\\cf@encoding");
    let f_encoding = T_CS!("\\f@encoding");
    if lookup_definition(&f_encoding)?.is_some() && Expand!(cf_encoding).to_string() != encoding {
      Let!(cf_encoding, f_encoding);
    }
    Ok(Vec::new())
  });
  // Used for SemiVerbatim text. Rust-only: 0x10/0x11 are the dotless ı and ȷ (OT1's, Perl TeX_Fonts.pool.ltxml:205)
  // where Perl has none: ASCII has no glyph there, and `\'{\i}` in an address set in this encoding
  // (`\lx@address@textfont`, `\lx@address@urlfont`) printed the accent alone, "Mar´a".
  DeclareFontMap!("ASCII", mixrc![
    None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None,
    '\u{0131}', '\u{0237}', None, None, None, None, None, None, None, None, None, None, None, None,
    None, None, ' ', '!', '"', '#', '$', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/',
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', ':', ';', '<', '=', '>', '?', '@', 'A', 'B',
    'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U',
    'V', 'W', 'X', 'Y', 'Z', '[', '\\', ']', '^', '_', '`', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h',
    'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '{',
    '|', '}', '~', None
  ]);

  // Note that several entries are used for accents, and in practice will actually
  // be used in something like an m:mover; thus they needn't (shouldn't?) be "small"
  // There are also some questions about which choices are best
  // grave & acute accents (entry 0x12 & 0x13) (often typed using 0x60 & 0x27)
  //   are probably best using U+60(grave accent) & U+B4(acute accent)
  //   but could be U+2035 (reversed prime) & U+2032 (prime).  (particularly for math?)
  //   [we do use these for \prime, however!]
  //   or U+02CB (modifier letter grave accent) & U+02CA (modifier letter acute accent)
  // Similarly, hat & tilde (entries 0x5E & 0x7E)
  //   typed using ^ 0x5E circumflex accent) & ~ 0x7E  tilde
  //   are probably best just sticking with U+5E & U+7E
  //   but could be U+02C6 (modifier letter circumflex accent) U+02DC (small tilde)
  // [Note that generally we're using codepoints characterized as "modifier letter"
  // only when no other spacing point is available.]
  DeclareFontMap!("OT1", mixrc![
    '\u{0393}', '\u{0394}', '\u{0398}', '\u{039B}', '\u{039E}', '\u{03A0}', '\u{03A3}', '\u{03A5}',
    '\u{03A6}', '\u{03A8}', '\u{03A9}', '\u{FB00}', '\u{FB01}', '\u{FB02}', '\u{FB03}', '\u{FB04}',
    '\u{0131}', '\u{0237}', '\u{0060}', '\u{00B4}', '\u{02C7}', '\u{02D8}', '\u{00AF}', '\u{02DA}',
    '\u{00B8}', '\u{00DF}', '\u{00E6}', '\u{0153}', '\u{00F8}', '\u{00C6}', '\u{0152}', '\u{00D8}',
    '\u{0335}', '!', '\u{201D}', '#', '$', '%', '&', '\u{2019}', '(', ')', '*', '+', ',', '-', '.',
    '/', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', ':', ';', '\u{00A1}', '=', '\u{00BF}',
    '?', '@', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q',
    'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '[', '\u{201C}', ']', '\u{02C6}', '\u{02D9}',
    '\u{2018}', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p',
    'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '\u{2013}', '\u{2014}', '\u{02DD}',
    '\u{02DC}', '\u{00A8}'
  ]); // TODO: do we really need '\u{00A0}'\x{0335} as a single entry?

  DeclareFontMap!(
    "OT1",
    mixrc![
      '\u{0393}', '\u{0394}', '\u{0398}', '\u{039B}', '\u{039E}', '\u{03A0}', '\u{03A3}',
      '\u{03A5}', '\u{03A6}', '\u{03A8}', '\u{03A9}', '\u{2191}', '\u{2193}', '\'', '\u{00A1}',
      '\u{00BF}', '\u{0131}', '\u{0237}', '\u{0060}', '\u{00B4}', '\u{02C7}', '\u{02D8}',
      '\u{00AF}', '\u{02DA}', '\u{00B8}', '\u{00DF}', '\u{00E6}', '\u{0153}', '\u{00F8}',
      '\u{00C6}', '\u{152}', '\u{00D8}', '\u{2423}', '!', '"', '#', '$', '%', '&', '\u{2019}', '(',
      ')', '*', '+', ',', '-', '.', '/', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', ':',
      ';', '<', '=', '>', '?', '@', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L',
      'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '[', '\\', ']', '^',
      '_', '\u{2018}', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o',
      'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '{', '|', '}', '~', '\u{00A8}'
    ],
    "typewriter"
  );
  #[rustfmt::skip]
  DeclareFontMap!(
    "OML",
    mixrc![
      // \Gamma     \Delta      \Theta      \Lambda      \Xi         \Pi         \Sigma \Upsilon
      '\u{0393}', '\u{0394}', '\u{0398}', '\u{039B}', '\u{039E}', '\u{03A0}', '\u{03A3}',
      '\u{03A5}',
      // \Phi       \Psi        \Omega      alpha        beta gamma       delta       epsilon
      '\u{03A6}', '\u{03A8}', '\u{03A9}', '\u{03B1}', '\u{03B2}', '\u{03B3}', '\u{03B4}',
      '\u{03F5}', // zeta       eta         theta iota         kappa      lambda       mu nu
      '\u{03B6}', '\u{03B7}', '\u{03B8}', '\u{03B9}', '\u{03BA}', '\u{03BB}', '\u{03BC}',
      '\u{03BD}', // xi         pi          rho         sigma       tau         upsilon     phi chi
      '\u{03BE}', '\u{03C0}', '\u{03C1}', '\u{03C3}', '\u{03C4}', '\u{03C5}', '\u{03D5}',
      '\u{03C7}',
      // psi        omega       varepsilon  vartheta    varpi       varrho  varsigma    varphi
      '\u{03C8}', '\u{03C9}', '\u{03B5}', '\u{03D1}', '\u{03D6}', '\u{03F1}', '\u{03C2}',
      '\u{03C6}',
      // l.harp.up  l.harp.dn   r.harp.up   r.harp.dnlhook       rhook       rt.tri     lf.tri
      '\u{21BC}', '\u{21BD}', '\u{21C0}', '\u{21C1}', '\u{2E26}', '\u{2E27}', '\u{25B9}',
      '\u{25C3}',
      // old style numerals! (no separate codepoints ?)
      // 0          1           2           3             4           5          6           7
      '0', '1', '2', '3', '4', '5', '6',
      '7', /* 8          9           .           ,             <           /          >
            * star */
      '8', '9', '.', ',', '\u{003C}', '\u{002F}', '\u{003E}',
      '\u{22C6}', /* partial    A           B           C             D           E          F
                   * G */
      '\u{2202}', 'A', 'B', 'C', 'D', 'E', 'F',
      'G', // H          I           J           K             L           M          N           O
      'H', 'I', 'J', 'K', 'L', 'M', 'N',
      'O', // P          Q           R           S             T           U          V           W
      'P', 'Q', 'R', 'S', 'T', 'U', 'V',
      'W', /* X          Y           Z           flat          natural     sharp      smile
            * frown */
      'X', 'Y', 'Z', '\u{266D}', '\u{266E}', '\u{266F}', '\u{2323}',
      '\u{2322}', /* ell        a           b           c             d           e          f
                   * g */
      '\u{2113}', 'a', 'b', 'c', 'd', 'e', 'f',
      'g', // h          i           j           k             l           m          n           o
      'h', 'i', 'j', 'k', 'l', 'm', 'n',
      'o', // p          q           r           s             t           u          v           w
      'p', 'q', 'r', 's', 't', 'u', 'v',
      'w', // x          y           z           dotless i    dotless j    weier-p    arrow
      // acc.inv.breve
      // dotless j is ȷ U+0237 (cmmi10 0x7C, fontmath.ltx:217 `\jmath`); Perl has `j` (KNOWN_PERL_ERRORS #1202)
      'x', 'y', 'z', '\u{0131}', '\u{0237}', '\u{2118}', '\u{2192}', '\u{0361}'
    ]
  ); // Perl: '\u{00A0}' . '\u{0361}' — two-char string, we use U+0361 only

  #[rustfmt::skip]
  DeclareFontMap!(
    "OMS",
    mixrc![
    // minus     dot         times       ast          divide      diamond    plus-minus minus-plus
    '-',        '\u{22C5}', '\u{00D7}', '\u{2217}', '\u{00F7}', '\u{22C4}', '\u{00B1}', '\u{2213}',
    // oplus      ominus      otimes      oslash       odot        bigcirc circ        bullet
    '\u{2295}', '\u{2296}', '\u{2297}', '\u{2298}', '\u{2299}', '\u{25CB}', '\u{2218}', '\u{2219}',
    // asymp      equiv       subseteq    supseteq leq         geq         preceq      succeq
    '\u{224D}', '\u{2261}', '\u{2286}', '\u{2287}', '\u{2264}', '\u{2265}', '\u{2AAF}', '\u{2AB0}',
    // sim        approx      subset      supset       ll          gg   prec        succ
    '\u{223C}', '\u{2248}', '\u{2282}', '\u{2283}', '\u{226A}', '\u{226B}', '\u{227A}', '\u{227B}',
    // leftarrow  rightarrow  uparrow     downarrow    leftrightar nearrow     searrow     simeq
    '\u{2190}', '\u{2192}', '\u{2191}', '\u{2193}', '\u{2194}', '\u{2197}', '\u{2198}', '\u{2243}',
    // Leftarrow  Rightarrow  Uparrow Downarrow    Leftrightar nwarrow     swarrow propto
    '\u{21D0}', '\u{21D2}', '\u{21D1}', '\u{21D3}', '\u{21D4}', '\u{2196}', '\u{2199}', '\u{221D}',
    // prime      infty       in          ni           bigtri.up   bigtri.dn   slash       mapsto
    '\u{2032}', '\u{221E}', '\u{2208}', '\u{220B}', '\u{25B3}', '\u{25BD}', '/', '\u{21A6}',
    // forall     exists      not         emptyset  Re          Im          top         bot
    '\u{2200}', '\u{2203}', '\u{00AC}', '\u{2205}', '\u{211C}', '\u{2111}', '\u{22A4}', '\u{22A5}',
    // aleph      cal A       cal B       cal    C        cal D       cal E       cal F  cal G
    '\u{2135}', '\u{1D49C}', '\u{212C}', '\u{1D49E}', '\u{1D49F}', '\u{2130}', '\u{2131}', '\u{1D4A2}',
    // cal H      cal I       cal J       cal K        cal L      cal M       cal N       cal O
    '\u{210B}', '\u{2110}', '\u{1D4A5}', '\u{1D4A6}', '\u{2112}', '\u{2133}', '\u{1D4A9}', '\u{1D4AA}',
    // cal P      cal Q       cal R cal S        cal T       cal U       cal V   cal W
    '\u{1D4AB}','\u{1D4AC}','\u{211B}','\u{1D4AE}','\u{1D4AF}','\u{1D4B0}','\u{1D4B1}','\u{1D4B2}',
    // cal X      cal Y       cal Z       cup          cap       uplus       wedge       vee
    // uplus is ⊎ U+228E (cmsy10 0x5D, fontmath.ltx:280); Perl has ⊌ U+228C (KNOWN_PERL_ERRORS #1202)
    '\u{1D4B3}','\u{1D4B4}','\u{1D4B5}','\u{222A}','\u{2229}','\u{228E}','\u{2227}','\u{2228}',
    // vdash      dashv       lfloor    rfloor       lceil       rceil       lbrace       rbrace
    '\u{22A2}', '\u{22A3}', '\u{230A}', '\u{230B}', '\u{2308}', '\u{2309}',  '{',         '}',
    // langle     rangle       |          \|  updownarrow Updownarrow backslash   wr
    '\u{27E8}', '\u{27E9}', '|', '\u{2225}', '\u{2195}', '\u{21D5}', '\u{005C}', '\u{2240}',
    // surd       amalg       nabla      int          sqcup      sqcap      sqsubseteq  sqsupseteq
    '\u{221A}', '\u{2210}', '\u{2207}', '\u{222B}', '\u{2294}', '\u{2293}', '\u{2291}', '\u{2292}',
    // section    dagger      ddagger     para         clubsuit  diam.suit   heartsuit  spadesuit
    '\u{00A7}', '\u{2020}', '\u{2021}', '\u{00B6}', '\u{2663}', '\u{2662}', '\u{2661}', '\u{2660}'
    ]
  );

  // (upright, as `\cal` and `\mathcal` say: `{\fam2\tensy F}` has the italic of math in its font, math0012090)
  let cal_font = Font {
    family: Some(Cow::Borrowed("caligraphic")),
    shape: Some(Cow::Borrowed("upright")),
    ..Default::default()
  };
  assign_value(
    "OMS_uppercase_mathstyle",
    Stored::Font(Rc::new(cal_font)),
    Some(Scope::Global),
  );

  #[rustfmt::skip]
  DeclareFontMap!(
    "OMX",
    mixrc![
      // (          )           [           ]             lfloor      rfloor      lceil rceil
      '(', ')', '[', ']', '\u{230A}', '\u{230B}', '\u{2308}',
      '\u{2309}', /* lbrace      rbrace      langle      rangle        |           ||          /
                   * \ */
      '{', '}', '\u{27E8}', '\u{27E9}', '|', '\u{2225}', '/', '\u{005C}', '(', ')', '(', ')', '[',
      ']', '\u{230A}', '\u{230B}', '\u{2308}', '\u{2309}', '{', '}', '\u{27E8}', '\u{27E9}', '/',
      '\u{005C}', '(', ')', '[', ']', '\u{230A}', '\u{230B}', '\u{2308}', '\u{2309}', '{', '}',
      '\u{27E8}', '\u{27E9}', '/', '\u{005C}', '/', '\u{005C}',
      // next two rows are just fragments
      // l.up.paren r.up.paren  l.up.brak   r.up.brak    l.bot.brak  r.bot.brak  l.brak.ext
      // r.brak.ext
      '\u{239B}', '\u{239E}', '\u{23A1}', '\u{23A4}', '\u{23A3}', '\u{23A6}', '\u{23A2}',
      '\u{23A5}', /* l.up.brace r.up.brace  l.bot.brace r.bot.brace  l.brace.mid r.brace.mid
                   * brace.ext  v.arrow.ext */
      '\u{23A7}', '\u{23AB}', '\u{23A9}', '\u{23AD}', '\u{23A8}', '\u{23AC}', '\u{23AA}',
      '\u{23D0}', // l.bot.paren r.bot.paren l.paren.ext     r.paren.ext
      '\u{239D}', '\u{23A0}', '\u{239C}', '\u{239F}', '\u{27E8}', '\u{27E9}', '\u{2294}',
      // ointctr  ointctr  odot(big) odot(big) oplus(big) oplus(big) otimes(big) otimes(big)
      '\u{2294}', '\u{222E}', '\u{222E}', '\u{2A00}', '\u{2A00}', '\u{2A01}', '\u{2A01}',
      // (Perl: 2A00=N-ARY CIRCLED DOT, 2A01=N-ARY CIRCLED PLUS, 2A02=N-ARY CIRCLED TIMES)
      '\u{2A02}', '\u{2A02}', '\u{2211}', '\u{220F}', '\u{222B}', '\u{22C3}', '\u{22C2}',
      // uplus(big)    wedge(big)  vee(big)
      '\u{2A04}', '\u{22C0}', '\u{22C1}', '\u{2211}', '\u{220F}', '\u{222B}', '\u{22C3}',
      '\u{22C2}', '\u{2A04}', '\u{22C0}', '\u{22C1}', '\u{2210}', '\u{2210}', '\u{005E}',
      '\u{005E}', '\u{005E}', '\u{007E}', '\u{007E}', '\u{007E}', '[', ']', '\u{230A}', '\u{230B}',
      '\u{2308}', '\u{2309}', '{', '}',
      // [missing rad frags]     double arrow ext.
      '\u{23B7}', '\u{23B7}', '\u{23B7}', '\u{23B7}', '\u{23B7}', None, None,
      None, // tips of horizontal curly braces: Perl's `\braceld`, `\bracerd`, `\bracelu`, `\braceru`, undef in its map
      '\u{2191}', '\u{2193}', '\u{239D}', '\u{23A0}', '\u{239B}', '\u{239E}', '\u{21D1}', '\u{21D3}'
    ]
  );

  // Perl: Digest('\font\lx@default@font=cmr10');
  Digest!("\\font\\lx@default@font=cmr10")?;

  //======================================================================
  // Perl: TeX_Fonts.pool.ltxml L335-365 — TeX ligatures
  // Note: applied in reverse order of definition (latest defined applied first!)
  // Note also, these are only applied in text content, not in attributes!

  DefPrimitive!("\\@@endash", {
    Tbox::new(
      pin!("\u{2013}"),
      None,
      None,
      Tokens!(T_CS!("\\@@endash")),
      SymHashMap::default(),
    );
  });
  DefPrimitive!("\\@@emdash", {
    Tbox::new(
      pin!("\u{2014}"),
      None,
      None,
      Tokens!(T_CS!("\\@@emdash")),
      SymHashMap::default(),
    );
  });

  // EN DASH (NOTE: With digits before & aft => \N{FIGURE DASH})
  DefLigature!(r"--", "\u{2013}", fontTest => sub[arg] { dash_ligatures(arg) });
  // EM DASH
  DefLigature!(r"---", "\u{2014}", fontTest => sub[arg] { dash_ligatures(arg) });

  // Ligatures for doubled single left & right quotes to convert to double quotes
  DefLigature!("\u{2018}\u{2018}", "\u{201C}",
    fontTest => sub[arg] { quote_ligatures(arg) }); // double left quote
  DefLigature!("\u{2019}\u{2019}", "\u{201D}",
    fontTest => sub[arg] { quote_ligatures(arg) }); // double right quote
  DefLigature!("[?]\u{2018}", "\u{00BF}",
    fontTest => sub[arg] { inverted_ligatures(arg) }); // ? backquote
  DefLigature!("!\u{2018}", "\u{00A1}",
    fontTest => sub[arg] { inverted_ligatures(arg) }); // ! backquote
  // The Cork-family fonts' quotation ligatures (no Perl counterpart: Perl's table is cmr's).
  DefLigature!(",,", "\u{201E}",
    fontTest => sub[arg] { guillemet_ligatures(arg) }); // double low-9 quote
  DefLigature!("<<", "\u{00AB}",
    fontTest => sub[arg] { guillemet_ligatures(arg) }); // left guillemet
  DefLigature!(">>", "\u{00BB}",
    fontTest => sub[arg] { guillemet_ligatures(arg) }); // right guillemet

  // Perl: DefLigature(qr{\.\.\.}, "\x{2026}", fontTest => \&nonTypewriter);
  DefLigature!(r"[.][.][.]", "\u{2026}",
    fontTest => sub[arg] { non_typewriter(arg) }); // ldots
});

/// The encoding a font of `encoding` decodes through: itself when it has a font map, else OT1 (Perl TeX_Fonts.pool.ltxml
/// :169-176), its name kept for `\f@encoding`. OXIDIZED_DESIGN_DIVERGENCES #645: notes 2401.16582, 2109.09701,
/// 2410.03458; amsart's umsa.fd test 2401.06615, 2105.03188, 1506.02470; `U` keeps no map 2306.04672.
pub fn decoding_encoding(encoding: String) -> String {
  if load_font_map(&encoding).is_some() {
    if !lookup_string_from_sym(pin!("lx@fontencoding@unmapped")).is_empty() {
      assign_value(
        "lx@fontencoding@unmapped",
        String::new(),
        Some(Scope::Local),
      );
    }
    return encoding;
  }
  // Once per encoding, as Perl's `Info:fontmap:<enc>` (Package.pm:2920-2927 `LoadFontMap`), not once per font switch
  // (28 to 1 on 2503.04421).
  if !already_reported(&s!("reported_missing_font_encoding_{encoding}")) {
    Info!(
      "missing_font_encoding",
      encoding,
      "Couldn't find font encoding, falling back to OT1"
    );
  }
  assign_value("lx@fontencoding@unmapped", encoding, Some(Scope::Local));
  String::from("OT1")
}

// Perl: TeX_Fonts.pool.ltxml L338-344
fn non_typewriter(font: &Font) -> bool {
  font.get_family().unwrap_or(&Cow::Borrowed("")) != "typewriter"
}

// Beyond the dashes, a ligature is the font's own (its TFM lig/kern program), so the set follows the encoding's fonts,
// measured with pdflatex — cmr (OT1), ec (T1), LH/cm-super (T2A, T2B, T2C, X2), texnansi (LY1), vntex (T5) — and,
// for TU, the TeX ligatures the Unicode formats' fonts load with (tuenc.def:60 `+tlig;`, :100 `mapping=tex-text;`,
// tex-text.map): `` and '' make “ ” in all of them; ,, << >> make „ « » in all but OT1, whose `<` `>` slots are ¡ ¿;
// !` makes ¡ in OT1, T1, LY1 and TU, not in the Cyrillic or Vietnamese fonts (`!‘`; ?` inferred alike).
// Other encodings (OT4, LGR, LAE, LFE, TS1) keep no quote ligature here: unmeasured, or a different ligature program
// (LMC, lmc_fontmap.rs).
// Typewriter text never ligates (Perl's `nonTypewriter`), though T1's ec typewriter fonts do (pdflatex), unmodelled.
// A listing's code never does (`_noligatures`, document.rs). Perl (TeX_Fonts.pool.ltxml L344) has cmr's set for OT1
// and T1 only (KNOWN_PERL_ERRORS #451). Witness arXiv 2605.01573 (T2A quotes). Guard
// `perfect_kernel_batch60::text_ligatures_follow_the_encoding`.
fn encoding_of(font: &Font) -> &str {
  font
    .get_encoding()
    .map_or("OT1", |encoding| encoding.as_ref())
}

/// The dashes are every text font's but typewriter's and tipa's: tipa10.tfm's ligature program has only `""` and `||`
/// (tipa.mf:66-67, t3_fontmap.rs), so `--` in IPA text is two hyphens.
fn dash_ligatures(font: &Font) -> bool { non_typewriter(font) && encoding_of(font) != "T3" }

/// The Cork-family encodings (ec and its Cyrillic, Vietnamese and texnansi relatives) and the Unicode ones.
fn guillemet_ligature_fonts(encoding: &str) -> bool {
  matches!(encoding, "T1" | "T2A" | "T2B" | "T2C" | "X2" | "LY1" | "T5")
    || font::is_unicode_encoding(encoding)
}

fn quote_ligatures(font: &Font) -> bool {
  let encoding = encoding_of(font);
  non_typewriter(font) && (encoding == "OT1" || guillemet_ligature_fonts(encoding))
}

fn guillemet_ligatures(font: &Font) -> bool {
  non_typewriter(font) && guillemet_ligature_fonts(encoding_of(font))
}

fn inverted_ligatures(font: &Font) -> bool {
  let encoding = encoding_of(font);
  non_typewriter(font)
    && (matches!(encoding, "OT1" | "T1" | "LY1") || font::is_unicode_encoding(encoding))
}

/// The state key of the parameter array (`\fontdimen`) of the font `token`
/// selects: the font's shared key, reached through the identifier's
/// `font_id`, which every `\let` alias shares — as Perl's aliases share one
/// FontDef object. Keyed on the token instead, `\let\fb=\fa` then
/// `\fontdimen1\fb=42pt` would write where `\the\fontdimen1\fa` never reads.
/// Witness: tests/structure/glossary.tex `\Gls{cabbage}` → "Cabbage" needs
/// expl3's `c__codepoint_uppercase_index_intarray`, an alias made by
/// `\cs_gset_eq:cc { c__... } { g__... }` (= `\let`).
fn font_parameters_key(token: Token) -> String { font_state_key("fontdimen", token) }

/// The state key of the per-font value `kind` (`fontdimen`, `hyphenchar`,
/// `skewchar`) of the font `token` selects, shared as [`font_parameters_key`]
/// describes — Perl keeps all three in the one fontinfo hash of the font
/// (TeX_Fonts.pool.ltxml:104-107).
pub(crate) fn font_state_key(kind: &str, token: Token) -> String {
  let canonical_cs = font_identifier_cs(token);
  with_value(&s!("font_shared_key_{canonical_cs}"), |value| match value {
    Some(Stored::String(shared_key)) => with(*shared_key, |sk| s!("{kind}_{sk}")),
    _ => s!("{kind}_{canonical_cs}"),
  })
}

/// The identifier `\font` made that `token` selects, through its `font_id`, which a `\let` alias shares (Perl's FontDef
/// `fontID`); else `token` itself.
fn font_identifier_cs(token: Token) -> String {
  lookup_meaning(&token)
    .and_then(|meaning| match meaning {
      Stored::Primitive(primitive) => primitive.font_id,
      _ => None,
    })
    .map(|font_id| {
      with(font_id, |font_id| {
        font_id
          .strip_prefix("fontinfo_")
          .unwrap_or(font_id)
          .to_string()
      })
    })
    .unwrap_or_else(|| token.to_string())
}

/// Install `cs` as a font identifier selecting `props` — Perl's `FontDef`
/// (FontDef.pm; `\font`, TeX_Fonts.pool.ltxml:82-127), whose fontinfo other
/// primitives read under `fontinfo_<cs>` (`\fontname`, `\meaning`) and whose
/// `\fontdimen`/`\hyphenchar`/`\skewchar` state is shared by every identifier
/// of the same font file and size. `scope` `None` is `\font`'s own
/// (local, or global under `\global`).
fn install_font_def(
  cs: Token,
  name: &str,
  props_opt: Option<Font>,
  at_sp: Option<i64>,
  at_str_opt: Option<String>,
  scope: Option<Scope>,
) -> Result<()> {
  let cs_str = cs.to_string();
  if let Some(ref props) = props_opt {
    assign_value(&s!("fontinfo_{cs_str}"), props.clone(), scope);
  }
  // Perl: $key = 'fontinfo_' . $name; $key .= " at " . ToString($at) if $at;
  // Shared font key: fonts with same name+size share hyphenchar/skewchar.
  // Precision matters here — expl3's intarray font-hack creates a
  // distinct `\font \foo = cmr10 at <N> sp` for each intarray, where
  // <N> is a unique integer (the intarray table index). Rounding to
  // `.1pt` (or any pt-decimal precision) collapses all these to
  // `0.0pt` and breaks intarray storage because all "different"
  // intarrays then share the same fontdimen backing. Use the raw
  // sp integer (lossless) in the key so e.g. `at 23 sp` and `at 24 sp`
  // are guaranteed distinct. Keep the pt-formatted form for `\meaning`
  // display, but separate the two concerns.
  // Compose the shared key using exact sp value (or `at_str_opt` for
  // the `scaled` branch which has no sp). Two `\font` calls with
  // different sp sizes produce different shared keys, so their
  // fontdimen/hyphenchar/skewchar state stays independent.
  let shared_key = if let Some(sp) = at_sp {
    s!("fontinfo_{name} at {sp}sp")
  } else if let Some(ref at_str) = at_str_opt {
    s!("fontinfo_{name} at {at_str}")
  } else {
    s!("fontinfo_{name}")
  };
  // Store CS → shared key mapping
  assign_value(
    &s!("font_shared_key_{cs_str}"),
    Stored::String(pin(&shared_key)),
    scope,
  );
  // Store explicit "at" value for \meaning (Perl: $$fontinfo{at} = ToString($at))
  if let Some(ref at_str) = at_str_opt {
    assign_value(
      &s!("fontinfo_at_{cs_str}"),
      Stored::String(pin(at_str)),
      scope,
    );
  }
  // Perl: only initialize hyphenchar/skewchar if this font key hasn't been seen before
  // (shared fontinfo means second \font with same name+size reuses existing values)
  let hc_key = s!("hyphenchar_{shared_key}");
  if !has_value(&hc_key) {
    // Perl's `\font` fills a new font's parameters from its metric, scaled
    // to its size (TeX_Fonts.pool.ltxml:108-117), as TeX reads them from the
    // TFM (tex.web §575): `\fontdimen2` of cmr10 is 3.33334pt (TeX 3.33333pt),
    // a text font has seven, and expl3's intarray fonts grow past them with
    // zeros. The size is the one the font is loaded at, TeX's; Perl truncates
    // an `at` size to a whole multiple of the design size (KNOWN_PERL_ERRORS
    // #303). An unrecognized name is at the nominal size (Perl DEFSIZE).
    // Guards: `a_font_has_its_tfm_parameters`, `an_unset_intarray_item_is_zero`.
    let size_pt = at_sp.map_or_else(font::defsize, |sp| sp as f64 / 65536.0);
    // A font with no standard metric, its own or its family's, has its TFM's parameters, at its size or its design
    // size, as TeX loads them (tex.web §575), where cmr10's were taken: eepic's `\thinlines` is
    // `\@wholewidth\fontdimen8\tenln` (eepic.sty:66-68), line10's 0.39998pt, where cmr10's seven parameters gave 0pt
    // and an invisible pen (math/0606318's xfig figures). A Computer Modern size with no metric (`cmr11`, whose TFM
    // only a host's mktextfm cache holds) keeps its family's.
    let tfm = (!font::has_standard_metric(name))
      .then(|| font::tfm::tfm_for(name))
      .flatten()
      .and_then(|tfm| {
        let size = at_sp.or_else(|| {
          tfm
            .design_size
            .map(|d| common::numeric_ops::kround(d * 65536.0))
        })?;
        Some(tfm.parameters_at(size))
      });
    let parameters = tfm.unwrap_or_else(|| {
      font::font_parameters_for_name(name)
        .iter()
        .map(|param| common::numeric_ops::kround(size_pt * param))
        .collect()
    });
    assign_font_parameters(&s!("fontdimen_{shared_key}"), parameters);
    let default_hyphen = lookup_int("\\defaulthyphenchar");
    assign_value(
      &hc_key,
      Stored::Number(Number::new(default_hyphen)),
      Some(Scope::Global),
    );
    let default_skew = lookup_int("\\defaultskewchar");
    assign_value(
      &s!("skewchar_{shared_key}"),
      Stored::Number(Number::new(default_skew)),
      Some(Scope::Global),
    );
  }
  // Perl: installDefinition(FontDef->new($cs, $key))
  //   FontDef.pm L42: assignValue(current_FontDef => $$self{cs}, 'local')
  // Perl's State::installDefinition with $scope undef → assign_internal
  // defaults to local-with-\global-prefix-promotion (State.pm L152).
  // Rust DefPrimitive! defaults match. TODO (SYNC_STATUS): rewrite this
  // primitive to a strict Perl-faithful translation — see Work Plan.
  let is_global = scope == Some(Scope::Global) || get_prefix("global");
  let cs_for_fontdef = cs;
  let font_id_key = pin(s!("fontinfo_{cs_str}").as_str());
  // SYNC_STATUS Cluster C: do NOT bypass the lock here. If the target CS
  // is locked (e.g. `\abstract`, `\title`), `\font\<cs>=<file>` is a
  // documented no-op — state::install_definition emits an
  // Info!("ignore", "<cs>:locked", ...) and skips. Witnesses are ~46
  // pre-2000 plain-TeX-style papers that misuse `\font\abstract=cmr8`
  // expecting a font-switch group; both Perl and Rust LaTeXML treat
  // `\font` on a locked primitive as a no-op (SHARED-FAILURE on the
  // downstream `{\abstract ...}` mode-switch). The author's source
  // violates a LaTeX convention (shadowing a class-provided macro;
  // should have used `\newfont` which does an `\@ifundefined` check).
  // User directive 2026-05-19: "\font on a locked primitive shouldn't
  // work" — do not surpass Perl here.
  DefPrimitive!(cs, None, None, font => props_opt,
    before_digest => sub {
      AssignValue!("current_FontDef", cs_for_fontdef, None);
    }
  );
  // Tag the just-installed primitive with its fontinfo lookup key — this
  // is the Rust `font_id` (Perl `LaTeXML::Core::Definition::FontDef::fontID`)
  // that lets dump_writer emit `FD\t<font_id>` (Perl `dump_primitive` path
  // L383-389) instead of the generic Primitive serialization. Without the
  // tag, the writer falls into the `PA\t<self_cs>` self-alias path which
  // dump_reader skips, leaving the CS undefined post-dump.
  if let Some(Stored::Primitive(p)) = lookup_meaning(&cs) {
    let mut p_owned: Primitive = (*p).clone();
    p_owned.font_id = Some(font_id_key);
    assign_meaning(
      &cs,
      Stored::Primitive(Rc::new(p_owned)),
      if is_global { Some(Scope::Global) } else { None },
    );
  }
  if is_global && let Some(meaning) = lookup_meaning(&cs) {
    assign_meaning(&cs, meaning, Some(Scope::Global));
  }
  Ok(())
}

/// tex.web §577 `scan_font_ident`: `<font>` = `<fontdef token>` | `\font` | `<font range><4-bit number>`, after the
/// next non-blank non-call token ([`read_non_blank_non_call`]). The identifier is read WITH expansion, a `\protected`
/// macro's too, so `\fontdimen8 \ifx#1\displaystyle \textfont\else…\fi 3` selects `\textfont` and the
/// conditional completes. Perl reads it unexpanded (TeX_Fonts.pool.ltxml FontDef), which took `\ifx` as the font and
/// orphaned its `\else`/`\fi` (arXiv 2605.21425: a `\mathpalette` underline macro, 1000 "not in a conditional",
/// Fatal). The `FontToken` parameter, etex's `FontDef` (`\fontcharwd`…), and LuaTeX's `\pdfextension
/// includechars`/`fontattr` and `\pdffeedback fontname`… (luatex85.sty:64-66, :87-88).
pub fn read_font_ident() -> Result<Token> {
  // On input exhaustion: the parity "file ended" error and the default font CS, rather than a panic.
  let token = match read_non_blank_non_call()? {
    Some(token) => token,
    None => {
      Error!(
        "expected",
        "\\font",
        "input ended while scanning use of \\font"
      );
      T_CS!("\\lx@default@font")
    },
  };
  // By meaning, as tex.web's `cur_cmd`: expl3's `\tex_font:D`, `\tex_textfont:D` are `\font`, `\textfont`. Each test
  // is `Token::defined_as`, the token itself or the control sequence its meaning names, from ONE meaning lookup: every
  // `FontToken` argument comes here (l3intarray's `\fontdimen` per entry; one lookup per test cost tabularray +1.1 %).
  let (named, is_fontdef) = token.with_meaning_name(|named, defn| {
    let is_fontdef = matches!(defn, Some(Stored::Primitive(p)) if p.font_id.is_some());
    (named, is_fontdef)
  });
  let defined_as = |cs: Token| token.spelled_as(&cs) || named.is_some_and(|t| t.spelled_as(&cs));
  let font_type = if defined_as(T_CS!("\\textfont")) {
    Some("textfont")
  } else if defined_as(T_CS!("\\scriptscriptfont")) {
    Some("scriptscriptfont")
  } else if defined_as(T_CS!("\\scriptfont")) {
    Some("scriptfont")
  } else {
    None
  };
  if let Some(font_type) = font_type {
    // Perl: $token = LookupValue($type . 'font_' . $fam->valueOf).
    // with_value avoids the Stored envelope clone; Token is Copy.
    let fam = read_number()?.value_of();
    let key = s!("{font_type}_{fam}");
    // An unset family is the null font (tex.web §232: `math_font_base` starts as `null_font`).
    Ok(with_value(&key, |v| match v {
      Some(Stored::Token(t)) => *t,
      _ => T_CS!("\\nullfont"),
    }))
  } else if defined_as(T_CS!("\\font")) {
    // Perl: $token = LookupValue('current_FontDef') || T_CS('\lx@default@font'),
    // the current font's identifier here (`current_font_identifier`).
    current_font_identifier()
  } else if defined_as(T_CS!("\\nullfont")) || is_fontdef {
    // A `<fontdef token>` (tex.web §577 `set_font`): an identifier `\font` made, or `\nullfont`, or a `\let` of one.
    Ok(token)
  } else {
    // tex.web §577: "Missing font identifier", `back_error`, and the null font (Perl takes any token).
    Error!(
      "expected",
      "font identifier",
      s!(
        "Missing font identifier: {} is not a font",
        token.stringify()
      )
    );
    unread_one(token);
    Ok(T_CS!("\\nullfont"))
  }
}

/// Whether `token` selects TeX's `null_font` (pdftex.web §1563: "invalid font identifier" for the pdfTeX font queries).
pub fn is_null_font(token: Token) -> bool { token.defined_as(&T_CS!("\\nullfont")) }

/// The TFM name and the size in sp of the font `token` selects (tex.web `font_name[f]`, `font_size[f]`): its shared
/// key's `at`, else Perl's nominal size.
pub fn font_name_and_size(token: Token) -> (String, i64) {
  let key = font_state_key("", token);
  let key = key.strip_prefix('_').unwrap_or(&key);
  let key = key.strip_prefix("fontinfo_").unwrap_or(key);
  if let Some((name, at)) = key.rsplit_once(" at ")
    && let Some(sp) = at.strip_suffix("sp").and_then(|sp| sp.parse().ok())
  {
    return (name.to_string(), sp);
  }
  (key.to_string(), (font::defsize() * 65536.0).round() as i64)
}

/// The font identifier of the current font: what `\the\font` yields and what
/// the `<font>` `\font` denotes in `\fontdimen`, `\hyphenchar`, `\fontname`
/// (tex.web §577 `scan_font_ident`, §465: `cur_font`).
///
/// Perl remembers only the last `\font`-defined identifier invoked
/// (`current_FontDef`, FontDef.pm:42, "HACK") and otherwise answers the
/// default `\lx@default@font` (TeX_Macro.pool.ltxml:272,
/// TeX_Fonts.pool.ltxml:41-43), so a font chosen through NFSS or a binding
/// was cmr10: ltxdoc's `\let\oc@ttf\the\font` (ltxdoc.cls:136, source2e) and
/// short-math-guide's `\ttfont` (short-math-guide.tex:195-198) printed their
/// typewriter text in roman OT1 (repro
/// `fonts-nfss/the_font_names_the_current_font.tex`). In LaTeX `\selectfont`
/// selects `\font@name`, `\curr@fontshape/\f@size` (latex.ltx:12576-12579),
/// so the identifier names the font in force. The remembered identifier is
/// kept while it still selects the current font; otherwise the current font
/// gets its own, named as the kernel names it (`\OT1/cmtt/m/n/10`), installed
/// once — globally, as `\define@newfont` does — to select the current
/// family, series, shape, size and encoding, and remembered as the one in
/// force. In math the font in force is the math font, not TeX's current text
/// font, so Perl's answer stands there.
pub fn current_font_identifier() -> Result<Token> {
  let last = with_value("current_FontDef", |v| match v {
    Some(Stored::Token(t)) => *t,
    _ => T_CS!("\\lx@default@font"),
  });
  if lookup_bool_sym(pin!("IN_MATH")) {
    return Ok(last);
  }
  let Some(font) = lookup_font() else {
    return Ok(last);
  };
  if font_def_selects(&last, &font) {
    return Ok(last);
  }
  // Inside a pgf picture the font in force is TeX's `\nullfont`.
  if font.get_family().is_some_and(|f| f == "nullfont") {
    return Ok(T_CS!("\\nullfont"));
  }
  let (Some(family), Some(series), Some(shape), Some(points)) = (
    font.get_family().map(|f| f.to_string()),
    font.get_series().map(|f| f.to_string()),
    font.get_shape().map(|f| f.to_string()),
    font.get_size(),
  ) else {
    return Ok(last);
  };
  let encoding = font
    .get_encoding()
    .map_or_else(|| s!("OT1"), |e| e.to_string());
  // The NFSS codes: those in force when they name this font (a `pcr` from
  // courier.sty stays `pcr`), else LaTeX's default code for it; plain TeX has
  // no NFSS state.
  let code = |cs: &str,
              value: &str,
              denotes: fn(&str) -> Option<&'static str>,
              default: fn(&str) -> Option<&'static str>| {
    match nfss_code_text(T_CS!(cs)) {
      Some(in_force) if denotes(&in_force) == Some(value) => in_force,
      _ => default(value).map_or_else(|| value.to_string(), str::to_string),
    }
  };
  let family_code = code(
    "\\f@family",
    &family,
    family_of_code,
    font::nfss_family_code,
  );
  let series_code = code(
    "\\f@series",
    &series,
    series_of_code,
    font::nfss_series_code,
  );
  let shape_code = code("\\f@shape", &shape, shape_of_code, font::nfss_shape_code);
  let size = font::format_points(points);
  let identifier = T_CS!(s!(
    "\\{encoding}/{family_code}/{series_code}/{shape_code}/{size}"
  ));
  // `\pickup@font` (latex.ltx:10582-10585): the identifier is defined when it
  // is undefined or `\relax` — the kernel's `\error@fontshape` leaves
  // `\OT1/cmr/m/n/10` `\relax` in the format (latex.ltx dump), and returning
  // it made `\let\x\the\font` a `\relax`.
  if lookup_definition(&identifier)?.is_none() || identifier.defined_as(&TOKEN_RELAX) {
    let fallback = s!("{encoding}/{family_code}/{series_code}/{shape_code}/{size}");
    define_font_identifier(
      identifier, &family, &series, &shape, points, &encoding, &fallback,
    )?;
  }
  assign_value(
    "current_FontDef",
    Stored::Token(identifier),
    Some(Scope::Local),
  );
  Ok(identifier)
}

/// The family an NFSS family code denotes (`cmss` → sansserif), as LaTeXML's font maps read it.
fn family_of_code(code: &str) -> Option<&'static str> {
  font::lookup_font_family(code).and_then(|f| f.family.as_deref())
}
/// The series an NFSS series code denotes (`bx` → bold), as LaTeXML's font maps read it.
fn series_of_code(code: &str) -> Option<&'static str> {
  font::lookup_font_series(code).and_then(|f| f.series.as_deref())
}
/// The shape an NFSS shape code denotes (`it` → italic), as LaTeXML's font maps read it.
fn shape_of_code(code: &str) -> Option<&'static str> {
  font::lookup_font_shape(code).and_then(|f| f.shape.as_deref())
}

/// Whether `\f@family`, `\f@series` and `\f@shape` each denote the current font's family, series and shape: false
/// while a `\fontfamily`/`\fontseries`/`\fontshape` is set but no `\selectfont` has applied it, when a code is unknown
/// to the font maps (`ugm`), or when there is no current font.
pub fn nfss_codes_denote_font() -> bool {
  let Some(font) = lookup_font() else {
    return false;
  };
  let denotes =
    |cs: &str, of_code: fn(&str) -> Option<&'static str>, value: Option<&Cow<'_, str>>| {
      nfss_code_text(T_CS!(cs))
        .is_some_and(|code| value.is_some_and(|v| of_code(&code) == Some(v.as_ref())))
    };
  denotes("\\f@family", family_of_code, font.get_family())
    && denotes("\\f@series", series_of_code, font.get_series())
    && denotes("\\f@shape", shape_of_code, font.get_shape())
}

/// `\define@newfont` (latex.ltx:10593-10620): `identifier` becomes the font its family, series, shape and size load
/// (their TFM file, else `fallback`), globally, with the hyphen character the family's `.fd` gives it.
fn define_font_identifier(
  identifier: Token,
  family: &str,
  series: &str,
  shape: &str,
  points: f64,
  encoding: &str,
  fallback: &str,
) -> Result<()> {
  let (name, at_str) = font::tex_font_file_name(family, series, shape, points)
    .unwrap_or_else(|| (fallback.to_string(), None));
  let typewriter = family == "typewriter";
  let props = Font {
    family: Some(Cow::Owned(family.to_string())),
    series: Some(Cow::Owned(series.to_string())),
    shape: Some(Cow::Owned(shape.to_string())),
    size: Some(points),
    encoding: Some(Cow::Owned(encoding.to_string())),
    name: Some(Cow::Owned(name.clone())),
    ..Font::default()
  };
  let at_sp = (points * 65536.0).round() as i64;
  install_font_def(
    identifier,
    &name,
    Some(props),
    Some(at_sp),
    at_str,
    Some(Scope::Global),
  )?;
  // ot1cmtt.fd:3 `\DeclareFontFamily{OT1}{cmtt}{\hyphenchar \font\m@ne}`:
  // the typewriter fonts are loaded without a hyphen character.
  if typewriter {
    assign_value(
      &s!("hyphenchar_fontinfo_{name} at {at_sp}sp"),
      Stored::Number(Number::new(-1)),
      Some(Scope::Global),
    );
  }
  Ok(())
}

/// Define `identifier`, a symbol font's, as `font` at 10pt, with its TFM's parameters (`fallback` names an unknown one).
pub(crate) fn define_math_font(identifier: Token, mut font: Font, fallback: &str) -> Result<()> {
  let points = 10.0;
  let (name, at_str) = font::tex_font_file_name(
    font.family.as_deref().unwrap_or_default(),
    font.series.as_deref().unwrap_or("medium"),
    font.shape.as_deref().unwrap_or("upright"),
    points,
  )
  .unwrap_or_else(|| (fallback.to_string(), None));
  font.size = Some(points);
  font.name = Some(Cow::Owned(name.clone()));
  let at_sp = (points * 65536.0).round() as i64;
  install_font_def(
    identifier,
    &name,
    Some(font),
    Some(at_sp),
    at_str,
    Some(Scope::Global),
  )
}

/// latex.ltx `\selectfont` (:12576-12579) `\xdef\font@name{\csname\curr@fontshape/\f@size\endcsname}` and
/// `\pickup@font` (:10582-10585): the name, made from the NFSS codes in force, is defined as the current font when
/// it is undefined or `\relax`, as `\define@newfont` does — globally — so two shapes' names are two fonts. latex.ltx's
/// `\em` under `\DeclareEmphSequence` (:14048-14069) rotates its list until `\csname\curr@fontshape/\f@size\endcsname`
/// is not the font it started from; with every name undefined, both were `\relax` and it rotated without end
/// (2309.08676, 2502.21053; `PushbackLimit`; Perl alike, KPE #477). Outside LaTeX (no `\f@encoding`) nothing is done.
/// With `define` false (a caller whose codes may not be the font's, `nfss_codes_denote_font`) the codes' name is not
/// defined and `\font@name` is the font in force, `current_font_identifier`'s name, the one `\the\font` gives.
pub fn pickup_font(define: bool) -> Result<()> {
  let code = |cs: &str| nfss_code_text(T_CS!(cs));
  let (Some(encoding), Some(family), Some(series), Some(shape), Some(size)) = (
    code("\\f@encoding"),
    code("\\f@family"),
    code("\\f@series"),
    code("\\f@shape"),
    code("\\f@size"),
  ) else {
    return Ok(());
  };
  let font_name = T_CS!(s!("\\{encoding}/{family}/{series}/{shape}/{size}"));
  let undefined = lookup_definition(&font_name)?.is_none() || font_name.defined_as(&TOKEN_RELAX);
  // Codes that may not be the font's may name no font or a stale one (`\fontdimen2\font@name`, savetrees.sty:303):
  // `\font@name` is then the font in force, as `\the\font` names it.
  let font_at_name = if define {
    font_name
  } else {
    current_font_identifier()?
  };
  def_macro(
    T_CS!("\\font@name"),
    None,
    Some(ExpansionBody::Tokens(Tokens!(font_at_name))),
    Some(ExpandableOptions {
      scope: Some(Scope::Global),
      ..ExpandableOptions::default()
    }),
  )?;
  let Some(font) = lookup_font() else {
    return Ok(());
  };
  if undefined && define {
    // At `\f@size`, as the name says: the size a `\fontsize` armed reaches the font only after `\selectfont`
    // (`\size@update`, unread by the primitive).
    let (Some(f), Some(se), Some(sh), Some(points)) = (
      font.get_family(),
      font.get_series(),
      font.get_shape(),
      size.parse::<f64>().ok().or(font.get_size()),
    ) else {
      return Ok(());
    };
    let fallback = s!("{encoding}/{family}/{series}/{shape}/{size}");
    define_font_identifier(font_name, f, se, sh, points, &encoding, &fallback)?;
  }
  // `\font@name` is then the font in force (`\the\font`), as `current_font_identifier` remembers it.
  if !lookup_bool_sym(pin!("IN_MATH")) && define && font_def_selects(&font_name, &font) {
    assign_value(
      "current_FontDef",
      Stored::Token(font_name),
      Some(Scope::Local),
    );
  }
  Ok(())
}

/// Whether the font identifier `cs` selects `font`: every family, series,
/// shape, encoding and size its fontinfo sets is the font's. One without
/// fontinfo (an unrecognized `\font` file name) changed no property, so it
/// still names the font in force, as in TeX.
fn font_def_selects(cs: &Token, font: &Font) -> bool {
  with_value(&s!("fontinfo_{cs}"), |v| match v {
    Some(Stored::Font(info)) => {
      let same = |info: Option<&Cow<'_, str>>, font: Option<&Cow<'_, str>>| {
        info.is_none_or(|i| font.is_some_and(|f| f == i))
      };
      same(info.get_family(), font.get_family())
        && same(info.get_series(), font.get_series())
        && same(info.get_shape(), font.get_shape())
        && same(info.get_encoding(), font.get_encoding())
        && info
          .get_size()
          .is_none_or(|i| font.get_size().is_some_and(|f| (f - i).abs() < 0.005))
    },
    _ => true,
  })
}
