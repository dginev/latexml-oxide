## Rows

- v0.8.2:
  - AMSREFSALPHA — amsrefs' `alphabetic`/`shortalphabetic` labels (amsrefs.sty:1113, :1121) print `[n]` where the PDF
    prints `[AB06]`; 1410.4173 and the `06_cluster_bibliography` amsrefs fixture (its comment names this row); 1
  - AMSREFSDUPKEY — a `\bib` key given twice keeps one entry silently (E=0 W=0), at the first copy's position with the
    last copy's data; TeX prints both and warns `Duplicate \bib key`. Probe
    `scratch_revAMSREFSORDER/src/p09_dupkey.tex`; 1

## Notes

- AMSREFSTHEBIB: under amsrefs, `{thebibliography}` is `\bibdiv\biblist` (amsrefs.sty:1269-1275), so a `\bib` inside it
  prints where it stands; ours sorts it, as base (repro `scratch_AMSREFSORDER/r3/m/m08_thebib.tex`). Fix: mark it too.
- AMSREFSCITESORT: amsrefs' default `sorted-cites`/`compressed-cites` (amsrefs.sty:1605-1663) are not honoured:
  `\cite{Zeta,Mu,Alpha}` gives `[1, 3, 2]` (PDF `[1–3]`).
- AMSREFSCITENOTE: `\cite{key}*{note}` renders `[2]*p. 3` (PDF `[2, p. 3]`); AMSREFSSTAR: `\bib*` stored entries
  (`\DefineJournal`) are not handled.
