//! TeX Macro
//!
//! Core TeX Implementation for LaTeXML

use latexml_core::definition::native::expand_native_once;

use crate::prelude::*;
LoadDefinitions!({
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Macro Family of primitive control sequences
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  //
  //======================================================================
  // Basics
  //----------------------------------------------------------------------
  // \begingroup       c  starts a group that must be ended by \endgroup.
  // \endgroup         c  ends a group that was begun by \begingroup.
  // \relax            c  is a control sequence which typesets nothing.
  // \afterassignment  c  saves a token and inserts it after the next assignment.
  // \aftergroup       c  saves a token and inserts it after the current group is complete.
  DefPrimitive!("\\begingroup", {
    begingroup();
  });
  DefPrimitive!("\\endgroup", {
    endgroup()?;
  });
  // This makes \relax disappear completely after digestion
  // (which seems most TeX like).
  DefPrimitive!(T_CS!("\\relax"), None, {});
  // \protect is used in LaTeX for robust commands; acts like \relax in the base engine.
  Let!("\\protect", "\\relax");
  //## However, this keeps a box, so it can appear in UnTeX
  //## DefPrimitive('\relax',undef);
  //# But if you do that, you've got to watch out since it usually
  //## shouldn't be a box; See the isRelax code in handleScripts, below

  // NON-STANDARD: Internal token produced by Gullet in response to \dont_expand;
  // Acts like \relax, but isn't equal to it.
  DefPrimitive!(T_CS!("\\special_relax"), None, {});

  // \afterassignment saves ONE token (globally!) to execute after the next assignment
  DefPrimitive!("\\afterassignment Token", sub[(t)] {
    assign_value("afterAssignment", t, Some(Scope::Global));
  });
  // \aftergroup saves ALL tokens (from repeated calls) to be executed IN ORDER after the next
  // egroup or }
  DefPrimitive!("\\aftergroup", {
    let token = token_or_relax(read_token_or_column_end()?, "Token")?;
    push_value("afterGroup", token)?;
  });

  //======================================================================
  // CSName
  //----------------------------------------------------------------------
  // \csname           c  forms a control sequence name from the characters making up a collection
  // of tokens. \endcsname        c  is used with \csname to make a control sequence name.
  DefParameterType!(CSName, reader => reader!( _inner, _extra, { read_cs_name() }));
  // An unknown name is `\relax` at the current level whatever prefix waits, and that is no assignment: a waiting
  // `\afterassignment` token stays (tex.web §372 `eq_define`; KNOWN_PERL_ERRORS #1779; nrc1.cls:951 in 1501.05682).
  DefMacro!("\\csname CSName", sub[(token)] {
    if !has_meaning(&token) && !crate::latex_constructs::bibcite_defines(&token)? {
      let relax_meaning = lookup_meaning(&TOKEN_RELAX).unwrap();
      assign_meaning(&token, relax_meaning, Some(Scope::Local));
    }
    token
  });

  DefPrimitive!("\\endcsname", {
    if !lookup_bool("SUPPRESS_UNEXPECTED_ERRORS") {
      Error!("unexpected", "\\endcsname", "Extra \\endcsname");
    }
  });

  //======================================================================
  // Definition flags
  //----------------------------------------------------------------------
  // \global        c  is an assignment prefix which makes the assignment transcend its group.
  // \long          c  is a prefix for definitions which require multi-paragraph arguments.
  // \outer         c  is a prefix for a definition which restricts where the definition may be
  // used. \globaldefs    pi if positive, all assignments are global; if negative, \global is
  // ignored.

  DefPrimitive!("\\global",{ set_prefix("global"); }, is_prefix => true);
  DefPrimitive!("\\long",  { set_prefix("long");   }, is_prefix => true);
  DefPrimitive!("\\outer", { set_prefix("outer");  }, is_prefix => true);

  DefRegister!("\\globaldefs", Number!(0));
  //======================================================================
  // Definitions
  //----------------------------------------------------------------------
  // \def          c  defines a macro.
  // \edef         c  is similar to \def, except control sequences in the replacement
  //                  text are expanded when the definition is made.
  // \gdef         d  is equivalent to `\global\def'.
  // \xdef         d  is equivalent to `\global\edef'.
  DefPrimitive!("\\def RedefinableToken UntilBrace DefPlain",
    sub[(cs,params,body)] {
      do_def(false,cs,params,body)?;
    },
    locked => true);
  DefPrimitive!("\\gdef RedefinableToken UntilBrace DefPlain",
    sub[(cs,params,body)] {
      do_def(true,cs,params,body)?;
    },
    locked => true);
  DefPrimitive!("\\edef RedefinableToken UntilBrace DefExpanded",
    sub[(cs,params,body)] {
      do_def(false,cs,params,body)?;
    },
    locked => true);
  DefPrimitive!("\\xdef RedefinableToken UntilBrace DefExpanded",
    sub[(cs,params,body)] {
      do_def(true,cs,params,body)?;
    },
    locked => true);
  //======================================================================
  // Copying definitions
  //----------------------------------------------------------------------
  //  \let       c  gives a control sequence a token's current meaning.
  // \futurelet  c  `<cs> <token1> <token2>' is equivalent to `\let <cs> = <token2> <token1>
  // <token2>'.
  // `\let` — TeXbook Ch 24:
  //   `\let <cs> <equals> <one optional space> <token>`
  // where `<equals> = <optional spaces> | <optional spaces> =`,
  // and `<one optional space>` is exactly one space if present.
  //
  // Perl uses the parameter spec
  //   `\let SkipSpaces Token SkipSpaces SkipMatch:= Skip1Space Token`
  // which in our engine routed the optional-`=` consumption through
  // the generic Match parameter type's unread-on-no-match recovery.
  // The reads are tex.web §1221's instead: `repeat get_token until
  // cur_cmd<>spacer`, and after an `=` one more `get_token`, repeated once
  // if it is a space. A space there is explicit or implicit (`cur_cmd`), so
  // `\let\c\@sptoken=\b` lets `\c` to `\b` (pdflatex; Rust let it to `=`).
  // Each read is the primitive's `get_token`, which at a file's end goes on
  // in the enclosing input (`read_primitive_token`): a file ending in
  // `\let\y=` lets `\y` to the next token after it. The name is §1215
  // `get_r_token` (`RedefinableToken`), which skips spaces, also after a file
  // that ends in a bare `\let`.
  DefPrimitive!("\\let RedefinableToken", sub[(token1)] {
    let is_spacer = |t: &Option<Token>| t.as_ref().is_some_and(is_space_or_implicit_space);
    let mut token2 = read_primitive_token()?;
    while is_spacer(&token2) {
      token2 = read_primitive_token()?;
    }
    if token2.is_some_and(|t| t.get_catcode() == Catcode::OTHER && t.text == pin!("=")) {
      token2 = read_primitive_token()?;
      if is_spacer(&token2) {
        token2 = read_primitive_token()?;
      }
    }
    // TeX's `\let`, never declined by a provide-only load (`let_definition`).
    let_i(&token1, &token_or_relax(token2, "Token")?, None);
  });
  DefPrimitive!("\\futurelet RedefinableToken Token Token", sub[(cs, token1, token2)] {
    // NOT expandable, but puts tokens back
    unread(Tokens!(token1,token2));
    let_i(&cs, &token2, None);
  });
  //======================================================================
  // Expansion control
  //----------------------------------------------------------------------
  // \expandafter      c  `<token1><token2>' is equivalent to `<token1> expansion of <token2>'.
  // \noexpand         c  prevents the expansion of the following token.
  //
  // The two tokens are read by the primitive itself (tex.web §368 `get_token;
  // t:=cur_tok; get_token`), at the scanner status of the scan it expands in,
  // not as a macro's arguments (`matching`): at `normal` status a file's end
  // is crossed, so a file ending in `\expandafter\x` expands the first token
  // after it (`read_primitive_token`).
  DefMacro!(T_CS!("\\expandafter"), None, {
    let tok = token_or_relax(read_primitive_token()?, "Token")?;
    let mut xtok = token_or_relax(read_primitive_token()?, "Token")?;
    let mut skipped: Vec<Token> = vec![tok];
    while xtok.defined_as(&TOKEN_EXPANDAFTER) {
      if let Some(ntok) = read_primitive_token()? {
        skipped.push(ntok);
        if let Some(nxtok) = read_primitive_token()? {
          xtok = nxtok;
        } else {
          // Stream ended mid-chain (an isolated argument mouth ran out —
          // csquotes' `\csq@fixkern` 7-chain firing on a quote char that
          // was the LAST token of a constructor argument, biblatex.tex
          // L6575). Leaving `xtok` = \expandafter here spun this while
          // loop against the exhausted mouth, one Error per lap to the
          // TooManyErrors cap (~96 phantom errors + Fatal). Emit ONE
          // error and stop — the missing-token recovery mirrors the
          // undefined-`xtok` stub arm below. (Perl instead crashes:
          // "Can't call defined_as on undefined", TeX_Macro.pool L207.)
          Error!(
            "expected",
            "expandafter",
            "\\expandafter wrongly used without 2 arguments."
          );
          retract_scanned_braces(&skipped);
          return Ok(Tokens::new(skipped));
        }
      } else {
        Error!(
          "expected",
          "expandafter",
          "\\expandafter wrongly used without 2 arguments."
        );
        retract_scanned_braces(&skipped);
        return Ok(Tokens::new(skipped));
      }
    }
    // The saved tokens were READ (and brace-counted); they re-enter the
    // stream inside our expansion result, so retract them — tex.web §368
    // `expand`s the second token FIRST and only then `back_input`s the saved
    // one (§325 retracts a scanned brace). The retraction must therefore
    // follow the one-step expansion: `\exp_after:wN { \use_none:nn & …}`
    // (numerica.sty:1748 `\__nmc_delim_arg:`, l3fp; mhchem, tablists-rus)
    // has `\use_none:nn` READ the `&` while the saved `{` still counts, so
    // the tab is brace-nested; retracting before the expansion put the
    // ledger at 0 and the `&` fired the column template mid-cell (the
    // 6-error "close a group that switched to mode math" cascade, numerica
    // 83, tablists-rus 101, mhchem 14; Perl identical). Without any
    // retraction the idiom double-counts and the ledger drifts positive.
    // Guard: `perfect_kernel_batch54::argument_scan_is_align_state_neutral`.
    // A peeking macro met by `\expandafter` inside a number scan stays
    // unexpanded (`gullet::scan_stops_at_futurelet_peek`): TeX's one-level
    // expansion reaches latex.ltx's unexpandable `\let` head, which ends the
    // scan (`\count@=1\expandafter\empty\@ifstar{7}{5}*` assigns 1, then "7").
    // Guard: `ifnextchar_scans::expandafter_in_a_scan_stops_at_a_peek`.
    // (a family provided on first use, `kernel_autoload::provide_on_first_use`, is expanded once as now defined)
    let mut defn = lookup_expandable(&xtok, None)?;
    let mut undefined = defn.is_none() && !has_meaning(&xtok);
    if undefined && binding::kernel_autoload::provide_on_first_use(&xtok)? {
      undefined = false;
      defn = lookup_expandable(&xtok, None)?;
    }
    // (an undefined name that reads as a conditional, or as its setter, is expanded once as that)
    if undefined {
      defn = generate_error_stub(&xtok, StubSite::ExpandedOnce)?
        .to_definition()
        .filter(|defn| defn.is_expandable());
    }
    match defn {
      Some(defn) if !scan_stops_at_futurelet_peek(&defn) => {
        let invoked = {
          let _token_guard = local_current_token_guard(xtok);
          defn.invoke(true)?
        };
        retract_scanned_braces(&skipped);
        if !invoked.is_empty() {
          skipped.extend(invoked.unlist()); // Expand `xtok` ONCE ONLY!
        }
      },
      // (2405.08971, 2608.04607: expl3's text functions step over such a macro in an `\exp:w` scan)
      Some(defn) if let Some(body) = defn.one_step_in_a_scan() => {
        retract_scanned_braces(&skipped);
        skipped.extend(body.unlist());
      },
      _ => {
        if undefined {
          retract_scanned_braces(&skipped);
          // Undefined token is an error, as expansion is expected.
          // BUT The unknown token is NOT consumed, (see TeX B book, item 367)
          // since probably in a real TeX run it would have been defined.
          retract_scanned_brace(&xtok);
          skipped.push(xtok);
        } else {
          // Unexpandable `xtok` (e.g. `\expandafter A {`): it was read and
          // counted, and re-enters via our expansion — retract like the prefix.
          retract_scanned_braces(&skipped);
          retract_scanned_brace(&xtok);
          skipped.push(expand_native_once(&xtok).unwrap_or(xtok));
        }
      },
    };
    Ok(Tokens::new(skipped))
  });
  // If next token is expandable, prefix it with the internal marker \dont_expand
  // That token is never defined, explicitly handled in Gullet & should never escape the Gullet.
  //
  // Mirrors Perl `TeX_Macro.pool.ltxml:228-235`: uses `isDontExpandable`
  // (not `lookupExpandable`). The predicate is true for CS/Active that are
  // expandable OR undefined — so `\noexpand` smuggles `\dont_expand` for
  // both, which is what makes `\noexpand\undef` ≠ `\undef` under `\ifx`
  // (Gullet rewrites `\dont_expand X` into `\special_relax` with `X`
  // smuggled in slot[2]; that asymmetry is the whole point).
  DefMacro!(T_CS!("\\noexpand"), None, {
    // tex.web §367: the token is read under normal scanner status, so it may
    // be the first token after the end of the current input level
    // (`\everyeof{\noexpand}`; `read_token_across_input_ends`).
    if let Some(token) = read_token_across_input_ends()? {
      let cc = token.get_catcode();
      // LaTeX's `\par` is a macro (`crate::tex_logic::is_latex_par_macro`): `\noexpand\par` is `\relax` for one read, so
      // `\ifcat\noexpand#1\relax` on a `\par` neither ends the paragraph nor reads on (tex.web §358).
      if matches!(cc, Catcode::CS | Catcode::ACTIVE)
        && (is_dont_expandable(&token) || crate::tex_logic::is_latex_par_macro(&token))
      {
        vec![T_CS!("\\dont_expand"), token]
      } else {
        // `\noexpand{`: the brace was read (counted) and re-enters via our
        // expansion — retract, tex.web §369 back_input flavor.
        retract_scanned_brace(&token);
        vec![token]
      }
    } else {
      // The end of a `reading_from_mouth` context (e.g. "{\noexpand}" read as
      // an argument), for which TeX would be unperturbed.
      Vec::new()
    }
  });
  // NON-STANDARD:
  DefPrimitive!(T_CS!("\\dont_expand"), None, {
    Error!(
      "misdefined",
      "\\dont_expand",
      "The token \\dont_expand should never reach Stomach!"
    );
  });

  //======================================================================
  // \the
  //----------------------------------------------------------------------
  // \the              c  returns character tokens for an internal quantity's or parameter's current
  // value. The argument to \the is a variety of "Internal Quantities", being parameters,
  // registers, internal registers, codenames, etc. See TeX Book, pp.214--215.
  // [Since \the is expandable, perhaps should just be built into \the's code? Never need to revert]
  DefMacro!("\\the", { the_toks()? });
});

/// tex.web §465 `the_toks`: reads an internal quantity as `\the` does (§413 `scan_something_internal`) and answers
/// its value as tokens; `\showthe` (§1297) reads its operand with it too.
pub(crate) fn the_toks() -> Result<Tokens> {
  if let Some(token) = read_x_token(None, false, None)? {
    // Follow `\let`-alias chain so that `\the \tex_count:D` (= `\count`)
    // and `\the \__int_eval:w` (= `\numexpr`) — and any other expl3
    // primitive-alias to a register-style CS — find the underlying
    // register definition. Without this, `lookup_definition` returns
    // None for `Stored::Token` let-aliases and `\the` falls through
    // to the "undefined" branch, emitting a 0 plus a stub-installation.
    // Driver: 2406.14142 expl3 regex VM (`\the \__int_eval:w ... \__int_eval_end:`).
    let mut effective_token = token;
    for _ in 0..16 {
      match with_meaning(&effective_token, |m| match m {
        Some(Stored::Token(t)) => Some(*t),
        _ => None,
      }) {
        Some(t) if t != effective_token => effective_token = t,
        _ => break,
      }
    }
    match lookup_definition(&effective_token)? {
      Some(defn) => {
        if defn.is_register() {
          // SOME kind of register is acceptable
          let reads = length_reads();
          let args = if let Some(params) = defn.get_parameters() {
            params.read_arguments(None)?
          } else {
            Vec::new()
          };
          let value = defn.value_of(args);
          if length_reads() != reads
            && let Some(RegisterValue::Dimension(_) | RegisterValue::Glue(_)) = &value
          {
            note_length_written(value.clone().unwrap_or_default().value_of(), reads);
          }
          return match value {
            Some(RegisterValue::Token(t)) => Ok(Tokens!(t)),
            Some(RegisterValue::Tokens(ts)) => Ok(ts),
            Some(other) => Ok(Tokens!(Explode!(other.to_string()))),
            None => Ok(Tokens!()),
          };
        } else if let Some(code) = math_code_meaning(&effective_token) {
          // A math symbol is its `\mathchardef` integer (tex.web §413 `math_given`): `\the\partial` is 320.
          return Ok(Tokens::new(Explode!(code.to_string())));
        } else if defn.get_cs_name() == "\\font" {
          // Perl's HACK (TeX_Macro.pool.ltxml:272) answers the last `\font`
          // identifier invoked, else `\lx@default@font`; TeX answers the
          // current font's identifier (tex_fonts.rs `current_font_identifier`).
          return Ok(Tokens!(crate::tex_fonts::current_font_identifier()?));
        } else {
          // Perl: elsif ($defn->isFontDef) { return $defn->getCS; }
          // Check if this is a font CS defined by \font (has fontinfo in state)
          let cs_str = token.to_string();
          if let Some(Stored::Font(_)) = lookup_value(&s!("fontinfo_{cs_str}")) {
            return Ok(Tokens!(token));
          }
          // A primitive that is an INTERNAL QUANTITY with its own assignment
          // syntax (no `=`, no register type) publishes its `\the` value
          // under `the_value_<cs>`: luatex's direction primitives
          // (`\the\bodydir` → `TLT`; `latexml_sty` under the luatex
          // profile), whose `scan_direction` argument the register
          // machinery cannot read.
          if let Some(Stored::String(v)) = lookup_value(&s!("the_value_{cs_str}")) {
            return Ok(Tokens::new(Explode!(with(v, |s| s.to_string()))));
          }
        }
      },
      _ => {
        // the token is Undefined
        if token.get_catcode() == Catcode::CS && !is_error_stub(&token) {
          // but IS a cs \something (one whose Error is raised already is below: TeX leaves it undefined, tex.web §370)
          Error!(
            "expected",
            "<register>",
            "A <register> was supposed to be here",
            s!("Got {} Defining it now.", token)
          );
          // Hackery: to avoid potential repeated errors, define it now as a number register
          def_register(token, None, Number!(0), None)?; // Dimension, or what?
          return Ok(Tokens!(T_OTHER!("0")));
        }
      },
    }
    // If we fall through to here, whatever $token is shouldn't have been used with \the
    let (the_t, msg) =
      token.with_str(|tstr| (s!("\\the{tstr}"), s!("You can't use {tstr} after \\the")));
    Error!("unexpected", the_t, msg);
    Ok(Tokens!(T_OTHER!("0")))
  } else {
    Error!(
      "expected",
      "<register>",
      "A <register> was supposed to be here. Got nothing."
    );
    Ok(Tokens!(T_OTHER!("0")))
  }
}
