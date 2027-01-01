//! aa_support.sty — Astronomy & Astrophysics journal support
//! Perl: aa_support.sty.ltxml — 469 lines
//! Shared by aa.cls and aa.sty
use crate::{
  acknowledgements::headed_by,
  prelude::*,
  shipped_class::{
    class_code, class_code_argument, class_code_defines_after, class_text_loads, shipped_class_text,
  },
};

/// How the paper's class reads the first argument of `\longtab` and the online floats ([`is_float_number`]).
const FLOAT_NUMBER_FORM: &str = "lx@aa@float@number@form";

/// Is `first`, the first argument of `\longtab`, `\onltab`, … just read, the float's number? Digits are (v8, whose
/// commands take the body alone: before a group); before a group what a v6.1 or v7.0 copy reads there (`\long\def
/// \longtab#1#2`, v7.0 :956-965; not an environment), without a copy a counter or digits by macro (1312.4534, 0806.0865).
pub(crate) fn is_float_number(first: &Tokens) -> Result<bool> {
  let all_digits = |text: &str| {
    let text = text.trim();
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
  };
  let form = lookup_string(FLOAT_NUMBER_FORM);
  if all_digits(&first.to_string()) {
    return Ok(form != "v8" || group_follows()?);
  }
  Ok(match form.as_str() {
    "v7" => !first.unlist_ref().contains(&T_CS!("\\begin")) && group_follows()?,
    "v8" | "v9" => false,
    _ => group_follows()? && reads_as_number(first)?,
  })
}

/// Does `first` read as a number in TeX's way (tex.web §440), expanded only as far as digits or one counter go? A body
/// read for it (`\longtab{\mytable}{…}`) is dropped unexpanded, the conditionals it opened with it.
fn reads_as_number(first: &Tokens) -> Result<bool> {
  let first = first.clone();
  let conditionals = if_stack_snapshot();
  let number = reading_from_mouth(Mouth::new("", None)?, move || {
    unread_expansion(first);
    let (mut digits, mut counter, mut other) = (false, false, false);
    while !other && let Some(token) = read_x_token(Some(false), false, None)? {
      match token.get_catcode() {
        Catcode::SPACE => {},
        Catcode::OTHER
          if !counter && token.with_str(|text| text.bytes().all(|b| b.is_ascii_digit())) =>
        {
          digits = true
        },
        _ if !digits && !counter => {
          counter = lookup_register_definition(&token)
            .is_some_and(|register| matches!(register.register_type(), Some(RegisterType::Number)));
          other = !counter;
        },
        _ => other = true,
      }
    }
    while read_token()?.is_some() {}
    Ok(!other && (digits || counter))
  });
  restore_if_stack(conditionals);
  number
}

/// Does a `{` come next, past spaces? All that is read for it goes back (`\onltab{…} text` keeps its space).
fn group_follows() -> Result<bool> {
  let mut read = Vec::new();
  while let Some(token) = read_token()? {
    read.push(token);
    if token.get_catcode() != Catcode::SPACE {
      break;
    }
  }
  let group = read
    .last()
    .is_some_and(|t| t.get_catcode() == Catcode::BEGIN);
  unread_vec(read);
  Ok(group)
}

#[rustfmt::skip]
LoadDefinitions!({
  // Class options — Perl L26-45
  for option in ["10pt", "11pt", "12pt", "twoside", "onecolumn", "twocolumn",
    "draft", "final", "referee", "leqno", "fleqn", "longauth", "rnote",
    "oldversion", "utf8", "hideoverfull",
    "runningheads", "envcountreset", "envcountsect",
    "structabstract", "traditabstract", "letter"].iter()
  {
    DeclareOption!(*option, None);
  }
  // Perl aa_support.sty.ltxml L35-36: `openbib`, an inline CSS resource showing bib blocks as blocks.
  DeclareOption!("openbib", {
    RequireResource!(type => "text/css", content => ".ltx_bibblock{display:block;}");
  });
  DeclareOption!("cm", { RequirePackage!("textcomp"); });
  DeclareOption!("bibnumber", None);
  DeclareOption!("bibauthoryear", None);
  Digest!("\\ExecuteOptions{a4paper,twocolumn,utf8,hideoverfull,bibauthoryear}")?;
  ProcessOptions!();
  // Perl aa_support.sty.ltxml L41-44: `bibauthoryear`, a default, loads it. Not in the option's code: a load there
  // forgets the options declared (latex.ltx `\@reset@ptions`), and their `\ds@12pt` stood in the way of a class copy's
  // own `\DeclareOption*`.
  RequirePackage!("natbib");

  // Dependencies — Perl L47-63
  RequirePackage!("inst_support");
  // (v8 and later load it, none before; without a copy the version is not known. Older papers' `width=8cmi`, text to
  // TeX, is calc's Error: astro-ph0510269, astro-ph0302276, astro-ph0403545, astro-ph0603515, 1509.05448)
  let copy = shipped_class_text("aa")?.map(|text| class_code(&text));
  if copy.as_deref().is_none_or(|text| class_text_loads(text, "calc")) {
    RequirePackage!("calc");
  }
  RequirePackage!("etex");
  // Real aa.cls L154 is `\RequirePackage[T1]{fontenc}` — the `[T1]` was dropped
  // here (and in Perl's aa_support.sty.ltxml), leaving the document in OT1, where
  // a literal text `<`/`>` decodes to ¡/¿ instead of itself (html_feedback#84,
  // arXiv:2308.06236). Load T1 like the real class (as acmart/elsarticle/moderncv do).
  RequirePackage!("fontenc", options => vec!["T1".to_string()]);
  // (aa.cls:189 loads it from v8 on: a copy does so itself, before it turns to two columns, which `\newgeometry` undoes,
  // 2001.03484)
  if copy.is_none() {
    RequirePackage!("geometry");
  }
  RequirePackage!("setspace");
  RequirePackage!("fancyhdr");
  RequirePackage!("amsmath");
  RequirePackage!("amssymb");
  // Perl :57 loads xcolor without `table` (colortbl, and array with it, would precede the paper's packages); a later
  // `[table]` still loads colortbl (`\lx@repeat@xcolor@table`).
  RequirePackage!("xcolor", options => vec!["dvipsnames".to_string()]);
  RequirePackage!("url");
  RequirePackage!("enumerate");
  RequirePackage!("longtable");
  // Some v5.4 copies end with aalongtable.sty's text (astro-ph0512459's and 0908.3933's :1534-1556): its `\longtable`
  // checks no column, and the document stands in one column after it.
  if copy.as_deref().is_some_and(|text| text.contains("\\longtable") && class_code_defines_after(text, 0, "longtable", false)) {
    RawTeX!(r"\def\longtable{\par\onecolumn\clearpage\begingroup\@ifnextchar[\LT@array{\LT@array[x]}}");
  }
  RequirePackage!("xspace");
  RequirePackage!("babel");
  RequirePackage!("rotating");

  //======================================================================
  // The Manuscript Header — Perl L66-128
  //======================================================================

  DefMacro!("\\subtitle{}", "\\lx@add@subtitle{#1}");

  // Structured abstract (5-arg or 1-arg) — Perl aa_support.sty.ltxml L73-93.
  // aa.cls's `\abstract` is either a single-arg traditional abstract OR a
  // 5-arg structured one (context / aims / methods / results / conclusions).
  DefMacro!("\\abstract@old{}", "\\lx@add@abstract{#1}");
  DefMacro!("\\abstract@new{}{}{}{}{}",
    "\\lx@add@abstract[name={\\abstractname}]{\
     \\if\\relax\\detokenize{#1}\\relax\\else\\textit{Context. }#1\\par\\fi\
     \\textit{Aims. }#2\\par\
     \\textit{Methods. }#3\\par\
     \\textit{Results. }#4\\par\
     \\if\\relax\\detokenize{#5}\\relax\\else\\textit{Conclusions. }#5\\fi}");
  // Perl L88-93: `\abstract{#1}` reads one arg, peeks for T_BEGIN; if present,
  // dispatches to \abstract@new (4 more args), else to \abstract@old. Our
  // previous always-1-arg stub dumped the remaining 4 `{…}` groups into the
  // document body, reordering the frontmatter/body (arxiv 1209.2771:
  // abstract paragraphs showed up BEFORE <title> and no <abstract> emitted).
  DefMacro!("\\abstract{}", sub[(arg1)] {
    skip_spaces()?;
    let next_is_begin = if_next(T_BEGIN!())?;
    let target = if next_is_begin { "\\abstract@new" } else { "\\abstract@old" };
    let mut out = vec![T_CS!(target), T_BEGIN!()];
    out.extend(arg1.unlist());
    out.push(T_END!());
    Ok(Tokens::new(out))
  });

  // Keywords — Perl L95-96
  // aa.cls's `\keywordname` (0802.0707's copy :243), `\aa@keywordname. ` (1301.4003's :489, :1156)
  DefMacro!("\\keywordname", "\\sffamily\\bfseries Key words.");
  DefMacro!("\\keywords{}", "\\lx@add@keywords[name={\\keywordname}]{#1}");

  // Running title — Perl L99-104
  DefRegister!("\\titlerunning" => Tokens!());
  DefRegister!("\\authorrunning" => Tokens!());
  def_macro_noop("\\authrun")?;
  def_macro_noop("\\titrun")?;

  // Correspondence (Perl PR #2767), labelled as the class prints it (FIDELITY_CHARTER §4, user ruling 2026-10-30;
  // OXIDIZED_DESIGN_DIVERGENCES #915): aa.cls :337-340 (0903.3512's copy) `{\it Send offprint requests to\/}: #1`,
  // the modern one :459 `\aa@offprintsname`, :898-914 the same — not the role's "Preprint: ".
  DefMacro!("\\offprints{}", "\\lx@add@pubnote[role=preprint,name={Send offprint requests to:~}]{#1}");
  // aa.cls:824 `e-mail: {\aa@emailfont #1}`, `\aa@emailfont` = `\ttfamily` (:600); 2101.02014, 2101.04399. Perl's
  // `\lx@add@contact[role=email]{#1}` (aa_support.sty.ltxml:109) is the kernel's `\lx@add@email` (Base_Utility.pool.ltxml
  // :655, the same contact): said so, it is a class e-mail command the shared row and the author block's lines read
  // (`is_email_command`), as llncs's (review rev92c r2 B-2: 1312.1871, 2310.16880).
  DefMacro!("\\email Semiverbatim:typeset", "\\lx@add@email{\\lx@address@urlfont{#1}}");
  // aa.cls 2026 (:812): `\corrauth{<email>}` is `\thanks{Corresponding author: <email>}` on the current author.
  // 58 2609 papers (2609.06653).
  DefMacro!("\\corrauth{}", "\\lx@add@contact[role=corresponding,name={Corresponding author: }]{#1}");
  // aa.cls 2026 (:569) the e-mail font its `\email`/`\corrauth` use, which a paper's own
  // `\renewcommand*{\corrauth}` reuses (2609.17322).
  DefMacro!("\\aa@emailfont", "\\ttfamily");

  // aa_support: Perl L? gobbles \journalname; surpass with content
  // preservation — A&A papers set \journalname{Astronomy & Astrophysics}
  // and the value is genuine author metadata for the JATS pipeline.
  // No label, as the class prints none (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #921): aa.cls v9.4 (2609.21658's copy) sets
  // the journal's name before its "manuscript no." (:415-418, a suffix, not a label), the head note above the title
  // (:980, :1070-1072), the dedication in italics (:983, :1138-1142); older copies alike (0903.3512,
  // astro-ph0608669) — the role stays.
  DefMacro!("\\journalname{}", "\\lx@add@pubnote[role=journal,name={}]{#1}");
  DefMacro!("\\rnotename", "(Research Note)");
  DefMacro!("\\rnotname", "(RN)");
  DefMacro!("\\headnote{}", "\\lx@add@pubnote[role={note},name={}]{#1}");
  DefMacro!("\\dedication{}", "\\lx@add@pubnote[role=dedication,name={}]{#1}");
  // aa.cls's own `\def\mailname{{\it Correspondence to\/}:}` (every copy that defines it, 129 of 434 `\mail` papers:
  // 0705.1240, 1005.3784, 0805.1001; OXIDIZED_DESIGN_DIVERGENCES #944), the italic in a group: Perl's
  // `\it Correspondence to \/` (aa_support.sty.ltxml:118) left the name's `\it` on the address and on every frontmatter
  // item after it (the date, 2012.11607's names and affiliations) and lost the colon the class prints. The space after
  // it is the print code's, not the name's (`\mailname\ \ignorespaces\@mail`): `\mail`'s `name={\mailname\ }` below.
  DefMacro!("\\mailname", "{\\it Correspondence to\\/}:");
  // Labelled as the paper's copy prints it (FIDELITY_CHARTER §4; OXIDIZED_DESIGN_DIVERGENCES #944): aa.cls v4.03-v7.0
  // print `\footnotetext[0]{\kern-\bibindent\mailname\ \ignorespaces\@mail}`, `\mailname` = `{\it Correspondence
  // to\/}:` (1005.3784's v7.0 :272, :466-468; 0805.1001's v6.1 :264, :457-459; 129 of 434 `\mail` papers); the later
  // copies only store it (`\newcommand*\mail[1]{\renewcommand*\aa@mail{#1}}`, 2007.14739's :965-966, which nothing
  // reads; 297 papers, 2012.11607, 2606.29508) and print neither the address nor a label, so the item has none. Read
  // off the copy's code, not its version; no copy shipped (1209.2606), labelled as Perl labels it
  // (aa_support.sty.ltxml:118-119), in aa.cls's text above.
  // (printed in the footnote, after the institutes under the names, whenever it is queued: its print zone the footer's,
  // `_zone=footer`, OXIDIZED_DESIGN_DIVERGENCES #954)
  if copy.as_deref().is_some_and(|text| !text.contains("\\mailname")) {
    DefMacro!("\\mail {}", "\\lx@add@address[name={},_zone=footer]{#1}");
  } else {
    DefMacro!("\\mail {}", "\\lx@add@address[name={\\mailname\\ },_zone=footer]{#1}");
  }
  DefMacro!("\\doi{}", "\\lx@add@pubnote[role=doi]{#1}");
  DefMacro!("\\DOI{}", "\\lx@add@pubnote[role=doi]{#1}");
  DefMacro!("\\received{}", "\\lx@add@date[role=received]{#1}");
  DefMacro!("\\accepted{}", "\\lx@add@date[role=accepted]{#1}");

  // \idline{vol}{page} — issue identification line; preserve as note.
  DefMacro!("\\idline{}{}", "\\lx@add@frontmatter{ltx:note}[role=idline]{#1, #2}");
  // \msnr{number} — manuscript number; preserve as note (author metadata).
  DefMacro!("\\msnr{}", "\\lx@add@frontmatter{ltx:note}[role=msnr]{#1}");
  def_macro_noop("\\institutename")?;
  def_macro_noop("\\hugehead")?;
  DefMacro!("\\AALogo", "Astronomy and Astrophysics");

  //======================================================================
  // Acknowledgements — Perl L132-140
  //======================================================================

  DefConstructor!("\\acknowledgements", "<ltx:acknowledgements name='#name'>",
    properties => { headed_by(T_CS!("\\acknowledgmentsname")) });
  // Perl "</ltx:acknowledgements>"; the end passes when a sectional unit closed it (OD #1275).
  DefConstructor!("\\endacknowledgements", sub[document, _whatsit, _props] {
    engine::latex_constructs::end_acknowledgements(document, "acknowledgements")?;
  });
  Let!("\\acknowledgement", "\\acknowledgements");
  Let!("\\endacknowledgement", "\\endacknowledgements");
  // ltx:acknowledgements Tag (autoClose + inlist=toc) is global — set in
  // latex_constructs.rs (arXiv-fork 23771504 removed the binding-local copies).
  DefMacro!("\\acknowledgmentsname", "Acknowledgements");
  DefMacro!("\\ackname", "Acknowledgements");

  //======================================================================
  // Theorem environments — Perl L142-155
  //======================================================================

  // aa.cls's own `{theorem}` (every version; 2509.20613's v9.1 :1556
  // `\newtheorem{theorem}{Theorem}{\bfseries}{\itshape}`), the counter the others share: Perl's list
  // (aa_support.sty.ltxml:141-153) lacks it, so `\begin{theorem}` was undefined (1601.05309, 1805.03673, 2304.08489,
  // 2509.20613, 2509.25347; KNOWN_PERL_ERRORS #740).
  RawTeX!("\\@ifundefined{theorem}{\\newtheorem{theorem}{Theorem}}{}");
  RawTeX!("\\newtheorem*{proof}{Proof}");
  RawTeX!("\\@ifundefined{corollary}{\\newtheorem{corollary}[theorem]{Corollary}}{}");
  RawTeX!("\\@ifundefined{definition}{\\newtheorem{definition}[theorem]{Definition}}{}");
  RawTeX!("\\@ifundefined{example}{\\newtheorem{example}[theorem]{Example}}{}");
  RawTeX!("\\@ifundefined{exercise}{\\newtheorem{exercise}[theorem]{Exercise}}{}");
  RawTeX!("\\@ifundefined{lemma}{\\newtheorem{lemma}[theorem]{Lemma}}{}");
  RawTeX!("\\@ifundefined{note}{\\newtheorem{note}[theorem]{Note}}{}");
  RawTeX!("\\@ifundefined{problem}{\\newtheorem{problem}[theorem]{Problem}}{}");
  RawTeX!("\\@ifundefined{proposition}{\\newtheorem{proposition}[theorem]{Proposition}}{}");
  RawTeX!("\\@ifundefined{question}{\\newtheorem{question}[theorem]{Question}}{}");
  RawTeX!("\\@ifundefined{remark}{\\newtheorem{remark}[theorem]{Remark}}{}");
  RawTeX!("\\@ifundefined{solution}{\\newtheorem{solution}[theorem]{Solution}}{}");

  DefMacro!("\\noteaddname", "Note added in proof");
  // internal_vertical mode so the "note added in proof" body
  // (typically multi-paragraph prose) doesn't trip mode mismatch.
  DefEnvironment!("{noteadd}", "<ltx:note>#body</ltx:note>",
    mode => "internal_vertical");

  // \thesaurus — undocumented, ignorable — Perl L161
  def_macro_noop("\\thesaurus{}")?;

  //======================================================================
  // Equations — allow $ within equation env — Perl L164-200
  //======================================================================

  // Perl aa_support.sty.ltxml L164-200 redefines {equation} and {equation*}
  // to `Let(T_MATH, '\lx@dollar@in@mathmode')` — making a literal `$`
  // inside the equation body a no-op instead of closing display math. A&A
  // papers commonly use the idiom `… \text ~ $\rm text$` to mix roman
  // inline in equations, which would otherwise emit
  //   Error:expected:$ Missing $ closing display math.
  // for every occurrence (arxiv 0704.3480, 0707.0739, 0803.0466, 1103.2925
  // — all {aa} papers with inline `$` inside display math).
  //
  // We re-DefEnvironment here with the same template as the base in
  // engine::latex_constructs, but adding the Let in before_digest. The
  // original is `locked => true`, but re-DefEnvironment inside the
  // aa_support load path replaces it before any document body runs.
  use crate::engine::latex_constructs::{
    after_equation, before_equation, clear_carried_label, prepare_equation_counter, prepare_latex_equation_counter,
  };
  // (as the kernel's, they empty amsmath's `\df@label`, `\mathdisplay` amsmath.sty:2800: a label an `{align*}`
  // left waits no further; witness 1408.4895, aadmbook taking the aa binding)
  DefEnvironment!(
    "{equation}",
    "<ltx:equation xml:id='#id'>#tags<ltx:Math mode='display'><ltx:XMath>#body</ltx:XMath></ltx:Math></ltx:equation>",
    mode => "display_math",
    before_digest => {
      // LaTeX's numbering: a `\nonumber` removes the number only where amsmath is loaded (OXIDIZED_DESIGN_DIVERGENCES #865;
      // 1712.01010's shipped aa.cls loads amsmath, so its `\nonumber`s still remove the number).
      prepare_latex_equation_counter();
      before_equation()?;
      Let!(T_MATH!(), "\\lx@dollar@in@mathmode");
    },
    after_digest_body => sub[whatsit] {
      after_equation(Some(whatsit))?;
    },
    after_construct => sub[_document, _whatsit] { clear_carried_label(); },
    locked => true);
  DefEnvironment!(
    "{equation*}",
    "<ltx:equation xml:id='#id'>#tags<ltx:Math mode='display'><ltx:XMath>#body</ltx:XMath></ltx:Math></ltx:equation>",
    mode => "display_math",
    before_digest => {
      prepare_equation_counter(stored_map!("preset" => true));
      before_equation()?;
      Let!(T_MATH!(), "\\lx@dollar@in@mathmode");
    },
    after_digest_body => sub[whatsit] {
      after_equation(Some(whatsit))?;
    },
    after_construct => sub[_document, _whatsit] { clear_carried_label(); },
    locked => true);

  //======================================================================
  // Figures — Perl L202-218
  //======================================================================

  def_macro_noop("\\sidecaption")?;
  def_macro_noop("\\resetsubfig{}")?;
  def_macro_noop("\\subfigures")?;

  //======================================================================
  // Tables — Perl L220-231
  //======================================================================

  // Perl: DefMacro('\longtab{}', '') with comment "just let it do the table
  // contents as usual." Usage: `\longtab{N}{table-body}` — Perl drops the {N},
  // the body flows through as normal tokens; here N is the number. aa.cls:1430
  // `\Newassociation{longtab}{Longtab}{\jobname}` (answers.sty) makes `{longtab}`
  // an environment as well, which files the tables away and reads them back at
  // the document's end; there the one-argument `\longtab` took the `\begin` of
  // the `{longtable}` inside as its argument (1611.08428; Perl the same). The
  // environment is a plain wrapper here (the tables stay where they are), told
  // apart from the command by `\@currenvir`, which `\begin{longtab}` sets before
  // it calls `\longtab` (latex.ltx:15371-15377). No DefEnvironment: it trips the
  // mode-switch on `\end{...}` matching. Guard:
  // `perfect_kernel_batch65::aa_longtab_environment_wraps_its_longtable`.
  // aa.cls v9.1 (2016) :1280-1286 takes `\newcommand\longtab[2][]` — `[opt]{body}`, the body set at the document's end
  // (`\aalongfloat`) — where v6.1 and v7.0's first argument is the table's number (`is_float_number`), which sets the
  // counter before the table and after it (v7.0 :962-963); any other is the body, set here. Gobbling it lost the whole
  // table (1811.02197's three `\longtab{\begin{landscape}…}` tables, their `\label`s dangling). Guard:
  // `perfect_kernel_batch80a::aa_v9_longtab_keeps_its_body`.
  // Every form sets the table in one column. v5-v7's `\longtab{N}{…}` in place, `\onecolumn#2\twocolumn` (aa.cls v7.0
  // :962-963, 1402.5526's copy), so a `onecolumn` document reads two columns after it. The class defers v8.1's
  // `{longtab}` (`{Longtab}`, 1403.1122's :1406-1414) to `\end{thebibliography}` (`\Finlongtab`, :1812) and v9.1's
  // `\longtab[…]{…}` (`\aalongfloat`, 2509.20613's :1280-1299) to the document's end; set here in place, they put back
  // the columns they found (`\lx@aa@deferred@begin`): the column flag longtable's check reads, and the panel page (OD
  // #1197). A copy of v9 or later (its `\fileversion`; v9.0-v9.4 define `\longtab[2][]`, v8.x none, 40 sampled copies
  // of each) reads a number as v9.1 does, as the deferred table's whole body: it reserves the number, and the `{…}`
  // after it is set in place, as any group (pdflatex errs on its longtable in two columns; 1702.01996, 1903.06458).
  // Under TL ≥ 2020 pdflatex sets v8.x's deferred tables at `\end{thebibliography}` (a paper without one loses them)
  // and v9.4's at `\enddocument`, but drops v9.0-v9.1's: their `\enddocument` (2509.20613's :1318-1320) runs the legacy
  // `\@enddocumenthook`, which `\AtEndDocument` no longer fills. The binding keeps every table, content first.
  let v9_copy = copy
    .as_deref()
    .and_then(|text| class_code_argument(text, "\\def\\fileversion"))
    .and_then(|version| version.trim().split('.').next()?.parse::<u32>().ok())
    .is_some_and(|major| major >= 9);
  // (91 copies read: all of v6.1 and v7.0 have `\longtab#1#2`, none of v5.0 to v6.0 any of these commands)
  let form = match copy.as_deref() {
    Some(text) if text.contains("\\longtab#1#2") => "v7",
    Some(_) if v9_copy => "v9",
    Some(text) if text.contains("\\onltab") => "v8",
    _ => "",
  };
  AssignValue!(FLOAT_NUMBER_FORM => form, Some(Scope::Global));
  if v9_copy {
    RawTeX!(r"\def\lx@aa@longtab@number#1{\stepcounter{table}}");
  } else {
    // (`\onecolumn` sets `\col@number` to 1, latex.ltx:20436, which a longtable in `multicols` reads)
    RawTeX!(r"\long\def\lx@aa@longtab@number#1#2{\setcounter{table}{#1}\addtocounter{table}{-1}%
  \onecolumn{\col@number\@ne#2}\twocolumn\setcounter{table}{#1}}");
  }
  RawTeX!(r"\def\lx@aa@deferred@begin{\xdef\lx@aa@deferred@flag{\global
  \if@twocolumn\noexpand\@twocolumntrue\else\noexpand\@twocolumnfalse\fi}\lx@panel@page@push@onecolumn\onecolumn}
\def\lx@aa@deferred@end{\par\lx@aa@deferred@flag\lx@panel@page@pop}");
  DefMacro!("\\longtab", sub[_args] {
    if Expand!(T_CS!("\\@currenvir")).to_string() == "longtab" {
      return Ok(Tokens!(T_CS!("\\lx@aa@deferred@begin"), T_CS!("\\col@number"), T_CS!("\\@ne")));
    }
    let optional = read_optional(None)?;
    let first = read_arg(ExpansionLevel::Off)?;
    if optional.is_none() && is_float_number(&first)? {
      return Ok(Invocation!(T_CS!("\\lx@aa@longtab@number"), vec![Some(first)]));
    }
    // The class runs the body at the document's end, so its declarations never reach the text after it: a group here
    // (1811.02197). The column restore stays outside it, as the environment's (`\lx@aa@deferred@end`).
    // There it stands outside a `multicols` around the command too: one column for longtable's check (2111.06519).
    let mut tokens = vec![T_CS!("\\lx@aa@deferred@begin"), T_CS!("\\begingroup"), T_CS!("\\col@number"), T_CS!("\\@ne")];
    tokens.extend(first.unlist());
    tokens.extend([T_CS!("\\endgroup"), T_CS!("\\lx@aa@deferred@end")]);
    Ok(Tokens::new(tokens))
  });
  DefMacro!("\\endlongtab", "\\lx@aa@deferred@end");
  Let!("\\tablefoot", "\\footnote");
  // aa.cls (v9.1, 2211.06931's copy) :1672-1681 sets the mark in text, `\hbox{\@textsuperscript{\normalfont
  // \itshape\ignorespaces#1}}` (`\tablefoottext` adds parentheses around it): the mark is the author's text, so
  // `\tablefootmark{$^\dag$}` is a dagger. Perl's `[$#1$]` (aa_support.sty.ltxml:229-230) closed the author's math
  // at once and set the `^` in text (2211.06931 2507.11600 2012.11559 2404.06316 2104.06278; KNOWN_PERL_ERRORS
  // #871). The note's own superscripted tag carries the mark, as with any `\footnotemark[…]`, and both commands give
  // it the same text, so a `\tablefoottext` still pairs with its `\tablefootmark`s by `mark` (the parentheses are
  // presentation of the note text, left out). The doubled braces survive the optional argument's own brace
  // stripping, so the mark's `\itshape` stays in the mark.
  // Guard: `perfect_kernel_batch68y::aa_tablefootmark_sets_the_mark_in_text`.
  DefMacro!("\\tablefootmark{}", "\\footnotemark[{{\\normalfont\\itshape\\ignorespaces#1}}]");
  // `\tablefoottext` prints its text where it stands. Braced, that is a note; without braces its "text" is the next
  // token (`\tablefoottext{a}$0.46$` in a cell, 2006.02812), so the mark is printed and the line goes on after it.
  DefMacro!("\\tablefoottext{}", sub[(mark)] {
    let next = read_non_space()?;
    let braced = next.as_ref().is_some_and(|t| t.get_catcode() == Catcode::BEGIN);
    if let Some(token) = next {
      unread_one(token);
    }
    let form = if braced { T_CS!("\\lx@aa@tablefoottext") } else { T_CS!("\\lx@aa@tablefoottext@mark") };
    Tokens!(form, T_BEGIN!(), mark, T_END!())
  });
  DefMacro!("\\lx@aa@tablefoottext{}{}",
    "\\footnotetext[{{\\normalfont\\itshape\\ignorespaces#1}}]{#2}");
  DefMacro!("\\lx@aa@tablefoottext@mark{}",
    "\\hbox{\\@textsuperscript{\\normalfont({\\itshape\\ignorespaces#1})}}~\\ignorespaces ");
  DefMacro!("\\tablefont", "\\small");
  // NOTE: do NOT define `\tablenote` here. aa.cls does NOT provide it (its
  // table-footnote command is `\tablefoot`, above) — A&A papers that want
  // `\tablenote` `\newcommand` it THEMSELVES (and `\newcommand` would error in
  // real LaTeX if aa.cls already defined it). Perl ships no `\tablenote` in its
  // aa binding either. Our earlier 2-arg `\tablenote{}{}`→`\footnote{#2}` (a
  // cross-class copy from aipproc/elsart/revtex, where `\tablenote` IS a 2-arg
  // `{label}{text}` command) PRE-defined it, so the paper's 1-arg
  // `\newcommand{\tablenote}[1]{...}` became a no-op and the spurious 2nd arg
  // greedily ate the following `\end{table*}`'s `\end`, opening a stray
  // `\footnote`/`\lx@note` (internal_vertical) whose mode-frame then collided
  // with the float's `\endgroup`. Witness arXiv:2007.00572 (`\documentclass{aa}`
  // + `\tablenote{\\ …}` inside `table*`): Perl 0 err, Rust 2. Let the document
  // define `\tablenote` itself, matching Perl.
  DefMacro!("\\tablecaption{}", "\\caption{#1}");

  //======================================================================
  // Typography — Perl L238-323
  //======================================================================

  // Perl (PR #2767): add missing \mdash definition
  DefConstructor!("\\mdash", "\u{2014}");
  DefMacro!("\\vec{}", "\\ensuremath{\\mathbf{#1}}");
  DefMacro!("\\tens{}", "\\ensuremath{\\mathsf{#1}}");

  // Perl aa_support.sty.ltxml L241/L243: expose the internal \@vec and
  // \@tens DefMath entries that Perl's \vec / \tens would otherwise
  // forward to (`\vec → \ensuremath{\@vec{#1}}`). Rust short-circuits via
  // `\mathbf` / `\mathsf` above, but author code that writes `\@vec{}`
  // or `\@tens{}` directly (or third-party bindings that Let-alias to
  // them) hit undefined-CS without these. Add as additive DefMaths; the
  // `\vec`/`\tens` entry points above keep their current output shape.
  DefMath!("\\@vec{}",  "#1",            role => "ID", font => { forcebold => true });
  DefMath!("\\@tens{}", "\\mathsf{#1}",  role => "ID");

  // \ion{symbol}{ionization} — Perl L247. aa.cls makes it robust (v6.1 :639, v9.1 :1729 `\DeclareRobustCommand
  // {\ion}[2]`), so a cell starting with it is not expanded by the alignment's look for `\omit`/`\noalign` (e-TeX
  // §785 stops at a protected macro): Perl's plain macro was expanded there, read the cell's `&` as its second
  // argument and stranded it (0801.2767 `& \ion{H$\delta$}& 24.0`; KNOWN_PERL_ERRORS #872, the look-ahead #880).
  // Guard: `perfect_kernel_batch68y::aa_ion_is_robust_at_a_cell_head`.
  DefMacro!("\\ion{}{}", "{#1 \\textsc{#2}}", protected => true);

  // \element — Perl aa_support.sty.ltxml L250:
  //   DefMacro('\element[][][][]{}', '\ensuremath{\@element[#1][#2][#3][#4]{\mathrm{#5}}}')
  // signature is FOUR optional + ONE mandatory (charge/nucleons/protons/neutrons/symbol).
  // Prior Rust port `\element{}{}` (two mandatory) caused `\element{O}/...`
  // to greedily consume `/` as #2, leaving `$` unbalanced and producing
  // `Attempt to end mode 'math' in 'math'` on multiline math like
  // `$\element{O}/\element{C}\approx \element{C}/\element{He}$`
  // (e.g. astro-ph0605551). Fix matches Perl: optional bracket args plus
  // single mandatory symbol. The body simplification (drop `\@element`
  // Constructor) is intentional — the chemical-element XMArg wrapper is
  // not used for math-parser disambiguation.
  DefMacro!("\\element[][][][]{}", "\\ensuremath{{}^{#2}\\mathrm{#5}}");
  // Perl aa_support.sty.ltxml does NOT define \isotope (only \element). User
  // papers (e.g. 2011.10587) provide their own `\newcommand\isotope[2]{...}`
  // which our pre-definition would silently shadow, producing a math-mode
  // arg-consumption cascade. Stay Perl-faithful: don't define \isotope here.

  // Symbols — Perl L271-276
  DefPrimitive!("\\sun", "\u{2609}");
  DefPrimitive!("\\diameter", "\u{2300}");
  DefPrimitive!("\\degr", "\u{00B0}");
  DefPrimitive!("\\arcmin", "\u{2032}");
  DefPrimitive!("\\arcsec", "\u{2033}");

  // Relational operators — Perl L278-292
  DefMath!("\\la", "\u{2272}", role => "RELOP", meaning => "less-than-or-similar-to");
  DefMath!("\\ga", "\u{2273}", role => "RELOP", meaning => "greater-than-or-similar-to");
  DefMath!("\\cor", "\u{2258}", role => "RELOP", meaning => "corresponds-to");
  DefMath!("\\sol", "\u{2A9D}", role => "RELOP", meaning => "similar-to-or-less-than");
  DefMath!("\\sog", "\u{2A9E}", role => "RELOP", meaning => "similar-to-or-greater-than");
  DefMath!("\\lse", "\u{2A8D}", role => "RELOP", meaning => "less-than-or-similar-to-or-equal");
  DefMath!("\\gse", "\u{2A8E}", role => "RELOP", meaning => "greater-than-or-similar-to-or-equal");
  DefMath!("\\leogr", "\u{2276}", role => "RELOP", meaning => "less-than-or-greater-than");
  DefMath!("\\grole", "\u{2277}", role => "RELOP", meaning => "greater-than-or-less-than");
  DefMath!("\\loa", "\u{2A85}", role => "RELOP", meaning => "less-than-or-approximately-equals");
  DefMath!("\\goa", "\u{2A86}", role => "RELOP", meaning => "greater-than-or-approximately-equals");
  DefMath!("\\lid", "\u{2266}", role => "RELOP", meaning => "less-than-or-equals");
  DefMath!("\\gid", "\u{2267}", role => "RELOP", meaning => "greater-than-or-equals");
  DefMath!("\\getsto", "\u{21C6}", role => "ARROW");

  // Fractional degrees/hours via aas@@fstack constructor — Perl L296-312
  // Ports aas_support.sty.ltxml's \aas@@fstack (semantic XMApp POSTFIX form)
  // `$.\!\!^{#1}$` (aastex701.cls:8237): the symbol is a superscript, of its size (astro-ph0406112); Perl reads `{}`.
  DefConstructor!("\\aas@@fstack InScriptStyle",
    "<ltx:XMApp role='POSTFIX'><ltx:XMTok role='SUPERSCRIPTOP' scriptpos='#scriptpos'/><ltx:XMTok>.</ltx:XMTok><ltx:XMWrap>#1</ltx:XMWrap></ltx:XMApp>",
    mode => "math", bounded => true,
    properties => sub[_args] {
      let script_level = lookup_int("script_level");
      Ok(stored_map!("scriptpos" => s!("mid{}", script_level)))
    });
  DefMacro!("\\aas@fstack{}", "\\ensuremath{\\aas@@fstack{#1}}");
  DefMacro!("\\fd", "\\aas@fstack{d}");
  DefMacro!("\\fh", "\\aas@fstack{h}");
  DefMacro!("\\fm", "\\aas@fstack{m}");
  DefMacro!("\\fs", "\\aas@fstack{s}");
  // Perl aa_support.sty.ltxml L309-311: \fdg / \farcm / \farcs — additional
  // fractional-notation shortcuts (degree, arcminute, arcsecond) missing
  // from the Rust port. Add for astronomical-paper parity.
  DefMacro!("\\fdg", "\\aas@fstack{\\circ}");
  DefMacro!("\\farcm", "\\aas@fstack{\\prime}");
  DefMacro!("\\farcs", "\\aas@fstack{\\prime\\prime}");
  DefMacro!("\\fp", "\\aas@fstack{p}");
  DefMacro!("\\fdg", "\\aas@fstack{\\circ}");
  DefMacro!("\\farcm", "\\aas@fstack{\\prime}");
  DefMacro!("\\farcs", "\\aas@fstack{\\prime\\prime}");
  DefMacro!("\\udeg", "\\!^{\\circ}");
  DefMacro!("\\uarcmin", "\\!^{\\prime}");
  DefMacro!("\\uarcsec", "\\!^{\\prime\\prime}");

  // Perl L314-324: math small caps, QED square
  DefConstructor!("\\mathsc{}", "#1", bounded => true, require_math => true,
    font => { family => "smallcaps", series => "medium", shape => "upright" });
  // Sized as aa.cls's `\squareforqed` `\hbox{\rlap{$\sqcap$}$\sqcup$}` (a glyph box; v5.3/5.4 :805, v6.0 :893, v6.1
  // :905, v7.0 :914; v8+ define none, `\sq` is `\Box`), so a cell or `\mbox` holding only a direct `\squareforqed` is
  // not dropped as empty (Perl Alignment.pm:458-470). `\sq`/`\qed` are redefined below as plain characters (already
  // sized; Perl aa_support.sty.ltxml:321-324 keeps them `\squareforqed`, a pre-existing difference).
  DefConstructor!("\\squareforqed",
    "?#isMath(<ltx:XMTok role='PUNCT'>\u{220E}</ltx:XMTok>)(\u{220E})",
    properties => sub[_args] { Ok(engine::latex_constructs::hbox_qed_properties()) },
    sizer => sub[whatsit] { Ok(engine::latex_constructs::sqcup_qed_size(whatsit)) });
  Let!("\\sq", "\\squareforqed");
  Let!("\\qed", "\\squareforqed");

  // Blackboard bold — Perl L326-338
  DefPrimitive!("\\bbbc", "\u{2102}");
  DefPrimitive!("\\bbbf", "\u{1D53D}");
  DefPrimitive!("\\bbbh", "\u{210D}");
  DefPrimitive!("\\bbbk", "\u{1D542}");
  DefPrimitive!("\\bbbm", "\u{1D544}");
  DefPrimitive!("\\bbbn", "\u{2115}");
  DefPrimitive!("\\bbbone", "\u{1D7D9}");
  DefPrimitive!("\\bbbp", "\u{2119}");
  DefPrimitive!("\\bbbq", "\u{211A}");
  DefPrimitive!("\\bbbr", "\u{211D}");
  DefPrimitive!("\\bbbs", "\u{1D54A}");
  DefPrimitive!("\\bbbt", "\u{1D54B}");
  DefPrimitive!("\\bbbz", "\u{2124}");

  DefMacro!("\\sq", "\u{25A1}");
  DefMacro!("\\qed", "\u{220E}");

  //======================================================================
  // Object names — Perl L357-360. The name is text and starts the paragraph (as Perl's aas_support `\objectname`),
  // so `\object{M31} is` keeps its space (OXIDIZED_DESIGN_DIVERGENCES #1079).
  //======================================================================

  DefConstructor!("\\object Semiverbatim:typeset",
    "<ltx:text class='ltx_ast_objectname' _noautoclose='1'>#1</ltx:text>",
    enter_horizontal => true);
  def_macro_noop("\\listofobjects")?;
  DefMacro!("\\listobjectname", "List of Objects");

  //======================================================================
  // Extra stuff — Perl L364-398
  //======================================================================

  def_macro_noop("\\setitemindent{}")?;
  def_macro_noop("\\setitemitemindent{}")?;
  DefMacro!("\\andname", "and");
  DefMacro!("\\lastandname", ", and");
  // \AASection{title} — A&A old-style section header. Surpass Perl
  // gobble: route to standard \section{} so the title is rendered.
  DefMacro!("\\AASection{}", "\\section{#1}");
  def_macro_noop("\\Online")?;

  DefRegister!("\\aftertext" => Dimension::new(5 * 65536));
  DefRegister!("\\betweenumberspace" => Dimension::new(218453));  // 3.33pt
  DefRegister!("\\figcapgap" => Dimension::new(5 * 65536));
  DefRegister!("\\tabcapgap" => Dimension::new(10 * 65536));
  DefRegister!("\\instindent" => Dimension::new(0));
  // Perl L379-384: aa cls dimension registers
  DefRegister!("\\figgap" => Dimension!("1cc"));
  DefRegister!("\\headerboxheight" => Dimension!("143pt"));
  DefRegister!("\\headlineindent" => Dimension!("1.166cm"));
  DefRegister!("\\logodepth" => Dimension!("1.3cm"));

  def_macro_noop("\\leftlegendglue")?;
  def_macro_noop("\\capstrut")?;
  def_macro_noop("\\captionstyle")?;
  def_macro_noop("\\clearelargs")?;
  def_macro_noop("\\errorref")?;
  DefMacro!("\\floatcounterend", ".");
  DefMacro!("\\sectcounterend", ".");
  DefMacro!("\\floatlegendstyle", "\\bf");
  def_macro_noop("\\thisbottomragged")?;
  DefMacro!("\\ts", "\\thinspace");
  DefMacro!("\\fnmsep", "\\unskip$^,$");
  def_macro_noop("\\makeheadbox")?;
  DefMacro!("\\tnote{}", "\\footnote{#1}");
  DefMacro!("\\at", "@");
  def_macro_noop("\\citeyearpar{}")?;

  // Perl L348-349: \bib@field@default@adsurl — ADS URL in bibitem.
  // Verbatim arg lets % survive (A&A adsurls often contain %26 = &).
  // Previously unported.
  DefConstructor!("\\bib@field@default@adsurl Verbatim",
    "<ltx:bib-url href='#1'>ADS entry</ltx:bib-url>");

  // \eprint — Perl L353
  DefMacro!("\\eprint[]{}", "{\\tt\\if!#1!#2\\else#1:#2\\fi}");

  // {stopref} environment — Perl L466
  DefEnvironment!("{stopref}", "#body");

  //======================================================================
  // Journal shorthands — Perl L404-463
  //======================================================================

  DefMacro!("\\aj",       "AJ");
  DefMacro!("\\actaa",    "Acta Astron.");
  DefMacro!("\\araa",     "ARA\\&A");
  DefMacro!("\\apj",      "ApJ");
  DefMacro!("\\apjl",     "ApJ");
  DefMacro!("\\apjs",     "ApJS");
  DefMacro!("\\ao",       "Appl.~Opt.");
  DefMacro!("\\apss",     "Ap\\&SS");
  DefMacro!("\\aap",      "A\\&A");
  DefMacro!("\\aapr",     "A\\&A~Rev.");
  DefMacro!("\\aaps",     "A\\&AS");
  DefMacro!("\\azh",      "AZh");
  DefMacro!("\\baas",     "BAAS");
  DefMacro!("\\bac",      "Bull. astr. Inst. Czechosl.");
  DefMacro!("\\caa",      "Chinese Astron. Astrophys.");
  DefMacro!("\\cjaa",     "Chinese J. Astron. Astrophys.");
  DefMacro!("\\icarus",   "Icarus");
  DefMacro!("\\jcap",     "J. Cosmology Astropart. Phys.");
  DefMacro!("\\jrasc",    "JRASC");
  DefMacro!("\\mnras",    "MNRAS");
  DefMacro!("\\memras",   "MmRAS");
  DefMacro!("\\na",       "New A");
  DefMacro!("\\nar",      "New A Rev.");
  DefMacro!("\\pasa",     "PASA");
  DefMacro!("\\pra",      "Phys.~Rev.~A");
  DefMacro!("\\prb",      "Phys.~Rev.~B");
  DefMacro!("\\prc",      "Phys.~Rev.~C");
  DefMacro!("\\prd",      "Phys.~Rev.~D");
  DefMacro!("\\pre",      "Phys.~Rev.~E");
  DefMacro!("\\prl",      "Phys.~Rev.~Lett.");
  DefMacro!("\\pasp",     "PASP");
  DefMacro!("\\pasj",     "PASJ");
  DefMacro!("\\qjras",    "QJRAS");
  DefMacro!("\\rmxaa",    "Rev. Mexicana Astron. Astrofis.");
  DefMacro!("\\skytel",   "S\\&T");
  DefMacro!("\\solphys",  "Sol.~Phys.");
  DefMacro!("\\sovast",   "Sov.~Ast.");
  DefMacro!("\\ssr",      "Space~Sci.~Rev.");
  DefMacro!("\\zap",      "ZAp");
  DefMacro!("\\nat",      "Nature");
  DefMacro!("\\iaucirc",  "IAU~Circ.");
  DefMacro!("\\aplett",   "Astrophys.~Lett.");
  DefMacro!("\\apspr",    "Astrophys.~Space~Phys.~Res.");
  DefMacro!("\\bain",     "Bull.~Astron.~Inst.~Netherlands");
  DefMacro!("\\fcp",      "Fund.~Cosmic~Phys.");
  DefMacro!("\\gca",      "Geochim.~Cosmochim.~Acta.");
  DefMacro!("\\grl",      "Geochim.~Res.~Lett.");
  DefMacro!("\\jcp",      "J.~Chem.~Phys.");
  DefMacro!("\\jgr",      "J.~Geophys.~Res.");
  DefMacro!("\\jqsrt",    "J.~Quant.~Spec.~Radiat.~Transf.");
  DefMacro!("\\memsai",   "Mem.~Soc.~Astron.~Italiana");
  DefMacro!("\\nphysa",   "Nucl.~Phys.~A");
  DefMacro!("\\physrep",  "Phys.~Rep");
  DefMacro!("\\physscr",  "Phys.~Scr");
  DefMacro!("\\planss",   "Planet.~Space~Sci.");
  DefMacro!("\\procspie", "Proc.~SPIE");
  DefMacro!("\\lrr",      "Living Rev. Relativity");
  Let!("\\astap", "\\aap");
  Let!("\\apjlett", "\\apjl");
  Let!("\\apjsupp", "\\apjs");
  Let!("\\applopt", "\\ao");
});
