use latexml_core::common::color;

use crate::{engine::latex_constructs::*, prelude::*};
#[rustfmt::skip]
LoadDefinitions!({
  // Basically, this package is similar to amsthm.sty (or theorem.sty)
  // with two main enhancements: endmarks, list of theorems.
  // Perl RequirePackage('amsthm'); the real ntheorem.sty (:52) loads only ifthen, so the binding borrows
  // amsthm (`require_package_borrowed`): `\@ifpackageloaded{amsthm}` stays false, as in LaTeX.
  require_package_borrowed("amsthm")?;
  RequirePackage!("ifthen");

  // Re-redefine from amsthm from LaTeX; use same note font as head font
  DefRegister!("\\thm@notefont" => Tokens!(T_CS!("\\the"), T_CS!("\\thm@headfont")));

  // options
  DefConditional!("\\if@thref");
  DefConditional!("\\ifthm@inframe");
  DefConditional!("\\ifthm@tempif");

  // Declare options
  DeclareOption!("leqno", None);
  DeclareOption!("fleqn", None);
  // ntheorem.sty:301-501: with `thmmarks` too, `amsmath` redefines `\endalign` to set `\tag@true` (`\TagsPlusEndmarks`,
  // `\SetOnlyEndMark`, :371-387, :419-435), so every align-family display's last row makes its tag and a waiting
  // `\label` there (amsmath_sty.rs `ams_rearrangeable_bindings`; siamart's `[amsmath,thmmarks]`, witness 2506.19332).
  DeclareOption!("amsmath", sub {
    AssignValue!("ntheorem_amsmath_option" => true, Some(Scope::Global));
  });
  // ntheorem.sty:668-711: the `amsthm` option defines `\swapnumbers`, `\openbox`, `\proofname` and `{proof}`,
  // which the binding takes from the borrowed amsthm; they are ntheorem's own then, so a later package's
  // `\newenvironment{proof}` is refused, as LaTeX refuses it (`claim_borrowed_meanings`).
  DeclareOption!("amsthm", sub {
    AssignValue!("ntheorem_amsthm_option" => true, Some(Scope::Global));
    claim_borrowed_meanings(&[
      "\\swapnumbers", "\\openbox", "\\proofname",
      "\\proof", "\\endproof", "\\begin{proof}", "\\end{proof}",
    ]);
  });
  DeclareOption!("hyperref", None);
  DeclareOption!("standard", sub {
    AssignValue!("thm@usestd" => true);
  });
  DeclareOption!("noconfig", None);
  DeclareOption!("framed", None);
  DeclareOption!("thmmarks", sub {
    AssignValue!("ntheorem_thmmarks_option" => true, Some(Scope::Global));
  });

  DeclareOption!("thref", sub {
    Let!("\\orig@label", "\\label");
    DefMacro!("\\label Semiverbatim []", "\\orig@label{#1}");
    // Perl ntheorem.sty.ltxml L60-63: `enterHorizontal => 1` — \thref
    // emits an inline <ltx:ref>, so like \ref it must enter horizontal
    // mode before absorbing into the surrounding paragraph.
    DefConstructor!("\\thref OptionalMatch:* Semiverbatim",
      "<ltx:ref labelref='#label' show='typerefnum' _force_font='true'/>",
      enter_horizontal => true,
      properties => sub[args] {
        let label = args[1].as_ref().map(|a| clean_label(&a.to_string(), None).into_owned()).unwrap_or_default();
        Ok(stored_map!("label" => label))
      }
    );
  });

  ProcessOptions!();
  // ntheorem.sty:572 `\gdef\theoremstyle`, :580 `\newtoks\theorembodyfont`: ntheorem's own names, which the
  // binding takes from the borrowed amsthm.
  // `\theorem@style` (:577-579) names the style `\theoremstyle` chose; magyar.ldf:1033 reads it (1203.0900).
  DefRegister!("\\theorem@style" => Tokens!());
  Let!("\\lx@ntheorem@theoremstyle", "\\theoremstyle");
  RawTeX!(r"\global\theorem@style{plain}
\gdef\theoremstyle#1{\@ifundefined{th@#1}{\theorem@style{plain}}{\theorem@style{#1}}\lx@ntheorem@theoremstyle{#1}}");
  claim_borrowed_meanings(&["\\theoremstyle", "\\theorembodyfont"]);

  // Registers
  DefRegister!("\\theoremindent"                => Dimension::new(0));
  DefRegister!("\\theoremrightindent"           => Dimension::new(0));
  // The skip amounts are skips (ntheorem.sty:584-587 `\newskip`): `\setlength`
  // scans by the register's type (OXIDIZED_DESIGN #317).
  DefRegister!("\\theorempreskipamount"         => Glue::new(0));
  DefRegister!("\\theorempostskipamount"        => Glue::new(0));
  DefRegister!("\\theoremframepreskipamount"    => Glue::new(0));
  DefRegister!("\\theoremframepostskipamount"   => Glue::new(0));
  // ntheorem.sty:714-715 `\newskip\thm@topsep \newskip\thm@topsepadd` —
  // internals that packages copying ntheorem's theorem code reach
  // (dlfltxbcodetips.sty:102-106 `\thm@topsepadd\theorempostskipamount`).
  // Guard: `perfect_kernel_batch54::ntheorem_topsep_registers_exist`.
  DefRegister!("\\thm@topsep"                   => Glue!("0pt"));
  DefRegister!("\\thm@topsepadd"                => Glue!("0pt"));
  DefRegister!("\\theoreminframepreskipamount"  => Dimension::new(0));
  DefRegister!("\\theoreminframepostskipamount" => Dimension::new(0));
  def_macro_noop("\\theorempreskip{}")?;
  def_macro_noop("\\theorempostskip{}")?;
  def_macro_noop("\\theoremframepreskip{}")?;
  def_macro_noop("\\theoremframepostskip{}")?;
  def_macro_noop("\\theoreminframepreskip{}")?;
  def_macro_noop("\\theoreminframepostskip{}")?;
  DefMacro!("\\None",                     "None");
  DefMacro!("\\NoneSymbol",               "None");
  DefMacro!("\\NoneKeyword",              "None");
  DefRegister!("\\shadecolor" => Tokens!());

  // Include a few other theorem parameters in definitions
  set_savable_theorem_parameters(vec![
    "\\thm@headfont", "\\thm@bodyfont", "\\thm@headpunct",
    "\\thm@styling", "\\thm@headstyling", "thm@swap",
    "\\thm@numbering", "\\thm@prework", "\\thm@postwork", "\\thm@symbol",
  ]);

  DefMacro!("\\theoremheaderfont{}", sub[(font)] {
    assign_register("\\thm@headfont",
      RegisterValue::Tokens(font), None, vec![])?;
    Ok(Tokens!())
  });

  DefMacro!("\\theoremseparator{}", sub[(punct)] {
    assign_register("\\thm@headpunct",
      RegisterValue::Tokens(punct), None, vec![])?;
    Ok(Tokens!())
  });
  DefMacro!("\\theoremsymbol{}", sub[(sym)] {
    assign_register("\\thm@symbol",
      RegisterValue::Tokens(sym), None, vec![])?;
    Ok(Tokens!())
  });

  DefMacro!("\\theoremprework{}", sub[(work)] {
    assign_register("\\thm@prework",
      RegisterValue::Tokens(work), None, vec![])?;
    Ok(Tokens!())
  });
  DefMacro!("\\theorempostwork{}", sub[(work)] {
    assign_register("\\thm@postwork",
      RegisterValue::Tokens(work), None, vec![])?;
    Ok(Tokens!())
  });
  DefMacro!("\\theoremnumbering{}", sub[(numbering)] {
    let numbering_str = numbering.to_string();
    let cs = T_CS!(s!("\\{numbering_str}"));
    assign_register("\\thm@numbering",
      RegisterValue::Tokens(Tokens::new(vec![cs])), None, vec![])?;
    Ok(Tokens!())
  });

  // theoremclass does nothing significant in our implementation
  DefPrimitive!("\\theoremclass{}", sub[(_class)] { });

  //======================================================================
  // End marks
  DefMacro!("\\TheoremSymbol", "\\@qedbox{\\the\\thm@symbol}");
  DefConstructor!("\\@qedbox{}", "<ltx:text class='ltx_align_floatright'>#1</ltx:text>",
    enter_horizontal => true);

  RawTeX!("\\newif\\ifsetendmark\\setendmarktrue");
  DefMacro!("\\NoEndMark", "\\global\\setendmarkfalse");
  DefMacro!("\\thm@doendmark", "\\ifsetendmark\\TheoremSymbol\\fi");
  DefRegister!("\\qedsymbol" => Tokens!());
  DefMacro!("\\qed", "\\@qedbox{\\the\\qedsymbol}");

  // ntheorem.sty:824-839, :870 `\@thm`: every theorem steps its counter, a `\newtheorem*` one printing no number
  // (`THEOREM_UNNUMBERED_STEPS`; 1606.01585). Perl's ntheorem.sty.ltxml:163-166 declares it as the kernel's starred
  // theorem, which steps none (KNOWN_PERL_ERRORS #1120). Guard `perfect_kernel_batch78s::ntheorem_starred_steps_its_counter`.
  AssignValue!(THEOREM_UNNUMBERED_STEPS => true, Some(Scope::Global));
  // ntheorem.sty's `\@xnthm` has no `\ifx\relax` test of amsthm's: a `\relax` counter argument errs.
  AssignValue!(THEOREM_RELAX_NAMES_NO_COUNTER => false, Some(Scope::Global));

  //======================================================================
  // Redefine \newtheorem to also create * variants
  // (ntheorem.sty:716 `\gdef\newtheorem` replaces the one in force, where Perl calls it: thmbox's, 1307.6837, 1302.1281;
  // KNOWN_PERL_ERRORS #1792)
  Let!("\\orig@newtheorem", "\\lx@kernel@newtheorem");
  DefMacro!("\\newtheorem OptionalMatch:* {}[]{}[]",
    "\\orig@newtheorem#1{#2}[#3]{#4}[#5]\
     \\ifx.#3.\\orig@newtheorem#1{#2*}[#2]{#4}[#5]\
     \\else\\orig@newtheorem#1{#2*}[#3]{#4}[#5]\\fi"
  );

  DefMacro!("\\Theoremname", "\\lx@thistheorem");
  // ntheorem.sty:731-740, :808-814 `\renewtheorem{<name>}`: a name no theorem has is an error ("Theorem keyword #1
  // undefined", `\@ifundefined{#1}`, :809-811), then `\<name>` and `\<name>*` are let to `\relax` and
  // `\@newtheorem{<name>}` declares it, so the `\@ifdefinable` refusal of an existing theorem (sect08.rs
  // `\newtheorem`) does not apply (Perl ntheorem.sty.ltxml:170 `Let('\renewtheorem', '\newtheorem')`, its
  // `\newtheorem` refusing none). Guards `55_theorem::ntheorem_test` (`\renewtheorem{Lemma}{Lemma}`),
  // `perfect_kernel_batch77v::ntheorem_renewtheorem_of_undefined_errs`.
  DefMacro!(
    "\\renewtheorem OptionalMatch:* {}",
    "\\@ifundefined{#2}{\\PackageError{ntheorem}{Theorem keyword #2 undefined}\\@ehc}{}\
     \\lx@ntheorem@renews{#2}\\expandafter\\let\\csname #2\\endcsname\\relax\\expandafter\\let\\csname #2*\\endcsname\\relax\\newtheorem#1{#2}"
  );

  //======================================================================
  // Style commands - newtheoremstyle and renewtheoremstyle
  DefPrimitive!("\\newtheoremstyle{}{}{}", sub[(name, _noopt, _opt)] {
    let style = name.to_string();
    let savable_keys = get_savable_keys();
    let mut saved: Vec<(String, Stored)> = Vec::new();
    for key in &savable_keys {
      if key.starts_with('\\') {
        let reg = LookupRegisterOrDefault!(key);
        let tokens = match reg {
          RegisterValue::Tokens(t) => t,
          _ => Tokens!(),
        };
        saved.push((key.clone(), Stored::Tokens(tokens)));
      } else {
        let val = lookup_value(key).unwrap_or(Stored::None);
        saved.push((key.clone(), val));
      }
    }
    save_theorem_style(&style, saved);
    let style_for_closure = style.clone();
    DefMacro!(
      T_CS!(s!("\\th@{style}")),
      None,
      Some(ExpansionBody::Closure(Rc::new(move |_args| {
        use_theorem_style(&style_for_closure);
        amsthm_sty::raw_theorem::ntheorem_style_code(&style_for_closure)
      })))
    );
  });

  DefPrimitive!("\\renewtheoremstyle{}{}{}", sub[(name, _noopt, _opt)] {
    let style = name.to_string();
    let savable_keys = get_savable_keys();
    let mut saved: Vec<(String, Stored)> = Vec::new();
    for key in &savable_keys {
      if key.starts_with('\\') {
        let reg = LookupRegisterOrDefault!(key);
        let tokens = match reg {
          RegisterValue::Tokens(t) => t,
          _ => Tokens!(),
        };
        saved.push((key.clone(), Stored::Tokens(tokens)));
      } else {
        let val = lookup_value(key).unwrap_or(Stored::None);
        saved.push((key.clone(), val));
      }
    }
    save_theorem_style(&style, saved);
    let style_for_closure = style.clone();
    DefMacro!(
      T_CS!(s!("\\th@{style}")),
      None,
      Some(ExpansionBody::Closure(Rc::new(move |_args| {
        use_theorem_style(&style_for_closure);
        amsthm_sty::raw_theorem::ntheorem_style_code(&style_for_closure)
      })))
    );
  });

  //======================================================================
  // Framing support
  // Perl: ntheorem.sty.ltxml lines 213-220
  // Perl (#2829): `\lx@addframing` copies the framedProperties results
  // (framed/framecolor/cssstyle) straight onto the current element —
  // cssstyle is SET, not merged.
  DefConstructor!("\\lx@addframing", sub[document, _args, props] {
    let mut node = document.get_element().unwrap();
    for key in ["framed", "framecolor", "cssstyle"] {
      if let Some(v) = props.get(key) {
        let val = v.to_string();
        if !val.is_empty() {
          document.set_attribute(&mut node, key, &val)?;
        }
      }
    }
  },
  properties => sub[_args] {
    Ok(framed_properties(FramedOptions {
      color: Some(color::BLACK.to_attribute()),
      margin: Some("\\FrameSep".to_string()),
      ..FramedOptions::default()
    }))
  });

  // (ntheorem.sty:911)
  Let!("\\theoremframecommand", "\\relax");
  // Perl: ntheorem.sty.ltxml lines 228-248
  // Executes \theoremframecommand on dummy text, captures result,
  // and copies background/frame attributes to the theorem.
  DefMacro!("\\lx@snapshot@framing", "\\lx@@snapshot@framing{\\theoremframecommand{foo}}");
  DefConstructor!("\\lx@@snapshot@framing{}", sub[document, args] {
    let mut theorem = document.get_element().unwrap();
    // Absorb the frame command result into a temporary capture element
    let capture = document.open_element("ltx:_Capture_", None, None)?;
    if let Some(frame_content) = args[0].as_ref() {
      document.absorb(frame_content, None)?;
    }
    document.close_element("ltx:_Capture_")?;
    // Extract attributes from the frame result
    if let Some(frame) = capture.get_first_child() {
      if let Some(bg) = frame.get_attribute("backgroundcolor") {
        document.set_attribute(&mut theorem, "backgroundcolor", &bg)?;
      }
      if let Some(css) = frame.get_attribute("cssstyle") {
        let existing = theorem.get_attribute("cssstyle").unwrap_or_default();
        let combined = if existing.is_empty() { css } else { s!("{};{}", existing, css) };
        document.set_attribute(&mut theorem, "cssstyle", &combined)?;
      }
      if let Some(framed) = frame.get_attribute("framed") {
        document.set_attribute(&mut theorem, "framed", &framed)?;
      }
      if let Some(fc) = frame.get_attribute("framecolor") {
        document.set_attribute(&mut theorem, "framecolor", &fc)?;
      }
    }
    document.remove_node(capture);
  },
  reversion => "");

  DefMacro!("\\newframedtheorem{}[]{}[]",
    "\\begingroup\\thm@styling{\\lx@addframing}\\newtheorem{#1}[#2]{#3}[#4]\\endgroup"
  );
  DefMacro!("\\newshadedtheorem{}[]{}[]",
    "\\begingroup\
     \\ifx\\theoremframecommand\\relax\\def\\theoremframecommand{\\colorbox{shadecolor}}\\fi\
     \\thm@styling{\\lx@snapshot@framing}\
     \\newtheorem{#1}[#2]{#3}[#4]\\endgroup"
  );

  //======================================================================
  // ntheorem builtin styles
  DefPrimitive!("\\lx@ntheorem@newtheoremstyle{}{}{}{}{}{}", sub[(
    name, headfont, bodyfont, headstyle, swap, numbering
  )] {
    let name_str = name.to_string();
    let swap_val = swap.eq_text("S");
    let symbol = LookupRegisterOrDefault!("\\thm@symbol");
    let symbol_tokens = match symbol {
      RegisterValue::Tokens(t) => t,
      _ => Tokens!(),
    };
    save_theorem_style(&name_str, vec![
      ("\\thm@bodyfont".into(), Stored::Tokens(bodyfont)),
      ("\\thm@headfont".into(), Stored::Tokens(headfont)),
      ("\\thm@headstyling".into(), Stored::Tokens(headstyle)),
      ("thm@swap".into(), Stored::Bool(swap_val)),
      ("\\thm@numbering".into(), Stored::Tokens(numbering)),
      ("\\thm@symbol".into(), Stored::Tokens(symbol_tokens)),
    ]);
    let name_for_closure = name_str.clone();
    DefMacro!(
      T_CS!(s!("\\th@{name_str}")),
      None,
      Some(ExpansionBody::Closure(Rc::new(move |_args| {
        use_theorem_style(&name_for_closure);
        amsthm_sty::raw_theorem::ntheorem_style_code(&name_for_closure)
      })))
    );
  });

  RawTeX!(r"\lx@ntheorem@newtheoremstyle{plain}{\bfseries}{\itshape}{\lx@makerunin}{N}{\arabic}");
  RawTeX!(r"\lx@ntheorem@newtheoremstyle{break}{\bfseries}{\slshape}{}{N}{\arabic}");
  RawTeX!(r"\lx@ntheorem@newtheoremstyle{change}{\bfseries}{\slshape}{\lx@makerunin}{S}{\arabic}");
  RawTeX!(r"\lx@ntheorem@newtheoremstyle{margin}{\bfseries}{\slshape}{\lx@makerunin\lx@makeoutdent}{S}{\arabic}");
  RawTeX!(r"\lx@ntheorem@newtheoremstyle{marginbreak}{\bfseries}{\slshape}{\lx@makeoutdent}{S}{\arabic}");
  RawTeX!(r"\lx@ntheorem@newtheoremstyle{changebreak}{\bfseries}{\slshape}{}{S}{\arabic}");
  RawTeX!(r"\lx@ntheorem@newtheoremstyle{nonumberplain}{\bfseries}{\itshape}{\lx@makerunin}{N}{}");
  RawTeX!(r"\lx@ntheorem@newtheoremstyle{nonumberbreak}{\bfseries}{\slshape}{}{N}{}");
  RawTeX!(r"\lx@ntheorem@newtheoremstyle{empty}{}{}{\lx@makerunin}{N}{}");
  RawTeX!(r"\lx@ntheorem@newtheoremstyle{emptybreak}{}{}{}{N}{}");

  // ntheorem.sty:870-905 `\@thm{<type>}{<counter>}{<title>}`, called by a document (1104.0081, 2402.05535).
  amsthm_sty::raw_theorem::define_ntheorem_thm()?;
  if lookup_bool("ntheorem_amsthm_option") {
    amsthm_sty::raw_theorem::define_ntheorem_amsthm_option()?;
  } else {
    // (the borrowed amsthm's; ntheorem.sty:572 `\theoremstyle` takes `plain` for a style it does not have)
    RawTeX!(r"\@ifpackageloaded{amsthm}{}{\let\th@definition\relax\let\th@remark\relax}");
  }

  // Start off as plain style.
  use_theorem_style("plain");

  //======================================================================
  // Lists of Theorems
  def_macro_noop("\\addtheoremline OptionalMatch:* {}{}")?;
  def_macro_noop("\\addtotheoremfile[]{}")?;

  def_macro_noop("\\theoremlisttype{}")?;
  def_macro_noop("\\newtheoremlisttype{}{}{}{}")?;
  def_macro_noop("\\renewtheoremlisttype{}{}{}{}")?;

  DefConstructor!("\\listtheorems{}",
    "<ltx:TOC lists='#lists'/>",
    properties => sub[args] {
      let types_str = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
      let lists: Vec<String> = types_str.split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| {
          if s == "all" { "thm".to_string() }
          else { s!("theorem:{s}") }
        })
        .collect();
      Ok(stored_map!("lists" => lists.join(" ")))
    }
  );

  def_macro_noop("\\theoremlistall")?;
  def_macro_noop("\\theoremlistallname")?;
  def_macro_noop("\\theoremlistalloptional")?;
  def_macro_noop("\\theoremlistalloptname")?;

  //======================================================================
  // Greek numbering
  DefMacro!("\\greek{}", sub[(ctr)] {
    let ctr_str = Expand!(ctr).to_string();
    let val = CounterValue!(&ctr_str).value_of();
    Ok(Tokens::new(ExplodeText!(&radix::radix_greek(val as i64))))
  });
  DefMacro!("\\Greek{}", sub[(ctr)] {
    let ctr_str = Expand!(ctr).to_string();
    let val = CounterValue!(&ctr_str).value_of();
    Ok(Tokens::new(ExplodeText!(&radix::radix_up_greek(val as i64))))
  });

  // Perl ntheorem.sty.ltxml L293: when option `standard` was given (sets
  // `thm@usestd`), input the actual TL `ntheorem.std` config file. That
  // file calls \newtheorem{theorem}{Theorem}, \newtheorem{lemma}{Lemma},
  // \newtheorem{definition}{Definition}, etc. — without it, papers using
  // [standard]{ntheorem} fail with `\begin{lemma}` undefined. Witness:
  // 0810.4249 (R=1→0).
  if lookup_bool("thm@usestd") {
    InputDefinitions!("ntheorem", noltxml => true, extension => Some(Cow::Borrowed("std")));
  }
});
