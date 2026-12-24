//! pst-node.sty: the raw package, whose `\input{pst-node.tex}` meets our binding of that file (pst_node_tex.rs).
//! Perl: pst-node.sty.ltxml (557 lines) draws the connections; ours draw nothing yet (row PSTNODRAW).
use crate::prelude::*;

LoadDefinitions!({
  RequirePackage!("pstricks");
  InputDefinitions!("pst-node", extension => Some(Cow::Borrowed("sty")), noltxml => true);
});
