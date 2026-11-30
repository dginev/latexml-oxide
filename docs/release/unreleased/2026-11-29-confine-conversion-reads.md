  - **An archive conversion reads only from its roots, and `--paranoid-input` confines a `.tex` file or a source
    directory the same way.** A confined conversion reads its source directory, the whole destination and site
    directories, the `--path` directories and the TeX installation (kpathsea's `$TEXMF` trees and `OSFONTDIR`); a file
    kpathsea finds through a search path set in the environment (`TEXINPUTS`, `BIBINPUTS`, every other variable of its
    format table) is held to the same roots. A file a document names outside them, by `../` or an absolute path, is
    refused with one `Error:refused_file` per name read:
    `\input`, `\include`, `\InputIfFileExists`, `\verbatiminput`, `\lstinputlisting`, `\VerbatimInput`,
    `\includegraphics`, `\includesvg`, `.bib` files and biblatex resources, `\import`/`\subimport`, `\usepackage`,
    `\documentclass`, `\pdfmdfivesum`, and document Lua's reads; a test of whether a file exists (`\IfFileExists`,
    `\openin`, `\pdffilesize`, l3file's `\file_if_exist:nTF`, Lua's `kpse.find_file`) is refused with a Warning and
    takes its not-found branch. A name that names no file is missing, as before (document Lua judges a name by its
    spelling, so it refuses every outside name, existing or not), and an image name such as `/fig.pdf`
    is looked for under each `\graphicspath` directory as TeX looks for it. A `literal:` input reads the TeX
    installation as a file does. A `\graphicspath` or `\input@path` directory outside the roots is dropped with a
    Warning; the working directory answers no bare name unless it is a root. Every `cortex_worker` job is confined. A
    `--dest=out.html` in a directory holding other files lets the document read them (docs/release/SAFETY.md).
    Document Lua is held to the roots by allowlist: every texlua function that reads a named file checks the name
    before it opens it, and every other C function not known to name no file is refused. A resource the document
    asks post to copy (`\lxRequireResource`) is held to the roots too. A symbolic link in a `--paranoid-input` folder is
    followed only to a file inside it, a name with a `..` part is judged where the system opens it, links followed,
    and a `.tex` input's folder stands in for the working directory, so a run started elsewhere is clean. A
    conversion that is not confined is unchanged, `.//x` and `./../x` aside: in every conversion, `.//x` (and
    `././/x`) is read as TeX reads it, `./x` (KNOWN_PERL_ERRORS #1343; OXIDIZED_DESIGN_DIVERGENCES #1183), and
    `./../../x` is the file two levels up, as TeX and Perl read it. Guards
    `perfect_kernel_batchparanoidin::*`, `cortex_worker_untrusted_bindings::cortex_worker_reads_only_from_the_papers_roots`,
    `latexml_core` `util::pathname::tests::confinement_follows_its_guard`.
