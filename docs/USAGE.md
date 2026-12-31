# Usage

[← README](../README.md) · [Install](INSTALL.md) · [Building](BUILDING.md) · [docs index](README.md)

**Try it first — no install: [latexml.rs/editor](https://latexml.rs/editor)** — type LaTeX,
see the converted document live.

There are two binaries: `latexml_oxide` converts documents and ships in every prebuilt release; `latexmlmath_oxide`
converts a single formula and comes with `cargo install latexml` or a build from source. `--help` lists every
option. From a checkout, prefix a command with `cargo run --bin latexml_oxide --`.

```bash
# A document → HTML5, with MathML for the math (the format follows the extension)
$ latexml_oxide paper.tex --destination=paper.html

# The same document as an EPUB 3 book
$ latexml_oxide paper.tex --destination=paper.epub

# Experimental: add a UnicodeMath annotation beside Presentation MathML (or use it alone with --nopmml)
$ latexml_oxide paper.tex --unicodemath --destination=paper.html

# One formula → Presentation MathML (--cmml for Content MathML; experimental: --unicodemath)
$ latexmlmath_oxide 'a^2+b^2=c^2'
```

## Output formats

`--format` takes `html5` (or `html`), `xhtml`, `xml`, or `epub` (or `epub3`; a zipped EPUB 3). Without it, the format
follows the `--destination` extension: `.html`, `.xhtml`, `.xml`, `.epub`, and `.zip` (HTML5 packed into a zip
archive).

## Stylesheets

The page links `LaTeXML.css`, written beside it. For the [ar5iv](https://github.com/dginev/ar5iv-css) look, the
prebuilt release binaries and the CLI container image bundle `ar5iv.css`: `--css=ar5iv.css --nodefaultresources`
writes it beside the page in place of `LaTeXML.css` (most of its rules are layered, so `LaTeXML.css`, if kept,
overrides them). A build from source and the cortex-worker image lack it; pass the path to a local copy instead.

A file of a bundled stylesheet or script name next to the `.tex`, else in the working directory, else on `--path`, is
yours when its bytes are neither this version's copy nor an earlier release's: it is used instead of the bundled one
and copied over the destination's, and so is such a file already in the destination, which is kept. Each one is
reported by an `Info:resource:` line; delete it to get the bundled copy. A copy an earlier release wrote is not yours:
the destination gets this version's (a reused output folder is refreshed), and only the destination is ever written,
so an old copy in a source folder that is not the destination stays. An identical copy is not written again. Customize
via `--css`, `--path`, a file next to the `.tex`, or `--nodefaultresources`. An `ar5iv.css` an earlier release wrote
is not recognized and is kept as yours: delete it once after upgrading. With an archive as input or
`--paranoid-input`, a name that leads out of the source's folder (`--css=../x.css`) is looked for from the working
directory and `--path` only.

## Packages, classes and limits

**Packages and classes without a LaTeXML binding are read raw** from the TeX tree (and the document's directory), as
pdflatex reads them; a binding always wins. To get Perl LaTeXML's behaviour instead — bindings only, a missing package
skipped with a warning, an unknown class served by OmniBus — pass `--noincludestyles` (or
`--preload='[norawstyles,norawclasses]latexml.sty'`).

Runaway input stops at these limits:

| Limit | Value | Set with |
|---|---|---|
| conditionals | 480,000,000 (ten times ar5iv's, as the count accumulates over a long document) | latexml.sty's `iflimit` |
| absorbed boxes | 1,299,999 | latexml.sty's `absorblimit` |
| pushback | 5,000,000 tokens | latexml.sty's `pushbacklimit` |
| an argument or macro body as it expands | 5,000,000 tokens | fixed |
| tokens | 20G, raised with the source size | `--token-limit` or latexml.sty's `tokenlimit` (each kept as given) |

`iflimit=0,absorblimit=0` lifts the two limits Perl leaves unset
([OXIDIZED_DESIGN_DIVERGENCES #1080](parity/OXIDIZED_DESIGN_DIVERGENCES.md)).

**Table headers.** A tabular's header rows and columns are guessed (`<thead>`, `thead=` on the cells).
`\usepackage[noguesstabularheaders]{latexml}` in the document or its class turns the guess off, also when a preload
(`--preload=ar5iv.sty`) has already loaded latexml.sty; `\usepackage[guesstabularheaders]{latexml}` turns it back on
(makecell turns it off). The document's option also wins over a preload's own
(`--preload=[noguesstabularheaders]latexml.sty`); a second `\usepackage{latexml}` of the document's keeps its first
one's options, as LaTeX does. `\lxTableColumnHead` and `\lxTableRowHead` mark header cells by hand.

The first conversion with a TeX distribution builds the formats from it once (about 10 s) and
caches them; see [INSTALL.md](INSTALL.md#prebuilt-binaries).

## Sources you did not write

An archive input (`paper.zip`, a `.tar.gz`, `--whatsin=archive`) is always **confined**, and `--paranoid-input`
confines a `.tex` file or a source directory the same way: the document reads only from its own folder (or the
unpacked archive), the destination and site directories, the `--path` directories and the TeX installation. Any other
file it names, by `../` or an absolute path, is refused with an `Error:refused_file` (a `Warning:refused_file` when
the document only tests whether it exists, as `\IfFileExists` does; a name that names no file is missing as before,
but document Lua refuses every outside name, and a name that begins with `//` is always refused outside those folders),
and the current directory answers no bare name; a symbolic link in the folder is followed only to a file inside it. Every file in the
destination's directory is readable too, so give `--dest` a directory of its own: `--dest=out/paper.html`, not a
`--dest=paper.html` run from your home directory. The rule and what it leaves out:
[release/SAFETY.md](release/SAFETY.md#untrusted-input-stays-in-the-job).

## Large documents

`--splitat=chapter` (or `section`, …) writes one page per unit. Every split run streams its pages from the converted
document on disk, and a run of 64 or more pages renders them on up to 8 worker processes, within `--max-memory`.
A conversion into a folder keeps the names given to its images in `LaTeXML-oxide.cache` there (`--nocache` keeps
none). [ENVIRONMENT.md](ENVIRONMENT.md) has the variables that tune both; [INTERMEDIATE_FILES.md](INTERMEDIATE_FILES.md)
lists every file a conversion writes.

`--splitnaming` names the pages: `id` (the default) after the unit's id (`S2.html`), `label` after its first
`\label` (`\label{sec:intro}` gives `sec_intro.html`), `idrelative` and `labelrelative` relative to the parent page,
in folders. `label` and `labelrelative` also give every labelled element its first label as its HTML `id`, so its
links read `sec_intro.html#eq:one`, not `#E1`: stable fragments that survive renumbering. The label is used as
written, relative to its page's own label (`\label{sec:intro.a}` on the page `sec:intro` is `#a`), and unlabelled
elements keep `p1`, `E1` and the like. Perl LaTeXML does the same and leaves it undocumented.

## A site of several documents

Papers, chapters or a paper and its supplement, each converted by itself, refer into one another through a database they
share (`--dbfile`). Scan each into it, the main document first and any document before those whose ids extend its own
(`main` before `main.b`), then render each:

```bash
latexml_oxide --dbfile=site/site.db --documentid=main --dest=site/index.html --prescan main.tex
latexml_oxide --dbfile=site/site.db --documentid=supp --dest=site/supp.html  --prescan supp.tex
latexml_oxide --dbfile=site/site.db --documentid=main --dest=site/index.html --noscan  main.tex
latexml_oxide --dbfile=site/site.db --documentid=supp --dest=site/supp.html  --noscan  supp.tex
```

`\ref`, `\eqref`, `\nameref`, `\autoref`, `\cref` and `\cite` then find the other document's labels and entries, with
their numbers and titles. `--prescan` writes no page; `--noscan` renders from the scan the database holds. With neither, a
run scans and renders at once: convert every document twice, and the second round has all the links.

- Give every document an id of its own, `--documentid`, and the same one in every command: two documents with the
  same id have no links to each other in their navigation, and split into pages they overwrite each other's; a Warning says so.
- A document is known by its `--dest`. When they are in several folders, say in every command which folder is the site:
  `--sitedirectory=site --dest=site/part/supp.html`. Without it `a/index.html` and `b/index.html` are one document, and a
  Warning says so. The database may not be the page or the log.
- The first document scanned is the site's root; the others stand under it in the navigation links.
- A label means the document's own first. One that only several others define leads to the last of them, with a Warning.
- `\externaldocument` (xr, xr-hyper) needs no `.aux` file: with `\externaldocument[S-]{supp}` in `main.tex` and
  `\externaldocument[M-]{main}` in `supp.tex`, the four commands above make `\ref{S-proof}` and `\cite{S-knuth}` lead into
  `supp.html`. `{supp}` is the source `supp.tex`, not the page, named from the folder of the main `.tex` file
  (`{../part/supp}`). The declared documents answer before the rest of the site, the last declaration first, but after the
  document's own labels, also where LaTeX lets a declaration after `\begin{document}` win. An `.aux` file left beside the
  sources is still read: where it holds another number than the page, the page's is printed, but a label that moved to
  something else with the same number keeps the old word ("Equation 2" for section 2).
- After an edit that moves labels, scan that document again (`--prescan`), then render it and those that refer to it
  (`--noscan`). XML made in a first step must keep the source's name: `{supp}` is `supp.xml`, not `second.xml`.
- Where a document cites an entry of a `.bib` that belongs to a document rendered after it, render it once more at the
  end: the entries are made as their document is rendered.
- An index lists the entries of the whole site, so a run also reports a mistake in an entry that only another document
  prints. Keep the entries of a nomenclature in the document that prints it: those of other documents can be missing.
  `\tableofcontents` lists the document's own sections.
- A bibliography lists what its own document cites, and what the documents without a bibliography cite. After an edit that
  adds or drops a citation, scan the edited document again (`--prescan`), then render the bibliography's document, then
  every document that cites into it: until then a page keeps the numbers of the old list.
- A document renamed or removed stays in the database: delete the file and scan again.
- Convert the `.tex` files as above, not a mix of `.tex` files and core XML made earlier: the XML of a document that
  prints no index holds no index entries.

## Your own bindings (`.rhai`)

A binding tells the converter what a package's or class's commands mean. Add your own without a recompile as a Rhai
script named after the file it binds plus `.rhai`: `\usepackage{mypkg}` loads `mypkg.sty.rhai`, a class
`myclass.cls.rhai`, found beside the document or in a `--path=DIR` directory, before any built-in binding of that name;
`--preload=mypkg.sty` loads it for every document. For an archive input, or with `--paranoid-input`, a script that
lies in the source or output folder, or outside the folders the conversion reads, or is a link that leads out of its
source, output or `--path` folder, is not loaded (one `Warning:refused_file` names it): put the script itself, under
the name asked for, in a `--path` folder. A failing binding is reported as `Error:script:<file>.rhai`, located
at its line in that file. Start with the guide, [`parity/RHAI_BINDINGS_GUIDE.md`](parity/RHAI_BINDINGS_GUIDE.md), and
the [Perl | Rust | Rhai cheat sheet](../latexml_contrib/src/script_bindings/CHEATSHEET.md).

A binding can run external programs (`Command`); each run is named by an `Info:script:Command` line. Set
`LATEXML_DISABLE_SHELL_ESCAPE` (any value) to refuse them — required where the input is untrusted, since a `.rhai`
beside a plain `.tex` file or in a source directory loads with it ([`release/SAFETY.md`](release/SAFETY.md)).

## Environment variables

Memory, dumps, graphics, the render workers, TeX Live paths and more: [ENVIRONMENT.md](ENVIRONMENT.md), also the
rustdoc page `latexml::environment`.
