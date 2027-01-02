use latexml_core::stomach::in_left_group;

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
  DeclareOption!("overload2", {
    assign_value("empheq_overload", true, None);
    assign_value("empheq_overload2", true, None);
  });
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
  // the alignment receive them, each digested on its own (`\lx@empheq@box`, below), where empheq.sty:137, :149-174
  // set `$<left> <display> <right>$` as one formula (`\lx@empheq@close@halves`, below)
  // (`\begin{align}[left={F(x)=\empheqlbrace}]`, 1410.0933, 1906.02657, 2210.09120). The `box=`/`innerbox=` options are
  // styling, not kept. Perl's binding (empheq.sty.ltxml) reads and drops them all, the left-hand side too.
  RawTeX!(r"\def\lx@empheq@left{}\def\lx@empheq@right{}%
    \newcount\lx@empheq@halves
    \def\lx@empheq@left@labels{}\def\lx@empheq@right@labels{}%
    \define@key{lx@EmphEq}{left}{\lx@empheq@side{left}{#1}}%
    \define@key{lx@EmphEq}{right}{\lx@empheq@side{right}{#1}}%
    \define@key{lx@EmphEq}{box}{}\define@key{lx@EmphEq}{innerbox}{}%
    \define@key{lx@EmphEq}{outerbox}{}\define@key{lx@EmphEq}{marginbox}{}%
    \def\lx@empheq@setkeys#1{\def\lx@empheq@left{}\def\lx@empheq@right{}\global\lx@empheq@halves\z@
      \def\lx@empheq@left@labels{}\def\lx@empheq@right@labels{}%
      \lx@empheq@no@envs\setkeys{lx@EmphEq}{#1}\lx@empheq@left@labels\lx@empheq@right@labels}%
    \def\lx@empheq@rightbox{\ifx\lx@empheq@right\@empty\else
      \lx@empheq@box{\let\lx@empheq@TeX@right\right\let\right\lx@empheq@half@right
        \let\lx@empheq@TeX@end\end\let\end\lx@empheq@half@end\lx@empheq@right}%
      \lx@empheq@check@halves\fi}%
    \def\lx@empheq@go#1#2#3{\if\relax\detokenize{#1}\relax\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi
      {\csname lx@empheq@AmS@#2\endcsname#3}{\csname lx@empheq@AmS@#2\endcsname#3\lx@empheq@lead{#1}}}%
    \def\lx@empheq@resume{\expandafter\lx@empheq@lead@next\expandafter{\lx@empheq@left}}%
    \def\lx@empheq@ov#1#2#3{\lx@empheq@setkeys{#3}\expandafter\lx@empheq@go\expandafter{\lx@empheq@left}{#1}{#2}}%
    \def\lx@empheq@peekarg#1#2{\lx@empheq@peek{#1}{{#2}}}");
  // empheq sets `left` and `right` in a box before the display begins (empheq.sty:137, :149-174): a `\label` there is
  // LaTeX's own, of the number around the environment (`{subequations}`'s, the section's), not row 1's. It is made
  // before the display, once the options are read (2412.14002).
  DefMacro!("\\lx@empheq@side{}{}", sub[(side, value)] {
    let (mut value, labels) = take_labels(value);
    if side.to_string() == "left" && !value.is_empty() {
      value.push(T_CS!("\\lx@empheq@close@halves"));
    }
    let define = |name: String, body: Vec<Token>| {
      Tokens!(T_CS!("\\def"), T_CS!(name), T_BEGIN!(), Tokens::new(body), T_END!())
    };
    Ok(Tokens!(define(s!("\\lx@empheq@{side}"), value), define(s!("\\lx@empheq@{side}@labels"), labels)))
  });

  // An overloaded environment's option is a `[` that is the very next token (empheq.sty:968, :1013
  // `\MaybeMHPrecedingSpacesOff`; mhsetup.sty:125-137): after a space or a line end the bracket is the formula's
  // (`\begin{equation}⏎[t_0,\infty)\ni t`, 2205.00836, 2210.00839, 2409.00939). mathtools' `allowspaces` skips them.
  DefMacro!("\\lx@empheq@peek{}{} MHOptional", "\\lx@empheq@ov{#1}{#2}{#3}");

  // `left` opens the first cell, read as the alignment reads a cell's head (tex.web §785 `align_peek`). A body that
  // opens with no cell (`\noalign`, `\hline`, `\intertext`) passes it on to the first cell after it; one that opens
  // with a `\multicolumn`, whose `\omit` must come first (§1129), puts it in the spanned cell's content (2601.10115).
  DefMacro!("\\lx@empheq@lead{}", sub[(left)] { empheq_lead(left, true) });
  DefMacro!("\\lx@empheq@lead@next{}", sub[(left)] { empheq_lead(left, false) });
  // `left` set in its box (empheq.sty:147-149 `\savebox…{$\EQ_left_side:…$}`), digested on its own at `align_state` as
  // outside the alignment (tex.web §309, 1000000) plus the box's brace (§357): no tab or `\cr` of `left` ends the cell,
  // a bare tab is the stray-`&` Error (§1128 "Misplaced"), an alignment of `left`'s own (`pmatrix`) takes its tabs.
  // `\\` and `\tabularnewline` break a line there, as `\multicolumn` lets them in a `p` cell (tex_tables.rs). The box's
  // math is a `$…$` of its own: an author's `$` there sets text between formulas (tex_math.rs `\lx@math@in@hbox`;
  // `left={H(u)$=$\empheqlbrace}`, 2111.01827).
  DefPrimitive!("\\lx@empheq@box{}", sub[(left)] {
    let newline = T_CS!("\\lx@newline");
    let tokens = Tokens!(
      T_CS!("\\begingroup"),
      T_CS!("\\lx@empheq@formula"),
      T_CS!("\\lx@math@in@hbox"),
      Tokens!(T_CS!("\\let"), T_CS!("\\\\"), newline, T_CS!("\\let"), T_CS!("\\tabularnewline"), newline),
      Tokens!(T_CS!("\\let"), T_CS!("\\lx@empheq@outer"), T_CS!("\\@currenvir")),
      left,
      T_CS!("\\endgroup")
    );
    let _outside = local_align_group_count_guard(1_000_001);
    Ok(vec![digest(tokens)?])
  });
  // The box's group is its formula's (`$…$`, a `math_shift_group`): a `\right` with no `\left` there is
  // "Extra \right." (tex.web §1192), not the `\endgroup` `off_save` inserts for a `\begingroup` group
  // (`left={\left\{}, right={\right.}`, 2502.03917). The mode is bound, not switched; `\endgroup` still closes the
  // group, as it checks BOUND_MODE.
  DefPrimitive!("\\lx@empheq@formula", sub[_args] {
    assign_frame_value("MODE", lookup_mode());
  });

  // `left=` may hold any number of open `\left`s that `right=` closes (empheq.sty:137, :149-174: one formula). Each half
  // is completed with a null delimiter in its own box; a `\right` beyond those `left` left open is TeX's error.
  // 2204.11564, 2502.03917, 2512.12541.
  DefPrimitive!("\\lx@empheq@close@halves", sub[_args] {
    if x_equals(&T_CS!("\\lx@empheq@right"), &T_CS!("\\@empty")) {
      return Ok(vec![]);
    }
    if in_left_group() {
      add_open_halves(1)?;
      unread(Tokens!(T_CS!("\\right"), T_OTHER!("."), T_CS!("\\lx@empheq@close@halves")));
    } else if open_environments().len() < MAX_OPEN_ENVIRONMENTS
      && !x_equals(&T_CS!("\\@currenvir"), &T_CS!("\\lx@empheq@outer"))
    {
      let name = Expand!(Tokens!(T_CS!("\\@currenvir")));
      push_value(OPEN_ENVIRONMENTS, name.to_string())?;
      unread(Tokens!(T_CS!("\\end"), T_BEGIN!(), name, T_END!(), T_CS!("\\lx@empheq@close@halves")));
    }
  });
  DefPrimitive!("\\lx@empheq@no@envs", sub[_args] {
    assign_value(OPEN_ENVIRONMENTS, Stored::VecDequeStored(VecDeque::new()), Some(Scope::Global));
  });
  // An environment `left=` leaves open (`\left\{\begin{aligned}`, its one cell the display's box) is ended in its box
  // too (above), the innermost first; its `\end{X}` in `right=`'s box, outside any environment begun there, is that end.
  // 2503.05276, 2509.13634, 2508.20394, 2601.06903, 2502.20029.
  DefMacro!("\\lx@empheq@half@end{}", sub[(name)] {
    let outside = x_equals(&T_CS!("\\@currenvir"), &T_CS!("\\lx@empheq@outer"));
    Ok(if outside && open_environments().first().is_some_and(|open| *open == name.to_string()) {
      shift_value(OPEN_ENVIRONMENTS)?;
      Tokens!()
    } else {
      Tokens!(T_CS!("\\lx@empheq@TeX@end"), T_BEGIN!(), name, T_END!())
    })
  });
  DefPrimitive!("\\lx@empheq@half@right", sub[_args] {
    let right = T_CS!("\\lx@empheq@TeX@right");
    if !in_left_group() && open_halves() > 0 {
      add_open_halves(-1)?;
      unread(Tokens!(T_CS!("\\left"), T_OTHER!("."), right));
    } else {
      unread(Tokens!(right));
    }
  });
  DefPrimitive!("\\lx@empheq@check@halves", sub[_args] {
    if open_halves() > 0 {
      Error!("expected", "\\right", "Missing \\right. inserted",
        "`left=` opens a \\left that `right=` does not close");
    }
    if let Some(open) = open_environments().first() {
      Error!("expected", s!("\\end{{{open}}}"), s!("Missing \\end{{{open}}}"),
        "`left=` opens an environment that `right=` does not close");
    }
  });

  // Every display empheq typesets is set in `{AmSequation*}` (empheq.sty:175-187), whose end empties `\df@label`: a
  // label it leaves waiting is lost (pdflatex `??`), not carried to the next display (2606.06757). Run in the
  // environment's group, before the display starts. (`{equation}`, `{equation*}` empty it themselves.)
  DefPrimitive!("\\lx@empheq@display", sub[_args] {
    assign_value(engine::latex_constructs::DISPLAY_EMPTIES_DF_LABEL, true, Some(Scope::Local));
  });

  // The AMS environments as amsmath left them, which `{empheq}` runs (and, under `overload`, the environments of the
  // same name): `\lx@empheq@AmS@<env>`/`\lx@empheq@AmS@end<env>`, after `\<env>`/`\end<env>`.
  let overload = lookup_bool("empheq_overload");
  for env in OVERLOADED {
    let (begin, end) = (s!("\\{env}"), s!("\\end{env}"));
    if !is_defined(&begin) || !is_defined(&end) {
      continue;
    }
    let constructor_cs = s!("\\begin{{{env}}}");
    let own = is_defined(&constructor_cs);
    let constructor = own && matches!(lookup_meaning(&T_CS!(constructor_cs.clone())), Some(Stored::Constructor(_)));
    // (`\align` only calls the command that holds the environment, defined anew below)
    let macros = own && !constructor;
    let (start, finish) =
      if macros { (environment_start(env), environment_end(env)) } else { (T_CS!(begin.clone()), T_CS!(end.clone())) };
    Let!(T_CS!(s!("\\lx@empheq@AmS@{env}")), start);
    Let!(T_CS!(s!("\\lx@empheq@AmS@end{env}")), finish);
    if overload {
      // empheq.sty:964-975 `\EQ_renew_ams_environment:n`: `\renewenvironment{<env>}[1][]`; alignat's count first
      // (:1013-1029). An environment that is a constructor (`\begin{equation}`, which `\begin` runs before
      // `\equation`) takes the option there, and keeps its own end (no `right`). The definitions keep their lock, and
      // `{align}`, made of macros, its own `\begin{align}` (OXIDIZED_DESIGN_DIVERGENCES #1589).
      let (begin, target) = if constructor {
        Let!(T_CS!(s!("\\lx@empheq@AmS@begin@{env}")), T_CS!(constructor_cs.clone()));
        (constructor_cs, s!("begin@{env}"))
      } else {
        (begin, env.to_string())
      };
      // (in a constructor's call `\begin` opens no group: the marker would outlive the display)
      let display = if constructor { "" } else { "\\lx@empheq@display" };
      let peek = if env.starts_with("alignat") {
        s!("{display}\\lx@empheq@peekarg{{{target}}}")
      } else {
        s!("{display}\\lx@empheq@peek{{{target}}}{{}}")
      };
      let lock = |cs: &str| Some(ExpandableOptions { locked: lookup_bool(&s!("{cs}:locked")), ..Default::default() });
      let right = s!("\\lx@empheq@rightbox\\csname lx@empheq@AmS@end{env}\\endcsname");
      if macros {
        def_macro_environment(env, "", &peek, &right, true)?;
        continue;
      }
      let begin_lock = lock(&begin);
      def_macro(T_CS!(begin), None, TokenizeInternal!(TeXString::assembled(peek)), begin_lock)?;
      if !constructor {
        let end_lock = lock(&end);
        let right = TokenizeInternal!(TeXString::assembled(right));
        def_macro(T_CS!(end), None, right, end_lock)?;
      }
    }
  }

  // empheq.sty:1038-1039: under `overload` alone `\[` is amsmath's own `equation*`, which reads no option
  // (`\[[a,b) \ni t\]`); under `overload2` it is the overloaded one (:1056). `\]` ends either.
  if overload && !lookup_bool("empheq_overload2") && is_defined("\\lx@empheq@AmS@begin@equation*") {
    DefMacro!("\\[", "\\csname lx@empheq@AmS@begin@equation*\\endcsname", robust => true);
  }

  // Just pass on to the ams environment
  // Usually \begin{empheq}{amsenv} ==> \begin{amsenv}
  // but note specialcase: \begin{empheq}{alignat=2} ==> \begin{alignat}{2} !!!
  // The options' `left` opens the environment's first cell (`\lx@empheq@lead`), `right` closes its last (above).
  DefMacro!("\\empheq[]{}",
    "\\lx@empheq@display\\lx@empheq@setkeys{#1}\\lx@empheq#2==\\end");

  // The name and the count are a key and its value (empheq.sty:837 `\setkeys`), without the spaces around them:
  // `{alignat = 2}` (2012.13863, 2611.11851).
  RawTeX!(r"\def\lx@empheq #1=#2=#3\end{%
    \edef\lx@empheq@env{\zap@space#1 \@empty}\edef\lx@empheq@count{\zap@space#2 \@empty}%
    \expandafter\def\expandafter\endempheq\expandafter{\expandafter\lx@empheq@rightbox
      \csname lx@empheq@AmS@end\lx@empheq@env\endcsname}%
    \ifx\lx@empheq@count\@empty\def\lx@empheq@args{}\else
      \expandafter\def\expandafter\lx@empheq@args\expandafter{\expandafter{\lx@empheq@count}}\fi
    \expandafter\lx@empheq@go\expandafter{\lx@empheq@left}{\lx@empheq@env}{\lx@empheq@args}}");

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

/// `value` without its `\label`s, at any brace depth, and those `\label` calls, each with its argument and cleveref's
/// `[type]` before it. A label in an environment that stands in a group or in another one (`\parbox{…}{\begin{equation}`,
/// an `{enumerate}` in a `{minipage}`) is that environment's and stays.
fn take_labels(value: Tokens) -> (Vec<Token>, Vec<Token>) {
  let value = value.unlist();
  // where the group or bracket that begins at `from` ends
  let past = |from: usize, close: Token| {
    let mut depth = 0;
    (from + 1..value.len()).find(|&at| {
      depth += match value[at].get_catcode() {
        Catcode::BEGIN => 1,
        Catcode::END if depth > 0 => -1,
        _ => return depth == 0 && value[at] == close,
      };
      false
    })
  };
  let after_spaces = |from: usize| (from..value.len()).find(|&at| value[at] != T_SPACE!());
  // one past the argument of the `\label` at `at`
  let label_end = |at: usize| {
    let mut argument = after_spaces(at + 1)?;
    if value[argument] == T_OTHER!("[") {
      argument = after_spaces(past(argument, T_OTHER!("]"))? + 1)?;
    }
    match value[argument].get_catcode() {
      Catcode::BEGIN => Some(past(argument, T_END!())? + 1),
      Catcode::END => None,
      _ => Some(argument + 1),
    }
  };
  let (begin, end, label) = (T_CS!("\\begin"), T_CS!("\\end"), T_CS!("\\label"));
  let (mut kept, mut labels) = (Vec::new(), Vec::new());
  // (an open environment: does it stand in the formula itself?)
  let (mut depth, mut open) = (0, Vec::new());
  let mut at = 0;
  while at < value.len() {
    let token = value[at];
    if x_equals(&token, &label)
      && (open.is_empty() || open == [true])
      && let Some(next) = label_end(at)
    {
      labels.extend_from_slice(&value[at..next]);
      at = next;
      continue;
    }
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth -= 1,
      _ if token == begin => open.push(depth == 0),
      _ if token == end => {
        open.pop();
      },
      _ => {},
    }
    kept.push(token);
    at += 1;
  }
  (kept, labels)
}

/// How many `\left`s of `left=` wait for their `\right` in `right=`.
fn open_halves() -> i64 {
  match lookup_register_quiet("\\lx@empheq@halves") {
    Some(RegisterValue::Number(n)) => n.0,
    _ => 0,
  }
}

/// A bound on the environments `left=` may leave open: an `\end` that fails to close one must not loop.
const MAX_OPEN_ENVIRONMENTS: usize = 16;

/// The environments of `left=` that wait for their `\end` in `right=`, in the order they were ended in `left=`'s box:
/// innermost first, as `right=` ends them. A global list in State (Perl's `PushValue`/`ShiftValue`).
const OPEN_ENVIRONMENTS: &str = "lx@empheq@open@environments";

fn open_environments() -> Vec<String> {
  match lookup_value(OPEN_ENVIRONMENTS) {
    Some(Stored::VecDequeStored(names)) => names.iter().map(ToString::to_string).collect(),
    _ => Vec::new(),
  }
}

fn add_open_halves(n: i64) -> Result<()> {
  assign_register(
    "\\lx@empheq@halves",
    RegisterValue::Number(Number(open_halves() + n)),
    Some(Scope::Global),
    vec![],
  )
}

/// `\lx@empheq@lead{<left>}`: the `left` material set where the alignment's first cell begins (above);
/// `\lx@empheq@lead@next` (`first` false) after a leading `\noalign`'s group.
fn empheq_lead(left: Tokens, first: bool) -> Result<Tokens> {
  // `left`'s box (`\lx@empheq@box`), in the spanned cell's text as math
  let boxed = |left: Tokens, math: bool| {
    let boxed = Tokens!(T_CS!("\\lx@empheq@box"), T_BEGIN!(), left, T_END!());
    if math {
      boxed
    } else {
      Tokens!(T_CS!("\\ensuremath"), T_BEGIN!(), boxed, T_END!())
    }
  };
  // only before an alignment's first row is the place looked for: an `{equation}` or a cell of an outer table takes
  // `left`'s box where it stands
  let first_row = !first
    || lookup_alignment().is_some_and(|alignment| {
      alignment.alignment_cell().is_some_and(|cell| {
        let cell = cell.borrow();
        !cell.is_in_row() && cell.rows().is_empty()
      })
    });
  if !first_row {
    return Ok(boxed(left, true));
  }
  let multicolumn = T_CS!("\\lx@alignment@multicolumn");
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
      let body = Tokens!(boxed(left, false), body);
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
          head.extend(boxed(left, true).unlist());
          head.extend(skipped);
          return Ok(Tokens::new(head));
        },
      }
    } else if token.defined_as(&T_CS!("\\omit")) {
      head.push(token);
      head.extend(boxed(left, false).unlist());
      return Ok(Tokens::new(head));
    } else {
      unread_one(token);
      break;
    }
  }
  head.extend(boxed(left, true).unlist());
  Ok(Tokens::new(head))
}
