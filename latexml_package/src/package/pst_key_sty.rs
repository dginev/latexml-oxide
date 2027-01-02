//! pst-key: the 1998 key parser of PSTricks (David Carlisle's keyval), for the pstricks of its time. Today's pstricks takes
//! its keys through pst-xkey.tex:60-63, which the raw file would replace: every option list fails (0812.1376; OD 1652).
//! Perl has no binding: `\usepackage{pst-key}` is a missing file, `\input pst-key` reads the raw file and errs.
use crate::prelude::*;

LoadDefinitions!({
  // pst-key.sty:2-4
  RequirePackage!("pstricks");
  InputDefinitions!("pst-key", extension => Some(Cow::Borrowed("tex")));
});

/// pst-key.tex. Beside pst-xkey what stays of it is its rule for the family `psset`, whose keys are `\psset@<key>`: xkeyval's
/// prefix `psset` with no family, which `\psset` reads too (cond-mat0103307's pst-feyn.tex). Without pst-xkey (no pstricks
/// yet, or a paper's own old one) the file is the parser it was written to be.
pub fn load_tex_definitions() -> Result<()> {
  if lookup_meaning(&T_CS!("\\pst@famlist")).is_none() {
    InputDefinitions!("pst-key", extension => Some(Cow::Borrowed("tex")), noltxml => true);
    return Ok(());
  }
  RawTeX!(
    r"\def\lx@pstkey@psset{psset}
\def\lx@pstkey@family#1#2#3{\def\lx@pstkey@name{#3}\ifx\lx@pstkey@name\lx@pstkey@psset\expandafter\@firstoftwo\else
  \expandafter\@secondoftwo\fi{#1}{#2{#3}}}
\def\lx@pstkey@define{\@ifnextchar\bgroup
  {\lx@pstkey@family{\lx@pstkey@define@key[psset]{}}\lx@pstkey@define@key}\lx@pstkey@define@key}
\def\lx@pstkey@set{\@ifnextchar\bgroup{\lx@pstkey@family\psset\lx@pstkey@setkeys}\lx@pstkey@setkeys}
\ifx\define@key\lx@pstkey@define\else\let\lx@pstkey@define@key\define@key\let\define@key\lx@pstkey@define\fi
\ifx\setkeys\lx@pstkey@set\else\let\lx@pstkey@setkeys\setkeys\let\setkeys\lx@pstkey@set\fi"
  );
  Ok(())
}
