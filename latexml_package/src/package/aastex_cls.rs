use crate::{
  engine::latex_constructs::is_document_class,
  prelude::*,
  shipped_class::{
    class_code, class_code_contains, class_code_defines_after, require_shipped_packages,
    shipped_class_text,
  },
};

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: aastex.cls.ltxml — AAS TeX document class
  save_fig_family();

  // Ignorable options
  //
  // Note on `revtex4`: Perl #2698 (2026) makes it an explicit no-op
  // because the class now loads revtex4 unconditionally anyway. Adding
  // it here prevents the option from falling through to the article
  // fallback below and getting spuriously flagged.
  for option in [
    "10pt", "11pt", "12pt",
    "tighten", "landscape",
    "aasms4", "aaspp4", "aas2pp4", "aj_pt4", "apjpt4", "astro",
    "flushrt", "anonymous",
    "revtex4",
  ].iter() {
    DeclareOption!(*option, None);
  }

  // aastex631.cls:167-171 (2107.07519's copy): the `preprint`/`preprint2` options' flags, which papers set and test
  // (`\preprinttrue`: 2301.00027).
  RawTeX!(r"\newif\ifpreprint\newif\ifpreprinttwo");
  // (`longabstract`, but for a later `manuscript` or `preprint`, sets the text after the title in two columns: aastex.cls
  // 5.2:90, :102-103, :331-342)
  RawTeX!(r"\newif\iflong@abstract");
  DeclareOption!("longabstract", "\\long@abstracttrue");
  DeclareOption!("manuscript", "\\long@abstractfalse");
  DeclareOption!("preprint", "\\preprinttrue\\long@abstractfalse");
  DeclareOption!("preprint2", "\\preprinttwotrue");
  // Number equations within sections
  DeclareOption!("eqsecnum", "\\AtEndOfClass{\\eqsecnum}");

  // aastex701.cls:100/:109 `\newif\iflongbib`, `\DeclareOption{longbib}{\global\longbibtrue}` (AASTeX 7's only; the
  // `\bibinfo` it chooses is set below).
  RawTeX!(r"\newif\iflongbib");
  DeclareOption!("longbib", "\\global\\longbibtrue");
  // The AASTeX version the document asked for: a versioned fallback's request (`aastex701`, `aastex61` answered by this
  // binding), else the name this class loads under (`aastex`, `aastex63`, `aastex7`; emulateapj_cls.rs loads it as
  // `aastex`, then undefines both versions' own commands).
  let request = lookup_string("fallback_request");
  let requested = if request.is_empty() {
    Expand!(Tokens!(T_CS!("\\@currname"))).to_string()
  } else {
    request.rsplit('/').next().unwrap_or_default().trim_end_matches(".cls").to_string()
  };
  // AASTeX 6 and later carry their version in the class name (aastex6, aastex61 … aastex701); plain `aastex` is 5.x,
  // unless the paper ships its own `aastex.cls` that is a 6+ class under the old name (aastex6.cls:85
  // `\ProvidesClass{aastex}`; a 6+ class has `\gridline`; 1810.04684, 2010.06977, 2103.01741).
  let aastex6_plus = requested
    .strip_prefix("aastex")
    .is_some_and(|version| version.starts_with(|c: char| c.is_ascii_digit()))
    || bundled_aastex_is_6_plus();
  // aastex63.cls:253-254 (aastex6 … aastex701; no 5.x or emulateapj option): `trackchanges` makes `\added` & co. print
  // their marks (aas_support_sty.rs `define_edit_marks`).
  assign_value(aas_support_sty::AASTEX_6_PLUS, aastex6_plus, Some(Scope::Global));
  if aastex6_plus {
    RawTeX!(r"\newif\iftrack");
    DeclareOption!("trackchanges", "\\global\\tracktrue");
  }
  // Anything else is for article
  DeclareOption!(None, {
    Digest!("\\PassOptionsToClass{\\CurrentOption}{article}")?;
  });

  ProcessOptions!();

  // AASTeX 5.x is built on article (aastex.cls 5.2:136, 0908.0069's copy), with no REVTeX `\switch@longtable`: its
  // longtable keeps the column check (OD #1197). emulateapj and AASTeX 6+ are REVTeX underneath.
  let aastex5 = is_document_class("aastex") && !aastex6_plus;
  assign_value("lx@revtex@longtable@by@class", aastex5, Some(Scope::Global));
  // AASTeX sets its own section numbers, `secnumdepth` and `\appendix` over REVTeX's (aastex701.cls:7576
  // `\setcounter{secnumdepth}{3}`, :7629-7637 arabic numbers with empty `\p@<level>`, :7867-7895 `\appendix`; aastex.cls
  // 5.x:1076-1093, aastex63.cls:1117), so the REVTeX class's (`revtex4_support_sty::define_section_numbers`) are not set.
  assign_value("lx@revtex@sections@by@class", true, Some(Scope::Global));
  LoadClass!("revtex4");
  // (aastex701.cls:6448 as REVTeX 4.1, which it copies: a `\let`, not 4.0's call of the public `\citealp`)
  Let!("\\onlinecite", "\\rev@citealp");
  // Every AAS class cites author-year over REVTeX's numbers, right after its natbib load (aastex.cls 5.2:140-142,
  // aastex631.cls:333-334, emulateapj.cls:194-195): `\ifNAT@numbers` false, so a `.bbl`'s `\natexlab` letter prints
  // (1310.1926, 2510.16668).
  RawTeX!(r"\providecommand{\bibstyle@aas}{\bibpunct{(}{)}{;}{a}{}{,}}\@citestyle{aas}");
  // …with natbib's sorting off, which REVTeX passes on (`\def\NAT@sort{0}\def\NAT@cmprs{0}`: emulateapj.cls:184-185,
  // aastex701.cls:6905-6906, aastex631.cls:323-324; aastex.cls 5.2:133 loads natbib without `sort`): a citation's keys
  // in source order, "(Zed 2020; Ahmad et al. 2025a; Brown & Green 2019)" (1006.0775).
  assign_value("CITE_SORTCITES", false, Some(Scope::Global));
  // Compression too, except where the class copy that loads (the paper's, else TeX Live's) turns only the sorting off
  // and keeps REVTeX's compression: the emulateapj copies before 2009 (`\def\NAT@sort{0}` alone; astro-ph/0310062's
  // :184, 1006.0775's :343), "[1–3]".
  let class_copy = shipped_class_text(if is_document_class("emulateapj") { "emulateapj" } else { &requested })?;
  let keeps_compress = class_copy.as_deref().is_some_and(|text| {
    class_code_contains(text, "\\def\\NAT@sort{0}") && !class_code_contains(text, "\\def\\NAT@cmprs{0}")
  });
  if !keeps_compress {
    assign_value("CITE_COMPRESS", false, Some(Scope::Global));
  }
  // AASTeX's own `\affil` (aastex.cls 5.x; aastex701.cls:13186 and emulateapj.cls:460 `\let\affil\affiliation`): the
  // REVTeX binding's, which REVTeX itself lacks and so gives a document's `\newcommand{\affil}` way
  // (revtex4_support_sty.rs), is the class's here, and a document's `\newcommand` of it is refused, as in LaTeX. The
  // definition that decides is aas_support_sty.rs's (one of its own, as `\affiliation`, at the binding's origin, loaded
  // below); this re-assignment at the class's origin is a backstop for the load order (witness 1104.4073's REVTeX shape,
  // KNOWN_PERL_ERRORS #1199).
  Let!("\\affil", "\\affil");
  // The page a float's panels are set in rows against (the panel grid rule, `declare_panel_page`), over REVTeX's, as
  // pdflatex gives it: 513.117pt (`\textwidth=7.1in`), in two 242.267pt columns (`\columnsep=0.3125in`, then
  // `\advance\columnsep6pt`); `modern` 433.62pt (`\ifmodern \setlength{\textwidth}{6in}`), in two of 202.518pt. Two
  // columns where the last declared of the options that set `\@two@col` sets it: `preprint2` or `twocolumn`. TeX turns
  // the page two-column at the first `\section`; the column is set from the class on, as acmart's, and
  // `\onecolumngrid` regions follow (revtex4_support_sty.rs). Per version, in declaration order:
  // - aastex701.cls: :7168-7169, :12664, :13294; `modern`, `preprint2`, `preprint`, `twocolumn` (:5407-5416, :5500;
  //   its `manuscript` and `onecolumn` leave the flag);
  // - aastex61/62/63/631 (aastex631.cls:594-595, :6275, :6886, options :164-181, the first `\section` :1103-1105; the
  //   same lines in aastex61.cls, aastex62.cls, aastex63.cls): `manuscript`, `preprint`, `preprint2`, `modern`,
  //   `twocolumn` (witness 2605.22754);
  // - aastex6.cls (:451-452, :5492, options :136-145): `manuscript`, `preprint`, `preprint2`, `twocolumn`,
  //   `onecolumn`; it has no `modern`.
  // A 6+ copy shipped as `aastex.cls` takes the options of the class it declares (`\ProvidesClass{aastex62}`:
  // 1810.04684 and 2010.06977's :84; `aastex63`: 2103.01741's :83), aastex6's for `aastex` (aastex6.cls:85).
  // aastex7.cls, not in TeX Live 2025, keeps the registers.
  let declared = (requested == "aastex" && aastex6_plus && !is_document_class("emulateapj"))
    .then(|| class_copy.as_deref().and_then(provided_class))
    .flatten();
  let is_version = |version: &str| {
    is_document_class(version)
      || declared.as_deref().is_some_and(|name| name == version || (name == "aastex" && version == "aastex6"))
  };
  let two_column_options: Option<&[&str]> = if is_version("aastex701") {
    Some(&["modern", "preprint2", "preprint", "twocolumn"])
  } else if ["aastex61", "aastex62", "aastex63", "aastex631"].iter().any(|class| is_version(class)) {
    Some(&["manuscript", "preprint", "preprint2", "modern", "twocolumn"])
  } else if is_version("aastex6") {
    Some(&["manuscript", "preprint", "preprint2", "twocolumn", "onecolumn"])
  } else {
    None
  };
  let mut twocolumn = false;
  if let Some(options) = two_column_options {
    twocolumn = matches!(last_declared_class_option(options), Some("preprint2" | "twocolumn"));
    if options.contains(&"modern") && given_class_options().iter().any(|option| option == "modern") {
      declare_panel_page(202.5178, 433.62, twocolumn)?;
    } else {
      declare_panel_page(242.26653, 513.11743, twocolumn)?;
    }
  } else {
    withdraw_panel_page()?;
  }
  // (no line or width is stated from a page with no pdflatex oracle on TeX Live 2025, only aastex701.cls has one, nor
  // from its two columns, which TeX sets from the first `\section` on, FIGURE_MODEL.md §7 row 2b; marked after 5.x's
  // page below, which it covers too)
  let unverified = !is_version("aastex701") || twocolumn;
  // No AASTeX's floats are centred, where REVTeX's are (`declare_panel_floats_centred`, revtex4_cls.rs): 6.x and 7.x
  // `\def\@xfloat@prep` again after revtex4-1, without its `\centering` (aastex6.cls:1042, aastex61.cls:1300,
  // aastex62.cls:1373, aastex63.cls:1450, aastex631.cls:1550, aastex7.cls:8134, aastex701.cls:8066), as
  // emulateapj.cls:949 does (emulateapj_cls.rs loads this); 5.x is `article`'s (aastex.cls:129). So a `\\` in them is
  // `\@normalcr` (review rev78x4 finding 2).
  withdraw_panel_floats_centred();
  // Every AASTeX numbers its sections in arabic (aastex.cls 5.x:1076-1093, aastex63.cls:1117, aastex701.cls:7629-7636),
  // as does emulateapj.cls:676, where revtex4's are Roman (revtex4_support_sty.rs `\thesection`): every AAS paper's
  // section numbers and `\ref`s read "I", "I.1" (2609.21324, astro-ph/0003209; Perl the same: aastex.cls.ltxml:44 +
  // revtex4_support.sty.ltxml:111; KNOWN_PERL_ERRORS #557).
  RawTeX!(r"\def\thesection{\arabic{section}}\def\thesubsection{\thesection.\arabic{subsection}}\def\thesubsubsection{\thesubsection.\arabic{subsubsection}}\def\theparagraph{\thesubsubsection.\arabic{paragraph}}");
  // Its tables in arabic too (aastex.cls 5.x:1518, aastex62.cls:1430, aastex63.cls:1507, aastex701.cls:8117
  // `\def\thetable{\@arabic\c@table}`, over revtex's Roman at :6237;
  // emulateapj.cls:1011), where the REVTeX binding's are Roman (revtex4_support_sty.rs `\thetable`): 0709.1471's
  // "Table 1" and its `\ref`s, "I" without this.
  RawTeX!(r"\def\thetable{\arabic{table}}");
  // AASTeX 5.x's page, pdflatex's (aastex.cls 5.2:597 `6.5in`, 0908.0069's copy): 469.755pt, in two of 216.81pt under
  // `preprint2` or `aas2pp4` (:104, :107, :2024-2035 `\columnsep{0.5in}`), else of 229.877pt under a `twocolumn`, which
  // :115-116 pass to article after its `onecolumn`. The column flag too, which longtable's check reads (OD #1197).
  if aastex5 {
    let substyle = last_declared_class_option(&[
      "manuscript", "preprint", "preprint2", "aasms4", "aaspp4", "aas2pp4", "aj_pt4", "apjpt4",
    ]);
    let preprint2 = matches!(substyle, Some("preprint2" | "aas2pp4"));
    let twocolumn = preprint2 || given_class_options().iter().any(|option| option == "twocolumn");
    let column = if preprint2 { 216.81 } else if twocolumn { 229.87749 } else { 469.75499 };
    declare_panel_page(column, 469.75499, twocolumn)?;
    if twocolumn {
      RawTeX!(r"\global\@twocolumntrue");
    }
    columns_follow_the_flag();
    // Its body, article's at the size it passes on (:117-135): 12pt, a `preprint`'s the size option's, else 11pt, a
    // `preprint2`'s 10pt.
    let given = || last_declared_class_option(&["10pt", "11pt", "12pt"]);
    let size = match substyle {
      Some("preprint" | "aaspp4" | "aj_pt4" | "apjpt4") => given().unwrap_or("11pt"),
      Some("preprint2" | "aas2pp4") => given().unwrap_or("10pt"),
      _ => "12pt",
    };
    declare_panel_body_size(match size {
      "10pt" => 10.0,
      "11pt" => 10.95,
      _ => 12.0,
    });
    // (article's, where REVTeX's binding has none)
    Let!("\\twocolumn", "\\lx@kernel@twocolumn");
    RawTeX!(r"\AtBeginDocument{\iflong@abstract\twocolumn\fi}");
    take_page_of_copy()?;
    leave_flag_to_copy("\\iflong@abstract");
  } else {
    leave_papers_copy_unread();
    if unverified {
      declare_page_unverified();
    }
  }
  // aastex7.cls:11484 / aastex701.cls:11416 `\usepackage[figuresright]{rotating}`, ahead of their own `\rotate`
  // (:12264 / :12196), which a deluxetable's `\rotate` (deluxetable_sty.rs) must stay; aastex631 and earlier do not load
  // it. Loaded here for every AASTeX 7 name, direct (`aastex7`, `aastex70`) or through the versioned fallback
  // (`aastex701`): read from the class file after this binding, rotating's `{rotate}` environment replaced the class's
  // `\rotate`, and `\rotate` in a `deluxetable*` opened a box that never closed (2609.09266).
  if requested.starts_with("aastex7") {
    RequirePackage!("rotating", options => vec![s!("figuresright")]);
  }
  // AASTeX 6.x is REVTeX 4.1 underneath (aastex62.cls:278-292 `\LoadClass[…]{revtex4-1}`), and aastex701.cls:3689-3718
  // carries the same float repair: `\newfloat@ltx`, which a preamble lets `\newfloat` to (2002.07183; KNOWN_PERL_ERRORS
  // #683). 5.x is REVTeX 4.0, which has none.
  if aastex6_plus {
    revtex4_support_sty::define_float_repair()?;
  }
  RequirePackage!("aas_support");
  // The colour packages a paper's 6.x copy loads for its tables, where the published classes load a plain xcolor:
  // `[table]{xcolor}` (1906.05287, 2010.08554, 2108.01028) or `{colortbl}` (2409.10518, 2409.11458). 5.x and 7 copies are
  // read themselves.
  if aastex6_plus && !requested.starts_with("aastex7") && !is_document_class("emulateapj") {
    require_shipped_packages("cls", &["xcolor", "colortbl"])?;
  }
  // The edit marks are AASTeX 6+'s (aastex6.cls … aastex701.cls); emulateapj and 5.x define none, so a paper's own
  // `\newcommand{\added}` or `\providecommand{\explain}` stands there.
  if aastex6_plus {
    aas_support_sty::define_edit_marks(requested.starts_with("aastex7"))?;
    aas_support_sty::define_plots_of_aastex6()?;
  }
  // aastex63.cls:1226 (2306.08788's copy) and AASTeX 7 head the acknowledgements; 5.x, 6.0-6.2, 6.3.1 and emulateapj
  // set a skip alone.
  if is_version("aastex63") || requested.starts_with("aastex7") {
    aas_support_sty::define_headed_acknowledgements(requested.starts_with("aastex7"))?;
  }
  if let Some(text) = &class_copy {
    define_copys_plots(text)?;
  }
  // aas_support's hyperref preload re-installs hyperref's `\refstepcounter` dispatch (a format before 2024-11-01) that
  // revtex4_support_sty.rs undid; AASTeX 5.x loads no hyperref (6+ does), and a shipped ltxutil.sty:682
  // `\let\H@refstepcounter\refstepcounter` closed a loop through it (astro-ph0112270; OXIDIZED_DESIGN_DIVERGENCES
  // #1100). hyperref stays marked loaded, so a document's own `\usepackage{hyperref}` does not re-install it.
  if !aastex6_plus {
    Let!("\\refstepcounter", "\\lx@kernel@refstepcounter");
  }
  // AASTeX 5.x's `\appendix` (aastex.cls 5.2:1096-1098) is set in one column: `\if@twocolumn\@restonecoltrue
  // \onecolumn\fi`, ahead of the appendix numbering (aas_support_sty.rs `\appendix`).
  if aastex5 {
    RawTeX!(r"\let\lx@aas@appendix\appendix
\def\appendix{\par\if@twocolumn\@restonecoltrue\onecolumn\fi\lx@aas@appendix}");
  }
  // AASTeX 6+ set the journal abbreviations of their own (aastex6.cls:1303, aastex631.cls:1838-1900 in the copy
  // 2505.20669 ships, aastex701.cls:8310-8373): the ADS forms of aas_macros.sty, which aas_support's aas_macros binding
  // defines as AASTeX 5.x did, in 28 names (`\apjl` "ApJL", the binding's "ApJ"; 1701.04641's PDF "ApJL" three times,
  // ours none: KNOWN_PERL_ERRORS #1105). The other 32 (and jaavso/psj, which aastex62 and earlier lack) read the same.
  // None of these classes loads aas_macros.sty, so it counts as not loaded (`mark_unloaded`): a document's own
  // `\usepackage{aas_macros}` loads its binding again, whose ADS names then replace the class's as the file's `\def`s
  // do in pdflatex (1803.01278, 2002.05892, 2208.01612). Journal abbreviations are text names a binding declares
  // (ruling 17; aas_macros_sty.rs `declare_copy_text_names`). Guard
  // `perfect_kernel_batch78r::aastex6_journal_abbreviations_are_the_class_s`.
  if aastex6_plus {
    for (name, abbreviation) in AASTEX6_JOURNALS {
      DefMacro!(T_CS!(*name), None, TokenizeInternal!(TeXString::assembled(s!("\\ref@jnl{{{abbreviation}}}"))));
    }
    // (aastex631.cls:6165-6168 `\let\apjlett=\apjl`, `\let\applopt=\ao` after them)
    Let!("\\apjlett", "\\apjl");
    Let!("\\applopt", "\\ao");
    mark_unloaded("aas_macros.sty");
  }
  // `\dataset[text]{url}` links the text to the data set, from AASTeX 6 on — aastex6.cls:5488-5490 and aastex61.cls:5872-5874
  // `\href{#2}{[#1]}` (`[DATASET]` without the text), aastex62.cls:6036-6042 through aastex701.cls:12656-12661
  // `\href{#2}{#1}` (`[DATASET]` when the text is empty), with `\doi{…}` the bare address while it reads (the class's
  // `\let\savedoi\doi`, aastex701.cls:13490). AASTeX 5.x keeps `#2` as text (aastex6.cls:1116-1117 "Commands from
  // aastex.cls" `\def\@dataset[#1]#2{#2}`), as aas_support_sty.rs's `\dataset` does. Read as the text, a URL's `_` and
  // `&` erred (2502.04486, 2608.18221, 1601.05101; Perl aas_support.sty.ltxml:420 the same, KNOWN_PERL_ERRORS #964).
  // Guard: `perfect_kernel_batch73a::aastex_dataset_links_its_url`.
  if aastex6_plus {
    let bracketed = match shipped_class_text(&requested)? {
      Some(text) => class_code_contains(&text, "\\def\\ydataset[#1]#2{\\href{#2}{[#1]}}"),
      None => matches!(requested.as_str(), "aastex6" | "aastex61"),
    };
    if bracketed {
      RawTeX!(r"\def\dataset{\@ifnextchar[{\ydataset}{\xdataset}}\def\ydataset[#1]#2{\href{#2}{[#1]}}
\def\xdataset#1{\href{#1}{[DATASET]}}");
    } else {
      RawTeX!(r"\def\dataset{\def\doi##1{https://doi.org/##1}\@ifnextchar[{\ydataset}{\xdataset}}
\def\xdataset#1{\ydataset[]{#1}\let\doi\savedoi}
\def\ydataset[#1]#2{\def\one{#1}\ifx\one\empty\href{#2}{[DATASET]}\else\href{#2}{#1}\fi\let\doi\savedoi}
\let\savedoi\doi");
    }
  }
  // AASTeX 7 drops a reference's `\bibinfo{title}{…}` unless `longbib` (aastex701.cls:6726-6732, appended to
  // `\setup@hook`, which the class runs at its load, :6894, after its options and packages): REVTeX's `\bibinfo`
  // (revtex4_support_sty.rs) printed the title, whose raw `&` erred (2508.20177, 2510.05388). Chosen here, at the class's
  // load as there, so an author's preamble `\renewcommand\bibinfo` stands. Guard:
  // `perfect_kernel_batch73a::aastex7_bibinfo_needs_longbib`.
  if requested.starts_with("aastex7") {
    RawTeX!(r"\iflongbib\renewcommand\bibinfo[2]{#2}\else\renewcommand\bibinfo[2]{\unskip\unskip\unskip}\fi");
  }
  // AASTeX 6+ empty the stored `\tablecaption` at every deluxetable's start (aastex701.cls:11303-11304) and print it
  // only when it is not empty (:11391-11399), where emulateapj and AASTeX 5 keep and print theirs for every table
  // (deluxetable_sty.rs `\lx@deluxe@tablecaption`; OXIDIZED_DESIGN_DIVERGENCES #739, #740). The caption kept for the
  // next deluxetable is scoped to its group (the class's store is `\gdef`), so a caption a group closes on is not left
  // for an unrelated table (2204.03327's `{longrotatetable}`). Guard:
  // `perfect_kernel_batch73a::stored_tablecaption_scoped_to_its_group`.
  if aastex6_plus {
    RawTeX!(r"\lx@deluxe@persistentfalse");
    // Outside a deluxetable `\tablecomments`/`\tablerefs` print where they stand (aastex62.cls:5094, aastex631.cls:5379,
    // aastex701.cls:11964-11972); 5.x keeps them for the table's end (deluxetable_sty.rs; KNOWN_PERL_ERRORS #1345).
    RawTeX!(r"\lx@deluxe@inplacetrue");
    // aastex701.cls:8608-8610, :8849 (and aastex6/61/62/63/631): `$` is active in every table (aas_support_sty.rs).
    RawTeX!(r"\def\aas@table@dollar{\catcode`\$=\active\relax}");
  }
  // `\authorcomment`'s label differs between versions (aas_support_sty.rs `define_authorcomment`): the paper's copy of
  // the class decides — "(Author~note: …)" in most aastex63.cls copies (2205.09859 :5731) and in aastex62.cls, the
  // numbered "(Author~note 1: …)" of aastex631.cls (2107.07519 :5843-5850) in the others (2312.04630, 2409.02158,
  // 2504.08889, 2512.11572 ship such an aastex63.cls) — and without one its name, aastex62 and aastex63 unnumbered.
  if aastex6_plus {
    let numbered = match shipped_class_text(&requested)? {
      Some(text) => !class_code_contains(&text, "(Author~note:"),
      None => !matches!(requested.as_str(), "aastex62" | "aastex63"),
    };
    if !numbered {
      use latexml_core::definition::origin::{DefinitionOrigin, OriginGuard};
      let _guess = OriginGuard::new(DefinitionOrigin::Fallback);
      aas_support_sty::define_authorcomment(false)?;
    }
  }
  // AASTeX 5.x's `{plate}` (aastex.cls 5.x:1685-1704) is gone from 6 on (aastex6.cls … aastex701.cls define no plate):
  // there, the name is the paper's own — tikz's bayesnet library `\newcommand{\plate}[4][]`
  // (tikzlibrarybayesnet.code.tex:85), which the binding's environment refused, and `\plate` in a tikzpicture opened a
  // float (witnesses 1909.00812, 2006.16258, 2305.06275).
  if aastex6_plus {
    undefine_plate();
  }
  // AASTeX 7 prints an `\email` only with `[show]` (in the title footnote "Email: …", aastex701.cls:2455-2456) or after
  // `\correspondingauthor`/`\cofirstauthor` (a footnote, :13341-13353); any other address it discards, keeping only that
  // the author has one (:13350, for the check at :12441) (2608.05283, 2608.21320). The address is kept as the author's
  // `schema:email` metadata (OXIDIZED_DESIGN #479). A corresponding author's address is that author's, wherever it
  // stands (2608.02190 ahead of the authors, 2608.00173 after them). AASTeX 6.x prints every `\email`
  // (aastex631.cls:6924-6931, the copy 2505.20669 ships), as aas_support_sty.rs's `\email` does (Perl
  // aas_support.sty.ltxml:122 for every version; KNOWN_PERL_ERRORS #559).
  // AASTeX 6+ sets `\homepage` with `\href{#2}{#2}` in the current font — 6.x through REVTeX 4.1
  // (aastex631.cls:284-308, the copy 2101.06145 ships; revtex4-1.cls:2387-2390), 7 itself
  // (aastex701.cls:2213-2216) — not in REVTeX 4.0's typewriter type, which revtex4_cls.rs installs (this binding loads
  // under that name)
  if aastex6_plus {
    DefMacro!("\\homepage[Default:\\lx@contact@url@name] Semiverbatim", "\\lx@add@url[name={#1}]{\\lx@address@textfont{#2}}");
  }
  if requested.starts_with("aastex7") {
    // (the corresponding author's `\email` is aas_support_sty.rs's `\lx@add@aas@email`, every 6+ version's; here, where
    // no other `\email` prints, the correspondent's wherever it stands: 2608.02190 ahead of the authors, 2608.00173 after
    // them)
    Let!("\\lx@aas@corresp@anywhere", "\\relax");
    // `\cofirstauthor` (aastex701.cls:13330-13337) sets the flag and prints nothing; AASTeX 7's only, so a 6.x paper's own
    // `\newcommand\cofirstauthor` stands.
    DefMacro!("\\cofirstauthor", "\\global\\lx@aas@correspauthortrue\\global\\let\\lx@aas@correspondent\\empty");
    DefMacro!("\\lx@aas@email@author{}{}", sub[(option, address)] {
      // (a printed address in the current font, aastex701.cls:2455-2456 and :13348; the metadata is its text;
      // 2501.12613's `j_serna@…`)
      Ok(if option.to_string().trim() == "show" {
        Invocation!(T_CS!("\\lx@add@email"), vec![None, Some(Invocation!(T_CS!("\\lx@address@textfont"), vec![Some(address)]))])
      } else {
        Invocation!(T_CS!("\\lx@add@email@metadata"), vec![None, Some(address)])
      })
    });
  }
  // One binding for every AASTeX version, the union of their commands (user directives 2026-10-09, 2026-10-10: the 5.x
  // `\subsubsubsection`/`\supportfrom` stay for a 6+ class too, where a paper's own `\newcommand` of them is skipped and
  // its text kept) — dispatched by version only where a version's command would take the paper's own away:
  if !aastex6_plus {
    // AASTeX 5.x is an article class (aastex.cls:136) whose `\email` sets the address in `\tt` (:841, :903-905 in the
    // 5.2 copy 1001.0026 ships): typewriter type, not the current font of the 6+ classes (aas_support_sty.rs).
    // emulateapj, which loads this binding, sets it in roman (emulateapj_cls.rs).
    DefMacro!("\\email[]{}", "\\lx@add@email{\\lx@address@urlfont{#2}}");
    // The `\fig` family and `\gridline`: AASTeX 6+ only (aastex6.cls:4909). A 5.x paper's `\fig` is its own:
    // astro-ph/0003209 `\newcommand{\fig}…` now prints "Fig. <ref>", where the binding's `\fig` read the argument as a
    // `\ref` of the wrong label (64e review r2).
    restore_fig_family();
  }
  // aastex631.cls:6164 (the copies papers ship: 2307.09521, 2312.03148; aastex63.cls alike, 1907.08642) `\aspconf`,
  // the ASP conference series, which aas_macros lacks: provide-only, a paper's own definition wins.
  {
    use latexml_core::definition::origin::{DefinitionOrigin, OriginGuard};
    let _guess = OriginGuard::new(DefinitionOrigin::Fallback);
    RawTeX!(r"\providecommand\aspconf{Ast. Soc. of the Pac. Conference Series}");
  }
  // aastex701.cls:13637-13638 — `\digitalasset` flags a digital-asset paper
  // (aastex701-sample; the Perl reimplementation lacks it too).
  RawTeX!(r"\newif\ifdigitasset\def\digitalasset{\digitassettrue}");
  // aastex701.cls:13494-13497 — `\centerwidetable` centers a wide deluxetable instead of setting it sideways, a page
  // layout flag (2609.06985).
  RawTeX!(r"\newif\ifcenterwidetable\def\centerwidetable{\global\centerwidetabletrue}");
  // aastex701.cls:11756, 13690 — the offsets a table is moved by on its page (`\movetabledown=2cm`, 2609.00308).
  RawTeX!(r"\newdimen\movetabledown\newdimen\movetableright");
});

/// The journal abbreviations AASTeX 6 and later define where aas_macros.sty's (aas_macros_sty.rs) differ: aastex6.cls
/// :1303 on, aastex631.cls:1838-1900, aastex701.cls:8310-8373 (`\newcommand\apjl{\ref@jnl{ApJL}}`), the same in every
/// release from 6.0.
const AASTEX6_JOURNALS: &[(&str, &str)] = &[
  ("\\apjl", "ApJL"),
  ("\\ao", "ApOpt"),
  ("\\aapr", "A\\&A~Rv"),
  ("\\pra", "PhRvA"),
  ("\\prb", "PhRvB"),
  ("\\prc", "PhRvC"),
  ("\\prd", "PhRvD"),
  ("\\pre", "PhRvE"),
  ("\\prl", "PhRvL"),
  ("\\solphys", "SoPh"),
  ("\\ssr", "SSRv"),
  ("\\zap", "ZA"),
  ("\\iaucirc", "IAUC"),
  ("\\bain", "BAN"),
  ("\\fcp", "FCPh"),
  ("\\gca", "GeoCoA"),
  ("\\jcp", "JChPh"),
  ("\\jqsrt", "JQSRT"),
  ("\\nphysa", "NuPhA"),
  ("\\physrep", "PhR"),
  ("\\physscr", "PhyS"),
  ("\\actaa", "AcA"),
  ("\\caa", "ChA\\&A"),
  ("\\cjaa", "ChJA\\&A"),
  ("\\jcap", "JCAP"),
  ("\\na", "NewA"),
  ("\\nar", "NewAR"),
  ("\\rmxaa", "RMxAA"),
];

/// Whether the paper ships an `aastex.cls` that is an AASTeX 6+ class under the old name — one that defines `\gridline`
/// (aastex6.cls:85 `\ProvidesClass{aastex}`); TeX Live has none, so the file found is the paper's own.
fn bundled_aastex_is_6_plus() -> bool {
  find_file(
    "aastex",
    Some(FindFileOptions {
      ext_type: Some("cls".into()),
      ..FindFileOptions::default()
    }),
  )
  .and_then(|path| std::fs::read(path).ok())
  .is_some_and(|bytes| String::from_utf8_lossy(&bytes).contains("\\gridline"))
}

/// The class `text` (a class file's) declares itself, `\ProvidesClass{name}` outside a comment.
fn provided_class(text: &str) -> Option<String> {
  let code = class_code(text);
  let rest = code[code.find("\\ProvidesClass")? + "\\ProvidesClass".len()..].trim_start();
  let (name, _) = rest.strip_prefix('{')?.split_once('}')?;
  Some(name.trim().to_string())
}

/// The AASTeX 6+ `\fig` family and `\gridline` (aas_support_sty.rs; aastex6.cls:4909), which AASTeX 5.x and emulateapj
/// lack.
const FIG_FAMILY: [&str; 6] = [
  "fig",
  "leftfig",
  "rightfig",
  "boxedfig",
  "rotatefig",
  "gridline",
];

/// Keep what the `\fig` family means before the class (a paper's own, defined before `\documentclass`: 0910.5598
/// aastex 5.x; 1002.3626 astro-ph0511141 emulateapj, 1301.6182 emulateapj-rtx4), for `restore_fig_family`.
fn save_fig_family() {
  for name in FIG_FAMILY {
    Let!(T_CS!(&s!("\\lx@aas@own@{name}")), T_CS!(&s!("\\{name}")));
  }
}

/// Give the `\fig` family back its meaning before the class, undefined if it had none, for an AAS class that has no
/// such commands (AASTeX 5.x, emulateapj).
pub fn restore_fig_family() {
  for name in FIG_FAMILY {
    Let!(T_CS!(&s!("\\{name}")), T_CS!(&s!("\\lx@aas@own@{name}")));
  }
}

/// Leave `{plate}` and `{plate*}` (`\begin{plate}`, `\end{plate}`, `\plate`, `\endplate`; aas_support_sty.rs) undefined,
/// for an AAS class that has no plate: AASTeX 6 and later, emulateapj.
pub fn undefine_plate() {
  for command in [
    "\\plate",
    "\\endplate",
    "\\begin{plate}",
    "\\end{plate}",
    "\\plate*",
    "\\endplate*",
    "\\begin{plate*}",
    "\\end{plate*}",
  ] {
    Let!(T_CS!(command), "\\@undefined");
  }
}

/// `\plotthree` … `\ploteight`, `.45\textwidth` images in rows of two, read as `\plottwo`'s are, where the paper's copy of the
/// class (`text`) defines them (2107.13558's aastex63.cls:1587-1650). No released AASTeX has them, so a paper's own
/// `\newcommand{\plotthree}` stands (2207.14062).
fn define_copys_plots(text: &str) -> Result<()> {
  for (cs, images) in [
    ("plotthree", 3),
    ("plotfour", 4),
    ("plotsix", 6),
    ("ploteight", 8),
  ] {
    if !class_code_defines_after(text, 0, cs, false) {
      continue;
    }
    let cs = T_CS!(s!("\\{cs}"));
    let params = parse_parameters(&vec!["Semiverbatim"; images].join(" "), &cs, true)?;
    let row: Vec<String> = (1..=images)
      .map(|i| s!("\\includegraphics[width=.45\\textwidth]{{#{i}}}"))
      .collect();
    let body = s!("\\centering\\leavevmode{}", row.join("\\hfil "));
    def_macro(
      cs,
      params,
      TokenizeInternal!(TeXString::assembled(body)),
      None,
    )?;
  }
  Ok(())
}
