//! els-mrw.cls (Elsevier Major Reference Works, one article of an encyclopedia; not in TeX Live), read raw. The article's
//! title is its `\chapter` (els-mrw.cls:106-129 stores it, `\maketitle` prints it, :195-203), so read raw the document had
//! no title, or its first section's, and no institutes (2406.02071, 2403.00157, 2404.01560, 2407.16113, 2502.17680).
use latexml_package::{
  prelude::*,
  shipped_class::{RawRead, read_raw},
};

const ELS_MRW: RawRead = RawRead {
  shipped: true,
  ..RawRead::new("els-mrw", "cls")
};

LoadDefinitions!({
  if !read_raw(&ELS_MRW)? {
    return Ok(());
  }
  // - `\chapter[short]{title}`, `\chapter*{title}`; a `\footnote` typed after it (2502.18025) is the title's note.
  // - `\author[1,2]{…}` prints the letters of the `\address[n]`s it names (:257-267, :305-315): the number is the label;
  //   under names with no number, an address is theirs all.
  // - `\@makechapterhead` (:144-172) prints the copyright line and `\articletag`'s under the addresses; copies without
  //   the first have no `\articlecopyright` (2605.19019, 2606.12098).
  RawTeX!(
    r"\def\chapter{\@ifstar{\lx@mrw@title}{\lx@mrw@title}}
\newcommand\lx@mrw@title[2][]{\gdef\@chaptertitle{#2}%
  \@ifnextchar\footnote{\lx@mrw@title@note{#2}}{\lx@add@title{#2}}}
\long\def\lx@mrw@title@note#1\footnote{\@ifnextchar[{\lx@mrw@title@noted{#1}}{\lx@mrw@title@noted{#1}[]}}
\long\def\lx@mrw@title@noted#1[#2]#3{\lx@add@title{#1\thanks{#3}}}
\def\author{\@ifstar{\lx@mrw@author}{\lx@mrw@author}}
\let\lx@mrw@ifkeyed\@secondoftwo
\newcommand\lx@mrw@author[2][]{\if\relax\detokenize{#1}\relax\else\let\lx@mrw@ifkeyed\@firstoftwo\fi
  \lx@add@creator[role=author,annotations={#1}]{#2}}
\def\address{\@ifstar{\lx@mrw@address}{\lx@mrw@address}}
\newcommand\lx@mrw@address[2][]{\lx@mrw@ifkeyed
  {\lx@add@contact[role=affiliation,label={#1}]{#2}}{\lx@add@affiliation[annotate=run]{#2}}}
\def\articletag#1{\lx@add@pubnote[role=articletag,name={}]{#1}}
\let\lx@mrw@maketitle\maketitle
\def\maketitle{\ifdefined\articlecopyright\lx@add@date[role=copyright,name={}]{\articlecopyright}\fi\lx@mrw@maketitle}"
  );
  // (all else its `\maketitle` prints is the table of contents of the copies that have one: 2501.12713, 2502.18025)
  DefMacro!(
    "\\lx@dropped@maketitle",
    "\\setcounter{footnote}{0}\\gdef\\thefootnote{\\arabic{footnote}}\\ifdefined\\Minitableofcontents\\Minitableofcontents\\fi"
  );
});
