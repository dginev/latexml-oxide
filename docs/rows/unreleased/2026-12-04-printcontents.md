## Rows

- v0.8.1:
  - PRINTLISTPANEL — (PRINTCONTENTS review R2-B1) a float whose caption sits in a minipage inside a tabular cell (the
    side-by-side layout) never joins `\printlist`: the panel's open-list record is dropped before `adopt_box_caption`
    sets its `inlist` (`titletoc_sty.rs` ~:94-108); pdflatex lists both captions. Fix: pass the pending mark up until
    an element that can hold a caption has its `inlist`; probe `scratch_revPRINTCONTENTS2/q/s4_tabular.tex`; 1

## Notes

- PRINTCONTENTSPAR: the `\par` before a partial table is unconditional, so an empty window still splits a paragraph
  (`WORDBEFORE \printcontents[s]{}{2}[1]{} WORDAFTER`: pdflatex one line, ours two paragraphs).
- TOCDEPTHEMPTY: the kernel's `\setcounter{tocdepth}{-2}\tableofcontents` lists every unit where TeX prints an empty
  table; lists of figures and tables (and `\printlist`) ignore a `tocdepth` below the figure level.
- TOCLISTCONV: subfigures are listed in the list of figures, and a bibliography with no `\addcontentsline` is listed,
  where TeX's defaults list neither; custom list types (`\contentsuse{name}{ext}`) are not probed.
- Partial lists follow document order; TeX lists floats in page order (a float that drifts past `\startlist`).

## Closes

- AR5IVBUGS (f)
