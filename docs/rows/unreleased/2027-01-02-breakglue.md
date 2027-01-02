## Rows

LONG_TAIL:

  - BREAKGLUEREST — [kernel] what the space of a forced break (KNOWN_PERL_ERRORS 1789) leaves. Joined still, as before it: (a) a
    closed address ending in `/` before a word (`\url{http://a.org/}\linebreak two`), a common ending, which a second piece
    (`\url{http://a.org/}\linebreak\url{b}`) needs joined; (b) a word after an open address (`see 10.1234/5\break of`,
    `(www.a.org)\break two`), a list typed by hand (`text\linebreak -item`), `Nord-\linebreak und`. A space too many: (c) what
    goes on after a command: `\textbf{domain\break}-specific`, `domain\break-\textbf{specific}`, `one\break -\'etude`, a
    conditional, `\char` or the end of an `\input` file before the hyphen, `1996\linebreak -1997` (but `1.2\linebreak -0.5`),
    `mole$-$\linebreak cular`, and in a float `domain\linebreak-specific`, as `\lx@float@linebreak` (sect12.rs) puts its row end
    first; (d) an address cut between two letters whose second piece is no `\url`:
    `\url{http://a.org/relatio}\linebreak\path{nal}`, `\nolinkurl`, `\href`, `\texttt`, or is a `\url` behind a second `\break`,
    a brace, `\expandafter` or an `\input`; joined where the second `\url` holds an e-mail, `s3://c` or a bare host (`c.org/y`),
    of which the first two could be told; (e) an e-mail address broken after a dot of its name (`bob.\break best@roma.it`), in
    an author block no longer the author's e-mail: no such use among about 1,000 papers; (f) an `\hbox`, `\mbox`, an `l` cell,
    `\centerline`, a list label and a one-line caption, where TeX prints the words joined; (g) a `\break` at the very end of a
    title, caption, note or address, which a page does not show. (h) `\author{Ann Able \break University of A \break Town A,
    Italy \break ann@a.org}` makes a creator of "Italy" (article), and in llncs the second author of `\and` an affiliation of
    the first: the same before the space, which now makes `Able\break University` read so too; 1

## Notes

- A forced `\linebreak` keeps its penalty on the list outside floats too, so `\lastpenalty` after it is -10000, as in TeX.
- `\clearpage` in a paragraph still joins the words around it: row CLEARPAGEPAR.

## Closes

- BREAKGLUE — guards: the rows of the repros this pull request adds.
