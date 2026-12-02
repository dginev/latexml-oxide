//! pinlabel.sty, read raw: labels on figures, and the pdfTeX image-box primitives it reads.
//!
//! pinlabel.sty is read raw. Perl has no pinlabel binding (`\labellist`/`\pinlabel`/`\endlabellist` undefined) and no
//! `\pdfximage`; a warning-only stub printed each label's `[l] at 231 47` as text (85 of run 336's first 265k papers).
//! Read raw, its label parser and its `\includegraphics` → `\psfig` translation run as in TeX, so every label's text
//! stays with its figure; with no PostScript-coordinate overlay the labels follow the image instead of sitting on it
//! (content first). Each driver branch's `\ps@begin` places the picture: pdfTeX's through graphicx
//! (pinlabel.sty:281-287, `<stem>.pdf`), the DVI one as dvips's `\special{PSfile=…}` (:254-258), which LaTeXML does not
//! render, so a latex+dvips paper (EPS figures, `\pdfoutput=0`) kept its labels and lost its pictures (1010.6236 12 → 2
//! images, 0902.4317 7 → 1, 1112.5970 30 → 1). This binding redefines `\ps@begin` for both branches to include through
//! graphicx the file that branch places (DVI: the `.ps`/`.eps`/`.pdf` `\scan@header` found, :566-606) at the psfig
//! size; a side no bounding box sized (`0`) is left out of the options, so the image keeps its natural size there.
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
//! pdfximagebbox_reads_the_cropbox}`, `util::image` test
//! `read_pdf_page_box_prefers_cropbox_and_reaches_into_object_streams`. (OD #458)
use latexml_package::prelude::*;

LoadDefinitions!({
  // pinlabel.sty (MSP's figure labelling: `\labellist \pinlabel <label> [<pos>] <<dx,dy>> at <x> <y> … \endlabellist`
  // before the figure) is read raw: its own label parser and its `\includegraphics` → `\psfig` translation
  // (pinlabel.sty:236, 306-314) run as in TeX, so every label's text is kept with the figure. LaTeXML has no
  // PostScript-coordinate overlay, so the labels follow the image instead of sitting on it. The former stub only
  // warned, and each `\labellist`/`\pinlabel`/`\endlabellist` was undefined: 85 of run 336's first 265k papers
  // (math0412330's seven labels on its conormal-bundle figure among them).
  InputDefinitions!("pinlabel", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  // Each driver branch's `\ps@begin` places the picture: the pdfTeX one through graphicx (pinlabel.sty:281-287,
  // `<stem>.pdf`), the DVI one as dvips's `\special{PSfile=…}` (:254-258), which LaTeXML does not render — so a
  // latex+dvips paper (EPS figures, `\pdfoutput=0`) kept the labels and lost the picture (1010.6236 12 → 2 images,
  // 1112.5970 30 → 1). Both include through graphicx here: the file that driver places (DVI: the .ps/.eps/.pdf
  // `\scan@header` found, :566-606), at the psfig size; a side no bounding box sized is left to the image. Only when
  // pinlabel defined its drivers: it stops at :231 when another psfig already defined `\ps@init`, before `\ifdvi`.
  RawTeX!(
    r"\@ifundefined{ifdvi}{}{\def\ps@begin{%
  \edef\@tempa{[\ifdim\@p@swidth sp>\z@ width=\@p@swidth sp,\fi\ifdim\@p@sheight sp>\z@ height=\@p@sheight sp\fi]%
    {\ifdvi\@p@sfile\else\@p@dffile\fi}}%
  \rlap{\smash{\expandafter\@includegraphics@\@tempa}}}}"
  );
});
