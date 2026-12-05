use crate::prelude::*;

/// The AMS environments empheq's `overload` option gives an optional `[<empheq options>]` (empheq.sty:961-1066, at
/// `\AtBeginDocument`; `multline` under the default `newmultline`). `alignat` reads its column count first.
const OVERLOADED: [&str; 12] = [
  "equation",
  "equation*",
  "gather",
  "gather*",
  "align",
  "align*",
  "flalign",
  "flalign*",
  "multline",
  "multline*",
  "alignat",
  "alignat*",
];

#[rustfmt::skip]
LoadDefinitions!({
  // empheq.sty:37-55: `overload` (and `overload2`, which adds `\[…\]`) gives the AMS environments empheq's options;
  // the rest go to mathtools.
  DeclareOption!("overload", { assign_value("empheq_overload", true, None); });
  DeclareOption!("overload2", { assign_value("empheq_overload", true, None); });
  DeclareOption!("oldmultline", None);
  DeclareOption!("newmultline", None);
  DeclareOption!("ntheorem", None);
  DeclareOption!(None, {
    Digest!("\\PassOptionsToPackage{\\CurrentOption}{mathtools}")?;
  });
  ProcessOptions!();
  RequirePackage!("amsmath");
  RequirePackage!("mathtools");
  RequirePackage!("keyval");

  DefMacro!("\\empheqset{}", None);

  // The options of `{empheq}` and of an overloaded AMS environment (empheq.sty:785-838 `\EQ_options_name:`): `left`
  // and `right` are math set before and after the display, which stays as written — the first and the last cell of
  // the alignment receive them (`\begin{align}[left={F(x)=\empheqlbrace}]`, 1410.0933, 1906.02657, 2210.09120); the
  // boxes are styling, not kept. Perl's binding (empheq.sty.ltxml) reads and drops them all, the left-hand side too.
  RawTeX!(r"\def\lx@empheq@left{}\def\lx@empheq@right{}%
    \define@key{lx@EmphEq}{left}{\def\lx@empheq@left{#1}}%
    \define@key{lx@EmphEq}{right}{\def\lx@empheq@right{#1}}%
    \define@key{lx@EmphEq}{box}{}\define@key{lx@EmphEq}{innerbox}{}%
    \define@key{lx@EmphEq}{outerbox}{}\define@key{lx@EmphEq}{marginbox}{}%
    \def\lx@empheq@setkeys#1{\def\lx@empheq@left{}\def\lx@empheq@right{}\setkeys{lx@EmphEq}{#1}}%
    \def\lx@empheq@go#1#2#3{\if\relax\detokenize{#1}\relax\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi
      {\csname lx@empheq@AmS@#2\endcsname#3}{\csname lx@empheq@AmS@#2\endcsname#3\lx@empheq@lead{#1}}}%
    \def\lx@empheq@resume{\expandafter\lx@empheq@lead@next\expandafter{\lx@empheq@left}}%
    \def\lx@empheq@ov#1#2[#3]{\lx@empheq@setkeys{#3}\expandafter\lx@empheq@go\expandafter{\lx@empheq@left}{#1}{#2}}%
    \def\lx@empheq@peek#1#2{\@ifnextchar[{\lx@empheq@ov{#1}{#2}}{\lx@empheq@ov{#1}{#2}[]}}%
    \def\lx@empheq@peekarg#1#2{\lx@empheq@peek{#1}{{#2}}}");

  // `left` opens the first cell, read as the alignment reads a cell's head (tex.web §785 `align_peek`). A body that
  // opens with no cell (`\noalign`, `\hline`, `\intertext`) passes it on to the first cell after it; one that opens
  // with a `\multicolumn`, whose `\omit` must come first (§1129), puts it in the spanned cell's content (2601.10115).
  DefMacro!("\\lx@empheq@lead{}", sub[(left)] { empheq_lead(left, true) });
  DefMacro!("\\lx@empheq@lead@next{}", sub[(left)] { empheq_lead(left, false) });

  // The AMS environments as amsmath left them, which `{empheq}` runs (and, under `overload`, the environments of the
  // same name): `\lx@empheq@AmS@<env>`/`\lx@empheq@AmS@end<env>`, after `\<env>`/`\end<env>`.
  let overload = lookup_bool("empheq_overload");
  for env in OVERLOADED {
    let (begin, end) = (s!("\\{env}"), s!("\\end{env}"));
    if !is_defined(&begin) || !is_defined(&end) {
      continue;
    }
    Let!(T_CS!(s!("\\lx@empheq@AmS@{env}")), T_CS!(begin.clone()));
    Let!(T_CS!(s!("\\lx@empheq@AmS@end{env}")), T_CS!(end.clone()));
    if overload {
      // empheq.sty:964-975 `\EQ_renew_ams_environment:n`: `\renewenvironment{<env>}[1][]`; alignat's count first
      // (:1013-1029). An environment that is a constructor (`\begin{equation}`, which `\begin` runs before
      // `\equation`) takes the option there, and keeps its own end (no `right`). The definitions keep their lock.
      let constructor_cs = s!("\\begin{{{env}}}");
      let constructor = is_defined(&constructor_cs);
      let (begin, target) = if constructor {
        Let!(T_CS!(s!("\\lx@empheq@AmS@begin@{env}")), T_CS!(constructor_cs.clone()));
        (constructor_cs, s!("begin@{env}"))
      } else {
        (begin, env.to_string())
      };
      let peek = if env.starts_with("alignat") {
        s!("\\lx@empheq@peekarg{{{target}}}")
      } else {
        s!("\\lx@empheq@peek{{{target}}}{{}}")
      };
      let lock = |cs: &str| Some(ExpandableOptions { locked: lookup_bool(&s!("{cs}:locked")), ..Default::default() });
      let begin_lock = lock(&begin);
      def_macro(T_CS!(begin), None, TokenizeInternal!(TeXString::assembled(peek)), begin_lock)?;
      if !constructor {
        let end_lock = lock(&end);
        let right = TokenizeInternal!(TeXString::assembled(s!("\\lx@empheq@right\\csname lx@empheq@AmS@end{env}\\endcsname")));
        def_macro(T_CS!(end), None, right, end_lock)?;
      }
    }
  }

  // Just pass on to the ams environment
  // Usually \begin{empheq}{amsenv} ==> \begin{amsenv}
  // but note specialcase: \begin{empheq}{alignat=2} ==> \begin{alignat}{2} !!!
  // The options' `left` opens the environment's first cell (`\lx@empheq@lead`), `right` closes its last (above).
  DefMacro!("\\empheq[]{}",
    "\\lx@empheq@setkeys{#1}\\lx@empheq#2==\\end");

  RawTeX!(r"\def\lx@empheq #1=#2=#3\end{%
    \expandafter\def\expandafter\endempheq\expandafter{\expandafter\lx@empheq@right
      \csname lx@empheq@AmS@end#1\endcsname}%
    \if.#2.\def\lx@empheq@args{}\else\def\lx@empheq@args{{#2}}\fi
    \expandafter\lx@empheq@go\expandafter{\lx@empheq@left}{#1}{\lx@empheq@args}}");

  // empheq.sty:839-882 `\DeclareLeftDelimiter`/`\DeclareRightDelimiter`: `\empheq<delim>` and `\empheqbig<delim>`
  // (`\empheqlbrace`, `\empheqbigrangle`, …), the delimiter grown to the display's height (`\left#2…\right.`, its
  // phantom and kerns presentational), then the optional material.
  RawTeX!(r"\newcommand*\DeclareLeftDelimiter[2][]{%
      \@namedef{empheq\expandafter\@gobble\string#2}{\left#2\right.#1}%
      \@namedef{empheqbig\expandafter\@gobble\string#2}{\left#2\right.#1}}%
    \newcommand*\DeclareRightDelimiter[2][]{%
      \@namedef{empheq\expandafter\@gobble\string#2}{#1\left.\right#2}%
      \@namedef{empheqbig\expandafter\@gobble\string#2}{#1\left.\right#2}}%
    \DeclareLeftDelimiter{\lbrace}\DeclareRightDelimiter{\rbrace}%
    \DeclareLeftDelimiter{\lbrack}\DeclareRightDelimiter{\rbrack}%
    \DeclareLeftDelimiter{\langle}\DeclareRightDelimiter{\rangle}%
    \DeclareLeftDelimiter{\lvert}\DeclareRightDelimiter{\rvert}%
    \DeclareLeftDelimiter{\lVert}\DeclareRightDelimiter{\rVert}%
    \DeclareLeftDelimiter{\lfloor}\DeclareRightDelimiter{\rfloor}%
    \DeclareLeftDelimiter{\lceil}\DeclareRightDelimiter{\rceil}%
    \DeclareLeftDelimiter{\lparen}\DeclareRightDelimiter{\rparen}");
});

/// `\lx@empheq@lead{<left>}`: the `left` material set where the alignment's first cell begins (above);
/// `\lx@empheq@lead@next` (`first` false) after a leading `\noalign`'s group.
fn empheq_lead(left: Tokens, first: bool) -> Result<Tokens> {
  // only before an alignment's first row: an `{equation}` or a cell of an outer table takes `left` as it comes
  let first_row = !first
    || lookup_alignment().is_some_and(|alignment| {
      alignment.alignment_cell().is_some_and(|cell| {
        let cell = cell.borrow();
        !cell.is_in_row() && cell.rows().is_empty()
      })
    });
  if !first_row {
    return Ok(left);
  }
  let multicolumn = T_CS!("\\lx@alignment@multicolumn");
  // TeX sets `left` in a box before the alignment (empheq.sty:147-149), where `\\` and `\tabularnewline` break a line
  // and never end a row: the spanned cell's copy lets them to `\lx@newline` in a `\begingroup`, as `\multicolumn`
  // does in a `p` cell (tex_tables.rs). A tab or `\cr` of `left` outside an environment cannot be fenced in the
  // alignment, so `left` then stays in front of the `\multicolumn`/`\omit` ("`\omit` cannot be used here", the text
  // kept).
  let fenced = !has_bare_column_end(&left);
  let ensuremath = |left: Tokens| {
    let newline = T_CS!("\\lx@newline");
    Tokens!(
      T_CS!("\\ensuremath"),
      T_BEGIN!(),
      T_CS!("\\begingroup"),
      Tokens!(
        T_CS!("\\let"),
        T_CS!("\\\\"),
        newline,
        T_CS!("\\let"),
        T_CS!("\\tabularnewline"),
        newline
      ),
      left,
      T_CS!("\\endgroup"),
      T_END!()
    )
  };
  let mut head = Vec::new();
  while let Some(token) = read_x_token_cell_head_stopping_at(|t| x_equals(t, &multicolumn))? {
    if token == T_SPACE!()
      || token == T_CS!("\\par")
      || token.defined_as(&T_CS!("\\crcr"))
      || token.defined_as(&T_CS!("\\lx@hidden@crcr"))
    {
      head.push(token);
    } else if x_equals(&token, &multicolumn) {
      let (span, spec, body) = (
        read_arg(ExpansionLevel::Off)?,
        read_arg(ExpansionLevel::Off)?,
        read_arg(ExpansionLevel::Off)?,
      );
      let body = if fenced {
        Tokens!(ensuremath(left), body)
      } else {
        head.extend(left.unlist());
        body
      };
      head.push(token);
      for arg in [span, spec, body] {
        head.extend(Tokens!(T_BEGIN!(), arg, T_END!()).unlist());
      }
      return Ok(Tokens::new(head));
    } else if token.defined_as(&T_CS!("\\noalign")) {
      // §785 `scan_left_brace`, past spaces and `\relax`: `left` waits for the group's end
      let mut skipped = vec![token];
      let brace = loop {
        match read_token()? {
          Some(t) if t.get_catcode() == Catcode::SPACE || t.defined_as(&TOKEN_RELAX) => {
            skipped.push(t)
          },
          other => break other,
        }
      };
      match brace {
        Some(brace) if brace.get_catcode() == Catcode::BEGIN => {
          head.extend(skipped);
          head.extend([brace, T_CS!("\\aftergroup"), T_CS!("\\lx@empheq@resume")]);
          return Ok(Tokens::new(head));
        },
        other => {
          if let Some(other) = other {
            unread_one(other);
          }
          head.extend(left.unlist());
          head.extend(skipped);
          return Ok(Tokens::new(head));
        },
      }
    } else if token.defined_as(&T_CS!("\\omit")) {
      if fenced {
        head.push(token);
        head.extend(ensuremath(left).unlist());
      } else {
        head.extend(left.unlist());
        head.push(token);
      }
      return Ok(Tokens::new(head));
    } else {
      unread_one(token);
      break;
    }
  }
  head.extend(left.unlist());
  Ok(Tokens::new(head))
}

/// Whether `left` holds a tab or `\cr` (a column end by meaning) outside its environments, whose alignments take
/// their own (`aligned`, `array`): one that would end the spanned cell's column, which a brace group does not fence
/// (tex.web §1127 `align_error`).
fn has_bare_column_end(left: &Tokens) -> bool {
  let (begin, end) = (T_CS!("\\begin"), T_CS!("\\end"));
  let mut depth = 0i32;
  for token in left.unlist_ref() {
    if token.defined_as(&begin) {
      depth += 1;
    } else if token.defined_as(&end) {
      depth -= 1;
    } else if depth <= 0 && is_column_end(token).is_some() {
      return true;
    }
  }
  false
}
