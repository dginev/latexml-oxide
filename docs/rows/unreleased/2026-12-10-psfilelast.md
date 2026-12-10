## Rows

Closed: PSFILEVSCALE (v0.8.2, from the BOXEDEPS fragment): a `psfile=` special's last key is read since PSFILELAST
(OD #1282, KNOWN_PERL_ERRORS #1431); its "Perl emits both, Rust-only" was wrong (Perl shares the defect).

LONG_TAIL:

  - PSFILEQUOTE — [digestion] a quoted `psfile=` name with a space is cut at the space: `\special{psfile="fig 1.eps"
    hscale=50}` gives `graphic="fig"` with no candidates and post's missing-source Warning, where dvips includes
    `fig 1.eps` at 50 % (tex_file_io.rs `PSFILE_REGEX` ends a value at `\s`; Perl the same). Synthetic: no paper of
    the 328 census `psfile=` papers quotes a name with a space; 1
  - PSFILEBBOX — [digestion] a `psfile=` special's `llx`/`lly`/`urx`/`ury`, `rwi`/`rhi` and `clip` (dvips `@llx` …
    `@rwi @clip`: the bounding box, the size in tenths of bp, the clip) are never read, so the figure keeps its file's
    own box and natural size (`SpecialPS` declares seven keys; Perl TeX_FileIO.pool.ltxml:197-203 the same). 2 of the
    328 census `psfile=` papers (1001.5162, astro-ph9712142); `PSfile=` (epsf's driver form) is row BOXEDEPSSPECIAL; 1
  - PSFRAGSPECIAL — [binding] a `\psfrag` fragment over a `\special{psfile=f.eps}` graphic is not counted: the kernel's
    `\lx@special@graphics` does not call `psfrag_sty::psfrag_graphic`, which `\includegraphics`, `\epsfbox` and
    `\psfig` do (PSF1b), so its lost tags carry no Warning. Synthetic; 1
