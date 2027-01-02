use latexml_core::common::color::Color;

use crate::prelude::*;

LoadDefinitions!({
  RequirePackage!("color");
  RequirePackage!("array");

  // Perl L34: DefConditional('\if@@rowcolored', sub { LookupValue('tabular_row_color'); });
  // Perl truthiness: undef => false; any defined value (including Color obj) => true.
  // Rust `state::lookup_value` already returns None for both missing keys and
  // `Stored::None` (see state.rs L780-788), so `.is_some()` alone matches Perl.
  //
  // Note: the `\lx*` indirect CS is a tokenizer-workaround, not a semantic divergence.
  // Can't use DefConditional! directly because compile-time tokenizer splits
  // \if@@rowcolored into \if + @@ + rowcolored (@ is "other" in proc macro context).
  // Use a name without @ that the compile-time tokenizer handles correctly;
  // \let the @ version at runtime when @ has catcode letter.
  DefConditional!("\\iflxrowcolored", {
    lookup_value("tabular_row_color").is_some()
  });
  RawTeX!(r"\let\if@@rowcolored\iflxrowcolored");

  // Perl L35-37:
  //   DefPrimitive('\@clearrowcolor', sub {
  //     MergeFont(background => undef);
  //     AssignValue(tabular_row_color => undef, 'global'); });
  // Perl's `MergeFont` takes back the background `\rowcolor` gave the whole table's font; here `\rowcolor` gives it to
  // no font but a cell's (below), as colortbl.sty:35-64 reads `\CT@row@color` in every cell, so nothing is taken back.
  DefPrimitive!("\\lxclearrowcolor", sub [_args] {
    if rows_end_the_row_color()? {
      set_row_color(None);
    }
  });
  RawTeX!(r"\let\@clearrowcolor\lxclearrowcolor");

  // Perl L38: AddToMacro('\@tabular@row@after', '\lx@hidden@noalign{\@clearrowcolor}');
  {
    let cs = T_CS!("\\@tabular@row@after");
    let tokens = Tokens!(
      T_CS!("\\lx@hidden@noalign"),
      T_BEGIN!(),
      T_CS!("\\@clearrowcolor"),
      T_END!()
    );
    AddToMacro!(cs, tokens);
  }
  // Perl L40: AddToMacro('\@tabular@column@before', '\@userowcolor');
  {
    let cs = T_CS!("\\@tabular@column@before");
    let tokens = Tokens!(T_CS!("\\@userowcolor"));
    AddToMacro!(cs, tokens);
  }

  // Perl L42-44:
  //   DefPrimitive('\@userowcolor', sub {
  //     if (my $rc = LookupValue('tabular_row_color')) {
  //       MergeFont(background => $rc); } });
  // Perl stores the Color object and passes it through unchanged.
  // Rust stores it as `Stored::Font(Rc<Font>)` carrying only the bg slot
  // (Stored has no Color variant). `\@setrowcolor` populates it; we merge
  // its bg into the current font, matching Perl's direct `MergeFont(background => $rc)`.
  DefPrimitive!("\\lxuserowcolor", sub [_args] {
    if let Some(bg) = own_row_color() {
      merge_font(fontmap!(bg => bg));
    }
  });
  RawTeX!(r"\let\@userowcolor\lxuserowcolor");

  // \columncolor, \cellcolor, \rowcolor — set background color.
  // Must use RawTeX! because the compile-time proc macro tokenizer treats @ as "other",
  // so DefMacro! expansion strings containing \@setcellcolor produce two tokens
  // (\@ + setcellcolor) instead of one CS (\@setcellcolor).
  // RawTeX! tokenizes at package loading time when @ has catcode "letter".
  // \columncolor[model]{color}[left_overhang][right_overhang] — Perl
  // colortbl.sty.ltxml L50 `DefMacro('\columncolor[]{}[][]', …)`. The two trailing
  // overhang args are layout-only (ignored) but must be consumed. Read them with
  // LaTeXML's optional-arg reader (the `[]{}[][]` signature), NOT TeX's
  // `\@ifnextchar[` + a delimited `[#1]`: `\@ifnextchar[` matched a `\lbrack` (then a CS
  // `\let` to `[`; a macro since batch 66d, as latex.ltx:562 has it, so no `\ifx` match now) via `\ifx`, but the
  // delimited reader then ran forward hunting a
  // LITERAL `[`, swallowing the row's `\\` and cascading the p/m-column mode
  // (`\@end@tabular … internal_vertical`, document + bibliography lost). LaTeXML's
  // `[]` reader matches only a literal `[` char, so a cell that starts with
  // `\lbrack…\rbrack` stays content, as pdflatex renders it. Rust-only; witness
  // arXiv:2606.02077 (booktabs `\toprule[1pt]` + `\lbrack` in a
  // `>{\columncolor{…}}m{…}` column). `\@setcellcolor` carries `@`, which the
  // compile-time DefMacro! tokenizer would split, so a RawTeX helper (where `@` is a
  // letter) holds the body and the DefMacro only supplies the optional signature.
  RawTeX!(
    r"\long\def\lxcolumncolorbody#1#2{%
      \if@@rowcolored\else\ifx.#1.\lx@pagecolor{#2}\else\lx@pagecolor[#1]{#2}\fi\@setcellcolor\fi}"
  );
  DefMacro!("\\columncolor[]{}[][]", "\\lxcolumncolorbody{#1}{#2}");

  RawTeX!(r"\def\cellcolor{\@ifnextchar[\lx@cellcolor@ii{\lx@cellcolor@ii[]}}");
  RawTeX!(
    r"\long\def\lx@cellcolor@ii[#1]#2{%
    \ifx.#1.\lx@pagecolor{#2}\else\lx@pagecolor[#1]{#2}\fi
    \@setcellcolor}"
  );

  // colortbl.sty:208-231: `\rowcolor[model]{color}` then `\CT@rowc` reads the two overhangs
  // `[left][right]` (right defaults to left); layout only, but unread they became cell text
  // ("[2pt][2pt] c") and, before a `\multicolumn`, a misplaced `\omit` (witnesses 2605.22864,
  // 2605.08915, 2605.04906; Perl colortbl.sty.ltxml:55 `\rowcolor[]{}` shares it). As
  // `\columncolor`, a RawTeX body with a DefMacro supplying the signature.
  // The font is put back: `\rowcolor` only stores the colour (:213-216; 2209.12045, 1208.1514). No group, which would
  // repeat an unknown colour's one Error (`lookup_color_obj` records it as Black; 2006.16998, 2104.00170).
  RawTeX!(
    r"\long\def\lx@rowcolor@body#1#2{%
    \lx@hidden@noalign{\lx@CT@keep@font
      \ifx.#1.\lx@pagecolor{#2}\else\lx@pagecolor[#1]{#2}\fi
      \@setrowcolor\lx@CT@kept@font}}"
  );
  DefPrimitive!("\\lx@CT@keep@font", {
    if let Some(font) = lookup_font() {
      assign_value("colortbl_kept_font", Stored::Font(font), None);
    }
  });
  DefPrimitive!("\\lx@CT@kept@font", {
    if let Some(font @ Stored::Font(_)) = lookup_value("colortbl_kept_font") {
      assign_value("font", font, None);
    }
  });
  DefMacro!("\\rowcolor[]{}[][]", "\\lx@rowcolor@body{#1}{#2}");

  // Perl L64-83: `\@setrowcolor` and `\@setcellcolor` are constructors that look for their `ltx:tr` or `ltx:td` when
  // the cell's boxes are written, and an empty cell's are not. Here the alignment takes the colour where the command
  // runs (latexml_core alignment/paint.rs; KNOWN_PERL_ERRORS #1654).
  DefPrimitive!("\\lxsetrowcolor", sub[_args] {
    if let Some(bg) = lookup_font().and_then(|font| font.get_background().copied()) {
      alignment::with_current_alignment(|alignment| alignment.set_row_color(bg.to_attribute()));
      set_row_color(Some(bg));
    }
    Ok(Vec::new())
  });
  RawTeX!(r"\let\@setrowcolor\lxsetrowcolor");

  DefPrimitive!("\\lxsetcellcolor", sub[_args] {
    if let Some(bg) = lookup_font().and_then(|font| font.get_background().copied()) {
      alignment::with_current_alignment(|alignment| alignment.set_cell_color(bg.to_attribute()));
    }
    Ok(Vec::new())
  });
  RawTeX!(r"\let\@setcellcolor\lxsetcellcolor");

  // colortbl.sty's `\CT@*` internal surface, reached by raw derivatives that
  // require colortbl (tabu.sty:720 `\CT@everycr\expandafter{…\the\CT@everycr…}`,
  // tabulary.sty `\CT@arc@`/`\CT@color`/`\CT@column@color`/`\CT@row@color`/
  // `\CT@cell@color`/`\CT@do@color`/`\CT@setup`/`\CT@start`/`\CT@extract`,
  // tabularht/keyvaltable `\CT@arc@`): the binding stands in for colortbl.sty
  // (Perl colortbl.sty.ltxml omits them too). `\CT@everycr` MUST be the
  // `\everycr` toks register (colortbl.sty:116 `\let\CT@everycr\everycr` —
  // tabu assigns to it and `\the`s it); the cell colour painters are unrendered
  // (:75-166 `\let…\relax`/`\@empty`), the rule colours `\CT@arc@`/`\CT@drsc@` as colortbl's (below). Witness
  // srdp-mathematik (`\multiplechoice` → raw tabu). Guard:
  // `perfect_kernel_batch54::colortbl_internal_surface_is_defined`.
  Let!("\\CT@everycr", "\\everycr");
  // colortbl.sty:117-118: `\everycr` is then a register of its own, which the one the alignment runs names; without it a
  // `\CT@everycr{…\the\everycr}` (fibres.sty:88, 2610.12728) names itself and the next `\halign` never ends.
  RawTeX!(
    r"\newtoks\everycr
\CT@everycr{\noalign{\global\let\CT@row@color\relax}\the\everycr}
\let\CT@arc@\relax \let\CT@drsc@\relax \let\CT@do@color\relax
\let\CT@@do@color\relax \let\CT@column@color\@empty \let\CT@row@color\relax
\let\CT@cell@color\relax \let\CT@color\relax \let\CT@setup\relax
\let\CT@LT@sep\relax
\def\CT@extract#1#2#3#4{}"
  );
  // colortbl.sty:119-135: `\CT@start` saves the rule colours as a `\@tabarray` table (our `\@tabular@bindings`,
  // `\@array@bindings`) starts, `\CT@end` restores them after the alignment closes, its last row included; a longtable
  // or IEEEeqnarraybox keeps the change, as in pdflatex. The request is local to the table's group. OD #1025.
  // What runs here is `\protected`, as a read by expansion (an `\edef`, a delimiter's argument) would leave a `\let` the
  // next token. `\lx@end@alignment` still expands: the peek at a row's head (tex.web §785) must meet its `\crcr`.
  RawTeX!(
    r"\def\CT@start{\let\CT@arc@save\CT@arc@ \let\CT@drsc@save\CT@drsc@}
\def\CT@end{\global\let\CT@arc@\CT@arc@save \global\let\CT@drsc@\CT@drsc@save}
\def\lx@CT@begin@plain{\let\lx@CT@restore\@empty}
\def\lx@CT@begin@save{\CT@start\lx@CT@array@hooks\let\lx@CT@restore\CT@end\let\lx@CT@begin\lx@CT@begin@plain}
\let\lx@CT@begin\lx@CT@begin@plain \let\lx@CT@restore\@empty
\def\lx@CT@tabarray{\let\lx@CT@begin\lx@CT@begin@save}
\let\lx@CT@tabular@bindings\@tabular@bindings \protected\def\@tabular@bindings{\lx@CT@tabarray\lx@CT@tabular@bindings}
\let\lx@CT@array@bindings\@array@bindings \protected\def\@array@bindings{\lx@CT@tabarray\lx@CT@array@bindings}
\let\lx@CT@begin@alignment\lx@begin@alignment
\protected\def\lx@begin@alignment{\lx@CT@begin\lx@CT@row@start\lx@CT@begin@alignment}
\let\lx@CT@end@alignment\lx@end@alignment
\protected\def\lx@CT@close{\lx@CT@restore}
\def\lx@end@alignment{\lx@CT@end@alignment\lx@CT@row@end\lx@CT@close}"
  );
  // `\CT@start`/`\CT@end` keep `\CT@row@color` too (colortbl.sty:122, :128): an outer row has its colour again after a
  // table in its cell; the preamble's `\cr` runs `\everycr` (tex.web §774). Every alignment does it here.
  DefPrimitive!("\\lx@CT@row@start", {
    let outer = lookup_value(ROW_COLOR).unwrap_or(Stored::None);
    assign_value(OUTER_ROW_COLOR, outer, None);
    if rows_end_the_row_color()? {
      set_row_color(None);
    }
  });
  DefPrimitive!("\\lx@CT@row@end", {
    let outer = lookup_value(OUTER_ROW_COLOR).unwrap_or(Stored::None);
    assign_value(ROW_COLOR, outer, Some(Scope::Global));
  });
  // A math `array` is a `\@tabarray` table as well (latex.ltx:16550), so its rows and cells run the hooks of a tabular.
  DefPrimitive!("\\lx@CT@array@hooks", {
    let mut math = false;
    alignment::with_current_alignment(|alignment| math = alignment.is_math());
    if math {
      for name in ["@row@before", "@row@after", "@column@before"] {
        let cs = T_CS!(s!("\\lx@alignment{name}"));
        let mut hook = vec![T_CS!(s!("\\@tabular{name}"))];
        if let Some(defn) = lookup_definition(&cs)?
          && let Some(ExpansionBody::Tokens(old)) = defn.get_expansion()
        {
          hook.splice(0..0, old.unlist_ref().iter().copied());
        }
        def_macro(cs, None, Tokens::new(hook), None)?;
      }
    }
  });
  // colortbl.sty:156-164: `\arrayrulecolor` stores `\color[model]{colour}` in `\CT@arc@`, evaluated as each rule is
  // drawn; its argument runs to the first `{` and takes that group, so `\arrayrulecolor\hhline{---~~~}` takes the
  // `\hhline` and its spec, as pdflatex does (1910.02206; Perl's `[]{}` left the spec a cell, KNOWN_PERL_ERRORS #889;
  // guard `perfect_kernel_batch69a::arrayrulecolor_reads_to_the_brace`). Between rows it is `\noalign` material.
  // `\doublerulesepcolor` is stored alike, unrendered (a border has no colour for the gap of `||`).
  RawTeX!(
    r"\def\arrayrulecolor#1#{\CT@arc{#1}}\def\CT@arc#1#2{\lx@hidden@noalign{\gdef\CT@arc@{\color#1{#2}}}}
\def\doublerulesepcolor#1#{\CT@drs{#1}}\def\CT@drs#1#2{\lx@hidden@noalign{\gdef\CT@drsc@{\color#1{#2}}}}"
  );
  // colortbl.sty:166-192 draws `\hline` and `\cline` as `{\CT@arc@ <rule>}`: the colour `\CT@arc@` gives is the
  // rule's border colour (`alignment::RULE_COLOR`, local to the rule's `\noalign`), the default black none.
  // Beyond Perl (a no-op, colortbl.sty.ltxml:85): OD #1025 (#773).
  DefPrimitive!("\\lx@CT@arc@draw", {
    if let Some(color) = arc_color(&T_CS!("\\CT@arc@"))? {
      assign_value(
        alignment::RULE_COLOR,
        Stored::String(pin(&color)),
        Some(Scope::Local),
      );
    }
  });
  RawTeX!(
    r"\let\lx@CT@hline\@@alignment@hline \def\@@alignment@hline{\lx@CT@arc@draw\lx@CT@hline}
\let\lx@CT@cline\lx@cline \def\lx@cline{\lx@CT@arc@draw\lx@CT@cline}"
  );
  // colortbl.sty:166 `\def\@arrayrule{\@addtopreamble{{\CT@arc@\vline}}}`: only a `|` takes the rule colour, `\xdef`ed
  // into the preamble (array.sty:54) as it is built, a `\multicolumn`'s too; an unset `\CT@arc@` (`\relax`) stays,
  // read as the rule is drawn. A `!{\vrule}` or a typed `\vline` keeps the default ink.
  DefColumnType!("|", {
    let mut rule = vec![T_CS!("\\vrule")];
    rule.extend(rule_paint());
    with_building_template(|template| template.add_between_column(rule));
  });
  // The `|` rule is the template's own `\vrule`, so a cell's reversion trims it (`tex_tables.rs` `trim_column_template`);
  // the token after it sets its colour as `border_color`, which the cell's border takes (`extract_alignment_column`).
  DefPrimitive!("\\lx@CT@paint Token", sub[(arc)] {
    paint_rule(&arc)
  });
  DefPrimitive!("\\lx@CT@paint@live", sub[_args] {
    paint_rule(&T_CS!("\\CT@arc@"))
  });
  alignment::declare_column_rule_token("\\lx@CT@paint");
  alignment::declare_column_rule_token("\\lx@CT@paint@live");

  xcolor_sty::define_row_colors()?;

  // Perl L93: \minrowclearance
  DefRegister!("\\minrowclearance", Dimension::new(0));
  // colortbl.sty:269-275: the count `\rownum` that `\rowcolors` steps, `\c@rownum` the same register, and `\therownum`
  // (colortbl-DE prints it). The xcolor binding's `\rownum` (Perl xcolor.sty.ltxml:744, the alignment's row number) is
  // no definition of xcolor.sty, so it gives way to the count here: `\c@rownum` is a count whatever loaded first, as
  // tabularray's `\int_zero_new:N \c@rownum` and `\int_set:Nn` need (`\usepackage[table]{xcolor}` before tabularray:
  // 2601.01074, 2409.12172). Under `\rowcolors` the xcolor binding's row hook steps the count (colortbl.sty:261).
  if let (Some(rownum), Some(perl)) = (
    lookup_definition(&T_CS!("\\rownum"))?,
    lookup_definition(&T_CS!("\\lx@xcolor@rownum"))?,
  ) && Rc::ptr_eq(&rownum, &perl)
  {
    RawTeX!(r"\let\rownum\@undefined");
  }
  RawTeX!(
    r"\@ifundefined{rownum}{\@ifundefined{c@rownum}{\newcount\rownum\let\c@rownum\rownum}{\let\rownum\c@rownum}}%
{\let\c@rownum\rownum}
\providecommand\therownum{\arabic{rownum}}"
  );
});

/// `\CT@row@color`, a `Font` holding its background (Perl's `tabular_row_color`), and what it was as the innermost
/// table began.
const ROW_COLOR: &str = "tabular_row_color";
const OUTER_ROW_COLOR: &str = "tabular_row_color_outer";

/// Sets or empties the row colour, globally as colortbl.sty:213-216 and :265 do.
pub(crate) fn set_row_color(color: Option<Color>) {
  let value = color.map_or(Stored::None, |bg| {
    Stored::Font(Rc::new(Font {
      bg: Some(bg),
      ..Font::default()
    }))
  });
  assign_value(ROW_COLOR, value, Some(Scope::Global));
}

/// The row colour, unless it is that of the outer row whose cell holds this table: the outer row shows it.
pub(crate) fn own_row_color() -> Option<Color> {
  let color = |key: &str| match lookup_value(key) {
    Some(Stored::Font(font)) => font.get_background().copied(),
    _ => None,
  };
  let own = color(ROW_COLOR);
  if own == color(OUTER_ROW_COLOR) {
    None
  } else {
    own
  }
}

/// Is this table in a cell of another, whose `\CT@everycr{}` (colortbl.sty:35) its rows run?
pub(crate) fn in_outer_cell() -> bool { lookup_bool("tabular_row_colors_cell") }

/// Does the end of a row end its colour? The `\everycr` that does (colortbl.sty:118) is empty in a cell, and that of
/// `\rowcolors` does nothing under `\hiderowcolors` (:248-258): there one `\rowcolor` paints the rows after it too.
fn rows_end_the_row_color() -> Result<bool> {
  Ok(
    !in_outer_cell()
      && (lookup_value("tabular_row_color_first").is_none()
        || if_condition(&T_CS!("\\if@rowcolors"))?.unwrap_or(true)),
  )
}

/// The tokens that paint the column rule a template has just drawn in `\CT@arc@`'s colour: `\lx@CT@paint` and the
/// colour frozen as the preamble is read, or `\lx@CT@paint@live` when `\CT@arc@` is unset (arydshln's `:` too).
pub fn rule_paint() -> Vec<Token> {
  let arc = T_CS!("\\CT@arc@");
  if arc.defined_as(&T_RELAX!()) {
    vec![T_CS!("\\lx@CT@paint@live")]
  } else {
    vec![T_CS!("\\lx@CT@paint"), frozen_arc(&arc)]
  }
}

/// The global copy of `arc`'s colour a preamble freezes (array.sty:54 `\xdef`), one per distinct body.
fn frozen_arc(arc: &Token) -> Token {
  let body = match lookup_meaning(arc) {
    Some(Stored::Expandable(defn)) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => Some(body.to_string()),
      _ => None,
    },
    _ => None,
  };
  let key = body.map(|body| s!("lx@CT@arc@frozen@{body}"));
  if let Some(Stored::Token(frozen)) = key.as_deref().and_then(lookup_value) {
    return frozen;
  }
  let n = lookup_int("lx@CT@arc@frozen") + 1;
  assign_value("lx@CT@arc@frozen", n, Some(Scope::Global));
  let frozen = T_CS!(s!("\\lx@CT@arc@{n}"));
  let_i(&frozen, arc, Some(Scope::Global));
  alignment::declare_column_rule_token(&frozen.to_string());
  if let Some(key) = key {
    assign_value(&key, Stored::Token(frozen), Some(Scope::Global));
  }
  frozen
}

/// Gives the rule just drawn, the current list's last box, the colour `arc` gives as its `border_color`.
/// Relies on the `|` template putting this token right after its own `\vrule` (`\vrule\lx@CT@paint…`): it reads only the last box.
fn paint_rule(arc: &Token) -> Result<Vec<Digested>> {
  if let Some(color) = arc_color(arc)?
    && let Some(mut rule) = pop_box_list()
  {
    if rule.get_property_bool("isVerticalRule") {
      rule.set_property("border_color", Stored::String(pin(&color)));
    }
    push_box_list(rule);
  }
  Ok(Vec::new())
}

/// The colour `arc` gives (colortbl.sty:161-192 `\CT@arc@`, or a preamble's frozen copy); black and `\relax` none.
fn arc_color(arc: &Token) -> Result<Option<String>> {
  if arc.defined_as(&T_RELAX!()) {
    return Ok(None);
  }
  bgroup();
  digest(Tokens!(*arc))?;
  let color = lookup_font()
    .and_then(|font| font.color)
    .map(|color| color.to_attribute())
    .filter(|color| *color != common::color::BLACK.to_attribute());
  egroup()?;
  Ok(color)
}
