## Rows

v0.8.2:

  - MAINFILEWRAPPER — [io] a `\pdfoutput=1` cover or an `\includepdf` wrapper wins the pdf tie-break, and a body holding
    only `\nocite`/`\bibliography` is a document like any other (shared with Perl; 1803.07519, 1710.11487, 1802.06274,
    1805.05206, 1010.3330); the rule "a body that prints nothing loses" waits for the owner's ruling; 2
  - MAINFILESEVERAL — [io] several numbered top-level documents (a cover, the paper, an erratum) are arXiv's joined PDF;
    ours converts the first only (2202.08381); belongs with issue 1680; 3
  - MAINFILE17 — [io] main-file picks no rule covers yet: the pdf marker picks a secondary document, an extensionless
    `\includegraphics` of a shipped pdf being no marker (shared with Perl; 2305.01922, 1908.05205, 2201.10413); a cover
    letter wins the alphabet (1901.08771); a paper titled "Appendix: …" loses to a class template (2006.06500);
    `arxiv.tex` reading a large `main.tex` (2406.14703); 2

## Notes

- 2012.07498 returns to `paper.tex` with the wrapper and the certain-input rules together: its two 70-byte wrappers lose,
  and the four absent inputs of `sections/method.tex` stand inside a macro's argument.
- The certain-input count is lax on purpose: `{\small \input{tab}}` or an `\input` after a stray `}` is not counted as
  missing though TeX reads it, so such a candidate stays, as in 0.8.0 (minimal input: `{\input{nowhere}}` beside a
  second document).
- A binding a user supplies at run time (`.rhai`) is not asked by the chooser; only the compiled tables are.

## Closes

- MAINFILEMISS — the main-file chooser (`main_tex.rs`, `main_tex/ties.rs`) called an `\input` missing when the
  conversion reads it, and four more of its tie-breaks misread a paper; the paper lost to a stub with status 0 (since
  pull request 1491). Now: `tex_input` finds a name in another letter case by the converter's own lookup
  (`pathname::in_another_case`; 2212.01042, 2309.04716, 2412.13589, 2103.10166); a name a binding answers is found
  (`\input psfig`, `\input{tcilatex}`; astro-ph0002132, astro-ph9809260); an absent `\input` counts only outside every
  brace and conditional of a file TeX certainly reads (1911.01251, 2011.12177, 2301.11934); a `\documentclass` after the
  file's `\end{document}` is no manual (astro-ph9906310, 2009.10129); a reader with no `\begin{document}` but other
  candidates' is their wrapper and loses (2112.13942); a title's note, an appendix it comes with and "Supplement
  Series" announce no supplement (2103.11207, astro-ph9901175). Guards: eleven folders of `repros/main-file/` under
  `main_tex::ties::tests::each_archive_picks_its_main_file`, and the unit tests beside it.
