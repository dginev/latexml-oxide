use crate::{engine::latex_constructs::*, prelude::*};

pub mod raw_theorem;

/// amsthm.sty's interface in a class's code, which routes the class to this binding (`copy_signatures`, lib.rs; core
/// `route_inlined_bindings`): its `\renewcommand{\newtheorem}{\@ifstar{\@xnthm *}…}` (amsthm.sty:77),
/// `\newcommand{\newtheoremstyle}[9]` (:236) or `\newenvironment{proof}[1][\proofname]` (:431). OXIDIZED_DESIGN_DIVERGENCES
/// #1279.
pub const COPY_SIGNATURE: &str = concat!(
  r"\\renewcommand\s*\{?\s*\\newtheorem\s*\}?\s*\{\s*\\@ifstar\s*\{\s*\\@xnthm\s*\*",
  r"|\\newcommand\s*\{?\s*\\newtheoremstyle\s*\}?\s*\[\s*9\s*\]",
  r"|\\newenvironment\s*\{\s*proof\s*\}\s*\[\s*1\s*\]\s*\[\s*\\proofname\s*\]"
);
/// A literal of each alternative of [`COPY_SIGNATURE`], one of which a class's text must contain to match it.
pub const COPY_NEEDLES: &[&str] = &["\\@xnthm", "\\newtheoremstyle", "\\proofname"];
/// The proof end marks a routed class defines for itself while it is read (`state::SignatureRoutedRead`): `\qedsymbol`
/// (asl.cls:5200 ⊣, 0705.0395; nyjm.cls:1822 `\textsquare`, 1410.0062), `\qed`; not amsthm's `\openbox` (Perl's Let,
/// icmart.cls:1361, math0512035) nor `\mathqed` (icmart.cls:1195, 1404.5236: costs the math parse; row AMSTHMMATHQED).
pub const COPY_MARKS: &[&str] = &["\\qedsymbol", "\\qed", "\\textsquare"];

/// Whether a `{split}` here stands in amsmath's `{equation}` under `fleqn`, which sets the display in an `\hbox`
/// (amsmath.sty:2804-2809): `\ifinner` makes the `{split}` an `{aligned}` (:2385), and the equation prints its number.
/// A row of `{align}` or `{gather}` (the numbering's `aligned`) gives its number up to the QED there too.
fn split_in_fleqn_box() -> bool {
  let in_a_row = with_value(
    "EQUATION_NUMBERING",
    |v| matches!(v, Some(Stored::HashStored(n)) if matches!(n.get("aligned"), Some(&Stored::Bool(true)))),
  );
  !in_a_row
    && if_condition(&T_CS!("\\if@fleqn"))
      .ok()
      .flatten()
      .unwrap_or(false)
}

#[rustfmt::skip]
LoadDefinitions!({
  // A borrow (`require_package_borrowed`: theorem_sty.rs, ntheorem_sty.rs) loads amsthm where LaTeX has none, so it
  // sets no lock on the proof; the real load after it (`amsthm.sty:borrowed`) keeps a proof a file or the document
  // has put in place of the borrowed one, as amsthm.sty:431's `\newenvironment{proof}` fails over it in LaTeX.
  let borrowing = lookup_bool("amsthm.sty:borrowing");
  let keep_their_proof = !borrowing
    && lookup_bool("amsthm.sty:borrowed")
    && is_defined("\\proof")
    && !x_equals(&T_CS!("\\proof"), &T_CS!("\\@proof"));
  // Under an AMS class's `\documentstyle` no `{proof}`, as the class lets `\proof` to `\relax` (amsart.cls:1921; the
  // class bindings set the flag, `ams_support_sty::mark_ams_class_compatibility`), so the paper's own
  // `\newenvironment{proof}` defines it (math0001050, math0407426, math0503559, math9409232, math9906198;
  // `\newenvironment` refuses a defined one, NEWENVCOMPAT).
  // amsthm.sty:431 itself defines it under any `\documentstyle`; Perl drops it there too (amsthm.sty.ltxml:177-192,
  // KNOWN_PERL_ERRORS #1482).
  let ams_class_compatibility = lookup_bool("amsthm.sty:ams_class_compatibility");
  // (amsthm.sty loads no amsgen: Perl amsthm.sty.ltxml:24 does)
  amsmath_sty::require_ams_package_beyond_original("amsgen")?;
  // amsthm.sty's `\newtheorem` (its own `\@xnthm`) prints `\the<within>`, replacing a class's (IEEEtran.cls:5612;
  // ntheorem and theorem.sty borrow this binding, and replace it alike). Witness 1911.01952 (IEEEtran).
  clear_theorem_within_display();
  // amsthm.sty:94/:114 `\ifx\relax#2\relax`: a `\relax` counter argument names none (AVT.sty's `numberwithin=…\relax`,
  // 2208.14960). Not for a borrow, whose `\newtheorem` is theorem.sty's or ntheorem's.
  if !borrowing {
    AssignValue!(THEOREM_RELAX_NAMES_NO_COUNTER => true, Some(Scope::Global));
  }
  // amsthm.sty:77 `\renewcommand{\newtheorem}`: the definer, `\lx@amsthm@newtheorem`, is the engine's own, also after a
  // borrower's (`require_package_borrowed`: theorem_sty.rs, ntheorem_sty.rs) had replaced it (ifacconf.cls's
  // theorem.sty, then the paper's amsthm: 2211.14033, 2512.06733). A borrow takes the one in force when it first loads.
  if borrowing {
    RawTeX!(r"\@ifundefined{lx@amsthm@newtheorem}{\global\let\lx@amsthm@newtheorem\newtheorem}{\global\let\newtheorem\lx@amsthm@newtheorem}");
  } else {
    // amsthm.sty:77-92 replaces a class's own `\newtheorem` (apris.cls, 2511.11682; ipsj.cls, 2510.17429) and gives
    // `\@xnthm` its `*`/`\relax` form, which wrappers call (aomart.cls:676-679; 2611.23214).
    RawTeX!(r"\global\let\newtheorem\lx@kernel@newtheorem\global\let\lx@amsthm@newtheorem\newtheorem
\gdef\@xnthm#1{\ifx*#1\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi
  {\lx@kernel@newtheorem*}{\lx@kernel@newtheorem}}");
  }
  // amsthm.sty:153: the theorem number's upright wrapper, which a raw class's theorem head calls (econsocart.cls;
  // 2609.06865). Perl's binding lacks it too (KNOWN_PERL_ERRORS #509).
  RawTeX!(r"\providecommand\@upn{\textup}");

  // amsthm.sty:209-212 (amsart.cls:1593, amsproc.cls:1529, amsbook.cls:1542):
  // upright only when the current shape is italic or slanted, so small caps
  // stay. Perl (amsthm.sty.ltxml:28) lets it to `\upshape`, which set every
  // shape upright. In the body `\itshape`/`\slshape` are `\protected` macros
  // (`\reinstall@nfss@defs`), so `\ifx\@tempa\itshape` compares one definition
  // with itself; in the preamble it compares a `\let` copy of the robust
  // wrapper (state.rs `same_robust_body`). Guard:
  // rtoken_patchcmd::ifx_sees_let_copies_of_robust_font_switches.
  DefMacro!("\\nonslanted",
    "\\relax\\expandafter\\let\\expandafter\\@tempa\\csname\\f@shape shape\\endcsname\\ifx\\@tempa\\itshape\\upshape\\else\\ifx\\@tempa\\slshape\\upshape\\fi\\fi");
  def_macro_noop("\\nopunct")?;

  // Redefine from LaTeX; notes go in normal font, not headfont
  DefRegister!("\\thm@notefont" => Tokens!(
    T_CS!("\\fontseries"), T_CS!("\\mddefault"), T_CS!("\\upshape")
  ));

  // amsthm also saves headfont and headformatter!
  set_savable_theorem_parameters(vec![
    "\\thm@headfont", "\\thm@notefont", "\\thm@bodyfont", "\\thm@headpunct",
    "\\thm@styling", "\\thm@headstyling", "\\thm@headformatter", "thm@swap",
  ]);

  // extra stubs for internals that show up in arXiv
  DefRegister!("\\thm@preskip"  => Glue::new(0));
  DefRegister!("\\thm@postskip" => Glue::new(0));
  DefMacro!("\\thm@space@setup", "\\thm@preskip=\\topsep \\thm@postskip=\\thm@preskip");

  // activate a certain theorem style
  DefPrimitive!("\\theoremstyle{}", sub[(style_tok)] {
    // The latex-lab block code's \theoremstyle (block.sty r80868:977) keeps the argument as
    // given; keytheorems e-expands it into `thm-<style>-1`.
    if is_defined("\\l__block_thmstyle_tl") {
      def_macro(T_CS!("\\l__block_thmstyle_tl"), None,
        ExpansionBody::Tokens(style_tok.clone()), None)?;
    }
    // amsthm.sty reads the name inside `\csname th@#1`, expanded (keytheorems' `style=` passes
    // `\l__keythms_thm_style_tl`), and keeps it as it is in `\thm@style`, a leading space too (`{ Prop}`, 2605.20125).
    let style_tok = Expand!(style_tok);
    let style = style_tok.to_string();
    let known = is_defined(&s!("\\th@{style}"));
    if !known {
      Warn!("undefined", "theoremstyle",
        s!("Unknown theorem style '{style}', reverting to 'plain'."));
    }
    let (style, style_tok) = if known { (style, style_tok) } else { ("plain".into(), Tokens::new(Explode!("plain"))) };
    raw_theorem::set_tokens("\\thm@style", style_tok)?;
    // (a wrapped `\newtheorem` may have declared a theorem `th@definition` since: 2304.13771)
    if !is_theorem(&s!("th@{style}")) {
      raw_theorem::keep_style(&style, Some(Scope::Global));
    }
    Let!("\\lx@amsthm@old@fonts", "\\@empty");
    // (a borrow's `\newtheorem` reads the registers; amsthm's runs the style itself, `in_theorem_style`)
    if !is_defined("\\lx@amsthm@begin@style") {
      let fonts = ["\\thm@headfont", "\\thm@bodyfont"].map(|font| (font, raw_theorem::tokens_of(font)));
      raw_theorem::declare_theorem_style(T_CS!(s!("\\th@{style}")))?;
      // (ntheorem.sty:572: the fonts are `\theoremheaderfont`'s and `\theorembodyfont`'s still; 2609.23812)
      for (font, tokens) in fonts.into_iter().filter(|_| !known) {
        raw_theorem::set_tokens(font, tokens)?;
      }
    }
  });

  DefMacro!("\\swapnumbers", sub[_args] {
    let cur = lookup_value("thm@swap")
      .map(|v| match v {
        Stored::Int(n) => n != 0,
        Stored::Bool(b) => b,
        _ => false,
      })
      .unwrap_or(false);
    AssignValue!("thm@swap" => !cur);
    // (amsthm.sty:213, for a document's copy of `\if S\thm@swap`)
    let swap = T_LETTER!(if cur { "N" } else { "S" });
    Ok(Tokens!(T_CS!("\\def"), T_CS!("\\thm@swap"), T_BEGIN!(), swap, T_END!()))
  });

  // \newtheoremstyle{name}{spaceabove}{spacebelow}{bodyfont}{indent}{headfont}{headpunct}{spaceafter}{headspec}
  DefPrimitive!("\\newtheoremstyle{}{}{}{}{}{}{}{}{}", sub[(
    name, _spaceabove, _spacebelow, bodyfont, _indent, headfont, headpunct, spaceafter, headspec
  )] {
    let name_str = name.to_string();

    let headformatter = theorem_head_format(&name_str, headspec)?;

    // Determine headstyling from spaceafter
    let spaceafter_str = spaceafter.to_string();
    let headstyling = if spaceafter_str.contains("\\newline") {
      Tokens!()
    } else {
      Tokens!(T_CS!("\\lx@makerunin"))
    };

    define_style_command(&name_str, vec![
      ("\\thm@bodyfont", bodyfont),
      ("\\thm@headfont", head_font_with_indent(headfont)),
      ("\\thm@headpunct", headpunct),
      ("\\thm@headformatter", headformatter),
      ("\\thm@headstyling", headstyling),
    ])?;
  });

  // (`head_font_with_indent`)
  def_macro_noop("\\lx@thm@indent")?;
  // The default theorem styles
  RawTeX!(r"\newtheoremstyle{plain}{}{}{\itshape}{}{\bfseries}{.}{}{}");
  RawTeX!(r"\newtheoremstyle{definition}{}{}{\normalfont}{}{\bfseries}{.}{}{}");
  RawTeX!(r"\newtheoremstyle{remark}{}{}{\normalfont}{}{\itshape}{.}{}{}");
  RawTeX!(r"\theoremstyle{plain}");

  DefMacro!("\\thmname{}", "#1");
  DefMacro!("\\thmnumber{}", "#1");
  DefMacro!("\\thmnote{}", "#1");

  // amsthm.sty:153-163, which documents and classes redefine (smfart.cls:1153; 0910.4680, 1210.7469, 1904.04628,
  // `\patchcmd` in 2408.08472). The engine prints these two natively and calls any other (theorem_head.rs).
  RawTeX!(
    r"\def\thmhead@plain#1#2#3{\thmname{#1}\thmnumber{\@ifnotempty{#1}{ }\@upn{#2}}\thmnote{ {\the\thm@notefont(#3)}}}
\let\thmhead\thmhead@plain
\def\swappedhead#1#2#3{\thmnumber{#2}\thmname{\@ifnotempty{#2}{~}#1}\thmnote{ {\the\thm@notefont(#3)}}}
\let\swappedhead@plain\swappedhead\let\lx@amsthm@swappedhead@plain\swappedhead"
  );
  Let!("\\thmheadnl", "\\relax");

  // amsthm.sty:130-150 `\@thm` itself (1801.04607); a borrow leaves the kernel's, as theorem.sty and the classes have.
  if !borrowing {
    raw_theorem::define_amsthm_thm()?;
    // amsthm.sty:216-234: these set a body font, and `remark` a head font, over what `\@thm` and the document set
    define_style_command("plain", vec![("\\thm@bodyfont", Tokens!(T_CS!("\\itshape")))])?;
    define_style_command("definition", vec![("\\thm@bodyfont", Tokens!(T_CS!("\\normalfont")))])?;
    define_style_command("remark", vec![
      ("\\thm@bodyfont", Tokens!(T_CS!("\\normalfont"))),
      ("\\thm@headfont", head_font_with_indent(Tokens!(T_CS!("\\itshape")))),
    ])?;
  }

  //======================================================================
  // Proofs

  AssignValue!("QED@stack" => Stored::VecDequeStored(VecDeque::new()));
  // amsthm.sty:282-290 `\pushQED`/`\popQED`/`\qedhere` open with `\toks@` or
  // `\begingroup`, where a number scan ends; these closures push and pop as
  // they expand, so a scan's look-ahead (`\ifnum0=1%` + a newline +
  // `\pushQED{…}`) moved the QED stack before the `\ifnum` chose its branch
  // (Perl amsthm.sty.ltxml:120/135 shares it). `peeks_by_futurelet` has the
  // scan end at them. Guard: `sweep125_roots::binding_assignments_wait_for_a_number_scan`.
  DefMacro!("\\pushQED{}", sub[(qed)] {
    let _ = push_value("QED@stack", Stored::Tokens(qed));
    Ok(Tokens!())
  }, peeks_by_futurelet => true);
  DefMacro!("\\popQED", sub[_args] {
    match pop_value("QED@stack") { Ok(Some(Stored::Tokens(t))) => {
      Ok(t)
    } _ => {
      Ok(Tokens!())
    }}
  }, peeks_by_futurelet => true);

  // QED symbol — Perl amsthm.sty.ltxml has `enterHorizontal => 1`.
  // Without it, a bare \qed at end of proof in vertical mode emits the
  // U+220E text node outside any <ltx:p>, producing structurally
  // invalid bare text in a vertical-mode container.
  DefMacro!("\\qed", "\\ltx@qed");
  // Sized as amsthm's `\openbox` (`openbox_size`): a size-less whatsit alone in an alignment cell made the cell
  // "empty" (Alignment::normalize, Perl Alignment.pm:458-470) and the QED was dropped (synthetic, 64ra review).
  // In math, amsthm.sty:306 `\mathqed` is `\quad\hbox{\qedsymbol}`: the symbol takes the `\hbox`'s text font, not the
  // math italic (issue 1033; Perl's defect, LaTeXML#2894: KNOWN_PERL_ERRORS #1353, OXIDIZED_DESIGN_DIVERGENCES #1178).
  DefConstructor!("\\ltx@qed",
    "?#isMath(<ltx:XMTok role='PUNCT'>\u{220E}</ltx:XMTok>)(\u{220E})",
    enter_horizontal => true,
    properties => sub[_args] { Ok(hbox_qed_properties()) },
    reversion => "\\qed",
    sizer => sub[whatsit] { Ok(openbox_size(whatsit)) }
  );
  Let!("\\mathqed",    "\\qed");
  Let!("\\textsquare", "\\qed");
  Let!("\\qedsymbol",  "\\qed");
  Let!("\\openbox",    "\\qed");

  // amsthm.sty:348-352 `\split@qed` redefines `\endsplit` in the cell's group: only the last row's reaches the end.
  DefMacro!(
    "\\lx@amsthm@split@qed",
    r"\let\lx@amsthm@endsplit\endsplit\def\endsplit{\nonumber\lx@amsthm@endsplit}"
  );
  DefMacro!("\\qedhere", sub[_args] {
    let t = pop_value("QED@stack");
    let _ = push_value("QED@stack", Stored::Tokens(Tokens!()));
    if let Ok(Some(Stored::Tokens(tokens))) = t {
      // (amsthm.sty:354-363 `\align@qed`: in a row of `{align}` or in a `{split}`, and in no other numbered display, the
      // symbol takes the place of the number, but not from a `\text`; 2208.06467)
      let environment = Expand!(Tokens!(T_CS!("\\@currenvir"))).to_string();
      let no_number = match environment.as_str() {
        "align" => Some(T_CS!("\\nonumber")),
        "split" if !split_in_fleqn_box() => Some(T_CS!("\\lx@amsthm@split@qed")),
        _ => None,
      };
      if let Some(no_number) = no_number.filter(|_| !tokens.is_empty()) {
        let mut row = tokens.unlist();
        row.extend([T_CS!("\\ifmmode"), no_number, T_CS!("\\fi")]);
        return Ok(Tokens::new(row));
      }
      Ok(tokens)
    } else {
      Ok(Tokens!())
    }
  }, peeks_by_futurelet => true);

  // amsthm.sty:177-178 `\thm@headsep` (a skip, 5pt plus1pt minus1pt), the space after a theorem head,
  // which documents' own `\th@<style>` definitions set (`\thm@headsep=.666em`; run 340: 32 first errors
  // with amsthm, 28 with amsart, witnesses 2103.16309, 0904.2645, 0811.1810); :180-194 `\dth@everypar`,
  // the `\everypar` a deferred theorem head installs, which such definitions reset (`\dth@everypar={…}`;
  // run 340: 18 first errors, witnesses 2508.18305, 2305.08956, 1105.5584) — layout, kept as registers.
  // :316-327 `\displaymath@qed`, the QED symbol at the end of a display (`\eqno\hbox{\qedsymbol}`), which
  // documents put in their own displays (`\def\QED{\displaymath@qed}`; run 340: 22 first errors,
  // witnesses 2406.02526, 2110.02925, 2006.11753): our `\qed`, which sets the symbol in math too.
  DefRegister!("\\thm@headsep" => Glue!("5pt plus 1pt minus 1pt"));
  DefRegister!("\\dth@everypar", Tokens!());
  Let!("\\displaymath@qed", "\\qed");
  // 68b (binding gaps G3): amsthm.sty:294-295 `\newif\ifmeasuring@` and `\newif\iffirstchoice@ \firstchoice@true`
  // (amstext.sty:43-44 the same), which a document's copy of amstext's `\text@` sets in each `\mathchoice` branch
  // (setstack.sty:13-18 `{\textdef@\textstyle\tf@size{\firstchoice@false #1}}`, 0803.1550, 0806.2059, 0812.2552,
  // 1001.4940, 1105.1277), made only where amsmath has not made them already.
  RawTeX!(
    r"\@ifundefined{ifmeasuring@}{\newif\ifmeasuring@}{}\@ifundefined{iffirstchoice@}{\newif\iffirstchoice@\firstchoice@true}{}"
  );

  DefMacro!("\\proofname", "Proof");
  // The proof head's style: Perl's `\th@proof` (amsthm.sty.ltxml:141) is a name amsthm.sty leaves free (its proof sets
  // `\itshape` in `\proof` itself, amsthm.sty:430-437) and `\newtheoremstyle{proof}` defines, so keytheorems'
  // `\newkeytheoremstyle{proof}` found it "already defined" (2512.04638; KNOWN_PERL_ERRORS #919): a binding-private
  // `\lx@` name. Guard: `perfect_kernel_batch70a::amsthm_proof_style_is_binding_private`.
  DefPrimitive!("\\lx@amsthm@proof@style", {
    assign_register("\\thm@headfont",
      RegisterValue::Tokens(Tokens!(T_CS!("\\itshape"))), None, vec![])?;
    assign_register("\\thm@bodyfont",
      RegisterValue::Tokens(Tokens!(T_CS!("\\normalfont"))), None, vec![])?;
  });

  // Proof environment
  DefConstructor!("\\@proof OptionalUndigested",
    "<ltx:proof class='#class'><ltx:title font='#titlefont' _force_font='true' class='#titleclass'>#title</ltx:title>#body",
    leave_horizontal => true, // amsthm.sty:431 `\par`
    before_digest => {
      // amsthm.sty:434 `\proof` is a `\trivlist`: it runs `\@trivlist`'s additions and clears the list margins.
      run_trivlist_hook()?;
      trivlist_registers()?;
      digest(Tokens::new(vec![T_CS!("\\lx@amsthm@proof@style")]))?;
    },
    after_digest => sub[whatsit] {
      // A class copy's refused begin code runs for its effects, and its end code in `\end@proof`: asl.cls:5261-5274
      // saves `\qedsymbol` as `\oldqedsymbol`, which a proof's `\renewcommand\qedsymbol` reads (2108.03574).
      let opt = whatsit.get_arg(1).map(Digested::revert).transpose()?;
      replay_class_environment_begin("proof", opt)?;
      let _ = push_value("QED@stack", Stored::Tokens(Tokens!(T_CS!("\\qed"))));
      digest(mouth::tokenize_internal("\\the\\thm@bodyfont"))?;
      // thm-patch.sty:191-197 (thmtools): the `[proof]` head hooks, after the head (thmtools_sty.rs).
      proof_hooks(&["preheadhook", "postheadhook"])
    },
    properties => sub[args] {
      // Perl amsthm.sty.ltxml \@proof (#2814 "Fix 2240 proof title punct"): like
      // LaTeX's \@addpunct, only append the period when the (optional) title does
      // not already end in punctuation (.!?:;,) — `\begin{proof}[x.]` must render
      // "x.", not "x..". The end-char is taken from the RAW content token's
      // toString (matches Perl `$content[-1]->toString`), so e.g. `\proofname`
      // (ends in 'e') still gets a period; an empty arg also gets one.
      // Without one, the default of the optional argument a file's refused copy of the proof takes (thuthesis.cls:4052
      // `[1][\thu@proof@name]`; `record_redefined_default`), else amsthm.sty:431's `\proofname`.
      let content = if let Some(Some(arg)) = args.first() {
        arg.revert()?.unlist()
      } else if let Some(Stored::Tokens(default)) = lookup_value("\\proof:redefined@default")
        && !default.is_empty()
      {
        default.unlist()
      } else {
        vec![T_CS!("\\proofname")]
      };
      let needs_period = content
        .last()
        .map(|t| {
          !matches!(
            t.to_string().chars().next_back(),
            Some('.' | '!' | '?' | ':' | ';' | ',')
          )
        })
        .unwrap_or(true);
      // amsthm.sty:435-437 `#1\@addpunct{.}`: the period as `\@addpunct{.}`, so a macro ending the title that reads
      // arguments takes those tokens and never the group's `}` (a document's `\def\nopoint#1#2{}` in
      // `\begin{proof}[Proof \nopoint]` drops the period, 2503.02416; KNOWN_PERL_ERRORS #920).
      let mut title_tokens = vec![T_BEGIN!(), T_CS!("\\the"), T_CS!("\\thm@headfont")];
      title_tokens.extend(content);
      if needs_period {
        title_tokens.extend([T_CS!("\\@addpunct"), T_BEGIN!(), T_OTHER!("."), T_END!()]);
      }
      title_tokens.push(T_END!());
      let title = digest(Tokens::new(title_tokens))?;
      // Perl: [$title->unlist]->[1]->getFont — get font from first content box.
      // The template engine treats the `"font"` prop as the
      // element-font attribute (auto-binds to font= attr regardless of
      // placeholder name in the template).
      let titlefont = title.get_font().ok().flatten().map(|f| (*f).clone());
      let mut map = SymHashMap::default();
      map.insert("title", title.into());
      if let Some(f) = titlefont {
        map.insert("font", Stored::Font(Rc::new(f)));
      }
      map.insert("titleclass", "ltx_runin".into());
      Ok(map)
    }
  );

  DefConstructor!("\\end@proof", sub[document, _args] {
    document.maybe_close_element("ltx:proof")?;
  },
  before_digest => {
    // thm-patch.sty:205-212 (thmtools): the `[proof]` pre-foot hook before the end code, the post-foot hook after it,
    // once the proof has closed (thmtools_sty.rs).
    let mut boxes = proof_hooks(&["prefoothook"])?;
    if let Ok(Some(Stored::Tokens(qed))) = pop_value("QED@stack")
      && !qed.is_empty() {
        boxes.push(digest(qed)?);
      }
    // amsthm.sty:439 `\popQED\endtrivlist`: the sign, then the end of its paragraph
    boxes.into_iter().for_each(push_box_list);
    leave_horizontal()?;
    replay_class_environment_end("proof")
  },
  after_digest => { proof_hooks(&["postfoothook"]) });

  if keep_their_proof {
    Info!("ignore", "proof", "Ignoring redefinition (\\newenvironment) of Environment \"proof\"");
  } else if !ams_class_compatibility {
    Let!("\\proof",    "\\@proof");
    Let!("\\endproof", "\\end@proof");
    // Also need to handle \begin{proof} / \end{proof}
    Let!("\\begin{proof}", "\\begin{@proof}");
    Let!("\\end{proof}",   "\\end{@proof}");
  }
  // Locked against the class and package files (`:locked@files`, state.rs `name_carries_lock`), as the kernel's
  // `\endabstract` (sect05.rs) and `\minipage` (sect12.rs) are, but only against a COPY of amsthm's interface — a
  // redefinition taking an optional argument with a non-empty default first, a robust one by its inner `\proof␣`
  // (`:locked@copies`, naming the protected `\@proof`; state.rs `files_lock_holds`, `takes_optional_first`; nccthm's
  // `[1][]` goes through, 0705.0545), and only while that proof is in force: a class's
  // `\renewenvironment{proof}[1][\proofname]` over a `\trivlist` (smfart.cls:1194, smfbook.cls:1281, ijmart.cls:336)
  // replaced the binding's `<ltx:proof>` with an itemize (86 papers under the raw-class lever: smfart 72 — 1711.11547,
  // 1902.02049, 2108.12000 — ijmart 11, smfbook 3; a paper's own class: jloganal.cls 1202.3460, theoretics.cls
  // 1609.05867, gtart.cls math0203159/math0302254/math0412216; not GT.cls 2503.05183, whose copy runs in
  // `\AtBeginDocument`, GT.cls:1488-1494, at the document's origin). The copy's own default titles the
  // proof (`\proof:redefined@default`: the class's `\proofname`, "Démonstration", smfart.cls:1288). A redefinition with
  // a head of its own (fascicules.sty:142 "Démonstration:", NotesTeX.sty:124, beautybook.cls:1211) goes through, with
  // the head text and end mark it wrote. The document's own `\newenvironment{proof}`/`\renewenvironment{proof}` stays
  // its own, as in LaTeX and Perl (paper.cls papers). Not set by a borrow, where LaTeX has no amsthm proof to keep
  // (oldproof-style classes that `\def\proof` after `\RequirePackage{theorem}`), nor over a proof the real load keeps.
  // Perl locks nothing here (amsthm.sty.ltxml:146-192), KNOWN_PERL_ERRORS #690; OXIDIZED_DESIGN_DIVERGENCES #596.
  // apxproof (apxproof_sty.rs) wraps the locked proof with parameterless definitions of its own, which go through.
  // Guards `perfect_kernel_batch67s::*proof*`, `perfect_kernel_batch67ps::*`.
  if !borrowing && !keep_their_proof && !ams_class_compatibility {
    AssignValue!("\\proof:locked@files" => true, Some(Scope::Global));
    AssignValue!("\\endproof:locked@files" => true, Some(Scope::Global));
    AssignValue!("\\proof:locked@copies" => Stored::Token(T_CS!("\\@proof")), Some(Scope::Global));
  }
  // So is its `\newtheorem` (`\lx@amsthm@newtheorem`, above), against a copy of amsthm.sty:77's — the one whose body
  // calls `\@xnthm` (`:locked@calls`, state.rs `copies_locked_interface`) — which a class that inlines amsthm runs over
  // it (icmart.cls:1014, math0512035; emsprocart.cls:1017, math0612455): its theorems were trivlists, their labels on
  // the section. A class's own `\newtheorem` goes through (IEEEtran 1911.01952, asme2ej 2210.14434). The binding is
  // loaded ahead of such a class (`COPY_SIGNATURE`). OXIDIZED_DESIGN_DIVERGENCES #1279.
  if !borrowing {
    AssignValue!("\\newtheorem:locked@files" => true, Some(Scope::Global));
    AssignValue!("\\newtheorem:locked@copies" => Stored::Token(T_CS!("\\lx@amsthm@newtheorem")), Some(Scope::Global));
    AssignValue!("\\newtheorem:locked@calls" => Stored::Token(T_CS!("\\@xnthm")), Some(Scope::Global));
  }

  // from older versions of amsthm.sty. amsthm.sty itself defines none of them, so they are provided only: after
  // theorem.sty (whose binding borrowed amsthm), the real load keeps theorem.sty's own, which set theorem.sty's
  // `\theorem@bodyfont`/`\theorem@headerfont` and leave amsthm's theorems alone (pdflatex: the head CMBX10, the body
  // CMTI10, whatever `\theorembodyfont{\upshape}\theoremheaderfont{\scshape}` say).
  if !is_defined("\\theorembodyfont") {
    RawTeX!(r"\def\theorembodyfont#1{\thm@bodyfont{#1}\g@addto@macro\lx@amsthm@old@fonts{\thm@bodyfont{#1}}}");
  }
  if !is_defined("\\theoremheaderfont") {
    RawTeX!(r"\def\theoremheaderfont#1{\thm@headfont{#1}\g@addto@macro\lx@amsthm@old@fonts{\thm@headfont{#1}}}");
  }
  if !is_defined("\\theorempreskipamount") {
    DefRegister!("\\theorempreskipamount"  => Glue::new(0));
  }
  if !is_defined("\\theorempostskipamount") {
    DefRegister!("\\theorempostskipamount" => Glue::new(0));
  }
});

/// amsthm.sty:167 sets a head as `\the\thm@headfont \thm@indent …`, so a head font ending in a command with an argument
/// (`\MakeUppercase`) takes the indent and never the title (math0005260, math0510598, math0510608). Here a token that
/// prints nothing stands for the indent (documents redefine `\thm@indent`, some as a box: 1204.2000).
pub fn head_font_with_indent(head_font: Tokens) -> Tokens {
  // (thmtools over another theorem package: no amsthm head)
  if head_font.is_empty() || !is_defined("\\lx@thm@indent") {
    return head_font;
  }
  let mut tokens = head_font.unlist();
  tokens.push(T_CS!("\\lx@thm@indent"));
  Tokens::new(tokens)
}

/// `\th@<style>`, the code of a style: it sets `parameters`, which are its own (a theorem of the style's name,
/// `\newtheorem{definition}` under `plain`, keeps its parameters under that name).
pub fn define_style_command(style: &str, parameters: Vec<(&'static str, Tokens)>) -> Result<()> {
  DefMacro!(
    T_CS!(s!("\\th@{style}")),
    None,
    Some(ExpansionBody::Closure(Rc::new(move |_args| {
      for (register, tokens) in &parameters {
        raw_theorem::set_tokens(register, tokens.clone())?;
      }
      Ok(raw_theorem::amsthm_style_code())
    }))),
    scope => Some(Scope::Global)
  );
  raw_theorem::keep_style(style, Some(Scope::Global));
  Ok(())
}

/// amsthm.sty:264-270: the macro that prints a style's head from `spec`, argument 9 of `\newtheoremstyle`. An empty one
/// makes amsthm's own `\thmhead` current again and is no format: every style must store it, or the next theorem takes
/// the format of the style before (thmtools_sty.rs).
pub fn theorem_head_format(style: &str, spec: Tokens) -> Result<Tokens> {
  if spec.is_empty() {
    if is_defined("\\thmhead@plain") {
      Let!("\\thmhead", "\\thmhead@plain");
    }
    return Ok(Tokens!());
  }
  let formatter_cs = T_CS!(s!("\\format@title@theoremstyle@{style}"));
  let mut body = mouth::tokenize_internal(
    "\\@ifempty{#1}{\\let\\thmname\\@gobble}{\\let\\thmname\\@iden}\
     \\@ifempty{#2}{\\let\\thmnumber\\@gobble}{\\let\\thmnumber\\@iden}\
     \\@ifempty{#3}{\\let\\thmnote\\@gobble}{\\let\\thmnote\\@iden}",
  )
  .unlist();
  body.extend(spec.unlist());
  let params = parse_parameters("{}{}{}", &formatter_cs, true)?;
  let body = Some(ExpansionBody::Tokens(Tokens::new(body)));
  DefMacro!(formatter_cs, params, body);
  Ok(Tokens!(formatter_cs))
}

/// The thm-patch `[proof]` hooks `\thmt@proof@<point>` named by `points`, digested in order, when thmtools wrapped
/// this proof (`thmt@proof@hooks`, thmtools_sty.rs); none otherwise.
fn proof_hooks(points: &[&str]) -> Result<Vec<Digested>> {
  if !lookup_bool("thmt@proof@hooks") {
    return Ok(Vec::new());
  }
  let source: String = points
    .iter()
    .map(|point| s!("\\thmt@proof@{point}"))
    .collect();
  Ok(vec![digest(mouth::tokenize_internal(
    TeXString::assembled(source),
  ))?])
}

/// amsthm.sty:422-426 `\openbox`, the `\qedsymbol`: `\hbox to.77778em{…\vbox to.675em{…}…}` (see
/// `symbol_box_size`). Shared with the bindings that install amsthm's `\qed` themselves (autart).
pub fn openbox_size(whatsit: &Whatsit) -> (Dimension, Dimension, Dimension) {
  symbol_box_size(whatsit, 0.77778, 0.675, FontUnit::Em)
}
