//! Stub for the LIPIcs classes (Dagstuhl Leibniz International Proceedings in Informatics) and the OASIcs classes of
//! the same releases.
use latexml_core::definition::origin::{DefinitionOrigin, OriginGuard};
use latexml_engine::base_utilities::{MARK_FROM_COUNTER, written_name_count};
use latexml_package::prelude::*;

use crate::{
  and_by_meaning::and_runs,
  shipped_class::{class_code_argument, class_code_contains, shipped_copy_text, stand_in_request},
};

LoadDefinitions!({
  // The class the binding stands in for is lipics-v2019 or later, or OASIcs' class of the same release, which is
  // lipics-v2021's with the series renamed (its options list, `\opt@<class>.cls`, is defined).
  let v2019_or_later = [
    "\\opt@lipics-v2019.cls",
    "\\opt@lipics-v2021.cls",
    "\\opt@lipics-v2024.cls",
    "\\opt@oasics-v2019.cls",
    "\\opt@oasics-v2021.cls",
  ]
  .iter()
  .any(|list| has_meaning(&T_CS!(list)));
  let v2021_or_later = [
    "\\opt@lipics-v2021.cls",
    "\\opt@lipics-v2024.cls",
    "\\opt@oasics-v2021.cls",
  ]
  .iter()
  .any(|list| has_meaning(&T_CS!(list)));
  // The class the paper asks for (`lipics-v2018` comes here by its name's prefix, as `\opt@lipics.cls`) and the
  // paper's copy of it, which the version-dependent parts read.
  let class = stand_in_request()?;
  let copy = shipped_copy_text("cls")?;
  LoadClass!("OmniBus");
  // lipics-v2021.cls:514-1098 loads these packages, in this order. The binding stands in for the class, so they load
  // here or not at all: `\newcolumntype` (array, 2609.13401), `{subfigure}` (subcaption, 2609.10114), the `{CCSXML}`
  // block the class excludes (comment, :861-862, from v2019 on, below; its `_`s were math errors, 2609.13485),
  // `\multirow`, `tabularx`, `threeparttable`, `listings`, soul with the class's `\textsolittle` (:540-541)… Font, PDF
  // and page-layout packages (microtype, lmodern, fontawesome5, hyperxmp, totpages, colorprofiles) are left out, and so
  // is the class's MnSymbol block (:534-538).
  // Not xcolor at class time: the class loads `color` and takes xcolor at the document's start only when the paper
  // has not (:543-546, below), so a paper's own `\usepackage[table]{xcolor}` decides its options (colortbl's
  // `\rowcolor`, array `m{}` columns). (Perl has no lipics binding: OmniBus with `maybeRequireDependencies`,
  // Package.pm:2732, 2776-2794, which regex-scans the shipped class and so loads xcolor at class time.)
  RequirePackage!("fontenc", options => vec![s!("T1")]);
  RequirePackage!("textcomp");
  RequirePackage!("eucal", options => vec![s!("mathscr")]);
  RequirePackage!("amssymb");
  RequirePackage!("soul");
  RawTeX!(
    r"\sodef\textsolittle{}{.12em}{.5em\@plus.08em\@minus.06em}{.4em\@plus.275em\@minus.183em}"
  );
  RequirePackage!("color");
  // :542-553: at the document's start, xcolor if the paper has not loaded it (so a paper's own `[table]` stands) and the
  // class's named colours, which papers use (`lipicsYellow`, 2609.13401), and so does the class's own `\lstset` read
  // from the paper's copy (`backgroundcolor=\color{oasicsLightGray}`, oasics-v2021.cls:555-559, :595; 2107.00761):
  // OASIcs' are named for its series, beside the lipics names the binding's own code uses.
  let mut colours = String::new();
  let series: &[&str] = if class.starts_with("oasics") {
    &["lipics", "oasics"]
  } else {
    &["lipics"]
  };
  for series in series {
    colours.push_str(&format!(
      r"\definecolor[named]{{{series}Gray}}{{rgb}}{{0.31,0.31,0.33}}\definecolor[named]{{{series}BulletGray}}{{rgb}}{{0.60,0.60,0.61}}\definecolor[named]{{{series}LineGray}}{{rgb}}{{0.51,0.50,0.52}}\definecolor[named]{{{series}LightGray}}{{rgb}}{{0.85,0.85,0.86}}\definecolor[named]{{{series}Yellow}}{{rgb}}{{0.99,0.78,0.07}}"
    ));
  }
  RawTeX!(&format!(
    r"\AtBeginDocument{{\@ifpackageloaded{{xcolor}}{{}}{{\RequirePackage{{xcolor}}}}\definecolor{{darkgray}}{{rgb}}{{0.31,0.31,0.33}}{colours}}}"
  ));
  RequirePackage!("babel");
  // lipics-v2021.cls:562 (every version's, lipics.cls's too): amsmath's `fleqn` sets the displays flush left
  // (`ltx_fleqn`), as the class's `\LoadClass[…,fleqn]{article}` (:201).
  RequirePackage!("amsmath", options => vec![s!("tbtags"), s!("fleqn")]);
  RequirePackage!("enumerate");
  RequirePackage!("graphicx");
  RequirePackage!("array");
  RequirePackage!("multirow");
  RequirePackage!("tabularx");
  RequirePackage!("threeparttable", options => vec![s!("online")]);
  RequirePackage!("listings");
  RequirePackage!("lineno", options => vec![s!("left"), s!("mathlines")]);
  RequirePackage!("hyperref");
  // :707-709, the caption setup the class gives its figures: caption's binding formats the captions from them
  // ("Figure 1" and a space, the label sans-serif bold, the caption small; caption_sty.rs `caption_format_tokens`).
  RequirePackage!("caption", options => vec![
    s!("labelsep=space"),
    s!("singlelinecheck=false"),
    String::from("font={up,small}"),
    String::from("labelfont={sf,bf}"),
    s!("listof=false"),
  ]);
  // lipics-v2021.cls:1090-1100 (lipics-v2019.cls:871-879), in the class's `\AtBeginDocument`, which a stand-in's copy
  // does not register (`copy_provides_defers`): with algorithm.sty, the algorithm float takes the label format `boxed`
  // and the float style `ruled@notop`, for which caption declares no style, so the class's caption settings stand
  // (caption.sty:864 `\caption@setstyle*\float@style`; caption_sty.rs `float_style`): "■ Algorithm 1" in the class's
  // sans-serif bold, where `ruled`'s style would reset it (2008.11837). The label format only where the paper's copy
  // declares it (lipics-v2021.cls:719-722 `\DeclareCaptionLabelFormat{boxed}`, 1805.03253's copy).
  RawTeX!(
    r"\AtBeginDocument{\@ifpackageloaded{algorithm}{%
\@ifundefined{caption@labelformat@boxed}{\captionsetup[algorithm]{name=Algorithm,position=top}}%
  {\captionsetup[algorithm]{name=Algorithm,labelformat=boxed,position=top}}%
\@ifundefined{fs@ruled@notop}{\def\fs@ruled@notop{\def\@fs@cfont{\bfseries}\let\@fs@capt\floatc@ruled
  \def\@fs@pre{}\def\@fs@post{\kern2pt\hrule\relax}\def\@fs@mid{\kern2pt\hrule\kern2pt}\let\@fs@iftopcapt\iftrue}}{}%
\@ifundefined{fst@algorithm}{}{\def\fst@algorithm{\fs@ruled@notop}}}{}}"
  );
  RequirePackage!("rotating", options => vec![s!("figuresright")]);
  RequirePackage!("subcaption");
  RequirePackage!("xstring");
  // lipics-v2019.cls:756-757 (lipics-v2021.cls:861-862) and not before: lipics.cls, lipics-v2016/v2018 and lipicsmio
  // (bound here by name prefix) leave `\comment` to the paper, whose `\newcommand{\comment}[1]{}` comment.sty refused,
  // so `\comment{…}` opened comment.sty's environment and the rest of the paper was lost (1511.06260, 1705.05828,
  // 1711.02032, 1803.04513).
  if v2019_or_later {
    RequirePackage!("comment");
    RawTeX!(r"\excludecomment{CCSXML}");
  }
  RequirePackage!("amsthm");
  // :188-193: the class's options, `\DeclareOption{thm-restate}{\let\usethmrestate\relax}` and the like, read from the
  // class's own option list (`\opt@<class>.cls`, as a wrapper's `\LoadClass[thm-restate]{lipics-v2021}` passes it) or
  // the document's.
  let class_options: Vec<String> = [
    "\\opt@lipics-v2024.cls",
    "\\opt@lipics-v2021.cls",
    "\\opt@lipics-v2019.cls",
    "\\opt@oasics-v2021.cls",
    "\\opt@oasics-v2019.cls",
    "\\opt@lipics.cls",
    "\\@classoptionslist",
  ]
  .iter()
  .filter_map(|list| {
    lookup_definition(&T_CS!(list))
      .ok()
      .flatten()
      .and_then(|defn| match defn.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => Some(body.to_string()),
        _ => None,
      })
  })
  .collect();
  let class_option = |name: &str| {
    class_options
      .iter()
      .any(|options| options.split(',').any(|option| option.trim() == name))
  };
  // :1015-1016: the `thm-restate` option loads thm-restate, its `restatable` (2211.04601; then thmtools refuses keytheorems,
  // 2604.22493) — where the paper's copy declares it (lipics-v2019 from v2.2, 2007.09340; not v2.0, 1811.04136), and
  // without a copy as the document asks.
  let declares_thm_restate = match &copy {
    Some(text) => class_code_contains(text, "\\DeclareOption{thm-restate}"),
    None => true,
  };
  let thm_restate = declares_thm_restate && class_option("thm-restate");
  if thm_restate {
    RequirePackage!("thm-restate");
  }
  // lipics-v2021.cls:1113 `\RequirePackage[capitalise,noabbrev]{cleveref}` (guarded by
  // the `cleveref` class option). Without it `\cref`/`\Cref` come out Error:undefined — Perl (no lipics binding:
  // OmniBus's dependency scan of the shipped class) gets cleveref. Must load AFTER hyperref. Witness 2606.01187.
  RequirePackage!("cleveref", options => vec!["capitalise".to_string(), "noabbrev".to_string()]);

  // lipics-v2019.cls:660, lipics-v2021.cls:766-800 (and the 2018 copy, 1905.06668's: :636), the five-part author:
  // `\author{name}{affiliations}{email}{orcid}{funding}`. Its affiliations are separated by `\and` (`\def\and{\newline}`,
  // :758), the last one may be `\and \url{homepage}` (`\StrBehind{#2}{\and \url}`); the email the class links
  // (`\href{mailto:#3}`) and the ORCID (`\href{#4}{\orcidsymbol}`), both read as written (Semiverbatim: an `_` in them was
  // a math error); the funding goes to the class's Funding paragraph as "name: funding" (:798-803). Under the
  // `anonymous` option (:192) the class prints "Anonymous author" and "Anonymous affiliation" and nothing else of it.
  // The 2016 `lipics.cls` keeps LaTeX's `\author` (17 of the 92 shipped copies). Before, the name alone was the author
  // and the other four arguments were typeset in the body (2607.26691, 2603.11908, 2307.12098, 2608.03845).
  // A copy that defines the five-part `\author` has it whatever its name: lipics-v2018.cls:636 and its renamed copies
  // (lipics-v2018-adapted.cls:639, lipics_arxiv.cls:640; 1712.05513, 1803.04452, 1806.02647), whose `\author` sets the
  // funding as a footnote on the name (`#1\if!#5!\else\footnote{#5}\fi`) and has no `anonymous` option.
  let copy_author = copy
    .as_deref()
    .and_then(|text| class_code_argument(text, "\\def\\author#1#2#3#4#5"));
  let funding_footnote = copy_author.as_deref().is_some_and(|body| {
    let body: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    body.contains("\\footnote{#5}")
  });
  // :191 `\DeclareOption{anonymous}{\let\authoranonymous\relax}`, lipics-v2019's and later by name, or a renamed copy's
  // that declares it (2010.09096's no-lipics-v2019.cls); lipics-v2018 has none
  let anonymous = (v2019_or_later
    || copy
      .as_deref()
      .is_some_and(|text| class_code_contains(text, "\\DeclareOption{anonymous}")))
    && class_option("anonymous");
  if v2019_or_later || copy_author.is_some() {
    AssignValue!("lx_lipics_anonymous" => anonymous, Some(Scope::Global));
    AssignValue!("lx_lipics_funding_footnote" => funding_footnote, Some(Scope::Global));
    DefMacro!(
      "\\author{}{} Semiverbatim:typeset Semiverbatim {}",
      sub[(name, affiliations, email, orcid, funding)] {
        lipics_author(name, affiliations, email, orcid, funding)
      }
    );
    // lipics-v2018.cls:313-314: its `\maketitle` sets the authors with the footnote counter from 0 (when an `\author`
    // was given), and the body's notes go on from their last
    if funding_footnote {
      DefMacro!("\\lx@lipics@authorfootnotes", sub[()] {
        Ok(match lookup_value(AUTHOR_FOOTNOTES) {
          Some(_) => mouth::tokenize_internal(TeXString::assembled(s!(
            "\\setcounter{{footnote}}{{{}}}",
            lookup_int(AUTHOR_FOOTNOTES)
          ))),
          None => Tokens::new(Vec::new()),
        })
      });
      AddToMacro!("\\lx@maketitle@body", "\\lx@lipics@authorfootnotes");
    }
  }

  // LIPIcs frontmatter: the funding as an `ltx:note` (the copyright and event data are the copyright line's pubnote, below);
  // the related version and the supplement as the pubnotes `\lx@lipics@relatedversion`/`\lx@lipics@supplement` make
  // (below). lipics-v2021.cls L919: \newcommand{\relatedversiondetails}[3][]{...\textit{#2}:
  // \href{#3}{...}...} — a "Related Version" line (type + URL, with optional
  // linktext=/cite= keyval). Was undefined (Perl defines it). Witness 2311.17226.
  // …with its keys (`linktext=`, `cite=`, :910-911, :919-935) and its URL read as one (Semiverbatim): an `_` in it was a
  // math error (2603.11908).
  RawTeX!(
    r"\define@key{relatedversiondetails}{linktext}{\def\relatedversiondetails@linktext{#1}}
\define@key{relatedversiondetails}{cite}{\def\relatedversiondetails@cite{#1}}
\def\lx@lipics@relatedversiondetails#1#2#3{\begingroup\let\relatedversiondetails@linktext\@empty
\let\relatedversiondetails@cite\@empty\setkeys{relatedversiondetails}{#1}%
\ifx\relatedversiondetails@linktext\@empty\protected@edef\tmp{\noexpand\textit{#2}:\space{\noexpand\url{#3}}}\else
\protected@edef\tmp{\noexpand\textit{#2}:\space{\noexpand\href{#3}{\noexpand\texttt{\relatedversiondetails@linktext}}}}\fi
\ifx\relatedversiondetails@cite\@empty\else
\protected@edef\tmp{\tmp\noexpand\nobreakspace\noexpand\cite{\relatedversiondetails@cite}}\fi
\expandafter\lx@lipics@relatedversion\expandafter{\tmp}\endgroup}"
  );
  DefMacro!(
    "\\relatedversiondetails[]{} Semiverbatim",
    "\\lx@lipics@relatedversiondetails{#1}{#2}{#3}"
  );
  def_macro_noop("\\CopyrightDetails")?;
  DefMacro!(
    "\\funding{}",
    "\\@add@frontmatter{ltx:note}[role=funding]{#1}"
  );
  DefMacro!(
    "\\fundingAgency{}",
    "\\@add@frontmatter{ltx:note}[role=funding-agency]{#1}"
  );
  DefMacro!(
    "\\authorcredit{}",
    "\\@add@frontmatter{ltx:note}[role=authorcredit]{#1}"
  );
  def_macro_noop("\\nolinenumbers")?;
  DefMacro!("\\category{}", "\\lx@lipics@category{#1}");
  DefMacro!(
    "\\related{}",
    "\\@add@frontmatter{ltx:note}[role=related]{#1}"
  );
  DefMacro!("\\relatedversion{}", "\\lx@lipics@relatedversion{#1}");
  DefMacro!("\\supplement{}", "\\lx@lipics@supplement{#1}");
  // :941-985 `\supplementdetails[keys]{type}{url}`: "type (subcategory): url" (or the `linktext=` linked to it), the
  // `cite=` citation, the Software Heritage archive link (`swhid=`, `swhlinktext=` defaulting to the id before its `;`),
  // its URL read as one (Semiverbatim): typeset as text, an `_` in it was a math error (2607.26691, 2307.12098).
  RawTeX!(
    r"\define@key{supplementdetails}{linktext}{\def\supplementdetails@linktext{#1}}
\define@key{supplementdetails}{cite}{\def\supplementdetails@cite{#1}}
\define@key{supplementdetails}{subcategory}{\def\supplementdetails@subcategory{#1}}
\define@key{supplementdetails}{swhlinktext}{\def\supplementdetails@swhlinktext{#1}}
\define@key{supplementdetails}{swhid}{\def\supplementdetails@swhid{#1}}
\define@key{supplementdetails}{swhdelimiter}{\def\supplementdetails@swhdelimiter{#1}}
\def\supplementdetails@swhdelimiter{\\ \hspace*{1.2em}}\let\supplementdetails@swhlinktext\@empty
\def\lx@lipics@swhname#1;#2\@nil{#1}
\def\lx@lipics@supplementdetails#1#2#3{\begingroup\let\supplementdetails@linktext\@empty
\let\supplementdetails@cite\@empty\let\supplementdetails@subcategory\@empty\let\supplementdetails@swhid\@empty
\setkeys{supplementdetails}{#1}%
\ifx\supplementdetails@subcategory\@empty\protected@edef\tmp{\noexpand\textit{#2}}\else
\protected@edef\tmp{\noexpand\textit{#2\noexpand\,\noexpand\,(\supplementdetails@subcategory)}}\fi
\ifx\supplementdetails@linktext\@empty\protected@edef\tmp{\tmp:\space{\noexpand\url{#3}}}\else
\protected@edef\tmp{\tmp:\space{\noexpand\href{#3}{\noexpand\texttt{\supplementdetails@linktext}}}}\fi
\ifx\supplementdetails@cite\@empty\else
\protected@edef\tmp{\tmp\noexpand\nobreakspace\noexpand\cite{\supplementdetails@cite}}\fi
\ifx\supplementdetails@swhid\@empty\else\ifx\supplementdetails@swhlinktext\@empty
\edef\supplementdetails@swhlinktext{\expandafter\lx@lipics@swhname\supplementdetails@swhid;\@nil}\fi
\protected@edef\tmp{\tmp\noexpand\supplementdetails@swhdelimiter{} archived at
\noexpand\href{https://archive.softwareheritage.org/\supplementdetails@swhid}{\noexpand\nolinkurl{\supplementdetails@swhlinktext}}}\fi
\expandafter\lx@lipics@supplement\expandafter{\tmp}\endgroup}"
  );
  DefMacro!(
    "\\supplementdetails[]{} Semiverbatim",
    "\\lx@lipics@supplementdetails{#1}{#2}{#3}"
  );
  // The metadata the class prints after the abstract under the copy's headings (lipics-v2021.cls:423-462, :858-998;
  // lipics-v2018.cls:390-432, :683-710; OXIDIZED_DESIGN_DIVERGENCES #1315); 1912.06110, 1712.05513, 2107.00761.
  let ccs_entries = v2019_or_later
    || copy
      .as_deref()
      .is_some_and(|text| class_code_contains(text, "\\ccsdescEnd"));
  let old_subject = class == "lipics" || class.starts_with("lipics-v2016");
  let copy = copy.as_deref();
  let subject = copy_heading(
    copy,
    "subjclass",
    if old_subject && !ccs_entries {
      "1998 ACM Subject Classification"
    } else {
      "2012 ACM Subject Classification"
    },
  );
  let keywords = copy_heading(copy, "keywords", "Keywords and phrases");
  let category = copy_heading(copy, "category", "Category");
  let related = copy_heading(copy, "relatedversion", "Related Version");
  let supplement = copy_heading(
    copy,
    "supplement",
    if v2021_or_later {
      "Supplementary Material"
    } else {
      "Supplement Material"
    },
  );
  let placeholder = |text: &str| match copy {
    Some(code) => class_code_contains(code, text),
    None => v2021_or_later,
  };
  let mut metadata = format!(
    r"\def\lx@lipics@classification#1{{\if\relax\detokenize{{#1}}\relax\else
\lx@add@classification[scheme={{{subject}}},name={{{subject}~}}]{{#1}}\fi}}
\def\lx@lipics@keywords#1{{\if\relax\detokenize{{#1}}\relax\else\lx@add@keywords[name={{{keywords}~}}]{{#1}}\fi}}
\def\lx@lipics@pubnote#1#2#3{{\if\relax\detokenize{{#3}}\relax\else\lx@add@pubnote[role=#1,name={{#2~}}]{{#3}}\fi}}
\def\lx@lipics@category#1{{\lx@lipics@pubnote{{category}}{{{category}}}{{#1}}}}"
  );
  // the copy's test (`\ifx\authoranonymous\relax\textcolor{red}{Anonymous …}`), read up to v3.1.0's misspelling
  for (role, name, hidden, printed) in [
    (
      "relatedversion",
      &related,
      "Anonymous related version(s)",
      "{Anonymous related version",
    ),
    (
      "supplement",
      &supplement,
      "Anonymous supplementary material",
      "{Anonymous supplemen",
    ),
  ] {
    metadata.push_str(&if anonymous && placeholder(printed) {
      format!(
        r"
\def\lx@lipics@{role}#1{{\if\relax\detokenize{{#1}}\relax\else\ifx\lx@lipics@{role}@shown\@empty\else
\gdef\lx@lipics@{role}@shown{{}}\lx@lipics@pubnote{{{role}}}{{{name}}}{{{hidden}}}\fi\fi}}"
      )
    } else {
      format!(r"
\def\lx@lipics@{role}#1{{\lx@lipics@pubnote{{{role}}}{{{name}}}{{#1}}}}")
    });
  }
  // `\acknowledgements` stores its text (a later call replaces it) and the class prints it when not empty after the
  // funding, under its heading (lipics-v2021.cls:455-461, :987-992; 1904.02809, 2312.16253, 2405.01174; empty 2002.08086):
  // printed here behind the title block. A call after it, which the class never prints, keeps its words where it stands.
  let shown = if anonymous && placeholder("{Anonymous acknowledgement") {
    "Anonymous acknowledgements"
  } else {
    r"\@acknowledgements"
  };
  let heading = copy_heading(copy, "acknowledgements", "Acknowledgements");
  metadata.push_str(&format!(
    r"
\let\@acknowledgements\@empty
\long\def\acknowledgements#1{{\def\@acknowledgements{{#1}}\ifx\lx@lipics@titled\relax\lx@lipics@acknowledgements\fi}}
\def\lx@lipics@acknowledgements{{\ifx\@acknowledgements\@empty\else
\begingroup\expandafter\lx@lipics@acknowledged\expandafter{{{shown}}}{{{heading}}}\endgroup\global\let\@acknowledgements\@empty\fi}}"
  ));
  DefConstructor!(
    "\\lx@lipics@acknowledged{}{}",
    "<ltx:acknowledgements name='#2'>#1</ltx:acknowledgements>"
  );
  RawTeX!(&metadata);
  DefMacro!("\\ccsdesc[]{}", sub[(_weight, description)] {
    let levels = ccs_levels(&description);
    Ok(Tokens::new(if ccs_entries {
      invoke("\\lx@lipics@classification", levels)
    } else {
      levels
    }))
  });
  // From lipics-v2019 on `\subjclass` is the class's Error, "deprecated", which prints nothing (:893-896): its text is
  // kept as the ACM classification, with a Warning.
  DefMacro!("\\subjclass[]{}", sub[(_scheme, text)] {
    if ccs_entries {
      Warn!(
        "deprecated",
        "\\subjclass",
        "The class makes \\subjclass an Error since lipics-v2019 (\\ccsdesc replaces it); its text is kept as the ACM classification"
      );
    }
    Ok(Tokens::new(invoke("\\lx@lipics@classification", text.unlist())))
  });
  DefMacro!("\\keywords{}", "\\lx@lipics@keywords{#1}");
  DefMacro!("\\event{}", "\\@add@frontmatter{ltx:note}[role=event]{#1}");
  // The first page's footer, `\copyrightline` (lipics-v2021.cls:133-160, :727-751, :840-860), as one pubnote composed
  // as the paper's copy prints it (OXIDIZED_DESIGN_DIVERGENCES #1321; 1912.06110, ar5iv issue 75).
  let copyright_body = copy.and_then(|text| class_code_argument(text, "\\def\\@Copyright"));
  // `\Copyright[2][]` (1306.6427's and 1507.05544's lipics.cls:616-627): an optional licence, "© holder" alone without
  // it; read too with no copy, so a leading `[` is never the holder
  let optional_licence = copy.is_none_or(|text| class_code_contains(text, "\\Copyright[2][]"));
  let licence = match &copyright_body {
    Some(body) if body.contains("CC-BY 4.0") => "CC-BY 4.0",
    Some(_) => "CC-BY",
    None if v2021_or_later => "CC-BY 4.0",
    None => "CC-BY",
  };
  // v2021's `\@Copyright` prints "Anonymous author(s)" for a given holder under `anonymous` (:849)
  let holder = match &copyright_body {
    Some(body) if anonymous && body.contains("{Anonymous author(s)}") => "Anonymous author(s)",
    None if anonymous && v2021_or_later => "Anonymous author(s)",
    _ => "\\@copyrightholder",
  };
  let oasics = class.starts_with("oasics")
    || copy.is_some_and(|text| class_code_contains(text, "OpenAccess Series in Informatics"));
  let (series, series_url, prefix) = if oasics {
    ("OpenAccess Series in Informatics", "oasics", "OASIcs")
  } else {
    (
      "Leibniz International Proceedings in Informatics",
      "lipics",
      "LIPIcs",
    )
  };
  let scheme = if copy.is_some_and(|text| class_code_contains(text, "{http://www.dagstuhl.de")) {
    "http"
  } else {
    "https"
  };
  // The DOI the title block prints after the keywords (lipics-v2021.cls:437-442, `\@lipicsdoi` :751; from
  // lipics-v2016 on), the existing `doi` pubnote, where its event acronym, year and article number are all set.
  let event_doi = copy.map_or(class != "lipics", |text| {
    class_code_contains(text, "\\@EventAcronym.\\@EventYear.\\@ArticleNo")
  });
  // The lines the copy's `\copyrightline` prints, each where its body reads the line's source (1705.02257's
  // lipics-v2016-arxiv.cls:151-161 the holder's alone; lipics.cls:123-147 no article number), none where the copy never
  // sets it as the foot (1908.06777's lipics_md.cls); with no copy, the version's.
  let footer = copy.map(|text| {
    class_code_contains(text, "\\let\\@oddfoot\\copyrightline")
      .then(|| class_code_argument(text, "\\def\\copyrightline"))
      .flatten()
      .unwrap_or_default()
  });
  let prints = |sources: &[&str]| {
    footer.as_deref().is_none_or(|body| {
      sources
        .iter()
        .any(|source| match source.strip_prefix('\\') {
          // a control sequence, not the start of a longer one (`\@Event` is not `\@EventLogo`)
          Some(name) => body.match_indices(source).any(|(at, _)| {
            !body[at + 1 + name.len()..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '@')
          }),
          None => body.contains(source),
        })
    })
  };
  let when = |sources: &[&str], line: String| if prints(sources) { line } else { String::new() };
  let event_line = when(
    &["\\@EventLongTitle", "\\@Event"],
    r"\lx@lipics@ifset{\@EventLongTitle}{\let\lx@lipics@given\relax\lx@lipics@line{\@EventLongTitle.}}{}".into(),
  );
  let article = when(&["\\@ArticleNo"], r"; Article~No.\,\@ArticleNo".into());
  let editors_line = when(
    &["\\@EventEditors", "\\@Editors"],
    format!(
      r"\lx@lipics@ifset{{\@EventEditors}}{{\let\lx@lipics@given\relax\lx@lipics@ifset{{\@ArticleNo}}{{\lx@lipics@line{{\@Eds: \@EventEditors{article}}}}}{{\lx@lipics@line{{\@Eds: \@EventEditors}}}}}}{{}}"
    ),
  );
  let series_line = when(
    &["Proceedings in Informatics", "OpenAccess Series"],
    format!(r"\lx@lipics@line{{\href{{{scheme}://www.dagstuhl.de/{series_url}/}}{{{series}}}}}"),
  );
  let publisher_line = when(
    &["Schloss Dagstuhl"],
    format!(
      r"\lx@lipics@line{{\href{{{scheme}://www.dagstuhl.de}}{{Schloss Dagstuhl -- Leibniz-Zentrum für Informatik, Dagstuhl Publishing, Germany}}}}"
    ),
  );
  // `\hideLIPIcs` (`\hideOASIcs`) where the copy defines it: lipics.cls and lipics-v2016.cls define none, and pdflatex
  // errs and prints the footer (1610.00361's copy); lipics-v2018.cls:682, oasics-v2019.cls:677
  let hide = if copy.is_none_or(|text| class_code_contains(text, &format!("\\def\\hide{prefix}"))) {
    format!(r"\def\hide{prefix}{{\let\@hide{prefix}\relax}}")
  } else {
    String::new()
  };
  let copyright_setter = if optional_licence {
    r"\def\Copyright{\@ifnextchar[\lx@lipics@Copyright{\lx@lipics@Copyright[]}}\def\lx@lipics@Copyright[#1]#2{\gdef\@copyrightlicence{#1}\gdef\@copyrightholder{#2}}"
  } else {
    r"\def\Copyright#1{\gdef\@copyrightholder{#1}}"
  };
  // "© holder;" and the licence line (lipics-v2021.cls:850-857; 1209.2229's lipics.cls:616-624); `[2][]`'s with a
  // licence, "© holder;" and "\MakeUppercase{licence}" (:621-626), without one "© holder" alone (:619)
  let fixed = format!(
    r"\lx@lipics@ifset{{\@copyrightholder}}{{\let\lx@lipics@given\relax\lx@lipics@line{{\textcopyright\ {holder};}}}}{{}}\lx@lipics@line{{licensed under Creative Commons License {licence}}}"
  );
  let holder_licence = if optional_licence {
    let given = format!(
      r"\let\lx@lipics@given\relax\lx@lipics@ifset{{\@copyrightholder}}{{\lx@lipics@line{{\textcopyright\ {holder};}}}}{{}}\lx@lipics@line{{licensed under Creative Commons License \MakeUppercase{{\@copyrightlicence}}}}"
    );
    let alone = format!(
      r"\lx@lipics@ifset{{\@copyrightholder}}{{\let\lx@lipics@given\relax\lx@lipics@line{{\textcopyright\ {holder}}}}}{{}}"
    );
    format!(
      r"\lx@lipics@ifset{{\@copyrightlicence}}{{{given}}}{{{}}}",
      if copy.is_some() { alone } else { fixed }
    )
  } else {
    fixed
  };
  let holder_licence = when(&["\\@Copyright"], holder_licence);
  RawTeX!(&format!(
    r"\def\EventLongTitle#1{{\gdef\@EventLongTitle{{#1}}}}\EventLongTitle{{}}
\def\EventShortTitle#1{{\gdef\@EventShortTitle{{#1}}}}\EventShortTitle{{}}
\def\EventEditors#1{{\gdef\@EventEditors{{#1}}}}\EventEditors{{}}
\def\EventNoEds#1{{\gdef\@EventNoEds{{#1}}\xdef\@Eds{{Editor\ifnum#1>1s\fi}}}}\EventNoEds{{1}}
\def\EventAcronym#1{{\gdef\@EventAcronym{{#1}}}}\EventAcronym{{}}
\def\EventYear#1{{\gdef\@EventYear{{#1}}}}\EventYear{{}}
\def\EventDate#1{{\gdef\@EventDate{{#1}}}}\EventDate{{}}
\def\EventLocation#1{{\gdef\@EventLocation{{#1}}}}\EventLocation{{}}
\def\SeriesVolume#1{{\gdef\@SeriesVolume{{#1}}}}\SeriesVolume{{}}
\def\ArticleNo#1{{\gdef\@ArticleNo{{#1}}}}\ArticleNo{{}}
\def\EventLogo#1{{\gdef\@EventLogo{{#1}}}}\EventLogo{{}}
{hide}\def\titlerunning#1{{}}\def\authorrunning#1{{}}
{copyright_setter}\let\@copyrightholder\@empty\let\@copyrightlicence\@empty
\def\lx@lipics@ifset#1{{\protected@edef\lx@lipics@tmp{{#1}}\ifx\lx@lipics@tmp\@empty
  \expandafter\@secondoftwo\else\expandafter\@firstoftwo\fi}}
\def\lx@lipics@line#1{{\edef\lx@lipics@lines{{\unexpanded\expandafter{{\lx@lipics@lines}}%
  \unexpanded\expandafter{{\lx@lipics@sep}}\unexpanded{{#1}}}}\def\lx@lipics@sep{{\\}}}}
\def\lx@lipics@copyrightline{{\ifx\@hide{prefix}\@undefined\begingroup
\let\lx@lipics@lines\@empty\let\lx@lipics@sep\@empty\let\lx@lipics@given\@empty
{holder_licence}{event_line}{editors_line}{series_line}{publisher_line}%
\ifx\lx@lipics@given\relax
  \edef\lx@lipics@tmp{{\noexpand\lx@add@pubnote[role=copyright]{{\unexpanded\expandafter{{\lx@lipics@lines}}}}}}%
\else\let\lx@lipics@tmp\@empty\fi
\expandafter\endgroup\lx@lipics@tmp\fi}}"
  ));
  if event_doi {
    RawTeX!(&format!(
      r"\gdef\@DOIPrefix{{10.4230/{prefix}}}
\def\lx@lipics@eventdoi{{\ifx\@hide{prefix}\@undefined
\lx@lipics@ifset{{\@DOIPrefix}}{{\lx@lipics@ifset{{\@EventAcronym}}{{\lx@lipics@ifset{{\@EventYear}}{{\lx@lipics@ifset{{\@ArticleNo}}{{%
\lx@add@pubnote[role=doi,name={{Digital Object Identifier~}}]{{\@DOIPrefix.\@EventAcronym.\@EventYear.\@ArticleNo}}}}{{}}}}{{}}}}{{}}}}{{}}\fi}}"
    ));
  } else {
    RawTeX!(r"\let\lx@lipics@eventdoi\relax");
  }
  // \headers{left}{right} — LIPIcs running-header alias used by
  // some templates. Round-34 surpass-Perl: preserve as ltx:note so
  // the author-typed text isn't dropped.
  DefMacro!(
    "\\headers{}{}",
    "\\@add@frontmatter{ltx:note}[role=runningheads]{#1 / #2}"
  );

  // lipics-v2021.cls:1119-1256: theorem-like environments (2609.11285's copy; the 2019+ versions add `{exercise}`,
  // `{note}` and the starred `{note*}`, `{remark*}`, `{claim*}`; run 340: `{remark*}` 38 first errors, 2508.09892).
  // `{theorem}` is numbered within sections under the `numberwithinsect` option (:1126-1128). Its siblings share its
  // counter (`[theorem]`), except under `autoref` (which loads aliascnt, :1119-1121) without `thm-restate`
  // (:1172-1236): there each sibling's counter is an aliascnt alias of `theorem`, with its `\<name>autorefname`, numbered
  // within sections under `numberwithinsect`, so a document can number by it (keytheorems' `sibling=corollary`,
  // 2604.22493: `No counter 'corollary'` six times).
  let autoref = class_option("autoref");
  let numberwithinsect = class_option("numberwithinsect");
  let alias_counters = autoref && !thm_restate;
  if autoref {
    RequirePackage!("aliascnt");
  }
  // lipics-v2021.cls v3.1.3:1129-1152 (from lipics-v2019 v2.2): the sectioning levels' English autoref names
  // capitalised ("Section 1", hyperref's "section 1"); :1107-1108 `\algorithmautorefname` (2102.12842, 2604.23171,
  // 2606.28066).
  let declares = |code: &str| copy.map_or(v2021_or_later, |text| class_code_contains(text, code));
  if autoref && declares("\\def\\sectionautorefname{Section}") {
    let names = "{\\def\\chapterautorefname{Chapter}\\def\\sectionautorefname{Section}\
                 \\def\\subsectionautorefname{Subsection}\\def\\subsubsectionautorefname{Subsubsection}\
                 \\def\\paragraphautorefname{Paragraph}\\def\\subparagraphautorefname{Subparagraph}}";
    RawTeX!(&format!(
      "\\addto\\extrasenglish{names}\\addto\\extrasUKenglish{names}\\addto\\extrasUSenglish{names}"
    ));
  }
  if autoref && declares("{\\algorithmautorefname}{Algorithm}") {
    RawTeX!(r"\AtBeginDocument{\def\algorithmautorefname{Algorithm}}");
  }
  let mut theorems = String::from("\\newtheorem{theorem}{Theorem}");
  if numberwithinsect {
    theorems.push_str("\\numberwithin{theorem}{section}");
  }
  for (name, title) in [
    ("lemma", "Lemma"),
    ("corollary", "Corollary"),
    ("proposition", "Proposition"),
    ("definition", "Definition"),
    ("observation", "Observation"),
    ("remark", "Remark"),
    ("example", "Example"),
    ("claim", "Claim"),
    ("conjecture", "Conjecture"),
    ("exercise", "Exercise"),
    ("note", "Note"),
  ] {
    if name == "note" {
      theorems.push_str("\\theoremstyle{remark}");
    }
    if alias_counters {
      theorems.push_str(&format!(
        "\\newaliascnt{{{name}}}{{theorem}}\\newtheorem{{{name}}}[{name}]{{{title}}}\\aliascntresetthe{{{name}}}\
         \\newcommand{{\\{name}autorefname}}{{{title}}}"
      ));
      if numberwithinsect {
        theorems.push_str(&format!("\\numberwithin{{{name}}}{{section}}"));
      }
    } else {
      theorems.push_str(&format!("\\newtheorem{{{name}}}[theorem]{{{title}}}"));
    }
  }
  theorems.push_str(
    r"\newtheorem*{note*}{Note}\newtheorem*{remark*}{Remark}\newtheorem*{claim*}{Claim}\theoremstyle{plain}",
  );
  RawTeX!(&theorems);
  // :1041-1056 `{claimproof}`, a proof of a claim, and `\claimqedhere`: the class renews `\qedsymbol` to a grey ◁
  // for its own `\popQED` only; our `\qed`, as Perl's, prints ∎ whatever `\qedsymbol` is, so the claim's end (and
  // `\claimqedhere`) set `\qed` to the ◁ just there, a proof nested inside keeping ∎. :1057-1060 `\lipicsEnd` (the ⌟
  // ending an example or remark); :380-383 `\proofsubparagraph` (a run-in subparagraph heading in proofs); :572-577 the
  // `(i)`/`(a)`/`(1)` enumerates. Run 340 first errors: `{claimproof}` 348, `\lipicsEnd` 51, `\proofsubparagraph` 60,
  // `{romanenumerate}` 34, `{alphaenumerate}` 32 (witnesses 2508.16319, 2008.01422, 2103.15659, 1904.11668,
  // 2103.14599).
  RawTeX!(
    r"\def\lx@lipics@claimqed{\def\qed{\textcolor{lipicsGray}{\ensuremath{\vartriangleleft}}}}
\newenvironment{claimproof}[1][\proofname]{\begin{proof}[#1]}{\lx@lipics@claimqed\end{proof}}
\newcommand{\claimqedhere}{\begingroup\lx@lipics@claimqed\qedhere\endgroup}
\DeclareRobustCommand{\lipicsEnd}{\leavevmode\unskip\penalty9999 \hbox{}\nobreak\hfill\quad\hbox{$\lrcorner$}}
\newcommand{\proofsubparagraph}{\@startsection{subparagraph}{5}{\z@}%
  {3.25ex \@plus1ex \@minus .2ex}{-1em}{\sffamily\normalsize\bfseries}}
\def\romanenumerate{\enumerate[(i)]}\let\endromanenumerate\endenumerate
\def\alphaenumerate{\enumerate[(a)]}\let\endalphaenumerate\endenumerate
\def\bracketenumerate{\enumerate[(1)]}\let\endbracketenumerate\endenumerate"
  );
  // :1001-1005 `\flag[width]{image}`, an icon (an artifact badge) set in the margin: the image, inline.
  RawTeX!(r"\newcommand\flag[2][0.9cm]{\includegraphics[width=#1]{#2}}");
  // The front-matter setters of the 2016-2019 versions only (lipics.cls, lipics-v2019.cls; 17-19 of 92 sampled
  // copies), guesses a paper's own definition replaces: `\EventShortName`, `\serieslogo`, `\DOIPrefix` store what the
  // page furniture prints (run 340: `\serieslogo` 123, 2103.15651); `\DOI` the DOI the title block prints after the
  // abstract when set (1507.03682's copy :391-393, `\doiHeading\doi{\@DOI}`; the class itself sets it empty, :643),
  // once, as a pubnote at `\maketitle` labelled as the class prints it, `\doiHeading` "Digital Object Identifier" (:637;
  // FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #915); `\volumeinfo{editors}{n}{event}
  // {volume}{issue}{first page}` (1209.2229's lipics.cls:529-533) the editors, their count and the event the first
  // page's copyright line prints (1507.03682's copy :123-140, `\copyrightline`, the block above); the volume and issue
  // it stores nowhere and the first page are the binding's declared drop (OXIDIZED_DESIGN_DIVERGENCES #953 "106t").
  {
    let _guess = OriginGuard::new(DefinitionOrigin::Fallback);
    RawTeX!(
      r"\def\EventShortName#1{\gdef\@EventShortName{#1}}
\def\serieslogo#1{\gdef\@serieslogo{#1}}
\def\DOI#1{\gdef\@DOI{#1}}
\def\DOIPrefix#1{\gdef\@DOIPrefix{#1}}"
    );
    DefMacro!(
      "\\volumeinfo{}{}{}{}{}{}",
      "\\EventEditors{#1}\\EventNoEds{#2}\\EventLongTitle{#3}",
      drops => [4, 5, 6]
    );
  }
  RawTeX!(
    r"\def\lx@lipics@doi{\@ifundefined{@DOI}{\lx@lipics@eventdoi}{\ifx\@DOI\@empty\lx@lipics@eventdoi\else
\lx@add@pubnote[role=doi,name={Digital Object Identifier~}]{\@DOI}\fi}}"
  );
  // composed when the document ends, as the class's footer and the abstract's DOI read the fields and `\hideLIPIcs`
  // when page 1 ships (a `\hideLIPIcs` after `\maketitle` hides them), where a `\maketitle` gave the page its footer
  AddToMacro!(
    "\\lx@maketitle@body",
    "\\global\\let\\lx@lipics@titled\\relax\\lx@lipics@acknowledgements"
  );
  // (without a `\maketitle`, where the class prints them: lipics-v2021.cls:455-461)
  AddToMacro!("\\end{abstract}", "\\lx@lipics@acknowledgements");
  RawTeX!(
    r"\AtEndDocument{\lx@lipics@acknowledgements\ifx\lx@lipics@titled\relax\lx@lipics@doi\lx@lipics@copyrightline\fi}"
  );
});

/// The heading the paper's copy of the class prints as `\<name>Heading` (`\def\supplementHeading{…\bfseries Supplement
/// Material\enskip}}`, lipics-v2018.cls:708-710; "Supplementary Material" from some lipics-v2019 copies on), or `default`
/// where the source has no copy or the copy another form.
fn copy_heading(copy: Option<&str>, name: &str, default: &str) -> String {
  copy
    .and_then(|text| class_code_argument(text, &format!("\\def\\{name}Heading")))
    .and_then(|body| {
      let text = body.rsplit("\\bfseries").next()?.split("\\enskip").next()?;
      let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
      (!text.is_empty()
        && text
          .chars()
          .all(|c| c.is_alphanumeric() || " .,:;()'-".contains(c)))
      .then_some(text)
    })
    .unwrap_or_else(|| default.to_string())
}

/// An ACM CCS description's levels, `A~B~C`, split at its top-level ties and joined as the class prints them,
/// `{A} \textrightarrow {B}` (lipics-v2021.cls:864-885 `{#2} $\rightarrow$ {#3}`, lipics-v2018.cls:602
/// `\StrSubstitute{#2}{~}{ $\rightarrow$ }`), each level without its outer spaces and an empty one left out. Every level
/// is kept: lipics-v2019 on prints two (OXIDIZED_DESIGN_DIVERGENCES #1315; 2302.06420).
fn ccs_levels(description: &Tokens) -> Vec<Token> {
  let tie = T_ACTIVE!('~');
  let mut levels: Vec<Vec<Token>> = vec![Vec::new()];
  let mut depth = 0usize;
  for &token in description.unlist_ref() {
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ if depth == 0 && token == tie => {
        levels.push(Vec::new());
        continue;
      },
      _ => {},
    }
    if let Some(level) = levels.last_mut() {
      level.push(token);
    }
  }
  let mut out = Vec::new();
  for level in levels
    .iter()
    .map(|level| trimmed(level))
    .filter(|level| !level.is_empty())
  {
    if !out.is_empty() {
      out.extend([T_SPACE!(), T_CS!("\\textrightarrow"), T_SPACE!()]);
    }
    out.extend(invoke_group(level));
  }
  out
}

/// Whether `tokens` holds nothing but spaces (the class's `\if!#n!` test).
fn is_blank(tokens: &Tokens) -> bool {
  tokens
    .unlist_ref()
    .iter()
    .all(|t| t.get_catcode() == Catcode::SPACE)
}

/// `tokens` without its leading and trailing spaces.
fn trimmed(tokens: &[Token]) -> Vec<Token> {
  let start = tokens
    .iter()
    .position(|t| t.get_catcode() != Catcode::SPACE)
    .unwrap_or(tokens.len());
  let end = tokens
    .iter()
    .rposition(|t| t.get_catcode() != Catcode::SPACE)
    .map_or(start, |i| i + 1);
  tokens[start..end].to_vec()
}

/// The parts of `tokens` between its top-level `\and`s: each written, as before, and each held in a macro of the
/// document's, which the separator query reads as the kernel's (`and_by_meaning`, Option C P2-5).
fn split_on_and(tokens: &Tokens) -> Result<Vec<Vec<Token>>> {
  let tokens = tokens.unlist_ref();
  let cuts = and_runs(tokens, &[T_CS!("\\and")])?.top_level(tokens);
  let mut parts = Vec::new();
  let mut from = 0;
  for (start, end) in cuts {
    if start < from {
      continue;
    }
    parts.push(tokens[from..start].to_vec());
    from = end;
  }
  parts.push(tokens[from..].to_vec());
  Ok(parts)
}

/// An ORCID iD (`0000-0002-1825-0097`, the last character a digit or `X`) or its orcid.org address, with or without
/// the scheme or `www.`; an argument holding a macro is taken as one (`\lx@add@orcid` keeps it as written).
fn is_orcid(tokens: &[Token]) -> bool {
  if tokens.iter().any(|t| t.get_catcode() == Catcode::CS) {
    return true;
  }
  let text = Tokens::new(tokens.to_vec())
    .to_string()
    .trim()
    .to_ascii_lowercase();
  let mut rest = text.as_str();
  for scheme in ["https://", "http://"] {
    if let Some(r) = rest.strip_prefix(scheme) {
      rest = r;
      break;
    }
  }
  rest = rest.strip_prefix("www.").unwrap_or(rest);
  if rest.starts_with("orcid.org/") {
    return true;
  }
  let groups: Vec<&str> = rest.split('-').collect();
  groups.len() == 4
    && groups.iter().enumerate().all(|(i, group)| {
      group.len() == 4
        && group
          .chars()
          .enumerate()
          .all(|(j, c)| c.is_ascii_digit() || (i == 3 && j == 3 && c == 'x'))
    })
}

/// The address an ORCID slot holds when it is an email address (`name@host`, or a `mailto:` link to one): one `@`
/// with text before it, a dotted host after it, no white space and no URL scheme.
fn email_address(tokens: &[Token]) -> Option<String> {
  if tokens.iter().any(|t| t.get_catcode() == Catcode::CS) {
    return None;
  }
  let text = Tokens::new(tokens.to_vec()).to_string();
  let text = text.trim();
  let address = text.strip_prefix("mailto:").unwrap_or(text);
  let (local, host) = address.split_once('@')?;
  (!local.is_empty()
    && host.contains('.')
    && !host.contains('@')
    && !address.contains(char::is_whitespace)
    && !local.contains("://"))
  .then(|| address.to_string())
}

/// `\cs{content}` as tokens.
fn invoke(cs: &str, content: Vec<Token>) -> Vec<Token> {
  let mut tokens = vec![T_CS!(cs), T_BEGIN!()];
  tokens.extend(content);
  tokens.push(T_END!());
  tokens
}

/// The authors' footnotes lipics-v2018's `\author` has made so far (its funding notes), which its `\maketitle` leaves
/// the footnote counter at; unset before the first `\author`.
const AUTHOR_FOOTNOTES: &str = "lx_lipics_author_footnotes";

/// The five-part `\author` of lipics-v2018 to v2024 (`\author` in `load_definitions`): the creator, its affiliations and
/// homepage, email, ORCID and funding note, through the frontmatter API.
fn lipics_author(
  name: Tokens,
  affiliations: Tokens,
  email: Tokens,
  orcid: Tokens,
  funding: Tokens,
) -> Result<Tokens> {
  let anonymous = lookup_bool("lx_lipics_anonymous");
  let mut out = Vec::new();
  if anonymous {
    out.extend(invoke("\\lx@add@creator", Explode!("Anonymous author")));
    if !is_blank(&affiliations) {
      out.extend(invoke(
        "\\lx@add@affiliation",
        Explode!("Anonymous affiliation"),
      ));
    }
    return Ok(Tokens::new(out));
  }
  // one person per `\author` (the class's sample article: "only 1 author per \author macro"); a comma list of names
  // there is several, each given the affiliations the class prints under the whole list (1912.06300)
  let names = name_list(name.unlist_ref()).unwrap_or_else(|| vec![name.unlist_ref().to_vec()]);
  // lipics-v2018's funding is the name's footnote (lipics-v2018.cls:645 `#1\if!#5!\else\footnote{#5}\fi`), numbered
  // from 1 among the authors' (:313-314 `\def\thefootnote{\@arabic\c@footnote}\setcounter{footnote}{0}`): the author's
  // note so marked, the last name's in a list (its mark printed after the list)
  let funding_footnote = lookup_bool("lx_lipics_funding_footnote");
  let footnoted = funding_footnote && !is_blank(&funding);
  if funding_footnote && lookup_value(AUTHOR_FOOTNOTES).is_none() {
    assign_value(AUTHOR_FOOTNOTES, Stored::Int(0), Some(Scope::Global));
  }
  let last = names.len() - 1;
  for (at, person) in names.into_iter().enumerate() {
    out.extend(invoke("\\lx@add@creator", person));
    if footnoted && at == last {
      let number = lookup_int(AUTHOR_FOOTNOTES) + 1;
      assign_value(AUTHOR_FOOTNOTES, Stored::Int(number), Some(Scope::Global));
      out.extend(
        mouth::tokenize_internal(TeXString::assembled(s!(
          "\\lx@add@thanks[mark={{{number}}},{MARK_FROM_COUNTER}=true]"
        )))
        .unlist(),
      );
      out.extend(invoke_group(funding.unlist_ref().to_vec()));
    }
    author_contacts(&mut out, &affiliations, &email, &orcid, at == 0)?;
  }
  if !footnoted && !is_blank(&funding) {
    let mut note = vec![
      T_CS!("\\textit"),
      T_BEGIN!(),
      T_BEGIN!(),
      T_CS!("\\let"),
      T_CS!("\\footnote"),
      T_CS!("\\@gobble"),
    ];
    note.extend(name.unlist_ref().iter().copied());
    note.extend([T_END!(), T_END!(), T_OTHER!(":"), T_CS!("\\space")]);
    note.extend(funding.unlist_ref().iter().copied());
    let mut tokens = vec![T_CS!("\\lx@add@frontmatter"), T_BEGIN!()];
    tokens.extend(Explode!("ltx:note"));
    tokens.push(T_END!());
    tokens.push(T_OTHER!("["));
    tokens.extend(Explode!("role=funding"));
    tokens.push(T_OTHER!("]"));
    tokens.extend(invoke_group(note));
    out.extend(tokens);
  }
  Ok(Tokens::new(out))
}

/// An author's contacts, the arguments after the name (`lipics_author`): its affiliations, and with `personal` its
/// homepage, email and ORCID — one person's each, which a list of names gives its first name only (an email copied to
/// every name would print more often than the class does).
fn author_contacts(
  out: &mut Vec<Token>,
  affiliations: &Tokens,
  email: &Tokens,
  orcid: &Tokens,
  personal: bool,
) -> Result<()> {
  for part in split_on_and(affiliations)? {
    let part = trimmed(&part);
    if part.is_empty() {
      continue;
    }
    // `\and \url{homepage}`: the class's homepage, linked from the author's name (:796), one person's
    if part[0] == T_CS!("\\url") {
      if !personal {
        continue;
      }
      let rest = trimmed(&part[1..]);
      let url = match (rest.first(), rest.last()) {
        (Some(first), Some(last))
          if first.get_catcode() == Catcode::BEGIN
            && last.get_catcode() == Catcode::END
            && rest.len() >= 2 =>
        {
          rest[1..rest.len() - 1].to_vec()
        },
        _ => rest,
      };
      out.extend(invoke("\\lx@add@url", url));
    } else {
      out.extend(invoke("\\lx@add@affiliation", part));
    }
  }
  if !personal {
    return Ok(());
  }
  let email = (!is_blank(email)).then(|| trimmed(email.unlist_ref()));
  if let Some(email) = &email {
    out.extend(invoke("\\lx@add@email", email.clone()));
  }
  // the class links the slot as written (lipics-v2021.cls:797 `\if!#4!\else{\,\href{#4}{\orcidsymbol}}\fi`); what the
  // author put there is read by its type: an ORCID iD, bare or its orcid.org address, is the author's ORCID
  // (`\lx@add@orcid`); an email address (all five authors of 2607.06446, `{}{gerhard@uni-bremen.de}`) is the author's
  // email (`\lx@add@email`, once when the email slot holds it too), which as a link would be a relative one to nowhere;
  // any other address is the class's link to it
  if !is_blank(orcid) {
    let orcid = trimmed(orcid.unlist_ref());
    if is_orcid(&orcid) {
      out.extend(invoke("\\lx@add@orcid", orcid));
    } else if let Some(address) = email_address(&orcid) {
      let same = email
        .as_ref()
        .is_some_and(|email| Tokens::new(email.clone()).to_string().trim() == address);
      if !same {
        // as written, or the address a `mailto:` link names
        let written = Tokens::new(orcid.clone()).to_string().trim() == address;
        let address = if written {
          orcid
        } else {
          mouth::tokenize_internal(TeXString::assembled(address)).unlist()
        };
        out.extend(invoke("\\lx@add@email", address));
      }
    } else {
      let mut link = vec![T_CS!("\\href"), T_BEGIN!()];
      link.extend(orcid);
      link.extend([T_END!(), T_BEGIN!(), T_CS!("\\lx@orcidlogo"), T_END!()]);
      out.extend(
        mouth::tokenize_internal(TeXString::assembled(
          r"\lx@annotate@frontmatter{ltx:creator}{ltx:contact}[role=orcid]".to_string(),
        ))
        .unlist(),
      );
      out.extend(invoke_group(link));
    }
  }
  Ok(())
}

/// The names of an `\author` name argument written as a comma list of people (`Ann Able, Bob Baker, and Cy Cole`): its
/// pieces between top-level commas and " and "s, when it has a comma and each of two or more pieces reads as one person
/// (`written_name_count`). `None` for one name, `Ann Able, Jr.`, a team or a brace-grouped `{Able, Ann}`.
fn name_list(name: &[Token]) -> Option<Vec<Vec<Token>>> {
  let and = [T_LETTER!("a"), T_LETTER!("n"), T_LETTER!("d")];
  let mut pieces: Vec<Vec<Token>> = vec![Vec::new()];
  let mut depth = 0usize;
  let mut commas = 0;
  for (at, token) in name.iter().enumerate() {
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ => {},
    }
    if depth == 0 && *token == T_OTHER!(",") {
      commas += 1;
      pieces.push(Vec::new());
      continue;
    }
    // " and " between two names, its letters standing alone at the top level
    let word_and = depth == 0
      && name[at..].starts_with(&and)
      && name
        .get(at + 3)
        .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
      && (at == 0 || name[at - 1].get_catcode() == Catcode::SPACE || name[at - 1] == T_OTHER!(","));
    if word_and
      && pieces
        .last()
        .is_some_and(|piece| piece.iter().any(|t| t.get_catcode() != Catcode::SPACE))
    {
      pieces.push(Vec::new());
    }
    if let Some(piece) = pieces.last_mut() {
      piece.push(*token);
    }
  }
  if commas == 0 {
    return None;
  }
  // (a trailing comma's empty piece is none)
  if pieces.last().is_some_and(|piece| trimmed(piece).is_empty()) {
    pieces.pop();
  }
  let names: Vec<Vec<Token>> = pieces
    .iter()
    .map(|piece| {
      let piece = trimmed(piece);
      // the separator's own letters
      match piece.strip_prefix(&and[..]) {
        Some(rest)
          if rest
            .first()
            .is_some_and(|t| t.get_catcode() == Catcode::SPACE) =>
        {
          trimmed(rest)
        },
        _ => piece,
      }
    })
    .collect();
  (names.len() >= 2 && names.iter().all(|piece| written_name_count(piece) == 1)).then_some(names)
}

/// `{content}` as tokens.
fn invoke_group(content: Vec<Token>) -> Vec<Token> {
  let mut tokens = vec![T_BEGIN!()];
  tokens.extend(content);
  tokens.push(T_END!());
  tokens
}
