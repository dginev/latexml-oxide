## Closes

  - NEWMINTEDREPEATBEGIN (a `%`-ended `\begin{pythoncode}` line followed by a line `\begin{pythoncode}`: that code line
    was dropped)
  - NEWMINTEDBEGINPOS (the `\begin {pythoncode} junk` shape: the `\begin` line printed as code; the `junk %` shape is
    the note NEWMINTEDBEGINTAIL)

## Notes

  - NEWMINTEDBEGINTAIL: `\begin{pythoncode} junk %` keeps the next line with the commented-line Warning and drops "junk"
    silently, where fvextra Errors (and drops both).
  - NEWMINTEDNEXTLINEOPT: `\begin{pythoncode}%` then `[1, 2] = 13` reads `[1, 2]` as keys (2 Warnings) yet keeps the
    whole line as code; pdflatex takes the options, errs 3 times, prints no line. Same on MAIN1348.
  - LSTREPEATBEGIN: after a `%`-ended `\begin{code}` (or tcolorbox listing), a line repeating the begin is dropped by the
    listings reader's text test, as pdflatex drops it, against our keep rule.
