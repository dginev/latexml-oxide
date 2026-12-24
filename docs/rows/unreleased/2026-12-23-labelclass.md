## Rows

v0.8.2:

  - JGCCEQSECTION — [binding] jgcc.cls numbers equations within sections (2.1), ours through the paper (1): 2002.11920; 1
  - WSIJGMMPRESET — [binding] ws-ijgmmp.cls:596 restarts the equations in each section and prints the number alone
    (`\@addtoreset{equation}{section}`), ours run on: 13 of 34 labels of 2008.05415; 1
  - AASTEX60FLOATS — [binding] aastex6.cls 6.0 restarts and letters its appendix figures and tables (A1), ours go on (13):
    1605.06136, 2005.03045, 1601.05101; 17 papers of the census ship it; 1

LONG_TAIL:

  - COPYAPPENDIXSECTION — [binding] a copy's `\appendix` that gives `\section` a counter of its own (`\renewcommand\section{\refstepcounter{app}…}`)
    leaves the sections their arabic numbers, TeX letters them; synthetic, the papers with this shape are unchanged; 0
  - APPENDIXINGROUP — [numbering] `{\appendix}` or `\appendix` inside an environment gives B for TeX's A. Synthetic; 0
  - COPYAPPENDICES — [binding] `\appendix` inside `{appendices}` does not run the copy's: 2 for A1. Synthetic; 0
  - AASENVAFTER — [binding] a section after AASTeX's `{appendix}` is B, TeX 2. Synthetic; 0
  - APPENDIXATBEGIN — [binding] a copy's `\AtBeginDocument{\renewcommand\appendix…}` is not honoured. Synthetic; 0

  - SPIETHEOREMSECTION — [binding] spie.cls numbers theorems by section, ours through the paper; probe only; 0
  - ROMANTABLES — [binding] the epl and kluwer classes number tables II, III, ours 2, 3; probe only; 0
  - WSPROCSEMPTYAPPENDIX — [binding] a ws-procs9x6 `\appendix` without its title (`\appendix \section{…}`) reads the
    `\section` as the title in TeX; ours heads an untitled appendix; no paper known; 0
  - APPXCOPYSTARLABEL — [digestion] a `\label` after a copy's `\refstepcounter{app}\section*{Appendix A. …}` takes the
    unnumbered heading, ours has no number where TeX has A; probe only (ws-procs' own copies are served); 0

## Notes

  - A copy's `\appendix` written with `\newcommand` is refused (the binding has the name), so its body is kept beside the
    refusal (`state::copy_own_appendix`); one written with `\def` or `\renewcommand` is in the copy's overlay.
  - The IEEE classes keep their own appendix numbering (OD #793): `\lx@IEEE@appendix` calls `\@appendix`, not the copy's.

## Closes

- APPENDIXTWICE (two `\appendix` calls number both sections "A"; 2211.13289, 1201.1947): repro
  `sectioning-frontmatter/appendix_given_twice_starts_at_A_again.tex`
- "appendix.sty: `\appendix` inside `{appendices}` does not restart the letters" (SILENT_LOSS_INVENTORY; 2112.09636)
