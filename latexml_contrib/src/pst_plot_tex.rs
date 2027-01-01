//! pst-plot.tex: PSTricks function and data plots (no Perl binding), read raw by pst-plot.sty, pst-3dplot, pstricks-add and a
//! document's own `\input`. The curves, an axis's ticks and the frame of `axesstyle=frame` are PostScript and are not drawn
//! (row PSAXESRAW); the axes, their labels and their titles are. pst-3dplot calls its internals (0810.5303, 1607.01688).
use latexml_package::prelude::*;

LoadDefinitions!({
  InputDefinitions!("pst-plot", extension => Some(Cow::Borrowed("tex")), noltxml => true);

  // An axis's labels (pst-plot.tex:2467-2560, pst-plot97.tex:583-637): the raw file spaces them by glue in boxes of no size,
  // which a page sets one under the other; here each stands at the place that glue gives it. A paper's own copy of 1997
  // to v1.04 (math0402430, quant-ph0203105) has no `\psk@xlabelOffset`: the axis's sign says the side, each 0 is printed.
  RawTeX!(
    r"\ifdefined\psk@xlabelOffset
\def\pst@@hlabels{\ifshoworigin\lx@pst@hlabel\z@\psk@Ox\fi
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
    {\expandafter\pst@@@vlabel\expandafter{#2}}}
\else
\def\pst@@hlabels{\setbox\z@\hbox{\ifshoworigin\pshlabel{\psk@Ox}\fi
    \mmultido{\nA=\psk@Ox+\psk@Dx}{\pst@cnta}{\pshlabel{\nA}}}%
  \edef\lx@pst@baseline{\the\dimexpr\ifdim\pst@dimd>\z@-\pslabelsep-\ht\z@\else\pslabelsep+\dp\z@\fi\relax}%
  \ifshoworigin\lx@pst@hlabel\z@\psk@Ox\fi
  \mmultido{\nA=\psk@Ox+\psk@Dx,\dA=\z@+\pst@dimb}{\pst@cnta}{\lx@pst@unsignedzero{\lx@pst@hlabel\dA}}}
\def\pst@@vlabels{\ifshoworigin\lx@pst@vlabel\z@\psk@Oy\fi
  \mmultido{\nA=\psk@Oy+\psk@Dy,\dA=\z@+\pst@dima}{\pst@cnta}{\lx@pst@unsignedzero{\lx@pst@vlabel\dA}}}
\def\lx@pst@unsignedzero#1{\ifx\nA\pst@minusZero#10\else#1\nA\fi}
\def\lx@pst@hlabel#1#2{\setbox\z@\hbox{\expandafter\pshlabel\expandafter{#2}}%
  \rput(\the\dimexpr#1-.5\wd\z@\relax,\lx@pst@baseline){\expandafter\pshlabel\expandafter{#2}}}
\def\lx@pst@vlabel#1#2{\setbox\z@\hbox{\expandafter\psvlabel\expandafter{#2}}%
  \rput(\the\dimexpr\ifdim\pst@dimc>\z@-\pslabelsep-\wd\z@\else\pslabelsep\fi\relax,\the\dimexpr#1-.5\ht\z@+.5\dp\z@\relax)%
    {\expandafter\psvlabel\expandafter{#2}}}
\fi"
  );
});
