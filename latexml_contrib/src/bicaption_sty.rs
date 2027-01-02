//! bicaption.sty (no Perl binding): the second text of `\bicaption{…}{…}` is a caption too. Witnesses 2602.06966 2601.14329.
use latexml_package::prelude::*;

LoadDefinitions!({
  InputDefinitions!("bicaption", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  // bicaption.sty:197-236, :266-272: the second text is stored for `\caption@@make`, which our `\caption` does not call.
  // It is a caption of its own under the same number, as ccaption's `\bitwonumcaption` (a longtable's `\caption` steps no
  // counter and has no `\@captype`); a `\captionbox` and a sub-caption have one, which holds both texts. `bi-lang` shows
  // one of the two, `bi-swap` exchanges them (:214-235, :268-272).
  RawTeX!(
    r"\providecommand*\caption@teststar[3]{\@ifstar{#1{#2}}{#1{#3}}}% (caption3.sty:142, for `\bicaptionsetup`)
\def\lx@bicaption@caption{\caption}\def\lx@bicaption@star{\bicaption@star{\caption}}
\def\lx@bicaption@if#1{\ifx\bicaption@cmd#1\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi}
\long\def\@@@@bicaption#1#2[#3]#4{%
  \bicaption@ifswap{\lx@bicaption{#3}{#4}{#1}{#2}}{\lx@bicaption{#1}{#2}{#3}{#4}}}
\def\lx@bicaption@lang#1{\ifnum\bicaption@lang=#1 \expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi}
\long\def\lx@bicaption#1#2#3#4{%
  \lx@bicaption@lang1{\bicaption@cmd[{#1}]{#2}}%
  {\lx@bicaption@lang2{\bicaption@getlabel{#2}\bicaption@cmd[{#3}]{#4\caption@thelabel}}%
  {\lx@bicaption@if\lx@bicaption@caption
    {\edef\lx@bicaption@count{\@ifundefined{@captype}{}{\noexpand\setcounter{\@captype}{\arabic{\@captype}}}}%
     \caption[{#1}]{#2}\lx@bicaption@count\caption[{#3}]{#4}}%
  {\lx@bicaption@if\lx@bicaption@star{\caption*{#2}\caption*{#4}}%
  {\bicaption@cmd[{#1}]{#2\space#4}}}}}}"
  );
});
