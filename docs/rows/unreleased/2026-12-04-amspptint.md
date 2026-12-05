## Rows

- v0.8.2:
  - AMSTOCINTERNALS — (replaces the row) amsppt.sty:477 `\toc@` is still undefined (1306.2002); a raw copy of
    :444-498 made 1306.2002 Fatal (Document:Malformed, empty output), mechanism not isolated (a plain
    `\setbox0\vbox\bgroup…\egroup` from a macro converts as pdftex does); take the repro from label.def's
    `\@contents@` path; 1

## Notes

- AMSPPTADDTO: `\addto` is defined only when undefined, where amsppt.sty:87 redefines it; babel's `\addto` (loaded
  first) still feeds the size hooks, and babel loaded second redefines it as in TeX (babel.def:1159).
- AMSPPTNOBREAK: amsppt's `\nobreak` (:558-560, swallows the next `\penalty@`) and `\eightsmc`'s load-time cmcsc8
  (:152, :284) are not copied; neither changes the output on the witnesses.
- AMSPPTSPACING: the math parser classifies spacing by absolute font size, so one formula of math0206177 (l.406)
  parses at 8 pt but not at 10 pt (math parked).

## Closes

- AMSPTHOOK
- AMSFOOTMARK
- AMSPPTSUBHEAD
