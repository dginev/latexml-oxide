use crate::{engine::latex_constructs::is_document_class, prelude::*};

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: revtex4.cls.ltxml — RevTeX 4 document class
  // REVTeX 4.0 itself, not the 4.2 this binding also serves (the name it loads under, read before the classes it loads)
  let revtex4_0 = Expand!(Tokens!(T_CS!("\\@currname"))).to_string() == "revtex4";

  // Generally ignorable options
  for option in [
    "overload", "showpacs", "noshowpacs",
    "showkeys", "noshowkeys", "balancelastpage", "nobalancelastpage",
    "bibnotes", "nobibnotes",
    "footinbib", "nofootinbib",
    "superbib", "citeautoscript", "raggedbottom", "flushbottom", "tightenlines",
    "lengthcheck", "fleqn", "floats", "endfloats",
    "titlepage", "notitlepage", "groupedaddress", "unsortedaddress", "runinaddress",
    "superscriptaddress", "byrevtex", "floatfix", "nofloatfix", "ltxgridinfo",
    "outputdebug", "raggedfooter", "newabstract", "oldabstract",
    // Perl L29: `endfloats*` (starred) alongside `endfloats`.
    "endfloats*",
    // sub-styles
    "aps", "pra", "prb", "prc", "prd", "pre", "prl", "prstab", "rmp",
    "osa", "osameet", "opex", "tops", "josa",
  ].iter() {
    DeclareOption!(*option, None);
  }
  // The front matter's footnote marks (revtex4_support_sty.rs `\frontmatter@thefootnote`): letters under
  // `altaffilletter`, symbols by default and under `altaffilsymbol` (revtex4-1.cls:5955-5957, revtex4.cls:3934-3937,
  // revtex4-2.cls:5976-5978).
  DeclareOption!("altaffilletter", {
    assign_value("revtex@altaffilletter", true, Some(Scope::Global));
  });
  DeclareOption!("altaffilsymbol", {
    assign_value("revtex@altaffilletter", false, Some(Scope::Global));
  });
  // REVTeX 4.2's `aapm` society (aapm4-2.rtx; REVTeX 4.0 has no aapm.rtx). The society and journal, which the section
  // numbers depend on (the `rmp` journal, apsrmp4-2.rtx:124-148, revtex4's rmp.rtx:113-122; `aapm`, aapm4-2.rtx:290-314;
  // PRL's and AIP `cp`'s `secnumdepth`), are read from the options as the class reads them
  // (`revtex4_support_sty::selected_journal`).
  if !revtex4_0 {
    DeclareOption!("aapm", None);
  }
  // The options that number the sections and equations (`revtex4_support_sty::define_section_numbers`): `eqsecnum`
  // (revtex4-2.cls:6057-6064, revtex4.cls:3836-3840) and `secnumarabic` (revtex4-2.cls:6068-6071, revtex4.cls:3987).
  for option in ["eqsecnum", "secnumarabic"] {
    DeclareOption!(option, {
      assign_value(&s!("revtex@opt@{option}"), true, Some(Scope::Global));
    });
  }
  // The options that decide whether the class prints the `\preprint` numbers (revtex4-1.cls:5856-5909, revtex4.cls
  // :3847-3892, revtex4-2.cls alike): `preprint` (and `manuscript`, `checkin`) set the preprint style, which prints
  // them unless `nopreprintnumbers` (in REVTeX 4.0 even then, :3811-3812); `preprintnumbers` prints them in any style
  // (revtex4_support_sty.rs `preprint_printed`).
  for option in ["preprint", "manuscript", "checkin"] {
    DeclareOption!(option, {
      assign_value("revtex@preprintsty", true, Some(Scope::Global));
    });
  }
  DeclareOption!("preprintnumbers", {
    assign_value("revtex@preprintnumbers", Stored::Bool(true), Some(Scope::Global));
  });
  DeclareOption!("nopreprintnumbers", {
    assign_value("revtex@preprintnumbers", Stored::Bool(false), Some(Scope::Global));
  });

  // Perl revtex4.cls.ltxml L40-45:
  //   my @revtex_toload = ();        # EMPTY by default
  //   foreach my $pkg (qw(amsfonts amssymb amsmath)) {
  //     DeclareOption($pkg,   sub { push(@revtex_toload, $pkg); });
  //     DeclareOption("no$pkg", sub { @revtex_toload = grep {…} … }); }
  // i.e. amsfonts/amssymb/amsmath are only loaded if the user explicitly
  // passes that option to `\documentclass`. The earlier Rust port flipped
  // the default to TRUE — its comment claimed to mirror Perl's
  // `@revtex_toload = (amsfonts,amssymb,amsmath)` default, but Perl's
  // actual literal is `()`. The flip caused papers that don't opt in to
  // amsmath to nevertheless get amsmath's `\cases` redefinition, which
  // then mis-parses plain TeX `\cases{X & Y \cr}` and cascades into
  // `unexpected:\end{equation}` + downstream `unexpected:_/^`. RUST
  // REGRESSION — Perl-faithful fix: empty default, positive option ⇒
  // set load=true.
  for pkg in ["amsfonts", "amssymb", "amsmath"].iter() {
    let pkg_owned = pkg.to_string();
    DeclareOption!(*pkg, {
      assign_value(&s!("revtex_load_{}", pkg_owned), true, Some(Scope::Global));
    });
    let nopkg = s!("no{}", pkg);
    DeclareOption!(&nopkg, {
      assign_value(&s!("revtex_load_{}", pkg), false, Some(Scope::Global));
    });
  }

  // Perl L47-49: osajnl also pushes `graphics` onto @revtex_toload (deferred
  // load) and DefMacros \ocis -> \pacs. Defer graphics like the AMS bundle.
  DeclareOption!("osajnl", {
    assign_value("revtex_load_graphics", true, Some(Scope::Global));
    DefMacro!("\\ocis", "\\pacs");
  });

  // The `aip` society (revtex4-2.cls `\@process@society`) picks AIP's
  // bibliography style (`implicit_bibstyle`); the class ignores it otherwise.
  DeclareOption!("aip", {
    assign_value("revtex_society", pin("aip"), Some(Scope::Global));
  });
  // Rev. Mod. Phys. has its own style (rmp.rtx:192, apsrmp4-2.rtx:217 `\def\@bibstyle{apsrmp\substyle@post}`).
  DeclareOption!("rmp", {
    assign_value("revtex_society", pin("rmp"), Some(Scope::Global));
  });
  // Anything else is for article
  DeclareOption!(None, {
    Digest!("\\PassOptionsToClass{\\CurrentOption}{article}")?;
  });

  // REVTeX4-1/4-2 declare `author-year` / `numerical` and DEFAULT to numerical
  // (revtex4-2.cls L6022-6024, revtex4-1.cls L6001-6003 → `\@booleanfalse
  // \authoryear@sw`), i.e. bracketed numeric citations like the PDF. (Bare
  // revtex4 4.0 has no such toggle and is numeric too.) Neither Perl's revtex4*
  // bindings nor natbib's own default honor these class options, so oxide
  // SURPASSES Perl here to match the real class + PDF. The chosen style is
  // queued onto natbib below; a later `\setcitestyle` / `\bibpunct` still
  // overrides it, exactly as in Perl. html_feedback #6609, witness arXiv 2606.09494.
  DeclareOption!("numerical", {
    assign_value("revtex_cite_style", pin("numbers"), Some(Scope::Global));
  });
  DeclareOption!("author-year", {
    assign_value("revtex_cite_style", pin("authoryear"), Some(Scope::Global));
  });
  // revtex4-2.cls:6207-6214 `\DeclareOption{linenumbers}{\appdef\class@documenthook{\RequirePackage{lineno}…\linenumbers}}`:
  // the option loads lineno at the document's start, and papers given it call `\nolinenumbers`, `{linenomath}`
  // (revtex4-1 and revtex4-2 papers of run 353: 16 + 16 with the option and lineno's commands undefined; 1010.3732,
  // 1209.2541, 2003.07846, 2010.12920). Without the option the class loads none: a paper calling them then errs in
  // pdflatex too. Perl's binding lacks the option (KNOWN_PERL_ERRORS #697).
  if !revtex4_0 {
    DeclareOption!("linenumbers", {
      assign_value("revtex_linenumbers", true, Some(Scope::Global));
    });
  }
  if !revtex4_0 {
    // revtex4-1.cls:6194-6198, revtex4-2.cls:6215-6219: `nomerge` turns natbib's entry merging off.
    DeclareOption!("nomerge", {
      assign_value("revtex_nomerge", true, Some(Scope::Global));
    });
  }
  assign_value("revtex_cite_style", pin("numbers"), Some(Scope::Global));
  ProcessOptions!();
  LoadClass!("article");
  // The page a float's panels are set in rows against (the panel grid rule, `declare_panel_page`): REVTeX's, as
  // pdflatex gives it — 510pt in two 246pt columns under `twocolumn` (and revtex4-2's `reprint`; REVTeX 4.0 has no such
  // option), one column of 510pt otherwise; 11pt and 12pt type (`preprint`, `manuscript`, `checkin`, `aip`'s default:
  // `revtex4_page`) set 468pt, in two 229pt columns where `twocolumn` or a `reprint` given before it sets two
  // (`[preprint,twocolumn]`; review rev78x2 finding 4), a later `reprint` undoing it — the options as given, the last
  // standing; `\onecolumngrid`/`\twocolumngrid` regions follow (revtex4_support_sty.rs). Witnesses 1702.02527,
  // 2504.07193 (one column), 2308.02289 (absolute widths against the 246pt column), 2504.20901, 2504.06175
  // (`\onecolumngrid` regions).
  {
    let reprint: &[&str] = if is_document_class("revtex4") { &[] } else { &["reprint"] };
    let preprint = matches!(
      last_class_option(&[&["preprint", "manuscript"], reprint].concat()),
      Some("preprint" | "manuscript")
    );
    let twocolumn = matches!(
      last_class_option(&[&["twocolumn", "onecolumn"], reprint].concat()),
      Some("twocolumn" | "reprint")
    );
    let (column, text) = revtex4_page(preprint);
    declare_panel_page(column, text, twocolumn)?;
    declare_revtex4_body_size(preprint);
    if twocolumn && is_document_class("revtex4") {
      declare_column_before_title();
      AddToMacro!("\\lx@maketitle@body", r"\lx@page@known");
    }
    // (`galley` sets one 246pt column, pdflatex's, where this page is 510pt: no line or width is stated from it)
    if given_class_options().iter().any(|option| option == "galley") {
      declare_page_unverified();
    }
  }
  // REVTeX's floats are centred (revtex4-2.cls:6770-6772, revtex4.cls:5355-5357
  // `\appdef\@xfloat@prep{\appdef\@parboxrestore{\centering}}`): a `\\` in them is `\@centercr`
  // (`declare_panel_floats_centred`).
  declare_panel_floats_centred();
  // Its abstract is set across the page, in the title block (revtex4-2.cls:2548-2553, revtex4.cls alike:
  // `\columnwidth\textwidth \hsize\columnwidth \@parboxrestore`; `declare_abstract_across_page`).
  declare_abstract_across_page();
  // Queue the citation style onto natbib rather than pre-loading natbib here.
  // `numbers` gives the numeric `[N]` refnum + square/comma inline; `author-year`
  // leaves natbib's own author-year (round/semicolon) default. `\PassOptionsToPackage`
  // is used ON PURPOSE instead of a direct `RequirePackage("natbib", [numbers])`:
  // pre-loading natbib here loads it BEFORE revtex4_support's hyperref, and that
  // load-order flip perturbs allocation enough to trip a latent libxml heisenbug
  // (intermittent SIGSEGV in the multiline_class_options structure test, whose
  // output is unchanged). Queuing keeps natbib in its original position inside
  // revtex4_support (after hyperref), so only the option changes. html_feedback #6609.
  if lookup_string("revtex_cite_style") == "numbers" {
    Digest!("\\PassOptionsToPackage{numbers}{natbib}")?;
  }
  // revtex4.cls:5480 and revtex4-2.cls:7042 `\RequirePackage[sort&compress]{natbib}`: a citation's numbers sorted, a
  // run of three or more joined with an en dash ("[1–3]"; natbib_sty.rs, KNOWN_PERL_ERRORS #1072). Guard
  // `perfect_kernel_batch78j::revtex_citations_sort_and_compress`.
  Digest!("\\PassOptionsToPackage{sort&compress}{natbib}")?;
  // REVTeX 4.0's own rule for printing a `\preprint` (revtex4_support_sty.rs `preprint_printed`).
  if revtex4_0 {
    assign_value("revtex@preprint@v4.0", true, Some(Scope::Global));
    // A name's `\footnote` prints `\frontmatter@thefootnote` (revtex4.cls:4729) at a counter `\thanks`, `\email` and
    // `\altaffiliation` step too (`\frontmatter@footnote`, :4558-4583), uncounted here: marked only given its number
    // (OD #1053; 1607.07280's `\footnote[1]`; review revSHMARKb)
    assign_value("lx_title_footnote_given_marks_only", true, Some(Scope::Global));
  } else {
    // REVTeX 4.2 sets a name's `\footnote` in its minipage letters (revtex4-2.cls:487-488), or drops it under `reprint`,
    // not in 4.0's `\frontmatter@thefootnote` (revtex4.cls:4726-4729): no title mark (OD #1053; 2301.00220)
    assign_value("lx_title_footnote_own_marks", true, Some(Scope::Global));
  }
  RequirePackage!("revtex4_support");
  if !revtex4_0 {
    revtex4_support_sty::declare_revtex41_title_marks("4-2")?;
  }
  switch_off_author_block_after_maketitle()?;
  define_frontmatter_note_lists()?;
  // revtex4-1.cls:7046, revtex4-2.cls:7067 `\let\NAT@merge\thr@@`: `\cite{a,*b}` merges b's entry into a's
  // (`natbib_sty::natbib_merge_citations`; REVTeX 4.0 does not merge). 1808.00247.
  if !revtex4_0 && !lookup_bool("revtex_nomerge") {
    natbib_sty::natbib_merge_citations("\\thr@@", false)?;
  }
  revtex4_support_sty::define_section_numbers(if revtex4_0 { "" } else { "4-2" })?;
  revtex4_support_sty::define_footnote_symbols(if revtex4_0 { "" } else { "4-2" })?;
  revtex4_support_sty::record_implicit_bibstyle(if revtex4_0 { "" } else { "4-2" });
  revtex4_support_sty::retire_option_handlers();
  revtex4_support_sty::switch_longtable(revtex4_0)?;
  if revtex4_0 {
    // revtex4.cls:4092-4094: REVTeX 4.0 groups the addresses unless an address option said otherwise.
    RawTeX!(r"\@ifxundefined\groupauthors@sw{\clo@groupedaddress}{}");
    // `\bm` waits for `\begin{document}` (revtex4.cls:6030-6032; 4.2 defines it at load, revtex4-2.cls:7586).
    revtex4_support_sty::defer_bm_to_begin_document()?;
    // revtex4.cls:5544-5547: `\onlinecite` runs the `\citealp` of the moment, a paper's own too.
    RawTeX!(
      r"\def\@onlinecite{\citealp}\DeclareRobustCommand\onlinecite{\@onlinecite}"
    );
  } else {
    revtex4_support_sty::define_float_repair()?;
    // The REVTeX 4.2 internals documents call, `\doi` among them (`define_revtex41_internals`).
    revtex4_support_sty::define_revtex41_internals()?;
  }
  // REVTeX 4.0 sets an `\email` or `\homepage` address with `\url`, the `\texttt` its `\href` falls back to
  // (revtex4.cls:4476-4493), so its `_` and `~` read as typed (1001.1076 "aiwen_fan@pku.edu.cn"). REVTeX 4.2, which
  // this binding also serves, sets it in the current font (revtex4-2.cls:1980, its `\href` = `\@href`), as
  // revtex4_support_sty.rs's commands do; `%` other in the address, as `\sanitize@url` makes it (`UrlSemiverbatim`); the
  // footnote part it joins as there (`\lx@revtex@fn@tag`).
  if revtex4_0 {
    DefMacro!("\\email[Default:\\lx@contact@email@name] AddressOrNext UrlSemiverbatim:typeset", "\\lx@add@email[name={#1}]{\\lx@address@urlfont{#2}}\\lx@revtex@fn@tag\\lx@revtex@left@out{email}{#1}{#2}");
    DefMacro!("\\homepage[Default:\\lx@contact@url@name] AddressOrNext UrlSemiverbatim", "\\lx@add@url[name={#1}]{\\lx@address@urlfont{#2}}\\lx@revtex@fn@tag\\lx@revtex@left@out{url}{#1}{#2}");
    DefMacro!("\\@email{} Semiverbatim:typeset", "\\endgroup\\lx@add@email[name={#1}]{\\lx@address@urlfont{#2}}\\lx@revtex@fn@tag\\lx@revtex@left@out{email}{#1}{#2}");
    DefMacro!("\\@homepage{} Semiverbatim", "\\endgroup\\lx@add@url[name={#1}]{\\lx@address@urlfont{#2}}\\lx@revtex@fn@tag\\lx@revtex@left@out{url}{#1}{#2}");
  }

  // Perl L58: deferred RequirePackage of @revtex_toload. Apply tracked flags.
  // Load AMS packages BEFORE the `.rty` input — Perl revtex4.cls.ltxml runs
  // `map { RequirePackage($_) } @revtex_toload` (L58) before the L61-62
  // `\jobname.rty` load, so a paper-local `.rty` using an AMS macro (e.g.
  // `\DeclareMathOperator`) finds it defined. Faithful order (sister fix to
  // revtex4_1_cls.rs, witness 1508.02642).
  for pkg in ["amsfonts", "amssymb", "amsmath"].iter() {
    if lookup_bool(&s!("revtex_load_{}", pkg)) {
      RequirePackage!(*pkg);
    }
  }
  if lookup_bool("revtex_load_graphics") {
    RequirePackage!("graphics");
  }
  if lookup_bool("revtex_linenumbers") {
    DefPrimitive!("\\lx@revtex@lineno", {
      RequirePackage!("lineno");
    });
    RawTeX!(r"\AtBeginDocument{\lx@revtex@lineno}");
  }

  // Perl revtex4.cls.ltxml L60-62: auto-load `<jobname>.rty` if present.
  // Papers like cond-mat0201306 stash paper-local macros (`\TR`, `\GC`,
  // `\bracketOpen` etc.) in this file via revtex's runtime convention.
  Digest!("\\InputIfFileExists{\\jobname.rty}{}{}")?;
});

/// REVTeX's front matter note lists, which a document extends before `\maketitle` (2605.00976, 2606.06621): defined
/// where REVTeX defines them (revtex4-2.cls:2497-2499, :7201) and printed by `\lx@frontmatter@footnotes` (OD #1036).
pub(crate) fn define_frontmatter_note_lists() -> Result<()> {
  RawTeX!(
    r"\let\mini@notes\@empty\AtBeginDocument{\global\let\@FMN@list\@empty}
\def\lx@revtex@fm@note#1#2{\footnotetext{#2}}\long\def\lx@revtex@@footnotetext#1{\@footnotetext}
\def\lx@revtex@print@notes{\lx@frontmatter@footnotes{\let\@@footnotetext\lx@revtex@@footnotetext
  \ifdefined\prep@absbox\prep@absbox\post@absbox\fi\mini@notes\let\@TBN@opr\lx@revtex@fm@note\@FMN@list}%
  \global\let\@FMN@list\@empty}"
  );
  AddToMacro!(
    "\\lx@maketitle@body",
    "\\lx@revtex@print@notes\\lx@column@turned"
  );
  Ok(())
}

/// REVTeX's `\maketitle` switches the author block off (revtex4-2.cls:2670-2684, revtex4-1.cls:2649-2662,
/// revtex4.cls:4709-4717); ours from a repeated block's first `\author` on, its new words counted (OD #1003: 2401.15572,
/// 1801.07635, 1812.00931, 2510.13035, 2602.09975, 2307.07324, 2001.07542; lone setters kept: 1309.4768, 1106.2389, 2304.09163).
pub(crate) fn switch_off_author_block_after_maketitle() -> Result<()> {
  // (not AASTeX's, which loads this binding: aastex701.cls:13231-13266 is its own)
  if !["revtex4", "revtex4-1", "revtex4-2"]
    .into_iter()
    .any(is_document_class)
  {
    return Ok(());
  }
  // (local `\let`s: a repeat's `\author` inside a group, `{\author{Ann}}\email{…}`, switches off only to its end)
  DefMacro!(
    "\\lx@revtex@repeated@author",
    r"\let\and\relax\let\affiliation\lx@revtex@repeated@gobble\let\email\lx@revtex@repeated@gobble@url\let\thanks\lx@revtex@repeated@gobble\lx@revtex@repeated@gobble"
  );
  // (the repeat's names and contacts the content check counts: a new word the output lacks warns, 1206.0114, 1903.12442)
  DefPrimitive!("\\lx@revtex@repeated@gobble{}", sub[(content)] {
    fm_record_switched_off_call(&content);
  });
  // (`_` and `@` other as the live `\email` reads them, `ann_x@x.org` whole; `%` a comment as under `\@gobble`: revRB1c q2)
  DefPrimitive!("\\lx@revtex@repeated@gobble@url Semiverbatim", sub[(content)] {
    fm_record_switched_off_call(&content);
  });
  DefPrimitive!("\\lx@revtex@maketitle@setters", sub[_args] {
    // (a document's own `\maketitle` or `\frontmatter@maketitle` wins, 2509.25344, 2111.12484; `\title`, `\date` stay
    // the kernel's, 2606.04868; the class's `\let` lets a later `\renewcommand` through, so the locks lift, 2412.14256)
    if !lookup_bool("\\maketitle:redefined") && lookup_definition(&T_CS!("\\frontmatter@maketitle"))?.is_none() {
      let_i(&T_CS!("\\author"), &T_CS!("\\lx@revtex@repeated@author"), None);
      for cs in ["\\affiliation", "\\author", "\\email", "\\thanks"] {
        assign_value(&s!("{cs}:locked"), false, None);
      }
    }
    Ok(())
  });
  AddToMacro!("\\lx@maketitle@body", "\\lx@revtex@maketitle@setters");
  Ok(())
}

/// REVTeX 4.x's page (column, text) in points for the document's options: the type size's file sets it (revtex4-2.cls
/// :6355-6363 `\@process@pointsize` reads `<society><size>pt.rtx`) — aps10pt4-2.rtx:114-115 `\textwidth42.5pc`
/// `\columnsep 1.5pc`, 510pt in two 246pt columns; aps11pt4-2.rtx/aps12pt4-2.rtx:119-120 `468pt`, `10pt`, 468pt in two
/// 229pt (aip4-2.rtx:614-630 reads the aps files; revtex4's 10pt.rtx:94, 11pt.rtx/12pt.rtx:98, revtex4-1's alike), as
/// pdflatex gives them. The size is the last of `10pt`/`11pt`/`12pt`, `preprint`/`manuscript`/`checkin` (12pt) and
/// `reprint` (10pt): revtex4-1 and revtex4-2 run the options as given (`\@parse@class@options`, :6255-6270), revtex4 in
/// their declaration order (revtex4.cls:3845-3898); none sets the society's default, 12pt for `aip` (aip4-2.rtx:643;
/// revtex4-2's `sor`, `aapm` too), else aps's 10pt (aps4-2.rtx:551). `preprint` alone is what a binding reads where the
/// size option is not known (`preprint`).
pub(crate) fn revtex4_page(preprint: bool) -> (f64, f64) {
  if revtex4_type_size(preprint) > 10.0 {
    (229.0, 468.0)
  } else {
    (246.0, 510.0)
  }
}

/// The size in points whose file gives that page.
fn revtex4_type_size(preprint: bool) -> f64 {
  let size = if is_document_class("revtex4") {
    last_declared_class_option(&["checkin", "preprint", "manuscript", "10pt", "11pt", "12pt"])
  } else if is_document_class("revtex4-1") || is_document_class("revtex4-2") {
    let sizes = [
      "10pt",
      "11pt",
      "12pt",
      "preprint",
      "manuscript",
      "checkin",
      "reprint",
    ];
    last_class_option(&sizes).or_else(|| {
      let societies: &[&str] = if is_document_class("revtex4-2") {
        &["aip", "sor", "aapm"]
      } else {
        &["aip"]
      };
      given_class_options()
        .iter()
        .any(|option| societies.contains(&option.as_str()))
        .then_some("12pt")
    })
  } else {
    preprint.then_some("preprint")
  };
  match size {
    Some("11pt") => 10.95,
    Some("12pt" | "preprint" | "manuscript" | "checkin") => 12.0,
    _ => 10.0,
  }
}

/// REVTeX 4.x's body size is its type size's (aps10pt4-2.rtx:41, aps11pt4-2.rtx:41, aps12pt4-2.rtx:41), unless a journal
/// sets another: `lengthcheck` (aps4-2.rtx:590-595, 10.5pt), `rmp` past 10pt (apsrmp4-2.rtx:107-109), `aip` at 11pt
/// (12pt in pdflatex), `sor`, `aapm`.
pub(crate) fn declare_revtex4_body_size(preprint: bool) {
  let size = revtex4_type_size(preprint);
  let given = given_class_options();
  let has = |name: &str| given.iter().any(|option| option == name);
  if !["lengthcheck", "sor", "aapm"].iter().any(|name| has(name))
    && !(has("rmp") && size > 10.0)
    && !(has("aip") && size == 10.95)
    && substyles_are_the_trees(&given, size)
  {
    declare_panel_body_size(size);
  }
}

/// Does REVTeX read the TeX tree's own substyle files for these options? Its society is the first option naming one
/// (revtex4-1.cls:6199-6209, :6314-6343: `<society>`, `<society><journal>`, `<society><size>pt`, each `4-1.rtx`), in 4.0
/// any (revtex4.cls:4144-4158; its `osa` ones' osa.rtx is in no tree). 1406.1006's osajnl4-1.rtx is its own.
fn substyles_are_the_trees(given: &[String], size: f64) -> bool {
  let points = match size {
    10.0 => "10pt",
    10.95 => "11pt",
    _ => "12pt",
  };
  let papers = |name: &str| {
    let file = s!("{name}.rtx");
    papers_own_copy(&file).is_some_and(|copy| !same_as_the_trees(&file, &copy))
  };
  let given = || given.iter().map(String::as_str).filter(|o| !o.is_empty());
  if is_document_class("revtex4") {
    let osa = ["osa", "osameet", "opex", "tops", "josa"];
    return !given()
      .chain(["aps", points])
      .any(|name| osa.contains(&name) || papers(name));
  }
  let post = if is_document_class("revtex4-1") {
    "4-1"
  } else {
    "4-2"
  };
  let society = given()
    .find(|name| ["aps", "aip"].contains(name) || papers(&s!("{name}{post}")))
    .unwrap_or("aps");
  // (`[aps,aip]` is aps's, whose default is 10pt: not the 12pt `revtex4_type_size` reads)
  !(society != "aip" && size == 12.0 && given().any(|name| name == "aip"))
    && !papers(&s!("aps{points}{post}"))
    && !given()
      .chain(["", points])
      .any(|part| papers(&s!("{society}{part}{post}")))
}
