//! kbordermatrix.sty (Kim C. Border; in TeX Live since 2026-07, v1.02): a matrix with a labelled first row and column, its data in
//! fences. The paper's copy is read raw, for its delimiters, styles and lengths; only `\kbordermatrix`, which strips an
//! `\ialign` with `\lastbox` and lays a `\left[…\right]` over it by negative kerns, is bound: one alignment, whose data
//! rows are fenced as a blockarray's block is (2004.05631, 1611.09280, 1401.1336, 1603.00367, 1205.0913, 1310.4787).
use latexml_core::alignment::{
  cell::Cell,
  template::{Align, BorderSpec, Template, TemplateConfig},
};
use latexml_engine::{latex_constructs::math_array_bindings, tex_tables::NOALIGN_MACRO};
use latexml_package::{
  package::blkarray_sty::fence_rows_from,
  prelude::*,
  shipped_class::{input_shipped_package, shipped_copy_text},
};

LoadDefinitions!({
  if shipped_copy_text("sty")?.is_some() {
    input_shipped_package()?;
    // (another file of that name keeps its own command)
    if !["\\kbldelim", "\\kbrowstyle", "\\kbcolstyle"]
      .iter()
      .all(|cs| IsDefined!(&T_CS!(*cs)))
    {
      return Ok(());
    }
  } else {
    RawTeX!(
      r"\newcommand\kbldelim{[}\newcommand\kbrdelim{]}
\newcommand\kbrowstyle{\scriptstyle}\newcommand\kbcolstyle{\scriptstyle}
\newlength\kbcolsep\newlength\kbrowsep\setlength\kbcolsep{.5\arraycolsep}\setlength\kbrowsep{.2ex}
\newif\ifkbalignright"
    );
  }
  // v1.02 takes the delimiters of one matrix before it: `\kbordermatrix(){…}` (kbordermatrix.sty:65-74).
  RawTeX!(
    r"\def\kbordermatrix{\@ifnextchar\bgroup{\lx@kbordermatrix}{\lx@kb@delimited}}
\def\lx@kb@delimited#1#2#3{\begingroup\def\kbldelim{#1}\def\kbrdelim{#2}\lx@kbordermatrix{#3}\endgroup}"
  );
  DefMacro!(
    "\\lx@kbordermatrix{}",
    r"\ensuremath{\lx@kb@fences{\lx@kb@bindings\lx@gen@plain@matrix@{name=kbordermatrix}{\lx@begin@alignment#1\lx@end@alignment\lx@kb@rules}\lx@end@gen@matrix}}"
  );
  // The preamble of the copy's `\ialign`: `$\kbcolstyle ##$` centred, then `$\@kbrowstyle ##$` repeating, centred or,
  // under `\ifkbalignright`, flush right; `\@kbrowstyle` is `\kbrowstyle` in the first row and nothing after it.
  DefPrimitive!("\\lx@kb@bindings", {
    let column = |style: &str, align| Cell {
      align: Some(align),
      before: Some(Tokens!(T_CS!("\\lx@kb@style"), T_CS!(style))),
      empty: true,
      ..Cell::default()
    };
    let align = if x_equals(&T_CS!("\\ifkbalignright"), &T_CS!("\\iftrue")) {
      Align::Right
    } else {
      Align::Center
    };
    let template = Template::new(TemplateConfig {
      columns: Some(vec![column("\\kbcolstyle", Align::Center)]),
      repeated: vec![column("\\kbrowstyle", align)],
      ..TemplateConfig::default()
    });
    bgroup();
    math_array_bindings(None, template, true)?;
  });
  // `\kbrowstyle` styles the first row alone; neither style is in the matrix's `tex`.
  DefPrimitive!("\\lx@kb@style DefToken", sub[(style)] {
    if style == T_CS!("\\kbrowstyle") && lookup_int("alignmentRowNumber") > 1 {
      return Ok(Vec::new());
    }
    let mut set = Vec::new();
    for item in digest(style)?.unlist() {
      if !item.is_empty()? {
        set.push(item);
      }
    }
    Ok(set)
  });
  // An `\hline` or `\cline` is the upper border of the row under it (of the last row, the lower), no row for the fences.
  DefPrimitive!("\\lx@kb@rules", {
    if let Some(alignment) = lookup_alignment()
      && let Some(alignment) = alignment.alignment_cell()
    {
      rules_to_borders(alignment.borrow_mut().rows_mut());
    }
  });
  // The delimiters are those in force at the matrix: a paper renews them further on (1511.05656).
  DefConstructor!("\\lx@kb@fences{}", sub[document, args, props] {
    if let Some(matrix) = &args[0] {
      document.absorb(matrix, None)?;
      let delimiter = |name| match props.get(name) {
        Some(Stored::Tokens(delimiter)) => delimiter.clone(),
        _ => Tokens::default(),
      };
      fence_rows_from(document, 1, delimiter("open"), delimiter("close"))?;
    }
  }, properties => sub[_args] {
    Ok(stored_map!("open" => do_expand(T_CS!("\\kbldelim"))?, "close" => do_expand(T_CS!("\\kbrdelim"))?))
  }, reversion => "#1");
});

/// Whether `row` is a `\noalign`'s that holds rules alone, no material of its own.
fn is_rule_row(row: &Template) -> bool {
  let is_rule = |piece: &Digested| piece.is_skippable() || piece.get_property_bool(NOALIGN_MACRO);
  row.is_pseudo()
    && row.before.is_empty()
    && row.after.is_empty()
    && (row.get_columns().iter()).all(|cell| {
      cell
        .boxes
        .iter()
        .all(|boxes| boxes.unlist().iter().all(is_rule))
    })
}

fn rules_to_borders(rows: &mut VecDeque<Template>) {
  let columns = rows
    .iter()
    .map(|row| row.get_columns().len())
    .max()
    .unwrap_or(0);
  let mut row = 0;
  while row < rows.len() {
    if !is_rule_row(&rows[row]) || rows.len() == 1 {
      row += 1;
      continue;
    }
    let Some(rules) = rows.remove(row) else {
      return;
    };
    let (side, target) = if row < rows.len() {
      ("t", row)
    } else {
      ("b", row - 1)
    };
    // An `\hline` came before the columns were known (the preamble repeats): it crosses them all.
    let ruled = if rules.hline {
      columns
    } else {
      rules.get_columns().len()
    };
    let cells = rows[target].get_columns_mut();
    while cells.len() < ruled {
      cells.push(Cell { empty: true, ..Cell::default() });
    }
    for (n, cell) in cells.iter_mut().enumerate().take(ruled) {
      let Some(rule) = rules.get_columns().get(if rules.hline { 0 } else { n }) else {
        break;
      };
      for _ in rule.border.chars().filter(|c| c.eq_ignore_ascii_case(&'t')) {
        cell.add_border(
          side,
          rule.border_color_at(BorderSpec::Top),
          rule.border_dashed_at(BorderSpec::Top),
        );
      }
    }
  }
}
