## Rows

- v0.8.2:
  - MAKEFRAMEDSTYLE — an author's `\MakeFramed` environment is a block with no frame (DG 2026-12-04): read the shape of
    the author's `\FrameCommand` without typesetting it (`\colorbox` → background colour, a leading `\vrule` → left bar,
    `\fbox`/`\fcolorbox` → rectangle). Witnesses 2107.08761 (knitr chunks, background), 2309.06771 (`\fbox`), 2003.04755
    (bar), 2510.25953 (iau abstract); the same reader could serve a renewed `{leftbar}` (2407.16522); 2

## Notes

- FRAMEDSECTION: a `\paragraph` inside `{framed}` or a `\MakeFramed` environment puts the block's attributes on
  the sectional unit, and the text after the environment joins it (pdflatex: outside the frame); base the same for
  `{framed}`; no corpus witness.
- MAKEFRAMEDRENEW: a document's renewed `{framed}`/`{leftbar}` is ignored, the binding's wins; Perl the same
  (latex_constructs.pool.ltxml:2803-2810).
- MAKEFRAMEDTITLE: text `\FrameCommand` typesets (framed.sty's `\TitleBarFrame` title) is dropped; 0 users in 30k
  papers.
- MAKEFRAMEDNEST: a `\MakeFramed` holding only another becomes one classed paragraph where pdflatex draws two boxes;
  nothing is drawn, so nothing visible is lost.
- framed.sty:327 (`\textwidth\hsize \columnwidth\hsize` inside the box) is not mirrored; no visible effect.

## Closes

- row R AR5IVOPEN item (e): framed's `\MakeFramed`/`\endMakeFramed`/`\FrameRestore` no-ops (ar5iv issue 269)
