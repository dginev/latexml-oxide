## Closes

- PSFILEVSCALE (SYNC_STATUS.md, v0.8.1 list; the 2026-12-10 fold moved it there from the BOXEDEPS fragment, and this
  branch deletes it there): a `psfile=` special's last key is read since PSFILELAST (OD #1282, KNOWN_PERL_ERRORS
  #1431); its "Perl emits both, Rust-only" was wrong (Perl shares the defect).
- PSFILEOFFSETSHIFT (opened in round 1): an offset makes no `trim`/`clip` since round 2 (OD #1282), as dvips only
  moves the figure; hep-ph0309202 keeps its three figures whole.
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
  - PSFILEHSIZECLIP — [binding] a `psfile=` special's `hsize`/`vsize` become a scaling `width`/`height` (Perl
    TeX_FileIO.pool.ltxml:225-232; tex_file_io.rs `\lx@special@graphics`), where dvips's `@hsize`/`@vsize` set a clip
    window of that many bp (special.pro `/@hsize{/hs X/CLIP 1 N}`) and leave the figure's scale alone: `hsize=100`
    draws the figure at its natural size cut to 100 bp, ours scales it to 100 bp; a unit is not dvips's (`hsize=3in` is
    `3 @hsize`, kept `width=3in` as Perl copies it). Synthetic in the population: 0 `hsize`/`vsize` among the 161
    popPSFILELAST papers with a literal `\special{psfile=…}` (astro-ph0002170, outside it, writes `hsize=`); 1
  - PSFILEKEYREPEAT — [digestion] a repeated `psfile=` key keeps its first value
    (`\special{psfile=f.eps hscale=50 hscale=30}` is `xscale=0.5`), where dvips takes the last (`50 @hscale 30
    @hscale`, so 30); Perl the same as ours (tex_file_io.rs `PSFILE_PROP_REGEXES` take the first match). Synthetic: 0 repeated keys among those 161 papers; 1
