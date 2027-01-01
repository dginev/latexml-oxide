use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // mathtools.sty:1897-1907 `\xmathstrut{<depth>}` / `\xmathstrut[<dp>]{<ht>}`:
  // `\vphantom{\mathpalette\xmathstrut@do{#2}}` — a math strut whose box is
  // scaled by the arguments; here the strut's semantic content is the
  // `\vphantom` of the height factor (the `\@dblarg` default makes the
  // optional the same argument). numerica.tex:3431 in `\eval{\[ \frac … \]}`.
  // Guard: `perfect_kernel_batch54::xmathstrut_is_a_vphantom`.
  DefMacro!("\\xmathstrut[]{}", "\\vphantom{#2}");

  // Perl: mathtools.sty.ltxml
  // Options: fixamsmath, donotfixamsmathbugs — ignored
  for option in ["fixamsmath", "donotfixamsmathbugs"].iter() {
    DeclareOption!(*option, None);
  }
  // mathtools.sty:97-106, :120: `disallowspaces` is the default (amsmath_sty.rs `read_mh_optional`).
  assign_value(amsmath_sty::MH_NOSPACE, true, Some(Scope::Global));
  DeclareOption!("allowspaces", { assign_value(amsmath_sty::MH_NOSPACE, false, Some(Scope::Global)); });
  DeclareOption!("disallowspaces", { assign_value(amsmath_sty::MH_NOSPACE, true, Some(Scope::Global)); });
  // Pass all other options to amsmath
  DeclareOption!(None, {
    Digest!("\\PassOptionsToPackage{\\CurrentOption}{amsmath}")?;
  });
  ProcessOptions!();

  RequirePackage!("keyval");
  RequirePackage!("calc");
  // mathtools.sty:37 `\RequirePackage{mhsetup}`: its `\MHInternalSyntaxOn`/`Off`, which papers call to write
  // mathtools-style internals themselves (Perl's binding leaves it a TODO, KNOWN_PERL_ERRORS #693; witnesses 1202.0045,
  // 1611.02845, 1903.08038). The mhsetup binding raw-loads the file and restores the `:`/`_` catcodes after it.
  RequirePackage!("mhsetup");
  // Perl L43: RequirePackage('amsmath', withoptions => 1)
  require_package_with_options("amsmath")?;
  // Perl L44-45: AtBeginDocument(sub { RequirePackage('graphicx'); }).
  // Perl's binding-level `RequirePackage` *function* is NOT preamble-guarded —
  // only the TeX-level `\RequirePackage` control sequence is (via onlyPreamble,
  // latex_constructs `before_digest`). Since #2846 runs `@at@begin@document` with
  // inPreamble=0, queuing the guarded `\RequirePackage` CS would wrongly raise
  // "\RequirePackage can only appear in the preamble" at \begin{document}. Match
  // Perl's unguarded sub: queue an internal primitive that calls the unguarded
  // `require_package` directly. (Idempotent — a no-op if the user already loaded
  // graphicx explicitly, letting that driver-options load win, as in Perl.)
  DefPrimitive!("\\lx@mathtools@require@graphicx", {
    RequirePackage!("graphicx");
  });
  at_begin_document(TokenizeInternal!(r"\lx@mathtools@require@graphicx"))?;

  //======================================================================
  // 3 — Macros
  //======================================================================

  // mt keyset for `\mathtoolsset`. Perl `mathtools.sty.ltxml` doesn't
  // call DefKeyVal for any of these — `\mathtoolsset` stashes whatever
  // pairs you hand it as `\@mt@mathtoolsset@<key>` macros and looks
  // them up via `\@mt@getmtoption`. With `21e730e71e`'s Info→Warn
  // promotion, mathtools-using papers emit a Warn per call. Rust-only
  // divergence: register the documented mathtools.dtx options.
  for key in [
    "showonlyrefs", "showmanualtags",
    "mathic", "centercolon", "prescript-arg-format",
    "prescript-sub-format", "prescript-sup-format",
    "smallmatrix-align", "smallmatrix-inner-space",
    "multlined-pos", "multlined-width",
    "shortvdotsadjustabove", "shortvdotsadjustbelow",
    "firstline-afterskip", "lastline-preskip",
    "centered-mhchem-above-below",
    "original-intertext", "original-shortintertext",
  ] {
    DefKeyVal!("mt", key, "");
  }

  // \mathtoolsset — stores keyval pairs as macros \@mt@mathtoolsset@<key>
  // Perl: DefPrimitive('\mathtoolsset RequiredKeyVals', sub { ... getPairs ... DefMacro })
  DefPrimitive!("\\mathtoolsset RequiredKeyVals:mt", sub[(kv)] {
    for (key, val) in kv.get_pairs() {
      // `untex_string()` on the `Tokens` variant: this value is re-tokenized as
      // TeX, so a flattened control word would weld onto the letter after it
      // (`\\v S` -> `\\vS`). The other `ArgWrap` variants are scalar renderings.
      let val_tex = match val {
        _ if val.is_empty() => TeXString::from("\\@mt@true"),
        ArgWrap::Tokens(t) => t.clone().untex_string(),
        _ => TeXString::assembled(val.to_string()),
      };
      let cs_name = s!("\\@mt@mathtoolsset@{}", key);
      def_macro(T_CS!(&cs_name), None, Tokenize!(val_tex), None)?;
    }
  });

  // mathtools.sty:88 names its keyval family; classes set mathtools keys
  // through it (nwejmart.cls:2283 `\setkeys{\MT_options_name:}{original-intertext=false,
  // original-shortintertext=false}`; TeX Live class census 2026-09-24). The two
  // keys (:1458, :1533) choose mathtools' or amsmath's `\intertext`/
  // `\shortintertext`; ours are native, so both values keep them.
  RawTeX!(r"\expandafter\def\csname MT_options_name:\endcsname{mathtools}
\define@key{mathtools}{original-intertext}[true]{}
\define@key{mathtools}{original-shortintertext}[true]{}");

  // mathtools.sty's internals that documents and packages call themselves after `\MHInternalSyntaxOn` (the mhsetup
  // syntax, :36), as mathtools.sty defines them. The `show_only_refs`/`show_manual_tags` booleans (:252-253) and the
  // `\MT_showonlyrefs_true:`/`false:` switches (:261-291), which witharrows.sty:1119-1124, :1266-1267 tests and calls
  // when mathtools is loaded (an undefined boolean left its `\MH_else:`/`\MH_fi:` outside a conditional, 2 Errors per
  // `{DispWithArrows}`: 2012.15617, 2206.15309, 2309.00504, 2507.07065); the binding does not suppress unreferenced tags,
  // so a switch sets the boolean only. The paired-delimiter wrappers (:829-841 `\MT_delim_default_inner_wrappers:n`)
  // a document's own delimiter machinery builds on (xfunctions.sty `\DeclareNameWithDelimiters`: 1704.08847, 1609.02993,
  // 2310.09182). The matrix begin and end code (:1039-1043; mymatrix.sty's `{bsmallmatrix}`: 1905.08664, 2307.06921).
  // The short-intertext separations (:1483-1484; 2109.05369's own `\shortintertext`). The cases end code (:1009-1013
  // `\MH_end_cases:`, which a copied `\newcases` body ends with, `{\MH_end_cases:\right#6}`, :1018): the end of the
  // binding's `\lx@ams@cases` that `\MT_start_cases:nnnn` opens; the `\right` closing its `\left` is the cases' own
  // fence there: a null `\right.` goes, the delimiter of an environment `\MT_start_cases:nnnn` read as its right fence
  // goes with it (`\lx@mt@cases@fenced@`), and any other stays, unfenced, after the cases.
  // They are written in mhsetup's syntax, which the raw mhsetup.sty defines: with no TeX tree to load it
  // from (no `\MHInternalSyntaxOn`), the block was read with document catcodes, an Error per name.
  if IsDefined!(&T_CS!("\\MHInternalSyntaxOn")) {
    RawTeX!(r"\MHInternalSyntaxOn
\MH_new_boolean:n {show_only_refs}
\MH_new_boolean:n {show_manual_tags}
\def\MT_showonlyrefs_true:{\MH_set_boolean_T:n {show_only_refs}}
\def\MT_showonlyrefs_false:{\MH_set_boolean_F:n {show_only_refs}}
\newcommand\MT_delim_default_inner_wrappers:n [1]{
   \@namedef{MT_delim_\MH_cs_to_str:N #1 _star_wrapper:nnn}##1##2##3{
      \mathopen{}\mathclose\bgroup ##1 ##2 \aftergroup\egroup ##3
    }
    \@namedef{MT_delim_\MH_cs_to_str:N #1 _nostarscaled_wrapper:nnn}##1##2##3{
      \mathopen{##1}##2\mathclose{##3}
    }
    \@namedef{MT_delim_\MH_cs_to_str:N #1 _nostarnonscaled_wrapper:nnn}##1##2##3{
      \ifx.##1\else\mathopen##1\fi##2\ifx.##3\else\mathclose##3\fi
    }
  }
\def\MT_matrix_begin:N #1{%
  \hskip -\arraycolsep
  \MH_let:NwN \@ifnextchar \MH_nospace_ifnextchar:Nnn
  \array{*\c@MaxMatrixCols #1}}
\def\MT_matrix_end:{\endarray \hskip -\arraycolsep}
\def\MH_end_cases:{\lx@end@ams@cases\lx@mt@cases@right}
\def\lx@mt@cases@right{\@ifnextchar\right\lx@mt@cases@right@{}}
\def\lx@mt@cases@glyph@\right#1{\ifx.#1\else#1\fi}
\def\lx@mt@cases@fenced@\right#1{}
\let\lx@mt@cases@right@\lx@mt@cases@glyph@
\newdimen\l_MT_above_shortintertext_sep
\newdimen\l_MT_below_shortintertext_sep
\MHInternalSyntaxOff");
  }
  // mathtools.sty:995-1008 `\MT_start_cases:nnnn{sep}{lpreamble}{rpreamble}{delim}`, the begin code `\newcases` gives
  // a cases environment, which documents call to redefine one (`\renewcommand{\dcases}{\MT_start_cases:nnnn{\quad}
  // {$\m@th\displaystyle##$\hfil}{$\m@th\displaystyle##$\hfil}{\lbrace}}`: 1906.10268, 2011.05472, 2310.19169,
  // 2409.19509, 1601.02188): the binding's `\lx@ams@cases` opened as `\newcases` opens it ([`mathtools_newcases`]),
  // for the environment it begins (`\@currenvir`), its end the environment's own. An end that is `\newcases`'s own,
  // `\MH_end_cases:\right<d>` (:1018; a copied `{rcases}` ends `\right\}`, a bracket one `\right]`), closes the
  // `\left` with `<d>`: that is the cases' right fence (review 68x r2 mt1: an unfenced CLOSE glyph and an unparsed
  // formula before).
  DefMacro!(T_CS!("\\MT_start_cases:nnnn"), "{}{}{}{}", sub[(_sep, lpre, rpre, ldelim)] {
    use latexml_core::definition::ExpansionBody;
    let (lpre, rpre, ldelim) = (Tokens::from(lpre), Tokens::from(rpre), Tokens::from(ldelim));
    let name = Expand!(Tokens!(T_CS!("\\@currenvir"))).to_string();
    let name = name.trim();
    let rdelim = match lookup_meaning(&T_CS!(&format!("\\end{name}"))) {
      Some(Stored::Expandable(defn)) => match defn.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => {
          let mut end = body.unlist_ref().iter().filter(|t| t.get_catcode() != Catcode::SPACE);
          match (end.next(), end.next(), end.next()) {
            (Some(e), Some(r), Some(d))
              if *e == T_CS!("\\MH_end_cases:") && *r == T_CS!("\\right") && *d != T_OTHER!(".") =>
            {
              Some(*d)
            },
            _ => None,
          }
        },
        _ => None,
      },
      _ => None,
    };
    let mut toks = vec![
      T_CS!("\\let"),
      T_CS!("\\lx@mt@cases@right@"),
      T_CS!(if rdelim.is_some() { "\\lx@mt@cases@fenced@" } else { "\\lx@mt@cases@glyph@" }),
      T_CS!("\\lx@ams@cases"),
      T_BEGIN!(),
    ];
    toks.extend(cases_keys(name, &lpre, &rpre, ldelim, Tokens::new(vec![rdelim.unwrap_or(T_OTHER!("."))])));
    toks.push(T_END!());
    Ok(Tokens::new(toks))
  });

  // Lookup function for mathtoolsset
  DefMacro!("\\@mt@getmtoption{}",
    "\\ifcsname @mt@mathtoolsset@#1\\endcsname\
     \\expandafter\\let\\expandafter\\@mt@currentvalue\\csname @mt@mathtoolsset@#1\\endcsname\\else\
     \\let\\@mt@currentvalue\\relax\\fi\
     \\@mt@currentvalue");

  //======================================================================
  // 3.1
  //======================================================================

  // Perl mathtools.sty.ltxml has `enterHorizontal=>1`. The previous
  // comment claimed enter_horizontal "not supported in template form"
  // but that's no longer the case — DefConstructor! macro accepts the
  // flag with bare-template body (see cycle 91 xcolor \fcolorbox,
  // cycle 88 acmart affiliation fields, etc.). Match Perl on the flag.
  DefConstructor!("\\mathmbox HBoxMathContents", "#1", enter_horizontal => true);

  // \mathllap — zero-width math overlap (left): xoffset = -width. The width is a Dimension, as Perl
  // mathtools.sty.ltxml:80-94 `setWidth(Dimension(0))`: a String "0pt" is no width to the sizer (an xymatrix column,
  // 1908.00042).
  DefConstructor!("\\mathllap[]{}",
    "<ltx:XMArg width='0pt' ?#xoffset(xoffset='#xoffset')>#2</ltx:XMArg>",
    after_digest => sub[whatsit] {
      if let Ok(Some(RegisterValue::Dimension(w))) = whatsit.get_width(None) {
        let neg = w.negate();
        whatsit.set_property("xoffset", Stored::String(pin(neg.to_attribute())));
      }
      whatsit.set_width(Dimension(0));
    });
  // \mathrlap — zero-width math overlap (right): no xoffset needed
  DefConstructor!("\\mathrlap[]{}",
    "<ltx:XMArg width='0pt' ?#xoffset(xoffset='#xoffset')>#2</ltx:XMArg>",
    after_digest => sub[whatsit] {
      whatsit.set_width(Dimension(0));
    });
  // \mathclap — zero-width math overlap (center): xoffset = -0.5 * width
  DefConstructor!("\\mathclap[]{}",
    "<ltx:XMArg width='0pt' ?#xoffset(xoffset='#xoffset')>#2</ltx:XMArg>",
    after_digest => sub[whatsit] {
      if let Ok(Some(RegisterValue::Dimension(w))) = whatsit.get_width(None) {
        let half_neg = w.multiply(Float::new_f64(-0.5));
        whatsit.set_property("xoffset", Stored::String(pin(half_neg.to_attribute())));
      }
      whatsit.set_width(Dimension(0));
    });

  // latex.ltx:16409 `\DeclareRobustCommand\clap[1]{\hb@xt@\z@{\hss#1\hss}}`, which mathtools.sty:1539
  // `\providecommand*\clap[1]{\hb@xt@\z@{\hss#1\hss}}` keeps (and gives an older kernel, as here): a box of its own,
  // as plain_base.rs's `\rlap`/`\llap`, so a `$…$` in it is a formula there, also when `\clap` is used in math. Perl's mathtools.sty.ltxml:98 `DefConstructor('\clap {}', "#1")`
  // digested the argument in the current mode, where its `$` ended the enclosing formula (KNOWN_PERL_ERRORS #909):
  // 2305.03559's `\fillwidthof` = `\mathchoice{…\clap{$\m@th{\displaystyle #3}$}…}` in an `align*` cell, which 68z's
  // §785 cell-head stop (KPE #880) now expands inside the cell's math, as TeX does. Guard
  // `perfect_kernel_batch69c::clap_is_a_box_in_math`.
  if lookup_definition(&T_CS!("\\clap"))?.is_none() {
    DefMacro!("\\clap{}", r"\hbox to 0pt{\hss#1\hss}");
  }
  // mathtools.sty:1576 reads the width with `\setlength\@tempdima{#1}`, i.e. as
  // a <dimen>: `\widthof{$…$}` (calc) is MEASURED, never typeset. Reading it
  // as content digested the inner `$…$` inline in the ambient math, ending
  // math from inside the width's brace group (optidef.sty:106-144
  // `\bodySubjectTo` = `\mathmakebox[\widthof{$\underset…$}]…` in `align*`:
  // 58 mode errors; Perl mathtools.sty.ltxml:99 shares the `[]` reader).
  // Guard: `perfect_kernel_batch54::mathmakebox_width_is_measured_not_typeset`.
  // Its math is set in an `\hbox{$…$}` (mathtools.sty:1562-1577), which an author's `$` ends (0901.0618).
  DefConstructor!("\\mathmakebox[Dimension][] HBoxMathContents", "#3");
  // Ignoring cramped, for now
  DefConstructor!("\\cramped[]{}", "#2");

  // Same as \mathllap, etc (but also cramped!)
  Let!("\\crampedllap", "\\mathllap");
  Let!("\\crampedrlap", "\\mathrlap");
  Let!("\\crampedclap", "\\mathclap");

  // \smashoperator — destructures argument to recognize operators and scripts.
  // Perl: \smashoperator[align]{op_sub_sup} → destructure → \lx@@smashoperator{align}{op}{sub}{sup}
  // \smashoperator — passes operator+scripts through directly.
  // Perl L112-177: full decomposition with SUMOP structure and width zeroing.
  // Our math parser can't handle the SUMOP structure yet, so we use the simple
  // passthrough. The visual width "smashing" is cosmetic.
  DefMacro!("\\smashoperator[]{}", "#2");

  // \adjustlimits — Perl mathtools.sty.ltxml L180-199: a DefConstructor
  // building two `<ltx:XMApp>` SUBSCRIPTOP nodes directly. We MUST use the
  // constructor form (not a `#1_{#3}#4_{#6}` DefMacro): the DefMacro
  // re-emits `_` tokens, so when `\adjustlimits` is MISUSED with a single
  // operator (e.g. `\adjustlimits\sup_{x\in R} |\mbox{F}_{…}` — the macro
  // greedily grabs `| \mbox {F}` as the second op/sub) the trailing `_{…}`
  // collides with the re-emitted subscript → a digestion-time
  // `Error:unexpected:double-subscript`, where Perl (building the script
  // structure directly) only warns at the parser. Witness 2010.00165
  // (`\adjustlimits\sup_…`: Perl 0 err, Rust 3). The cosmetic
  // `depth='#limdepth'`/`height='#subheight'` alignment from Perl's
  // afterDigest is omitted (both math backends ignore it — WISDOM #44).
  DefConstructor!("\\adjustlimits {} DefToken InScriptStyle {} DefToken InScriptStyle",
    "<ltx:XMApp><ltx:XMTok role='SUBSCRIPTOP' scriptpos='mid'/><ltx:XMArg>#1</ltx:XMArg><ltx:XMArg>#3</ltx:XMArg></ltx:XMApp><ltx:XMApp><ltx:XMTok role='SUBSCRIPTOP' scriptpos='mid'/><ltx:XMArg>#4</ltx:XMArg><ltx:XMArg>#6</ltx:XMArg></ltx:XMApp>");

  DefConstructor!("\\SwapAboveDisplaySkip", "");

  //======================================================================
  // 3.2 — Tag forms
  //======================================================================

  // \newtagform{name}[style]{open}{close} — Perl: DefPrimitive calling defMTTagForm
  // Creates \fnum@equation@MT@{name}, \ref@equation@MT@{name}, \@MTStag@{name}
  DefPrimitive!("\\newtagform{} [] {}{}", sub[(name_arg, style_opt, open_arg, close_arg)] {
    use latexml_core::common::def_parser::parse_parameters;

    let name = name_arg.to_string();
    // Perl L231-234: skip redefinition with Error('ignore', ...).
    let mtstag_cs = T_CS!(&s!("\\@MTStag@{}", name));
    if !is_definable(&mtstag_cs) {
      Error!("ignore", mtstag_cs, &s!("Ignoring redefinition (\\newtagform) of '{}'", name));
    } else {
    // Perl: $open->unlist, $close->unlist, $style->unlist — preserve CS tokens
    let open_toks: Vec<Token> = open_arg.unlist();
    let close_toks: Vec<Token> = close_arg.unlist();
    let style_toks: Vec<Token> = if let Some(s) = style_opt {
      s.unlist()
    } else { Vec::new() };

    // Define \fnum@equation@MT@{name} = {open [style] {\theequation} close}
    let mut fnum_body = vec![T_BEGIN!()];
    fnum_body.extend(open_toks.iter().cloned());
    fnum_body.extend(style_toks.iter().cloned());
    fnum_body.push(T_BEGIN!());
    fnum_body.push(T_CS!("\\theequation"));
    fnum_body.push(T_END!());
    fnum_body.extend(close_toks.iter().cloned());
    fnum_body.push(T_END!());
    let fnum_cs_name = s!("\\fnum@equation@MT@{}", name);
    def_macro(T_CS!(&fnum_cs_name), None, Tokens::new(fnum_body),
      Some(ExpandableOptions { scope: Some(Scope::Global), ..Default::default() }))?;

    // Define \ref@equation@MT@{name} Semiverbatim = {open [style] {\ref{#1}} close}
    let mut ref_body = vec![T_BEGIN!()];
    ref_body.extend(open_toks.iter().cloned());
    ref_body.extend(style_toks.iter().cloned());
    ref_body.push(T_BEGIN!());
    ref_body.push(T_CS!("\\ref"));
    ref_body.push(T_BEGIN!());
    ref_body.push(T_PARAM!());
    ref_body.push(T_OTHER!("1"));
    ref_body.push(T_END!());
    ref_body.push(T_END!());
    ref_body.extend(close_toks.iter().cloned());
    ref_body.push(T_END!());
    let ref_cs_name = s!("\\ref@equation@MT@{}", name);
    let ref_params = parse_parameters("Semiverbatim", &T_CS!(&ref_cs_name), true)?;
    def_macro(T_CS!(&ref_cs_name), ref_params, Tokens::new(ref_body),
      Some(ExpandableOptions { scope: Some(Scope::Global), ..Default::default() }))?;

    // Define \@MTStag@{name} as a primitive that redefines \fnum@equation and \eqref
    let fnum_cs_clone = fnum_cs_name;
    let ref_cs_clone = ref_cs_name;
    def_primitive(
      T_CS!(&s!("\\@MTStag@{}", name)),
      None,
      Some(PrimitiveBody::Closure(Rc::new(move |_args| {
        def_macro(T_CS!("\\fnum@equation"), None, Tokens!(T_CS!(&fnum_cs_clone)),
          Some(ExpandableOptions { scope: Some(Scope::Global), ..Default::default() }))?;
        let eqref_params = parse_parameters("Semiverbatim", &T_CS!("\\eqref"), true)?;
        def_macro(T_CS!("\\eqref"), eqref_params,
          Tokens::new(vec![T_CS!(&ref_cs_clone), T_BEGIN!(), T_PARAM!(), T_OTHER!("1"), T_END!()]),
          Some(ExpandableOptions { scope: Some(Scope::Global), ..Default::default() }))?;
        Ok(Vec::new())
      }))),
      PrimitiveOptions::default(),
    )?;
    }
  });

  // \renewtagform — same logic as \newtagform (Perl skips isDefinable check)
  DefPrimitive!("\\renewtagform{} [] {}{}", sub[(name_arg, style_opt, open_arg, close_arg)] {
    use latexml_core::common::def_parser::parse_parameters;
    let name = name_arg.to_string();
    let open_toks: Vec<Token> = open_arg.unlist();
    let close_toks: Vec<Token> = close_arg.unlist();
    let style_toks: Vec<Token> = if let Some(s) = style_opt {
      s.unlist()
    } else { Vec::new() };
    // Same body as \newtagform:
    let mut fnum_body = vec![T_BEGIN!()];
    fnum_body.extend(open_toks.iter().cloned());
    fnum_body.extend(style_toks.iter().cloned());
    fnum_body.push(T_BEGIN!());
    fnum_body.push(T_CS!("\\theequation"));
    fnum_body.push(T_END!());
    fnum_body.extend(close_toks.iter().cloned());
    fnum_body.push(T_END!());
    let fnum_cs_name = s!("\\fnum@equation@MT@{}", name);
    def_macro(T_CS!(&fnum_cs_name), None, Tokens::new(fnum_body),
      Some(ExpandableOptions { scope: Some(Scope::Global), ..Default::default() }))?;
    let mut ref_body = vec![T_BEGIN!()];
    ref_body.extend(open_toks.iter().cloned());
    ref_body.extend(style_toks.iter().cloned());
    ref_body.push(T_BEGIN!());
    ref_body.push(T_CS!("\\ref"));
    ref_body.push(T_BEGIN!());
    ref_body.push(T_PARAM!());
    ref_body.push(T_OTHER!("1"));
    ref_body.push(T_END!());
    ref_body.push(T_END!());
    ref_body.extend(close_toks.iter().cloned());
    ref_body.push(T_END!());
    let ref_cs_name = s!("\\ref@equation@MT@{}", name);
    let ref_params = parse_parameters("Semiverbatim", &T_CS!(&ref_cs_name), true)?;
    def_macro(T_CS!(&ref_cs_name), ref_params, Tokens::new(ref_body),
      Some(ExpandableOptions { scope: Some(Scope::Global), ..Default::default() }))?;
    let fnum_cs_clone = fnum_cs_name;
    let ref_cs_clone = ref_cs_name;
    def_primitive(T_CS!(&s!("\\@MTStag@{}", name)), None,
      Some(PrimitiveBody::Closure(Rc::new(move |_args| {
        def_macro(T_CS!("\\fnum@equation"), None, Tokens!(T_CS!(&fnum_cs_clone)),
          Some(ExpandableOptions { scope: Some(Scope::Global), ..Default::default() }))?;
        let eqref_params = parse_parameters("Semiverbatim", &T_CS!("\\eqref"), true)?;
        def_macro(T_CS!("\\eqref"), eqref_params,
          Tokens::new(vec![T_CS!(&ref_cs_clone), T_BEGIN!(), T_PARAM!(), T_OTHER!("1"), T_END!()]),
          Some(ExpandableOptions { scope: Some(Scope::Global), ..Default::default() }))?;
        Ok(Vec::new())
      }))), PrimitiveOptions::default())?;
  });

  DefMacro!("\\usetagform{}", "\\csname @MTStag@#1\\endcsname");

  // Initialize default tag form — creates \fnum@equation@MT@default and \@MTStag@default
  // These are needed for \usetagform{default} to work (switches back to standard format)
  RawTeX!("\\newtagform{default}{(}{)}");

  Let!("\\refeq", "\\ref");
  DefMacro!("\\noeqref{}", None);

  //======================================================================
  // 3.3 — Extensible arrows
  //======================================================================

  DefConstructor!("\\xleftrightarrow OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='METARELOP'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xleftrightarrow' role='METARELOP' stretchy='true'>\u{2194}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='METARELOP'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xleftrightarrow' role='METARELOP' stretchy='true'>\u{2194}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xLeftarrow OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xLeftarrow' role='ARROW' stretchy='true'>\u{21D0}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xLeftarrow' role='ARROW' stretchy='true'>\u{21D0}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xRightarrow OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xRightarrow' role='ARROW' stretchy='true'>\u{21D2}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xRightarrow' role='ARROW' stretchy='true'>\u{21D2}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xLeftrightarrow OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xLeftrightarrow' role='ARROW' stretchy='true'>\u{21D4}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xLeftrightarrow' role='ARROW' stretchy='true'>\u{21D4}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xhookleftarrow OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xhookleftarrow' role='ARROW' stretchy='true'>\u{21A9}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xhookleftarrow' role='ARROW' stretchy='true'>\u{21A9}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xhookrightarrow OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xhookrightarrow' role='ARROW' stretchy='true'>\u{21AA}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xhookrightarrow' role='ARROW' stretchy='true'>\u{21AA}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xmapsto OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xmapsto' role='ARROW' stretchy='true'>\u{21A6}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xmapsto' role='ARROW' stretchy='true'>\u{21A6}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xrightharpoondown OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xrightharpoondown' role='ARROW' stretchy='true'>\u{21C1}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xrightharpoondown' role='ARROW' stretchy='true'>\u{21C1}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xrightharpoonup OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xrightharpoonup' role='ARROW' stretchy='true'>\u{21C0}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xrightharpoonup' role='ARROW' stretchy='true'>\u{21C0}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xleftharpoondown OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xleftharpoondown' role='ARROW' stretchy='true'>\u{21BD}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xleftharpoondown' role='ARROW' stretchy='true'>\u{21BD}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xleftharpoonup OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xleftharpoonup' role='ARROW' stretchy='true'>\u{21BC}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='ARROW'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xleftharpoonup' role='ARROW' stretchy='true'>\u{21BC}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xrightleftharpoons OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='METARELOP'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xrightleftharpoons' role='METARELOP' stretchy='true'>\u{21CC}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='METARELOP'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xrightleftharpoons' role='METARELOP' stretchy='true'>\u{21CC}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  DefConstructor!("\\xleftrightharpoons OptionalInScriptStyle InScriptStyle",
    "?#1(\
     <ltx:XMApp role='METARELOP'>\
     <ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap>\
     <ltx:XMApp>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xleftrightharpoons' role='METARELOP' stretchy='true'>\u{21CB}</ltx:XMTok>\
     </ltx:XMApp>\
     </ltx:XMApp>\
     )(\
     <ltx:XMApp role='METARELOP'>\
     <ltx:XMWrap role='OVERACCENT'>#2</ltx:XMWrap>\
     <ltx:XMTok name='xleftrightharpoons' role='METARELOP' stretchy='true'>\u{21CB}</ltx:XMTok>\
     </ltx:XMApp>\
     )");

  // \overbracket / \underbracket — ignore optional rule thickness and bracket height args
  DefMacro!("\\overbracket[][][]{}",  "\\lx@mt@overbracket{#4}");
  DefMacro!("\\underbracket[][][]{}", "\\lx@mt@underbracket{#4}");
  DefMath!("\\lx@mt@overbracket{}", "\u{FE47}",
    operator_role => "OVERACCENT", scriptpos => "mid",
    alias => "\\overbracket");
  DefMath!("\\lx@mt@underbracket{}", "\u{FE48}",
    operator_role => "UNDERACCENT", scriptpos => "mid",
    alias => "\\underbracket");
  Let!("\\LaTeXunderbrace", "\\underbrace");
  Let!("\\LaTeXoverbrace", "\\overbrace");

  //======================================================================
  // 3.4 — Starred matrix environments
  //======================================================================

  DefMacro!("\\csname matrix*\\endcsname MHOptional",
    "\\let\\@let@token\\bgroup\\lx@ams@matrix{name=matrix,datameaning=matrix,alignment=#1}");
  DefMacro!("\\csname endmatrix*\\endcsname", "\\lx@end@ams@matrix");

  DefMacro!("\\csname pmatrix*\\endcsname MHOptional",
    "\\let\\@let@token\\bgroup\\lx@ams@matrix{name=pmatrix,datameaning=matrix,alignment=#1,left=\\lx@left(,right=\\lx@right)}");
  DefMacro!("\\csname endpmatrix*\\endcsname", "\\lx@end@ams@matrix");

  DefMacro!("\\csname bmatrix*\\endcsname MHOptional",
    "\\let\\@let@token\\bgroup\\lx@ams@matrix{name=bmatrix,datameaning=matrix,alignment=#1,left=\\lx@left[,right=\\lx@right]}");
  DefMacro!("\\csname endbmatrix*\\endcsname", "\\lx@end@ams@matrix");

  DefMacro!("\\csname Bmatrix*\\endcsname MHOptional",
    "\\let\\@let@token\\bgroup\\lx@ams@matrix{name=Bmatrix,datameaning=matrix,alignment=#1,left=\\lx@left\\lbrace,right=\\lx@right\\rbrace}");
  DefMacro!("\\csname endBmatrix*\\endcsname", "\\lx@end@ams@matrix");

  DefMacro!("\\csname vmatrix*\\endcsname MHOptional",
    "\\let\\@let@token\\bgroup\\lx@ams@matrix{name=vmatrix,delimitermeaning=determinant,datameaning=matrix,alignment=#1,left=\\lx@left|,right=\\lx@right|}");
  DefMacro!("\\csname endvmatrix*\\endcsname", "\\lx@end@ams@matrix");

  DefMacro!("\\csname Vmatrix*\\endcsname MHOptional",
    "\\let\\@let@token\\bgroup\\lx@ams@matrix{name=Vmatrix,delimitermeaning=norm,datameaning=matrix,alignment=#1,left=\\lx@left\\lVert,right=\\lx@right\\rVert}");
  DefMacro!("\\csname endVmatrix*\\endcsname", "\\lx@end@ams@matrix");

  // Perl L502-538: Starred small matrices — \@smallmatrix@star@tmp reads alignment
  // from optional arg or falls back to mathtoolsset smallmatrix-align option.
  // `\lx@mt@smallmatrix{spec}{align}` passes `alignment=` only when the
  // optional argument was given. The choice is made OUTSIDE the key list:
  // keyval keys are read unexpanded (keyval.sty `\KV@do`, keyvals.rs
  // read_keyword_from), so a `\ifx…\fi` in key position would be the key.
  // Every small matrix carries the class of our `smallmatrix` (amsmath_sty.rs; issue 1254, OD #1041).
  DefMacro!("\\lx@mt@smallmatrix{}{}",
    "\\ifx/#2/\\expandafter\\@firstoftwo\\else\\expandafter\\@secondoftwo\\fi{\\lx@ams@matrix{#1}}{\\lx@ams@matrix{#1,alignment=#2}}");
  DefMacro!("\\csname smallmatrix*\\endcsname MHOptional",
    "\\lx@mt@smallmatrix{name=matrix,datameaning=matrix,style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}{#1}");
  DefMacro!("\\csname endsmallmatrix*\\endcsname", "\\lx@end@ams@matrix");

  DefMacro!("\\csname psmallmatrix*\\endcsname MHOptional",
    "\\lx@mt@smallmatrix{name=pmatrix,datameaning=matrix,left=\\lx@left(,right=\\lx@right),style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}{#1}");
  DefMacro!("\\csname endpsmallmatrix*\\endcsname", "\\lx@end@ams@matrix");

  DefMacro!("\\csname bsmallmatrix*\\endcsname MHOptional",
    "\\lx@mt@smallmatrix{name=bmatrix,datameaning=matrix,left=\\lx@left[,right=\\lx@right],style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}{#1}");
  DefMacro!("\\csname endbsmallmatrix*\\endcsname", "\\lx@end@ams@matrix");

  DefMacro!("\\csname Bsmallmatrix*\\endcsname MHOptional",
    "\\lx@mt@smallmatrix{name=Bmatrix,datameaning=matrix,left=\\lx@left\\lbrace,right=\\lx@right\\rbrace,style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}{#1}");
  DefMacro!("\\csname endBsmallmatrix*\\endcsname", "\\lx@end@ams@matrix");

  DefMacro!("\\csname vsmallmatrix*\\endcsname MHOptional",
    "\\lx@mt@smallmatrix{name=vmatrix,delimitermeaning=determinant,datameaning=matrix,left=\\lx@left|,right=\\lx@right|,style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}{#1}");
  DefMacro!("\\csname endvsmallmatrix*\\endcsname", "\\lx@end@ams@matrix");

  DefMacro!("\\csname Vsmallmatrix*\\endcsname MHOptional",
    "\\lx@mt@smallmatrix{name=Vmatrix,delimitermeaning=norm,datameaning=matrix,left=\\lx@left\\lVert,right=\\lx@right\\rVert,style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}{#1}");
  DefMacro!("\\csname endVsmallmatrix*\\endcsname", "\\lx@end@ams@matrix");

  // Non-starred small matrices
  DefMacro!("\\psmallmatrix",
    "\\lx@ams@matrix{name=pmatrix,datameaning=matrix,left=\\lx@left(,right=\\lx@right),style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}");
  DefMacro!("\\endpsmallmatrix", "\\lx@end@ams@matrix");

  DefMacro!("\\bsmallmatrix",
    "\\lx@ams@matrix{name=bmatrix,datameaning=matrix,left=\\lx@left[,right=\\lx@right],style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}");
  DefMacro!("\\endbsmallmatrix", "\\lx@end@ams@matrix");

  DefMacro!("\\Bsmallmatrix",
    "\\lx@ams@matrix{name=Bmatrix,datameaning=matrix,left=\\lx@left\\lbrace,right=\\lx@right\\rbrace,style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}");
  DefMacro!("\\endBsmallmatrix", "\\lx@end@ams@matrix");

  DefMacro!("\\vsmallmatrix",
    "\\lx@ams@matrix{name=vmatrix,delimitermeaning=determinant,datameaning=matrix,left=\\lx@left|,right=\\lx@right|,style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}");
  DefMacro!("\\endvsmallmatrix", "\\lx@end@ams@matrix");

  DefMacro!("\\Vsmallmatrix",
    "\\lx@ams@matrix{name=Vmatrix,delimitermeaning=norm,datameaning=matrix,left=\\lx@left\\lVert,right=\\lx@right\\rVert,style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}");
  DefMacro!("\\endVsmallmatrix", "\\lx@end@ams@matrix");

  //======================================================================
  // {multlined} environment
  //======================================================================
  // Perl: DefConstructor('\@@multlined DigestedBody', "#1", ...)
  // DigestedBody absorbs the entire content until the matching end command.
  // Perl: afterDigest sets alignment rule {default=>'center', 0=>'left', -1=>'right'}
  // afterConstruct calls rearrangeAMSMultirow
  DefConstructor!("\\@@multlined DigestedBody",
    "#1",
    before_digest => { bgroup(); },
    after_digest => sub[whatsit] {
      whatsit.set_property("MULTIROW_ALIGNMENT_RULE_DEFAULT", Stored::from("center"));
      whatsit.set_property("MULTIROW_ALIGNMENT_RULE_0", Stored::from("left"));
      whatsit.set_property("MULTIROW_ALIGNMENT_RULE_LAST", Stored::from("right"));
      // #2835: snapshot \shoveleft/\shoveright row overrides for this multlined
      // (amsShove accepts name=multlined), mirroring amsmath's multline.
      let shoves = amsmath_sty::take_ams_shove_rows();
      if !shoves.is_empty() {
        whatsit
          .set_property("MULTIROW_SHOVE_ROWS", Stored::HashString(shoves.into_iter().collect()));
      }
    },
    after_construct => sub[document, whatsit] {
      if let Some(last) = document.get_node().get_last_child() {
        let align_rule = amsmath_sty::get_multirow_alignment_rule(whatsit);
        amsmath_sty::rearrange_ams_multirow(document, last, &align_rule)?;
      }
    },
    reversion => "\\begin{multlined}#1\\end{multlined}"
  );
  // Perl: \multlined[][] → \@multlined@tmp{name=multlined,...}\@@multlined\lx@begin@alignment
  // The \ifx/#1/ pattern: if #1 is empty, /==/ is true and vattach is omitted.
  // The key list is assembled by `\edef` BEFORE the keyval read (keys are read
  // unexpanded, keyvals.rs read_keyword_from), so the conditionals never sit
  // in key position.
  // mathtools.sty:677-688, 795-812 (`\MT_test_for_tcb_other:nnnnn`): each of the two optionals is
  // the position when it is `t`, `c` or `b` (after expansion, as `\MH_if:w t#1` expands it: a
  // macro holding `t` is the position) and the width otherwise, in either order; Perl's
  // `[][]` (mathtools.sty.ltxml:581-585) took the first as the position (`[4cm][b]` → vattach "4cm").
  RawTeX!(r"\def\lx@mt@multlined@pos@t{}\def\lx@mt@multlined@pos@c{}\def\lx@mt@multlined@pos@b{}
\def\lx@mt@multlined@opt#1{\ifx/#1/\else
  \ifcsname lx@mt@multlined@pos@\expandafter\detokenize\expandafter{\romannumeral-`\0#1}\endcsname
    vattach=#1,\else width=#1,\fi\fi}");
  DefMacro!("\\multlined MHOptional MHOptional",
    "\\edef\\lx@mt@multlined@keys{name=multlined,\\lx@mt@multlined@opt{#1}\\lx@mt@multlined@opt{#2}}\\expandafter\\@ams@multirow@bindings\\expandafter{\\lx@mt@multlined@keys}\\@@multlined\\lx@begin@alignment");
  DefMacro!("\\endmultlined", "\\lx@end@alignment\\@end@multlined");
  DefPrimitive!("\\@end@multlined", { egroup()?; });

  // Perl #2835: mathtools \shoveleft/\shoveright delegate to amsmath's
  // \lx@ams@shove* (which record the row alignment via amsShove), plus an
  // optional \kern<dim> — before the body for left, after it for right. Perl
  // reads the optional arg with readExpression('dimen') then re-serializes;
  // here `\kern` normalizes the dimension in reversion to the same pt form,
  // and `\ifx/#1/` drops the \kern when no optional dimension was given.
  // mathtools.sty:618-630 sets the argument unboxed, so a `\\` in it (`\shoveleft[1.4cm] \\`, 1412.7927) ends the row:
  // the skip belongs to the row the argument starts in (left) or ends in (right).
  DefMacro!("\\shoveleft[]{}", sub[(skip, body)] {
    let (row, rest) = split_at_row_end(body, false);
    shoved("\\lx@ams@shoveleft", Tokens!(shove_kern(skip), row), Tokens!(), rest)
  });
  DefMacro!("\\shoveright[]{}", sub[(skip, body)] {
    let (rows, row) = split_at_row_end(body, true);
    shoved("\\lx@ams@shoveright", Tokens!(row, shove_kern(skip)), rows, Tokens!())
  });

  //======================================================================
  // Cases variants
  //======================================================================

  DefMacro!("\\dcases",
    "\\lx@ams@cases{name=dcases,meaning=cases,left=\\lx@left\\lbrace,style=\\displaystyle,conditionmode=math}");
  DefMacro!("\\enddcases", "\\lx@end@ams@cases");

  DefMacro!("\\csname dcases*\\endcsname",
    "\\lx@ams@cases{name=dcases*,meaning=cases,left=\\lx@left\\lbrace,style=\\displaystyle,conditionmode=text}");
  DefMacro!("\\csname enddcases*\\endcsname", "\\lx@end@ams@cases");

  DefMacro!("\\rcases",
    "\\lx@ams@cases{name=rcases,meaning=cases,right=\\lx@right\\rbrace,style=\\textstyle,conditionmode=math}");
  DefMacro!("\\endrcases", "\\lx@end@ams@cases");

  DefMacro!("\\csname rcases*\\endcsname",
    "\\lx@ams@cases{name=rcases*,meaning=cases,right=\\lx@right\\rbrace,style=\\textstyle,conditionmode=text}");
  DefMacro!("\\csname endrcases*\\endcsname", "\\lx@end@ams@cases");

  DefMacro!("\\drcases",
    "\\lx@ams@cases{name=drcases,meaning=cases,right=\\lx@right\\rbrace,style=\\displaystyle,conditionmode=math}");
  DefMacro!("\\enddrcases", "\\lx@end@ams@cases");

  DefMacro!("\\csname drcases*\\endcsname",
    "\\lx@ams@cases{name=drcases*,meaning=cases,right=\\lx@right\\rbrace,style=\\displaystyle,conditionmode=text}");
  DefMacro!("\\csname enddrcases*\\endcsname", "\\lx@end@ams@cases");

  DefMacro!("\\csname cases*\\endcsname",
    "\\lx@ams@cases{name=cases*,meaning=cases,left=\\lx@left\\lbrace,style=\\textstyle,conditionmode=text}");
  DefMacro!("\\csname endcases*\\endcsname", "\\lx@end@ams@cases");

  // mathtools.sty:1015-1024: `\newcases{name}{sep}{lpreamble}{rpreamble}{ldelim}{rdelim}` (and `\renewcases`) defines
  // a cases environment of the predefined ones' shape, which the bindings above are as `\lx@ams@cases`: its
  // delimiters, `\displaystyle` when the left preamble sets it, and math conditions when the right preamble is a
  // `$…$` cell. `\newcases` was the first error of 93 run-340 papers (witnesses 2604.21785, 2103.12049).
  DefMacro!("\\newcases{}{}{}{}{}{}", sub[(name, _sep, lpre, rpre, ldelim, rdelim)] {
    Ok(mathtools_newcases(name, &lpre, &rpre, ldelim, rdelim))
  });
  Let!("\\renewcases", "\\newcases");

  // Perl mathtools.sty.ltxml L638 defines \MoveEqLeft as bare T_ALIGN —
  // i.e. the tokenizer-level `&` alignment tab. The string `"&"` below
  // tokenizes to the same alignment tab under the math catcode regime
  // where this macro is invoked. Perl's corresponding TODO note
  // (shift-the-equation layout) is inherited.
  DefMacro!("\\MoveEqLeft[]", "&");

  // Perl mathtools.sty.ltxml L641 also ships `\Aboxed` as a passthrough
  // `#1` and flags a proper-implementation TODO. The Rust binding matches
  // — any improvement belongs upstream (layout/frame rendering).
  DefMacro!("\\Aboxed{}", "#1");

  // mathtools.sty:1299-1322: `\ArrowBetweenLines*[\Updownarrow]` first ends an empty row (`\\`,
  // its height cancelled by a negative `\noalign` skip), then sets the arrow in a row of its own —
  // `&&\quad<arrow>` starred, `<arrow>\quad` otherwise. Both rows are `\notag`ged unless
  // `\in@{\@currenvir}{alignedat,aligned,gathered}` holds (:1307-1316); that is a substring test, so it
  // also holds in `align` and `gather`, where pdflatex numbers both rows (a=b (1), arrow (3), empty
  // (2)); in `alignat` neither. The empty row's number is used up but not shown: the ams row
  // rearrangement drops an empty row, as Perl amsmath.sty.ltxml:400-415 does, so the XML reads (1),
  // (3). Repro alignment-bindings/arrow_rows_in_align_are_numbered.
  // Perl's empty expansions (mathtools.sty.ltxml:644-654) dropped the arrow and left the starred
  // `*[\Downarrow]` as cell text (a `\csname …*\endcsname` the source cannot reach). The branch is chosen
  // before its tabs are read (`\@firstoftwo`/`\@secondoftwo`): a tab in the skipped branch of a conditional
  // would end the cell (tex.web §342, KNOWN_PERL_ERRORS #1183), where mathtools passes it braced (`{&}`).
  RawTeX!(r"\def\lx@mt@notag@unless@inner{\expandafter\in@\expandafter{\@currenvir}{alignedat,aligned,gathered}%
  \ifin@\else\notag\fi}");
  DefMacro!("\\ArrowBetweenLines OptionalMatch:* [Default:\\Updownarrow]",
    "\\lx@mt@notag@unless@inner\\\\\\lx@mt@notag@unless@inner\\ifx.#1.\\expandafter\\@firstoftwo\\else\\expandafter\\@secondoftwo\\fi{#2\\quad}{&&\\quad#2}\\\\");
  DefMacro!("\\vdotswithin{}",
    "\\mathmakebox[\\widthof{\\ensuremath{{}#1{}}}][c]{\\vdots}");
  // mathtools.sty:1338-1344 `\shortvdotswithin` is `\@ifstar`: starred `\vdotswithin{#2}&`, else
  // `&\vdotswithin{#2}`; Perl's `\csname shortvdotswithin*\endcsname` (mathtools.sty.ltxml:650-654)
  // is unreachable from the source, which read `*` as the argument.
  DefMacro!("\\shortvdotswithin OptionalMatch:* {}",
    "\\MTFlushSpaceAbove\\ifx.#1.\\expandafter\\@firstoftwo\\else\\expandafter\\@secondoftwo\\fi{&\\vdotswithin{#2}}{\\vdotswithin{#2}&}\\MTFlushSpaceBelow");
  DefMacro!("\\MTFlushSpaceAbove", None);
  DefMacro!("\\MTFlushSpaceBelow", "\\\\");

  //======================================================================
  // 3.5 — Short intertext
  //======================================================================
  // mathtools.sty:1532: an error outside the displays that give it a meaning (:1451; amsmath_sty.rs `let_intertext`),
  // which amsmath's own `\intertext` reports; the text keeps its row.
  Let!("\\shortintertext@", "\\@ams@intertext");
  Let!("\\lx@mt@invalid@intertext", "\\intertext");
  DefMacro!(
    "\\shortintertext{}",
    "\\lx@hidden@crcr\\noalign{\\lx@mt@invalid@intertext{#1}}"
  );

  //======================================================================
  // 3.6 — Paired delimiters
  //======================================================================

  // The paired-delimiter commands are robust (mathtools.sty:905, :983 `\DeclareRobustCommand{#1}`): the body is
  // `\cmd␣`, which a document may call by name — 2408.12455's common.sty `\csname squarep \endcsname #1{#2}`, where
  // Perl's plain `\squarep` (mathtools.sty.ltxml:663-708) leaves `\relax`, the brackets lost. KNOWN_PERL_ERRORS #1328;
  // guard `perfect_kernel_batchregtaild::paired_delimiter_is_robust`.
  fn robust_options() -> Option<ExpandableOptions> {
    Some(ExpandableOptions { robust: true, ..ExpandableOptions::default() })
  }
  // \DeclarePairedDelimiter\cmd{left}{right}
  // Perl: creates \cmd with star/optional-size/plain variants via wrapper macros:
  //   \cmd*{x}      → \left<ldel> x \right<rdel>
  //   \cmd[\Big]{x}  → \Big<ldel> x \Big<rdel>
  //   \cmd{x}       → <ldel> x <rdel>
  DefPrimitive!("\\DeclarePairedDelimiter DefToken {}{}", sub[(cs, ldel, rdel)] {
    use latexml_core::definition::ExpansionBody;
    let cmd = cs.to_string();
    let cmd_name = cmd.trim_start_matches('\\');
    let ldel_toks: Vec<Token> = ldel.unlist();
    let rdel_toks: Vec<Token> = rdel.unlist();
    // Wrapper macros: #1#2#3 (identity by default, can be overridden)
    let star_wrapper_cs = s!("\\MT@delim@{}@star@wrapper", cmd_name);
    def_macro(T_CS!(&star_wrapper_cs),
      parse_parameters("{}{}{}", &T_CS!(&star_wrapper_cs), true)?,
      Tokenize!("#1#2#3"), None)?;
    let nostar_wrapper_cs = s!("\\MT@delim@{}@nostar@wrapper", cmd_name);
    def_macro(T_CS!(&nostar_wrapper_cs),
      parse_parameters("{}{}{}", &T_CS!(&nostar_wrapper_cs), true)?,
      Tokenize!("#1#2#3"), None)?;
    // Star variant: @star@wrapper{\left ldel}{#1}{\right rdel}
    let star_cs_name = s!("\\MT@delim@{}@star", cmd_name);
    let mut star_body_toks: Vec<Token> = vec![];
    star_body_toks.push(T_CS!(&star_wrapper_cs));
    star_body_toks.push(T_BEGIN!());
    star_body_toks.push(T_CS!("\\left"));
    star_body_toks.extend(ldel_toks.iter().cloned());
    star_body_toks.push(T_END!());
    star_body_toks.push(T_BEGIN!());
    star_body_toks.push(T_PARAM!()); star_body_toks.push(T_OTHER!("1"));
    star_body_toks.push(T_END!());
    star_body_toks.push(T_BEGIN!());
    star_body_toks.push(T_CS!("\\right"));
    star_body_toks.extend(rdel_toks.iter().cloned());
    star_body_toks.push(T_END!());
    def_macro(T_CS!(&star_cs_name),
      parse_parameters("{}", &T_CS!(&star_cs_name), true)?,
      ExpansionBody::Tokens(Tokens::new(star_body_toks)), None)?;
    // Nostar variant: @nostar@wrapper{\<size>l ldel}{#2}{\<size>r rdel} — mathtools.sty:899-902
    // `\@nameuse{\MH_cs_to_str:N ##1 l}`: a size `[\big]` is `\bigl`/`\bigr`, an undefined one `\relax`; Perl puts the
    // size itself before the delimiter. With no size, or a blank one, no name is built (:886-892): a document may have
    // given `\csname\endcsname` a meaning (2512.04958).
    let nostar_cs_name = s!("\\MT@delim@{}@nostar", cmd_name);
    def_macro(T_CS!(&nostar_cs_name),
      parse_parameters("[]{}", &T_CS!(&nostar_cs_name), true)?,
      Some(ExpansionBody::Closure(Rc::new(move |args| {
        let size = args[0].unlist_cow();
        let side = |suffix: Token, delimiter: &[Token]| -> Vec<Token> {
          let mut toks = vec![T_BEGIN!()];
          if size.iter().any(|t| t.get_catcode() != Catcode::SPACE) {
            toks.extend([T_CS!("\\csname"), T_CS!("\\expandafter"), T_CS!("\\@gobble"), T_CS!("\\string")]);
            toks.extend(size.iter().copied());
            toks.extend([suffix, T_CS!("\\endcsname")]);
          }
          toks.extend(delimiter.iter().copied());
          toks.push(T_END!());
          toks
        };
        let mut toks: Vec<Token> = vec![T_CS!(&nostar_wrapper_cs)];
        toks.extend(side(T_LETTER!("l"), &ldel_toks));
        toks.push(T_BEGIN!());
        toks.extend(args[1].unlist_cow().iter().copied());
        toks.push(T_END!());
        toks.extend(side(T_LETTER!("r"), &rdel_toks));
        Ok(Tokens::new(toks))
      }))), None)?;
    // Main command: \@ifstar dispatches to star or nostar
    let dispatch_toks = Tokens::new(vec![
      T_CS!("\\@ifstar"),
      T_BEGIN!(), T_CS!(&star_cs_name), T_END!(),
      T_BEGIN!(), T_CS!(&nostar_cs_name), T_END!(),
    ]);
    def_macro(cs, None, dispatch_toks, robust_options())?;
  });

  // \DeclarePairedDelimiterX\cmd[nargs]{left}{right}{body} and the XPP form with pre- and postcode, as mathtools.sty
  // :924-990 (`\DeclarePairedDelimiterXPP`, `\MT_delim_inner_generator:nnnnnnn`): in a group, `\delimsize` is the optional
  // size (`\middle` starred, empty by default), then the precode, the left delimiter, the body, the right delimiter, the
  // postcode. A starred delimiter is `\left`/`\right`; a sized one takes `\<size>l`/`\<size>r` before it
  // (`\csname\MH_cs_to_str:N\delimsize l\endcsname`, `\relax` when undefined), and the delimiters themselves may use
  // `\delimsize`. Perl (mathtools.sty.ltxml:677-692) puts the size itself before the delimiter and defines
  // `\delimsize` outside any group: with `\delimsize` in the delimiters (`[\cbig]` where `\cbig#1` is
  // `\mathopen{\hbox{$\big#1$}}`) the size read the delimiter's `\delimsize` as its argument and the closing `$` of
  // its box was swallowed — 2609.17447, 100 such pairs, Fatal TooManyErrors.
  fn declare_paired_delimiter_x(cs: Token, n: i64, pre: Vec<Token>, ldel: Vec<Token>, rdel: Vec<Token>,
    post: Vec<Token>, body: Vec<Token>) -> Result<()> {
    use latexml_core::definition::ExpansionBody;
    let cmd = cs.to_string();
    let inner_cs_name = s!("{}@inner", cmd);
    let lsize_cs_name = s!("{}@lsize", cmd);
    let rsize_cs_name = s!("{}@rsize", cmd);
    // (its `\newcommand…[#2]`, mathtools.sty:961-963)
    let n = latex_arg_count(n)?;
    let param_spec: String = (0..n.max(1)).map(|_| "{}").collect();
    // The precode, the delimiters and the postcode are in the command the arguments are read by, as mathtools.sty:953-988
    // generates it, so they may use them (`\DeclarePairedDelimiterXPP\expect[2]{\mathbb{E}_{#1}}[]{}{#2}`, 2310.04475;
    // Perl's mathtools.sty.ltxml:702-708 puts them before the arguments: the `#` reached the stomach); the dispatcher
    // gives each call its sizes.
    let mut inner_body_toks = pre;
    inner_body_toks.push(T_CS!(&lsize_cs_name));
    inner_body_toks.extend(ldel);
    inner_body_toks.extend(body);
    inner_body_toks.push(T_CS!(&rsize_cs_name));
    inner_body_toks.extend(rdel);
    inner_body_toks.extend(post);
    inner_body_toks.push(T_CS!("\\endgroup"));
    def_macro(T_CS!(&inner_cs_name),
      parse_parameters(&param_spec, &T_CS!(&inner_cs_name), true)?,
      ExpansionBody::Tokens(Tokens::new(inner_body_toks)), None)?;
    def_macro(cs, parse_parameters("OptionalMatch:* []", &cs, true)?,
      Some(ExpansionBody::Closure(Rc::new(move |args| {
        let is_star = !args[0].is_empty();
        let size: Vec<Token> = if is_star { vec![T_CS!("\\middle")] } else { args[1].unlist_cow().to_vec() };
        let size_cs = size.iter().find(|t| t.get_catcode() != Catcode::SPACE).copied();
        // One side's sizing: `\left`/`\right`, or `\csname<size name><l|r>\endcsname` (`\MH_cs_to_str:N` is
        // `\string` without its first character), or nothing.
        let side = |left: bool| -> Vec<Token> {
          if is_star {
            vec![T_CS!(if left { "\\left" } else { "\\right" })]
          } else if let Some(first) = size_cs {
            let name = first.to_string();
            let mut toks = vec![T_CS!("\\csname")];
            toks.extend(name.chars().skip(1).chain([if left { 'l' } else { 'r' }]).map(|c| CharToken!(c)));
            toks.push(T_CS!("\\endcsname"));
            toks
          } else {
            vec![]
          }
        };
        let mut toks: Vec<Token> = vec![T_CS!("\\begingroup"), T_CS!("\\def"), T_CS!("\\delimsize"), T_BEGIN!()];
        toks.extend(size.iter().copied());
        toks.push(T_END!());
        toks.extend([T_CS!("\\def"), T_CS!(&lsize_cs_name), T_BEGIN!()]);
        toks.extend(side(true));
        toks.extend([T_END!(), T_CS!("\\def"), T_CS!(&rsize_cs_name), T_BEGIN!()]);
        toks.extend(side(false));
        toks.push(T_END!());
        toks.push(T_CS!(&inner_cs_name));
        Ok(Tokens::new(toks))
      }))), robust_options())?;
    Ok(())
  }
  DefPrimitive!("\\DeclarePairedDelimiterX DefToken [Number] {} {} {}", sub[(cs, nargs, ldel, rdel, body)] {
    declare_paired_delimiter_x(cs, nargs.value_of(), Vec::new(), ldel.unlist(), rdel.unlist(), Vec::new(),
      body.unlist())?;
  });
  DefPrimitive!("\\DeclarePairedDelimiterXPP DefToken [Number] {} {} {} {} {}", sub[(cs, nargs, pre, ldel, rdel, post, body)] {
    declare_paired_delimiter_x(cs, nargs.value_of(), pre.unlist(), ldel.unlist(), rdel.unlist(),
      post.unlist(), body.unlist())?;
  });

  // \reDeclarePairedDelimiterInnerWrapper\cmd{star|nostar}{body}
  // Perl: redefines the @star@wrapper or @nostar@wrapper for \DeclarePairedDelimiter
  DefPrimitive!("\\reDeclarePairedDelimiterInnerWrapper DefToken {}{}", sub[(cs, nstar, body)] {
    use latexml_core::definition::ExpansionBody;
    let cmd = cs.to_string();
    let cmd_name = cmd.trim_start_matches('\\');
    let variant = nstar.to_string();
    let wrapper_cs = s!("\\MT@delim@{}@{}@wrapper", cmd_name, variant);
    let body_toks: Vec<Token> = body.unlist();
    def_macro(T_CS!(&wrapper_cs),
      parse_parameters("{}{}{}", &T_CS!(&wrapper_cs), true)?,
      ExpansionBody::Tokens(Tokens::new(body_toks)), None)?;
  });

  //======================================================================
  // 3.7 — Math-mode symbol definitions
  //======================================================================

  DefMath!("\\lparen", "(", role => "OPEN",  stretchy => false);
  DefMath!("\\rparen", ")", role => "CLOSE", stretchy => false);

  DefMath!("\\vcentcolon", None, ":", role => "RELOP");
  DefMath!("\\ordinarycolon", None, ":", role => "RELOP");

  DefMath!("\\dblcolon", "::", role => "RELOP");

  DefMath!("\\coloneqq",    "\u{2254}",   role => "RELOP");
  DefMath!("\\Coloneqq",    "\u{2A74}",   role => "RELOP");
  DefMath!("\\coloneq",     "\u{2254}",   role => "RELOP");
  DefMath!("\\Coloneq",     "\u{2A74}",   role => "RELOP");
  DefMath!("\\eqqcolon",    "\u{2255}",   role => "RELOP");
  DefMath!("\\Eqqcolon",    "=::",        role => "RELOP");
  DefMath!("\\eqcolon",     "\u{2255}",   role => "RELOP");
  DefMath!("\\Eqcolon",     "=::",        role => "RELOP");
  DefMath!("\\colonapprox", ":\u{2248}",  role => "RELOP");
  DefMath!("\\Colonapprox", "::\u{2248}", role => "RELOP");
  DefMath!("\\approxcolon", "\u{2248}:",  role => "RELOP");
  DefMath!("\\Approxcolon", "\u{2248}::", role => "RELOP");
  DefMath!("\\colonsim",    ":\u{223C}",  role => "RELOP");
  DefMath!("\\Colonsim",    "::\u{223C}", role => "RELOP");
  DefMath!("\\simcolon",    "\u{223C}:",  role => "RELOP");
  DefMath!("\\Simcolon",    "\u{223C}::", role => "RELOP");
  DefMath!("\\colondash",   ":-",         role => "RELOP");
  DefMath!("\\Colondash",   "::-",        role => "RELOP");
  DefMath!("\\dashcolon",   "-:",         role => "RELOP");
  DefMath!("\\Dashcolon",   "-::",        role => "RELOP");

  // Perl: UTF(0x2909) — RIGHTWARDS DOUBLE ARROW FROM BAR (approximation)
  DefMath!("\\nuparrow", None, "\u{2909}", role => "ARROW");
  // Perl: UTF(0x2908) — DOWNWARDS DOUBLE ARROW FROM BAR (approximation)
  DefMath!("\\ndownarrow", None, "\u{2908}", role => "ARROW");
  // Perl: UTF(0xD7) = × MULTIPLICATION SIGN
  // Perl: font => { size => 'Big' } where rationalizeFontSize('Big') = 1.6 * DEFSIZE(10) = 16.0pt
  DefMath!("\\bigtimes", None, "\u{00D7}", role => "MULOP", meaning => "times",
    font => sub[_f] { Ok(Font { size: Some(font::rationalize_font_size("Big")), ..Font::default() }) },
    dynamic_scriptpos => true);

  //======================================================================
  // 4 — Extended features
  //======================================================================

  // 4.2 — Prescripts
  DefMacro!("\\prescript{}{}{}",
    "\\@ams@prescript{#1}{#2}{#3}{\
     {}^{\\@mt@getmtoption{prescript-sup-format}{#1}}\
     _{\\@mt@getmtoption{prescript-sub-format}{#2}}\
     {\\@mt@getmtoption{prescript-arg-format}{#3}}\
     }", robust => true); // mathtools.sty:1695 (`\prescript␣` may be called by name)
  // wrapper to get reversion
  DefConstructor!("\\@ams@prescript{}{}{}{}", "#4",
    reversion => "\\prescript{#1}{#2}{#3}");

  // 4.4 — Spread lines
  DefMacro!("\\csname spreadlines\\endcsname{}", "\\begingroup\\jot=#1\\relax");
  DefMacro!("\\csname endspreadlines\\endcsname", "\\endgroup");

  // 4.5 — lgathered / rgathered
  // TODO: @@lgathered/@@rgathered have complex afterDigest/afterConstruct — simplified
  DefMacro!("\\lgathered MHOptional",
    "\\@ams@multirow@bindings{name=lgathered,vattach=#1}\\@@lgathered\\lx@begin@alignment");
  DefMacro!("\\endlgathered", "\\lx@end@alignment\\@end@gathered");

  DefMacro!("\\rgathered MHOptional",
    "\\@ams@multirow@bindings{name=rgathered,vattach=#1}\\@@rgathered\\lx@begin@alignment");
  DefMacro!("\\endrgathered", "\\lx@end@alignment\\@end@gathered");

  // Perl: DefConstructor('\@@lgathered DigestedBody', ...)
  // Perl: afterDigest sets MULTIROW_ALIGNMENT_RULE { default => 'left' }
  // afterConstruct calls rearrangeAMSMultirow
  DefConstructor!("\\@@lgathered DigestedBody", "#1",
    before_digest => { bgroup(); },
    after_digest => sub[whatsit] {
      whatsit.set_property("MULTIROW_ALIGNMENT_RULE_DEFAULT", Stored::from("left"));
    },
    reversion => "\\begin{lgathered}#1\\end{lgathered}",
    after_construct => sub[document, whatsit] {
      if let Some(last) = document.get_node().get_last_child() {
        let align_rule = amsmath_sty::get_multirow_alignment_rule(whatsit);
        amsmath_sty::rearrange_ams_multirow(document, last, &align_rule)?;
      }
    });
  DefConstructor!("\\@@rgathered DigestedBody", "#1",
    before_digest => { bgroup(); },
    after_digest => sub[whatsit] {
      whatsit.set_property("MULTIROW_ALIGNMENT_RULE_DEFAULT", Stored::from("right"));
    },
    reversion => "\\begin{rgathered}#1\\end{rgathered}",
    after_construct => sub[document, whatsit] {
      if let Some(last) = document.get_node().get_last_child() {
        let align_rule = amsmath_sty::get_multirow_alignment_rule(whatsit);
        amsmath_sty::rearrange_ams_multirow(document, last, &align_rule)?;
      }
    });

  // \newgathered{name}{pre_line}{post_line}{after}
  // Creates \name and \endname environments for gathered-like displays.
  // Perl: DefMacro sub{} body that dynamically DefMacroI-installs runtime
  // macros. Rust DefPrimitive does the installs at stomach time.
  // WISDOM #44: NOT universally equivalent — safe here because
  // `\newgathered` is a user-facing preamble declaration, not something
  // that flows through `\edef`.
  // WISDOM #44 verified 2026-04-23: zero `\edef`/`\ifx`/`\expandafter`
  // uses of `\newgathered` across LaTeXML/lib + ar5iv-bindings.
  DefPrimitive!("\\newgathered{}{}{}{}", sub[(name, _pre, _post, _after)] {
    let env_name = name.to_string();
    // Create \name macro → begins gathered alignment
    // Build tokens manually to preserve @ in CS names
    let mut begin_toks = vec![
      T_CS!("\\@ams@multirow@bindings"),
      T_BEGIN!(),
    ];
    begin_toks.extend(ExplodeText!(&format!("name={env_name}")));
    begin_toks.extend(vec![
      T_END!(),
      T_CS!("\\@@newgathered@dummy"),
      T_CS!("\\lx@begin@alignment"),
    ]);
    let begin_cs = T_CS!(&format!("\\{env_name}"));
    def_macro(begin_cs, None, Tokens::new(begin_toks), None)?;
    // Create \endname macro → ends alignment
    let end_toks = Tokens::new(vec![
      T_CS!("\\lx@end@alignment"),
      T_CS!("\\@end@gathered"),
    ]);
    let end_cs = T_CS!(&format!("\\end{env_name}"));
    def_macro(end_cs, None, end_toks, None)?;
  });
  Let!("\\renewgathered", "\\newgathered");

  // \@@newgathered@dummy — gathered-like constructor with DigestedBody
  // Perl: afterConstruct extracts array cells and wraps in XMDual.
  // Simplified: just output the body as-is, like \@@gathered.
  DefConstructor!("\\@@newgathered@dummy DigestedBody",
    "#1",
    before_digest => { bgroup(); },
    reversion => "\\begin{gathered}#1\\end{gathered}",
    after_construct => sub[document, whatsit] {
      if let Some(last) = document.get_node().get_last_child() {
        let align_rule = amsmath_sty::get_multirow_alignment_rule(whatsit);
        amsmath_sty::rearrange_ams_multirow(document, last, &align_rule)?;
      }
    }
  );
  DefPrimitive!("\\@end@gathered", { egroup()?; });

  // 4.6 — Split fractions: one expression over two lines, which a `(…)` may span, so a `multlined`, not
  // mathtools.sty:1829-1836's `\genfrac`; Perl's (mathtools.sty.ltxml:832-835) is left open (1506.09152). `\relax`: a
  // part's leading `[` or `*` is no option.
  DefMacro!("\\splitfrac{}{}",
    "{\\begin{multlined}\\relax#1\\\\\\relax#2\\end{multlined}}");
  DefMacro!("\\splitdfrac{}{}",
    "{\\displaystyle\\begin{multlined}\\relax#1\\\\\\relax#2\\end{multlined}}");
});

/// `\kern<skip>`, when a skip was given.
fn shove_kern(skip: Option<Tokens>) -> Tokens {
  match skip {
    Some(skip) if !skip.is_empty() => Tokens!(T_CS!("\\kern"), skip, T_CS!("\\relax")),
    _ => Tokens!(),
  }
}

/// `before`, the row's mark (`cs{}`), the shoved material, `after`. mathtools.sty:618-630 sets the material unbraced, so
/// a `\left` in it closes in the row's own text (`\shoveleft[1cm]\left.-2 c\right]`, 1007.0116).
fn shoved(cs: &str, row: Tokens, before: Tokens, after: Tokens) -> Tokens {
  Tokens!(before, T_CS!(cs), T_BEGIN!(), T_END!(), row, after)
}

/// `body` parted at the first `\\` of its own rows, which the second part keeps, or after the last one (`last`); all of
/// it in the row's part when it has none. The environment's `\end` closes the row as well: TeX's `\shoveleft` there
/// reads the `\crcr` that ends the collected body (mathtools.sty:654).
fn split_at_row_end(body: Tokens, last: bool) -> (Tokens, Tokens) {
  let (mut depth, mut environments, mut at) = (0i32, 0i32, None);
  for (i, token) in body.unlist_ref().iter().enumerate() {
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth -= 1,
      Catcode::CS if *token == T_CS!("\\begin") => environments += 1,
      Catcode::CS if *token == T_CS!("\\end") => {
        if environments == 0 && at.is_none() && !last {
          at = Some(i);
        }
        environments -= 1;
      },
      Catcode::CS
        if depth == 0 && environments == 0 && *token == T_CS!("\\\\") && (last || at.is_none()) =>
      {
        at = Some(if last { i + 1 } else { i });
      },
      _ => {},
    }
  }
  let mut head = body.unlist();
  let tail = head.split_off(at.unwrap_or(if last { 0 } else { head.len() }));
  (Tokens::new(head), Tokens::new(tail))
}

/// The `\lx@ams@cases` keys of a cases environment `name` whose preambles and delimiters are those `\newcases` and
/// `\MT_start_cases:nnnn` take (mathtools.sty:995-1019): its delimiters (a `.` or empty one is none), `\displaystyle`
/// when the left preamble sets it, and math conditions when the right preamble is a `$…$` cell.
fn cases_keys(
  name: &str,
  lpre: &Tokens,
  rpre: &Tokens,
  ldelim: Tokens,
  rdelim: Tokens,
) -> Vec<Token> {
  let display = lpre
    .unlist_ref()
    .iter()
    .any(|t| *t == T_CS!("\\displaystyle"));
  let math_conditions = rpre
    .unlist_ref()
    .iter()
    .any(|t| t.get_catcode() == Catcode::MATH);
  let mut keys: Vec<Token> = ExplodeText!(&format!("name={name},meaning=cases,"));
  for (key, delimiter, cs) in [
    ("left", ldelim, "\\lx@left"),
    ("right", rdelim, "\\lx@right"),
  ] {
    let text = delimiter.clone().untex();
    if !matches!(text.trim(), "" | ".") {
      keys.extend(ExplodeText!(&format!("{key}=")));
      keys.push(T_CS!(cs));
      keys.extend(delimiter.unlist());
      keys.extend(ExplodeText!(","));
    }
  }
  keys.extend(ExplodeText!("style="));
  keys.push(T_CS!(if display {
    "\\displaystyle"
  } else {
    "\\textstyle"
  }));
  keys.extend(ExplodeText!(&format!(
    ",conditionmode={}",
    if math_conditions { "math" } else { "text" }
  )));
  keys
}

/// The definitions `\newcases` makes (mathtools.sty:1015-1019): `\<name>` opens `\lx@ams@cases` with the keys its
/// arguments decide ([`cases_keys`]), `\end<name>` closes it.
fn mathtools_newcases(
  name: Tokens,
  lpre: &Tokens,
  rpre: &Tokens,
  ldelim: Tokens,
  rdelim: Tokens,
) -> Tokens {
  let name = name.untex();
  let name = name.trim();
  let keys = cases_keys(name, lpre, rpre, ldelim, rdelim);
  let mut toks = vec![T_CS!("\\expandafter"), T_CS!("\\def"), T_CS!("\\csname")];
  toks.extend(ExplodeText!(name));
  toks.extend([
    T_CS!("\\endcsname"),
    T_BEGIN!(),
    T_CS!("\\lx@ams@cases"),
    T_BEGIN!(),
  ]);
  toks.extend(keys);
  toks.extend([
    T_END!(),
    T_END!(),
    T_CS!("\\expandafter"),
    T_CS!("\\def"),
    T_CS!("\\csname"),
  ]);
  toks.extend(ExplodeText!(&format!("end{name}")));
  toks.extend([
    T_CS!("\\endcsname"),
    T_BEGIN!(),
    T_CS!("\\lx@end@ams@cases"),
    T_END!(),
  ]);
  Tokens::new(toks)
}
