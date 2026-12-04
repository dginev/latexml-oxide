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
//! continues. Lost fidelity: precise label placement, multi-rule
//! `\and` separation. Gained: error-free conversion + readable
//! inference rules.
use latexml_package::prelude::*;

// mathpartir lays out the `\\`-separated pieces of a rule's premises AND conclusion side by side (mathpartir.sty:305,
// :133-146 `\mpr@makelist`); in our `\frac` each top-level `\\` becomes `\quad`, as raw it errs in `\frac`, starts a
// row in `gather*` (1702.02972) or ends a `p{}` cell's row with math open (1706.02701). A `\\` inside a group or an
// environment stays (braced `cases`, 2604.09165; an unbraced `array`, rows in mathpartir 1.1.1, 1703.06021). A `[dim]`
// after `\\` is skipped when its `]` closes in the piece, though mathpartir prints it
// (RED mathpartir_row_break_spacing_red).
fn split_rows(arg: Tokens, out: &mut Vec<Token>) {
  let toks = arg.unlist();
  let is_other = |t: &Token, c: &str| t.get_catcode() == Catcode::OTHER && t.to_string() == c;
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
      out.push(t);
      continue;
    }
    out.push(T_CS!("\\quad"));
    if i < toks.len()
      && is_other(&toks[i], "[")
      && let Some(close) = dim_close(&toks[i..])
    {
      i += close + 1;
    }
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

// mathpartir.sty:338-373, the keys of `\inferrule*`'s options.
const MPR_KEYS: &str = "flushleft center rewrite myfraction fraction width sep before lab Lab style rightstyle \
  leftstyle vskip narrower leftskip reduce rightskip LEFT left Left right RIGHT Right vdots after vcenter";

LoadDefinitions!({
  Warn!(
    "missing_file",
    "mathpartir.sty",
    "mathpartir.sty is minimally stubbed — \\inferrule renders as a frac; mathpar / mathparpagebreakable wrap their body in a display equation."
  );
  // mathpartir.sty:34 `\RequirePackage{keyval}`.
  RequirePackage!("keyval");

  // `\inferrule*` takes the starred branch (mathpartir.sty:394-402 `\mpr@inferstar`), `\inferrule` the
  // `[label]{premises}{conclusion}` one (:287 `\mpr@inferrule`, which packages also call directly; 2403.15122).
  DefMacro!("\\inferrule OptionalMatch:*", sub[(star)] {
    Ok(Tokens!(T_CS!(if star.is_some() { "\\mpr@inferstar@" } else { "\\mpr@inferrule" })))
  });
  // `\ensuremath`: rules are also set in text mode, bare in a tabular cell (1404.0085), where a bare `\frac` left an
  // `XMApp` with no `<ltx:Math>` in the `<ltx:td>`.
  DefMacro!("\\mpr@inferrule [] {} {}", sub[(label, prem, conc)] {
    let mut out: Vec<Token> = Vec::new();
    out.push(T_CS!("\\ensuremath"));
    out.push(T_BEGIN!());
    out.push(T_CS!("\\frac"));
    out.push(T_BEGIN!());
    split_rows(prem, &mut out);
    out.push(T_END!());
    out.push(T_BEGIN!());
    split_rows(conc, &mut out);
    out.push(T_END!());
    out.push(T_END!());
    if let Some(lab) = label
      && !is_blank(&lab) {
        out.push(T_CS!("\\quad"));
        out.push(T_CS!("\\textsc"));
        out.push(T_BEGIN!());
        out.extend(lab.unlist());
        out.push(T_END!());
      }
    Ok(Tokens::new(out))
  });
  // mathpartir.sty:376-382 reads the starred rule's options as `mpr` keys (:338-373): `left`/`Left`/`LEFT` name
  // the rule before it, `right`/`Right`/`RIGHT` after it (a `\quad` apart, as the label), `lab`/`Lab` as
  // `\inferrule`'s label; the layout keys have no effect here (1712.01800 `[vcenter,right=…]`, 2105.01632 `[lab=…]`).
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
      match key.as_str() {
        "lab" | "Lab" => label = (!blank).then_some(value),
        _ if blank => {},
        "left" | "Left" => before.extend(Tokens!(named("\\LeftTirName"), T_CS!("\\quad")).unlist()),
        "LEFT" => before.extend(Tokens!(T_BEGIN!(), value, T_END!(), T_CS!("\\quad")).unlist()),
        "right" | "Right" => after.extend(Tokens!(T_CS!("\\quad"), named("\\RightTirName")).unlist()),
        "RIGHT" => after.extend(Tokens!(T_CS!("\\quad"), T_BEGIN!(), value, T_END!()).unlist()),
        _ => {},
      }
    }
    let label = label.map(|l| Tokens!(T_OTHER!("["), T_BEGIN!(), l, T_END!(), T_OTHER!("]")));
    let rule = Tokens!(T_CS!("\\mpr@inferrule"), label.unwrap_or_default(),
      T_BEGIN!(), prem, T_END!(), T_BEGIN!(), conc, T_END!());
    Ok(Tokens!(T_CS!("\\ensuremath"), T_BEGIN!(), Tokens::new(before), rule, Tokens::new(after), T_END!()))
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
\def\mpr@eqno#1{\mpr@andcr #1\hskip 0em plus -1fil \penalty 10}"
  );

  // `mathpar` environment: wrap body in a display equation.
  // Optional `[keys]` consumed and discarded — we don't honour
  // mathpartir's lineskip / column-width keys, those are
  // typesetting hints with no HTML equivalent.
  DefMacro!("\\mathpar []", "\\begin{equation*}");
  DefMacro!("\\endmathpar", "\\end{equation*}");
  // mathparpagebreakable is identical for our rendering purposes —
  // it differs from `mathpar` only in page-break behaviour, which
  // is irrelevant in HTML.
  DefMacro!("\\mathparpagebreakable []", "\\begin{equation*}");
  DefMacro!("\\endmathparpagebreakable", "\\end{equation*}");

  // Configuration setters: silently consume their keyval argument.
  DefMacro!("\\mprset {}", "");
  DefMacro!("\\MathparLineskip", "");
  DefMacro!("\\MathparBindings", "");
  // Label-style hooks: pass-through `#1` so the label still renders.
  DefMacro!("\\TirName {}", "\\textsc{#1}");
  DefMacro!("\\LeftTirName {}", "\\textsc{#1}");
  DefMacro!("\\RightTirName {}", "\\textsc{#1}");
  DefMacro!("\\TirNameStyle {}", "\\textsc{#1}");
  DefMacro!("\\LeftTirNameStyle {}", "\\textsc{#1}");
  DefMacro!("\\RightTirNameStyle {}", "\\textsc{#1}");
});
