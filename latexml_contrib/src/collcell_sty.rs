use latexml_package::prelude::*;

/// The control sequences a collected cell's scan tests each token against, built once per cell.
struct CellScan {
  end:         Token,
  begin:       Token,
  csname:      Token,
  endcsname:   Token,
  newline:     Token,
  /// `\endtabular`, `\endtabular*`, `\endarray` (collcell.sty:238-246, by name).
  direct_ends: [Token; 3],
  /// `\@currenvir`, which the scan does not change.
  currenvir:   String,
  /// `\l@collect@cell@env@cnt` (collcell.sty:201-205), as TeX counts it: a `\\` inside a nested environment is the
  /// cell's text.
  env_depth:   i32,
  /// The open `\begin{<\@currenvir>}` in the cell: only their `\end`s are collected (OD 1220, DG 2026-12-05).
  same_depth:  i32,
}

/// collcell.sty's end-of-environment cases for the scanned token `t`, `is` its `\ifx` test: `\end{…}` (:203-205,
/// :145-157 `\collect@cell@checkend`), `\csname…\endcsname` (:130-144) and `\endtabular`/`\endtabular*`/`\endarray`
/// (:238-246). Returns whether it ends the cell, and the tokens it read (2404.16055: a last cell before `\end{tabular}`).
fn environment_end(
  t: Token,
  is: impl Fn(&Token) -> bool,
  scan: &mut CellScan,
) -> Result<Option<(bool, Vec<Token>)>> {
  Ok(if is(&scan.end) {
    // collcell.sty:203-204 tests the name alone, so a nested table of the cell's own name ends the cell at its inner
    // `\end` and TeX stops ("interwoven alignment preambles"); ours ends it at the matching `\end`.
    scan.env_depth -= 1;
    let name = read_arg(ExpansionLevel::Off)?;
    let own = name.to_string() == scan.currenvir;
    let ends = own && scan.same_depth == 0;
    if own && !ends {
      scan.same_depth -= 1;
    }
    let mut tail = vec![t, T_BEGIN!()];
    tail.extend(name.unlist());
    tail.push(T_END!());
    Some((ends, tail))
  } else if is(&scan.csname) {
    let name = read_until(&Tokens!(scan.endcsname))?.unwrap_or_default();
    let text = name.to_string();
    let ends = [
      scan.currenvir.as_str(),
      "endtabular",
      "endtabular*",
      "array",
      "tabularx",
    ]
    .contains(&text.as_str());
    let mut tail = vec![t];
    tail.extend(name.unlist());
    tail.push(scan.endcsname);
    Some((ends, tail))
  } else if scan.direct_ends.contains(&t) {
    Some((true, vec![t]))
  } else {
    None
  })
}

LoadDefinitions!({
  // collcell.sty — hand a tabular cell's content to a macro as ONE argument:
  //   \newcolumntype{B}{>{\collectcell\Xfer}c<{\endcollectcell}}
  // means every B cell is typeset as `\Xfer{<cell>}` (collcell.sty:89
  // `\ccell@swap`).
  //
  // Raw-impossibility justification (perfect-kernel README protocol): the
  // real `\collectcell#1#2\ignorespaces` (collcell.sty:76) is DELIMITED by
  // the `\ignorespaces` that the LaTeX kernel inserts into every l/c/r cell
  // template (latex.ltx:16671-16675 `\ignorespaces\@sharp\unskip`,
  // array.sty:97-112 `\insert@column`). Perl's alignment (Alignment.pm:203-217)
  // assembles cells WITHOUT that wrapping, so the raw macro scans for a
  // delimiter that never comes: Perl reports `Missing argument
  // Until:\ignorespaces` and a boxing-group cascade. Ours gives the `>{…}`
  // tokens their `\ignorespaces` since 63v (template.rs, OXIDIZED_DESIGN #473),
  // but its trim (`\lx@column@trimright`) and row end (`\lx@hidden@cr`) are not
  // the `\unskip` and `\tabularnewline`/`\cr` the raw scanner tests for
  // (collcell.sty:184-212) (witness onedown-ref.tex:469 `\begin{bidding}`,
  // onedown.sty:1326 column `B`, once a `Fatal:Mouth:EoF`).
  // Guards: `perfect_kernel_batch53::collcell_hands_cell_to_macro`,
  // `perfect_kernel_batch65e::collcell_cell_starts_after_the_template_ignorespaces`.
  RequirePackage!("array");
  // `verb`/`robustcr` (collcell.sty:12-32) only tune the raw scanner.
  DeclareOption!("verb", "");
  DeclareOption!("noverb", "");
  DeclareOption!("robustcr", "");
  DeclareOption!("norobustcr", "");
  ProcessOptions!();
  // The scanner mirrors `\collect@cell@look` (collcell.sty:91-146): the cell
  // is collected token by token UNEXPANDED (`\futurelet` + `#1` grabs, groups
  // kept as `{…}`), until the `<{\endcollectcell}` column-after template
  // arrives. TeX inserts that v-part when `&`/`\cr` is scanned at
  // `align_state`=0 (tex.web §342); our `read_token` does the same for
  // `&`/`\cr`/`\lx@hidden@cr` (gullet.rs `is_column_end`+`handle_template`).
  // A row end spelled `\\`/`\tabularnewline` is a MACRO, though, invisible to
  // an unexpanding scan (a plain `Until:\endcollectcell` swallowed the rest
  // of the document); collcell handles it by `\ifx`-matching `\tabularnewline`
  // and letting it expand down to `\cr` (L184-192 `\collect@cell@cr`) — we
  // expand it once so `\lx@hidden@cr` reaches the column-end check.
  // `\collectcell#1#2\ignorespaces` (collcell.sty:76): its delimiter is the `\ignorespaces` the cell template puts
  // after the `>{…}` tokens (array.sty:97-101 `\insert@column`, template.rs `add_before_column`), so the cell begins
  // after it (what precedes it, `#2`, is scanned as the cell's start: `\collect@cell@look#2`). The scan skips the
  // template's `\unskip` after the cell (collcell.sty:207-212, with the spaces before it), whose role our template's
  // `\lx@column@trimright` plays (Perl Template.pm:60/97), and the macro gets the cell between `\ignorespaces` and
  // `\unskip` (collcell.sty:62-64 `\collcell@beforeuser`/`@afteruser`). Since the template's `\ignorespaces`
  // (63v, OXIDIZED_DESIGN #473) the macro was handed it and the trim marks, `\ifdim\ignorespaces 0.2pt<…`
  // (1912.00582, 2604.02352).
  // `#1` is an argument (`\collectcell{\two{k}}`), run as `#1{<cell>}` (:89 `\ccell@swap`; 2402.11406, 2509.19354).
  DefMacro!("\\collectcell{}", sub[(xfer)] {
    let endcollect = T_CS!("\\endcollectcell");
    let cci = T_CS!("\\cci");
    let delimiter = T_CS!("\\ignorespaces");
    let unskips = [T_CS!("\\unskip"), T_CS!("\\lx@column@trimright")];
    let mut scan = CellScan {
      end: T_CS!("\\end"),
      begin: T_CS!("\\begin"),
      csname: T_CS!("\\csname"),
      endcsname: T_CS!("\\endcsname"),
      newline: T_CS!("\\lx@alignment@newline"),
      direct_ends: [T_CS!("\\endtabular"), T_CS!("\\endtabular*"), T_CS!("\\endarray")],
      currenvir: Expand!(T_CS!("\\@currenvir")).to_string(),
      env_depth: 0,
      same_depth: 0,
    };
    let mut delimited = false;
    let mut trimmed = false;
    let mut closing = false;
    let mut found_end = false;
    let mut cell: Vec<Token> = Vec::new();
    // collcell.sty:91-93 looks with `\futurelet`, which reads on past the end of an `\input` file (tex.web §362): a
    // table whose last cell the end of an `\input{rows}` cuts goes on in the file that input it (2606.22518).
    while let Some(t) = read_token_across_input_ends()? {
      // One meaning lookup per token for the `\ifx` tests below.
      let named = t.meaning_name();
      let is = |cs: &Token| t.spelled_as(cs) || named.as_ref().is_some_and(|n| n.spelled_as(cs));
      if is(&endcollect) {
        found_end = true;
        break;
      }
      // The environment's end ends the cell: `\collect@cell@cr\tabularnewline` before it, which TeX executes, so
      // it is expanded here, once, never re-scanned; a second end means the v-part never came: it is collected.
      if let Some((ends, tail)) = environment_end(t, is, &mut scan)? {
        if ends && !closing {
          closing = true;
          unread(Tokens::new(tail));
          let newline_cs = T_CS!("\\tabularnewline");
          match lookup_expandable(&newline_cs, None)? {
            Some(defn) => unread(defn.invoke(true)?),
            None => unread(Tokens!(newline_cs)),
          }
        } else {
          cell.extend(tail);
        }
        continue;
      }
      if is(&scan.begin) {
        // collcell.sty:201-202; the name is read only to count a table of the cell's own name (OD 1220).
        scan.env_depth += 1;
        let name = read_arg(ExpansionLevel::Off)?;
        if name.to_string() == scan.currenvir {
          scan.same_depth += 1;
        }
        cell.extend([t, T_BEGIN!()]);
        cell.extend(name.unlist());
        cell.push(T_END!());
        continue;
      }
      if scan.env_depth == 0 && is(&scan.newline) {
        if let Some(defn) = lookup_expandable(&t, None)? {
          unread(defn.invoke(true)?);
        } else {
          cell.push(t);
        }
        continue;
      }
      match t.get_catcode() {
        // the `#2\ignorespaces` delimiter, once
        Catcode::CS if !delimited && t == delimiter => delimited = true,
        // collcell.sty:207-212: an `\unskip` is not collected, nor the spaces before it
        Catcode::CS if unskips.contains(&t) => {
          trimmed |= t == unskips[1];
          while cell.last().is_some_and(|t| t.get_catcode() == Catcode::SPACE) {
            cell.pop();
          }
        },
        // collcell.sty:231-233: `\cci` is skipped by the scanner, so
        // `\cci{ ...}` hands the macro a braced group it will treat as
        // literal text (onedown.sty:1338 bidding headers).
        Catcode::CS if t == cci => {},
        Catcode::BEGIN => {
          cell.push(t);
          cell.extend(read_balanced(ExpansionLevel::Off, false, false)?.unlist());
          cell.push(T_END!());
        },
        _ => cell.push(t),
      }
    }
    if !found_end {
      Error!("expected", "\\endcollectcell", "The input ended inside a collected cell");
    }
    // `\ignorespaces` before and `\unskip` after the cell (`\collcell@beforeuser`/`@afteruser`), the latter the
    // template's trim it stands for.
    while cell.last().map(|t| t.get_catcode() == Catcode::SPACE).unwrap_or(false) {
      cell.pop();
    }
    let mut out = xfer.unlist();
    out.push(T_BEGIN!());
    out.extend(cell.into_iter().skip_while(|t| t.get_catcode() == Catcode::SPACE));
    out.push(T_END!());
    if trimmed {
      out.push(unskips[1]);
    }
    Ok(Tokens::new(out))
  });
  // Reached only outside a scan (collcell.sty:90 gobbles its own name).
  DefMacro!("\\endcollectcell", "");
  // collcell.sty:178-182: user-level `\protected` no-op marker and `\unskip`.
  DefMacro!("\\cci", "");
  DefMacro!("\\ccunskip", r"\unskip");
});
