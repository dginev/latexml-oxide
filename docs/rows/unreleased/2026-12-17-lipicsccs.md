## Rows

Filed by the LIPICSCCS batch (the lipics/oasics title-block metadata); each observed on its branch, the same on main.

v0.8.1:

  - LIPICS18AUTHOR — [binding] the v2018-style five-part `\author{name}{affiliations}{email}{orcid}{funding}`
    (lipics-v2018.cls:636, as lipics-v2019's :660) is read as LaTeX's one-argument `\author`: the binding's five-part
    `\author` is gated on lipics-v2019 and later (`lipics_cls.rs` `v2019_or_later`), so the affiliations, emails,
    ORCIDs and funding run into the first body paragraph ("TU Eindhoven, … k.a.buchin@tue.nl0000-0002-3022-7877supported
    by the NWO …", 1806.02647). 8 of popLIPICSCCS's 119 papers: lipics-v2018 1712.05513, 1804.10044, 1807.08242,
    1812.11119, 1901.03575, 2102.05736; lipics-v2018-adapted 1803.04452; lipics_arxiv 1806.02647; 5 of the 30k sample's
    73 lipics papers, about 470 across arXiv. Fix shape: the gate also where the paper's copy defines
    `\def\author#1#2#3#4#5` (covers the adapted and arxiv copies); its own PR; 2
  - LIPICSAUTHORLIST — [frontmatter] lipics/oasics `\author{Ann Able, Bob Baker, Cy Cole}{affiliation}{email}{orcid}{}`
    (five names in one call, 1912.06300 oasics-v2019) is one creator holding every name, with the affiliation, email and
    ORCID, and the honest `merged_creators` Error (pdflatex prints the one line with one ORCID icon; the same for
    lipics-v2021 on main). Fix shape: split at the top-level commas, the affiliation shared (FMWITNESS 2026-11-27); who
    owns the email and the ORCID needs DG's ruling (sharing them invents contacts); 1

v0.8.2:

  - ACMCCSARROW — [binding] PERL-ORIGIN: acmart's `\ccsdesc[500]{Theory of computation~Logic}` is
    `\lx@add@pubnote[role=ccs,name={CCS:~}]{#2}` (Perl acmart.cls.ltxml:151, ours acmart_cls.rs:400), the class's `~`
    digested as a space: "CCS: Theory of computation Logic", where pdflatex prints "CCS Concepts: • Theory of
    computation → Logic." (acmart.cls:1920-1943, which groups the entries by their top level). Fix shape: the lipics
    split-and-join (`lipics_cls.rs` `ccs_levels`) plus acmart's grouping; at most 679 of the 30k sample (the census also
    counts shipped `acmart.cls` copies); 3
  - CLASSIFNAMEXSLT — [post] the classification template shows `@scheme` before `@name`
    (LaTeXML-structure-xhtml.xsl:239-240; Perl's the same, :226-241), so lmcs's
    `<classification name="2012 ACM CCS" scheme="ccs">` (lmcs_cls.rs:143) is headed "ccs" in the HTML. Options: prefer
    `@name` (a divergence from Perl's XSLT, every classification), or lmcs passes its heading as the scheme, as the
    lipics binding now does; 1

LONG_TAIL:

  - LIPICSANONFUNDING — [binding] under `anonymous`, lipics-v2021 prints "Anonymous funding" and "Anonymous
    acknowledgements" for `\funding` and `\acknowledgements` (lipics-v2021.cls:457, :461); ours keeps their text (the
    related version and supplement placeholders are done; funding placement stays with LIPICSACKPOS). Synthetic; 1
  - LIPICSRVLAST — [binding] lipics-v2019/v2021's `\relatedversion`, `\category` and `\supplement` keep only the last
    call (`\def`, 1912.06110's copy :897, :902; lipics-v2021.cls v3.1.3:939), and `\relatedversiondetails` /
    `\supplementdetails` append to that text after `\\` under one heading (:912-917, :955-960); ours makes a pubnote per
    call, each with the heading, so `\relatedversion{A}\relatedversion{B}` shows A and B where pdflatex prints B, and
    `\supplement{X}\supplementdetails{Software}{url}` two "Supplementary Material" pubnotes where pdflatex prints one
    heading over both lines (2107.00761); `\supplement` after `\supplementdetails` keeps only its own text in pdflatex.
    No content lost; 1
  - AUTOREFLATE — [kernel] an autoref name defined after the `\label` it reads is ignored:
    `\section{A}\label{a}\def\sectionautorefname{Sec.}\autoref{a}` prints "section 1" where pdflatex prints "Sec. 1"
    (the tag is fixed when the label is set, not when `\autoref` reads it; a mid-document `\selectlanguage` the same).
    Pre-existing; synthetic; LONG_TAIL; 1

## Closes

- LIPICSCCS (lipics/oasics `\ccsdesc`: one classification per entry, every level joined by " → ", scheme and name the
  class's heading; lipics-v2018's `\subjclass`; `\keywords` an `ltx:keywords`; related version, category and supplement
  labelled pubnotes; oasics-v2019/v2021 bound to the lipics binding; the class's `fleqn` and `autoref` names; OD #1315;
  guards `perfect_kernel_batchlipicsccs::*`, `perfect_kernel_batch68w::lipics_author_five_parts_reach_the_frontmatter`
  re-pinned)
