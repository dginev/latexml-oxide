/// Perl: icml_support.sty.ltxml — Support for ICML conference styles
use crate::{
  prelude::*,
  shipped_class::{
    class_code_argument, class_code_contains, class_text_loads, raw_tex_quoting_file,
    require_shipped_algorithm_packages, require_shipped_packages, shipped_copy_text,
    stand_in_request,
  },
};

LoadDefinitions!({
  // Perl icml_support.sty.ltxml:9-10, reached by name (icml.sty.ltxml): `algorithm` and `algorithmic`.
  icml_support(false)?;
});

/// icml2016.sty … icml2025.sty, which this binding stands in for (Perl has no binding for them; its versioned-name
/// fallback answers them with icml.sty.ltxml, so the distributed pair loads whatever the copy says, KNOWN_PERL_ERRORS
/// #684): every copy as ICML distributes it loads `algorithm` and `algorithmic` (icml2016.sty:70-71, icml2017.sty:72-73,
/// icml2025.sty:95-96), but a paper using `algpseudocode` edits `algorithmic` out of its copy (icml2024.sty:94
/// "removed due to conflict with algpseudocode", 2402.05403) — loaded, it bails algorithmicx (algorithmicx.sty.ltxml:9-12)
/// and leaves `\State`/`\For` undefined (1706.03643, 1706.04918, 1706.04933, 1706.04964, 2002.06473, 2106.05074). The
/// paper's copy decides the algorithm packages; the distributed pair without one.
pub fn load_icml_style() -> Result<()> { icml_support(true) }

#[rustfmt::skip]
fn icml_support(follow_paper_copy: bool) -> Result<()> {
  // The style as requested (`icml2026`, also through the versioned fallback: `fallback_request`), whose year decides
  // what differs between versions.
  let fallback_request = lookup_string("fallback_request");
  let request = match fallback_request.rsplit('/').next() {
    Some(name) if name.starts_with("icml") => fallback_request.clone(),
    _ => do_expand(T_CS!("\\@currname"))?.to_string(),
  };
  let version = request.rsplit('/').next().unwrap_or_default().to_string();
  let year = version.strip_prefix("icml").and_then(|year| year.parse::<u32>().ok());
  // The paper's copy of the style (`None` without one, and for icml.sty's own pair), whose edits of the notice
  // strings and the packages it loads are the paper's.
  let copy = if follow_paper_copy { shipped_copy_text("sty")? } else { None };
  RequirePackage!("times");
  RequirePackage!("fancyhdr");
  RequirePackage!("color");
  // ICML 2024/2025 templates use xcolor's \colorlet for callout colors; icml2022-2026.sty load xcolor eagerly, without
  // `table`. A paper's later `[dvipsnames, table]` still loads colortbl (`\lx@repeat@xcolor@table`). Witness 2405.18180
  // (icml2025).
  RequirePackage!("xcolor", options => vec!["dvipsnames".to_string()]);
  if !(follow_paper_copy && require_shipped_algorithm_packages("sty")?) {
    RequirePackage!("algorithm");
    RequirePackage!("algorithmic");
  }
  RequirePackage!("natbib");
  // icml2026.sty:124-127 (and the 2025 copies that add them) `\RequirePackage{eso-pic}`, `{forloop}`, `{url}`,
  // `{caption}`: required as the paper's copy loads them. Its `\printAffiliationsAndNotice` runs `\forloop` over the
  // affiliations, which a paper's own redefinition copies (2601.04575).
  if follow_paper_copy {
    require_shipped_packages("sty", &["eso-pic", "url", "caption"])?;
  }
  // forloop has no binding, which the copy's dependency scan would load; 2026's style loads it (icml2026.sty:125), and
  // with the affiliation counters (icml2017.sty … icml2026.sty:434, :518; icml2016.sty has none) a paper's own copy
  // of the loop runs. A copy decides both; without one, the version.
  let copy_or = |code: &str, by_version: bool| copy.as_deref().map_or(by_version, |text| class_code_contains(text, code));
  let copy_loads_or = |package: &str, by_version: bool| copy.as_deref().map_or(by_version, |text| class_text_loads(text, package));
  if copy_loads_or("forloop", year == Some(2026)) {
    RequirePackage!("forloop");
  }
  if copy_or(r"\newcounter{@affiliationcounter}", year.is_some_and(|year| year >= 2017)) {
    // (icml2019.sty, read raw by its binding, has defined them already)
    RawTeX!(r"\@ifundefined{c@@affiliationcounter}{\newcounter{@affiliationcounter}\newcounter{@affilnum}}{}");
  }

  // Citations
  DefMacro!("\\yrcite Semiverbatim", "\\citeyearpar{#1}");
  DefMacro!("\\cite Semiverbatim", "\\citep{#1}");

  // icml2018.sty L709: `\long\def\comment#1{}` — a review-annotation macro that
  // gobbles its argument (authors write `\comment{\ref{…}}` to hide draft
  // notes). Our binding intercepts icml2016/2017/2018 but had omitted it, so a
  // paper using `\comment{…}` (via arxiv.sty → `\RequirePackage{icml2018}`) hit
  // `undefined:\comment` where Perl (which loads icml2018) is clean. Gobbling
  // is the intended, source-faithful behavior, the binding's declared drop (the title-page check wants none of it,
  // OXIDIZED_DESIGN_DIVERGENCES #953 "106t"). Witness 1803.00942.
  DefMacro!("\\comment{}", "", drops => [1]);

  // Frontmatter
  // icml2017-2026.sty typeset each `\icmltitle` in place (icml2021.sty:336-389; Perl lets it to `\title`,
  // icml_support.sty.ltxml:34): the first is the paper's title, a later one an unnumbered heading where it stands
  // (2102.07870 l.809 `\icmltitle{Appendix}`, 2002.09766; ar5iv issue 53).
  DefMacro!("\\icmltitle{}", sub[(title)] {
    let mut tokens = if lookup_bool("lx_icml_titled") {
      vec![T_CS!("\\section"), T_OTHER!("*"), T_BEGIN!()]
    } else {
      assign_value("lx_icml_titled", true, Some(Scope::Global));
      vec![T_CS!("\\title"), T_BEGIN!()]
    };
    tokens.extend(title.unlist());
    tokens.push(T_END!());
    Ok(Tokens::new(tokens))
  });
  // Perl gobbles \icmltitlerunning; surpass: it's the running-head
  // variant of the title, genuine author metadata.
  DefMacro!("\\icmltitlerunning{}",
    "\\lx@add@frontmatter{ltx:toctitle}{#1}");
  // icml2026.sty:465-467 (icml2024.sty:489-491): only `\@icmlsymbol<name>`, which `\icmlauthor` prints below; a
  // `\<name>` too made `\icmlsetsymbol{dagger}{$\dagger$}` a self-calling `\dagger` (2606.08980). 2310.06430's
  // `\icmlWorkDone` is its copy's `\newcommand` (icml2024.sty:529), the copy read as the file this binding stands in for.
  DefMacro!("\\icmlsetsymbol{}{}", "\\expandafter\\gdef\\csname @icmlsymbol#1\\endcsname{#2}");

  DefEnvironment!("{icmlauthorlist}", "#body");

  // \icmlauthor{author}{labels}   One per author; labels used to connect to affiliation
  // A label `\icmlsetsymbol` named prints its symbol after the name (icml2026.sty:446-458 `\@pa`; icml2017.sty on):
  // `\icmlauthor{Ann Able}{equal,a}` is "Ann Able∗ 1", the mark the notice's `\icmlEqualContribution` explains
  // (2602.04557): the name's mark keyed by the label (`\lx@frontmatter@namemark`, OD #1061), which the legend
  // `\printAffiliationsAndNotice` gives that label answers and the settle step else shows; the name stays the one
  // `\icmlcorrespondingauthor` spells (1904.07793). A symbol that prints no one mark (`printed_label_pieces`) prints in
  // the name. The other labels request their affiliations.
  DefMacro!("\\icmlauthor{} Semiverbatim", sub[(name, labels)] {
    let mut name = name.unlist();
    let requested: Vec<String> = labels.to_string().split(',').map(|label| label.trim().to_string()).collect();
    let mut keys = Vec::new();
    for label in requested.iter().filter(|label| !label.is_empty()) {
      let symbol = T_CS!(s!("\\@icmlsymbol{label}"));
      let Some(meaning) = lookup_meaning(&symbol) else {
        continue;
      };
      let glyph = match meaning {
        Stored::Expandable(d) => match d.get_expansion() {
          // (a TeX special is a mark too, as characters: 2306.03504's `\icmlsetsymbol{interns}{\#}`)
          Some(ExpansionBody::Tokens(body)) => match printed_label_pieces(body)?.as_slice() {
            [mark] => Some(mark.clone()),
            _ => None,
          },
          _ => None,
        },
        _ => None,
      };
      match glyph {
        Some(glyph) => {
          let key = name_mark_key(label, &glyph);
          name.extend(
            Invocation!(T_CS!("\\lx@frontmatter@namemark"), vec![
              Some(Tokens::new(ExplodeText!(&key))),
              Some(Tokens::new(ExplodeText!(&glyph)))
            ])
            .unlist(),
          );
          if !requested.contains(&key) && !keys.contains(&key) {
            keys.push(key);
          }
        },
        None => name.extend(Invocation!(T_CS!("\\textsuperscript"), vec![Some(Tokens::new(vec![symbol]))]).unlist()),
      }
    }
    // (and the label keying a glyph another label prints too, which its one legend answers)
    let annotations = if keys.is_empty() {
      labels
    } else {
      Tokens::new(ExplodeText!(requested.iter().chain(&keys).cloned().collect::<Vec<_>>().join(",")))
    };
    Ok(Invocation!("\\lx@add@creator[role=author,annotations={#1}]{#2}", vec![
      Some(annotations),
      Some(Tokens::new(name))
    ]))
  });
  // icml20XX.sty: \newcommand{\icmlCorrespondingAuthor}{\textsuperscript{$\dagger$}Corresponding author}
  // (0-arg marker). icml2025.sty L530: \newcommand{\icmlCorr}{\textsuperscript{\dag}Corresponding author }
  // (shorter alias, used as `\printAffiliationsAndNotice{\icmlCorr}`). Our binding
  // intercepts the raw .sty so the `\newcommand`s never run → undefined where Perl
  // (which loads the raw .sty) defines them. Witnesses 2403.01475, 2507.11588.
  //
  // These are 0-arg footnote-style markers carrying no author identity, so — unlike the
  // 2-arg `\icmlcorrespondingauthor` below (name+email → `\lx@add@contact`) — they stay
  // note-style metadata (role=corresponding-author) via `\lx@add@frontmatter` rather
  // than emitting a raw inline `\textsuperscript` footnote marker.
  DefMacro!("\\icmlCorrespondingAuthor",
    "\\lx@add@frontmatter{ltx:note}[role=corresponding-author]{Corresponding author}");
  DefMacro!("\\icmlCorr",
    "\\lx@add@frontmatter{ltx:note}[role=corresponding-author]{Corresponding author}");
  // \icmlaffiliation{label}{address}  provides affiliation for author with same label
  DefMacro!("\\icmlaffiliation Semiverbatim {}", "\\lx@add@contact[role=affiliation,label={#1}]{#2}");
  DefMacro!("\\icmladdress OptionalSemiverbatim {}", "\\lx@add@contact[role=address,label={#1}]{#2}"); // deprecated
  // \icmlcorrespondingauthor{author}{email}
  // Attempt to use author name as a matching label to connect to author
  // (should be a fuzzy match?)
  // It also builds the "Correspondence to:" line its notice prints (icml2026.sty:490-499, :529-530; icml2017.sty on,
  // or the paper's copy), which documents extend (2605.04712, 2605.21190, 2606.01172
  // `\g@addto@macro\icmlcorrespondingauthor@text`; OD #1036): printed by `\printAffiliationsAndNotice` below.
  if copy_or(r"\icmlcorrespondingauthor@text", year.is_some_and(|year| year >= 2017)) {
    DefMacro!("\\icmlcorrespondingauthor{}{}",
      r"\lx@add@contact[label={\ifx.#1.\else fuzzy:#1\fi},role=email,name={Correspondence to: }]{#2}%
\ificmlshowauthors
  \ifdefined\icmlcorrespondingauthor@text
    \g@addto@macro\icmlcorrespondingauthor@text{, #1 \textless{}#2\textgreater{}}%
  \else
    \gdef\icmlcorrespondingauthor@text{#1 \textless{}#2\textgreater{}}%
  \fi
\else
  \gdef\icmlcorrespondingauthor@text{Anonymous Author \textless{}anon.email@domain.com\textgreater{}}%
\fi
\global\let\lx@icml@corr@built\icmlcorrespondingauthor@text");
  } else {
    DefMacro!("\\icmlcorrespondingauthor{}{}",
      "\\lx@add@contact[label={\\ifx.#1.\\else fuzzy:#1\\fi},role=email,name={Correspondence to: }]{#2}");
  }

  // \printAffiliationsAndNotice / \printAffiliationsAndWorkNotice emit
  // a re-iteration of the affiliation list + a free-form notice. Since
  // \icmladdress already feeds frontmatter, the affiliation list is
  // captured separately; preserve the notice arg as a ltx:note so the
  // author-supplied "Work done while at X" string survives.
  // Witness: 2502.18679 (icml2025.sty L564).
  // The notice's "Correspondence to:" line (icml2026.sty:529-530) is the contacts here, but for what a document added to
  // the line (2605.04712, 2605.21190, 2606.01172 `\g@addto@macro\icmlcorrespondingauthor@text{. Code at …}`): a note.
  DefMacro!("\\printAffiliationsAndNotice{}", sub[(notice)] { affiliations_and_notice(notice) });
  DefMacro!("\\printAffiliationsAndWorkNotice{}", sub[(notice)] { affiliations_and_notice(notice) });
  // (the line past what this binding's `\icmlcorrespondingauthor` built, `\lx@icml@corr@built`, without the
  // punctuation it starts with; the whole line, as printed, when the document replaced it — or set it without calling
  // `\icmlcorrespondingauthor`, which leaves `\lx@icml@corr@built` undefined)
  DefMacro!("\\lx@icml@corr@added", sub[_args] {
    let body = |cs: &str| match lookup_meaning(&T_CS!(cs)) {
      Some(Stored::Expandable(d)) => match d.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => Some(body.unlist_ref().to_vec()),
        _ => Some(Vec::new()),
      },
      _ => None,
    };
    let Some(text) = body(r"\icmlcorrespondingauthor@text") else { return Ok(Tokens::default()) };
    let built = body(r"\lx@icml@corr@built");
    let (note, added) = match built.and_then(|built| text.strip_prefix(built.as_slice())) {
      Some(added) => (r"\lx@add@pubnote[role=note,name={}]", added),
      None => (r"\lx@add@pubnote[role=note,name={Correspondence to: }]", text.as_slice()),
    };
    let punctuation = [T_OTHER!("."), T_OTHER!(","), T_OTHER!(";"), T_OTHER!(":")];
    let lead = added
      .iter()
      .take_while(|t| t.get_catcode() == Catcode::SPACE || punctuation.contains(t))
      .count();
    let added = &added[lead..];
    if added.is_empty() {
      return Ok(Tokens::default());
    }
    let mut out = mouth::tokenize_internal(note).unlist();
    out.push(T_BEGIN!());
    out.extend_from_slice(added);
    out.push(T_END!());
    Ok(Tokens::new(out))
  });
  // ICML 2024: simpler `\printAffiliations` no-arg form (newer template
  // emits the affiliation list inline without trailing notice). Witness
  // 2310.18127.
  def_macro_noop("\\printAffiliations")?;
  // As every icml20xx.sty prints it (icml2017.sty on; icml2026.sty:502), the space after it too ("Equal contribution
  // First", 2502.09860): the `*` the equal authors' names show. Perl's binding drops the `*` with the whole notice
  // (`\printAffiliationsAndNotice{}` gobbled).
  RawTeX!(r"\def\icmlEqualContribution{\textsuperscript{*}Equal contribution }");
  // ICML 2023 (icml2023.sty L526): per-paper "equal advising" marker.
  // Witness 2306.01153.
  DefMacro!("\\icmlEqualAdvising", "Equal advising");
  // ICML 2025: extended marker for joint first + senior authorship.
  // Witness: 2503.15703 (icml2025.sty L534).
  // The dagger of this and the markers below is `\textdagger`, as the papers' own `\dag`: a `\char` of U+2020 is no
  // slot of the text font and printed nothing (2402.05011's "Project lead", whose names show `†`).
  DefMacro!("\\icmlEqualContributionAndSenior",
    "\\textsuperscript{*}Equal contribution, \
     \\textsuperscript{\\textdagger}Equal senior authorship");
  // ICML 2024 introduced `\icmlEqualSeniorContribution` — senior-only
  // joint authorship marker (no joint-first). Witness 2305.xxxxx in
  // wp4 (2 papers in stage 1).
  DefMacro!("\\icmlEqualSeniorContribution",
    "\\textsuperscript{\\textdagger}Equal senior contribution");
  // Some paper-bundled icml*.sty templates add author-status markers
  // beyond the kernel `\icmlEqualContribution`. The most common is
  // `\icmlIntershipWork`, an internship-affiliation annotation passed
  // to `\printAffiliationsAndNotice{...}` in icml2024 papers.
  // Witness 2401.00604.
  DefMacro!("\\icmlIntershipWork",
    "\\textsuperscript{*}Work done during an internship");
  // `\icmlInternship` — paper-bundled internship marker (correct spelling,
  // distinct from the `\icmlIntershipWork` typo above). icml2019.sty L502
  // `\newcommand{\icmlInternship}{\textsuperscript{*}This work has been done
  // during the internship at <institution>.}`. Papers pass it into
  // `\printAffiliationsAndNotice{\icmlInternship}`; our binding intercepts
  // icml20xx (so the paper's bundled def never runs) and — unlike Perl,
  // whose `\printAffiliationsAndNotice{}` gobbles its arg — preserves the
  // notice arg as a frontmatter note, expanding the inner CS. Provide a
  // generic fallback (institution unknowable from the binding) so the note
  // survives error-free. Witness 1902.02603 (icml2019.sty L502).
  DefMacro!("\\icmlInternship",
    "\\textsuperscript{*}Work done during an internship");
  // `\airesident` — paper-bundled AI-residency marker, same family as
  // `\icmlInternship`. icml2019.sty L503 `\newcommand{\airesident}{
  // \textsuperscript{$\dagger$}This work was completed as part of the
  // <program> AI Residency}`. Passed into
  // `\printAffiliationsAndNotice{\icmlEqualContribution\airesident}`; our
  // binding intercepts icml20xx so the bundled def never runs, and the
  // preserved notice arg expands the undefined CS. Generic fallback
  // (program unknowable from the binding). Witness 1902.09574.
  DefMacro!("\\airesident",
    "\\textsuperscript{\\textdagger}Work completed as part of an AI Residency");
  // \icmlOutsideContribution — paper-bundled marker noting that the
  // contribution was made outside the author's primary affiliation.
  // Witness 2310.14751.
  DefMacro!("\\icmlOutsideContribution",
    "\\textsuperscript{*}Work done outside of primary affiliation");
  // \icmlEqualLast — paper-bundled co-last-authors marker (icml2024.sty
  // L525). Witness 2402.02526.
  DefMacro!("\\icmlEqualLast",
    "\\textsuperscript{*}Co last authors");
  // \icmlIntern — paper-bundled internship-affiliation marker.
  // Witness 2312.05253 (icml2024.sty L534).
  DefMacro!("\\icmlIntern",
    "\\textsuperscript{*}Work done while interning");
  // \icmlEqualwork — paper-bundled joint-work marker (icml2021 papers
  // routinely redefine this in their bundled icml2021.sty to a custom
  // institutional note). Provide a generic fallback so the canonical
  // binding fires when the paper's bundled .sty is masked by ours.
  // Witness 2111.13293.
  DefMacro!("\\icmlEqualwork",
    "\\textsuperscript{*}Joint work");
  // \icmlProjectLead — paper-bundled project-lead marker.
  // Witness 2402.04924 (icml2024.sty L535), 2402.05011 (icml2024.sty:526 `\textsuperscript{\dag}Project lead,`).
  DefMacro!("\\icmlProjectLead",
    "\\textsuperscript{\\textdagger}Project lead");
  // Every icml20xx.sty sends the keywords only to the PDF metadata (icml2018.sty:530-541 … icml2026.sty:546-550
  // `\ifdefined\nohyperref\else\ifdefined\hypersetup\hypersetup{pdfkeywords={#1}}\fi\fi`; the printed "Keywords:" line is
  // commented out in each), which hyperref_sty.rs writes as RDFa (`dcterms:subject`), not a displayed keywords block
  // (Perl `\lx@add@keywords`, icml_support.sty.ltxml:55; user ruling 2026-10-09; 2602.13503).
  DefMacro!("\\icmlkeywords{}",
    "\\ifdefined\\nohyperref\\else\\ifdefined\\hypersetup\\hypersetup{pdfkeywords={#1}}\\fi\\fi");
  // \iclrfinalcopy — some icml*-bundled papers also use ICLR's
  // `\iclrfinalcopy` macro (bundled icml2023.sty L: `\def\iclrfinalcopy
  // {\iclrfinaltrue}`). Stub both as no-op. Witness 2206.06661.
  DefConditional!("\\ificlrfinal");
  def_macro_noop("\\iclrfinalcopy")?;

  // `\toptitlebar`/`\bottomtitlebar` — the decorative rules drawn above and
  // below the title block. Real icml20XX.sty (e.g. icml2019.sty L410-411):
  //   \def\toptitlebar{\hrule height1pt \vskip .25in}
  //   \def\bottomtitlebar{\vskip .22in \hrule height1pt \vskip .3in}
  // No-arg macros (the `\toptitlebar{\Large\bf #1}` in some bundled `arxiv.sty`
  // is `\toptitlebar` followed by a separate title group). Our binding
  // intercepts the paper-bundled icml20XX.sty so those defs never run; Perl
  // ships no icml2019 binding and raw-loads the .sty, reaching L410. Supply
  // them directly. Witness 1905.03711 (article + arxiv.sty →
  // `\RequirePackage[accepted]{icml2019}`).
  DefMacro!("\\toptitlebar", "\\hrule height1pt \\vskip .25in");
  DefMacro!("\\bottomtitlebar", "\\vskip .22in \\hrule height1pt \\vskip .3in");

  // Random extra bits
  def_macro_noop("\\abovestrut{}")?;
  def_macro_noop("\\belowstrut{}")?;
  def_macro_noop("\\abovespace")?;
  def_macro_noop("\\aroundspace")?;
  def_macro_noop("\\belowspace")?;
  def_macro_noop("\\icmlruler{}")?;

  // The notice under the first column and its options (icml2016.sty … icml2025.sty:103-133, icml2026.sty:129-177),
  // which papers print from their own `\printAffiliationsAndNotice` (`…#1\\[2pt]\Notice@String`, 32 papers;
  // 2601.23143), and icml2026.sty:504-516's check that the notice was printed, a flag the template's own redefinition
  // sets (`\global\icml@noticeprintedtrue`, example_paper.tex; 95 papers, 2601.22575): the review notice, `accepted`'s
  // proceedings line (`\ICML@appearing`) and 2026's `preprint` one, and the `\ificmlshowauthors` switch the two
  // options turn on. The strings are the paper's copy's where it ships one — authors edit them (a workshop's line:
  // 2606.28747 "3rd AI for Math Workshop", 2604.14572, 2507.02987, 2506.09099; `accepted` setting no notice,
  // 2106.00042) — else the version's as ICML distributed it; a version whose copies disagree (icml2020's PMLR 108 in
  // 2006.00731 and 2006.00866, 119 in 2006.00706, empty in 2006.00937 and 2009.02479) or that is unknown has an empty
  // line, so an accepted paper prints neither the review notice nor an invented proceedings line.
  let copy_definition = |name: &str| {
    copy
      .as_deref()
      .and_then(|text| class_code_argument(text, &s!("\\newcommand{{\\{name}}}")))
  };
  // An option's notice: the `\renewcommand{\Notice@String}{…}` of the copy's `\DeclareOption{option}` (`None` inside
  // when that option sets none; `None` outside when the copy declares no such option), or `by_version` without a copy.
  let option_notice = |option: &str, by_version: Option<&str>| match copy.as_deref() {
    Some(text) => class_code_argument(text, &s!("\\DeclareOption{{{option}}}"))
      .map(|body| class_code_argument(&body, r"\renewcommand{\Notice@String}")),
    None => by_version.map(|notice| Some(notice.to_string())),
  };
  let appearing = copy_definition("ICML@appearing").unwrap_or_else(|| {
    let proceedings = match year {
      Some(2015) => r"\textit{Proceedings of the $\mathit{32}^{nd}$ International Conference on Machine Learning}, Lille, France, 2015. JMLR: W\&CP volume 37.  Copyright 2015 by the author(s).",
      Some(2016) => r"\textit{Proceedings of the $\mathit{33}^{rd}$ International Conference on Machine Learning}, New York, NY, USA, 2016. JMLR: W\&CP volume 48.  Copyright 2016 by the author(s).",
      Some(2017) => r"\textit{Proceedings of the $\mathit{34}^{th}$ International Conference on Machine Learning}, Sydney, Australia, 2017. JMLR: W\&CP.  Copyright 2017 by the author(s).",
      Some(2018) => r"\textit{Proceedings of the $\mathit{35}^{th}$ International Conference on Machine Learning}, Stockholm, Sweden, PMLR 80, 2018. Copyright 2018 by the author(s).",
      Some(2019) => r"\textit{Proceedings of the $\mathit{36}^{th}$ International Conference on Machine Learning}, Long Beach, California, PMLR 97, 2019. Copyright 2019 by the author(s).",
      Some(2021) => r"\textit{Proceedings of the $\mathit{38}^{th}$ International Conference on Machine Learning}, PMLR 139, 2021. Copyright 2021 by the author(s).",
      Some(2022) => r"\textit{Proceedings of the $\mathit{39}^{th}$ International Conference on Machine Learning}, Baltimore, Maryland, USA, PMLR 162, 2022. Copyright 2022 by the author(s).",
      Some(2023) => r"\textit{Proceedings of the $\mathit{40}^{th}$ International Conference on Machine Learning}, Honolulu, Hawaii, USA. PMLR 202, 2023. Copyright 2023 by the author(s).",
      Some(2024) => r"\textit{Proceedings of the $\mathit{41}^{st}$ International Conference on Machine Learning}, Vienna, Austria. PMLR 235, 2024. Copyright 2024 by the author(s).",
      Some(2025) => r"\textit{Proceedings of the $\mathit{42}^{nd}$ International Conference on Machine Learning}, Vancouver, Canada. PMLR 267, 2025. Copyright 2025 by the author(s).",
      Some(2026) => r"\textit{Proceedings of the $\mathit{43}^{rd}$ International Conference on Machine Learning}, Seoul, South Korea. PMLR 306, 2026. Copyright 2026 by the author(s).",
      _ => "",
    };
    proceedings.to_string()
  });
  let review = copy_definition("Notice@String").unwrap_or_else(|| {
    r"Preliminary work.  Under review by the International Conference on Machine Learning (ICML)\@.  Do not distribute."
      .to_string()
  });
  let preprint = copy_definition("ICML@preprint").unwrap_or_else(|| r"\textit{Preprint. \today.}".to_string());
  let notices = s!("\\providecommand{{\\Notice@String}}{{{review}}}
\\providecommand{{\\ICML@appearing}}{{{appearing}}}
\\providecommand{{\\ICML@preprint}}{{{preprint}}}
\\newif\\ificmlshowauthors \\icmlshowauthorsfalse
\\newif\\ificml@noticeprinted \\icml@noticeprintedfalse");
  if copy.is_some() {
    raw_tex_quoting_file(&notices, &stand_in_request()?, "sty")?;
  } else {
    RawTeX!(&notices);
  }
  let declare_notice_option = |option: &str, flag: &str, by_version: Option<&str>| -> Result<()> {
    if let Some(notice) = option_notice(option, by_version) {
      let set_notice = notice.map(|notice| s!("\\renewcommand{{\\Notice@String}}{{{notice}}}")).unwrap_or_default();
      let code = TokenizeInternal!(TeXString::assembled(s!("{set_notice}\\gdef\\{flag}{{1}}")));
      DeclareOption!(option, code);
    }
    Ok(())
  };
  declare_notice_option("accepted", "isaccepted", Some(r"\ICML@appearing"))?;
  declare_notice_option("preprint", "ispreprint", (year == Some(2026)).then_some(r"\ICML@preprint"))?;
  // (at the package's end: the paper's copy, read after this, tests `\nohyperref` before its own `\ProcessOptions`
  // defines it — icml2016.sty:88 vs :130, a block one `\fi` short, which skipped the copy's rest when it was defined:
  // 1603.00748)
  DeclareOption!("nohyperref", r"\AtEndOfPackage{\gdef\nohyperref{1}}");
  DeclareOption!(None, {});
  ProcessOptions!();
  RawTeX!(r"\ifdefined\isaccepted \icmlshowauthorstrue \fi
\ifdefined\ispreprint \icmlshowauthorstrue \fi");
  Ok(())
}

/// The marks `\icmlauthor` showed on names, each with the label keying it (`glyph\tlabel` lines): the marks the
/// notice's legends can answer.
const NAME_MARKS: &str = "lx@icml@name@marks";

/// The legends the notices gave (`label\tpiece` lines): a notice printed twice gives each name one note (review
/// revDATEICML S2).
const LEGENDS_GIVEN: &str = "lx@icml@legends";

/// The label keying a name's mark `glyph`: the first label showing that glyph, so that a legend of it is read once
/// whichever of its labels a name shows (`\icmlsetsymbol{equal}{*}` and `{intern}{*}`).
fn name_mark_key(label: &str, glyph: &str) -> String {
  let marks = lookup_string(NAME_MARKS);
  if let Some(key) = marks
    .lines()
    .filter_map(|line| line.split_once('\t'))
    .find_map(|(mark, key)| (mark == glyph).then_some(key))
  {
    return key.to_string();
  }
  assign_value(
    NAME_MARKS,
    Stored::String(pin(s!("{marks}{glyph}\t{label}\n"))),
    Scope::Global,
  );
  label.to_string()
}

/// What a legend given to each name showing its mark cannot hold, by meaning: a definition or another assignment, a
/// counter's step, a note of its own (`\footnote`: one per name, review revDATEICML S1), a label.
#[rustfmt::skip]
const NOT_COPIED: &[&str] = &[
  "\\def", "\\gdef", "\\edef", "\\xdef", "\\let", "\\futurelet", "\\chardef", "\\mathchardef", "\\countdef",
  "\\dimendef", "\\skipdef", "\\toksdef", "\\advance", "\\multiply", "\\divide", "\\setbox", "\\read",
  "\\newcommand", "\\renewcommand", "\\providecommand", "\\DeclareRobustCommand", "\\setcounter", "\\addtocounter",
  "\\stepcounter", "\\refstepcounter", "\\setlength", "\\addtolength", "\\footnote", "\\footnotetext",
  "\\footnotemark", "\\thanks", "\\label",
];

/// `\printAffiliationsAndNotice{#1}` (icml2026.sty:519-536): the notice's legends, each opening with a mark that names
/// show (`\icmlEqualContribution`'s `\textsuperscript{*}`, :502), are the notes of those names (FIDELITY_CHARTER §4):
/// an entry under the mark's label as `\icmlaffiliation`'s, declared a legend (`_legend`, icml numbering its
/// affiliations apart), which the Kind step for a legend makes their note. A notice with any other piece stays whole, a
/// note of the block (2602.04557, 2402.05011).
fn affiliations_and_notice(notice: Tokens) -> Result<Tokens> {
  let mut out = match legend_entries(&notice)? {
    Some(entries) => entries,
    None => Invocation!(
      "\\lx@add@frontmatter{ltx:note}[role=affiliationnotice]{#1}",
      vec![Some(notice)]
    )
    .unlist(),
  };
  out.push(T_CS!("\\lx@icml@corr@added"));
  Ok(Tokens::new(out))
}

/// The `\lx@add@contact` calls of a notice read whole as legends ([`affiliations_and_notice`]): its marker macros
/// expanded, cut before each `\textsuperscript{G}` it opens with, each piece's G a mark some name shows; else `None`,
/// as for a notice making an assignment, a conditional or a note ([`NOT_COPIED`]).
fn legend_entries(notice: &Tokens) -> Result<Option<Vec<Token>>> {
  let marks = lookup_string(NAME_MARKS);
  if marks.is_empty() {
    return Ok(None);
  }
  let tokens = expand_notice(notice);
  let names: Vec<Token> = NOT_COPIED.iter().map(|name| T_CS!(*name)).collect();
  if tokens.iter().any(|token| not_copied(token, &names)) {
    return Ok(None);
  }
  let superscript = T_CS!("\\textsuperscript");
  let is_space = |t: &Token| t.get_catcode() == Catcode::SPACE;
  let mut starts = Vec::new();
  let mut depth = 0usize;
  for (at, token) in tokens.iter().enumerate() {
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ if depth == 0 && *token == superscript => starts.push(at),
      _ => {},
    }
  }
  let lead = tokens.iter().take_while(|t| is_space(t)).count();
  if starts.first() != Some(&lead) {
    return Ok(None);
  }
  let mut entries: Vec<(&str, &[Token])> = Vec::new();
  for (piece_at, &start) in starts.iter().enumerate() {
    let end = starts.get(piece_at + 1).copied().unwrap_or(tokens.len());
    let mut piece = &tokens[start..end];
    // (the mark's operand, the balanced group after `\textsuperscript`)
    let open = 1 + piece[1..].iter().take_while(|t| is_space(t)).count();
    if piece.get(open).map(Token::get_catcode) != Some(Catcode::BEGIN) {
      return Ok(None);
    }
    let mut depth = 0usize;
    let Some(close) = piece[open..].iter().position(|t| {
      match t.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => depth -= 1,
        _ => {},
      }
      depth == 0
    }) else {
      return Ok(None);
    };
    let operand = Tokens::new(piece[open + 1..open + close].to_vec());
    let pieces = printed_label_pieces(&operand)?;
    let [glyph] = pieces.as_slice() else {
      return Ok(None);
    };
    let label = marks
      .lines()
      .filter_map(|line| line.split_once('\t'))
      .find_map(|(mark, label)| (mark == glyph).then_some(label));
    // (and a legend's words after it: a bare mark explains nothing)
    let Some(label) = label.filter(|_| !piece[open + close + 1..].iter().all(is_space)) else {
      return Ok(None);
    };
    // (nor another mark: one in a group or in math, or a marker left unexpanded after `\quad`, `\\`, `\protect`;
    // re-review rerevDATEICML)
    if piece[open + close + 1..].iter().any(|t| {
      *t == superscript || t.get_catcode() == Catcode::SUPER || marker_body(t, 0).is_some()
    }) {
      return Ok(None);
    }
    // (the separator between two legends, `\icmlEqualContribution, \icmlProjectLead`, belongs to neither; nor does the
    // space a marker ends with, icml2026.sty:502)
    while piece.last().is_some_and(is_space) {
      piece = &piece[..piece.len() - 1];
    }
    if end < tokens.len()
      && piece
        .last()
        .is_some_and(|t| *t == T_OTHER!(",") || *t == T_OTHER!(";"))
    {
      piece = &piece[..piece.len() - 1];
      while piece.last().is_some_and(is_space) {
        piece = &piece[..piece.len() - 1];
      }
    }
    entries.push((label, piece));
  }
  let mut given = lookup_string(LEGENDS_GIVEN).to_string();
  let mut out = Vec::new();
  for (label, piece) in entries {
    let entry = s!("{label}\t{}", Tokens::new(piece.to_vec()));
    if given.lines().any(|line| line == entry) {
      continue;
    }
    given.push_str(&entry);
    given.push('\n');
    out.extend(
      Invocation!(
        "\\lx@add@contact[role=affiliation,label={#1},_legend=true]{#2}",
        vec![
          Some(Tokens::new(ExplodeText!(label))),
          Some(Tokens::new(piece.to_vec()))
        ]
      )
      .unlist(),
    );
  }
  assign_value(LEGENDS_GIVEN, Stored::String(pin(given)), Scope::Global);
  Ok(Some(out))
}

/// Whether `token` means what a legend given to each name cannot hold: a conditional, a prefix, a register (a
/// `\chardef`'s character, `\#`, is text), or one of `names` ([`NOT_COPIED`]).
fn not_copied(token: &Token, names: &[Token]) -> bool {
  if lookup_conditional(token).is_some() {
    return true;
  }
  match lookup_meaning(token) {
    Some(Stored::Register(register)) => !matches!(register.register_type, RegisterType::CharDef),
    Some(meaning) => meaning
      .to_definition()
      .is_some_and(|d| d.is_prefix() || names.contains(&d.get_cs())),
    None => false,
  }
}

/// A notice's tokens with its marker macros expanded, as it prints them: a parameterless macro whose body opens with a
/// mark (`\icmlEqualContribution`'s `\textsuperscript{*}`, a paper's own `\icmlWorkDone`), at the top level and not
/// after a control sequence, which may take it as an operand (`\let\icmlEqualContribution`, `\ifx…`: review
/// revDATEICML B1). Every other token as written.
fn expand_notice(notice: &Tokens) -> Vec<Token> {
  let mut pending: Vec<Token> = notice.unlist_ref().iter().rev().cloned().collect();
  let mut tokens: Vec<Token> = Vec::new();
  let (mut depth, mut budget) = (0usize, 64usize);
  while let Some(token) = pending.pop() {
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      Catcode::CS
        if depth == 0
          && budget > 0
          && tokens.last().is_none_or(|t| t.get_catcode() != Catcode::CS) =>
      {
        if let Some(body) = marker_body(&token, 0) {
          budget -= 1;
          pending.extend(body.unlist_ref().iter().rev().cloned());
          continue;
        }
      },
      _ => {},
    }
    tokens.push(token);
  }
  tokens
}

/// The body of `token` if it is a marker macro: parameterless, unprotected, opening with `\textsuperscript` or with
/// another marker (a paper's `\newcommand{\both}{\icmlEqualContribution\icmlProjectLead}`).
fn marker_body(token: &Token, depth: usize) -> Option<Tokens> {
  let Some(Stored::Expandable(d)) = lookup_meaning(token) else {
    return None;
  };
  if d.is_protected()
    || d
      .get_parameters()
      .is_some_and(|p| !p.get_parameters().is_empty())
  {
    return None;
  }
  let Some(ExpansionBody::Tokens(body)) = d.get_expansion() else {
    return None;
  };
  let first = body
    .unlist_ref()
    .iter()
    .find(|t| t.get_catcode() != Catcode::SPACE)?;
  (*first == T_CS!("\\textsuperscript") || (depth < 4 && marker_body(first, depth + 1).is_some()))
    .then(|| body.clone())
}
