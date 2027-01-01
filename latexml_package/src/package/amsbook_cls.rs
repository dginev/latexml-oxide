use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: amsbook.cls.ltxml
  // The class's `{titlepage}` keeps the page's columns (amsbook.cls:645-647: `\clearpage` only).
  declare_titlepage_keeps_columns();
  // amsbook.cls:58-60 (amsart.cls alike): `\@classname` is the file that loaded this class, the top of
  // `\@currnamestack` (`\@pushfilename` prepends the loader, latex.ltx); loaded by `\documentclass` that entry is
  // empty and the class names itself. Read here, in the class's own load, not in a file it loads.
  RawTeX!(r"\def\@tempa#1#2\@nil{\edef\@classname{#1}}
\expandafter\@tempa\@currnamestack{}{}{}\@nil
\ifx\@classname\@empty \edef\@classname{\@currname}\fi");
  // Ignorable options (Perl L22-30); `oneside`/`twoside` go on to book's (KNOWN_PERL_ERRORS #469:
  // two-sided by default, amsbook.cls:103-104/:329-330).
  // amsart.cls:97-101 (amsbook.cls the same): the paper options set `\paperheight`/`\paperwidth` (a4paper's `\textheight
  // 54.5pc` aside), which a package read raw tests (layaureo.sty:35) or sizes the page from; `landscape`, declared
  // after them, swaps the sides. Letter paper, the default (`\ExecuteOptions`), is the kernel's.
  DeclareOption!("a4paper", r"\paperheight 297mm\paperwidth 210mm ");
  DeclareOption!("letterpaper", r"\paperheight 11in\paperwidth 8.5in ");
  DeclareOption!("landscape", r"\@tempdima\paperheight \paperheight\paperwidth \paperwidth\@tempdima ");
  for option in ["portrait",
    "draft", "final", "e-only",
    "titlepage", "notitlepage", "onecolumn", "twocolumn",
    "centertags", "tbtags",
    "openright", "openany",
    "makeidx", "nomath", "noamsfonts", "psamsfonts"].iter()
  {
    DeclareOption!(*option, None);
  }
  // Perl L31-34: default ltx_leqno => 1 (left equation numbers), then
  // `leqno` re-asserts, `reqno` clears, `fleqn` sets ltx_fleqn=1. Rust
  // previously declared leqno/reqno/fleqn as no-ops, so amsbook docs
  // with [reqno] still rendered left-numbered equations.
  // amsbook.cls:130-133: `leqno` and `reqno` also go to amsmath, whose own
  // switch sets the tags (DIVERGENCES #336). `leqno` is the default
  // (amsbook.cls:329).
  DeclareOption!("leqno", {
    AssignMapping!("DOCUMENT_CLASSES", "ltx_leqno" => true);
    Digest!("\\PassOptionsToPackage{leqno}{amsmath}")?;
  });
  DeclareOption!("reqno", {
    assign_mapping("DOCUMENT_CLASSES", "ltx_leqno", None::<bool>);
    Digest!("\\PassOptionsToPackage{reqno}{amsmath}")?;
  });
  DeclareOption!("fleqn", { AssignMapping!("DOCUMENT_CLASSES", "ltx_fleqn" => true); });
  execute_options(&["leqno"])?;
  DeclareOption!(None, {
    Digest!("\\PassOptionsToClass{\\CurrentOption}{book}")?;
  });
  // The size options are the class's (ams_support_sty.rs `declare_ams_size_options`).
  ams_support_sty::declare_ams_size_options()?;
  ProcessOptions!();
  // The size option set `\@ptsize` (amsbook.cls:258-296 as amsart.cls); the book binding resets it (book_cls.rs).
  RawTeX!(r"\let\lx@ams@ptsize\@ptsize");
  LoadClass!("book");
  // amsbook.cls:202-203's page (`\textwidth=30pc`, `\columnsep=10pt`; `declare_panel_page`), as amsart's
  // (ams_core_cls.rs): 360pt, in two 175pt columns under `twocolumn` (:122-123 the flag, the later declared of the two).
  {
    let twocolumn = last_declared_class_option(&["onecolumn", "twocolumn"]) == Some("twocolumn");
    if twocolumn {
      RawTeX!(r"\global\@twocolumntrue");
    }
    declare_panel_page(175.0, 360.0, twocolumn)?;
  }
  RawTeX!(r"\let\@ptsize\lx@ams@ptsize");
  ams_support_sty::declare_ams_normal_size()?;
  ams_support_sty::mark_ams_class_compatibility();
  RequirePackage!("ams_support");
  // amsbook.cls:222-223: the class's own indent, 18pt, after the base class's size file.
  RawTeX!(r"\normalparindent=18pt \parindent=\normalparindent");
  // amsbook.cls:1467 (amsproc.cls:1454): theorem heads in small capitals, amsart's are bold
  RawTeX!(r"\def\lx@ams@class@headfont{\scshape}");
  // amsbook.cls:828, amsart's `\mdseries` (amsart.cls:1049)
  RawTeX!(r"\let\@secnumfont\@empty");
  ams_support_sty::amsart_author_storage()?;
  ams_support_sty::amsart_uppercase_nonmath()?;
  ams_support_sty::ams_class_caption_format()?;
  // amsbook.cls carries amsart's internals line for line (:616 `\newbox\abstractbox`, :638-649 `\@setabstract`/
  // `\@setabstracta`, :1090-1121 the contents lines, `\except`/`\for`, `\@keywords`, `\copyrightinfo`): memo-l.cls
  // (`\LoadClass{amsbook}`, its `\tableofcontents` tests `\ifvoid\abstractbox`; 2412.15928, 2511.16188, 1512.07128)
  // and the derived book classes call them. KNOWN_PERL_ERRORS #721.
  ams_support_sty::amsart_class_internals()?;
  // amsbook.cls:870-885, :1249, :1266: sections and floats restart in each chapter without printing its number, the
  // equations count through the book, parts are arabic, sub-subsections are numbered; book's binding, as Perl's, numbers
  // as book.cls (2001.06395, 2001.09075, math0501406, 0807.4242; memo-l 2412.15928, 2208.06467).
  RawTeX!(
    r"\renewcommand\thepart{\arabic{part}}\renewcommand\thesection{\arabic{section}}\setcounter{secnumdepth}{3}%
\@removefromreset{equation}{chapter}\renewcommand\theequation{\arabic{equation}}%
\renewcommand\thefigure{\arabic{figure}}\renewcommand\thetable{\arabic{table}}"
  );

  // Frontmatter/mainmatter/backmatter — Perl L46-56 (no-ops); amsbook.cls:944-948 switches the
  // page numbering, which `\thepage` shows (roman, then arabic). amsbook.cls:946-948 `\backmatter` keeps
  // the chapters numbered, but its matter belongs to no part, as book's (OXIDIZED_DESIGN_DIVERGENCES #1147).
  DefMacro!("\\frontmatter", "\\pagenumbering{roman}");
  DefMacro!("\\mainmatter", "\\pagenumbering{arabic}");
  DefMacro!("\\backmatter", "\\par\\lx@begin@backmatter");
  // (its `\@chapter`, :972, steps the counter whatever the matter)
  AssignValue!("chapters_wait_for_main_matter" => false, Scope::Global);

  // List formatting — Perl L58-72
  DefMacro!("\\@listI", "\\leftmargin\\leftmargini\\parsep 4.5\\p@ plus2\\p@ minus\\p@\\topsep 8.5\\p@ plus3\\p@ minus4\\p@\\itemsep4.5\\p@ plus2\\p@ minus\\p@");
  Let!("\\@listi", "\\@listI");
  DefMacro!("\\@listii", "\\leftmargin\\leftmarginii\\labelwidth\\leftmarginii\\advance\\labelwidth-\\labelsep\\topsep 4\\p@ plus2\\p@ minus\\p@\\parsep 2\\p@ plus\\p@ minus\\p@\\itemsep\\parsep");
  DefMacro!("\\@listiii", "\\leftmargin\\leftmarginiii\\labelwidth\\leftmarginiii\\advance\\labelwidth-\\labelsep\\topsep 2\\p@ plus\\p@ minus\\p@\\parsep\\z@\\partopsep\\p@ plus\\z@ minus\\p@\\itemsep\\topsep");
  DefMacro!("\\@listiv", "\\leftmargin\\leftmarginiv\\labelwidth\\leftmarginiv\\advance\\labelwidth-\\labelsep");
  DefMacro!("\\@listv", "\\leftmargin\\leftmarginv\\labelwidth\\leftmarginv\\advance\\labelwidth-\\labelsep");
  DefMacro!("\\@listvi", "\\leftmargin\\leftmarginvi\\labelwidth\\leftmarginvi\\advance\\labelwidth-\\labelsep");

  // Perl L64-66: description end alias and \upn = \textup
  Let!("\\enddescription", "\\endlist");
  Let!("\\upn", "\\textup");

  // amsbook.cls:303-313: the running-head mark builder the class's
  // `\ps@headings` gives `\chaptermark`/`\sectionmark`/`\partmark`
  // (`\@secmark\markboth\chapterrunhead{}`), and the section number it reads.
  // Marks have no XML form (`\@mkboth` is `\@gobbletwo`), but a class may call
  // its marks: my-thesis.cls:153-160 `\pagestyle{headings}\chaptermark{}` (TeX
  // Live class census 2026-09-24).
  RawTeX!(r"\long\def\@nilgobble#1\@nil{}
\let\@secnumber\@empty
\def\@secmark#1#2#3#4{%
  \begingroup \let\protect\@unexpandable@protect
  \edef\@tempa{\endgroup \toks@{\protect#2{#3}{\@secnumber}}}%
  \@tempa
  \toks@\@xp{\the\toks@{#4}}%
  \afterassignment\@nilgobble\@temptokena\@themark{}\@nil
  \edef\@tempa{\@nx\@mkboth{%
    \ifx\markright#1\the\@temptokena\else\the\toks@\fi}{\the\toks@}}%
  \@tempa}");
});
