use crate::prelude::*;

/// This binding's frontmatter conventions (the observer's, OXIDIZED_DESIGN_DIVERGENCES #837), declared at its load
/// (`declare_frontmatter_conventions`, user ruling 2026-10-28: each binding declares its own):
/// report: its title page (`titlepage`, its default; report.cls:176-198) sets no `\thefootnote`: it prints the notes'
/// marks in the one in force (arabic, titling's `\thanksmarkseries`, none under an emptied `\@makefnmark`), which the
/// kernel declares the title hook as `\maketitle` begins (`latex_constructs::enter_title_page_marks`); without one
/// (`notitlepage`) the kernel declares it `\@fnsymbol` (`declare_fnsymbol_title_block`); either wins over `Body`
pub const FRONTMATTER_CONVENTIONS: FmConventions = FmConventions {
  name: "report",
  binding: "report.cls",
  title_marks: FmTitleMarks::Body,
  // (the kernel family's reading of its `\author`, written: OD #925 — each declaration states its own `written`)
  cite: "report.cls:211 (OD #851, `declare_fnsymbol_title_block`)",
  ..FM_KERNEL_CONVENTIONS
};

LoadDefinitions!({
  // (this binding's frontmatter conventions, first: OXIDIZED_DESIGN_DIVERGENCES #837)
  declare_frontmatter_conventions(&FRONTMATTER_CONVENTIONS);
  LoadPool!("LaTeX");
  //**********************************************************************
  // Option handling
  for option in &[
    "10pt",
    "11pt",
    "12pt",
    "letterpaper",
    "legalpaper",
    "executivepaper",
    "a4paper",
    "a5paper",
    "b5paper",
    "landscape",
    "final",
    "draft",
  ] {
    DeclareOption!(option, None);
  }
  DeclareOption!("onecolumn", r"\@twocolumnfalse\columnwidth\textwidth");
  DeclareOption!(
    "twocolumn",
    r"\@twocolumntrue\columnwidth\textwidth\advance\columnwidth-\columnsep\divide\columnwidth2\relax"
  );
  // Perl report.cls.ltxml L33-34: `openbib`, an inline CSS resource showing bib blocks as blocks.
  DeclareOption!("openbib", {
    RequireResource!(type => "text/css", content => ".ltx_bibblock{display:block;}");
  });
  DeclareOption!("leqno", sub { AssignMapping!("DOCUMENT_CLASSES", "ltx_leqno" => true); });
  // `\input{fleqn.clo}` (fleqn_sty.rs `fleqn_clo`).
  DeclareOption!("fleqn", sub { fleqn_sty::fleqn_clo()?; });

  // Kernel contract (report.cls L52/L98-99/L117): `\newif\if@openright`,
  // default FALSE (\ExecuteOptions{...,openany}). Same cluster + precedent
  // as book_cls.rs.
  RawTeX!(r"\newif\if@openright");
  DeclareOption!("openright", r"\@openrighttrue");
  DeclareOption!("openany", r"\@openrightfalse");

  // report.cls:85-87: two-sided only by option (the kernel's `\@twosidefalse` is the default;
  // KNOWN_PERL_ERRORS #469: Perl's options are no-ops, as book's were for hep-ph0207204).
  DeclareOption!("oneside", r"\@twosidefalse\@mparswitchfalse");
  DeclareOption!("twoside", r"\@twosidetrue\@mparswitchtrue");
  // report.cls:50-51, :92-94: `\if@titlepage`, true unless `notitlepage` (Perl's binding sets it false, its options no-ops), which a
  // class or document may test and which decides its `\maketitle` (report.cls:175-225: `declare_fnsymbol_title_block`, the
  // kernel's `MaketitleRuns::WithoutTitlepage`, TP1c). Declared before ProcessOptions, so the options run.
  RawTeX!(r"\newif\if@titlepage \@titlepagetrue");
  DeclareOption!("titlepage", r"\@titlepagetrue");
  DeclareOption!("notitlepage", r"\@titlepagefalse");
  ProcessOptions!();
  // The page a float's panels are set in rows against (the panel grid rule, `declare_panel_page`): report.cls's in two
  // columns, as its size file sets it for the paper and size options (`standard_class_twocolumn_page`: 229.5pt
  // columns of a 469pt text on letter paper, 221/452pt on A4), when report is the document's class (review rev79c2
  // finding 1: a `figure*` stated 2 columns where the PDF gives 2.044). One column is the registers' page.
  declare_standard_class_page("report")?;
  engine::latex_constructs::declare_standard_class_lists("report")?;
  engine::latex_constructs::declare_standard_class_normal_size("report");
  // report.cls L318-327: \@endpart, called by \@part/\@spart — raw classes built on
  // this class invoke it directly (toptesi.sty L448; witness toptesi-example
  // L265 \part). The two-sided blank verso is page furniture: it counts a page,
  // without the `\null` box's empty paragraph (as book_cls.rs).
  RawTeX!(
    r"\def\@endpart{\vfil\newpage
  \if@twoside\if@openright\thispagestyle{empty}\newpage\fi\fi
  \if@tempswa\twocolumn\fi}"
  );

  //**********************************************************************
  // Document structure.
  RelaxNGSchema!("LaTeXML");
  RequireResource!("ltx-report.css");

  // This makes the authors appear on 1 line;
  // for derived classes with multiple lines, map this to undef and add ltx_authors_multiline
  AddToMacro!("\\lx@maketitle@body", "\\ltx@authors@oneline");
  // report.cls's title block: `\@fnsymbol` marks only under `notitlepage` (`titlepage` is the default), the footnote
  // counter reset after it, when report is the document's class.
  engine::latex_constructs::declare_fnsymbol_title_block("report", Some(true))?;

  def_macro(
    T_CS!("\\@ptsize"),
    None,
    Tokens::new(ExplodeText!(standard_class_ptsize("report").to_string())),
    None,
  )?;
  DefMacro!("\\@pnumwidth", "1.55em");
  DefMacro!("\\@tocrmarg", "2.55em");
  DefMacro!("\\@dotsep", "4.5");
  // report.cls: `\setlength\abovecaptionskip{10\p@}`; Perl's stub is 0 (the glue `\@makecaption` sets above a caption)
  DefRegister!("\\abovecaptionskip" => Glue!("10pt"));
  DefRegister!("\\belowcaptionskip" => Glue::new(0));
  DefRegister!("\\bibindent" => Dimension::new(0));

  TeX!(
    r"
\newif\if@restonecol"
  );

  //**********************************************************************
  // The core sectioning commands are defined in LaTeX.pm
  // but the counter setup, etc, depends on report
  SetCounter!("secnumdepth", Number::new(2));
  NewCounter!("part",          "document",      idprefix => "Pt",  nested => vec!["chapter"]);
  NewCounter!("chapter",       "document",      idprefix => "Ch",  nested => vec!["section"]);
  NewCounter!("section",       "chapter",       idprefix => "S",   nested => vec!["subsection"]);
  NewCounter!("subsection",    "section",       idprefix => "SS",  nested => vec!["subsubsection"]);
  NewCounter!("subsubsection", "subsection",    idprefix => "SSS", nested => vec!["paragraph"]);
  NewCounter!("paragraph",     "subsubsection", idprefix => "P",   nested => vec!["subparagraph"]);
  NewCounter!("subparagraph", "paragraph", idprefix => "SP", nested => vec!["equation", "figure", "table"]);
  NewCounter!("footnote", "chapter");

  DefMacro!("\\thepart", "\\Roman{part}");
  DefMacro!("\\thechapter", "\\arabic{chapter}");
  DefMacro!("\\thesection", "\\thechapter.\\arabic{section}");
  DefMacro!("\\thesubsection", "\\thesection.\\arabic{subsection}");
  DefMacro!(
    "\\thesubsubsection",
    "\\thesubsection.\\arabic{subsubsection}"
  );
  DefMacro!("\\theparagraph", "\\thesubsubsection.\\arabic{paragraph}");
  DefMacro!("\\thesubparagraph", "\\theparagraph.\\arabic{subparagraph}");

  def_macro_noop("\\chaptermark{}")?;
  // `\@makeschapterhead{title}` typesets an unnumbered chapter head (report.cls:369-378);
  // classes and packages call it directly for their own starred heads — a
  // renewed `theindex` (ryethesis.cls:481-490 `\begin{multicols}{2}[\@makeschapterhead
  // {\indexname}…]`), toc/lof renewals, apacite, sectsty. It is `\@schapter`'s
  // dispatch (latex_constructs_rust_only.rs), as the class's `\@schapter` is this
  // head plus `\@afterheading`; article.cls has none (texilikechaps.sty:89 tests
  // `\@ifundefined{@makeschapterhead}` to detect a chapter class).
  DefMacro!(
    "\\@makeschapterhead{}",
    "\\@startsection{chapter}{0}{}{}{}{}*{#1}"
  );

  NewCounter!("equation",       "chapter",  idprefix => "E");
  NewCounter!("@equationgroup", "document", idprefix => "EG", idwithin => "section");
  NewCounter!("figure",         "chapter",  idprefix => "F");
  NewCounter!("table",          "chapter",  idprefix => "T");
  DefMacro!(
    "\\theequation",
    r"\ifnum\c@chapter>\z@\thechapter.\fi \arabic{equation}"
  );
  DefMacro!(
    "\\thefigure",
    r"\ifnum\c@chapter>\z@\thechapter.\fi \arabic{figure}"
  );
  DefMacro!(
    "\\thetable",
    r"\ifnum\c@chapter>\z@\thechapter.\fi \arabic{table}"
  );
  // article.cls:457/469 (report.cls, book.cls alike) define `\fnum@figure`/`\fnum@table`; letter.cls, without floats,
  // has none, but a letter document gets these through the OmniBus fallback (OD #579). Perl's classes define neither
  // and compose the tag in `\lx@@fnum@@`. Code that takes their current body needs one: babel's ini caption templates
  // (babel.sty:2959-2965, `\gdef\fnum@table{…{\[fnum@table]}…}`) captured the undefined token itself, so the new
  // `\fnum@table` called itself and the caption's `\refstepcounter` looped (2605.29738, Lithuanian on demand; Perl
  // loops too, KNOWN_PERL_ERRORS #654). Each is the tag LaTeXML composes, so a caption reads as before
  // (OXIDIZED_DESIGN_DIVERGENCES #579).
  DefMacro!("\\fnum@figure", "\\lx@@fnum@@{figure}");
  DefMacro!("\\fnum@table", "\\lx@@fnum@@{table}");
  SetCounter!("tocdepth" => Number::new(2));

  DefMacro!("\\theenumi", "\\arabic{enumi}");
  DefMacro!("\\theenumii", "\\alph{enumii}");
  DefMacro!("\\theenumiii", "\\roman{enumiii}");
  DefMacro!("\\theenumiv", "\\Alph{enumiv}");
  DefMacro!("\\labelenumi", "\\theenumi.");
  DefMacro!("\\labelenumii", "(\\theenumii)");
  DefMacro!("\\labelenumiii", "\\theenumiii.");
  DefMacro!("\\labelenumiv", "\\theenumiv.");

  // The class's names (report.cls:712-722), in its own load as the real class has them, with the values LaTeXML's
  // kernel predefines (Perl assigns only report.cls.ltxml:100 `\bibname` here, the rest in
  // latex_constructs.pool.ltxml:719-722, "these actually should be in article/report/book"): a stand-in's copy that
  // `\LoadClass`es report finds them defined, so its `\newcommand` of one is LaTeX's "already defined"
  // (`state::ClassLoadFrame`, OXIDIZED_DESIGN_DIVERGENCES #732).
  DefMacro!("\\contentsname", "Contents");
  DefMacro!("\\listfigurename", "List of Figures");
  DefMacro!("\\listtablename", "List of Tables");
  DefMacro!("\\bibname", "Bibliography");
  DefMacro!("\\indexname", "Index");
  DefMacro!("\\figurename", "Figure");
  DefMacro!("\\tablename", "Table");
  DefMacro!("\\partname", "Part");
  DefMacro!("\\chaptername", "Chapter");
  DefMacro!("\\appendixname", "Appendix");
  DefMacro!("\\abstractname", "Abstract");

  AssignMapping!("BACKMATTER_ELEMENT", "ltx:bibliography" => "ltx:chapter");

  Tag!("ltx:appendix", auto_close => true);
  DefMacro!(
    "\\appendix",
    "\\lx@class@appendix{chapter}{\\gdef\\@chapapp{\\appendixname}}"
  );
  DefMacro!("\\@appendix", "\\lx@begin@appendix"); // (as article_cls.rs)
  DefPrimitive!("\\lx@begin@appendix", {
    start_appendices("chapter");
  });
  // report.cls:277 `\newcommand\@chapapp{\chaptername}` (`\appendix` re-points it to
  // `\appendixname`): classes built on this one print it in their headings
  // (utexasthesis; class census 2026-09-24).
  DefMacro!("\\@chapapp", "\\chaptername");

  //======================================================================
  DefPrimitive!("\\tiny",         None, font => {size => 5 });
  DefPrimitive!("\\scriptsize",   None, font => {size => 7 });
  DefPrimitive!("\\footnotesize", None, font => {size => 8 });
  DefPrimitive!("\\small",        None, font => {size => 9 });
  DefPrimitive!("\\normalsize",   None, font => {size => 10 });
  DefPrimitive!("\\large",        None, font => {size => 12 });
  DefPrimitive!("\\Large",        None, font => {size => 14.4 });
  DefPrimitive!("\\LARGE",        None, font => {size => 17.28 });
  DefPrimitive!("\\huge",         None, font => {size => 20.74 });
  DefPrimitive!("\\Huge",         None, font => {size => 29.8 });
  // size10.clo:54 (every `size*.clo`): `\normalsize` is EXECUTED right after
  // the size commands are defined, which is what sets `\@currsize` to the size
  // command itself (latex.ltx:14107 `\let\@currsize#1` via `\@setfontsize`;
  // our size switch lets it in dialect.rs). `\ifx\@currsize\normalsize` then
  // holds from the start (ltugboat's `\SMC` cascade, latex-doc-ptr; Gemini L5).
  Digest!("\\normalsize")?;
  // report.cls:122, after the size file: a stretch set before the class ends here, for a binding that
  // stands on this one before the file (`read_standard_size_file`).
  if lookup_string(engine::latex_constructs::DOCUMENT_CLASS_BINDING) == "report" {
    RawTeX!(r"\def\baselinestretch{}");
  }
  // report.cls `\let\@openbib@code\@empty` (article.cls:585) — the default
  // the `openbib` option overrides; a copied `thebibliography` body reads it
  // (mciteplus_doc; Perl's class binding lacks the default too).
  RawTeX!(r"\let\@openbib@code\@empty");
});
