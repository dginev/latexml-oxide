//! picins.sty (v3.0, 1992; not in TeX Live 2025): `\parpic` is bound as wrapfig's `{wrapfigure}`, a figure floated to
//! its side holding the picture and its `\piccaption` (the hanging is `\prevgraf` arithmetic). Witnesses math0606318,
//! 1202.1923, 1601.06956 (lpor2014.cls); a paper's own copy is read after it (`author_files.rs` stand-ins).
use crate::{
  engine::latex_constructs::{after_float, before_float},
  package::wrapfig_sty::{note_wrap_float_box, set_float_width_percent, set_wrap_float_in_place},
  prelude::*,
};

#[rustfmt::skip]
LoadDefinitions!({
  // The settings the user layer stores; `\picchangemode` swaps sides on even pages only, so the side stays as given.
  RawTeX!(r"\newdimen\d@pichskip \d@pichskip=1em
\newdimen\d@shad \d@shad=4pt
\newdimen\d@dash \d@dash=4pt
\newdimen\d@boxl \d@boxl=10pt
\newcount\c@piccaption
\newcount\c@piccaptionpos \c@piccaptionpos=1
\newcount\@changemode
\def\pichskip#1{\d@pichskip #1\relax}
\def\shadowthickness#1{\d@shad #1\relax}
\def\dashlength#1{\d@dash #1\relax}
\def\boxlength#1{\d@boxl #1\relax}
\def\picchangemode{\@changemode=1 }
\def\nopicchangemode{\@changemode=0 }
\def\piccaptionoutside{\c@piccaptionpos=1 }
\def\piccaptioninside{\c@piccaptionpos=2 }
\def\piccaptionside{\c@piccaptionpos=3 }
\def\piccaptiontopside{\c@piccaptionpos=4 }");
  // picins.sty sets `\@captype` to `figure` for good: a `\caption` outside a float, and its `\newcaption`, number a figure.
  RawTeX!(r"\def\@captype{figure}
\let\old@par=\par
\def\newcaption{\caption}");

  // `\piccaption[short]{text}` is kept for the next `\parpic`, which places it and clears it.
  RawTeX!(r"\def\piccaption{\@ifnextchar[{\@piccaption}{\@piccaption[]}}
\def\@piccaption[#1]#2{\c@piccaption=1 \def\sh@rtf@rm{#1}\def\capti@nt@xt{#2}}
\def\lx@picins@caption{\ifnum\c@piccaption>\z@ \expandafter\@firstofone\else\expandafter\@gobble\fi
  {\caption[\sh@rtf@rm]{\capti@nt@xt}}}");

  // `\parpic(w,h)(x,y)[opts][pos]{obj}`, read as picins.sty reads it, ends the paragraph; an option `f`, `s`, `o`, `d`
  // or `x` frames the picture, `l`/`r` names its side.
  RawTeX!(r"\def\parpic{\@ifnextchar({\lx@picins@i}{\lx@picins@i(0pt,0pt)}}
\def\lx@picins@i(#1,#2){\@ifnextchar({\lx@picins@ii(#1,#2)}{\lx@picins@ii(#1,#2)(0pt,0pt)}}
\def\lx@picins@ii(#1,#2)(#3,#4){\@ifnextchar[{\lx@picins@iii(#1,#2)(#3,#4)}{\lx@picins@iii(#1,#2)(#3,#4)[l]}}
\def\lx@picins@iii(#1,#2)(#3,#4)[#5]{\@ifnextchar[{\lx@picins@iv(#1,#2)(#3,#4)[#5]}%
  {\lx@picins@iv(#1,#2)(#3,#4)[#5][]}}
\def\lx@picins@iv(#1,#2)(#3,#4)[#5][#6]#7{\let\par=\old@par\par
  \begin{lx@picins@parpic}{#5}{#1}\lx@picins@frame{#5}{#7}\lx@picins@caption\end{lx@picins@parpic}\c@piccaption=0 }
\def\lx@picins@frame#1{\let\lx@picins@box\@firstofone
  \@tfor\@tempa:=#1\do{\if\@tempa f\let\lx@picins@box\fbox\fi\if\@tempa s\let\lx@picins@box\fbox\fi
    \if\@tempa o\let\lx@picins@box\fbox\fi\if\@tempa d\let\lx@picins@box\fbox\fi\if\@tempa x\let\lx@picins@box\fbox\fi}%
  \lx@picins@box}");
  // The float-up marker of the wrap floats (wrapfig_sty.rs, OD #1254): a `\parpic` in a quote lands after it, one in a
  // note stays there.
  DefEnvironment!("{lx@picins@parpic}{}{Dimension}",
    "^^<ltx:figure xml:id='#id' inlist='#inlist' float='#float' ?#width(width='#width')>#tags#body</ltx:figure>",
    mode => "internal_vertical",
    tex_group => { TexGroup::Box },
    before_digest => { before_float("figure", None) },
    after_digest_begin => sub[whatsit] {
      // picins.sty's `\@tfor` over the options: the last `l` or `r` names the side, `l` by default.
      let opts = whatsit.get_arg(1).map(|a| a.to_string()).unwrap_or_default();
      let side = match opts.chars().rev().find(|c| matches!(c, 'l' | 'r')) {
        Some('r') => "right",
        _ => "left",
      };
      whatsit.set_property("float", Stored::from(side));
      // A nonzero `(w,h)` width is the caption's line too (`\make@piccaption`'s `\hsiz@\d@breite`), so it caps the
      // float as wrapfig's width does; the object keeps the outer `\linewidth` (picins boxes it in an `\hbox`).
      let width = whatsit.get_arg(2).map_or(0, |w| w.value_of());
      if width > 0 {
        set_float_width_percent(whatsit, width);
      }
      note_wrap_float_box(whatsit);
    },
    after_digest => sub[whatsit] { after_float(whatsit); Ok(Vec::new()) },
    before_construct => sub[document, whatsit] { set_wrap_float_in_place(document, whatsit, "ltx:figure")?; }
  );

  // `\picskip{n}` ends the hanging paragraph with picins.sty's `\old@par`, so lpor2014.cls's `\def\par{\picskip{0}}`
  // (1601.06956) does not recurse.
  RawTeX!(r"\def\picskip#1{\let\par=\old@par\par}");

  // `\hpic(w,h)(x,y)[opts][pos]{obj}`: the picture in the line, a box of its own (picins.sty's `\parbox`).
  RawTeX!(r"\def\hpic{\@ifnextchar({\lx@picins@hi}{\lx@picins@hi(0pt,0pt)}}
\def\lx@picins@hi(#1,#2){\@ifnextchar({\lx@picins@hii(#1,#2)}{\lx@picins@hii(#1,#2)(0pt,0pt)}}
\def\lx@picins@hii(#1,#2)(#3,#4){\@ifnextchar[{\lx@picins@hiii(#1,#2)(#3,#4)}{\lx@picins@hiii(#1,#2)(#3,#4)[l]}}
\def\lx@picins@hiii(#1,#2)(#3,#4)[#5]{\@ifnextchar[{\lx@picins@hiv(#1,#2)(#3,#4)[#5]}%
  {\lx@picins@hiv(#1,#2)(#3,#4)[#5][]}}
\def\lx@picins@hiv(#1,#2)(#3,#4)[#5][#6]#7{\mbox{\lx@picins@frame{#5}{#7}}}");

  // The framed text environments, `[width]` optional: each a framed block.
  DefEnvironment!("{frameenv}[]", "<ltx:block framed='rectangle'>#body</ltx:block>", mode => "internal_vertical");
  DefEnvironment!("{shadowenv}[]", "<ltx:block framed='rectangle'>#body</ltx:block>", mode => "internal_vertical");
  DefEnvironment!("{dashenv}[]", "<ltx:block framed='rectangle'>#body</ltx:block>", mode => "internal_vertical");
  DefEnvironment!("{ovalenv}[]", "<ltx:block framed='rectangle'>#body</ltx:block>", mode => "internal_vertical");
});
