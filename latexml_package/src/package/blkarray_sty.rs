//! blkarray — block-array matrices.
//!
//! The raw `blkarray.sty` builds each matrix cell as inline math inside a raw
//! `\halign`/`\ialign`, and its `block` delimiter machinery, digested inside
//! display math, drives BOTH LaTeXML engines into the `\halign`-in-math runaway
//! (Rust OOMs at the 4.5 GB cap in ~12 s; same-host Perl hangs ~90 s → rc=124;
//! `pdflatex` renders fine). Full analysis + 4-line reproducer:
//! `docs/archive/known_crashes/blkarray_halign_math/`. This binding SHADOWS the raw
//! `.sty` (so it is never raw-loaded, even under `--includestyles`) and routes
//! `blockarray`/`block` through the engine's well-behaved `array` alignment
//! machinery instead. Surpass-Perl: upstream LaTeXML has no `blkarray.sty.ltxml`.
//! Witnesses: arXiv:1811.10792 (ar5iv #594), arXiv:2310.17416 (ar5iv #473).
//!
//! **Block delimiters.** In `blkarray`, a `block`'s column-spec delimiters (`(`/`[` in e.g. `block{c(cccccc)}`) wrap a
//! SUB-REGION of the shared matrix (blkarray.sty:1556-1566), which LaTeXML's `array` `left=`/`right=` cannot express.
//! Each block's rows flow into the single `blockarray` alignment, formatted by the block's own columns (`>{}`/`<{}`,
//! OXIDIZED_DESIGN_DIVERGENCES #771), and `\lx@blkarray@fences` then draws the delimiters as `\bordermatrix` draws its
//! parentheses: a fence column whose cell spans the block's rows (1811.10792, 2310.17416, 1405.7962 labels).
//!
//! blkarray.sty:868-922 `\BA@beginblock` is a `\noalign` that parses the block's preamble; its rows use the block's
//! columns (`\BA@col@use`, :838-839, keyed by the block) until `\BA@endblock` restores the blockarray's. A gobbled
//! block preamble lost `\begin{block}{*{2}{>{$\footnotesize}c<{$}}}`'s `$` wrappers, and the cells' own `$x_{1}$` were
//! text in the display (1706.05431, 2207.06508, 2210.16910). So `\begin{block}{spec}` is a hidden `\noalign` (no row of
//! its own) that parses the spec with blkarray's `>{}`/`<{}` column types, local to it, and puts the block's columns in
//! place of the alignment template's for the rows that follow; `\end{block}` puts the saved template back (a stack,
//! `lx@blkarray@preambles`). The delimiters `(` `)` `[` `]` `\{` `\}` `\Left` `\Right` (:1998-2003) are no column:
//! each is a fence, and the label of `\Left{label}{delim}` and `\Right{delim}{label}` prints beside it; a `block*`
//! ignores them with a warning each (:896-922). Repro
//! `alignment-bindings/blkarray_block_preamble_formats_its_rows_1706.05431` (control
//! `blkarray_block_cells_in_text_control`); guards `perfect_kernel_batch77k::{blkarray_block_preamble_formats_its_rows,
//! blkarray_block_text_cell_in_display_errs}`. (OD #771)
use latexml_engine::{base_xmath::append_stretchy_fence, tex_math::warn_missing_delimiter};

use crate::prelude::*;

/// The building block template's fences, as `\lx@blkarray@fence` reads them.
const BLOCK_FENCES: &str = "lx@blkarray@block@fences";
/// The row attribute naming the block a row belongs to, an internal one the document drops.
const BLOCK_ROW: &str = "_blkarray_block";

LoadDefinitions!({
  // `\begin{blockarray}[pos]{spec}` is defined as a MAGIC control sequence
  // (`\begin{...}` takes the defined-CS fast path in latex_constructs.rs:3064,
  // which does NOT inject a `\begingroup`). That is essential: a transparent
  // `block` nested inside must not open a group that crosses the alignment's
  // `\\` row boundaries. Route to the same machinery as `\array`
  // (latex_constructs.rs `\@array@bindings`/`\@@array`/`\lx@begin@alignment`).
  // blkarray's own blockarray column specs are plain (`c cccccc`, `cccc`) — the
  // delimiters live on the block specs (below) — so the spec passes to
  // the AlignmentTemplate parser unchanged.
  DefMacro!(
    T_CS!("\\begin{blockarray}"),
    "[]{}",
    "\\let\\begin\\lx@blkarray@begin\\@array@bindings[#1]{#2}\\lx@blkarray@repeating\\@@array[#1]{#2}\\lx@begin@alignment"
  );
  // blkarray.sty:1099-1102, :1123 `\\let\\begin\\BA@begin`: inside a `{blockarray}` a `\\begin` of a block is expandable,
  // its `\\noalign` reached by the look-ahead at a cell's head, where the kernel's `\\protected` `\\begin` stops.
  RawTeX!(
    r"\let\lx@blkarray@@begin\begin
\def\lx@blkarray@begin#1{\ifcsname lx@blkarray@begin@#1\endcsname\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi
  {\csname begin{#1}\endcsname}{\lx@blkarray@@begin{#1}}}
\let\lx@blkarray@begin@block\@empty
\expandafter\let\csname lx@blkarray@begin@block*\endcsname\@empty"
  );
  // blkarray.sty:1206-1208 aligns with a repeating preamble, `\BA@upart##\BA@vpart&&\BA@upart##\BA@vpart\cr`, so
  // a row may run past its spec's columns; such a cell gets no format (`\BA@col@use`'s `\csname` of a column the spec
  // never defined is `\relax`, :838-839). Witness 2301.06399 (a 16-cell row under a 15-column spec).
  DefPrimitive!("\\lx@blkarray@repeating", {
    if let Some(alignment) = lookup_alignment()
      && let Some(alignment) = alignment.alignment_cell()
    {
      alignment
        .borrow_mut()
        .get_template_mut()
        .repeat_past_columns(Cell::default());
    }
  });
  // blkarray.sty:749-750; papers set it (`\setlength\BA@colsep{4pt}`, 2301.06399).
  RawTeX!(r"\newdimen\BA@colsep \BA@colsep=\tabcolsep");
  // 68b (binding gaps G3): the public blkarray commands papers use inside a `{blockarray}`.
  // blkarray.sty:934-947 `\BAmulticolumn{n}{spec}{text}`, blkarray's `\multicolumn` (1202.0500, 1204.2176,
  // 1301.3189, 1311.0327, 1401.4921, 1407.4836).
  Let!("\\BAmulticolumn", "\\multicolumn");
  // :1677-1683 `\BAnewcolumntype[n]{c}{spec}`, a column type for blkarray's preambles (1302.2340, 1402.5950,
  // 1408.0807, 1702.06723, 2005.02853: `\BAnewcolumntype{s}{>{$\small$}c}`): the rewrite the alignment template
  // reads a column letter through, as array's `\newcolumntype` makes it (`\NC@rewrite@<c>`, alignment.rs).
  RawTeX!(
    r"\def\BAnewcolumntype{\@ifnextchar[{\lx@BA@nct}{\lx@BA@nct[0]}}
\def\lx@BA@nct[#1]#2#3{\expandafter\@reargdef\csname NC@rewrite@\string#2\endcsname[#1]{#3}}"
  );
  // :1063 `\BAextrarowheight` (1312.6738, 1503.04543, 1503.08375 set it), the height blkarray adds to each row.
  RawTeX!(r"\newdimen\BAextrarowheight");
  // :1005-1012 `\BAnoalign{material}`/`\BAnoalign*{material}`: material between rows, which the star also lets
  // the current block's delimiters span (1912.05110 `\BAnoalign{\vskip -7ex}`).
  RawTeX!(
    r"\def\BAnoalign{\@ifstar\lx@BA@noalign\lx@BA@noalign}\long\def\lx@BA@noalign#1{\noalign{#1}}"
  );
  // blkarray.sty:2057-2068: `\BAhline` rules every column (`\BAhhline{*{\BA@col@max}{-}}`), as `\hline` does.
  Let!("\\BAhline", "\\hline");
  DefMacro!("\\BAhhline Semiverbatim", sub[(spec)] {
    let rules: String = ba_hhline_ruled_columns(&spec.to_string())
      .into_iter()
      .map(|(first, last)| s!("\\cline{{{first}-{last}}}"))
      .collect();
    Ok(Tokenize!(TeXString::assembled(rules)))
  });
  DefMacro!(
    T_CS!("\\end{blockarray}"),
    None,
    "\\lx@end@alignment\\@end@array\\lx@blkarray@fences\\let\\begin\\lx@blkarray@@begin"
  );

  // A `block`'s own preamble formats its rows (blkarray.sty:868-922 `\BA@beginblock`, `\begin{block}` inside a
  // `{blockarray}` by :1099-1102 `\BA@begin`): a `\noalign` that parses the block's columns, which its rows use
  // (`\BA@col@use` keys each column's `>{}`/`<{}` parts by the block, :838-839) until `\BA@endblock`'s `\noalign`
  // puts the enclosing preamble back (:885-892). The delimiters are not columns: `(`, `)`, `[`, `]`, `\{`, `\}`
  // are blkarray's `\Left`/`\Right` (:1998-2003), the fences `\lx@blkarray@fences` draws. A block that changed no
  // format (`{c(cc)}`) is the transparent block it was. `\begin{block}{*{2}{>{$\footnotesize}c<{$}}}` keeps its
  // cells' `$`/`$` wrappers (1706.05431, 2207.06508, 2210.16910; OXIDIZED_DESIGN_DIVERGENCES #771). Magic CSes: no
  // `\begingroup` around the block, so its boundary does not cross the alignment's rows.
  // The `\noalign` is the hidden one, which adds no row of its own.
  DefMacro!(
    T_CS!("\\begin{block}"),
    "{}",
    r"\lx@hidden@noalign{\lx@blkarray@columntypes\lx@blkarray@delimiters\lx@blkarray@block{#1}}"
  );
  DefMacro!(
    T_CS!("\\end{block}"),
    None,
    r"\lx@hidden@noalign{\lx@blkarray@endblock}"
  );
  DefMacro!(
    T_CS!("\\begin{block*}"),
    "{}",
    r"\lx@hidden@noalign{\lx@blkarray@columntypes\lx@blkarray@ignoreddelimiters\lx@blkarray@block*{#1}}"
  );
  DefMacro!(
    T_CS!("\\end{block*}"),
    None,
    r"\lx@hidden@noalign{\lx@blkarray@endblock}"
  );
  // blkarray's own column types for a block's preamble, local to the group it is read in: `>{}`/`<{}` (:1714-1725,
  // :1818-1831, array.sty's without it) and the delimiters, which are no columns.
  DefPrimitive!("\\lx@blkarray@columntypes", {
    DefColumnType!(">{}", sub[(before)] {
      let before = VecDeque::from(before.unlist());
      with_building_template(|template| template.add_before_column(before));
    });
    DefColumnType!("<{}", sub[(after)] {
      with_building_template(|template| template.add_after_column(after.unlist()));
    });
  });
  // :1998-2003 the delimiters are `\Left{label}{delim}`/`\Right{delim}{label}`, a fence beside the block's columns over
  // its rows (:1556-1566), which `\lx@blkarray@fences` draws as cells spanning the block's rows.
  // A `block*` ignores its delimiters and their labels, with a warning each (:896-922
  // `\BA@left@warn`/`\BA@right@warn`).
  RawTeX!(
    r"\def\lx@blkarray@brackets{\BAnewcolumntype{(}{\Left{}{(}}\BAnewcolumntype{)}{\Right{)}{}}\BAnewcolumntype{[}{\Left{}{[}}\BAnewcolumntype{]}{\Right{]}{}}\BAnewcolumntype{\{}{\Left{}{\{}}\BAnewcolumntype{\}}{\Right{\}}{}}}
\def\lx@blkarray@delimiters{\lx@blkarray@brackets\BAnewcolumntype[2]{\Left}{\lx@blkarray@fence{OPEN}{##1}{##2}}\BAnewcolumntype[2]{\Right}{\lx@blkarray@fence{CLOSE}{##2}{##1}}}
\def\lx@blkarray@ignoreddelimiters{\lx@blkarray@brackets\BAnewcolumntype[2]{\Left}{\lx@blkarray@ignored{Left}{##2}}\BAnewcolumntype[2]{\Right}{\lx@blkarray@ignored{Right}{##1}}}"
  );
  DefMacro!("\\lx@blkarray@ignored{}{}", sub[(side, delimiter)] {
    Warn!("unexpected", "block*", s!("{side} delimiter, {}, ignored", delimiter.to_string().trim()));
    Ok(Tokens!())
  });
  // Read inside a block's preamble: the fence stands at the gap before the next column (OPEN) or after the last
  // (CLOSE).
  DefMacro!("\\lx@blkarray@fence{}{}{}", sub[(role, label, delimiter)] {
    with_building_template(|template| {
      let mut fence = SymHashMap::default();
      fence.insert("gap", Stored::Int(template.get_columns().len() as i64));
      fence.insert("role", Stored::from(role.to_string()));
      fence.insert("label", Stored::Tokens(label));
      fence.insert("delimiter", Stored::Tokens(delimiter));
      let fences = template
        .properties
        .entry(BLOCK_FENCES.to_string())
        .or_insert_with(|| Stored::VecDequeStored(VecDeque::new()));
      if let Stored::VecDequeStored(fences) = fences {
        fences.push_back(Stored::HashStored(fence));
      }
    });
    Ok(Tokens!())
  });
  DefPrimitive!("\\lx@blkarray@block OptionalMatch:* AlignmentTemplate", sub[(star, block)] {
    let Some(alignment) = lookup_alignment() else { return Ok(Vec::new()) };
    let Some(alignment) = alignment.alignment_cell() else { return Ok(Vec::new()) };
    let fences = match block.properties.get(BLOCK_FENCES) {
      Some(Stored::VecDequeStored(fences)) => fences.clone(),
      _ => VecDeque::new(),
    };
    let nested = {
      let mut alignment = alignment.borrow_mut();
      let template = alignment.get_template_mut();
      push_value("lx@blkarray@preambles", Stored::Template(Rc::new(template.clone())))?;
      for (n, column) in block.get_columns().iter().enumerate() {
        let mut column = column.clone();
        column.mark_intercol_after();
        match template.get_columns_mut().get_mut(n) {
          Some(slot) => *slot = column,
          None => template.get_columns_mut().push(column),
        }
      }
      template.properties.contains_key(BLOCK_ROW)
    };
    // A `block` inside a fenced one splits its fences, each part bracketed apart; a `block*` does not
    // (blkarray.sty:228-233; 1811.10792 nests two `block*` in a `(…)` block).
    if fences.is_empty() && (!nested || star.is_some()) {
      return Ok(Vec::new());
    }
    // The block's rows carry its number, which the fences find them by; its labels are text beside the fence (`\llap`).
    let number = lookup_int("lx@blkarray@blocks") + 1;
    assign_value("lx@blkarray@blocks", number, Some(Scope::Global));
    let mut drawn = VecDeque::new();
    for fence in fences {
      let Stored::HashStored(mut fence) = fence else { continue };
      if let Some(Stored::Tokens(label)) = fence.0.remove(&pin!("label"))
        && !label.is_empty()
      {
        let label = digest(Tokens!(T_CS!("\\hbox"), T_BEGIN!(), label, T_END!()))?;
        fence.insert("label", Stored::Digested(label));
      }
      if let Some(Stored::Tokens(delimiter)) = fence.0.remove(&pin!("delimiter")) {
        // `.` is TeX's null delimiter (`\left.`, tex.web §240 `del_code(".")=0`): no fence drawn, its label kept.
        // An empty one is TeX's "Missing delimiter (. inserted)" (tex.web §1161), the kernel's Warning, as the null
        // delimiter; TeX then meets `\left`'s `\vrule` or `\right`'s `$` (blkarray.sty:1558, :1564).
        let delimiter = digest(delimiter)?.to_attribute();
        if delimiter.trim().is_empty() {
          let open = fence.get("role").is_some_and(|role| role.to_string() == "OPEN");
          warn_missing_delimiter(String::from(if open { "\\vrule" } else { "$" }));
        }
        let delimiter = Some(delimiter.trim()).filter(|d| *d != ".").unwrap_or_default();
        fence.insert("delimiter", Stored::from(delimiter.to_string()));
      }
      drawn.push_back(Stored::HashStored(fence));
    }
    assign_value(&s!("lx@blkarray@fences@{number}"), Stored::VecDequeStored(drawn), Some(Scope::Global));
    let mut alignment = alignment.borrow_mut();
    alignment
      .get_template_mut()
      .properties
      .insert(BLOCK_ROW.to_string(), Stored::from(number.to_string()));
  });
  // The fences of the blockarray just built (`\BA@leftdel`/`\BA@rightdel`, blkarray.sty:1556-1566): a fence column
  // at each gap a block puts one, its cell spanning the block's rows, as `\bordermatrix`'s parentheses (OD #771).
  DefConstructor!("\\lx@blkarray@fences", sub[document, _args, _props] {
    draw_block_fences(document)?;
  }, reversion => "");
  DefPrimitive!("\\lx@blkarray@endblock", {
    if let Some(Stored::Template(outer)) = pop_value("lx@blkarray@preambles")?
      && let Some(alignment) = lookup_alignment()
      && let Some(alignment) = alignment.alignment_cell()
    {
      *alignment.borrow_mut().get_template_mut() = (*outer).clone();
    }
  });
});

/// The column runs `\BAhhline{spec}` rules (blkarray.sty:2074-2210), for one `\cline` each: `-` `=` `.` `"` rule a
/// column and `~` leaves one bare, each moving to the next column unless the current one is still unused; `&` moves to
/// the next; `*{n}{x}` repeats `x`; `|` `:` `#` `t` `b` draw vertical pieces between columns.
fn ba_hhline_ruled_columns(spec: &str) -> Vec<(usize, usize)> {
  let mut ruled: Vec<usize> = Vec::new();
  let (mut column, mut unused) = (1, true);
  for c in ba_hhline_repeats(spec).chars() {
    match c {
      '-' | '=' | '.' | '"' | '~' => {
        if !unused {
          column += 1;
        }
        unused = false;
        if c != '~' {
          ruled.push(column);
        }
      },
      '&' => {
        column += 1;
        unused = true;
      },
      _ => {},
    }
  }
  let mut runs: Vec<(usize, usize)> = Vec::new();
  for column in ruled {
    match runs.last_mut() {
      Some((_, last)) if *last + 1 == column => *last = column,
      _ => runs.push((column, column)),
    }
  }
  runs
}

/// `spec` with each `*{n}{x}` written out `n` times (blkarray.sty:2198-2207; either argument may be one character).
fn ba_hhline_repeats(spec: &str) -> String {
  fn argument(chars: &[char], mut i: usize) -> Option<(String, usize)> {
    while chars.get(i) == Some(&' ') {
      i += 1;
    }
    match chars.get(i)? {
      '{' => {
        let mut depth = 0;
        for (j, &c) in chars.iter().enumerate().skip(i) {
          match c {
            '{' => depth += 1,
            '}' => {
              depth -= 1;
              if depth == 0 {
                return Some((chars[i + 1..j].iter().collect(), j + 1));
              }
            },
            _ => {},
          }
        }
        None
      },
      &c => Some((c.to_string(), i + 1)),
    }
  }
  let chars: Vec<char> = spec.chars().collect();
  let mut out = String::new();
  let mut i = 0;
  while i < chars.len() {
    if chars[i] == '*'
      && let Some((count, next)) = argument(&chars, i + 1)
      && let Some((body, next)) = argument(&chars, next)
    {
      out.push_str(&ba_hhline_repeats(&body).repeat(count.trim().parse().unwrap_or(0)));
      i = next;
    } else {
      out.push(chars[i]);
      i += 1;
    }
  }
  out
}

/// One fence a block draws: at `gap` (before column `gap`, 0-based), its `role` (OPEN/CLOSE), delimiter and label.
struct Fence {
  gap:       usize,
  open:      bool,
  delimiter: String,
  label:     Option<Digested>,
}

fn block_fences(number: &str) -> Vec<Fence> {
  let Some(Stored::VecDequeStored(fences)) = lookup_value(&s!("lx@blkarray@fences@{number}"))
  else {
    return Vec::new();
  };
  fences
    .iter()
    .filter_map(|fence| match fence {
      Stored::HashStored(fence) => Some(Fence {
        gap:       match fence.get("gap") {
          Some(Stored::Int(gap)) => usize::try_from(*gap).unwrap_or(0),
          _ => 0,
        },
        open:      fence
          .get("role")
          .is_some_and(|role| role.to_string() == "OPEN"),
        delimiter: fence
          .get("delimiter")
          .map(|d| d.to_string())
          .unwrap_or_default(),
        label:     match fence.get("label") {
          Some(Stored::Digested(label)) => Some(label.clone()),
          _ => None,
        },
      }),
      _ => None,
    })
    .collect()
}

/// Draws the block fences of the `XMArray` just absorbed: one column per (gap, role) any block fences, its cell in a
/// fenced block's first row spanning the block's rows, an empty one in other rows; a cell spanning the gap widens.
fn draw_block_fences(document: &mut Document) -> Result<()> {
  let Some(array) = document.get_node().get_last_element_child() else {
    return Ok(());
  };
  let rows: Vec<Node> = array.get_child_elements();
  let blocks: Vec<Option<String>> = rows
    .iter()
    .map(|row| {
      let block = row.get_attribute(BLOCK_ROW);
      if block.is_some() {
        let _ = row.clone().remove_attribute(BLOCK_ROW);
      }
      block
    })
    .collect();
  if blocks.iter().all(Option::is_none) {
    return Ok(());
  }
  if document::get_node_qname(&array) != pin!("ltx:XMArray") {
    Warn!(
      "unexpected",
      "blockarray",
      "blkarray block delimiters in a text blockarray are not drawn"
    );
    return Ok(());
  }
  // Each block's run of rows (first row, count) and fences.
  let mut runs: Vec<(usize, usize, Vec<Fence>)> = Vec::new();
  for (i, block) in blocks.iter().enumerate() {
    let Some(block) = block else { continue };
    match runs.last_mut() {
      Some((first, count, _)) if *first + *count == i && blocks[*first].as_ref() == Some(block) => {
        *count += 1
      },
      _ => runs.push((i, 1, block_fences(block))),
    }
  }
  // The fence columns: (gap, open), a close before an open at the same gap.
  let mut slots: Vec<(usize, bool)> = runs
    .iter()
    .flat_map(|(_, _, fences)| fences.iter().map(|f| (f.gap, f.open)))
    .collect();
  slots.sort_unstable();
  slots.dedup();
  // Each cell's first column, past the cells a rowspan above covers.
  let mut covered: HashMap<(usize, usize), ()> = HashMap::default();
  let mut grid: Vec<Vec<(Node, usize, usize)>> = Vec::new();
  for (i, row) in rows.iter().enumerate() {
    let mut column = 0;
    let mut cells = Vec::new();
    for cell in row.get_child_elements() {
      while covered.contains_key(&(i, column)) {
        column += 1;
      }
      let span = |name: &str| {
        cell
          .get_attribute(name)
          .and_then(|n| n.parse::<usize>().ok())
          .unwrap_or(1)
          .max(1)
      };
      let (colspan, rowspan) = (span("colspan"), span("rowspan"));
      for r in i + 1..i + rowspan {
        for c in column..column + colspan {
          covered.insert((r, c), ());
        }
      }
      cells.push((cell, column, colspan));
      column += colspan;
    }
    grid.push(cells);
  }
  let spanning = |cells: &[(Node, usize, usize)], gap: usize| {
    cells
      .iter()
      .find(|(_, start, span)| *start < gap && gap < start + span)
      .map(|(cell, ..)| cell.clone())
  };
  let (heights, depths) = row_sizes(document, &array, rows.len());
  let font = lookup_font()
    .map(|f| f.specialize("("))
    .unwrap_or_else(Font::text_default);
  for (i, row) in rows.iter().enumerate() {
    let run = runs
      .iter()
      .find(|(first, count, _)| (*first..first + count).contains(&i));
    for &(gap, open) in &slots {
      // The fence's cell stands in the first of its block's rows no cell spans the gap of (`\BAmulticolumn`).
      let fence = run.and_then(|(first, count, fences)| {
        let fence = fences.iter().find(|f| f.gap == gap && f.open == open)?;
        let start = (*first..first + count).find(|&r| spanning(&grid[r], gap).is_none())?;
        Some((start, first + count - start, fence))
      });
      let first_row_fenced = run.is_some_and(|(first, _, fences)| {
        *first == i && fences.iter().any(|f| f.gap == gap && f.open == open)
      });
      match fence {
        Some((start, ..)) if start < i => continue, // under the fence
        None if first_row_fenced => {
          Warn!(
            "unexpected",
            "blockarray",
            "a blkarray block delimiter every row spans is not drawn"
          );
        },
        _ => {},
      }
      let fence = fence.filter(|(start, ..)| *start == i);
      let cells = &grid[i];
      if fence.is_none()
        && let Some(cell) = spanning(cells, gap)
      {
        let span = cell
          .get_attribute("colspan")
          .and_then(|n| n.parse::<usize>().ok())
          .unwrap_or(1);
        let _ = cell
          .clone()
          .set_attribute("colspan", &(span + 1).to_string());
        continue;
      }
      let after = cells
        .iter()
        .find(|(_, start, _)| *start >= gap)
        .map(|(cell, ..)| cell.clone());
      let extent = cells.last().map_or(0, |(_, start, span)| start + span);
      if fence.is_none() && extent < gap {
        continue; // a short row needs no cell past its end
      }
      let mut row = row.clone();
      let mut new_cell = |document: &mut Document| -> Result<Node> {
        let attrs = HashMap::from_iter([("class".to_string(), "ltx_nopad".to_string())]);
        let mut cell = document.open_element_at(&mut row, "ltx:XMCell", Some(attrs), None)?;
        document.close_element_at(&mut cell)?;
        let _ = cell.remove_attribute("align");
        if let Some(mut after) = after.clone() {
          cell.unlink_node();
          after.add_prev_sibling(&mut cell).ok();
        }
        Ok(cell)
      };
      if after.is_none() {
        for _ in extent..gap {
          new_cell(document)?;
        }
      }
      let mut cell = new_cell(document)?;
      // A rule across the row (`\hline`, `\BAhline`) runs through the fence column, as through the gap in TeX.
      let last = fence.map_or(i, |(first, count, _)| first + count - 1);
      let rules: Vec<&str> = [("t", i), ("b", last)]
        .into_iter()
        .filter(|&(side, r)| ruled_across(&grid[r], gap, side))
        .map(|(side, _)| side)
        .collect();
      if !rules.is_empty() {
        let _ = cell.set_attribute("border", &rules.join(" "));
      }
      let Some((first, count, fence)) = fence else {
        continue;
      };
      if count > 1 {
        let _ = cell.set_attribute("rowspan", &count.to_string());
      }
      let rows = first..first + count;
      let total: i64 = rows.clone().map(|r| heights[r] + depths[r]).sum();
      let (height, half) = (heights[first], total / 2);
      let sizes = (
        Dimension::new(height),
        Dimension::new(height - half),
        Dimension::new(half),
      );
      let drawn = !fence.delimiter.is_empty();
      if drawn && !fence.open {
        append_stretchy_fence(document, &mut cell, "CLOSE", &fence.delimiter, sizes, &font)?;
      }
      if let Some(label) = &fence.label {
        let saved = document.get_node().clone();
        document.set_node(&cell);
        document.absorb(label, None)?;
        document.set_node(&saved);
      }
      if drawn && fence.open {
        append_stretchy_fence(document, &mut cell, "OPEN", &fence.delimiter, sizes, &font)?;
      }
    }
  }
  Ok(())
}

/// Whether the cells on both sides of `gap` in a row (one at its edge) carry the border `side`.
fn ruled_across(cells: &[(Node, usize, usize)], gap: usize, side: &str) -> bool {
  let ruled = |cell: &Node| {
    cell
      .get_attribute("border")
      .is_some_and(|border| border.split_whitespace().any(|b| b == side))
  };
  let left = cells.iter().find(|(_, start, span)| start + span == gap);
  let right = cells.iter().find(|(_, start, _)| *start == gap);
  (left.is_some() || right.is_some())
    && left.is_none_or(|(cell, ..)| ruled(cell))
    && right.is_none_or(|(cell, ..)| ruled(cell))
}

/// Each row's height and depth in sp, from the alignment `node` was built from; 1em each where it has none. Every
/// blkarray row holds `\BA@strut` (`\@arstrutbox`, blkarray.sty:946, :1077), the first and the last too.
fn row_sizes(document: &Document, node: &Node, rows: usize) -> (Vec<i64>, Vec<i64>) {
  let em = lookup_font().map(|f| f.get_em_width()).unwrap_or(655360);
  let (mut heights, mut depths) = (vec![em * 7 / 10; rows], vec![em * 3 / 10; rows]);
  let strut = |dimension: &str| -> i64 {
    let Ok(Some(strutbox)) = lookup_register("\\strutbox", Vec::new()) else {
      return 0;
    };
    let strutbox = Number(strutbox.value_of());
    lookup_register(dimension, vec![ArgWrap::Number(strutbox)])
      .ok()
      .flatten()
      .map_or(0, |value| value.value_of())
  };
  let (strut_height, strut_depth) = (strut("\\ht"), strut("\\dp"));
  if let Some(boxed) = document.get_node_box(node) {
    let alignment = match boxed.data() {
      DigestedData::Alignment(alignment) => Some(alignment.clone()),
      _ => match boxed.get_property("alignment").as_deref() {
        Some(Stored::Digested(d)) => match d.data() {
          DigestedData::Alignment(alignment) => Some(alignment.clone()),
          _ => None,
        },
        _ => None,
      },
    };
    if let Some(alignment) = alignment {
      let alignment = alignment.borrow();
      for (r, h) in alignment.get_row_heights().iter().take(rows).enumerate() {
        heights[r] = h.value_of().max(strut_height);
      }
      for (r, d) in alignment.get_row_depths().iter().take(rows).enumerate() {
        depths[r] = d.value_of().max(strut_depth);
      }
    }
  }
  (heights, depths)
}
