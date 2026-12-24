//! pinlabel.sty, read raw: labels on figures, and the pdfTeX image-box primitives it reads.
//!
//! pinlabel.sty is read raw. Perl has no pinlabel binding (`\labellist`/`\pinlabel`/`\endlabellist` undefined) and no
//! `\pdfximage`; a warning-only stub printed each label's `[l] at 231 47` as text (85 of run 336's first 265k papers).
//! Read raw, its label parser, its placing of a label (`\@setlabel@`, :885-920) and its `\includegraphics` → `\psfig`
//! translation run as in TeX. TeX then overlaps boxes of no size (the image in `\rlap{\smash{…}}`, each label in a
//! `\vbox to 0pt`), which HTML cannot: the image stood 0pt wide and the labels below it (1901.08676). So the seam below
//! puts the same image and the same labels at the same places into one LaTeX picture, a drawing here as `{overpic}` is.
//!
//! The image goes through graphicx for both drivers: the DVI one's `\special{PSfile=…}` (:254-258) is not rendered, so
//! a latex+dvips paper (EPS figures, `\pdfoutput=0`) lost its pictures (1010.6236 12 → 2 images, 0902.4317 7 → 1,
//! 1112.5970 30 → 1). It is the file that branch places (DVI: the `.ps`/`.eps`/`.pdf` `\scan@header` found, :566-606) at
//! the psfig size; a side no bounding box sized (`0`) is left out, so the image keeps its natural size there.
//!
//! For a PDF figure pinlabel reads the box with `\pdfximage cropbox {\@filestem.pdf}` and `\pdfximagebbox`
//! (pinlabel.sty:588-592): `\pdfximage` takes pdfTeX's keywords (rule spec, `attr`, `page`/`named`, `colorspace`, the
//! five box names) and an expanded file name (`scan_pdf_ext_toks` expands), records the image's box, and
//! `\pdfximagebbox <image> <1-4>` prints its corners as pdfTeX does (bp → sp → pt, catcode-12 characters). The box
//! keyword is read but not honoured: the box reported is the page's CropBox, else its MediaBox (pdfTeX's default and
//! pinlabel's `cropbox`); an unknown image or a corner outside 1-4 gives `0.0pt`. `\pdfximage` is accepted under
//! `\pdfoutput=0` too (pdfTeX refuses: "`\pdfximage`: not allowed in DVI mode (`\pdfoutput` <= 0)"; our DVI mode is
//! only inferred from the EPS figures a source ships), so a figure pinlabel finds only as `.pdf` on its DVI branch
//! still has its box; a bitmap's box is its pixel size at its resolution. A PDF whose box the reader cannot find
//! reports a zero box, on which pinlabel's size arithmetic divides by zero. The PDF reader finds object streams whose
//! dictionary lists `/Filter` before `/Type /ObjStm` (Illustrator, 1904.12947's Whitehead.pdf).
//!
//! A/B over the 100 papers of run 336 with `\pinlabel` undefined: errors 843 → 5, no Fatal, none with more errors, 26
//! with more images (math0412330 1 → 9, math0505219 1 → 125), one with fewer (1310.1838: its `knotsurgery2` is not
//! shipped, and pinlabel prints its own "not found" text, as pdflatex does); the words lost are the label source the
//! stub printed. Witnesses math0412330, 1010.6236, 1112.5970, 1310.1838, 1904.09721, 1904.12947. Guards
//! `perfect_kernel_batch63::{pinlabel_labels_every_figure, pinlabel_dvi_figure_keeps_its_picture,
//! pdfximagebbox_reads_the_cropbox}`, the `pinlabel_*` rows of `repros/graphics-tikz`, `util::image` test
//! `read_pdf_page_box_prefers_cropbox_and_reaches_into_object_streams`. (OD #458)
use latexml_package::prelude::*;

/// The image either driver places, included through graphicx at the psfig size.
const IMAGE: &str = r"
\def\lx@pin@image{%
  \edef\@tempa{[\ifdim\@p@swidth sp>\z@ width=\@p@swidth sp,\fi\ifdim\@p@sheight sp>\z@ height=\@p@sheight sp\fi]%
    {\ifdvi\@p@sfile\else\@p@dffile\fi}}%
  \expandafter\@includegraphics@\@tempa}
";

/// The seam over pinlabel.sty's own macros: `\psfig` returns a picture of the image and its labels.
const SEAM: &str = r"
% The specials run first (pinlabel.sty:828) and use up the label list and the .lab file: the list in a \vbox, as there,
% so that its spaces, blank lines and \vspace stay out of the picture; its labels gather in \lx@pin@list, and a word
% that is no label prints at the picture's corner.
\@topspecialstrue
\newbox\lx@pin@box \newbox\lx@pin@list \newbox\lx@pin@rest
\def\do@specials{%
  \setbox\lx@pin@rest\vbox{\lx@pin@labels}%
  \global\setbox\lx@pin@box\hbox{\unitlength=1sp\relax\begin{picture}(\@p@srwidth,\@p@srheight)%
    \put(0,0){\lx@pin@image}\unhbox\lx@pin@list
    \ifdim\wd\lx@pin@rest>\z@\put(0,0){\box\lx@pin@rest}\fi\end{picture}}}
% The list, else the .lab file (:834-846)
\def\lx@pin@labels{\ifx\thelabellist\relax
    \ifeof\lab@stream\else
      \hyperactivelabels\not@eoftrue
      \loop\read\lab@stream to \line@in \ifx\line@in\partest\else\line@in\fi
        \ifeof\lab@stream\not@eoffalse\fi\ifnot@eof\repeat\fi
  \else\hyperactivelabels\thelabellist\global\let\thelabellist\relax\fi\closein\lab@stream}
% In a line the picture stands by itself, so that it is a figure's panel; \unhbox is an error in a formula.
\let\lx@pin@psfig\psfig
\def\psfig#1{\setbox\z@\lx@pin@psfig{#1}%
  \ifvoid\lx@pin@box\box\z@\else\ifhmode\unhbox\else\box\fi\lx@pin@box\fi}
% A side label is set in a box as wide as it is high and sticks out of it (:1086-1096): the box for pinlabel's
% arithmetic stays, the label is kept beside it at its own width.
\newbox\lx@pin@side
\def\lx@pin@square#1{\global\setbox\lx@pin@side\hbox{\mathsurround 0pt\ignorespaces\old@label}%
  \xdef\lx@pin@shift{\the\dimexpr#1\relax}%
  \vrule width 0pt height \ht\lx@pin@side depth \dp\lx@pin@side\kern\y@lab}
\let\lx@pin@left\square@left \let\lx@pin@right\square@right
\def\square@left{\lx@pin@left\def\the@label{\lx@pin@square{0pt}}}
\def\square@right{\lx@pin@right\def\the@label{\lx@pin@square{\y@lab-\wd\lx@pin@side}}}
% \@setlabel@ keeps its arithmetic; its last \vbox to 0pt (:918-920) becomes a \put of the label's box.
\def\lx@pin@put#1#2{\@tempdima=\@xpos sp\advance\@tempdima-\x@lab\advance\@tempdima#1\relax
  \@tempdimb=\@ypos sp\advance\@tempdimb-\y@lab\advance\@tempdimb#2\relax\advance\@tempdimb\dp\label@box
  \ifvoid\lx@pin@side\else\setbox\label@box\box\lx@pin@side\advance\@tempdima\lx@pin@shift\relax\fi
  \global\setbox\lx@pin@list\hbox{\unhbox\lx@pin@list
    \unitlength=1sp\relax\put(\number\@tempdima,\number\@tempdimb){\box\label@box}}}
\long\def\lx@pin@split#1\vbox to 0pt#2\lx@end{\long\def\@setlabel@##1##2##3##4##5##6##7{#1\lx@pin@put{##6}{##7}}}
\expandafter\lx@pin@split\@setlabel@{#1}{#2}{#3}{#4}{#5}{#6}{#7}\lx@end
";

LoadDefinitions!({
  // `\labellist \pinlabel <label> [<pos>] <<dx,dy>> at <x> <y> … \endlabellist` before the figure (math0412330).
  InputDefinitions!("pinlabel", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  // pinlabel stops at :231 when another psfig already defined `\ps@init`, before all the macros patched here.
  if is_defined("\\@setlabel@") {
    RawTeX!(IMAGE);
    if is_defined("\\picture") {
      RawTeX!(SEAM);
    } else {
      // plain TeX (`\input pinlabel.sty`) has no picture
      RawTeX!(r"\def\ps@begin{\rlap{\smash{\lx@pin@image}}}");
    }
  }
});
