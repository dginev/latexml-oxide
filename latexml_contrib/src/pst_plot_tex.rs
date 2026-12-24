//! pst-plot.tex: PSTricks function and data plots (no Perl binding), read raw by pst-plot.sty, pst-3dplot, pstricks-add and a
//! document's own `\input`. The curves, an axis's ticks and the frame of `axesstyle=frame` are PostScript and are not drawn
//! (row PSAXESRAW); the axes, their labels and their titles are. pst-3dplot calls its internals (0810.5303, 1607.01688).
use latexml_package::prelude::*;

LoadDefinitions!({
  InputDefinitions!("pst-plot", extension => Some(Cow::Borrowed("tex")), noltxml => true);

  // An axis's labels (pst-plot.tex:2467-2560): the raw file spaces them by glue in boxes of no size, which a page sets one
  // under the other; here each stands at the place that glue gives it.
  RawTeX!(
    r"\def\pst@@hlabels{\ifshoworigin\lx@pst@hlabel\z@\psk@Ox\fi
  \mmultido{\nA=\psk@Ox+\psk@Dx,\dA=\z@+\pst@dimb}{\pst@cnta}{\lx@pst@unlesszero{\lx@pst@hlabel\dA\nA}}}
\def\pst@@vlabels{\ifshoworigin\lx@pst@vlabel\z@\psk@Oy\fi
  \mmultido{\nA=\psk@Oy+\psk@Dy,\dA=\z@+\pst@dima}{\pst@cnta}{\lx@pst@unlesszero{\lx@pst@vlabel\dA\nA}}}
\def\lx@pst@unlesszero#1{\ifdim\nA pt=\z@\ifshoworigin#1\fi\else#1\fi}
\def\lx@pst@hlabel#1#2{\setbox\z@\hbox{\expandafter\pst@@@hlabel\expandafter{#2}}%
  \rput(\the\dimexpr#1-.5\wd\z@+\psk@xlabelOffset pt\relax,\the\dimexpr\ifcase\psk@xlabelPos
    \pst@xticksizeA-\psxlabelsep\or\pslabelsep+1ex\or\pst@xticksizeB+\psxlabelsep+1ex\fi-\ht\z@\relax)%
    {\expandafter\pst@@@hlabel\expandafter{#2}}}
\def\lx@pst@vlabel#1#2{\setbox\z@\hbox{\expandafter\pst@@@vlabel\expandafter{#2}}%
  \rput(\the\dimexpr\ifcase\psk@ylabelPos\pst@yticksizeA-\psylabelsep-\wd\z@\or.5\psylabelsep-.5\wd\z@\or
    \pst@yticksizeB+\psylabelsep\fi\relax,\the\dimexpr#1+\psk@ylabelOffset pt-.5\ht\z@+.5\dp\z@\relax)%
    {\expandafter\pst@@@vlabel\expandafter{#2}}}"
  );
});
