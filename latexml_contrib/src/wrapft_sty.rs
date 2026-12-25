//! wrapft.sty (TeX Live's ptptex) gives wrapfig a centred figure, `\begin{wrapfigure}{c}`, by rewriting its `\WF@rapt` and
//! `\endwrapfigure`. wrapfig's binding sets a `{c}` figure in its place already, so the package's two lengths are all that
//! is left (cond-mat0407396, cond-mat0504692, hep-ex0305048, hep-ex0305110, cond-mat9903448).
use latexml_package::prelude::*;

LoadDefinitions!({
  RequirePackage!("wrapfig");
  RawTeX!(r"\newdimen\WFcolsep \newdimen\WFtextsep \WFcolsep=1.6\columnsep \WFtextsep=\intextsep");
});
