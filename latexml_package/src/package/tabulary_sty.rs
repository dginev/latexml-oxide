use crate::{engine::tex_tables::restore_dollar_outside_alignment, prelude::*};

/// Like l, c, r, j, but set like p without an explicit width. The paragraph box's `\parindent\z@` is `\@startpbox`'s
/// `\@arrayparboxrestore` (latex.ltx:16278).
fn add_tabulary_column(align: Align) {
  with_building_template(|template| {
    template.add_column(Cell {
      before: Some(Tokens!(
        T_CS!("\\vtop"),
        T_BEGIN!(),
        T_CS!("\\lx@restore@interline"),
        T_CS!("\\parindent"),
        T_CS!("\\z@")
      )),
      after: Some(Tokens!(T_END!())),
      align: Some(align),
      takes_stated_width: true,
      ..Cell::default()
    })
  });
}

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: tabulary.sty.ltxml
  RequirePackage!("array");

  // \tabulary{Dimension}[]{} — Perl L22/L24 both carry `locked => 1`,
  // which keeps user-level \renewcommand or a later package's
  // redefinition from replacing the tabulary→alignment trampoline
  // (the raw tabulary.sty itself does this; the Perl lock prevents us
  // from losing the binding when the raw sty is loaded alongside).
  DefMacro!("\\tabulary{}[]{}",
    "\\let\\verb\\TX@verb\\lx@tabulary@columns\\@tabular@bindings{#3}[vattach=#2,column_width=#1]\\@@tabulary{#1}[#2]{#3}\\lx@begin@alignment",
    locked => true);
  // tabulary.sty:62 lets `\verb` to its own copy (:443-448) of tabularx's `\TX@verb`, which ends at its delimiter as it
  // stands, over a line end too; tabularx's stays when it is loaded.
  if !is_defined("\\TX@verb") {
    DefMacro!("\\TX@verb", {
      let verb = engine::latex_constructs::read_verb_invocation(true)?;
      Ok(verb.map_or_else(Tokens::default, |verb| {
        let (open, close) = (T_CS!("\\lx@hidden@bgroup"), T_CS!("\\verb@egroup"));
        Tokens::new([vec![open], verb, vec![close]].concat())
      }))
    });
  }
  DefMacro!("\\endtabulary",
    "\\lx@end@alignment\\@end@tabulary",
    locked => true);
  DefPrimitive!(T_CS!("\\@end@tabulary"), None, {
    egroup()?;
    restore_dollar_outside_alignment();
  });
  DefConstructor!("\\@@tabulary{Dimension} OptionalPosition Undigested DigestedBody",
    "#4",
    reversion => "\\begin{tabulary}{#1}[#2]{#3}#4\\end{tabulary}",
    sizer => "#4",
    before_digest => { bgroup(); },
    mode => "restricted_horizontal");

  // tabulary.sty:244-285 reads `L`, `C`, `R` and `J` where no `\newcolumntype` has rewritten the letter (array.sty's
  // `\@mkpream`): an author's own column stands, inside `{tabulary}` and outside (2107.00400, 2503.09572, 1807.07984,
  // 2004.01997, 2106.13878). Perl's four are global (tabulary.sty.ltxml:41-60; KNOWN_PERL_ERRORS #1563).
  DefMacro!("\\lx@tabulary@column@L", { add_tabulary_column(Align::Left); });
  DefMacro!("\\lx@tabulary@column@C", { add_tabulary_column(Align::Center); });
  DefMacro!("\\lx@tabulary@column@R", { add_tabulary_column(Align::Right); });
  DefMacro!("\\lx@tabulary@column@J", { add_tabulary_column(Align::Justify); });
  DefPrimitive!("\\lx@tabulary@columns", {
    for letter in ["L", "C", "R", "J"] {
      let column = T_CS!(s!("\\NC@rewrite@{letter}"));
      if !has_meaning(&column) || x_equals(&column, &T_CS!(s!("\\lx@IEEE@column@{letter}"))) {
        let_i(&column, &T_CS!(s!("\\lx@tabulary@column@{letter}")), None);
      }
    }
  });

  // stub in for macros that try to redefine it.
  DefMacro!("\\TY@tabular", "\\relax");
  // tabulary.sty:96-104, which sphinxlatextables.sty:229-231 takes apart by its `\def\multicolumn`: text to patch, never
  // run here (2208.14314). Perl's binding has none (KNOWN_PERL_ERRORS #1741).
  RawTeX!(r"\def\TY@tab{%
  \setbox\z@\hbox\bgroup
  \let\[$\let\]$%
  \let\equation$\let\endequation$%
    \col@sep\tabcolsep
    \let\d@llarbegin\begingroup\let\d@llarend\endgroup
    \let\@mkpream\TY@mkpream
      \def\multicolumn##1##2##3{\multispan##1\relax}%
    \CT@start\TY@tabarray}");

  // tabulary.sty L57-58 documents \tymin / \tymax as the min/max
  // column-width dimens used by the algorithm. Papers configure them
  // before `\begin{tabulary}` (e.g. `\tymin=80pt`). Register as
  // Dimensions so author `\tymin=...` assignments don't error.
  // Witness 2311.07310.
  DefRegister!("\\tymin" => Dimension::new(0));
  DefRegister!("\\tymax" => Dimension::new(0));
});
