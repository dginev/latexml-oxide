//! eepic.sty — epic and the picture environment drawn with tpic specials.
//!
//! eepic draws everything through tpic `\special`s (`\path`, `\arc`, `\ellipse`, `\spline`, `\dottedline`, its
//! `\circle`, the fills), which the engine's `\special` draws as picture elements in a picture (latexml_engine
//! `tpic.rs`; OXIDIZED_DESIGN_DIVERGENCES #1313); so the real eepic.sty is loaded, and `\@dashline`, `\@arc` and
//! `\line` are replaced. eepic.sty:152-210 sets each dash as a box copied at `\raise`/`\hskip` offsets, which no element
//! records; here it is tpic's own dashed path (`da`), as eepic writes `\@spdottedline`'s dotted one (eepic.sty:112-145).
//! Witnesses math/0606318, 1611.00763, math0104090, 0811.0075.
use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // eepic.sty:311's `\line` is the kernel's with its rules (`\@hline`, `\@vline`) and a boxed `\@linespecial` for a
  // slope: the kernel constructor draws all three as one element, so that they meet (witness 0811.0075).
  Let!("\\lx@eepic@kernel@line", "\\line");
  InputDefinitions!("eepic", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  Let!("\\line", "\\lx@eepic@kernel@line");
  // Its slopes are drawn by tpic's pen, in milli-inches, that `\thinlines` … `\allinethickness` set (eepic.sty:323-341).
  DefMacro!("\\lx@pic@slopewidth", "\\dimexpr\\@gphlinewidth sp*4736\\relax");
  // eepic.sty:282-290 without its zero-width `\hbox`: a box of width 0 around whatsits moves nothing a driver draws
  // (tex.web §1354, §1368), and unboxed the `ar` special is drawn in the `\put`'s group, not in a box of its own
  // (0811.0075's arcs and circles in a theorem). `\unskip` takes the space after `\@circlespecial`'s `ar`, which the
  // box held.
  RawTeX!(r"\def\@arc#1#2#3#4{%
    \@tempdima #1\unitlength
    \@tempdimb #2\unitlength
    \@tempcnta\@tempdima \advance\@tempcnta 4736 \divide\@tempcnta 9473
    \@tempcntb\@tempdimb \advance\@tempcntb 4736 \divide\@tempcntb 9473
    \@circlespecial{\the\@tempcnta}{\the\@tempcntb}{#3}{#4}\unskip}");
  // `\@dashline[stretch]{dash}[dotgap](x1,y1)(x2,y2)`: the points in milli-inches, y down, rounded as
  // eepic.sty:236-245 rounds them, and the dash length in inches to three places, as eepic.sty:130-143 writes a dot
  // gap. The stretch and a dot gap change how eepic packs its dash boxes; a tpic dash has neither.
  RawTeX!(r"\long\def\@dashline[#1]#2[#3](#4,#5)(#6,#7){{%
    \@killglue
    \special{pn \the\@gphlinewidth}%
    \@tempdimc=#4\unitlength
    \@tempcnta\@tempdimc\relax \advance\@tempcnta 2368 \divide\@tempcnta 4736
    \@tempdimc=#5\unitlength
    \@tempcntb -\@tempdimc\relax \advance\@tempcntb -2368 \divide\@tempcntb 4736
    \@paspecial{\the\@tempcnta}{\the\@tempcntb}%
    \@tempdimc=#6\unitlength
    \@tempcnta\@tempdimc\relax \advance\@tempcnta 2368 \divide\@tempcnta 4736
    \@tempdimc=#7\unitlength
    \@tempcntb -\@tempdimc\relax \advance\@tempcntb -2368 \divide\@tempcntb 4736
    \@paspecial{\the\@tempcnta}{\the\@tempcntb}%
    \@tempdimc=#2\relax
    \@tempcnta \@tempdimc\relax \advance\@tempcnta 2368 \divide\@tempcnta 4736
    \@tempcntb \@tempcnta\relax \divide\@tempcntb 1000
    \multiply \@tempcntb 1000 \advance\@tempcnta -\@tempcntb
    \divide\@tempcntb 1000
    \ifnum\@tempcnta < 10
      \special{da \the\@tempcntb.00\the\@tempcnta}%
    \else\ifnum\@tempcnta < 100
      \special{da \the\@tempcntb.0\the\@tempcnta}%
    \else
      \special{da \the\@tempcntb.\the\@tempcnta}%
    \fi\fi}\ignorespaces}");
});
