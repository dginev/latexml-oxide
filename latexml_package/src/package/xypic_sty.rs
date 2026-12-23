use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  DeclareOption!(None, {
    Digest!("\\PassOptionsToPackage{\\CurrentOption}{xy}")?;
  });
  ProcessOptions!();
  // xypic.sty is `\input{xy.sty}\xyoption{v2}`: LaTeX has not loaded package xy, so a later
  // `\usepackage[cmtip,all,2cell]{xy}` runs its options (1112.3840, 1203.5071; `[all,tips]`, 2311.05789). Perl's
  // `RequirePackage('xy', options => ['v2'])` (xypic.sty.ltxml:24) counts it as loaded and drops them.
  let xy_loaded = file_loaded("xy.sty");
  RequirePackage!("xy");
  Digest!("\\xyoption{v2}")?;
  if !xy_loaded {
    mark_unloaded("xy.sty");
  }
});
