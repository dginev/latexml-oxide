use crate::{engine::tex_tables::restore_dollar_outside_alignment, prelude::*};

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
    "\\@tabular@bindings{#3}[vattach=#2,width=#1]\\@@tabulary{#1}[#2]{#3}\\lx@begin@alignment",
    locked => true);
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
    before_digest => { bgroup(); },
    mode => "restricted_horizontal");

  // Like l,c,r,j, but set like p w/o explicit width... The paragraph box's `\parindent\z@` (tabulary.sty's p column,
  // `\@startpbox`'s `\@arrayparboxrestore`, latex.ltx:16278).
  DefColumnType!("L", {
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
        align: Some(Align::Left),
        ..Cell::default()
      })
    });
  });
  DefColumnType!("C", {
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
        align: Some(Align::Center),
        ..Cell::default()
      })
    });
  });
  DefColumnType!("R", {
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
        align: Some(Align::Right),
        ..Cell::default()
      })
    });
  });
  DefColumnType!("J", {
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
        align: Some(Align::Justify),
        ..Cell::default()
      })
    });
  });

  // stub in for macros that try to redefine it.
  DefMacro!("\\TY@tabular", "\\relax");

  // tabulary.sty L57-58 documents \tymin / \tymax as the min/max
  // column-width dimens used by the algorithm. Papers configure them
  // before `\begin{tabulary}` (e.g. `\tymin=80pt`). Register as
  // Dimensions so author `\tymin=...` assignments don't error.
  // Witness 2311.07310.
  DefRegister!("\\tymin" => Dimension::new(0));
  DefRegister!("\\tymax" => Dimension::new(0));
});
