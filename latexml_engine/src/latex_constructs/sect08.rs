//! `latex_constructs` section 8: C.8 Definitions, Numbering and Programming
//!
//! Split verbatim from the single `LoadDefinitions!` body (2026-09-03); the
//! definitions run in the original order from `super::load_definitions`.

use latexml_core::common::mathchar::{decode_math_char, math_char_font};

use super::*;
use crate::{
  latex_constructs_rust_only::{defined_name, environment_name},
  symbol_fonts::{declare_mathcode, declare_symbol_font, set_symbol_font, symbol_font_family},
};

/// The counter a document's own `\refstepcounter{X}` steps: X where it is a counter (a class's `\newcounter{appendix}`,
/// whose type counts with `section` once the appendices open), else the one its type counts with.
fn counter_of_raw_step(ctype: &str) -> String {
  if counter_is_defined(ctype) && !is_counter_alias(ctype) {
    ctype.to_string()
  } else {
    counter_for_type(ctype)
  }
}

/// The Rust type of the parameter type `ProvidedToken` below (`macros.rs` names the shared ones).
type ProvidedToken = Token;

#[rustfmt::skip]
pub(crate) fn load() -> Result<()> {
  // ======================================================================
  // C.8 Definitions, Numbering and Programming
  // ======================================================================

  //**********************************************************************
  // C.8 Definitions, Numbering and Programming
  //**********************************************************************

  //======================================================================
  // C.8.1 Defining Commands
  //======================================================================

  // \@tabacckludge body lives in `latex_constructs_rust_only.rs` (Perl
  // has it in latex_base.pool.ltxml L357; the rust_only.rs copy is the
  // dump-path override per its docstring section 7).
  // latex.ltx L10007 — `\let\a=\@tabacckludge`. The dump carries
  // `\a` as an E record (the serializer captured
  // `\@tabacckludge`'s body with a `\@changed@cmd` wrapper, not a
  // pure Let-alias), which the outer M-gate rejects as a
  // public-CS Expandable (expl3-cascade safety). Neither the
  // PA/MPA gate relaxation nor the deferred-alias retry pass in
  // `dump_reader.rs` applies, so we keep this alias hand-written
  // to match latex.ltx source. Inside a `tabbing` environment,
  // tabbing_bindings() overrides this local to `\@tabbing@accent`,
  // and leaves an author's `\a` alone (2311.06609).
  // Found in arxiv 1611.05395.
  //
  // **Lazy-pool-load guard (2026-05-01)**: in Perl, the kernel
  // `\let\a=\@tabacckludge` runs at engine init, BEFORE user TeX.
  // If the user defines `\def\a{\alpha}` in their preamble (a
  // common Greek-letter abbreviation), the user assignment runs
  // LATER in TeX's normal "later wins" semantics and overrides the
  // kernel Let cleanly. In Rust, `latex_constructs` runs at
  // `\documentclass`-time (lazy-pool-load —
  // `wisdom_lazy_pool_load.md`), AFTER the user preamble — so this
  // bare `Let!` would clobber the user's `\def\a{\alpha}` and
  // route subsequent `\a` invocations through the kernel
  // `\@changed@cmd → \+ → \tabalign` chain that triggers a
  // `\halign`/`\hbox` mode-mismatch runaway. Witness:
  // hep-th0005268, see `wisdom_tabalign_math_runaway.md`.
  //
  // Guard: only Let `\a` if it's not already user-defined. The
  // dump E record was rejected, so `\a` would be undefined here
  // unless the user defined it.
  if !has_meaning(&T_CS!("\\a")) {
    Let!("\\a", "\\@tabacckludge");
  }
  // latex.ltx:14197 `\let\@acci\' \let\@accii\` \let\@acciii\=`, which the raw `\@parboxrestore` (:16277) puts back in a
  // tcolorbox: the format's are its own dispatchers, not our accents, and split `\`{\ocircumflex}` into `ô (2104.03879).
  Let!("\\@acci", "\\'");
  Let!("\\@accii", "\\`");
  Let!("\\@acciii", "\\=");

  // latex.ltx:1229-1233: a starred declarator's macro is not `\long` (tex.web §392), an unstarred one's is, and keeps it
  // when patched by its `\meaning` (1001.1670, quant-ph0408081; guards `scanner_status::a_starred_*`). A class's own
  // `\@star@or@long` serves every declarator (holindex.sty's prefix `[\protected\long]`: 1705.07313, 1808.08652).
  sect13::load_peeks()?;
  Let!("\\l@ngrel@x", "\\relax");
  // (the star read here and not by `\@ifstar`: a document makes thousands of definitions, 1511.01113)
  DefMacro!("\\@star@or@long{}", sub[(half)] {
    let mut next = read_non_space()?;
    let prefix = if next == Some(T_OTHER!("*")) {
      next = None;
      T_RELAX!()
    } else {
      T_CS!("\\long")
    };
    let half = half.unlist();
    let mut result = Vec::with_capacity(half.len() + 4);
    result.extend([T_CS!("\\let"), T_CS!("\\l@ngrel@x"), prefix]);
    result.extend(half);
    if let Some(next) = next {
      // (read and counted, put back by the expansion)
      retract_scanned_brace(&next);
      result.push(next);
    }
    Ok(Tokens::new(result))
  }, peeks_by_futurelet => true);
  DefMacro!("\\newcommand", r"\@star@or@long\new@command");
  DefMacro!("\\renewcommand", r"\@star@or@long\renew@command");
  DefMacro!("\\providecommand", r"\@star@or@long\provide@command");
  DefMacro!("\\DeclareRobustCommand", r"\@star@or@long\declare@robustcommand");
  DefMacro!("\\newenvironment", r"\@star@or@long\new@environment");
  DefMacro!("\\renewenvironment", r"\@star@or@long\renew@environment");

  DefPrimitive!("\\new@command LaTeXDefToken [Number][]{}",
  sub[(cs_token,nargs,opt,body)] {
    let (star, protected) = end_declarator_read(opt.is_some())?;
    let nargs = nargs.value_of();
    // `\@argdef`/`\@xargdef` ask what `\@ifdefinable` means now (latex.ltx:1243-1246): `\@rc@ifdefinable` in the
    // `\renew@command` idiom packages copy (frankenstein's moredefs.sty `\def@command`, abbrevs.sty: 1012.3628).
    match current_ifdefinable() {
      Definability::Kernel => {},
      Definability::Granted => return define_command(&cs_token, nargs, opt, &body, star, protected),
      Definability::Own => {
        let mut ask = vec![T_CS!("\\@ifdefinable"), cs_token, T_BEGIN!(), T_CS!("\\lx@define@command"), cs_token];
        ask.extend(braced_declaration([Tokens::new(ExplodeText!(nargs.to_string()))], opt, [body]));
        ask.push(T_END!());
        unread(Tokens::new(ask));
        return Ok(vec![]);
      },
    }
    let (definable, plain_origin) = is_definable_latex(&cs_token)?;
    // (a stand-in's copy declares a text default LaTeXML predefined, which the real class defines itself:
    // `state::copy_provides_text_default_yields`)
    // (or the environment its binding lets it keep: `state::copy_provides_environment_yields`)
    // (or a signature-routed class's own mark: `state::SignatureRoutedRead`)
    // (or a `\@maketitle` LaTeX does not have under the class: `title_page_reading::no_title_block_here`)
    // (`\href` of no argument is a symbol, not the link command without its address that `KEPT` keeps ours from: 1910.03865)
    let symbol = !definable && nargs == 0 && opt.is_none() && is_kept(&cs_token) && later_name_taken(&cs_token);
    let definable = definable
      || symbol
      || title_page_reading::no_title_block_here(&cs_token)
      || copy_provides_text_default_yields(&cs_token)
      || copy_provides_environment_yields(&cs_token)
      || signature_routed_mark_yields(&cs_token);
    if definable && drops_looping_redefinition(&cs_token, &body, "\\newcommand") {
      return Ok(vec![]);
    }
    if !definable {
      note_copy_provides_title_page(&cs_token, &body);
      note_refused_by_copy(&cs_token, &body);
      if has_value(&s!("{}:locked", cs_token.to_string())) && copy_provides_refuses_locked(&cs_token) {
        // (a stand-in's copy takes nothing over: `state::copy_provides_refuses_locked`)
      } else if copy_provides_text_default_clashes(&cs_token) {
        // (a stand-in's copy declares a name its base class has: LaTeX's error, the definition kept —
        // `state::copy_provides_text_default_clashes`)
        let message = s!("Command {} already defined", cs_token.to_string());
        Error!("latex", "already_defined", message);
      } else if !has_value(&s!("{}:locked", cs_token.to_string())) { // not locked, inform.
        let message = s!("Ignoring redefinition (\\newcommand) of {}", cs_token.stringify());
        Info!("ignore", cs_token, message);
      } else {
        // The lock drops the class's definition but keeps its SIGNATURE
        // (ryethesis.cls:344 `\newcommand{\abstract}[1]{…\gdef…{#1}}`: the
        // braced text is one stored argument) — the same record a dropped
        // raw `\def` leaves (state.rs `<cs>:redefined@nargs`).
        let redefined_nargs = s!("{}:redefined@nargs", cs_token.to_string());
        note_redefined(&cs_token);
        AssignValue!(&redefined_nargs => Number::new(nargs), Some(Scope::Global));
        // …and the dropped definition itself, as `\lx@dropped@<name>` (the same
        // record `install_definition` keeps for a dropped `\def`/`\renewcommand`).
        let dropped = T_CS!(s!("\\lx@dropped@{}", cs_token.to_string().trim_start_matches('\\')));
        let macro_args = convert_latex_args(nargs, opt)?;
        DefMacro!(dropped, macro_args, body, scope => Some(Scope::Global));
        if let Some(refused) = lookup_meaning(&dropped) {
          keep_refused_heading(&cs_token, &refused, None);
        }
      }
      return Ok(vec![]);
    }
    let macro_args = optional_command_args(&cs_token, nargs, opt, &body, star)?;
    // When the CS came from the plain pool, bypass any `<cs>:locked`
    // guard so latex.ltx can layer over plain. RAII guard ensures the
    // lock state is restored even if `DefMacro!` errors. No-op when
    // the CS was previously undefined.
    let _unlock = (plain_origin || symbol).then(
      || local_state_unlocked_guard(true));
    def_macro(cs_token, macro_args, body, Some(declared_options(star, protected, nargs > 0)))?;
  });

  DefPrimitive!("\\renew@command DefToken [Number][]{}",
  sub[(cs, nargs_num, opt, body)] {
    let (star, protected) = end_declarator_read(opt.is_some())?;
    // (latex.ltx:1287-1292 errs when the name it reads is undefined. For a control sequence Perl tests nothing, nor
    // do we; an active character's name is its control symbol: `\renewcommand<8E>` errs, `\renewcommand~` does not.)
    if let Some(name) = active_character_latex_name(&cs) && !is_defined_token(&name) {
      Error!("latex", "undefined", s!("Command {} undefined", cs.to_string()));
    }
    restore_kernel_ifdefinable();
    define_command(&cs, nargs_num.value_of(), opt, &body, star, protected)
  });
  // What the document's own `\@ifdefinable` runs when it grants the name: `\cs{<n>}{<1, with a default>}{<default>}{<body>}`.
  DefPrimitive!("\\lx@define@command DefToken {}{}{}{}", sub[(cs, nargs, has_default, default, body)] {
    let (star, protected) = end_declarator_read(!has_default.is_empty())?;
    let nargs = nargs.to_string().parse().unwrap_or(0);
    let opt = (!has_default.is_empty()).then_some(default);
    define_command(&cs, nargs, opt, &body, star, protected)
  });

  // low-level implementation of both \newcommand and \renewcommand depends on \@argdef
  // and robustness upgrades are often realized via redefining \l@ngrel@x
  // Perl latex_constructs.pool.ltxml L2591-2604
  // (`low_level_options`: the prefix `\l@ngrel@x` is)
  DefPrimitive!("\\@argdef DefToken [Number]{}", sub[(cs, nargs, body)] {
    let nargs = nargs.value_of();
    let macro_args = convert_latex_args(nargs, None)?;
    def_macro(cs, macro_args, body, Some(low_level_options(nargs)?))?;
  });
  DefPrimitive!("\\@xargdef DefToken [Number][]{}", sub[(cs, nargs, opt, body)] {
    let nargs = nargs.value_of();
    let macro_args = convert_latex_args(nargs, opt)?;
    def_macro(cs, macro_args, body, Some(low_level_options(nargs)?))?;
  });
  // Perl L2597-2602: \@yargdef checks if arg2 equals \tw@ (2) for optional arg type.
  // `convert_latex_args` flags the optional parameter `testopt` (a futurelet
  // peek): exact for the `\@xargdef` path; the `\\cs` latex.ltx:1254-1257
  // builds here is a plain delimited `[#1]` macro that never peeks, but it is
  // never met in a number scan before its outer macro runs, so the flag is inert.
  DefPrimitive!("\\@yargdef DefToken DefToken {}{}", sub[(cs, type_tok, nargs_toks, body)] {
    let nargs_str = nargs_toks.to_string();
    let nargs: i64 = nargs_str.trim().parse().unwrap_or(0);
    let has_optional = type_tok.with_str(|s| s.contains('2'))
      || x_equals(&type_tok, &T_CS!("\\tw@"));
    let opt = if has_optional { Some(Tokens!()) } else { None };
    let macro_args = convert_latex_args(nargs, opt)?;
    def_macro(cs, macro_args, body, Some(low_level_options(nargs)?))?;
  });
  DefPrimitive!("\\@reargdef DefToken [Number]{}", sub[(cs, nargs, body)] {
    let nargs = nargs.value_of();
    let macro_args = convert_latex_args(nargs, None)?;
    def_macro(cs, macro_args, body, Some(low_level_options(nargs)?))?;
  });

  // `DefToken`, but `\provide@command#1` drops its whole argument with the definition where the name is taken, and asks
  // that of `\@car#1?\@nil` (latex.ltx:1343-1349): `{onlinecite}`, without a backslash, is `\o` (cond-mat0403286).
  DefParameterType!(ProvidedToken, sub[_inner, _extra] {
    let mut next = read_non_space()?;
    let mut outermost = true;
    while next.is_some_and(|t| t.group_step() == 1) {
      let group = read_balanced(ExpansionLevel::Off, false, false)?;
      let first = group.unlist_ref().iter().find(|t| !is_space_or_implicit_space(t)).copied();
      if first.is_none_or(|t| outermost && character_names_a_command(&t)) {
        next = first;
        break;
      }
      outermost = false;
      unread(group);
      next = read_non_space()?;
    }
    if next.is_none() {
      Error!("expected", "DefToken", "Expected a DefToken parameter, found nothing.");
    }
    Ok(next.map_or(ArgWrap::None, ArgWrap::Token))
  },
  predigest => sub[arg]{ Ok(arg.undigested()) });

  DefPrimitive!("\\provide@command ProvidedToken [Number][]{}",
  sub[(cs, nargs, opt, body)] {
    let (star, protected) = end_declarator_read(opt.is_some())?;
    // Use `is_definable_latex_to_provide` (honors the `:autoload` flag) rather than the bare
    // `IsDefinable!`, for the same reason as `\newcommand`/`\newenvironment`: an
    // autoload TRIGGER (e.g. `\align`→amsmath from `def_autoload`) appears defined
    // but is genuinely undefined in Perl (its `DefAutoload` lives in OmniBus, not
    // loaded for typical papers), so `\providecommand{\align}{…}` must DEFINE it
    // there. See [[project_newenvironment_autoload_clobber]].
    // (a semantic command OmniBus guessed and locked is the class's own, which `\providecommand` defers to: the
    // document's `\providecommand{\keywords}` keeps it, user ruling 2026-10-01, where its `\newcommand` replaces it)
    let locked_guess = fallback_meaning_origin(&cs) == Some(definition::origin::DefinitionOrigin::Fallback)
      && lookup_bool(&s!("{}:locked", cs.to_string()));
    // (a paper's longtable copy keeps its own `{longtable}`: `state::copy_provides_environment_yields`)
    // (latex.ltx:1343-1349 asks about an active character's control symbol: `\providecommand~` leaves `~` alone, as
    // `\~` is defined, and `\providecommand<8E>` defines the byte)
    let definable = match active_character_latex_name(&cs) {
      Some(name) => !is_defined_token(&name),
      None if character_names_a_command(&cs) => false,
      None => {
        is_definable_latex_to_provide(&cs)?.0
          || title_page_reading::no_title_block_here(&cs)
          || copy_provides_environment_yields(&cs)
          || signature_routed_mark_yields(&cs)
      },
    };
    // (latex.ltx:1343-1349 ends in `\new@command`, which uses up a grant, or in `\renew@command\reserved@a`)
    if current_ifdefinable() == Definability::Own && !definable {
      restore_kernel_ifdefinable();
    }
    // (one that would loop under 2.09 compatibility is dropped silently, as LaTeX keeps a defined command silently)
    if !locked_guess && definable && compatibility_redefinition_loops(&cs, &body).is_none() {
      let nargs = nargs.value_of();
      let cs_args = optional_command_args(&cs, nargs, opt, &body, star)?;
      def_macro(cs, cs_args, body, Some(declared_options(star, protected, nargs > 0)))?;
    }
  });

  // (latex.ltx:1385-1395, :1412-1429: with `{\baselinestretch{2}}` for the name, `\edef#1{…}` is `\edef\baselinestretch{2}`,
  // and the command declared is `\csname baselinestretch{2} \endcsname`, whose body is the next argument:
  // cond-mat0605013, 0707.2513, 0812.1125, physics0310057)
  DefPrimitive!("\\declare@robustcommand {}", sub[(name)] {
    // (an active character goes another way, :1391)
    let mut parts = name.unlist_ref().iter().skip_while(|t| t.defined_as(&T_SPACE!()));
    let defines = parts.next().is_some_and(|t| t.is_active_or_cs() && active_character_latex_name(t).is_none())
      && parts.any(|t| t.group_step() > 0);
    let mut declaration;
    if defines {
      let inner = T_CS!(s!("{name} "));
      declaration = vec![T_CS!("\\edef")];
      declaration.extend(name.unlist());
      declaration.extend([T_CS!("\\renew@command"), inner]);
    } else {
      declaration = vec![T_CS!("\\lx@declare@robustcommand"), T_BEGIN!()];
      declaration.extend(name.unlist());
      declaration.push(T_END!());
    }
    unread(Tokens::new(declaration));
  });
  // Crazy; define \cs in terms of \cs[space] !!!
  DefPrimitive!("\\lx@declare@robustcommand DefToken [Number][]{}",
  sub[(cs,nargs,opt,body)] {
    let (star, _) = end_declarator_read(opt.is_some())?;
    restore_kernel_ifdefinable();
    let nargs = nargs.value_of();
    // (the inner `\cs␣` is `\@protected@testopt\cs␣\\cs␣{<default>}`, :1412-1428)
    let cs_args = if cs.get_catcode() == Catcode::CS {
      optional_command_args(&T_CS!(cs.with_str(|cstr| s!("{cstr} "))), nargs, opt, &body, star)?
    } else {
      convert_latex_args(nargs, opt)?
    };
    // (a stand-in's copy's `\DeclareRobustCommand\maketitle`, as its `\renewcommand`: its title page's body, not the
    // robust wrapper's `\protect\maketitle␣`, `copy_title_page_prints`)
    note_copy_provides_title_page(&cs, &body);
    // (the options are the inner `\cs␣`'s; the wrapper `\cs` is a plain `\def`, :1412-1428)
    let options = ExpandableOptions { robust: true, ..declared_options(star, false, nargs > 0) };
    def_macro(cs, cs_args, body, Some(options))?;
  });

  DefPrimitive!("\\MakeRobust DefToken", sub[(cs)] {
    // only if defined but not yet robust
    if LookupDefinition!(&cs).is_some() && LookupDefinition!(&robust_inner_name(&cs)).is_none() {
      make_robust(cs)?;
    }
  });

  // \CheckCommand validates but doesn't define — absorb and ignore args
  def_primitive_noop("\\CheckCommand OptionalMatch:* SkipSpaces DefToken [Number][]{}")?;
  // Font encoding subset declaration — ignored in our context
  def_primitive_noop("\\DeclareEncodingSubset{}{}{}")?;

  //------------------------------------------------------------
  // The following commands define encoding-specific expansions
  // or glyphs.  The control-sequence is defined to use the expansion for
  // the current encoding, if any, or the default expansion (for encoding "?").
  // We don't want to redefine control-sequence if it already has a definition:
  // It may be that we've already defined it to expand into the above conditional.
  // But more importantly, we don't want to override a hand-written definition (if any).
  // Perl latex_constructs.pool.ltxml:2588-2591/2602-2605: the bare command
  // is the CALL-TIME encoding dispatcher (`\<cf@encoding>\cs`, else `\?\cs`),
  // exactly as `\DeclareTextSymbol` below installs it. The port froze the bare
  // command to the FIRST encoding body instead, so lgrenc.def:278's
  // `\ProvideTextCommand{\textbetasymbol}{LGR}{\LGR@TextSymbolUnavailable…}`
  // stuck and textalpha's later `normalize-symbols` override of
  // `\LGR\textbetasymbol` never reached it: "character beta symbol not
  // available" ×~200 across the greek-fontenc manuals (char-list,
  // hyperref-with-greek, alphabeta-doc). Guard:
  // `perfect_kernel_batch54::provide_text_command_dispatches_on_encoding`.
  // `\fi`-free: the chosen command must see its ARGUMENT next. With Perl's
  // `…\else\csname…\endcsname\fi` shape an argument-taking text command
  // (`\accperispomeni{a}`) read the `\fi` as its argument and the real
  // `{a}` followed the mark ("͂α" — the mark BEFORE the letter).
  // Perl keeps an existing bare definition (a hand-written macro must win,
  // and the kernel's Unicode glyph primitives `\textdegree` … beat a fontmap
  // slot lookup — the whole 30_encoding family depends on that); real
  // `\DeclareTextCommand` always redefines. One carve-out: a CONTROL SYMBOL
  // (`\<`, `\>`) that is a non-expandable primitive gives way —
  // textalpha.sty:187-188 declares the breathings on `\<`/`\>`, and `\>` is
  // otherwise the math `\mskip` primitive, which in text turned
  // `\>'\textalpha` into a space + `'`.
  fn text_command_may_define(cs: &Token) -> Result<bool> {
    let is_control_symbol =
      cs.with_str(|s| s.len() == 2 && !s.ends_with(|c: char| c.is_alphabetic()));
    // (a robust primitive is one too: tipa's `\;`)
    let named = robust_inner(cs).unwrap_or(*cs);
    Ok(match lookup_definition(&named)? {
      None => true,
      Some(defn) => is_control_symbol && !defn.is_expandable(),
    })
  }
  // The way out of `def_text_command_dispatcher`'s body where `\protect` is not typesetting's: the command itself.
  TeX!(r"\long\def\lx@text@command@waits#1\fi#2\fi{\fi\noexpand#1}");
  //------------------------------------------------------------
  // `locked => true` on the `\Declare...`/`\Provide...` text primitives
  // below: a raw-loaded package may `\def\DeclareTextSymbol{...}` to
  // route through its own TeX-level dispatch (e.g. mathtext.sty's
  // `\DeclareTextMathSymbol` chain). When the package's chain depends
  // on LaTeX kernel internals we don't fully implement
  // (`\@changed@tmcmd`, `\@tmchar@`, `\csname\cf@encoding\string<cs>
  // \endcsname → \chardef` resolution), the override produces an
  // unbounded macro-expansion loop. Perl LaTeXML has no binding for
  // mathtext.sty and skips it entirely (`Warning:missing_file`); we
  // raw-load instead (default `INCLUDE_STYLES=true` + ar5iv
  // parity), so the override fires and breaks. Locking keeps our
  // primitive in place even under raw-load; the package's `\def` is
  // logged as Info:ignore and skipped. Witness: paper 2305.16331 +
  // `\u\i` under `mathtext + T2A`.
  DefPrimitive!("\\DeclareTextCommand DefToken {}[Number][]{}",
  sub[(cs, encoding, nargs, opts, expansion)] {
    let cs_str = cs.to_string();
    let nargs = nargs.value_of();
    let encoding_str = Expand!(encoding).to_string();
    let ecs = T_CS!(s!("\\{encoding_str}{cs_str}"));
    if let Some(glyph) = bound_text_symbol(&cs_str).filter(|_| reading_encoding_file(&encoding_str)) {
      let_i(&ecs, &glyph, None);
    } else {
      // (a `\newcommand`, latex.ltx:9826; `\ProvideTextCommand` a `\providecommand`, :9828)
      let ecs_args = convert_latex_args(nargs, opts)?;
      def_macro(ecs, ecs_args, expansion, Some(declared_options(false, false, nargs > 0)))?;
    }
    if text_command_may_define(&cs)? {
      def_text_command_dispatcher(&cs, false)?;
    }
  }, locked => true);

  DefMacro!(
    "\\DeclareTextCommandDefault DefToken",
    "\\DeclareTextCommand{#1}{?}"
  );

  DefPrimitive!("\\ProvideTextCommand DefToken {}[Number][]{}",
  sub[(cs, encoding, nargs, opts, expansion)] {
    let cs_str = cs.to_string();
    let nargs = nargs.value_of();
    let encoding_str = Expand!(encoding).to_string();
    let ecs = T_CS!(s!("\\{encoding_str}{cs_str}"));
    if !IsDefined!(&ecs) { // If not already defined...
      if let Some(glyph) = bound_text_symbol(&cs_str).filter(|_| reading_encoding_file(&encoding_str)) {
        let_i(&ecs, &glyph, None);
      } else {
        let ecs_args = convert_latex_args(nargs, opts.clone())?;
        def_macro(ecs, ecs_args, expansion.clone(), Some(declared_options(false, false, nargs > 0)))?;
      }
    }
    if IsDefinable!(&cs) || text_command_may_define(&cs)? {
      def_text_command_dispatcher(&cs, false)?;
    }
  }, locked => true);

  DefMacro!(
    "\\ProvideTextCommandDefault DefToken",
    "\\ProvideTextCommand{#1}{?}"
  );

  // #------------------------------------------------------------

  // The body of a text symbol declared in an encoding that has no font map (below): the glyph is unknown, so the
  // symbol prints nothing, and says so once per symbol, naming the encoding.
  // An encoding with a map whose slot holds no character (tipa's T3 `\texthooktop`, slot 35: t3_fontmap.rs) says that.
  DefMacro!("\\lx@unmapped@text@symbol{}{}", sub[(encoding, cs)] {
    let encoding = encoding.to_string();
    let cs = cs.to_string();
    if !already_reported(&s!("unmapped_text_symbol_{encoding}{cs}")) {
      let reason = if load_font_map(&encoding).is_none() { "has no font map" } else { "has no Unicode glyph for it" };
      Warn!("missing_font_encoding", encoding,
        s!("Font encoding {encoding} {reason}: the text symbol {cs} has no glyph and is dropped"));
    }
    Tokens!()
  });
  DefPrimitive!("\\DeclareTextSymbol DefToken {}{Number}", sub[(cs, encoding, code)] {
    // Perl `latex_constructs.pool.ltxml:2671-2682`:
    //   if (isDefinableLaTeX($cs)) {
    //     DefMacroI($cs, undef,
    //       '\expandafter\ifx\csname\cf@encoding\string'.$css.'\endcsname\relax
    //          \csname?\string'.$css.'\endcsname
    //        \else\csname\cf@encoding\string'.$css.'\endcsname\fi');
    //   }
    //   my $ecs = T_CS('\\'.$encoding.$css);
    //   $STATE->installDefinition(CharDef->new($ecs, 'restricted_horizontal', $code, $encoding));
    //
    // The bare `\cs` is ALWAYS defined as a dispatch-chain macro that
    // resolves to `\<encoding>\cs` via `\csname`. The encoding-specific
    // `\<encoding>\cs` carries the actual glyph (as a CharDef in Perl;
    // as a `PrimitiveBody::String` primitive here — both produce a
    // single char on invocation).
    //
    // Witness for why this matters: paper 2305.16331 + mathtext.sty +
    // `\u\i` under T2A. mathtext.sty raw-loads and `\def\DeclareTextSymbol`
    // redefines our handler. T2A's `\DeclareTextSymbol{\i}{T2A}{25}` then
    // runs mathtext's chain (`\DeclareTextMathSymbol`), which redefines
    // `\i` to `\T2A-tmcmd \i \T2A\i \T2Amath\i`. That chain bottoms out
    // at `\csname\cf@encoding\string\i\endcsname = \T2A\i` — but only if
    // `\T2A\i` is a real definition. The prior happy-path bypassed both
    // the macro chain AND assumed `\i` would never be re-routed; under
    // mathtext's override `\i`'s chain looped, growing pushback past
    // the 4 GiB OOM boundary. With this Perl-faithful chain in place,
    // mathtext's override produces an equivalent chain that terminates
    // at the same `\T2A\i` primitive.
    // The slot decodes through [`decode_slot`].
    let cs_str = cs.to_string();
    let encoding_str = Expand!(encoding).to_string();
    let ecs = T_CS!(s!("\\{encoding_str}{cs_str}"));
    // `decode_str`, not `decode`: a fontmap slot may hold MORE than one
    // character. Perl's `FontDecode` returns the whole string
    // (`$$map[$code]`), and Rust splits that across a single-`char` array plus
    // the `_fontmap_multichar` side table — which only `decode_str` consults,
    // along with T1's `SS` and the NBSP-prefixed combining accents. Decoding
    // with `decode` silently dropped the second character: T2B slot 128 came
    // out as `Ӷ` (U+04F6) instead of `Ӷ̶` (U+04F6 U+0336), i.e. a DIFFERENT
    // letter with its stroke removed, where Perl keeps the pair.
    if let Some(replacement_value) = decode_slot(code.value_of(), &encoding_str)
      .map(|decoded| cyrillic_letter_in_latin_slot(&cs_str, decoded))
    {
      // Encoding-specific carries the actual glyph.
      def_primitive(ecs, None, Some(PrimitiveBody::String(replacement_value)),
        PrimitiveOptions::default())?;
    } else if let Some(glyph) = bound_text_symbol(&cs_str) {
      // Can't decode a bound symbol's slot: the binding's glyph.
      let_i(&ecs, &glyph, None);
    } else if let Some(glyph) = unmapped_symbol_glyph(&encoding_str, &cs_str) {
      // `\IL2\i`, which babel's czech dispatches to, is ı (1603.06013 Vetrík, 1402.1582).
      def_primitive(ecs, None, Some(PrimitiveBody::String(glyph)), PrimitiveOptions::default())?;
    } else if IsDefinable!(&ecs) {
      // Can't decode: install no-op fallback so downstream chains find
      // *something* to resolve to. Witness arXiv:1802.05444 / tipa T3.
      // The symbol is lost where it is used — in an encoding with no font map
      // at all, or at a slot its map has no character for (tipa's T3 hooktop,
      // slot 35) — and says so, naming the encoding (`\lx@unmapped@text@symbol`;
      // X2's `\cyrje` vanished silently before the X2 map, 77s). A Token body,
      // not a closure, so a format dump keeps it.
      let mut body = vec![T_CS!("\\lx@unmapped@text@symbol"), T_BEGIN!()];
      body.extend(Explode!(&encoding_str));
      body.extend([T_END!(), T_BEGIN!()]);
      body.extend(Explode!(&cs_str));
      body.push(T_END!());
      DefMacro!(ecs, None, Tokens::new(body));
    }
    // Bare `\cs` always becomes a dispatch chain (matches Perl).
    if IsDefinable!(&cs) {
      def_text_command_dispatcher(&cs, false)?;
    }
  }, locked => true);

  // Perl `latex_constructs.pool.ltxml:2684-2688`:
  //   DefPrimitive('\DeclareTextSymbolDefault DefToken {}', sub {
  //     my ($stomach, $cs, $encoding) = @_;
  //     $encoding = ToString(Expand($encoding));
  //     DefMacroI(T_CS('\?' . ToString($cs)), undef,
  //               T_CS('\' . $encoding . ToString($cs))); });
  //
  // Registers the `\?<cs>` → `\<encoding><cs>` alias used by the
  // `DeclareTextSymbol` fallback (line 5662 above). Without this side
  // effect, tipa-style `\DeclareTextSymbolDefault\textrhookrevepsilon{T3}`
  // leaves `\textrhookrevepsilon` undefined for any encoding other than
  // T3, so a paper that loads tipa but is typeset in T1 errors.
  DefPrimitive!("\\DeclareTextSymbolDefault DefToken {}", sub[(cs, encoding)] {
    let cs_str = cs.to_string();
    let encoding_str = Expand!(encoding).to_string();
    // ltoutenc.dtx: `\DeclareTextSymbolDefault{\cs}{enc}` is
    // `\DeclareTextCommandDefault{\cs}{\UseTextSymbol{enc}\cs}` — the symbol
    // is typeset IN that encoding. Perl's bare `\<enc>\cs` alias only works
    // for numeric-slot symbols; lgrenc.def:190 `\DeclareTextCommand{\textsigma}
    // {LGR}{s\noboundary}` needs the LGR fontmap active or it prints a Latin
    // `s` (textalpha under T1; witnesses arXiv:2603.02703, 2604.09141).
    let alias_cs = T_CS!(s!("\\?{cs_str}"));
    DefMacro!(alias_cs, None, Some(s!("\\UseTextSymbol{{{encoding_str}}}{{{cs_str}}}").into()));
  }, locked => true);

  //------------------------------------------------------------
  // `\DeclareTextAccent{\cs}{enc}{slot}` — Perl ignores it (Base_Utility
  // `ignoredDefinition`), which left greek-fontenc's breathings and accents
  // (lgrenc.def:439-470 `\accdasia`, `\accperispomeni`, …) undefined:
  // teubner.sty:165 `\let\~\accperispomeni` then made `\~` itself undefined
  // (teubner-doc 1→87), textalpha's breathings `\<`/`\>` errored. OXIDIZED_DESIGN
  // #184: the encoding-specific command appends the COMBINING mark(s) the
  // slot's standalone glyph stands for (the kernel's own accent combiner map,
  // plus the Greek diacritics table below); the bare command becomes the
  // encoding dispatcher. A bare command that already exists (the kernel
  // accents `\'`, `\"`, `\~` …, `\DefAccent`'d natively) is left alone, as is
  // its encoding-specific slot, so the native accent path with its dotless-i
  // and typewriter rules stays in charge. Guard:
  // `perfect_kernel_batch54::declare_text_accent_defines_greek_diacritics`.
  // latex.ltx:9903-9904 keeps the slot argument in the command it defines
  // (`\DeclareTextCommand#1{#2}{\add@accent{#3}}`), for `\accent` to scan at
  // each use: its slot is read here only to find the combining mark, and
  // nothing of it comes back as input (pd1supp.def:5-6 `{\texthookabove}`,
  // `{\textdotbelow}`: amsldoc-vi, OXIDIZED_DESIGN #317).
  // A bare command that is already an encoding dispatcher — this handler's own, from another encoding's file — still
  // gets this encoding's command, as latex.ltx's `\DeclareTextCommand` always defines it: x2enc.def's `\U` came first,
  // so ot2enc.def:47 `\DeclareTextAccent{\U}{OT2}{36}` defined nothing and `\U{i}` (й, its composite at :156) printed
  // и. Guard `perfect_kernel_batch77u::second_encoding_accent_composes`.
  DefPrimitive!("\\DeclareTextAccent DefToken {}{}", sub[(cs, encoding, code)] {
    if IsDefined!(&cs) && text_command_dispatched_name(&cs)?.is_none() {
      // latex.ltx:9848 redefines an accent whatever it was: a class's `\def\`#1{{\accent"12 #1}}` (gtmon_a.cls:134,
      // 0903.4973), „ in T5, gives way to the encoding's, here the native one. `\DeclareTextCommand` shares that line
      // but keeps a class's `\def\d` here (row TEXTCMDREDEF).
      let native = T_CS!(crate::setup_binding_language::accent_inner_name(&cs.to_string()));
      if IsDefined!(&native) {
        def_macro(cs, None, ExpansionBody::Tokens(Tokens!(native)), None)?;
      }
      return Ok(vec![]);
    }
    let (code, _stored_with_the_command) = read_braced(Tokens::new(code.revert()), read_number)?;
    let cs_str = cs.to_string();
    let encoding_str = Expand!(encoding).to_string();
    let ecs = T_CS!(s!("\\{encoding_str}{cs_str}"));
    let standalone = decode_slot(code.value_of(), &encoding_str)
      .map(|sym| with(sym, |s| s.to_string()))
      .unwrap_or_default();
    let combining: Option<&str> = match standalone.as_str() {
      // Greek diacritics (LGR standalone glyph → combining sequence)
      "\u{1FEF}" => Some("\u{0300}"),          // varia
      "\u{1FFD}" | "\u{0384}" => Some("\u{0301}"), // oxia / tonos
      "\u{1FC0}" => Some("\u{0342}"),          // perispomeni
      "\u{00A8}" => Some("\u{0308}"),          // dialytika
      "\u{1FBF}" | "\u{2019}" => Some("\u{0313}"), // psili (`>`, slot 62)
      "\u{1FFE}" | "\u{201B}" => Some("\u{0314}"), // dasia (`<`, slot 60)
      "\u{1FCE}" => Some("\u{0313}\u{0301}"), // psili oxia
      "\u{1FCD}" => Some("\u{0313}\u{0300}"), // psili varia
      "\u{1FCF}" => Some("\u{0313}\u{0342}"), // psili perispomeni
      "\u{1FDE}" => Some("\u{0314}\u{0301}"), // dasia oxia
      "\u{1FDD}" => Some("\u{0314}\u{0300}"), // dasia varia
      "\u{1FDF}" => Some("\u{0314}\u{0342}"), // dasia perispomeni
      "\u{0385}" | "\u{1FEE}" => Some("\u{0308}\u{0301}"), // dialytika tonos / oxia
      "\u{1FED}" => Some("\u{0308}\u{0300}"), // dialytika varia
      "\u{1FC1}" => Some("\u{0308}\u{0342}"), // dialytika perispomeni
      "\u{02D8}" => Some("\u{0306}"),          // vrachy (breve)
      "\u{00AF}" => Some("\u{0304}"),          // macron
      "\u{2036}" => Some("\u{030F}"),          // double grave (T2A/X2 `\C`, slot 19: t2aenc.def, x2enc.def)
      _ => None,
    };
    // A slot whose glyph is itself a combining mark (T4's `\G` 159, `\U` 188, `\I` 191: fc.rme Appendix D) decodes
    // as the mark on a no-break space (`decode_str`): the mark is the accent.
    let marked = standalone
      .strip_prefix('\u{00A0}')
      .filter(|marks| !marks.is_empty() && marks.chars().all(font::is_combining_mark));
    let combining: Option<String> = combining.or(marked).map(str::to_owned).or_else(|| {
      lookup_mapping("accent_combiner_above", &standalone)
        .or_else(|| lookup_mapping("accent_combiner_below", &standalone))
        .map(|v| v.to_string())
    });
    let marks = match combining {
      Some(marks) => marks,
      None => {
        Info!("unexpected", "DeclareTextAccent",
          s!("No combining form for accent {cs_str} in {encoding_str} (slot {}); it is dropped", code.value_of()));
        String::new()
      },
    };
    let body = mouth::tokenize_internal(TeXString::assembled(s!("#1{marks}")));
    def_macro(ecs, parse_parameters("{}", &ecs, true)?, ExpansionBody::Tokens(body), None)?;
    def_text_command_dispatcher(&cs, false)?;
  }, locked => true);
  // latex.ltx:9985-9986: the default of a text accent is the accent of its encoding, `\?\cs` →
  // `\UseTextAccent{<enc>}\cs` (Perl latex_base.pool.ltxml:361-362 ignores it, so `\?\cs` stayed undefined and an
  // encoding's accent used in another — tipa.sty:289 `\DeclareTextAccentDefault\textsubring{T3}`, `\textsubring{n}` in
  // T1 text — printed the bare letter: n where pdflatex sets n̥). OXIDIZED_DESIGN_DIVERGENCES #781; guard
  // `perfect_kernel_batch77x::t3_accent_outside_t3_text`.
  DefMacro!("\\DeclareTextAccentDefault{}{}", "\\DeclareTextCommandDefault#1{\\UseTextAccent{#2}#1}",
    locked => true);

  // TL2023+ kernel per-codepoint case-mapping declarations (ltmiscen:
  // `\DeclareUppercaseMapping{"0390}{\accdialytikatonos{\textiota}}` etc.)
  // — fine-tuning hints for `\MakeUppercase`/`\MakeLowercase`. LaTeXML
  // does Unicode-aware casing internally, so these are ignored exactly
  // like the `DeclareText*` font-slot family above (Perl has no handler
  // either — candidate upstream). The override matters beyond fidelity:
  // the kernel's own definitions ARE captured in the latex dump, so
  // without a native handler here the `\ifdefined` guards in e.g.
  // greek-fontenc's `lgrenc.def` pass and the raw expl3 kernel bodies
  // execute — hitting the raw-load expl3 catcode gap
  // (docs/archive/EXPL3_CATCODE_GAP_2026-06-08.md) and spraying `Script _` +
  // undefined-accent errors at load time (witness: 81_babel greek_test
  // on TL2026, 87 errors → 0). Constructs load AFTER the dump applies
  // (strict-LoadFormat order), so these natively supersede the dumped
  // kernel macros. Args are read unexpanded, which also keeps babel's
  // active `"` shorthand inert inside the `{"03B0}` codepoint groups. The
  // kernel's signature is `o m m` (latex.ltx:22402-22416, a locale first):
  // read as two arguments, polyglossia's `\DeclareUppercaseMapping[la-x-classic]
  // {`u}{V}` (gloss-latin.ldf:41-50; babel-latin latin.ldf:110-123) typeset
  // "a-x-classic]‘uV" eight times before the text (RUST-ONLY; Perl runs the
  // dumped kernel definition). No box, as the kernel's macros leave none.
  DefPrimitive!("\\DeclareUppercaseMapping[]{}{}", {}, locked => true);
  DefPrimitive!("\\DeclareLowercaseMapping[]{}{}", {}, locked => true);
  DefPrimitive!("\\DeclareTitlecaseMapping[]{}{}", {}, locked => true);

  // Robust as latex.ltx:10490 declares it (Perl latex_constructs.pool.ltxml:2637
  // a plain macro); see the NFSS switches in sect13.
  DefMacro!("\\fontencoding{}", "\\lx@fontencoding{#1}", robust => true);
  // Perl `latex_constructs.pool.ltxml:27-28`:
  //   DefMacroI('\f@encoding',  undef, sub { ExplodeText(LookupValue('font')->getEncoding); });
  //   DefMacroI('\cf@encoding', undef, sub { ExplodeText(LookupValue('font')->getEncoding); });
  // Perl's `undef->getEncoding` and `ExplodeText(undef)` both quietly degrade
  // to empty output instead of crashing; Rust must mirror that. Earlier code
  // chained `.unwrap().get_encoding().unwrap()`, which panicked on text-only
  // CSes used in math mode (e.g. `\i`, sandbox papers 0802.1100, 0811.2815,
  // 0901.4716, 0904.1706, 0905.1491).
  //
  // BUT a plain `.unwrap_or_default()` (→ "") on a live-font-with-no-encoding
  // diverges from Perl: a real Perl Font ALWAYS carries an encoding
  // (`Common/Font.pm:331` `encoding => $enc || 'OT1'`, `$DEFENCODING='OT1'`),
  // so `LookupValue('font')->getEncoding` is never empty when a font exists.
  // Rust's `Font::math_default()` deliberately leaves `encoding: None`
  // (font.rs:588 — char decoding differs), so the empty fallback leaked an
  // empty encoding name into the `\@changed@cmd`/`\@current@cmd` glyph lookup
  // `\csname\cf@encoding\string<cs>\endcsname` whenever a text-symbol CS
  // (`\i`, `\j`, accents) was expanded under the math font: "" builds the
  // bogus CS named "<cs>" (undefined) instead of the real `\<enc>\<cs>` glyph.
  // Mirror Perl: font present → its encoding, or OT1 when its slot is None
  // (Perl's always-OT1 default); no font at all → "" (Perl `undef->getEncoding`).
  //
  // NOTE: this does NOT fix the SHARED hyperref hang on 2004.08143
  // (`pdfauthor={…Mar{\'\i}n…}`) — there the font encoding is "ASCII" (set by
  // `beginSemiverbatim`), not None, so the OT1 fallback never triggers; that
  // loop reproduces in Perl too (see docs/parity/KNOWN_PERL_ERRORS.md, "text-symbol
  // CS in a Semiverbatim option").
  // After `\fontencoding` of an encoding without a map, which the font decodes as OT1 (`\lx@fontencoding`,
  // tex_fonts.rs), the encoding named: latex.ltx:10490 `\fontencoding` sets `\f@encoding` to its argument, and
  // `\try@load@fontshape` reads it (`\fontencoding{U}\fontfamily{msa}`, amsart.cls:380; OXIDIZED_DESIGN_DIVERGENCES
  // #645). Only while the font is still OT1: a later switch to a mapped encoding says that one.
  // `\cf@encoding`, the encoding of the font in use (:10515 `\let\cf@encoding\f@encoding`), names it too, so a text
  // command finds the definition its encoding gave it (`\DeclareTextCommand{\cs}{IL2}`) in a note as in the body.
  fn encoding_in_force() -> String {
    let encoding = LookupFont!()
      .map(|f| f
        .get_encoding()
        .map(|e| e.to_string())
        .unwrap_or_else(|| "OT1".to_string()))
      .unwrap_or_default();
    let unmapped = lookup_string_from_sym(pin!("lx@fontencoding@unmapped"));
    if encoding == "OT1" && !unmapped.is_empty() { unmapped } else { encoding }
  }
  DefMacro!("\\f@encoding", { ExplodeText!(encoding_in_force()) });
  DefMacro!("\\cf@encoding", { ExplodeText!(encoding_in_force()) });

  // #------------------------------------------------------------
  // ltoutenc.dtx `\@text@composite`: an accent applied to a declared
  // argument uses the composite instead of the generic mark — lgrenc.def:530-700
  // (`\DeclareTextComposite{\accdasia}{LGR}{a}{129}`,
  // `\DeclareTextCompositeCommand{\>}{LGR}{'}{\accpsilioxia}` from
  // textalpha.sty:189-194). Perl ignores both; the accent bodies installed by
  // `\DeclareTextAccent` above consult the composite first (OXIDIZED_DESIGN
  // #184). Keys and wrapper take the kernel's shape, so the composites the
  // format dumped (t1enc.def, ot1enc.def: `\\T1\'-a`) and the ones read at run
  // time are one set, and code that inspects a wrapper recognises ours:
  // * the key is latex.ltx:9933-9934 `\csname\string\<enc>\cs-\string<first
  //   token>\endcsname` (the name starts with a backslash);
  // * the first composite declared for a plain `\<enc>\cs` wraps it as
  //   latex.ltx:9925-9932 does, `\<enc>\cs #1` → `\@text@composite\<enc>\cs
  //   #1\@empty\@text@composite{<old body>{#1}}` (:9938-9947 look the key up
  //   from the argument's first token and drop the rest when it exists); the
  //   old body moves to `\<enc>\cs@orig` (it may be a closure). tuenc.def:136-145
  //   `\extract@default@composite` recognises only this head: behind the
  //   former `\expandafter\ifx…` wrapper it took the whole wrapper as the
  //   default, so `\DeclareUnicodeComposite{\'}{\i}{"00ED}` fell back to
  //   itself and `\'{\i}` in a font without í (`\iffontchar` false) looped
  //   (PushbackLimit; lualatex ı́). Guard:
  //   `greek_text::unicode_composite_default_is_the_accent`.
  // Whether `\<enc>\cs` is a wrapper: latex.ltx:9923-9924 tests the CURRENT
  // definition (`\@car` of it is `\@text@composite`), not whether it was ever
  // wrapped. A `\DeclareTextCommand` re-declaration makes it plain again, and
  // the next composite re-wraps it: textalpha.sty inputs tuenc-greek.def after
  // babel-greek's greek.ldf did, and the second read of greek-fontenc.def:464
  // re-declares `\TU\LGR@hiatus`; left plain, the uppercase of `\>` + grave +
  // `\textalpha` printed the grave as ‘ (‘Α, lualatex Α; greek-fontenc
  // hyperref-with-greek). Guard: `greek_text::redeclared_text_command_is_rewrapped`.
  fn is_composite_wrapper(ecs: &Token) -> Result<bool> {
    let head = T_CS!("\\@text@composite");
    Ok(match lookup_definition(ecs)? {
      Some(defn) => matches!(defn.get_expansion(),
        Some(ExpansionBody::Tokens(body)) if body.unlist_ref().first() == Some(&head)),
      None => false,
    })
  }
  /// (`cs`: the command as written, for `\DeclareTextCommand`)
  fn wrap_text_command_for_composites(encoding_str: &str, cs_str: &str, cs: &Tokens) -> Result<()> {
    let ecs = T_CS!(s!("\\{encoding_str}{cs_str}"));
    let orig = T_CS!(s!("\\{encoding_str}{cs_str}@orig"));
    if !IsDefined!(&ecs) && !IsDefined!(&T_CS!(s!("\\?{cs_str}"))) {
      // latex.ltx:9917-9922: a command the encoding does not declare is declared, an error for any other argument. Not over
      // a default: the LuaTeX profile declares tuenc's accents as defaults (latexml_sty `\DeclareUnicodeAccent`).
      let mut declaration = vec![T_CS!("\\DeclareTextCommand")];
      declaration.extend(cs.unlist_ref());
      declaration.push(T_BEGIN!());
      declaration.extend(Explode!(encoding_str));
      declaration.extend([T_END!(), T_BEGIN!(), T_CS!("\\@latex@error"), T_BEGIN!()]);
      declaration.extend(ExplodeText!("Text composite "));
      declaration.push(T_CS!("\\string"));
      declaration.extend(cs.unlist_ref());
      declaration.extend(ExplodeText!(s!(" undeclared in encoding {encoding_str}")));
      declaration.extend([T_END!(), T_CS!("\\@eha"), T_END!()]);
      digest(Tokens::new(declaration))?;
    }
    if !IsDefined!(&ecs) || is_composite_wrapper(&ecs)? {
      return Ok(());
    }
    Let!(orig, ecs);
    let mut body = vec![T_CS!("\\@text@composite"), ecs];
    body.extend(mouth::tokenize_internal(TeXString::assembled(s!("#1\\@empty\\@text@composite{{"))).unlist());
    body.push(orig);
    body.extend(mouth::tokenize_internal(TeXString::assembled(s!("{{#1}}}}"))).unlist());
    def_macro(
      ecs,
      parse_parameters("{}", &ecs, true)?,
      ExpansionBody::Tokens(Tokens::new(body)),
      None,
    )?;
    Ok(())
  }
  /// latex.ltx:9933-9934: the composite key for `\<enc>\cs` and the argument
  /// `ch`, `\csname\string\<enc>\cs-\string<ch>\@empty\endcsname` — for an
  /// empty `ch` the `\string` falls on `\@empty` (tuenc-greek.def:174
  /// `\DeclareUnicodeComposite{\acctonos}{}{"0384}` is `\TU\acctonos-\@empty`, the
  /// key `\acctonos{}` finds).
  fn text_composite_key(encoding_str: &str, cs_str: &str, ch: &Tokens) -> Token {
    let ch_str = if ch.is_empty() { s!("\\@empty") } else { ch.to_string() };
    T_CS!(s!("\\\\{encoding_str}{cs_str}-{ch_str}"))
  }
  DefPrimitive!("\\DeclareTextComposite DefToken {} Undigested {Number}", sub[(cs, encoding, ch, code)] {
    let encoding_str = Expand!(encoding).to_string();
    let cs_str = cs.to_string();
    let key = text_composite_key(&encoding_str, &cs_str, &ch);
    if let Some(glyph) = decode_slot(code.value_of(), &encoding_str) {
      def_primitive(key, None, Some(PrimitiveBody::String(glyph)), PrimitiveOptions::default())?;
      wrap_text_command_for_composites(&encoding_str, &cs_str, &Tokens!(cs))?;
    }
  }, locked => true);
  // The command is an argument whose string is read inside `\csname` (latex.ltx:9914-9916 `\csname#2\string#1\endcsname`),
  // so `\my@acc` names itself where `@` is no letter too. Not `\DeclareTextComposite`, which passes it on without
  // braces (:9949-9956): TeX errs there.
  DefPrimitive!("\\DeclareTextCompositeCommand {}{} Undigested Undigested", sub[(cs, encoding, ch, cmd)] {
    let encoding_str = Expand!(encoding).to_string();
    let mut in_csname = vec![T_CS!("\\string")];
    in_csname.extend(cs.unlist_ref());
    let cs_str = do_expand(Tokens::new(in_csname))?.to_string();
    let key = text_composite_key(&encoding_str, &cs_str, &ch);
    def_macro(key, None, ExpansionBody::Tokens(cmd), None)?;
    wrap_text_command_for_composites(&encoding_str, &cs_str, &cs)?;
  }, locked => true);

  def_primitive_noop("\\UndeclareTextCommand{}{}")?;
  // Perl `latex_constructs.pool.ltxml:2642`:
  //   DefMacro('\UseTextSymbol{}{}', '{\fontencoding{#1}#2}');
  //
  // Perl's body verbatim is `{\fontencoding{#1}#2}`, and that shape CANNOT
  // TERMINATE when it is reached from a pure-expansion collect loop: `{` and
  // `\fontencoding` are non-expandable, so the loop gathers them without
  // executing, the font encoding never changes, and the inner `#2` re-enters
  // `\@changed@cmd` under the same encoding — forever.
  //
  // The live trigger is `beginSemiverbatim` (Perl `State.pm:597`, faithfully
  // ported at `state.rs:2691`) merging `encoding => 'ASCII'` — a stay-ASCII
  // neutralization, not a real LaTeX text encoding. So inside a Semiverbatim
  // argument (a `\cite` key, a `\usepackage` option value) `\cf@encoding` is
  // `ASCII`, `\ASCII\i` is undefined, and the `?`-fallback spins.
  //
  // Perl has the SAME looping shape available and simply reaches it less
  // often: measured 2026-07-26 against a format-equipped Perl 0.8.8 built with
  // `cpanm --build-arg formats .`, its own `latex_dump.pool.ltxml` carries
  // `\?\i -> \UseTextSymbol{OT1}\i` (72 `UseTextSymbol` records). So the dump
  // is NOT the differentiator — an earlier draft of this comment claimed it
  // was, and that was wrong. What is measured, on that one Perl install:
  //   * `\usepackage[pdfauthor={Mar{\'\i}n}]{hyperref}` — Perl HANGS (exit 124)
  //     exactly as we did: SHARED, the KNOWN_PERL_ERRORS entry.
  //   * `\cite{garc<U+00ED>a2024key}` under `[OT1]{fontenc}` — Perl converts
  //     cleanly in 0.89 s (`bibrefs="garcía2024key"`) while we looped:
  //     GENUINE-RUST-ONLY. Something in our `\cite`-key read reaches the
  //     encoding dispatch where Perl's does not; that residual delta is not
  //     yet pinned and is worth its own look.
  //
  // Either way the loop is a property of this macro's SHAPE, so fix it here:
  // resolve to the direct glyph — which is precisely what Perl's own
  // `\DeclareTextSymbolDefault` (`latex_constructs.pool.ltxml:2684-2688`,
  // ported above) makes `\?<cs>` expand to — and keep Perl's literal body as
  // the fallback when no such glyph exists. The observable result therefore
  // matches Perl wherever Perl terminates, and terminates where Perl does not.
  //
  // Witness 2606.11784 (`\usepackage[OT1]{fontenc}` + a literal `í` U+00ED in
  // a `\cite` key, mapped onto the text-symbol chain by the `.dfu`):
  // `Fatal:Timeout:PushbackLimit` with no output before, 0 errors / 519 KB
  // after. Also breaks the SHARED hang 2004.08143 — a surpass-Perl reliability
  // win, using the cure KNOWN_PERL_ERRORS "text-symbol CS in a Semiverbatim
  // argument" prescribes.
  // The encoding-specific command runs INSIDE its encoding (ltoutenc.dtx
  // `\UseTextSymbol` = `{\fontencoding{#1}\selectfont #2}`): a
  // `\DeclareTextCommand` body of plain letters (`s\noboundary`) decodes
  // through that fontmap. Resolving the encoding-specific CS directly (not
  // `#2`) keeps the dispatcher from re-entering (the PushbackLimit above).
  // A glyph primitive (`\DeclareTextSymbol`) is returned BARE — a `\cite`
  // key or hyperref option is read as Semiverbatim, where a group would not
  // be executed (fixture encoding/textsymbol_semiverbatim, 2606.11784).
  DefMacro!("\\UseTextSymbol{}{}", sub[(enc, cs)] {
    let enc_str = Expand!(enc).to_string();
    let cs_str = cs.to_string();
    let ecs = T_CS!(s!("\\{enc_str}{cs_str}"));
    match lookup_definition(&ecs)? {
      Some(defn) if defn.is_expandable() => Ok(Tokens!(
        T_BEGIN!(), T_CS!("\\fontencoding"), T_BEGIN!(), Explode!(enc_str), T_END!(),
        T_CS!("\\selectfont"), ecs, T_END!()
      )),
      // (the format's `\chardef`, `\OT1\j`, decodes in its own encoding: `Register::declared_glyph`)
      Some(_) => Ok(Tokens!(ecs)),
      None => {
        let mut toks = vec![T_BEGIN!(), T_CS!("\\fontencoding"), T_BEGIN!()];
        toks.extend(Explode!(enc_str));
        toks.push(T_END!());
        toks.extend(cs.unlist());
        toks.push(T_END!());
        Ok(Tokens::new(toks))
      },
    }
  });
  // latex.ltx:9958-9965 `\DeclareRobustCommand*\UseTextAccent[3]`: the accent is set in its encoding and its argument
  // back in the one it was called in (`\@curr@enc`), so a T3 accent on a T1 letter keeps the letter (`g` is ɡ in T3).
  // Robust as there: an alignment's look-ahead for `\omit` stops at it, so `\!` at the start of an align cell after
  // tipa.sty:429-458 (amsmath loaded before tipa) is read in the cell's formula. The encoding's own command is called
  // directly, as `\UseTextSymbol` above does: an encoding without it (`\DeclareTextAccentDefault{\figurecircled}
  // {MDB}`, mathdesign.sty:214, with no MDB command) would re-enter the dispatcher, so the argument is set alone. In
  // math the accent command is run as in text: tipa's sets its letter in an `\hbox` itself (t3enc.def:268-294;
  // `$\textroundcap{$x$}$`, 1108.1912), its `\;` `\!` `\:` `\*` only hand it on (tipa.sty:388-457), so it is set
  // alone (`$a\;b\!c\:d$` with tipa.sty and no amsmath: pdflatex "abcd", no retroflex ɖ). The argument (#3) is
  // undelimited: an `&`, `$`, `}`, `\end` or, in an alignment, a row end after the accent would be read as it — pdflatex
  // errs, and the cell, formula or group it ends is lost (tipa's `\!\! &` with amsmath loaded before tipa) — so the
  // accent takes no argument there, sets the accent alone (`\T3\!{}` nothing) and says so. Perl
  // latex_constructs.pool.ltxml:2643 reads two arguments and substitutes a third (KNOWN_PERL_ERRORS #1004). Guards
  // `perfect_kernel_batch77x::t3_accent_outside_t3_text`, `t3_tipa_after_amsmath_accent_at_boundary`.
  DefMacro!("\\UseTextAccent{}{}", sub[(enc, cs)] {
    let enc_str = Expand!(enc).to_string();
    let cs_str = cs.to_string();
    let ecs = T_CS!(s!("\\{enc_str}{cs_str}"));
    let arg = match read_non_space()? {
      Some(token) if ends_accent_argument(&token) => {
        // Once per accent and token: a binding's own group can close after a name (2609.13770's `\crefname{section}
        // {\S\!}{…}`, 76 times).
        if !already_reported(&s!("accent_without_argument_{enc_str}{cs_str}{token}")) {
          Warn!("expected", "argument",
            s!("The text accent {cs_str} of encoding {enc_str} has no argument before {token}: it is set alone \
                (latex.ltx \\UseTextAccent would read the {token} as its argument)"));
        }
        unread_one(token);
        Tokens!()
      },
      Some(token) => {
        unread_one(token);
        read_arg(ExpansionLevel::Off)?
      },
      None => Tokens!(),
    };
    let math = lookup_bool("IN_MATH");
    if lookup_definition(&ecs)?.is_none() || (math && hands_on_its_argument(&ecs)?) {
      return Ok(arg);
    }
    let mut toks = vec![
      T_BEGIN!(), T_CS!("\\edef"), T_CS!("\\@curr@enc"), T_BEGIN!(), T_CS!("\\cf@encoding"), T_END!(),
    ];
    // (the author's name of the accent, for the formula's `tex`: t3enc_def.rs)
    if math {
      toks.extend([T_CS!("\\def"), T_CS!("\\lx@text@accent@name"), T_BEGIN!()]);
      toks.extend(cs.unlist());
      toks.push(T_END!());
    }
    toks.extend([T_CS!("\\fontencoding"), T_BEGIN!()]);
    toks.extend(Explode!(enc_str));
    toks.extend([T_END!(), T_CS!("\\selectfont"), ecs, T_BEGIN!(), T_CS!("\\fontencoding"), T_BEGIN!(),
      T_CS!("\\@curr@enc"), T_END!(), T_CS!("\\selectfont")]);
    toks.extend(arg.unlist());
    toks.extend([T_END!(), T_END!()]);
    Ok(Tokens::new(toks))
  }, robust => true);

  // Perl: DefPrimitive('\DeclareMathAccent DefToken {}{} {Number}', ...)
  // latex_constructs.pool.ltxml:2702-2709. Perl always calls DefMathI even
  // when FontDecode returns undef (DefMathI normalizes `$presentation = ''`
  // when undef, Package.pm:1609). Earlier Rust skipped def_math when glyph
  // is None — that left the CS undefined for unknown encodings (e.g.
  // `\DeclareMathAccent{\widecheck}{\mathalpha}{mathx}{"71}` with no
  // mathx font map → \widecheck undefined → 1806.02506-style 1-error
  // cluster). Mirror Perl: always install; an undecodable accent is U+FFFD where Perl's is empty (#27), but a kernel
  // accent's name, or an accent name LaTeXML's own package bindings agree on, in a declared font, gives LaTeXML's own
  // token for it at any slot (`reference_accent`; newtxsf's `\hat` in `U/ntxsfmia` at 223, 2106.08363; mathabx.dcl's
  // `\widecheck` in `U/mathx` "71, 2607.15091). Guards `perfect_kernel_batch89c::kernel_accent_decodes_by_its_name`,
  // `perfect_kernel_batch89d::package_accent_decodes_by_its_name`.
  // The symbol font is read `Expanded`, as latex.ltx:13430 resolves it through `\csname sym#3\endcsname`
  // (`symbol_font_name_expands`, below).
  DefPrimitive!("\\DeclareMathAccent DefToken {} Expanded {Number}",
  sub[(cs, kind, class, code)] {
    let class_str = nfss_name(&class);
    let decl_font = match lookup_value(&s!("fontdeclaration@{}", class_str)) {
      Some(Stored::Font(font)) => Some(font),
      _ => None,
    };
    let encoding = decl_font
      .as_ref()
      .and_then(|font| font.get_encoding().map(|e| e.to_string()))
      .unwrap_or_else(|| class_str.clone());
    // Decoded with the declared font, as `\DeclareMathSymbol` is: its family selects a per-family map (`U_msa`).
    let (glyph, _font) = font_decode(code.value_of() as i32, Some(&encoding), decl_font.clone());
    // Undecoded in a declared font with no font map, a kernel or package accent is the token LaTeXML's own binding
    // makes of its name, at whatever slot (`reference_accent`). A mapped font says what its slots hold, an accent or not, so its
    // empty slot stays U+FFFD with the font's Warning (`U/eur`'s "7E, a slot eurm10 lacks: pdflatex "Missing
    // character").
    let reference = if glyph.is_none()
      && decl_font.is_some()
      && !symbol_font_has_map(&encoding, decl_font.as_ref())
    {
      reference_accent(&cs)
    } else {
      None
    };
    // Undecodable, the accent is U+FFFD (Perl: empty), and printed, its symbol font says so once
    // (`undecodable_math_slot`, OXIDIZED_DESIGN_DIVERGENCES #27).
    let (presentation, report) = match (glyph, &reference) {
      (Some(glyph), _) => (glyph.to_string(), None),
      (None, Some(reference)) => (reference.glyph.to_string(), None),
      (None, None) =>
        undecodable_math_slot(&class_str, &encoding, decl_font.as_ref(), &cs, code.value_of(), "accent"),
    };
    let paramlist = parse_parameters("Digested", &cs, true)?;
    let mut opts = MathPrimitiveOptions{
      operator_role: Some("OVERACCENT".to_string()),
      // (its symbol font's family and the slot; the class counts nothing in a measured accent)
      mathcode: symbol_font_family(&class_str)
        .and_then(|family| u16::try_from((family << 8) | (code.value_of() & 255)).ok()),
      absorb_warning: report,
      ..Default::default()};
    if let Some(reference) = reference {
      opts.operator_role = reference.role.map(String::from).or(opts.operator_role);
      opts.meaning = reference.meaning.map(String::from);
      opts.name = Some(reference.name.to_string());
      opts.operator_stretchy = reference.stretchy;
    }
    def_math(cs, paramlist, presentation, opts)?;
    // Perl: return AddToPreamble('\DeclareMathAccent', $cs, $kind, $class, $code);
    // AddToPreamble returns Digest(Invocation(\lx@add@Preamble@PI, Invocation(\DeclareMathAccent, ...)))
    // The primitive must RETURN this digested result so it gets absorbed by the document.
    let preamble_text = format!("\\DeclareMathAccent{}{{{}}}{{{}}}{{{}}}",
      cs.with_str(|s| s.to_string()), kind, class, code.value_of());
    let preamble_toks = build_invocation(
      T_CS!("\\lx@add@Preamble@PI"),
      vec![Some(Tokens::new(Explode!(preamble_text)))])?;
    let digested = digest(preamble_toks)?;
    Ok(vec![digested])
  });

  // Perl: DefPrimitive('\DeclareMathSymbol DefToken SkipSpaces DefToken {}{Number}', ...)
  // my $symboltype_roles = { '\mathord' => 'ID', '\mathop' => 'BIGOP', '\mathbin' => 'BINOP',
  //   '\mathrel' => 'RELOP', '\mathopen' => 'OPEN', '\mathclose' => 'CLOSE', '\mathpunct' => 'PUNCT' };
  // locked: prevents raw TeX dump from overriding with version that errors on redefinition
  //
  // The symbol font is read `Expanded`: latex.ltx:13480 resolves it through `\csname sym#3\endcsname`, and so do
  // `\DeclareMathAccent` (:13430), `\DeclareSymbolFont` (:13138, with `\csname#2/#3/#4/#5\endcsname`) and
  // `\DeclareSymbolFontAlphabet@` (:13725). mathdesign declares `{\MD@greek@family upright}` (mdbch.sty:157/261,
  // `\MD@greek@family` = `letters`, mathdesign.sty:135): read as written, the name found no declaration and its
  // glyphs were lost (witnesses 1808.08390, 1910.04228, 1108.1913). Perl reads it unexpanded (pool:2699,
  // KNOWN_PERL_ERRORS #1201). When the declared font decodes nothing, a symbol declared at its reference slot is the
  // token LaTeXML's own binding makes of the name (`reference_symbol`, `reference_glyph`).
  // OXIDIZED_DESIGN_DIVERGENCES #910. Guards `perfect_kernel_batch89a::symbol_font_name_expands`,
  // `kernel_and_ams_names_at_their_reference_slots`, `font_packages_get_the_bindings_symbols`,
  // `kernel_name_at_another_slot_stays_undecoded`.
  DefPrimitive!("\\DeclareMathSymbol DefToken SkipSpaces DefToken Expanded {Number}",
  sub[(cs, sym_type, fontkind, code)] {
    let font_name = nfss_name(&fontkind);
    let mut encoding = font_name.clone();
    // Decode with the DECLARED symbol font (Perl FontDecode takes the font):
    // its family selects the per-family map (`U_msa_fontmap`, u_fontmap.rs).
    let mut decl_font: Option<Rc<Font>> = None;
    if let Some(Stored::Font(ref decl)) = lookup_value(&s!("fontdeclaration@{}", encoding)) {
      if let Some(enc) = decl.get_encoding() {
        encoding = enc.to_string();
      }
      decl_font = Some(decl.clone());
    }
    let math_italic = encoding == "OML"
      && decl_font
        .as_ref()
        .and_then(|font| font.get_shape())
        .is_some_and(|shape| matches!(shape.as_ref(), "it" | "sl" | "italic" | "slanted"));
    // The slot's whole string: a glyph the map spells as a pair (symbolsC's `\colonapprox` ":≈") is its multichar
    // entry (`font_decode_str`; witness 2206.07470).
    let (glyph, _font) = font_decode_str(code.value_of() as i32, Some(&encoding), decl_font.clone());
    // Undecoded, a symbol at its reference slot is the token LaTeXML's own binding makes of the name: its glyph, and
    // its role, meaning, name and stretchiness where the binding gives them (`reference_symbol`) — but at a slot the
    // font lacks (pdflatex: "Missing character"; `U/eur`'s "3F, where `\star` would be), U+FFFD and the font's
    // Warning (`symbol_font_lacks_slot`). Decoded to the reference's own glyph, it is that token too, its role kept
    // in its class (kpfonts' `\Cup` in `U/jkpsya`, 2206.07470; OXIDIZED_DESIGN_DIVERGENCES #1324).
    let reference = match &glyph {
      None if !symbol_font_lacks_slot(&encoding, decl_font.as_ref(), code.value_of()) =>
        reference_symbol(&cs, code.value_of()),
      Some(glyph) => reference_symbol(&cs, code.value_of())
        .filter(|reference| reference_glyph(reference).as_ref() == Some(glyph)),
      None => None,
    };
    let binding = reference.as_ref().and_then(|reference| reference.binding.as_ref());
    let glyph_of_slot = glyph.clone();
    let glyph = glyph.or_else(|| reference.as_ref().and_then(reference_glyph));
    // latex.ltx `\mathchar@type`: the class is a `\math…` cs by meaning OR its number 0-7 (oz.sty:261
    // `\DeclareMathDelimiter\ulcorner{4}{AMSa}{"70}…`); Perl's `$symboltype_roles` names the role of each.
    let class = math_class_number(&sym_type);
    let role = class.map(|class| ["ID", "BIGOP", "BINOP", "RELOP", "OPEN", "CLOSE", "PUNCT", "ID"][class as usize]);
    // The reference's role only in the reference's TeX class, as fontmath.ltx/amssymb declare it, not as its role
    // implies: kpfonts' `\lessdot` `\mathbin` (kpfonts.sty:945, amssymb's class) stays RELOP, a `\rightarrow`
    // declared `\mathbin` is a BINOP. `\mathalpha` is an ordinary atom (tex.web §1155), so it matches `\mathord`.
    let ordinary = |class: u8| if class == 7 { 0 } else { class };
    let role = binding
      .and_then(|binding| binding.role)
      .filter(|_| {
        class.is_none_or(|declared| reference.as_ref().is_some_and(|r| ordinary(r.class) == ordinary(declared)))
      })
      .or(role);
    // Perl Package.pm L2761: `DefMathI($cs, undef, $glyph, role => $role)` — called unconditionally, even when
    // FontDecode returns `undef` (no map for the encoding, as for "U"), so the CS is defined. Perl's token is then
    // empty; ours is U+FFFD, and printed, its symbol font says once that it cannot decode (`undecodable_math_slot`,
    // OXIDIZED_DESIGN_DIVERGENCES #27: the raw slot it printed before was no font's glyph — kpfonts' `\neq` as `,`,
    // Ω at "0A as a line break — and a control slot no XML character, 1501.05180; the stand-in it was kept for,
    // 1011.1955's `\Z` at `U/msb` "5A, now decodes through the msb map).
    let (mut presentation, report) = match glyph {
      Some(glyph) => (glyph, None),
      None => undecodable_math_slot(&font_name, &encoding, decl_font.as_ref(), &cs, code.value_of(), "symbol"),
    };
    // A capital of a symbol font is the letter in its alphabet, as `decode_math_char` gives it.
    let letter = u8::try_from(code.value_of()).ok().filter(|slot| {
      font::math_letter_style(*slot, &encoding, decl_font.as_deref()).is_some()
    });
    let mut opts = MathPrimitiveOptions { absorb_warning: report, ..Default::default() };
    if let Some(r) = role {
      opts.role = Some(r.to_string());
    }
    if let Some(binding) = binding {
      opts.meaning = binding.meaning.map(String::from);
      // An empty name is none (`def_math`), as the binding's token has none.
      opts.name = Some(binding.name.to_string());
      opts.stretchy = binding.stretchy;
    }
    // A glyph of a math italic symbol font — OML-encoded, italic or slanted, as fontmath.ltx:60 declares `letters`
    // (`{OML}{cmm}{m}{it}`), not newtxmath's upright-Greek `lettersA` (`{U}{ntxmia}`) — takes its class's shape
    // (`Font::specialize_letters`): llncs.cls:379-389 `\DeclareMathSymbol{\Gamma}{\mathalpha}{letters}{"00}` makes a
    // capital Greek letter italic as a Latin letter is, as a raw copy of the class or of fixmath.sty does here
    // (witness 1002.2350, fixmath raw).
    if math_italic {
      opts.letters_class = class.and_then(letters_class);
    }
    // latex.ltx `\set@mathsymbol`, `\set@mathchar`: the symbol is the number class·"1000 + family·"100 + slot, which
    // decides its font at each use (1108.3596's `\BFO` in a bold font); a character takes it as its `\mathcode`.
    if let Some(number) = symbol_font_family(&font_name)
      .zip(class)
      .and_then(|(family, class)| {
        u16::try_from((i64::from(class) << 12) | ((family & 0xF) << 8) | (code.value_of() & 0xFF)).ok()
      })
    {
      opts.mathcode = Some(number);
      let styled = letter.is_some();
      opts.font = Some(FontDirective::Closure(Rc::new(move |_| {
        let font = if styled { decode_math_char(number, None)?.font } else { None };
        Ok((*font.unwrap_or_else(|| math_char_font(number))).clone())
      })));
      if let Some(letter) = letter {
        presentation = char::from(letter).to_string();
      }
      if let Some(character) = cs.with_str(|name| name.parse::<char>().ok()) {
        declare_mathcode(character, number, glyph_of_slot.as_deref())?;
      }
    }
    def_math(cs, None, presentation, opts)?;
  });

  // latex.ltx:13531-13548 `\DeclareMathDelimiter{sym}{class}{font}{slot}{font}{slot}`
  // — SIX arguments in both forms. A control-sequence symbol is first
  // `\DeclareMathSymbol`'d from the small variant (`\@xxDeclareMathDelimiter`);
  // the large variant and a character symbol's delcode carry no XML meaning.
  // The former four-brace no-op (Perl latex_constructs.pool:2654 identical)
  // left `{AMSa}{"70}` in the stream and the symbol undefined (oz.sty:261-264
  // `\ulcorner`…`\lrcorner`; ozguide). Guard:
  // `perfect_kernel_batch54::declare_math_delimiter_defines_the_symbol`.
  DefPrimitive!("\\DeclareMathDelimiter {}{}{}{}{}{}", sub[(sym, class, font, slot, _font2, _slot2)] {
    let sym_toks = sym.unlist();
    if sym_toks.len() == 1 && sym_toks[0].get_catcode() == Catcode::CS {
      let mut toks = vec![T_CS!("\\DeclareMathSymbol"), sym_toks[0], T_BEGIN!()];
      toks.extend(class.unlist());
      toks.push(T_END!());
      toks.push(T_BEGIN!());
      toks.extend(font.unlist());
      toks.push(T_END!());
      toks.push(T_BEGIN!());
      toks.extend(slot.unlist());
      toks.push(T_END!());
      unread(Tokens::new(toks));
    }
  });
  def_primitive_noop("\\DeclareMathRadical{}{}{}{}{}")?;
  // latex.ltx `\DeclareMathVersion{name}` registers a math version a later
  // `\mathversion{name}` may select (oz.sty:34/:70, iwonamath.sty:110 with an
  // expl3 name, askmaps `sans`, zed `zed`); the noop left every declared
  // version "Unknown" (Perl latex_constructs.pool:2658 identical; 5 docs,
  // ozguide 28). The name is recorded fully expanded; no font change is
  // modelled beyond `bold`/`normal`. Guard:
  // `perfect_kernel_batch54::declared_math_versions_are_selectable`.
  DefPrimitive!("\\DeclareMathVersion Expanded", sub[(name)] {
    let name = name.to_string().trim().to_string();
    assign_value(&s!("MATH_VERSION_{name}"), Stored::Bool(true), Some(Scope::Global));
    Ok(())
  });
  def_primitive_noop("\\DeclarePreloadSizes{}{}{}{}{}")?;

  // The next font declaration commands are based on
  // http://tex.loria.fr/general/new/fntguide.html
  // we ignore font encoding
  // Perl: latex_constructs.pool.ltxml L2664 —
  // `\DeclareSymbolFont{} ExpandedPartially {}{}{}`. The encoding argument is
  // `ExpandedPartially` because `fontmath.ltx` and most font packages write
  // `\DeclareSymbolFont{operators}{\encodingdefault}{\rmdefault}{m}{n}`. Read
  // unexpanded, the literal string `\encodingdefault` lands in
  // `fontdeclaration@operators`, and every dependent `\DeclareMathSymbol` /
  // `\DeclareMathAccent` then looks up a fontmap by that name and finds none. The name, family, series and shape are
  // read `Expanded`, as latex.ltx:13138 makes `\csname sym#1\endcsname` and `\csname#2/#3/#4/#5\endcsname` of them
  // (mathdesign's `\DeclareSymbolFont{\MD@greek@family upright}{OML}{\MD@greek@family}{m}{n}`, mdbch.sty:157;
  // OXIDIZED_DESIGN_DIVERGENCES #910).
  DefPrimitive!("\\DeclareSymbolFont Expanded ExpandedPartially Expanded Expanded Expanded",
  sub[(name, enc, family, series, shape)] {
    // (`\it` of latex209.def:272-292 is `\mathgroup\symitalic`; witnesses cond-mat9911130, math0007178, hep-th9912229;
    // aopmath.sty's and zed-csp.sty's letters are `"7\hexnumber@\symitalics61`: 0802.3137, 1505.04726, 2301.07967;
    // a one-digit number beside decimals, `\number\symboldoperators16`: 1503.00176)
    let (family, series, shape) = (nfss_name(&family), nfss_name(&series), nfss_name(&shape));
    declare_symbol_font(&nfss_name(&name), [&enc.to_string(), &family, &series, &shape])?;
  });
  // latex.ltx:13719-13731: sets its one argument in the symbol font, through its encoding's map (KNOWN_PERL_ERRORS #1481:
  // Perl finds no font; OXIDIZED_DESIGN_DIVERGENCES #1324). Witnesses 2101.11533 (mathdesign), 2206.07470 (kpfonts).
  DefPrimitive!("\\DeclareSymbolFontAlphabet {Token} Expanded", sub[(cs, name)] {
    let font = match lookup_value(&s!("fontdeclaration@{}", nfss_name(&name))) {
      Some(Stored::Font(decl)) => {
        let code = |value: Option<&Cow<'_, str>>| value.map_or_else(String::new, |code| code.to_string());
        let mut font = font::lookup_alphabet_font(
          &code(decl.get_encoding()), &code(decl.get_family()), &code(decl.get_series()), &code(decl.get_shape()));
        if font.encoding.is_none() {
          font.encoding = decl.get_encoding().map(|encoding| Cow::Owned(encoding.to_string()));
        }
        // An encoding with no map of its own (`U`) decodes nothing, so the alphabet names none: kpfonts' `\mathfrak` in
        // `U/jkpmia` (kpfonts.sty:470) keeps its letters, in the font's shape (2206.07470).
        if font.encoding.as_deref().is_none_or(|encoding| load_font_map(encoding).is_none()) {
          font.encoding = Some(Cow::Borrowed(""));
        }
        Some(font)
      },
      _ => None,
    };
    let params = parse_parameters("{}", &cs, true)?;
    DefConstructor!(cs, params, "#1", bounded => true, require_math => true, robust => true, font => font);
  });

  // latex.ltx:10307-10315: the command is the font `\usefont` selects at the size, `\the\font` let to it globally, so
  // `\fontname\df` is "cmr12" and `\df` switches to it (Perl latex_constructs.pool.ltxml:2714 lets it be `\relax`, which
  // is no font identifier; 0706.2748 `\DeclareFixedFont{\mytabfont}`). The command is the argument's first non-space
  // token (`defined_cs`).
  RawTeX!(
    r"\def\lx@declare@fixed@font#1#2#3#4#5#6{\begingroup\math@fontsfalse\every@math@size{}\fontsize{#6}\z@
      \usefont{#2}{#3}{#4}{#5}\global\expandafter\let\expandafter#1\the\font\endgroup}"
  );
  DefPrimitive!("\\DeclareFixedFont{}{}{}{}{}{}", sub[(cs, enc, fam, ser, sh, sz)] {
    if let Some((cs_tok, _)) = defined_cs(&cs)? {
      let mut call = vec![T_CS!("\\lx@declare@fixed@font"), cs_tok];
      for arg in [enc, fam, ser, sh, sz] {
        call.push(T_BEGIN!());
        call.extend(arg.unlist());
        call.push(T_END!());
      }
      unread(Tokens::new(call));
    }
  });
  def_primitive_noop("\\DeclareErrorFont{}{}{}{}{}")?;
  // Perl makes `\DeclareFontShape` a no-op (latex_constructs.pool.ltxml:2690). Ours is latex.ltx:10279-10305: the
  // arguments read under `\nfss@catcodes`, and `\<enc>/<family>/<series>/<shape>` records the shape — the name
  // classes test for font info (`\@ifundefined{U/msa/m/n}` after `\try@load@fontshape`, latex_bootstrap.rs;
  // OXIDIZED_DESIGN_DIVERGENCES #645). Left out, as in `\DeclareFontFamily` below: the unknown-family error (it guards
  // font loading, which LaTeXML does not do; an undeclared family declares nothing) and `\series@maybe@drop@one@m`
  // (:10288) with its note: the shape is recorded under the series as written.
  RawTeX!(
    r"\def\DeclareFontShape{\begingroup\nfss@catcodes\expandafter\endgroup\DeclareFontShape@}%
      \def\DeclareFontShape@#1#2#3#4#5#6{\expandafter\ifx\csname #1+#2\endcsname\relax\else
        \expandafter\xdef\csname#1/#2/#3/#4\endcsname{\expandafter\noexpand\csname #5\endcsname}%
        \def\reserved@a{#6}%
        \global\expandafter\let\csname#5\expandafter\endcsname
          \ifx\reserved@a\@empty\@empty\else\reserved@a\fi\fi}"
  );
  // latex.ltx:10325-10339: `\<enc>+<family>` holds the family's loading code, and its existence is what tells
  // `\selectfont` that LaTeX knows the family (`\try@load@fontshape`, sect13.rs). The kernel's unknown-encoding error
  // is left out: it guards font loading, which LaTeXML does not do.
  DefMacro!("\\DeclareFontFamily{}{}{}",
    "\\def\\reserved@a{#3}\\global\\expandafter\\let\\csname #1+#2\\expandafter\\endcsname\
     \\ifx\\reserved@a\\@empty\\@empty\\else\\reserved@a\\fi");
  def_primitive_noop("\\DeclareSizeFunction{}{}")?;
  def_primitive_noop("\\DeclareMathSizes{}{}{}{}")?;
  // \newmathalphabet — pre-LaTeX2e (NFSS 1.0) math-alphabet declarator.
  // Effectively a no-op for XML output. NOTE the `, None)` arm is the
  // "discard everything" mock — `, None, None)` (3 args) would not
  // match any DefMacro arm and silently fail to register the CS.
  def_macro_noop("\\newmathalphabet{}{}{}")?;
  // \new@internalmathalphabet — obsolete LaTeX 2.09 kernel macro for
  // defining math alphabets, superseded by \DeclareSymbolFontAlphabet.
  // Used by old (1992-93) hep-th papers (~11 papers in stage-4 of the
  // 100k warning corpus, witness: arXiv:hep-th9211047 — \new@internalmathalphabet
  // \mathsf\sffam{cmss}{m}{n}). Stub with the same 5-arg signature as
  // \DeclareMathAlphabet so the args are consumed cleanly instead of
  // leaking into the document body via the auto-undefined-as-ERROR path.
  // SHARED-FAILURE with Perl (both fatal on this macro without a stub).
  def_macro_noop("\\new@internalmathalphabet{}{}{}{}{}")?;

  // LaTeX 2.09 size aliases (`\vpt`…`\xxvpt`) are intentionally NOT defined
  // here. Perl `latex_base.pool.ltxml:142-153` defines them, but they do NOT
  // survive into the dumped `latex.ltx` snapshot (only the `\@vpt`…`\@xxvpt`
  // dimensions do), so at runtime Perl leaves `\vpt`…`\xxvpt` *undefined*:
  // a 1990s hep-th paper that USES `\xpt` gets `Error:undefined:\xpt` in
  // Perl (verified), i.e. a SHARED error — not a Rust-only gap. A previous
  // port stubbed them as no-ops "to help those papers", but that (a) masked
  // the SHARED Perl error and, worse, (b) made the CS already-defined so a
  // paper's own `\newcommand{\vpt}{\tilde\varphi}` (a perfectly valid user
  // macro — `\vpt`/`\xpt` are NOT reserved in LaTeX 2e) was silently
  // dropped, then the now-empty `\vpt` left its `^`/`_` to re-attack the
  // previous atom for a spurious "Double/­triple sub/superscript". Witness
  // 1801.08339 (`\newcommand{\vpt}{\tilde{\varphi}}`, then `c^3\vpt^\circ` →
  // Rust double-superscript, Perl clean). Faithful parity: leave them
  // undefined, exactly like the Perl runtime.
  // DeclareMathAlphabet: define math font command if not already defined
  // Perl: latex_constructs.pool.ltxml L2677-2687. The arguments are NFSS
  // codes, and Perl maps them to LaTeXML's abstract font properties through
  // `lookupTeXFont` (Common/Font.pm L230-239) — the same
  // family/series/shape tables `\selectfont` consults. Storing the raw codes
  // instead put them straight into the XML: `\DeclareMathAlphabet{\mysf}{OT1}
  // {cmss}{m}{n}` emitted `font="cmss m n"` where Perl emits
  // `font="sansserif"`, and MathML then carried `mathvariant="normal"` for
  // every such alphabet — so a declared sansserif/bold/italic alphabet
  // rendered upright. `lookup_tex_font` was already a faithful port of
  // `lookupTeXFont`, with no callers.
  //
  // Only DOCUMENT- and PACKAGE-declared alphabets were affected: the stock
  // `\mathsf`/`\mathbf`/`\mathit`/`\mathrm` are bound directly in the pool and
  // never route through here. Font packages (fouriernc, mathpazo, newtxmath, …)
  // do declare their own.
  // The codes are read expanded: latex.ltx:13297-13306 makes `\csname#2/#3/#4/#5\endcsname` of them, and the
  // `math_commands.tex` of machine-learning papers declares `{\encodingdefault}{\sfdefault}` (2505.13644).
  DefPrimitive!("\\DeclareMathAlphabet {} Expanded Expanded Expanded Expanded",
  sub[(cs, encoding, family, series, shape)] {
    // The command is the argument's first non-space token, as TeX reads `#1` (`\DeclareMathAlphabet{ \mathcal}`,
    // witnesses 1810.09714, 1906.05222, 2011.04603, 2206.00709, 2209.01842).
    let Some((cs_tok, _)) = defined_cs(&cs)? else {
      return Ok(Vec::new());
    };
    // We won't override this, e.g. \mathrm by fouriernc.sty
    if IsDefined!(&cs_tok) {
      let csname = cs_tok.to_string();
      let message = s!("Ignoring redefinition (\\DeclareMathAlphabet) of '{csname}'");
      Info!("ignore", csname, message);
    } else {
      let mut font = font::lookup_alphabet_font(
        &encoding.to_string(), &family.to_string(), &series.to_string(), &shape.to_string());
      // The alphabet's encoding replaces the one in force, none included (Font::merge_ref; p/dma `\mathbbb{\mathrm{d}}`):
      // the declared one where its slots are known, which makes any `OMS` family calligraphic (`{OMS}{zplm}`, 1704.07517).
      if font.encoding.is_none() {
        let encoding = encoding.to_string();
        let mapped = load_font_map(&encoding).is_some();
        font.encoding = Some(Cow::Owned(if mapped { encoding } else { String::new() }));
      }
      let font : Option<Font> = Some(font);
      // latex.ltx's `\DeclareMathAlphabet` makes a one-argument alphabet (`\select@group`, latex.ltx:12903-12922, `#1{#4}` through `\use@mathgroup` at :12914:
      // `\mathbb{W}` sets W alone), bound as the stock alphabets are (`\mathrm{}`, sect07.rs; amsfonts' `\mathbb{}`).
      // Perl's parameterless switch (latex_constructs.pool.ltxml:2686) set the rest of the group in the alphabet:
      // `\frac{\mathbb{W}_c}{w}` under mathalfa's `bb=ams` (mathalpha.sty:116 `\DeclareMathAlphabet{\mathbb}{U}{msb}
      // {m}{n}`) read `c` in msbm, where it sets nothing, "Missing sub/superscript argument" (1810.09080;
      // OXIDIZED_DESIGN #747). The `\@fontswitch` path reads the font from the definition (sect13.rs
      // `math_alphabet_font`). Guard `perfect_kernel_batch73b::declared_math_alphabet_takes_one_argument`.
      // Defined on the token, as Perl's `DefPrimitiveI(T_CS($csname), …)`: a name re-read as a prototype split
      // `\csname mathx-y\endcsname` into `\mathx` and a parameter type `-y` (Fatal:Parameter:Unknown).
      let params = parse_parameters("{}", &cs_tok, true)?;
      DefConstructor!(cs_tok, params, "#1",
        bounded => true, require_math => true, robust => true, font => font);
    }
  });

  DefMacro!("\\cdp@list", "\\@empty");
  Let!("\\cdp@elt", "\\relax");
  DefPrimitive!("\\DeclareFontEncoding{}{}{}", sub[(encoding, x, y)] {
    // Perl: AddToMacro(\cdp@list, \cdp@elt{enc}{family}{series}{shape})
    let cdp_cs = T_CS!("\\cdp@list");
    let enc_toks = encoding.clone().unlist();
    let mut cdp_tokens_vec = vec![T_CS!("\\cdp@elt"), T_BEGIN!()];
    cdp_tokens_vec.extend(enc_toks);
    cdp_tokens_vec.extend(vec![
      T_END!(),
      T_BEGIN!(), T_CS!("\\default@family"), T_END!(),
      T_BEGIN!(), T_CS!("\\default@series"), T_END!(),
      T_BEGIN!(), T_CS!("\\default@shape"), T_END!(),
    ]);
    let cdp_tokens = Tokens::new(cdp_tokens_vec);
    AddToMacro!(cdp_cs, cdp_tokens);

    let e = Expand!(encoding);
    DefMacro!(T_CS!("\\LastDeclaredEncoding"), None, e.clone());
    DefMacro!(T_CS!(s!("\\T@{}", e)), None, x);
    DefMacro!(T_CS!(s!("\\M@{}", e)), None, Tokens!(T_CS!("\\default@M"), y.unlist()));
    // LaTeX kernel ltoutenc.dtx defines `\<encoding>-cmd #1#2{#2}` as part
    // of \DeclareFontEncoding — the "switch to encoding-specific CS"
    // dispatcher used by `\DeclareTextCommand` bodies. Without this, every
    // `\i`-style symbol expansion hits an undefined `\T1-cmd` cascade
    // that re-injects the original CS into the input and infinite-loops
    // (driver: 2306.16410 — paper hangs in token-limit when reading
    // `\citep{surís2023vipergpt}` after `\usepackage[T1]{fontenc}`,
    // because `\i` expands to `\T1-cmd \i \T1\i` which loops back to
    // `\i` when `\T1-cmd` isn't defined. 2402.01687 (sigplan) was a
    // suspected second driver of the same UTF-8-in-bib-key pattern,
    // never confirmed — check it first if this cascade resurfaces).
    let enc_cmd = s!("\\{}-cmd", e);
    DefMacro!(T_CS!(enc_cmd), "{}{}", "#2");

    // Perl `latex_constructs.pool.ltxml:2781-2783`:
    //   if (my $path = $encoding_str && FindFile(lc($encoding_str)."enc", type=>"dfu")) {
    //     InputDefinitions($path); }
    // Without this, `\DeclareFontEncoding{TS1}` (textcomp.sty.ltxml tail)
    // never loads `ts1enc.dfu` and `\DeclareUnicodeCharacter` mappings
    // from the .dfu are missing — surfacing as bogus undefineds when
    // user input contains TS1 glyphs that should resolve via the .dfu.
    //
    // BUT: skip the .dfu load when `\DeclareUnicodeCharacter` has been
    // `\let` to `\@undefined` (the signal `\UseRawInputEncoding` uses
    // to disable inputenc-style mappings — latex.ltx L18271). The .dfu
    // body is nothing but `\DeclareUnicodeCharacter{...}` calls, and
    // each one would emit "undefined CS" if we proceeded. Real pdflatex
    // tolerates this because `\DeclareFontEncoding` does not auto-load
    // the .dfu — only inputenc.sty does. Witness: arXiv:2509.22585
    // (revtex4-2 + `\UseRawInputEncoding` + `\usepackage[T1]{fontenc}`).
    use latexml_core::binding::content::{
      FindFileOptions, InputDefinitionOptions, find_file, input_definitions,
    };
    let duc_defined = has_meaning(&T_CS!("\\DeclareUnicodeCharacter"));
    let enc_str = e.to_string();
    if duc_defined && !enc_str.is_empty() {
      let dfu_name = format!("{}enc", enc_str.to_lowercase());
      if find_file(&dfu_name, Some(FindFileOptions {
        forbid_ltxml: true,
        notex: false,
        ext_type: Some(Cow::Borrowed("dfu")),
        search_paths_only: false,
      })).is_some() {
        let opts = InputDefinitionOptions {
          extension: Some(Cow::Borrowed("dfu")),
          noltxml:   true,
          raw:       true,
          ..Default::default()
        };
        let _ = input_definitions(&dfu_name, opts);
      }
    }
  });

  DefMacro!("\\LastDeclaredEncoding", None, None);
  // utf8.def:253-265 — the octet arithmetic behind `\DeclareUnicodeCharacter`,
  // KERNEL macros since latex.ltx:22224 `\input{utf8.def}` at format time.
  // The engine decodes UTF-8 natively, but packages that build their own UTF-8
  // sequences `\let` these internals: paresse-utf8.sty:203-204
  // `\global\let\GA@parse@UTFviii@a=\parse@UTFviii@a` (paresse-eng/-fra 3/6
  // errors; Perl utf8.def.ltxml omits them too, KPE #163). Pure
  // `\uccode`/`\count@` arithmetic, verbatim. Guard:
  // `perfect_kernel_batch54::utf8_octet_parsers_are_defined`.
  RawTeX!(
    r##"\gdef\parse@UTFviii@a#1{%
     \@tempcnta\count@
     \divide\count@ 64
     \@tempcntb\count@
     \multiply\count@ 64
     \advance\@tempcnta-\count@
     \advance\@tempcnta 128
     \uccode`#1\@tempcnta
     \count@\@tempcntb}
\gdef\parse@UTFviii@b#1#2#3#4{%
     \advance\count@ "#10\relax
     \uccode`#3\count@
     \uppercase{\gdef\UTFviii@tmp{#2#3#4}}}"##
  );

  // `\lx@utfviii@defined<character>\u8:<character>`: utf8.def:55-112's choice for an active character (below).
  DefMacro!("\\lx@utfviii@defined DefToken DefToken", sub[(character, declared)] {
    Ok(Tokens!(if ::latexml_core::gullet::in_csname() { character } else { declared }))
  });

  // \DeclareUnicodeCharacter — from utf8.def / latex_constructs
  // Maps a hex codepoint to an expansion, making the character active.
  // Only on the 8-bit engine: latex.ltx:22168 inputs utf8.def solely when
  // `\Umathcode`/`\mubyte`/`\charsubdef` are all undefined, and :22203
  // `\let\DeclareUnicodeCharacter\@undefined` otherwise — a Unicode engine
  // keeps `·` (U+00B7) a native, undefined character, which einfart.cls:838
  // then `\cs_new_protected`s (homework-demo-cn/-jp/-tc, jwjournal-demo-cn;
  // the omsenc/ts1enc `.dfu` auto-load had made it an active LICR macro,
  // so the declaration errored `already defined`). Guard:
  // `perfect_kernel_batch56::unicode_engine_keeps_middle_dot_native`.
  DefPrimitive!("\\DeclareUnicodeCharacter Expanded {}", sub[(hexcode, expansion)] {
    let hex_str = hexcode.to_string();
    let hex_str = hex_str.trim();
    if hex_str.chars().all(|c| c.is_ascii_hexdigit()) && !hex_str.is_empty() {
      if let Ok(cp) = u32::from_str_radix(hex_str, 16) {
        if cp <= 0x10FFFF {
          // latex.ltx:22184-22189 makes every C0 character but ^^@, tab, ^^J and ^^M active; our format leaves them
          // OTHER (C0 bytes print as glyphs), so OTHER there is the format's active character (`^^H`, 2209.06422).
          let format_active = |ch: char| match lookup_catcode(ch) {
            Some(Catcode::ACTIVE) => true,
            Some(Catcode::OTHER) | None => (1..0x20).contains(&cp) && ![0x09, 0x0A, 0x0D].contains(&cp),
            _ => false,
          };
          let non_active = cp < 0x80 && char::from_u32(cp).is_some_and(|ch| !format_active(ch));
          if unicode_engine_profile() {
            // native character on the Unicode engine: nothing to declare
          } else if non_active {
            // utf8.def:224-230 (`\parse@XML@charref`): below U+0080 only an active character is declared; Perl
            // activates any (KNOWN_PERL_ERRORS #1386).
            unread(mouth::tokenize_internal(
              r"\@latex@error{Cannot define non-active Unicode char value < 0080}\@eha",
            ));
          } else if lookup_bool("PDFTEX_BYTE_MOUTH") && cp >= 0x80 {
            // The pdfTeX byte mouth (KERNEL_CAPABILITIES K10): utf8.def:253-265
            // defines `\u8:<the UTF-8 bytes>` — the name the lead-byte readers
            // look up (`\csname u8:\string#1\string#2\endcsname`) — and
            // touches no character. The code point U+00ED is here the lead
            // byte 0xED of `한`, so the native branch below (t1enc.dfu via
            // `\DeclareFontEncoding{T1}` after kotexutf) would turn every
            // hangul lead byte into `\'\i`. Below U+0080 both mouths define the
            // active character (utf8.def:224-226): `^^H` under kotex (2209.06422).
            if let Some(ch) = char::from_u32(cp) {
              let mut buf = [0u8; 4];
              let name: String = ch.encode_utf8(&mut buf).bytes().map(|b| b as char).collect();
              // The name is spelled as `\csname` spells it (one decoded
              // spelling per name under the byte mouth, gullet.rs).
              let name = mouth::decode_byte_mouth_runs(&name).into_owned();
              DefMacro!(T_CS!(s!("\\u8:{}", name)), None, Tokens::new(expansion.unlist()));
            }
          } else if let Some(ch) = char::from_u32(cp) {
            // utf8.def's invariant under a natively decoded UTF-8 mouth
            // (utf8_def.rs:236-243, Perl utf8.def.ltxml: code points
            // 128..=255 are reset to OTHER and Perl never re-activates them
            // at document time): a decoded Latin-1 code point stays a plain
            // character. Re-activating it here — t1enc.dfu via
            // `\DeclareFontEncoding{T1}` AFTER inputenc[utf8] — made the
            // document's `á` (U+00E1) the same active token as bibarts.sty's
            // raw byte 0xE1 (its UTF-8 lead-byte detector, bibarts.sty:3868/
            // 4029), whose `\doUTFhyT@ba` then ate spurious tokens: 10×
            // `unexpected:fi` + an EoF Fatal (bibarts; RUST-ONLY, pdflatex
            // clean). Latin-1 input (`[latin1]{inputenc}`, witness
            // arXiv:1509.06785 `\newtheorem{déf}`) keeps the byte active.
            // The LICR macro is still defined (Perl keeps it too). Guard:
            // `perfect_kernel_batch56::utf8_input_keeps_latin1_code_points_other`.
            let native_utf8 = lookup_string("CURRENT_INPUT_ENCODING") == "UTF8";
            if !(native_utf8 && (0x80..=0xFF).contains(&cp)) {
              AssignCatcode!(ch, Catcode::ACTIVE);
            }
            // utf8.def:207-221's `\u8:<character>` too, which utf8.def's (re)load keeps (`utf8_def.rs` reads it).
            let declared = T_CS!(s!("\\u8:{ch}"));
            DefMacro!(declared, None, Tokens::new(expansion.unlist()));
            // utf8.def:55-112 (`\UTFviii@two@octets` …, `\UTFviii@defined`): in a `\csname` the character stays LITERAL
            // (`\ifincsname`), elsewhere it is the declared macro alone (`\else\expandafter#1\fi`), which so reads what the
            // document has after the character (1610.09822).
            let body = Tokens!(T_CS!("\\lx@utfviii@defined"), T_OTHER!(ch.to_string()), declared);
            // From U+0080 up it is `\protected` (utf8.def:157-193, LaTeX 2022-06; not :224-226's ASCII): an `\edef` or
            // `\write` keeps it (siunitx's `°` for `\degree`: 2112.05804, 2112.05631, 2601.02609).
            let options = ExpandableOptions { protected: cp >= 0x80, ..ExpandableOptions::default() };
            def_macro(T_ACTIVE!(ch), None, body, Some(options))?;
          }
        } else {
          Error!("unexpected", hex_str,
            s!("{} too large for Unicode. Values between 0 and 10FFFF are permitted.", hex_str));
        }
      }
    } else {
      Error!("unexpected", hex_str,
        s!("Non-hex value {} in \\DeclareUnicodeCharacter", hex_str));
    }
  });
  // Kept for utf8.def:207's `\gdef` (utf8_def.rs), which restores it after `\UseRawInputEncoding` undefined it.
  Let!("\\lx@DeclareUnicodeCharacter", "\\DeclareUnicodeCharacter");
  // l3text's case loop (`\text_uppercase:n`) keeps a single active token (expl3-code.tex:36873-36880), pdfTeX's `~`; a
  // declared character, more bytes there, is one token here: its code point's case, or its declaration re-read.
  let codepoint = T_CS!("\\__text_change_case_codepoint:nnnnn");
  if has_meaning(&codepoint) {
    Let!("\\lx@l3text@case@codepoint", "\\__text_change_case_codepoint:nnnnn");
    DefMacro!(codepoint, "{}{}{}{}{}", sub[args] {
      let [case, next, after, lang, text] = [0, 1, 2, 3, 4].map(|n| Tokens::from(args[n].clone()));
      let character = match text.unlist_ref()[..] {
        [token] if token.get_catcode() == Catcode::ACTIVE => declared_character(&token)?.map(|ch| (token, ch)),
        _ => None,
      };
      let Some((token, ch)) = character else {
        return Ok(Invocation!(T_CS!("\\lx@l3text@case@codepoint"),
          vec![Some(case), Some(next), Some(after), Some(lang), Some(text)]));
      };
      if let Some(changed) = change_declared_character(token, ch, case.to_string() != "lower")? {
        let go_on = T_CS!(s!("\\__text_change_case_next_{next}:nnn"));
        let go_on = Invocation!(go_on, vec![Some(next), Some(after), Some(lang)]);
        Tokens!(T_CS!("\\unexpanded"), T_BEGIN!(), Tokens::new(changed), T_END!(), go_on)
      } else {
        Tokens!(T_CS!("\\exp_args:Ne"), T_CS!("\\__text_change_case_replace:nnnn"),
          T_BEGIN!(), T_CS!("\\text_expand:n"), T_BEGIN!(), T_CS!(s!("\\u8:{ch}")), T_END!(), T_END!(),
          T_BEGIN!(), case, T_END!(), T_BEGIN!(), after, T_END!(), T_BEGIN!(), lang, T_END!())
      }
    });
  }

  // latex.ltx:10367-10391: `\D@<enc>` installs the encoding's default family, series and shape, from which
  // `\selectfont` replaces a family LaTeX does not know (`\wrong@fontshape`, sect13.rs). Perl's is a no-op, so only
  // the encodings in the format had one. The `\cdp@list` update and the unknown-encoding error are left out, as in
  // `\DeclareFontFamily`.
  DefMacro!("\\DeclareFontSubstitution{}{}{}{}",
    "\\global\\@namedef{D@#1}{\\def\\default@family{#2}\\def\\default@series{#3}\\def\\default@shape{#4}}");
  def_primitive_noop("\\DeclareFontEncodingDefaults{}{}")?;
  DefMacro!("\\LastDeclaredEncoding", None, None);

  DefPrimitive!("\\SetSymbolFont Expanded Expanded ExpandedPartially Expanded Expanded Expanded",
  sub[(name, version, enc, family, series, shape)] {
    let (family, series, shape) = (nfss_name(&family), nfss_name(&series), nfss_name(&shape));
    set_symbol_font(&nfss_name(&name), &nfss_name(&version), [&enc.to_string(), &family, &series, &shape])?;
  });
  def_primitive_noop("\\SetMathAlphabet{}{}{}{}{}{}")?;
  def_primitive_noop("\\addtoversion{}{}")?;
  def_primitive_noop("\\TextSymbolUnavailable{}")?;

  // LaTeX3 ltcmd's `\NewCommandCopy`, `\DeclareCommandCopy` and `\ShowCommand` are in `latex_constructs_rust_only.rs`: the
  // kernel's own copy, from the dump, a `\let` only without it (2510.20194, 2610.06276).

  // (families 0-3; latex.ltx:12902 starts the count, which a dump has past them)
  // `\glb@settings` is empty after the dump too (Perl latex_constructs.pool.ltxml:2753): latex.ltx's (:12603-12618) runs
  // `\math@fonts` and `\mv@normal` globally, over our symbols' glyphs and math alphabets (old tcilatex's `\text@`:
  // hep-th9712127, 2305.18749, 1209.3670). Guards `glb_settings_keeps_math_{alphabets,symbols}.tex`.
  TeX!(
    r#"""
  \ifx\symoperators\@undefined\count18=-1 \fi
  \DeclareSymbolFont{operators}   {OT1}{cmr} {m}{n}
  \DeclareSymbolFont{letters}     {OML}{cmm} {m}{it}
  \DeclareSymbolFont{symbols}     {OMS}{cmsy}{m}{n}
  \DeclareSymbolFont{largesymbols}{OMX}{cmex}{m}{n}
  \def\glb@settings{}%
  """#
  );
  // Perl: latex_constructs.pool.ltxml L2750-2754 — picture font stubs. `\OMX` stays a stub (no
  // LaTeX command); the picture fonts are the fonts preload.ltx:42-43 loads (KPE #407): a family
  // stub left them OT1, so `\tenln\char45` (diagrams.sty's arrowhead) decoded as a hyphen and
  // measured 3.33pt where line10.tfm gives 10pt, as it now does (`Font::measuring_tfm`); in
  // 2605.02221 the arrow spacing split exact sequences into fragments (2605.25087: its arrowheads
  // were `-`/`6`). Guard
  // `perfect_kernel_batch58::picture_fonts_are_fonts`.
  DefPrimitive!("\\OMX", None, font => { family => "cmex10" });
  RawTeX!(
    r"\font\tenln=line10 \font\tenlnw=linew10
      \font\tencirc=lcircle10 \font\tencircw=lcirclew10\relax
      \let\@linefnt\tenln \let\@circlefnt\tencirc"
  );

  // Perl latex_constructs.pool.ltxml L2763-2782: robust (`\protect \X␣`). The `\DeclareTextSymbol`s
  // (t1enc.def:112-167, ot1enc.def:70-92) take `\@current@cmd`'s shape instead (`def_text_symbol`); `\AA`/`\aa` are
  // latex.ltx:564-565 `\def\AA{\r A}`, not text symbols, and stay robust.
  def_text_symbol("\\OE", '\u{0152}')?; // LATIN CAPITAL LIGATURE OE
  def_text_symbol("\\oe", '\u{0153}')?; // LATIN SMALL LIGATURE OE
  def_text_symbol("\\AE", '\u{00C6}')?; // LATIN CAPITAL LETTER AE
  def_text_symbol("\\ae", '\u{00E6}')?; // LATIN SMALL LETTER AE
  DefPrimitive!("\\AA", "\u{00C5}", robust => true); // LATIN CAPITAL LETTER A WITH RING ABOVE
  DefPrimitive!("\\aa", "\u{00E5}", robust => true); // LATIN SMALL LETTER A WITH RING ABOVE
  def_text_symbol("\\O", '\u{00D8}')?; // LATIN CAPITAL LETTER O WITH STROKE
  def_text_symbol("\\o", '\u{00F8}')?; // LATIN SMALL LETTER O WITH STROKE
  def_text_symbol("\\L", '\u{0141}')?; // LATIN CAPITAL LETTER L WITH STROKE
  def_text_symbol("\\l", '\u{0142}')?; // LATIN SMALL LETTER L WITH STROKE
  def_text_symbol("\\ss", '\u{00DF}')?; // LATIN SMALL LETTER SHARP S
  def_text_symbol("\\dh", '\u{00F0}')?; // eth
  def_text_symbol("\\DH", '\u{00D0}')?; // Eth (looks same as \DJ!)
  def_text_symbol("\\dj", '\u{0111}')?; // d with stroke
  def_text_symbol("\\DJ", '\u{0110}')?; // D with stroke (looks same as \DH!)
  def_text_symbol("\\ng", '\u{014B}')?;
  def_text_symbol("\\NG", '\u{014A}')?;
  def_text_symbol("\\th", '\u{00FE}')?;
  def_text_symbol("\\TH", '\u{00DE}')?;

  DefPrimitive!("\\new@environment {}[Number][]{}{}",
  sub[(name, nargs, opt, begin, end)] {
    let (star, protected) = end_declarator_read(opt.is_some())?;
    let name = environment_name(name)?;
    let name_cs = T_CS!(format!("\\{name}"));
    // Use `is_definable_latex_without_compatibility` (not a bare `IsDefined!`) so an autoload TRIGGER
    // for `\<name>` (installed by `def_autoload`, e.g. `\align`→amsmath) does NOT
    // block the user's `\newenvironment`. Perl's analogous `DefAutoload` entries
    // live in OmniBus.cls.ltxml (not loaded for typical papers), so there `\align`
    // is genuinely undefined and `\newenvironment{align}{…}` SUCCEEDS. Witness 1907.04260
    // (iopart + amssymb): `\newenvironment{align}{\begin{eqnarray}}{\end{eqnarray}}`
    // was silently ignored because amssymb→amsfonts left the `\align` autoload
    // trigger in place; the doc then ran amsmath's `align`, and a following
    // `\cases`-equation desynced math mode → 71-error cascade. Perl: 0 (its `align`
    // is the author's eqnarray wrapper). Without the 2.09 bypass, as Perl's `IsDefined` (:2793): under
    // `\documentstyle` a defined environment is refused too (row NEWENVCOMPAT; guard
    // `perfect_kernel_batchnewenvcompat::compat_newenvironment_over_defined_is_refused`).
    let (definable, _plain_origin) = is_definable_latex_without_compatibility(&name_cs)?;
    // (`\@newenv` defines the begin code by `\new@command`, latex.ltx:1324-1331: the current `\@ifdefinable` decides)
    let verdict = current_ifdefinable();
    if verdict == Definability::Own {
      // (`\@ifundefined{#1}{\let\<name>\end<name>}`, :1325-1328: the macro is handed a name that means `\relax`)
      if !IsDefined!(&name_cs) {
        let end_cs = T_CS!(s!("\\end{name}"));
        Let!(name_cs, if IsDefined!(&end_cs) { end_cs } else { T_CS!("\\relax") });
      }
      unread(ask_own_ifdefinable_environment(&name, nargs.value_of(), opt, begin, end));
      return Ok(Vec::new());
    }
    // (a paper's longtable copy keeps its own `{longtable}`: `state::copy_provides_environment_yields`)
    let definable = verdict == Definability::Granted || definable || copy_provides_environment_yields(&name_cs);
    if !definable {
      let is_locked = environment_lock_holds_against(&name, || opt.as_ref().is_some_and(|d| !d.is_empty()));
      if !is_locked {
        let message = s!("Ignoring redefinition (\\newenvironment) of Environment {:?}", name);
        Info!("ignore", name, message);
      } else if !copy_provides_refuses_locked(&name_cs) {
        // A locked environment the class defines anew (the kernel's `{abstract}` exists before any class does: in
        // LaTeX a class not built on article defines it here, frontiersFPHY.cls:519, bioinfo.cls:497 — 1508.06756,
        // 1406.7114): the refused code kept as `\renewenvironment` keeps it (below), for the locked binding to read
        // and replay (`replay_class_begin_code`, sect05.rs). Nothing else runs it.
        let dropped = T_CS!(s!("\\lx@dropped@{name}"));
        let dropped_end = T_CS!(s!("\\lx@dropped@end{name}"));
        let converted_args = convert_latex_args(nargs.value_of(), opt.clone())?;
        DefMacro!(dropped, converted_args, begin.clone(), scope => Some(Scope::Global));
        DefMacro!(dropped_end, None, end.clone(), scope => Some(Scope::Global));
        if let Some(default) = opt {
          record_redefined_default(&name_cs, default);
        }
        record_dropped_environment_stores(&name, &[&begin, &end])?;
      }
    } else {
      define_environment(&name, nargs.value_of(), opt, begin, end, star, protected)?;
    }
    Ok(Vec::new())
  });
  // As `\lx@define@command`, for an environment's begin code: `{<name>}{<n>}{<1, with a default>}{<default>}{<begin>}`.
  DefPrimitive!("\\lx@define@environment {}{}{}{}{}", sub[(name, nargs, has_default, default, begin)] {
    let (star, protected) = end_declarator_read(!has_default.is_empty())?;
    let nargs = nargs.to_string().parse().unwrap_or(0);
    let opt = (!has_default.is_empty()).then_some(default);
    define_environment_begin(&name.to_string(), nargs, opt, begin, star, protected)?;
    Ok(Vec::new())
  });
  // The end code, which `\@newenv` defines after the question, whatever the answer (latex.ltx:1331): `{<name>}{<end>}`.
  DefPrimitive!("\\lx@define@environment@end {}{}", sub[(name, end)] {
    let (star, protected) = declared_prefix()?;
    define_environment_end(&name.to_string(), end, star, protected)?;
    Ok(Vec::new())
  });

  // The lock is read as a value, also in a binding's hook that runs unlocked (`name_carries_lock`; Perl
  // latex_constructs.pool.ltxml:2796-2803; wiley2sp 0710.1676), and against the redefinition's own interface: one
  // that holds only against copies (amsthm's proof, `files_lock_holds`) holds against an environment taking an
  // optional argument with a default (`takes_optional_first`), whose default the refusal records for the binding
  // (`record_redefined_default`; smfart.cls:1194 `[1][\proofname]`, thuthesis.cls:4052 `[1][\thu@proof@name]`).
  DefPrimitive!("\\renew@environment {}[Number][]{}{}",
  sub[(name, nargs, opt, begin, end)] {
    let (star, protected) = end_declarator_read(opt.is_some())?;
    let name = environment_name(name)?;
    let held = environment_lock_holds_against(&name, || opt.as_ref().is_some_and(|d| !d.is_empty()))
      && !document_redefines_guess(&T_CS!(s!("\\begin{{{name}}}")));
    // Before the class declaration the definitions go through, the bindings back at it (`state::lock_waits_for_class`):
    // the end half is kept aside with the begin half, whatever its own lock (`\endabstract`'s holds against files only).
    let is_locked = held && !lock_waits_for_class();
    // (`\renew@environment` ends in `\new@environment`, latex.ltx:1316-1322: the current `\@ifdefinable` is asked)
    let verdict = current_ifdefinable();
    if !is_locked {
      let name_cs = T_CS!(s!("\\{}",name));
      let end_name_cs = T_CS!(s!("\\end{}",name));
      if held {
        keep_binding_aside_before_class(&end_name_cs, None, None);
      }
      let nargs = nargs.value_of();
      if verdict == Definability::Own {
        // (:1320-1321 `\let\<name>\relax`, so a refusal leaves no begin code)
        Let!(name_cs, T_CS!("\\relax"));
        unread(ask_own_ifdefinable_environment(&name, nargs, opt, begin, end));
        return Ok(Vec::new());
      }
      let converted_args = optional_command_args(&name_cs, nargs, opt, &begin, star)?;

      def_macro(name_cs, converted_args, begin, Some(declared_options(star, protected, nargs > 0)))?;
      def_macro(end_name_cs, None, end, Some(declared_options(star, protected, true)))?;
      yield_guessed_environment(&name);
    } else if copy_provides_refuses_locked(&T_CS!(s!("\\{name}"))) {
      // (a stand-in's copy takes nothing over: `state::copy_provides_refuses_locked`)
    } else {
      // The refused begin and end code, kept as `\lx@dropped@<name>` and `\lx@dropped@end<name>` (the record
      // `install_definition` keeps for a refused `\def`, state.rs; `\newcommand`'s above), for a locked binding to read
      // what the class wrote: the keywords setter mtt.cls:176-181's `{abstract}` defines for its body
      // (frontmatter_stores.rs `abstract_setter_definitions`; 1310.0585), and a begin code the kernel `{abstract}`
      // replays for its effects (sect05.rs `replay_class_begin_code`; 1508.06756). Nothing else runs them.
      let dropped = T_CS!(s!("\\lx@dropped@{name}"));
      let dropped_end = T_CS!(s!("\\lx@dropped@end{name}"));
      let converted_args = convert_latex_args(nargs.value_of(), opt.clone())?;
      DefMacro!(dropped, converted_args, begin.clone(), scope => Some(Scope::Global));
      DefMacro!(dropped_end, None, end.clone(), scope => Some(Scope::Global));
      if let Some(default) = opt {
        record_redefined_default(&T_CS!(s!("\\{name}")), default);
      }
      record_dropped_environment_stores(&name, &[&begin, &end])?;
    }
    Ok(Vec::new())
  });

  //======================================================================
  // C.8.3 Theorem-like Environments
  //======================================================================
  AssignValue!("thm@swap" => 0i64);
  DefRegister!("\\thm@style"         => Tokens!(T_OTHER!("plain")));
  DefRegister!("\\thm@headfont"      => Tokens!(T_CS!("\\bfseries")));
  DefRegister!("\\thm@notefont"      => Tokens!(T_CS!("\\the"), T_CS!("\\thm@headfont")));
  DefRegister!("\\thm@bodyfont"      => Tokens!(T_CS!("\\itshape")));
  DefRegister!("\\thm@headformatter" => Tokens!());
  DefRegister!("\\thm@headpunct"     => Tokens!());
  DefRegister!("\\thm@styling"       => Tokens!());
  DefRegister!("\\thm@headstyling"   => Tokens!());
  DefRegister!("\\thm@prework"       => Tokens!());
  DefRegister!("\\thm@postwork"      => Tokens!());
  DefRegister!("\\thm@symbol"        => Tokens!());
  DefRegister!("\\thm@numbering"     => Tokens!(T_CS!("\\arabic")));

  DefPrimitive!("\\th@plain", {
    assign_register(
      "\\thm@bodyfont",
      RegisterValue::Tokens(Tokens!(T_CS!("\\itshape"))),
      None,
      vec![],
    )?;
    assign_register(
      "\\thm@headstyling",
      RegisterValue::Tokens(Tokens!(T_CS!("\\lx@makerunin"))),
      None,
      vec![],
    )?;
  });

  DefMacro!("\\lx@makerunin", "\\@ADDCLASS{ltx_runin}");
  DefMacro!("\\lx@makeoutdent", "\\@ADDCLASS{ltx_outdent}");

  DefMacro!("\\@thmcountersep", ".");
  def_macro_noop("\\thm@doendmark")?;

  init_savable_theorem_parameters(vec![
    "\\thm@bodyfont",
    "\\thm@headpunct",
    "\\thm@styling",
    "\\thm@headstyling",
    "thm@swap",
  ]);

  // Activate the default style.
  RawTeX!("\\th@plain");

  Tag!("ltx:theorem", auto_close => true);
  Tag!("ltx:proof",   auto_close => true);

  // The extra leading `[]` absorbs (and DISCARDS) a style optional some
  // classes accept there — aomart.cls L676-679 rewraps \newtheorem so
  // `\newtheorem[{}\it]{thm}{Theorem}[section]` is valid input, but its
  // wrapper is a no-op on a LOCKED CS in both engines, so our unmodified
  // signature grabbed `[` as the theorem NAME, defining an environment
  // called `[` whose csname form clobbered `\[` — every later display
  // math opened a spurious theorem (aomsample ×2, 89 of 101 errs; Perl
  // 0.8.8 shares byte-identically; pdflatex clean). The class's own
  // handler discards the optional (`\@aom@newthm@[#1]{\@xnthm\relax}`),
  // so discarding is the ground truth. Standard forms start with `{` and
  // never match the optional. KNOWN_PERL_ERRORS #1277.
  //
  // What a theorem's `\X` expands to (mod.rs `define_new_theorem`), as latex.ltx:17176-17194's `\@thm{X}{…}`: its bare
  // start constructor.
  DefMacro!("\\lx@thm{}", "\\csname lx@env@bare@begin@#1\\endcsname");
  // latex.ltx `\@nthm` (`\expandafter\@ifdefinable\csname #1\endcsname`, amsthm.sty's alike) refuses a theorem whose
  // `\<name>` is defined: "Command \<name> already defined", the first declaration kept. The refusal is kept to a
  // theorem the document's world (the document, a raw file it loaded) declared — a `\let\<name>\relax` before declaring
  // it again makes it definable, as in LaTeX. `\newtheorem{prop}[theorem]{Prop}` then `\newtheorem{prop}{Prop}` gave
  // prop a counter of its own and renumbered every theorem (pdflatex "Theorem 1, Prop 2, Theorem 3"). Guard
  // `perfect_kernel_batch77v::newtheorem_twice_keeps_the_first`.
  // A binding's declaration does not claim the name, so the document's own replaces it: where the binding declares
  // more than its class does (1205.2947; 2407.21129 under tac), the document's declaration gives the theorem the
  // title pdflatex prints (tac's own `\newtheorem`, tac_cls.rs, numbers it on the class's sectioning counter); where
  // the real class declares it too, LaTeX refuses the document's (llncs `{theorem}`: OXIDIZED_DESIGN_DIVERGENCES #783).
  // Nor does a binding's guess made while the document is read (OmniBus's set at the first undeclared `\begin{proof}`,
  // a binding's `\AtBeginDocument` set: neurips), which declares through `\lx@guess@newtheorem` below: the
  // author's later `\newtheorem{note}{Notation}` is the theorem. Guards
  // `perfect_kernel_batch77v::{omnibus,neurips}_guess_yields_to_document_newtheorem`.
  DefPrimitive!("\\newtheorem OptionalMatch:* [] {}[]{}[]", sub[(flag, _style_opt, thmset, otherthmset, typ, reset)] {
    use definition::origin::{current_origin, DefinitionOrigin};
    let document_world = matches!(current_origin(), DefinitionOrigin::Document | DefinitionOrigin::File)
      && !lookup_bool(GUESSING_NEWTHEOREM);
    let thmset = defined_name(thmset)?;
    let name = Expand!(thmset.clone()).to_string();
    let declared_key = s!("lx@newtheorem@document@{name}");
    // (asked for every name, so a grant is used up by a fresh one too: latex.ltx:17177-17192)
    let verdict = current_ifdefinable();
    if document_world
      && has_value(&declared_key)
      && verdict != Definability::Granted
      && !is_definable_latex(&T_CS!(s!("\\{name}")))?.0
    {
      let mut refusal = vec![T_CS!("\\expandafter"), T_CS!("\\@ifdefinable"), T_CS!("\\csname")];
      refusal.extend(ExplodeText!(name));
      refusal.extend([T_CS!("\\endcsname"), T_BEGIN!(), T_END!()]);
      Digest!(Tokens::new(refusal))?;
      return Ok(Vec::new());
    }
    if document_world {
      assign_value(&declared_key, true, Some(Scope::Global));
    }
    let otherthmset = otherthmset.filter(|t| !t.is_empty()).map(defined_name).transpose()?;
    let reset = reset.map(defined_name).transpose()?;
    let typ = Some(typ).filter(|t| !t.is_empty());
    let starred = flag.as_ref().is_some_and(|f| !f.is_empty());
    let parent = reset.as_ref().filter(|t| !t.is_empty());
    thmt_newtheorem_predefinition(starred, &thmset, otherthmset.as_ref(), typ.as_ref(), parent)?;
    in_theorem_style(|| define_new_theorem(
      flag.filter(|f| !f.is_empty()),
      thmset,
      otherthmset,
      typ,
      reset.filter(|t| !t.is_empty()),
      None, // \newtheorem body font comes from \theoremstyle, not a per-theorem arg
    ))?;
    thmt_newtheorem_postdefinition()?;
    // Reset these!
    assign_register("\\thm@prework",
      RegisterValue::Tokens(Tokens!()), None, vec![])?;
    assign_register("\\thm@postwork",
      RegisterValue::Tokens(Tokens!()), None, vec![])?;
  });
  // `\lx@guess@newtheorem`, the arguments of `\newtheorem`: a binding's guess at a theorem the document may declare
  // itself. It runs the `\newtheorem` in force (the kernel's, or amsthm's, ntheorem's, theorem.sty's, a class's), whose
  // declarations do not claim their names while it runs (`GUESSING_NEWTHEOREM`), so the document's own later
  // `\newtheorem` of the name replaces the guess rather than being refused. Callers: OmniBus `theorem_preload`,
  // neurips_sty.rs's `\AtBeginDocument` set.
  // The guess is a fallback's (`DefinitionOrigin::Fallback`): what it defines yields to the document's own
  // `\newcommand`/`\newenvironment` too (`state::is_fallback_meaning`), as in LaTeX, where the class never defined the
  // name — 2606.17122's `\newcommand{\result}[2]{#1{\(\pm\,#2\)}}` after the neurips binding's guessed `{result}`
  // was refused, and its table cells became theorems (87 errors, Fatal).
  DefPrimitive!("\\lx@guess@newtheorem OptionalMatch:* [] {}[]{}[]", sub[(flag, style_opt, thmset, otherthmset, typ, reset)] {
    let optional = |tokens: &mut Vec<Token>, arg: Option<Tokens>| {
      if let Some(arg) = arg.filter(|a| !a.is_empty()) {
        tokens.push(T_OTHER!("["));
        tokens.extend(arg.unlist());
        tokens.push(T_OTHER!("]"));
      }
    };
    let mut call = vec![T_CS!("\\newtheorem")];
    if let Some(flag) = flag.filter(|f| !f.is_empty()) {
      call.extend(flag.unlist());
    }
    optional(&mut call, style_opt);
    call.push(T_BEGIN!());
    call.extend(thmset.unlist());
    call.push(T_END!());
    optional(&mut call, otherthmset);
    call.push(T_BEGIN!());
    call.extend(typ.unlist());
    call.push(T_END!());
    optional(&mut call, reset);
    let outer = lookup_bool(GUESSING_NEWTHEOREM);
    assign_value(GUESSING_NEWTHEOREM, true, Some(Scope::Global));
    let declared = definition::origin::with_origin(definition::origin::DefinitionOrigin::Fallback, || {
      Digest!(Tokens::new(call))
    });
    assign_value(GUESSING_NEWTHEOREM, outer, Some(Scope::Global));
    Ok(vec![declared?])
  });

  //======================================================================
  // C.8.4 Numbering
  //======================================================================
  // For LaTeX documents, We want id's on para, as well as sectional units.
  // However, para get created implicitly on Document construction, rather than
  // explicitly during digestion (via a whatsit), we can't use the usual LaTeX counter mechanism.
  Tag!("ltx:para", after_open => sub[document, node] {
    document.generate_id(node, "p")?;
  });

  // \newcounter moved to latex_bootstrap.rs (Perl latex_bootstrap.pool.ltxml L51-53,
  // locked => 1) so it's available before the dump and constructs phases.
  // The value is read as latex.ltx:10115-10122 reads it (`\global\csname
  // c@#1\endcsname#2\relax`): what follows the number in the braces stays in
  // the input, read after the assignment (Perl's `{Number}` drops it,
  // KNOWN_PERL_ERRORS #275). OXIDIZED_DESIGN #317; guard `braced_quantity_tail`.
  // An undefined counter's value is not read at all (`\@ifundefined{c@#1}
  // {\@nocounterr{#1}}`, latex.ltx:10115-10122): the counter macros report it
  // (a warning here) and nothing of `#2` is typeset.
  // `\setcounter`, `\addtocounter`, `\stepcounter` and `\refstepcounter` are macros around the
  // assignments, calling one another as latex.ltx:10115-10137 and :14956-14967 do, so etoolbox's
  // `\patchcmd`/`\apptocmd` can patch them and a patch sees every step that goes through it:
  // `\refstepcounter` steps with `\stepcounter`, which adds with `\addtocounter{#1}\@ne` and resets
  // each counter within (`\@stpelt`: set to -1, then `\stepcounter`). reledmac appends its
  // page-counter hooks to all three (reledmac.sty:6632-6651, :10022-10031), which failed on the
  // primitives (Perl's too, latex_constructs.pool.ltxml:3000-3002; KNOWN_PERL_ERRORS #399). Guard
  // `perfect_kernel_batch58::counter_commands_are_patchable`.
  DefMacro!("\\setcounter{}{}", "\\lx@setcounter{#1}{#2}");
  DefMacro!("\\addtocounter{}{}", "\\lx@addtocounter{#1}{#2}");
  DefMacro!("\\stepcounter{}", "\\addtocounter{#1}\\@ne\\lx@stepcounter@within{#1}");
  DefPrimitive!("\\lx@setcounter{}{}", sub[(cs, value)] {
    let cs_expanded = &Expand!(cs).to_string();
    if !counter_is_defined(cs_expanded) {
      SetCounter!(cs_expanded, Number::new(0));
      return Ok(Vec::new());
    }
    let (value, tail) = read_braced_value(value, RegisterType::Number)?;
    let number = Number::from(value);
    SetCounter!(cs_expanded, number);
    unread_vec(tail);
  });
  DefPrimitive!("\\lx@addtocounter{}{}", sub[(cs, value)] {
    let cs_expanded = &Expand!(cs).to_string();
    if !counter_is_defined(cs_expanded) {
      AddToCounter!(cs_expanded, Number::new(0));
      return Ok(Vec::new());
    }
    let (value, tail) = read_braced_value(value, RegisterType::Number)?;
    let number = Number::from(value);
    AddToCounter!(cs_expanded, number);
    unread_vec(tail);
  });
  // latex.ltx:10132-10137 `\begingroup\let\@elt\@stpelt\csname cl@#1\endcsname\endgroup`: each
  // counter within goes through `\@stpelt` (:10138, set to -1 then `\stepcounter`), whose
  // redefinitions (footmisc.sty:331, zref-perpage.sty:83, chappg.sty:120, totalcount.sty:54) then
  // apply. The list pairs each counter with LaTeXML's `UN` companion (`add_to_counter_reset`), reset
  // as `reset_counter` does, unseen by patches, as is a listed counter without a register; a stepped
  // counter's companion is zeroed as Perl's `ResetCounter` does (Package.pm:883-893).
  DefPrimitive!("\\lx@stepcounter@within{}", sub[(cs)] {
    let ctr = Expand!(cs).to_string();
    let Some(within) = lookup_tokens(&s!("\\cl@{ctr}")) else {
      return Ok(Vec::new());
    };
    let mut steps = vec![T_CS!("\\begingroup")];
    let mut previous = String::new();
    for child in within.unlist() {
      let name = child.with_str(str::to_string);
      let companion = name.strip_prefix("UN") == Some(previous.as_str());
      previous = name.clone();
      if companion || !counter_is_defined(&name) {
        reset_counter(&child)?;
        continue;
      }
      // A child whose resets lead back to `ctr` steps it again in `\@stpelt` without end, TeX's "capacity exceeded
      // [grouping levels=255]" (AEA.cls:797, witness 2308.05200): an Error, and the child is reset once instead, as the
      // sectioning step's cascade does (`step_counter`).
      if name == ctr || reset_list_reaches(&name, &ctr) {
        let message = s!("\\stepcounter{{{ctr}}} resets '{name}', whose reset list leads back to '{ctr}'");
        Error!("unexpected", &ctr, message);
        reset_counter_in_cascade(&child, &mut vec![ctr.clone()], false)?;
        continue;
      }
      if !name.starts_with("UN") && counter_is_defined(&s!("UN{name}")) {
        assign_register(&s!("\\c@UN{name}"), Number::new(0).into(), Some(Scope::Global), Vec::new())?;
      }
      // The name in letters, as `\cl@<ctr>` holds it (an `\ifx` in a patched `\@stpelt` matches).
      steps.extend([T_CS!("\\@stpelt"), T_BEGIN!()]);
      steps.extend(ExplodeText!(&name));
      steps.push(T_END!());
    }
    steps.push(T_CS!("\\endgroup"));
    unread_vec(steps);
  });
  // latex.ltx:14956-14967: `\stepcounter{#1}`, then the label; a macro around the expansion, so
  // `\apptocmd`/`\pretocmd` patch it. The counter is the one the type maps to (theorem types
  // sharing a counter), as in `ref_step_counter`.
  DefMacro!("\\refstepcounter{}", "\\lx@refstepcounter{#1}");
  // A step a binding makes through `\refstepcounter` (`ref_step_counter_planned`) leaves the type
  // whose tags it makes; its props are recorded for the binding. Guard
  // `perfect_kernel_batch58::steps_keep_their_type_and_continuation_through_a_wrapper`.
  DefMacro!("\\lx@refstepcounter{}", sub[(ctype)] {
    let ctype = Expand!(ctype).to_string();
    let ctype = strip_counter_type_sentinel(&ctype);
    let ctr = counter_for_type(ctype);
    let (ctr, label, label_type) = match take_pending_step(&ctr) {
      Some(planned) => (ctr, "\\lx@refstepcounter@label@planned", planned),
      None => (counter_of_raw_step(ctype), "\\lx@refstepcounter@label", ctype.to_string()),
    };
    // latex.ltx `\refstepcounter` steps `#1` as given: the name in letters.
    let mut tokens = vec![T_CS!("\\stepcounter"), T_BEGIN!()];
    tokens.extend(ExplodeText!(&ctr));
    tokens.extend([T_END!(), T_CS!(label), T_BEGIN!()]);
    tokens.extend(Explode!(&label_type));
    tokens.push(T_END!());
    tokens
  });
  // A step no constructor takes (a raw `\refstepcounter`) is recorded for the labels made after it, whose number
  // it is (`note_raw_refstep`; the `\lx@label` in sect11.rs). Witnesses: 2506.01072 (`\newtcbtheorem`), 2505.20088
  // (`\newtcolorbox[auto counter]`), 2402.06608 (`[blend into=figures]`), 2609.20563 (`\newtcblisting`).
  DefPrimitive!("\\lx@refstepcounter@label{}", sub[(ctype)] {
    let ctype = Expand!(ctype).to_string();
    let ctr = counter_of_raw_step(&ctype);
    let props = label_stepped_counter(&ctype, &ctr, true)?;
    note_raw_refstep(&ctr, &props);
  });
  DefPrimitive!("\\lx@refstepcounter@label@planned{}", sub[(ctype)] {
    let ctype = Expand!(ctype).to_string();
    let ctr = counter_for_type(&ctype);
    let props = label_stepped_counter(&ctype, &ctr, false)?;
    record_refstep_props(&ctr, &props);
  });
  // caption.sty:557-568 `\caption@@refcounter`: a continued float's step skips its counter's own
  // `\stepcounter` (`ref_step_counter_planned`). floatrow's measuring `\advance` never comes here. Witness
  // 2605.17685; guard `perfect_kernel_batch58::continued_float_continues_one_step`.
  DefPrimitive!("\\lx@caption@stepcounter@unless{}{}", sub[(skip, ctr)] {
    let ctr_tokens = ctr.clone();
    if Expand!(skip).to_string() != Expand!(ctr).to_string() {
      let mut tokens = vec![T_CS!("\\lx@caption@stepcounter@ORI"), T_BEGIN!()];
      tokens.extend(ctr_tokens.unlist());
      tokens.push(T_END!());
      unread_vec(tokens);
    }
  });
  // The kernel meaning, which `ref_step_counter_by_meaning` tells from a rebinding.
  Let!("\\lx@kernel@refstepcounter", "\\refstepcounter");
  // latex.ltx:14978 `\def\labelformat#1{\expandafter\def\csname p@#1\endcsname##1}`
  // — kernel since 2019-10-01 (varioref only re-exports it). Was undefined in
  // Rust AND Perl (KPE #160): contract.sty:978 probes it with
  // `\scr@ifundefinedorrelax{labelformat}` and fell back to its pre-2019
  // `\p@sentence`=`\expandafter\p@@sentence` prefix, whose one-token grab of
  // `\thesentence`'s expansion left `{sentence}` behind and ended
  // `\refstepcounter`'s label with `\arabic}` ("You can't use } after \the"
  // ×3 per sentence; contract-example-en 44 errors). The refnum formatter
  // (`\lx@@therefnum@@`, base_utilities.rs) already applies the argument-taking
  // `\p@<ctr>` this defines exactly as latex.ltx:14976's `\@currentlabel` does.
  // Guard: `perfect_kernel_batch54::labelformat_is_a_kernel_macro`.
  DefMacro!(
    "\\labelformat{}",
    r"\expandafter\def\csname p@#1\endcsname##1"
  );

  // Perl latex_constructs.pool.ltxml:3039-3045: addtoCounterReset, then `defCounterID` unless
  // `\the<ctr>@ID` is defined — not ported (a `\newcounter` counter always has one; open, SYNC).
  DefPrimitive!("\\@addtoreset{}{}", sub[(ctr, within)] {
    add_to_counter_reset(&Expand!(ctr).to_string(), &Expand!(within).to_string())?;
  });

  // Perl: latex_constructs.pool.ltxml \@removefromreset
  DefPrimitive!("\\@removefromreset{}{}", sub[(ctr, within)] {
    remove_from_counter_reset(&Expand!(ctr).to_string(), &Expand!(within).to_string())?;
  });

  // Perl: latex_constructs.pool.ltxml \counterwithin; the `[format]` (default `\arabic`) is latex.ltx's
  // `\NewDocumentCommand \counterwithin {sO{\arabic}mm}` (tcolorbox 6.10's `number within`, tcolorbox.sty:2410).
  DefPrimitive!("\\counterwithin OptionalMatch:* []{}{}", sub[(star, format, ctr, within)] {
    let ctr_str = Expand!(ctr).to_string();
    let within_str = Expand!(within).to_string();
    add_to_counter_reset(&ctr_str, &within_str)?;
    if star.is_none() {
      // Redefine \thectr to include \thewithin prefix
      let the_ctr = T_CS!(s!("\\the{}", ctr_str));
      let mut expansion = vec![T_CS!(s!("\\the{}", within_str)), T_OTHER!(".")];
      expansion.extend(counter_format(format));
      expansion.push(T_BEGIN!());
      expansion.extend(ExplodeText!(ctr_str.as_str()));
      expansion.push(T_END!());
      let _ = def_macro(the_ctr, None,
        Some(ExpansionBody::from(Tokens::new(expansion))),
        Some(NewDefault!(ExpandableOptions, scope => Some(Scope::Global))));
      // defCounterID with within
      let prefix = lookup_string(&s!("@ID@prefix@{}", ctr_str));
      let clean_prefix = if prefix.is_empty() { ctr_str.clone() } else { prefix };
      let ctr_for_id = ctr_str.clone();
      let within_for_id = within_str;
      let thectrid = s!("\\the{}@ID", ctr_str);
      let _ = def_macro(T_CS!(thectrid), None,
        Some(ExpansionBody::Closure(Rc::new(move |_args| {
          Ok(mouth::tokenize_internal(TeXString::assembled(s!(
            "\\expandafter\\ifx\\csname the{}@ID\\endcsname\\@empty\\else\\csname the{}@ID\\endcsname.\\fi {}\\csname @{}@ID\\endcsname",
            within_for_id, within_for_id, clean_prefix, ctr_for_id
          ))))
        }))),
        Some(NewDefault!(ExpandableOptions, scope => Some(Scope::Global))));
    }
  });

  // Perl: latex_constructs.pool.ltxml \counterwithout (latex.ltx `{sO{\arabic}mm}`, as \counterwithin)
  DefPrimitive!("\\counterwithout OptionalMatch:* []{}{}", sub[(star, format, ctr, within)] {
    let ctr_str = Expand!(ctr).to_string();
    let within_str = Expand!(within).to_string();
    remove_from_counter_reset(&ctr_str, &within_str)?;
    if star.is_none() {
      // Redefine \thectr without prefix
      let the_ctr = T_CS!(s!("\\the{}", ctr_str));
      let mut expansion = counter_format(format);
      expansion.push(T_BEGIN!());
      expansion.extend(ExplodeText!(ctr_str.as_str()));
      expansion.push(T_END!());
      let _ = def_macro(the_ctr, None,
        Some(ExpansionBody::from(Tokens::new(expansion))),
        Some(NewDefault!(ExpandableOptions, scope => Some(Scope::Global))));
      // defCounterID without within — redefine \thectr@ID
      let prefix = lookup_string(&s!("@ID@prefix@{}", ctr_str));
      let clean_prefix = if prefix.is_empty() { ctr_str.clone() } else { prefix };
      let ctr_for_id = ctr_str.clone();
      let thectrid = s!("\\the{}@ID", ctr_str);
      let _ = def_macro(T_CS!(thectrid), None,
        Some(ExpansionBody::Closure(Rc::new(move |_args| {
          Ok(mouth::tokenize_internal(TeXString::assembled(s!(
            "{}\\csname @{}@ID\\endcsname", clean_prefix, ctr_for_id
          ))))
        }))),
        Some(NewDefault!(ExpandableOptions, scope => Some(Scope::Global))));
    }
  });

  DefMacro!("\\cl@@ckpt", "\\@elt{page}");

  DefMacro!("\\value{}", sub[(value)] {
    let name = Expand!(value).to_string();
    // `\newtheorem{lemma}[theorem]{Lemma}` shares theorem's counter — no
    // \c@lemma is created, only the `counter_for_type` mapping. So
    // `\value{lemma}` would expand to the undefined `\c@lemma`. Resolve
    // through the mapping first. Driver: 2101.03928
    // `\setcounter{lemmathreesets}{\value{lemma}}` (llncs paper).
    let resolved = match lookup_mapping("counter_for_type", &name) {
      Some(Stored::String(s)) => with(s, |s| s.to_string()),
      _ => name,
    };
    // latex.ltx:10127 `\def\value#1{\csname c@#1\endcsname}`: an undefined counter is `\relax`, with no error
    // (tex.web §372; KNOWN_PERL_ERRORS #1231: tikz-timing's `\edef` before its `\newcounter`, 2102.06643, 2409.18120)
    let counter = T_CS!(s!("\\c@{resolved}"));
    if !has_meaning(&counter)
      && let Some(relax) = lookup_meaning(&T_RELAX!())
    {
      assign_meaning(&counter, relax, Some(Scope::Local));
    }
    counter
  });

  // latex.ltx:10206-10224: `\@arabic`, `\@roman`, `\@Roman`, `\@alph`,
  // `\@Alph`, `\@fnsymbol` are plain expandable macros whose `#1` is ONE
  // token (`\c@x`, `\the`, `\@tempcnta`); the number itself is scanned by
  // `\number`/`\romannumeral`/`\ifcase` from the continuing stream. They were
  // `{Number}` closures here (Perl latex_constructs.pool.ltxml:3053 too): the
  // one-token argument was re-parsed as a number in an isolated mouth, so
  // `\csname chessdiag\@roman\the\@diagramsbuilt\endcsname` (texmate.sty:546)
  // read `\the` alone, errored, and the leaked count ended the name early
  // ("Extra \endcsname" ×33; Perl's re-parse mouth falls through to the
  // outer stream by accident, DIVERGENCES #221). Token bodies, as latex.ltx.
  RawTeX!(r"\def\@arabic#1{\number #1}");
  // latex.ltx L15715: \def\two@digits#1{\ifnum#1<10 0\fi\number#1}
  // Zero-pad a number to at least two digits (date/time formatting helper,
  // used by \today and many class/package date macros). Faithful literal
  // port of the kernel `\def`. Was undefined in Rust → packages calling it
  // directly errored and cascaded (witness 2206.12768: undefined:\two@digits
  // → expected:<relationaltoken> in the surrounding \ifnum). Perl defines it
  // via the kernel; minimal repro `\two@digits{7}` → Rust nothing / Perl 07.
  DefMacro!("\\two@digits{}", r"\ifnum#1<10 0\fi\number#1");
  // latex.ltx L6977-6982: \@removeelement{elt}{list}{\cmd} — remove the
  // comma-list element `elt` from `list`, store the result in `\cmd`.
  // Faithful literal port of the kernel `\def` (nested delimited macros over
  // `\reserved@a`/`\reserved@b`). Was undefined in Rust; Perl defines it via
  // the kernel. Used by grfext and other comma-list-manipulating packages
  // (witness 2309.13586 chain). `\@empty` already exists; `\reserved@a/b` are
  // scratch macros defined inline by the body.
  DefMacro!(
    "\\@removeelement{}{}{}",
    r"\def\reserved@a##1,#1,##2\reserved@a{##1,##2\reserved@b}\def\reserved@b##1,\reserved@b##2\reserved@b{\ifx,##1\@empty\else##1\fi}\edef#3{\expandafter\reserved@b\reserved@a,#2,\reserved@b,#1,\reserved@a}"
  );
  // latex.ltx L7634: \protected\def\leavevmode@ifvmode{\ifvmode\expandafter\indent\fi}
  // Emit \indent only when currently in vertical mode (used by \enspace and
  // by `\vcenter`/box helpers). Was undefined in Rust; Perl defines it via the
  // kernel. `\protected` (matched here) so it survives \edef/serialization
  // unexpanded — it surfaced inside serialized .bbl math (witness 2312.14913).
  // Faithful port; \ifvmode/\indent already exist.
  DefMacro!("\\leavevmode@ifvmode", r"\ifvmode\expandafter\indent\fi", protected => true);
  // latex.ltx:17341-17350 (TL 2025): \@starttoc{ext} — input the .ext toc-style file
  // and (re)open it for writing the \contentsline entries. Faithful literal
  // port; in LaTeXML the file I/O is in-memory-cached (\openout/\@input) and
  // the actual TOC is built from the captured \contentsline entries during
  // post-processing, so this just lets packages that drive custom lists via
  // \@starttoc{loa}/etc. run without erroring. Was undefined in Rust; Perl
  // defines it via the kernel (witness 2211.02345). All deps
  // (\@input/\newwrite/\if@filesw/\@nobreakfalse) already exist.
  // TeX prints the list where `\@input` reads it; the `.toc` here is never written, so `\lx@starttoc@list` puts the
  // kernel's list of `<ext>` there, untitled (sect04.rs `\lx@kernel@listof`): a class's or document's book.cls-shaped
  // `\tableofcontents` (`\chapter*{\contentsname}\@starttoc{toc}`) kept its heading and lost its list, as in Perl
  // (KNOWN_PERL_ERRORS #1404, OXIDIZED_DESIGN_DIVERGENCES #1241). The body still opens with parskip.sty:73's patch
  // target `\begingroup \makeatletter`.
  DefMacro!(
    "\\@starttoc{}",
    r"\begingroup\makeatletter\lx@starttoc@list{#1}\@input{\jobname.#1}\if@filesw\expandafter\newwrite\csname tf@#1\endcsname\immediate\openout \csname tf@#1\endcsname \jobname.#1\relax\fi\@nobreakfalse\endgroup"
  );
  // Under the kernel's name too, for tocloft_sty.rs. A binding that has already put the list in place (memoir_cls.rs
  // `\newlistof`) lets this be `\@gobble` in its group.
  Let!("\\lx@kernel@starttoc", "\\@starttoc");
  RawTeX!(r"\def\lx@starttoc@list#1{\lx@starttoc@listof{#1}{}}");
  // `\lx@starttoc@listof{<ext>}{<title>}`: the list of `<ext>`, for `toc` and the lists floats fill (`\ext@figure`,
  // `\ext@table`, each `\ext@<type>` with an `\ftype@<type>`), titled `<title>` (OXIDIZED_DESIGN_DIVERGENCES #1241).
  DefMacro!("\\lx@starttoc@listof{}{}", sub[(ext, title)] {
    let in_document = x_equals(&T_CS!("\\@nodocument"), &T_CS!("\\relax"));
    let name = do_expand(ext.clone())?.to_string();
    // (the list `\ext@<type>` names, as `\jobname.<ext>` names its file)
    let lists_into = |float_type: &str| -> Result<bool> {
      let ext_cs = T_CS!(s!("\\ext@{float_type}"));
      Ok(IsDefined!(&ext_cs) && do_expand(ext_cs)?.to_string() == name)
    };
    let float_list = || -> Result<bool> {
      for float_type in ["figure", "table"].into_iter().map(str::to_string).chain(defined_names_after_prefix("\\ftype@")) {
        if lists_into(&float_type)? {
          return Ok(true);
        }
      }
      Ok(false)
    };
    if in_document && !name.is_empty() && (name == "toc" || float_list()?) {
      let mut tokens = vec![T_CS!("\\lx@kernel@listof"), T_BEGIN!()];
      tokens.extend(ext.unlist());
      tokens.extend([T_END!(), T_BEGIN!()]);
      tokens.extend(title.unlist());
      tokens.push(T_END!());
      Tokens::new(tokens)
    } else {
      title
    }
  });
  DefMacro!("\\arabic{}", sub[(value)] {
    let ctr_expansion = Expand!(value).to_string();
    let ctr_value = CounterValue!(&ctr_expansion).value_of();
    ExplodeText!(ctr_value)
  });

  RawTeX!(r"\def\@roman#1{\romannumeral #1}");
  // The counter-name wrappers keep their closures (`radix::*` extends past z
  // where latex.ltx's `\alph` = `\expandafter\@alph\csname c@#1\endcsname`
  // would raise `\@ctrerr`; DIVERGENCES #221 covers the `\@`-forms only).
  DefMacro!("\\roman{}", sub[(token)] {
    let ctr = Expand!(token).to_string();
    ExplodeText!(radix::radix_roman(CounterValue!(&ctr).value_of()))
  });
  RawTeX!(r"\def\@Roman#1{\expandafter\@slowromancap\romannumeral #1@}");
  // latex.ltx:10209-10215 (was undefined here).
  RawTeX!(r"\def\@slowromancap#1{\ifx @#1\else\if i#1I\else\if v#1V\else\if x#1X\else\if l#1L\else\if c#1C\else\if d#1D\else \if m#1M\else#1\fi\fi\fi\fi\fi\fi\fi\expandafter\@slowromancap\fi}");
  DefMacro!("\\Roman{}", sub[(token)] {
    let ctr = Expand!(token).to_string();
    ExplodeText!(radix::radix_up_roman(CounterValue!(&ctr).value_of()))
  });
  RawTeX!(r"\def\@alph#1{\ifcase#1\or a\or b\or c\or d\or e\or f\or g\or h\or i\or j\or k\or l\or m\or n\or o\or p\or q\or r\or s\or t\or u\or v\or w\or x\or y\or z\else\@ctrerr\fi}");
  DefMacro!("\\alph{}", sub[(token)] {
    let ctr = Expand!(token).to_string();
    ExplodeText!(radix::radix_alpha(CounterValue!(&ctr).value_of()))
  });
  RawTeX!(r"\def\@Alph#1{\ifcase#1\or A\or B\or C\or D\or E\or F\or G\or H\or I\or J\or K\or L\or M\or N\or O\or P\or Q\or R\or S\or T\or U\or V\or W\or X\or Y\or Z\else\@ctrerr\fi}");
  DefMacro!("\\Alph{}", sub[(token)] {
    let ctr = Expand!(token).to_string();
    ExplodeText!(radix::radix_up_alpha(CounterValue!(&ctr).value_of()))
  });

  RawTeX!(r"\def\@fnsymbol#1{\ifcase#1\or \TextOrMath\textasteriskcentered *\or \TextOrMath \textdagger \dagger\or \TextOrMath \textdaggerdbl \ddagger \or \TextOrMath \textsection  \mathsection\or \TextOrMath \textparagraph \mathparagraph\or \TextOrMath \textbardbl \|\or \TextOrMath {\textasteriskcentered\textasteriskcentered}{**}\or \TextOrMath {\textdagger\textdagger}{\dagger\dagger}\or \TextOrMath {\textdaggerdbl\textdaggerdbl}{\ddagger\ddagger}\else \@ctrerr \fi}");
  // latex.ltx's, which reads the class's `\@fnsymbol` (lms.cls:1747, 0712.0944; qjmam.cls:511, 1712.07561) and ends with
  // its table; Perl's formats a table of its own (latex_constructs.pool.ltxml:3081).
  RawTeX!(r"\def\fnsymbol#1{\expandafter\@fnsymbol\csname c@#1\endcsname}");
  note_step::load()?;

  Ok(())
}

/// What `\@ifdefinable` means where a declaration asks it (latex.ltx:1243-1246, :1296-1309).
#[derive(PartialEq)]
enum Definability {
  /// The kernel's test (`\@@ifdefinable`): ours, `is_definable_latex` and the caller's own yields.
  Kernel,
  /// `\@rc@ifdefinable`: any name is definable, and `\@ifdefinable` is the kernel's again (set here).
  Granted,
  /// A macro of the document's: the caller hands it the name and the definition.
  Own,
}

fn current_ifdefinable() -> Definability {
  let asked = T_CS!("\\@ifdefinable");
  if x_equals(&asked, &T_CS!("\\@@ifdefinable")) {
    Definability::Kernel
  } else if x_equals(&asked, &T_CS!("\\@rc@ifdefinable")) {
    Let!("\\@ifdefinable", "\\@@ifdefinable");
    Definability::Granted
  } else {
    Definability::Own
  }
}

/// `\renew@command` and `\declare@robustcommand` define by `\new@command` under `\@rc@ifdefinable` (latex.ltx:1294,
/// :1402, :1425), which leaves `\@ifdefinable` the kernel's, whatever it meant before.
fn restore_kernel_ifdefinable() {
  if !x_equals(&T_CS!("\\@ifdefinable"), &T_CS!("\\@@ifdefinable")) {
    Let!("\\@ifdefinable", "\\@@ifdefinable");
  }
}

/// The arguments of a declaration as braced groups, for `\lx@define@command` and `\lx@define@environment`: the
/// leading ones, `{1}{<default>}` or `{}{}`, then the bodies.
fn braced_declaration<const N: usize, const M: usize>(
  leading: [Tokens; N],
  opt: Option<Tokens>,
  bodies: [Tokens; M],
) -> Vec<Token> {
  let flag = if opt.is_some() {
    Tokens!(T_OTHER!("1"))
  } else {
    Tokens!()
  };
  let groups = leading
    .into_iter()
    .chain([flag, opt.unwrap_or_default()])
    .chain(bodies);
  groups
    .flat_map(|group| {
      let mut braced = vec![T_BEGIN!()];
      braced.extend(group.unlist());
      braced.push(T_END!());
      braced
    })
    .collect()
}

/// Defines `\cs` as `\renew@command` does, with no question asked.
fn define_command(
  cs: &Token,
  nargs: i64,
  opt: Option<Tokens>,
  body: &Tokens,
  star: bool,
  protected: bool,
) -> Result<Vec<Digested>> {
  let macro_args = optional_command_args(cs, nargs, opt, body, star)?;
  let options = declared_options(star, protected, nargs > 0);
  def_macro(*cs, macro_args, body.clone(), Some(options))?;
  Ok(vec![])
}

/// Is `token` a plain character whose control sequence is defined (`o`: `\o`)?
fn character_names_a_command(token: &Token) -> bool {
  !token.is_active_or_cs() && token.group_step() == 0 && is_defined_token(&T_CS!(s!("\\{token}")))
}

/// The prefix a declarator gives its macro (latex.ltx:1229-1233, :1281, :1331): unstarred, one with arguments and an
/// environment's end half (`prefixed`) are `\long`; starred, the arguments end at a `\par` (tex.web §392).
fn declared_options(star: bool, protected: bool, prefixed: bool) -> ExpandableOptions {
  ExpandableOptions {
    protected,
    long: !star && prefixed,
    tex_declared: star && prefixed,
    ..ExpandableOptions::default()
  }
}

/// The same for `\@argdef` and its kin, called by a file's own code under the prefix `\l@ngrel@x` is then. Its arguments
/// are never checked: a class's binding does not leave `\l@ngrel@x` as the class does (article.cls: `\long`).
fn low_level_options(nargs: i64) -> Result<ExpandableOptions> {
  let (star, protected) = declared_prefix()?;
  let options = declared_options(star, protected, nargs > 0);
  Ok(ExpandableOptions { tex_declared: false, ..options })
}

/// `\@newenv`'s two definitions (latex.ltx:1324-1331): starred, the begin macro is not `\long`; the end macro takes
/// the prefix too.
fn define_environment(
  name: &str,
  nargs: i64,
  opt: Option<Tokens>,
  begin: Tokens,
  end: Tokens,
  star: bool,
  protected: bool,
) -> Result<()> {
  define_environment_begin(name, nargs, opt, begin, star, protected)?;
  define_environment_end(name, end, star, protected)
}

fn define_environment_begin(
  name: &str,
  nargs: i64,
  opt: Option<Tokens>,
  begin: Tokens,
  star: bool,
  protected: bool,
) -> Result<()> {
  let name_cs = T_CS!(s!("\\{name}"));
  let converted_args = optional_command_args(&name_cs, nargs, opt, &begin, star)?;
  let options = declared_options(star, protected, nargs > 0);
  def_macro(name_cs, converted_args, begin, Some(options))
}

fn define_environment_end(name: &str, end: Tokens, star: bool, protected: bool) -> Result<()> {
  let options = declared_options(star, protected, true);
  def_macro(T_CS!(s!("\\end{name}")), None, end, Some(options))?;
  yield_guessed_environment(name);
  Ok(())
}

/// `\@newenv` under a document's own `\@ifdefinable` (latex.ltx:1324-1331): the macro is asked about the begin code
/// alone; the end code is defined after it, whatever it answers (0 `!` in pdflatex).
fn ask_own_ifdefinable_environment(
  name: &str,
  nargs: i64,
  opt: Option<Tokens>,
  begin: Tokens,
  end: Tokens,
) -> Tokens {
  let braced_name = || Tokens::new(ExplodeText!(name));
  let mut ask = vec![
    T_CS!("\\@ifdefinable"),
    T_CS!(s!("\\{name}")),
    T_BEGIN!(),
    T_CS!("\\lx@define@environment"),
  ];
  ask.extend(braced_declaration(
    [braced_name(), Tokens::new(ExplodeText!(nargs.to_string()))],
    opt,
    [begin],
  ));
  ask.extend([T_END!(), T_CS!("\\lx@define@environment@end"), T_BEGIN!()]);
  ask.extend(braced_name().unlist());
  ask.extend([T_END!(), T_BEGIN!()]);
  ask.extend(end.unlist());
  ask.push(T_END!());
  Tokens::new(ask)
}

/// Ends a declarator's reading of its star and options, whose last peek leaves `\@let@token` as the `{` before the body,
/// or the `[` of a default (latex.ltx:1235-1261, 1310-1335, 1756-1771 `\futurelet`, a local assignment; cs0412048,
/// 0709.2962; a body of one token without braces is not told apart), and gives the prefix (`declared_prefix`).
fn end_declarator_read(default_given: bool) -> Result<(bool, bool)> {
  let peeked = T_CS!("\\@let@token");
  let last = if default_given {
    T_OTHER!("[")
  } else {
    T_BEGIN!()
  };
  // (a paper makes thousands of definitions, 1511.01113: let only where it changes the meaning)
  if !x_equals(&peeked, &last) {
    let_i(&peeked, &last, Some(Scope::Local));
  }
  declared_prefix()
}

/// The prefix a declarator left in `\l@ngrel@x` (latex.ltx:1229-1233, :1274-1282): is it the starred form's (none), does
/// it hold `\protected`?
fn declared_prefix() -> Result<(bool, bool)> {
  let prefix = T_CS!("\\l@ngrel@x");
  if x_equals(&prefix, &T_CS!("\\long")) {
    return Ok((false, false));
  }
  if x_equals(&prefix, &T_CS!("\\relax")) {
    return Ok((true, false));
  }
  let prefix = do_expand(prefix)?.unlist();
  let holds = |name: &str| prefix.iter().any(|t| x_equals(t, &T_CS!(name)));
  Ok((!holds("\\long"), holds("\\protected")))
}

/// The document's `name` environment replaces the one OmniBus guessed, whose `\begin{name}` constructor `\begin` would
/// otherwise look up first (`state::document_redefines_guess`; BM Q3.12: under OmniBus the document wins).
fn yield_guessed_environment(name: &str) {
  for cs in [T_CS!(s!("\\begin{{{name}}}")), T_CS!(s!("\\end{{{name}}}"))] {
    if document_redefines_guess(&cs) {
      assign_meaning(&cs, Stored::None, None);
    }
  }
}

/// `\counterwithin`'s `[format]`, `\arabic` when absent (latex.ltx `O{\arabic}`); a wholly braced value
/// loses its braces as ltcmd strips them (`[{\arabic}]`, tcolorbox 6.10's `\exp_args:NNo`).
fn counter_format(format: Option<Tokens>) -> Vec<Token> {
  match format {
    Some(format) => format.strip_braces().unlist(),
    None => vec![T_CS!("\\arabic")],
  }
}

/// `convert_latex_args` for a command `\@xargdef` defines with its internal ([`define_optional_internal`]): the
/// optional parameter names the call (`TestoptCall`; guard `perfect_kernel_batchregfixo::
/// hyperref_pdf_string_gobbles_testopt_and_let`).
fn optional_command_args(
  cs: &Token,
  nargs: i64,
  opt: Option<Tokens>,
  body: &Tokens,
  star: bool,
) -> Result<Option<Parameters>> {
  // (checked once for the two conversions below)
  let nargs = latex_arg_count(nargs)? as i64;
  let internal = match opt {
    Some(_) => define_optional_internal(
      cs,
      convert_latex_args(nargs, Some(Tokens!()))?,
      body,
      star,
      None,
    )?,
    None => None,
  };
  let args = convert_latex_args(nargs, opt)?;
  Ok(match internal {
    Some(internal) => args.map(|args| args.with_testopt_call(TestoptCall::kernel(internal))),
    None => args,
  })
}

/// latex.ltx:1245-1257 `\@xargdef`: a command with an optional argument is `\@protected@testopt\cs\\cs{<default>}`,
/// and the macro reading `[#1]` and the rest is the internal `\\cs`, the name `\csname\string\cs\endcsname` reaches.
/// Our `\cs` reads its optional argument itself (Perl's `convertLaTeXArgs`), so the internal is defined beside it for
/// code that calls it directly: the amsart idiom `\edef\cs{\@dblarg\csname\string\cs\endcsname}` (bcp.cls:151-153,
/// cmfne.cls:460,483), whose `\cs` otherwise never stored its argument (witnesses 1510.00296, 1704.01336, 1207.2066,
/// 2003.00661, 2210.02246). Every declarator built on `\@xargdef` has it: `\newcommand`, `\renewcommand`,
/// `\providecommand`, the begin macro of `\newenvironment`/`\renewenvironment` (`\@newenv`'s `\new@command`,
/// latex.ltx:1324-1331), and `\DeclareRobustCommand`'s inner `\cs␣` (`\new@command` of it, :1412-1428; the internal is
/// `\\cs␣`). A starred
/// declarator's internal is not `\long` either (`\l@ngrel@x`, :1229-1233). It reads `[…]` as `\@yargdef` does here (an
/// optional argument, where LaTeX's requires the brackets). Not for an active character, whose `\string` names another
/// control sequence (`~`'s would be `\~`). The null control sequence's is `\\csname\endcsname`, as `\string` prints it
/// (tex.web §263), never `\\` (2410.07647; guard `perfect_kernel_batch131fix::null_cs_optional_internal_keeps_the_line_break`). A `\renewcommand`, `\DeclareRobustCommand` or `\newenvironment` the lock
/// refuses still defines its internal, as `\@xargdef` does: only `\csname\string\cs\endcsname` reaches it, the class's own
/// code, and that is how the class's refused setter is replayed (cmfne.cls:462-483 `\renewcommand{\author}[2][]` then
/// the `\@dblarg` `\edef`, whose `\firstshortauthor` its `\enddoc@text` prints; 2210.02246). No binding defines a `\\cs`
/// internal of its own (a locked one would refuse the class's); twoopt's and xargs's declarators make the document's,
/// as their .sty files do. A locked `\renewenvironment` is refused whole, its stores
/// recorded; a `\newcommand`/`\providecommand` of a defined name defines none, as LaTeX's.
/// OXIDIZED_DESIGN #567; guards `perfect_kernel_batch66b::{newcommand_optional_argument_defines_its_internal_macro,
/// every_xargdef_declarator_defines_the_internal_macro, refused_dblarg_setter_reaches_its_internal}`.
/// Returns the internal, `None` for an active character; twoopt's and xargs's declarators give their own `params`.
pub fn define_optional_internal(
  cs: &Token,
  params: Option<Parameters>,
  body: &Tokens,
  star: bool,
  scope: Option<Scope>,
) -> Result<Option<Token>> {
  if cs.get_catcode() != Catcode::CS {
    return Ok(None);
  }
  // (named as `\string` prints the command: the null control sequence's `\csname\endcsname` (tex.web §263), whose
  // internal is `\\csname\endcsname` — `"\\" + "\"` named `\\` itself, so `\expandafter\newcommand\expandafter
  // {\csname\endcsname}[1][x]{…}` replaced the line break: 2410.07647, changes' `\csname\Changes@commandname\endcsname`)
  let name = cs.to_string();
  let printed = if name == "\\" {
    "\\csname\\endcsname"
  } else {
    name.as_str()
  };
  let internal = T_CS!(s!("\\{}", printed));
  let prefixed = params
    .as_ref()
    .is_some_and(|params| !params.get_parameters().is_empty());
  let options = ExpandableOptions {
    scope,
    ..declared_options(star, false, prefixed)
  };
  def_macro(internal, params, body.clone(), Some(options))?;
  Ok(Some(internal))
}

/// A token `\UseTextAccent` does not read as its undelimited argument: an alignment tab, a math shift, a closing brace,
/// `\end`, or a row end in an alignment — where pdflatex's reading it breaks the cell, formula, group or environment
/// it ends (latex.ltx:9958; tipa.sty:429-458 `\!` before `&`). Witness 2609.13770 (`\crefname{section}{\S\!}`).
fn ends_accent_argument(token: &Token) -> bool {
  matches!(
    token.get_catcode(),
    Catcode::END | Catcode::MATH | Catcode::ALIGN
  ) || *token == T_CS!("\\end")
    || (lookup_alignment().is_some()
      && ["\\\\", "\\cr", "\\crcr", "\\tabularnewline"]
        .iter()
        .any(|row_end| *token == T_CS!(*row_end)))
}

/// Whether an encoding's one-argument command sets its argument and nothing else, its font aside (tipa.sty:429
/// `\DeclareTextCommand{\;}{T3}[1]{#1}`, :389 `\*`); its composites are looked past.
fn hands_on_its_argument(ecs: &Token) -> Result<bool> {
  let declared = match lookup_definition(&T_CS!(s!("{ecs}@orig")))? {
    Some(defn) => Some(defn),
    None => lookup_definition(ecs)?,
  };
  let Some(ExpansionBody::Tokens(body)) = declared.as_deref().and_then(Definition::get_expansion)
  else {
    return Ok(false);
  };
  let bare = body.unlist_ref();
  let bare = match bare.as_slice() {
    [first, inner @ .., _] if first.group_step() > 0 => Tokens::new(inner.to_vec()),
    _ => body.clone(),
  };
  Ok(matches!(
    crate::tex_character::after_font_setup(&bare).unlist_ref().as_slice(),
    [only] if only.get_catcode() == Catcode::ARG
  ))
}

/// The encoding dispatcher a declared text command becomes (latex.ltx `\@changed@cmd`, :9871-9888): while typesetting,
/// the encoding's `\<\cf@encoding>\cs`, else the default `\?\cs`, its `\fi` gone before the command reads an argument
/// (`\expandafter\endcsname`, as :9885); under any other `\protect` (`\protected@edef`, `\typeout`), `\noexpand\cs`.
/// Perl omits that test (latex_constructs.pool.ltxml:2594-2628), and a default `\UseTextAccent{T3}\cs` expanded to
/// itself forever (1404.7832, 2610.19616). Recognised by [`text_command_dispatched_name`]. `protected`: a plain
/// `\edef` does not expand it either; a bound symbol was an unexpandable primitive there before.
fn def_text_command_dispatcher(cs: &Token, protected: bool) -> Result<()> {
  // (the command itself, one token, goes before each part: a name re-read as text splits at a digit, `\textone1`)
  let parts = [
    TokenizeInternal!(r"\fi\expandafter\ifx\csname\cf@encoding\string"),
    TokenizeInternal!(r"\endcsname\relax\csname?\string"),
    TokenizeInternal!(r"\expandafter\endcsname\else\csname\cf@encoding\string"),
    TokenizeInternal!(r"\expandafter\endcsname\fi"),
  ];
  let mut body: Vec<Token> = Vec::new();
  for name in TEXT_COMMAND_DISPATCH_HEAD {
    body.push(T_CS!(name));
  }
  for part in parts {
    body.push(*cs);
    body.extend(part.unlist());
  }
  def_macro(
    *cs,
    None,
    ExpansionBody::Tokens(Tokens::new(body)),
    Some(ExpandableOptions {
      protected,
      ..ExpandableOptions::default()
    }),
  )
}

/// `\cs` as latex.ltx's `\DeclareTextSymbol` defines it (`\@dec@text@cmd`, :9832-9852): `\@current@cmd \cs <glyph>`, one
/// unexpandable token while typesetting (:9865-9870; stringstrings' `\if`, 2505.05078; OXIDIZED_DESIGN_DIVERGENCES #1211).
/// The glyph has a private name as LaTeX's `\<enc>\cs`: `\DeclareRobustCommand\cs` writes `\cs␣` (1903.03431, 2105.14863, 2312.07145).
fn def_text_symbol(name: &str, glyph: char) -> Result<()> {
  let cs = T_CS!(name);
  def_primitive(cs, None, Some(glyph.into()), PrimitiveOptions::default())?;
  let inner = private_name(&cs)?;
  def_macro(
    cs,
    None,
    ExpansionBody::Tokens(Tokens!(T_CS!("\\@current@cmd"), cs, inner)),
    None,
  )
}

/// The encodings declared so far: the `\cdp@elt{<enc>}{…}{…}{…}` entries of `\cdp@list` (`\DeclareFontEncoding`).
fn declared_encodings() -> Result<Vec<String>> {
  let mut encodings = Vec::new();
  // The stored list as written: expanding it would expand each entry's `\default@family` too.
  let list = match lookup_definition(&T_CS!("\\cdp@list"))? {
    Some(defn) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => body.unlist_ref().to_vec(),
      _ => return Ok(encodings),
    },
    None => return Ok(encodings),
  };
  let elt = T_CS!("\\cdp@elt");
  let mut tokens = list.iter().peekable();
  while let Some(t) = tokens.next() {
    if *t != elt
      || tokens
        .peek()
        .is_none_or(|b| b.get_catcode() != Catcode::BEGIN)
    {
      continue;
    }
    tokens.next();
    let mut name = String::new();
    for t in tokens.by_ref() {
      if t.get_catcode() == Catcode::END {
        break;
      }
      name.push_str(&t.to_string());
    }
    encodings.push(name);
  }
  Ok(encodings)
}

/// A binding's fixed text symbols of one encoding (`textcomp_sty.rs`'s TS1 symbols) declared as the kernel declares
/// them: `\DeclareTextSymbol{\cs}{<enc>}{…}` makes `\<enc>\cs` the glyph and `\cs` the encoding dispatcher
/// (latex.ltx `\@dec@text@cmd`, :9832-9855), `\DeclareTextSymbolDefault{\cs}{<enc>}` (:9983) the default `\?\cs`. An
/// encoding declared later then speaks for itself — lgrenc.def:184 `\DeclareTextSymbol{\textmu}{LGR}{109}` prints μ
/// in Greek text where the fixed primitive printed TS1's µ (Perl alike, textcomp.sty.ltxml:152). Each encoding
/// declared before has its own `\E\cs` set to the glyph too: the dumped ones are raw (OT1's `\textsterling` an
/// italic `$`, ot1enc.def), and the binding's Unicode is what they stand for.
pub fn declare_bound_text_symbols(encoding: &str, names: &[&str]) -> Result<()> {
  let encodings = declared_encodings()?;
  for name in names {
    let cs = T_CS!(*name);
    if lookup_definition(&cs)?.is_none() {
      continue;
    }
    let_i(&T_CS!(s!("\\{encoding}{name}")), &cs, None);
    let_i(&T_CS!(s!("\\?{name}")), &cs, None);
    for other in &encodings {
      let ecs = T_CS!(s!("\\{other}{name}"));
      if lookup_definition(&ecs)?.is_some() {
        let_i(&ecs, &cs, None);
      }
    }
    def_text_command_dispatcher(&cs, true)?;
    assign_value(
      &s!("{BOUND_TEXT_SYMBOL}{name}"),
      Stored::String(pin(encoding)),
      Some(Scope::Global),
    );
  }
  Ok(())
}

/// Set while `\lx@guess@newtheorem` runs a binding's guessed declaration: `\newtheorem` then claims no name (its
/// `lx@newtheorem@document@<name>` key), so the document's own declaration replaces the guess.
const GUESSING_NEWTHEOREM: &str = "lx@newtheorem@guessing";

/// The state key, by command, of the encoding whose `\<enc>\cs` holds a bound symbol's glyph
/// (`declare_bound_text_symbols`).
const BOUND_TEXT_SYMBOL: &str = "lx@text@bound@";

/// The binding's glyph for a bound text symbol (`declare_bound_text_symbols`): `\<enc>\cs`.
fn bound_text_symbol(cs_str: &str) -> Option<Token> {
  match lookup_value(&s!("{BOUND_TEXT_SYMBOL}{cs_str}")) {
    Some(Stored::String(encoding)) => Some(T_CS!(with(encoding, |enc| s!("\\{enc}{cs_str}")))),
    _ => None,
  }
}

/// Is the declaration read from its encoding's definition file, `<enc>enc.def` (fontenc inputs
/// `\lowercase{<enc>}enc.def`, ltoutenc.dtx)? Such a file builds a symbol from its font's slots — t2aenc.def:70's
/// `{\%\char 24 }` for ‰, ot4enc.def:106's italic `$` for £ — and the character so built is the one a bound symbol's
/// binding names; a document's own declaration, in any other file, is the author's.
fn reading_encoding_file(encoding: &str) -> bool {
  let file = s!("{}enc.def", encoding.to_lowercase());
  with(get_locator().get_source(), |source| {
    source.rsplit('/').next() == Some(file.as_str())
  })
}

/// A class that `\renewenvironment`s a locked frontmatter environment keeps
/// that field in its own stores, which the lock never lets it fill — wkmgr.cls
/// :190 `{abstract}` = `\global\setbox\abspagebox\vbox\bgroup…`, read by its
/// `\maketitle` (:157 `\ifvoid\abspagebox` → "*** Nie podano streszczenia ***");
/// mcmthesis.cls:165 `\RenewEnviron{abstract}{\xdef\@abstract{…}}` (environ
/// renews through `\renewenvironment`), read by `\make@abstract` ("\@abstract
/// undefined"). The frontmatter carries the field, so inside the class
/// `\maketitle` deposit (sect05.rs) those stores read GIVEN AND EMPTY — the
/// environment analogue of K11's `\lx@captured@stores` (frontmatter_stores.rs):
/// every `\setbox` target of the dropped bodies an empty box, every
/// `\def`-family target and the field's conventional `\@<name>` store (as
/// `\@title` is) empty. Appended to `\lx@dropped@env@stores`, which the
/// deposit runs in its group. Guard:
/// `perfect_kernel_batch56::class_maketitle_reads_a_dropped_environment_store_as_given`.
///
/// The target is the name TeX reads after the `\def`-family or `\setbox` token: an `\expandafter` chain between them
/// (rmmcart.cls:418 `\expandafter\gdef\expandafter\abstracts@ve\expandafter{\@grabstract}`) has run before the
/// assignment, so it is skipped; a name built by `\csname` is not known until then, so none is recorded. A target that
/// is not a store — a primitive, an unexpandable or Rust-bodied kernel command, a locked definition — is never nulled
/// (`nullable_store`): read as the `\gdef`'s target, the `\expandafter` of 2104.09383 became `\let\expandafter\@empty`,
/// which escaped the deposit's group and looped the paper's tikz-cd. Guard:
/// `perfect_kernel_batch68f::dropped_store_skips_the_expandafter_chain_to_the_defined_name`.
fn record_dropped_environment_stores(name: &str, bodies: &[&Tokens]) -> Result<()> {
  let mut nulls: Vec<Token> = Vec::new();
  for body in bodies {
    let toks = body.unlist_ref();
    for (i, t) in toks.iter().enumerate() {
      if t.get_catcode() != Catcode::CS {
        continue;
      }
      let is_setbox = t.with_str(|s| s == "\\setbox");
      if !is_setbox && !t.with_str(|s| matches!(s, "\\def" | "\\gdef" | "\\edef" | "\\xdef")) {
        continue;
      }
      let Some(target) = dropped_store_target(&toks[i + 1..]) else {
        continue;
      };
      if is_setbox {
        // Only a store that exists when the deposit runs: resphilosophica's
        // renewal writes amsart's `\abstractbox`, which our amsart binding
        // never allocates.
        nulls.extend([
          T_CS!("\\lx@ifdefined"),
          target,
          T_CS!("\\setbox"),
          target,
          T_CS!("\\hbox"),
          T_BEGIN!(),
          T_END!(),
          T_CS!("\\fi"),
        ]);
      } else if nullable_store(&target) {
        nulls.extend([T_CS!("\\let"), target, T_CS!("\\@empty")]);
      }
    }
  }
  let store = T_CS!(s!("\\@{name}"));
  nulls.extend([
    T_CS!("\\lx@ifdefined"),
    store,
    T_CS!("\\else"),
    T_CS!("\\let"),
    store,
    T_CS!("\\@empty"),
    T_CS!("\\fi"),
  ]);
  let acc = T_CS!("\\lx@dropped@env@stores");
  let mut body = match lookup_definition(&acc)?.and_then(|d| d.get_expansion().cloned()) {
    Some(ExpansionBody::Tokens(prev)) => prev.unlist(),
    _ => Vec::new(),
  };
  body.extend(nulls);
  def_macro(
    acc,
    None,
    ExpansionBody::from(Tokens::new(body)),
    Some(ExpandableOptions {
      scope: Some(Scope::Global),
      ..ExpandableOptions::default()
    }),
  )
}

/// The name a `\def`-family or `\setbox` token assigns, read from the tokens after it: spaces and `\expandafter`s
/// skipped, `None` for a `\csname`-built name or a non-CS (an active character's store is not a frontmatter field).
/// TeX does not expand after `\def`, so an `\expandafter` behind a `\gdef` is used up only when another one precedes
/// the `\gdef` (rmmcart.cls:418 `\expandafter\gdef\expandafter\abstracts@ve\expandafter{…}`, 2104.09383). Behind a
/// bare `\gdef` TeX's target is that `\expandafter` itself, which the deposit could not null anyway (`nullable_store`
/// refuses a primitive); the name after it is recorded instead, at most a store the class never fills. Used by
/// `record_dropped_environment_stores`.
fn dropped_store_target(after: &[Token]) -> Option<Token> {
  let target = after.iter().find(|n| {
    n.get_catcode() != Catcode::SPACE
      && !(n.get_catcode() == Catcode::CS && n.with_str(|s| s == "\\expandafter"))
  })?;
  (target.get_catcode() == Catcode::CS && !target.with_str(|s| s == "\\csname")).then_some(*target)
}

/// May the deposit null this `\def`-family target? Only a store: undefined, `\let` to `\relax`, or a macro with a
/// token body. A primitive, a register, a Rust-bodied (kernel) expandable or a locked definition is a command, not a
/// field the class fills.
fn nullable_store(target: &Token) -> bool {
  if target.with_str(name_carries_lock) {
    return false;
  }
  match lookup_meaning(target) {
    None => true,
    Some(Stored::Expandable(ref m)) => matches!(m.get_expansion(), Some(ExpansionBody::Tokens(_))),
    Some(_) => !is_defined_token(target) && !target.with_str(|s| s == "\\relax"),
  }
}

/// The Cyrillic letter a text symbol names, where its encoding sets it in a Latin letter's slot. T2A, T2B and T2C
/// (t2aenc.def:230-237; t2benc.def:230-239, t2cenc.def alike) put І і Ј ј Ԛ ԛ Ԝ ԝ, and T2B/T2C also Ѕ ѕ, in the
/// slots of I i J j Q q W w S s, whose glyphs they share; X2 the same ten (x2enc.def:244-273), OT2 Ј ј at J j
/// (ot2enc.def:96,124). Any encoding whose slot decodes to an ASCII letter (X2's and OT2's maps hold the
/// Cyrillic letters themselves, #777). The fontmap reads such a
/// slot as the Latin letter — a Latin `i` typed in T2A text is that slot, and pdftotext reads the PDF's `і` as `i`
/// too — so the symbol `\cyrii` (which a UTF-8 `і` becomes, t2aenc.dfu) decoded as Latin `i`: Ukrainian "Іван",
/// Serbian "ј" spelled with Latin letters (Perl the same, latex_constructs.pool.ltxml:2614-2625;
/// OXIDIZED_DESIGN_DIVERGENCES #776). The named symbol is its letter; a slot that is no Latin letter keeps its
/// decoding. Guard `perfect_kernel_batch77s::t2a_cyrillic_i_and_je_are_cyrillic`.
fn cyrillic_letter_in_latin_slot(cs: &str, decoded: SymStr) -> SymStr {
  let letter = match cs {
    "\\CYRII" => '\u{0406}',
    "\\cyrii" => '\u{0456}',
    "\\CYRJE" => '\u{0408}',
    "\\cyrje" => '\u{0458}',
    "\\CYRQ" => '\u{051A}',
    "\\cyrq" => '\u{051B}',
    "\\CYRW" => '\u{051C}',
    "\\cyrw" => '\u{051D}',
    "\\CYRDZE" => '\u{0405}',
    "\\cyrdze" => '\u{0455}',
    _ => return decoded,
  };
  if with(decoded, |text| {
    text.len() == 1 && text.bytes().all(|b| b.is_ascii_alphabetic())
  }) {
    pin_char(letter)
  } else {
    decoded
  }
}

/// The glyph at `code` in `encoding`'s fontmap, for the text-command
/// declarations. Perl hands the Number straight to `CharDef->new` and the
/// decode indexes the map, so an out-of-range code yields no glyph
/// (`u8::try_from`, not `as u8`: a truncating cast wrapped it onto a valid
/// slot). TU's slots are Unicode code points (tuenc.def), so a TU slot past
/// the 8-bit table is the character itself: tuenc-greek.def:204
/// `\DeclareTextSymbol{\textalpha}\UnicodeEncodingName{"03B1}` (greek-fontenc
/// char-list under lualatex).
///
/// `decode_str`, not `decode`: a fontmap slot may hold more than one
/// character (the `_fontmap_multichar` side table).
fn decode_slot(code: i64, encoding: &str) -> Option<SymStr> {
  match u8::try_from(code) {
    Ok(slot) => font::decode_str(slot, Some(encoding.to_string()), false),
    Err(_) if font::is_unicode_encoding(encoding) => u32::try_from(code)
      .ok()
      .and_then(char::from_u32)
      .map(pin_char),
    Err(_) => None,
  }
}

/// The glyph of the text symbol `cs` of an encoding without a font map, whose slot says nothing: the character the
/// kernel's own encodings, T1, OT1 or TS1, give that name. An empty slot of a mapped encoding is a gap: `None`.
fn unmapped_symbol_glyph(encoding: &str, cs: &str) -> Option<SymStr> {
  if load_font_map(encoding).is_some() {
    return None;
  }
  ["T1", "OT1", "TS1"]
    .iter()
    .find_map(|kernel| declared_glyph(kernel, cs))
}

/// The glyph `\<enc>\cs` prints in `encoding`: its `\chardef`'s slot decoded there (the format's, as latex.ltx's
/// `\DeclareTextSymbol` makes it, :9860-9861), or the glyph ours holds. `None` for a macro or an undefined command.
fn declared_glyph(encoding: &str, cs: &str) -> Option<SymStr> {
  match lookup_meaning(&T_CS!(s!("\\{encoding}{cs}")))? {
    Stored::Register(defn) if defn.register_type == RegisterType::CharDef => {
      decode_slot(defn.value.clone()?.value_of(), encoding)
    },
    Stored::Primitive(defn) => match defn.replacement {
      Some(PrimitiveBody::String(glyph)) => Some(glyph),
      _ => None,
    },
    _ => None,
  }
}

/// A symbol-font name, or a font's family, series or shape, as latex.ltx's `\csname sym#1\endcsname` and
/// `\csname#2/#3/#4/#5\endcsname` read it: every space token is a space, the end of a line inside the argument too —
/// 1501.05180 declares `\DeclareSymbolFont{latex-font⏎msa}` and uses `{latex-font msa}` (OXIDIZED_DESIGN_DIVERGENCES
/// #910).
fn nfss_name(name: &Tokens) -> String {
  let spaced = name
    .unlist_ref()
    .iter()
    .map(|token| {
      if token.get_catcode() == Catcode::SPACE {
        T_SPACE!()
      } else {
        *token
      }
    })
    .collect();
  Tokens::new(spaced).to_string()
}

/// The reference of a math symbol its symbol font cannot decode, unless the slot is a recorded gap of the font
/// ([`symbol_font_lacks_slot`]: `U/eur`'s "3F, `U/msb`'s "65), when it is declared at its reference slot: the slot
/// fontmath.ltx or amsfonts/amssymb give the same name ([`reference_math_slot`]). Slot-matched means the name and the
/// slot, not the font: `\Cap` at `AMSb` "65 matches amssymb's `AMSa` "65, so only the gap record keeps it U+FFFD
/// where msbm draws nothing. The equal slot is the layout evidence the match rests on, so, unlike an accent's
/// ([`reference_accent`]), it holds in a mapped font too, at an empty slot that is no gap (msbm's negated pairs,
/// glyphs the map has no single character for). A font package that
/// redeclares a kernel or AMS name at that slot of its own font keeps the reference layout there: kpfonts' `\Delta` in
/// `U/jkpmia` at 1 (fontmath.ltx:205 `operators` "01; kpfonts.sty:679-681 `\let`s the name away first), `\Cap` in an
/// `AMSa` redeclared as `U/jkpsya` at "65 (amssymb.sty:146), raw newtxsf's `\lfloor` in `LMS/ntxsy` at 98
/// (fontmath.ltx:499). Another slot is another glyph — a variant swap (`\epsilon` at "22, `\varepsilon`'s), or
/// jkpsyb's `\precapprox` at 118, where msbm has `\succapprox` — and stays undecoded, as does a name no reference
/// declares (shuffle's `\shuffle`, OXIDIZED_DESIGN_DIVERGENCES #645). Witnesses 1604.04618, 2008.13643 (kpfonts),
/// 2506.22450 (newtxsf via wiley-article.cls), 2501.18458 (eulerpx's `\jmath`, `\partial`). OXIDIZED_DESIGN_DIVERGENCES
/// #910.
fn reference_symbol(cs: &Token, code: i64) -> Option<ReferenceSymbol> {
  cs.with_str(reference_math_slot)
    .filter(|reference| code == i64::from(reference.slot))
}

/// The reference of a math accent whose declared symbol font has no font map ([`symbol_font_has_map`]; a mapped font's
/// empty slot stays U+FFFD, `U/eur`'s "7E a gap of the font), when its name is one fontmath.ltx declares (`\acute`
/// `\grave` `\ddot` `\tilde` `\bar` `\breve` `\check` `\hat` `\vec` `\dot` `\widetilde` `\widehat` `\mathring`;
/// [`reference_math_accent`]): the token LaTeXML's own kernel binding makes of the name — its glyph, spacing or
/// combining, its `name` and stretchiness — whatever the slot. So is an over accent LaTeXML's own package bindings
/// define, where every binding defining it makes the same token (mathabx's and libertinust1math's `\widecheck` ˇ,
/// `\widebar` ¯ with newtxmath's, `\wideparen` ⏜ with fourier's, `\dddot`/`\ddddot` with amsmath's, accents' and
/// mathdots'; `\overleftrightarrow`, stretchy in amsmath and not in mathabx, is left out): mathabx.dcl's seven in
/// `U/mathx`/`U/mathb` (:191-199, :945-949; 2607.15091's `\widecheck`), newtxsf's `\dddot` `\ddddot` `\widearc` in
/// `LMS/ntxsy` 168/200/175 (newtxsf.sty:312-313, :592) and randexam.cls:1317's `\widebar`, each rendered drawing the
/// accent its name says. An accent's name is its meaning: unlike a symbol
/// (`\epsilon` at `\varepsilon`'s slot, [`reference_symbol`]), no package draws another accent under a kernel accent's
/// name, so the slot is no part of the match — and, matching no slot, the name is no layout evidence, so it is confined
/// to fonts with no map: in a mapped font an empty slot names nothing the map vouches for. Checked by rendering every
/// redeclaration in a font we cannot decode: newtxsf's `\grave` `\acute` `\check` `\breve` `\bar` `\mathring` `\hat`
/// `\dot` `\tilde` in `lettersA` (`U/ntxsfmia` 254/255/186/187/221/222/223/224/219; newtxsf.sty:301-309,
/// asmeconf.cls:2399-2407's `lettersAB` alike) and `\dot` `\ddot` `\vec` in `symbols` (`LMS/ntxsy` 164/165/174;
/// :310-311, :1332), mdsymbol's `\vec` in `U/MdSymbolE` "84 (mdsymbol.sty:1959; rendered), mathabx's `\widehat` in
/// `U/mathx` "70 (mathabx.dcl:944, as papers copy it, 2607.15091) and `\dot` `\ddot` in `U/mathb` "39/"3A (mathabx.dcl:193,195).
/// Witnesses 2106.08363 (296 hats), 1808.01384, 2406.11942, 1902.03183 (eq. 9's `\bar{u}`), 2607.15091.
/// A name no binding defines as an accent (`\myhat`) and a symbol font never declared (pdflatex: "Symbol font … is not
/// defined") stay U+FFFD with the font's Warning ([`undecodable_math_slot`]). OXIDIZED_DESIGN_DIVERGENCES #27.
fn reference_accent(cs: &Token) -> Option<BindingToken> { cs.with_str(reference_math_accent) }

/// The glyph of a symbol at its reference slot: the one LaTeXML's own kernel/amssymb binding gives the name, so a
/// paper using kpfonts gets the symbols a paper without it gets (`\Cap` ⋒, `\mid` ∣, `\lgroup` ⟮, `\jmath` ȷ); a name
/// no binding defines (the kernel's raw `\varbigtriangleup`), the slot decoded through the reference font's own map
/// (OT1, OML, OMS, OMX, msam's `AMSa`, msbm's `AMSb`).
fn reference_glyph(reference: &ReferenceSymbol) -> Option<String> {
  match reference.binding {
    Some(ref binding) => Some(binding.glyph.to_string()),
    None => load_font_map(reference.encoding)
      .and_then(|map| map.get(usize::from(reference.slot)).copied().flatten())
      .map(String::from),
  }
}

/// The presentation of a math symbol or accent its symbol font cannot decode — no glyph at its slot in the
/// declared font's map, or no map at all, and no reference slot ([`reference_symbol`]) — and what it does when printed.
/// The presentation is U+FFFD, the unrepresentable character, never the raw slot as a character: that was the glyph of
/// no font, kpfonts' `\neq` (`U/jkpsyc` 44) as `,`, a slot "0A Ω as a line break, newtx's `\lbrace` at 215 as `×`, and
/// a control slot is no XML character (1501.05180). Printed, the symbol says so once per symbol font, under
/// `missing_font_encoding` as a text symbol does (`\lx@unmapped@text@symbol`), naming the font, its encoding and family
/// (`<encoding>/<family>`; an undeclared symbol font, which has neither, by LaTeX's own name for it, `\sym<font>`), and
/// the symbol or accent and its slot; the font's further undecodable symbols say nothing more. The Warning is the box's
/// ([`latexml_core::document::absorb_warning`]), raised when the document absorbs it: a symbol declared and never used,
/// or digested only into a box never printed — program.sty's `\powersetsymbol` in a savebox (program.sty:836-837,
/// sn-jnl.cls copies), a `\settowidth`, a counter's `\the…` digested under a discarded hold — says nothing, and leaves
/// the once-per-font key unset for the symbol the document prints. A character symbol (`\DeclareMathSymbol{-}…`)
/// prints its own character (`def_math`'s rewrite), so it loses nothing and says nothing; its `name` is kept, as before, unless it sits at its own code (2307.16667's `-`; newtxsf's digits keep
/// `name="2"`). Witnesses 1604.04618, 2008.13643 (kpfonts), 1502.03923 (esvect `\fldr`), 2402.09138 (cmll
/// `\invamp`, decoded since cmll_fontmap.rs; its `\simbot` still is not), 2307.11186 (heppennames2).
/// OXIDIZED_DESIGN_DIVERGENCES #27; guards `perfect_kernel_batch89b::*`.
fn undecodable_math_slot(
  font_name: &str,
  encoding: &str,
  decl: Option<&Rc<Font>>,
  cs: &Token,
  code: i64,
  kind: &str,
) -> (String, Option<Stored>) {
  // A character symbol prints itself; its presentation only decides whether `def_math` keeps a `name`, which it keeps
  // unless the character sits at its own code — as when the raw slot was the presentation.
  if let Some(character) = cs.with_str(|name| (name.len() == 1).then(|| name.to_string())) {
    let at_own_code = character
      .chars()
      .next()
      .is_some_and(|c| i64::from(u32::from(c)) == code);
    return (
      if at_own_code {
        character
      } else {
        "\u{FFFD}".to_string()
      },
      None,
    );
  }
  // The Warning's object: the font's layout, or for an undeclared symbol font (no encoding, no family), its name as
  // LaTeX keys it, `\sym<font>` (latex.ltx's `\DeclareMathSymbol` raises "Symbol font `<font>' is not defined").
  let layout = match decl.and_then(|font| font.get_family()) {
    Some(family) => s!("{encoding}/{family}"),
    None if decl.is_none() => s!("\\sym{font_name}"),
    None => encoding.to_string(),
  };
  let font = if decl.is_none() {
    s!("Symbol font {font_name} is not declared")
  } else if !symbol_font_has_map(encoding, decl) {
    s!("Symbol font {font_name} ({layout}) has no font map")
  } else if symbol_font_lacks_slot(encoding, decl, code) {
    s!("Symbol font {font_name} ({layout}) has no character at slot \"{code:02X}")
  } else {
    s!("Symbol font {font_name} ({layout}) has no Unicode glyph at slot \"{code:02X}")
  };
  let cs_name = cs.with_str(ToString::to_string);
  let message = s!(
    "{font}: the math {kind} {cs_name} (slot \"{code:02X}) prints U+FFFD, as will any other symbol of this font it \
     cannot decode"
  );
  let warning = document::absorb_warning(
    &s!("unmapped_math_symbol_font_{font_name}"),
    "missing_font_encoding",
    &layout,
    &message,
  );
  ("\u{FFFD}".to_string(), Some(warning))
}

/// Whether a symbol font has a font map: its encoding's ([`load_font_map`]) or its family's (`U_msa`, `U_eur`, bbold's
/// `U_bbold`), as [`font_decode`] chooses them; `U` itself has none, bbold loaded or not (bbold_sty.rs). Without one,
/// nothing the font draws is known, and a kernel or package accent's name decodes it
/// ([`reference_accent`]); with one, the map says what each slot holds, and an empty slot stays U+FFFD with the
/// font's Warning ([`undecodable_math_slot`]). OXIDIZED_DESIGN_DIVERGENCES #27.
fn symbol_font_has_map(encoding: &str, decl: Option<&Rc<Font>>) -> bool {
  match decl {
    Some(font) => font::has_font_map(encoding, font),
    None => load_font_map(encoding).is_some(),
  }
}

/// Whether a symbol font is known to lack a character at `code` — its family's map records the slot as a gap of the
/// font (`U_<family>_fontmap_lacks`, generated by tftopl over every size: eurm/eurb's 17, msbm's "5F and "62-"65,
/// msam none; u_fontmap.rs `U_FONT_GAPS`), where pdflatex says "Missing character" and prints nothing — so no
/// reference name decodes it ([`reference_symbol`]): U+FFFD and the font's Warning ([`undecodable_math_slot`]). A
/// map's other empty slots hold glyphs it has no single character for: msbm's six negated relations at
/// "0A/"0B/"14/"15/"22/"23 (oz.sty:289-310, zed-csp.sty:231-232, amsfonts' `\newsymbol`), which a reference name still
/// decodes.
/// OXIDIZED_DESIGN_DIVERGENCES #27, #910.
fn symbol_font_lacks_slot(encoding: &str, decl: Option<&Rc<Font>>, code: i64) -> bool {
  let slot = code.to_string();
  let family = decl.and_then(|font| font.get_family());
  family
    .map(|family| s!("{encoding}_{family}_fontmap_lacks"))
    .into_iter()
    .chain([s!("{encoding}_fontmap_lacks")])
    .any(|key| matches!(lookup_value(&key), Some(Stored::HashString(lacks)) if lacks.contains_key(&slot)))
}

/// latex.ltx:13701-13718 `\mathchar@type`: a digit is the class itself, a token `\ifx`-equal to `\mathord`…`\mathpunct`
/// 0-6, anything else 7 (variable ord); `None` for 8 and 9, which make no math code.
fn math_class_number(sym_type: &Token) -> Option<u8> {
  if let Some(digit) = char::from_u32(sym_type.get_charcode())
    .and_then(|code| code.to_digit(10))
    .filter(|_| !sym_type.is_executable())
  {
    return u8::try_from(digit).ok().filter(|digit| *digit < 8);
  }
  let classes = [
    "\\mathord",
    "\\mathop",
    "\\mathbin",
    "\\mathrel",
    "\\mathopen",
    "\\mathclose",
    "\\mathpunct",
  ];
  Some(
    classes
      .iter()
      .position(|class| x_equals(sym_type, &T_CS!(*class)))
      .map_or(7, |class| class as u8),
  )
}

/// The math-italic class of a `\DeclareMathSymbol` math class number (`math_class_number`): a variable ord
/// (`\mathalpha`, 7) follows a math alphabet, an ord (`\mathord`, 0) does not; the other classes are no letters.
fn letters_class(class: u8) -> Option<LettersClass> {
  match class {
    7 => Some(LettersClass::Variable),
    0 => Some(LettersClass::Fixed),
    _ => None,
  }
}

/// The capital Greek letters of the math italic symbol font, `letters` (OML slots "00-"0A), by name.
const LETTERS_CAPITAL_GREEK: [(&str, &str); 11] = [
  ("Gamma", "\u{0393}"),
  ("Delta", "\u{0394}"),
  ("Theta", "\u{0398}"),
  ("Lambda", "\u{039B}"),
  ("Xi", "\u{039E}"),
  ("Pi", "\u{03A0}"),
  ("Sigma", "\u{03A3}"),
  ("Upsilon", "\u{03A5}"),
  ("Phi", "\u{03A6}"),
  ("Psi", "\u{03A8}"),
  ("Omega", "\u{03A9}"),
];

/// A binding's `\DeclareMathSymbol{\<prefix><Letter>}{<class>}{<font>}{"00…"0A}` of the eleven capital Greek letters,
/// where its original declares them. From `letters` (`Some(class)`): a `\mathalpha` letter (`LettersClass::Variable`)
/// is italic unless a math alphabet is in force, as a Latin letter (llncs.cls:379-389, svmult.cls:971-981,
/// svjour3.cls:147-157, fixmath.sty:27-37, the `slantedGreek` option of mathptmx.sty:80-92, newtxmath.sty:1015-1026
/// and cmbright.sty:66-78), a `\mathord` one (`LettersClass::Fixed`) italic whatever the alphabet (amsmath.sty:384-395
/// `\varGamma`). From an upright font (`None`: fontmath.ltx:204-214 `operators`, newtxmath.sty:1028-1038 `lettersA`,
/// stix.sty:117-127, libertinust1math.sty:484-497 `\upGamma`), the kernel's upright letter, over a class's italic one.
/// Each is the kernel's `DefMath` of `\Gamma` (math_common), not `\DeclareMathSymbol`'s, which would give it an ID role.
/// Witnesses 2606.09074 (llncs), 2101.03721 (svjour3), 0812.2480 (svmult), 2508.05134 (newpxmath `slantedGreek`),
/// 1701.03426, 2407.01655 (amsmath `\var…`). Guards: `perfect_kernel_batch79e`.
pub fn declare_capital_greek(prefix: &str, class: Option<LettersClass>) -> Result<()> {
  declare_capital_greek_by(prefix, class, None, false)
}

/// A package's own capital Greek glyphs, `\DeclareMathSymbol{\<prefix><Letter>}{\mathord}{<font>}{…}` from an upright
/// font (`None`) — mathptmx.sty:93-103 `\upGamma`… (`operators`), mathpazo.sty:134-144 (`upright`), eulervm.sty:97-98
/// `\upDelta`, `\upOmega` (`letters`, the upright Euler font): each keeps the letter's name (`name => "Gamma"`) and its
/// own control sequence, so `tex=` reads the source's `\upGamma`, and its shape does not follow the `\Gamma` a class
/// declares italic (llncs.cls:379-389), as a `\let\upGamma\Gamma` (Perl's mathptmx.sty.ltxml) does. `letters`
/// names the subset a package declares (all eleven when `None`). Guards: `perfect_kernel_batch79e`.
pub fn declare_capital_greek_named(
  prefix: &str,
  class: Option<LettersClass>,
  letters: Option<&[&str]>,
) -> Result<()> {
  declare_capital_greek_by(prefix, class, letters, true)
}

fn declare_capital_greek_by(
  prefix: &str,
  class: Option<LettersClass>,
  letters: Option<&[&str]>,
  keep_name: bool,
) -> Result<()> {
  for (letter, glyph) in LETTERS_CAPITAL_GREEK {
    if letters.is_some_and(|only| !only.contains(&letter)) {
      continue;
    }
    let opts = MathPrimitiveOptions {
      letters_class: class,
      name: keep_name.then(|| letter.to_string()),
      ..MathPrimitiveOptions::default()
    };
    def_math(
      T_CS!(&format!("\\{prefix}{letter}")),
      None,
      glyph.to_string(),
      opts,
    )?;
  }
  Ok(())
}
