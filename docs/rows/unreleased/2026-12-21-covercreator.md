## Rows

v0.8.2:

  - COVERBOXWRAP — [layout] a line `\hbox to\hsize{\hskip123mm\hbox{…}}` on a cover breaks "CERN-EP/99-120" over two lines and
    leaves "CERN-" outside a phone's window (hep-ex9909044; hep-ex0009010 "CERN-" / "EP/2000-118", "August 28," / "2000";
    hep-ex0001016, hep-ex0603022; the XML is right, stylesheet); 1
  - COVERWIDE — [layout] 1006.5322's cover is 623 px wide in a 390 px window: glas.sty's own 16 cm box, now printed; 1
  - COVERAND — [frontmatter] `\and` in a class's or a document's printing `\author` on a cover prints the word "and" (TeX: a
    new column of the tabular it stands in, an error outside one); 1
  - COVERCHAIN — [frontmatter] inside a cover, `\let\oldauthor\author` over a printing `\author`, then a new `\author` that calls
    it, prints nothing (TeX: the old print and the new one's); 1
  - COVERADDTO — [frontmatter] `\g@addto@macro\titlepage{HEADER}`, and the same on `\endtitlepage`, is ignored on a cover: no
    header, and a footnote counter set back there is not (body note 2, TeX 1); 1
  - COVERTHANKS — [frontmatter] a `\thanks` in a cover's plain text becomes a pubnote without a mark and is not counted (body
    note 1, TeX 2); 1
  - COVERLABELUNTITLED — [references] on a cover without a title, a `\label` in an author's note has no target (TeX "note 1"); 1
  - COVERCLOSEREOPEN — [frontmatter] a printing `\author` on a cover that ends the group its call stands in and prints after it runs
    twice (5 errors, a line of the cover lost; no paper known): count it as run when its undo is refused; 1
  - COVERAMSTHANKS — [frontmatter] amsart's `\thanks` in a title or author printed on a cover steps the footnote number (body note 3,
    TeX 2) and shows a mark: only a `\thanks` that steps it in its class should; 1
  - COVERTWOTITLES — [frontmatter] on the second cover with a title, a bare `\footnotemark` in the author misses its text; 1
  - COVEROWNMAKETITLE — [frontmatter] a document's `\renewcommand\maketitle` holding a `{titlepage}` with `\title` and `\author` makes no
    title and no creator; 1

LONG_TAIL:

  - COVERNEWENV — [frontmatter] a raw class's `\newenvironment{titlepage}` is ignored (the kernel has one already, where
    LaTeX's kernel has none), so its header does not print; `\renewenvironment` and `\def\titlepage` do (OD #629).
    Most such definitions are article.cls's own, which the kernel's stands for: run only one that differs from it; 1
  - COVERSETNUMBER — [references] an untitled cover's `\author` that sets the footnote counter itself and holds a bare
    `\footnotemark`: the `\footnotetext` stays on the cover, the creator's mark without it; 1
  - COVERAFTERPAGE — [layout] `\afterpage{…}` on a cover prints inside the cover (TeX: after it); 1
  - COVERLET — [frontmatter] `\let\title\x` to a printing macro prints on a cover and makes no title (nor `\let\author\x` a
    creator); 1

## Closes

- COVERCREATOR (a class's and a document's own `{titlepage}` code, `\title`, `\author` and address print on the cover, their
  notes live; 1006.5322, 1204.5221, hep-ex9909044; repros sectioning-frontmatter/`cover_*`; OD #629)
