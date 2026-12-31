use crate::prelude::*;

LoadDefinitions!({
  // thm-patch, thm-kv, thm-autoref and thm-listof are thmtools' own files (thmtools.sty:47-49), which its binding
  // stands in for. Named before it (or without it), the raw file's `\newtheorem` wrapper (thm-patch.sty:66-69) was
  // saved by the binding as `\thmt@original@newtheorem`, the name the wrapper calls: a loop (2611.12358, 2609.21615).
  RequirePackage!("thmtools");
});
