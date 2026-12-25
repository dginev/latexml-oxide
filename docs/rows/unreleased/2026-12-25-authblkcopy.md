## Rows

LONG_TAIL:

  - ABLKGLUED — [binding] under authblk a star glued to a number, `\author[1$\star$]`, is not shown on the name, without a
    Warning; with a space, `[1 $\star$]`, a Warning (2601.15665, 2409.16655, 2510.22250; 2607.19812); 1
  - ABLKSUPKEY — [binding] authblk keys written as formulas, `\author[$^{1,2\star}$]` with `\affil[$^1$]`: the affiliations
    are the block's, no author's (2312.15860); 1
  - ABLKNAMES — [frontmatter] names on `\\` lines with `(1)` marks in the text are read as affiliations: one author gets all
    six institutes, the others rows of names (esapub.cls, astro-ph0404596); 2
  - ABLKBLANKAFF — [binding] authblk: `\affil[ ]{Equal work of all}`, which the PDF prints unmarked under the list, goes to
    the last author; 1
  - ABLKPREAMBLE — [binding] authblk's code pasted into the paper's own preamble loses every affiliation without a
    Warning; 1

## Closes

- SR2 (part a; part b is CLASSTITLES's)
- ABLK
