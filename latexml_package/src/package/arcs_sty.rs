use crate::prelude::*;

// arcs.sty: an arc over or under a text. `\over@under@arc` there tries sizes until a glyph is as wide as the text
// (1108.3676, 1405.0481, 1405.7665, 1610.02881, 1809.00116, 1612.08619, 2512.14434); a stretched accent needs no trial.
LoadDefinitions!({
  RequirePackage!("relsize");
  RawTeX!(
    r"\newcommand{\overarc}[2][1]{\over@under@arc{#1}{#2}\z@}
\newcommand{\underarc}[2][1]{\over@under@arc{#1}{#2}\@ne}
\newcommand{\over@under@arc}[3]{\leavevmode
  \ifnum#3=\z@\expandafter\lx@overarc\else\expandafter\lx@underarc\fi{#2}}
\def\lx@overarc#1{\ensuremath{\lx@overarc@accent{\hbox{#1}}}}
\def\lx@underarc#1{\ensuremath{\lx@underarc@accent{\hbox{#1}}}}"
  );
  // The argument is an `\hbox` in a formula too, as in arcs.sty. The factor of the arc's length has no counterpart.
  DefMath!("\\lx@overarc@accent Digested", "\u{23DC}", operator_role => "OVERACCENT", alias => "\\overarc");
  DefMath!("\\lx@underarc@accent Digested", "\u{23DD}", operator_role => "UNDERACCENT", alias => "\\underarc");
});
