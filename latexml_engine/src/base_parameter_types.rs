//! Base Parameter Types
//!
//! Core TeX Implementation for LaTeXML

use crate::{hyper_url::normalise_hyper_url, prelude::*};

/// The group a style parameter (`DisplayStyle` … `InFractionStyle`) opens to digest its argument carries a group code
/// (K9, `lx@group@code` = the command whose argument it is): its closer is the parameter's own, never a `}` from the
/// argument — an author's `}` an inserted one already replaced meets it as a group `}` cannot close and is deleted
/// (stomach.rs `delete_extra_brace`; `\frac{\left( {a \right)}}{b}`, where LaTeX's `\frac` has `\begingroup`).
/// OXIDIZED_DESIGN #530.
fn mark_argument_group() {
  if let Some(cs) = get_current_token() {
    assign_frame_value("lx@group@code", Stored::Token(cs));
  }
}

/// Opens the group a math-style argument is digested in. TeX sets each such argument in a math group, `{`…`}`
/// (latex.ltx:15742 `{{\begingroup#1\endgroup\over#2}}`, amsmath.sty:233, :312 `\@genfrac`), and counts its brace
/// (tex.web §357), so an `&` or `\cr` the argument reads while digested ends no alignment cell around it
/// (KNOWN_PERL_ERRORS #1419; 2008.11631's `\frac{\partial\ifx&#1&…}` in `align`).
fn begin_style_argument() {
  bgroup();
  mark_argument_group();
  increment_align_group_count();
}

/// Closes the group [`begin_style_argument`] opened.
fn end_style_argument() -> Result<()> {
  decrement_align_group_count();
  egroup()
}

/// Shared reader body of the `Optional` / `OptionalAngled` parameter types:
/// fold a (possibly absent) delimited `value` into the default / `inner`-reparse
/// contract. The delimiters themselves are the caller's business — see
/// `gullet::read_optional` / `read_optional_angled`.
fn optional_arg_value(
  value: Option<Tokens>,
  inner: Option<&Parameters>,
  default: &[Tokens],
) -> Result<ArgWrap> {
  if value.is_none() && !default.is_empty() {
    // TODO: Is the default really multiple Vec<Tokens> ? Or just a single Tokens?
    //       the default[0] is suspicious, compared to the original perl "$default"
    Ok(ArgWrap::Tokens(default[0].clone()))
  } else if let Some(inner_ps) = inner {
    let mut reparsed = inner_ps.reparse_argument(value.into())?;
    Ok(if reparsed.is_empty() {
      ArgWrap::None
    } else {
      reparsed.remove(0)
    })
  } else {
    Ok(value.into())
  }
}

/// Shared reversion of the `Optional` / `OptionalAngled` parameter types:
/// re-wrap a read argument in the `open`/`close` delimiters it came in.
fn optional_arg_reversion(
  arg: Vec<Token>,
  inner: Option<&Parameters>,
  open: Token,
  close: Token,
) -> Result<Tokens> {
  // TODO: Same question for the type of "arg": should this be a single
  //  `Tokens` rather than a `Vec<Token>`?
  if arg.is_empty() {
    return Ok(Tokens!());
  }
  let mut read_tokens: Vec<Token> = vec![open];
  read_tokens.extend(match inner {
    None => arg.into_iter().map(Token::revert).collect(),
    Some(inner_ps) => inner_ps.revert_arguments(vec![Some(Tokens::new(arg))])?,
  });
  read_tokens.push(close);
  Ok(Tokens::new(read_tokens))
}

/// Reads raw tokens into `read` up to `delimiter` at brace depth 0, which stays unread: a TeX delimited parameter's
/// scan (tex.web §392), unexpanded and balanced. False where TeX's scan fails, all read kept in `read`: a `\par` (the
/// readers are plain `\def`s, not `\long`), an extra `}` (§395), a marker, the input's end, or a column end at
/// alignment brace count 0, whose template TeX would insert (§342, §789; [`read_token`] would run it). Also false, where
/// TeX reads on, unless the `environments` commands crossed at depth 0 pair up, each start with an end after it: an end
/// no start opened (an `\end`, the current environment's `\endX`) stops the scan, and a start left open at the
/// delimiter fails it (OXIDIZED_DESIGN_DIVERGENCES #1285). (A `\\` is crossed, as in TeX: its `\cr` comes only by
/// expansion.)
fn scan_to_delimiter(
  read: &mut Vec<Token>,
  delimiter: Token,
  environments: &[(Token, Token)],
) -> Result<bool> {
  let mut depth = 0usize;
  let mut open = vec![0usize; environments.len()];
  loop {
    if has_reading_alignment()
      && align_group_count() == 0
      && peek_token()?.is_some_and(|next| is_column_end(&next).is_some())
    {
      return Ok(false);
    }
    let Some(token) = read_token()? else {
      return Ok(false);
    };
    if depth == 0 && token == delimiter {
      unread_one(token);
      // (nor is a start discarded without its end)
      return Ok(open.iter().all(|&n| n == 0));
    }
    read.push(token);
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END if depth > 0 => depth -= 1,
      Catcode::END | Catcode::MARKER => return Ok(false),
      _ if token.noexpand_shadowed().unwrap_or(token) == T_CS!("\\par") => return Ok(false),
      Catcode::CS if depth == 0 => {
        for ((start, end), open) in environments.iter().zip(open.iter_mut()) {
          if token == *start {
            *open += 1;
          } else if token == *end {
            if *open == 0 {
              return Ok(false);
            }
            *open -= 1;
          }
        }
      },
      _ => {},
    }
  }
}

/// The environment commands a skipped scan pairs, each start with its end, by name as tex.web §392 tests `\par`:
/// `\begin`/`\end`, and the current environment's own `\X`/`\endX`, `X` being `\@currenvir` (latex.ltx:15350, set by
/// `\begin`) or a bare `\X`'s frame record, which sets no `\@currenvir`.
fn environment_commands() -> Result<Vec<(Token, Token)>> {
  let mut commands = vec![(T_CS!("\\begin"), T_CS!("\\end"))];
  let currenvir = T_CS!("\\@currenvir");
  if lookup_meaning(&currenvir).is_some() {
    let name = Expand!(Tokens!(currenvir)).to_string();
    if !name.is_empty() {
      commands.push((T_CS!(s!("\\{name}")), T_CS!(s!("\\end{name}"))));
    }
  }
  if let (Some(start), Some(end)) = (
    lookup_token("lx@env@bare@shown"),
    lookup_token("lx@env@bare@end@shown"),
  ) {
    commands.push((start, end));
  }
  Ok(commands)
}

/// Whether a coordinate's tokens can start the number latex.ltx's `\@defaultunits` reads: each coordinate is
/// `\dimexpr#2\unitlength\relax` (latex.ltx:16766-16767), so eTeX's expression grammar applies — signs, a digit,
/// `.`/`,`, a `'`/`"`/`` ` `` constant, or a control sequence that may expand to one; a braced coordinate is
/// [`read_pair`]'s. Anything else is TeX's "Missing number". (An empty item, valid there as `\dimexpr\unitlength`, is
/// not taken: row PAIREMPTY.)
fn starts_a_number(tokens: &[Token]) -> bool {
  match tokens.iter().find(|t| t.get_catcode() != Catcode::SPACE) {
    None => false,
    Some(t) => match t.get_catcode() {
      Catcode::CS | Catcode::ACTIVE | Catcode::BEGIN => true,
      Catcode::OTHER => {
        t.with_str(|s| s.starts_with(|c: char| c.is_ascii_digit() || "+-.,'\"`".contains(c)))
      },
      _ => false,
    },
  }
}

/// The `SkipToPair` parameter type: what a TeX delimited parameter `#n(` reads and discards before a pair.
/// latex.ltx:17102 `\def\bezier#1)#2(#3)#4({\@bezier#1)(#3)(}` (pict2e.sty:794 `\pIIe@@cbezier`, four pairs) drops `#2`
/// and `#4`, so `\qbezier[20](0,0),(0,30),(0,60)` draws its curve (math0210428, math0502385, quant-ph0509019). Where
/// TeX's scan fails ([`scan_to_delimiter`]), or `\@bezier`'s own `(#2,#3)` would (no `,`/`)` before a `\par`, or an
/// item that is no number: "Missing number"), the tokens go back and the next `Pair` is missing, an Error: the text
/// TeX would swallow is kept (OXIDIZED_DESIGN_DIVERGENCES #1285).
fn skip_to_pair() -> Result<()> {
  let environments = environment_commands()?;
  let mut read = Vec::new();
  if scan_to_delimiter(&mut read, T_OTHER!("("), &environments)? {
    let skipped = read.len();
    // (an adjacent pair is read by `Pair` as ever)
    if skipped == 0 || whole_pair_follows(&mut read, &environments)? {
      unread(Tokens::new(read.split_off(skipped)));
      return Ok(());
    }
  }
  unread(Tokens::new(read));
  Ok(())
}

/// Whether `(x,y)` follows, as `\@bezier#1(#2,#3)` reads it (latex.ltx:17103), each item starting a number; its
/// tokens are appended to `read`.
fn whole_pair_follows(read: &mut Vec<Token>, environments: &[(Token, Token)]) -> Result<bool> {
  read.extend(read_token()?); // the `(`
  let x = read.len();
  if !scan_to_delimiter(read, T_OTHER!(","), environments)? || !starts_a_number(&read[x..]) {
    return Ok(false);
  }
  read.extend(read_token()?); // the `,`
  let y = read.len();
  Ok(scan_to_delimiter(read, T_OTHER!(")"), environments)? && starts_a_number(&read[y..]))
}

/// latex.ltx `\@defaultunitsset`: `argument` as a count of `\unitlength`s, be it a number or a length, a macro or a
/// register (the `DefaultUnits` parameter type, OD #317; pict2e's coordinate pairs).
pub(crate) fn default_units(argument: Tokens) -> Result<Float> {
  // A number as written: TeX's `<factor>` keeps 16 bits of it (0.15 → 0.14999),
  // a sub-`sp` difference that would only change the digits the picture
  // bindings revert.
  if let Some(units) = plain_decimal(argument.unlist_ref()) {
    return Ok(Float(units));
  }
  let mut expression = vec![T_CS!("\\dimexpr")];
  expression.extend(argument.unlist());
  expression.extend([T_CS!("\\unitlength"), T_CS!("\\relax"), T_CS!("\\relax")]);
  // In a mouth of its own; the rest is `\remove@to@nnil`'s.
  let (length, _rest) = read_braced(Tokens::new(expression), read_dimension)?;
  let unit = unitlength_sp()?;
  Ok(Float(if unit == 0 {
    0.0
  } else {
    length.value_of() as f64 / unit as f64
  }))
}

/// Perl `ReadPair` (latex_constructs.pool.ltxml:4846-4870), the `Pair` parameter type's reader: `ArgWrap::Pair` if a
/// `(` follows, `ArgWrap::None` otherwise (for `Optional`).
fn read_pair() -> Result<ArgWrap> {
  use latexml_core::{common::pair::Pair, token::Catcode};
  // A coordinate may be braced (`{36.5}`): authors brace one to keep a negative number or a `\multiput`/`\put` pair
  // together. Witness: hep-th/9610147 — `\multiput(-89,{36.5})(-6,-1){6}{…}`. The whole group is the coordinate, read
  // as latex.ltx:16766-16767 `\@defaultunitsset` does: a dimension stays one (picture.sty:135-145's `{35.0pt\@gobble}`).
  fn read_pair_float() -> Result<Float> {
    skip_spaces()?;
    if let Some(tok) = read_token()? {
      if tok.get_catcode() == Catcode::BEGIN {
        let group = read_balanced(ExpansionLevel::Off, false, false)?;
        if let Some(value) = plain_decimal(group.unlist_ref()) {
          return Ok(Float::new_f64(value));
        }
        // `\dimexpr#2\unitlength\relax\relax\@nnil`, the rest to `\@nnil` dropped (latex.ltx `\remove@to@nnil`)
        let mut tokens = vec![T_CS!("\\dimexpr")];
        tokens.extend(group.unlist());
        tokens.extend([
          T_CS!("\\unitlength"),
          T_CS!("\\relax"),
          T_CS!("\\relax"),
          T_CS!("\\@nnil"),
        ]);
        unread(Tokens::new(tokens));
        let length = read_dimension()?;
        read_until(&Tokens!(T_CS!("\\@nnil")))?;
        let unit = unitlength_sp()?;
        return Ok(Float::new_f64(if unit == 0 {
          0.0
        } else {
          length.value_of() as f64 / unit as f64
        }));
      }
      unread_one(tok);
    }
    read_float()
  }
  skip_spaces()?;
  // Kernel picture trampoline (latex.ltx L16768): `\long\def\picture#1
  // {\pictur@#1}` strips ONE brace group before the `(`-scan, so the
  // braced form `\begin{axopicture}{(90,140)(-10,0)}` (axodraw2-man,
  // 101 errs) works exactly like the plain form. Mirror it here: a BEGIN
  // group ahead of a Pair is unwrapped and its content re-scanned. Perl's
  // ReadPair lacks this (shared failure with the braced form).
  // A group that is no pair (`\diaghead{$V_i$}{a}{b}`, makecell's `OptionalPair` with no slope) is put back whole: its
  // braces are the next argument's (2111.10338).
  if if_next(T_BEGIN!())? {
    read_token()?; // consume {  (counted; the group read below balances)
    let group = read_balanced(ExpansionLevel::Off, false, false)?;
    let pair = group
      .unlist_ref()
      .iter()
      .find(|t| t.get_catcode() != Catcode::SPACE)
      .is_some_and(|t| *t == T_OTHER!("("));
    if pair {
      unread(group);
      skip_spaces()?;
    } else {
      let mut whole = vec![T_BEGIN!()];
      whole.extend(group.unlist());
      whole.push(T_END!());
      unread(Tokens::new(whole));
    }
  }
  if if_next(T_OTHER!("("))? {
    read_token()?; // consume (
    skip_spaces()?;
    let x = read_pair_float()?;
    // Perl latex_constructs.pool.ltxml:ReadPair L4865-4867 uses (no `eval`: a read's `Err` propagates)
    //   $gullet->skipSpaces; $gullet->readUntil(T_OTHER(',')); $gullet->skipSpaces;
    //   my $y = ...;
    //   $gullet->skipSpaces; $gullet->readUntil(T_OTHER(')')); $gullet->skipSpaces;
    // — `readUntil` is tolerant of extra junk between the float and the
    // separator. Witness: physics/9709007 line 1594
    //   \multiput(3.2,3,8)(.3,0){2}{\circle*{.1}}
    // The user typoed `3,8` for `3.8`; Perl reads x=3.2, swallows nothing
    // up to the comma, reads y=3, then `readUntil(')')` consumes the
    // extra `,8` silently. The earlier Rust port read one token after y
    // and only consumed it if literally `)` — bailing the second pair.
    skip_spaces()?;
    read_until(&Tokens!(T_OTHER!(",")))?;
    skip_spaces()?;
    let y = read_pair_float()?;
    skip_spaces()?;
    read_until(&Tokens!(T_OTHER!(")")))?;
    skip_spaces()?;
    Ok(ArgWrap::Pair(Pair::new(x, y)))
  } else {
    Ok(ArgWrap::None)
  }
}

/// `tokens` as a TeX decimal constant (tex.web §441, `<optional signs>` and
/// digits with a `.` or `,`), when they are nothing else but spaces around it.
fn plain_decimal(tokens: &[Token]) -> Option<f64> {
  let is_space = |t: &&Token| t.get_catcode() == Catcode::SPACE;
  let start = tokens.iter().position(|t| !is_space(&t))?;
  let end = tokens.len() - tokens.iter().rev().position(|t| !is_space(&t))?;
  let mut negative = false;
  let mut digits = String::new();
  for token in &tokens[start..end] {
    if token.get_catcode() != Catcode::OTHER {
      return None;
    }
    match token.with_str(|s| s.chars().next())? {
      '-' if digits.is_empty() => negative = !negative,
      '+' if digits.is_empty() => {},
      c @ '0'..='9' => digits.push(c),
      '.' | ',' if !digits.contains('.') => digits.push('.'),
      _ => return None,
    }
  }
  let value: f64 = digits.parse().ok()?;
  Some(if negative { -value } else { value })
}

/// The file a `TeXFileName` argument names, and whether it was braced. TeX Live's `scan_file_name` reads a braced
/// name's group as the name — `\input{name}`, `\openin\r{name}` — without the braces; the reader keeps them on the
/// argument because `\input` loads LaTeX.pool for a braced (LaTeX-style) name (TeX_FileIO.pool.ltxml:164-169).
/// A `"` quotes spaces and is not part of the name (tex.ch `more_name`). One reading for `\input`, `\openin`,
/// `\openout` and `\font`: an `\openin` of a braced name kept the braces and found no file (pgfmanual's
/// `\openin\examplesource\expandafter{\codeexamplesource}`, pgf-pie-manual).
pub fn tex_file_name(name: &[Token]) -> (String, bool) {
  let (inner, braced) = match name {
    [open, inner @ .., close]
      if open.get_catcode() == Catcode::BEGIN && close.get_catcode() == Catcode::END =>
    {
      (inner, true)
    },
    _ => (name, false),
  };
  (
    Tokens::new(inner.to_vec()).to_string().replace('"', ""),
    braced,
  )
}

// ======================================================================
// Define parsers for standard parameter types.
/// Run `body` under LaTeX's `\protected@edef` regime: `\protect` `\let` to
/// `\@unexpandable@protect` (latex.ltx:1384) for the duration, restored after.
/// A no-op outside LaTeX, where `\@unexpandable@protect` has no meaning.
pub fn with_unexpandable_protect<R>(body: impl FnOnce() -> Result<R>) -> Result<R> {
  let regime = T_CS!("\\@unexpandable@protect");
  if lookup_meaning(&regime).is_some() {
    with_let(&T_CS!("\\protect"), &regime, body)
  } else {
    body()
  }
}

/// The `.idx` re-read of a `SanitizedVerbatim` argument, and the control words it formed from characters.
pub(crate) fn reread_sanitized_entry(arg: &Tokens) -> (Tokens, Vec<Token>) {
  // Now that we have the semiverbatim tokens, retokenize.
  // This may seem like wasted work, but it avoids very unfortunate error
  // propagation in cases where the \index argument was malformed for one
  // reason or another. The strangeness comes from the original TeX
  // workflow requiring multiple conversion calls, alongside a call to the
  // `makeidx` binary, which we don't do in latexml. This parameter type
  // emulates one important aspect implied by those steps.
  // The string is what `\@wrindex`'s `\write` would put in the `.idx`
  // file (tex.web §262 print_cs: a space after every control word), so
  // an argument assembled by a macro — `\index{packages!#1@\texttt{#1}}`
  // with `#1` = `\TIKZ` (pgfornament usefulcommands.tex:93) — re-reads as
  // `\TIKZ` + `@`, not the undefined `\TIKZ@`. Perl re-tokenizes its
  // UnTeX string, which glues a control word to a following non-letter
  // (KNOWN_PERL_ERRORS #140). Style catcodes (`@` a letter) here: the
  // entry is EXPANDED first (`\protected@write`, process_index_phrases),
  // and a package-built entry is made of `@` names — tcolorbox's
  // `\kvtcb@doc@sortindex\idx@actual…`; the `.ind` re-read with `@`
  // OTHER is applied to what survives that expansion, in
  // process_index_phrases.
  // A control sequence the argument already holds as ONE token, whose
  // written name would not re-read as itself (`\bool_if:nT`, `_`/`:`
  // not letters here), is kept whole: TeX expands it in the
  // `\protected@write`, before any re-read — genealogy-profiles.sty:536
  // `\index[#1]{#2 \bool_if:nT {…} {| \tl_use:N …}}`, re-read first, gave
  // `\bool` + `Script _` per entry. Guard:
  // `perfect_kernel_batch61::index_entry_keeps_expl3_names_whole`.
  let reread = |run: Vec<Token>| {
    mouth::reread_at_letter(TeXString::assembled(writable_tokens(&Tokens::new(run)))).unlist()
  };
  let held: Vec<Token> = arg
    .unlist_ref()
    .iter()
    .filter(|t| t.get_catcode() == Catcode::CS)
    .copied()
    .collect();
  // A name of letters (or `@`), or of one character, re-reads as itself; only the others need the test.
  let plain_name = |t: &Token| {
    t.with_str(|s| {
      let name = s.strip_prefix('\\').unwrap_or(s);
      name.chars().count() <= 1 || name.chars().all(|c| c.is_ascii_alphabetic() || c == '@')
    })
  };
  let mut out: Vec<Token> = Vec::new();
  let mut run: Vec<Token> = Vec::new();
  for t in arg.unlist_ref().iter().copied() {
    if t.get_catcode() == Catcode::CS && !plain_name(&t) && reread(vec![t]) != [t] {
      out.extend(reread(std::mem::take(&mut run)));
      out.push(t);
    } else {
      run.push(t);
    }
  }
  out.extend(reread(run));
  // A control word formed here from characters was typed after `\@sanitize`
  // made `\` other (imakeidx.sty:164-168, latex.ltx `\index`): it is written
  // to the `.idx` verbatim, never expanded — `\printindex` runs it. Only a
  // control sequence that was a token before (a macro-built entry) is
  // expanded by the `\protected@write` (process_index_phrases). egpeirce-doc's
  // visual index `\index[visual]{i@\ontop{…}\shk{1}…}` ran its pstricks
  // graphs inside the write expansion (timeout; pdflatex prints them in the
  // index). Guard: `perfect_kernel_batch61::index_entry_typed_in_source_is_written_verbatim`.
  // A typed `\protect` is not frozen: `process_index_phrases` lets it be `\@unexpandable@protect` for the write, and
  // the shipout `\write` drops it.
  let formed: Vec<Token> = out
    .iter()
    .filter(|t| t.get_catcode() == Catcode::CS && !held.contains(t) && **t != T_CS!("\\protect"))
    .copied()
    .collect();
  (Tokens::new(out), formed)
}

/// The reader of a `{}` argument (`Plain`, `HBoxPlain`): one macro argument, reparsed by its typed `inner`.
pub(crate) fn read_plain_argument(inner: Option<&Parameters>) -> Result<ArgWrap> {
  let mut value = ArgWrap::Tokens(read_required_arg(ExpansionLevel::Off, "{}")?);
  // An argument that ran off a file's end is dropped with its call: no re-parse.
  if let Some(inner_ps) = inner.filter(|_| !argument_runaway()) {
    // TODO: How many arguments can we expect back? One? Many?
    //       Currently only passing through the first
    value = inner_ps.reparse_argument(value)?.remove(0);
  }
  Ok(value)
}

/// The reversion of a `{}` argument (`Plain`, `HBoxPlain`): its tokens in braces.
pub(crate) fn revert_plain_argument(arg: Vec<Token>, inner: Option<&Parameters>) -> Result<Tokens> {
  let mut read_tokens: Vec<Token> = vec![T_BEGIN!()];
  read_tokens.extend(if let Some(inner_ps) = inner {
    inner_ps.revert_arguments(vec![Some(Tokens::new(arg))])?
  } else {
    arg.iter().map(|t| t.revert()).collect()
  });
  read_tokens.push(T_END!());
  Ok(Tokens::new(read_tokens))
}

LoadDefinitions!({
  DefParameterType!(Plain, sub[inner, _extra] {
    read_plain_argument(inner)
  },
  reversion => sub[arg, inner, _extra] { revert_plain_argument(arg, inner) });

  // A `{}` argument its macro sets in a box's braces (graphics.sty:448, 519 `\hbox{{#n}}`, :556, 563 `\hbox{#n}`;
  // amstext.sty `\text`): read at the enclosing cell's alignment count, as TeX reads a macro argument, so a brace-less
  // `&` as the argument still ends the cell (tex.web §342), and digested with the count one brace up (§357), so an `&`
  // a macro re-reads inside it ends no cell around the box (KNOWN_PERL_ERRORS #931; 1908.02166, 2212.00883). Not
  // `HBoxArgContents`'s live box body (OXIDIZED_DESIGN #188): these macros tokenize their argument first, as Perl's `{}`.
  DefParameterType!(HBoxPlain, sub[inner, _extra] {
    read_plain_argument(inner)
  },
  before_digest => { increment_align_group_count(); },
  after_digest => { decrement_align_group_count(); },
  reversion => sub[arg, inner, _extra] { revert_plain_argument(arg, inner) });

  DefParameterType!(DefPlain, sub[inner, _extra] {
    // OXIDIZED_DESIGN #161 (surpass-Perl, approved 2026-08-31): skip blanks
    // before the required `{`. Real TeX skips blank space tokens when
    // grabbing an undelimited argument (tex.web `macro_call`), and LaTeXML's
    // own `{}` reader (`readArg` → `readNonSpace`) does too — Perl 0.8.8's
    // bare `readBalanced(0,1,1)` alone errors "Expected opening '{'" when a
    // `\lstnewenvironment{x}[1][]` body sits on the NEXT line (the standard
    // doc style; ~148 TL-doc manuals). `\def`/`\gdef` reach here after
    // `UntilBrace`, where the skip is a no-op.
    // A `\def` body, read at tex.web's `defining` status (`read_definition_body`).
    skip_spaces()?;
    let mut value = ArgWrap::Tokens(read_definition_body(ExpansionLevel::Off)?);
    if let Some(inner_ps) = inner {
      value = inner_ps.reparse_argument( value)?.remove(0);
    }
    Ok(value)
  },
  reversion => sub[arg, inner, _extra] {
  // let mut reverted_inner;
  let mut read_tokens: Vec<Token> = vec![T_BEGIN!()];
  read_tokens.extend(if let Some(inner_ps) = inner {
    inner_ps.revert_arguments(vec![Some(Tokens::new(arg))])?
  } else {
    arg.iter().map(|t| t.revert()).collect()
  });
  read_tokens.push(T_END!());
  Ok(Tokens::new(read_tokens))
  });

  DefParameterType!(Optional, sub[inner, default] {
    optional_arg_value(read_optional(None)?, inner, default)?
  },
  optional => true,
  reversion => sub[arg, inner, _extra] {
    optional_arg_reversion(arg, inner, T_OTHER!("["), T_OTHER!("]"))
  });

  // Rust-only: a position or alignment keyword LaTeX only tests and never typesets — the `[t]` of
  // `\begin{tabular}[t]`, `\parbox[t]`, `{minipage}[t][h][s]` (latex.ltx:16565-16566 `\@array[#1]` `\if #1t\vtop…`,
  // `\@iiiparbox` :16258-16259), the `[l]` of `\makebox[w][l]` and `\shortstack[l]`, wrapfig's `{r}` placement. Read,
  // digested and reverted exactly as `Optional` (`[]`) and `Plain` (`{}`) are, so the whatsit holds the letter for
  // `translate_attachment` and the reversions; only its type says it is no text on the page (base_utilities.rs
  // `shown_arguments`, as it says a `KeyVals` or a verbatim key is not): a class's emptied `\@maketitle` deposit that
  // holds only `\begin{tabular}[t]{l}\bf\rule{\z@}{24pt}\@author\end{tabular}` prints nothing (iclr*_conference.sty:83-93,
  // arxiv.sty, colm, corl, nips; HF14, 2610.20409, 2310.10873, 2209.14855). Not `OptionalSemiverbatim`: its catcode
  // change moved 2212.05358's `\captionof` (babel) into its `\quad~\begin{minipage}[b]`.
  DefParameterType!(OptionalPosition, sub[inner, default] {
    optional_arg_value(read_optional(None)?, inner, default)?
  },
  optional => true,
  reversion => sub[arg, inner, _extra] {
    optional_arg_reversion(arg, inner, T_OTHER!("["), T_OTHER!("]"))
  });
  DefParameterType!(Position, sub[_inner, _extra] {
    ArgWrap::Tokens(read_required_arg(ExpansionLevel::Off, "Position")?)
  },
  reversion => sub[arg, _inner, _extra] {
    let mut read_tokens: Vec<Token> = vec![T_BEGIN!()];
    read_tokens.extend(arg.iter().map(|t| t.revert()));
    read_tokens.push(T_END!());
    Ok(Tokens::new(read_tokens))
  });

  // The angle-bracket twin of `Optional`, mirroring Perl beamer.cls.ltxml
  // L46-57 (`OptionalBeamerAngled` / `readBeamerAngled`). Not beamer-specific:
  // apacite spells its citation pre-note this way — `\cite<see>[p.5]{key}`,
  // apacite.sty L313 `\def\@cite<#1>` — so it belongs beside `Optional`.
  //
  // This MUST be a genuine optional type rather than the `OptionalMatch:<
  // OptionalUntil:>` spelling: `Until` never checks for the OPENING delimiter,
  // so when the argument is absent it scans to the next `>` ANYWHERE
  // downstream (`\citeA{Smith} and $a > b$` swallowed the cite and the math,
  // yielding the key `b`). `read_optional_angled` peeks and unreads instead.
  DefParameterType!(OptionalAngled, sub[inner, default] {
    optional_arg_value(read_optional_angled(None)?, inner, default)?
  },
  optional => true,
  reversion => sub[arg, inner, _extra] {
    optional_arg_reversion(arg, inner, T_OTHER!("<"), T_OTHER!(">"))
  });

  // This is a peculiar type of argument of the form
  //   <general text> = <filler>{<balanced text><right brace>
  // however, <filler> does get expanded while searching for the initial {
  // which IS required in contrast to a general argument; ie a single token is not correct.
  // Read at tex.web's `absorbing` status (`scan_toks(false, _)`): a file that
  // ends inside the text ends it there with a `}` (§339; `read_balanced_text`).
  // Given back with its braces, without which the command reads on for its `{` (`\special` in a note's mark: 2609.07467).
  DefParameterType!(GeneralText, sub[_inner, _extra] {
    skip_filler()?;
    read_balanced_text(ExpansionLevel::Off, true)
  },
  reversion => sub[arg, inner, _extra] { revert_plain_argument(arg, inner) });

  // This is like GeneralText, but it Partially expands the argument (not `\protected`, nor `\the`)
  DefParameterType!(XGeneralText, sub[_inner, _extra] {
    skip_filler()?;
    read_balanced_text(ExpansionLevel::Partial, true)
  },
  reversion => sub[arg, inner, _extra] { revert_plain_argument(arg, inner) });

  DefParameterType!(Until, sub[_inner, until_extra] {
    // A ran-out scan (read_until → None) delivers an EMPTY argument, not a
    // missing one: many of our mouth ends are ARTIFICIAL (isolated
    // constructor-arg mouths) where real TeX would find the delimiter in
    // the enclosing stream — l3tl replace sentinels (spath3/litetable/
    // zref-check) mis-looped on a None arg, and a per-iteration Error
    // regressed 63 corpus docs (sweep 23). Zero-progress delimited-scan
    // loops terminate via the stomach cycle guard.
    //
    // EXCEPT at the TRUE end of all input (`gullet::at_end_of_all_input`), where Perl's put-back is the outcome (DG
    // 2026-11-26): the scanned tokens are back in the input (Gullet.pm:686-688), Perl's `Missing argument` Error is
    // raised (Parameter.pm:93-97, `note_missing_argument`, as for every required reader that runs out:
    // `read_required_arg`, the token readers) and the call runs on the empty argument. A self-recursive scanner that
    // re-requests it from the put-back is abandoned after one Error, where Perl reruns it to its error cap: fancyvrb
    // `\FV@Scan` over an open `{VerbatimOut}` (fancyvrb/fancyvrb-doc), l3prg `\prg_map_break:Nn` via
    // `\prop_map_inline:cn` on an undefined prop (stex/stex-doc). OD #304.
    match read_until(&until_extra[0])? {
      Some(tokens) => {
        // A delimiter ending in `{` comes only from a parameter text's closing `#{`, whose brace TeX also appends to
        // the replacement text (tex.web §476, `parse_def_parameters`): it goes back to the input, after the call.
        let last = until_extra[0].unlist_ref().last();
        if let Some(brace) = last.filter(|t| t.get_catcode() == Catcode::BEGIN) {
          unread_one(*brace);
        }
        Ok(ArgWrap::Tokens(tokens))
      },
      None => {
        note_missing_argument("Until:", &s!("Until:{}", until_extra[0]))?;
        Ok(ArgWrap::Tokens(Tokens::default()))
      },
    }
  },
  reversion => sub[arg, _inner, until] {
    let mut rev = Vec::new();
    for t in arg {
      rev.push(t.revert());
    }
    for ts in until {
      rev.extend(ts.clone().revert());
    }
    Ok(Tokens::new(rev))
  });

  // Skip any spaces, but don't contribute an argument.
  DefParameterType!(SkipSpaces, sub[_inner, _extra] {
    skip_spaces()?;
  }, novalue => true);

  DefParameterType!(Skip1Space, sub[_inner, _extra] {
    skip_one_space(false)?;
  }, novalue => true);

  // Read the next token
  DefParameterType!(Token, sub[_inner, _extra] {
    // Perl Base_ParameterTypes.pool.ltxml L91:
    //   DefParameterType('Token', sub { $_[0]->readToken; });
    // At EOF the reader returns undef, which Parameter.pm:93-97 reports; we
    // report it at the true end only (an isolated mouth's end is artificial:
    // a cascade after upstream recovery, e.g. \^ with no argument in math
    // mode). EOF fallback returns `\relax` (a no-op token) so downstream `try_to_token`
    // succeeds — using empty Tokens here would cascade
    // "Error:expected:argument: try_to_token: empty Tokens" at the
    // primitive's arg-coerce step (witness: 0910.2125 sub/superscript
    // cascade where 13 errors match Perl + 1 extra Rust empty-Tokens).
    //
    // A primitive's token (`\afterassignment`, `\aftergroup`, `\futurelet`
    // …) is its `get_token`, which at `normal` scanner status crosses the end
    // of an input level (tex.web §362): `read_primitive_token`. A macro's
    // `Token` argument, read at `matching`, stops at the file's end and the
    // macro gets `\relax`, after Perl's Error at the true end (Parameter.pm:93-97).
    Ok(ArgWrap::Token(token_or_relax(read_primitive_token()?, "Token")?))
  });

  // A `\left`/`\middle`/`\right` delimiter (Perl `TeXDelimiter`, TeX_Math.pool.ltxml:712-724): scanned by tex.web
  // §1160 `scan_delimiter` (`tex_math::scan_delimiter`: `get_x_token` past blanks and `\relax`, matched by meaning,
  // "Missing delimiter (. inserted)" otherwise) and digested as a delimiter (`stomach::digest_as_delimiter`) — a
  // character by its `\delcode`, so a math-active `(` is the parenthesis, not its active meaning. Perl's `TeXDelimiter`
  // invokes the token, active meaning and all, and recurses when that meaning is `\left(` (KNOWN_PERL_ERRORS #494,
  // 2609.40266). The `\big` family keeps its own `TeXDelimiter` reader below. OXIDIZED_DESIGN #530.
  DefParameterType!(DelimiterToken, sub[_inner, _extra] {
    Ok(ArgWrap::Token(crate::tex_math::scan_delimiter()?))
  }, predigest => sub[arg] {
    Ok(Some(digest_as_delimiter(|| arg.be_digested())?))
  });

  // A token read at `normal` scanner status whatever the enclosing scan:
  // tex.web §507 saves the status and sets `normal` for `\ifx`'s two
  // `get_next`s (eTeX's `\ifdefined` likewise), so they cross the end of an
  // input level even inside a definition (`\edef\y{\ifx\foo` as a file's
  // last line compares `\foo` with the next file's first token, pdflatex).
  // Guard: `token_kernel_gaps::ifx_reads_at_normal_status_in_a_definition`.
  DefParameterType!(NormalToken, sub[_inner, _extra] {
    Ok(ArgWrap::Token(token_or_relax(read_token_across_input_ends()?, "NormalToken")?))
  });

  // The name a definition gives: tex.web §1215 `get_r_token`, the next
  // non-space token, crossing the end of an input level as `Token` does
  // (`read_redefinable_token`). `\def`, `\let`, `\futurelet`, `\chardef`, the
  // `\countdef` family, `\read … to`, `\font`; a bare `\def` as a file's last
  // token names the first non-space token after the file.
  DefParameterType!(RedefinableToken, sub[_inner, _extra] {
    Ok(ArgWrap::Token(token_or_relax(read_redefinable_token()?, "RedefinableToken")?))
  });

  // Read the next token, after expanding any expandable ones.
  DefParameterType!(XToken, sub[_inner, _extra] {
    // Perl Base_ParameterTypes.pool.ltxml L94:
    //   DefParameterType('XToken', sub { $_[0]->readXToken; });
    // Same `\relax`-sentinel passthrough on EOF — see Token comment above.
    Ok(ArgWrap::Token(token_or_relax(read_x_token(None, false, None)?, "XToken")?))
  });

  // Perl (2026-03-18): Relation parameter type for numeric comparisons (<, =, >)
  // Perl: $gullet->skipSpaces; return $gullet->readXToken(0, 1);
  //   toplevel=0, for_conditional=1 => autoclose=0, fully_expand=0
  // Skips spaces, then reads with expansion (but not full expansion).
  DefParameterType!(Relation, sub[_inner, _extra] {
    skip_spaces()?;
    if let Some(t) = read_x_token(Some(false), true, None)? {
      Ok(ArgWrap::Token(t))
    } else {
      Error!("expected","Relation", "Parameter <Relation> found None.");
      Ok(ArgWrap::Tokens(Tokens!()))
    }
  });

  // Read a number
  DefParameterType!(Number, sub[_inner, _extra] {
    read_number()?
  });

  // Read a floating point number
  DefParameterType!(Float, sub[_inner, _extra] {
    read_float()?
  });

  // A picture-mode length: latex.ltx:16766-16767 `\@defaultunitsset#1#2#3{%
  // \@defaultunits#1\dimexpr#2#3\relax\relax\@nnil}` with `#3` = `\unitlength`
  // (`\line`, `\vector`, `\dashbox`, `\circle`: :16828, :16884, :16938, :17059;
  // pict2e's `\oval[<radius>]`, pict2e.sty:529-530). The argument is a number
  // of `\unitlength`s or a length of its own (`\circle{1cm}`,
  // `\line(1,0){.5\linewidth}`), scanned as ONE `\dimexpr`, and `\@defaultunits`
  // (`\afterassignment\remove@to@nnil`, :10537) discards what the scan left —
  // unlike a `{Dimension}`'s, this argument's rest never re-enters the input.
  // Perl reads a `{Float}` (latex_constructs.pool.ltxml:4992-5076), which took
  // `1cm` for one unit. The value is the Float count of `\unitlength`s the
  // picture bindings scale by. As a braced or bracketed argument's type
  // (`{DefaultUnits}`, `[DefaultUnits]`) it reads the rest of that argument; bare,
  // an argument of its own. OXIDIZED_DESIGN #317.
  DefParameterType!(DefaultUnits, sub[_inner, _extra] {
    let argument = if in_braced_read() {
      take_rest_of_mouth()
    } else {
      read_required_arg(ExpansionLevel::Off, "DefaultUnits")?.unlist()
    };
    default_units(Tokens::new(argument))?
  });

  // ??? DG: is this needed?
  // sub ReadFloat {
  //   my ($gullet) = @_;
  //   $gullet->skipSpaces;
  //   return ($gullet->readFloat || Float(0)); }

  // Read a dimension
  DefParameterType!(Dimension, sub[_inner, _extra] {
    read_dimension()? });
  // Read a Glue (aka skip)
  DefParameterType!(Glue, sub[_inner, _extra] { read_glue()? });
  // A length latex.ltx hands to `\setlength` (`\@hspace` 9425, `\@imakebox`
  // 16101, `\@iframebox` 16199, `\@iiiparbox` 16252, `\@iiiminipage` 16308,
  // `\@rule` 16363-16365, `\@irsbox`/`\@iirsbox` 16380-16390): read as a
  // `Dimension`/`Glue`, and braced, through a package's or the document's own
  // `\setlength` when one is in force (`read_through_redefined_setlength`,
  // parameter.rs; OXIDIZED_DESIGN #325). A binding's plain `Dimension` stands for
  // no `\setlength`: pgf's `\pgfsetlinewidth` reads through pgfmath, and inside
  // a nested `\pgfpicture` TeX's `\setlength` is `\pgf@setlength` calling itself.
  DefParameterType!(SetlengthDimension, sub[_inner, _extra] { read_dimension()? });
  DefParameterType!(SetlengthGlue, sub[_inner, _extra] { read_glue()? });
  // A box command's size argument, which latex.ltx evaluates after setting the
  // box (`\@begin@tempboxa`, 16085-16094: `\@imakebox`, `\@iframebox`,
  // `\@irsbox`/`\@iirsbox`; a `\parbox`'s height: `set_to_stated_height`): read as a
  // `SetlengthDimension` once the box is digested, with `\width`/`\height`/
  // `\depth`/`\totalheight` measuring it (`after_box`,
  // `Parameters::read_arguments_and_digest`). Only a constructor whose last
  // argument is the box honours it; a macro reads it at once.
  DefParameterType!(TempboxaDimension, sub[_inner, _extra] {
    end_content_length_reads();
    read_dimension()?
  }, after_box => true);
  // Read a MuDimension (math)
  DefParameterType!(MuDimension, sub[_inner, _extra] {
    read_mu_dimension()? });
  // Read a MuGlue (math)
  DefParameterType!(MuGlue, sub[_inner, _extra] { read_mu_glue()? });

  // Read a Pair (x,y) — parenthesized, comma-separated pair of Float values.
  DefParameterType!(Pair, sub[_inner, _extra] { read_pair() });
  // What a TeX delimited parameter `#n(` discards before the next `Pair` ([`skip_to_pair`]); no value, as
  // `SkipSpaces`.
  DefParameterType!(SkipToPair, sub[_inner, _extra] {
    skip_to_pair()?;
  }, novalue => true);

  // Read until the next (balanced) open brace {
  // used for the last TeX-style delimited argument
  DefParameterType!(UntilBrace, sub[_inner, _extra] {
    read_until_brace()?.unwrap_or_default()
  });

  // Yet another special case: Require a { but do not read it!!!
  DefParameterType!(RequireBrace, sub[_inner, _extra] {
    let tok = read_token()?;
    if let Some(tok) = tok {
      unread_one(tok);
      if tok.get_catcode() != Catcode::BEGIN {
        Error!("expected","{","Expected a { here.");
      }
    }
    tok
  },
  novalue => true);

  DefParameterType!(XUntil, sub[_inner, untils] {
    // XUntil requires a delimiter token in its Extras slot. A malformed
    // parameter spec (bare `XUntil` with no `:delim` attached) would panic
    // with the prior .expect(); degrade to reading nothing so the caller
    // sees an empty Tokens result instead of an abort.
    let Some(until_tks) = untils.first() else {
      Warn!("expected", "token", "XUntil parameter missing delimiter token");
      return Ok(ArgWrap::Tokens(Tokens!()));
    };
    let until : Token = until_tks.into();
    // Perl PR #2767 ("ParameterType XUntil should only expand, not
    // digest") removed the LookupDefinition → Invocation(readArguments)
    // clause that used to live here: "This clause tends to digest, not
    // only expand; Why was it felt needed???". We follow: with the
    // clause gone, a bare token push is all that remains
    // (`gullet::read_x_until`).
    //
    // NOTE: the witnessed Rust workaround family that lived here
    // (astro-ph9903386 \hspace over-read; math0610119 \sb; 1902.01143
    // \href hang; 0805.1712 \def\@date; 2403.14274 \edef; 2103.11356
    // \let) was removed with the clause. Witnesses #1/#2 are FIXED by
    // pure-expand. #3-#6 still route through XUntil — elsart
    // `\@keyword XUntil:\@keyword@cut` and amsppt `\@bibfield
    // XUntil:\@end@bibfield` are unchanged by the PR (only the base
    // engine's abstract/keywords environments moved to
    // digestNextBody) — and are NOT yet re-verified. Tracked in
    // docs/SYNC_STATUS.md "XUntil witness gate"; re-verify in the
    // next sandbox sweep covering elsart papers, fixing any re-break
    // at its root cause (href self-marker, \edef/\let reversion)
    // rather than re-adding branches here (plan Appendix A.4).
    Ok(read_x_until(&until)?)
  });

  // LaTeX's `\protected@edef` context (latex.ltx:1442-1454): `\protect` is
  // `\@unexpandable@protect` (:1384 `\noexpand\protect\noexpand`) for the
  // expanding read, so a raw `\DeclareRobustCommand` survives as
  // `\protect\cs ` instead of expanding — a size command otherwise re-expands
  // `\@setfontsize` (:14103, `\ifx\protect\@typeset@protect` true branch) →
  // `\@currsize` → `\normalsize` → itself, the overflow pdflatex's
  // `\edef\x{\small}` shows. `\noexpand`'d tokens collapse back to their
  // plain identity when stored (tex.web §1149, as `read_balanced` does).
  // Outside LaTeX (`\@unexpandable@protect` undefined) the read is plain.
  // Rust-only parameter types, OXIDIZED_DESIGN #191. Witness zugferd-invoice
  // (siunitx `S` cell opening with an unbraced `\small` under scrartcl,
  // `PushbackLimit`). Guard: `perfect_kernel_batch54::
  // s_column_unbraced_size_command_is_scoped`.
  DefParameterType!(ProtectedXUntil, sub[_inner, untils] {
    let Some(until_tks) = untils.first() else {
      Warn!("expected", "token", "ProtectedXUntil parameter missing delimiter token");
      return Ok(ArgWrap::Tokens(Tokens!()));
    };
    let until : Token = until_tks.into();
    Ok(ArgWrap::Tokens(with_unexpandable_protect(|| read_x_until(&until))?))
  },
  reversion => sub[arg, _inner, until] {
    let mut rev = Vec::new();
    for t in arg {
      rev.push(t.revert());
    }
    for ts in until {
      rev.extend(ts.clone().revert());
    }
    Ok(Tokens::new(rev))
  });

  // `\protected@edef`'s braced form: `Expanded` with `\the` once and
  // e-TeX `\protected` deferred (as `\edef`), under the `\protect` regime.
  DefParameterType!(ProtectedExpanded, sub[_inner, _untils] {
    Ok(ArgWrap::Tokens(with_unexpandable_protect(|| {
      read_required_arg(ExpansionLevel::Partial, "ProtectedExpanded")
    })?))
  },
  reversion => sub[arg, _inner, _extra] {
    let mut tks = vec![T_BEGIN!()];
    tks.extend(arg.into_iter().map(Token::revert));
    tks.push(T_END!());
    Ok(Tokens::new(tks))
  });

  // xparse's `o` / `O{}` optional argument: `[`…`]` NEST (l3 `\peek_charcode`
  // + `\__cmd_grab_optional` balance brackets), unlike LaTeX's `\@ifnextchar[`
  // read to the first `]` (`Optional`). Packages built on xparse take nested
  // bracket values — nicematrix.tex:1364 `[rules/color=[gray]{0.9},…]` cut at
  // the inner `]` spilled `{0.9},…]` into the table body, and the next
  // `\hline` fell mid-row (16 "Extra alignment tab" cascades). Rust-only
  // parameter type (OXIDIZED_DESIGN #191 family). Guard:
  // `perfect_kernel_batch54::optional_balanced_nests_brackets`.
  DefParameterType!(OptionalBalanced, sub[_inner, _extra] {
    let open = T_OTHER!("[");
    match read_non_space()? {
      None => Ok(ArgWrap::None),
      Some(t) if t == open => {
        Ok(ArgWrap::Tokens(::latexml_core::gullet::read_delimited_balanced(&open, &T_OTHER!("]"))?))
      },
      Some(t) => {
        unread_one(t);
        Ok(ArgWrap::None)
      },
    }
  },
  optional => true,
  reversion => sub[arg, _inner, _extra] {
    let mut tks = vec![T_OTHER!("[")];
    tks.extend(arg.into_iter().map(Token::revert));
    tks.push(T_OTHER!("]"));
    Ok(Tokens::new(tks))
  });

  // xparse's `!O{}`: the optional argument only when its `[` is the very next token — no space skipped (ltcmd's `!`
  // prefix). Peeked (`peek_token`), not read, as ltcmd's expl3 peek runs inside `\group_align_safe_begin:`
  // (expl3-code.tex:9730), so a row's leading `&` after a newline stays the matrix's own and never ends the enclosing
  // alignment's cell: nicematrix.sty:1953 `\NewDocumentEnvironment{NiceArrayWithDelims}{m m O{} m !O{} …}`,
  // :3715/:3729 the NiceMatrix family's `!O{}`, :3747-3801 NiceTabular's. `OptionalBalanced` skips spaces and reads
  // the next token: a `\begin{pNiceMatrix}` with no options + newline + `& x \\` inside `align` gave the `&` to the
  // align (11 errors, the matrix lost; pdflatex 0). Guard
  // `perfect_kernel_batch79o::a_matrix_row_that_starts_with_a_tab_is_the_matrixs`.
  DefParameterType!(OptionalBalancedNoSkip, sub[_inner, _extra] {
    let open = T_OTHER!("[");
    match ::latexml_core::gullet::peek_token()? {
      Some(t) if t == open => {
        let _ = read_token()?;
        Ok(ArgWrap::Tokens(::latexml_core::gullet::read_delimited_balanced(&open, &T_OTHER!("]"))?))
      },
      _ => Ok(ArgWrap::None),
    }
  },
  optional => true,
  reversion => sub[arg, _inner, _extra] {
    let mut tks = vec![T_OTHER!("[")];
    tks.extend(arg.into_iter().map(Token::revert));
    tks.push(T_OTHER!("]"));
    Ok(Tokens::new(tks))
  });

  //  This reads a braced tokens list, expanding as it goes,
  // but expanding \the-like commands only once.
  DefParameterType!(Expanded, sub[_inner, _untils] {
    read_required_arg(ExpansionLevel::Full, "Expanded")
  },
  reversion => sub[arg, _inner, _extra] {
    // TODO: Consider a briefer syntax, maybe flat_vec ?
    // https://docs.rs/flat_vec/latest/flat_vec/macro.flat_vec.html
    let mut tks = vec![T_BEGIN!()];
    tks.extend(arg.into_iter().map(Token::revert));
    tks.push(T_END!());
    Ok(Tokens::new(tks))
  });

  // Like Expanded, but defers \protected, and \the expanded only once.
  // Similar to when \edef is used.
  DefParameterType!(ExpandedPartially, sub[_inner, _untils] {
    read_required_arg(ExpansionLevel::Partial, "ExpandedPartially")
  },
  reversion => sub[arg, _inner, _extra] {
    // TODO: Consider a briefer syntax, maybe flat_vec ?
    // https://docs.rs/flat_vec/latest/flat_vec/macro.flat_vec.html
    let mut tks = vec![T_BEGIN!()];
    tks.extend(arg.into_iter().map(Token::revert));
    tks.push(T_END!());
    Ok(Tokens::new(tks))
  });

  // This reads an expanded definition body,
  // a braced tokens list, expanding as it goes,
  // but expanding \the-like commands only once,
  // and also packing # parameters
  // No assignment ends while an `\edef` reads its body, and in TeX none can begin: a binding's macro that assigns as it
  // expands (a math dual's id counter, `\ket{x}`) would take a pending `\afterassignment`, the `\restore@protect` of
  // `\protected@edef` written into the body and `\protect` stuck for the rest of the document (yquant-doc's
  // `\protected@csxappto` of a node `$\ket\psi$`; Perl's the same). Guard
  // `perfect_kernel_batchm3::a_binding_macro_in_an_edef_leaves_afterassignment_pending`.
  DefParameterType!(DefExpanded, sub[_inner, _extra] {
      let held = remove_value("afterAssignment");
      let body = read_definition_body(ExpansionLevel::Partial);
      if let Some(after) = held {
        assign_value("afterAssignment", after, Some(Scope::Global));
      }
      body
    },
    reversion => sub[arg, _inner, _extra] {
      Ok(Tokens!(T_BEGIN!(), Tokens!(arg).revert(), T_END!())) }
  );

  // Read a matching keyword, eg. Match:=
  // Perl: returns undef on no-match. We must return ArgWrap::None, NOT empty Tokens.
  DefParameterType!(Match, sub[_inner, extra] {
    let extra_refs = extra.iter().collect::<Vec<&Tokens>>();
    match read_match(&extra_refs)? {
      Some(tks) => ArgWrap::Tokens(tks),
      None => ArgWrap::None,
    }
  });

  // Read a keyword; eg. Keyword:to
  // (like Match, but ignores catcodes)
  // Perl: returns undef on no-match.
  DefParameterType!(Keyword, sub[_inner, extra] {
    // Concatenate the extras' string forms directly — collect::<String>
    // handles Iterator<Item=String> by appending each in turn. The old
    // `.collect::<Vec<String>>().join("")` allocated an intermediate Vec.
    let extra_string: String = extra.iter().map(ToString::to_string).collect();
    match read_keyword(&[&extra_string])? {
      Some(t) => ArgWrap::Tokens(Tokens!(T_OTHER!(t))),
      None => ArgWrap::None,
    }
  });

  // Read balanced material (?)
  DefParameterType!(Balanced, sub[_inner, _extra] {
    read_balanced(ExpansionLevel::Off,false,false)
  });

  // Read a Semiverbatim argument; ie w/ most catcodes neutralized.
  // `Semiverbatim:typeset` (Rust-only) is an argument its command prints, whose shorthands keep their meaning.
  DefParameterType!(Semiverbatim,
    sub[_inner, _extra] { read_required_arg(ExpansionLevel::Off, "Semiverbatim") },
    reversion => sub[arg, inner, _extra] {
      // let mut reverted_inner;
      let mut read_tokens: Vec<Token> = vec![T_BEGIN!()];
      read_tokens.extend(if let Some(inner_ps) = inner {
        inner_ps.revert_arguments(vec![Some(Tokens::new(arg))])?
      } else {
        arg.iter().map(|t| t.revert()).collect()
      });
      read_tokens.push(T_END!());
      Ok(Tokens::new(read_tokens))
    },
    semiverbatim => Some(Vec::new()));

  // Rust-only: a Semiverbatim whose `%` is other too, for an address a class reads under its own sanitizer —
  // revtex4.cls:4476-4490 `\begingroup\sanitize@url\@email{#1}` (`\@makeother\%`, `\~`, `\_`): an
  // `\homepage{http://x.org/%7Ea}` is that address, where Semiverbatim's SPECIALS (no `%`) made the `%` a comment
  // that took the line's `}` and the argument ran on through the document (KNOWN_PERL_ERRORS #1149; 0712.3811).
  DefParameterType!(UrlSemiverbatim,
    sub[_inner, _extra] { read_required_arg(ExpansionLevel::Off, "UrlSemiverbatim") },
    reversion => sub[arg, _inner, _extra] {
      let mut read_tokens: Vec<Token> = vec![T_BEGIN!()];
      read_tokens.extend(arg.iter().map(|t| t.revert()));
      read_tokens.push(T_END!());
      Ok(Tokens::new(read_tokens))
    },
    semiverbatim => Some(vec!['%']));

  // Rust-only: a Semiverbatim read as hyperref's `\hyper@normalise` reads an address ([`normalise_hyper_url`]), braced
  // or one token, and digested as a Semiverbatim is (`HyperVerbatim` skips to the next brace and digests in typewriter).
  DefParameterType!(HyperSemiverbatim,
    sub[_inner, _extra] {
      normalise_hyper_url(read_required_arg(ExpansionLevel::Off, "HyperSemiverbatim")?)
    },
    reversion => sub[arg, _inner, _extra] {
      let mut read_tokens: Vec<Token> = vec![T_BEGIN!()];
      read_tokens.extend(arg.iter().map(|t| t.revert()));
      read_tokens.push(T_END!());
      Ok(Tokens::new(read_tokens))
    },
    semiverbatim => Some(vec!['%']));

  // Rust-only: a Semiverbatim whose argument is not expanded before it is digested (Parameter.pm:124-132's pre-expansion
  // left out, `Parameter::digest`): its tokens neutralized as read and digested in order, as a class's own macro reads its
  // `#1`. For the frontmatter rehearsal's reading of a class's own e-mail command (`\lx@fm@obs@email@own`): sig-alternate.cls:462
  // `\def\email#1{{{\eaddfnt{\par #1}}}}` on `\email{\fontsize{11pt}{12pt}\selectfont …}` — the kernel `\fontsize`'s
  // `\@defaultunits` (`\afterassignment\remove@to@nnil`, latex.ltx:10537, :12678) expanded ahead of its assignment missed
  // its `\@nnil` delimiter and `\@nil` ran undefined, an Error pdflatex never raises (1802.01191).
  DefParameterType!(UnexpandedSemiverbatim,
    sub[_inner, _extra] { read_required_arg(ExpansionLevel::Off, "UnexpandedSemiverbatim") },
    reversion => sub[arg, _inner, _extra] {
      let mut read_tokens: Vec<Token> = vec![T_BEGIN!()];
      read_tokens.extend(arg.iter().map(|t| t.revert()));
      read_tokens.push(T_END!());
      Ok(Tokens::new(read_tokens))
    },
    semiverbatim => Some(Vec::new()));

  // Semiverbatim variant for FILE-NAME arguments that may arrive as
  // expandable tokens: tokenize PLAIN at the CURRENT catcodes (so an expl3
  // `\l_..._tl` class name stays ONE control sequence — the real kernel's
  // `\LoadClass` grabs a plain `{}` arg; Semiverbatim-at-tokenize split it
  // into `\l`+`_my`+… and einfart-family classes fell to OmniBus with a
  // garbage name, losing the expl3 regime; Perl's SPECIALS include `_` so
  // Perl shares the failure), THEN expand fully and re-emit the string as
  // all-OTHER character tokens so digestion stays as neutral as
  // Semiverbatim's.
  DefParameterType!(ExpandedSemiverbatim,
  sub[_inner, _extra] {
    let tks = read_required_arg(ExpansionLevel::Off, "ExpandedSemiverbatim")?;
    // Expand ONLY when the argument contains a control sequence (the expl3
    // `\l_..._tl` class-name case). A plain name like `neurips_2026` must
    // NOT pass through do_expand: at document catcodes its `_` is the
    // math-active SUB token whose EXPANSION is the subscript machinery —
    // the name came back with a display glyph and the binding lookup
    // missed (neurips guard).
    let has_cs = tks
      .unlist_ref()
      .iter()
      .any(|t| t.get_catcode() == Catcode::CS);
    let expanded = if has_cs {
      let _shorthands = InertShorthands::begin(true);
      do_expand(tks)?
    } else {
      tks
    };
    // Build the name from RAW token characters — `to_string` renders by
    // catcode (a document-catcode SUB `_` in `neurips_2026` became its
    // display glyph and the binding lookup missed).
    let mut name = String::new();
    for t in expanded.unlist() {
      if t.get_catcode() == Catcode::CS {
        // A fully-expanded file name should not contain CS tokens; keep
        // the printable form so an error names something greppable.
        name.push_str(&t.to_string());
      } else {
        with(t.get_sym(), |c| name.push_str(c));
      }
    }
    Ok(ArgWrap::Tokens(Tokens::new(Explode!(name.trim()))))
  },
  reversion => sub[arg, inner, _extra] {
    let mut read_tokens: Vec<Token> = vec![T_BEGIN!()];
    read_tokens.extend(if let Some(inner_ps) = inner {
      inner_ps.revert_arguments(vec![Some(Tokens::new(arg))])?
    } else {
      arg.iter().map(|t| t.revert()).collect()
    });
    read_tokens.push(T_END!());
    Ok(Tokens::new(read_tokens))
  },
  semiverbatim => Some(Vec::new()));

  // The option list of `\documentclass`/`\usepackage`/`\RequirePackage`/
  // `\LoadClass` (latex.ltx:18509 `\@fileswith@pti@ns`): `OptionalSemiverbatim`
  // that is NEVER digested — the kernel stores the argument TOKENS
  // (`\@pass@ptions`, `\protected@xdef`) and typesets nothing. Digesting
  // them ran whatever an option's tokens expand to: under the byte mouth
  // the CJK byte in `\usepackage[piecechar={C}{炮}]{chinesechess}` reached
  // ctex's `\CTEX@char@nnn` and CJKspace.sty:46's `\futurelet\CJK@next@token`
  // at the end of the argument's mouth, with nothing to peek (chinesechess,
  // sweep 70: `undefined \CJK@next@token` + a runaway text node). The
  // constructors expand the list `\protected@xdef`-wise themselves
  // (`sect05::protected_xdef_options`). Guard:
  // `perfect_kernel_batch56::package_options_are_stored_by_protected_xdef`.
  // The semiverbatim catcodes are set up by the reader itself, so that the
  // `semiverbatim` digest pass (Parameter::digest: a TOPLEVEL `read_x_token`
  // expand-and-neutralize, Perl Parameter.pm:124-132) never runs on the list.
  DefParameterType!(PackageOptions,
    sub[_inner, _extra] {
      // (a letter stays a letter: latex.ltx reads the list with the catcodes in force, so under `\ExplSyntaxOn` a
      // class's `\LoadClass [ twoside, \g__fcs_article_fontsize_tl ] { article }` names its token list, fcs.cls:150;
      // 2308.11432): every special whose catcode is LETTER keeps it. Guard
      // `perfect_kernel_batch72a::package_options_keep_expl_letters`.
      let letters: Vec<char> = match lookup_value("SPECIALS") {
        Some(Stored::Chars(specials)) => specials
          .iter()
          .copied()
          .filter(|c| lookup_catcode(*c) == Some(Catcode::LETTER))
          .collect(),
        _ => Vec::new(),
      };
      begin_semiverbatim(None);
      for letter in letters {
        assign_catcode(letter, Catcode::LETTER, Some(Scope::Local));
      }
      let opts = read_optional(None);
      end_semiverbatim()?;
      opts
    },
    optional => true,
    predigest => sub[arg]{ Ok(arg.undigested()) }
    reversion => sub[arg, _inner, _extra] {
    if !arg.is_empty() {
      let mut read_tokens = vec![T_OTHER!(s!("["))];
      read_tokens.extend(arg.into_iter().map(Token::revert));
      read_tokens.push(T_OTHER!(s!("]")));
      Ok(Tokens::new(read_tokens))
    } else {
      Ok(Tokens!())
    }
    }
  );

  // Read a LaTeX-style optional argument (ie. in []), but the contents read as Semiverbatim.
  DefParameterType!(OptionalSemiverbatim,
    sub[_inner, _extra] { read_optional(None) },
    semiverbatim => Some(Vec::new()),
    optional => true,
    reversion => sub[arg, _inner, _extra] {
    if !arg.is_empty() {
      let mut read_tokens = vec![T_OTHER!(s!("["))];
      read_tokens.extend(arg.into_iter().map(Token::revert));
      read_tokens.push(T_OTHER!(s!("]")));
      Ok(Tokens::new(read_tokens))
    } else {
      Ok(Tokens!())
    }
    }
  );

  // Be careful here: if % appears before the initial {, it's still a comment!
  DefParameterType!(Verbatim, sub[_inner, _extra] {
      read_until(&Tokens!(T_BEGIN!()))?;
    begin_semiverbatim(Some(&['%', '\\']));
      let arg = read_balanced(ExpansionLevel::Off,false,false)?;
      end_semiverbatim()?;
      Ok(arg)
    },
    before_digest => {
      bgroup();
      MergeFont!(family => "typewriter");
      // Surpass Perl (OXIDIZED_DESIGN #144, issue #723): keep the identity ASCII
      // fontmap live THROUGH digestion, not just during the read. `begin_semiverbatim`
      // sets it, but `end_semiverbatim` pops it before the argument digests, so under
      // a non-default encoding (e.g. T1, where slots 94/126 are Bruce's accent glyphs
      // U+02C6/U+02DC — commit 9ec6a4122 #2435) a verbatim `~`/`^` decoded to those
      // non-ASCII chars (a `.../~user` URL broke). `Semiverbatim` stays ASCII because
      // its descriptor re-runs `begin_semiverbatim` at digest time; do the same here by
      // merging `encoding => "ASCII"` for the digestion group. Perl's Verbatim loses
      // ASCII the same way (SHARED-FAILURE); Bruce's fontmap is unchanged.
      MergeFont!(encoding => "ASCII");
    },
    after_digest => {
      egroup()?;
    },
    reversion => sub[arg, _inner, _extra] {
      let mut reverted = vec![T_BEGIN!()];
      reverted.extend(arg.into_iter().map(Token::revert));
      reverted.push(T_END!());
      Ok(Tokens::new(reverted))
    }
  );

  // Read verbatim, as if with LaTeX's \@sanitize; useful for \index (maybe others?)
  // Perl: latex_constructs.pool.ltxml L4433-4451
  DefParameterType!(SanitizedVerbatim, sub[_inner, _extra] {
      // latex.ltx `\index` = `\@bsphack\begingroup\@sanitize\@wrindex`: the
      // catcodes change FIRST (`\@sanitize` makes ` `, `\`, `$`, `&`, `#`,
      // `^`, `_`, `%`, `~` other), THEN `\@wrindex#1` reads ONE undelimited
      // argument — the kernel's own reader (`read_arg`, tex.web §392: a brace
      // group, or the single next token). Perl (latex_constructs.pool.ltxml
      // :4376-4383) scanned forward to the next `{` wherever it was, so a bare
      // `\index` in prose (varindex.dtx:1497 "the \index command") swallowed
      // everything up to `\end{abstract}`'s brace and the abstract ran to the
      // end of the document (KNOWN_PERL_ERRORS #216). Batches 56ba/56bc.
      // Chars already in the state's SPECIALS are not repeated here:
      begin_semiverbatim(Some(&[' ', '\\', '%']));
      let arg = read_required_arg(ExpansionLevel::Off, "SanitizedVerbatim")?;
      end_semiverbatim()?;
      // The `.idx` re-read is the consumer's: `reread_sanitized_entry`.
      Ok(arg)
    },
    reversion => sub[arg, _inner, _extra] {
      let mut reverted = vec![T_BEGIN!()];
      reverted.extend(arg.into_iter().map(Token::revert));
      reverted.push(T_END!());
      Ok(Tokens::new(reverted))
    }
  );

  // Read Verbatim, but allows expanding command sequences
  DefParameterType!(HyperVerbatim, sub[_inner, _extra] {
      read_until(&Tokens!(T_BEGIN!()))?;
      begin_semiverbatim(Some(&['%']));
      let arg = read_balanced(ExpansionLevel::Off, false, false)?;
      end_semiverbatim()?;
      normalise_hyper_url(arg)?
    },
    before_digest => {
      bgroup();
      MergeFont!(family => "typewriter");
      // Keep ASCII live through digestion — see Verbatim above (OXIDIZED_DESIGN
      // #144, issue #723): this is exactly the reported case, a HyperVerbatim URL
      // argument whose `~` decoded to U+02DC under T1.
      MergeFont!(encoding => "ASCII"); },
    after_digest => {
      egroup()?; },
    reversion => sub[arg, _inner, _extra] {
      let mut reverted = vec![T_BEGIN!()];
      reverted.extend(arg.into_iter().map(Token::revert));
      reverted.push(T_END!());
      Ok(Tokens::new(reverted))
    }
  );
  // Read an argument that will not be digested.
  DefParameterType!(Undigested, sub[_inner, _extra] {
    read_required_arg(ExpansionLevel::Off, "Undigested") },
  predigest => sub[arg]{ Ok(arg.undigested()) }
  reversion => sub[arg, _inner, _extra] {
    if arg.is_empty() {
      Ok(Tokens!())
    } else {
      let mut read_tokens = vec!(T_BEGIN!());
      read_tokens.extend(arg.into_iter().map(Token::revert));
      read_tokens.push(T_END!());
      Ok(Tokens::new(read_tokens))
    }
  });

  // Read a LaTeX-style optional argument (ie. in []), but it will not be digested.
  DefParameterType!(OptionalUndigested,
    sub[_inner, _extra] { read_optional(None) },
    predigest => sub[arg]{ Ok(arg.undigested()) }
    optional => true,
    reversion => sub[arg, _inner, _extra] {
      if arg.is_empty() {
        Ok(Tokens!())
      } else {
        let mut read_tokens = vec!(T_OTHER!("["));
        read_tokens.extend(arg.into_iter().map(Token::revert));
        read_tokens.push(T_OTHER!("]"));
        Ok(Tokens::new(read_tokens))
      }
  });

  // Read a keyword value (KeyVals), that will not be digested.
  DefParameterType!(UndigestedKey, sub[_inner, _extra] {
    read_required_arg(ExpansionLevel::Off, "UndigestedKey") },
  predigest => sub[arg]{ Ok(arg.undigested()) });
  DefParameterType!(UndigestedDefKey, sub[_inner, _extra] {
    read_required_arg(ExpansionLevel::Off, "UndigestedDefKey")?.pack_parameters() },
  predigest => sub[arg]{ Ok(arg.undigested()) });

  // The token `\newcommand` defines: DefToken, and when its
  // braces held more after the token (`\newcommand{\two[5]}{…}`), latex.ltx:1156 `\new@command#1{\@testopt
  // {\@newcommand#1}0}` hands that rest to `\@newcommand` and `\@testopt` (:1735, `\kernel@ifnextchar[`) inserts
  // `[{0}]` unless a `[` follows the braces — so `[5]` then `[0]` read as five arguments, the first optional with default
  // 0, which the author's body takes as `#2`-`#5` (1312.5793's `\smalltwomatrix`: 90 errors, the error-limit Fatal).
  // Not `\renewcommand`/`\providecommand`: `\renew@command#1` and `\provide@command#1` hand `\new@command` their
  // argument unbraced, so it takes the command alone and `\@testopt` meets the `[n]` — plain arguments, as DefToken
  // reads them (pdflatex: `\providecommand{\com[2]}{[#1: #2]}` then `\com{RJ}{x}` prints "[RJ: x]", 1504.03761).
  DefParameterType!(LaTeXDefToken, sub[_inner, _extra] {
    let mut token_opt = read_token()?;
    while let Some(token) = token_opt
      && token.get_catcode() == Catcode::SPACE
    {
      token_opt = read_token()?;
    }
    // (brace layers stripped one by one, as DefToken does — `\newcommand{{\datanum}}{…}`, 2407.13761 — the
    // `\@testopt` step on the outermost layer's rest only)
    let mut outermost = true;
    while let Some(token) = token_opt {
      if token.get_catcode() != Catcode::BEGIN {
        break;
      }
      let mut toks: Vec<Token> = read_balanced(ExpansionLevel::Off, false, false)?
        .unlist()
        .into_iter()
        .filter(|t| !matches!(t.get_catcode(), Catcode::SPACE | Catcode::COMMENT))
        .collect();
      if toks.is_empty() {
        token_opt = None;
        break;
      }
      let head = toks.remove(0);
      if !toks.is_empty() {
        let bracket = |t: &Token| t.get_catcode() == Catcode::OTHER && t.to_string() == "[";
        if outermost && toks.first().is_some_and(bracket) {
          skip_spaces()?;
          let follows_bracket = peek_token()?.as_ref().is_some_and(bracket);
          if !follows_bracket {
            toks.extend([T_OTHER!("["), T_BEGIN!(), T_OTHER!("0"), T_END!(), T_OTHER!("]")]);
          }
        }
        unread_vec(toks);
      }
      outermost = false;
      token_opt = Some(head);
    }
    match token_opt {
      Some(t) => Ok(ArgWrap::Token(t)),
      None => {
        Error!("expected", "DefToken", "Expected a DefToken parameter, found nothing.");
        Ok(ArgWrap::None)
      }
    }
  });

  // Read a token as used when defining it, ie. it may be enclosed in braces.
  // tex.web §1215 `get_r_token` skips blanks before the token being defined
  // (Perl's `DefToken`, Base_ParameterTypes.pool.ltxml:255, does not — a
  // shared gap): `\lstMakeShortInline [opts]\n{"}` (install-latex-guide-zh-cn
  // :111, the option list wrapped over two lines) read the SPACE after `]`,
  // made the space active and every title/body space ran `\lstinline` — an
  // unbounded `\bgroup` recursion at `\maketitle`. Guard:
  // `perfect_kernel_batch56::deftoken_skips_a_leading_space`.
  DefParameterType!(DefToken, sub[_inner, _extra] {
    let mut token_opt = read_token()?;
    while let Some(token) = token_opt
      && token.get_catcode() == Catcode::SPACE
    {
      token_opt = read_token()?;
    }
    while let Some(token) = token_opt {
      if token.get_catcode() != Catcode::BEGIN { break; }
      let mut toks : Vec<Token> = read_balanced(ExpansionLevel::Off,false,false)?
        .unlist().into_iter().filter(|t| {
          let cc = t.get_catcode();
          cc != Catcode::SPACE && cc != Catcode::COMMENT
        }).collect();
      if !toks.is_empty() {
        token_opt = Some(toks.remove(0));
        if !toks.is_empty() {
          unread_vec(toks);
        }
      } else {
        token_opt = None;
      }
    }
    match token_opt {
      Some(t) => Ok(ArgWrap::Token(t)),
      None => {
        Error!("expected","DefToken",
          "Expected a DefToken parameter, found nothing.");
        Ok(ArgWrap::None)
      }
    }
  },
  predigest => sub[arg]{ Ok(arg.undigested()) });

  // Stub register for misdefinitions, to avoid a cascade of Errors.
  DefRegister!("\\lx@DUMMY@REGISTER", Tokens!());

  // Read a variable, ie. a token (after expansion) that is a writable register.
  // tex.web §1211 `prefixed_command`: after a `\global`/`\long`/`\outer` prefix TeX
  // skips spaces and `\relax` (§404) before the command; a register command itself
  // (`\advance`, `\multiply`, `\divide`, §1236-1237) reads its variable with one
  // `get_x_token`, and a `\relax` there is an error, not skipped (57ce; `\divide\relax by 2`
  // typesets "by 2", as pdflatex; KNOWN_PERL_ERRORS #390). A braced `{Variable}` is code TeX
  // executes (`\setlength#1#2{#1 #2\relax}`, latex.ltx; calc's `#3\calc@B`), so a leading
  // `\relax` there does nothing: `\setlength{\relax\mylen}{5pt}` sets it, as pdflatex (57ce
  // review). Spaces are skipped either way; TeX errs on one after an unbraced register command
  // (`\def\sp{ }\advance\sp\count1 by 5`), a leniency kept, as the prefixes are there.
  // A braced `{Variable}` (`\setlength`, `\addtolength`) hands the reader its
  // first token, so `\setlength { \paperwidth }{…}` (a0poster.cls.ltxml:41-77
  // — modernposter ×10) and xtab.sty:146/150 `\setlength{\global\ST@toadd}
  // {#1}` (every `xtabular` `\\[<len>]`: rec-thy ×20, altverse) erred
  // "A <variable> was supposed to be here" in both engines (Perl
  // Base_ParameterTypes.pool.ltxml:271 reads one token too). Guard:
  // `perfect_kernel_batch54::variable_reader_skips_spaces_and_takes_prefixes`.
  DefParameterType!(Variable, sub[_inner, _extra] {
    let mut token_opt = read_x_token(None, false, None)?;
    let mut after_prefix = false;
    while let Some(token) = token_opt {
      if token.get_catcode() == Catcode::SPACE
        || (after_prefix || in_braced_read()) && token == T_CS!("\\relax")
      {
        token_opt = read_x_token(None, false, None)?;
        continue;
      }
      if token.get_catcode().is_active_or_cs()
        && let Some(defn) = lookup_definition(&token)?
        && defn.is_prefix()
      {
        // `\global` etc.: run the prefix primitive itself (it records the
        // prefix for the assignment that follows), then read on.
        digest(Tokens!(token))?;
        after_prefix = true;
        token_opt = read_x_token(None, false, None)?;
        continue;
      }
      break;
    }
    let defn_opt = match token_opt {
      Some(ref token) => lookup_register_definition(token),
      None => None
    };
    if let Some(defn) = defn_opt {
        if defn.is_register() && !defn.is_readonly() {
          let args = defn.read_arguments()?;
          // TODO: What is this datatype ?
          // How does it fit the latexml-oxide typed interfaces for parameter types?
          // An extension seems required, also due to the Register parameter type right under.
          // Ok(Tokens!(defn_tok, defn_args))
          Ok(ArgWrap::RegisterDefinition(Box::new((token_opt.unwrap(), args))))
        } else {
          let message = s!("A <variable> was supposed to be here\n Got {:?}", token_opt);
          Error!("expected","<variable>", message);
          Ok(ArgWrap::Tokens(Tokens!()))
        }
    } else {
      let message = s!("A <variable> was supposed to be here\n Got {:?}", token_opt);
      Error!("expected","<variable>", message);
      Ok(ArgWrap::Tokens(Tokens!()))
    }
  },
  reversion => sub[args, _inner, _extra] {
    // Perl: revert Variable by getting CS + reverting register args.
    // The reversion closure receives tokens. Return them as-is.
    Ok(Tokens::new(args))
  });

  DefParameterType!(TeXFileName, sub[_inner, _extra] {
    use Catcode::*;
    skip_spaces()?;
    let mut tokens = Vec::new();
    // Fully expanded (`Some(true)`): tex.web §526 `scan_file_name` reads the
    // name with `get_x_token`, so a `\protected` macro in an `\openout`/`\input`
    // filename expands (proof-at-the-end.sty:112/127
    // `\pratendGeneratePrefixFile`); Perl's `readXToken(0)` leaves it
    // unexpanded. OXIDIZED_DESIGN_DIVERGENCES #197.
    let mut next = read_x_token(Some(false), false, Some(true))?;
    // §526 skips the blanks that expansion brings too, `\openin\r=\CSV` with a `\CSV` that opens with one (2204.08929)
    while next.is_some_and(|t| t.get_catcode() == SPACE) {
      next = read_x_token(Some(false), false, Some(true))?;
    }
    // TeX Live's braced file name (`\input{name}`, `\tex_input:D {name}`):
    // the group up to its matching `}` IS the name, spaces included, and the
    // scan stops there. It read on past the `}` until a space or control
    // sequence, expanding the next macro before the file was read:
    // texnegar-luatex.sty:17 `\tex_input:D { texnegar-ini.tex }` followed by
    // `\bool_if:NT …` (texnegar-luatex ×3; Perl Base_ParameterTypes.pool
    // .ltxml:296-307 alike, KNOWN_PERL_ERRORS #256). The braces stay on the
    // name, as before: `\input` strips them and auto-loads LaTeX.pool from them
    // (TeX_FileIO.pool.ltxml:164-169). The group expands as `\edef` does (a
    // `\protected` macro is kept), as TeX Live's braced scan does. An unclosed `{`
    // runs to the end of the input, as it does in pdflatex. Guard:
    // `perfect_kernel_batch56::braced_file_name_stops_at_its_brace`.
    if let Some(open) = next.take_if(|t| t.get_catcode() == BEGIN) {
      tokens.push(open);
      let mut depth = 1usize;
      while let Some(token) = read_x_token(Some(false), false, None)? {
        check_token_list(tokens.len())?;
        match token.get_catcode() {
          BEGIN => depth += 1,
          END => {
            depth -= 1;
            if depth == 0 {
              tokens.push(token);
              break;
            }
          },
          _ => {},
        }
        tokens.push(token);
      }
    }
    // TeX Live's quotes (tex.ch `more_name`) are no part of the name, a space between them is (2611.36126)
    let mut quoted = false;
    while let Some(token) = next {
      let cc = token.get_catcode();
      if token == T_OTHER!("\"") {
        quoted = !quoted;
        next = read_x_token(Some(false), false, Some(true))?;
        continue;
      }
      if matches!(cc, EOL | COMMENT | CS) || (cc == SPACE && !quoted) {
        if matches!(cc, CS) {
          unread_one(token);
        }
        break
      }
      tokens.push(token);
      check_token_list(tokens.len())?;
      next = read_x_token(Some(false), false, Some(true))?;
    }
    tokens
  });

  DefPrimitive!("\\ltx@loadpool {}", sub[(name)] {
    LoadPool!(&name.to_string());
  });

  // Strict translation of Perl Base_ParameterTypes.pool.ltxml L309-322:
  //   sub {
  //     my ($gullet)   = @_;
  //     my $arg_string = ToString($gullet->readArg);
  //     my @dirs       = ();
  //     for my $dir (split(/,|\\par|\n+/, $arg_string)) {
  //       $dir =~ s/^\s+//; $dir =~ s/\s+$//;
  //       next unless $dir;
  //       while ($dir =~ s/^\s*\{([^\}]*)\}//) {
  //         push @dirs, $1 if $1; }
  //       push @dirs, $dir if $dir; }
  //     LaTeXML::Core::Array->new(...);  };
  //
  // Accepts both `\graphicspath{dir}` and `\graphicspath{{dir1}{dir2}}`.
  // Rust output: the directories joined by `,`, which no directory holds (the split above): the argument reaches the
  // `\graphicspath` constructor digested, where the braces of `{dir1}{dir2}` are gone and the entries ran together
  // (`{nonexist/}{figs/}` read as one "nonexist/figs/", 2608.21961).
  // Semiverbatim catcodes prevent `_`, `/`, `#` in path names from
  // tokenizing as SUB/ACTIVE.
  DefParameterType!(DirectoryList, sub[_inner, _extra] {
    use std::sync::LazyLock;
    use regex::Regex;
    static SPLIT_RE: LazyLock<Regex> =
      LazyLock::new(|| Regex::new(r",|\\par|\n+").unwrap());
    static TRIM_LEAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s+").unwrap());
    static TRIM_TAIL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+$").unwrap());
    static STRIP_BRACE: LazyLock<Regex> =
      LazyLock::new(|| Regex::new(r"^\s*\{([^\}]*)\}").unwrap());

    let arg = read_required_arg(ExpansionLevel::Off, "DirectoryList")?;
    let arg_string = arg.untex();
    let mut dirs: Vec<String> = Vec::new();
    for entry in SPLIT_RE.split(&arg_string) {
      let mut dir = TRIM_LEAD.replace(entry, "").into_owned();
      dir = TRIM_TAIL.replace(&dir, "").into_owned();
      if dir.is_empty() {
        continue;
      }
      // Iteratively strip `^\s*\{([^\}]*)\}` sub-groups, pushing the
      // captured content (Perl `push @dirs, $1 if $1`).
      while let Some(caps) = STRIP_BRACE.captures(&dir) {
        let whole = caps.get(0).unwrap().as_str().to_string();
        let inner = caps.get(1).unwrap().as_str().to_string();
        if !inner.is_empty() {
          dirs.push(inner);
        }
        dir = dir[whole.len()..].to_string();
      }
      if !dir.is_empty() {
        dirs.push(dir);
      }
    }
    // Emit `dir1,dir2,...` as Tokens (consumed by \graphicspath).
    let mut collected: Vec<Token> = Vec::new();
    for (k, d) in dirs.iter().enumerate() {
      if k > 0 {
        collected.push(T_OTHER!(","));
      }
      for c in d.chars() {
        collected.push(T_OTHER!(&c.to_string()));
      }
    }
    Tokens::new(collected)
  },
  // Treat as semiverbatim for tokenization-sensitive chars: _ / # & $ ~ ^ % @.
  semiverbatim => Some(Vec::new()));

  // This reads a Box as needed by \raise, \lower, \moveleft, \moveright.
  //
  // Strict translation of Perl Base_ParameterTypes.pool.ltxml L327-337:
  //   DefParameterType('MoveableBox', sub {
  //       my ($gullet) = @_;
  //       $gullet->skipSpaces;
  //       my ($box, @stuff) = $STATE->getStomach->invokeToken($gullet->readXToken);
  //       if (!$box) {
  //         Error('expected', '<box>', $gullet,
  //               "A <box> was supposed to be here", "Got " . Stringify($box));
  //         $box = Box(); }                # ← empty-box fallback
  //   ###  && $box->isa('LaTeXML::Core::Whatsit')
  //   ###  && ($box->getDefinition->getCSName =~ /^(\\hbox|\\vbox||\\vtop)$/);
  //       $box; });
  //
  // The CS-name check (hbox/vbox/vtop) is COMMENTED OUT in Perl —
  // any digested first-element is accepted. On the empty-result branch
  // Perl substitutes `Box()` (an empty box) so the caller of
  // `\raise <Dim> <MoveableBox>` always receives a defined box value.
  //
  // Previously Rust (a) ran the commented-out CS-name check as live
  // code (mis-rejecting `\begin{minipage}`, picture overlays, etc.)
  // and (b) returned None on the empty branch (caller sees no value
  // where Perl sees an empty Box). Caught on 1812.04267 (xy-pic
  // content wrapped in \begin{minipage}: 3× spurious "expected:<box>"
  // where Perl is clean).
  DefParameterType!(MoveableBox, sub[_inner, _extra] {
    // TeX's `<box>` argument scanner accepts `<filler>` prefix
    // (TeXbook p. 270, TeX-the-program §403 `scan_filler`): spaces
    // AND `\relax`-meaning tokens. The LaTeX kernel's robust-command
    // convention (`\DeclareRobustCommand`) expands `\rlap{x}` to
    // `\protect\rlap {x}`, where `\protect` is `\let` to `\relax` at
    // typesetting time. A one-token-only read here returns
    // `\protect`/`\relax`, predigest invokes it as a no-op, leaving
    // the actual `\rlap ` (with space) and its argument unread — and
    // `expected:<box>` fires spuriously.
    //
    // Skip leading `\relax`-equivalents (resolving `\let` chains) so
    // the reader lands on the box-producing token. Perl
    // `Base_ParameterTypes.pool.ltxml:327-337` doesn't yet do this —
    // anticipates the same upcoming Perl PR class as the `mode =>`
    // machinery work.
    //
    // Driver: astro-ph0004263, lsim.tex repro:
    //   `\def\lsim{\hbox{\raise.35ex\rlap{$<$}\lower.6ex\hbox{$\sim$}\ }}`
    // — `\rlap{$<$}` after `\raise.35ex` previously hit the
    // `expected:<box>` cascade. pdflatex handles this cleanly.
    skip_spaces()?;
    let mut result: Tokens = Tokens!();
    loop {
      let Some(xtoken) = read_x_token(None, false, None)? else {
        break;
      };
      // Treat as filler iff the token's meaning is x-equal to `\relax`
      // (covers `\let\protect=\relax`, which `let_i` stores by copying
      // `\relax`'s Primitive into `\protect`'s meaning slot — so
      // `lookup_meaning(\protect)` is the Primitive, not a Stored::Token).
      let is_filler = xtoken.get_catcode() == Catcode::CS
        && x_equals(&xtoken, &T_CS!("\\relax"));
      if is_filler {
        skip_spaces()?;
        continue;
      }
      result = Tokens!(xtoken);
      break;
    }
    result
  }, predigest => sub[arg] {
    let token = arg.unlist().remove(0);
    // R35.A: hard depth cap on MoveableBox::predigest recursion.
    // Witness math0102089 (plain-TeX `\picture`/`\put` inside
    // `$$\displaylines{...}$$`) recurses through this closure
    // unboundedly via mutual recursion with predigest_box_contents
    // (see backtrace via `LATEXML_DEBUG_MEMBUDGET=1`). The wp5/canvas3
    // corpus shows real documents stay well below 50 levels of
    // \raise/\lower nesting; 1000 is the safety cap.
    std::thread_local! {
      static MOVEABLE_BOX_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }
    let depth = MOVEABLE_BOX_DEPTH.with(|d| { let v = d.get() + 1; d.set(v); v });
    if depth > 1000 {
      MOVEABLE_BOX_DEPTH.with(|d| d.set(0));
      let message = s!("Recursion depth exceeded in MoveableBox::predigest \
        (limit 1000). Likely runaway in `\\raise`/`\\lower`/`\\move`/\
        picture-mode `\\hbox\\bgroup…\\egroup` chain.");
      fatal!(Timeout, MemoryBudget, message);
    }
    let result = invoke_token(&token);
    MOVEABLE_BOX_DEPTH.with(|d| d.set(d.get() - 1));
    let mut stuff = result?;
    if !stuff.is_empty() {
      // Perl: `($box, @stuff) = invokeToken(...)` — first element is the box.
      Some(stuff.remove(0))
    } else {
      // Empty result. In TeX, fetching an UNSET (void) box register via
      // `\box`/`\copy`/`\lastbox` yields a VOID box — a perfectly valid box
      // operand for `\raise`/`\lower` (TeXbook p.388: a void box register is
      // still a box). The LaTeX kernel exploits this: `\raise1pt\copy\strutbox`
      // is standard, and a box register can be void when it is copied (a class's
      // own strut box before its first `\setbox`). Only ERROR when the operand
      // was NOT a box producer at all (e.g. `\raise1pt X`). Otherwise substitute
      // a void box silently — matching real TeX, and crucially avoiding a
      // per-cell `expected:<box>` cascade when such an op sits in a `\halign`
      // column template (witness 1907.04219: `\halign{...\raise1pt\copy\strutbox
      // \lower1pt\copy\strutbox...}` × ~50 rows → 100+ errors → FATAL_3 abort,
      // where Perl completes; both engines share the spurious error, real TeX
      // emits none — see docs/parity/KNOWN_PERL_ERRORS.md).
      // By MEANING, not spelling (tex.web §1084 box specs `\box`, `\copy`,
      // `\lastbox`, `\vsplit`): expl3's `\box_use:N` is `\cs_new_eq:NN` to
      // `\tex_copy:D` = `\copy` (expl3-code.tex:30507), and l3coffins raises
      // it over a void coffin box (`\box_move_up:nn`, :34575 — asmejour.cls
      // :1388-1404's author block, deposited by 56gj).
      let is_box_register_op = token.get_catcode() == Catcode::CS
        && ["\\box", "\\copy", "\\lastbox", "\\vsplit"]
          .iter()
          .any(|op| x_equals(&token, &T_CS!(*op)));
      if !is_box_register_op {
        let message = s!("A <box> was supposed to be here.\nGot none.");
        Error!("expected","<box>", message);
      }
      Some(Digested::from(Tbox::default()))
    }
  });

  // Read a parenthesis delimited argument.
  // Note that this does NOT balance () within the argument.
  DefParameterType!(BalancedParen, sub[_inner, _extra] {
    let tok_opt = read_x_token(None,false, None)?;
    let is_paren = match tok_opt {
      Some(ref t) => t.with_str(|ts| ts == "("),
      _ => false
    };
    if is_paren {
      read_until(&Tokens!(T_OTHER!(")"))).map(Some)
    } else {
      if let Some(tok) = tok_opt {
        unread_one(tok);
      }
      Ok(None)
    }
  },
  reversion => sub[args, _inner, _extra] {
    Ok(Tokens!(
      T_OTHER!("("), Tokens::new(args).revert(), T_OTHER!(")")
    ))
  });

  // Read a digested argument, digesting as it is being read.
  // The usual macro parameter (generally written as {}) gets tokenized and digested
  // in separate stages, w/o recognizing any special macros or catcode changes within (eg. \url).
  // Rarely, you need a parameter that gets digested AS IT'S READ until ending }.
  // Note that this also recognizes args as \bgroup ... \engroup
  // It is useful when the content would usually need to have been \protect'd
  // in order to correctly deal with catcodes.
  // BEWARE: This is NOT a shorthand for a simple digested {}!

  // Perl PR#2596: TeXDelimiter parameter type for \big, \bigl, etc. (Perl's serves \left/\right too).
  // Reads a balanced {}-arg via read_arg, reverts WITHOUT braces.
  //
  // INCOMPLETE vs Perl TeX_Math.pool.ltxml:709 — see docs/parity/WISDOM.md #41. Current impl works for
  // \big/\Big/\bigg/\Bigg (math_common.rs) and, since 57j, revsymb's \biglb family (revsymb_sty.rs). The size \langle
  // and \{ lost after \big was not this reader: they were DefMath constructors reading their font at construction,
  // boxes since 57n (`MathPrimitiveOptions::has_complex_option`).
  //
  // \left/\middle/\right no longer use it (65d, OXIDIZED_DESIGN #530): `DelimiterToken` above scans as tex.web §1160
  // does, which closes both gaps for them — the single-X-token read is §1160's `get_x_token` loop, and `\delimiter`'s
  // number is scanned at the token level (`delim_num`), so Perl's `undigested => 1` invoke is not needed (witness
  // tests/parse/parens.tex:43 `\left\delimiter"426830A`, byte-identical). For this reader the gaps remain:
  //   - Reader shape (2 branches missing): single-X-token read instead of read_arg,
  //     and BEGIN-unwrap-and-re-read. (The third, `.`/undef → \lx@delimiterdot,
  //     IS implemented below — the None / END / "." arms — plus an END-peek
  //     fallback Perl does not have, witness arXiv:1207.4709. Corrected 2026-07-20.)
  //   - Architectural `undigested=>1`: ArgWrap has no Digested variant and Parameter has no
  //     `undigested: bool` flag; closing this needs latexml_core changes.
  DefParameterType!(TeXDelimiter, sub[_inner, _extra] {
    skip_filler()?;
    // Peek at the next token. If it's END (catcode 2) or EOF,
    // do NOT consume — leave it for the surrounding scope to handle.
    // Otherwise the `}` closing the enclosing group would be eaten
    // here, producing an unbalanced math env. Witness arXiv:1207.4709
    // (paper invokes `\smalltwomatrix{B}{x}{}{t}\big|...` with only 4
    // brace-groups — `\big` is read as the 5th arg; the body then
    // expands to `{... {\big} ...}` and our `\big` consumes the `}`).
    // Perl's TeX_Math.pool.ltxml:709 uses readXToken (peek-like) and
    // falls back to `\lx@delimiterdot` on undef/`.` — matching its
    // tolerance here.
    let peeked = read_token()?;
    match peeked {
      None => Ok(Tokens!(T_CS!("\\lx@delimiterdot"))),
      Some(tok) if tok.get_catcode() == Catcode::END => {
        unread_one(tok);
        Ok(Tokens!(T_CS!("\\lx@delimiterdot")))
      },
      Some(tok) if tok.get_catcode() == Catcode::OTHER
                   && tok.text == pin(".") =>
      {
        Ok(Tokens!(T_CS!("\\lx@delimiterdot")))
      },
      // A braced argument loses its braces and is not expanded, as in Perl: a `\substack` in it, expanded as in an
      // `\edef`, lost its rows in a cell (1912.07640).
      Some(tok) => {
        let braced = tok.get_catcode() == Catcode::BEGIN;
        unread_one(tok);
        read_arg(if braced { ExpansionLevel::Off } else { ExpansionLevel::Partial })
      },
    }
  },
  // A one-token delimiter is a delimiter (`\big#1` is `\left#1`, tex.web §1160 — `stomach::digest_as_delimiter`): a
  // math-active `(` is the parenthesis, not its active meaning, which in the auto-sized-parentheses idiom is `\left(`
  // and lost the `)` of `\bigl( x \bigr)` (2609.40266's preamble). A longer group digests as written.
  predigest => sub[arg] {
    let one_token = match &arg {
      ArgWrap::Token(_) => true,
      ArgWrap::Tokens(tokens) => tokens.unlist_ref().len() == 1,
      _ => false,
    };
    let digested = if one_token {
      digest_as_delimiter(|| arg.be_digested())?
    } else {
      arg.be_digested()?
    };
    Ok(Some(digested))
  },
  digested_reversion => sub[arg] {
    // Revert without adding braces (unlike {} parameter)
    let toks = arg.revert()?;
    // Strip outer braces if present from the reversion
    let list = toks.unlist_ref();
    if list.len() >= 2
      && list.first().map(|t| t.get_catcode()) == Some(Catcode::BEGIN)
      && list.last().map(|t| t.get_catcode()) == Some(Catcode::END)
    {
      // Return inner content without braces
      let inner: Vec<Token> = list[1..list.len()-1].to_vec();
      Ok(Tokens::from(inner))
    } else {
      Ok(toks)
    }
  });

  DefParameterType!(Digested, sub[_inner, _extra] {
      skip_spaces()?;
      Ok(Tokens!())
    },
    predigest => sub[_arg] { digest_live_argument()? },
    reversion => sub[args,_inner,_extra] {
      Ok(Tokens!(T_BEGIN!(), Tokens::new(args).revert(), T_END!())) }
  );

  // A variation: Digest until we encounter a given token!
  // Perl: Base_ParameterTypes.pool.ltxml L384-394
  DefParameterType!(DigestUntil, sub[_inner, _extra] {
      skip_spaces()?;
      Ok(Tokens!())
    },
    predigest => sub[_arg, extra] {
      let ismath = lookup_bool_sym(pin!("IN_MATH"));
      // Perl: ($until) = $until->unlist — first token of the extra Tokens.
      let until = extra.first()
        .and_then(|toks| toks.unlist_ref().first().cloned());
      let mut list = digest_next_body(until)?;
      list.retain(|tbox| !tbox.is_comment());
      let mut digested = List::new(list);
      digested.mode = if ismath { Some(TexMode::Math) } else { Some(TexMode::Text) };
      digested
    },
    reversion => sub[args, _inner, _extra] {
      Ok(Tokens!(T_BEGIN!(), Tokens::new(args).revert(), T_END!()))
    }
  );

  // Reads until the current group has ended.
  // This is useful for environment-like constructs,
  // particularly alignments (which may or may not be actual environments),
  // but which need special treatment of some of their content
  // as the expansion is carried out.
  DefParameterType!(DigestedBody, sub[__inner, _extra] {
      Ok(Tokens!()) // all done in predigestion
    },
    predigest => {
      let ismath   = lookup_bool_sym(pin!("IN_MATH"));
      let mut list     = digest_next_body(None)?;
      // In most (all?) cases, we're really looking for a single Whatsit here...
      list.retain(|tbox| !tbox.is_comment());
      let mut digested = List::new(list);
      digested.mode = if ismath { Some(TexMode::Math) } else { Some(TexMode::Text) };
      digested
    }
  );

  // In addition to the standard TeX Dimension, there are various LaTeX constructs
  // (particularly, the LaTeX picture environment, and the various pstricks packages)
  // that take a different sort of length.  They differ in two ways.
  //   (1) They do not accept a comma as decimal separator
  //      (they generally use it to separate coordinates), and
  //   (2) They accept a plain float which is scaled against a Dimension register.
  //      Actually, there are two subcases:
  //     (a) picture accepts a float, which is scaled against \unitlength
  //     (b) pstricks accepts a float, and optionally a unit,
  //        If the unit is omitted, it is relative to \psxunit or \psyunit.
  // How to capture these ?
  //DefParameterType!(Length, sub {
  ////   my($gullet,$unit)=@_;

  // CommaList expects something like {item1,item2,...}; items may be
  // `{balanced}` groups or plain token runs. Perl returns a
  // `LaTeXML::Core::Array`; Rust has no Array type and follows the
  // `DirectoryList` convention — emit a token stream where each item
  // is wrapped in its own `{...}`.
  //
  // Perl supports a parameterised form `CommaList:Type` (e.g.
  // `CommaList:Number`) where each item is re-parsed through `Type`'s
  // own reader (`$typedef->reparseArgument`). When the parameter is
  // declared as `CommaList:Number`, `inner` carries the parsed
  // `Number` Parameter; we route each item through
  // `inner.reparse_argument(...)` and emit the reverted form so the
  // result is canonical-shape tokens of the typed value. Untyped
  // `CommaList` (no `inner`) keeps the original brace-delimit form.
  DefParameterType!(CommaList, sub[inner, _extra] {
    skip_spaces()?;
    // Phase 1: gather items as raw Tokens (one Tokens per comma-
    // separated piece). Done in a single pass to mirror the Perl
    // gullet-reader logic; the typed-reparse step happens after.
    let mut items: Vec<Tokens> = Vec::new();
    if if_next(T_BEGIN!())? {
      read_token()?; // consume outer `{`
      let mut current: Vec<Token> = Vec::new();
      let comma = T_OTHER!(",");
      while let Some(token) = read_token()? {
        let cc = token.get_catcode();
        if cc == Catcode::END {
          items.push(Tokens::new(std::mem::take(&mut current)));
          break;
        } else if token == comma {
          items.push(Tokens::new(std::mem::take(&mut current)));
        } else if cc == Catcode::BEGIN {
          // Nested `{balanced}` — preserve brace wrapping.
          current.push(token);
          let balanced = read_balanced(ExpansionLevel::Off, false, false)?;
          current.extend(balanced.unlist());
          current.push(T_END!());
        } else {
          current.push(token);
        }
      }
    } else if let Some(token) = read_token()? {
      // No outer brace — read a single token as the sole item.
      items.push(Tokens::new(vec![token]));
    }
    // Phase 2: if a typed form was declared, reparse each item via
    // the inner type's reader (`Perl reparseArgument` parity). The
    // reverted form is emitted so the downstream callsite sees
    // canonical tokens of the typed value.
    let mut collected: Vec<Token> = Vec::new();
    if let Some(inner_ps) = inner {
      for item in items {
        let reparsed = inner_ps.reparse_argument(ArgWrap::Tokens(item))?;
        collected.push(T_BEGIN!());
        for wrap in reparsed {
          collected.extend(wrap.revert()?.unlist());
        }
        collected.push(T_END!());
      }
    } else {
      for item in items {
        collected.push(T_BEGIN!());
        collected.extend(item.unlist());
        collected.push(T_END!());
      }
    }
    Tokens::new(collected)
  });

  // Support for Key / Value arguments.
  // The very basic form is
  //   RequiredKeyVals: $keyset
  //   OptionalKeyVals: $keyset
  // to parse Key-Value pairs from a given keyset (see the 'keyval' package
  // documentation for more information). These types of KeyVal
  // parameters will return a LaTeXML::Core::KeyVals object, which can then be
  // used to access the values of the individual items.
  // The difference between the two forms is that RequiredKeyVals expects a set of
  // key-value pairs wrapped in T_BEGIN T_END, where as OptionalKeyVals optionally
  // expects a set of KeyValue pairs wrapped in T_OTHER('[') T_OTHER(']')
  //
  // Several extension of the keyval package exist, the most common one we support
  // is the xkeyval package. This introduces further variations on the keyval
  // arguments parsing, in particular it allows to read keys from more than one
  // keyset at once. These can be specified by giving comma-separated values in
  // the keyset argument. By default, a key will only be set in the **first**
  // keyset it occurs in. By using
  //   RequiredKeyVals+: $keysets
  //   OptionalKeyVals+: $keysets
  // the key will be set in all keysets instead.
  //
  // All keys to be parsed with these arguments should be declared using
  // DefKeyVal in LaTeXML::Package. By default, an error is thrown if an unknown
  // key is encountered. To surpress this behaviour, and instead store all
  // undefined keys, use
  //   RequiredKeyVals*: $keysets
  //   OptionalKeyVals*: $keysets
  // instead. The '*' and '+' modifiers can be combined by using:
  //   RequiredKeyVals*+: $keysets
  //   OptionalKeyVals*+: $keysets
  //
  // Furthermore, the xkeyval package supports giving prefixes to keys,
  //   RequiredKeyVals[*][+]: $prefix|$keysets
  //   OptionalKeyVals[*][+]: $prefix|$keysets
  //
  // Finally, it is possible to specify specific keys to skip when digesting the
  // object. This can be achieved using comma-separated key values in
  //   RequiredKeyVals[*][+]: $prefix|$keysets|$skip
  //   OptionalKeyVals[*][+]: $prefix|$keysets|$skip
  //
  // A value ends at a second `=`, as for `\setkeys`. A reader that keeps all after the first (`\kvsetkeys`, or a command
  // of our own whose values may hold one) takes
  //   RequiredKeyValsWhole: $keyset
  //   OptionalKeyValsWhole: $keyset

  pub fn required_key_vals(
    star: bool,
    plus: bool,
    whole: bool,
    _inner: Option<&Parameters>,
    extra: &[Tokens],
  ) -> Result<KeyVals> {
    // Skip whitespace between this arg and the previous one. TeX-style
    // parameter matching `#1#2{...}` skips spaces before each `{`-delimited
    // group; our `RequiredKeyVals` parameter type checks `if_next(T_BEGIN)`
    // directly, so without an explicit skip it errors on user input like
    //   \newglossaryentry{RIS}\n{ name={...}, ... }
    // (\n + indentation between args[0] and args[1]). Driver: 2203.11854
    // R=1 → R=0 — Perl raw-loads glossaries.sty so `\newglossaryentry` is
    // a 2-arg `\newcommand` whose TeX matching handles this natively.
    skip_spaces()?;
    if if_next(T_BEGIN!())? {
      let mut extra_iter = extra.iter();
      // subtle!!! The first extra is the prefix, according to the Perl use.
      let prefix = extra_iter.next().map(ToString::to_string);
      // TODO: is the last extra field actually a "skip" ? Example?
      let keysets = extra_iter.map(ToString::to_string).collect();
      keyvals_aux(Some(T_END!()), KVSpec {
        star,
        plus,
        whole,
        prefix,
        keysets,
        ..KVSpec::default()
      })
    } else {
      // Perl-faithful lowercase category — matches Base_ParameterTypes.pool.ltxml
      // `Error('expected', '{', $gullet, "Missing keyval arguments")`. The
      // engine convention is lowercase categories throughout.
      Error!("expected", "{", "Missing keyval arguments");
      Ok(KeyVals::default())
    }
  }

  DefParameterType!(RequiredKeyVals, sub[inner, extra] {
    required_key_vals(false, false, false, inner, extra)
  },
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_BEGIN!(), Tokens::new(arg).revert(), T_END!()))
  });
  DefParameterType!(RequiredKeyValsStar, sub[inner, extra] {
    required_key_vals(true, false, false, inner, extra)
  },
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_BEGIN!(), Tokens::new(arg).revert(), T_END!()))
  });
  DefParameterType!(RequiredKeyValsPlus, sub[inner, extra] {
    required_key_vals(false, true, false, inner, extra)
  },
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_BEGIN!(), Tokens::new(arg).revert(), T_END!()))
  });
  DefParameterType!(RequiredKeyValsStarPlus, sub[inner, extra] {
    required_key_vals(true, true, false, inner, extra)
  }, reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_BEGIN!(), Tokens::new(arg).revert(), T_END!()))
  });
  DefParameterType!(RequiredKeyValsWhole, sub[inner, extra] {
    required_key_vals(false, false, true, inner, extra)
  }, reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_BEGIN!(), Tokens::new(arg).revert(), T_END!()))
  });

  pub fn optional_key_vals(
    star: bool,
    plus: bool,
    whole: bool,
    _inner: Option<&Parameters>,
    extra: &[Tokens],
  ) -> Result<Option<KeyVals>> {
    if if_next(T_OTHER!("["))? {
      let mut extra_iter = extra.iter();
      // subtle!!! The first extra is the prefix, according to the Perl use.
      let prefix = extra_iter.next().map(ToString::to_string);
      // TODO: is the last extra field actually a "skip" ? Example?
      let keysets = extra_iter.map(ToString::to_string).collect();
      let kvs: KeyVals = keyvals_aux(Some(T_OTHER!("]")), KVSpec {
        star,
        plus,
        whole,
        prefix,
        keysets,
        ..KVSpec::default()
      })?;
      Ok(Some(kvs))
    } else {
      Ok(None)
    }
  }

  DefParameterType!(OptionalKeyVals, sub[inner, extra] {
    optional_key_vals(false, false, false, inner, extra)
  }, optional=>true,
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_OTHER!("["), Tokens::new(arg).revert(), T_OTHER!("]")))
  });
  DefParameterType!(OptionalKeyValsStar, sub[inner, extra] {
    optional_key_vals(true, false, false, inner, extra)
  }, optional=>true,
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_OTHER!("["), Tokens::new(arg).revert(), T_OTHER!("]")))
  });
  DefParameterType!(OptionalKeyValsPlus, sub[inner, extra] {
    optional_key_vals(false, true, false, inner, extra)
  }, optional=>true,
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_OTHER!("["), Tokens::new(arg).revert(), T_OTHER!("]")))
  });
  DefParameterType!(OptionalKeyValsPlusStar, sub[inner, extra] {
    optional_key_vals(true, true, false, inner, extra)
  }, optional=>true,
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_OTHER!("["), Tokens::new(arg).revert(), T_OTHER!("]")))
  });
  DefParameterType!(OptionalKeyValsWhole, sub[inner, extra] {
    optional_key_vals(false, false, true, inner, extra)
  }, optional=>true,
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_OTHER!("["), Tokens::new(arg).revert(), T_OTHER!("]")))
  });

  // Not sure that this is the most elegant solution, but...
  // What I'd really like are some sort of parameter modifiers, mathstyle, font... until...?
  DefParameterType!(DisplayStyle, sub[_inner, _extra] {
    read_required_arg(ExpansionLevel::Off, "DisplayStyle") },
  before_digest => {
    begin_style_argument();
    MergeFont!(mathstyle => "display");
  },
  after_digest => { end_style_argument()?; },
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_BEGIN!(), Tokens::new(arg).revert(), T_END!()))
  });
  DefParameterType!(TextStyle, sub[_inner, _extra] {
    read_required_arg(ExpansionLevel::Off, "TextStyle") },
  before_digest => {
    begin_style_argument();
    MergeFont!(mathstyle => "text");
  },
  after_digest => { end_style_argument()?; },
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_BEGIN!(), Tokens::new(arg).revert(), T_END!()))
  });
  DefParameterType!(ScriptStyle, sub[_inner, _extra] {
    read_required_arg(ExpansionLevel::Off, "ScriptStyle") },
  before_digest => {
    begin_style_argument();
    MergeFont!(mathstyle => "script");
  },
  after_digest => { end_style_argument()?; },
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_BEGIN!(), Tokens::new(arg).revert(), T_END!()))
  });
  // Perl: Base_ParameterTypes.pool.ltxml L586-593
  DefParameterType!(ScriptscriptStyle,
    sub[_inner, _extra] { read_required_arg(ExpansionLevel::Off, "ScriptscriptStyle") },
  before_digest => {
    begin_style_argument();
    MergeFont!(mathstyle => "scriptscript");
  },
  after_digest => { end_style_argument()?; },
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_BEGIN!(), Tokens::new(arg).revert(), T_END!()))
  });
  // # Perverse naming convention: not script style, but in the style of a script relative to
  // current.
  DefParameterType!(InScriptStyle, sub[_inner, _extra] {
    read_required_arg(ExpansionLevel::Off, "InScriptStyle") },
  before_digest => {
    bgroup();
    mark_argument_group();
    MergeFont!(scripted => true);
  },
  after_digest => { egroup()?; },
  reversion => sub[arg, _inner, _extra] {
      Ok(Tokens!(T_BEGIN!(), Tokens::new(arg).revert(), T_END!()))
  });
  // # NOTE: the various parameter features don't combine easily!!
  // # I need a ScriptStyleUntil for \root!!!
  // # I also need to redo fractions using these new types....
  DefParameterType!(OptionalInScriptStyle, sub[_inner, _extra] {
    read_optional(None)
  },
  before_digest => {
    bgroup();
    mark_argument_group();
    MergeFont!(scripted => true);
  },
  after_digest => {
    egroup()?;
  },
  optional => true,
  reversion => sub[arg,_inner,_extra] {
    if arg.is_empty() { Ok(Tokens!()) }
    else {
      let mut tks = vec![T_OTHER!("[")];
      tks.extend(arg.into_iter().map(|t| t.revert()));
      tks.push(T_OTHER!("]"));
      Ok(Tokens::new(tks))
    }
  });
  DefParameterType!(InFractionStyle, sub[_inner, _extra] {
    read_required_arg(ExpansionLevel::Off, "InFractionStyle")
  },
  before_digest => {
    begin_style_argument();
    MergeFont!(fraction => true);
  },
  after_digest => { end_style_argument()?; },
  reversion => sub[arg,_inner,_extra] {
    let mut reverted = vec![T_BEGIN!()];
    reverted.extend(arg.into_iter().map(Token::revert));
    reverted.push(T_END!());
    Ok(Tokens::new(reverted))
  });
});

/// The token a math field starts with, as `scan_math` reads it (tex.web §1151, §404): [`read_non_blank_non_relax`], but
/// an undefined command stays, so the accent holds its `<ltx:ERROR>` and not the next symbol.
pub(crate) fn read_field_start() -> Result<Option<Token>> {
  while let Some(token) = read_x_token(Some(false), false, Some(true))? {
    if !is_space_or_implicit_space(&token)
      && !token.defined_as(&TOKEN_RELAX)
      && !token.is_noexpand_family()
    {
      return Ok(Some(token));
    }
  }
  Ok(None)
}

/// The `Digested` argument: the next command, or the material of the next `{…}` digested as it is read, so a cell's end
/// in it is met.
pub(crate) fn digest_live_argument() -> Result<List> {
  let ismath = lookup_bool_sym(pin!("IN_MATH"));
  let mut list = Vec::new();
  if let Some(token) = read_field_start()? {
    if token.get_catcode() == Catcode::BEGIN {
      digest(token)?;
      list.extend(digest_next_body(None)?);
      list.pop();
    } else {
      list = invoke_token(&token)?;
    }
  }

  list.retain(|tbox| !matches!(tbox.data(), DigestedData::Comment(_)));
  let mode = Some(if ismath { TexMode::Math } else { TexMode::Text });
  // (Perl's `List(@list)`: with the last box's font, by which a formula is measured with its spaces, `\hat{a+b}`)
  Ok(List { mode, ..List::new(list) })
}
