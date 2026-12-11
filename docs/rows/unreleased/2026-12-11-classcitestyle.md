## Rows

The CLASSCITESTYLE audit's residuals: class bindings that load natbib without the class's own citation style, where
the style depends on the class's version or options (not one faithful line). Each is the same on main 70870ade456.

v0.8.2:

  - CLASSNATBIBOPTS — [binding] a class binding loads natbib with fewer options than the class, whose choice varies by
    version or option: pnas-new.cls `[numbers,sort&compress]` (1612.08995's :148) or `[numbers,sort&compress,merge,round]`
    (2002.07301's :157, 2606.13799's :180), pnas_new_cls.rs:77 plain; openmoss.cls:62 `[numbers, sort&compress]`
    (2605.12090), openmoss_cls.rs:32 plain; ceurart.cls:2898 `[numbers]` (2212.08130), ceurart_cls.rs:62 plain;
    arximspdf.cls:1458-1461 `[comma]` under `nameyear`, else `[square,comma,numbers,openbib,sort&compress]`
    (0704.1778), arximspdf_cls.rs:57 plain; mdpi.cls:240 `[sort&compress,sectionbib]` and :267-271 a per-journal
    `\bibpunct` (2003.10420; 0912.1688's :86, :112 `\bibpunct{[}{]}{,}{n}{}{}`), mdpi_cls.rs:66 plain; achemso.cls:1396-1398
    `numbers` with `super` or `round` by journal, achemso_cls.rs:79 `sort&compress` only (its comment); the paper's
    copy decides where the versions differ (`shipped_class::class_code_contains`). Minimal input:
    `\documentclass{pnas-new}` with a paper's copy, `\cite{a,b}` and two key-only `\bibitem`s (no class in TeX Live:
    pdflatex only against a paper's copy); 3
  - CLASSCITEOPTSTYLE — [binding] the class picks its citation style from a journal option or layout at
    `\begin{document}`: aipproc.cls:946-955 `\AtBeginDocument{\citestyle{\csname AIP \AIPcitestyleselect citestyle\endcsname}}`
    with :1028-1033 `\bibstyle@arlonum` (superscript numbers) and `\bibstyle@aipproc` ("[1]") (0705.1061), aipproc_cls.rs:70
    plain; myimsart.cls:140-144 `aihp` `\PassOptionsToPackage{numbers,sort&compress}{natbib}` (1401.3408), imsart_cls.rs
    none; sn-jnl.cls:1656-1713 numbers or author-year per reference style (1802.08831), sn_jnl_cls.rs:206 plain (its
    comment); MRM.cls:2441-2442 `[numbers,super]{NJDnatbib}` under `AMA` (2202.01479), mrm_cls.rs:21-22 none;
    WileyNJD-v1.cls:3256, :3747 `\@citestyle` (1511.08547). Minimal input: per class, its option and a two-key `\cite`; 3

Settled by the audit (no change): jmlr.cls:179 `\bibpunct{(}{)}{;}{a}{,}{,}` equals natbib's defaults; aguplus.cls:855-867
embeds natbib 7.0 with `\def\NAT@sort{0}` (natbib's default) and `[`/`]`, as aguplus_cls.rs:32 `[square]`;
fairmeta.cls:59 and selfevolagent.cls:54 `[round,authoryear]` are natbib's defaults; elife.cls:106, ifacconf.cls:1689
plain; bytedance_seed.cls:51 as bytedance_seed_cls.rs:48; quantumarticle, elsarticle, mnras, acmart, REVTeX bind theirs;
kluwer.cls, spie.cls, svproc.cls, pasj00.cls, informs2.cls (its own embedded natbib), aa.cls, svjour.cls, svmult.cls and
elsart.cls call no natbib style; mn.cls (no copy found) loads natbib only through mn2e_support's `usenatbib`.

## Closes

  - AASNOSORT (aastex_cls.rs after `\@citestyle{aas}`: `CITE_SORTCITES`, `CITE_COMPRESS` false, global; guard
    `perfect_kernel_batchclasscitestyle::aas_citations_keep_source_order`)
  - CLASSCITESTYLE (jfm.cls:104-109 ported to jfm_cls.rs, mn2e.cls:1201-1206 `usenatbib` `\bibpunct` to mn2e_cls.rs;
    the audit's residuals are CLASSNATBIBOPTS and CLASSCITEOPTSTYLE above; guards
    `perfect_kernel_batchclasscitestyle::{jfm_class_cites_authoryear_over_numbers, mn2e_usenatbib_citation_punctuation}`)
