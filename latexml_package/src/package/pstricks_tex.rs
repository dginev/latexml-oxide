use crate::prelude::*;
LoadDefinitions!({
  // Perl pstricks.tex.ltxml (post-#2777 / fdc8bf91):
  //   InputDefinitions('pstricks', type => 'tex', noltxml => 1);
  //   RequirePackage('pstricks_support');
  //
  // Load raw pstricks.tex so its internal registers (\pst@dima, etc.),
  // utility macros (\pstheader, \pst@number, etc.), and key-value handlers
  // are available for downstream raw packages (pst-3d.tex, pst-plot.tex,
  // pstricks-add.tex, etc.).
  InputDefinitions!("pstricks", extension => Some("tex".into()), noltxml => true);
  // The overlay's colours are color.sty's (`\definecolor`, `\color`). pstricks.sty loads a colour package itself, a
  // direct `\input pstricks` does not: the package is borrowed, so the document's own `\usepackage[…]{color}` or
  // `\newcommand{\textcolor}` counts.
  if !package_loaded("xcolor") {
    require_package_borrowed("color")?;
  }
  // Then the SVG overlay for cases where pstricks.tex was used directly.
  RequirePackage!("pstricks_support");
});
