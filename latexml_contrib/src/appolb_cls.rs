//! Binding for appolb.cls (Acta Physica Polonica B; not in TeX Live, and the papers that use it do not ship it, so
//! without a binding the class is OmniBus's; OXIDIZED_DESIGN_DIVERGENCES #719).
//!
//! 15 of the 17 sampled papers using the class do not ship it, so `\PACS` (appolb.cls:322, 2210.03396's v3.5 copy) was
//! undefined (13 papers of the int19 census: 0712.3606, 1007.2277, 1101.3125, 1108.2782, 1605.06550, nucl-th0308018,
//! physics0501160). As the bindings for absent journal styles (OD #493-496), the binding loads OmniBus, which serves
//! the class's frontmatter as before, and adds what the class defines that the papers use or its template invites:
//! `\PACS` as the pacs classification ("PACS numbers:"), `\received` as `\date`, `\eqsec` (:578-582, equations numbered
//! within sections), `\headtitle`/`\headauthor` (:299, :304) as running-head notes, the text abbreviations
//! `\ie`/`\eg`/`\cf`/`\etal`/`\ibid` (:1019-1033), `\e` (:1059) and `\lambdabar` (:1036-1048), and, as the binding
//! replaces a shipped copy, the class's other public commands as it defines them: `\preprint` (:278-282, with
//! `\ifPreprint`/`\prepNo`; a preprint note, made where `\maketitle` sets `\prepNo`, :399, so a `\preprint` after
//! `\maketitle` shows none), the `\volume`/`\No` counts and `\pageno` (:283-285), `\ifRedakcja` (:83), `\WERS` (:311),
//! `\anymode` (:1019), `\half`/`\Half` (:1053-1057), `\Tr` (:1061), `\Eq` (:1063), `\seteqprefix`/`\reseteqprefix`
//! (:1065-1066). The lettered-equation environments `{eqletters}`/`{eqlettarray}` (:627-648, :1096-1112) are not bound
//! (no paper uses them). The 2 papers that ship the class (0801.2427, cond-mat0205657) read it raw before with 0
//! errors; now the address is a contact and the PACS a classification, where the raw class set the address inside the
//! personname and the PACS as a paragraph (its empty "(Received )" line gone). It is a stand-in for the author's file
//! (latexml_core binding/author_files.rs `AUTHOR_FILE_STAND_INS`): `\IfFileExists{appolb.cls}` finds it only where the
//! paper ships it. Guards `perfect_kernel_batch71a::{appolb_pacs, appolb_running_heads_and_abbreviations,
//! appolb_class_commands}`. (OD #719)
use latexml_package::prelude::*;

LoadDefinitions!({
  // appolb.cls (v3.5, 2210.03396's copy) is a class of its own, not on article.cls: OmniBus serves its frontmatter
  // (`\title`, `\author`, `\address`, `\thanks`, `{abstract}`), as it did with no binding.
  LoadClass!("OmniBus");
  // appolb.cls:322 `\def\PACS#1{\par\noindent\strut\kern18pt{\PACSsize\rm PACS numbers: #1}\par}`, the classification
  // after the abstract (13 papers of the int19 census with `\PACS` undefined: 0712.3606, 1007.2277, 1101.3125,
  // 1108.2782, 1605.06550, nucl-th0308018, physics0501160); :321 `\received`, the date line.
  DefMacro!(
    "\\PACS{}",
    "\\lx@add@classification[scheme=pacs,name={PACS numbers: }]{#1}"
  );
  DefMacro!("\\received{}", "\\date{#1}");
  // appolb.cls:578-582 `\eqsec`, which the class's template invites ("uncomment this line to get equations numbered by
  // (sec.num)"): equations numbered within sections.
  RawTeX!(
    r"\def\eqsec{\def\theequation{\thesection.\@arabic\c@equation}\@addtoreset{equation}{section}}"
  );
  // appolb.cls:299, :304 `\headtitle`, `\headauthor`, the running head's title and authors (hep-ph0403117), as the
  // running-head notes of other journal bindings; :1019-1033 its text abbreviations (`\ie`: hep-ph0403117), each
  // followed by a space unless punctuation follows (`\comsp`); :1059 `\e`, the upright e.
  DefMacro!(
    "\\headtitle{}",
    "\\@add@frontmatter{ltx:note}[role=runningtitle]{#1}"
  );
  DefMacro!(
    "\\headauthor{}",
    "\\@add@frontmatter{ltx:note}[role=runningauthor]{#1}"
  );
  RawTeX!(
    r"\def\comsp{\@ifnextchar,\relax{\@ifnextchar\ \relax{\@ifnextchar:\relax{\@ifnextchar:\relax{\ }}}}}
\DeclareRobustCommand{\ie}{{\it i.e.}\comsp}\DeclareRobustCommand{\eg}{{\it e.g.}\comsp}
\DeclareRobustCommand{\cf}{{\it cf.}\comsp}\DeclareRobustCommand{\etal}{{\it et~al.}\comsp}
\DeclareRobustCommand{\ibid}{{\it ibid.}\comsp}"
  );
  DefMath!("\\e", "e", font => { shape => "upright" });
  // appolb.cls:1036-1048 `\lambdabar`, a barred lambda (U+019B, as newtxmath's).
  DefMath!("\\lambdabar", "\u{019B}", role => "ID");
  // The rest of the class's public commands, as the class defines them, since the binding also stands in for a copy a
  // paper ships (0801.2427, cond-mat0205657): :83 `\ifRedakcja` (the `reda` option's editorial mode, whose `redakcja`
  // package is the journal's own), :278-282 `\preprint` with its `\ifPreprint` and `\prepNo` (the preprint number the
  // title page sets in place of the journal heading, :399 `\ifPreprint…\prepNo` in `\@maketitle`; here a preprint note,
  // as revtex's `\preprint`, made where `\maketitle` sets it, so a `\preprint` after `\maketitle` shows none), :283-285 the
  // `\volume` and `\No` counts and `\pageno` (the journal heading's), :311 `\WERS`, :1019 `\anymode`, :1053-1057
  // `\half`/`\Half` (LaTeX's `\frac` form), :1061 `\Tr`, :1063 `\Eq`, :1065-1066 `\seteqprefix`/`\reseteqprefix`.
  // Guard `perfect_kernel_batch71a::appolb_class_commands`.
  RawTeX!(
    r"\newif\ifRedakcja \Redakcjafalse
\newif\ifPreprint \Preprintfalse
\def\prepNo{}
\long\def\preprint#1{\Preprinttrue\long\gdef\prepNo{#1}}
\def\lx@appolb@preprint{\ifPreprint\lx@add@pubnote[role=preprint,name={}]{\prepNo}\fi}
\newcount\volume \volume=0
\let\pageno=\c@page
\newcount\No \No=0
\let\WERS\MakeUppercase
\def\anymode#1{\ifmmode #1\else $#1$\fi}
\def\half{{\textstyle\frac12}}
\def\Half{\frac12}
\def\Tr{\mathop{\operator@font Tr}\nolimits}
\def\Eq#1{Eq. (\ref{#1})}
\def\seteqprefix#1{\renewcommand{\p@equation}{#1}}
\def\reseteqprefix#1{\setcounter{equation}{0}\renewcommand{\p@equation}{#1}}"
  );
  AddToMacro!("\\lx@maketitle@begin", "\\lx@appolb@preprint");
});
