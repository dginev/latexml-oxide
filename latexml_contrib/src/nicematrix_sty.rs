//! nicematrix.sty: a `{<x>NiceMatrix}` is a real math array, with its `\CodeBefore` cell colors.
//!
//! Perl has no nicematrix binding. Each `\begin{<x>NiceMatrix}[opts]` (`NiceMatrix`, `pNiceMatrix`, `bNiceMatrix`,
//! `BNiceMatrix`, `vNiceMatrix`, `VNiceMatrix`) is the amsmath matrix of its delimiter (`b` `[]`, `p` `()`, `B` `{}`,
//! `v` `||`, `V` `‖‖`, plain none) through the shared `\lx@ams@matrix` path (`amsmath_sty.rs`, `base_xmath.rs:1151`),
//! so the entries are a real `ltx:XMDual > XMWrap > XMArg > XMArray` (formerly a placeholder note, an `Error:undefined`
//! and the body discarded):
//! - `\CodeBefore … \Body`: the color commands (`\rectanglecolor`, `\cellcolor`, `\rowcolor`, `\columncolor`,
//!   `\arraycolor`) record fill rectangles (1-based, over the main matrix) at digestion; a no-output
//!   `\lx@nicematrix@applycolors` run after the matrix closes, as colortbl's `\lxsetcellcolor`, paints
//!   `backgroundcolor` (`LaTeXML-math.rnc:330`) onto the covered `ltx:XMCell`s, the colors through
//!   `color_sty::parse_color` (`blue!15`). Each call snapshots its rectangles and flags in its digest-time `properties`
//!   closure, before the next `\begin` clears the thread-local. `pmml_array` carries `XMCell/@backgroundcolor` to
//!   `mathbackground`, which the XSLT turns into the `--ltx-bg-color` variable the CSS paints.
//! - `[first-row,first-col]` labels stay inside the array (row 0, column 0) as `thead='column'`/`'row'`
//!   (`LaTeXML-math.rnc:352`), not outside the brackets.
//! - The tabular-like family (`NiceArray`, `pNiceArray`, …, `NiceTabular`, `NiceTabular*`, `NiceTabularX`, with a
//!   `{colspec}`) is an `{array}` or a `{tabular}` of that preamble.
//! - The commands of a body (`\Block`, `\Cdots`, `\diagbox`, …) exist in these environments alone (`BODY_COMMANDS`).
//!
//! Only the color commands of `\CodeBefore` are read; other decorations (`\tikz`, `\SubMatrix`, …) may err, the matrix
//! still rendering. Several matrices in one display work (the walk paints the last matrix-XMDual, guard
//! `cluster_nicematrix_multi_matrix_no_color_leak_6569`); a matrix nested in another's cell does not: the inner
//! `\begin` clears the outer's rectangles and both share one first-row/first-col flag pair. The ar5iv
//! `nicematrix.sty.ltxml` stub still errs. Witness 2410.00317 (html_feedback #6569; 5
//! `bNiceMatrix[first-row,first-col]`, each with `\CodeBefore … \Body` and `\rectanglecolor{blue!15}`). Guard
//! `06_cluster_regressions::cluster_nicematrix_codebefore_6569` (the `XMArray`, exactly 6 `backgroundcolor` cells,
//! `thead` labels, 0 errors). The bundled `c!p` mix-weight fix is `color_sty::try_color_algebra` (SYNC "Rust Error
//! Fixes"). (OD #145)
use std::cell::{Cell as StdCell, RefCell};

use latexml_package::{
  engine::tex_tables::alignment_newline_then, package::color_sty::parse_color, prelude::*,
};

/// A rectangle of cells to fill, in nicematrix's 1-based MAIN-matrix
/// coordinates (the `first-row`/`first-col` label line is excluded). `r2`/`c2`
/// may be `i32::MAX` to mean "through the last row/column" (`\rowcolor`,
/// `\columncolor`, `\arraycolor`); clamped to the real cell count at apply time.
#[derive(Clone)]
struct NiceRect {
  bg: String,
  r1: i32,
  c1: i32,
  r2: i32,
  c2: i32,
}

thread_local! {
  /// `\CodeBefore` color rectangles recorded for the matrix currently being
  /// built. Reset at each `\begin{<x>NiceMatrix}` (`\lx@nice@setopts`), drained
  /// and painted onto the built `ltx:XMArray` by `\lx@nicematrix@applycolors`.
  /// thread_local + `RefCell` per project rule (never a `Mutex`).
  static NICE_RECTS: RefCell<Vec<NiceRect>> = const { RefCell::new(Vec::new()) };
  /// Whether the current matrix declared `first-row` / `first-col`: shifts the
  /// coordinate origin by one and marks the label line `thead`.
  static NICE_FIRST_ROW: StdCell<bool> = const { StdCell::new(false) };
  static NICE_FIRST_COL: StdCell<bool> = const { StdCell::new(false) };
  static NICE_NAME: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The commands nicematrix lets in the group of its own environments alone (nicematrix.sty:1624-1656, custom lines :6789):
/// `\X` is `\lx@nicematrix@body@X` in a body ([`enter_body`]), the document's outside. Witnesses 2504.02415, 2411.11754,
/// 2403.12771 (diagbox's own `\diagbox` in a plain tabular). Its `\cline`, `\cellcolor`… differ in the drawing alone.
const BODY_COMMANDS: &[&str] = &[
  "Ldots",
  "Cdots",
  "Vdots",
  "Ddots",
  "Iddots",
  "Hline",
  "Hspace",
  "Hdotsfor",
  "Vdotsfor",
  "Block",
  "rotate",
  "CodeAfter",
  "diagbox",
  "NotEmpty",
  "TopRule",
  "MidRule",
  "BottomRule",
  "RowStyle",
  "Hbrace",
  "Vbrace",
  "hdottedline",
  "cdottedline",
  "DoubleRule",
  "rowcolors",
  "rowlistcolors",
];

/// Whether the innermost nicematrix environment is a tabular one (nicematrix.sty:3829 `\l__nicematrix_tabular_bool`),
/// its cells text, or an array.
const TABULAR: &str = "nicematrix_tabular";

/// Lets the [`BODY_COMMANDS`] in the environment that begins, in its group, and `\Body` where it is free (:1642).
fn enter_body(tabular: bool) -> Result<()> {
  assign_value(TABULAR, tabular, None);
  for name in BODY_COMMANDS {
    let_i(
      &T_CS!(s!("\\{name}")),
      &T_CS!(s!("\\lx@nicematrix@body@{name}")),
      None,
    );
  }
  let body = T_CS!("\\Body");
  if !is_defined("\\Body") {
    let_i(&body, &T_CS!("\\lx@nicematrix@body@Body"), None);
  }
  // `\@ifnextchar` is amsmath's `\new@ifnextchar` there (:1679), which skips no space: a row, a nested table's too, may
  // begin with `[` or `*` (2409.16875). The kernel's row end keeps its name, by which cell scanners know it.
  let row_end = T_CS!("\\lx@alignment@newline");
  DefMacro!(row_end, None, { alignment_newline_then(false, &[])? });
  for name in ["\\@tabularcr", "\\@arraycr"] {
    let_i(&T_CS!(name), &row_end, None);
  }
  Ok(())
}

/// The key `renew-matrix`, of `\NiceMatrixOptions` and of the package (nicematrix.sty:1107, :9588): amsmath's delimited
/// matrices are nicematrix's own, their bodies too (:8416-8432 `\__nicematrix_renew_matrix:`).
fn renew_matrix(options: &str) -> Result<()> {
  if nice_opts_has(options, "renew-matrix") {
    for matrix in ["pmatrix", "vmatrix", "Vmatrix", "bmatrix", "Bmatrix"] {
      let (delimiter, _) = matrix.split_at(1);
      for end in ["", "end"] {
        let renewed = Tokens!(T_CS!(s!("\\{end}{delimiter}NiceMatrix")));
        def_macro(T_CS!(s!("\\{end}{matrix}")), None, renewed, None)?;
      }
    }
  }
  Ok(())
}

/// The tokens around a `\Block`'s body that is a paragraph box, else `None` (nicematrix.sty:7303-7322): one column wide in
/// a column with a width (:7369-7392; a `p`, `m`, `b` or `V` cell is that paragraph already), or with the key `p` or `j`
/// (:7981-7995). Witness 2409.12034 (a `\\` in a list item).
fn block_paragraph(keys: &str, dims: &str) -> Option<(Vec<Token>, Vec<Token>)> {
  let key = |names: &[&str]| {
    keys
      .split(',')
      .map(str::trim)
      .rfind(|key| names.contains(key))
      .map(str::to_ascii_lowercase)
  };
  let one_column = dims
    .split_once('-')
    .is_none_or(|(_, columns)| columns.trim() == "1");
  let alignment = lookup_alignment()?;
  let mut data = alignment.alignment_cell()?.borrow_mut();
  let cell = data.current_column()?;
  let holds = |name: &str| {
    cell
      .before
      .as_ref()
      .is_some_and(|before| before.unlist_ref().contains(&T_CS!(name)))
  };
  let wide = holds("\\lx@tabular@p");
  let of_column = one_column && lookup_bool(TABULAR) && (wide || cell.width.is_some());
  if !of_column && key(&["p", "j"]).is_none() {
    return None;
  }
  // The block's own key, else its one column's, else centred (:7293-7302).
  let hpos = key(&["l", "c", "r", "j", "L", "C", "R"]).unwrap_or_else(|| {
    let of_cell = |hpos: &&str| {
      holds(&s!("\\lx@nicematrix@column@{hpos}"))
        || (cell.width.is_some()
          && cell.align
            == Some(match *hpos {
              "l" => Align::Left,
              _ => Align::Right,
            }))
    };
    let hpos = ["l", "r"].into_iter().filter(|_| one_column).find(of_cell);
    hpos.unwrap_or("c").to_string()
  });
  let mut settings = vec![T_CS!("\\let"), T_CS!("\\\\"), T_CS!("\\@normalcr")];
  match hpos.as_str() {
    "l" => settings.push(T_CS!("\\raggedright")),
    "r" => settings.push(T_CS!("\\raggedleft")),
    "j" => {},
    _ => settings.push(T_CS!("\\centering")),
  }
  let (mut before, after) = if wide || holds("\\lx@restore@interline") {
    (vec![T_BEGIN!()], vec![T_CS!("\\par"), T_END!()])
  } else if let Some(width) = cell.width.filter(|_| of_column) {
    let begin = s!("\\begin{{minipage}}[c]{{{width}}}");
    (
      Tokenize!(TeXString::assembled(begin)).unlist(),
      Tokenize!(TeXString::from("\\end{minipage}")).unlist(),
    )
  } else {
    let begin = Tokens!(
      T_CS!("\\vtop"),
      T_BEGIN!(),
      T_CS!("\\lx@restore@interline"),
      T_CS!("\\parindent"),
      T_CS!("\\z@")
    );
    (begin.unlist(), vec![T_CS!("\\par"), T_END!()])
  };
  before.extend(settings);
  Some((before, after))
}

/// Parse an `i-j` cell coordinate ("row-col").
fn nice_parse_cell(s: &str) -> Option<(i32, i32)> {
  let (a, b) = s.trim().split_once('-')?;
  Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

/// Parse a comma list of `i` / `i-j` items into inclusive `(lo, hi)` ranges
/// (`\rowcolor{2,4-5}` → `[(2,2),(4,5)]`).
fn nice_ranges(list: &str) -> Vec<(i32, i32)> {
  list
    .split(',')
    .filter_map(|item| {
      let item = item.trim();
      if item.is_empty() {
        return None;
      }
      match item.split_once('-') {
        Some((a, b)) => Some((a.trim().parse().ok()?, b.trim().parse().ok()?)),
        None => {
          let n = item.parse().ok()?;
          Some((n, n))
        },
      }
    })
    .collect()
}

/// Record a fill rectangle, normalizing corner order.
fn nice_push_rect(bg: &str, r1: i32, c1: i32, r2: i32, c2: i32) {
  NICE_RECTS.with(|cell| {
    cell.borrow_mut().push(NiceRect {
      bg: bg.to_string(),
      r1: r1.min(r2),
      c1: c1.min(c2),
      r2: r1.max(r2),
      c2: c1.max(c2),
    });
  });
}

// The `\rectanglecolor` recorders run at DIGESTION (DefPrimitive); the color-walk
// runs at CONSTRUCTION (DefConstructor) — two separate phases. So the whole
// document is digested (every matrix's CodeBefore recording into NICE_RECTS,
// cleared between matrices) BEFORE any color-walk runs; by then the thread_local
// holds only the last matrix's rects. To bridge the phase boundary, each matrix's
// `\lx@nicematrix@applycolors` snapshots ITS rects + flags into a whatsit property
// (in the digest-time `properties` closure) and reads them back at construction.
// `#` is disallowed in the encoding fields anyway (hex has no `,`/`|`/`;`).

/// Encode `(first_row, first_col, rects)` as a flat whatsit-property string.
fn nice_encode(fr: bool, fc: bool, rects: &[NiceRect]) -> String {
  let body: Vec<String> = rects
    .iter()
    .map(|r| format!("{},{},{},{},{}", r.r1, r.c1, r.r2, r.c2, r.bg))
    .collect();
  format!("{};{};{}", u8::from(fr), u8::from(fc), body.join("|"))
}

/// Whether a comma-separated key list contains `flag` as its own key — matching
/// the exact key (before any `=`), so `first-row` is NOT satisfied by
/// nicematrix's unrelated `code-for-first-row` styling key.
fn nice_opts_has(opts: &str, flag: &str) -> bool {
  opts.split(',').any(|tok| {
    let key = tok.split('=').next().unwrap_or("").trim();
    key == flag
  })
}

/// Extract the value for a `key=value` option in a comma-separated key list.
fn nice_opts_get(opts: &str, key: &str) -> Option<String> {
  for tok in opts.split(',') {
    let mut parts = tok.splitn(2, '=');
    let k = parts.next().unwrap_or("").trim();
    if k == key {
      return parts.next().map(|v| v.trim().to_string());
    }
  }
  None
}

/// Inverse of [`nice_encode`].
fn nice_decode(data: &str) -> (bool, bool, Vec<NiceRect>) {
  let mut it = data.splitn(3, ';');
  let fr = it.next() == Some("1");
  let fc = it.next() == Some("1");
  let rects = it
    .next()
    .unwrap_or("")
    .split('|')
    .filter(|s| !s.is_empty())
    .filter_map(|s| {
      let f: Vec<&str> = s.splitn(5, ',').collect();
      if f.len() != 5 {
        return None;
      }
      Some(NiceRect {
        r1: f[0].parse().ok()?,
        c1: f[1].parse().ok()?,
        r2: f[2].parse().ok()?,
        c2: f[3].parse().ok()?,
        bg: f[4].to_string(),
      })
    })
    .collect();
  (fr, fc, rects)
}

/// Rewrite nicematrix's own column options, which the standard template
/// reader must not see (nicematrix parses its preamble itself,
/// nicematrix.sty `\__nicematrix_rec_preamble:n`):
/// - `|[color=blue,start=2]` → `|`: the rule color/thickness keys are styling;
///   unstripped, every following letter of the key text is miscounted as a
///   column and the whole tabular desyncs (the nicematrix manual's ×54 `Extra
///   alignment tab` cascade + a readBalanced runaway to EOF).
/// - `X[<keys>]` → `X`, after the `>{…}` of the horizontal position the keys
///   give (:2788-2826 `\__nicematrix_make_preamble_X_i:n` sets the
///   `nicematrix / p-column` keys, :2390; `c`/`l`/`r` are `\centering`/
///   `\raggedright`/`\raggedleft`, :2400-2415, justified without one); the
///   weight and the vertical position are print layout. Unstripped, `X[c,m]`
///   read an `m` column of width `]`, which calc reports (nicematrix manual
///   ×5, `X[0.5,c,m]`, `X[m]`).
/// - `p[<keys>]{w}` / `m[…]` / `b[…]` the same way (:2368-2398 `\__nicematrix_p:`, the same `p-column` keys; witness
///   2607.15452 `p[c]{5pt}`, whose `[c]` was read as columns).
fn nice_strip_rule_opts(toks: Vec<Token>) -> Vec<Token> {
  let is_char = |t: &Token, c: &str| t.get_catcode() != Catcode::CS && t.with_str(|s| s == c);
  let mut out: Vec<Token> = Vec::with_capacity(toks.len());
  let mut i = 0;
  while i < toks.len() {
    let t = toks[i];
    let is_bar = is_char(&t, "|");
    let is_x =
      t.get_catcode() == Catcode::LETTER && t.with_str(|s| matches!(s, "X" | "p" | "m" | "b"));
    // `\__nicematrix_X: #1 #2` reads the next token as an undelimited
    // argument, past spaces.
    let mut open = i + 1;
    if is_x {
      while toks
        .get(open)
        .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
      {
        open += 1;
      }
    }
    if (is_bar || is_x) && toks.get(open).is_some_and(|next| is_char(next, "[")) {
      let mut close = open + 1;
      while close < toks.len() && !is_char(&toks[close], "]") {
        close += 1;
      }
      let mut letter = t;
      if is_x {
        let keys = Tokens::new(toks[open + 1..close.min(toks.len())].to_vec()).to_string();
        let hpos = keys
          .split(',')
          .map(str::trim)
          .rfind(|key| matches!(*key, "c" | "l" | "r"));
        // the vertical keys pick the paragraph column's letter (:2360-2365, `t` a meta of `p`)
        if !t.with_str(|s| s == "X")
          && let Some(vpos) = keys
            .split(',')
            .map(str::trim)
            .rfind(|key| matches!(*key, "p" | "t" | "m" | "b"))
        {
          letter = T_LETTER!(if vpos == "t" { "p" } else { vpos });
        }
        if let Some(hpos) = hpos {
          let ragged = match hpos {
            "c" => "\\centering",
            "l" => "\\raggedright",
            _ => "\\raggedleft",
          };
          // (the marker: what a `\Block` in the column aligns by, `block_paragraph`)
          out.extend([
            T_OTHER!(">"),
            T_BEGIN!(),
            T_CS!(s!("\\lx@nicematrix@column@{hpos}")),
            T_CS!(ragged),
            T_CS!("\\arraybackslash"),
            T_END!(),
          ]);
        }
      }
      out.push(letter);
      i = close + 1;
      continue;
    }
    out.push(t);
    i += 1;
  }
  out
}

/// Merge the two optional key lists of a `[opts]{colspec}[opts]` signature
/// (nicematrix.sty:2007 keys are set from both) into one comma list.
fn nice_merge_opts(a: Option<Tokens>, b: Option<Tokens>) -> Tokens {
  let mut out: Vec<Token> = Vec::new();
  for o in [a, b].into_iter().flatten() {
    let toks = o.unlist();
    if toks.is_empty() {
      continue;
    }
    if !out.is_empty() {
      out.push(T_OTHER!(","));
    }
    out.extend(toks);
  }
  Tokens::new(out)
}

/// nicematrix.sty:1953 `t \CodeBefore`: whether a `\CodeBefore … \Body` pre-layer opens the matrix, spaces skipped,
/// before the matrix's own alignment starts. ltcmd tests it with an expl3 peek, which runs between
/// `\group_align_safe_begin:` and `_end:` (expl3-code.tex:9730; l3basics' `\if_false: { \fi:` brace, which tex.web
/// §342 counts), so a `&` it meets is no tab of an alignment around the matrix. Peeked (`peek_token`, alignment-safe
/// in the same way), not read as `\@ifnextchar`'s `\futurelet` does: a first row that starts with `&`
/// (`\begin{pNiceArray}{cc}[first-row]` + newline + `& \text{$i$th} & …`) inside `align` gave that `&` to the align
/// (12 errors, the matrix broken, pdflatex 0; 2302.00928, 2406.05750, 2207.07825). Guard
/// `perfect_kernel_batch79o::a_matrix_row_that_starts_with_a_tab_is_the_matrixs`.
fn nice_code_before_follows() -> Result<bool> {
  loop {
    match ::latexml_core::gullet::peek_token()? {
      Some(t) if t.get_catcode() == Catcode::SPACE => {
        let _ = ::latexml_core::gullet::read_token()?;
      },
      Some(t) => return Ok(t == T_CS!("\\CodeBefore")),
      None => return Ok(false),
    }
  }
}

/// `\begin{NiceTabular…}[opts]{colspec}[opts]` → `\lx@nice@setopts{opts}
/// \lx@nice@array@begin{<starter>{colspec'}}` with the rule-only column
/// options stripped from the colspec (see `\NiceTabular` below), and a `c`
/// grown on the side of `first-col`/`last-col` (the label column every
/// source row then carries — nicematrix.tex:2569/2617; without it each row
/// overflows the template: "Extra alignment tab"). Same growth as the array
/// family's `\NiceArrayWithDelims`.
fn nice_tabular_expansion(
  opts_toks: Tokens,
  pream: Vec<Token>,
  starter: Vec<Token>,
  guard_column: bool,
) -> Tokens {
  let opts_str = opts_toks.to_string();
  let mut out: Vec<Token> = vec![T_CS!("\\lx@nicematrix@entertabular")];
  out.push(T_CS!("\\lx@nice@setopts"));
  out.push(T_BEGIN!());
  out.extend(opts_toks.unlist());
  out.push(T_END!());
  out.push(T_CS!("\\lx@nice@array@begin"));
  out.push(T_BEGIN!());
  out.extend(starter);
  out.push(T_BEGIN!());
  if nice_opts_has(&opts_str, "first-col") {
    out.push(T_LETTER!("c"));
  }
  out.extend(nice_strip_rule_opts(pream));
  if nice_opts_has(&opts_str, "last-col") {
    out.push(T_LETTER!("c"));
  }
  // nicematrix.sty:2236-2243: with no width given, the preamble ends in a guard column `> { \__nicematrix_err_too_much_cols: } l`,
  // whose template errs only when a cell runs it — a `\multicolumn` spanning into it runs none, silent in TeX (2505.05139:
  // `A & \multicolumn{3}{|c|}{B}` in a three-column `{NiceTabular}`; was "Extra alignment tab").
  if guard_column {
    out.extend([
      T_OTHER!(">"),
      T_BEGIN!(),
      T_CS!("\\lx@nicematrix@err@too@much@cols"),
      T_END!(),
      T_LETTER!("l"),
    ]);
  }
  out.push(T_END!());
  out.push(T_END!());
  Tokens::new(out)
}

/// The fill color of a `\CodeBefore` color command. nicematrix.sty:5605-5616 (`\__nicematrix_color_opacity:w`) reads
/// the optional argument as keys: `opacity=` sets the fill opacity (`\pgfsetfillopacity`), and what is left is the
/// color model. A fill at opacity `o` over the white page shows as the color mixed with white at `o`. Witness
/// 2605.25123 (`\columncolor[opacity=0.2]{blue}{3}`, an "Unrecognized color model" Error before).
fn nice_color(model: Option<Tokens>, color: Tokens) -> Result<String> {
  let mut opacity = None;
  let mut keys = Vec::new();
  if let Some(model) = model {
    for key in do_expand(model)?
      .to_string()
      .split(',')
      .map(str::trim)
      .filter(|key| !key.is_empty())
    {
      match key.split_once('=') {
        Some((name, value)) if name.trim() == "opacity" => {
          opacity = value.trim().parse::<f64>().ok()
        },
        _ => keys.push(key.to_string()),
      }
    }
  }
  let model = (!keys.is_empty()).then(|| keys.join(","));
  let color = parse_color(model.as_deref(), &do_expand(color)?.to_string());
  Ok(
    match opacity {
      Some(opacity) => color.mix(&common::color::WHITE, opacity.clamp(0.0, 1.0)),
      None => color,
    }
    .to_attribute(),
  )
}

LoadDefinitions!({
  // nicematrix.sty:9595 reads its options with `\ProcessKeyOptions`, which marks them processed: `\@curroptions` stays as it was.
  key_options_processed()?;
  RequirePackage!("pgfcore");
  RequirePackage!("amsmath");
  RequirePackage!("array");
  RequirePackage!("colortbl");
  // nicematrix.sty:146-159 `\ProvideDocumentCommand \iddots { }`, the inverse diagonal dots (mathdots' `\iddots`,
  // U+22F0), defined only when no package defined it first (26 papers; 2108.05847, 2210.04594, 2303.11962,
  // 2309.01644, 2402.13113). `\Iddots` below is nicematrix's own (nicematrix.sty:1632 `\__nicematrix_Iddots:`, which
  // :1552 lets `\iddots` to inside its environments), whatever a paper made `\iddots` (the private
  // `\lx@nicematrix@Iddots`, reverting as `\Iddots`). Guards: `perfect_kernel_batch68j::nicematrix_provides_iddots`,
  // `::nicematrix_iddots_keeps_a_paper_definition`.
  if !is_defined("\\iddots") {
    DefMath!("\\iddots", None, "\u{22F0}", role => "ID");
  }
  DefMath!("\\lx@nicematrix@Iddots", None, "\u{22F0}", role => "ID", name => "iddots", alias => "\\Iddots");
  // nicematrix's own preamble parser accepts `V{width}` (nicematrix.sty:2541:
  // a varwidth[t] cell when varwidth is loaded — varwidth.sty:308-313 only
  // registers its `\newcolumntype{V}` when array preceded it, which is the
  // uncommon order). Model it as the top-attached paragraph column `p{width}`
  // (tex_tables.rs `\lx@tabular@p t`): natural-width-up-to is print layout.
  // Unregistered, the reader's "safety valve" re-read `3cm` as columns and
  // `m` consumed the template's closing brace — nicematrix/nicematrix
  // exemplar 109 → 1002 errors + Fatal after b33.
  DefColumnType!("V{}", sub[(width)] {
    let mut before = vec![T_CS!("\\lx@tabular@p"), T_LETTER!("t"), T_BEGIN!()];
    before.extend(width.unlist());
    before.push(T_END!());
    before.push(T_BEGIN!());
    with_building_template(|template| {
      template.add_column(Cell {
        before: Some(Tokens::new(before)),
        after: Some(Tokens!(T_END!())),
        align: Some(Align::Justify),
        vattach: Some("top".to_string()),
        ..Default::default()
      })
    });
  });
  // nicematrix.sty L21-22 defines its own `\myfileversion`/`\myfiledate`
  // (its manual typesets them on the title page). The binding shadows the
  // raw load, so read the REAL values from the installed .sty rather than
  // hardcoding a copy that drifts with the TL version.
  if let Some(path) = find_file("nicematrix.sty", None)
    && let Ok(src) = std::fs::read_to_string(&path)
  {
    for name in ["myfileversion", "myfiledate"] {
      let needle = s!("\\def\\{name}{{");
      if let Some(pos) = src.find(&needle)
        && let Some(end) = src[pos + needle.len()..].find('}')
      {
        let val = &src[pos + needle.len()..pos + needle.len() + end];
        def_macro(T_CS!(s!("\\{name}")), None, Tokens!(Explode!(val)), None)?;
      }
    }
  }

  // NiceTabular[opts]{colspec}[opts] is nicematrix's tabular-like
  // environment; the real nicematrix.sty (L3806-3841) reduces it to \NiceArray
  // under a text-mode tabular flag. Degrade faithfully to \tabular with the SAME
  // colspec, dropping the nicematrix-only [opts] — recovers real tables (witnesses
  // 2605.08776, 2605.13835, 2605.18423; issue 736: 2407.04619) instead of discarding the body +
  // Error:undefined. Beyond-Perl: the ar5iv nicematrix.sty.ltxml stub still errors
  // here; mirror this upgrade there for strict Rust<->ar5iv parity.
  // Routed through the same `\CodeBefore … \Body` grabber as the matrix
  // family: executed INLINE, nicematrix's 2-arg `\rowcolor{color}{rows}`
  // (vs colortbl's 1-arg) desyncs the tabular's cell counting and a later
  // `\cmidrule` lands mid-cell ("\noalign cannot be used here" — the
  // exemplar manual's last error). Recorded rects are simply not painted for
  // text tabulars (color overlay is styling; the content is what matters).
  DefMacro!("\\NiceTabular OptionalBalanced {} OptionalBalancedNoSkip", sub[(opts, pream, post)] {
    let opts_toks = nice_merge_opts(opts.map(|o| Tokens!(o.revert())), post.map(|o| Tokens!(o.revert())));
    nice_tabular_expansion(opts_toks, pream.revert(), vec![T_CS!("\\tabular")], true)
  }, locked => true);
  DefMacro!("\\endNiceTabular", "\\endtabular\\lx@nicematrix@materializenodes", locked => true);
  // The guard column's template (nicematrix.sty:9660-9670 `\__nicematrix_err_too_much_cols:`, :9739-9745 the message): a
  // row with more cells than the preamble declares. nicematrix stops TeX there (`\msg_fatal`); the conversion goes on
  // with the cell kept, an Error as the kernel's "Extra alignment tab" it replaces.
  DefPrimitive!("\\lx@nicematrix@err@too@much@cols", {
    Error!(
      "unexpected",
      "&",
      "Too much columns: in this row you try to use more columns than allowed by your {NiceTabular}"
    );
  });
  // NiceTabular* {width}[opts]{colspec}[opts] / NiceTabularX {width}[opts]
  // {colspec}[opts] (nicematrix.sty:3788/3801 `{ m O{} m !O{} }`): the SAME
  // reduction; `NiceTabularX` is a tabularx (its `X` columns need the
  // tabularx column engine — `\tabular{l||*{3}{X}}` had dropped every X cell,
  // witness nicematrix.tex `\begin{NiceTabularX}{\linewidth}{l||*{\LastDay}{X}}`)
  // and `NiceTabular*` a `\tabular*` — the fixed total width is print layout.
  RequirePackage!("tabularx");
  DefMacro!(T_CS!("\\NiceTabular*"), "{} OptionalBalanced {} OptionalBalancedNoSkip", sub[(width, opts, pream, post)] {
    let mut starter = vec![T_CS!("\\tabular*"), T_BEGIN!()];
    starter.extend(width.revert()?.unlist());
    starter.push(T_END!());
    let opts_toks = nice_merge_opts(
      if opts.is_some() { Some(opts.revert()?) } else { None },
      if post.is_some() { Some(post.revert()?) } else { None },
    );
    nice_tabular_expansion(opts_toks, pream.revert()?.unlist(), starter, false)
  });
  DefMacro!(
    T_CS!("\\endNiceTabular*"),
    None,
    "\\csname endtabular*\\endcsname\\lx@nicematrix@materializenodes"
  );
  DefMacro!("\\NiceTabularX{} OptionalBalanced {} OptionalBalancedNoSkip", sub[(width, opts, pream, post)] {
    let mut starter = vec![T_CS!("\\tabularx"), T_BEGIN!()];
    starter.extend(width.revert());
    starter.push(T_END!());
    let opts_toks = nice_merge_opts(
      opts.map(|o| Tokens!(o.revert())),
      post.map(|o| Tokens!(o.revert())),
    );
    nice_tabular_expansion(opts_toks, pream.revert(), starter, false)
  }, locked => true);
  DefMacro!("\\endNiceTabularX", "\\endtabularx\\lx@nicematrix@materializenodes", locked => true);

  //======================================================================
  // #6569: the math Nice* MATRIX family renders as real bracketed math arrays,
  // with `\CodeBefore` cell coloring and `first-row`/`first-col` header marking.
  // Beyond-Perl (no Perl nicematrix binding). OXIDIZED_DESIGN divergence.
  //
  // A `\begin{<x>NiceMatrix}[opts] \CodeBefore <color-cmds> \Body <rows> \end{...}`
  // reduces to the amsmath matrix flavour for the delimiter <x> (b->[], p->(),
  // B->{}, v->||, V->‖‖, plain->none), so the entries render through the real
  // math-array engine (amsmath_sty.rs:384-391, base_xmath.rs:1151) instead of a
  // discarded placeholder. `\CodeBefore … \Body` (nicematrix.sty:1772-1780,2042)
  // records background rectangles; `\lx@nicematrix@applycolors` paints them onto
  // the built XMArray afterward. `[first-row,first-col]` (counters 490-492,904-905)
  // shift the origin and mark the label cells `thead`.
  //
  // Limitation: only the color commands in `\CodeBefore` are interpreted; other
  // decorations (`\tikz`, `\SubMatrix`, …) are undefined and may emit
  // Error:undefined (the matrix itself still renders). A Nice matrix NESTED inside
  // another Nice matrix's cell is not fully supported: the inner `\begin` clears
  // the shared thread_local, so the outer loses its recorded `\CodeBefore` rects
  // and both share one first-row/first-col flag pair (inner wins). Sibling
  // matrices in one display ARE handled (each paints its own array).

  // first-row/first-col detection + per-matrix reset. Runs at each
  // \begin{<x>NiceMatrix}: clears the rect list and records whether [opts]
  // requested a label line.
  DefPrimitive!("\\lx@nice@setopts{}", sub[(opts)] {
    let opts = opts.to_string();
    NICE_RECTS.with(|c| c.borrow_mut().clear());
    NICE_FIRST_ROW.with(|c| c.set(nice_opts_has(&opts, "first-row")));
    NICE_FIRST_COL.with(|c| c.set(nice_opts_has(&opts, "first-col")));
    let name = nice_opts_get(&opts, "name").or_else(|| {
      if nice_opts_has(&opts, "create-cell-nodes") {
        Some("NiceMatrix".to_string())
      } else {
        None
      }
    });
    NICE_NAME.with(|c| *c.borrow_mut() = name);
    Ok(Vec::new())
  });

  // \CodeBefore color commands. Each records a fill rectangle (main-matrix 1-based
  // coords) into NICE_RECTS during CodeBefore digestion. Color specs reuse
  // color.sty's parse_color (xcolor `!`-algebra), so `blue!15` resolves exactly as
  // elsewhere (DRY). nicematrix.sty: \rectanglecolor 5752, \cellcolor, \rowcolor,
  // \columncolor, \arraycolor.
  DefPrimitive!("\\lx@nice@rectanglecolor[]{}{}{}", sub[(model, color, corner1, corner2)] {
    let hex = nice_color(model, color)?;
    let a = do_expand(corner1)?.to_string();
    let b = do_expand(corner2)?.to_string();
    if let (Some((r1, c1)), Some((r2, c2))) = (nice_parse_cell(&a), nice_parse_cell(&b)) {
      nice_push_rect(&hex, r1, c1, r2, c2);
    }
    Ok(Vec::new())
  });
  DefPrimitive!("\\lx@nice@cellcolor[]{}{}", sub[(model, color, cells)] {
    let hex = nice_color(model, color)?;
    for item in do_expand(cells)?.to_string().split(',') {
      if let Some((r, c)) = nice_parse_cell(item) {
        nice_push_rect(&hex, r, c, r, c);
      }
    }
    Ok(Vec::new())
  });
  DefPrimitive!("\\lx@nice@rowcolor[]{}{}", sub[(model, color, rows)] {
    let hex = nice_color(model, color)?;
    for (lo, hi) in nice_ranges(&do_expand(rows)?.to_string()) {
      nice_push_rect(&hex, lo, 1, hi, i32::MAX);
    }
    Ok(Vec::new())
  });
  DefPrimitive!("\\lx@nice@columncolor[]{}{}", sub[(model, color, cols)] {
    let hex = nice_color(model, color)?;
    for (lo, hi) in nice_ranges(&do_expand(cols)?.to_string()) {
      nice_push_rect(&hex, 1, lo, i32::MAX, hi);
    }
    Ok(Vec::new())
  });
  DefPrimitive!("\\lx@nice@arraycolor[]{}", sub[(model, color)] {
    let hex = nice_color(model, color)?;
    nice_push_rect(&hex, 1, 1, i32::MAX, i32::MAX);
    Ok(Vec::new())
  });
  // Recognized-but-unpainted \CodeBefore color commands: gobble args (no-op) so a
  // paper using them keeps rendering instead of erroring. nicematrix.sty:
  // \chessboardcolors, \rowlistcolors.
  DefMacro!("\\lx@nice@chessboardcolors OptionalBalanced {}{}", "", locked => true);
  // The rest of the `\CodeBefore`-scoped surface (nicematrix.sty:1790-1809,
  // `\cs_set_eq:NN` inside `\__nicematrix_exec_code_before:`): `\EmptyColumn{j}`
  // / `\EmptyRow{i}` (:6020/6029 — mark a column/row as empty for the
  // `corners` key; witness nicematrix.tex:2716 was `undefined`),
  // `\roundedrectanglecolor[model]{color}{i-j}{k-l}`, `\rowcolors[model]
  // {i}{c1}{c2}`, `\SubMatrix(…)` / `\ShowCellNames` / `\TikzEveryCell{…}`
  // (TikZ overlays). All print styling: gobble arguments, emit nothing. Their names are the document's outside a
  // `\CodeBefore` (`\rowcolors` is xcolor's).
  DefMacro!("\\lx@nice@submatrix {}{}{}{} OptionalBalanced", "", locked => true);
  DefMacro!("\\lx@nice@emptycolumn{}", "", locked => true);
  DefMacro!("\\lx@nice@emptyrow{}", "", locked => true);
  DefMacro!("\\lx@nice@roundedrectanglecolor OptionalBalanced {}{}{}", "", locked => true);
  // nicematrix.sty:5772 `\rowcolors {O{}mmm}` chains into :5704
  // `\__nicematrix_rowlistcolors {O{}mm O{}}`, whose TRAILING optional absorbs a
  // following `[cols=2-3,restart]` (manual :2412, :2446) — without it the keys
  // leaked as a text node before the tabular. Guard:
  // `perfect_kernel_batch56::nicematrix_rowcolors_trailing_optional_is_absorbed`.
  DefMacro!("\\lx@nice@rowcolors OptionalBalanced {}{}{} OptionalBalanced", "", locked => true);
  DefMacro!("\\lx@nice@showcellnames", "", locked => true);
  DefMacro!("\\lx@nice@tikzeverycell OptionalBalanced {}", "", locked => true);
  // In the body, `\rowcolors` and `\rowlistcolors` take no row argument (nicematrix.sty:1653-1656, :5966-5968
  // `{ O{} m m }`, `{ O{} m O{} }`); the \CodeBefore forms above read the next cell's `$` (2602.03088).
  DefMacro!("\\lx@nicematrix@body@rowcolors OptionalBalanced {}{}", "", locked => true);
  DefMacro!("\\lx@nicematrix@body@rowlistcolors OptionalBalanced {} OptionalBalanced", "", locked => true);
  DefPrimitive!("\\lx@nicematrix@enterbody", {
    enter_body(false)?;
  });
  DefPrimitive!("\\lx@nicematrix@entertabular", {
    enter_body(true)?;
  });
  for hpos in ["l", "c", "r"] {
    def_macro_noop(&s!("\\lx@nicematrix@column@{hpos}"))?;
  }
  DefMacro!("\\lx@nice@rowlistcolors OptionalBalanced {}{} OptionalBalanced", "", locked => true);

  RawTeX!(concat!(
    r"\def\lx@nice@fakenode#1{",
    r"\expandafter\gdef\csname pgf@sh@ns@#1\endcsname{coordinate}",
    r"\expandafter\gdef\csname pgf@sh@np@#1\endcsname{\def\centerpoint{\pgfpointorigin}}",
    r"\expandafter\gdef\csname pgf@sh@nt@#1\endcsname{{1}{0}{0}{1}{0pt}{0pt}}",
    r"\expandafter\global\expandafter\let\csname pgf@sh@ma@#1\endcsname\empty",
    r"\expandafter\gdef\csname pgf@sh@pi@#1\endcsname{1}}",
  ));

  DefPrimitive!("\\lx@nicematrix@materializenodes", {
    let name_opt = NICE_NAME.with(|c| c.borrow_mut().take());
    if let Some(name) = name_opt {
      let n_rows = lookup_int("LAST_ALIGNMENT_ROWS");
      let n_cols = lookup_int("LAST_ALIGNMENT_COLS");
      let mut names = Vec::new();
      names.push(name.clone());
      for i in 1..=n_rows {
        for j in 1..=n_cols {
          names.push(format!("{name}-{i}-{j}"));
          names.push(format!("{i}-{j}"));
        }
        names.push(format!("{name}-{i}-last"));
        names.push(format!("{name}-row-{i}"));
        names.push(format!("{i}-last"));
      }
      for j in 1..=n_cols {
        names.push(format!("{name}-last-{j}"));
        names.push(format!("{name}-col-{j}"));
        names.push(format!("last-{j}"));
      }
      names.push(format!("{name}-last-last"));
      names.push("last-last".to_string());
      let mut cmd = String::new();
      for n in names {
        cmd.push_str("\\lx@nice@fakenode{");
        cmd.push_str(&n);
        cmd.push('}');
      }
      let t = mouth::tokenize_internal(TeXString::assembled(cmd));
      digest(t)?;
    }
    Ok(Vec::new())
  });

  // Paint the recorded \CodeBefore rectangles onto the just-built XMArray, and mark
  // first-row/first-col label cells thead. A no-output DefConstructor (like
  // colortbl's \lxsetcellcolor) run right after \lx@end@ams@matrix: the ams matrix
  // constructor has already emitted the whole XMDual>XMWrap>XMArg>XMArray tree
  // synchronously, so the array is in the document and navigable here. The
  // digest-time `properties` closure drains THIS matrix's rects+flags (before the
  // next matrix's \lx@nice@setopts clears the thread_local) and stashes them on the
  // whatsit; the constructor reads them back — the only reliable bridge across the
  // digest→construct phase gap. Cells carry `backgroundcolor`/`thead` on XMCell
  // (schema LaTeXML-math.rnc:330,352). The array is this math's direct
  // XMDual>XMWrap>XMArg>XMArray child (needXMDual always set via datameaning=matrix).
  DefConstructor!("\\lx@nicematrix@applycolors",
    sub[document, _args, props] {
      let data = match props.get("nice_data") {
        Some(Stored::String(s)) => to_string(*s),
        _ => String::new(),
      };
      let (first_row, first_col, rects) = nice_decode(&data);
      // `current` is the shared math parent (ltx:XMath), not the matrix just
      // closed — a display can hold several matrix XMDuals (`\[ A \quad B \]`,
      // or a plain `pmatrix` beside a Nice matrix). The matrix we just built is
      // the LAST matrix-XMDual child at construct time (later matrices aren't
      // constructed yet), so pick `[last()]` — NOT the first, which would paint
      // an earlier (possibly unrelated) matrix. PR-review witness.
      let current = document.get_node().clone();
      let array = document
        .findnode(
          "ltx:XMDual[ltx:XMWrap/ltx:XMArg/ltx:XMArray][last()]/ltx:XMWrap/ltx:XMArg/ltx:XMArray",
          Some(&current),
        )
        .or_else(|| document.findnode("(descendant::ltx:XMArray)[last()]", Some(&current)));
      if let Some(array) = array {
        let rows = document.findnodes("ltx:XMRow", Some(&array));
        let n_rows = rows.len() as i32;
        let n_cols = rows
          .first()
          .map(|r| document.findnodes("ltx:XMCell", Some(r)).len() as i32)
          .unwrap_or(0);
        let row_off = i32::from(first_row);
        let col_off = i32::from(first_col);
        // Main-matrix extent (label line excluded).
        let main_rows = n_rows - row_off;
        let main_cols = n_cols - col_off;
        for rect in &rects {
          let r_hi = rect.r2.min(main_rows);
          let c_hi = rect.c2.min(main_cols);
          for i in rect.r1.max(1)..=r_hi {
            let ri = (i - 1 + row_off) as usize;
            let Some(row) = rows.get(ri) else { continue };
            let cells = document.findnodes("ltx:XMCell", Some(row));
            for j in rect.c1.max(1)..=c_hi {
              let ci = (j - 1 + col_off) as usize;
              if let Some(cell) = cells.get(ci) {
                let mut cell = cell.clone();
                document.set_attribute(&mut cell, "backgroundcolor", &rect.bg)?;
              }
            }
          }
        }
        // first-row → column headers; first-col → row headers; corner → both.
        if first_row || first_col {
          for (ri, row) in rows.iter().enumerate() {
            let cells = document.findnodes("ltx:XMCell", Some(row));
            for (ci, cell) in cells.iter().enumerate() {
              let col_head = first_row && ri == 0;
              let row_head = first_col && ci == 0;
              if col_head || row_head {
                let mut thead = String::new();
                if col_head {
                  thead.push_str("column");
                }
                if col_head && row_head {
                  thead.push(' ');
                }
                if row_head {
                  thead.push_str("row");
                }
                let mut cell = cell.clone();
                document.set_attribute(&mut cell, "thead", &thead)?;
              }
            }
          }
        }
      }
    },
    // Digest-time: snapshot THIS matrix's rects+flags off the thread_local before
    // the next \begin's \lx@nice@setopts clears it.
    properties => {
      let fr = NICE_FIRST_ROW.with(|c| c.get());
      let fc = NICE_FIRST_COL.with(|c| c.get());
      let rects = NICE_RECTS.with(|c| std::mem::take(&mut *c.borrow_mut()));
      let mut props = stored_map!();
      props.insert("nice_data", Stored::String(pin(nice_encode(fr, fc, &rects))));
      Ok(props)
    },
    alias => "");

  // `\lx@nice@matrix@begin{keys}` consumes an optional `\CodeBefore … \Body`
  // pre-layer before starting the matrix. In the grab, the color commands are
  // rebound to the recording primitives inside a group (so colortbl's
  // \cellcolor/\rowcolor/\columncolor in text tabulars are untouched), the
  // CodeBefore block (#2) is executed to record its rectangles, then the matrix
  // starts. The test (`nice_code_before_follows`) compares the token itself, as
  // the grab's `\Body` does: a comparison of meanings matched any
  // `\relax`-meaning token at a matrix start and the grab ran to EoF (the
  // nicematrix manual's Fatal). So the document may own both names. Guard:
  // `perfect_kernel_batch54::nicematrix_relax_at_matrix_start_is_not_codebefore`.
  DefMacro!("\\lx@nice@codebefore@options OptionalBalanced", "");
  DefMacro!("\\lx@nicematrix@body@Body", "");
  DefMacro!("\\lx@nice@matrix@begin{}", sub[(keys)] {
    let grab = if nice_code_before_follows()? { "\\lx@nice@grabcode" } else { "\\lx@ams@matrix" };
    Tokens!(T_CS!(grab), T_BEGIN!(), keys, T_END!())
  });
  RawTeX!(concat!(
    r"\def\lx@nice@codebefore@commands{",
    r"\let\CodeBefore\lx@nice@codebefore@options",
    r"\let\rectanglecolor\lx@nice@rectanglecolor",
    r"\let\cellcolor\lx@nice@cellcolor",
    r"\let\rowcolor\lx@nice@rowcolor",
    r"\let\columncolor\lx@nice@columncolor",
    r"\let\arraycolor\lx@nice@arraycolor",
    r"\let\chessboardcolors\lx@nice@chessboardcolors",
    r"\let\rowlistcolors\lx@nice@rowlistcolors",
    r"\let\EmptyColumn\lx@nice@emptycolumn",
    r"\let\EmptyRow\lx@nice@emptyrow",
    r"\let\roundedrectanglecolor\lx@nice@roundedrectanglecolor",
    r"\let\rowcolors\lx@nice@rowcolors",
    r"\let\ShowCellNames\lx@nice@showcellnames",
    r"\let\TikzEveryCell\lx@nice@tikzeverycell",
    r"\let\SubMatrix\lx@nice@submatrix}"
  ));
  RawTeX!(concat!(
    r"\long\def\lx@nice@grabcode#1#2\Body{",
    r"\begingroup\lx@nice@codebefore@commands",
    r"\lx@nice@codebefore{#2}",
    r"\endgroup",
    r"\lx@ams@matrix{#1}}"
  ));
  // The `\CodeBefore` block is EXECUTED to record its color commands, but a
  // drawing `\begin{tikzpicture}…\end{tikzpicture}`/`{scope}`/`\tikz … ;` inside
  // it (the `create-cell-nodes` overlays, nicematrix-french:6154…) references cell
  // nodes LaTeXML never materializes ("No shape named 'i-j'" ×280) and is
  // pure overlay — drop those environments and inline \tikz commands, keep the rest. Guard:
  // `perfect_kernel_batch54::nicematrix_codebefore_drops_drawing_environments`.
  DefPrimitive!("\\lx@nice@codebefore{}", sub[(block)] {
    let toks = block.unlist();
    let mut kept: Vec<Token> = Vec::with_capacity(toks.len());
    let begin_cs = T_CS!("\\begin");
    let end_cs = T_CS!("\\end");
    let tikz_cs = T_CS!("\\tikz");
    let mut i = 0;
    let mut skip_depth = 0usize;
    let env_name = |toks: &[Token], i: usize| -> String {
      // `\begin{name}` → the tokens between the braces after position i
      let mut j = i + 1;
      if j < toks.len() && toks[j].get_catcode() == Catcode::BEGIN {
        j += 1;
        let mut name = String::new();
        while j < toks.len() && toks[j].get_catcode() != Catcode::END {
          name.push_str(&toks[j].to_string());
          j += 1;
        }
        name
      } else {
        String::new()
      }
    };
    while i < toks.len() {
      let t = &toks[i];
      if *t == begin_cs {
        let name = env_name(&toks, i);
        if skip_depth > 0 || name == "tikzpicture" || name == "scope" {
          skip_depth += 1;
        }
      } else if *t == end_cs && skip_depth > 0 {
        skip_depth -= 1;
        // consume the `{name}` of this \end
        let mut j = i + 1;
        if j < toks.len() && toks[j].get_catcode() == Catcode::BEGIN {
          while j < toks.len() && toks[j].get_catcode() != Catcode::END {
            j += 1;
          }
        }
        i = j + 1;
        continue;
      }
      if skip_depth == 0 && *t == tikz_cs {
        let mut j = i + 1;
        while j < toks.len() && toks[j].get_catcode() == Catcode::SPACE {
          j += 1;
        }
        if j < toks.len() && toks[j].with_str(|s| s == "[") {
          let mut bdepth = 1usize;
          j += 1;
          while j < toks.len() && bdepth > 0 {
            if toks[j].with_str(|s| s == "[") {
              bdepth += 1;
            } else if toks[j].with_str(|s| s == "]") {
              bdepth -= 1;
            }
            j += 1;
          }
        }
        while j < toks.len() && toks[j].get_catcode() == Catcode::SPACE {
          j += 1;
        }
        if j < toks.len() && toks[j].get_catcode() == Catcode::BEGIN {
          let mut bdepth = 1usize;
          j += 1;
          while j < toks.len() && bdepth > 0 {
            if toks[j].get_catcode() == Catcode::BEGIN {
              bdepth += 1;
            } else if toks[j].get_catcode() == Catcode::END {
              bdepth -= 1;
            }
            j += 1;
          }
          i = j;
          continue;
        } else {
          let mut bdepth = 0usize;
          while j < toks.len() {
            if toks[j].get_catcode() == Catcode::BEGIN {
              bdepth += 1;
            } else if toks[j].get_catcode() == Catcode::END && bdepth > 0 {
              bdepth -= 1;
            } else if bdepth == 0 && toks[j].with_str(|s| s == ";") {
              j += 1;
              break;
            }
            j += 1;
          }
          i = j;
          continue;
        }
      }
      if skip_depth == 0 {
        kept.push(*t);
      }
      i += 1;
    }
    digest(Tokens::new(kept))
  });

  // The MATRIX family: `\<x>NiceMatrix[opts]` → set opts, then reduce to the
  // amsmath matrix flavour for delimiter <x>; `\end<x>NiceMatrix` closes the array
  // and paints the recorded colors. Mirrors amsmath_sty.rs:393-427.
  DefMacro!("\\NiceMatrix OptionalBalancedNoSkip",
    "\\lx@nicematrix@enterbody\\lx@nice@setopts{#1}\\lx@nice@matrix@begin{name=NiceMatrix,datameaning=matrix}",
    locked => true);
  DefMacro!("\\endNiceMatrix", "\\lx@end@ams@matrix\\lx@nicematrix@materializenodes\\lx@nicematrix@applycolors", locked => true);
  DefMacro!("\\pNiceMatrix OptionalBalancedNoSkip",
    "\\lx@nicematrix@enterbody\\lx@nice@setopts{#1}\\lx@nice@matrix@begin{name=pNiceMatrix,datameaning=matrix,left=\\lx@left(,right=\\lx@right)}",
    locked => true);
  DefMacro!("\\endpNiceMatrix", "\\lx@end@ams@matrix\\lx@nicematrix@materializenodes\\lx@nicematrix@applycolors", locked => true);
  DefMacro!("\\bNiceMatrix OptionalBalancedNoSkip",
    "\\lx@nicematrix@enterbody\\lx@nice@setopts{#1}\\lx@nice@matrix@begin{name=bNiceMatrix,datameaning=matrix,left=\\lx@left[,right=\\lx@right]}",
    locked => true);
  DefMacro!("\\endbNiceMatrix", "\\lx@end@ams@matrix\\lx@nicematrix@materializenodes\\lx@nicematrix@applycolors", locked => true);
  DefMacro!("\\BNiceMatrix OptionalBalancedNoSkip",
    "\\lx@nicematrix@enterbody\\lx@nice@setopts{#1}\\lx@nice@matrix@begin{name=BNiceMatrix,datameaning=matrix,left=\\lx@left\\{,right=\\lx@right\\}}",
    locked => true);
  DefMacro!("\\endBNiceMatrix", "\\lx@end@ams@matrix\\lx@nicematrix@materializenodes\\lx@nicematrix@applycolors", locked => true);
  DefMacro!("\\vNiceMatrix OptionalBalancedNoSkip",
    "\\lx@nicematrix@enterbody\\lx@nice@setopts{#1}\\lx@nice@matrix@begin{name=vNiceMatrix,delimitermeaning=determinant,datameaning=matrix,left=\\lx@left|,right=\\lx@right|}",
    locked => true);
  DefMacro!("\\endvNiceMatrix", "\\lx@end@ams@matrix\\lx@nicematrix@materializenodes\\lx@nicematrix@applycolors", locked => true);
  DefMacro!("\\VNiceMatrix OptionalBalancedNoSkip",
    "\\lx@nicematrix@enterbody\\lx@nice@setopts{#1}\\lx@nice@matrix@begin{name=VNiceMatrix,delimitermeaning=norm,datameaning=matrix,left=\\lx@left\\Vert,right=\\lx@right\\Vert}",
    locked => true);
  DefMacro!("\\endVNiceMatrix", "\\lx@end@ams@matrix\\lx@nicematrix@materializenodes\\lx@nicematrix@applycolors", locked => true);

  // The ARRAY family — REAL reductions (policy 2026-08-31: content must
  // survive; the former placeholders DISCARDED every body). First principles
  // from nicematrix.sty: `\begin{<x>NiceArray}{colspec}[opts]` is an
  // array-with-delimiters — nicematrix builds every one of them on
  // `{NiceArrayWithDelims}{l}{r}{colspec}` (nicematrix.sty v6:
  // `\NewDocumentEnvironment{pNiceArray}… {NiceArrayWithDelims}{(}{)}`),
  // which is itself a math `{array}` wrapped in `\left l … \right r`.
  // Reduce exactly that way, through the SAME `\CodeBefore … \Body`
  // pre-layer grabber and post-paint hook as the matrix family, so cell
  // colors work identically.
  DefMacro!("\\lx@nice@array@begin{}", sub[(starter)] {
    if nice_code_before_follows()? {
      Tokens!(T_CS!("\\lx@nice@grabcode@arr"), T_BEGIN!(), starter, T_END!())
    } else {
      starter
    }
  });
  RawTeX!(concat!(
    r"\long\def\lx@nice@grabcode@arr#1#2\Body{",
    r"\begingroup\lx@nice@codebefore@commands",
    r"\lx@nice@codebefore{#2}",
    r"\endgroup",
    r"#1}"
  ));
  // nicematrix.sty:1953 `NiceArrayWithDelims { m m O{} m !O{} t\CodeBefore }`
  // and :3665-3672 `NiceArray` → `[opts1]{cols}[opts2]`: the preamble is
  // flanked by TWO option lists (`\begin{NiceArray}[t]{lcccccc}[no-cell-nodes]`,
  // nicematrix.tex:409). A signature without the leading one bound `[t]` as
  // the preamble ("Unrecognized tabular template [", 57 extra `&` + the
  // `Until:\Body` EOF fatal that aborted the rest of the manual).
  DefMacro!("\\NiceArray[]{} OptionalBalancedNoSkip", "\\NiceArrayWithDelims.{.}[#1]{#2}[#3]", locked => true);
  DefMacro!("\\endNiceArray", "\\endNiceArrayWithDelims", locked => true);
  // Closure form: `[first-col]`/`[last-col]` add LABEL cells to every source
  // row, so the colspec must grow a `c` on that side or each row overflows
  // the template ("Extra alignment tab"). first-row needs no preamble change
  // (row count is unconstrained). nicematrix.sty does the analogue in its
  // preamble parser.
  DefMacro!("\\NiceArrayWithDelims{}{}[]{} OptionalBalancedNoSkip", sub[(l, r, opts1, pream, opts2)] {
    let opts_toks = nice_merge_opts(opts1.map(|o| Tokens!(o.revert())), opts2.map(|o| Tokens!(o.revert())));
    let opts_str = opts_toks.to_string();
    let mut out: Vec<Token> = vec![T_CS!("\\lx@nicematrix@enterbody")];
    out.push(T_CS!("\\def"));
    out.push(T_CS!("\\lx@nice@awd@right"));
    out.push(T_BEGIN!());
    out.extend(r.revert());
    out.push(T_END!());
    out.push(T_CS!("\\lx@nice@setopts"));
    out.push(T_BEGIN!());
    out.extend(opts_toks.unlist());
    out.push(T_END!());
    out.push(T_CS!("\\lx@nice@array@begin"));
    out.push(T_BEGIN!());
    out.push(T_CS!("\\left"));
    out.extend(l.revert());
    out.push(T_CS!("\\array"));
    out.push(T_BEGIN!());
    if nice_opts_has(&opts_str, "first-col") {
      out.push(T_LETTER!("c"));
    }
    out.extend(nice_strip_rule_opts(pream.revert()));
    if nice_opts_has(&opts_str, "last-col") {
      out.push(T_LETTER!("c"));
    }
    out.push(T_END!());
    out.push(T_END!());
    Tokens::new(out)
  }, locked => true);
  DefMacro!("\\endNiceArrayWithDelims",
    "\\endarray\\expandafter\\right\\lx@nice@awd@right\\lx@nicematrix@materializenodes\\lx@nicematrix@applycolors", locked => true);
  DefMacro!("\\pNiceArray[]{} OptionalBalancedNoSkip", "\\NiceArrayWithDelims({)}[#1]{#2}[#3]", locked => true);
  DefMacro!("\\endpNiceArray", "\\endNiceArrayWithDelims", locked => true);
  DefMacro!("\\bNiceArray[]{} OptionalBalancedNoSkip", "\\NiceArrayWithDelims[{]}[#1]{#2}[#3]", locked => true);
  DefMacro!("\\endbNiceArray", "\\endNiceArrayWithDelims", locked => true);
  DefMacro!("\\BNiceArray[]{} OptionalBalancedNoSkip", "\\NiceArrayWithDelims\\{{\\}}[#1]{#2}[#3]", locked => true);
  DefMacro!("\\endBNiceArray", "\\endNiceArrayWithDelims", locked => true);
  DefMacro!("\\vNiceArray[]{} OptionalBalancedNoSkip", "\\NiceArrayWithDelims|{|}[#1]{#2}[#3]", locked => true);
  DefMacro!("\\endvNiceArray", "\\endNiceArrayWithDelims", locked => true);
  DefMacro!("\\VNiceArray[]{} OptionalBalancedNoSkip", "\\NiceArrayWithDelims\\|{\\|}[#1]{#2}[#3]", locked => true);
  DefMacro!("\\endVNiceArray", "\\endNiceArrayWithDelims", locked => true);

  // AutoNiceMatrix family: automated matrix population with delimiter variants.
  DefMacro!("\\AutoNiceMatrixWithDelims{}{} OptionalBalanced {} OptionalBalanced {} OptionalBalanced", sub[(l, r, opt1, dims, opt2, pat, opt3)] {
    let opts12 = nice_merge_opts(opt1.map(|o| Tokens!(o.revert())), opt2.map(|o| Tokens!(o.revert())));
    let opts_toks = nice_merge_opts(Some(opts12), opt3.map(|o| Tokens!(o.revert())));
    let dims_str = dims.to_string();
    let (n_rows, n_cols) = match dims_str.split_once('-') {
      Some((r_str, c_str)) => {
        let r = r_str.trim().parse::<usize>().unwrap_or(1).clamp(1, 100);
        let c = c_str.trim().parse::<usize>().unwrap_or(1).clamp(1, 100);
        (r, c)
      },
      None => (1, 1),
    };
    let mut out: Vec<Token> = Vec::new();
    out.push(T_CS!("\\begin"));
    out.push(T_BEGIN!());
    out.extend(Tokenize!(TeXString::from("NiceArrayWithDelims")).unlist());
    out.push(T_END!());

    out.push(T_BEGIN!());
    out.extend(l.revert());
    out.push(T_END!());

    out.push(T_BEGIN!());
    out.extend(r.revert());
    out.push(T_END!());

    out.push(T_BEGIN!());
    out.extend(Tokenize!(TeXString::assembled(format!("*{{{n_cols}}}{{c}}"))).unlist());
    out.push(T_END!());

    if !opts_toks.is_empty() {
      out.push(T_OTHER!("["));
      out.extend(opts_toks.unlist());
      out.push(T_OTHER!("]"));
    }

    let pat_tokens = pat.revert();
    for i in 1..=n_rows {
      for j in 1..=n_cols {
        out.extend(Tokenize!(TeXString::assembled(format!("\\setcounter{{iRow}}{{{i}}}\\setcounter{{jCol}}{{{j}}}"))).unlist());
        out.extend(pat_tokens.clone());
        if j < n_cols {
          out.push(T_ALIGN!());
        }
      }
      out.push(T_CS!("\\\\"));
    }

    out.push(T_CS!("\\end"));
    out.push(T_BEGIN!());
    out.extend(Tokenize!(TeXString::from("NiceArrayWithDelims")).unlist());
    out.push(T_END!());

    Tokens::new(out)
  }, locked => true);

  DefMacro!("\\AutoNiceMatrix OptionalBalanced {} OptionalBalanced {} OptionalBalanced",
    "\\AutoNiceMatrixWithDelims{.}{.}[#1]{#2}[#3]{#4}[#5]", locked => true);
  DefMacro!("\\pAutoNiceMatrix OptionalBalanced {} OptionalBalanced {} OptionalBalanced",
    "\\AutoNiceMatrixWithDelims{(}{)}[#1]{#2}[#3]{#4}[#5]", locked => true);
  DefMacro!("\\bAutoNiceMatrix OptionalBalanced {} OptionalBalanced {} OptionalBalanced",
    "\\AutoNiceMatrixWithDelims{[}{]}[#1]{#2}[#3]{#4}[#5]", locked => true);
  DefMacro!("\\vAutoNiceMatrix OptionalBalanced {} OptionalBalanced {} OptionalBalanced",
    "\\AutoNiceMatrixWithDelims{|}{|}[#1]{#2}[#3]{#4}[#5]", locked => true);
  DefMacro!("\\VAutoNiceMatrix OptionalBalanced {} OptionalBalanced {} OptionalBalanced",
    "\\AutoNiceMatrixWithDelims{\\|}{\\|}[#1]{#2}[#3]{#4}[#5]", locked => true);
  DefMacro!("\\BAutoNiceMatrix OptionalBalanced {} OptionalBalanced {} OptionalBalanced",
    "\\AutoNiceMatrixWithDelims{\\{}{\\}}[#1]{#2}[#3]{#4}[#5]", locked => true);

  // In-tabular decoration commands the manuals use pervasively.
  // \Block[opts]{i-j}{content}: nicematrix paints `content` OVER an i×j cell
  // rectangle whose other source cells are empty: the content stays in the anchor
  // cell, which spans them (`\lx@nicematrix@block@span` below). The starred form
  // and math-mode `$`-wrapped bodies pass through unchanged.
  // Under `ampersand-in-blocks` (nicematrix.sty:7310-7311, `\__nicematrix_Block_vii`
  // :7592) a body holding `&`/`\\` is typeset as a SUB-GRID — a `tabular`
  // in text, `$\begin{array}$` in math (:7398/:7406), split on `&` (:7906).
  // Emitting the body bare re-exposed the inner `&` to the outer `\halign`
  // ("Extra alignment tab '&'", nicematrix.tex:1152, nicematrix-french:1204).
  // The sub-grid is built from the body's widest row; without a depth-0 `&`
  // the body passes through as before. Guard:
  // `perfect_kernel_batch54::nicematrix_block_ampersand_body_is_a_subgrid`.
  // The `<…>` tokens go before the content in its box (nicematrix.sty:7258 `{ m m D < > { } +m }`, `#4` set before
  // `#5`: `\Block{2-1}<\bfseries>{Tall}`); unread, they printed as text ("¡Tall¿"; OXIDIZED_DESIGN_DIVERGENCES #787;
  // witnesses 2509.04931 `<\LARGE>`, 2411.17050 `<\Large>`, whose formulas parsed only once they were read). Guard
  // `perfect_kernel_batch78a::nicematrix_block_angle_tokens_apply_to_the_content`.
  // nicematrix.sty:77-94 `\__nicematrix_collect_options:n`: any number of `[keys]` right after the command, the first
  // nesting brackets (`r[]`, `\Block[fill=[RGB]{243,240,255}]`, 2405.21060), the next ones to their first `]`.
  DefParameterType!(NiceMatrixCollectOptions, sub[_inner, _extra] {
    let (open, close) = (T_OTHER!("["), T_OTHER!("]"));
    let mut keys: Option<Vec<Token>> = None;
    while peek_token()?.is_some_and(|t| t == open) {
      read_token()?;
      let group = match keys {
        None => read_delimited_balanced(&open, &close)?,
        Some(_) => read_until(&Tokens!(close))?.unwrap_or_default(),
      };
      let keys = keys.get_or_insert_with(Vec::new);
      if !keys.is_empty() {
        keys.push(T_OTHER!(","));
      }
      keys.extend(group.unlist());
    }
    Ok(keys.map_or(ArgWrap::None, |k| ArgWrap::Tokens(Tokens::new(k))))
  },
  optional => true,
  reversion => sub[arg, _inner, _extra] {
    let mut tks = vec![T_OTHER!("[")];
    tks.extend(arg.into_iter().map(Token::revert));
    tks.push(T_OTHER!("]"));
    Ok(Tokens::new(tks))
  });
  // Protected as `\__nicematrix_Block:` is (:7257): it reads its column in the cell, not at the cell's head.
  DefMacro!("\\lx@nicematrix@body@Block OptionalMatch:* NiceMatrixCollectOptions {} OptionalAngled {}", sub[args] {
    let mut args = args.into_iter().skip(1);
    let keys: Option<Tokens> = args.next().unwrap().into();
    let dims: Tokens = args.next().unwrap().into();
    let prefix: Option<Tokens> = args.next().unwrap().into();
    let body: Tokens = args.next().unwrap().into();
    let toks = body.unlist();
    let mut depth = 0i32;
    let mut environments = 0i32;
    let mut cols = 1usize;
    let mut max_cols = 1usize;
    let mut lines = 1usize;
    let (newline, begin, end) = (T_CS!("\\\\"), T_CS!("\\begin"), T_CS!("\\end"));
    for t in &toks {
      match t.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => depth -= 1,
        _ if *t == begin => environments += 1,
        _ if *t == end => environments -= 1,
        // (a table in the body keeps its own tabs)
        Catcode::ALIGN if depth == 0 && environments == 0 => cols += 1,
        _ if depth == 0 && *t == newline => {
          max_cols = max_cols.max(cols);
          cols = 1;
          lines += 1;
        },
        _ => {},
      }
    }
    max_cols = max_cols.max(cols);
    let paragraph = if max_cols > 1 || toks.is_empty() {
      None
    } else {
      let keys = keys.map(|keys| keys.to_string()).unwrap_or_default();
      block_paragraph(&keys, &dims.to_string())
    };
    // An array's block is math (:7393-7408), in a paragraph column too.
    let in_math = lookup_bool_sym(pin!("IN_MATH"));
    let math_shift = paragraph.is_none() && !in_math && !lookup_bool(TABULAR);
    // A `\\` breaks a line of the block's own box (:7551), never the outer row (2206.12224).
    let content = if let Some((before, after)) = paragraph {
      [before, toks, after].concat()
    } else if max_cols == 1 && lines == 1 {
      toks
    } else {
      let environment = if in_math || math_shift { "array" } else { "tabular" };
      let env_begin = s!("\\begin{{{environment}}}{{*{{{max_cols}}}{{c}}}}");
      let env_end = s!("\\end{{{environment}}}");
      let mut out: Vec<Token> = Tokenize!(TeXString::assembled(env_begin)).unlist();
      out.extend(toks);
      out.extend(Tokenize!(TeXString::assembled(env_end)).unlist());
      out
    };
    let content = if math_shift && !content.is_empty() {
      [vec![T_MATH!()], content, vec![T_MATH!()]].concat()
    } else {
      content
    };
    let mut out = vec![T_CS!("\\lx@nicematrix@block@span"), T_BEGIN!()];
    out.extend(dims.unlist());
    out.push(T_END!());
    match prefix.filter(|p| !p.is_empty()) {
      Some(prefix) => {
        out.push(T_BEGIN!());
        out.extend(prefix.unlist());
        out.extend(content);
        out.push(T_END!());
      },
      None => out.extend(content),
    }
    Ok(Tokens::new(out))
  }, protected => true);
  // The block's `i-j` rectangle (nicematrix.sty:7276-7300; `*` runs to the last row or column, left unspanned): its
  // cell spans the `j` columns as text overprinting the empty cells after it (OXIDIZED_DESIGN_DIVERGENCES #556), and
  // the `i` rows as `\multirow`'s; a covered cell that holds text keeps its own column or row. Witness 2206.12224.
  DefPrimitive!("\\lx@nicematrix@block@span{}", sub[(dims)] {
    let dims = dims.to_string();
    // no `-`: nicematrix's "Bad argument for Block" error, and a 1-1 block (:7262-7272)
    let (rows, columns) = dims.split_once('-').unwrap_or(("1", "1"));
    let span = |n: &str| n.trim().parse::<usize>().ok().filter(|&n| n > 1);
    if let Some(alignment) = lookup_alignment()
      && let Some(data) = alignment.alignment_cell()
      && let Some(cell) = data.borrow_mut().current_column()
    {
      if let Some(rows) = span(rows) {
        cell.rowspan = Some(rows);
      }
      if let Some(columns) = span(columns) {
        cell.overprint = true;
        cell.overprint_columns = Some(columns);
      }
    }
    Ok(())
  });
  // \Hline[opts]: nicematrix's own \hline that survives its internal
  // machinery; opts (color=, thickness=) are rule styling. Reduce to \hline.
  DefMacro!(
    "\\lx@nicematrix@body@Hline NiceMatrixCollectOptions",
    "\\hline"
  );
  // \rotate: rotates the CELL CONTENT 90° in print — pure presentation, the
  // content itself follows. Justified noop.
  def_macro_noop("\\lx@nicematrix@body@rotate Optional")?;

  // Continuous-dots commands (nicematrix's \\Cdots family draws dotted lines
  // ACROSS cells). Semantically these are the amsmath ellipses in the anchor
  // cell; the cross-cell line extension is drawing-layer presentation.
  // Optional [line-style] args are styling.
  DefMacro!(
    "\\lx@nicematrix@body@Cdots NiceMatrixCollectOptions",
    "\\cdots"
  );
  DefMacro!(
    "\\lx@nicematrix@body@Ldots NiceMatrixCollectOptions",
    "\\ldots"
  );
  DefMacro!(
    "\\lx@nicematrix@body@Vdots NiceMatrixCollectOptions",
    "\\vdots"
  );
  DefMacro!(
    "\\lx@nicematrix@body@Ddots NiceMatrixCollectOptions",
    "\\ddots"
  );
  // `\Iddots` is the inverse diagonal, nicematrix's own (nicematrix.sty:1632), not whatever `\iddots` is.
  DefMacro!(
    "\\lx@nicematrix@body@Iddots NiceMatrixCollectOptions",
    "\\lx@nicematrix@Iddots"
  );
  DefMacro!(
    "\\lx@nicematrix@body@Hdotsfor NiceMatrixCollectOptions {}",
    "\\hdotsfor{#2}"
  );
  DefMacro!(
    "\\lx@nicematrix@body@Vdotsfor OptionalBalanced {}",
    "\\vdots"
  );
  DefMacro!(
    "\\lx@nicematrix@body@Hspace OptionalMatch:* {}",
    "\\hspace#1{#2}"
  );
  DefMacro!("\\lx@nicematrix@body@Hbrace OptionalBalanced {}{}", "#3");
  DefMacro!("\\lx@nicematrix@body@Vbrace OptionalBalanced {}{}", "#3");
  // `\tabularnote[label]{text}` (nicematrix.sty:577, `{ o m }`): the label is the note's mark in place of its number
  // (:627), as `\footnote[mark]`'s. The parameter strips the brackets, so the label is passed back inside them: as
  // `\footnote#1` a `[x]` label became the note's text and the text fell into the cell, and a `[$\star$]` one opened
  // math in the note's argument that closed nowhere, losing every section after the table (2602.00629).
  DefMacro!("\\tabularnote OptionalBalanced {}", sub[(label, text)] {
    let mut tokens = vec![T_CS!("\\footnote")];
    if let Some(label) = label {
      tokens.push(T_OTHER!("["));
      tokens.extend(label.revert());
      tokens.push(T_OTHER!("]"));
    }
    tokens.push(T_BEGIN!());
    tokens.extend(text.revert());
    tokens.push(T_END!());
    Ok(Tokens::new(tokens))
  }, locked => true);
  NewCounter!("iRow");
  NewCounter!("jCol");
  NewCounter!("tabularnote");

  // {NiceMatrixBlock}[opts]: a grouping wrapper that equalizes column widths
  // across the matrices INSIDE it — layout-only; the content flows through.
  DefMacro!("\\NiceMatrixBlock OptionalBalancedNoSkip", "", locked => true);
  DefMacro!("\\endNiceMatrixBlock", "", locked => true);
  // \CodeAfter: everything from here to the environment's \end is an
  // overlay-drawing layer (\line, \SubMatrix, \tikz over the built grid) —
  // drawing-only, no document content; grab and drop, keeping the \end so
  // the environment closes normally.
  // (Plain `Until` — unexpanded scan. `XUntil` EXPANDS while scanning, which
  // would EXECUTE the overlay's \begin{tikzpicture}/\SubMatrix mid-grab.)
  // The grab is ENVIRONMENT-BALANCED: a `\begin{tikzpicture}…\end{tikzpicture}`
  // (or `{scope}`) inside `\CodeAfter` has its own `\end`, and a plain
  // `Until:\end` stopped there, re-emitting `\end{tikzpicture}` into a context
  // with no open picture (23 "`\endgroup` Attempt to close non-boxing group"
  // + leaked `\node[fit=(A)]` pgf errors, nicematrix-french). Guard:
  // `perfect_kernel_batch54::nicematrix_codeafter_grab_is_environment_balanced`.
  DefMacro!("\\lx@nicematrix@body@CodeAfter", sub[_args] {
    let begin_cs = T_CS!("\\begin");
    let end_cs = T_CS!("\\end");
    let mut depth = 0usize;
    while let Some(t) = read_token()? {
      if t == begin_cs {
        depth += 1;
      } else if t == end_cs {
        if depth == 0 {
          unread_one(t);
          break;
        }
        depth -= 1;
      }
    }
    Ok(Tokens!())
  });
  // Decoration/rule commands usable in cells and preambles: dotted/double
  // rules are rule styling (reduce to \hline / nothing); \RowStyle sets
  // per-row styling keys.
  DefMacro!("\\lx@nicematrix@body@hdottedline", "\\hline");
  DefMacro!("\\lx@nicematrix@body@cdottedline{}", "\\hline");
  def_macro_noop("\\lx@nicematrix@body@DoubleRule")?;
  def_macro_noop("\\lx@nicematrix@body@RowStyle OptionalBalanced {}")?;
  // nicematrix.sty:6076-6150: booktabs' rules.
  // Without tikz it draws none, with an error (:6067-6074); the rule is kept, with a Warning.
  DefMacro!(
    "\\lx@nicematrix@body@TopRule",
    "\\lx@nicematrix@needs@tikz\\TopRule\\toprule"
  );
  DefMacro!(
    "\\lx@nicematrix@body@MidRule",
    "\\lx@nicematrix@needs@tikz\\MidRule\\midrule"
  );
  DefMacro!(
    "\\lx@nicematrix@body@BottomRule",
    "\\lx@nicematrix@needs@tikz\\BottomRule\\bottomrule"
  );
  DefMacro!("\\lx@nicematrix@needs@tikz DefToken", sub[(rule)] {
    if !package_loaded("tikz") {
      Warn!("expected", "tikz", s!("nicematrix's {rule} needs the package tikz"));
    }
  });
  // :6038 `\OnlyMainNiceMatrix` outside the environments; inside, the text of an exterior row or column shows too.
  DefMacro!("\\OnlyMainNiceMatrix{}", "#1");
  // `\NotEmpty` (nicematrix.sty:1644 `\cs_set_eq:NN \NotEmpty
  // \__nicematrix_NotEmpty:`, :3745) only flags the cell non-empty so
  // `hvlines` draws its rules — no content. Witness cahierprof.sty:619
  // `\replicate{\NbColonnes}{&\NotEmpty}`.
  def_macro_noop("\\lx@nicematrix@body@NotEmpty")?;
  // Public CodeBefore hook (nicematrix.sty:394 `\tl_new:N
  // \g_nicematrix_code_before_tl`) that user packages append tikz drawing
  // to (cahierprof.sty:519/531 `\tl_gput_right:Nx`). The binding drops the
  // CodeBefore drawing layer, so the accumulated content is never painted,
  // but the variable must exist for the append to succeed. Guard:
  // `perfect_kernel_batch54::nicematrix_notempty_and_code_before_hook`.
  RawTeX!(r"\ExplSyntaxOn \tl_new:N \g_nicematrix_code_before_tl \ExplSyntaxOff");
  // \diagbox{lower}{upper} in a body (nicematrix.sty:1643, :8511): the diagonal is a slash. A `\\` breaks a text's line
  // (minipages, :8557, :8567); two empty texts are the rule alone (the manual's `\Block{2-2}{\diagbox{}{}}`).
  DefMacro!("\\lx@nicematrix@body@diagbox{}{}", sub[(lower, upper)] {
    let mut texts = lower.unlist();
    let upper = upper.unlist();
    if texts.is_empty() && upper.is_empty() {
      return Ok(Tokens!());
    }
    texts.push(T_OTHER!("/"));
    texts.extend(upper);
    if lookup_bool(TABULAR) && texts.contains(&T_CS!("\\\\")) {
      let start = [T_BEGIN!(), T_CS!("\\let"), T_CS!("\\\\"), T_CS!("\\@normalcr")];
      texts.splice(0..0, start);
      texts.push(T_END!());
    }
    Ok(Tokens::new(texts))
  });

  // Configuration entry-points — `\NiceMatrixOptions{...}` /
  // `\NewCollectionOfColumnsType{...}` etc. set internal styling keys that are
  // visually irrelevant to our rendering. No-op stubs prevent Error:undefined for
  // papers that call them in their preamble. Witness 2312.01047.
  DefPrimitive!("\\NiceMatrixOptions{}", sub[(options)] { renew_matrix(&options.to_string())?; });
  for options in lookup_vecdeque("opt@nicematrix.sty").into_iter().flatten() {
    renew_matrix(&options.to_string())?;
  }
  def_macro_noop("\\NewCollectionOfColumnsType{}{}")?;
  def_macro_noop("\\RenewCollectionOfColumnsType{}{}")?;
  def_macro_noop("\\nicematrixoptions{}")?;
});

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn opts_flag_matches_key_not_substring() {
    assert!(nice_opts_has("first-row, first-col", "first-row"));
    assert!(nice_opts_has("first-row , first-col", "first-col"));
    assert!(nice_opts_has("first-row = 2", "first-row"));
    // `code-for-first-row` must NOT count as `first-row` (it is a styling key).
    assert!(!nice_opts_has(
      "code-for-first-row = {\\color{red}}",
      "first-row"
    ));
    assert!(!nice_opts_has("code-for-first-col = {}", "first-col"));
    assert!(!nice_opts_has("", "first-row"));
    assert!(!nice_opts_has("columns-width = auto", "first-row"));
  }

  #[test]
  fn encode_decode_round_trips_rects_and_flags() {
    let rects = vec![
      NiceRect {
        bg: "#D9D9FF".into(),
        r1: 1,
        c1: 1,
        r2: 1,
        c2: 1,
      },
      NiceRect {
        bg: "#FF9999".into(),
        r1: 2,
        c1: 1,
        r2: 3,
        c2: i32::MAX,
      },
    ];
    let (fr, fc, back) = nice_decode(&nice_encode(true, false, &rects));
    assert!(fr && !fc);
    assert_eq!(back.len(), 2);
    assert_eq!(
      (back[1].r1, back[1].c2, back[1].bg.as_str()),
      (2, i32::MAX, "#FF9999")
    );
    // Empty round-trips to no rects.
    let (_, _, none) = nice_decode(&nice_encode(false, false, &[]));
    assert!(none.is_empty());
  }
}
