## Closes

- PSFILEVSCALE (SYNC_STATUS.md, v0.8.1 list; the 2026-12-10 fold moved it there from the BOXEDEPS fragment, and this
  branch deletes it there): a `psfile=` special's last key is read since PSFILELAST (OD #1282, KNOWN_PERL_ERRORS
  #1431); its "Perl emits both, Rust-only" was wrong (Perl shares the defect).
- PSFILEOFFSETSHIFT (opened during this batch): an offset makes no `trim`/`clip` (OD #1282), as dvips only
  moves the figure; hep-ph0309202 keeps its three figures whole.
- The review's PSFILEKEYSPACE (spaces around `=`), PSFILECOMMA (a value's leading number, no key after a comma) and
  PSFILELITERAL (a `ps:`/`"`/`!`/`header=` special read as `psfile=`) are fixed here and are not rows; the
  keyword case (`PSfile=`) is row BOXEDEPSSPECIAL (SYNC_STATUS.md).

## Rows

Placement of the v0.8.1 row: SYNC_STATUS.md:105, "wrong visible content (words, numbers, labels or references that
differ from the PDF's) with a corpus witness".

v0.8.1:

  - PSFILEHSIZECLIP — [binding] a `psfile=` special's `hsize`/`vsize` become a scaling `width`/`height` (Perl
    TeX_FileIO.pool.ltxml:225-232; tex_file_io.rs `\lx@special@graphics`), where dvips's `@hsize`/`@vsize` set a clip
    window of that many bp, placed before the offset (special.pro `/@hsize{/hs X/CLIP 1 N}`), and leave the figure's
    scale alone. astro-ph0112082 (all 35 figures `hscale=20 vscale=20 hoffset=-20 voffset=50 hsize=500 vsize=800
    psfile="…"`, shown since PSFILELAST, none before) gets every figure stretched to 500×800 bp (1:1.6), where dvips
    draws NGC1184.ps (a square box) whole at about 79 bp; Perl makes the same mapping
    (`xscale=0.2,yscale=0.2,width=500,height=800`) but never shows these figures (it misses a last `psfile=`); also
    hep-lat9206011 (`hsize=#1 vsize=#1` in `\psfigure`). Reach 2 of the 197 popPSFILELAST papers with a `psfile=`
    special, about 270 on arXiv at the census rate. Fix shape: `hsize`/`vsize` make no `width`/`height` (the figure at
    its scale), the window a graphicx clip when it cuts ink; a unit is not dvips's (`hsize=3in` is `3 @hsize`; kept
    `width=3in` as Perl copies it); 3

Placement: LONG_TAIL.md rule 2, "a task whose reach is shown under 200 articles, or which is synthetic-only": each row
below is synthetic or bounded by the 328 census `psfile=` papers.

LONG_TAIL:

  - PSFILEQUOTE — [digestion] a quoted `psfile=` name with a space is cut at the space: `\special{psfile="fig 1.eps"
    hscale=50}` gives `graphic="fig"` with no candidates and post's missing-source Warning, where dvips includes
    `fig 1.eps` at 50 % (tex_file_io.rs `PSFILE_REGEX` ends a value at `\s`; Perl the same). Synthetic: no paper of
    the 328 census `psfile=` papers quotes a name with a space. Same reader: `\special{psfile="f.eps"hscale=50}` (no
    space after the closing quote) gives `graphic="f.eps&quot;hscale=50"`, where dvips ends the value at the quote
    and includes `f.eps` at `50 @hscale`; 1
  - PSFILEBBOX — [digestion] a `psfile=` special's `llx`/`lly`/`urx`/`ury`, `rwi`/`rhi` and `clip` (dvips `@llx` …
    `@rwi @clip`: the bounding box, the size in tenths of bp, the clip) are never read, so the figure keeps its file's
    own box and natural size (`SpecialPS` declares seven keys; Perl TeX_FileIO.pool.ltxml:197-203 the same). 1 of the
    328 census `psfile=` papers (astro-ph9712142: its 13 gnuplot `\special{psfile=cf.eps llx=0 lly=0 urx=864 ury=1008
    rwi=8640}` make 13 graphics with no options, 0 Errors); `PSfile=` (epsf's driver form) is row BOXEDEPSSPECIAL; 1
  - PSFRAGSPECIAL — [binding] a `\psfrag` fragment over a `\special{psfile=f.eps}` graphic is not counted: the kernel's
    `\lx@special@graphics` does not call `psfrag_sty::psfrag_graphic`, which `\includegraphics`, `\epsfbox` and
    `\psfig` do (PSF1b), so its lost tags carry no Warning. Synthetic; 1
  - PSFILEKEYREPEAT — [digestion] a repeated `psfile=` key keeps its first value
    (`\special{psfile=f.eps hscale=50 hscale=30}` is `xscale=0.5`), where dvips takes the last (`50 @hscale 30
    @hscale`, so 30); Perl the same as ours (tex_file_io.rs `PSFILE_PROP_REGEXES` take the first match). Synthetic: 0 repeated keys among those 161 papers; 1
