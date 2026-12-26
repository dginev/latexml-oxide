## Rows

v0.8.2:

  - BLXENTRYSET — [binding] a biblatex entry set prints an entry of its own without its members (`\set`, `\inset` are
    no-ops, biblatex_sty.rs:3973-3982): with `skipbib=true` on the members (biber's `.bbl` since 2.18) their text is
    lost (2211.08945's Altarelli and Mele, erratum included), otherwise they stand as extra entries (2007.14701); the
    options `subentry`, `subentrycomp` give 10 Errors for undefined toggles (biblatex's examples 31, 32; 6 of 725
    papers name them); `\defbibentryset` is undefined (1 Error) and its arguments are printed; 2
  - BLXBYSECTION — [binding] undefined: `\bibbysection`, `\bibbysegment`, `\DeclareSortTranslit`, `\translit`,
    `\assignrefcontext…`, `\printdelim` (7 papers, all inside a `\renewbibmacro` we do not run), and
    `\printbiblist{shorthand}` prints no list (1 paper, 2510.17778); 2
  - BLXPATENT — [binding] a patent's `type` and `location` keys (`patent`, `countryde`) are not printed through the
    strings, "2 edition" for "2nd ed." (biblatex.def:592-640); 1 paper; 1
  - BLXCLEARFIELD — [bibliography] `\clearfield`/`\clearlist` in `\AtEveryBibitem` do nothing, so a field the paper
    drops prints (2403.18032 `pubstate`; 7 of 725 biblatex papers clear `language` and have one; ~35 bundles use
    `\clearfield`); 2
  - BLXLANGID — [bibliography] `autolang=other`/`langname` does not switch to an entry's `langid` (1902.10327: Russian
    strings on English entries); 1
  - BLXOWNLBX — [bibliography] `\DeclareLanguageMapping` is a no-op: a paper's own `.lbx` and american-apa's strings
    are not read (2503.10232, 2508.02300); 1
  - BLXOWNFORMAT — [bibliography] a document's `\DeclareFieldFormat{type|version|pubstate}` and
    `\ExecuteBibliographyOptions{clearlang=false}` are ignored (2308.13412); an `@article`'s `version` never prints
    (standard.bbx:41); 1
  - BIBLANGUAGE — [bibliography] a plain BibTeX paper's `language` field prints "(english)", which IEEEtran and the
    plain family never print (2603.05547; Perl too); together with the ruling on `annotation`; 1
  - TBLRHEIGHT — [layout] the height of a tabularray table misses its row padding: a `talltblr` with a caption is
    77.9/76.9pt in TeX, 52.9/32.4 here, a plain `tblr` row 16pt for our 12; 2
  - CAPOFHOST — [binding] `\captionof{figure}` opens the document's own `{figure}` (caption_sty.rs `\@captionof@`,
    Perl's wrapper), whose code runs: endfloat's in apa6 reads the rest of the document away (2512.16489; 6 of 30,000
    papers have both), a renewed `{figure}` prints its additions twice. caption.sty:389-391 only sets the type. Plan:
    `\captionof` sets the type and runs `\caption`, which already opens a float of its type where it stands in none
    (sect09.rs `open_caption_float`); the list `VERBATIM_BODY_ENVS` goes. Such a caption is also 5pt short in a
    measured box. Try the plan on real papers first (`\captionof` is in 1.8 % of papers); 3
  - HEADOVERLINE — [layout] 2602.08274 draws a heading over the line above it in Chrome; cause not known; 1
  - FINITEREPEAT — [engine] a picture with thousands of identical path lines (matplotlib, tikzDevice) ends in "Infinite
    digestion loop" (2212.12207, 2412.12807, 2110.10556, 2610.13704): the guard sees equal tokens and not that each comes
    from a later line, as the macro guard does (OD #538). It touches a safety fuse: needs a ruling; 2

  - ABSTRACTEARLY — [frontmatter] `{abstract}` in the preamble (acmart, ejpecp, cc) is digested where it stands, so a command
    defined after it, before `\begin{document}`, is undefined there (1 Error, a mark); `\title` and `\author` wait for
    `\maketitle`. About 90 of 141 papers with a use before the definition look like this; 2
  - ENVMATHSTUB — [binding] our stub of `envmath.sty` has no `{EqSystem*}`: 1303.4635 ends in a Fatal (3 papers ship the
    file). `mathenv.sty`, by the same author, is read raw; try that first; 1
  - QUANTUMTOCLESS — [binding] `quantumarticle.cls`:751 defines `\tocless`, our binding does not (1 Error, 9 papers); 1
  - EPTCSTWOLINES — [frontmatter] EPTCS names on two lines before one `\institute` (`A, B,\\ C, D \institute{X}`, 2105.06332 = ar5iv
    350): only the last line's authors get the affiliation. A line ending in a comma goes on (`read_cell`, eptcs_cls.rs); 1
  - FAMILYMETRICS — [sizing] text in a family other than Computer Modern is measured with Computer Modern's widths: under acmart
    (Libertine) "Piedras Rojas" is 60.7pt for TeX's 54.5, `$\frac{d}{6\cdot1}+\frac{1-d}{6}$` 41.8 for 37.6, so a drawing's
    labels run past a frame of fixed width (2003.02320 Fig. 25). TeX reads the family's `.fd` and its TFM; 3
  - VMRESERVE — [engine] mimalloc reserves address space in steps of 1 to 2 GB that depend on the threads' timing: 2.3 to
    6.2 GB for the same 520 MB in use (0907.1044), so a run under `ulimit -v` can end in a false `Fatal:oom`. Set the
    arena reserve when the program starts; `MIMALLOC_ARENA_RESERVE=262144` keeps it at 3.2 to 3.7 GB; 1
  - COPYDEFAULTPRINTED — [frontmatter] a class copy's default of a field other than title, author and date is shown
    though the class's title page prints none (2606.10622: "© 0000, (copyright holder)"); one question for every
    field, with `\ifx\@empty\X` read as live (`frontmatter/queue.rs hand_copy_frontmatter_defaults`); 2

LONG_TAIL:

  - LONGIFX — [expansion] `\ifx` of a `\long` macro and one that is not, with one text, says "same"; TeX compares the prefix too
    (tex.web §507); 1
  - PURIFYBYTES — [kernel] `\text_purify:n {\'a}` gives undefined active bytes: expl3's `\c__text_purify_…_tl`
    constants (expl3-code.tex:38834-38880) are made at format time by the 8-bit `\codepoint_generate:nn`, and
    `latex_constructs_rust_only.rs:1505-1580` replaces only the generator; `\DTLifAllUpperCase` and
    `\DTLGetInitialLetter` then loop (datatool's manual, examples 027 and 050; no arXiv paper); 2
  - DTLCURRSUM — [binding] `\DTLaddall` under a redefined `\DTLcurrCodeOrSymOrChar` prints `4.00 £` for `4.00 GBP`
    (datatool's manual, example 044); 1
  - BLXREADING — [binding] style `reading` loses the abstracts and the entry headings (biblatex's example 80); no
    paper; 1
  - NESTEDGROUPROWS — [figures] `{\centering{\centering A\hfil B}}` sets both images on one line in TeX, two rows here; the
    same for a group that ends in `\vspace` or `\medskip`; no paper; 1
  - OUTERALIGNLOST — [figures] TeX stacks the two images of `\centering {\centering A}\hfil B`, we set one row: the end
    of the inner group drops the outer alignment; no paper; 1
  - SUBDIRCLASS — [loader] `\documentclass{nmd/article}`: a class the paper ships in a folder of its own is taken for
    the standard class of that name, its own file unread (1904.04628: 402 Errors); 1
  - BYTETIE — [encoding] under CJKutf8 a capital with an accent, or `ß`, before `~`, `«` or `»` becomes one wrong
    character (`Strauß~\cite{a}`; `document.rs` `byte_mouth_pending_tail`; 0 of 233 CJK papers); 1
  - BIBINPUTENC — [bibliography] a `.bib` in the document's latin2, latin9 or cp1250 is read as latin1: `Łó` prints
    `£ó` in the list, right in the label (2609.34248; 1 of 5,000 papers with inputenc); 1
  - BYTEREADERS — [encoding] with CJK loaded, 8-bit input set up by something other than inputenc (`rtkinenc`, a
    document's own `\catcode` and `\def` of the bytes): text of ours read back (a bibliography label, `\scantokens`)
    prints `LÃ³p` for `Lóp` (`mouth.rs` `spell_as_bytes`; ask whether the byte's own definition still hands it on); 0 of
    36,000 papers load `rtkinenc`; 1

## Notes

  - FATALHARD: 2409.05228's cause is `\ignorespacesafterend`, a no-op here, not amsmath's internals; 1701.04526's is the
    bodies of amsmath's displays, read with live catcodes.
  - NATHBIND: 2511.15558 ends in its Fatal because our array cells ignore a redefined `\@arrayclassz`.
  - CREFFLOATLABEL: a `\label` under another name behind `\caption`; the next token is then read as the literal `\label`.
  - AMSMATCOLSEP: `smallmatrix` and `aligned` too (10pt after each pair, and the space before `&=`): 2003.02320 Fig. 4's
    labels leave their boxes. In drawings of 1 of 3,000 papers.
  - FMFIELDEND: branch `fmfieldend-saved`, reviews `REV_FMFIELDEND*`; worse: macros without arguments (2609.00045,
    1510.03162), names from a stored list (2311.11386), a link after an icon (2604.18394).
  - COPYREQUIREPKG: 2606.02634 (87 Errors) too: its copy of llncs.cls loads tikz and five libraries.
