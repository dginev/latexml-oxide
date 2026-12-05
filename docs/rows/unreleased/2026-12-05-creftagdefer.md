## Rows

- v0.8.2:
  - CREFMIXEDTYPE — `\cref{s,f}` over a section and a figure prints "sections 1 and 1" where cleveref prints a name per
    type ("section 1 and figure 1"), and a held Error of the later type is not replayed (pdflatex 1, ours 0):
    `cref_multi` (cleveref_sty.rs) never groups by type, as cleveref.sty `\@cref` and Perl crefMulti do. Repro
    `cross-references/cleveref_mixed_type_list_names_each_type_red`; 1
  - CREFTWOCAP — two captions of different types in one minipage (`\caption` then `\captionof{table}`) make one panel
    own both `ltx:tags`: `\cref{fa}` to the figure prints "tab. 1" (pdflatex "fig. 1"), and two figure captions there
    print one number for both labels; the panel split, `tie_held_tags` and the post's name pick must change together.
    Probes `scratch_revDELTA1205/A/a9c_clean.tex`, `a5_two_captions.tex`; base the same; 1
  - NAMECREFEMPTY — `\namecref{f}` of a target whose type name typesets nothing shows "1 C" in the HTML (post
    crossref.rs:878-900 title-chain fallback) where pdflatex prints nothing; base the same. Probes
    `scratch_revCREFTAGDEFER/p/v_emptyerr.tex`, `w_empty.tex`; 1

## Notes

- CREFBOXREPLAY: a `\cref` measured in a box that never reaches the page (`\settowidth`, an unused `\sbox`) replays no
  held Error (pdflatex 2, ours 0); RED `cleveref_reference_in_an_unused_box_replays_red`.
- CREFREPLAYONCE: two references printing one erring held tag give 1 Error, pdflatex 2 (by design, ruling 7e).
- CREFSIBLINGLABEL: a label in a caption-less sibling minipage ties to the outer figure ("Figure 1"; pdflatex "??").
- CPAGEREFNAME: `\cpageref` prints the type name and number (Perl-shaped), cleveref "page 1"; its replay follows ours.
- CREFHANGU81: pdflatex hangs on `\Cref`/`\nameCref` derived from a `\crefname` holding U+0081; not an oracle there.
