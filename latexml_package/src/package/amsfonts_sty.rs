use crate::prelude::*;
LoadDefinitions!({
  // amsfonts.sty:59-60: the AMS symbol fonts, whose `\symAMSa`/`\symAMSb` math
  // groups classes read (imsproc.cls:1655 `\hexnumber@\symAMSb`; class census
  // 2026-09-24). `\DeclareSymbolFont` defines them (sect08.rs). Not in a plain
  // document before the format: AMSTeX (`\input amstex` → AmSTeX.pool) requires
  // this binding there, where `\DeclareSymbolFont` would autoload LaTeX.pool
  // mid-load and the latex dump would clobber amsmath's `\cases` (Perl never
  // loads LaTeX there). Witness 1409.5819 (`\cases … \endcases`, run 329). A
  // LaTeX document preloading amsfonts gets the format here, as before.
  if !plain_tex_document() || lookup_bool("LaTeX.pool_loaded") {
    RawTeX!(r"\DeclareSymbolFont{AMSa}{U}{msa}{m}{n}\DeclareSymbolFont{AMSb}{U}{msb}{m}{n}");
    // amsfonts.sty:36-41 (as amsmath.sty:110: the large symbols follow the size of the formula)
    RawTeX!(
      r"\ifcsname OMX/cmex/m/n\endcsname\DeclareFontShape{OMX}{cmex}{m}{n}{<-7.5>cmex7<7.5-8.5>cmex8<8.5-9.5>cmex9<9.5->cmex10}{}\fi"
    );
    // amsfonts.sty:117-138: `\newsymbol\cs <font><class><hex><hex>`, the AMSTeX 1.x way of
    // declaring a symbol of msam (font 1) or msbm (font 2), obsolete in favour of
    // `\DeclareMathSymbol` and warned as such (run 340: ~300 papers; witnesses 1302.6049,
    // 2112.15557). amsfonts makes it `\global\mathchardef\cs"<class><\hexnumber@\symAMSx><hex>`;
    // the symbol here is the `\DeclareMathSymbol` of the same class, font and slot, which looks
    // the glyph up in the AMS font maps. Perl's binding lacks it (KNOWN_PERL_ERRORS #632). A
    // plain TeX document's `\input amssym.def` defines its own (amssym.def:40-43). A `\global\mathchardef`, it is
    // legal in the body, where `\DeclareMathSymbol` is `\@onlypreamble`: the private alias keeps the declaration
    // (math0008232, 2407.16937: "Can be used only in preamble", then `\rtimes` undefined).
    RawTeX!(
      r##"\@ifundefined{@obsolete}{\def\@obsolete#1#2#3{\PackageWarning{#1}{%
    Obsolete command \protect#2; \protect#3 should be used instead}}}{}
\let\lx@ams@declaremathsymbol\DeclareMathSymbol
\gdef\newsymbol#1#2#3#4#5{%
  \@obsolete{amsfonts}\newsymbol\DeclareMathSymbol
  \@ifdefinable#1{%
     \ifcase #2 \PackageError{amsfonts}{\Invalid@@\newsymbol}\@ehd
     \or \global\lx@ams@declaremathsymbol#1{#3}{AMSa}{"#4#5}%
     \or \global\lx@ams@declaremathsymbol#1{#3}{AMSb}{"#4#5}%
     \else \PackageError{amsfonts}{\Invalid@@\newsymbol}\@ehd
     \fi}}"##
    );
  }
  // amsfonts.sty:78-87 (unless stix is loaded) redefines `\widehat#1`, `\widetilde#1` as macros reading their accentee
  // as an undelimited argument: `\widehat\cba_{\rm CF}` with `\newcommand{\cba}{C_{\mathrm{BA}}}` is the hat over all
  // of `C_{BA}` (2609.01909), as amsmath's accents; a command reading a mandatory argument (`\widehat\mathbf{x}`, an
  // amsmath accent: `\widehat\hat z`, which amsfonts does not nest) is read with its own arguments, with a Warning
  // (OXIDIZED_DESIGN_DIVERGENCES #721; `define_amsfonts_macro_accent`).
  if !package_loaded("stix") {
    // (the kernel's accents, measured over a wide base as msbm's)
    if amsmath_sty::is_unwrapped_accent("widehat")? {
      DefMath!("\\widehat Digested", "\u{005E}", operator_role => "OVERACCENT", mathcode => 0x0362,
        sizer => font::accent::amsfonts_wide_sizer(0x5B));
    }
    if amsmath_sty::is_unwrapped_accent("widetilde")? {
      DefMath!("\\widetilde Digested", "\u{007E}", operator_role => "OVERACCENT", mathcode => 0x0365,
        sizer => font::accent::amsfonts_wide_sizer(0x5D));
    }
    amsmath_sty::define_amsfonts_macro_accent("widehat")?;
    amsmath_sty::define_amsfonts_macro_accent("widetilde")?;
  }
  // amsfonts.sty:111-116: the obsolete alphabet names, and its internal `\dabar@`; fdsymbol.sty has none of them.
  // All three robust, and a name in use once reads nothing at a group's end where alphabets are switches.
  DefParameterType!(ObsoleteAlphabet, sub[_inner, name] { read_obsolete_alphabet_argument(name)? },
  reversion => sub[arg, _inner, _extra] {
    let mut braced = vec![T_BEGIN!()];
    braced.extend(arg);
    braced.push(T_END!());
    Ok(Tokens::new(braced))
  });
  DefMacro!("\\Bbb ObsoleteAlphabet:Bbb", "\\mathbb{#1}", robust => true);
  // amsfonts.sty:115-116 `\DeclareRobustCommand{\bold}[1]{{\@subst@obsolete{amsfonts}\bold\mathbf{#1}}}`: bold, not
  // blackboard (Perl amsfonts.sty.ltxml:23 maps it to `\mathbb`, KNOWN_PERL_ERRORS #639), and the paper's
  // `\renewcommand{\mathbb}{\bold}` looped through it (1611.03179). Guard `perfect_kernel_batch66d::amsfonts_bold_is_mathbf`.
  DefMacro!("\\bold ObsoleteAlphabet:bold", "\\mathbf{#1}", robust => true);
  DefMacro!("\\frak ObsoleteAlphabet:frak", "\\mathfrak{#1}", robust => true);
  // Real amsfonts.sty: \DeclareMathSymbol{\dabar@}{\mathord}{AMSa}{"39} — the
  // dash piece the real package composes into \dashrightarrow. Perl's binding
  // omits it (KNOWN_PERL_ERRORS "missing \dabar@"): author copies of the
  // classic \xdashrightarrow snippet measure an \sbox{$\dabar@$} and
  // \@whiledim-loop until the bar chain is wide enough — with the macro
  // undefined that box is 0 wide, and Rust's real (tfm-based) label widths
  // make the loop condition unsatisfiable → Fatal:Timeout:TokenLimit (31
  // papers in the 2026-07 arXiv run; witness 1705.09248). Perl escapes only
  // because ALL its box widths are 0. Defining the glyph terminates the loop
  // exactly as real TeX does (pdflatex ground truth: compiles).
  DefMath!("\\dabar@", "\u{254C}"); // ╌ (dash piece of the dashed arrows)
  define_symbols()?;
});

/// The argument of `\Bbb`, `\bold` or `\frak` (`name`). amsfonts' `\@subst@obsolete` makes the name its alphabet
/// (`\gdef\Bbb{\mathbb}`) at the first use, and where `\math@bgroup` is empty (latex209.def:269-270, oldlfont.sty) an
/// alphabet is a switch: `{\Bbb}` then reads nothing. Witnesses math0010021, 0706.1901, math9802004.
fn read_obsolete_alphabet_argument(name: &[Tokens]) -> Result<ArgWrap> {
  let (begin, empty) = (T_CS!("\\math@bgroup"), T_CS!("\\@empty"));
  if lookup_meaning(&empty).is_some() && x_equals(&begin, &empty) {
    let used = s!(
      "obsolete_alphabet_used:{}",
      name.first().map(ToString::to_string).unwrap_or_default()
    );
    if !amsmath_sty::next_ends_the_formula()? {
      assign_value(&used, true, Some(Scope::Global));
    } else if lookup_bool(&used) {
      return Ok(ArgWrap::Tokens(Tokens!()));
    }
  }
  Ok(ArgWrap::Tokens(read_required_arg(
    ExpansionLevel::Off,
    "{}",
  )?))
}

/// amsfonts.sty's math alphabets and symbols, which fdsymbol.sty declares too (fdsymbol_sty.rs).
pub fn define_symbols() -> Result<()> {
  //
  // See amsfndoc
  //
  DefConstructor!("\\mathbb{}", "#1", bounded => true, require_math => true, scope => Some(Scope::Global),
  font => { family => "blackboard", series => "medium", shape => "upright" });
  // Also defined in eufrak
  DefConstructor!("\\mathfrak{}", "#1", bounded => true, require_math => true, scope => Some(Scope::Global),
  font => { family => "fraktur", series => "medium", shape => "upright" });

  // Not necessarily math
  DefPrimitive!("\\checkmark", "\u{2713}"); // CHECK MARK
  DefPrimitive!("\\circledR", "\u{00AE}"); // REGISTERED SIGN
  DefPrimitive!("\\maltese", "\u{2720}"); // MALTESE CROSs
  DefPrimitive!("\\yen", "\u{00A5}"); // YEN SIGN

  // Math

  // These are delimiters, but open or close??
  DefMath!("\\ulcorner", "\u{231C}"); // TOP LEFT CORNER
  DefMath!("\\urcorner", "\u{231D}"); // TOP RIGHT CORNER
  DefMath!("\\llcorner", "\u{231E}"); // BOTTOM LEFT CORNER
  DefMath!("\\lrcorner", "\u{231F}"); // BOTTOM RIGHT CORNER

  DefMath!("\\dashrightarrow", "\u{21E2}", role => "ARROW"); // RIGHTWARDS DASHED ARROW
  DefMath!("\\dashleftarrow",  "\u{21E0}", role => "ARROW"); // LEFTWARDS DASHED ARROW
  DefMath!("\\dasharrow",      "\u{21E2}", role => "ARROW"); // RIGHTWARDS DASHED ARROW

  DefMath!("\\square", "\u{25A1}"); // WHITE SQUARE
  DefMath!("\\lozenge", "\u{25CA}"); // WHITE LOZENGE (Perl #2845, was 25C6 diamond)

  DefMath!("\\vartriangleright", "\u{22B3}"); // CONTAINS AS NORMAL SUBGROUP (\rhd)
  DefMath!("\\vartriangleleft", "\u{22B2}"); // NORMAL SUBGROUP OF (\lhd)

  DefMath!("\\trianglerighteq", "\u{22B5}"); // CONTAINS AS NORMAL SUBGROUP OR EQUAL TO (\unrhd)
  DefMath!("\\trianglelefteq", "\u{22B4}"); // NORMAL SUBGROUP OF OR EQUAL TO (\unlhd)
  DefMath!("\\rightsquigarrow", "\u{219D}", role => "ARROW"); // RIGHTWARDS WAVE ARROW

  // amsfonts redefines various symbols already in TeX & LaTeX
  // \widehat, \widetilde, \rightleftharpoons,\angle
  // \hbar, \sqsubset, \sqsupset, \mho

  // amsfonts also redefines these, unless latexsym is loaded.
  // However, all these are already defined in TeX (from plain?)
  // \Box, \Diamond, \leadsto, \lhd, \unlhd, \rhd, \unrhd
  Ok(())
}
