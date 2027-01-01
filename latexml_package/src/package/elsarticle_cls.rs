use latexml_core::definition::origin::{DefinitionOrigin, OriginGuard};

use super::elsart_support_core_sty::{
  ELS_AUTHOR_KEYS, ELS_CORREF_KEYS, ELS_CORTEXT_KEYS, ELS_FNTEXT_KEYS, ELS_NOTE_LABELS,
  ELS_PLACE_KEYS, els_carriers, els_label_key, els_names_printed, els_outside_mark, els_settle_key,
  els_warn_pending_lists, record_els_keys, recorded_els_key,
};
use crate::{engine::base_utilities::reading_author_fields, prelude::*};

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: elsarticle.cls.ltxml
  // (a name's marks print as one list, a comma between each two: elsarticle.cls:250-262 `\sep`, :159-163 `\comma`;
  // 2605.13555's `\fnref{fn2,fn3}`, the reading's mark record, OXIDIZED_DESIGN_DIVERGENCES #1062)
  declare_marks_listed();
  // Generally ignorable options (the size options pass to article below, as elsarticle.cls:113 passes every option it
  // does not declare: `[12pt]` 390pt, `\@ptsize` 2)
  for option in [
    "endfloat", "endfloats",
    "oneside", "twoside", "onecolumn", "twocolumn",
    "lefttitle", "centertitle",
    "symbold", "ussrhead", "nameyear",
    "doublespacing", "reviewcopy"].iter()
  {
    DeclareOption!(*option, None);
  }
  // elsarticle.cls:106-109: `reversenotenum` numbers the `\fntext` notes by letter (`\thefnote`, below) and, as
  // `numafflabel` (:100-101), the addresses by number (`\lx@els@cormark`)
  DeclareOption!("reversenotenum", {
    assign_value("@elsarticle@reversenotenum", true, Scope::Global);
    assign_value("@elsarticle@numafflabel", true, Scope::Global);
  });
  DeclareOption!("numafflabel", { assign_value("@elsarticle@numafflabel", true, Scope::Global); });
  // elsarticle.cls defines `\newif\ifpreprint`, set by its options (true for `preprint` and `review`, false for
  // `final` and the journal layouts) and true by default (`\ExecuteOptions{…,preprint,…}`, elsarticle.cls:112).
  // Journal styles test it (ycviu.sty:60, 298); without it they saw an undefined CS and cascaded (2311.04591).
  DefConditional!("\\ifpreprint");
  Digest!("\\global\\preprinttrue")?;
  // elsarticle.cls:40-45 declares its other conditionals, set by its options (:74, 80, 81, 110). The Elsevier journal
  // styles test them while they load — jasr.sty:327, 356 `\iflongmktitle` inside the `\if@twocolumn` branches of its
  // `\maketitle` (cnf.sty, jcomp.sty alike): undefined, they unbalanced TeX's skip of the false branch, so the other
  // branch's `\maketitle` body ran at load (2609.23725, 23732, 27838, 39431, 09773, 31741, 39502). The one exception is
  // `\ifuseexplthreefunctions`, which the class sets when expl3.sty exists (:49-51): it stays false here, as the code it
  // selects (:327-) is not read; its affiliation keys are what `\affiliation` reads (`stm_affiliation`,
  // elsart_support_core_sty.rs).
  RawTeX!(r"\newif\ifnonatbib\newif\iflongmktitle\newif\ifnopreprintline\newif\ifdoubleblind\newif\ifuseexplthreefunctions");
  DeclareOption!("nonatbib", { Digest!("\\global\\nonatbibtrue")?; });
  DeclareOption!("nopreprintline", { Digest!("\\global\\nopreprintlinetrue")?; });
  DeclareOption!("longtitle", { Digest!("\\global\\longmktitletrue")?; });
  DeclareOption!("doubleblind", { Digest!("\\doubleblindtrue")?; });
  // elsarticle.cls:211-235: `\emailauthor{<email>}{<name>}` and `\urlauthor`, which `\ead` writes to the .aux and a
  // paper may call itself (2609.09773, 31741, 39502, before or after the author it names). The class collects them into
  // the first page's "Email address:" note as "<email> (<name>)": a frontmatter note, as printed, which no author's
  // contact would place right.
  DefMacro!("\\emailauthor Semiverbatim:typeset {}", "\\@add@frontmatter{ltx:note}[role=email]{\\texttt{#1} (#2)}");
  DefMacro!("\\urlauthor Semiverbatim {}", "\\@add@frontmatter{ltx:note}[role=url]{\\texttt{#1} (#2)}");
  // The Elsevier journal styles' `\KWD` (jasr.sty:666 "Keywords:"), defined only inside their first-page printer,
  // which the frontmatter replaces: the keywords keep their label (2609.23725, 23732, 27838).
  def_macro_noop("\\KWD")?;
  // elsarticle.cls:71-87: the journal layout, `\jtype` — `\def\jtype{0}` at load, `\xdef`'d by `preprint` (0),
  // `5p`, `3p`, `1p` — declared in the class's order, so the last declared of several wins. With article's
  // `\if@twocolumn` it decides fleqn below. The macro is the class's: journal styles test it (ecrc.sty:7, 23
  // `\ifnum\jtype=1`; 170 run-329 papers, 1011.4942).
  DefMacro!("\\jtype", "0");
  DeclareOption!("preprint", {
    Digest!("\\xdef\\jtype{0}\\global\\preprinttrue")?;
    assign_value("@elsarticle@jtype", 0i64, Scope::Global);
  });
  // In the class's order (elsarticle.cls:71-76): `final` and `review` after `preprint`.
  DeclareOption!("final", { Digest!("\\global\\preprintfalse")?; });
  DeclareOption!("review", { Digest!("\\global\\preprinttrue")?; });
  DeclareOption!("5p", {
    Digest!("\\xdef\\jtype{5}\\global\\preprintfalse")?;
    assign_value("@elsarticle@jtype", 5i64, Scope::Global);
  });
  DeclareOption!("3p", {
    Digest!("\\xdef\\jtype{3}\\global\\preprintfalse")?;
    assign_value("@elsarticle@jtype", 3i64, Scope::Global);
  });
  DeclareOption!("1p", {
    Digest!("\\xdef\\jtype{1}\\global\\preprintfalse")?;
    assign_value("@elsarticle@jtype", 1i64, Scope::Global);
  });
  // `times` loads txfonts where the class ends (elsarticle.cls:88-95, Perl elsarticle.cls.ltxml:28): a load inside an
  // option's code resets the list of options (latex.ltx `\@reset@ptions`), and every option after it is lost (the `12pt`
  // of 2306.00189, 2311.15198, 2211.03954).
  DeclareOption!("times", "\\AtEndOfClass{\\RequirePackage{txfonts}}");
  // Perl L30-32: flags for later conditional behaviour
  DeclareOption!("seceqn", { assign_value("@seceqn", 1i64, Scope::Global); });
  DeclareOption!("secthm", { assign_value("@secthm", 1i64, Scope::Global); });
  DeclareOption!("amsthm", { assign_value("@amsthm", 1i64, Scope::Global); });
  // Perl L33-35: natbib defaults
  DeclareOption!("authoryear", r"\xdef\@biboptions{round,authoryear}");
  DeclareOption!("number", r"\xdef\@biboptions{numbers}");
  DeclareOption!("numbers", r"\xdef\@biboptions{numbers}");
  // Pass other options to article
  DeclareOption!(None, {
    Digest!("\\PassOptionsToClass{\\CurrentOption}{article}")?;
  });

  ProcessOptions!();
  LoadClass!("article");
  // Beyond-Perl fidelity (OXIDIZED_DESIGN #50): real elsarticle.cls L47 does an
  // unconditional `\RequirePackage[T1]{fontenc}`, so `<`/`>`/etc. are literal in
  // the PDF. Establish T1 so we don't fall back to OT1 (`<`->¡, `>`->¿). Perl
  // leaves it at OT1; divergence from Perl.
  RequirePackage!("fontenc", options => vec!["T1".to_string()]);
  RequirePackage!("elsart_support_core");
  assign_value(ELS_NOTE_LABELS, true, Scope::Global);
  // elsarticle.cls:1303 `\newenvironment{frontmatter}{}{\maketitle}`: the class prints its title page at
  // `\end{frontmatter}`, where the core's empty primitive runs no `\maketitle` of ours. The print is noted there for the
  // title-page check (`\lx@note@title@page`, when no `\maketitle` noted one; nothing typeset), so a word the document
  // adds to the title page after its setters is counted (2312.03765's `\subjclass`, `\gdef\@title{\@oldtitle
  // \footnotetext{…}}`; OXIDIZED_DESIGN_DIVERGENCES #953 "107d").
  // elsarticle.cls:178-179, :294: the correspondence marks and notes and the address list, which this binding's
  // `\cortext` and `\address` do not fill (frontmatter notes and contacts) but a journal style's own `\cortext`
  // (cnf.sty:585: 2605.08232, 2606.15628) and a document (2605.22682 `\g@addto@macro\elsaddress`) extend (OD #1036).
  // The class's `\maketitle` prints the address list under the names (:806) and the notes at the page foot (:766);
  // here both after the frontmatter, once, where the class prints its title page (`\end{frontmatter}`, `\maketitle`),
  // each `\footnotetext` a note on the document (`\lx@frontmatter@footnotes`); a correspondence item's `\elsLabel{cor1}`
  // the `cor:cor1` its names request (`\lx@fm@list@label`, OD #1054). Likewise `\@fnotes` (:167-171, :778), which a
  // document's own `\fntext` fills (2301.05821, 2311.15389, 2312.12429, 2312.17670, 2406.09335, 2407.19043, 2408.17198,
  // 2412.18760, 2504.16921, 2508.04484); `\endfrontmatter` (:1303) is run by name, as documents extend it (1609.08567,
  // 2308.12736, 1609.08586, 2304.14608, 1910.03866). The body's notes are numbers from there on (:836; 2207.07992).
  RawTeX!(r"\let\@cormark\@empty\let\@cornotes\@empty\let\@fnotes\@empty\def\elsaddress{}
\def\lx@els@print@lists{\lx@els@names@printed\lx@frontmatter@footnotes{\elsaddress}\lx@frontmatter@footnotes{\def\lx@els@label@prefix{cor}\@cornotes}\lx@frontmatter@footnotes{\def\lx@els@label@prefix{fn}\@fnotes}\global\let\elsaddress\@empty\global\let\@cornotes\@empty\global\let\@fnotes\@empty
\gdef\thefootnote{\arabic{footnote}}}
\def\lx@els@end@frontmatter{\lx@els@print@lists\lx@note@title@page}
\def\endfrontmatter{\lx@els@end@frontmatter}");
  DefMacro!(T_CS!("\\end{frontmatter}"), None, "\\endfrontmatter");
  // (a file's own pair stands, as in TeX: its body is `\maketitle`, which is here; the core locks elsart.cls's)
  AssignValue!("\\frontmatter:locked@files" => false, Some(Scope::Global));
  AssignValue!("\\endfrontmatter:locked@files" => false, Some(Scope::Global));
  // (there the names print, the first one's marks read, `els_names_printed`; with no print, the key lists are warned
  // of at the end)
  DefPrimitive!("\\lx@els@names@printed", { els_names_printed(); });
  DefPrimitive!("\\lx@els@warn@mark@lists", { els_warn_pending_lists(); });
  at_end_document(TokenizeInternal!(r"\lx@els@warn@mark@lists"))?;
  AddToMacro!("\\lx@maketitle@body", "\\lx@els@print@lists");
  // elsarticle.cls:656-668: a labelled `\address[a]{…}` goes to the address list under the names (`\elsaddress`), an
  // unlabelled one into the names list itself (`\@address` into `\elsauthors`), printed with the names, above every
  // labelled one — its print zone the names' (`_zone=names`, OXIDIZED_DESIGN_DIVERGENCES #954; 1710.03753, where the
  // unlabelled `University of North Dakota` went after the labelled department); the core's `\address` otherwise.
  DefMacro!("\\address OptionalSemiverbatim {}",
    "\\lx@els@record@place{#1}\\if\\relax\\detokenize{#1}\\relax\\expandafter\\@firstoftwo\\else\\expandafter\\@secondoftwo\\fi\
     {\\lx@els@shared{\\lx@add@contact[label={},role=address,_zone=names]}\
       {\\lx@add@contact[label={},role=address,annotate=run,_zone=names]}}\
     {\\lx@els@shared{\\lx@add@contact[label={#1},role=address]}\
       {\\lx@add@contact[label={#1},role=address,annotate=run]}}{#2}");
  // elsarticle.cls:1200-1236 `\newproof`: the environment steps a counter as `\newtheorem` does (`\@prf` is
  // `\refstepcounter`, so a `\label` in it names that number; `\newproof{x}[y]{…}` steps y's, `\@oprf`; `{…}[within]`
  // numbers within it, `\@xnprf`), but its head (`\@beginproof`, `\@opargbeginproof`) prints only the name, in small
  // caps with a period ("Proof.", "Proof (note)."; :1229-1233), and the body is upright. Perl lets `\newproof` be
  // `\newtheorem` (elsart_support_core.sty.ltxml:208), bold heads "Proof 1." with an italic body (1304.5109,
  // 2606.18393's own numbered `\newtheorem{proof}`; KNOWN_PERL_ERRORS #1080). Here a numbered theorem whose title
  // prints the name alone. Each form declares under `\expandafter\@ifdefinable\csname #1\endcsname` (:1205, :1213,
  // :1220): a name already defined (amsthm's `proof`, loaded first) is LaTeX's "Command \proof already defined", and
  // the first definition stays (the reviewer's probe el2: pdflatex 1 error, amsthm's "Proof."). Guards
  // `perfect_kernel_batch78n::{elsarticle_newproof_head_is_unnumbered, elsarticle_newproof_steps_its_counter,
  // elsarticle_newproof_keeps_a_defined_proof}`.
  DefPrimitive!("\\newproof {}[]{}[]", sub[(thmset, otherthmset, typ, within)] {
    let name = thmset.to_string();
    if !engine::latex_constructs::is_definable_latex(&T_CS!(s!("\\{name}")))?.0 {
      let mut refusal = vec![T_CS!("\\expandafter"), T_CS!("\\@ifdefinable"), T_CS!("\\csname")];
      refusal.extend(ExplodeText!(name));
      refusal.extend([T_CS!("\\endcsname"), T_BEGIN!(), T_END!()]);
      Digest!(Tokens::new(refusal))?;
      return Ok(Vec::new());
    }
    engine::latex_constructs::define_new_theorem(
      None,
      thmset,
      otherthmset,
      Some(typ),
      within,
      Some(Tokenize!("\\rmfamily")),
    )?;
    DefMacro!(
      T_CS!(s!("\\format@title@{name}")),
      parse_parameters("{}", &T_CS!(s!("\\format@title@{name}")), true)?,
      Some(ExpansionBody::Tokens(mouth::tokenize_internal(TeXString::assembled(s!(
        "{{\\normalfont\\scshape\\lx@tag{{\\csname lx@name@{name}\\endcsname}}{{\\if\\relax\\detokenize{{#1}}\\relax\\else\\space(#1)\\fi}}.}}"
      ))))),
      scope => Some(Scope::Global)
    );
  });
  // DIVERGENCE from Perl (#335, KPE #305): elsarticle.cls inputs fleqn.clo
  // only for `5p`, or `3p` with `twocolumn` (elsarticle.cls:1280, 1295); the
  // default `preprint`, `1p` and one-column `3p` centre their equations.
  // Perl's binding loads fleqn for every layout (2605.05858).
  let jtype = lookup_int("@elsarticle@jtype");
  if jtype == 5 || (jtype == 3 && if_condition(&T_CS!("\\if@twocolumn"))?.unwrap_or(false)) {
    RequirePackage!("fleqn");
  }
  // elsarticle.cls:1252-1300: the journal layouts `1p`, `3p` and `5p` load geometry and set the page with it, so
  // a document may call `\geometry`, `\newgeometry` and `\restoregeometry` (witnesses 2609.13883, 2404.14059,
  // 2103.06107, 1904.12395). Perl's binding has the load commented out (elsarticle.cls.ltxml:44,
  // KNOWN_PERL_ERRORS #629). The class's page reaches the geometry binding: in one column it sizes measured SVG
  // pictures (1p: 384pt; 3p: 468pt; OXIDIZED_DESIGN #99), in two its A4 paper is the one a document's `\geometry`
  // recomputes from (5p `\geometry{margin=1in}`: pdflatex 452.968pt in two of 217.484pt, not letter's 469.755pt).
  // (`1p` is set in one column whatever the options: elsarticle.cls:1265 `\if@twocolumn\global\@twocolumnfalse\fi`,
  // and :86-87 `\AtBeginDocument{\@twocolumnfalse}`)
  // (geometry's own columns are those it finds at its load, geometry.sty:114, which a `\newgeometry` puts back:
  // `5p` turns two columns on after it, :1296; geometry reads `twocolumn` among the class options, so `1p` turns them
  // off after it, 2509.11844)
  if jtype == 5 && last_class_option(&["onecolumn", "twocolumn"]) != Some("twocolumn") {
    Digest!("\\global\\@twocolumnfalse")?;
  }
  if matches!(jtype, 1 | 3 | 5) {
    RequirePackage!("geometry");
    // (the class's own load, elsarticle.cls:1253: a document's `\usepackage[margin=1in]{geometry}` is LaTeX's "Option
    // clash")
    record_load_as_the_files_own("geometry.sty");
    let (textheight, textwidth, footskip, columnsep) = match jtype {
      1 => ("562pt", "384pt", "12pt", ""),
      3 => ("622pt", "468pt", "18pt", ",columnsep=2pc"),
      _ => ("682pt", "522pt", "18pt", ",columnsep=18pt"),
    };
    Digest!(mouth::tokenize_internal(TeXString::assembled(s!(
      "\\geometry{{twoside,paperwidth=210mm,paperheight=297mm,textheight={textheight},\
       textwidth={textwidth},centering,headheight=50pt,headsep=12pt,footskip={footskip}{columnsep}}}"
    ))))?;
    if jtype == 1 {
      Digest!("\\global\\@twocolumnfalse")?;
    } else if jtype == 5 {
      Digest!("\\global\\@twocolumntrue")?;
    }
  }
  // The page a float's panels are set in rows against (the panel grid rule, `declare_panel_page`) in the two-column
  // layouts, which keep the class default above: as pdflatex gives it, `5p` 522pt in two 252pt columns 18pt apart
  // (elsarticle.cls:1282-1296), `3p` with `twocolumn` 468pt in two 222pt columns 2pc apart (:1268-1280), and the
  // default `preprint` with `twocolumn` article's page (`standard_class_twocolumn_page`: 469pt in two of 229.5pt on
  // letter paper, elsarticle executing no paper option of article's). The registers' 345pt read as the page made a
  // `5p` `figure*` one column wide where the PDF sets it 2.071 (review rev79c2 finding 1). The one-column layouts
  // are the geometry's page (`1p` 384pt, `3p` 468pt).
  if if_condition(&T_CS!("\\if@twocolumn"))?.unwrap_or(false) || jtype == 5 {
    match jtype {
      5 => declare_panel_page(252.0, 522.0, true)?,
      3 => declare_panel_page(222.0, 468.0, true)?,
      1 => {},
      _ => {
        let (column, text) = standard_class_twocolumn_page("article");
        declare_panel_page(column, text, true)?;
      },
    }
    // (the paper is the class's: its `\geometry` above, else article's)
    declare_panel_paper();
  }
  // (its body size is article's: 10pt, or the size option it passes on, elsarticle.cls:113)
  declare_panel_body_size(standard_class_body_size("article"));
  RequirePackage!("graphicx");
  RequirePackage!("pifont");
  // natbib with biboptions, unless the `nonatbib` option (elsarticle.cls:1242-1244): those papers bring biblatex or
  // another citation package of their own (2609.05849, 20719, 26003 biblatex; 19225, 23461 apacite). Perl's binding
  // loads natbib for every paper (KNOWN_PERL_ERRORS #501).
  // elsarticle.cls:1240-1241: the options, `numbers` by default, and those a previous run wrote to the .spl
  // (`\g@addto@macro\@biboptions{,sort&compress}`, the document's `\biboptions` below), which the paper may ship
  // (2406.18569, 2503.23289: its `\usepackage[sort&compress]{natbib}` then repeats no new option).
  RawTeX!(r"\@ifundefined{@biboptions}{\xdef\@biboptions{numbers}}{}\InputIfFileExists{\jobname.spl}{}{}");
  let nonatbib = if_condition(&T_CS!("\\ifnonatbib"))?.unwrap_or(false);
  if !nonatbib {
    let natbib_opts = do_expand(T_CS!("\\@biboptions"))?.to_string();
    let natbib_opt_vec: Vec<String> = natbib_opts
      .split(',')
      .map(|s| s.trim().to_string())
      .filter(|s| !s.is_empty())
      .collect();
    RequirePackage!("natbib", options => natbib_opt_vec);
    // (elsarticle.cls:1243 `\RequirePackage[\@biboptions]{natbib}`: the class's own load, so a document's repeat with
    // other options is LaTeX's "Option clash" — binding/content.rs `apply_new_options_on_reload` — unless the paper's
    // copy loads natbib otherwise: 2105.06643, 2206.02837, 2402.13480)
    if crate::shipped_class::shipped_copy_makes_load("cls", &[r"\RequirePackage[\@biboptions]{natbib}"])? {
      record_load_as_the_files_own("natbib.sty");
    }
  }
  RequirePackage!("hyperref");
  // elsarticle.cls:1247-1249 writes `\biboptions` to the .spl for natbib's options on the next run; without natbib
  // they select nothing.
  if nonatbib {
    def_macro_noop("\\biboptions{}")?;
  } else {
    DefMacro!("\\biboptions{}", "\\setcitestyle{#1}");
  }

  // Perl L58-67: override {enumerate}/{itemize} to accept optional arg
  DefEnvironment!("{enumerate}[]",
    "<ltx:enumerate xml:id='#id'>#body</ltx:enumerate>",
    mode => "internal_vertical", locked => true,
    properties => { begin_itemize("enumerate", Some("enum"), BeginItemizeOptions::default())? });
  // Perl binds the itemize to the `enum` counter (elsarticle.cls.ltxml:64, "not even sure what the
  // intended effect is"), so every item printed `1.`/`(a)`; elsarticle.cls:1143-1150 labels an
  // itemize by `\labelitem\romannumeral\the\@itemdepth` like the kernel. SURPASS (OXIDIZED_DESIGN
  // #346, KNOWN_PERL_ERRORS #360), pdflatex the oracle. Repro:
  // list-structure/elsarticle_itemize_has_bullets. Its optional argument is the level's label
  // (`\@Itemize[#1]` defines `\labelitem<\@itemdepth>`, elsarticle.cls:1143-1147).
  DefEnvironment!("{itemize} OptionalUndigested",
    "<ltx:itemize xml:id='#id'>#body</ltx:itemize>",
    mode => "internal_vertical", locked => true,
    properties => { begin_itemize("itemize", Some("@item"), BeginItemizeOptions::default())? },
    after_digest_begin => sub[whatsit] {
      if let Some(arg) = whatsit.get_arg(1) {
        set_itemization_style(arg.raw_tokens(), None)?;
      }
    });

  // Newer elsarticle.cls (2018+) added {graphicalabstract} and {highlights}
  // for Elsevier journal submissions. Real templates wrap a TikZ figure or
  // bullet list inside these and Elsevier's typesetter renders separately
  // from the main body. For LaTeXML's HTML output, treat them as
  // semantically-tagged note blocks. Driver: 1907.06674.
  DefEnvironment!("{graphicalabstract}",
    "<ltx:note role='graphicalabstract'>#body</ltx:note>",
    mode => "internal_vertical", locked => true);
  DefEnvironment!("{highlights}",
    "<ltx:note role='highlights'>#body</ltx:note>",
    mode => "internal_vertical", locked => true);
  // elsarticle.cls (TL 2025 :153-176), the marks and notes under `\fnref`/`\corref`, which papers call directly (run
  // 340: `\fnmark` 4 of 35 sampled papers that ship elsarticle.cls, `\cormark` 3, `\nonumnote` 3): `\fnmark[<keys>]`
  // and `\cormark[<key>]` mark the author as `\fnref`/`\corref` do (:165 `\def\fnref#1{\fnmark[#1]}`), and
  // `\nonumnote{<text>}` (:153-155) adds an unnumbered title-page footnote: a note. Perl's elsarticle binding lacks
  // them. Witnesses 2609.13494, 2302.09410, 2106.01129.
  DefMacro!("\\fnmark[]", "\\fnref{#1}");
  // elsarticle.cls:157-171, :178-189: `\fntext[<key>]` and `\cortext[<key>]` step `fnote` and `cnote` and print their
  // text under the mark every `\fnref{<key>}`, `\corref{<key>}` prints: `\thefnote` (a letter under `reversenotenum`),
  // ∗ and ∗∗ — a note several names share printed once, its mark on each (`kind_shared_marked_contacts`, OD #1054).
  DefMacro!("\\fntext OptionalSemiverbatim {}", sub[(key, text)] {
    if let Some(key) = &key {
      record_els_keys(ELS_FNTEXT_KEYS, std::iter::once(key.to_string().as_str()));
    }
    let n = lookup_int("@elsarticle@fnote") + 1;
    assign_value("@elsarticle@fnote", n, Scope::Global);
    let mark = match u8::try_from(n) {
      Ok(n @ 1..=26) if lookup_bool("@elsarticle@reversenotenum") => char::from(b'a' + n - 1).to_string(),
      _ => n.to_string(),
    };
    if let Some(key) = &key {
      let name = els_fn_marks(&key.to_string());
      let marks = lookup_string(&name);
      assign_value(&name, Stored::String(pin(s!("{marks};{mark};"))), Scope::Global);
    }
    Ok(marked_note_text(&s!("fn"), "note", Some(mark), key, text))
  });
  // A `\cortext` note's mark is its carriers' route, decided once every author is read (`\lx@els@cormark`; 2512.04868,
  // 1308.5495; OD #1053): `\corref` prints ∗/∗∗ (:188-190), an `\author[<key>]` key the `cnote` number (:181-185, :251-256).
  DefMacro!("\\cortext OptionalSemiverbatim {}", sub[(key, text)] {
    if let Some(key) = &key {
      record_els_keys(ELS_CORTEXT_KEYS, std::iter::once(key.to_string().as_str()));
    }
    let n = lookup_int("@elsarticle@cnote") + 1;
    assign_value("@elsarticle@cnote", n, Scope::Global);
    let mark = mouth::tokenize_internal(TeXString::assembled(s!(
      "\\lx@els@cormark{{{}}}{{{n}}}",
      key.as_ref().map(ToString::to_string).unwrap_or_default()
    )));
    let mut marked = mark.unlist();
    marked.extend(text.unlist());
    Ok(marked_note_text(&s!("cor"), "correspondent", None, key, Tokens::new(marked)))
  });
  DefMacro!("\\lx@els@cormark Semiverbatim {}", sub[(key, n)] {
    let key = key.to_string();
    let n = n.to_string().trim().parse::<usize>().unwrap_or(0);
    let star = || ["∗", "∗∗"].get(n.wrapping_sub(1)).map(|mark| (*mark).to_string());
    // (the number another mark of the same name prints too, an `\fntext`'s or a numbered address's: the ∗ the footnote
    // prints, :181-185 — two notes never share a mark)
    let numbered = lookup_bool("@elsarticle@numafflabel");
    let collides = els_carriers(&key).iter().flatten().any(|other| {
      *other != key.trim()
        && (lookup_string(&els_fn_marks(other)).contains(&s!(";{n};"))
          || (numbered && recorded_els_key(ELS_PLACE_KEYS, other)))
    });
    // (a note no name reaches prints its ∗ on none: no mark, OD #1067)
    let mark = if els_note_shadowed("cor", &key) {
      None
    } else if recorded_els_key(ELS_AUTHOR_KEYS, &key) && !recorded_els_key(ELS_CORREF_KEYS, &key) {
      // (a key an address shares prints the label written last, not known here: none)
      match () {
        _ if recorded_els_key(ELS_PLACE_KEYS, &key) => None,
        _ if collides => star(),
        _ => Some(n.to_string()),
      }
    } else {
      star()
    };
    Ok(mark.map_or_else(Tokens::default, |mark| {
      mouth::tokenize_internal(TeXString::assembled(s!("\\lx@fm@entry@attr{{_fnmark}}{{{mark}}}")))
    }))
  });
  // (`\cormark[k]` prints its ∗ where it is read and sets no `\@corref`, :174-176: outside a name it marks no name)
  DefMacro!("\\cormark[]", "\\lx@els@record@cormark{#1}\\lx@els@request{cor}{#1}");
  DefMacro!("\\nonumnote{}", "\\@add@frontmatter{ltx:note}[role=thanks]{#1}");
  // The 2020+ copies' `\newpageafter{title|author|abstract}` (16 of 35 sampled), a page break in the title block: a
  // guess a paper's own definition replaces.
  {
    let _guess = OriginGuard::new(DefinitionOrigin::Fallback);
    RawTeX!(r"\def\newpageafter#1{\gdef\@elsarticlenewpageafter{#1}}");
  }
  // elsarticle.cls (TL 2025, v3.4c) internals and setters papers call (run-347 inventory: 122 papers with one
  // undefined), as the class defines them:
  // - :145 `\tnotemark[<keys>]`, the title's note marks, as `\tnoteref` (:146; 10 papers; 2101.08044, 2203.02441).
  // - :1021-1027 `\myfooter[<align>]<text>␣` (its text delimited by a space, as the class's) and `\myfooterfont`, the
  //   first page's footer: page furniture, stored (15 papers; 2209.12222, 2208.12518).
  // - :671-673 `\abstracttitle{<title>}`, the abstract's heading (12 papers; 2204.07076, 2104.02951): the class's
  //   `{abstract}` prints `\@elsarticleabstitle` (:676; older copies a literal "Abstract"), never `\abstractname`, so the
  //   frontmatter abstract takes its name from there (`\lx@abstract@name`), and `\abstractname` stays the document's;
  //   :737-740 `\keywordtitle`/`\keywordtitlesep`, stored.
  // - `\@journal` stays empty until `\journal` sets it (elsart_support_core_sty.rs): the class's :32 "Elsevier Ltd" is
  //   only its `\ProvidesClass` line's, :1302 `\let\@journal\@empty` resets it.
  // - :192-193 `\resetTitleCounters` over the title-note counters `tnote`, `fnote`, `cnote` (:150, :157, :182; 8; 2407.02308).
  // - :670, :736 `\absbox`/`\keybox` and :755-756 `\Columnwidth`, which papers' own title code fills and reads (6; 1311.6418).
  // - :126-131 `\elsLabel`/`\Newlabel`/`\elsRef`, the class's note labels (5; 2011.11672, 2602.18725), :117 `\comma`, :249 `\@eadauthor`,
  //   :242 `\pprinttitle`, :197-198 `\hashchar`/`\underscorechar`, :1073-1076 `\elsparagraph`.
  // Perl's binding defines none of them (KNOWN_PERL_ERRORS #723).
  DefMacro!("\\tnotemark[]", "\\tnoteref{#1}");
  RawTeX!(
    r"\let\@elsarticlemyfooter\@empty
\let\@elsarticlemyfooteralign\@empty
\def\myfooter[#1]#2 {\gdef\@elsarticlemyfooteralign{#1}\gdef\@elsarticlemyfooter{#2}}
\def\myfooterfont#1{\gdef\@myfooterfont{#1}}
\myfooterfont{\footnotesize\itshape}
\def\abstracttitle#1{\gdef\@elsarticleabstitle{#1}}
\abstracttitle{Abstract}
\def\lx@abstract@name{\format@title@abstract{\@elsarticleabstitle}}
\def\keywordtitle#1{\gdef\@elsarticlekwdtitle{#1}}
\def\keywordtitlesep#1{\gdef\@elsarticlekeywordtitlesep{#1}}
\keywordtitle{Keywords}
\keywordtitlesep{:\ }
\newcounter{tnote}\newcounter{fnote}\newcounter{cnote}
\def\resetTitleCounters{\c@cnote=0
   \c@fnote=0 \c@tnote=0 \c@footnote=0}
\newbox\absbox
\newbox\keybox
\newdimen\Columnwidth
\Columnwidth=\columnwidth
\def\elsLabel#1{\ifx\lx@els@label@prefix\@undefined\else\lx@fm@list@label{\lx@els@label@prefix:#1}\fi\@bsphack\protected@write\@auxout{}%
         {\string\Newlabel{#1}{\@currentlabel}}\@esphack}
\def\Newlabel#1#2{\expandafter\xdef\csname X@#1\endcsname{#2}}
\def\elsRef#1{\@ifundefined{X@#1}{0}{\csname X@#1\endcsname}}
\let\comma\@empty
\newtoks\@eadauthor
\def\pprinttitle{}
\def\hashchar{\expandafter\@gobble\string\~}
\def\underscorechar{\expandafter\@gobble\string\_}
\newcommand\elsparagraph{\@startsection{paragraph}{4}{0\z@}%
           {10\p@ \@plus 6\p@ \@minus 3\p@}%
           {-6\p@}%
           {\normalfont\itshape}}"
  );
  // The older releases papers ship (run-347 inventory: 225 papers whose own elsarticle.cls defines a command this
  // binding lacked; 100 of the 225 copies are v1.21, 2010/06/11, 54 v1.20b), as v1.21 defines them (1303.2653's and
  // 1404.3867's copies; v3.x has none of them, so they are a release's guesses the document's own definition replaces,
  // `DefinitionOrigin::Fallback`):
  // - :238-239 `\email{<address>}`, an e-mail line under the authors, where v3 has `\ead` (85 papers; 1305.6441,
  //   1306.0018, 1404.3867): the last author's e-mail contact, as `\ead`.
  // - :234-236 `\correspondingauthor[<mark>]{<text>}`, a footnote naming the corresponding author: a note (8).
  // - :844 `{nomenclature}`, a boxed "Nomenclature" section (12; 1411.2181, 2103.08145), set as that section; :845-863
  //   `{deflist}` with `\defitem`/`\defterm`, a hanging definition list (13; 1303.2653, 1811.08269).
  // - 1404.3867's :797-808 `\normalMode`, which takes back `\appendix`'s numbering (23 papers; 2404.00783, 1411.0092): the
  //   appendices end there (`end_appendices`, as appendix.sty's `{appendices}` ends), and the sections after it are
  //   sections again.
  // The astronomical journal abbreviations (`\apj`, `\mnras`, `\aap`… 7 to 16 papers each) are aas_macros.sty pasted
  // into individual copies (0812.4232 `\def\apj{ApJ}`, 1504.02326, 1807.02064 `\newcommand*\apj{ApJ}`, 2003.05953,
  // 2401.03908 `\newcommand\mnras{\ref@jnl{MNRAS}}`), no elsarticle release's: aas_macros' binding provides them
  // where the paper's copy defines them, and only the names still undefined
  // (`shipped_class::provide_shipped_aas_macros`, shared with PoS, svmult, svjour3 and mdpi).
  // elsarticle.cls:1342-1353 (TL 2025 v3.4c; every v1.2 to v3.x copy papers ship alike): `\appendix` numbers the
  // sections "Appendix A" (`\thesection{\appendixname~\@Alph\c@section}`, the `\ref` text; its subsections "Appendix
  // A.1"), the equations within each appendix "A.1" (`\@addtoreset{equation}{section}`), the figures and tables "A.2"
  // (the letter before the running figure number, not reset). The kernel's `\appendix` (article_cls.rs `\lx@begin@appendix`)
  // runs first for the `ltx:appendix` units, their tag the section number alone ("Appendix A", not the kernel's
  // `\appendixname` before it; as iopart's, iopart_support_sty.rs). A v1.0.1 copy (2008/05/22; 22 of 297 copies,
  // 0711.2399) has no `\appendix`, so the article's stands where the paper ships one. Perl's elsarticle.cls.ltxml leaves
  // the kernel's ("A", equation 4, figure 2; 2609.03753, 2608.23563): KNOWN_PERL_ERRORS #1098. Guard
  // `perfect_kernel_batch78q::appendix_counters_elsarticle`.
  if crate::shipped_class::shipped_class_text("elsarticle")?
    .as_deref()
    .is_none_or(|text| crate::shipped_class::class_code_contains(text, "\\renewcommand\\appendix"))
  {
    RawTeX!(r"\renewcommand\appendix{\lx@begin@appendix\par
  \setcounter{section}{0}\setcounter{subsection}{0}\setcounter{equation}{0}%
  \gdef\thefigure{\@Alph\c@section.\arabic{figure}}\gdef\thetable{\@Alph\c@section.\arabic{table}}%
  \gdef\thesection{\appendixname~\@Alph\c@section}\@addtoreset{equation}{section}%
  \gdef\theequation{\@Alph\c@section.\arabic{equation}}%
  \gdef\fnum@appendix{\thesection}\gdef\typerefnum@appendix{\thesection}}");
  }
  crate::shipped_class::provide_shipped_aas_macros("elsarticle")?;
  {
    let _guess = OriginGuard::new(DefinitionOrigin::Fallback);
    DefMacro!("\\email{}", "\\lx@add@contact[role=email]{#1}");
    DefMacro!(
      "\\correspondingauthor[]{}",
      "\\@add@frontmatter{ltx:note}[role=corresponding]{#2}"
    );
    DefConstructor!("\\lx@elsarticle@endappendices", sub[document, _args, _props] {
      document.maybe_close_element("ltx:appendix")?;
    },
      before_digest => {
        end_appendices();
      });
    RawTeX!(
      r"\newenvironment{nomenclature}{\par\section*{Nomenclature}}{\par}
\def\deflist{\@ifnextchar[{\@deflist}{\@deflist[]}}
\newbox\defbox%
\newdimen\defboxdimen%
\def\@deflist[#1]{%
\setbox\defbox\hbox{#1:\quad}%
\defboxdimen\wd\defbox%
\def\tempa{#1}%
\par\addvspace{12pt plus2pt minus2pt}%
\setlength\parindent{0pt}%
\def\deftitle##1{{\noindent\itshape##1}\par}%
\ifx\tempa\@empty%
\def\defitem##1{\@hangfrom{##1\ }}%
\else%
\def\defitem##1{\@hangfrom{\hbox to \defboxdimen{##1\quad}}}%
\fi%
\def\defterm##1{##1\par}
}
\def\enddeflist{\par\addvspace{8pt plus2pt minus2pt}}
\newcommand\normalMode{\par\lx@elsarticle@endappendices
  \setcounter{section}{0}%
  \setcounter{subsection}{0}%
  \setcounter{equation}{0}
  \gdef\thefigure{\@Alph\c@section.\arabic{figure}}%
  \gdef\thetable{\@Alph\c@section.\arabic{table}}%
  \gdef\thesection{\@arabic\c@section}%
  \gdef\thesubsection{\c@section.\arabic{subsection}}%
  \@addtoreset{equation}{section}%
  \gdef\theequation{\@Alph\c@section.\arabic{equation}}%
  \addtocontents{toc}{\string\let\string\numberline\string\tmptocnumberline}{}{}
}"
    );
  }
});

/// The contact of an elsarticle note text (`\fntext`, `\cortext`) its key's names carry, with the mark they print.
fn marked_note_text(
  prefix: &str,
  role: &str,
  mark: Option<String>,
  key: Option<Tokens>,
  text: Tokens,
) -> Tokens {
  let key = key.map(|key| key.to_string()).unwrap_or_default();
  // (a plain key's label is settled as the entries are read, `els_settle_note_labels`: its own here, so every label
  // the notes request is defined)
  let label = if els_plain_key(&key) && !reading_author_fields() {
    els_settle_key(&key);
    s!("{LABEL_REF}{{{}}}", els_note_ref(prefix, &key))
  } else {
    els_note_label(prefix, &key)
  };
  let mark = mark
    .map(|mark| s!("\\lx@fm@entry@attr{{_fnmark}}{{{mark}}}"))
    .unwrap_or_default();
  let mut call = mouth::tokenize_internal(TeXString::assembled(s!(
    "\\lx@add@contact[label={{{label}}},role={role}]{{{mark}"
  )))
  .unlist();
  call.extend(text.unlist());
  call.push(T_END!());
  Tokens::new(call)
}

/// The entry an elsarticle key names, of the ones whose `\elsLabel` writes it ([`els_key_entry`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum ElsEntry {
  Place,
  Footnote,
  Correspondence,
}

/// The entry `key` names in elsarticle's one key space: the one whose label the .aux writes last — an `\address`'s or
/// `\affiliation`'s (at shipout) over an `\fntext`'s over a `\cortext`'s (elsarticle.cls:126-131, :766-778, :1376-1399).
fn els_key_entry(key: &str) -> Option<ElsEntry> {
  if recorded_els_key(ELS_PLACE_KEYS, key) {
    Some(ElsEntry::Place)
  } else if recorded_els_key(ELS_FNTEXT_KEYS, key) {
    Some(ElsEntry::Footnote)
  } else if recorded_els_key(ELS_CORTEXT_KEYS, key) {
    Some(ElsEntry::Correspondence)
  } else {
    None
  }
}

/// Whether the `\cortext` (`kind` "cor") or `\fntext` ("fn") keyed `key` is no name's: its key names another entry, and
/// for a `\cortext` no `\corref` names it (`\corref` prints its ∗ whatever the key's number, elsarticle.cls:188-190).
fn els_note_shadowed(kind: &str, key: &str) -> bool {
  let key = key.trim();
  if key.is_empty() {
    return false;
  }
  match (kind, els_key_entry(key)) {
    (_, Some(ElsEntry::Place)) => true,
    ("cor", Some(ElsEntry::Footnote)) => {
      !recorded_els_key(ELS_CORREF_KEYS, key) && els_outside_mark("cor").trim() != key
    },
    _ => false,
  }
}

/// A `\cortext`'s or `\fntext`'s label: its key's, `cor:<key>`/`fn:<key>`, or, where the key names another entry, none a
/// name reaches — no `:`, so Perl's prefix-stripped fallback (`relocate_annotations`) finds no name listing the key.
fn els_note_label(kind: &str, key: &str) -> String {
  if els_note_shadowed(kind, key) {
    s!("{kind}@{}", key.trim())
  } else {
    s!("{kind}:{}", els_label_key(key))
  }
}

/// Whether `key` reads back as written in a deferred label ([`els_note_ref`]): no space, brace or control sequence.
fn els_plain_key(key: &str) -> bool {
  let key = key.trim();
  !key.is_empty() && !key.contains(|c: char| c.is_whitespace() || "\\{}%#".contains(c))
}

/// The deferred label (`\lx@label@ref`) of the note of kind `kind` (`cor`, `fn`) keyed `key`.
fn els_note_ref(kind: &str, key: &str) -> String { s!("els@note@{kind}@{}", key.trim()) }

/// Record the label ([`els_note_label`]) of each note keyed `key` as its deferred label, read at the flush: the entry a
/// key names is the one whose `\elsLabel` the .aux wrote last (elsarticle.cls:126-131), whatever the order the document
/// gives them in, so a note read before the entry its key names is decided as one read after it (1711.08299; OD
/// #1067). Settled for each key as it is read (`els_settle_key`).
pub(super) fn els_settle_note_labels(key: &str) {
  if !lookup_bool(ELS_NOTE_LABELS) || reading_author_fields() || !els_plain_key(key) {
    return;
  }
  for (kind, list) in [("cor", ELS_CORTEXT_KEYS), ("fn", ELS_FNTEXT_KEYS)] {
    if recorded_els_key(list, key) {
      set_label_ref(&els_note_ref(kind, key), &els_note_label(kind, key));
    }
  }
}

/// The global value holding the marks the `\fntext`s keyed `key` print (`;<mark>;` each).
fn els_fn_marks(key: &str) -> String { s!("@elsarticle@fnmarks@{}", key.trim()) }
