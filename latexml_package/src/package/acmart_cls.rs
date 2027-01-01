//! acmart.cls — ACM article class
//! Perl: acmart.cls.ltxml (259 lines)
use latexml_core::definition::origin::{DefinitionOrigin, OriginGuard};

use crate::{
  acknowledgements::headed_by,
  engine::{
    base_utilities::{MARK_FROM_COUNTER, parts_author_names, place_teasers_after_head},
    latex_constructs::{after_float, before_xfloat},
  },
  float_description::{define_float_description, float_description_tokens},
  package::caption_sty,
  prelude::*,
};

/// This binding's frontmatter conventions (the observer's, OXIDIZED_DESIGN_DIVERGENCES #837), declared at its load
/// (`declare_frontmatter_conventions`, user ruling 2026-10-28: each binding declares its own): acmart's own `\author`
/// (below) reads an argument holding a comma as the kernel's author list (acmart.cls:1620-1621), its `\affiliation` and
/// `\email` each the current author's call — the kernel's reading. `written`: the observer's writer writes acmart's
/// creators (brief 95b, OD #942: 2311.10779, 2010.12245; a paper whose reading it cannot apply keeps today's output).
pub const FRONTMATTER_CONVENTIONS: FmConventions = FmConventions {
  name: "acmart",
  binding: "acmart.cls",
  // (its title page prints `\addresses`, never `\@author`: acmart.cls:1619-1643, :2240 `\@mkauthors`, :2631 — a
  // document's tail on `\@author` prints nowhere, FX27b)
  title_page: FmTitlePageDecl {
    author: FmAuthorPage::Own(&["acmart.cls"]),
    // (its `\maketitle` never runs `\@maketitle`: acmart.cls:2226-2379; a document's own prints nowhere, TP1b)
    maketitle_runs: &[("acmart.cls", FmMaketitleRuns::Never, "acmart.cls:2226-2379")],
    ..FM_KERNEL_CONVENTIONS.title_page
  },
  cite: "acmart.cls:1620-1621 (several authors in one `\\author`); OD #942 (2311.10779, 2010.12245)",
  ..FM_KERNEL_CONVENTIONS
};

#[rustfmt::skip]
LoadDefinitions!({
  // (this binding's frontmatter conventions, first: OXIDIZED_DESIGN_DIVERGENCES #837)
  declare_frontmatter_conventions(&FRONTMATTER_CONVENTIONS);
  // acmart.cls:44-47: before anything else the class reads `acmart-preload-hook.tex`, where a paper puts what must
  // precede its packages (2609.29962: `\PassOptionsToPackage{svgnames}{xcolor}`; without it 293 `DarkViolet` errors;
  // KNOWN_PERL_ERRORS #507), with the class's warning.
  RawTeX!(r"\InputIfFileExists{acmart-preload-hook.tex}{\ClassWarning{acmart}{I am loading acmart-preload-hook.tex. You are fully responsible for any problems from now on.}}{}");
  // Perl: LoadClass('amsart', withoptions => 1). acmart.cls:282 loads amsart
  // with `reqno` as well: ACM numbers equations on the right, where amsart's
  // default is the left (DIVERGENCES #336, KPE #306; 2605.02222, 2605.24417).
  Digest!("\\PassOptionsToClass{reqno}{amsart}")?;
  LoadClass!("amsart", withoptions => true);
  // acmart.cls's size is its format's (9pt for sigconf, 10pt for acmsmall), not the amsart option it passed: unknown.
  engine::latex_constructs::declare_class_normal_size(None);

  // Beyond-Perl fidelity (OXIDIZED_DESIGN "acmart establishes T1 font
  // encoding"): real acmart.cls loads libertine + `\RequirePackage[T1]{fontenc}`
  // (acmart.cls L867-881), so `<`/`>`/`|`/`\`/`{`/`}`/`_`/`"` are LITERAL in the
  // PDF. Neither LaTeXML binding modeled this, so both defaulted to OT1 where
  // `<`->¡, `>`->¿ (witness arXiv:2405.17739 `num < 0 && num > 0`). Perl leaves
  // it at OT1; we honor acmart's real T1 to match the PDF. Divergence from Perl.
  RequirePackage!("fontenc", options => vec!["T1".to_string()]);

  RequirePackage!("fancyhdr");
  RequirePackage!("geometry");
  // (acmart.cls:700's own load: a document's `\usepackage[margin=1in]{geometry}` is LaTeX's "Option clash")
  record_load_as_the_files_own("geometry.sty");
  RequirePackage!("comment");
  RequirePackage!("natbib");
  // (acmart.cls:299-300 `\if@ACM@natbib\RequirePackage{natbib}`: the class's own load, so a document's
  // `\usepackage[authoryear]{natbib}` is LaTeX's "Option clash", its options dropped — binding/content.rs
  // `apply_new_options_on_reload`. Under `natbib=false` (acmart.cls:131-138) the class loads no natbib: the binding's
  // load stays an early one, which the document's own load replaces.)
  // acmart.cls:379-393: the class's two citation styles, `\citestyle{acmnumeric}` (numbers in square brackets, ","
  // between them: "[1, 2]") its default under natbib, `\citestyle{acmauthoryear}` the author-year one ("[Able 2001]").
  // Perl's binding (acmart.cls.ltxml:23) only loads natbib, so acmart citations came out author-year "(Able, 2001)"
  // (KNOWN_PERL_ERRORS #1023; about 61,700 papers, witness 2112.15328). Guard
  // `perfect_kernel_batch78c::acmart_citations_are_numeric_by_default`.
  RawTeX!(r"\newcommand{\bibstyle@acmauthoryear}{\setcitestyle{authoryear,open={[},close={]},citesep={;},aysep={},%
yysep={,},notesep={, }}}
\newcommand{\bibstyle@acmnumeric}{\setcitestyle{numbers,sort&compress,open={[},close={]},citesep={,},notesep={, }}}");
  if acmart_natbib_option()? {
    // (acmart.cls:138's default `natbib=true` with it: not where the paper's copy loads natbib otherwise or not at all,
    // 2209.10785's cidr.cls)
    if crate::shipped_class::shipped_copy_makes_load("cls", &[
      r"\ExecuteOptionsX{natbib=true}",
      r"\RequirePackage{natbib}",
    ])? {
      record_load_as_the_files_own("natbib.sty");
    }
    // acmart.cls:306-345 renews `\setcitestyle` to read natbib's ordering words too (`sort`, `nosort`, `compress`,
    // `nocompress`, `sort&compress`): `acmnumeric` sorts and compresses, "[1–3]" (natbib_sty.rs `\setcitestyle`).
    AssignValue!("natbib@setcitestyle@orders" => true, Some(Scope::Global));
    RawTeX!(r"\citestyle{acmnumeric}");
  }
  RequirePackage!("textcomp");
  RequirePackage!("graphicx");
  // Real acmart.cls passes [prologue,table]{xcolor} but doesn't pass
  // dvipsnames; many user papers nevertheless use Cerulean / ForestGreen
  // etc. without an explicit \\usepackage[dvipsnames]{xcolor}. Pre-load
  // the extended palette eagerly so the named colors resolve. Witness
  // 2 acmart papers/100k cluster with `Error:unexpected:ForestGreen`.
  RequirePackage!("xcolor", options => vec!["dvipsnames".to_string()]);
  // acmart.cls:673-680: the ACM palette, which papers use by name (`\colorlet{…}{ACMPurple}`, 2609.29962; 17 papers in
  // 2609).
  RawTeX!(r"\definecolor[named]{ACMBlue}{cmyk}{1,0.1,0,0.1}
\definecolor[named]{ACMYellow}{cmyk}{0,0.16,1,0}
\definecolor[named]{ACMOrange}{cmyk}{0,0.42,1,0.01}
\definecolor[named]{ACMRed}{cmyk}{0,0.90,0.86,0}
\definecolor[named]{ACMLightBlue}{cmyk}{0.49,0.01,0,0}
\definecolor[named]{ACMGreen}{cmyk}{0.20,0,1,0.19}
\definecolor[named]{ACMPurple}{cmyk}{0.55,1,0,0.15}
\definecolor[named]{ACMDarkBlue}{cmyk}{1,0.58,0,0.21}");
  // RequirePackage('totpages');
  RequirePackage!("microtype");
  RequirePackage!("hyperref");
  RequirePackage!("caption");
  RequirePackage!("float");
  // acmart.cls:288 (TL 2025 v2.16; 121 of the 128 copies papers ship, v1.25 on) `\RequirePackage{environ}`, whose
  // `\NewEnviron` papers use without loading it (17 papers; 67u). environ has no binding: it is read raw, so only where
  // styles are (`INCLUDE_STYLES`, the ar5iv profile; amsrefs_sty.rs's idiom). Perl's acmart.cls.ltxml:32 leaves it
  // commented out (KNOWN_PERL_ERRORS #741).
  if lookup_bool("INCLUDE_STYLES") {
    RequirePackage!("environ");
  }
  // RequirePackage('zi4');
  RequirePackage!("setspace");
  // (acmart.cls's libertine and zi4 text families, for `text_metrics_known`)
  RawTeX!(r"\def\lx@dropped@rmdefault{LinuxLibertineT-TLF}\def\lx@dropped@sfdefault{LinuxBiolinumT-TLF}\def\lx@dropped@ttdefault{zi4}");
  RequirePackage!("newtxmath");
  // RequirePackage('manyfoot');
  // RequirePackage('libertine');

  // Added based on acmart.cls in texlive 2020
  RequirePackage!("xkeyval");
  // acmart.cls:49, for a paper's own `\IfDecimal`, `\StrLen` (2404.15735, 2603.13270, 2005.12816, 2208.01735). Read raw as
  // environ above; Perl's acmart.cls.ltxml:41 leaves it commented out with the packages it has no binding for.
  if lookup_bool("INCLUDE_STYLES") {
    RequirePackage!("xstring");
  }
  RequirePackage!("iftex");
  RequirePackage!("etoolbox");
  RequirePackage!("booktabs");
  RequirePackage!("refcount");
  RequirePackage!("textcase");
  RequirePackage!("hyperxmp");
  // RequirePackage('draftwatermark');
  // RequirePackage('cmap');
  // RequirePackage('pbalance');
  RequirePackage!("balance");

  //======================================================================
  // Various bits of frontmatter
  // acmart.cls:1859-1872: `\received` adds to one history, "Received #2; revised #2; …; #1 #2": the first unlabelled
  // date is the received one, a later unlabelled one "revised", a labelled one its label (a label of spaces included:
  // acmart tests `#1` for emptiness). Each is its own date, the later ones `accumulate` — Perl's
  // `\lx@add@date[role=received]` for every call (acmart.cls.ltxml:58) clears the earlier ones, so only the last
  // survived, as "Received" (KNOWN_PERL_ERRORS #522, 2307.05988).
  // The class's history text `\@received` (:1859-1872), which papers print themselves (2210.01206, 2307.15641,
  // 2607.11435 `{\small\normalfont\@received\par}`), is kept beside the dates (the class prints it at the document's
  // end, :1873-1876; here the dates are the frontmatter's).
  RawTeX!(r"\def\@received{}\newcommand\lx@acm@received@history[2][]{\def\@tempa{#1}\ifx\@tempa\@empty
  \ifx\@received\@empty\gdef\@received{Received #2}\else\g@addto@macro{\@received}{; revised #2}\fi
\else\ifx\@received\@empty\gdef\@received{#1 #2}\else\g@addto@macro{\@received}{; #1 #2}\fi\fi}");
  DefMacro!("\\received[]{}", sub[(label, date)] {
    let mut history = vec![T_CS!("\\lx@acm@received@history")];
    if let Some(label) = &label {
      history.push(T_OTHER!("["));
      history.extend(label.unlist_ref().iter().copied());
      history.push(T_OTHER!("]"));
    }
    history.push(T_BEGIN!());
    history.extend(date.unlist_ref().iter().copied());
    history.push(T_END!());
    let first = lookup_value("lx_acm_received_given").is_none();
    assign_value("lx_acm_received_given", Stored::Bool(true), Some(Scope::Global));
    let label = label.filter(|label| !label.is_empty());
    let mut out = match (&label, first) {
      (None, true) => TokenizeInternal!("\\lx@add@date[role=received]{").unlist(),
      (None, false) => TokenizeInternal!(
        "\\lx@add@frontmatter{ltx:date}[role=revised,name={revised~},accumulate=true]{"
      )
      .unlist(),
      (Some(label), _) => {
        // the role the label names: its words, lowercased and hyphenated (`accepted`, `published-online` for
        // `Published~online`)
        let words: String = label
          .unlist_ref()
          .iter()
          .map(|t| match t.get_catcode() {
            Catcode::LETTER | Catcode::OTHER => t.with_str(str::to_lowercase),
            Catcode::SPACE => " ".to_string(),
            Catcode::ACTIVE if t.with_str(|s| s == "~") => " ".to_string(),
            Catcode::CS if *t == T_CS!("\\ ") => " ".to_string(),
            _ => String::new(),
          })
          .collect();
        let role = words
          .split(|c: char| !c.is_alphanumeric())
          .filter(|w| !w.is_empty())
          .collect::<Vec<_>>()
          .join("-");
        let role = if role.is_empty() { "received".to_string() } else { role };
        let mut out = mouth::tokenize_internal(TeXString::assembled(s!(
          "\\lx@add@frontmatter{{ltx:date}}[role={role},accumulate=true,name={{"
        )))
        .unlist();
        out.extend(label.unlist_ref().iter().copied());
        out.extend(TokenizeInternal!("~}]{").unlist());
        out
      },
    };
    out.extend(date.unlist());
    out.push(T_END!());
    history.extend(out);
    Ok(Tokens::new(history))
  });
  // As the class prints them (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #921): the journal's name, the conference's line (the
  // first-page footnote, "In …" of the ACM reference) and the DOI's https://doi.org/ link (acmart.cls:2309-2321, :2961)
  // with no label; the volume "Vol. V" in the journal formats' running foot (:3088, :3206).
  DefMacro!("\\acmJournal{}", "\\lx@add@pubnote[role=journal,name={}]{#1}");
  DefMacro!("\\acmSubmissionID{}", "\\lx@add@pubnote[role=submissionid]{#1}");
  // Under `nonacm` the class prints no conference, booktitle, ISBN or price (acmart.cls:2943, :3079-3250: the rights
  // block and the ACM reference are skipped), so these notes are added only without it, as the PDF shows them
  // (display-toggle ruling 2026-10-06); an unescaped `&` in such a conference name is then legal (2403.18105). The DOI
  // stays: `printacmref=true` prints it under `nonacm` too (acmart.cls:2961), and it is read verbatim. Read when the
  // command is: a later `\@ACM@nonacmtrue` does not withdraw a note already added.
  // acmart.cls:1582-1596 also keeps the four parts, `\acmConference@shortname` (the name when no short one is given),
  // `@name`, `@date`, `@venue`, which papers print in their own lines (`\newcommand{\confdate}{\acmConference@date}`,
  // 23 papers that ship acmart.cls and 7 on TeX Live's: 2604.15990, 2604.21043, 2604.27997); outside the journal formats
  // the class starts from a placeholder conference (:1597-1600), set without its note.
  DefMacro!("\\acmConference[]{}{}{}", "\\gdef\\acmConference@shortname{#1}\\gdef\\acmConference@name{#2}\\gdef\\acmConference@date{#3}\\gdef\\acmConference@venue{#4}\\ifx\\acmConference@shortname\\@empty\\gdef\\acmConference@shortname{#2}\\fi\\if@ACM@nonacm\\else\\lx@add@pubnote[role=conference,name={}]{#2; #3; #4}\\fi");
  DefMacro!("\\acmBooktitle{}", "\\if@ACM@nonacm\\else\\lx@add@pubnote[role=booktitle]{#1}\\fi");
  DefMacro!("\\acmArticle{}", "\\lx@add@pubnote[role=article]{#1}");
  DefMacro!("\\acmArticleSeq{}", "\\lx@add@pubnote[role=articleseq]{#1}");
  // read verbatim: acmart.cls:2052 prints the DOI through `\url` (2401.02563: `10.475/123_4`, its `_` an error)
  DefMacro!("\\acmDOI Semiverbatim", "\\lx@add@pubnote[role=doi,name={}]{#1}");
  // labelled as the class prints it (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #915): acmart.cls:2320 (TL 2025)
  // `ACM~ISBN~\@acmISBN` — not the role's "ISBN: ".
  DefMacro!("\\acmISBN{}", "\\if@ACM@nonacm\\else\\lx@add@pubnote[role=isbn,name={ACM~ISBN~}]{#1}\\fi");
  DefMacro!("\\acmMonth{}", "\\lx@add@pubnote[role=publicationmonth]{#1}");
  DefMacro!("\\acmNumber{}", "\\lx@add@pubnote[role=number]{#1}");
  DefMacro!("\\acmPrice{}", "\\if@ACM@nonacm\\else\\lx@add@pubnote[role=price,name={Price:~}]{#1}\\fi");
  DefMacro!("\\acmVolume{}", "\\lx@add@pubnote[role=volume,name={Vol.~}]{#1}");
  // acmart.cls:1749-1750: `\@acmYear` (default `\the\year`) is the copyright year's default.
  RawTeX!(r"\def\@acmYear{\the\year}");
  DefMacro!("\\acmYear{}", "\\def\\@acmYear{#1}\\lx@add@date[role=published]{#1}");
  // acmart.cls:1611-1612 `\def\subtitle#1{\def\@subtitle{#1}}\subtitle{}`: the subtitle a paper's own reference line
  // tests (2608.16886 `\ifx\@subtitle\@empty`).
  DefMacro!("\\subtitle{}", "\\def\\@subtitle{#1}\\lx@add@subtitle{#1}");
  Let!("\\@subtitle", "\\@empty");
  DefMacro!("\\keywords{}", "\\lx@add@keywords{#1}");
  DefMacro!("\\terms{}", "\\lx@add@keywords{#1}");

  //======================================================================
  // Accessible figure descriptions: `\Description[short]{long}` (acmart.cls:895 gobbles both), the description of
  // the float's image, which HTML carries where PDF cannot (float_description.rs, shared with oup-authoring-template's
  // `\figalttext`).
  define_float_description("\\Description")?;
  // (at the `}` of a caption it has no long text: TeX takes the `\par` that ends the caption; 2502.05661, 2505.05428)
  DefMacro!("\\Description[]", sub[(short)] {
    let next = read_non_space()?;
    let at_end = next.is_some_and(|t| x_equals(&t, &T_END!()));
    if let Some(next) = next {
      unread_one(next);
    }
    let long = if at_end { Tokens!() } else { read_arg(ExpansionLevel::Off)? };
    Ok(float_description_tokens(short.as_ref(), &long))
  });

  //======================================================================
  // Use \author for EACH author, follow with \orcid, \affiliation, \email as needed.
  // Note that \affiliation can apply to all preceding authors without one
  // (Perl PR #2767)
  // Real acmart is \renewcommand\author[2][]: optional [short-name] (running
  // head only) + mandatory full name. Perl binds only \author{}, so a real
  // \author[F. Poli]{Federico Poli} leaks '[' and drops the name; accept the
  // optional short-name and drop it (beyond-Perl; the short name is a derived
  // running-head abbreviation, not new information).
  // An argument naming several people (a comma, acmart.cls:1620; a `\quad`, a spacing run, "and" between names) goes
  // to the kernel's list reader, one creator each (OD 1509; 2604.12138, 2302.03038, 2208.13436, 2106.11445); Perl's
  // acmart.cls.ltxml:89 makes one creator.
  DefMacro!("\\author[]{}", sub[(_short, name)] {
    let form = if parts_author_names(name.unlist_ref()) {
      "\\lx@add@authors@append"
    } else {
      "\\lx@acmart@author"
    };
    Ok(Invocation!(T_CS!(form), vec![None, Some(name)]))
  });
  DefMacro!("\\lx@acmart@author[]{}",  "\\lx@add@creator[role=author]{#2}");
  DefMacro!("\\editor{}",                "\\lx@add@creator[role=editor]{#1}");
  // (acmart.cls:1669 `\affiliation[obeypunctuation=true]{…}`: the author's own punctuation between the parts)
  DefMacro!("\\affiliation[]{}",
    "\\lx@acm@if@obeys{#1}{\\lx@add@contact[role=affiliation,annotate=new]{\\lx@acm@obeyed{#2}}}\
     {\\lx@add@contact[role=affiliation,annotate=new]{#2}}");
  DefMacro!("\\lx@acm@if@obeys{}", sub[(options)] {
    let obeys = options.to_string().replace(' ', "").split(',')
      .any(|o| matches!(o, "obeypunctuation" | "obeypunctuation=true"));
    Ok(Tokens!(T_CS!(if obeys { "\\@firstoftwo" } else { "\\@secondoftwo" })))
  });
  // (round the address with its one argument, so that each line cut from it has it)
  DefMacro!("\\lx@acm@obeyed{}", "\\let\\if@ACM@affiliation@obeypunctuation\\iftrue#1");
  DefMacro!("\\additionalaffiliation{}", "\\lx@add@contact[role=altaffiliation]{#1}");
  // (acmart.cls:2800 `\nolinkurl{##2}`: a babel shorthand in it is its character)
  DefMacro!("\\email [] Semiverbatim",   "\\lx@add@contact[role=email,name={email: }]{#2}");
  DefMacro!("\\orcid{}",                 "\\lx@add@orcid{#1}");

  //======================================================================
  // Internal structure to affiliation (Perl PR #2767: comma-joined parts;
  // empty parts skipped)
  DefMacro!("\\lx@acm@addresspartsep", "");
  // `\ignorespaces` (after `\fi`) gobbles the source newline the author writes
  // between `\institution{}`, `\city{}`, `\state{}`, `\country{}` lines — else it
  // leaks as a space BEFORE the separator comma, so a wrap puts the comma at the
  // start of the next line. The real acmart.cls does the same with `\unskip`/
  // `\ignorespaces` (acmart.cls L1679/L2879). Separator is `, ` (comma + a REGULAR
  // breakable space, matching real acmart's `, `), not `,~`, so the line breaks
  // AFTER the comma, never before it. SHARED surpass over Perl (its
  // acmart.cls.ltxml:98-101 has neither) — OXIDIZED_DESIGN #158. Witness 2605.03143.
  DefMacro!("\\lx@acm@addresspart{}{}",
    "\\if\\relax\\detokenize{#2}\\relax\\else\\if@ACM@affiliation@obeypunctuation\\else\\lx@acm@addresspartsep\\fi\\def\\lx@acm@addresspartsep{, }\\lx@acm@addresspart@{#1}{#2}\\fi\\if@ACM@affiliation@obeypunctuation\\else\\expandafter\\ignorespaces\\fi");
  DefConstructor!("\\lx@acm@addresspart@{}{}",
    "<ltx:text class='ltx_affiliation_#1' _noautoclose='1'>#2</ltx:text>",
    mode => "restricted_horizontal", enter_horizontal => true);
  // The parts are these where an author, an address or a note cut from one (2409.11440) is digested; elsewhere each name
  // is the class's own macro, by format (below), which puts its argument back into the text: `\state $W(X) \gets …$`
  // (2006.08949), `\state update $\theta$` (2408.02993).
  DefMacro!("\\lx@acm@name{}", sub[(part)] {
    let in_address = rehearsing_author_fields()
      || matches!(
        lookup_string("lx_frontmatter_item").as_str(),
        "ltx:creator" | "ltx:contact" | "ltx:note"
      );
    Ok(Tokens!(T_CS!(s!("\\lx@acm@{}@{part}", if in_address { "address" } else { "class" }))))
  });
  // (each with its one argument: the frontmatter carries such a command round each line it cuts, 1905.10289)
  DefMacro!("\\position{}",      "\\lx@acm@name{position}{#1}");
  DefMacro!("\\institution{}",   "\\lx@acm@name{institution}{#1}");
  DefMacro!("\\department",      "\\lx@acm@name{department}");
  DefMacro!("\\streetaddress{}", "\\lx@acm@name{streetaddress}{#1}");
  DefMacro!("\\city{}",          "\\lx@acm@name{city}{#1}");
  DefMacro!("\\state{}",         "\\lx@acm@name{state}{#1}");
  DefMacro!("\\postcode{}",      "\\lx@acm@name{postcode}{#1}");
  DefMacro!("\\country{}",       "\\lx@acm@name{country}{#1}");
  DefMacro!("\\lx@acm@address@position{}",      "\\lx@acm@addresspart{position}{#1}");
  DefMacro!("\\lx@acm@address@institution{}",   "\\lx@acm@addresspart{institution}{#1}");
  DefMacro!("\\lx@acm@address@department[]{}",  "\\lx@acm@addresspart{department}{#2}");
  DefMacro!("\\lx@acm@address@streetaddress{}", "\\lx@acm@addresspart{streetaddress}{#1}");
  DefMacro!("\\lx@acm@address@city{}",          "\\lx@acm@addresspart{city}{#1}");
  DefMacro!("\\lx@acm@address@state{}",         "\\lx@acm@addresspart{state}{#1}");
  DefMacro!("\\lx@acm@address@postcode{}",      "\\lx@acm@addresspart{postcode}{#1}");
  DefMacro!("\\lx@acm@address@country{}",       "\\lx@acm@addresspart{country}{#1}");

  // acmart.cls:1708-1720: footnotes of the title and the subtitle, no label (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #921).
  // Each steps the footnote counter its `\maketitle` prints their marks by, the title's notes first, then the authors'
  // (acmart.cls:1708-1731 `\stepcounter{footnote}\footnotetext`, :2237 `\@fnsymbol\c@footnote`): an `\authornote`
  // is the author's note marked so, which `\authornotemark[n]` marks again on another name (acmart.cls:1733-1738,
  // :2897 `\footnotemark[#1]`), a copy of the note there (`insert::link_marked_notes`; FIDELITY_CHARTER §4, the mark
  // rule). Perl's `\authornote` is a contact, its `\authornotemark` nothing (acmart.cls.ltxml:116, :123).
  DefMacro!("\\titlenote{}",    "\\lx@acm@titlenote@step\\lx@add@pubnote[role=note,name={}]{#1}");
  DefMacro!("\\subtitlenote{}", "\\lx@acm@titlenote@step\\lx@add@pubnote[role=note,name={}]{#1}");
  DefPrimitive!("\\lx@acm@titlenote@step", {
    let n = lookup_int("lx_acm_title_notes") + 1;
    assign_value("lx_acm_title_notes", Stored::Int(n), Some(Scope::Global));
  });
  DefPrimitive!("\\authornote{}", sub[(note)] {
    // (after the title's and the subtitle's notes digested so far; one in a `\title` argument is digested at the flush,
    // after the `\authornote`s: not counted, 0 of the 30 `\authornotemark` papers of popSHARED have one)
    let n = lookup_int("lx_acm_author_notes") + 1;
    assign_value("lx_acm_author_notes", Stored::Int(n), Some(Scope::Global));
    let mark = acm_note_mark(n + lookup_int("lx_acm_title_notes"))?;
    let mut call = TokenizeInternal!("\\lx@add@thanks").unlist();
    // (its counter's mark, which no glyph typed on the name is: `Ann Able$^{*}$\authornote{…}` prints "∗∗")
    if let Some(mark) = mark {
      call.extend(
        TokenizeInternal!(TeXString::assembled(s!("[mark={{{mark}}},{MARK_FROM_COUNTER}=true]"))).unlist(),
      );
    }
    call.push(T_BEGIN!());
    call.extend(note.unlist());
    call.push(T_END!());
    unread(Tokens::new(call));
    Ok(Vec::new())
  });
  // (a bare `\authornotemark` steps the counter for a note of no text: no mark kept, as before)
  DefMacro!("\\authornotemark[]", "\\ifx.#1.\\else\\lx@acm@authornotemark#1\\relax\\fi");
  // (its counter's mark too, carried onto the copy of the note: `Bob Baker$^{*}$\authornotemark[1]` prints "∗∗")
  DefPrimitive!("\\lx@acm@authornotemark Number", sub[(number)] {
    if let Some(mark) = acm_note_mark(number.value_of())? {
      unread(TokenizeInternal!(TeXString::assembled(s!(
        "\\lx@annotate@frontmatter{{ltx:creator}}{{ltx:note}}[role=footnotemark,mark={{{mark}}},{MARK_FROM_COUNTER}=true]{{{mark}}}"
      ))));
    }
    Ok(Vec::new())
  });
  // acmart.cls:1707, :1716, :1726: the note lists these three fill, which a document's own copy of them extends
  // (2605.28175's `\authornote`; 2605.16813, 2606.04448 `\g@addto@macro\@authornotes`; OD #1036); `\maketitle` prints
  // them (:2245-2247), each `\footnotetext` a note on the document here (`\lx@frontmatter@footnotes`).
  // :2894 `\def\@setaddresses{}`: amsart's address list at the end (ams_core_cls.rs `\enddoc@text`) is never set;
  // acmart reads `\addresses` only in `\maketitle`, where the `\@currentauthors` a document's `\@authornotemark` there
  // extends is defined (:2723-2729; 2605.28175).
  RawTeX!(r"\def\@titlenotes{}\def\@subtitlenotes{}\def\@authornotes{}\def\@setaddresses{}");
  AddToMacro!("\\lx@maketitle@body", r"\lx@frontmatter@footnotes{\@titlenotes\@subtitlenotes\@authornotes}");
  // acmart 2026 (acmart.cls:1683-1686): `\correspondingauthor` marks the current author the corresponding one, an
  // envelope (`\ding{41}`) after the name, outside anonymous mode. 76 2609 papers (2609.06664, 2609.07038).
  DefMacro!("\\correspondingauthor",
    "\\if@ACM@anonymous\\else\\lx@add@contact[role=corresponding]{\u{2709}}\\fi");

  DefMacro!("\\abstract",    "\\lx@begin@abstract");
  DefMacro!("\\endabstract", "\\lx@end@abstract");

  // Rust-only content preserves (Perl gobbles these)
  DefMacro!("\\shortauthors{}", "\\lx@add@frontmatter{ltx:note}[role=shortauthors]{#1}");
  DefMacro!("\\authorsaddresses{}",
    "\\lx@add@frontmatter{ltx:note}[role=authorsaddresses]{#1}");
  def_macro_noop("\\startPage")?;
  def_macro_noop("\\settopmatter{}")?;
  def_macro_noop("\\copyrightpermissionfootnoterule")?;
  // acmart.cls (TL 2025 :1770-1798) `\acmBadgeR[<url>]{<image>}`, `\acmBadgeL`, the artifact badges set by the title,
  // each a linked image: page decoration, dropped, its arguments with it (Perl's `\acmBadgeL` took none, so they were
  // printed as text; 2108.06610, 2404.15510).
  RawTeX!(r"\newcommand\acmBadgeR[2][]{}\let\acmBadgeL\acmBadgeR\let\acmBadge\acmBadgeR");

  //======================================================================
  // Natbib cite aliases
  Let!("\\citeN", "\\cite");
  Let!("\\cite", "\\citep");
  Let!("\\citeANP", "\\citeauthor");
  Let!("\\citeNN", "\\citeyearpar");
  Let!("\\citeyearNP", "\\citeyear");
  Let!("\\citeNP", "\\citealt");
  // acmart.cls:662. Perl's two lines are the first releases': `\citeyear` in brackets until v1.48 (the manual, "Note that
  // before version 1.48"; 1607.01569's v1.25 :386), `\shortcite` by it, with no note, until v1.26: kept for such a copy.
  let copy = crate::shipped_class::shipped_copy_text("cls")?.unwrap_or_default();
  if crate::shipped_class::class_code_lets(&copy, "\\citeyear", "\\citeyearpar") {
    Let!("\\citeyear", "\\citeyearpar");
  }
  if crate::shipped_class::class_code_contains(&copy, r"\def\shortcite#1{\citeyear{#1}}") {
    DefMacro!("\\shortcite{}", "\\citeyear{#1}");
  } else {
    DefMacro!("\\shortcite[]{}", r"\ifNAT@numbers\cite[#1]{#2}\else\citeyearpar[#1]{#2}\fi");
  }
  Let!("\\citeA", "\\citeauthor");

  DefRegister!("\\fulltextwidth" => Dimension::from_str("0pt")?);

  //======================================================================
  // Environments
  DefEnvironment!("{printonly}", "");
  DefEnvironment!("{screenonly}", "#body");
  DefEnvironment!("{anonsuppress}", "");

  //======================================================================
  // CCS descriptions
  DefMacro!("\\ccsdesc[]{}", "\\lx@add@pubnote[role=ccs,name={CCS:~}]{#2}");

  // Exclude CCSXML environment (Perl: defineExcluded(undef, 'CCSXML'))
  RawTeX!(r"\excludecomment{CCSXML}");

  //======================================================================
  // Acknowledgements
  // acmart.cls:393-397: the journal formats (`\if@ACM@journal`, set from the class options below) name the keywords
  // "Additional Key Words and Phrases"; babel's languages rename them (:403-438).
  DefMacro!("\\lx@keywords@name", "\\keywordsname:\\lx@nobreakspace");
  // acmart.cls:3570 the heading the class's `{acks}` prints, which papers reuse (`\section*{\acksname}`: 2208.13741,
  // 2609.08098, 2609.26305); babel's languages rename it (:410-437). Perl L167-168 prints a macro of its own,
  // "Acknowledgements" (KNOWN_PERL_ERRORS #1691).
  RawTeX!(r"\newcommand\acksname{Acknowledgments}");
  DefConstructor!("\\acks", "<ltx:acknowledgements name='#name'>",
    properties => { headed_by(T_CS!("\\acksname")) });
  // Perl "</ltx:acknowledgements>"; the end passes when a sectional unit closed it (OD #1275).
  DefConstructor!("\\endacks", sub[document, _whatsit, _props] {
    engine::latex_constructs::end_acknowledgements(document, "acks")?;
  });
  // acmart.cls:3595-3608 (v2.16; v1.78's :3074): an ACM-Reference-Format `.bbl`'s eprint, linked; the `.bbl`'s own
  // `\providecommand\showeprint[2][]{arXiv:#2}` fallback printed it as plain text (2108.07258, ar5iv issue 277).
  RawTeX!(r"\newcommand\showeprint[2][arxiv]{%
  \def\@tempa{#1}%
  \ifx\@tempa\@empty\def\@tempa{arxiv}\fi
  \def\@tempb{arxiv}%
  \ifx\@tempa\@tempb\relax
     arXiv:\href{https://arxiv.org/abs/#2}{#2}%
  \else
     \def\@tempb{arXiv}%
     \ifx\@tempa\@tempb\relax
       arXiv:\href{https://arxiv.org/abs/#2}{#2}%
     \else
       #1:#2%
    \fi
  \fi}");
  DefMacro!("\\grantsponsor Semiverbatim {} Semiverbatim", "Sponsor #2 \\url{#3}");
  DefMacro!("\\grantnum OptionalSemiverbatim Semiverbatim {}", "Grant \\##3");

  //======================================================================
  // Float environments
  //
  // teaserfigure: acmart.cls:2201-2203 collects the body into `\@teaserfigures`, and `\maketitle` prints it by
  // `\@mktitle\@mkauthors\@mkteasers` (:2240, :2899) in its top-matter box, ahead of the abstract, CCS concepts and
  // keywords (:2331-2346). Digested in place as a float (Perl acmart.cls.ltxml:165-171), so its caption, number and label
  // resolve as any figure's (2606.22880's is `\ref`-ed 6+ times); the close below moves it into that box, a continued
  // title page (DG 2026-11-23, superseding 2026-07-13's "no frontmatter markup over the figure").
  DefEnvironment!("{teaserfigure}[]",
    "<ltx:figure xml:id='#id' inlist='#inlist' class='ltx_teaserfigure' ?#1(placement='#1')>#tags#body</ltx:figure>",
    // A plain closer runs away in TeX: `\Collect@Body` collects the body up to `\end{X}` (acmart.cls:991-1003, :2201-2202).
    tex_group => { TexGroup::Box },
    // (its lines the text's: `\maketitle` prints it before the page turns two-column, acmart.cls:2238, pdflatex 506.295pt
    // in sigconf)
    before_digest => {
      before_xfloat("figure", false)?;
      set_one_column_block_width()?;
      declare_float_across_columns();
    },
    after_digest => sub[whatsit] { after_float(whatsit); },
    mode => "internal_vertical"
  );
  // The teasers, in source order, after the authors as `\@mkteasers` prints them (sigchi-a: after the title, its
  // authors following, :2240-2242), wherever written (Perl: ahead of the title), in one continued title page: frontmatter
  // may follow it, as no body figure (OXIDIZED_DESIGN_DIVERGENCES #1146).
  Tag!("ltx:document", after_close => sub[document, root] {
    let teasers = document.findnodes("descendant::ltx:figure[contains(@class,'ltx_teaserfigure')]", Some(root));
    let head = if x_equals(&T_CS!("\\if@ACM@sigchiamode"), &T_CS!("\\iftrue")) {
      "ltx:title | ltx:subtitle"
    } else {
      "ltx:title | ltx:subtitle | ltx:creator"
    };
    place_teasers_after_head(document, root, head, &teasers)?;
  });

  DefEnvironment!("{marginfigure}[]",
    "<ltx:figure xml:id='#id' inlist='#inlist' class='ltx_marginfigure' ?#1(placement='#1')>#tags#body</ltx:figure>",
    // A plain closer runs away in TeX: `\Collect@Body` collects the body up to `\end{X}` (acmart.cls:991-1003, :2201-2202).
    tex_group => { TexGroup::Box },
    before_digest => { before_xfloat("figure", false)?; declare_margin_float(); },
    after_digest => sub[whatsit] { after_float(whatsit); },
    mode => "internal_vertical"
  );

  DefEnvironment!("{margintable}[]",
    "<ltx:table xml:id='#id' inlist='#inlist' class='ltx_margintable' ?#1(placement='#1')>#tags#body</ltx:table>",
    // A plain closer runs away in TeX: `\Collect@Body` collects the body up to `\end{X}` (acmart.cls:991-1003, :2201-2202).
    tex_group => { TexGroup::Box },
    before_digest => { before_xfloat("table", false)?; declare_margin_float(); },
    after_digest => sub[whatsit] { after_float(whatsit); },
    mode => "internal_vertical"
  );

  //======================================================================
  // Sidebar — Perl L200-210
  DefMacro!("\\sidebarname", "Sidebar");
  DefMacro!("\\fnum@sidebar", "\\sidebarname\\nobreakspace\\thesidebar");
  DefMacro!("\\format@title@sidebar{}", "\\lx@tag{\\fnum@sidebar: }#1");

  // Perl L204-210: the {sidebar} env wraps body in <ltx:sidebar>. The
  // Perl signature is `{}{} Undigested [] {}` — title, bio, id, mark.
  // Rust previously had no sidebar env defined so ACM papers using
  // `\begin{sidebar}{title}...\end{sidebar}` hit undefined-env.
  // Simplified template (Perl has the title / creator fields
  // commented out too, so #body is the practical payload). The
  // optional labels/id attributes resolve via LaTeXML's normal
  // xml:id/labels machinery on DefEnvironment bodies.
  DefEnvironment!("{sidebar}{} Undigested [] {}",
    "<ltx:sidebar xml:id='#id'>#body</ltx:sidebar>",
    // A plain closer runs away in TeX: `\Collect@Body` collects the body up to `\end{sidebar}` (acmart.cls:987-988).
    tex_group => { TexGroup::Box });

  //======================================================================
  // Theorem styles via RawTeX
  RawTeX!(r"\def\@acmplainbodyfont{\itshape}");
  // acmart.cls:3333-3340 (TL 2025): the section-heading fonts a style patches (pvldb.sty:35
  // `\expandafter\def\expandafter\@secfont\expandafter{\@secfont\MakeTextUppercase}`, 2609.00548).
  RawTeX!(r"\def\section@raggedright{\@rightskip\@flushglue\rightskip\@rightskip\leftskip\z@skip\parindent\z@}
\def\@secfont{\sffamily\bfseries\section@raggedright}\def\@subsecfont{\sffamily\bfseries\section@raggedright}
\def\@subsubsecfont{\sffamily\itshape}\def\@parfont{\itshape}");
  RawTeX!(r"\def\@acmplainindent{\parindent}");
  RawTeX!(r"\def\@acmplainheadfont{\scshape}");
  RawTeX!(r"\def\@acmplainnotefont{\@empty}");

  RawTeX!(r"\newtheoremstyle{acmplain}%
  {.5\baselineskip\@plus.2\baselineskip\@minus.2\baselineskip}%
  {.5\baselineskip\@plus.2\baselineskip\@minus.2\baselineskip}%
  {\@acmplainbodyfont}{\@acmplainindent}{\@acmplainheadfont}{.}{.5em}%
  {\thmname{#1}\thmnumber{ #2}\thmnote{ {\@acmplainnotefont(#3)}}}");

  RawTeX!(r"\def\@acmdefinitionbodyfont{\normalfont}");
  RawTeX!(r"\def\@acmdefinitionindent{\parindent}");
  RawTeX!(r"\def\@acmdefinitionheadfont{\itshape}");
  RawTeX!(r"\def\@acmdefinitionnotefont{\@empty}");

  RawTeX!(r"\newtheoremstyle{acmdefinition}%
  {.5\baselineskip\@plus.2\baselineskip\@minus.2\baselineskip}%
  {.5\baselineskip\@plus.2\baselineskip\@minus.2\baselineskip}%
  {\@acmdefinitionbodyfont}{\@acmdefinitionindent}{\@acmdefinitionheadfont}{.}{.5em}%
  {\thmname{#1}\thmnumber{ #2}\thmnote{ {\@acmdefinitionnotefont(#3)}}}");

  // acmart.cls:3460-3489 (TL 2025; 2510.04987's copy :3405-3430): the class's theorems are made at the end of the
  // preamble, under the `acmthm` key (default true, :86-93), each only when the document has not defined that name,
  // so an author's own `\newtheorem{theorem}` (numbered as the author says: 2306.01662, PDF "Theorem 1", "Theorem 2")
  // or `\newcommand{\example}` (2510.04987) wins. Perl's acmart.cls.ltxml:236-243 makes them at class load.
  RawTeX!(r"\theoremstyle{acmplain}");
  RawTeX!(
    r"\AtEndPreamble{\if@ACM@acmthm
  \theoremstyle{acmplain}%
  \@ifundefined{theorem}{\newtheorem{theorem}{Theorem}[section]}{}%
  \@ifundefined{conjecture}{\newtheorem{conjecture}[theorem]{Conjecture}}{}%
  \@ifundefined{proposition}{\newtheorem{proposition}[theorem]{Proposition}}{}%
  \@ifundefined{lemma}{\newtheorem{lemma}[theorem]{Lemma}}{}%
  \@ifundefined{corollary}{\newtheorem{corollary}[theorem]{Corollary}}{}%
  \theoremstyle{acmdefinition}%
  \@ifundefined{example}{\newtheorem{example}[theorem]{Example}}{}%
  \@ifundefined{definition}{\newtheorem{definition}[theorem]{Definition}}{}%
  \fi
  \theoremstyle{acmplain}}"
  );

  Let!("\\proof", "\\@proof");
  Let!("\\endproof", "\\end@proof");

  // acmart.cls:2010-2013 `\setcctype[version]{type}` stores the Creative Commons licence, which the
  // `cc` copyright mode's statement names (`\lx@acm@copyright`, ported below): 2406.09266 (`nonacm` +
  // cc) gets the licence pubnote; 2406.04861 (`authorversion` + cc) the copyright line only, as acmart
  // prints no permission text under `authorversion`.

  // acmart conditional toggles — declare as conditionals so user
  // paper's \@printpermissiontrue / \@printccstrue / \@printcopyrighttrue
  // etc. don't error. The list mirrors `\newif` declarations in
  // acmart.cls (TL2025 L181-L200); paper-local extension styles such
  // as `popets.sty` (acmart-derived) flip these without re-declaring,
  // so we must predeclare all of them. Driver: arXiv-2503.08256v1
  // (popets/acmart) where `\@acmownedfalse`, `\@acmownedtrue`, and
  // `\@ACM@journal@bibstripfalse` came up undefined.
  DefConditional!("\\if@printpermission");
  DefConditional!("\\if@printccs");
  DefConditional!("\\if@printcopyright");
  DefConditional!("\\if@printcopyrightbox");
  DefConditional!("\\if@printfolios");
  DefConditional!("\\if@acmReview");
  DefConditional!("\\if@ACM@manuscript");
  // \if@ACM@nonacm is the `nonacm` boolkey (acmart.cls:111), set from the
  // class options below; some papers also call `\@ACM@nonacmtrue` in the
  // preamble, which then suppresses the copyright statement. Witness 2211.10881.
  DefConditional!("\\if@ACM@nonacm");
  // acmart.cls:123-130 the `balance` (default true) and `pbalance` boolkeys; papers call
  // `\@ACM@balancefalse` in the preamble (11 2609 papers, 2609.05406).
  DefConditional!("\\if@ACM@balance");
  Let!("\\if@ACM@balance", "\\iftrue");
  DefConditional!("\\if@ACM@pbalance");
  // acmart.cls:86-93 the `acmthm` boolkey (default true): the class's theorem set, made at the end of the preamble.
  DefConditional!("\\if@ACM@acmthm");
  Let!("\\if@ACM@acmthm", "\\iftrue");
  // acmart.cls:139 the `anonymous` boolkey, set from the class options below; the class and its
  // author macros (`\correspondingauthor`, :1683) test it (8 2609 papers named it, 2609.06664).
  DefConditional!("\\if@ACM@anonymous");
  DefConditional!("\\if@ACM@journal");
  DefConditional!("\\if@ACM@journal@bibstrip");
  DefConditional!("\\if@ACM@journal@bibstrip@or@tog");
  DefConditional!("\\if@ACM@sigchiamode");
  DefConditional!("\\if@ACM@engage");
  DefConditional!("\\if@ACM@acmcp");
  DefConditional!("\\if@ACM@newfonts");
  DefConditional!("\\if@Description@present");
  DefConditional!("\\if@undescribed@images");
  DefConditional!("\\if@ACM@maketitle@typeset");
  DefConditional!("\\if@insideauthorgroup");
  DefConditional!("\\if@acmowned");
  DefConditional!("\\if@ACM@instpresent");
  DefConditional!("\\if@ACM@citypresent");
  DefConditional!("\\if@ACM@countrypresent");
  DefConditional!("\\if@ACM@affiliation@obeypunctuation");

  // acmart.cls L578: \def\@makefntext{\noindent\@makefnmark}.
  // Footnote helper used by acmart at L587/L600 in some path our
  // stub doesn't replicate; some templates probe it before our
  // explicit definition. Stub as a no-op so footnote processing
  // continues. Witness 2408.09084, 2408.03532 (sigconf papers).
  def_macro_noop("\\@makefntext")?;

  DefConditional!("\\if@ACM@authorversion");
  // acmart.cls:1956-2200 (TL2025): `\setcopyright` selects the copyright mode, whose owner and
  // permission texts acmart prints in the first-page footnote at `\maketitle` (:2264-2296); the
  // binding stored the mode's keyword as the copyright date. The statement is the frontmatter's:
  // the permission text a `license` pubnote, `\copyright\ <year>\ <owner>` the copyright date.
  // The cc mode's text names the licence without the CC logo (`\IfEq`/`\href`/`\includegraphics`,
  // :2178-2195). Without `\copyrightyear`/`\acmYear` the year is `\the\year`, the conversion's, as
  // pdflatex's. Guards `perfect_kernel_batch58::{acmart_copyright_statement_is_frontmatter,
  // acmart_nonacm_prints_no_statement, acmart_renewed_sink_prints_no_statement,
  // acmart_public_domain_year_has_no_copyright_sign}`; witnesses 2605.02222, 2605.03623, 2605.11901.
  RawTeX!(r#"\define@choicekey*{ACM@}{acmcopyrightmode}[%
  \acm@copyrightinput\acm@copyrightmode]{none,%
    acmcopyright,acmlicensed,rightsretained,%
    usgov,usgovmixed,cagov,cagovmixed,licensedusgovmixed,%
    licensedcagov,licensedcagovmixed,othergov,licensedothergov,%
    iw3c2w3,iw3c2w3g,cc}{%
  \@printpermissiontrue
  \@printcopyrighttrue
  \@acmownedtrue
  \ifnum\acm@copyrightmode=0\relax % none
   \@printpermissionfalse
   \@printcopyrightfalse
   \@acmownedfalse
  \fi
  \ifnum\acm@copyrightmode=2\relax % acmlicensed
   \@acmownedfalse
  \fi
  \ifnum\acm@copyrightmode=3\relax % rightsretained
   \@acmownedfalse
  \fi
  \ifnum\acm@copyrightmode=4\relax % usgov
   \@printpermissiontrue
   \@printcopyrightfalse
   \@acmownedfalse
  \fi
  \ifnum\acm@copyrightmode=6\relax % cagov
   \@acmownedfalse
  \fi
  \ifnum\acm@copyrightmode=8\relax % licensedusgovmixed
   \@acmownedfalse
  \fi
  \ifnum\acm@copyrightmode=9\relax % licensedcagov
   \@acmownedfalse
  \fi
  \ifnum\acm@copyrightmode=10\relax % licensedcagovmixed
   \@acmownedfalse
  \fi
  \ifnum\acm@copyrightmode=11\relax % othergov
   \@acmownedtrue
  \fi
  \ifnum\acm@copyrightmode=12\relax % licensedothergov
   \@acmownedfalse
  \fi
  \ifnum\acm@copyrightmode=13\relax % iw3c2w3
   \@acmownedfalse
  \fi
  \ifnum\acm@copyrightmode=14\relax % iw3c2w3g
   \@acmownedfalse
  \fi
  \ifnum\acm@copyrightmode=15\relax % cc
   \@acmownedfalse
  \fi}
\def\setcopyright#1{\setkeys{ACM@}{acmcopyrightmode=#1}}
\setcopyright{acmlicensed}
\newcommand\setcctype[2][4.0]{%
  \def\ACM@cc@version{#1}%
  \def\ACM@cc@type{#2}}
\setcctype{by}
\def\@copyrightowner{%
  \ifcase\acm@copyrightmode\relax % none%
  \or % acmcopyright
  ACM\@.%
  \or % acmlicensed
  Copyright held by the owner/author(s). Publication rights licensed to
  ACM\@.%
  \or % rightsretained
  Copyright held by the owner/author(s).%
  \or % usgov%
  \or % usgovmixed
  Copyright held by the owner/author(s).%
  \or % cagov
  Copyright Crown in Right of Canada.%
  \or %cagovmixed
  Copyright held by the owner/author(s).%
  \or %licensedusgovmixed
  Copyright held by the owner/author(s). Publication rights licensed to
  ACM\@.%
  \or % licensedcagov
  Copyright held by the owner/author(s).%
  \or %licensedcagovmixed
  Copyright held by the owner/author(s). Publication rights licensed to
  ACM\@.%
  \or % othergov
  Copyright held by the owner/author(s).%
  \or % licensedothergov
  Copyright held by the owner/author(s). Publication rights licensed to
  ACM\@.%
  \or % ic2w3www
  IW3C2 (International World Wide Web Conference Committee), published
  under Creative Commons CC-BY~4.0 License.%
  \or % ic2w3wwwgoogle
  IW3C2 (International World Wide Web Conference Committee), published
  under Creative Commons CC-BY-NC-ND~4.0 License.%
  \or % cc
  Copyright held by the owner/author(s).%
  \fi}
\def\@formatdoi#1{\url{https://doi.org/#1}}
\def\@copyrightpermission{%
  \ifcase\acm@copyrightmode\relax % none%
  \or % acmcopyright
   Permission to make digital or hard copies of all or part of this
   work for personal or classroom use is granted without fee provided
   that copies are not made or distributed for profit or commercial
   advantage and that copies bear this notice and the full citation on
   the first page. Copyrights for components of this work owned by
   others than ACM must be honored. Abstracting with credit is
   permitted. To copy otherwise, or republish, to post on servers or
   to redistribute to lists, requires prior specific permission
   and\hspace*{.5pt}/or
   a fee. Request permissions from permissions@acm.org.%
  \or % acmlicensed
   Permission to make digital or hard copies of all or part of this
   work for personal or classroom use is granted without fee provided
   that copies are not made or distributed for profit or commercial
   advantage and that copies bear this notice and the full citation on
   the first page. Copyrights for components of this work owned by
   others than the author(s) must be honored. Abstracting with credit
   is permitted. To copy otherwise, or republish, to post on servers
   or to redistribute to lists, requires prior specific permission
   and\hspace*{.5pt}/or a fee. Request permissions from
   permissions@acm.org.%
  \or % rightsretained
   Permission to make digital or hard copies of all or part of this
   work for personal or classroom use is granted without fee provided
   that copies are not made or distributed for profit or commercial
   advantage and that copies bear this notice and the full citation on
   the first page. Copyrights for third-party components of this work
   must be honored. For all other uses, contact the
   owner\hspace*{.5pt}/author(s).%
  \or % usgov
   This paper is authored by an employee(s) of the United States
   Government and is in the public domain. Non-exclusive copying or
   redistribution is allowed, provided that the article citation is
   given and the authors and agency are clearly identified as its
   source. Request permissions from
   owner\hspace*{.5pt}/author(s).%
  \or % usgovmixed
   ACM acknowledges that this contribution was authored or co-authored
   by an employee, contractor, or affiliate of the United States
   government. As such, the United States government retains a
   nonexclusive, royalty-free right to publish or reproduce this
   article, or to allow others to do so, for government purposes
   only. Request permissions from owner\hspace*{.5pt}/author(s).%
  \or % cagov
   This article was authored by employees of the Government of
   Canada. As such, the Canadian government retains all interest in
   the copyright to this work and grants to ACM a nonexclusive,
   royalty-free right to publish or reproduce this article, or to
   allow others to do so, provided that clear attribution is given
   both to the authors and the Canadian government agency employing
   them. Permission to make digital or hard copies for personal or
   classroom use is granted. Copies must bear this notice and the full
   citation on the first page. Copyrights for components of this work
   owned by others than the Canadian Government must be honored. To
   copy otherwise, distribute, republish, or post, requires prior
   specific permission and/or a fee. Request permissions from
   owner\hspace*{.5pt}/author(s).%
  \or % cagovmixed
   ACM acknowledges that this contribution was co-authored by an
   affiliate of the national government of Canada. As such, the Crown
   in Right of Canada retains an equal interest in the
   copyright. Reprints must include clear attribution to ACM and the
   author’s government agency affiliation. Permission to make digital
   or hard copies for personal or classroom use is granted. Copies
   must bear this notice and the full citation on the first
   page. Copyrights for components of this work owned by others than
   ACM must be honored. To copy otherwise, distribute, republish, or
   post, requires prior specific permission and/or a fee. Request
   permissions from owner\hspace*{.5pt}/author(s).%
  \or % licensedusgovmixed
   Publication rights licensed to ACM\@. ACM acknowledges that this
   contribution was authored or co-authored by an employee, contractor
   or affiliate of the United States government. As such, the
   Government retains a nonexclusive, royalty-free right to publish or
   reproduce this article, or to allow others to do so, for Government
   purposes only. Request permissions from
   owner\hspace*{.5pt}/author(s).%
  \or % licensedcagov
   This article was authored by employees of the Government of
   Canada. As such, the Canadian government retains all interest in
   the copyright to this work and grants to ACM a nonexclusive,
   royalty-free right to publish or reproduce this article, or to
   allow others to do so, provided that clear attribution is given
   both to the authors and the Canadian government agency employing
   them. Permission to make digital or hard copies for personal or
   classroom use is granted. Copies must bear this notice and the full
   citation on the first page. Copyrights for components of this work
   owned by others than the Canadian Government must be honored. To
   copy otherwise, distribute, republish, or post, requires prior
   specific permission and/or a fee. Request permissions from
   owner\hspace*{.5pt}/author(s).%
  \or % licensedcagovmixed
   Publication rights licensed to ACM. ACM acknowledges that this
   contribution was authored or co-authored by an employee, contractor
   or affiliate of the national government of Canada. As such, the
   Government retains a nonexclusive, royalty-free right to publish or
   reproduce this article, or to allow others to do so, for Government
   purposes only. Request permissions from
   owner\hspace*{.5pt}/author(s).%
  \or % othergov
   ACM acknowledges that this contribution was authored or co-authored
   by an employee, contractor or affiliate of a national
   government. As such, the Government retains a nonexclusive,
   royalty-free right to publish or reproduce this article, or to
   allow others to do so, for Government purposes only. Request
   permissions from owner\hspace*{.5pt}/author(s).%
  \or % licensedothergov
   Publication rights licensed to ACM\@. ACM acknowledges that this
   contribution was authored or co-authored by an employee, contractor
   or affiliate of a national government. As such, the Government
   retains a nonexclusive, royalty-free right to publish or reproduce
   this article, or to allow others to do so, for Government purposes
   only. Request permissions from owner\hspace*{.5pt}/author(s).%
 \or % iw3c2w3
   This paper is published under the Creative Commons Attribution~4.0
   International (CC-BY~4.0) license. Authors reserve their rights to
   disseminate the work on their personal and corporate Web sites with
   the appropriate attribution.%
 \or % iw3c2w3g
   This paper is published under the Creative Commons
   Attribution-NonCommercial-NoDerivs~4.0 International
   (CC-BY-NC-ND~4.0) license. Authors reserve their rights to
   disseminate the work on their personal and corporate Web sites with
   the appropriate attribution.%
 \or % CC
   This work is licensed under a Creative Commons
   \lx@acm@cc@name\ License.%
 \fi}
%%
\def\copyrightyear#1{\def\@copyrightyear{#1}}
\copyrightyear{\@acmYear}
\def\lx@acm@cc@name{\ifx\ACM@cc@type\lx@acm@cc@zero CC0 1.0 Universal\else%
  \ifx\ACM@cc@type\lx@acm@cc@by Attribution\fi%
  \ifx\ACM@cc@type\lx@acm@cc@bysa Attribution-ShareAlike\fi%
  \ifx\ACM@cc@type\lx@acm@cc@bynd Attribution-NoDerivatives\fi%
  \ifx\ACM@cc@type\lx@acm@cc@bync Attribution-NonCommercial\fi%
  \ifx\ACM@cc@type\lx@acm@cc@byncsa Attribution-NonCommercial-ShareAlike\fi%
  \ifx\ACM@cc@type\lx@acm@cc@byncnd Attribution-NonCommercial-NoDerivatives\fi%
  ~\ifx\ACM@cc@version\lx@acm@cc@four 4.0 International\else 3.0 Unported\fi\fi}
\def\lx@acm@cc@zero{zero}\def\lx@acm@cc@by{by}\def\lx@acm@cc@bysa{by-sa}\def\lx@acm@cc@bynd{by-nd}
\def\lx@acm@cc@bync{by-nc}\def\lx@acm@cc@byncsa{by-nc-sa}\def\lx@acm@cc@byncnd{by-nc-nd}
\def\lx@acm@cc@four{4.0}
\def\footnotetextcopyrightpermission#1{#1}
\def\lx@date@copyrightyear@name{}
\def\lx@acm@copyright{%
  \if@ACM@nonacm
    \ifnum\acm@copyrightmode=15\relax
      \footnotetextcopyrightpermission{\lx@add@pubnote[role=license]{\@copyrightpermission}}%
    \fi
  \else
    \if@ACM@acmcp\else
      \footnotetextcopyrightpermission{%
        \if@ACM@authorversion\else
          \if@printpermission\lx@add@pubnote[role=license]{\@copyrightpermission}\fi
        \fi
        \if@printcopyright
          \lx@add@copyright{\@copyrightyear\ \@copyrightowner}%
        \else
          \ifx\@copyrightyear\@empty\else\lx@add@date[role=copyrightyear]{\@copyrightyear.}\fi
        \fi}%
    \fi
  \fi}"#);
  // acmart.cls:103-122, :51-57, :244-246: the `nonacm` and `authorversion` boolkeys and the `acmcp`
  // format, read from the class's own options as xkeyval's `\ProcessOptionsX` sees them (the binding
  // passes its options to amsart unprocessed): `\opt@acmart.cls`, which also holds what
  // `\PassOptionsToClass` or a wrapper class's `\LoadClass[...]{acmart}` gave it, the last setting of a
  // key winning. Spaces are removed and one brace pair is stripped from a value; key names stay
  // case-sensitive, while the boolkey values and the `format` choice (`\define@choicekey*`) are
  // compared lowercased. Witnesses 2605.30212 (`authorversion,nonacm`), 2406.04861
  // (`[authorversion, acmsmall]`).
  {
    let mut options = String::new();
    for list in ["\\opt@acmart.cls", "\\@classoptionslist"] {
      if let Some(defn) = lookup_definition(&T_CS!(list))?
        && let Some(ExpansionBody::Tokens(body)) = defn.get_expansion()
      {
        options = body.to_string();
        break;
      }
    }
    let (mut nonacm, mut authorversion, mut anonymous, mut format) =
      (false, false, false, String::from("manuscript"));
    // acmart.cls:123-130: `balance` defaults true, `pbalance` false.
    let (mut balance, mut pbalance) = (true, false);
    let mut acmthm = true;
    // acmart.cls:171-175: each `language=` after an "english" the first one adds; babel's main one is the last.
    let mut languages = String::new();
    for option in options.split(',') {
      let option: String = option.chars().filter(|c| !c.is_whitespace()).collect();
      let (key, value) = match option.split_once('=') {
        Some((key, value)) => {
          let value = value.strip_prefix('{').and_then(|v| v.strip_suffix('}')).unwrap_or(value);
          (key, Some(value.to_lowercase()))
        },
        None => (option.as_str(), None),
      };
      let flag = |value: &Option<String>| value.as_deref().is_none_or(|v| v == "true");
      match key {
        "nonacm" => nonacm = flag(&value),
        "authorversion" => authorversion = flag(&value),
        "anonymous" => anonymous = flag(&value),
        "balance" => balance = flag(&value),
        "pbalance" => pbalance = flag(&value),
        "acmthm" => acmthm = flag(&value),
        "language" => {
          languages.push_str(if languages.is_empty() { "english" } else { "" });
          languages.push_str(&s!(", {}", value.unwrap_or_default()));
        },
        "format" => format = value.unwrap_or_else(|| String::from("manuscript")),
        "manuscript" | "acmsmall" | "acmlarge" | "acmtog" | "sigconf" | "siggraph" | "sigplan"
        | "sigchi" | "sigchi-a" | "acmengage" | "acmcp"
          if value.is_none() =>
        {
          format = key.to_string()
        },
        _ => {},
      }
    }
    RawTeX!(&s!("\\def\\ACM@languages{{{languages}}}"));
    if anonymous {
      Digest!("\\@ACM@anonymoustrue")?;
    }
    if !balance {
      Digest!("\\@ACM@balancefalse")?;
    }
    if pbalance {
      Digest!("\\@ACM@pbalancetrue")?;
    }
    if !acmthm {
      Digest!("\\@ACM@acmthmfalse")?;
    }
    if nonacm {
      Digest!("\\@ACM@nonacmtrue")?;
    }
    if authorversion {
      Digest!("\\@ACM@authorversiontrue")?;
    }
    if format == "acmcp" {
      Digest!("\\@ACM@acmcptrue")?;
    }
    // acmart.cls:51-56 `\define@choicekey*+{…}{format}[\ACM@format\ACM@format@nr]`: the format's name and its number
    // in the choice list, which the class's font and proof settings below dispatch on.
    let number = ["manuscript", "acmsmall", "acmlarge", "acmtog", "sigconf", "siggraph", "sigplan", "sigchi",
      "sigchi-a", "acmengage", "acmcp"].iter().position(|f| *f == format).unwrap_or(0);
    RawTeX!(&s!("\\def\\ACM@format{{{format}}}\\def\\ACM@format@nr{{{number}}}"));
    // acmart.cls:165-170, :255-282: the size option, else the format's, is amsart's (`\@ptsize`, which a4.sty reads).
    let size = match last_class_option(&["8pt", "9pt", "10pt", "11pt", "12pt"]) {
      Some("8pt") => "8",
      Some("9pt") => "9",
      Some("10pt") => "0",
      Some("11pt") => "1",
      Some("12pt") => "2",
      _ if matches!(format.as_str(), "acmsmall" | "acmlarge" | "sigplan" | "sigchi-a" | "acmengage") => "0",
      _ => "9",
    };
    RawTeX!(&s!("\\def\\@ptsize{{{size}}}"));
    // acmart.cls:700-779: the format's page, after geometry has read the class options (`screen` is a geometry key
    // too, its 225mm x 180mm); amsart's head and foot (amsart.cls:228-229) count in its height.
    RawTeX!(r"\headheight=8pt \headsep=14pt \footskip=12pt\relax");
    RawTeX!(match format.as_str() {
      "acmsmall" | "acmcp" => r"\geometry{twoside=true,includeheadfoot,head=13pt,foot=2pc,paperwidth=6.75in,paperheight=10in,
top=58pt,bottom=44pt,inner=46pt,outer=46pt,marginparwidth=2pc,heightrounded}",
      "acmlarge" => r"\geometry{twoside=true,head=13pt,foot=2pc,paperwidth=8.5in,paperheight=11in,includeheadfoot,
top=78pt,bottom=114pt,inner=81pt,outer=81pt,marginparwidth=4pc,heightrounded}",
      "acmtog" => r"\geometry{twoside=true,head=13pt,foot=2pc,paperwidth=8.5in,paperheight=11in,includeheadfoot,
columnsep=24pt,top=52pt,bottom=75pt,inner=52pt,outer=52pt,marginparwidth=2pc,heightrounded}",
      "sigconf" | "siggraph" | "acmengage" => r"\geometry{twoside=true,head=13pt,paperwidth=8.5in,paperheight=11in,
includeheadfoot,columnsep=2pc,top=57pt,bottom=73pt,inner=54pt,outer=54pt,marginparwidth=2pc,heightrounded}",
      "sigplan" => r"\geometry{twoside=true,head=13pt,paperwidth=8.5in,paperheight=11in,includeheadfoot=false,
columnsep=2pc,top=1in,bottom=1in,inner=0.75in,outer=0.75in,marginparwidth=2pc,heightrounded}",
      "sigchi" => r"\geometry{twoside=true,head=13pt,paperwidth=8.5in,paperheight=11in,includeheadfoot,columnsep=2pc,
top=66pt,bottom=73pt,inner=54pt,outer=54pt,marginparwidth=2pc,heightrounded}",
      "sigchi-a" => r"\geometry{twoside=false,head=13pt,paperwidth=11in,paperheight=8.5in,includeheadfoot,
marginparsep=72pt,marginparwidth=170pt,columnsep=20pt,top=72pt,bottom=72pt,left=314pt,right=72pt}",
      _ => r"\geometry{letterpaper,head=13pt,marginparwidth=6pc,heightrounded}",
    });
    // The page a float's panels are set in rows against (the panel grid rule, `declare_panel_page`): the format's
    // geometry (acmart.cls:701-779), as pdflatex gives it after `\maketitle`, which sets the two-column formats in two
    // columns (:2464-2486 `\twocolumn[\box\mktitle@bx]`) — sigconf, siggraph, sigchi and acmengage 506.295pt in two
    // 241.147pt columns 2pc apart, sigplan 505.89pt in two of 240.945pt, acmtog 510.295pt in two of 243.147pt (24pt
    // apart). The registers' 345pt read as the page made a sigconf `figure*` one column wide where the PDF sets it 2.100
    // (review rev79c2 finding 1). The one-column formats are the registers' page.
    let declared = match format.as_str() {
      "sigconf" | "siggraph" | "sigchi" | "acmengage" => Some((241.14749, 506.295)),
      "sigplan" => Some((240.94499, 505.89)),
      "acmtog" => Some((243.14749, 510.295)),
      _ => None,
    };
    // acmart's two-column formats begin one-column and switch at `\maketitle`'s `\twocolumn[\box\mktitle@bx]`
    // (acmart.cls:2464-2486; QA14K3), while `{abstract}` prints after it (`:2331` `\@mkabstract`) in the column.
    if let Some((column, text)) = declared {
      declare_panel_page(column, text, false)?;
      declare_twocolumn_at_maketitle();
      declare_panel_paper();
      declare_panel_body_size(match size {
        "8" => 8.0,
        "9" => 9.0,
        "1" => 10.95,
        "2" => 12.0,
        _ => 10.0,
      });
      declare_page_before_title(true);
      AddToMacro!("\\lx@maketitle@body", r"\lx@page@known");
    } else {
      declare_page_unverified();
    }
    // sigchi-a sets `\@ACM@sigchiamodetrue` (acmart.cls:238-240) and with it a sans body (:888-890
    // `\renewcommand{\familydefault}{\sfdefault}`; OXIDIZED_DESIGN_DIVERGENCES #779); aamas.cls passes its format on.
    if format == "sigchi-a" {
      RawTeX!(r"\@ACM@sigchiamodetrue\renewcommand{\familydefault}{\sfdefault}");
    }
  }
  // acmart.cls:214-254: the manuscript, journal and bibstrip flags by format, the journal formats manuscript, acmsmall,
  // acmlarge, acmtog and acmcp (the class's own tests, and papers', read them: the caption settings below, the
  // placeholder conference further down).
  RawTeX!(r"\ifnum\ACM@format@nr=0\relax\@ACM@manuscripttrue\else\@ACM@manuscriptfalse\fi
\ifcase\ACM@format@nr\relax\@ACM@journaltrue\or\@ACM@journaltrue\or\@ACM@journaltrue
\or\@ACM@journaltrue\@ACM@journal@bibstrip@or@togtrue\or\@ACM@journalfalse\or\@ACM@journalfalse\or\@ACM@journalfalse
\or\@ACM@journalfalse\or\@ACM@journalfalse\or\@ACM@journalfalse\@ACM@engagetrue\or\@ACM@journaltrue\fi
\if@ACM@journal\@ACM@journal@bibstriptrue\@ACM@journal@bibstrip@or@togtrue\else\@ACM@journal@bibstripfalse\fi");
  // acmart.cls:2596-2630: an address's names outside an address, by format.
  RawTeX!(r"\newbox\@ACM@commabox
\def\@ACM@addtoaddress#1{\ifvmode\else\if@ACM@affiliation@obeypunctuation\else
  \setbox\@ACM@commabox=\hbox{, }\unskip\cleaders\copy\@ACM@commabox\hskip\wd\@ACM@commabox\fi\fi#1}
\def\lx@acm@class@streetaddress#1{\ClassWarning{acmart}{ACM no longer collects
  authors' postal addresses.  I am ignoring your street address}\unskip\ignorespaces}
\def\lx@acm@class@postcode#1{\ClassWarning{acmart}{ACM no longer collects
  authors' postal addresses.  I am ignoring your postal code}\unskip\ignorespaces}
\if@ACM@journal
  \def\lx@acm@class@position#1{\unskip\ignorespaces}
  \def\lx@acm@class@institution#1{\global\@ACM@instpresenttrue\unskip~#1\ignorespaces}
  \def\lx@acm@class@city#1{\global\@ACM@citypresenttrue\unskip\ignorespaces}
  \def\lx@acm@class@state#1{\unskip\ignorespaces}
  \newcommand\lx@acm@class@department[2][0]{\unskip\ignorespaces}
  \def\lx@acm@class@country#1{\StrDel{#1}{ }[\@tempa]%
    \ifx\@tempa\@empty\else\global\@ACM@countrypresenttrue\fi
    \if@ACM@affiliation@obeypunctuation\else, \fi#1\ignorespaces}
\else
  \def\lx@acm@class@position#1{\if@ACM@affiliation@obeypunctuation#1\else#1\par\fi}
  \def\lx@acm@class@institution#1{\global\@ACM@instpresenttrue\if@ACM@affiliation@obeypunctuation#1\else#1\par\fi}
  \newcommand\lx@acm@class@department[2][0]{\if@ACM@affiliation@obeypunctuation#2\else#2\par\fi}
  \def\lx@acm@class@city#1{\global\@ACM@citypresenttrue\@ACM@addtoaddress{#1}}
  \let\lx@acm@class@state\@ACM@addtoaddress
  \def\lx@acm@class@country#1{\global\@ACM@countrypresenttrue\@ACM@addtoaddress{#1}}
\fi");
  // acmart.cls:393-438: the words of the keywords and the acknowledgements, by format and by language (2305.15790,
  // 2309.09944). The accents are typed as control words' arguments, the class file's UTF-8 letters.
  RawTeX!(r#"\if@ACM@journal\renewcommand\keywordsname{Additional Key Words and Phrases}\else
\renewcommand\keywordsname{Keywords}\fi
\ifx\ACM@languages\@empty\else\RequirePackage[\ACM@languages]{babel}%
\addto\captionsenglish{\if@ACM@journal\renewcommand\keywordsname{Additional Key Words and Phrases}\else
 \renewcommand\keywordsname{Keywords}\fi\renewcommand\acksname{Acknowledgements}}%
\addto\captionsfrench{\if@ACM@journal\renewcommand\keywordsname{Mots Cl\'es et Phrases Suppl\'ementaires}\else
 \renewcommand\keywordsname{Mots cl\'es}\fi\renewcommand\acksname{Remerciements}}%
\addto\captionsgerman{\if@ACM@journal\renewcommand\keywordsname{Zus\"atzliche Schlagw\"orter und Phrasen}\else
 \renewcommand\keywordsname{Schlagw\"orter}\fi\renewcommand\acksname{Danksagungen}}%
\addto\captionsspanish{\if@ACM@journal\renewcommand\keywordsname{Palabras y Frases Claves Adicionales}\else
 \renewcommand\keywordsname{Palabras claves}\fi\renewcommand\acksname{Expresiones de gratitud}}\fi"#);
  // acmart.cls:952-984, after its `\RequirePackage{caption, float}` (:951): caption's settings by format, which every
  // caption type takes alike — figure, table, a float.sty or newfloat type (minted's `listing`: sigplan's "Listing
  // 1.", 1807.03757) and the class's own — over caption's AMS default ". " (caption-ams-smf.sto; acmart is amsart's,
  // caption_sty.rs `CAPTION_DEFAULT_LABELSEP`): the journal formats "Fig. 1. text", sigconf and the other conference
  // formats "Figure 1: text", sigplan "Figure 1. text". Before, every format read ". " from amsart's `\@makecaption`
  // and a float.sty type ": " (review rev78s2 finding 5). The names and separators only: the class's caption fonts —
  // the journals' small sans serif, the conferences' bold, siggraph's italic text, sigchi's small figure and table
  // captions — are set under the class caption fonts knob alone (caption_sty.rs `CLASS_CAPTION_FONTS`, off by
  // default; OXIDIZED_DESIGN_DIVERGENCES #884). Guards `perfect_kernel_batch78y::acmart_*`.
  if caption_sty::class_caption_fonts() {
    RawTeX!(r"\captionsetup[table]{position=top}
\if@ACM@journal
  \captionsetup{labelfont={sf, small},textfont={sf, small}, margin=\z@}\captionsetup[figure]{name={Fig.}}
\else
  \captionsetup{labelfont={bf},textfont={bf}, labelsep=colon, margin=\z@}
  \ifcase\ACM@format@nr\relax\or\or\or\or
  \or\captionsetup{textfont={it}}
  \or\captionsetup{labelfont={bf},textfont={normalfont}, labelsep=period, margin=\z@}
  \or\captionsetup[figure]{labelfont={bf, small},textfont={bf, small}}\captionsetup[table]{labelfont={bf, small},textfont={bf, small}}
  \or\captionsetup[figure]{labelfont={bf, small},textfont={bf, small}}\captionsetup[table]{labelfont={bf, small},textfont={bf, small}}
  \or\or
  \fi
\fi");
  } else {
    RawTeX!(r"\captionsetup[table]{position=top}
\if@ACM@journal
  \captionsetup{margin=\z@}\captionsetup[figure]{name={Fig.}}
\else
  \captionsetup{labelsep=colon, margin=\z@}
  \ifnum\ACM@format@nr=6 \captionsetup{labelsep=period}\fi
\fi");
  }
  // The class's title-block fonts by format, which papers set their own title lines in (`\@titlefont`: 12 papers that
  // ship acmart.cls, 2 on TeX Live's: 2006.07812, 2201.00614, 2201.05893; `\@authorfont`/`\@affiliationfont`:
  // 1810.00952, 2604.02778): acmart.cls:2515-2539, :2659-2687; the proof heading's font and indent (:3490-3508;
  // 2608.06906).
  RawTeX!(r"\def\@titlefont{\ifcase\ACM@format@nr\relax\LARGE\sffamily\bfseries\or\LARGE\sffamily\bfseries
\or\LARGE\sffamily\bfseries\or\Huge\sffamily\or\Huge\sffamily\bfseries\or\Huge\sffamily\bfseries\or\Huge\bfseries
\or\Huge\sffamily\bfseries\or\Huge\bfseries\or\Huge\sffamily\bfseries\or\LARGE\sffamily\bfseries\fi}
\def\@authorfont{\Large\sffamily}\def\@affiliationfont{\normalsize\normalfont}
\ifcase\ACM@format@nr\relax
\or\def\@authorfont{\large\sffamily}\def\@affiliationfont{\small\normalfont}
\or
\or\def\@authorfont{\LARGE\sffamily}\def\@affiliationfont{\large}
\or\def\@authorfont{\LARGE}\def\@affiliationfont{\large}
\or\def\@authorfont{\normalsize\normalfont}\def\@affiliationfont{\normalsize\normalfont}
\or\def\@authorfont{\Large\normalfont}\def\@affiliationfont{\normalsize\normalfont}
\or\def\@authorfont{\bfseries}\def\@affiliationfont{\mdseries}
\or\def\@authorfont{\bfseries}\def\@affiliationfont{\mdseries}
\or\def\@authorfont{\LARGE}\def\@affiliationfont{\large}
\or\def\@authorfont{\large\sffamily}\def\@affiliationfont{\small\normalfont}
\fi
\def\@proofnamefont{\scshape}\def\@proofindent{\indent}
\ifnum\ACM@format@nr=6 \def\@proofnamefont{\itshape}\def\@proofindent{\noindent}\fi");
  // The title block's registers, which papers set before their own title code (`\author@bx@sep=0.5pc`: 2606.30549,
  // 2607.17095, 2608.10413, 2608.17671, 2609.14255, …; `\num@authorgroups`: 2608.24300; `\@ACM@title@width`:
  // 2608.20335, 2609.23169): acmart.cls:1613-1614, :1767, :2225, :2758-2761. The procedures that fill them
  // (`\@mktitle`, `\@mkauthors`, `\@printendtopmatter`) are not ported: the title block is the frontmatter here.
  RawTeX!(r"\newcount\num@authorgroups\num@authorgroups=0\relax\newlength\@ACM@title@width\newbox\mktitle@bx
\newbox\author@bx\newdimen\author@bx@wd\newskip\author@bx@sep\author@bx@sep=1pc\relax");
  // The placeholder conference outside the journal formats (acmart.cls:1597-1600), without its note.
  RawTeX!(r"\if@ACM@journal\else\gdef\acmConference@shortname{Conference'17}\gdef\acmConference@name{ACM Conference}
\gdef\acmConference@date{July 2017}\gdef\acmConference@venue{Washington, DC, USA}\fi");
  AddToMacro!("\\lx@maketitle@body", "\\lx@acm@copyright");

  // What the acmart 2.x versions add (TL 2025's acmart.cls, as the newer shipped copies; older copies lack them, so a
  // paper's own definition replaces them: `DefinitionOrigin::Fallback`). Run 340: `\noindentparagraph` 15 of 120
  // sampled papers that ship acmart.cls (2601.17422, 2207.02746), `\acmArticleType` 10 (2604.20381), `\AtBeginMaketitle` 7,
  // `\acmCodeLink` 7 (2604.10117), `\anon` 6 (2305.20042, 2601.10468)
  // (~150 first errors):
  // - `\noindentparagraph` (:3323-3327), `\paragraph` without the indent;
  // - `\anon[<replacement>]{<text>}` (:2211-2216), the text, or under `anonymous` the replacement in ACM orange;
  // - `\AtBeginMaketitle{<code>}` (:2217-2220), code run as `\maketitle` begins, before the title block reads the
  //   copyright and conference setters papers put there (2203.08314, 2603.15453);
  // - `\acmArticleType`, `\acmCodeLink`/`\acmDataLink`, `\acmContributions` (:1895-1915) store what the `acmcp`
  //   format's title block prints;
  // - `\translatedtitle`/`\translatedsubtitle`/`\translatedkeywords{<language>}{<text>}` (:453-461), the title page's
  //   other-language title, subtitle and keywords, as notes; `{translatedabstract}{<language>}` (:462-469), an abstract
  //   in another language, its text where it is written (2409.04499, 2507.13923).
  {
    let _guess = OriginGuard::new(DefinitionOrigin::Fallback);
    RawTeX!(
      r"\newcommand\noindentparagraph{\paragraph}
\newcommand{\anon}[2][ANONYMIZED]{\if@ACM@anonymous{\color{ACMOrange}#1}\else#2\fi}
\let\@beginmaketitlehook\@empty\def\AtBeginMaketitle{\g@addto@macro\@beginmaketitlehook}
\def\acmArticleType#1{\gdef\@acmArticleType{#1}}
\def\@acmCodeDataLink{}\def\acmCodeLink#1{\ifx\@acmCodeDataLink\@empty\gdef\@acmCodeDataLink{\url{#1}}\else
  \g@addto@macro{\@acmCodeDataLink}{\\ \url{#1}}\fi}\let\acmDataLink\acmCodeLink
\def\acmContributions#1{\gdef\@acmContributions{#1}}
\newcommand\translatedtitle[2]{\@add@frontmatter{ltx:note}[role=translatedtitle]{#2}}
\newcommand\translatedsubtitle[2]{\@add@frontmatter{ltx:note}[role=translatedsubtitle]{#2}}
\newcommand\translatedkeywords[2]{\@add@frontmatter{ltx:note}[role=translatedkeywords]{#2}}
\newenvironment{translatedabstract}[1]{\par\noindent}{\par}"
    );
  }
  AddToMacro!("\\lx@maketitle@begin", "\\@beginmaketitlehook");
  // acmart.cls:3617-3618, :3627-3647: the commands as the class leaves them, which a document sets back
  // (`\let\baselinestretch\ACM@origbaselinestretch`, 2405.00820; `\let\@vspace\@vspace@orig`, 2609.06206).
  RawTeX!(r"\let\@vspace@orig\@vspace\let\@vspacer@orig\@vspacer\let\ACM@origbaselinestretch\baselinestretch
\let\ACM@origsection\section\let\ACM@origsubsection\subsection\let\ACM@origsubsubsection\subsubsection
\let\ACM@origparagraph\paragraph");
});

/// acmart.cls:131-138's `natbib` boolkey (`\ExecuteOptionsX{natbib=true}`), as xkeyval's `\ProcessOptionsX` sees the
/// class's options: `\opt@acmart.cls` (or `\@classoptionslist`), the last setting winning, a bare `natbib` true.
fn acmart_natbib_option() -> Result<bool> {
  let mut options = String::new();
  for list in ["\\opt@acmart.cls", "\\@classoptionslist"] {
    if let Some(defn) = lookup_definition(&T_CS!(list))?
      && let Some(ExpansionBody::Tokens(body)) = defn.get_expansion()
    {
      options = body.to_string();
      break;
    }
  }
  let mut natbib = true;
  for option in options.split(',') {
    let option: String = option.chars().filter(|c| !c.is_whitespace()).collect();
    match option.split_once('=') {
      Some(("natbib", value)) => {
        let value = value
          .strip_prefix('{')
          .and_then(|v| v.strip_suffix('}'))
          .unwrap_or(value);
        natbib = value.eq_ignore_ascii_case("true");
      },
      None if option == "natbib" => natbib = true,
      _ => {},
    }
  }
  Ok(natbib)
}

/// The mark acmart's `\maketitle` prints for its `n`-th title note: `\@fnsymbol` (acmart.cls:2237); none where a
/// document's own `\maketitle` runs instead (`class_maketitle_in_force`: its marks unknown, OD #1053).
fn acm_note_mark(n: i64) -> Result<Option<String>> {
  if !engine::latex_constructs::class_maketitle_in_force() {
    return Ok(None);
  }
  let mark = digest(TokenizeInternal!(TeXString::assembled(s!(
    "\\@fnsymbol{{{n}}}"
  ))))?
  .to_string();
  Ok(Some(mark.trim().to_string()).filter(|mark| !mark.is_empty()))
}
