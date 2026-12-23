//! physics.sty — semantic physics macros
//! Perl: physics.sty.ltxml (729 lines)
//!
//! Faithful port using I_dual infrastructure for semantic markup (XMDual).
use crate::{prelude::*, xmath_helpers::*};

/// Perl: %physics_delimiters
fn physics_delimiters(s: &str) -> Option<&'static str> {
  match s {
    "(" => Some(")"),
    "[" => Some("]"),
    "|" => Some("|"),
    _ => None,
  }
}

/// Perl: phys_readSize — returns (no_stretch, size_token)
/// 0 = no stretch (*), 1 = stretchy (\left/\right), Token = specific size
fn phys_read_size() -> Result<(bool, Option<Token>)> {
  let mut no_stretch = false;
  let mut size_tok: Option<Token> = None;
  let next = read_token()?;
  let mut pending = next;
  if let Some(ref t) = pending
    && t.text == pin!("*")
  {
    no_stretch = true;
    pending = read_token()?;
  }
  if let Some(ref t) = pending {
    let s = t.to_string();
    if s.starts_with('\\') && (s == "\\big" || s == "\\Big" || s == "\\bigg" || s == "\\Bigg") {
      size_tok = Some(*t);
      pending = read_token()?;
    }
  }
  if let Some(t) = pending {
    unread_one(t);
  }
  Ok((no_stretch, size_tok))
}

/// Perl: phys_revSize — reversion tokens for size
fn phys_rev_size(no_stretch: bool, size_tok: &Option<Token>) -> Vec<Token> {
  if let Some(sz) = size_tok {
    vec![*sz]
  } else if no_stretch {
    vec![T_OTHER!("*")]
  } else {
    vec![]
  }
}

/// The TeX for one delimiter token, ready to re-tokenize.
///
/// `assembled` rather than `Tokens::untex_string` because a physics delimiter is
/// a *single* `Token` — `(`, `|`, `\lbrace`. Flattening it cannot weld a control
/// word onto a following letter, because there is nothing following it. (The
/// `semantic` arguments in this file are full `Tokens` and do use
/// `untex_string`.)
fn phys_delim_tex(t: Token) -> TeXString { TeXString::assembled(t.to_string()) }

/// Perl: phys_open — opening fence with sizing
fn phys_open(no_stretch: bool, size_tok: &Option<Token>, delim: Tokens) -> Tokens {
  if delim.is_empty() {
    return Tokens::default();
  }
  if let Some(sz) = size_tok {
    Tokens::new([vec![*sz], delim.unlist()].concat())
  } else if no_stretch {
    delim
  } else {
    Tokens::new([vec![T_CS!("\\left")], delim.unlist()].concat())
  }
}

/// Perl: phys_mid — middle fence with sizing
fn phys_mid(no_stretch: bool, size_tok: &Option<Token>, delim: Tokens) -> Tokens {
  if delim.is_empty() {
    return Tokens::default();
  }
  if let Some(sz) = size_tok {
    Tokens::new([vec![*sz], delim.unlist()].concat())
  } else if no_stretch {
    delim
  } else {
    Tokens::new([vec![T_CS!("\\middle")], delim.unlist()].concat())
  }
}

/// Perl: phys_close — closing fence with sizing
fn phys_close(no_stretch: bool, size_tok: &Option<Token>, delim: Tokens) -> Tokens {
  if delim.is_empty() {
    return Tokens::default();
  }
  if let Some(sz) = size_tok {
    Tokens::new([vec![*sz], delim.unlist()].concat())
  } else if no_stretch {
    delim
  } else {
    Tokens::new([vec![T_CS!("\\right")], delim.unlist()].concat())
  }
}

/// physics.sty:309-350: the commands built on `\trigbraces{ m o d() }` (no `{…}` argument).
const PHYS_TRIGBRACES: &[&str] = &[
  "sin", "cos", "tan", "csc", "sec", "cot", "arcsin", "arccos", "arctan", "arccsc", "arcsec",
  "arccot", "asin", "acos", "atan", "acsc", "asec", "acot", "sinh", "cosh", "tanh", "csch", "sech",
  "coth", "log", "ln",
];

/// physics.sty:348-352: the commands built on `\opbraces{ m g o d() }`, whose `{…}` argument
/// prints between braces (`\tr`, `\Tr`, `\Res` are `\opbraces` itself: `phys_opbraces`).
const PHYS_OPBRACES: &[&str] = &["exp", "det", "Pr"];

/// The spaces before the next token, read off the input.
fn phys_skip_spaces() -> Result<Vec<Token>> {
  let mut spaces = Vec::new();
  while let Some(t) = read_token()? {
    if t.get_catcode() == Catcode::SPACE {
      spaces.push(t);
    } else {
      unread_one(t);
      break;
    }
  }
  Ok(spaces)
}

/// physics.sty's optional arguments are ltcmd's `s`, `t`, `g` and `d` (`\quantity` too:
/// `\@quantity{ t\big t\Big t\bigg t\Bigg g o d() d|| }`, physics.sty:36), which look for the
/// argument past spaces and put the spaces back when it is absent (xparse.sty:161-165
/// `\__cmd_peek_nonspace:NTF`). Perl's
/// `phys_readArg` and `readMatch` read the next token (physics.sty.ltxml:85-89, :495): `\bra{a}
/// \ket{b}` was a bra and a ket, `\ketbra{a} {b}` an outer product of `a` and `a` (witness
/// 2605.08402; KPE #345).
fn phys_after_spaces<T>(read: impl FnOnce() -> Result<Option<T>>) -> Result<Option<T>> {
  let spaces = phys_skip_spaces()?;
  let found = read()?;
  if found.is_none() {
    for space in spaces.into_iter().rev() {
      unread_one(space);
    }
  }
  Ok(found)
}

/// An ltcmd `s` argument: a `*`, looked for past spaces.
fn phys_read_star() -> Result<bool> {
  Ok(phys_after_spaces(|| read_match(&[&Tokenize!("*")]))?.is_some())
}

/// Perl: phys_readArg — read TeX {} arg or delimited arg, past spaces (see `phys_after_spaces`).
/// `braced`: a `{…}` group is the argument, as for an ltcmd `g`; physics.sty's trig family
/// (`\trigbraces{ m o d() }`, :300) takes only `(…)`, so `\sin{y}` is `\sin` then `{y}` and
/// `\sin[\ell] {e}^x` keeps its brackets. Perl's phys_readArg took `{` for every caller.
/// Returns (arg, open_token, close_token).
fn phys_read_arg(
  required: bool,
  braced: bool,
  delimiters: fn(&str) -> Option<&'static str>,
) -> Result<(Option<Tokens>, Option<Token>, Option<Token>)> {
  let read = phys_after_spaces(|| {
    let (arg, open, close) = phys_read_arg_here(required, braced, delimiters)?;
    Ok(arg.map(|arg| (arg, open, close)))
  })?;
  Ok(read.map_or((None, None, None), |(arg, open, close)| {
    (Some(arg), open, close)
  }))
}

/// The ltcmd `o` argument of the physics.sty command `cs` ([`read_ltcmd_optional_keeping_runaway`]; Perl reads to the
/// first `]`, KPE #1418). Witnesses 1810.05092, 2409.06317, 2110.07617, 2411.02578; align-safe 2606.03447 (KPE #981).
fn phys_read_optional(cs: &str) -> Result<Option<Tokens>> {
  read_ltcmd_optional_keeping_runaway(T_CS!(&format!("{cs} ")))
}

fn phys_read_arg_here(
  required: bool,
  braced: bool,
  delimiters: fn(&str) -> Option<&'static str>,
) -> Result<(Option<Tokens>, Option<Token>, Option<Token>)> {
  // physics.sty reads its fenced arguments align-safe (`{\ifnum\z@=`}\fi`, physics.sty:35/74/141; ltcmd's
  // `\group_align_safe_begin:` around its `o`/`d()` arguments, latex.ltx:2103-2110), so a tab mark inside one is an
  // ordinary token. This reads the fenced `(…)`/`[…]` body of `\mqty` and friends straight from the input, so without
  // the guard an inner `&` reaches an enclosing alignment as a cell break — `\mqty( b_0 &0 \\ 0 &b_1 )` in an
  // `eqnarray` splits the row mid-argument and the alignment cannot close its group (witnesses 2605.05903,
  // 2007.06211). The optional `[…]` reads take it too ([`phys_read_optional`]).
  let _tabs = SuppressedTabMarks::for_argument_scan();
  let next = read_token()?;
  if let Some(ref t) = next {
    if braced && t.get_catcode() == Catcode::BEGIN {
      unread_one(*t);
      let arg = read_arg(ExpansionLevel::Off)?;
      return Ok((Some(arg), None, None));
    }
    let s = t.to_string();
    if let Some(close_str) = delimiters(&s) {
      let open_tok = *t;
      let close_tok = Token::from(close_str);
      let mut tokens = Vec::new();
      let mut level = 1i32;
      let mut blevel = 0i32;
      while let Some(tok) = read_token()? {
        let cc = tok.get_catcode();
        if cc == Catcode::END {
          blevel -= 1;
          tokens.push(tok);
        } else if cc == Catcode::BEGIN {
          blevel += 1;
          tokens.push(tok);
        } else if tok == close_tok && blevel == 0 {
          // Only a close delimiter at brace-level 0 ends the fenced body. A
          // `)`/`]` INSIDE a `{…}` group — e.g. the `(` of physics symmetrization
          // notation `D_{(\alpha}` sitting in a subscript — is ordinary content,
          // not a delimiter, exactly as TeX's delimited-argument matching skips
          // balanced groups. Counting those (the `blevel` was tracked but unused)
          // meant `\qty(\frac12 D_{(\alpha}…)` never reached level 0, so the read
          // ran away to EOF and swallowed the rest of the document — section,
          // bibliography and all — into the math argument (58 `malformed:ltx`
          // errors and a lost bibliography). Perl errors but recovers and keeps
          // the references; this grouping-aware match recovers them here too.
          // Witness arXiv:2605.19817 (0 → 39 bibitems). Guard
          // `physics_qty_braced_paren_does_not_run_away`.
          level -= 1;
          if level == 0 {
            break;
          }
          tokens.push(tok);
        } else if tok == open_tok && blevel == 0 {
          level += 1;
          tokens.push(tok);
        } else {
          tokens.push(tok);
        }
      }
      return Ok((Some(Tokens::new(tokens)), Some(open_tok), Some(close_tok)));
    }
    unread_one(*t);
  }
  if required {
    // No error when a "required" body is absent: physics.sty's arguments are all ltcmd
    // optionals (`\@matrixquantity{ s g o d() d|| }`, `\@quantity{ t\big … g o d() d|| }`), so a
    // bare `\mqty` prints `()` and pdflatex is clean. Perl's `phys_readArg` reports "Expected an
    // open delimiter" here (physics.sty.ltxml:116-118; KPE #352).
  }
  Ok((None, None, None))
}

/// Perl: phys_readArg with no delimiters — just TeX {} arg (an ltcmd `g`, looked for past spaces).
fn phys_read_arg_tex() -> Result<Option<Tokens>> { phys_after_spaces(phys_read_arg_tex_here) }

fn phys_read_arg_tex_here() -> Result<Option<Tokens>> {
  let next = read_token()?;
  if let Some(ref t) = next {
    if t.get_catcode() == Catcode::BEGIN {
      unread_one(*t);
      let arg = read_arg(ExpansionLevel::Off)?;
      return Ok(Some(arg));
    }
    unread_one(*t);
  }
  Ok(None)
}

/// Perl: phys_revArg — reversion tokens for arg
fn phys_rev_arg(arg_ref: Tokens, open: &Option<Token>, close: &Option<Token>) -> Tokens {
  if let Some(o) = open {
    Tokens::new([vec![*o], arg_ref.unlist(), vec![*close.as_ref().unwrap()]].concat())
  } else {
    Tokens::new([vec![T_BEGIN!()], arg_ref.unlist(), vec![T_END!()]].concat())
  }
}

/// The dual of physics.sty:158-173 `\fbraces`' text, `#8` then `#9` between `#6` and `#7`: `op` (`#2`) applied to
/// `arg` (`#1`), the operator raised to `power` (`#3`) as `\trigbraces` raises it (:304). The operator is the
/// document's own, so the content applies it as written, with no meaning (`\lx@physics@operatorP` names its own).
fn phys_braces_dual(
  reversion: Tokens,
  op: Tokens,
  power: Option<Tokens>,
  arg: Tokens,
  open: Tokens,
  close: Tokens,
  (no_stretch, size_tok): (bool, Option<Token>),
) -> Result<Tokens> {
  let (a1, a2) = (Tokens::new(vec![i_arg("1")]), Tokens::new(vec![i_arg("2")]));
  let mut args = vec![arg, op];
  let (content_op, pres_op) = match power {
    Some(power) => {
      args.push(power);
      let a3 = Tokens::new(vec![i_arg("3")]);
      (
        i_apply(
          &[],
          i_symbol(&[("meaning", Tokenize!("power"))], None),
          vec![a2.clone(), a3.clone()],
        ),
        i_superscript(&[("role", Tokenize!("OPFUNCTION"))], a2, a3),
      )
    },
    // The presentation operator is a function, as `\lx@physics@operatorP`'s are (Perl physics.sty.ltxml:291
    // `I_superscript({ role => 'OPFUNCTION' }, …)`); `\lx@physics@opfunction` marks the document's operator so.
    None => (
      a2.clone(),
      Tokens::new(vec![i_arg("2"), T_CS!("\\lx@physics@opfunction")]),
    ),
  };
  let mut pres = pres_op.unlist();
  pres.extend(phys_open(no_stretch, &size_tok, open).unlist());
  pres.push(i_arg("1"));
  pres.extend(phys_close(no_stretch, &size_tok, close).unlist());
  i_dual(
    &[("reversion", reversion)],
    i_apply(&[], content_op, vec![a1]),
    Tokens::new(pres),
    args,
  )
}

/// Wraps the operator just constructed (the dual's `XMArg`) as an OPFUNCTION, unless it is one node with a role of its
/// own (`\operatorname{sgn}`, `\nabla`; UNKNOWN is none): a scripted or composite operator (`\sin^2`, `S_{M}`) is
/// otherwise an atom to the parser, multiplied by its fenced argument, and a bare letter before `|z|` too.
fn phys_mark_opfunction(document: &mut Document) -> Result<()> {
  if let Some(op) = document.get_node().get_last_element_child()
    && document::get_node_qname(&op) == pin!("ltx:XMArg")
  {
    let children = op.get_child_elements();
    let own_role =
      matches!(&children[..], [one] if one.get_attribute("role").is_some_and(|r| r != "UNKNOWN"));
    if !own_role {
      document.wrap_nodes_as("ltx:XMWrap", vec![op], &[(
        "role".into(),
        "OPFUNCTION".into(),
      )])?;
    }
  }
  Ok(())
}

/// An `\opbraces` argument and the fences it was read between, none for a `{…}` ([`phys_read_opbraces_arg`]).
type OpbracesArg = (Tokens, Option<(Token, Token)>);

/// physics.sty:279-298 `\opbraces{ m g o d() }`'s argument: a `{…}` (no fences read: it prints between `\lbrace` and
/// `\rbrace`), else a `[…]` (`\fbraces{\lbrack}{\rbrack}`, :290), else a `(…)`, with the fences it was read between.
fn phys_read_opbraces_arg() -> Result<Option<OpbracesArg>> {
  if let Some(arg) = phys_read_arg_tex()? {
    return Ok(Some((arg, None)));
  }
  if let Some(arg) = phys_read_optional("\\opbraces")? {
    return Ok(Some((arg, Some((T_OTHER!("["), T_OTHER!("]"))))));
  }
  Ok(
    match phys_read_arg(false, false, |s| if s == "(" { Some(")") } else { None })? {
      (Some(arg), Some(o), Some(c)) => Some((arg, Some((o, c)))),
      _ => None,
    },
  )
}

/// physics.sty:279-298 `\opbraces{ m g o d() }` applied to `op`: a `{…}`, else a `[…]`, else a `(…)` argument is
/// fenced, what follows it stays in the input; with none, `None`. `rev_head` reverts the command (`\opbraces{#2}`,
/// or `\tr` for physics.sty:353-355's `\DeclareDocumentCommand\tr{}{\opbraces{\trace}}`).
fn phys_opbraces(op: Tokens, rev_head: Vec<Token>) -> Result<Option<Tokens>> {
  let a1 = i_arg("1");
  let (arg, open, close, rev_arg) = match phys_read_opbraces_arg()? {
    None => return Ok(None),
    Some((arg, None)) => (arg, Tokenize!("\\{"), Tokenize!("\\}"), [
      T_BEGIN!(),
      a1,
      T_END!(),
    ]),
    Some((arg, Some((o, c)))) => (arg, Tokens::new(vec![o]), Tokens::new(vec![c]), [o, a1, c]),
  };
  let mut rev = rev_head;
  rev.extend(rev_arg);
  phys_braces_dual(Tokens::new(rev), op, None, arg, open, close, (false, None)).map(Some)
}

/// `\tr`, `\Tr`, `\Res` (physics.sty:353-355): `\opbraces` of the declared operator `op`, with no argument the
/// operator itself, written as the document wrote it (`\tr`, not `\trace`).
fn phys_tr(cs: &str, op: &str) -> Result<Tokens> {
  Ok(
    match phys_opbraces(Tokens::new(vec![T_CS!(op)]), vec![T_CS!(cs)])? {
      Some(dual) => dual,
      None => Tokens::new(vec![
        T_CS!("\\lx@physics@aswritten"),
        T_BEGIN!(),
        T_CS!(cs),
        T_END!(),
        T_BEGIN!(),
        T_CS!(op),
        T_END!(),
      ]),
    },
  )
}

#[rustfmt::skip]
LoadDefinitions!({
  // physics.sty:15-16 `\RequirePackage{xparse}` then amsmath: a document's `\DeclareDocumentCommand` with
  // xparse's deprecated `g` argument type (`{ o g }`) needs xparse, which the kernel's own command parser does
  // not cover (2603.20157; Perl physics.sty.ltxml:19 loads amsmath alone, KNOWN_PERL_ERRORS #917). Guard:
  // `perfect_kernel_batch70a::physics_loads_xparse`.
  RequirePackage!("xparse");
  RequirePackage!("amsmath");
  // physics.sty:18-26: `trig` (the default) or `notrig` sets `\trigopt`; the glyph options are not switched here.
  DeclareOption!("trig", "\\let\\trigopt = 1");
  DeclareOption!("notrig", "\\let\\trigopt = 0");
  for option in ["uprightdiff", "italicdiff", "bolddel", "arrowdel"] {
    DeclareOption!(option, None);
  }
  Digest!("\\ExecuteOptions{trig,uprightdiff,bolddel}")?;
  ProcessOptions!();

  //======================================================================
  // Automatic bracing — Perl physics.sty.ltxml L132-900
  //======================================================================
  //
  // **Umbrella WISDOM #44 intentional divergence** — applies to the
  // entire physics math-macro family below (not just \quantity):
  //
  //   \quantity, \lx@physics@fenced, \lx@physics@fencedII,
  //   \lx@physics@operator, \lx@physics@operatorP, \lx@physics@ReIm,
  //   \qqtext, \qcc, \lx@physics@diff, \lx@physics@deriv,
  //   \ket, \bra, \lx@physics@qm@product, \expectationvalue,
  //   \matrixelement
  //   + matrix family: \identitymatrix, \xmatrix, \paulimatrix,
  //   \diagonalmatrix, \antidiagonalmatrix, \lx@physics@mat
  //   (~22 entries total; DP-audit flags all of them intentionally)
  //
  // Perl defines each as a DefConstructor that runs custom digest-
  // time size-reading + delimiter-reading, then emits the fenced
  // XMApp/XMDual shape directly via `DefMath`-style XML template.
  //
  // Rust ports each as a DefPrimitive that does the size + delimiter
  // read manually via the `phys_read_size` / `phys_read_arg` /
  // `gullet::read_arg` helpers (all defined in this file), composes
  // the presentation + content + reversion tokens, and `gullet::unread`s
  // the result for normal math-parser absorption.
  //
  // Rationale (WISDOM #44): the Rust-native gullet API gives finer
  // control over the multi-token lookahead these physics macros need
  // (TeX-level OptionalMatch of size modifiers like `\big`/`\Big`,
  // delimiter pair peeking, XMDual reversion construction), and the
  // unread-presentation path produces the same observable XMApp /
  // XMDual shape as Perl's direct-emit DefConstructor. Kind-wise the
  // audit counts ~16 DefConstructor → DefPrimitive flips in this
  // file, all under the same rationale. Individual entries don't
  // re-carry the WISDOM #44 tag to avoid comment noise.
  //
  // The commands physics.sty declares with `\DeclareDocumentCommand` are `protected => true` here, as ltcmd makes
  // them (all but `\svmqty`; row R PHYS-PROTECT): the helpers take the command itself as their reversion argument,
  // so in an `\edef` (ifthen's `\equal` under algpseudocode's `\Function`) an unprotected `\pdv` re-expanded inside
  // its own helper without end (2001.08539, 2505.01628; Perl physics.sty.ltxml:401/464-476 alike;
  // OXIDIZED_DESIGN_DIVERGENCES #1100). `Let!` copies the flag.

  // DefMacro (expansion-time), not DefPrimitive — it reads a delimited `(…)`/`[…]`
  // body via `phys_read_arg`, so inside an alignment a digestion-time primitive would
  // let the column scan grab the body's `&`/`\\` first (same WISDOM #44 alignment bug
  // fixed for `\mqty` and `\lx@physics@operatorP`). Return the dual.
  DefMacro!("\\quantity", {
    let (no_stretch, size_tok) = phys_read_size()?;
    let (arg, open, close) = phys_read_arg(true, true, physics_delimiters)?;
    // physics.sty:48-53: with no argument at all `\quantity` prints `()` (KPE #352).
    let Some(arg) = arg else {
      return Ok(Tokenize!("()"));
    };
    let arg1 = Tokens::new(vec![i_arg("1")]);

    // Build reversion
    let mut rev_tks: Vec<Token> = vec![T_CS!("\\quantity")];
    rev_tks.extend(phys_rev_size(no_stretch, &size_tok));
    rev_tks.extend(phys_rev_arg(arg1, &open, &close).unlist());
    let reversion = Tokens::new(rev_tks);

    // Content: just the argument (no apparent semantics)
    let content = Tokens::new(vec![i_arg("1")]);

    // Presentation: open + arg + close
    let open_tks = open.map(|t| Tokenize!(phys_delim_tex(t)))
      .unwrap_or_else(|| Tokenize!("\\lbrace"));
    let close_tks = close.map(|t| Tokenize!(phys_delim_tex(t)))
      .unwrap_or_else(|| Tokenize!("\\rbrace"));
    let mut pres = Vec::new();
    pres.extend(phys_open(no_stretch, &size_tok, open_tks).unlist());
    pres.push(i_arg("1"));
    pres.extend(phys_close(no_stretch, &size_tok, close_tks).unlist());
    let presentation = Tokens::new(pres);

    let result = i_dual(
      &[("reversion", reversion)],
      content, presentation, vec![arg],
    )?;
    Ok(result)
  }, protected => true);
  Let!("\\qty", "\\quantity");

  // Perl: \lx@physics@fenced — fenced stuff with optional semantics
  DefPrimitive!("\\lx@physics@fenced{}{}{}{}{}", sub[(cs, semantic, function, open, close)] {
    let cs_tks = cs;
    let semantic_tex = semantic.untex_string();
    let semantic_opt = if semantic_tex.is_empty() { None } else { Some(semantic_tex) };
    let function_tks = function;
    let open_tks = open;
    let close_tks = close;
    let (no_stretch, size_tok) = phys_read_size()?;
    let arg = read_arg(ExpansionLevel::Off)?;
    let arg1 = Tokens::new(vec![i_arg("1")]);

    // Reversion: \cs size {#1}
    let mut rev_tks: Vec<Token> = Vec::new();
    rev_tks.extend(cs_tks.unlist());
    rev_tks.extend(phys_rev_size(no_stretch, &size_tok));
    rev_tks.extend(phys_rev_arg(arg1.clone(), &None, &None).unlist());
    let reversion = Tokens::new(rev_tks);

    // Content
    let content = if let Some(sem) = semantic_opt {
      i_apply(&[], i_symbol(&[("meaning", Tokenize!(sem))], None), vec![arg1])
    } else {
      arg1
    };

    // Presentation: [function] open #1 close
    let mut pres = Vec::new();
    if !function_tks.is_empty() {
      pres.extend(function_tks.unlist());
    }
    pres.extend(phys_open(no_stretch, &size_tok, open_tks).unlist());
    pres.push(i_arg("1"));
    pres.extend(phys_close(no_stretch, &size_tok, close_tks).unlist());
    let presentation = Tokens::new(pres);

    let result = i_dual(
      &[("reversion", reversion)],
      content, presentation, vec![arg],
    )?;
    unread(result);
  });

  DefMacro!("\\pqty", "\\lx@physics@fenced{\\pqty}{}{}{(}{)}", protected => true);
  DefMacro!("\\bqty", "\\lx@physics@fenced{\\bqty}{}{}{[}{]}", protected => true);
  DefMacro!("\\vqty", "\\lx@physics@fenced{\\vqty}{}{}{\u{007C}}{\u{007C}}", protected => true);
  DefMacro!("\\Bqty", "\\lx@physics@fenced{\\Bqty}{}{}{\\{}{\\}}", protected => true);
  DefMacro!("\\absolutevalue", "\\lx@physics@fenced{\\absolutevalue}{absolute-value}{}{\\vert}{\\vert}", protected => true);
  DefMacro!("\\norm", "\\lx@physics@fenced{\\norm}{norm}{}{\\|}{\\|}", protected => true);
  Let!("\\abs", "\\absolutevalue");

  // Perl: \evaluated — fenced arg, then read sub/superscript limits.
  // Perl kind: DefMacro with gullet-level sub body returning I_dual(...).
  // Rust kind: DefPrimitive with imperative stomach-level body — same
  // structured XMDual output, parsed at digest time instead of expansion
  // time. WISDOM #44 (not #41 — #41 covers math-mode ParameterType
  // adaptations; the kind shift here is the expandability difference).
  // Practically safe because physics notation is math-mode stomach-time
  // only; no call site is known to wrap `\evaluated` in `\edef`.
  // WISDOM #44 verified 2026-04-23: zero `\edef`/`\ifx`/`\expandafter`
  // uses of `\evaluated` across LaTeXML/lib + ar5iv-bindings.
  // DefMacro (expansion-time) — reads a delimited `(…|`/`[…|` arg via `phys_read_arg`
  // (then optional `_`/`^` limits); same WISDOM #44 alignment reason as `\mqty`/
  // `\lx@physics@operatorP`. Return the dual.
  DefMacro!("\\evaluated", {
    let (no_stretch, size_tok) = phys_read_size()?;
    let _c = Token::from("|");
    let (arg, open, close) = phys_read_arg(true, true, |s| {
      match s {
        "(" | "[" => Some("|"),
        _ => None,
      }
    })?;
    let arg = arg.unwrap_or_default();
    // Read optional sub/superscript
    let mut lower: Option<Tokens> = None;
    let mut upper: Option<Tokens> = None;
    loop {
      let next = read_token()?;
      if let Some(t) = next {
        if lower.is_none() && t.get_catcode() == Catcode::SUB {
          lower = Some(read_arg(ExpansionLevel::Off)?);
        } else if upper.is_none() && t.get_catcode() == Catcode::SUPER {
          upper = Some(read_arg(ExpansionLevel::Off)?);
        } else {
          unread_one(t);
          break;
        }
      } else { break; }
    }
    let a1 = Tokens::new(vec![i_arg("1")]);
    let mut all_args = vec![arg];
    let mut content_args = vec![a1.clone()];
    let mut rev = vec![T_CS!("\\evaluated")];
    rev.extend(phys_rev_size(no_stretch, &size_tok));
    rev.extend(phys_rev_arg(a1, &open, &close).unlist());

    let mut pres_suffix = Vec::new();
    if let Some(lo) = lower {
      let a2 = Tokens::new(vec![i_arg("2")]);
      all_args.push(lo);
      content_args.push(a2.clone());
      rev.push(T_SUB!());
      rev.extend(phys_rev_arg(a2, &None, &None).unlist());
      pres_suffix.push(T_SUB!());
      pres_suffix.push(T_BEGIN!());
      pres_suffix.push(i_arg("2"));
      pres_suffix.push(T_END!());
    }
    if let Some(up) = upper {
      let an = Tokens::new(vec![i_arg(&(all_args.len() + 1).to_string())]);
      all_args.push(up);
      content_args.push(an.clone());
      rev.push(T_SUPER!());
      rev.extend(phys_rev_arg(an, &None, &None).unlist());
      pres_suffix.push(T_SUPER!());
      pres_suffix.push(T_BEGIN!());
      pres_suffix.push(i_arg(&all_args.len().to_string()));
      pres_suffix.push(T_END!());
    }
    let reversion = Tokens::new(rev);
    let content = i_apply(&[],
      i_symbol(&[("meaning", Tokenize!("evaluated-at"))], None), content_args);
    let open_tks = open.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or_else(|| Tokenize!("."));
    let close_tks = close.map(|_| Tokenize!("|")).unwrap_or_else(|| Tokenize!("|"));
    let mut pres = Vec::new();
    pres.extend(
      i_wrap(None, Tokens::new([
        phys_open(no_stretch, &size_tok, open_tks).unlist(),
        vec![i_arg("1")],
        phys_close(no_stretch, &size_tok, close_tks).unlist(),
      ].concat())).unlist()
    );
    pres.extend(pres_suffix);
    let presentation = Tokens::new(pres);
    let result = i_dual(&[("reversion", reversion)], content, presentation, all_args)?;
    Ok(result)
  }, protected => true);
  Let!("\\eval", "\\evaluated");

  // Perl: \order — O(arg) with meaning=order, function=\ordersymbol
  DefMacro!("\\ordersymbol", r"\mathcal{O}");
  // Intentional — WISDOM #44, see physics umbrella L178.
  DefMacro!("\\order", "\\lx@physics@fenced{\\order}{order}{\\ordersymbol}{(}{)}", protected => true);

  // Perl: \lx@physics@fencedII — 2-argument fenced
  DefPrimitive!("\\lx@physics@fencedII{}{}{}{}{}", sub[(cs, semantic, _function, open, close)] {
    let cs_tks = cs;
    let semantic_tex = semantic.untex_string();
    let open_tks = open;
    let close_tks = close;
    let (no_stretch, size_tok) = phys_read_size()?;
    let arg1_tok = read_arg(ExpansionLevel::Off)?;
    let arg2_tok = read_arg(ExpansionLevel::Off)?;
    let a1 = Tokens::new(vec![i_arg("1")]);
    let a2 = Tokens::new(vec![i_arg("2")]);

    // Reversion
    let mut rev = Vec::new();
    rev.extend(cs_tks.unlist());
    rev.extend(phys_rev_size(no_stretch, &size_tok));
    rev.extend(phys_rev_arg(a1.clone(), &None, &None).unlist());
    rev.extend(phys_rev_arg(a2.clone(), &None, &None).unlist());
    let reversion = Tokens::new(rev);

    // Content: apply(symbol(meaning), arg1, arg2)
    let content = i_apply(&[], i_symbol(&[("meaning", Tokenize!(semantic_tex))], None),
      vec![a1, a2]);

    // Presentation: open arg1 , arg2 close
    let mut pres = Vec::new();
    pres.extend(phys_open(no_stretch, &size_tok, open_tks).unlist());
    pres.push(i_arg("1"));
    pres.push(T_OTHER!(","));
    pres.push(i_arg("2"));
    pres.extend(phys_close(no_stretch, &size_tok, close_tks).unlist());
    let presentation = Tokens::new(pres);

    let result = i_dual(
      &[("reversion", reversion)],
      content, presentation, vec![arg1_tok, arg2_tok],
    )?;
    unread(result);
  });

  DefMacro!("\\commutator", "\\lx@physics@fencedII{\\commutator}{commutator}{}{[}{]}", protected => true);
  DefMacro!("\\anticommutator", "\\lx@physics@fencedII{\\anticommutator}{anticommutator}{}{\\{}{\\}}", protected => true);
  DefMacro!("\\poissonbracket", "\\lx@physics@fencedII{\\poissonbracket}{poisson-bracket}{}{\\{}{\\}}", protected => true);
  Let!("\\comm", "\\commutator");
  Let!("\\acomm", "\\anticommutator");
  // physics.sty:204 (the same command under its third name)
  Let!("\\acommutator", "\\anticommutator");
  Let!("\\pb", "\\poissonbracket");

  //======================================================================
  // Vector Notation
  // Perl L229-231: \lx@physics@mathbfit is a DefConstructor with bounded +
  // requireMath and a bold+italic+serif font merge. The starred form of
  // \vectorbold / \vectorarrow / \vectorunit routes through it to render
  // italic vectors; non-starred falls through to \mathbf (upright bold).
  // The prior Rust port collapsed all three to \mathbf, losing the starred
  // italic case entirely.
  DefConstructor!("\\lx@physics@mathbfit{}", "#1",
    bounded => true, require_math => true,
    font => { shape => "italic", family => "serif", series => "bold", forcebold => true },
    reversion => "{\\bf\\it#1}");
  DefMacro!("\\vectorbold OptionalMatch:* {}",
    "\\lx@wrap[role=ID]{\\ifx.#1.\\mathbf{#2}\\else\\lx@physics@mathbfit{#2}\\fi}", protected => true);
  DefMacro!("\\vectorarrow OptionalMatch:* {}",
    "\\lx@wrap[role=ID]{\\lx@math@overrightarrow{\\ifx.#1.\\mathbf{#2}\\else\\lx@physics@mathbfit{#2}\\fi}}", protected => true);
  DefMacro!("\\vectorunit OptionalMatch:* {}",
    "\\lx@wrap[role=ID]{\\hat{\\ifx.#1.\\mathbf{#2}\\else\\lx@physics@mathbfit{#2}\\fi}}", protected => true);
  Let!("\\vb", "\\vectorbold");
  Let!("\\va", "\\vectorarrow");
  Let!("\\vu", "\\vectorunit");

  DefMath!("\\dotproduct", None, "\u{22C5}", role => "MULOP", meaning => "dot-product");
  DefMath!("\\crossproduct", None, "\u{00D7}", role => "MULOP", meaning => "cross-product");
  Let!("\\vdot", "\\dotproduct");
  Let!("\\cross", "\\crossproduct");
  // Intentional — WISDOM #44, see physics umbrella L178.
  Let!("\\cp", "\\crossproduct");

  // Perl: \lx@physics@operator — operator with optional delimited arg
  // DefMacro (expansion-time) — reads a delimited arg via `phys_read_arg`; same
  // WISDOM #44 alignment reason as `\mqty`/`\lx@physics@operatorP`. Return the dual.
  DefMacro!("\\lx@physics@operator{}{}{}", sub[(cs, semantic, function)] {
    let cs_tks = cs;
    let semantic_tex = semantic.untex_string();
    let function_tks = function;
    let cfunc = i_symbol(&[("meaning", Tokenize!(semantic_tex))], None);
    let (no_stretch, size_tok) = phys_read_size()?;
    let (arg, open, close) = phys_read_arg(false, true, physics_delimiters)?;

    if let Some(arg_tks) = arg {
      let a1 = Tokens::new(vec![i_arg("1")]);
      // Has argument: apply(cfunc, arg)
      let mut rev = Vec::new();
      rev.extend(cs_tks.unlist());
      rev.extend(phys_rev_size(no_stretch, &size_tok));
      rev.extend(phys_rev_arg(a1.clone(), &open, &close).unlist());
      let reversion = Tokens::new(rev);

      let content = i_apply(&[], cfunc, vec![a1]);
      let open_tks = open.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or_default();
      let close_tks = close.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or_default();
      let mut pres = Vec::new();
      pres.extend(function_tks.unlist());
      pres.extend(phys_open(no_stretch, &size_tok, open_tks).unlist());
      pres.push(i_arg("1"));
      pres.extend(phys_close(no_stretch, &size_tok, close_tks).unlist());
      let presentation = Tokens::new(pres);

      let result = i_dual(
        &[("reversion", reversion)],
        content, presentation, vec![arg_tks],
      )?;
      Ok(result)
    } else {
      // No argument: just the operator symbol
      let result = i_dual(
        &[("role", Tokenize!("OPERATOR")), ("reversion", cs_tks)],
        cfunc, function_tks, vec![],
      )?;
      Ok(result)
    }
  });

  DefMacro!("\\gradient", "\\lx@physics@operator{\\gradient}{gradient}{\\nabla}", protected => true);
  DefMacro!("\\divergence", "\\lx@physics@operator{\\divergence}{divergence}{\\nabla\\cdot}", protected => true);
  DefMacro!("\\curl", "\\lx@physics@operator{\\curl}{curl}{\\nabla\\cross}", protected => true);
  DefMacro!("\\laplacian", "\\lx@physics@operator{\\laplacian}{laplacian}{\\nabla^2}", protected => true);
  Let!("\\grad", "\\gradient");
  Let!("\\divisionsymbol", "\\div");
  Let!("\\div", "\\divergence");

  //======================================================================
  // Intentional — WISDOM #44, see physics umbrella L178.
  // Operators with power
  // Perl: \lx@physics@operatorP — operator with optional power and paren-delimited arg

  // MUST be a DefMacro (expansion-time), not a DefPrimitive — see WISDOM #44's
  // alignment-exception. This operator reads a delimited/optional argument
  // (`[power]` via `phys_read_optional`, `(arg)` via `phys_read_arg`); as a
  // digestion-time primitive an enclosing eqnarray's column scan saw the `\\`
  // inside that argument BEFORE this code consumed it — so `\tr\big[ A \\ B \big]`
  // (the trace arg straddling an eqnarray row break) leaked its `\\` into the
  // eqnarray → `\lx@begin@alignment … mode-switch to math due to
  // \lx@begin@inline@math` + `equationgroup`-in-`XMath` cascade (witness
  // 2003.02721, 13 errors, Perl 0; `\tr` has been `\opbraces{\trace}` since, which
  // reads no size, OD #1263). Perl's `\lx@physics@operatorP` is a DefMacro
  // (expansion-time), so it grabs the argument first. Return the dual(s) instead
  // of `gullet::unread`.
  DefMacro!("\\lx@physics@operatorP{}{}{}", sub[(cs, semantic, function)] {
    let cs_tks = cs;
    let semantic_tex = semantic.untex_string();
    let function_tks = function;
    let cfunc = i_symbol(&[("meaning", Tokenize!(semantic_tex))], None);
    let pfunc = function_tks;
    // physics.sty:279-304 `\opbraces{ m g o d() }`/`\trigbraces{ m o d() }` read no size and no star: a following
    // `\Bigg[` is the paper's own sized bracket, which the size read took and then read `[…]` across a row break as the
    // power (2609.12812, 39468; Perl physics.sty.ltxml:282 alike, KNOWN_PERL_ERRORS #503).
    let (no_stretch, size_tok) = (false, None);
    // physics.sty:300-360: the trig family (and `\log`, `\ln`) is `\trigbraces{ m o d() }`, the rest
    // `\opbraces{ m g o d() }`: only the latter takes a `{…}` argument (witness 2605.20398
    // `\sin[\ell \varphi] {\mathrm e}`; KPE #356).
    let cs_name = cs_tks.to_string();
    let cs_name = cs_name.trim_start_matches('\\');
    let trig = PHYS_TRIGBRACES.contains(&cs_name);
    // `\trigbraces` (:300-305) raises its `[…]` as a power before a `(…)`; `\opbraces` (:279-298) fences it as the
    // argument (`\fbraces{\lbrack}{\rbrack}`, :290), what follows it printed as written: `\exp[[a]b](y)` is
    // "exp[[a]b](y)", no power.
    let (power, (arg, open, close)) = if trig {
      let power = phys_read_optional("\\trigbraces")?;
      (power, phys_read_arg(false, false, |s| if s == "(" { Some(")") } else { None })?)
    } else {
      let (arg, fences) = phys_read_opbraces_arg()?.map_or((None, None), |(arg, f)| (Some(arg), f));
      (None, (arg, fences.map(|f| f.0), fences.map(|f| f.1)))
    };

    if arg.is_none() {
      // No argument — return bare operator followed by the (re-bracketed) power.
      let result = i_dual(
        &[("reversion", cs_tks)],
        cfunc, pfunc, vec![],
      )?;
      let mut out: Vec<Token> = result.unlist();
      if let Some(ref pwr) = power {
        out.push(T_OTHER!("["));
        out.extend_from_slice(pwr.unlist_ref());
        out.push(T_OTHER!("]"));
      }
      Ok(Tokens::new(out))
    } else {
      let arg_tks = arg.unwrap();
      let a1 = Tokens::new(vec![i_arg("1")]);

      let mut content_op = cfunc.clone();
      let mut pres_func = pfunc.clone();
      let mut all_args = vec![arg_tks];
      let mut rev = Vec::new();
      rev.extend(cs_tks.unlist());
      rev.extend(phys_rev_size(no_stretch, &size_tok));

      if let Some(pwr) = power {
        // With power: cfunc^power applied to arg
        let a2 = Tokens::new(vec![i_arg("2")]);
        content_op = i_apply(&[], i_symbol(&[("meaning", Tokenize!("power"))], None),
          vec![cfunc, a2.clone()]);
        pres_func = i_superscript(
          &[("role", Tokenize!("OPFUNCTION"))],
          pfunc, a2);
        rev.push(T_OTHER!("["));
        rev.push(i_arg("2"));
        rev.push(T_OTHER!("]"));
        all_args.push(pwr);
      }

      rev.extend(phys_rev_arg(a1.clone(), &open, &close).unlist());
      let reversion = Tokens::new(rev);
      let content = i_apply(&[], content_op, vec![a1]);

      // physics.sty:279-298 `\opbraces`: a `{…}` argument prints between braces (KPE #356)
      // (`\fbraces{\lbrace}{\rbrace}`, `\det{M}` is "det{M}"); a `(…)` one between its own fences.
      let braced = open.is_none() && PHYS_OPBRACES.contains(&cs_name);
      let (default_open, default_close) = if braced { ("\\{", "\\}") } else { ("(", ")") };
      let open_tks = open.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or_else(|| Tokenize!(default_open));
      let close_tks = close.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or_else(|| Tokenize!(default_close));
      let mut pres = Vec::new();
      pres.extend(pres_func.unlist());
      pres.extend(phys_open(no_stretch, &size_tok, open_tks).unlist());
      pres.push(i_arg("1"));
      pres.extend(phys_close(no_stretch, &size_tok, close_tks).unlist());
      let presentation = Tokens::new(pres);

      let result = i_dual(
        &[("reversion", reversion)],
        content, presentation, all_args,
      )?;
      Ok(result)
    }
  });

  // physics.sty:158-305: `\fbraces`, `\opbraces{ m g o d() }` and `\trigbraces{ m o d() }`, which a document wraps
  // its own operator in (`\DeclareDocumentCommand\sgn{}{\opbraces{\operatorname{sgn}}}`; witnesses 1806.11511,
  // 2001.00032, 2212.05351, 2408.08948, 2511.15350, 2604.24399, 2607.27313). Each reads as its text does and builds
  // `\lx@physics@operatorP`'s dual around the document's operator; Perl defines none of them (OD #1258).
  DefConstructor!("\\lx@physics@opfunction", "",
    after_construct => sub[document, _whatsit] { phys_mark_opfunction(document)?; },
    reversion => "");
  // The operator `#2` as the command `#1` that stands for it (`\tr` for `\trace`); a `\limits` after the command
  // reaches the operator (amsopn.sty:50-53 `\nolimits`, which it overrides).
  DefConstructor!("\\lx@physics@aswritten Undigested {}", "#2",
    after_construct => sub[document, whatsit] {
      if let Some(pos) = whatsit.get_property("scriptpos")
        && let Some(mut op) = document.get_node().get_last_element_child()
      {
        op.set_attribute("scriptpos", &pos.to_string())?;
      }
    },
    reversion => "#1");
  DefMacro!("\\fbraces", {
    let size = phys_read_size()?;
    let open = read_arg(ExpansionLevel::Off)?;
    let close = read_arg(ExpansionLevel::Off)?;
    let op = read_arg(ExpansionLevel::Off)?;
    let arg = read_arg(ExpansionLevel::Off)?;
    // physics.sty:161-162: a star wins over a size (`\fbraces*\big` sets plain fences); both stay in the reversion.
    let mut rev = vec![T_CS!("\\fbraces")];
    if size.0 {
      rev.push(T_OTHER!("*"));
    }
    rev.extend(size.1);
    let size = if size.0 { (true, None) } else { size };
    for part in [&open, &close] {
      rev.push(T_BEGIN!());
      rev.extend_from_slice(part.unlist_ref());
      rev.push(T_END!());
    }
    rev.extend([T_BEGIN!(), i_arg("2"), T_END!(), T_BEGIN!(), i_arg("1"), T_END!()]);
    phys_braces_dual(Tokens::new(rev), op, None, arg, open, close, size)
  }, protected => true);
  // `\opbraces`: a `{…}`, else a `[…]`, else a `(…)` argument is fenced; what follows a fenced one (`[#3]`, `(#4)`)
  // the text prints as written, so it stays in the input. Unlike `\lx@physics@operatorP`, `[…]` is no power.
  DefMacro!("\\opbraces{}", sub[(op)] {
    Ok(phys_opbraces(op.clone(), vec![T_CS!("\\opbraces"), T_BEGIN!(), i_arg("2"), T_END!()])?.unwrap_or(op))
  }, protected => true);
  // `\trigbraces`: `[…]` is a power before a `(…)` argument, else printed as written.
  DefMacro!("\\trigbraces{}", sub[(op)] {
    let power = phys_read_optional("\\trigbraces")?;
    let (arg, open, close) = phys_read_arg(false, false, |s| if s == "(" { Some(")") } else { None })?;
    let (Some(arg), Some(open), Some(close)) = (arg, open, close) else {
      let mut out = op.unlist();
      if let Some(power) = power {
        out.push(T_OTHER!("["));
        out.extend(power.unlist());
        out.push(T_OTHER!("]"));
      }
      return Ok(Tokens::new(out));
    };
    let mut rev = vec![T_CS!("\\trigbraces"), T_BEGIN!(), i_arg("2"), T_END!()];
    if power.is_some() {
      rev.extend([T_OTHER!("["), i_arg("3"), T_OTHER!("]")]);
    }
    rev.extend([open, i_arg("1"), close]);
    phys_braces_dual(Tokens::new(rev), op, power, arg, Tokens::new(vec![open]), Tokens::new(vec![close]), (false, None))
  }, protected => true);

  // All trig/math operators via \lx@physics@operatorP
  // Perl: loops through @operators list
  // `\protected`, the long names too: run in an `\edef` they would look for their argument there, and two formulas
  // of one `\acrodef` swapped their `tex=`.
  DefMacro!("\\sine", "\\lx@physics@operatorP{\\sin}{sine}{\\operatorname{sin}}", protected => true);
  DefMacro!("\\cosine", "\\lx@physics@operatorP{\\cos}{cosine}{\\operatorname{cos}}", protected => true);
  DefMacro!("\\tangent", "\\lx@physics@operatorP{\\tan}{tangent}{\\operatorname{tan}}", protected => true);
  DefMacro!("\\cosecant", "\\lx@physics@operatorP{\\csc}{cosecant}{\\operatorname{csc}}", protected => true);
  DefMacro!("\\secant", "\\lx@physics@operatorP{\\sec}{secant}{\\operatorname{sec}}", protected => true);
  DefMacro!("\\cotangent", "\\lx@physics@operatorP{\\cot}{cotangent}{\\operatorname{cot}}", protected => true);
  DefMacro!("\\hypsine", "\\lx@physics@operatorP{\\sinh}{hypsine}{\\operatorname{sinh}}", protected => true);
  DefMacro!("\\hypcosine", "\\lx@physics@operatorP{\\cosh}{hypcosine}{\\operatorname{cosh}}", protected => true);
  DefMacro!("\\hyptangent", "\\lx@physics@operatorP{\\tanh}{hyptangent}{\\operatorname{tanh}}", protected => true);
  DefMacro!("\\arcsine", "\\lx@physics@operatorP{\\arcsin}{arcsine}{\\operatorname{arcsin}}", protected => true);
  DefMacro!("\\arccosine", "\\lx@physics@operatorP{\\arccos}{arccosine}{\\operatorname{arccos}}", protected => true);
  DefMacro!("\\arctangent", "\\lx@physics@operatorP{\\arctan}{arctangent}{\\operatorname{arctan}}", protected => true);
  DefMacro!("\\exponential", "\\lx@physics@operatorP{\\exp}{exponential}{\\operatorname{exp}}", protected => true);
  DefMacro!("\\logarithm", "\\lx@physics@operatorP{\\log}{logarithm}{\\operatorname{log}}", protected => true);
  DefMacro!("\\naturallogarithm", "\\lx@physics@operatorP{\\ln}{natural-logarithm}{\\operatorname{ln}}", protected => true);
  DefMacro!("\\determinant", "\\lx@physics@operatorP{\\det}{determinant}{\\operatorname{det}}", protected => true);
  DefMacro!("\\Probability", "\\lx@physics@operatorP{\\Pr}{probability}{\\operatorname{Pr}}", protected => true);

  // Operator names ported from Perl long→short mapping
  DefMacro!("\\sin", "\\lx@physics@operatorP{\\sin}{sine}{\\operatorname{sin}}", protected => true);
  DefMacro!("\\cos", "\\lx@physics@operatorP{\\cos}{cosine}{\\operatorname{cos}}", protected => true);
  DefMacro!("\\tan", "\\lx@physics@operatorP{\\tan}{tangent}{\\operatorname{tan}}", protected => true);
  DefMacro!("\\csc", "\\lx@physics@operatorP{\\csc}{cosecant}{\\operatorname{csc}}", protected => true);
  DefMacro!("\\sec", "\\lx@physics@operatorP{\\sec}{secant}{\\operatorname{sec}}", protected => true);
  DefMacro!("\\cot", "\\lx@physics@operatorP{\\cot}{cotangent}{\\operatorname{cot}}", protected => true);
  DefMacro!("\\sinh", "\\lx@physics@operatorP{\\sinh}{hyperbolic-sine}{\\operatorname{sinh}}", protected => true);
  DefMacro!("\\cosh", "\\lx@physics@operatorP{\\cosh}{hyperbolic-cosine}{\\operatorname{cosh}}", protected => true);
  DefMacro!("\\tanh", "\\lx@physics@operatorP{\\tanh}{hyperbolic-tangent}{\\operatorname{tanh}}", protected => true);
  DefMacro!("\\arcsin", "\\lx@physics@operatorP{\\arcsin}{arcsine}{\\operatorname{arcsin}}", protected => true);
  DefMacro!("\\arccos", "\\lx@physics@operatorP{\\arccos}{arccosine}{\\operatorname{arccos}}", protected => true);
  DefMacro!("\\arctan", "\\lx@physics@operatorP{\\arctan}{arctangent}{\\operatorname{arctan}}", protected => true);
  DefMacro!("\\exp", "\\lx@physics@operatorP{\\exp}{exponential}{\\operatorname{exp}}", protected => true);
  DefMacro!("\\log", "\\lx@physics@operatorP{\\log}{logarithm}{\\operatorname{log}}", protected => true);
  DefMacro!("\\ln", "\\lx@physics@operatorP{\\ln}{natural-logarithm}{\\operatorname{ln}}", protected => true);
  DefMacro!("\\det", "\\lx@physics@operatorP{\\det}{determinant}{\\operatorname{det}}", protected => true);
  DefMacro!("\\Pr", "\\lx@physics@operatorP{\\Pr}{probability}{\\operatorname{Pr}}", protected => true);

  // Let long names point to short names (Perl: Let('\sine', '\sin') etc.)
  Let!("\\asin", "\\arcsin");
  Let!("\\acos", "\\arccos");
  Let!("\\atan", "\\arctan");
  Let!("\\asine", "\\arcsin");
  Let!("\\acosine", "\\arccos");
  Let!("\\atangent", "\\arctan");

  DefMacro!("\\arccsc", "\\lx@physics@operatorP{\\arccsc}{arccosecant}{\\operatorname{arccsc}}", protected => true);
  DefMacro!("\\arcsec", "\\lx@physics@operatorP{\\arcsec}{arcsecant}{\\operatorname{arcsec}}", protected => true);
  DefMacro!("\\arccot", "\\lx@physics@operatorP{\\arccot}{arccotangent}{\\operatorname{arccot}}", protected => true);
  DefMacro!("\\csch", "\\lx@physics@operatorP{\\csch}{hyperbolic-cosecant}{\\operatorname{csch}}", protected => true);
  DefMacro!("\\sech", "\\lx@physics@operatorP{\\sech}{hyperbolic-secant}{\\operatorname{sech}}", protected => true);
  Let!("\\hypcosecant", "\\csch");
  Let!("\\hypsecant", "\\sech");
  DefMacro!("\\hypcotangent", "\\lx@physics@operatorP{\\coth}{hyperbolic-cotangent}{\\operatorname{coth}}", protected => true);
  Let!("\\acsc", "\\arccsc");
  Let!("\\asec", "\\arcsec");
  Let!("\\acot", "\\arccot");
  Let!("\\arccosecant", "\\arccsc");
  Let!("\\arcsecant", "\\arcsec");
  Let!("\\arccotangent", "\\arccot");
  Let!("\\acosecant", "\\arccsc");
  Let!("\\asecant", "\\arcsec");
  Let!("\\acotangent", "\\arccot");

  // physics.sty:269-273 `\DeclareMathOperator`s: plain operators that read no argument, so in `\trace(\rho &(F+G))`
  // the `&` ends the cell (2307.12529); their meaning stays for the content. Perl physics.sty.ltxml:318-326 reads a
  // fenced argument and leaves `\Residue` undefined (OXIDIZED_DESIGN_DIVERGENCES #1263). Each reverts as written
  // (`\trace\rho`; Perl's reverts `\tr\rho`), the declared operator kept as `\lx@physics@<name>`.
  for (cs, text, meaning) in [
    ("\\trace", "tr", "trace"), ("\\Trace", "Tr", "trace"), ("\\rank", "rank", "rank"),
    ("\\erf", "erf", "error-function"), ("\\Residue", "Res", "residue"),
  ] {
    amsopn_sty::declare_math_operator(T_CS!(cs), false, Tokenize!(text), Some(meaning))?;
    let op = T_CS!(s!("\\lx@physics@{}", &cs[1..]));
    let_i(&op, &T_CS!(cs), None);
    DefMacro!(T_CS!(cs), None, Tokens::new(vec![
      T_CS!("\\lx@physics@aswritten"), T_BEGIN!(), T_CS!(cs), T_END!(), T_BEGIN!(), op, T_END!(),
    ]), protected => true);
  }
  // physics.sty:353-355 `\DeclareDocumentCommand\tr{}{\opbraces{\trace}}`, under `notrig` (:371-373) `{\trace}`; the
  // operator is looked up at use, so a document's `\renewcommand\trace` reaches `\tr`. Each reverts as written
  // (2412.08690 `\tr\ln`, 1906.04693 `\Tr_{A}`).
  if x_equals(&T_CS!("\\trigopt"), &T_OTHER!("1")) {
    DefMacro!("\\tr", { phys_tr("\\tr", "\\trace") }, protected => true);
    DefMacro!("\\Tr", { phys_tr("\\Tr", "\\Trace") }, protected => true);
    DefMacro!("\\Res", { phys_tr("\\Res", "\\Residue") }, protected => true);
  } else {
    DefMacro!("\\tr", "\\lx@physics@aswritten{\\tr}{\\trace}", protected => true);
    DefMacro!("\\Tr", "\\lx@physics@aswritten{\\Tr}{\\Trace}", protected => true);
    DefMacro!("\\Res", "\\lx@physics@aswritten{\\Res}{\\Residue}", protected => true);
  }
  DefMacro!("\\principalvalue", "\\lx@physics@operatorP{\\principalvalue}{principal-value}{\\mathcal{P}}", protected => true);
  DefMacro!("\\PV", "\\lx@physics@operatorP{\\PV}{principal-value}{\\operatorname{P.V.}}", protected => true);
  // Intentional — WISDOM #44, see physics umbrella L178.
  Let!("\\pv", "\\principalvalue");

  // Perl: \lx@physics@ReIm — Re/Im with optional braced arg
  DefPrimitive!("\\lx@physics@ReIm{}{}{}{}", sub[(cs, semantic, raw, function)] {
    let cs_tks = cs;
    let semantic_tex = semantic.untex_string();
    let raw_tks = raw;
    let function_tks = function;
    let (no_stretch, size_tok) = phys_read_size()?;
    let cfunc = i_symbol(&[("meaning", Tokenize!(semantic_tex))], None);
    let arg = phys_read_arg_tex()?;

    if let Some(arg_tks) = arg {
      let a1 = Tokens::new(vec![i_arg("1")]);
      let mut rev = Vec::new();
      rev.extend(cs_tks.unlist());
      rev.extend(phys_rev_size(no_stretch, &size_tok));
      rev.extend(phys_rev_arg(a1.clone(), &None, &None).unlist());
      let reversion = Tokens::new(rev);

      let content = i_apply(&[], cfunc, vec![a1]);
      let mut pres = Vec::new();
      pres.extend(function_tks.unlist());
      pres.extend(phys_open(no_stretch, &size_tok, Tokenize!("\\lbrace")).unlist());
      pres.push(i_arg("1"));
      pres.extend(phys_close(no_stretch, &size_tok, Tokenize!("\\rbrace")).unlist());
      let presentation = Tokens::new(pres);

      let result = i_dual(&[("reversion", reversion)], content, presentation, vec![arg_tks])?;
      unread(result);
    } else {
      // Bare — just the operator symbol
      let result = i_dual(
        &[("role", Tokenize!("OPERATOR")), ("reversion", raw_tks)],
        cfunc, function_tks, vec![])?;
      unread(result);
    }
  });

  // Save old \Re and \Im BEFORE redefining (Perl: Let at L329-330, before DefMacro at L349-350)
  Let!("\\real", "\\Re");
  Let!("\\imaginary", "\\Im");

  DefMacro!("\\Re", "\\lx@physics@ReIm{\\Re}{real-part}{\\real}{\\operatorname{Re}}", protected => true);
  DefMacro!("\\Im", "\\lx@physics@ReIm{\\Im}{imaginary-part}{\\imaginary}{\\operatorname{Im}}", protected => true);

  //======================================================================
  // Intentional — WISDOM #44, see physics umbrella L178.
  // Quick quad text
  // Perl: OptionalMatch:* — * means no leading \quad
  // physics.sty:377-402 sets the text in `\text`, which follows a script, no `\mbox`.
  DefPrimitive!("\\qqtext", {
    let star = phys_read_star()?;
    let arg = read_arg(ExpansionLevel::Off)?;
    let mut tks = Vec::new();
    if !star { tks.push(T_CS!("\\quad")); }
    tks.push(T_CS!("\\text"));
    tks.push(T_BEGIN!());
    tks.extend(arg.unlist());
    tks.push(T_END!());
    tks.push(T_CS!("\\quad"));
  // Intentional — WISDOM #44, see physics umbrella L178.
    unread(Tokens::new(tks));
  });
  DefMacro!("\\qcomma", r",\quad", protected => true);
  DefPrimitive!("\\qcc", {
    let star = phys_read_star()?;
    let mut tks = Vec::new();
    if !star { tks.push(T_CS!("\\quad")); }
    tks.push(T_CS!("\\text"));
    tks.push(T_BEGIN!());
    tks.extend(Tokenize!("c.c.").unlist());
    tks.push(T_END!());
    tks.push(T_CS!("\\quad"));
    unread(Tokens::new(tks));
  });
  Let!("\\qq", "\\qqtext");
  Let!("\\qc", "\\qcomma");
  // physics.sty:383-401: each `\q<word>` is ltcmd `s`, `\text{<\quad unless starred><word>\quad}`;
  // the star is looked for past spaces (`phys_read_star`), as for `\qqtext`/`\qcc` above. Perl's
  // `OptionalMatch:*` (physics.sty.ltxml, foreach word) reads only the next token.
  DefMacro!("\\lx@physics@qword{}", sub[(word)] {
    let mut tks = vec![T_CS!("\\text"), T_BEGIN!()];
    if !phys_read_star()? {
      tks.push(T_CS!("\\quad"));
    }
    tks.extend(word.unlist());
    tks.extend([T_CS!("\\quad"), T_END!()]);
    Ok(Tokens::new(tks))
  });
  DefMacro!("\\qif", "\\lx@physics@qword{if}", protected => true);
  DefMacro!("\\qthen", "\\lx@physics@qword{then}", protected => true);
  DefMacro!("\\qelse", "\\lx@physics@qword{else}", protected => true);
  DefMacro!("\\qotherwise", "\\lx@physics@qword{otherwise}", protected => true);
  DefMacro!("\\qunless", "\\lx@physics@qword{unless}", protected => true);
  DefMacro!("\\qgiven", "\\lx@physics@qword{given}", protected => true);
  DefMacro!("\\qusing", "\\lx@physics@qword{using}", protected => true);
  DefMacro!("\\qassume", "\\lx@physics@qword{assume}", protected => true);
  DefMacro!("\\qsince", "\\lx@physics@qword{since}", protected => true);
  DefMacro!("\\qlet", "\\lx@physics@qword{let}", protected => true);
  DefMacro!("\\qfor", "\\lx@physics@qword{for}", protected => true);
  DefMacro!("\\qall", "\\lx@physics@qword{all}", protected => true);
  DefMacro!("\\qeven", "\\lx@physics@qword{even}", protected => true);
  DefMacro!("\\qodd", "\\lx@physics@qword{odd}", protected => true);
  DefMacro!("\\qinteger", "\\lx@physics@qword{integer}", protected => true);
  DefMacro!("\\qand", "\\lx@physics@qword{and}", protected => true);
  DefMacro!("\\qor", "\\lx@physics@qword{or}", protected => true);
  DefMacro!("\\qas", "\\lx@physics@qword{as}", protected => true);
  DefMacro!("\\qin", "\\lx@physics@qword{in}", protected => true);

  //======================================================================
  // Derivatives
  // Intentional — WISDOM #44, see physics umbrella L178.
  Let!("\\flatfrac", "\\ifrac");

  // Perl: \lx@physics@diff — differential operator.
  // DefMacro (expansion-time) — reads a delimited `(…)` arg via `phys_read_arg`; same
  // WISDOM #44 alignment reason as `\mqty`/`\lx@physics@operatorP`. Return the dual.
  DefMacro!("\\lx@physics@diff{}{}{}", sub[(cs, semantic, diff)] {
    let cs_tks = cs;
    let semantic_tex = semantic.untex_string();
    let diff_tks = diff;
    let cfunc = i_symbol(&[("meaning", Tokenize!(semantic_tex))], None);
    let pfunc = i_wrap(Some(Tokenize!("role=DIFFOP")), diff_tks);
    let degree = phys_read_optional(&cs_tks.to_string())?;
    let (arg, open, close) = phys_read_arg(false, true, |s| {
      if s == "(" { Some(")") } else { None }
    })?;

    let a1 = Tokens::new(vec![i_arg("1")]);
    let mut all_args: Vec<Tokens> = Vec::new();

    // Reversion
    let mut rev = Vec::new();
    rev.extend(cs_tks.unlist());
    if degree.is_some() {
      rev.push(T_OTHER!("["));
      rev.push(i_arg("2"));
      rev.push(T_OTHER!("]"));
    }
    if let Some(ref _a) = arg {
      rev.extend(phys_rev_arg(a1.clone(), &open, &close).unlist());
    }
    let reversion = Tokens::new(rev);

    let content;
    let presentation;

    if let Some(arg_tks) = arg {
      all_args.push(arg_tks);
      if let Some(deg) = degree {
        let a2 = Tokens::new(vec![i_arg("2")]);
        all_args.push(deg);
        content = i_apply(&[], cfunc, vec![a1, a2.clone()]);
        presentation = Tokens::new([
          i_superscript(&[("role", Tokenize!("DIFFOP"))], pfunc, a2).unlist(),
          phys_open(false, &None, open.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or_default()).unlist(),
          vec![i_arg("1")],
          phys_close(false, &None, close.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or_default()).unlist(),
        ].concat());
      } else {
        content = i_apply(&[], cfunc, vec![a1]);
        presentation = Tokens::new([
          pfunc.unlist(),
          phys_open(false, &None, open.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or_default()).unlist(),
          vec![i_arg("1")],
          phys_close(false, &None, close.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or_default()).unlist(),
        ].concat());
      }

      let result = i_dual(&[("reversion", reversion)], content, presentation, all_args)?;
      Ok(result)
    } else if let Some(deg) = degree {
      let a2 = Tokens::new(vec![i_arg("2")]);
      // Perl passes `$arg, $degree` (physics.sty.ltxml:388): the degree is `#2` with no `#1`.
      all_args.push(Tokens::new(Vec::new()));
      all_args.push(deg);
      content = i_apply(&[], i_symbol(&[("meaning", Tokenize!("functional-power"))], None),
        vec![cfunc, a2.clone()]);
      presentation = i_superscript(&[("role", Tokenize!("DIFFOP"))], pfunc, a2);

      let result = i_dual(
        &[("role", Tokenize!("DIFFOP")), ("reversion", reversion)],
        content, presentation, all_args)?;
      Ok(result)
    } else {
      // Bare differential: just the symbol
      let result = i_dual(
        &[("role", Tokenize!("DIFFOP")), ("reversion", reversion)],
        cfunc, pfunc, vec![])?;
      Ok(result)
    }
  });

  DefMacro!("\\differential", "\\lx@physics@diff{\\differential}{differential}{\\mathrm{d}}", protected => true);
  DefMacro!("\\variation", "\\lx@physics@diff{\\variation}{variation}{\\delta}", protected => true);
  Let!("\\dd", "\\differential");
  Let!("\\var", "\\variation");

  // Intentional — WISDOM #44, see physics umbrella L178.
  // Perl: \lx@physics@deriv — derivative (complex multi-arg parsing)
  // Handles: \dv{var}, \dv{f}{x}, \dv[n]{f}{x}, \dv{var}(expr), \dv*{f}{x}
  // For partial: \pdv{f}{x}{y} (double derivative)
  DefPrimitive!("\\lx@physics@deriv{}{}{}", sub[(cs, semantic, diff)] {
    let cs_tks = cs;
    let semantic_tex = semantic.untex_string();
    let diff_tks = diff;
    let cfunc = i_symbol(&[("meaning", Tokenize!(semantic_tex.clone()))], None);
    let pfunc = i_wrap(Some(Tokenize!("role=DIFFOP")), diff_tks);

    let inline = phys_read_star()?;
    let degree = phys_read_optional(&cs_tks.to_string())?;
    let tmp1 = read_arg(ExpansionLevel::Off)?; // 1st required: var1 or expr
    let (tmp2, open, close) = phys_read_arg(false, true, |s| {
      if s == "(" { Some(")") } else { None }
    })?;

    // For partial derivatives: try to read a 3rd {} arg (2nd var)
    let mut tmp3: Option<Tokens> = None;
    if semantic_tex.as_str().starts_with("partial")
      && let Some(ref _t2) = tmp2
        && open.is_none() {
          // tmp2 was a {} arg, try for 3rd
          let (t3, o3, _c3) = phys_read_arg(false, true, |s| {
            if s == "(" { Some(")") } else { None }
          })?;
          if o3.is_none() { // only accept {} arg, not (arg)
            tmp3 = t3;
          }
        }

    // Determine expr, var, var2
    let (expr, var, var2) = if tmp3.is_some() {
      (Some(tmp1), tmp2.unwrap(), tmp3)
    } else if let Some(t2) = tmp2 {
      if open.is_some() {
        (Some(t2), tmp1, None) // \dv{var}(expr)
      } else {
        (Some(tmp1), t2, None) // \dv{expr}{var}
      }
    } else {
      (None, tmp1, None) // \dv{var}
    };

    // Check if expr is empty
    let expr = expr.filter(|e| !e.is_empty());

    let frac_cs = if inline { T_CS!("\\ifrac") } else { T_CS!("\\frac") };

    if let Some(v2) = var2 {
      // Double derivative: \pdv{f}{x}{y}
      let a1 = Tokens::new(vec![i_arg("1")]); // expr
      let a2 = Tokens::new(vec![i_arg("2")]); // var1
      let a3 = Tokens::new(vec![i_arg("3")]); // var2

      let mut rev = Vec::new();
      rev.extend(cs_tks.unlist());
      if inline { rev.push(T_OTHER!("*")); }
      rev.extend(phys_rev_arg(a1.clone(), &None, &None).unlist());
      rev.extend(phys_rev_arg(a2.clone(), &None, &None).unlist());
      rev.extend(phys_rev_arg(a3.clone(), &None, &None).unlist());
      let reversion = Tokens::new(rev);

      let op = i_apply(&[], cfunc, vec![a2.clone(), Tokenize!("1"), a3.clone(), Tokenize!("1")]);
      let content = if expr.is_some() {
        i_apply(&[], op, vec![a1])
      } else { op };

      // Presentation: \frac{d^2 expr}{dx dy}
      let mut numer = Vec::new();
      numer.extend(i_superscript(&[("role", Tokenize!("DIFFOP"))], pfunc.clone(), Tokenize!("2")).unlist());
      if expr.is_some() { numer.push(i_arg("1")); }
      let mut denom = Vec::new();
      denom.extend(i_apply(&[], pfunc.clone(), vec![a2]).unlist());
      denom.extend(i_apply(&[], pfunc, vec![a3]).unlist());
      let pres = Tokens::new([
        vec![frac_cs, T_BEGIN!()],
        numer,
        vec![T_END!(), T_BEGIN!()],
        denom,
        vec![T_END!()],
      ].concat());

      let has_expr = expr.is_some();
      let mut args = Vec::new();
      if let Some(e) = expr { args.push(e); } else { args.push(Tokens::default()); }
      args.push(var);
      args.push(v2);

      let mut kv = vec![("reversion", reversion)];
      if !has_expr { kv.push(("role", Tokenize!("DIFFOP"))); }
      let result = i_dual(&kv, content, pres, args)?;
      unread(result);
    } else {
      // Single-variable derivative
      let a1 = Tokens::new(vec![i_arg("1")]); // expr (or placeholder)
      let a2 = Tokens::new(vec![i_arg("2")]); // var

      let mut rev = Vec::new();
      rev.extend(cs_tks.unlist());
      if inline { rev.push(T_OTHER!("*")); }

      let mut all_args: Vec<Tokens> = Vec::new();

      if degree.is_some() {
        rev.push(T_OTHER!("["));
        rev.push(i_arg("3"));
        rev.push(T_OTHER!("]"));
      }

      if open.is_some() {
        // \dv{var}(expr) — var first, then expr in parens
        rev.extend(phys_rev_arg(a2.clone(), &None, &None).unlist());
        rev.extend(phys_rev_arg(a1.clone(), &open, &close).unlist());
      } else if expr.is_some() {
        // \dv{expr}{var}
        rev.extend(phys_rev_arg(a1.clone(), &None, &None).unlist());
        rev.extend(phys_rev_arg(a2.clone(), &None, &None).unlist());
      } else {
        // \dv{var} alone
        rev.extend(phys_rev_arg(a2.clone(), &None, &None).unlist());
      }
      let reversion = Tokens::new(rev);

      // Perl physics.sty.ltxml L438: I_apply({}, $cfunc, I_arg(2), ($degree ? I_arg(3) : ()))
      // — the order argument is included ONLY when a degree was given. The earlier
      // Rust port always passed a second arg (an empty Tokens when no degree),
      // which content output rendered as a spurious `absent` (e.g. `\dv{f}{x}` →
      // derivative@(x, absent) instead of Perl's derivative@(x)).
      let op = i_apply(&[], cfunc, if degree.is_some() {
        vec![a2.clone(), Tokens::new(vec![i_arg("3")])]
      } else {
        vec![a2.clone()]
      });

      let content = if expr.is_some() {
        i_apply(&[], op, vec![a1])
      } else { op };

      let has_expr = expr.is_some();
      let has_open = open.is_some();

      // Presentation: \frac{d^n expr}{dx^n} or \frac{d expr}{dx}
      let mut numer = Vec::new();
      if degree.is_some() {
        let a3 = Tokens::new(vec![i_arg("3")]);
        numer.extend(i_superscript(&[("role", Tokenize!("DIFFOP"))], pfunc.clone(), a3).unlist());
      } else {
        numer.extend_from_slice(pfunc.unlist_ref());
      }
      if has_expr && !has_open {
        numer.push(i_arg("1"));
      }
      let mut denom = Vec::new();
      if degree.is_some() {
        let a3 = Tokens::new(vec![i_arg("3")]);
        denom.extend(i_superscript(&[], i_apply(&[], pfunc.clone(), vec![a2]), a3).unlist());
      } else {
        denom.extend(i_apply(&[], pfunc, vec![a2]).unlist());
      }
      let mut pres_tks = vec![frac_cs, T_BEGIN!()];
      pres_tks.extend(numer);
      pres_tks.push(T_END!());
      pres_tks.push(T_BEGIN!());
      pres_tks.extend(denom);
      pres_tks.push(T_END!());
      if has_expr && has_open {
        pres_tks.push(T_CS!("\\lx@ApplyFunction"));
        pres_tks.extend(phys_open(false, &None, open.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or_default()).unlist());
        pres_tks.push(i_arg("1"));
        pres_tks.extend(phys_close(false, &None, close.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or_default()).unlist());
      }
      let presentation = Tokens::new(pres_tks);
      // Perl passes (expr, var, degree) to I_dual unconditionally (physics.sty
      // L455: `$expr, $var, $degree`), so the variable is ALWAYS dual arg #2 and
      // the content's I_arg(2) resolves to it. Always emit an arg-1 slot (empty
      // when there is no expr) so a bare `\dv{x}` keeps the variable at arg 2
      // (else it slid to arg 1 and the op's I_arg(2) rendered as `absent`:
      // `\dv{x}` → derivative@(absent) instead of derivative@(x)). The empty
      // arg-1 is unreferenced when there's no expr (content is `op`, not
      // `apply(op, arg1)`), matching Perl's undef expr.
      all_args.push(expr.unwrap_or_default());
      all_args.push(var);
      if let Some(deg) = degree {
        all_args.push(deg);
      }

      let mut kv = vec![("reversion", reversion)];
      if !has_expr { kv.push(("role", Tokenize!("DIFFOP"))); }
      let result = i_dual(&kv, content, presentation, all_args)?;
      unread(result);
    }
  });

  DefMacro!("\\derivative", "\\lx@physics@deriv{\\derivative}{derivative}{\\mathrm{d}}", protected => true);
  DefMacro!("\\partialderivative", "\\lx@physics@deriv{\\partialderivative}{partial-derivative}{\\partial}", protected => true);
  DefMacro!("\\functionalderivative", "\\lx@physics@deriv{\\functionalderivative}{functional-derivative}{\\delta}", protected => true);
  Let!("\\dv", "\\derivative");
  Let!("\\pdv", "\\partialderivative");
  Let!("\\pderivative", "\\partialderivative");
  Let!("\\fdv", "\\functionalderivative");
  // physics.sty:495
  Let!("\\fderivative", "\\functionalderivative");

  //======================================================================
  // Intentional — WISDOM #44, see physics umbrella L178.
  // Dirac bra-ket notation

  // Perl: \ket{} — |arg⟩ with meaning=ket
  DefPrimitive!("\\ket", {
    let (no_stretch, size_tok) = phys_read_size()?;
    let arg = read_arg(ExpansionLevel::Off)?;
    let a1 = Tokens::new(vec![i_arg("1")]);

    let mut rev = vec![T_CS!("\\ket")];
    rev.extend(phys_rev_size(no_stretch, &size_tok));
    rev.extend(phys_rev_arg(a1.clone(), &None, &None).unlist());
    let reversion = Tokens::new(rev);

    let content = i_apply(&[], i_symbol(&[("meaning", Tokenize!("ket"))], None), vec![a1]);
    let mut pres = Vec::new();
    pres.extend(phys_open(no_stretch, &size_tok, Tokenize!("\\vert")).unlist());
    pres.push(i_arg("1"));
    pres.extend(phys_close(no_stretch, &size_tok, Tokenize!("\\rangle")).unlist());
    let presentation = Tokens::new(pres);

    let result = i_dual(&[("reversion", reversion)], content, presentation, vec![arg])?;
    unread(result);
  // Intentional — WISDOM #44, see physics umbrella L178.
  });

  // Perl: \bra{} — ⟨arg| with meaning=bra, auto-joins to \braket
  DefPrimitive!("\\bra", {
    let no_stretch = phys_read_star()?;
    let arg = read_arg(ExpansionLevel::Off)?;
    let a1 = Tokens::new(vec![i_arg("1")]);

    // Check if followed by \ket → join to braket
    if phys_after_spaces(|| read_match(&[&Tokenize!("\\ket")]))?.is_some() {
      let no_stretch2 = phys_read_star()?;
      let arg2 = read_arg(ExpansionLevel::Off)?;
      let a2 = Tokens::new(vec![i_arg("2")]);
      let final_stretch = !no_stretch && !no_stretch2;

      let mut rev = vec![T_CS!("\\bra")];
      if no_stretch { rev.push(T_OTHER!("*")); }
      rev.extend(phys_rev_arg(a1.clone(), &None, &None).unlist());
      rev.push(T_CS!("\\ket"));
      if no_stretch2 { rev.push(T_OTHER!("*")); }
      rev.extend(phys_rev_arg(a2.clone(), &None, &None).unlist());
      let reversion = Tokens::new(rev);

      let content = i_apply(&[],
        i_symbol(&[("meaning", Tokenize!("inner-product"))], None),
        vec![a1, a2]);
      let mut pres = Vec::new();
      pres.extend(phys_open(!final_stretch, &None, Tokenize!("\\langle")).unlist());
      pres.push(i_arg("1"));
      pres.extend(phys_mid(!final_stretch, &None, Tokenize!("\\vert")).unlist());
      pres.push(i_arg("2"));
      pres.extend(phys_close(!final_stretch, &None, Tokenize!("\\rangle")).unlist());
      let presentation = Tokens::new(pres);

      let result = i_dual(&[("reversion", reversion)], content, presentation, vec![arg, arg2])?;
      unread(result);
    } else {
      // Plain bra
      let mut rev = vec![T_CS!("\\bra")];
      if no_stretch { rev.push(T_OTHER!("*")); }
      rev.extend(phys_rev_arg(a1.clone(), &None, &None).unlist());
      let reversion = Tokens::new(rev);

      let content = i_apply(&[],
        i_symbol(&[("meaning", Tokenize!("bra"))], None), vec![a1]);
      // Stretchy by default (Perl parity); `no_stretch` passed directly — see the
      // `\matrixelement` note. A prior `!no_stretch` made plain `\bra` default
      // non-stretchy, diverging from Perl.
      let mut pres = Vec::new();
      pres.extend(phys_open(no_stretch, &None, Tokenize!("\\langle")).unlist());
      pres.push(i_arg("1"));
      pres.extend(phys_close(no_stretch, &None, Tokenize!("\\vert")).unlist());
      let presentation = Tokens::new(pres);

      let result = i_dual(&[("reversion", reversion)], content, presentation, vec![arg])?;
      unread(result);
    }
  // Intentional — WISDOM #44, see physics umbrella L178.
  });

  // Perl: \innerproduct — ⟨arg1|arg2⟩
  DefPrimitive!("\\lx@physics@qm@product{}{}{}{}{}", sub[(cs, semantic, open, middle, close)] {
    let cs_tks = cs;
    let semantic_tex = semantic.untex_string();
    let open_tks = open;
    let middle_tks = middle;
    let close_tks = close;
    let no_stretch = phys_read_star()?;
    let arg0 = read_arg(ExpansionLevel::Off)?;
    let argx = phys_read_arg_tex()?;
    let arg1 = argx.unwrap_or_else(|| arg0.clone());
    let a1 = Tokens::new(vec![i_arg("1")]);
    let a2 = Tokens::new(vec![i_arg("2")]);

    let mut rev = Vec::new();
    rev.extend(cs_tks.unlist());
    if no_stretch { rev.push(T_OTHER!("*")); }
    rev.extend(phys_rev_arg(a1.clone(), &None, &None).unlist());
    rev.extend(phys_rev_arg(a2.clone(), &None, &None).unlist());
    let reversion = Tokens::new(rev);

    let content = i_apply(&[],
      i_symbol(&[("meaning", Tokenize!(semantic_tex))], None),
      vec![a1, a2]);
    // Stretchy by default (Perl parity); `no_stretch` passed directly — see the
    // `\matrixelement` note. A prior `!no_stretch` made `\innerproduct`/`\outerproduct`
    // default non-stretchy, diverging from Perl.
    let mut pres = Vec::new();
    pres.extend(phys_open(no_stretch, &None, open_tks).unlist());
    pres.push(i_arg("1"));
    pres.extend(phys_mid(no_stretch, &None, middle_tks).unlist());
    pres.push(i_arg("2"));
    pres.extend(phys_close(no_stretch, &None, close_tks).unlist());
    let presentation = Tokens::new(pres);

    let result = i_dual(&[("reversion", reversion)], content, presentation, vec![arg0, arg1])?;
    unread(result);
  });

  DefMacro!("\\innerproduct",
    "\\lx@physics@qm@product{\\innerproduct}{inner-product}{\\langle}{\\vert}{\\rangle}", protected => true);
  DefMacro!("\\outerproduct",
  // Intentional — WISDOM #44, see physics umbrella L178.
    "\\lx@physics@qm@product{\\outerproduct}{outer-product}{\\vert}{\\rangle\\langle}{\\vert}", protected => true);

  // Perl: \expectationvalue — ⟨arg⟩ or ⟨arg2|arg1|arg2⟩
  DefPrimitive!("\\expectationvalue", {
    let cfunc = i_symbol(&[("meaning", Tokenize!("expectation-value"))], None);
    // ** means stretchy (default), * means no stretch, plain means stretchy
    let size = if phys_read_star()? {
      phys_read_star()?
    } else { true };
    let no_stretch = !size;
    let open_tks = phys_open(no_stretch, &None, Tokenize!("\\langle"));
    let middle_tks = phys_mid(no_stretch, &None, Tokenize!("\\vert"));
    let close_tks = phys_close(no_stretch, &None, Tokenize!("\\rangle"));
    let arg0 = read_arg(ExpansionLevel::Off)?;
    let arg1 = phys_read_arg_tex()?;
    let a1 = Tokens::new(vec![i_arg("1")]);

    if let Some(arg1_tks) = arg1 {
      // With second arg: ⟨arg1|arg0|arg1⟩
      let a2 = Tokens::new(vec![i_arg("2")]);
      let a3 = Tokens::new(vec![i_arg("3")]);
      let mut rev = vec![T_CS!("\\expectationvalue")];
      if no_stretch { rev.push(T_OTHER!("*")); }
      rev.extend(phys_rev_arg(a1.clone(), &None, &None).unlist());
      rev.extend(phys_rev_arg(a2.clone(), &None, &None).unlist());
      let reversion = Tokens::new(rev);
      let content = i_apply(&[], cfunc, vec![a1, a2, a3]);
      let mut pres = Vec::new();
      pres.extend(open_tks.unlist());
      pres.push(i_arg("2"));
      pres.extend_from_slice(middle_tks.unlist_ref());
      pres.push(i_arg("1"));
      pres.extend(middle_tks.unlist());
      pres.push(i_arg("3"));
      pres.extend(close_tks.unlist());
      let presentation = Tokens::new(pres);
      let result = i_dual(&[("reversion", reversion)], content, presentation,
        vec![arg0, arg1_tks.clone(), arg1_tks])?;
      unread(result);
    } else {
      // Simple: ⟨arg0⟩
      let mut rev = vec![T_CS!("\\expectationvalue")];
      if no_stretch { rev.push(T_OTHER!("*")); }
      rev.extend(phys_rev_arg(a1.clone(), &None, &None).unlist());
      let reversion = Tokens::new(rev);
      let content = i_apply(&[], cfunc, vec![a1]);
      let mut pres = Vec::new();
      pres.extend(open_tks.unlist());
      pres.push(i_arg("1"));
      pres.extend(close_tks.unlist());
      let presentation = Tokens::new(pres);
      let result = i_dual(&[("reversion", reversion)], content, presentation, vec![arg0])?;
      unread(result);
    }
  // Intentional — WISDOM #44, see physics umbrella L178.
  });

  // Perl: \matrixelement — ⟨arg1|arg2|arg3⟩
  DefPrimitive!("\\matrixelement", {
    let cfunc = i_symbol(&[("meaning", Tokenize!("expectation-value"))], None);
    let no_stretch = if phys_read_star()? {
      !phys_read_star()?
    } else { false };
    // Default (no `*`) is stretchy (`\left…\middle…\right`), matching Perl's
    // physics.sty.ltxml (all bra-ket delimiters default stretchy="true"). The
    // `no_stretch` variable already means "no stretch" (true only when `*` given),
    // so pass it DIRECTLY — an earlier `!no_stretch` double-negated it, making the
    // default non-stretchy. Beyond the rendering divergence, the bare-VERTBAR
    // (non-stretchy) `⟨#1|#2|#3⟩` form hits the open VERTBAR-modulus grammar
    // ambiguity: a compound `#2` between two bare `|` parses as bare modulus,
    // dissolving the `\lx@xmarg` that carries the XMDual's shared id → dangling
    // `\lx@xmref` → Post `expected:id Cannot find a node`. The stretchy
    // `\middle\vert` form parses correctly. Witnesses 2205.06843, 2211.16395,
    // 2306.04445 (physics `\matrixelement`/`\mel`). See SYNC_STATUS.md.
    let open_tks = phys_open(no_stretch, &None, Tokenize!("\\langle"));
    let middle_tks = phys_mid(no_stretch, &None, Tokenize!("\\vert"));
    let close_tks = phys_close(no_stretch, &None, Tokenize!("\\rangle"));
    let arg0 = read_arg(ExpansionLevel::Off)?;
    let arg1 = read_arg(ExpansionLevel::Off)?;
    let arg2 = read_arg(ExpansionLevel::Off)?;
    let a1 = Tokens::new(vec![i_arg("1")]);
    let a2 = Tokens::new(vec![i_arg("2")]);
    let a3 = Tokens::new(vec![i_arg("3")]);

    let mut rev = vec![T_CS!("\\matrixelement")];
    if no_stretch { rev.push(T_OTHER!("*")); }
    rev.extend(phys_rev_arg(a1.clone(), &None, &None).unlist());
    rev.extend(phys_rev_arg(a2.clone(), &None, &None).unlist());
    rev.extend(phys_rev_arg(a3.clone(), &None, &None).unlist());
    let reversion = Tokens::new(rev);

    let content = i_apply(&[], cfunc, vec![a2, a1, a3]);
    let mut pres = Vec::new();
    pres.extend(open_tks.unlist());
    pres.push(i_arg("1"));
    pres.extend_from_slice(middle_tks.unlist_ref());
    pres.push(i_arg("2"));
    pres.extend(middle_tks.unlist());
    pres.push(i_arg("3"));
    pres.extend(close_tks.unlist());
    let presentation = Tokens::new(pres);

    let result = i_dual(&[("reversion", reversion)], content, presentation, vec![arg0, arg1, arg2])?;
    unread(result);
  });

  Let!("\\braket", "\\innerproduct");
  Let!("\\ip", "\\innerproduct");
  Let!("\\dyad", "\\outerproduct");
  Let!("\\ketbra", "\\outerproduct");
  Let!("\\op", "\\outerproduct");
  Let!("\\expval", "\\expectationvalue");
  Let!("\\ev", "\\expectationvalue");
  // physics.sty:590 the vacuum expectation value
  DefMacro!("\\vev{}", "\\expectationvalue{#1}{0}", protected => true);
  Let!("\\matrixel", "\\matrixelement");
  Let!("\\mel", "\\matrixelement");

  //======================================================================
  // Intentional — WISDOM #44, see physics umbrella L178.
  // Matrix macros

  // Perl: \identitymatrix{n} — generates n×n identity matrix content
  DefPrimitive!("\\identitymatrix{}", sub[(n)] {
    let n_val: usize = n.to_string().parse().unwrap_or(2);
    let mut tks = Vec::new();
    for i in 0..n_val {
      if i > 0 { tks.push(T_CS!("\\\\")); }
      for j in 0..n_val {
        if j > 0 { tks.push(T_ALIGN!()); }
        tks.push(T_OTHER!(if i == j { "1" } else { "0" }));
      }
    }
    unread(Tokens::new(tks));
  // Intentional — WISDOM #44, see physics umbrella L178.
  });

  // physics.sty:636 `\DeclareDocumentCommand\xmatrix{ s m m m }` (Perl physics.sty.ltxml:600-615):
  // the item repeated n×m as alignment material; starred, each copy subscripted by its one-based
  // index, the row when there is more than one row and the column when there is more than one
  // column (physics.sty:647 `\ifnum #3 > 1 …\fi \ifnum #4 > 1 …\fi`), joined as Perl does by an
  // invisible comma; a 1×1 matrix has no subscript (Perl's `x_1` is not in the PDF, KPE #314). A
  // size is read as an integer; anything else reads as 0 (Perl's numeric context would take a
  // leading number, `2x` as 2).
  DefMacro!("\\xmatrix OptionalMatch:* {}{}{}", sub[(star, item, n, m)] {
    let size = |tokens: &Tokens| tokens.to_string().trim().parse::<usize>().unwrap_or(0);
    let (n, m) = (size(&n), size(&m));
    let mut tokens = Vec::new();
    for i in 0..n {
      if i > 0 {
        tokens.push(T_CS!("\\\\"));
      }
      for j in 0..m {
        if j > 0 {
          tokens.push(T_ALIGN!());
        }
        tokens.extend_from_slice(item.unlist_ref());
        if star.is_some() {
          let mut index = Vec::new();
          if n > 1 {
            index.push(T_OTHER!(&(i + 1).to_string()));
          }
          if m > 1 {
            if n > 1 {
              index.push(T_CS!("\\lx@InvisibleComma"));
            }
            index.push(T_OTHER!(&(j + 1).to_string()));
          }
          if !index.is_empty() {
            let subscript = Invocation!(T_CS!("\\lx@post@subscript"), vec![Some(Tokens::new(index))]);
            tokens.extend_from_slice(subscript.unlist_ref());
          }
        }
      }
    }
    Ok(Tokens::new(tokens))
  }, protected => true);

  // physics.sty:662 `\zeromatrix{ m g }`: the column count is an optional braced argument that
  // defaults to the row count (`\zmat{3}` is 3×3); Perl's `{}{}` (physics.sty.ltxml:619, KPE #314)
  // took the next token, `\end` in `\begin{pmatrix}\zmat{3}\end{pmatrix}`.
  DefMacro!("\\zeromatrix{}",
    "\\@ifnextchar\\bgroup{\\xmatrix{0}{#1}}{\\xmatrix{0}{#1}{#1}}", protected => true);

  // Perl physics.sty.ltxml L622: `alias => 'i'` — reversion emits `i` rather
  // than the internal `\lx@physics@iunit` CS name. Without it, MathML `name=`
  // Intentional — WISDOM #44, see physics umbrella L178.
  // and `tex=` attributes leak the private helper name to downstream consumers.
  DefMath!("\\lx@physics@iunit", None, "\\mathit{i}",
    meaning => "imaginary-unit", alias => "i");
  // Perl physics.sty.ltxml L623-634: `\paulimatrix{n}` constructs the
  // matrix-cell tokens DIRECTLY (T_OTHER, T_ALIGN, T_CS) rather than
  // round-tripping through Tokenize/TokenizeInternal — the Tokenize
  // approach mistokenizes `\lx@physics@iunit` (catcode @ = 12 splits
  // it into `\lx` + `@physics@iunit` text) and TokenizeInternal leaks
  // raw `0&-i\\i&0` past the surrounding `\smallmatrixquantity(...)`
  // tex-attr scaffold. Match Perl exactly.
  DefPrimitive!("\\paulimatrix{}", sub[(n)] {
    let n_val: usize = n.to_string().parse().unwrap_or(0);
    let tks = match n_val {
      0 => Tokens!(T_OTHER!("1"), T_ALIGN!(), T_OTHER!("0"), T_CS!("\\\\"),
                   T_OTHER!("0"), T_ALIGN!(), T_OTHER!("1")),
      1 => Tokens!(T_OTHER!("0"), T_ALIGN!(), T_OTHER!("1"), T_CS!("\\\\"),
                   T_OTHER!("1"), T_ALIGN!(), T_OTHER!("0")),
      2 => Tokens!(T_OTHER!("0"), T_ALIGN!(), T_OTHER!("-"),
                   T_CS!("\\lx@physics@iunit"), T_CS!("\\\\"),
                   T_CS!("\\lx@physics@iunit"), T_ALIGN!(), T_OTHER!("0")),
      3 => Tokens!(T_OTHER!("1"), T_ALIGN!(), T_OTHER!("0"), T_CS!("\\\\"),
                   T_OTHER!("0"), T_ALIGN!(), T_OTHER!("-"), T_OTHER!("1")),
      _ => Tokens::default(),
    };
    unread(tks);
  // Intentional — WISDOM #44, see physics umbrella L178.
  });

  // Perl: \diagonalmatrix[zero]{diag,diag,...} (physics.sty.ltxml L636-654).
  // Split the diagonal entries on `,` at the TOKEN level (Perl
  // `SplitTokens($diag, T_OTHER(','))`), NOT by `to_string()`+re-tokenize:
  // the string round-trip drops the inter-token space that separates a
  // control word from a following letter, so e.g. `\vb h` collapses into
  // the undefined CS `\vbh`. Witness 2004.07845 (`\dmat{\vb h \vdot
  // \vb*{\sigma}, ...}` → `\vbh`/`\tildeN`/`\tilded` undefined; Perl
  // converts it cleanly).
  DefPrimitive!("\\diagonalmatrix[]{}", sub[(z, diag)] {
    let z_tok = match z { Some(t) if !t.is_empty() => t.unlist(), _ => vec![T_SPACE!()] };
    let items = split_tokens(diag, vec![T_OTHER!(",").into()]);
    let n = items.len();
    let mut tks = Vec::new();
    for (i, item) in items.iter().enumerate() {
      if i > 0 { tks.push(T_CS!("\\\\")); }
      for j in 0..n {
        if j > 0 { tks.push(T_ALIGN!()); }
        if i == j {
          tks.extend(item.clone().unlist());
        } else {
          tks.extend(z_tok.clone());
        }
      }
    }
    unread(Tokens::new(tks));
  // Intentional — WISDOM #44, see physics umbrella L178.
  });

  // Perl: \antidiagonalmatrix[zero]{diag,diag,...} (physics.sty.ltxml
  // L655-672). Same token-level split as \diagonalmatrix.
  DefPrimitive!("\\antidiagonalmatrix[]{}", sub[(z, diag)] {
    let z_tok = match z { Some(t) if !t.is_empty() => t.unlist(), _ => vec![T_SPACE!()] };
    let items = split_tokens(diag, vec![T_OTHER!(",").into()]);
    let n = items.len();
    let mut tks = Vec::new();
    for i in 0..n {
      if i > 0 { tks.push(T_CS!("\\\\")); }
      for j in 0..n {
        if j > 0 { tks.push(T_ALIGN!()); }
        if j == n - i - 1 {
          tks.extend(items[n - i - 1].clone().unlist());
        } else {
          tks.extend(z_tok.clone());
        }
      }
    }
    unread(Tokens::new(tks));
  });
  // Intentional — WISDOM #44, see physics umbrella L178.

  // Perl: \lx@physics@mat — wraps matrix content in an env, with delimiters
  // Reads optional * then required arg (TeX {} or delimiter-fenced)
  //
  // This MUST be a DefMacro (expandable), NOT a DefPrimitive — matching Perl
  // `DefMacro('\lx@physics@mat{}{}{}{}{}', sub {…})` (physics.sty.ltxml L677). The
  // matrix body is read here via `phys_read_arg` (a delimited `(…)`/`[…]` read, not
  // a brace group). As a digestion-time PRIMITIVE, an alignment's column scan would
  // see the matrix's own `&`/`\\` BEFORE this code consumes them — so `\mqty(a&b\\c&d)`
  // inside an `eqnarray` leaked its `&`/`\\` into the eqnarray, splitting the row and
  // orphaning the `\left(`/`\right)` fences → `\lx@begin@alignment … mode-switch to
  // restricted_horizontal due to \lx@begin@inmath@text` + "Unbalanced \right" cascade
  // (witness 2007.06211: revtex4-1 + physics, 11 errors, Perl 0). As an EXPANSION-time
  // macro it grabs `(…)` first (like Perl), so the alignment never sees the inner
  // `&`/`\\`. Return the dual instead of `gullet::unread`.
  DefMacro!("\\lx@physics@mat{}{}{}{}{}", sub[(cs, semantic, env, defopen, defclose)] {
    let cs_tks = cs;
    let semantic_tex = semantic.untex_string();
    let semantic_opt = if semantic_tex.is_empty() { None } else { Some(semantic_tex) };
    let env_str = env.to_string();
    let defopen_tks = defopen;
    let defclose_tks = defclose;
    let alt = phys_read_star()?;

    let cfunc = semantic_opt.map(|s| i_symbol(&[("meaning", Tokenize!(s))], None));

    // Read the body: either {} or delimiter-fenced
    let (body, open, close) = phys_read_arg(true, true, physics_delimiters)?;
    // physics.sty:74-101, 109-132: `\matrixquantity`/`\smallmatrixquantity` with no argument at
    // all print `()` (the innermost `\IfNoValueTF{#5}{()}`); only they have no default fences
    // (KPE #352).
    let Some(body) = body.or_else(|| (!defopen_tks.is_empty()).then(Tokens::default)) else {
      return Ok(Tokenize!("()"));
    };

    // The body in its matrix environment, `\begin{matrix}…\end{matrix}` as physics.sty:70-102 writes it (`\mdet{…}` is
    // `\vmqty{…}`): amsmath's `\matrix` called outside `{matrix}` is its Plain-TeX old form (amsmath.sty:1068-1082
    // `\matrix@check`, amsmath_sty.rs `\lx@ams@matrix@check`).
    let mut matrix_tks = TokenizeInternal!(TeXString::assembled(format!("\\begin{{{env_str}}}"))).unlist();
    matrix_tks.extend(body.unlist_ref().iter().copied());
    matrix_tks.extend(TokenizeInternal!(TeXString::assembled(format!("\\end{{{env_str}}}"))).unlist());
    let matrix = Tokens::new(matrix_tks);

    let a1 = Tokens::new(vec![i_arg("1")]);
    // The reversion is the source body: Perl's `I_arg(1)` reverted through the digested matrix,
    // whose reversion is its body, where the raw `#1` here would carry the
    // `\lx@physics@matrix` wrapper into `tex=`.
    // (`body` is read from the gullet, so it holds no ARG tokens for `i_dual`'s
    // `substitute_parameters` to replace.) Perl physics.sty.ltxml:686 keeps the star.
    let mut rev = Vec::new();
    rev.extend(cs_tks.unlist());
    if alt {
      rev.push(T_OTHER!("*"));
    }
    rev.extend(phys_rev_arg(body, &open, &close).unlist());
    let reversion = Tokens::new(rev);

    let content = if let Some(cf) = cfunc {
      i_apply(&[], cf, vec![a1])
    } else {
      a1
    };

    // Presentation: open + matrix + close (using default fences if no explicit ones)
    let open_fence = open.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or(defopen_tks);
    let close_fence = close.map(|t| Tokenize!(phys_delim_tex(t))).unwrap_or(defclose_tks);
    let mut pres = Vec::new();
    if !open_fence.is_empty() {
      pres.extend(phys_open(false, &None, open_fence).unlist());
    }
    pres.push(i_arg("1"));
    if !close_fence.is_empty() {
      pres.extend(phys_close(false, &None, close_fence).unlist());
    }
    let presentation = Tokens::new(pres);

    let result = i_dual(&[("reversion", reversion)], content, presentation, vec![matrix])?;
    Ok(result)
  });

  // Perl: \lx@physics@matrix / \lx@physics@smallmatrix environments
  DefMacro!("\\lx@physics@matrix", "\\lx@ams@matrix{datameaning=matrix}");
  DefMacro!("\\endlx@physics@matrix", "\\lx@end@ams@matrix");
  DefMacro!("\\lx@physics@smallmatrix", "\\lx@ams@matrix{datameaning=matrix,style=\\lx@math@scriptsize,class=ltx_scriptstyle_array}");
  DefMacro!("\\endlx@physics@smallmatrix", "\\lx@end@ams@matrix");

  DefMacro!("\\matrixquantity", "\\lx@physics@mat{\\matrixquantity}{}{lx@physics@matrix}{}{}", protected => true);
  // physics.sty:70-73, 105-108: `\pmqty{m}` and its kin put their argument in the matrix;
  // physics.sty.ltxml:701-710 read it as `{}` and dropped it, so `\lx@physics@mat` read the
  // next group or none (`\pmqty{a & b}` was an empty matrix). The body is handed on as a group.
  DefMacro!("\\pmqty{}", "\\lx@physics@mat{\\pmqty}{}{lx@physics@matrix}{(}{)}{#1}", protected => true);
  DefMacro!("\\Pmqty{}", "\\lx@physics@mat{\\Pmqty}{}{lx@physics@matrix}{(}{)}{#1}", protected => true);
  DefMacro!("\\bmqty{}", "\\lx@physics@mat{\\bmqty}{}{lx@physics@matrix}{[}{]}{#1}", protected => true);
  DefMacro!("\\vmqty{}", "\\lx@physics@mat{\\vmqty}{}{lx@physics@matrix}{\\vert}{\\vert}{#1}", protected => true);
  DefMacro!("\\smallmatrixquantity", "\\lx@physics@mat{\\smallmatrixquantity}{}{lx@physics@smallmatrix}{}{}", protected => true);
  DefMacro!("\\spmqty{}", "\\lx@physics@mat{\\spmqty}{}{lx@physics@smallmatrix}{(}{)}{#1}", protected => true);
  DefMacro!("\\sPmqty{}", "\\lx@physics@mat{\\sPmqty}{}{lx@physics@smallmatrix}{(}{)}{#1}", protected => true);
  DefMacro!("\\sbmqty{}", "\\lx@physics@mat{\\sbmqty}{}{lx@physics@smallmatrix}{[}{]}{#1}", protected => true);
  DefMacro!("\\svmqty{}", "\\lx@physics@mat{\\svmqty}{}{lx@physics@smallmatrix}{\\vert}{\\vert}{#1}");
  DefMacro!("\\matrixdeterminant", "\\lx@physics@mat{\\matrixdeterminant}{determinant}{matrix}{\\vert}{\\vert}", protected => true);
  DefMacro!("\\smallmatrixdeterminant", "\\lx@physics@mat{\\smallmatrixdeterminant}{determinant}{smallmatrix}{\\vert}{\\vert}", protected => true);

  Let!("\\imat", "\\identitymatrix");
  Let!("\\xmat", "\\xmatrix");
  Let!("\\zmat", "\\zeromatrix");
  Let!("\\pmat", "\\paulimatrix");
  // physics.sty:665-667 the bare entries, for the author's own matrix
  DefMacro!("\\paulixmatrix", "0&1\\\\1&0", protected => true);
  DefMacro!("\\pauliymatrix", "0&-i\\\\i&0", protected => true);
  DefMacro!("\\paulizmatrix", "1&0\\\\0&-1", protected => true);
  Let!("\\dmat", "\\diagonalmatrix");
  Let!("\\admat", "\\antidiagonalmatrix");
  Let!("\\mqty", "\\matrixquantity");
  Let!("\\smqty", "\\smallmatrixquantity");
  Let!("\\mdet", "\\matrixdeterminant");
  Let!("\\smdet", "\\smallmatrixdeterminant");
  // physics.sty:23/25 — `bolddel` is a default option, so `\vnabla` exists
  // (physics manual; Perl's binding lacks it).
  DefMacro!("\\vnabla", "\\boldsymbol\\nabla", protected => true);
});
