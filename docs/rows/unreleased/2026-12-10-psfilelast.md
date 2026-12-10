## Closes

- PSFILEVSCALE (SYNC_STATUS.md, v0.8.1 list; the 2026-12-10 fold moved it there from the BOXEDEPS fragment, and this
  branch deletes it there): a `psfile=` special's last key is read since PSFILELAST (OD #1282, KNOWN_PERL_ERRORS
  #1431); its "Perl emits both, Rust-only" was wrong (Perl shares the defect).
- The review's PSFILEKEYSPACE (spaces around `=`), PSFILECOMMA (a value's leading number, no key after a comma) and
  PSFILELITERAL (a `ps:`/`"`/`!`/`header=` special read as `psfile=`) are fixed in round 1 and are not rows; the
  keyword case (`PSfile=`) is row BOXEDEPSSPECIAL (SYNC_STATUS.md).

## Rows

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
  - PSFILEOFFSETSHIFT — [binding] a `psfile=` special's `hoffset`/`voffset` become a crop, `trim=<-h> <-v> 0
    0,clip=true` (Perl's mapping, TeX_FileIO.pool.ltxml:237-245; tex_file_io.rs `\lx@special@graphics`), where dvips
    only moves the figure (special.pro `@setspecial`: `ho vo TR`) and clips only under the `clip` key: a negative
    offset can crop ink. astro-ph9601083 Fig 3 (`trim=20 10`) and Fig 4 (`trim=30 40`) crop strips with 0 dark pixels
    (gs at 72 dpi, review of 2026-12-10), so no witness loses ink yet; 3
