use crate::{engine::latex_constructs_rust_only::environment_name, prelude::*};

mod join;

/// A token list as etoolbox's `\patchcmd` writes it out (etoolbox.sty:1358-1371): a macro's body as `\meaning`
/// prints it (`params_doubled`: a nested parameter `##`), the search and replacement texts as `\detokenize` prints
/// them with `#` an other character (:1355). A control sequence whose name is a word (or a letter or `@`, which the
/// rescan under `\makeatletter`, :1376-1382, reads as letters) is followed by a space (tex.web §262 `print_cs`), so the text
/// rescans to the same tokens whatever follows it.
fn etb_patch_text(tokens: &Tokens, params_doubled: bool) -> String {
  let mut out = String::new();
  for t in tokens.unlist_ref() {
    match t.get_catcode() {
      Catcode::COMMENT => {},
      Catcode::CS => t.with_str(|text| {
        let name = text.strip_prefix('\\').unwrap_or(text);
        out.push('\\');
        out.push_str(name);
        let mut chars = name.chars();
        let word = match (chars.next(), chars.next()) {
          (Some(_), Some(_)) => true,
          (Some(c), None) => c.is_alphabetic() || c == '@',
          _ => false,
        };
        if word {
          out.push(' ');
        }
      }),
      Catcode::PARAM => t.with_str(|text| {
        out.push_str(text);
        if params_doubled {
          out.push_str(text);
        }
      }),
      // A space token is one space in `\meaning`, whatever its source text (a line end keeps `\n`): review rev78p.
      Catcode::SPACE => out.push(' '),
      Catcode::ARG => {
        out.push('#');
        t.with_str(|text| out.push_str(text));
      },
      _ => t.with_str(|text| out.push_str(text)),
    }
  }
  out
}

/// The record that a `\patchcmd` looked for `search` in `cs`, for `\ifpatchable` (`\etb@ifpattern`).
fn patch_tried_key(cs: &Token, search: &Tokens) -> String {
  s!("lx@etb@tried:{cs}:{}", etb_patch_text(search, false))
}

/// A macro's body rescanned as etoolbox rescans it, in `\def\etb@resrvda<params>{<body>}` (etoolbox.sty:1219-1234
/// `\etb@ifscanable`, :1358-1382 the rebuild): read after the `{`, a leading or trailing space stays a space token.
/// `None` when the text does not read back inside its braces (a `%` of the body comments out the `}`). `newline` is
/// `\newlinechar`: -1 in the test, the document's in the rebuild, where LaTeX's `^^J` so leaves the text.
fn etb_rescan_body(text: &str, newline: Option<char>) -> Option<Tokens> {
  let wrapped = mouth::rescan_at_letter(TeXString::assembled(s!("{{{text}}}")), newline);
  let tokens = wrapped.unlist_ref();
  let mut depth = 0usize;
  for (i, t) in tokens.iter().enumerate() {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => {
        depth = depth.checked_sub(1)?;
        if depth == 0 && i + 1 < tokens.len() {
          return None;
        }
      },
      _ if depth == 0 => return None,
      _ => {},
    }
  }
  (depth == 0 && tokens.len() >= 2).then(|| Tokens::new(tokens[1..tokens.len() - 1].to_vec()))
}

/// The `\N␣` holding a robust command's binding once a hook has made `cs` a macro over it, `…\protect \N␣…`
/// (`\lx@etb@robustmacro`, OXIDIZED_DESIGN_DIVERGENCES #1221).
pub(crate) fn hooked_robust_inner(cs: &Token) -> Option<Token> {
  let inner = cs.with_str(|n| Token::try_cs(s!("{n} ")))?;
  let binding = matches!(
    lookup_meaning(&inner),
    Some(Stored::Primitive(_) | Stored::Constructor(_) | Stored::MathPrimitive(_))
  );
  if !binding {
    return None;
  }
  let Some(Stored::Expandable(hooked)) = lookup_meaning(cs) else {
    return None;
  };
  let Some(ExpansionBody::Tokens(body)) = hooked.get_expansion() else {
    return None;
  };
  let protect = T_CS!("\\protect");
  let wraps = body
    .unlist_ref()
    .windows(2)
    .any(|w| x_equals(&w[0], &protect) && w[1] == inner);
  wraps.then_some(inner)
}

/// `\AddToHook{<hook>}[<label>]{<code>}`, the label `.` when none is given.
fn add_to_hook_tokens(hook: &str, label: Option<Tokens>, code: Tokens) -> Tokens {
  let mut tokens = vec![T_CS!("\\AddToHook"), T_BEGIN!()];
  tokens.extend(ExplodeText!(hook));
  tokens.push(T_END!());
  tokens.push(T_OTHER!("["));
  tokens.extend(
    label
      .unwrap_or_else(|| Tokens::new(vec![T_OTHER!(".")]))
      .unlist(),
  );
  tokens.extend([T_OTHER!("]"), T_BEGIN!()]);
  tokens.extend(code.unlist());
  tokens.push(T_END!());
  Tokens::new(tokens)
}

/// `\AddToHook{env/<env>/<point>}[<label>]{<code>}` (etoolbox.sty:1853-1874).
fn add_to_env_hook(
  point: &str,
  label: Option<Tokens>,
  env: Tokens,
  code: Tokens,
) -> Result<Tokens> {
  let env_str = environment_name(env)?;
  Ok(add_to_hook_tokens(
    &format!("env/{env_str}/{point}"),
    label,
    code,
  ))
}

/// tex.web's primitive table (its `primitive(…)` calls: the commands, a few parameters riding along, and the font
/// selector `\nullfont`, §553), less the names latex.ltx makes macros (`\end`, `\input`, `\par`, `\eqno`, `\leqno`,
/// `\shipout`, `\underline`, `\-`): pdflatex `\meaning` of each. e-TeX's and pdfTeX's own primitives (`\middle`, …)
/// are not listed (row R ROBUSTIFYERR).
#[rustfmt::skip]
const LATEX_PRIMITIVE_COMMANDS: &[&str] = &[
  "/", "above", "abovedisplayshortskip", "abovewithdelims", "accent", "advance", "afterassignment", "aftergroup",
  "atop", "atopwithdelims", "batchmode", "begingroup", "belowdisplayshortskip", "box", "catcode", "char", "chardef",
  "cleaders", "closein", "closeout", "copy", "count", "countdef", "cr", "crcr", "csname", "def", "delcode",
  "delimiter", "delimitershortfall", "dimen", "dimendef", "discretionary", "displaylimits", "displaystyle",
  "displaywidowpenalty", "divide", "doublehyphendemerits", "dump", "edef", "else", "endcsname", "endgroup",
  "endinput", "errmessage", "errorstopmode", "expandafter", "fi", "finalhyphendemerits", "font", "fontname",
  "futurelet", "gdef", "global", "halign", "hbox", "hfil", "hfill", "hfilneg", "hrule", "hskip", "hss", "hyphenation",
  "if", "ifcase", "ifcat", "ifdim", "ifeof", "iffalse", "ifhbox", "ifhmode", "ifinner", "ifmmode", "ifnum", "ifodd",
  "iftrue", "ifvbox", "ifvmode", "ifvoid", "ifx", "ignorespaces", "immediate", "indent", "insert", "jobname", "kern",
  "lastbox", "lccode", "leaders", "left", "let", "limits", "long", "lower", "lowercase", "mark", "mathaccent",
  "mathbin", "mathchar", "mathchardef", "mathchoice", "mathclose", "mathcode", "mathinner", "mathop", "mathopen",
  "mathord", "mathpunct", "mathrel", "meaning", "message", "mkern", "moveleft", "moveright", "mskip", "multiply",
  "muskip", "muskipdef", "noalign", "noboundary", "noexpand", "noindent", "nolimits", "nonscript", "nonstopmode",
  "nulldelimiterspace", "nullfont", "number", "omit", "openin", "openout", "or", "outer", "over", "overline", "overwithdelims",
  "parshape", "patterns", "penalty", "radical", "raise", "read", "relax", "right", "romannumeral", "scriptfont",
  "scriptscriptfont", "scriptscriptstyle", "scriptstyle", "scrollmode", "setbox", "setlanguage", "sfcode", "show",
  "showbox", "showlists", "showthe", "skip", "skipdef", "span", "special", "string", "textfont", "textstyle", "the",
  "toks", "toksdef", "uccode", "unhbox", "unhcopy", "unkern", "unpenalty", "unskip", "unvbox", "unvcopy", "uppercase",
  "vadjust", "valign", "vbox", "vcenter", "vfil", "vfill", "vfilneg", "vrule", "vskip", "vsplit", "vss", "vtop",
  "write", "xdef", "xleaders",
];

/// Is `cs` a binding's native standing in for what is a macro in LaTeX: a closure-bodied macro, a constructor, a
/// math primitive or a primitive, unless it is a font selector or one of LaTeX's TeX primitives (`\hbox` is a
/// constructor here)? A `\protected` macro counts too: etoolbox rebuilds it as the same protected macro, so it is
/// robust already (the binding's `\underline`, whose rebuild failed: 2407.21515, 2506.16228, 2511.14592).
fn native_macro_in_latex(cs: &Token) -> bool {
  let not_tex_primitive = |name: &Token| {
    name.with_cs_name(|n| {
      LATEX_PRIMITIVE_COMMANDS
        .binary_search(&n.trim_start_matches('\\'))
        .is_err()
    })
  };
  match lookup_meaning(cs) {
    Some(Stored::Expandable(e)) => {
      (e.is_protected || matches!(e.expansion, Some(ExpansionBody::Closure(_))))
        && not_tex_primitive(&e.get_cs_or_alias())
    },
    Some(Stored::Constructor(c)) => not_tex_primitive(&c.get_cs_or_alias()),
    Some(Stored::MathPrimitive(m)) => not_tex_primitive(&m.get_cs_or_alias()),
    Some(Stored::Primitive(p)) => p.font_id.is_none() && not_tex_primitive(&p.get_cs_or_alias()),
    _ => false,
  }
}

/// The body latex.ltx's `\@xargdef` gives the command `cs` (:1237-1250), if that made it: `\@protected@testopt\cs\\cs{<default>}`.
fn testopt_call_of(cs: &Tokens) -> Option<Tokens> {
  let [cs] = cs.unlist_ref().as_slice() else {
    return None;
  };
  let Some(Stored::Expandable(command)) = lookup_meaning(cs) else {
    return None;
  };
  let optional = command.paramlist.as_ref()?.get_parameters().first()?;
  let call = optional.testopt_call.as_deref()?;
  let default = optional.extra.first().cloned().unwrap_or_default();
  Some(Tokens!(
    call.head,
    command.cs,
    call.internal,
    T_BEGIN!(),
    default,
    T_END!()
  ))
}

LoadDefinitions!({
  // RawTeX! (not TeX!) because \etb@catcodes etc. need @ as letter at runtime.
  // TeX! tokenizes at compile time with @ = OTHER, breaking \etb@catcodes into \etb + @catcodes.
  RawTeX!(
    r"
\def\etb@catcodes{\do\&\do\|\do\:\do\-\do\=\do\<\do\>}
\def\do#1{\catcode\number`#1=\the\catcode`#1\relax}
\edef\etb@catcodes{\etb@catcodes}
\let\do\noexpand
\AtEndOfPackage{\etb@catcodes\undef\etb@catcodes}

\catcode`\&=3
\catcode`\|=3
\@makeother\:
\@makeother\-
\@makeother\=
\@makeother\<
\@makeother\>

\protected\def\etb@error{\PackageError{etoolbox}}
\protected\def\etb@warning{\PackageWarning{etoolbox}}
\protected\def\etb@info{\PackageInfo{etoolbox}}
\newcount\etb@tempcnta
"
  );

  // etoolbox.sty:57-58, 85, 96: `\protected\def\newrobustcmd{\@star@or@long
  // \etb@new@command}` (and `\renewrobustcmd`/`\providerobustcmd` through
  // `\newrobustcmd*`) peek for the star by `\futurelet` (`\@star@or@long` →
  // `\@ifstar`), so a number scan ends at them and the definition waits until
  // the command is executed. These closures define as they expand: synthslant.sty:277
  // `\ifnum\synthslant@engine=4%` + a newline + `\newrobustcmd` defined in the
  // scan's look-ahead, before the `\ifnum` chose its branch (synthslant-gauge;
  // Perl etoolbox.sty.ltxml:39-50 shares it). `peeks_by_futurelet` has the scan
  // end at them (56jm, sect13.rs `\@ifstar`), and `protected` is the real
  // definitions' `\protected` (an `\edef` keeps them). KNOWN_PERL_ERRORS #286.
  // Guard: `sweep125_roots::newrobustcmd_waits_for_a_number_scan`.
  DefMacro!("\\newrobustcmd OptionalMatch:* DefToken [Number][]{}", sub[(_star,cs,nargs,opt,body)] {
  if !is_definable(&cs) {
    if !lookup_bool(&s!("{cs}:locked")) {
      Info!("ignore", cs,
        &s!("Ignoring redefinition (\\newcommand) of '{cs}'")); }
  } else if drops_looping_redefinition(&cs, &body, "\\newrobustcmd") {
    // dropped (Warning in the helper)
  } else {
    let args = convert_latex_args(nargs.value_of(), opt)?;
    DefMacro!(cs, args, body, protected => true, long => true);
  }
  Tokens!() }, peeks_by_futurelet => true, protected => true);

  DefMacro!("\\renewrobustcmd OptionalMatch:* DefToken [Number][]{}", sub[(_star,cs,nargs,opt,body)] {
  let args = convert_latex_args(nargs.value_of(), opt)?;
  DefMacro!(cs, args, body, protected => true, long => true);
  Tokens!() }, peeks_by_futurelet => true, protected => true);

  DefMacro!("\\providerobustcmd OptionalMatch:* DefToken [Number][]{}", sub[(_star,cs,nargs,opt,body)] {
  if is_definable(&cs) && compatibility_redefinition_loops(&cs, &body).is_none() {
    let args = convert_latex_args(nargs.value_of(), opt)?;
    DefMacro!(cs, args, body, protected => true, long => true); }
  Tokens!() }, peeks_by_futurelet => true, protected => true);

  // \csdef/\csedef/\csgdef/\csxdef — TL etoolbox.sty L849-852 defines
  // these as `\newrobustcmd*{\csXXX}[1]{\expandafter\Xdef\csname#1\endcsname}`.
  // Perl loads the raw .sty after .ltxml so it picks them up; Rust's
  // .rs binding skips the raw .sty so they're undefined. Driver:
  // 2205.03932 (`\csdef` Real Regression P=0 vs R=1 → 0).
  // `\newrobustcmd*` = `\protected\def`: these must NOT expand inside an
  // `\edef`/`\xdef` — a plain `DefMacro!` did, so `\edef\t{\csgdef{a}{b}}`
  // expanded `\csname a\endcsname` (the `\a` accent!) into the body, and
  // yquantlanguage-groups.sty:241-245's `\edef{…\csgdef{import@\noexpand
  // \the\numexpr…}…}` reached the `\csname` builder with the `\noexpand`
  // shadow still live (real TeX stores the deferred `\csgdef` call verbatim).
  // Batch 56bd; Perl picks the robust definitions up from the raw .sty.
  RawTeX!(r"\protected\def\csdef#1{\expandafter\def\csname#1\endcsname}");
  RawTeX!(r"\protected\def\csedef#1{\expandafter\edef\csname#1\endcsname}");
  RawTeX!(r"\protected\def\csgdef#1{\expandafter\gdef\csname#1\endcsname}");
  RawTeX!(r"\protected\def\csxdef#1{\expandafter\xdef\csname#1\endcsname}");

  // `\lx@etb@unlock` / `\lx@etb@relock` — a matched push/pop of the
  // "assign through the CS lock" flag (`state_is_unlocked()`, consumed by
  // `install_definition`). The core `\cite` is `locked => true` without natbib
  // (divergences #88, #1577; commit 6f0e29477d) so a raw conference style's
  // `\def\cite` / `\renewcommand\cite` cannot clobber our binding. etoolbox's
  // `\pretocmd` / `\apptocmd` are the opposite case: they re-`\edef` / `\let`
  // the target but PRESERVE the original via `\expandonce#2`, so they only WRAP
  // it — non-destructive. Refusing them silently drops legitimate hooks:
  // witness ar5iv 2606.01320 does `\pretocmd{\cite}{\stepcounter{cite}}` then
  // gates its whole bibliography on `\ifnum\value{cite}>0`; the refused
  // assignment left the counter at 0 and the References vanished with no
  // diagnostic. So the hook opens a window around JUST its assignment to `#2`
  // (`\etb@hooktocmd`'s `\edef#2` and `\etb@hooktocmd@i`'s `\let#2`); a plain
  // `\def` / `\renewcommand` from raw source is OUTSIDE the window and stays
  // refused. NOT a Perl port — the lock is Rust-only, so this accommodation is
  // too. Do NOT unlock `\cite` itself.
  DefPrimitive!("\\lx@etb@unlock", {
    local_state_unlocked(true);
  });
  DefPrimitive!("\\lx@etb@relock", {
    expire_state_unlocked();
  });
  // `\etb@hooktocmd`'s `\ifdefmacro`, except that the kernel's `\document`, a macro over the constructor here
  // (OXIDIZED_DESIGN_DIVERGENCES #232), is hooked as the constructor it stands for (`\lx@etb@hooktocmd@nonmacro`).
  DefMacro!("\\lx@etb@ifdefmacro{}", sub[(cs)] {
    let is_document = matches!(cs.unlist_ref().as_slice(), [t] if x_equals(t, &T_CS!("\\lx@orig@document")));
    if is_document {
      Tokens!(T_CS!("\\@secondoftwo"))
    } else {
      let mut tks = vec![T_CS!("\\ifdefmacro"), T_BEGIN!()];
      tks.extend(cs.unlist());
      tks.push(T_END!());
      Tokens::new(tks)
    }
  });

  // `\lx@etb@robustmacro\N{<assignment>}` runs `\etb@hooktocmd`'s and `\appto`'s `\edef\N{…\expandonce\N…}`
  // (`\lx@etb@grobustmacro`: `\xdef`). A binding standing in for a robust command (`robust_binding_inner`) first
  // becomes TeX's macro `\protect \N␣` with the binding as `\N␣`, so the hook wraps it as in TeX, not as a self-call
  // (OD #1221). Both run in `\pretocmd`'s unlocked window, so a locked binding (`\gappto\TeX`) is hooked too.
  let robust_macro = |cs: Token, assignment: Tokens, global: bool| {
    let Some(inner) = latexml_engine::robust_binding_inner(&cs) else {
      // Hooked already: the window alone (`\gpreto\TeX` after `\apptocmd\TeX`).
      if hooked_robust_inner(&cs).is_none() {
        return assignment;
      }
      let mut tks = vec![T_CS!("\\lx@etb@unlock")];
      tks.extend(assignment.unlist());
      tks.push(T_CS!("\\lx@etb@relock"));
      return Tokens::new(tks);
    };
    let mut tks = vec![T_CS!("\\lx@etb@unlock")];
    if global {
      tks.push(T_CS!("\\global"));
    }
    tks.extend([T_CS!("\\let"), inner, cs]);
    tks.extend([
      T_CS!(if global { "\\gdef" } else { "\\def" }),
      cs,
      T_BEGIN!(),
      T_CS!("\\protect"),
      inner,
      T_END!(),
    ]);
    tks.extend(assignment.unlist());
    tks.push(T_CS!("\\lx@etb@relock"));
    Tokens::new(tks)
  };
  DefMacro!("\\lx@etb@robustmacro DefToken {}", sub[(cs, assignment)] { Ok(robust_macro(cs, assignment, false)) });
  DefMacro!("\\lx@etb@grobustmacro DefToken {}", sub[(cs, assignment)] { Ok(robust_macro(cs, assignment, true)) });
  // `\lx@etb@join\edef\N{<front>}{<back>}`: `\lx@etb@robustmacro\N{\edef\N{<front>\expandonce\N<back>}}`.
  DefMacro!("\\lx@etb@join DefToken DefToken {}{}", sub[(definer, cs, front, back)] {
    if let Some(native) = join::native_join(definer, cs, &front, &back) {
      return Ok(native);
    }
    let assignment = Tokens!(definer, cs, T_BEGIN!(), front, T_CS!("\\expandonce"), cs, back, T_END!());
    Ok(robust_macro(cs, assignment, definer == T_CS!("\\xdef")))
  });
  DefPrimitive!("\\lx@etb@joined DefToken DefToken DefExpanded DefExpanded", sub[(definer, cs, front, back)] {
    join::join(definer, cs, front, back)?;
  });

  // RawTeX! (not TeX!): this block contains `\ifdefmacro`, `\ifdefprefix`,
  // `\ifdefparam` etc. whose `\edef` bodies end with a literal `&` token
  // used as a delimited-param delimiter. At runtime, etoolbox has set
  // `\catcode`\&=3` (MATH_SHIFT) earlier in the load so the `&` tokens
  // are safe to embed in macro patterns even when the macros are later
  // invoked inside an alignment (`{tabular}` p-column cell, `{align}`,
  // etc.). Compile-time `TeX!` tokenizes here-and-now with default
  // catcodes — so `&` would be cc=ALIGN_TAB (4), and pattern-matching
  // at invocation time scans the token stream looking for cc=4 `&`,
  // which IS the alignment cell terminator → the alignment frame
  // closes mid-pattern, the macro never returns, and the cell content
  // falls through as ill-formed.
  // Witness: 2210.13325 — `\gls{ddos}` inside `\begin{tabular}{|p{5cm}|}`
  // routes through `\ifdefempty`→`\ifdefmacro`/`\ifdefparam`, which
  // (under TeX!) had cc=4 `&` in pattern, triggering a 7-error
  // `\vtop`/`\@@tabular` cascade.
  RawTeX!(
    r"
% {<csname>}

\newrobustcmd*{\csshow}[1]{%
  \begingroup\expandafter\endgroup
  \expandafter\show\csname#1\endcsname}

% {<csname>}

\newcommand*{\csmeaning}[1]{%
  \ifcsname #1\endcsname
    \expandafter\meaning\csname #1\endcsname
  \else
    \detokenize{undefined}%
  \fi}

% {<cstoken>}{<true>}{<false>}

\newcommand{\ifdef}[1]{%
  \ifdefined#1%
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi}

% {<cstoken>}{<true>}{<false>}

\newcommand{\ifundef}[1]{%
  \ifdefined#1%
    \ifx#1\relax
      \expandafter\expandafter
      \expandafter\@firstoftwo
    \else
      \expandafter\expandafter
      \expandafter\@secondoftwo
    \fi
  \else
    \expandafter\@firstoftwo
  \fi}

% {<csname>}{<true>}{<false>}

\newcommand*{\ifcsdef}[1]{%
  \ifcsname#1\endcsname
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi}

% {<csname>}{<true>}{<false>}

\newcommand*{\ifcsundef}[1]{%
  \ifcsname#1\endcsname
    \expandafter\ifx\csname#1\endcsname\relax
      \expandafter\expandafter
      \expandafter\@firstoftwo
    \else
      \expandafter\expandafter
      \expandafter\@secondoftwo
    \fi
  \else
    \expandafter\@firstoftwo
  \fi}

% {<cstoken>}{<true}{<false>}

\newcommand{\ifdefmacro}{}
\long\edef\ifdefmacro#1{%
  \noexpand\expandafter\noexpand\etb@ifdefmacro
  \noexpand\meaning#1\detokenize{macro}:&}
\edef\etb@ifdefmacro{%
  \def\noexpand\etb@ifdefmacro##1\detokenize{macro}:##2&}
\etb@ifdefmacro{\notblank{#2}}

% {<csname>}{<true>}{<false>}

\newcommand*{\ifcsmacro}[1]{%
  \ifcsdef{#1}
    {\expandafter\ifdefmacro\csname#1\endcsname}
    {\@secondoftwo}}

% {<cstoken>}{<true}{<false>}

\newcommand{\ifdefprefix}[1]{%
  \ifdefmacro{#1}
    {\etb@ifdefprefix{#1}}
    {\@secondoftwo}}
\long\edef\etb@ifdefprefix#1{%
  \noexpand\expandafter\noexpand\etb@ifdefprefix@i
  \noexpand\meaning#1\detokenize{macro}:&}
\edef\etb@ifdefprefix@i{%
  \def\noexpand\etb@ifdefprefix@i##1\detokenize{macro}:##2&}
\etb@ifdefprefix@i{\notblank{#1}}

% {<csname>}{<true>}{<false>}

\newcommand*{\ifcsprefix}[1]{%
  \ifcsdef{#1}
    {\expandafter\ifdefprefix\csname#1\endcsname}
    {\@secondoftwo}}

% {<cstoken>}{<true}{<false>}

\newcommand{\ifdefparam}{}
\long\edef\ifdefparam#1{%
  \noexpand\expandafter\noexpand\etb@ifdefparam
  \noexpand\meaning#1\detokenize{macro}:->&}
\edef\etb@ifdefparam{%
  \def\noexpand\etb@ifdefparam##1\detokenize{macro}:##2->##3&}
\etb@ifdefparam{\notblank{#2}}

% {<csname>}{<true>}{<false>}

\newcommand*{\ifcsparam}[1]{%
  \ifcsdef{#1}
    {\expandafter\ifdefparam\csname#1\endcsname}
    {\@secondoftwo}}
"
  );

  // If we want to allow raw interpretation, we need to define the discrepant macros *before*
  // we load the native package, since they are used within it extensively.
  // Hence we need to lock them, to avoid the native redefinition.

  DefMacro!("\\ifdefprotected DefToken {} {}", sub[(cs,ttrue,tfalse)] {
  // LaTeX's `\par` is a `\protected` macro, a constructor here; `\ifdefmacro` reads its `\meaning`, so both agree.
  if latexml_engine::is_latex_par_macro(&cs) {
    return Ok(ttrue);
  }
  let definition = lookup_definition(&cs)?;
  if definition.is_none() || !definition.as_ref().unwrap().is_expandable() {
    // Undefined, or not an expandable definition, therefore not protected
    return Ok(tfalse);
  }
  // We are getting into hot water here - etoolbox considers macros with an expansion prefixde by
  // "\protected" to be protected -- but latexml does not use that mechanism consistently.
  // In fact, the opposite is true - the recommended approach is to add a "protected => 1" flag
  // to the binding definition.
  let is_protected = definition.as_ref().unwrap().is_protected();
  // get_expansion() returns Option — Definitions that hold a Tokens body but
  // have no replacement (e.g. some Conditional/MathPrimitive variants the
  // is_expandable() check above lets through) yield None. Treat None as
  // "not expansion-protected" so the predicate falls through to tfalse,
  // matching Perl's lenient `defined ToString(...)` chain.
  let is_expansion_protected = !is_protected
    && definition.unwrap().get_expansion()
      .map(|e| e.to_string().starts_with("\\protected"))
      .unwrap_or(false);
  if is_protected || is_expansion_protected {
    ttrue
  } else {
    tfalse
  } }, protected => true);

  // RawTeX! (not TeX!): bodies in this block use `&` as a delimiter argument
  // inside `\ifstrempty`, `\etb@ifcounter`, etc. At runtime, etoolbox sets
  // `\catcode`\&=3` (MATH_SHIFT) earlier in the load. RawTeX tokenizes
  // here-and-now so those `&` get catcode 3, not the compile-time default
  // ALIGN_TAB (4). Without this, `\ifstrempty{}{...}{...}` inside an `align`
  // environment fires column-template handling on the `&` arg to `\ifx`, which
  // opens a stray `\lx@begin@inline@math` frame (driver: 1904.02116).
  RawTeX!(
    r"

% {<csname>}{<true>}{<false>}

\newcommand*{\ifcsprotected}[1]{%
  \ifcsdef{#1}
    {\expandafter\ifdefprotected\csname#1\endcsname}
    {\@secondoftwo}}

% {<cstoken>}{<true}{<false>}

\newrobustcmd{\ifdefltxprotect}[1]{%
  \begingroup
  \edef\etb@resrvda{\string#1}%
  \def\etb@resrvdb{#1}%
  \edef\etb@resrvdb{\expandafter\strip@prefix\meaning\etb@resrvdb}%
  \edef\etb@resrvda{%
    \noexpand\protect\expandafter\noexpand
    \csname\expandafter\@gobble\string#1 \endcsname}%
  \expandafter\endgroup\ifx#1\etb@resrvda
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi}

% {<csname>}{<true>}{<false>}

\newrobustcmd*{\ifcsltxprotect}[1]{%
  \ifcsdef{#1}
    {\expandafter\ifdefltxprotect\csname#1\endcsname}
    {\@secondoftwo}}

% {<cstoken>}{<true>}{<false>}

\newcommand{\ifdefempty}[1]{%
  \ifundef{#1}
    {\@secondoftwo}
    {\ifdefmacro{#1}
        {\ifdefparam{#1}
    {\@secondoftwo}
    {\etb@ifdefempty{#1}}}
        {\@secondoftwo}}}

\def\etb@ifdefempty#1{%
  \expandafter\expandafter
  \expandafter\ifblank
  \expandafter\expandafter
  \expandafter{%
  \expandafter\strip@prefix\meaning#1}}

% {<csname>}{<true>}{<false>}

\newcommand*{\ifcsempty}[1]{%
  \ifcsundef{#1}
    {\@secondoftwo}
    {\expandafter\ifdefparam\csname#1\endcsname
        {\@secondoftwo}
        {\expandafter\etb@ifdefempty\csname#1\endcsname}}}

% {<cstoken>}{<true>}{<false>}

\newcommand{\ifdefvoid}[1]{%
  \ifundef{#1}
    {\@firstoftwo}
    {\ifdefmacro{#1}
        {\ifdefparam{#1}
    {\@secondoftwo}
    {\etb@ifdefempty{#1}}}
        {\@secondoftwo}}}

% {<csname>}{<true>}{<false>}

\newcommand*{\ifcsvoid}[1]{%
  \ifcsundef{#1}
    {\@firstoftwo}
    {\expandafter\ifdefparam\csname#1\endcsname
        {\@secondoftwo}
        {\expandafter\etb@ifdefempty\csname#1\endcsname}}}

% {<cstoken1>}{<cstoken2>}{<true>}{<false>}

\newcommand{\ifdefequal}[2]{%
  \ifundef{#1}
    {\@secondoftwo}
    {\ifundef{#2}
        {\@secondoftwo}
        {\ifx#1#2%
          \expandafter\@firstoftwo
        \else
          \expandafter\@secondoftwo
        \fi}}}

% {<csname1>}{<csname2>}{<true>}{<false>}

\newcommand*{\ifcsequal}[2]{%
  \ifcsundef{#1}
    {\@secondoftwo}
    {\ifcsundef{#2}
        {\@secondoftwo}
        {\expandafter\ifx
        \csname#1\expandafter\endcsname
        \csname#2\endcsname
          \expandafter\@firstoftwo
        \else
          \expandafter\@secondoftwo
        \fi}}}

% {<cstoken1>}{<cstoken2>}{<true>}{<false>}

\newrobustcmd{\ifdefstrequal}[2]{%
  \ifdefmacro{#1}
    {\ifdefmacro{#2}
        {\begingroup
  \edef\etb@tempa{\expandafter\strip@prefix\meaning#1}%
  \edef\etb@tempb{\expandafter\strip@prefix\meaning#2}%
  \ifx\etb@tempa\etb@tempb
    \aftergroup\@firstoftwo
  \else
    \aftergroup\@secondoftwo
  \fi
  \endgroup}
        {\@secondoftwo}}
    {\@secondoftwo}}

% {<csname1>}{<csname2>}{<true>}{<false>}

\newcommand*{\ifcsstrequal}[2]{%
  \ifcsundef{#1}
    {\@secondoftwo}
    {\ifcsundef{#2}
        {\@secondoftwo}
        {\expandafter\ifdefstrequal
        \csname#1\expandafter\endcsname
  \csname#2\endcsname}}}

% {<cstoken>}{<string>}{<true>}{<false>}

\newrobustcmd{\ifdefstring}[2]{%
  \ifdefmacro{#1}
    {\begingroup
      \edef\etb@tempa{\expandafter\strip@prefix\meaning#1}%
      \edef\etb@tempb{\detokenize{#2}}%
      \ifx\etb@tempa\etb@tempb
        \aftergroup\@firstoftwo
      \else
        \aftergroup\@secondoftwo
      \fi
      \endgroup}
    {\@secondoftwo}}

% {<csname>}{<string>}{<true>}{<false>}

\newrobustcmd{\ifcsstring}[2]{%
  \ifcsundef{#1}
    {\@secondoftwo}
    {\expandafter\ifdefstring\csname#1\endcsname{#2}}}

% {<cstoken>}{<true}{<false>}

\newcommand{\ifdefcounter}[1]{\etb@ifcounter#1&}
\long\def\etb@ifcounter#1#2&{%
  \ifx\count#1%
    \expandafter\@secondoftwo
  \else
    \expandafter\etb@ifcounter@i\meaning#1:%
  \fi}
\edef\etb@ifcounter@i#1:#2\fi{\noexpand\fi
  \noexpand\etb@ifcounter@ii#1\string\count&}
\edef\etb@ifcounter@ii{%
  \def\noexpand\etb@ifcounter@ii##1\string\count##2&}
\etb@ifcounter@ii{\ifblank{#1}}

% {<csname>}{<true>}{<false>}

\newcommand*{\ifcscounter}[1]{%
  \ifcsdef{#1}
    {\expandafter\ifdefcounter\csname#1\endcsname}
    {\@secondoftwo}}

% {<name>}{<true>}{<false>}

\newcommand*{\ifltxcounter}[1]{%
  \ifcsdef{c@#1}
    {\expandafter\ifdefcounter\csname c@#1\endcsname}
    {\@secondoftwo}}

% {<cstoken>}{<true}{<false>}

\newcommand{\ifdeflength}[1]{\etb@iflength#1&}
\long\def\etb@iflength#1#2&{%
  \ifx\skip#1%
    \expandafter\@secondoftwo
  \else
    \expandafter\etb@iflength@i\meaning#1:%
  \fi}
\edef\etb@iflength@i#1:#2\fi{\noexpand\fi
  \noexpand\etb@iflength@ii#1\string\skip&}
\edef\etb@iflength@ii{%
  \def\noexpand\etb@iflength@ii##1\string\skip##2&}
\etb@iflength@ii{\ifblank{#1}}

% {<csname>}{<true>}{<false>}

\newcommand*{\ifcslength}[1]{%
  \ifcsdef{#1}
    {\expandafter\ifdeflength\csname#1\endcsname}
    {\@secondoftwo}}

% {<cstoken>}{<true}{<false>}

\newcommand{\ifdefdimen}[1]{\etb@ifdimen#1&}
\long\def\etb@ifdimen#1#2&{%
  \ifx\dimen#1%
    \expandafter\@secondoftwo
  \else
    \expandafter\etb@ifdimen@i\meaning#1:%
  \fi}
\edef\etb@ifdimen@i#1:#2\fi{\noexpand\fi
  \noexpand\etb@ifdimen@ii#1\string\dimen&}
\edef\etb@ifdimen@ii{%
  \def\noexpand\etb@ifdimen@ii##1\string\dimen##2&}
\etb@ifdimen@ii{\ifblank{#1}}

% {<csname>}{<true>}{<false>}

\newcommand*{\ifcsdimen}[1]{%
  \ifcsdef{#1}
    {\expandafter\ifdefdimen\csname#1\endcsname}
    {\@secondoftwo}}

% {<string1>}{<string2>}{<true>}{<false>}

\newrobustcmd{\ifstrequal}[2]{%
  \begingroup
  \edef\etb@tempa{\detokenize{#1}}%
  \edef\etb@tempb{\detokenize{#2}}%
  \ifx\etb@tempa\etb@tempb
    \aftergroup\@firstoftwo
  \else
    \aftergroup\@secondoftwo
  \fi
  \endgroup}

% {<string>}{<true>}{<false>}

\newcommand{\ifstrempty}[1]{%
  \expandafter\ifx\expandafter&\detokenize{#1}&%
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi}

% {<string>}{<true>}{<false>}

\newcommand{\ifblank}[1]{% from expl3
  \expandafter\ifx\expandafter\relax\detokenize\expandafter{\@gobble#1?}\relax
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi}

\newcommand{\notblank}[1]{%
  \expandafter\ifx\expandafter\relax\detokenize\expandafter{\@gobble#1?}\relax
    \expandafter\@secondoftwo
  \else
    \expandafter\@firstoftwo
  \fi}

% {<numexpr>}{<comp>}{<numexpr>}{<true>}{<false>}

\newcommand*{\ifnumcomp}[3]{%
  \ifnum\numexpr#1\relax#2\numexpr#3\relax
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi}

% {<numexpr>}{<numexpr>}{<true>}{<false>}

\newcommand*{\ifnumequal}[1]{%
  \ifnumcomp{#1}=}

\newcommand*{\ifnumgreater}[1]{%
  \ifnumcomp{#1}>}

\newcommand*{\ifnumless}[1]{%
  \ifnumcomp{#1}<}

% {<numexpr>}{<true>}{<false>}

\newcommand*{\ifnumodd}[1]{%
  \ifodd\numexpr#1\relax
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi}

% {<dimexpr>}{<comp>}{<dimexpr>}{<true>}{<false>}

\newcommand*{\ifdimcomp}[3]{%
  \ifdim\dimexpr#1\relax#2\dimexpr#3\relax
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi}

% {<dimexpr>}{<dimexpr>}{<true>}{<false>}

\newcommand*{\ifdimequal}[1]{%
  \ifdimcomp{#1}=}

\newcommand*{\ifdimgreater}[1]{%
  \ifdimcomp{#1}>}

\newcommand*{\ifdimless}[1]{%
  \ifdimcomp{#1}<}

% {<expr>}{<true>}{<false>}

\newcommand{\ifboolexpe}[1]{%
  \etb@be@beg\etb@be@bgroup#1(&\etb@be@end}

\let\etb@be@true\@empty
\def\etb@be@false{-\@ne}

\def\etb@be@beg{%
  \ifnum\numexpr\z@\ifnum\numexpr\z@}

\def\etb@be@end{%
  <\z@
    \expandafter\etb@be@false
  \fi
  <\z@
    \expandafter\@secondoftwo
  \else
    \expandafter\@firstoftwo
  \fi}

\long\def\etb@be@bgroup#1(#2&{%
  \etb@be@egroup#1)&%
  \ifblank{#2}
    {}
    {\etb@be@beg
      \etb@be@bgroup#2&}}

\long\def\etb@be@egroup#1)#2&{%
  \etb@be@and#1and&%
  \ifblank{#2}
    {}
    {\etb@be@end\etb@be@true\etb@be@false
      \etb@be@egroup#2&}}

\long\def\etb@be@and#1and#2&{%
  \etb@be@or#1or&%
  \ifblank{#2}
    {}
    {<\z@
        \expandafter\@firstofone
      \else
        \expandafter\@gobble
      \fi
      {=\z@\fi\ifnum\numexpr\m@ne}%
      \ifnum\numexpr\z@
      \etb@be@and#2&}}

\long\def\etb@be@or#1or#2&{%
  \etb@be@not#1not&%
  \ifblank{#2}
    {}
    {<\z@
        \expandafter\@secondoftwo
      \else
        \expandafter\@firstoftwo
      \fi
      {=\z@\fi\ifnum\numexpr\z@
      \ifnum\numexpr\@ne}
      {=\z@\fi\ifnum\numexpr\z@
      \ifnum\numexpr\z@}%
      \etb@be@or#2&}}

\long\def\etb@be@not#1not#2&{%
  \etb@be@togl#1togl&%
  \ifblank{#2}
    {}
    {>\z@
        \expandafter\@firstoftwo
      \else
        \expandafter\@secondoftwo
      \fi
      {\unless\ifnum\numexpr\m@ne}
      {\unless\ifnum\numexpr\z@}%
      \etb@be@not#2&}}

\long\def\etb@be@togl#1togl#2&{%
  \etb@be@bool#1bool&%
  \ifblank{#2}
    {}
    {\etb@be@togl@i#2&}}

\long\def\etb@be@togl@i#1#2&{%
  \ifcsdef{etb@tgl@#1}
    {\csname etb@tgl@#1\endcsname\etb@be@true\etb@be@false}
    {\etb@be@err{Toggle '#1' undefined}{}}%
  \etb@be@togl#2&}

\long\def\etb@be@bool#1bool#2&{%
  \etb@be@test#1test&%
  \ifblank{#2}
    {}
    {\etb@be@bool@i#2&}}

\long\def\etb@be@bool@i#1#2&{%
  \ifcsundef{if#1}
    {\etb@be@err{Boolean '#1' undefined}{}}
    {\csname if#1\endcsname
      \else
        \etb@be@false
      \fi}%
  \etb@be@bool#2&}

\long\def\etb@be@test#1test#2&{%
  \ifblank{#1}
    {}
    {\etb@be@err{The invalid part is: '\detokenize{#1}'}{}}%
  \ifblank{#2}
    {}
    {\etb@be@test@i#2&}}

\long\def\etb@be@test@i#1#2&{%
  #1\etb@be@true\etb@be@false
  \etb@be@test#2&}

\long\def\etb@be@err#1#2{%
  \expandafter\ifnum\the\numexpr
    \expandafter\ifnum\the\currentiftype=-3
      \expandafter\thr@@
    \else
      \expandafter\currentiftype
    \fi
  =\thr@@
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi
  {=\z@\fi
    \etb@be@err{#1}{#2\ifnum\numexpr\m@ne}}
  {\etb@err@expr{#1}#2}}

% {<expr>}{<true>}{<false>}

\newrobustcmd{\ifboolexpr}[1]{\etb@boolexpr{#1}}

\long\def\etb@boolexpr#1{%
  \begingroup
  \let\etb@br@neg\@firstoftwo
  \etb@tempcnta\z@
  \etb@br@beg
  \etb@br@bgroup#1(&%
  \etb@br@end
  \etb@br@eval}

\def\etb@br@beg{%
  \begingroup
  \let\etb@br@neg\@firstoftwo
  \etb@tempcnta\z@}

\def\etb@br@end{%
  \etb@br@eval\etb@br@true\etb@br@false}

\def\etb@br@eval{%
  \ifnum\etb@tempcnta<\z@
    \aftergroup\@secondoftwo
  \else
    \aftergroup\@firstoftwo
  \fi
  \endgroup}

\def\etb@br@true{%
  \advance\etb@tempcnta\etb@br@neg\z@\m@ne
  \let\etb@br@neg\@firstoftwo}

\def\etb@br@false{%
  \advance\etb@tempcnta\etb@br@neg\m@ne\z@
  \let\etb@br@neg\@firstoftwo}

\long\def\etb@br@bgroup#1(#2&{%
  \etb@br@egroup#1)&%
  \ifblank{#2}
    {}
    {\etb@br@beg
      \etb@br@bgroup#2&}}

\long\def\etb@br@egroup#1)#2&{%
  \etb@br@and#1and&%
  \ifblank{#2}
    {}
    {\etb@br@end
      \etb@br@egroup#2&}}

\long\def\etb@br@and#1and#2&{%
  \etb@br@or#1or&%
  \ifblank{#2}
    {}
    {\ifnum\etb@tempcnta<\z@
        \etb@tempcnta\m@ne
      \else
        \etb@tempcnta\z@
      \fi
      \etb@br@and#2&}}

\long\def\etb@br@or#1or#2&{%
  \etb@br@not#1not&%
  \ifblank{#2}
    {}
    {\ifnum\etb@tempcnta<\z@
        \etb@tempcnta\z@
      \else
        \etb@tempcnta\@ne
      \fi
      \etb@br@or#2&}}

\long\def\etb@br@not#1not#2&{%
  \etb@br@togl#1togl&%
  \ifblank{#2}
    {}
    {\let\etb@br@neg\@secondoftwo
      \etb@br@not#2&}}

\long\def\etb@br@togl#1togl#2&{%
  \etb@br@bool#1bool&%
  \ifblank{#2}
    {}
    {\etb@br@togl@i#2&}}

\long\def\etb@br@togl@i#1#2&{%
  \ifcsdef{etb@tgl@#1}
    {\csname etb@tgl@#1\endcsname\etb@br@true\etb@br@false}
    {\etb@err@expr{Toggle '#1' undefined}\etb@br@false}%
  \etb@br@togl#2&}

\long\def\etb@br@bool#1bool#2&{%
  \etb@br@test#1test&%
  \ifblank{#2}
    {}
    {\etb@br@bool@i#2&}}

\long\def\etb@br@bool@i#1#2&{%
  \ifcsundef{if#1}
    {\etb@err@expr{Boolean '#1' undefined}\etb@br@false}
    {\csname if#1\endcsname
        \etb@br@true
      \else
        \etb@br@false
      \fi}%
  \etb@br@bool#2&}

\long\def\etb@br@test#1test#2&{%
  \ifblank{#1}
    {}
    {\etb@err@expr{The invalid part is: '\detokenize{#1}'}}%
  \ifblank{#2}
    {}
    {\etb@br@test@i#2&}}

\long\def\etb@br@test@i#1#2&{%
  \ignorespaces#1\etb@br@true\etb@br@false
  \etb@br@test#2&}

\long\def\etb@err@expr#1{%
  \etb@error
    {Invalid boolean expression}
    {#1.}}

% {<expr>}{<code>}

\newrobustcmd{\whileboolexpr}[2]{%
  \etb@boolexpr{#1}{#2\whileboolexpr{#1}{#2}}{}}

% {<expr>}{<code>}

\newrobustcmd{\unlessboolexpr}[2]{%
  \etb@boolexpr{#1}{}{#2\unlessboolexpr{#1}{#2}}}

% {<cstoken>}

\newcommand{\expandonce}[1]{%
  \unexpanded\expandafter{#1}}

% {<csname>}

\newcommand*{\csexpandonce}[1]{%
  \expandafter\expandonce\csname#1\endcsname}

% {<code>}

\newcommand*{\protecting}{}
\def\protecting#{%
  \ifx\protect\@typeset@protect
    \etb@protecting\@firstofone
  \fi
  \ifx\protect\@unexpandable@protect
    \etb@protecting\etb@unexpandable
  \fi
  \ifx\protect\noexpand
    \etb@protecting\unexpanded
  \fi
  \ifx\protect\string
    \etb@protecting\detokenize
  \fi
  \relax\@firstofone}

\def\etb@protecting#1#2\relax\@firstofone{\fi#1}
\long\def\etb@unexpandable#1{\unexpanded{\protecting{#1}}}

% {<csname>}

\newrobustcmd*{\csdef}[1]{\expandafter\def\csname#1\endcsname}
\newrobustcmd*{\csedef}[1]{\expandafter\edef\csname#1\endcsname}
\newrobustcmd*{\csgdef}[1]{\expandafter\gdef\csname#1\endcsname}
\newrobustcmd*{\csxdef}[1]{\expandafter\xdef\csname#1\endcsname}
\newrobustcmd*{\protected@csedef}{\etb@protected\csedef}
\newrobustcmd*{\protected@csxdef}{\etb@protected\csxdef}

\def\etb@protected{%
  \let\@@protect\protect
  \let\protect\@unexpandable@protect
  \afterassignment\restore@protect}

% {<csname>}{<cstoken>}

\newrobustcmd{\cslet}[2]{%
  \expandafter\let\csname#1\endcsname#2}

% {<cstoken>}{<csname>}

\newrobustcmd{\letcs}[2]{%
  \ifcsdef{#2}
    {\expandafter\let\expandafter#1\csname#2\endcsname}
    {\undef#1}}

% {<csname>}{<csname>}

\newrobustcmd*{\csletcs}[2]{%
  \ifcsdef{#2}
    {\expandafter\let
      \csname#1\expandafter\endcsname
      \csname#2\endcsname}
    {\csundef{#1}}}

% {<csname>}

\newcommand*{\csuse}[1]{%
  \ifcsname#1\endcsname
    \csname#1\expandafter\endcsname
  \fi}

% {<cstoken>}

\newrobustcmd{\undef}[1]{\let#1\etb@undefined}

% {<csname>}

\newrobustcmd*{\csundef}[1]{\cslet{#1}\etb@undefined}
\newrobustcmd*{\csgundef}[1]{\global\cslet{#1}\etb@undefined}
% etoolbox.sty:931 — omitted by the Perl binding (etoolbox.sty.ltxml:867-872,
% KNOWN_PERL_ERRORS #217); yquantlanguage-groups.sty:185 relies on it.
\newrobustcmd{\gundef}[1]{\global\let#1\etb@undefined}

% {<cstoken>}{<code>}

\newrobustcmd{\appto}[2]{%
  \ifundef{#1}
    {\edef#1{\unexpanded{#2}}}
    {\lx@etb@join\edef#1{}{\unexpanded{#2}}}}
\newrobustcmd{\eappto}[2]{%
  \ifundef{#1}
    {\edef#1{#2}}
    {\lx@etb@join\edef#1{}{#2}}}
\newrobustcmd{\gappto}[2]{%
  \ifundef{#1}
    {\xdef#1{\unexpanded{#2}}}
    {\lx@etb@join\xdef#1{}{\unexpanded{#2}}}}
\newrobustcmd{\xappto}[2]{%
  \ifundef{#1}
    {\xdef#1{#2}}
    {\lx@etb@join\xdef#1{}{#2}}}

\newrobustcmd*{\protected@eappto}{\etb@protected\eappto}
\newrobustcmd*{\protected@xappto}{\etb@protected\xappto}

% {<cstoken>}{<code>}

\newrobustcmd{\preto}[2]{%
  \ifundef{#1}
    {\edef#1{\unexpanded{#2}}}
    {\lx@etb@join\edef#1{\unexpanded{#2}}{}}}
\newrobustcmd{\epreto}[2]{%
  \ifundef{#1}
    {\edef#1{#2}}
    {\lx@etb@join\edef#1{#2}{}}}
\newrobustcmd{\gpreto}[2]{%
  \ifundef{#1}
    {\xdef#1{\unexpanded{#2}}}
    {\lx@etb@join\xdef#1{\unexpanded{#2}}{}}}
\newrobustcmd{\xpreto}[2]{%
  \ifundef{#1}
    {\xdef#1{#2}}
    {\lx@etb@join\xdef#1{#2}{}}}

\newrobustcmd*{\protected@epreto}{\etb@protected\epreto}
\newrobustcmd*{\protected@xpreto}{\etb@protected\xpreto}

% {<csname>}{<code>}

\newrobustcmd*{\csappto}[1]{\expandafter\appto\csname#1\endcsname}
\newrobustcmd*{\cseappto}[1]{\expandafter\eappto\csname#1\endcsname}
\newrobustcmd*{\csgappto}[1]{\expandafter\gappto\csname#1\endcsname}
\newrobustcmd*{\csxappto}[1]{\expandafter\xappto\csname#1\endcsname}
\newrobustcmd*{\protected@cseappto}{\etb@protected\cseappto}
\newrobustcmd*{\protected@csxappto}{\etb@protected\csxappto}

% {<csname>}{<code>}

\newrobustcmd*{\cspreto}[1]{\expandafter\preto\csname#1\endcsname}
\newrobustcmd*{\csepreto}[1]{\expandafter\epreto\csname#1\endcsname}
\newrobustcmd*{\csgpreto}[1]{\expandafter\gpreto\csname#1\endcsname}
\newrobustcmd*{\csxpreto}[1]{\expandafter\xpreto\csname#1\endcsname}
\newrobustcmd*{\protected@csepreto}{\etb@protected\csepreto}
\newrobustcmd*{\protected@csxpreto}{\etb@protected\csxpreto}

% {<cstoken>}{<numexpr>}

\newrobustcmd*{\numdef}[2]{%
  \ifundef#1{\let#1\z@}{}%
  \edef#1{\the\numexpr#2}}
\newrobustcmd*{\numgdef}[2]{%
  \ifundef#1{\let#1\z@}{}%
  \xdef#1{\the\numexpr#2}}

% {<csname>}{<numexpr>}

\newrobustcmd*{\csnumdef}[1]{%
  \expandafter\numdef\csname#1\endcsname}
\newrobustcmd*{\csnumgdef}[1]{%
  \expandafter\numgdef\csname#1\endcsname}

% {<cstoken>}{<dimexpr>}

\newrobustcmd*{\dimdef}[2]{%
  \ifundef#1{\let#1\z@}{}%
  \edef#1{\the\dimexpr#2}}
\newrobustcmd*{\dimgdef}[2]{%
  \ifundef#1{\let#1\z@}{}%
  \xdef#1{\the\dimexpr#2}}

% {<csname>}{<dimexpr>}

\newrobustcmd*{\csdimdef}[1]{%
  \expandafter\dimdef\csname#1\endcsname}
\newrobustcmd*{\csdimgdef}[1]{%
  \expandafter\dimgdef\csname#1\endcsname}

% {<cstoken>}{<glueexpr>}

\newrobustcmd*{\gluedef}[2]{%
  \ifundef#1{\let#1\z@skip}{}%
  \edef#1{\the\glueexpr#2}}
\newrobustcmd*{\gluegdef}[2]{%
  \ifundef#1{\let#1\z@skip}{}%
  \xdef#1{\the\glueexpr#2}}

% {<csname>}{<glueexpr>}

\newrobustcmd*{\csgluedef}[1]{%
  \expandafter\gluedef\csname#1\endcsname}
\newrobustcmd*{\csgluegdef}[1]{%
  \expandafter\gluegdef\csname#1\endcsname}

% {<cstoken>}{<muexpr>}

\newrobustcmd*{\mudef}[2]{%
  \ifundef#1{\def#1{0mu}}{}%
  \edef#1{\the\muexpr#2}}
\newrobustcmd*{\mugdef}[2]{%
  \ifundef#1{\let#1\z@}{}%
  \xdef#1{\the\muexpr#2}}

% {<csname>}{<muexpr>}

\newrobustcmd*{\csmudef}[1]{%
  \expandafter\mudef\csname#1\endcsname}
\newrobustcmd*{\csmugdef}[1]{%
  \expandafter\mugdef\csname#1\endcsname}

% {<counter>}{<numexpr>}

\newrobustcmd*{\defcounter}[2]{%
  \ifcsundef{c@#1}
    {\etb@noglobal\@nocounterr{#1}}%
    {\csname c@#1\endcsname\numexpr#2\relax}}

% {<length>}{<glueexpr>}

\newrobustcmd*{\deflength}[2]{%
  \ifundef{#1}
    {\etb@noglobal\etb@err@nolen{#1}}%
    {#1\glueexpr#2\relax}}

\protected\def\etb@err@nolen#1{%
  \etb@error{Length '\string#1' undefined}\@eha}

% {<name>}

\newrobustcmd*{\newbool}[1]{%
  \expandafter\@ifdefinable\csname if#1\endcsname{%
    \expandafter\newif\csname if#1\endcsname}}

% {<name>}

\newrobustcmd*{\providebool}[1]{%
  \ifcsundef{if#1}
    {\expandafter\newif\csname if#1\endcsname}
    {\begingroup
      \edef\@tempa{\expandafter\meaning\csname if#1\endcsname}%
      \ifx\@tempa\etb@isfalse
      \else
        \ifx\@tempa\etb@istrue
        \else
          \etb@error{\@backslashchar if#1 not a boolean}\@eha
        \fi
      \fi
      \endgroup}}

% {<name>}{<true>|<false>}

\newrobustcmd*{\setbool}[2]{%
  \ifcsundef{if#1}
    {\etb@noglobal\etb@err@nobool{#1}}
    {\ifcsundef{#1#2}
        {\etb@noglobal\etb@err@boolval{#2}}
        {\csname#1#2\endcsname}}}

% {<name>}

\newrobustcmd*{\booltrue}[1]{%
  \ifcsundef{if#1}
    {\etb@noglobal\etb@err@nobool{#1}}
    {\csname#1true\endcsname}}

% {<name>}

\newrobustcmd*{\boolfalse}[1]{%
  \ifcsundef{if#1}
    {\etb@noglobal\etb@err@nobool{#1}}
    {\csname#1false\endcsname}}

\edef\etb@istrue{\meaning\iftrue}
\edef\etb@isfalse{\meaning\iffalse}
\protected\def\etb@noglobal{\let\relax\relax}

% {<name>}{<true}{<false>}

\newcommand*{\ifbool}[1]{%
  \ifcsundef{if#1}
    {\etb@err@nobool{#1}\@gobbletwo}
    {\csname if#1\endcsname
        \expandafter\@firstoftwo
      \else
        \expandafter\@secondoftwo
      \fi}}

% {<name>}{<not true}{<not false>}

\newcommand*{\notbool}[1]{%
  \ifcsundef{if#1}
    {\etb@err@nobool{#1}\@gobbletwo}
    {\csname if#1\endcsname
        \expandafter\@secondoftwo
      \else
        \expandafter\@firstoftwo
      \fi}}

\protected\def\etb@err@nobool#1{%
  \etb@error{Boolean '\@backslashchar if#1' undefined}\@eha}

\def\etb@err@boolval#1{%
  \etb@error
    {Invalid boolean value '#1'}
    {Valid boolean values are 'true' and 'false'.}}

% {<name>}

\newrobustcmd*{\newtoggle}[1]{%
  \ifcsdef{etb@tgl@#1}
    {\etb@error{Toggle '#1' already defined}\@eha}
    {\cslet{etb@tgl@#1}\@secondoftwo}}

% {<name>}

\newrobustcmd*{\providetoggle}[1]{%
  \ifcsdef{etb@tgl@#1}
    {}
    {\cslet{etb@tgl@#1}\@secondoftwo}}

% {<name>}{<true>|<false>}

\newrobustcmd*{\settoggle}[2]{%
  \ifcsdef{etb@tgl@#1}
    {\ifcsdef{etb@toggle#2}
        {\csletcs{etb@tgl@#1}{etb@toggle#2}}
        {\etb@noglobal\etb@err@boolval{#2}}}
    {\etb@noglobal\etb@err@notoggle{#1}}}

% {<name>}

\newrobustcmd*{\toggletrue}[1]{%
  \ifcsdef{etb@tgl@#1}
    {\cslet{etb@tgl@#1}\etb@toggletrue}
    {\etb@noglobal\etb@err@notoggle{#1}}}

% {<name>}

\newrobustcmd*{\togglefalse}[1]{%
  \ifcsdef{etb@tgl@#1}
    {\cslet{etb@tgl@#1}\etb@togglefalse}
    {\etb@noglobal\etb@err@notoggle{#1}}}

\let\etb@toggletrue\@firstoftwo
\let\etb@togglefalse\@secondoftwo

% {<name>}{<true}{<false>}

\newcommand*{\iftoggle}[1]{%
  \ifcsdef{etb@tgl@#1}
    {\csname etb@tgl@#1\endcsname}
    {\etb@err@notoggle{#1}\@gobbletwo}}

% {<name>}{<not true}{<not false>}

\newcommand*{\nottoggle}[1]{%
  \ifcsdef{etb@tgl@#1}
    {\csname etb@tgl@#1\endcsname\@secondoftwo\@firstoftwo}
    {\etb@err@notoggle{#1}\@gobbletwo}}

\protected\def\etb@err@notoggle#1{%
  \etb@error{Toggle '#1' undefined}\@eha}

% {<cstoken>}{<true}{<false>}

\protected\def\etb@ifscanable#1{%
  \begingroup
  \edef\etb@resrvda{%
    \def\noexpand\etb@resrvda####1\detokenize{macro}:####2->####3&{%
      ####1\def\string\etb@resrvda####2{####3}}%
    \edef\noexpand\etb@resrvda{\noexpand\etb@resrvda\meaning#1&}}%
  \etb@resrvda
  \makeatletter
  \endlinechar\m@ne
  \newlinechar\m@ne
  \scantokens\expandafter{\etb@resrvda}%
  \expandafter\endgroup\ifx#1\etb@resrvda
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi}
"
  );

  // etoolbox.sty:1238-1246, for the macros of files and documents (2609.35897). LaTeXML's own macros keep Perl's yes,
  // since their `\meaning` is not LaTeX's (`\section`'s style arguments), until a `\patchcmd` of that text was tried: a
  // loop that patches until the text is gone ends (1906.08731's `\switcht@albion`).
  RawTeX!(
    r"
\protected\long\def\lx@etb@ifpattern#1#2{%
  \begingroup
  \edef\etb@resrvda{%
    \def\noexpand\etb@resrvda####1\detokenize{#2}####2&{%
      \endgroup\noexpand\noexpand\noexpand\ifblank{####2}}%
    \edef\noexpand\etb@resrvda{\noexpand\etb@resrvda
      \expandafter\strip@prefix\meaning#1\detokenize{#2}&}%
    \noexpand\etb@resrvda}%
  \etb@resrvda\@secondoftwo\@firstoftwo}
"
  );
  DefMacro!("\\etb@ifpattern DefToken {}", sub[(cs, search)] {
    let ours = lookup_definition(&cs)?.is_none_or(|defn| defn.get_origin().is_latexml_owned())
      && !lookup_bool(&patch_tried_key(&cs, &search));
    Ok(if ours {
      Tokens!(T_CS!("\\@firstoftwo"))
    } else {
      Tokens!(T_CS!("\\lx@etb@ifpattern"), cs, T_BEGIN!(), search, T_END!())
    })
  }, protected => true);

  // RawTeX! (not TeX!), as the blocks above: `\etb@robustify`'s `&` delimiter must be etoolbox's catcode 3, or
  // `\robustify` of a macro with parameters in a cell ends the column there (2606.11484, eczhandbook.cls:285).
  RawTeX!(
    r"
% {<string>}{<true}{<false>}

\protected\long\def\etb@ifhashcheck#1{%
  \begingroup
  \edef\etb@resrvda{\detokenize{#1}}%
  \expandafter\endgroup
  \expandafter\etb@ifhashcheck@i\meaning\etb@resrvda&}

\edef\etb@ifhashcheck@i#1&{%
  \noexpand\expandafter
  \noexpand\etb@ifhashcheck@ii
  \noexpand\strip@prefix#1\string#\string#&}

\edef\etb@ifhashcheck@ii{%
  \def\noexpand\etb@ifhashcheck@ii##1\string#\string###2&}
\etb@ifhashcheck@ii{\ifblank{#2}}

% {<cstoken>}

\newrobustcmd*{\robustify}[1]{%
  \ifundef{#1}
    {\etb@error{\string#1 undefined}\@eha}
    {\ifdefmacro{#1}
        {\ifdefltxprotect{#1}
          {\letcs\etb@resrvda{\expandafter\@gobble\string#1 }%
            \@tempswatrue}
          {\let\etb@resrvda#1%
            \@tempswafalse}%
        \ifdefparam\etb@resrvda
          {\etb@ifscanable\etb@resrvda
              {\etb@robustify\etb@resrvda
              \let#1\etb@resrvda}
              {\etb@error{Failed to robustify \string#1}
                {The command is special and cannot be
                  handled by \string\robustify.}%
              \@tempswafalse}}
          {\protected\edef#1{\expandonce\etb@resrvda}}%
        \if@tempswa
          \csundef{\expandafter\@gobble\string#1 }%
        \fi
        \undef\etb@resrvda}
        {\etb@error{\string#1 not a macro}\@eha}}}

\def\etb@robustify#1{%
  \begingroup
  \edef\etb@resrvdb{%
    \def\noexpand\etb@resrvdb####1\detokenize{macro}:####2->####3&{%
      \protected####1\def\string#1\space####2{####3}}%
    \edef\noexpand\etb@resrvdb{%
      \noexpand\etb@resrvdb\meaning#1&}}%
  \etb@resrvdb
  \etb@patchcmd@scantoks\etb@resrvdb}

%  {<cstoken>}{<search>}{<true}{<false>}
% *{<cstoken>}{<true}{<false>}

\newrobustcmd{\ifpatchable}{%
  \etb@dbg@trce\ifpatchable
  \begingroup
  \@makeother\#%
  \@ifstar\etb@ifpatchable@i\etb@ifpatchable}

\long\def\etb@ifpatchable#1#2{%
  \endgroup
  \etb@dbg@init#1%
  \ifundef{#1}
    {\etb@dbg@fail{def}\@secondoftwo}
    {\etb@dbg@info{def}%
      \ifdefmacro{#1}
        {\etb@dbg@info{mac}%
        \etb@ifscanable{#1}
          {\etb@ifhashcheck{#2}
              {\etb@dbg@info{tok}%
              \etb@ifpattern#1{#2}
                  {\etb@dbg@info{pat}%
                  \etb@dbg@info{pos}\@firstoftwo}
                  {\etb@dbg@fail{pat}\@secondoftwo}}
              {\etb@dbg@fail{hsh}\@secondoftwo}}
          {\etb@dbg@fail{tok}\@secondoftwo}}
        {\etb@dbg@fail{mac}\@secondoftwo}}}

\long\def\etb@ifpatchable@i#1{%
  \endgroup
  \etb@dbg@init#1%
  \ifundef{#1}
    {\etb@dbg@fail{def}\@secondoftwo}
    {\etb@dbg@info{def}%
      \ifdefmacro{#1}
        {\etb@dbg@info{mac}%
        \ifdefparam{#1}
          {\etb@dbg@info{prm}%
            \etb@ifscanable{#1}
              {\etb@dbg@info{tok}%
              \etb@dbg@info{pos}\@firstoftwo}
              {\etb@dbg@fail{tok}\@secondoftwo}}
          {\etb@dbg@info{prl}%
            \ifdefprotected{#1}
              {\etb@dbg@info{pro}}
              {}%
            \etb@dbg@info{pos}\@firstoftwo}}
        {\etb@dbg@fail{mac}\@secondoftwo}}}"
  );

  // latex.ltx's output routine (ltoutput.dtx) and the float-placement setters it calls
  // (ltfloat.dtx `\@floatplacement`, `\@dblfloatplacement`), which LaTeXML never runs (see
  // `\patchcmd` below).
  const OUTPUT_ROUTINE_INTERNALS: [&str; 24] = [
    "\\@outputpage",
    "\\@makecol",
    "\\@make@normalcolbox",
    "\\@opcol",
    "\\@outputdblcol",
    "\\@combinefloats",
    "\\@outputbox@attachfloats",
    "\\@combinedblfloats",
    "\\@cflt",
    "\\@cflb",
    "\\@startcolumn",
    "\\@startdblcolumn",
    "\\@doclearpage",
    "\\@specialoutput",
    "\\@floatplacement",
    "\\@dblfloatplacement",
    "\\@addtocurcol",
    "\\@addtonextcol",
    "\\@addtodblcol",
    "\\@addmarginpar",
    "\\@tryfcolumn",
    "\\@makefcolumn",
    "\\@vtryfc",
    "\\@emptycol",
  ];
  // Need to be able to examine a Macro's replacement for a match (and then replace)
  // we can only do this for token expansions, and should return failure for all else (success
  // for an output-routine internal, see below).
  DefMacro!("\\patchcmd [] DefToken {}{}{}{}", sub[(prefix,cs,search,replace,success,failure)] {
  // Like the patch, the record ends with its group; a replacement that holds the text leaves it there to be found.
  if !etb_patch_text(&replace, false).contains(&etb_patch_text(&search, false)) {
    assign_value(&patch_tried_key(&cs, &search), true, None);
  }
  // LaTeXML has no output routine: a patch to one of its internals has no effect on the
  // document, and one written against an older latex.ltx (acl2019.sty:455
  // `\patchcmd\@combinedblfloats{\box\@outputbox}{\unvbox\@outputbox}{}{\errmessage{patch failed}}`,
  // ACL/EMNLP 2019-2020) misses the 2025 body, or LaTeXML's empty stub (`\@startcolumn`). Every
  // way it can miss succeeds without patching (user ruling 2026-10-04;
  // OXIDIZED_DESIGN_DIVERGENCES #441; pdflatex 2025 takes the failure branch).
  // Witnesses 1811.00207, 1907.04380, 1909.00156, 2004.13897.
  let missed = if cs.with_cs_name(|name| OUTPUT_ROUTINE_INTERNALS.contains(&name)) {
    success.clone()
  } else {
    failure
  };
  let definition = lookup_definition(&cs)?;
  if definition.is_some() && definition.as_ref().unwrap().is_expandable() {
    let expansion = definition.as_ref().unwrap().get_expansion();
    if matches!(expansion,Some(ExpansionBody::Closure(_))) {
      Info!("unexpected", "patchcmd", format!("Patchcmd is not supported on LaTeXML-native definitions, will not patch {}", cs));
      return Ok(missed)
    }
    let Some(expansion) = expansion else {
      // Expandable but no expansion body — e.g. a Let-only alias or
      // \def\foo{} with empty body. Treat as patch-failure (driver:
      // 2105.06894 panic at unwrap).
      return Ok(missed);
    };
    let expansion_tokens = match expansion {
      ExpansionBody::Tokens(t) => t.clone(),
      _ => unreachable!(),
    };
    // etoolbox.sty:1358-1371 patches text: the macro's `\meaning` and the search and replacement texts
    // `\detokenize`d (with `#` made other, :1355 `\@makeother\#`), then rescans the result. In that text a control
    // word is always followed by a space (tex.web §262 `print_cs`), so `\patchcmd{\x}{|}{\mid}` on `o|s` rescans
    // `o\mid s` and keeps `\mid` (`etb_patch_text`); `untex`'s text, which spaces a control word only before a letter
    // already beside it, welded the replacement into `\mids` (2011.13897; Perl shares it, KNOWN_PERL_ERRORS #1091).
    // A stored body keeps a nested macro's parameter (`##1` of an inner `\def`)
    // as one PARAM token: written as `##`, as `\meaning` writes it (`#1` the
    // macro's parameter, `##1` a nested one), the round trip is exact —
    // pgfornament.sty:47-51's `\def\m ##1 ##2 {…}` in the patched
    // `\pgf@@ornamenthan` had become `\def\m #1 #2` (KNOWN_PERL_ERRORS #221).
    let string = etb_patch_text(&expansion_tokens, true);
    // etoolbox.sty:1219-1234 `\etb@ifscanable`, before the search (:1310-1328, :1359): the body must read back as
    // itself, `\ifx`-equal, or the patch fails. A robust binding hooked as `\protect \N␣` (OD #1221) holds `\N␣`, which
    // reads back as `\N`, a self-call. A body's leading space reads back (cvpr.cls:447, 2105.06361).
    let rescanned = etb_rescan_body(&string, None).map(Tokens::pack_parameters);
    if !rescanned.is_some_and(|rescanned| rescanned.is_ok_and(|rescanned| rescanned.equals(expansion_tokens.clone()))) {
      Info!("unexpected", "patchcmd", s!("Patchcmd: the body of {cs} does not read back as itself, will not patch"));
      return Ok(missed);
    }
    let search_string = etb_patch_text(&search, false);
    // etoolbox.sty:1238-1246 `\etb@ifpattern`: found when what follows the first match, the search appended, is not
    // blank (`\ifblank`), so a blank search with only spaces after it misses (`\patchcmd{\x}{ }{C}` on `ab␣`).
    let found = string.find(&search_string).is_some_and(|at| {
      !string[at + search_string.len()..].chars().chain(search_string.chars()).all(|c| c == ' ')
    });
    if found {
      // Should the token substitution happen on the actual data structure?
      // string replacement is a quick&dirty way out...
      let replace_string = etb_patch_text(&replace, false);
      // Once: etoolbox's `\etb@resrvdb` is delimited by the FIRST occurrence
      // of the search text (etoolbox.sty:1365-1366), and Perl's `s///`
      // (etoolbox.sty.ltxml:1308) has no `/g`.
      let patched = string.replacen(&search_string, &replace_string, 1);
      // etoolbox.sty:1358-1371 rebuilds the macro from its `\meaning`, whose
      // `\protected\long\outer` prefix it keeps; `[<prefix>]` replaces that
      // prefix (`[]` strips it). Perl (etoolbox.sty.ltxml:1310) installs a
      // plain macro: yquant-config.tex:594-596 patches a copy of
      // yquant-shapes.tex:26's `\protected\def\pgfshapeclippath`, which
      // yquant-draw.tex:201-211 leaves unexpanded in an `\edef` — expanded
      // there, yquant-doc ran into 1001 errors and a Fatal.
      // The rebuilt macro is `\def`ined, so its arguments end at a `\par` as the original's did (tex.web §392,
      // `Expandable::checks_par`), and always under an explicit prefix without `\long`.
      let (protected, long, outer, tex_declared) = match prefix {
        Some(prefix) => {
          let has = |primitive: &str| {
            let primitive = T_CS!(primitive);
            prefix.unlist_ref().iter().any(|t| x_equals(t, &primitive))
          };
          (has("\\protected"), has("\\long"), has("\\outer"), true)
        },
        None => match lookup_definition_stored(&cs)? {
          Some(Stored::Expandable(original)) =>
            (original.is_protected, original.is_long, original.is_outer, original.checks_par),
          _ => (false, false, false, false),
        },
      };
      let options = ExpandableOptions { protected, long, outer, tex_declared, ..Default::default() };
      // New definition in local scope
      let newline = mouth::newline_char();
      let patched = etb_rescan_body(&patched, newline)
        .unwrap_or_else(|| mouth::rescan_at_letter(TeXString::assembled(patched), newline));
      install_definition(Expandable::new(cs, definition.unwrap().get_parameters().cloned(),
          Some(patched.into()), Some(options))?, None);
      Ok(success)
    } else {
      Ok(missed)
    }
  } else {
    Info!("unexpected", "patchcmd", s!("Patchcmd is not supported on non-expandable definitions, will not patch {cs}"));
    Ok(missed)
  }
}, protected => true, peeks_by_futurelet => true);

  // L3: \apptocmd / \pretocmd support for constructor-backed environments (\X or \end<X>).
  // For an environment whose begin/end is a constructor, the faithful equivalent is the
  // env hook: \apptocmd\endX{code} ≡ \AddToHook{env/X/end}{code}, \pretocmd\endX{code}
  // ≡ \AddToHook{env/X/end}[..]{code}\DeclareHookRule{env/X/end}{..}{before}{.}.
  DefMacro!(
    "\\lx@etb@hooktocmd@nonmacro {}{}{}{}{}",
    sub[(op, cs_toks, code, success, failure)] {
      let cs_token = cs_toks.unlist().into_iter().find(|t| t.get_catcode().is_active_or_cs());
      let Some(cs) = cs_token else {
        return Ok(failure);
      };
      let cs_str = cs.to_string();
      let cs_name = cs_str.strip_prefix('\\').unwrap_or(&cs_str);

      let (env_name, hook_point) = if let Some(end_env) = cs_name.strip_prefix("end") {
        if !end_env.is_empty() {
          (end_env, "end")
        } else {
          (cs_name, "begin")
        }
      } else {
        (cs_name, "begin")
      };

      // Check whether env_name is a known constructor-backed environment
      let is_env = lookup_definition(&T_CS!(format!("\\begin{{{env_name}}}")))?.is_some()
        || lookup_definition(&T_CS!(format!("\\end{{{env_name}}}")))?.is_some();

      if !is_env {
        return Ok(failure);
      }

      let is_prepend = op.to_string().contains("prepend");

      if lookup_meaning(&T_CS!("\\AddToHook")).is_some() {
        if env_name.starts_with("verbatim") {
          let key = format!("@environment@{env_name}@at{hook_point}");
          if is_prepend {
            let mut new_tokens = code.clone().unlist();
            if let Some(existing) = lookup_tokens(&key) {
              new_tokens.extend(existing.unlist());
            }
            assign_value(&key, Tokens::new(new_tokens), Scope::Global);
          } else {
            push_value(&key, code.clone().unlist())?;
          }
        }

        let mut tokens = Vec::new();
        if is_prepend {
          tokens.push(T_CS!("\\AddToHook"));
          tokens.push(T_BEGIN!());
          tokens.extend(ExplodeText!(format!("env/{env_name}/{hook_point}")));
          tokens.push(T_END!());
          tokens.push(T_OTHER!("["));
          tokens.push(T_OTHER!("."));
          tokens.push(T_OTHER!("."));
          tokens.push(T_OTHER!("]"));
          tokens.push(T_BEGIN!());
          tokens.extend(code.unlist());
          tokens.push(T_END!());

          tokens.push(T_CS!("\\DeclareHookRule"));
          tokens.push(T_BEGIN!());
          tokens.extend(ExplodeText!(format!("env/{env_name}/{hook_point}")));
          tokens.push(T_END!());
          tokens.push(T_BEGIN!());
          tokens.push(T_OTHER!("."));
          tokens.push(T_OTHER!("."));
          tokens.push(T_END!());
          tokens.push(T_BEGIN!());
          tokens.extend(ExplodeText!("before"));
          tokens.push(T_END!());
          tokens.push(T_BEGIN!());
          tokens.push(T_OTHER!("."));
          tokens.push(T_END!());
        } else {
          tokens.push(T_CS!("\\AddToHook"));
          tokens.push(T_BEGIN!());
          tokens.extend(ExplodeText!(format!("env/{env_name}/{hook_point}")));
          tokens.push(T_END!());
          tokens.push(T_BEGIN!());
          tokens.extend(code.unlist());
          tokens.push(T_END!());
        }

        tokens.extend(success.unlist());
        Ok(Tokens::new(tokens))
      } else {
        let key = format!("@environment@{env_name}@at{hook_point}");
        if is_prepend {
          let mut new_tokens = code.unlist();
          if let Some(existing) = lookup_tokens(&key) {
            new_tokens.extend(existing.unlist());
          }
          assign_value(&key, Tokens::new(new_tokens), Scope::Global);
        } else {
          push_value(&key, code.unlist())?;
        }
        Ok(success)
      }
    }
  );

  // RawTeX! (not TeX!): the DeclareListParser bodies (line `\etb@lst@...&`)
  // use `&` as a delimiter sentinel. Perl's etoolbox.sty.ltxml sets
  // `\catcode`\&=3` (MATH_SHIFT) at file head so that subsequent `\def`
  // bodies capture `&` as MATH_SHIFT, not ALIGN_TAB. Compile-time TeX!
  // tokenizes with default catcodes (`&` = ALIGN_TAB), so when
  // `\docsvlist{a,b,c}` runs inside `\begin{align*}...\end{align*}`, the
  // sentinel `&` triggers a column break and unwinds the math frame —
  // 9-error cascade in driver 2108.09184. RawTeX! re-tokenizes at runtime
  // when the etoolbox catcode override is in effect.
  RawTeX!(
    r"
\newcommand{\etb@patchcmd}[4][########1]{%
  \etb@ifpatchable#2{#3}
    {\etb@dbg@succ{ret}%
      \begingroup
      \edef\etb@resrvda{%
        \def\noexpand\etb@resrvda####1\detokenize{macro:}####2->####3&{%
          #1\def\string\etb@resrvda\space####2{\noexpand\etb@resrvdb####3&}}%
        \def\noexpand\etb@resrvdb####1\detokenize{#3}####2&{%
          ####1\detokenize{#4}####2}%
        \edef\noexpand\etb@resrvda{%
          \noexpand\etb@resrvda\meaning#2&}}%
      \etb@resrvda
      \etb@patchcmd@scantoks\etb@resrvda
      \let#2\etb@resrvda
      \undef\etb@resrvda
      \@firstoftwo}%
    {\@secondoftwo}}

\def\etb@patchcmd@scantoks#1{%
  \edef\etb@resrvda{\endgroup
    \endlinechar\m@ne
    \unexpanded{\makeatletter\scantokens}{#1}%
    \endlinechar\the\endlinechar\relax
    \catcode\number`\@=\the\catcode`\@\relax}%
  \etb@resrvda}

% {<cstoken>}{<code>}{<success>}{<failure>}

\newrobustcmd*{\apptocmd}{%
  \etb@dbg@trce\apptocmd
  \begingroup
  \@makeother\#%
  \etb@hooktocmd\etb@append}

\newrobustcmd*{\pretocmd}{%
  \etb@dbg@trce\pretocmd
  \begingroup
  \@makeother\#%
  \etb@hooktocmd\etb@prepend}

\long\def\etb@hooktocmd#1#2#3{%
  \endgroup
  \etb@dbg@init#2%
  \ifundef{#2}
    {\etb@dbg@fail{def}\@secondoftwo}
    {\etb@dbg@info{def}%
      \lx@etb@ifdefmacro{#2}
        {\etb@dbg@info{mac}%
        \ifdefparam{#2}
          {\etb@dbg@info{prm}%
            \etb@ifscanable{#2}
              {\etb@ifhashcheck{#3}
                {\etb@dbg@info{tok}%
                  \etb@dbg@succ{ret}%
                  \etb@hooktocmd@i#1#2{#3}%
                  \@firstoftwo}
                {\etb@dbg@fail{hsh}\@secondoftwo}}
              {\etb@dbg@fail{tok}\@secondoftwo}}
          {\etb@dbg@info{prl}%
            \lx@etb@unlock
            \lx@etb@robustmacro#2{}%
            \ifdefprotected{#2}
              {\etb@dbg@info{pro}%
              \etb@dbg@succ{red}%
              \protected}
              {\etb@dbg@succ{red}}%
            \edef#2{#1{\expandonce#2}{\unexpanded{#3}}}%
            \lx@etb@relock
            \@firstoftwo}}
        {\lx@etb@hooktocmd@nonmacro{#1}{#2}{#3}}}}

\long\def\etb@hooktocmd@i#1#2#3{%
  \begingroup
  \edef\etb@resrvda{%
    \def\noexpand\etb@resrvda####1\detokenize{macro}:####2->####3&{%
      ####1\def\string\etb@resrvda\space####2{#1{####3}{\detokenize{#3}}}}%
    \edef\noexpand\etb@resrvda{%
      \noexpand\etb@resrvda\meaning#2&}}%
  \etb@resrvda
  \etb@patchcmd@scantoks\etb@resrvda
  \lx@etb@unlock
  \let#2\etb@resrvda
  \lx@etb@relock
  \undef\etb@resrvda}

\long\def\etb@append#1#2{#1#2}
\long\def\etb@prepend#1#2{#2#1}

\newrobustcmd*{\tracingpatches}{%
  \etb@info{Enabling tracing}%
  \input{etoolbox.def}%
  \global\let\tracingpatches\relax}
\@onlypreamble\tracingpatches

\let\etb@dbg@trce\@gobble
\let\etb@dbg@init\@gobble
\let\etb@dbg@info\@gobble
\let\etb@dbg@succ\@gobble
\let\etb@dbg@fail\@gobble

% {<numeral>}

\newcommand{\rmntonum}[1]{%
  \ifblank{#1}
    {}
    {\expandafter\etb@rti@end\number\numexpr
      \expandafter\etb@rti@prs\detokenize{#1}&\relax}}

\def\etb@rti@prs#1#2{%
  \ifx&#1%
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi
  {#1#2}
  {\ifx&#2%
      \expandafter\@firstoftwo
    \else
      \expandafter\@secondoftwo
    \fi
    {\etb@rti@chk#1+\etb@rti@num#1#2}
    {\etb@rti@chk#1\etb@rti@chk#2%
    \ifnum\etb@rti@num#1<\etb@rti@num#2 %
      \expandafter\@firstoftwo
    \else
      \expandafter\@secondoftwo
    \fi
    {+\etb@rti@num#2-\etb@rti@num#1\etb@rti@prs}
    {+\etb@rti@num#1\etb@rti@prs#2}}}}

\def\etb@rti@chk#1{%
  \ifcsname etb@rmn@#1\endcsname
  \else
    \expandafter\etb@rti@brk
  \fi}

\def\etb@rti@brk#1&{+\z@&-1}
\def\etb@rti@end#1&#2\relax{\ifblank{#2}{#1}{#2}}
\def\etb@rti@num#1{\csname etb@rmn@#1\endcsname}

\chardef\etb@rmn@i=1
\chardef\etb@rmn@I=1
\chardef\etb@rmn@v=5
\chardef\etb@rmn@V=5
\chardef\etb@rmn@x=10
\chardef\etb@rmn@X=10
\chardef\etb@rmn@l=50
\chardef\etb@rmn@L=50
\chardef\etb@rmn@c=100
\chardef\etb@rmn@C=100
\mathchardef\etb@rmn@d=500
\mathchardef\etb@rmn@D=500
\mathchardef\etb@rmn@m=1000
\mathchardef\etb@rmn@M=1000

% {<numeral>}{<true>}{<false>}

\newcommand{\ifrmnum}[1]{%
  \ifblank{#1}
    {\@secondoftwo}
    {\expandafter\etb@ifr@prs\detokenize{#1}\relax}}

\def\etb@ifr@prs#1{%
  \ifx\relax#1%
    \expandafter\@firstoftwo
  \else
    \ifcsname etb@rmn@#1\endcsname
      \expandafter\expandafter
      \expandafter\etb@ifr@prs
    \else
      \expandafter\expandafter
      \expandafter\etb@ifr@brk
    \fi
  \fi}

\def\etb@ifr@brk#1\relax{\@secondoftwo}

% <*>{<command>}{<separator>}

\newrobustcmd*{\DeclareListParser}{%
  \@ifstar
    {\etb@defparser\etb@defparser@arg}
    {\etb@defparser\etb@defparser@do}}

\def\etb@defparser#1#2#3{%
  \@ifdefinable#2{#1{#2}{#3}}}

\def\etb@defparser@do#1#2{%
  \ifblank{#2}{\long\def#1##1{%
    \etb@lst@@notoken@do##1\etb@lst@q@end&}}
    {\etb@defparser@do@aux{#1}{#2}}}

\def\etb@defparser@do@aux#1#2{%
  \begingroup
  \edef\@tempa{\endgroup
    \long\def\noexpand#1####1{%
      \expandafter\noexpand
      \csname etb@lst@\expandafter\@gobble\string#1\endcsname
      \noexpand\@nil####1\noexpand#2\noexpand\etb@lst@q@end\noexpand#2&}%
    \long\csdef{etb@lst@\expandafter\@gobble\string#1}%
      ####1\noexpand#2{%
      \noexpand\expandafter\noexpand\ifx\noexpand\expandafter
      \noexpand\etb@lst@q@end\noexpand\@gobble####1\noexpand\@empty
        \noexpand\expandafter\noexpand\@firstoftwo
      \noexpand\else
        \noexpand\expandafter\noexpand\@secondoftwo
      \noexpand\fi
        {\noexpand\listbreak}
        {\noexpand\etb@listitem\noexpand\do{####1}%
          \expandafter\noexpand
          \csname etb@lst@\expandafter\@gobble\string#1\endcsname
    \noexpand\@nil}}}%
  \@tempa}

\long\def\etb@lst@@notoken@do#1{%
  \ifx\etb@lst@q@end#1\@empty
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi
    {\listbreak}
    {\do{#1}%
    \etb@lst@@notoken@do}}

\def\etb@lst@q@end{\etb@lst@q@end}

\def\etb@defparser@arg#1#2{%
  \ifblank{#2}{\long\def#1##1##2{%
    \etb@lst@@notoken@arg{##1}##2\etb@lst@q@end&}}
    {\etb@defparser@arg@aux{#1}{#2}}}

\def\etb@defparser@arg@aux#1#2{%
  \begingroup
  \edef\@tempa{\endgroup
    \long\def\noexpand#1####1####2{%
      \expandafter\noexpand
      \csname etb@lst@\expandafter\@gobble\string#1\endcsname
      {####1}\noexpand\@nil####2\noexpand#2\noexpand\etb@lst@q@end\noexpand#2&}%
    \long\csdef{etb@lst@\expandafter\@gobble\string#1}####1####2\noexpand#2{%
      \noexpand\expandafter\noexpand\ifx\noexpand\expandafter
      \noexpand\etb@lst@q@end\noexpand\@gobble####2\noexpand\@empty
        \noexpand\expandafter\noexpand\@firstoftwo
      \noexpand\else
        \noexpand\expandafter\noexpand\@secondoftwo
      \noexpand\fi
        {\noexpand\listbreak}
        {\noexpand\etb@listitem{####1}{####2}%
          \expandafter\noexpand
          \csname etb@lst@\expandafter\@gobble\string#1\endcsname
          {####1}\noexpand\@nil}}}%
  \@tempa}

\long\def\etb@lst@@notoken@arg#1#2{%
  \ifx\etb@lst@q@end#2\@empty
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi
    {\listbreak}
    {#1{#2}%
    \etb@lst@@notoken@arg{#1}}}

\long\def\etb@listitem#1#2{%
  \expandafter\ifblank\expandafter{\@gobble#2}
    {}
    {\expandafter\etb@listitem@i
      \expandafter{\@secondoftwo#2}{#1}}}
\long\def\etb@listitem@i#1#2{#2{#1}}

\newcommand*{\listbreak}{}
\long\def\listbreak#1&{}

% {<item1>,<item2>,...} => \do{<item1>}\do{<item2>}...

\DeclareListParser{\docsvlist}{,}

% {<handler>}{<item1>,<item2>,...} => <handler>{<item1>}<handler>{<item2>}...

\DeclareListParser*{\forcsvlist}{,}

% {<listmacro>}{<string>}

\newrobustcmd{\listadd}[2]{%
  \ifblank{#2}{}{\appto#1{#2|}}}
\newrobustcmd{\listeadd}[2]{%
  \begingroup
  \edef\etb@tempa{\endgroup\noexpand\ifblank{#2}}%
  \etb@tempa{}{\eappto#1{#2|}}}
\newrobustcmd{\listgadd}[2]{%
  \ifblank{#2}{}{\gappto#1{#2|}}}
\newrobustcmd{\listxadd}[2]{%
  \begingroup
  \edef\etb@tempa{\endgroup\noexpand\ifblank{#2}}%
  \etb@tempa{}{\xappto#1{#2|}}}

% {<listcsname>}{<string>}

\newrobustcmd{\listcsadd}[1]{%
  \expandafter\listadd\csname#1\endcsname}
\newrobustcmd{\listcseadd}[1]{%
  \expandafter\listeadd\csname#1\endcsname}
\newrobustcmd{\listcsgadd}[1]{%
  \expandafter\listgadd\csname#1\endcsname}
\newrobustcmd{\listcsxadd}[1]{%
  \expandafter\listxadd\csname#1\endcsname}

% {<listmacro>}{<string>}

\newrobustcmd{\listremove}[2]{%
  \etb@listremove{#1}{#2}\def}
\newrobustcmd{\listgremove}[2]{%
  \etb@listremove{#1}{#2}\gdef}

\protected\long\def\etb@listremove#1#2#3{%
  \ifblank{#2}
    {}
    {\ifinlist{#2}{#1}{%
      \begingroup
      \def\etb@tempa##1|#2|##2&{\endgroup
        \expandafter#3\expandafter#1\expandafter{\@gobble##1|##2}}%
    \expandafter\etb@tempa\expandafter|#1&}{}}%
}

% {<listcsname>}{<string>}

\newrobustcmd{\listcsremove}[1]{%
  \expandafter\listremove\csname#1\endcsname}
\newrobustcmd{\listcsgremove}[1]{%
  \expandafter\listgremove\csname#1\endcsname}

% {<string>}{<listmacro>}{<true>}{<false>}

\newrobustcmd{\ifinlist}[2]{%
  \begingroup
  \def\etb@tempa##1|#1|##2&{\endgroup
    \ifblank{##2}\@secondoftwo\@firstoftwo}%
  \expandafter\etb@tempa\expandafter|#2|#1|&}

\newrobustcmd{\xifinlist}[1]{%
  \begingroup
  \edef\etb@tempa{\endgroup\ifinlist{#1}}%
  \etb@tempa}

% {<string>}{<listcsname>}{<true>}{<false>}

\newrobustcmd{\ifinlistcs}[2]{%
  \expandafter\etb@ifinlistcs@i\csname #2\endcsname{#1}}
\long\def\etb@ifinlistcs@i#1#2{\ifinlist{#2}{#1}}

\newrobustcmd{\xifinlistcs}[1]{%
  \begingroup
  \edef\etb@tempa{\endgroup\ifinlistcs{#1}}%
  \etb@tempa}

% {<handler>}{<listmacro>} => <handler>{<item1>}<handler>{<item2>}...

\newcommand*{\forlistloop}[2]{%
  \expandafter\etb@forlistloop\expandafter{#2}{#1}}

\long\def\etb@forlistloop#1#2{\etb@forlistloop@i{#2}#1|\etb@lst@q@end|&}

\long\def\etb@forlistloop@i#1#2|{%
  \ifx\etb@lst@q@end#2\@empty
    \expandafter\@firstoftwo
  \else
    \expandafter\@secondoftwo
  \fi
    {\listbreak}
    {\ifblank{#2}
      {}
      {#1{#2}}%
      \etb@forlistloop@i{#1}}}

% {<handler>}{<listcsname>} => <handler>{<item1>}<handler>{<item2>}...

\newcommand*{\forlistcsloop}[2]{%
  \expandafter\expandafter\expandafter\etb@forlistloop
  \expandafter\expandafter\expandafter{\csname#2\endcsname}{#1}}

% {<listmacro>} => \do{<item1>}\do{<item2>}...

\newcommand*{\dolistloop}{\forlistloop\do}

% {<listcsname>} => \do{<item1>}\do{<item2>}...

\newcommand*{\dolistcsloop}{\forlistcsloop\do}

"
  );
  //======================================================================
  // 2.5 Additional Document Hooks
  // \AfterPreamble
  // \AtEndPreamble
  // \AfterEndPreamble
  // \AfterEndDocument
  // Under a 2020-10+ format these are `\AddToHook{begindocument/before}` etc.
  // (etoolbox.sty:1740-1746), so they accept the hook system's optional
  // `[label]` — tcbdocumentation.code.tex:69 `\AtEndPreamble[tcolorbox]{…}`
  // defines `\meta`; without the `[]` the label was read as the code and the
  // real code executed at once (witness: xassoccnt_doc `undefined:\meta`).
  // Same treatment as `\AtBeginDocument[]{}` (Perl 93f875a6). They are
  // `\newrobustcmd*`s (etoolbox.sty:1744-1746; `\AfterPreamble` is
  // `\AtBeginDocument`), which a number scan does not run: see `\newrobustcmd`
  // above.
  DefMacro!("\\AfterPreamble[]{}", sub[(_label, arg)] {
  if lookup_bool_sym(pin!("inPreamble")) {
    push_value("@at@begin@document", arg.unlist())?;
    Tokens!()
  } else {
    arg
  }}, protected => true, peeks_by_futurelet => true);
  // `\AtEndPreamble` is literally `\AddToHook{begindocument/before}`
  // (etoolbox.sty:1743), so its code runs IN ORDER with the other
  // `begindocument/before` chunks: doc.sty:907-910 loads hypdoc (→ hyperref)
  // from that hook, and liftarm.tex:39 / wheelchart.tex:128 `\AtEndPreamble
  // {\hypersetup{…}}` under ltxdoc rely on being queued after it. The
  // private `@document@preamble@atend` list fires BEFORE the L3 hook
  // (latex_constructs.rs `\document`), so `\hypersetup` was still undefined.
  // etoolbox.sty:1743 `\newrobustcmd*{\AtEndPreamble}{\AddToHook{begindocument/before}}`.
  DefMacro!("\\AtEndPreamble", r"\AddToHook{begindocument/before}", protected => true);
  // etoolbox.sty:1745 `\AfterEndPreamble` is `\AddToHook{begindocument/end}` on a 2020+ format:
  // a one-time hook, so code added once it has run executes at once (Perl etoolbox.sty.ltxml:1718
  // queues it on a list nothing reads again, dropping it).
  // (a stand-in's copy registers no document-time code: `state::copy_provides_defers`; mdpi.cls:1089)
  DefMacro!("\\AfterEndPreamble[]{}", sub[(_label, arg)] {
  if copy_provides_defers("\\AfterEndPreamble") {
    Tokens!()
  } else if lookup_bool("@document@preamble@afterend@done") {
    arg
  } else {
    push_value("@document@preamble@afterend", arg.unlist())?;
    Tokens!()
  }},
  protected => true, peeks_by_futurelet => true);
  // etoolbox.sty:1746 `\AddToHook{enddocument/end}` on a 2020+ format; the end-document code runs it for its side
  // effects (sect02.rs `\lx@enddocument@late`). Perl's `@after@end@document` list is read by nothing.
  DefMacro!("\\AfterEndDocument[]{}", sub[(label, arg)] {
  if copy_provides_defers("\\AfterEndDocument") {
    Tokens!()
  } else if lookup_meaning(&T_CS!("\\AddToHook")).is_some() {
    add_to_hook_tokens("enddocument/end", label, arg)
  } else {
    push_value("@after@end@document", arg.unlist())?;
    Tokens!()
  } },
  protected => true, peeks_by_futurelet => true);

  // Perl's `\AtEndDocument{\let\AfterEndPreamble\@gobble}` (etoolbox.sty.ltxml:1724) is
  // etoolbox.sty:1781, after the `\endinput` a 2020+ format takes at :1746: there the hook runs
  // code added at the document's end too (and `\@gobble` took a `[label]`'s `[`).
  //======================================================================
  // 2.6 Environment Hooks

  if lookup_meaning(&T_CS!("\\AddToHook")).is_some() {
    // etoolbox.sty:1853-1874 `\newrobustcmd`s onto the kernel's `env/<env>/<point>` hooks; verbatim fires its own
    // (`before_digest_verbatim`), so no private store is kept for it (QA47B).
    DefMacro!("\\AtBeginEnvironment [] {}{}", sub[(label, env, code)] { add_to_env_hook("begin", label, env, code) },
      protected => true, peeks_by_futurelet => true);
    DefMacro!("\\AtEndEnvironment [] {}{}", sub[(label, env, code)] { add_to_env_hook("end", label, env, code) },
      protected => true, peeks_by_futurelet => true);
    DefMacro!("\\BeforeBeginEnvironment [] {}{}", sub[(label, env, code)] { add_to_env_hook("before", label, env, code) },
      protected => true, peeks_by_futurelet => true);
    DefMacro!("\\AfterEndEnvironment [] {}{}", sub[(label, env, code)] { add_to_env_hook("after", label, env, code) },
      protected => true, peeks_by_futurelet => true);
  } else {
    DefMacro!("\\AtBeginEnvironment{}{}", sub[(arg1,arg2)] {
      push_value(&format!("@environment@{}@atbegin", environment_name(arg1)?), arg2.unlist())?; },
      protected => true, peeks_by_futurelet => true);
    DefMacro!("\\AtEndEnvironment{}{}", sub[(arg1,arg2)] {
      push_value(&format!("@environment@{}@atend", environment_name(arg1)?), arg2.unlist())?; },
      protected => true, peeks_by_futurelet => true);
    DefMacro!("\\BeforeBeginEnvironment{}{}", sub[(arg1,arg2)] {
      push_value(&format!("@environment@{}@beforebegin", environment_name(arg1)?), arg2.unlist())?; },
      protected => true, peeks_by_futurelet => true);
    DefMacro!("\\AfterEndEnvironment{}{}", sub[(arg1,arg2)] {
      push_value(&format!("@environment@{}@afterend", environment_name(arg1)?), arg2.unlist())?; },
      protected => true, peeks_by_futurelet => true);
  }

  // \PatchFailed — used as the failure-callback in
  // `\apptocmd{cs}{add}{success}{\PatchFailed}` invocations
  // (e.g. tkz-euclide.sty L71). When the patch couldn't be applied
  // it's typically a TeX-level signal not relevant to our pipeline;
  // stub as a no-op so callers don't crash on undefined CS.
  // Witnesses: 2405.19979, 2405.19935 (both tkz-euclide).
  def_macro_noop("\\PatchFailed")?;

  // LaTeXML-only: `\robustify` of a NATIVE binding is a no-op. In LaTeX every such command is a macro, robust or
  // not, and etoolbox.sty:1267-1289 rebuilds it from its `\meaning`; ours is a closure, a constructor or a math
  // primitive, already robust, whose rebuild set the text "CODE(…)" (`\robustify{\cite}`, 2110.11931, mnras), or
  // stopped at "not a macro" (`\robustify\uline`, `\sum`, `\it`: 1508.06145, 1702.00233; yquant-doc.tex L244
  // `\robustify\bmod`). A LaTeX-robust command (`\protect \ref  `, `\ifdefltxprotect`, etoolbox.sty:1271-1273)
  // is tested on its inner `\ref `: the rebuild left `\ref` an undefined `\etb@resrvda` and lost the reference
  // (wiley-article.cls:771-775 `\robustify{\ref}`/`{\cite}`: 1812.10085, 2210.15126; Perl the same, KNOWN_PERL_ERRORS
  // #902). A TeX primitive, a register or a chardef keeps etoolbox's Error, as in TeX (`native_macro_in_latex`).
  // OD #1092. Guards `perfect_kernel_batch69b::robustify_ltx_protected_native_cite`,
  // `perfect_kernel_batchclustfix3::robustify_of_a_native_binding`,
  // `perfect_kernel_batchregfixn1::robustify_a_protected_binding_macro`.
  DefMacro!("\\lx@ifnativecmd{}{}{}", sub[(cs, yes, no)] {
    let native = matches!(cs.unlist_ref().as_slice(), [t] if native_macro_in_latex(t));
    Ok(if native { yes } else { no })
  });
  // A command with an optional argument reads it itself here, where LaTeX's is `\@protected@testopt\cs\\cs{<default>}`
  // without parameters, which etoolbox.sty:1276-1284 makes `\protected` as it is: that body, not our `\meaning`'s two
  // plain arguments (1910.09056, 2506.23954, 2407.20018).
  DefMacro!("\\lx@robustify@testopt{}{}{}", sub[(source, cs, otherwise)] {
    let Some(call) = testopt_call_of(&source) else { return Ok(otherwise); };
    Ok(Tokens!(T_CS!("\\protected"), T_CS!("\\edef"), cs, T_BEGIN!(), T_CS!("\\unexpanded"), T_BEGIN!(), call,
      T_END!(), T_END!()))
  });
  RawTeX!(
    r"
\let\lx@saved@robustify\robustify
\protected\def\robustify#1{%
  \lx@ifnativecmd{#1}{}{%
    \ifdefltxprotect{#1}%
      {\expandafter\lx@robustify@ltxprotect\csname\expandafter\@gobble\string#1 \endcsname#1}%
      {\lx@robustify@testopt{#1}{#1}{\lx@saved@robustify{#1}}}}}
\def\lx@robustify@ltxprotect#1#2{%
  \lx@ifnativecmd{#1}{}{\lx@robustify@testopt{#1}{#2}{\lx@saved@robustify{#2}}}}
"
  );
});
