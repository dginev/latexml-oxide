//! colortab.sty: the LaTeX wrapper of colortab.tex (`colortab_tex.rs`), with the packages it loads (:2-3, :6).
use latexml_package::prelude::*;

LoadDefinitions!({
  RequirePackage!("pstricks");
  RequirePackage!("fancybox");
  InputDefinitions!("colortab", extension => Some(Cow::Borrowed("tex")));
});
