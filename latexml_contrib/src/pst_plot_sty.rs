//! `pst-plot.sty`: PSTricks function and data plots. The raw package, whose `\input{pst-plot.tex}` meets our binding of that
//! file (pst_plot_tex.rs). It loads pstricks, pst-xkey and multido (pst-plot.sty:29-31), whose `\multido` a paper uses with
//! no `\usepackage` of its own (0711.2399); a paper's old wrapper, one `\input` line, does not (math0408349). Guard
//! `perfect_kernel_batch78m::pst_plot_loads_multido`.
use latexml_package::prelude::*;

LoadDefinitions!({
  RequirePackage!("pstricks");
  InputDefinitions!("pst-plot", extension => Some(Cow::Borrowed("sty")), noltxml => true);
});
