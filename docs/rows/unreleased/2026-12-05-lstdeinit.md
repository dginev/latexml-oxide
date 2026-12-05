## Rows

- v0.8.2:
  - LSTBOXWD — the width of a boxed `\lstinline` is wrong: `\sbox0{\lstinline!x!}\the\wd0` gives 81.75pt where
    pdflatex gives 5.2778pt (base the same); 1704.06338's `\lstsetup` sets `\lstcharwidth` from it. Probe
    `scratch_revLSTDEINIT/p/q1_box.tex`; 1
  - TCBKEEPCAP — tcolorbox `listing remove caption=false` loses the listings caption ("Listing 1: KeptCap" in the PDF,
    nowhere in ours) and the next plain listing is numbered 1 where pdflatex numbers it 2 (base the same). Probe
    `scratch_revLSTDEINIT/p/q2_tcb.tex`; 1

## Notes

- LSTINTERNALS: after LSTDEINIT, a copied `\lst@DeInit` lowers `\lst@newlines` by one per `\lstinline` (pdflatex 0; the
  binding runs neither InitVars hook, listings :701-702), `\lst@maxwidth` stays 0pt (pdflatex 5.2778pt), and
  `\lst@float` is `\relax` at top level (`\ifx\lst@float\relax` true; listings leaves it undefined) — revisit with
  LSTDISPLAYINIT, which lands after this.
- EXPANDLONG: `\ifx` equality of two macros ignores `\long` (`expandable.rs:212-215`); TeX's `call`/`long_call` differ.
