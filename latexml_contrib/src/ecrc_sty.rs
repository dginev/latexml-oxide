//! ecrc.sty (Elsevier's journal-head style for elsarticle, v1.0 2009/09/21, v1.2a 2011/05/07): a stub of its setters,
//! as it is in no TeX Live; a shipped copy is read alone. A paper that loads it ships its copy or none (1208.6246,
//! 1301.6504, 1309.6684, 1403.1976, 1611.05638, 2003.04565 ship none). A copy the paper ships is read in the
//! binding's place, as TeX reads it, and as the loader reads a raw package (1207.6920, 1601.00466). Otherwise the
//! binding states the document's setters as ecrc.sty defines them, each storing its argument for the page head, the
//! logo box or `\MaketitleBox`, which LaTeXML does not typeset. What the title page prints is kept as the elsart
//! family's frontmatter: `\dochead`'s line above the title (1807.05213, 2004.06408) and v1.2a's `\CopyrightLine`,
//! which ends the abstract (1309.6684, 1411.2692, 2202.07115).
use latexml_package::{
  prelude::*,
  shipped_class::{input_shipped_package, shipped_file_text, stand_in_request},
};

LoadDefinitions!({
  // (as requested, a directory kept: `\usepackage{sty/ecrc}`; read as the loader reads a raw package, its stores then
  // the frontmatter's: `\copyrightyear` (1601.00466, 1704.05362, 2001.11110, 2002.05395, 1403.7289, 2012.10152))
  let request = stand_in_request()?;
  if !request.is_empty() && shipped_file_text(&request, "sty").is_some() {
    input_shipped_package()?;
    if IsDefined!(&T_CS!("\\dochead")) {
      keep_the_head_line()?;
    }
    return Ok(());
  }
  // ecrc.sty v1.0:67-71, 85, 90, 117-118; the page head's values
  RawTeX!(
    r"\let\@journalname\@empty
\def\journalname#1{\gdef\@journalname{#1}}
\let\@jid\@empty
\def\jid#1{\gdef\@jid{#1}}
\def\jnltitlelogo#1{\gdef\@jnltitlelogo{#1}}
\jnltitlelogo{Journal Logo}
\def\runauth#1{\gdef\@runauth{#1}}
\runauth{Author}"
  );
  // v1.0:79-81 and v1.2a:246-249 store what the elsart family's binding keeps as frontmatter (a volume pubnote, a
  // first-page note, a copyright date): both are done
  RawTeX!(
    r"\@ifundefined{volume}{\let\lx@ecrc@volume\@gobble}{\let\lx@ecrc@volume\volume}
\def\volume#1{\gdef\@vol{#1}\lx@ecrc@volume{#1}}
\@ifundefined{firstpage}{\let\lx@ecrc@firstpage\@gobble}{\let\lx@ecrc@firstpage\firstpage}
\def\firstpage#1{\gdef\@firstpage{#1}\setcounter{page}{#1}\lx@ecrc@firstpage{#1}}
\@ifundefined{copyrightyear}{\let\lx@ecrc@copyrightyear\@gobble}{\let\lx@ecrc@copyrightyear\copyrightyear}
\let\@copyrightyear\@empty
\def\copyrightyear#1{\gdef\@copyrightyear{#1}\if@copyrightline\lx@ecrc@recopyright{#1}\else
\lx@ecrc@copyrightyear{#1}\fi}
\let\@copyrightowner\@empty
\def\copyrightowner#1{\gdef\@copyrightowner{#1}}"
  );
  // v1.0:120-121 (v1.2a:168-169 sets `\large`)
  RawTeX!(
    r"\let\@dochead\@gobble
\def\dochead#1{\gdef\@dochead{\centering{\Large#1}}}"
  );
  keep_the_head_line()?;
  // v1.2a:244-266: the line `{abstract}` ends with, "<prefix> © <year> <text>", the year the last given before the
  // abstract ends (one given after it still rewrites the date: note ECRCUNPRINTED): the kernel's copyright
  // (Base_Utility.pool.ltxml:600), one with `\copyrightyear`'s, its name the words before the year
  RawTeX!(
    r"\newif\if@copyrightline\@copyrightlinefalse
\def\CopyrightLine{\@ifnextchar[{\@CopyrightLine}{\@CopyrightLine[]}}
\def\@CopyrightLine[#1]#2#3{\@copyrightlinetrue
  \gdef\@copyrightprefix{#1}\gdef\@copyrightyear{#2}\gdef\@copyrighttext{#3}%
  \gdef\@CopyrightLine{\par\vskip1pc\noindent\ifx\@copyrightprefix\@empty\relax\else\@copyrightprefix~\fi
    \textcopyright~\@copyrightyear~\@copyrighttext~}%
  \gdef\lx@ecrc@recopyright##1{\if\relax\detokenize{#1}\relax\lx@add@copyright{##1 #3}\else
    \lx@clear@frontmatter{ltx:date}[role=copyright]\lx@add@date[role=copyright,name={#1 © }]{##1 #3}\fi}%
  \lx@ecrc@recopyright{#2}}"
  );
});

/// `\dochead`'s line, which `\MaketitleBox` prints above the title (v1.0:146-154, v1.2a:197-205), is an article type, as
/// elsart_support_core's `\articletype`; the last call's, as the package's `\gdef` keeps (2001.11110, 1704.05362).
fn keep_the_head_line() -> Result<()> {
  RawTeX!(
    r"\let\lx@ecrc@dochead\dochead
\def\dochead#1{\lx@ecrc@dochead{#1}\lx@clear@frontmatter{ltx:pubnote}[role=type]%
  \if\relax\detokenize{#1}\relax\else\lx@add@pubnote[role=type,name={}]{#1}\fi}"
  );
  Ok(())
}
