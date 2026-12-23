# One validation framework for every format we write

**Status:** planned for v0.8.2. Nothing of it lands in latexml-oxide before v0.8.1 ships (DG 2026-12-23). The tasks are
the rows VALCRATE to VALJATS at the head of the v0.8.2 worklist in [`SYNC_STATUS.md`](../SYNC_STATUS.md), and SCHEMAMODEL.

## The project

`latexml_validator` becomes a crate and an executable of this workspace. It checks every document latexml-oxide writes
against a RELAX NG schema compiled into the binary: LaTeXML's XML, HTML, XHTML (EPUB pages included) and JATS, with the
MathML and SVG inside them. It needs no Java and no network, and is fast enough to run on every conversion.

It replaces four things:

- the fork of the Nu Html Checker, a Java service, behind ar5iv-editor's `/api/validate`, now switched off;
- `jing`, a Java program, in our guards (`rng_error_count`, `cluster_schema.rs`), in CI and in
  `tools/perfect_kernel/validate.sh`;
- the stub `PostDocument::validate`, which logs a message and checks nothing; the command line refuses `--validate`;
- `trang`, also Java, in `tools/compileschema.sh` (row SCHEMAMODEL).

**What it does not do.** It checks what we promise, not all of HTML: a missing `alt`, misused ARIA or a malformed URL is
the Nu Html Checker's to find. That checker runs separately on pages we generate, and a page is good when both accept it.
EPUBCheck still checks an EPUB's package. No DTDs. TEI has a stylesheet but no schema here, and is out of scope.

## What exists (2026-12-23)

The crate is written and tested in a repository of its own, not published yet. Its engine is `relax-ng`, from
our fork `dginev/barrierlab`, branch `latexml`: ten changes, each drafted as a pull request to `casoon/barrierlab`.

| Format | Schema | State |
|---|---|---|
| LaTeXML XML | our `LaTeXML.rnc`, unchanged | works; does not check ID references yet |
| HTML | `latexml-html.rnc`: our dialect with its `ltx_` classes, MathML Core, SVG 1.1 | works; 102 of 250 papers valid |
| MathML Core alone | the W3C's `mathml4-core.rnc`, corrected by the text of the specification | works |
| XHTML | the HTML dialect with other element names | probed on 9 papers |
| EPUB pages | the HTML dialect, read as XML | probed on 4 papers |
| JATS | the official Journal Publishing schema with MathML 3, unchanged (34 files, public domain) | probed on 9 papers |

- **Agreement:** the engine gives jing's verdict on 2,178 real pages and 4,000 randomly changed pages and formulas; the
  HTML scanner agrees with html5ever on 2,249 pages, except that it also reports control characters.
- **Speed:** a 25 MB page takes 0.13 to 0.19 s and 42 to 57 MB of memory; 34 MB of LaTeXML XML takes 0.29 s and 208 MB.
- **Size:** each compiled schema is about 100 KB, 40 to 50 KB compressed.
- **JATS probe:** the engine compiles versions 1.2 and 1.4 as published and gives jing's verdict on all nine papers. None
  is valid: every one has a `<title>` directly in `<body>`.
- **XHTML probe:** the pages differ from HTML where the stylesheets test `USE_HTML5`: `div` stands for `article`,
  `section`, `nav`, `header`, `footer`, `figure` and `figcaption`. EPUB pages keep the HTML names, but have a `nav` for the
  table of contents inside the article.

## Design

**One path for every format.** A reader turns the document into events (start tag, text, end tag), the engine follows them
through the schema, and facts a grammar cannot state are collected on the way. Nothing builds a tree, and HTML is never
rewritten as XHTML. A format is a row of data, not code of its own: a reader, a schema and the extra checks.

| Part | One for |
|---|---|
| Reader: HTML text | HTML; ours, reporting what a browser would have to repair |
| Reader: XML text | LaTeXML XML, XHTML, EPUB pages, JATS |
| Reader: a libxml2 tree in memory | the conversion itself, before writing; no text is parsed |
| Engine and report | all |
| Unique ids, and links or references to nothing | all; from the schema's ID and IDREF types in XML, as jing does |

- **XHTML is not a second dialect.** Its grammar includes the HTML one and redefines the patterns of the seven elements
  above, so a class or a content rule is stated once.
- **JATS and MathML.** The JATS schema carries MathML 3, so a formula may be good JATS and not be MathML Core. JATS is
  judged by its own schema only.
- **Schemas have one source.** LaTeXML's modules stay in `latexml_core/resources/RelaxNG`. A published crate carries the
  files it embeds ([`CRATES_IO_PUBLISH.md`](CRATES_IO_PUBLISH.md) B3), so the validator's copy is guarded by a drift test.
- **The caller names a format, never a schema.** This holds for the library, the command line and `/api/validate`.
- **Input is untrusted.** Entity declarations are refused, depth and class lists are bounded, and a check stops after 500
  errors and says so.
- **One report.** Every finding has a line and a column. The library returns a list, the executable prints lines or the Nu
  checker's JSON, and a conversion logs Perl's `Error:malformed:document`, once per document, with the first findings.

**Perl.** `Post::Document` validates the XML it is about to post-process (`Post.pm:960-994`), by default
(`Config.pm:486`), against the schema its `RelaxNGSchema` instruction names, else its DTD. It never checks what it writes.
Checking the output goes beyond Perl, which VALCLI records; DTDs are not supported here at all.

## Order of work

Each step is one pull request, and only the steps marked * change a conversion's output.

1. **VALCRATE** — the crate joins the workspace: lints, licences, documentation, tests in `cargo nextest`. ar5iv-editor
   can then merge its waiting branch `schema-only-validation`.
2. **VALXML** — ID and IDREF checks for XML; the guards, CI and `validate.sh` use the crate instead of jing. Every guard
   keeps its count, shown by running both once.
3. **VALCLI** — `--validate` and `--novalidate`, for the XML and for the output, on the tree in memory; off by default.
4. **VALHTML*** — no block element inside a `<span>`: 22 of 250 papers have a table there, 5 a `div`, 5 a `p`.
5. **VALCORE*** — only MathML Core: `columnspacing` (113 of 250 papers), `columnalign` (100), `align`, `rowspacing`,
   `width`. `LaTeXML.css` and ar5iv-css select on the first two to close the gap at an aligned relation, so both get
   the same rules on classes first and keep the old ones for published pages. `mathvariant` other than `normal` on `<mi>`
   (24 papers) goes: the converter already writes a class `ltx_mathvariant_*` beside it, except where a script, fraktur or
   small-caps font class takes its place, and LaTeXML.css misspells four of the class names (`.ltx_mathvariant-fraktur`).
   `menclose` stays with row MENC.
6. **VALXHTML** — the XHTML grammar and the EPUB navigation.
7. **VALJATS*** — the newest JATS schema, then the stylesheet's version and defects. `--format=jats` itself is
   row CLIFORMATS.
8. **SCHEMAMODEL** — `.rnc` to `.rng` and `.rng` to `LaTeXML.model` in Rust, with a drift guard. Independent of the rest.

**Done when** the 250 papers of the measurement above are valid in all four formats or their findings have rows, no test,
CI job or tool of ours starts Java, and a check of a 25 MB page stays under 0.25 s.

## Rulings (DG 2026-12-23)

1. **`--validate` is off by default**, unlike Perl's.
2. **The engine's changes are offered upstream**, each after DG's own review. crates.io takes no git dependency (B2), so
   VALCLI waits until they are released there; what upstream declines we publish as a crate of our own, as with
   `marpa-asf`.
3. **We move away from `mathvariant` in favour of CSS.** The validator accepts only what the text of MathML Core keeps:
   `normal` on `<mi>`.
4. **JATS moves to the newest version** when VALJATS revises its coverage (1.4 today; the stylesheet declares 1.2).

## Risks

- `relax-ng` is young and has one author. The fork means we never wait for it, but we carry what it declines. jing stays
  as the reference in the crate's own optional test, so an engine bug shows.
- The HTML dialect follows our stylesheets, so a new class or element in a stylesheet needs its rule in the same pull
  request. The fixtures' HTML, validated in the suite, makes a forgotten one fail.
