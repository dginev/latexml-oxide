//! bicaption.sty (no Perl binding): the second text of `\bicaption{…}{…}` is a caption too. Witnesses 2602.06966 2601.14329.
use latexml_package::prelude::*;

LoadDefinitions!({
  InputDefinitions!("bicaption", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  // The second text is stored for `\caption@@make` (bicaption.sty:197-236, :266-272), which our `\caption` does not call:
  // here it is a second `\caption`. A `\captionbox`, a sub-caption and a floatrow box (`\lx@setfloatcapt`) hold one, which
  // has both texts. `bi-lang` shows one of the two, `bi-swap` exchanges them (:214-235, :268-272).

  // Package: one `\caption`, one step. So the second begins with the counter and caption's flags (`float_captions.rs`)
  // the first found: after a sub-caption or `\ContinuedFloat`, and in a longtable, neither steps (caption.sty:557-588).
  DefMacro!("\\lx@bicaption@flags", sub[_args] { Explode!(lookup_int("lx@caption@flags")) });
  DefPrimitive!("\\lx@bicaption@setflags{}", sub[(flags)] {
    let flags = flags.to_string().parse().unwrap_or_default();
    assign_value("lx@caption@flags", Stored::Int(flags), Some(Scope::Global));
  });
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
  {\ifx\lx@setfloatcapt\lx@kernel@setfloatcapt\expandafter\@secondoftwo\else\expandafter\@firstoftwo\fi
    {\bicaption@cmd[{#1}]{#2\space#4}}%
  {\lx@bicaption@if\lx@bicaption@caption
    {\edef\lx@bicaption@again{\lx@bicaption@setflags{\lx@bicaption@flags}%
       \@ifundefined{@captype}{}{\noexpand\setcounter{\@captype}{\arabic{\@captype}}}}%
     \caption[{#1}]{#2}\lx@bicaption@again\caption[{#3}]{#4}}%
  {\lx@bicaption@if\lx@bicaption@star{\caption*{#2}\caption*{#4}}%
  {\bicaption@cmd[{#1}]{#2\space#4}}}}}}}"
  );
});
