use crate::prelude::*;

/// A page package's own file on TeX's page (as geometry's: `geometry_sty.rs`), its lines the class's size's; in one
/// column the flow keeps the class's width (OXIDIZED_DESIGN_DIVERGENCES #99). Without the file the page is not known.
pub(crate) fn read_page_file(name: &'static str) -> Result<()> {
  if find_file(&s!("{name}.sty"), None).is_none() {
    declare_page_unknown();
    return Ok(());
  }
  geometry_sty::install_svg_page()?;
  RawTeX!(
    r"\lx@page@open\edef\lx@page@leading{\the\baselineskip}\@ifundefined{lx@size@file@leading}{}{\baselineskip\lx@size@file@leading\relax}"
  );
  InputDefinitions!(name, noltxml => true, extension => Some(Cow::Borrowed("sty")), handleoptions => true);
  RawTeX!(r"\baselineskip\lx@page@leading\relax\lx@page@close");
  Ok(())
}

#[rustfmt::skip]
LoadDefinitions!({
  // Perl's a4.sty.ltxml defines the two names and sets no page (1003.5820's Figure 8, 0.95 of the line).
  def_macro_noop("\\WideMargins")?;
  DefRegister!("\\ExtraWidth" => Dimension::new(0));
  read_page_file("a4")?;
  // a4.sty:89-130: a preamble command that narrows the page.
  RawTeX!(r"\let\lx@Afour@WideMargins\WideMargins\def\WideMargins{\lx@page@open\lx@Afour@WideMargins\lx@page@close\let\WideMargins\relax}");
});
