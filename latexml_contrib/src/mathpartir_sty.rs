//! mathpartir.sty — math paragraphs for typesetting inference rules
//! by Didier Remy.
//!
//! Provides `mathpar`/`mathparpagebreakable` environments and the
//! `\inferrule[label]{premises}{conclusion}` command for
//! horizontally-laid-out inference rules.
//!
//! Perl LaTeXML has no mathpartir binding. With its default
//! `INCLUDE_STYLES=false` Perl skips the raw .sty file, emits a
//! single "missing binding" warning, and lets the user document
//! continue — any `\inferrule`/`mathpar` use surfaces as one
//! "undefined" error per use site.
//!
//! Our `INCLUDE_STYLES=true` default raw-loads mathpartir.sty,
//! which hits `\halign \bgroup \hfil $##$\hfil\cr` patterns in
//! `\mathvbox@` — the `##` PARAM tokens cascade as `# should
//! never reach Stomach` errors and the `\halign` outside an
//! alignment template trips `Missing \halign box` (witness
//! arXiv:1310.8644: amsart + mathpartir → 100+ errors + fatal,
//! while Perl converts with the single missing-binding warning).
//!
//! Stub the public API as faithful enough wrappers — inference
//! rules render as a vertical `numerator / line / denominator`
//! frac-style — so the raw file is skipped and the document
//! continues. A `{mathpar}` is a centred paragraph of one formula per
//! rule, which wraps at the column's width as TeX's paragraph does
//! (2210.05420, 2210.00758), and `\\\\` stacks a rule's premise rows.
//! A rule is set in display style, its pieces `\mpr@sep` apart, its name
//! above it through mathpartir's own name hooks (MPRLAYOUT).
//! Still lost: the wrapping of one rule's pieces at `\hsize`
//! (`\mpr@hovbox`, mathpartir.sty:204-222: they stay on one row),
//! the layout keys of `\mprset`, `\inferrule*` and the environments,
//! the `\everymath{\displaystyle}` of a rule (:298: a `$…$` in an `\mbox`
//! of a premise stays in text style); a rule's `tex` starts with the math
//! style in force at the break before it (also where an environment that
//! set it closes inside the rule) and names no other font, colour or style
//! switch made before it, which still applies to the rule's content. Rules
//! in a brace group of the body are one formula, as they are one atom in
//! TeX. Gained: error-free conversion + readable inference rules.
use latexml_package::prelude::*;

// mathpartir lays out the `\\`-separated pieces of a rule's premises AND conclusion side by side (mathpartir.sty:305,
// :133-146 `\mpr@makelist`), each `$\displaystyle …$` (:176 `\mpr@item`) and `\hskip\mpr@sep` apart (:177, :201-211);
// in our `\frac` each top-level `\\` becomes that skip, as raw it errs in `\frac`, starts a
// row in `gather*` (1702.02972) or ends a `p{}` cell's row with math open (1706.02701). An empty piece (`\\\\`) ends a
// row, the rows stack as a one-column array (:196-199; 2210.05420). A `\\` inside a group or an environment stays
// (braced `cases`, 2604.09165; an unbraced `array`, rows in mathpartir 1.1.1, 1703.06021). A `[dim]` after `\\` is
// skipped when its `]` closes in the piece, though mathpartir prints it (RED mathpartir_row_break_spacing_red).
fn split_rows(arg: Tokens, out: &mut Vec<Token>) {
  let toks = arg.unlist();
  let is_other = |t: &Token, c: &str| t.get_catcode() == Catcode::OTHER && t.to_string() == c;
  // The pieces of each row; a piece is `None` where nothing at all stood between two `\\`.
  let mut pieces: Vec<Option<Vec<Token>>> = vec![None];
  let (mut depth, mut envs) = (0usize, 0usize);
  let mut i = 0;
  while i < toks.len() {
    let t = toks[i];
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ if t == T_CS!("\\begin") => envs += 1,
      _ if t == T_CS!("\\end") => envs = envs.saturating_sub(1),
      _ => {},
    }
    i += 1;
    if depth > 0 || envs > 0 || t != T_CS!("\\\\") {
      pieces.last_mut().unwrap().get_or_insert_default().push(t);
      continue;
    }
    pieces.push(None);
    if i < toks.len()
      && is_other(&toks[i], "[")
      && let Some(close) = dim_close(&toks[i..])
    {
      // (a skipped `[dim]` leaves a piece, not an empty one)
      pieces.last_mut().unwrap().get_or_insert_default();
      i += close + 1;
    }
  }
  // mathpartir.sty:196-199: an empty piece (`\\\\`) ends a row, the next pieces stack below it (`\mpr@htovlist`); an
  // empty row (a leading, trailing or tripled `\\`) is only a strut, dropped here.
  let mut rows: Vec<Vec<Vec<Token>>> = vec![Vec::new()];
  for piece in pieces {
    match piece {
      Some(piece) => rows.last_mut().unwrap().push(piece),
      None => rows.push(Vec::new()),
    }
  }
  rows.retain(|row| !row.is_empty());
  let stacked = rows.len() > 1;
  if stacked {
    out.extend(TokenizeInternal!(r"\begin{array}{c}").unlist());
  }
  for (r, row) in rows.into_iter().enumerate() {
    // `\relax`: the next row's `[` is text, as mathpartir's `\\` reads no `[dim]` (`\@arraycr`'s `\@ifnextchar[`,
    // latex.ltx:16583, would take `[x : A]`; 2010.14166 main.tex:1006, 2604.22210 mypaper.tex:1237).
    if r > 0 {
      out.extend([T_CS!("\\\\"), T_CS!("\\relax")]);
    }
    if stacked {
      out.push(T_CS!("\\lx@mpr@cell"));
    }
    for (k, piece) in row.into_iter().enumerate() {
      if k > 0 {
        out.extend(TokenizeInternal!(r"\hskip\mpr@sep\relax").unlist());
      }
      if !piece.iter().all(|t| t.get_catcode() == Catcode::SPACE) {
        out.push(T_CS!("\\lx@mpr@display"));
      }
      out.extend(piece);
    }
  }
  if stacked {
    out.extend(TokenizeInternal!(r"\end{array}").unlist());
  }
}

// The index of the `]` closing the `[` at `toks[0]` in the same piece: at brace depth 0, before the next `\\`.
fn dim_close(toks: &[Token]) -> Option<usize> {
  let mut depth = 0usize;
  for (j, t) in toks.iter().enumerate().skip(1) {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END if depth == 0 => return None,
      Catcode::END => depth -= 1,
      Catcode::OTHER if depth == 0 && t.to_string() == "]" => return Some(j),
      _ if depth == 0 && *t == T_CS!("\\\\") => return None,
      _ => {},
    }
  }
  None
}

// A label or name of spaces only, which mathpartir sets as an invisible box (mathpartir.sty:307-311).
fn is_blank(tokens: &Tokens) -> bool {
  tokens
    .unlist_ref()
    .iter()
    .all(|t| t.get_catcode() == Catcode::SPACE)
}

// Directly in the formula of a `{mathpar}`, not in a group of its own (a brace group, a box, an array cell): where
// TeX may break the line at a break's penalty. A `\begingroup` (an environment) is no such group (Perl
// `Stomach.pm:293` `begingroup` pushes no boxing level).
fn at_rule() -> bool {
  lookup_mode() == pin!("math") && lookup_int("lx@mpr@level") == get_boxing_level() as i64
}

// Whether a box opened in the `{mathpar}` formula, around a `\mbox` or a tabular cell, restored `\par` (the innermost
// `\let\par` wins, as in TeX): a vertical box (meant for a `\parbox`, `{minipage}` or `p` cell; it also takes a plain
// `\vbox`/`\vtop`/`\vcenter`, which keeps `\par` as the break in TeX: row MPRPARVBOX) or an alignment, before the
// formula's frame is reached. The stub's own arrays (a named rule's, the stacked rows'), whose cells `\lx@mpr@cell`
// marks, are mathpartir's `\vbox`/`\hbox`es (:179-199, :307-311), which keep `\par`. Asked in restricted horizontal
// mode only, where an alignment is a tabular (math cells, `{array}`'s, are left to `\mpr@andcr`).
fn par_restored() -> bool {
  let mut own_cell = false;
  for frame in 0..undo_depth() {
    if is_value_bound("lx@mpr@level", Some(frame)) {
      return false;
    }
    own_cell |= is_value_bound("lx@mpr@cell", Some(frame));
    let alignment = is_value_bound("Alignment", Some(frame))
      && matches!(value_in_frame("Alignment", frame),
        Some(Stored::Digested(d)) if matches!(d.data(), DigestedData::Alignment(_)));
    if alignment && own_cell {
      own_cell = false;
      continue;
    }
    let vertical = is_value_bound("BOUND_MODE", Some(frame))
      && matches!(value_in_frame("BOUND_MODE", frame),
        Some(Stored::String(mode)) if with(mode, |m| m.ends_with("vertical")));
    if alignment || vertical {
      return true;
    }
  }
  false
}

// mathpartir.sty:66-67 `\mpr@andcr`, `\mpr@cr`, `tex` digested at once (the kernel's internal `\par`, a `\vskip` in a
// paragraph, expects it to act there). At the formula's level it is also a break between two rules (`kind`: 1 space,
// 2 a line break), where the formula is split at its end, and it keeps the math style in force, which the next rule
// starts in; in a constructor's argument of the formula, which no split reaches (`\boxed{p \and q}`), it stays space.
fn mpr_break(kind: i64, tex: &'static str) -> Result<Vec<Digested>> {
  let sep = digest(TokenizeInternal!(tex))?;
  if at_rule() {
    sep.try_set_property("lx@mpr@break", kind);
    let style = lookup_font().and_then(|f| f.get_mathstyle().map(|ms| ms.to_string()));
    if let Some(style) = style
      && let Some(switch) = invoke_token(&T_CS!(&s!("\\{style}style")))?
        .into_iter()
        .next()
    {
      sep.try_set_property("lx@mpr@style", Stored::Digested(switch));
    }
  }
  Ok(vec![sep])
}

// The rules of the `{mathpar}` formula just ended: its body split at the breaks of its own level, each piece a formula
// of its own (an empty one, from a leading, trailing or doubled break, dropped), and between two rules the space or
// line break that followed the rule before (a line break winning over space).
fn split_formula() -> Result<Vec<Digested>> {
  let Some(math) = peek_own_box().filter(|b| b.get_property_string("mode") == "math") else {
    return Ok(Vec::new());
  };
  let DigestedData::Whatsit(whatsit) = math.data() else {
    return Ok(Vec::new());
  };
  let whatsit = whatsit.borrow().clone();
  let body = whatsit.get_body()?.map(|b| b.unlist()).unwrap_or_default();
  let kind = |d: &Digested| match d.get_property("lx@mpr@break").as_deref() {
    Some(Stored::Int(k)) => *k,
    _ => 0,
  };
  pop_own_box();
  let trailer = whatsit.get_trailer().unwrap_or_default();
  let mut pieces: Vec<(i64, Vec<Digested>)> = vec![(0, Vec::new())];
  for item in body {
    match kind(&item) {
      0 => pieces.last_mut().unwrap().1.push(item),
      k => pieces.push((k, match item.get_property("lx@mpr@style").as_deref() {
        Some(Stored::Digested(switch)) => vec![switch.clone()],
        _ => Vec::new(),
      })),
    }
  }
  let (mut out, mut pending, mut any) = (Vec::new(), 0, false);
  for (k, mut piece) in pieces {
    pending = pending.max(k);
    piece.push(trailer.clone());
    let mut formula = whatsit.clone();
    formula.set_body(piece);
    let formula = Digested::from(formula);
    if formula.is_skippable() {
      continue;
    }
    if any {
      out.push(digest(TokenizeInternal!(if pending > 1 {
        r"\newline"
      } else {
        r"\mpr@andcr"
      }))?);
    }
    out.push(formula);
    (any, pending) = (true, 0);
  }
  Ok(out)
}

// mathpartir.sty:338-373, the keys of `\inferrule*`'s options.
const MPR_KEYS: &str = "flushleft center rewrite myfraction fraction width sep before lab Lab style rightstyle \
  leftstyle vskip narrower leftskip reduce rightskip LEFT left Left right RIGHT Right vdots after vcenter";

LoadDefinitions!({
  Warn!(
    "missing_file",
    "mathpartir.sty",
    "mathpartir.sty is minimally stubbed — \\inferrule renders as a frac; mathpar / mathparpagebreakable set each rule as a formula of a centred paragraph."
  );
  // mathpartir.sty:34 `\RequirePackage{keyval}`.
  RequirePackage!("keyval");

  // `\inferrule*` takes the starred branch (mathpartir.sty:394-402 `\mpr@inferstar`), `\inferrule` the
  // `[label]{premises}{conclusion}` one (:287 `\mpr@inferrule`, which packages also call directly; 2403.15122).
  DefMacro!("\\inferrule OptionalMatch:*", sub[(star)] {
    Ok(Tokens!(T_CS!(if star.is_some() { "\\mpr@inferstar@" } else { "\\mpr@inferrule" })))
  });
  // `\ensuremath`: rules are also set in text mode, bare in a tabular cell (1404.0085), where a bare `\frac` left an
  // `XMApp` with no `<ltx:Math>` in the `<ltx:td>`. The rule is `\hbox{$\displaystyle{#1\mpr@over #2}$}`
  // (mathpartir.sty:244-245), in display style wherever it stands (2210.08663: under `\scriptsize` in an array cell
  // its premises ran together); a named one is `\vbox{\hbox{\DefTirName{#1}}\box0}` (:307-311), the name above the
  // rule at its left edge (1808.02010).
  DefMacro!("\\mpr@inferrule [] {} {}", sub[(label, prem, conc)] {
    let label = label.filter(|l| !is_blank(l));
    let mut out: Vec<Token> = Vec::new();
    out.push(T_CS!("\\ensuremath"));
    out.push(T_BEGIN!());
    // mathpartir.sty:291 `\let \and \qquad` in the rule (no group in the `tex`). The rule and its pieces are
    // `\hbox{$…$}` (:176 `\mpr@item`, :244-245), so an author's `$` ends that math (1307.3419).
    out.extend(TokenizeInternal!(r"\lx@hidden@bgroup\let\and\qquad\let\hva\mpr@hva\lx@math@in@hbox").unlist());
    if let Some(label) = &label {
      out.extend(TokenizeInternal!(r"\begin{array}[b]{@{}l@{}}\lx@mpr@cell\DefTirName").unlist());
      out.push(T_BEGIN!());
      out.extend(label.unlist_ref().iter().copied());
      out.push(T_END!());
      out.extend(TokenizeInternal!(r"\\\relax\lx@mpr@cell").unlist());
    }
    out.push(T_CS!("\\lx@mpr@display"));
    out.push(T_CS!("\\frac"));
    out.push(T_BEGIN!());
    split_rows(prem, &mut out);
    out.push(T_END!());
    out.push(T_BEGIN!());
    split_rows(conc, &mut out);
    out.push(T_END!());
    if label.is_some() {
      out.extend(TokenizeInternal!(r"\end{array}").unlist());
    }
    out.push(T_CS!("\\lx@hidden@egroup"));
    out.push(T_END!());
    Ok(Tokens::new(out))
  });
  // A cell of the stub's own arrays, which `par_restored` does not count as a tabular.
  DefPrimitive!("\\lx@mpr@cell", {
    assign_value("lx@mpr@cell", 1i64, None);
  });
  // mathpartir.sty:176, :245: a rule and each piece of it is `$\displaystyle …$`; the switch is made only where
  // another style is in force, so a rule in a `{mathpar}`'s display formula names it once.
  DefPrimitive!("\\lx@mpr@display", {
    let style = lookup_font().and_then(|f| f.get_mathstyle().map(|ms| ms.to_string()));
    let mode = lookup_mode();
    if (mode != pin!("math") && mode != pin!("display_math")) || style.as_deref() == Some("display")
    {
      return Ok(Vec::new());
    }
    invoke_token(&T_CS!("\\displaystyle"))
  });
  // mathpartir.sty:376-382 reads the starred rule's options as `mpr` keys (:338-373) in a group of the rule: `lab`/`Lab`
  // name it as `\inferrule`'s label, set by `\LabTirName` (:346-347); `left`/`Left` set `\LeftTirName{…}` before it
  // (:360-362), `right`/`Right` `\RightTirName{…}` after it (:363-370), `LEFT`/`RIGHT` the bare value (:358, :366),
  // each a `\quad` from the rule where mathpartir has `\;` or nothing, so that the parser reads two fragments, not a
  // product (OD #1301); `style`/`leftstyle`/`rightstyle` set the name hooks (:348-350), `sep` the pieces' skip
  // (:344); the layout keys have no effect here (1712.01800 `[vcenter,right=…]`, 2105.01632 `[lab=…]`).
  for key in MPR_KEYS.split_whitespace() {
    DefKeyVal!("mpr", key, "");
  }
  DefMacro!("\\mpr@inferstar@ OptionalKeyVals:mpr {} {}", sub[(kv, prem, conc)] {
    let (mut before, mut after, mut label) = (Vec::new(), Vec::new(), None);
    for (key, value) in kv.iter().flat_map(|kv| kv.get_pairs()) {
      let value = value.revert()?;
      // keyval trims a value (`\KV@@sp@def`); the kernel reader does not trim a lone space (tokens.rs:851). A blank
      // value names nothing, and a blank `lab` clears the label (mathpartir.sty:381 `\ifx \mpr@rulename \mpr@empty`;
      // 2105.01632 `[lab=<nl>]`).
      let blank = is_blank(&value);
      let named = |cs: &str| Tokens!(T_CS!(cs), T_BEGIN!(), value.clone(), T_END!());
      let defined = |cs: &str| Tokens!(T_CS!("\\def"), T_CS!(cs), T_BEGIN!(), value.clone(), T_END!());
      match key.as_str() {
        "lab" | "Lab" => {
          label = (!blank).then(|| value.clone());
          before.extend(TokenizeInternal!(r"\let\DefTirName\LabTirName").unlist());
        },
        _ if blank => {},
        "left" | "Left" => before.extend(Tokens!(named("\\LeftTirName"), T_CS!("\\quad")).unlist()),
        "LEFT" => before.extend(Tokens!(T_BEGIN!(), value, T_END!(), T_CS!("\\quad")).unlist()),
        "right" | "Right" => after.extend(Tokens!(T_CS!("\\quad"), named("\\RightTirName")).unlist()),
        "RIGHT" => after.extend(Tokens!(T_CS!("\\quad"), T_BEGIN!(), value, T_END!()).unlist()),
        // (:348's `style` also prints "def", a slip of the package not reproduced)
        "style" => before.extend(defined("\\TirNameStyle").unlist()),
        "leftstyle" => before.extend(defined("\\LeftTirNameStyle").unlist()),
        "rightstyle" => before.extend(defined("\\RightTirNameStyle").unlist()),
        "sep" => before.extend(defined("\\mpr@sep").unlist()),
        _ => {},
      }
    }
    let label = label.map(|l| Tokens!(T_OTHER!("["), T_BEGIN!(), l, T_END!(), T_OTHER!("]")));
    let rule = Tokens!(T_CS!("\\mpr@inferrule"), label.unwrap_or_default(),
      T_BEGIN!(), prem, T_END!(), T_BEGIN!(), conc, T_END!());
    Ok(Tokens!(T_CS!("\\ensuremath"), T_BEGIN!(), T_CS!("\\lx@hidden@bgroup"), Tokens::new(before), rule,
      Tokens::new(after), T_CS!("\\lx@hidden@egroup"), T_END!()))
  });
  // `\infer` is a deprecated alias — install it ONLY when `\infer` is not
  // already defined. The real mathpartir.sty does not define `\infer` at all
  // (it is the `proof` package's command, whose premise syntax splits on `&`:
  // `\infer{concl}{prem1 & prem2}`). An UNCONDITIONAL `\let\infer\inferrule`
  // clobbered proof's `\infer` whenever `proof` was loaded BEFORE `mathpartir`
  // — then `\infer{C}{A & B}` ran `\inferrule` (premises split on `\\`, not `&`)
  // and every premise `&` errored "Stray alignment &" during Building (witness
  // 1801.08114: `\usepackage{proof}` then `\usepackage{mathpartir}` → 15 errors,
  // Perl 0). Guarding with `\@ifundefined` preserves proof's `\infer` and still
  // offers the alias to mathpartir-only documents.
  RawTeX!(r"\@ifundefined{infer}{\let\infer\inferrule}{}");
  // mathpartir.sty:62-68 the separators a rule's premises and a `{mathpar}`'s rules are spaced with, which
  // packages built on mathpartir use directly (ottalt.sty:33/90 separates premises with `\mpr@andcr`; witness
  // 2304.05276).
  RawTeX!(
    r"\newskip\mpr@andskip \mpr@andskip 2em plus 0.5fil minus 0.5em
\def\mpr@goodbreakand{\hskip -\mpr@andskip \penalty -1000\hskip \mpr@andskip}
\def\mpr@and{\hskip \mpr@andskip}
\def\mpr@andcr{\penalty 50\mpr@and}
\def\mpr@cr{\penalty -10000\mpr@and}
\def\mpr@eqno#1{\mpr@andcr #1\hskip 0em plus -1fil \penalty 10}
\let\mpr@hva\empty"
  );

  // mathpartir.sty:80-100: `{mathpar}` and `{mathparpagebreakable}` set one centred paragraph of ONE display-style
  // formula, under `\MathparBindings` (:70-77), where `\and`, `\par` and `\eqno` are breakable space (`\mpr@andcr`)
  // and `\\` a forced line break (`\mpr@cr`), so TeX wraps the rules at the line's width. Here the formula is digested
  // as one (one group: a definition between two rules holds to the end, 2609.16389) and split at its breaks into a
  // formula per rule, the break the space or line break between them, so the rules wrap in HTML too (2210.05420
  // S4.Ex3, 2210.00758 Fig. 1: one formula ran wider than the page). `[options]` are lineskip settings, no text.
  DefMacro!("\\mathpar []", r"\begin{center}\lx@mpr@begin");
  DefMacro!("\\endmathpar", r"\lx@mpr@end\end{center}");
  DefMacro!("\\mathparpagebreakable []", r"\begin{center}\lx@mpr@begin");
  DefMacro!("\\endmathparpagebreakable", r"\lx@mpr@end\end{center}");
  DefMacro!(
    "\\lx@mpr@begin",
    r"\begingroup\let\and\lx@mpr@and\let\par\lx@mpr@par\let\\\lx@mpr@cr\let\eqno\lx@mpr@and\let\hva\mpr@hva
    $\displaystyle\lx@mpr@mark"
  );
  DefMacro!("\\lx@mpr@end", r"\ifmmode$\fi\lx@mpr@split\endgroup");
  // The formula's own level, where a break splits it.
  DefPrimitive!("\\lx@mpr@mark", {
    assign_value("lx@mpr@level", get_boxing_level() as i64, None);
  });
  DefPrimitive!("\\lx@mpr@split", { split_formula() });
  DefPrimitive!("\\lx@mpr@and", { mpr_break(1, r"\mpr@andcr") });
  DefPrimitive!("\\lx@mpr@cr", { mpr_break(2, r"\mpr@cr") });
  // `\par` is `\mpr@andcr` in the whole formula, in its groups, environments and `\hbox`es too (a blank line in an
  // environment of the body, 1811.02440). In a box in a rule that restores it, it is TeX's own: a paragraph box
  // (`\@parboxrestore`, latex.ltx:16275) or a tabular (`\@array`'s `\par`, :16577, nothing in a cell), which the
  // kernel's boxes and tabulars lack (row KERNELPARBOXRESTORE; dashbox's `\dbox` in a rule, 2604.09165).
  DefPrimitive!("\\lx@mpr@par", {
    let mode = lookup_mode();
    if mode == pin!("math") || (mode == pin!("restricted_horizontal") && !par_restored()) {
      mpr_break(1, r"\mpr@andcr")
    } else {
      Ok(vec![digest(TokenizeInternal!(r"\@@par"))?])
    }
  });

  // mathpartir.sty:318-335 `\mprset`'s keys, as the package defines them: `sep` the pieces' skip, `andskip` the skip
  // between a `{mathpar}`'s rules, `style`/`leftstyle`/`rightstyle` the name hooks (`style` without :332's stray
  // "def"); the layout keys (centring, the fraction forms, the skips) set the package's state, which the stub does not
  // read.
  RawTeX!(
    r"\newif\ifmpr@center \mpr@centertrue
\def\mpr@vskip{}
\def\mprset#1{\setkeys{mprset}{#1}}
\define@key{mprset}{andskip}[]{\mpr@andskip=#1}
\define@key{mprset}{lineskip}[]{\lineskip=#1}
\define@key{mprset}{lessskip}[]{\lineskip=0.5\lineskip}
\define@key{mprset}{flushleft}[]{\mpr@centerfalse}
\define@key{mprset}{center}[]{\mpr@centertrue}
\define@key{mprset}{rewrite}[]{\let\mpr@fraction\mpr@@rewrite}
\define@key{mprset}{atop}[]{\let\mpr@fraction\mpr@@nofraction}
\define@key{mprset}{myfraction}[]{\let\mpr@fraction#1}
\define@key{mprset}{fraction}[]{\def\mpr@fraction{\mpr@make@fraction #1}}
\define@key{mprset}{defaultfraction}[]{\let\mpr@fraction\mpr@@fraction}
\define@key{mprset}{sep}{\def\mpr@sep{#1}}
\define@key{mprset}{fractionaboveskip}{\def\mpr@@fractionaboveskip{#1}}
\define@key{mprset}{fractionbelowskip}{\def\mpr@@fractionbelowskip{#1}}
\define@key{mprset}{style}[1]{\def\TirNameStyle{#1}}
\define@key{mprset}{rightstyle}[1]{\def\RightTirNameStyle{#1}}
\define@key{mprset}{leftstyle}[1]{\def\LeftTirNameStyle{#1}}
\define@key{mprset}{vskip}[1]{\def\mpr@vskip{#1}}"
  );
  DefMacro!("\\MathparLineskip", "");
  DefMacro!("\\MathparBindings", "");
  // mathpartir.sty:177 the pieces' skip and :411-421 the name hooks, which documents restyle (`\renewcommand
  // \TirNameStyle`: 10 of the 30k census sample's 30 mathpartir papers) and the `lab` key rebinds.
  RawTeX!(
    r"\def\mpr@sep{2em}
\def\TirNameStyle #1{\small \textsc{#1}}
\def\LeftTirNameStyle #1{\TirNameStyle {#1}}
\def\RightTirNameStyle #1{\TirNameStyle {#1}}
\def\lefttir@name #1{\hbox {\small \LeftTirNameStyle{#1}}}
\def\righttir@name #1{\hbox {\small \RightTirNameStyle{#1}}}
\let\TirName\lefttir@name
\let\LeftTirName\lefttir@name
\let\DefTirName\lefttir@name
\let\LabTirName\lefttir@name
\let\RightTirName\righttir@name"
  );
});
