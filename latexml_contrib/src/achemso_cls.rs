//! Binding for achemso.cls (ACS chemistry journals), on OmniBus.
//!
//! achemso.cls is an article derivative for ACS journals. Its authorship commands (`\author`, `\affiliation`,
//! `\alsoaffiliation`, `\altaffiliation`, `\email`, `\phone`, `\fax`) give each author its pieces as the class
//! numbers them (OXIDIZED_DESIGN_DIVERGENCES #1065).
//!
//! achemso.cls loads xkeyval (:35), caption, float, graphicx, setspace and url (:309-315) and defines
//! `\SectionsOn`/`\SectionsOff` (:1091-1102), `\AbstractOn`/`\AbstractOff` (:1160-1169) and the TOC graphic's lengths
//! (:1266-1269); Perl has no binding. This binding loads xkeyval, caption, graphicx and url, and the section and
//! abstract switches are no-ops (the content is kept either way). A `\caption*` is caption's unnumbered caption, so the
//! figures after it keep their numbers (1804.04674). Witnesses 1710.02414, 2006.15922, 2112.07721, 2202.05883. Guard
//! `perfect_kernel_batch65k::achemso_section_abstract_switches`; the pnas-new half of the entry is in
//! `pnas_new_cls.rs`. (OD #548)
//!
//! The class's numbering (achemso.cls, TL 2025): each `\author` waits for the next number (`\@author@affil@<n>` =
//! `\acs@affil@cnt`+1, :336-345), so an `\affiliation` is every author's given since the counter last stepped, and its
//! text repeating an earlier one's is that number (`\acs@affil@ifdup`/`\acs@affil@swap`, :359-427). An `\affiliation`
//! right after another reaches no author: a new text is listed with a mark no name carries, a repeated one is nothing.
//! `\alsoaffiliation` adds a number to the last author (:428-467); a new one steps the counter, so it is also every
//! waiting author's. `\altaffiliation` is the last author's, a second one replacing the first (`\xdef`, :468-485);
//! `\email`, `\phone` and `\fax` are the last author's, a second one replacing the first (`\gdef`, :513-539), and an
//! author's phone and fax print only beside its e-mail (`\acs@number@list`, :971-1001); an identical repeat replaces
//! nothing (2203.15022 gives its `\email` twice; revACHEMSOb B1). They are `\@onlypreamble` (:346, :521, :530, :539):
//! in the body pdflatex errs and prints the text inline, and the binding attaches them at once (no Error raised; row R
//! ACHEMSO-BODY). One before any `\author` is the class's Warning and is dropped (:376-378). The `[short]` form is
//! stored in `\@affil@<n>` for `\acs@affil@list`, which nothing in the class calls: only the full text prints.
//!
//! `\author` is the API's per-author block (`\lx@add@authors@append`, as revtex's and amsart's), and the binding keeps
//! the class's numbering (`\acs@affil@ifdup`, `\acs@alsoaffil@find`, `\acs@altaffil@ifdup` as the class has them, and a
//! count of waiting authors) to hand each piece to the API with the authors it reaches:
//! `\lx@add@affiliation[annotate=new]` for the waiting authors (`annotate=<n>`, the last n, where one of them already
//! holds an `\alsoaffiliation`), `annotate=1` for an `\alsoaffiliation` of the last author (not a second copy of one it
//! has), and, at the next `\author` or `\begin{document}`, the last author's last `\altaffiliation`, `\email`, `\phone`
//! and `\fax` in that order (`\lx@add@altaffiliation`, `\lx@add@email`, `\lx@add@contact[role=phone]`, `[role=fax]`;
//! the order the PDF prints them after the affiliations, FIDELITY_CHARTER R8), a phone or fax only to an author with an
//! e-mail (revACHEMSO S2). Each piece is one contact per author, even where the PDF prints its mark twice (`Bob
//! Baker,†,†`). A piece no author holds at `\begin{document}` (an affiliation that reached no author and that no later
//! author repeats, a replaced `\altaffiliation`, once however many authors replaced it: revACHEMSO B1) is a detached
//! `ltx:note`, as the class lists it with a mark no name carries; a replaced `\email`, `\phone` or `\fax`, a phone or
//! fax of an author with no e-mail (which the class does not print), and a piece before any `\author` (the class's
//! Warning) are kept as detached notes (FIDELITY_CHARTER §2). The binding states only the class's rule; the engine
//! places the contacts and splits an `\email` list by the authors its addresses spell (the charter's ownership by
//! evidence; 2406.15944). Formerly every affiliation was a detached `ltx:note` (48 of 48 creators of the 3,000-paper
//! dev sample lost theirs); Perl has no binding (OmniBus).
//!
//! Open (row R ACHEMSO-CALLS): `annotate=1` is the last creator, so an `\alsoaffiliation` after an `\author` naming two
//! people (`\author{Ann Able and Bob Baker}`, one author of the class) reaches the last name only; no census paper has
//! the shape. Open (row R ACHEMSO-ORDER): a waiting author's pieces given before the next `\author` precede the
//! affiliation that reaches it after it (`\author{A}\altaffiliation{P}\author{B}\affiliation{X}`: A's "P" before "X"),
//! where the PDF lists X first (revACHEMSO q14): the API writes to the last author only. Witnesses 2605.10968,
//! 2306.05209 (affiliations detached before), 2107.00078, 2512.17659, 2510.00865 (an affiliation right after another),
//! 1910.14165 (a second `\altaffiliation`). Guards: the `fmmarks_achemso_*` rows of
//! `perfect_kernel_batchfmmarks::notes_are_marked_only_where_the_class_prints_marks` (and its `_red` twin),
//! `perfect_kernel_batchfmmarks::achemso_pieces_no_author_holds_are_unlinked_notes` (with
//! `fmmarks_achemso_replaced_altaffiliation_is_one_note`, `fmmarks_achemso_second_email_phone_fax_replace_the_first`);
//! `perfect_kernel_batch65m::file_arguments_are_not_typeset` (the e-mail repro's affiliation is its author's).
//! (OD #1065)
use latexml_package::{acknowledgements::headed_by, prelude::*};

LoadDefinitions!({
  LoadClass!("OmniBus");
  // achemso.cls:1036-1039 (`latex_constructs::reset_float_box` reads it)
  RawTeX!(r"\g@addto@macro\@floatboxreset\centering");
  // achemso.cls (TeX Live's) loads no amsmath: amsmath's commands for papers that use them unloaded, its "Old form"
  // error once the paper loads it; the paper's copy decides (`amsmath_sty::require_amsmath_beyond_original`,
  // KNOWN_PERL_ERRORS #993).
  amsmath_sty::require_amsmath_beyond_original(
    latexml_package::shipped_class::shipped_copy_loads("cls", "amsmath")?,
    &[],
  )?;
  RequirePackage!("amsthm");
  // Eager xcolor preload removed for Perl parity: it makes a later document
  // xcolor[table] load a no-op, so colortbl/array never load and array m{}/b{}
  // columns break (Unrecognized tabular template -> Extra alignment tab). The
  // document loads xcolor itself; color/definecolor stay via hyperref->color.
  // See ifacconf_cls.rs and SYNC_STATUS (eager-xcolor cluster).
  RequirePackage!("hyperref");
  // achemso.cls:1396-1398 `\RequirePackage[sort&compress,numbers,super]{natbib}` (`round` for a non-superscript
  // journal): a citation's numbers sorted and compressed ("1–3"; natbib_sty.rs, KNOWN_PERL_ERRORS #1072). The
  // numeric styles are not passed: the binding's citations stay as before.
  RequirePackage!("natbib", options => vec![s!("sort&compress")]);
  // achemso.cls:1423-1436: the class writes its style and ignores a document's `\bibliographystyle`.
  latexml_engine::aux_record::note_style("achemso");
  // achemso uses setspace internally; user papers also call
  // \singlespacing / \doublespacing in preambles. Witness 2503.21357.
  RequirePackage!("setspace");
  // achemso.cls L308: `\RequirePackage[margin=2.54cm]{geometry}` and L1306
  // calls `\geometry{...}` for its own layout. The real class (which Perl
  // raw-loads) thus has `\geometry` defined; our OmniBus stub must mirror
  // that so authors' preamble `\geometry{...}` resolves. Its load sets
  // the page; a communication's own (:1306) is not followed. Witness 2407.02650
  // (`\geometry{voffset=10pt,...}` → undefined without this; Perl: 0 errors).
  geometry_sty::set_page("margin=2.54cm")?;
  // achemso.cls:311 `\RequirePackage{...,float,...}` and :1022-1030 — the
  // class's own float types; without them `\begin{scheme}` is undefined and
  // its `\caption` cascades into "outside any known float" (achemso-demo;
  // Perl raw-loads the class). Guard:
  // `perfect_kernel_batch54::achemso_declares_its_scheme_floats`.
  RequirePackage!("float");
  // achemso.cls:35 xkeyval and :309-315 the rest of the class's package list, caption, graphicx and url: documents
  // use `\captionsetup`/`\captionof` without loading caption (witness 2202.05883).
  RequirePackage!("xkeyval");
  RequirePackage!("caption");
  RequirePackage!("graphicx");
  RequirePackage!("url");
  // achemso.cls:1413-1414 loads mciteplus when installed (`\mciteSubRef`).
  RequirePackage!("mciteplus");
  // achemso.cls:144-165 (its embedded notes2bib): `\bibnote[label]{text}` files
  // the text as a bibliography entry `Note-N` and cites it; the bibliography
  // is bibtex's, so the note is rendered here as a numbered note in place
  // (`\lx@note{bibnote}`), the mark/text halves as the footnote pair;
  // `\printbibnotes` is the .bbl step (achemso-demo). Guard:
  // `perfect_kernel_batch54::achemso_bibnote_is_a_numbered_note`.
  RawTeX!(
    r"\newcounter{bibnote}\def\thebibnote{Note-\the\value{bibnote}}
\newcommand*\bibnote[2][\thebibnote]{\stepcounter{bibnote}\lx@note{bibnote}[\thebibnote]{#2}}
\newcommand*\bibnotemark[1][\thebibnote]{\stepcounter{bibnote}\lx@notemark{bibnote}[\thebibnote]}
\newcommand*\bibnotetext[2][\thebibnote]{\lx@notetext{bibnote}[\thebibnote]{#2}}
\newcommand*\printbibnotes{}\def\bibnotetyperefname{note}\def\ext@bibnote{}"
  );
  RawTeX!(
    r"\newfloat{scheme}{htbp}{los}\floatname{scheme}{Scheme}
\newfloat{chart}{htbp}{loc}\floatname{chart}{Chart}
\newfloat{graph}{htbp}{loh}\floatname{graph}{Graph}
\newcommand*\schemename{Scheme}\newcommand*\chartname{Chart}\newcommand*\graphname{Graph}"
  );

  // achemso.cls:331-539, :921-1001: each piece goes to the authors the class numbers it for (OXIDIZED_DESIGN #1065).
  // Witnesses 2605.10968, 2306.05209, 2107.00078, 2512.17659, 2510.00865, 1910.14165.
  RawTeX!(
    r"\newcount\acs@author@cnt\newcount\acs@affil@cnt\newcount\lx@acs@waiting\def\lx@acs@last{}\newif\iflx@acs@held
\newcount\acs@affil@alt@cnt\def\lx@acs@alt{}\newcount\lx@acs@alt@n\newif\iflx@acs@body
\def\lx@acs@orphans{}\def\lx@acs@altorphans{}
\def\acs@affil@ifdup#1{\begingroup\def\@tempa{#1}\@tempswafalse\@tempcnta\z@\relax
  \acs@affil@ifdup@aux\if@tempswa\aftergroup\@firstoftwo\else\aftergroup\@secondoftwo\fi\endgroup}
\def\acs@affil@ifdup@aux{\advance\@tempcnta\@ne\relax
  \expandafter\expandafter\expandafter\def\expandafter\expandafter\expandafter\@tempb\expandafter\expandafter
    \expandafter{\csname @address@\@roman\@tempcnta\endcsname}%
  \ifx\@tempa\@tempb\expandafter\@tempswatrue\else\ifnum\@tempcnta<\acs@affil@cnt\relax
    \expandafter\expandafter\expandafter\acs@affil@ifdup@aux\fi\fi}
\def\acs@alsoaffil@find#1{\begingroup\def\@tempa{#1}\@tempcnta\z@\relax\acs@affil@ifdup@aux
  \expandafter\endgroup\expandafter\@tempcnta\the\@tempcnta\relax}
\def\lx@acs@number#1{\acs@affil@ifdup{#1}{\acs@alsoaffil@find{#1}\@tempswafalse}{%
  \global\advance\acs@affil@cnt\@ne\expandafter\gdef\csname @address@\@roman\acs@affil@cnt\endcsname{#1}%
  \@tempcnta\acs@affil@cnt\@tempswatrue}}
\def\lx@acs@add#1#2{\xdef\lx@acs@last{\lx@acs@last,\the\@tempcnta,}%
  \expandafter\gdef\csname lx@acs@given@\the\@tempcnta\endcsname{}%
  \edef\lx@acs@call{\noexpand\lx@add@affiliation[annotate=#1]}\lx@acs@call{#2}}
\def\lx@acs@waiting@add#1{\edef\lx@acs@call{\iflx@acs@held\the\lx@acs@waiting\else new\fi}%
  \global\lx@acs@waiting\z@\global\lx@acs@heldfalse\expandafter\lx@acs@add\expandafter{\lx@acs@call}{#1}}
\def\lx@acs@last@add#1{\edef\lx@acs@call{\noexpand\in@{,\the\@tempcnta,}{\lx@acs@last}}\lx@acs@call
  \ifin@\else\ifnum\lx@acs@waiting>\z@\global\lx@acs@heldtrue\fi\lx@acs@add{1}{#1}\fi}
\def\lx@acs@noauthor#1#2#3{\ClassWarning{achemso}{#1 with no author}\@add@frontmatter{ltx:note}[role=#2]{#3}}
\def\lx@acs@affiliation#1{\ifnum\acs@author@cnt>\z@\lx@acs@number{#1}%
    \ifnum\lx@acs@waiting>\z@\lx@acs@waiting@add{#1}\else\if@tempswa\iflx@acs@body\lx@acs@note{#1}{affiliation}%
      \else\xdef\lx@acs@orphans{\lx@acs@orphans,\the\@tempcnta}\fi\fi\fi
  \else\lx@acs@noauthor{Affiliation}{affiliation}{#1}\fi}
\def\lx@acs@alsoaffiliation#1{\ifnum\acs@author@cnt>\z@\lx@acs@number{#1}%
    \let\lx@acs@reach\lx@acs@last@add\if@tempswa\ifnum\lx@acs@waiting>\z@\let\lx@acs@reach\lx@acs@waiting@add\fi\fi
    \lx@acs@reach{#1}%
  \else\lx@acs@noauthor{Affiliation}{affiliation}{#1}\fi}
\def\acs@altaffil@ifdup#1{\def\@tempa{#1}\@tempswafalse\@tempcnta\z@\relax
  \ifnum\acs@affil@alt@cnt>\z@\relax\expandafter\acs@altaffil@ifdup@aux\fi
  \if@tempswa\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi}
\def\acs@altaffil@ifdup@aux{\advance\@tempcnta\@ne\relax
  \expandafter\expandafter\expandafter\def\expandafter\expandafter\expandafter\@tempb\expandafter\expandafter
    \expandafter{\csname @altaffil@\@roman\@tempcnta\endcsname}%
  \ifx\@tempa\@tempb\expandafter\@tempswatrue\else\ifnum\@tempcnta<\acs@affil@alt@cnt\relax
    \expandafter\expandafter\expandafter\acs@altaffil@ifdup@aux\fi\fi}
\def\lx@acs@altaffiliation#1{\ifnum\acs@author@cnt>\z@
    \ifx\lx@acs@alt\@empty\else\xdef\lx@acs@altorphans{\lx@acs@altorphans,\the\lx@acs@alt@n}\fi
    \begingroup\acs@altaffil@ifdup{#1}{\global\lx@acs@alt@n\@tempcnta}{\global\advance\acs@affil@alt@cnt\@ne
      \expandafter\gdef\csname @altaffil@\@roman\acs@affil@alt@cnt\endcsname{#1}\global\lx@acs@alt@n\acs@affil@alt@cnt}%
    \endgroup
    \gdef\lx@acs@alt{#1}\iflx@acs@body\lx@acs@alt@flush\fi
  \else\lx@acs@noauthor{Affiliation}{altaffiliation}{#1}\fi}
\def\lx@acs@alt@flush{\ifx\lx@acs@alt\@empty\else\expandafter\gdef\csname lx@acs@altgiven@\the\lx@acs@alt@n\endcsname{}%
  \expandafter\lx@add@altaffiliation\expandafter{\lx@acs@alt}\global\let\lx@acs@alt\@empty\fi}
\def\lx@acs@note#1#2{\@add@frontmatter{ltx:note}[role=#2]{#1}}
\def\lx@acs@leftover#1#2#3#4{\@for\lx@acs@n:=#1\do{\ifx\lx@acs@n\@empty\else
  \expandafter\ifx\csname #2\lx@acs@n\endcsname\relax\@tempcnta\lx@acs@n\relax\expandafter\expandafter\expandafter
    \lx@acs@note\expandafter\expandafter\expandafter{\csname #3\@roman\@tempcnta\endcsname}{#4}%
    \expandafter\gdef\csname #2\lx@acs@n\endcsname{}\fi\fi}}
\def\lx@acs@email{}\def\lx@acs@phone{}\def\lx@acs@fax{}\def\lx@acs@dropped{}
\def\lx@acs@email@add{\lx@add@email}\def\lx@acs@phone@add{\lx@add@contact[role=phone,name={Phone:~}]}
\def\lx@acs@fax@add{\lx@add@contact[role=fax,name={Fax:~}]}
\def\lx@acs@drop#1#2{\expandafter\g@addto@macro\expandafter\lx@acs@dropped\expandafter{\expandafter
  \lx@acs@note\expandafter{#1}{#2}}}
\def\lx@acs@keep#1#2#3{\def\lx@acs@new{#3}\ifx#1\lx@acs@new\else\ifx#1\@empty\else\lx@acs@drop#1{#2}\fi\gdef#1{#3}\fi}
\def\lx@acs@put#1#2{\ifx#1\@empty\else\ifx\lx@acs@email\@empty\lx@acs@drop#1{#2}\else
  \expandafter\lx@acs@put@\csname lx@acs@#2@add\expandafter\endcsname\expandafter{#1}\fi\fi}
\def\lx@acs@put@#1#2{#1{#2}}
\def\lx@acs@contacts@flush{\lx@acs@put\lx@acs@email{email}\lx@acs@put\lx@acs@phone{phone}\lx@acs@put\lx@acs@fax{fax}%
  \global\let\lx@acs@email\@empty\global\let\lx@acs@phone\@empty\global\let\lx@acs@fax\@empty}
\AtBeginDocument{\lx@acs@alt@flush\lx@acs@contacts@flush\global\lx@acs@bodytrue
  \lx@acs@leftover\lx@acs@orphans{lx@acs@given@}{@address@}{affiliation}%
  \lx@acs@leftover\lx@acs@altorphans{lx@acs@altgiven@}{@altaffil@}{altaffiliation}%
  \lx@acs@dropped\global\let\lx@acs@dropped\@empty}
\def\lx@acs@contact#1#2#3{\ifnum\acs@author@cnt>\z@\iflx@acs@body\csname lx@acs@#2@add\endcsname{#3}\else
    \expandafter\lx@acs@keep\csname lx@acs@#2\endcsname{#2}{#3}\fi
  \else\lx@acs@noauthor{#1}{#2}{#3}\fi}"
  );
  DefMacro!(
    "\\author{}",
    "\\lx@acs@alt@flush\\lx@acs@contacts@flush\\global\\advance\\acs@author@cnt\\@ne\\global\\advance\\lx@acs@waiting\\@ne\\gdef\\lx@acs@last{}\\lx@add@authors@append{#1}"
  );
  DefMacro!("\\affiliation[]{}", "\\lx@acs@affiliation{#2}");
  DefMacro!("\\alsoaffiliation[]{}", "\\lx@acs@alsoaffiliation{#2}");
  DefMacro!("\\altaffiliation{}", "\\lx@acs@altaffiliation{#1}");
  // (labelled as the class lists them, `\MakeUppercase#1: `, :998; written at the author's end, :976-980)
  DefMacro!("\\phone{}", "\\lx@acs@contact{Phone number}{phone}{#1}");
  DefMacro!("\\fax{}", "\\lx@acs@contact{Fax number}{fax}{#1}");
  // `\email` stores the address for the author's footnote (`\@email@<n>`, :513-520): an address, read as the other
  // classes' are (`\lx@address@textfont`, revtex4_support_sty.rs), so `ranojoy_bose@apple.com` is no subscript
  // ("Script _ can only appear in math mode", 1803.03591; OXIDIZED_DESIGN #551). Guard
  // `perfect_kernel_batch65m::file_arguments_are_not_typeset`.
  DefMacro!(
    "\\email Semiverbatim:typeset",
    "\\lx@acs@contact{E-mail}{email}{\\lx@address@textfont{#1}}"
  );
  // achemso.cls:1115-1124: `suppinfo` is an environment that opens an unnumbered "Supporting Information Available"
  // section (`\acs@section*{\suppinfoname}`), not a one-argument frontmatter command — which took the `\begin` of
  // the environment's first list as its argument (2609.03387, 2609.10829).
  DefMacro!("\\suppinfoname", "Supporting Information Available");
  DefMacro!("\\suppinfo", "\\section*{\\suppinfoname}");
  DefMacro!("\\endsuppinfo", "");
  DefMacro!(
    "\\manuscript{}",
    "\\@add@frontmatter{ltx:note}[role=manuscript]{#1}"
  );
  DefMacro!(
    "\\abbreviations{}",
    "\\@add@frontmatter{ltx:note}[role=abbreviations]{#1}"
  );
  // \acsAuthorList — emit the author-list text inline (no frontmatter slot).
  DefMacro!("\\acsAuthorList{}", "#1");
  DefMacro!(
    "\\notetext{}",
    "\\@add@frontmatter{ltx:note}[role=notetext]{#1}"
  );
  // \acsSection — section opener with text becoming heading.
  DefMacro!("\\acsSection{}", "\\section*{#1}");

  // {tocentry} environment — the journal's table-of-contents graphic, which
  // does not belong in the body.
  //
  // It must NOT be suppressed with `\iffalse`…`\fi`. Conditional skipping
  // matches `\fi` by MEANING and expands nothing on the way (TeX's rule, and
  // ours — `skip_conditional_body` in `conditional.rs`), so an
  // `\end{tocentry}` whose macro *body* is `\fi` is invisible to it: the skip
  // ran to end of file and swallowed the rest of the paper, `\bibliography`
  // included. That one line cost 42 of the 342 residual papers in the
  // 2605+2606 bibliography-absence cohort their entire bibliography, and
  // showed up as `Error:expected:\fi \iffalse` pointing at EOF — which reads
  // like a source defect and is not one. Witnesses 2606.14933, 2605.00451,
  // 2606.00264; audit family F6.
  //
  // Perl never reaches this: it has no achemso binding at all and falls back
  // to OmniBus (`Warning:missing_file:achemso`), leaving `{tocentry}`
  // undefined. pdflatex of course renders these papers fine.
  //
  // Nor may the body simply be DIGESTED and dropped (`DefEnvironment!
  // ("{tocentry}", "")`): these graphics are TikZ/`\includegraphics` blocks
  // that error heavily out of context. Measured on the same cohort, that
  // turned three papers from "no bibliography" into no OUTPUT AT ALL —
  // 2606.08929, 2606.12056 and 2606.15422 went from 1 error to 513 and a
  // fatal (`\lxSVG@endscope`, `undefined:\@startsection`).
  //
  // So skip the body as RAW LINES, the way comment.sty's excluded
  // environments do (`comment_sty.rs`) — no digestion, no conditionals. The
  // `\end{tocentry}` is consumed as text, so it is deliberately left
  // undefined.
  DefConstructor!(T_CS!("\\begin{tocentry}"), None, None,
  after_digest => {
    // The rest of the `\begin{tocentry}` line — which may already carry the
    // matching `\end{tocentry}`, as the one-line form does.
    if let Some(first) = read_raw_line()
      && first.contains("\\end{tocentry}")
    {
      return Ok(Vec::new());
    }
    let mut nlines = 0;
    while let Some(line) = read_raw_line() {
      if line.contains("\\end{tocentry}") {
        break;
      }
      nlines += 1;
    }
    note_progress(&s!("[Skipped tocentry ({nlines} lines)]"));
    Ok(Vec::new())
  });

  // {acknowledgement} — ACS-spelt acknowledgement section.
  // achemso.cls:1112-1118; papers renew the word (1505.01689).
  DefMacro!("\\acknowledgementname", "Acknowledgement");
  DefEnvironment!(
    "{acknowledgement}",
    "<ltx:acknowledgements name='#name'>#body</ltx:acknowledgements>",
    properties => { headed_by(T_CS!("\\acknowledgementname")) }
  );

  // achemso.cls extras commonly hit in ACS papers. The class L1087 sets
  // a section-numbering policy via `\SectionNumbersOn` (preamble only);
  // HTML rendering inherits LaTeX's default numbering so the toggle is
  // a no-op. L294 `\providecommand{\latin}[1]{#1}` is an identity
  // wrapper for italicized Latin abbreviations. Witness 2312.12737.
  DefMacro!("\\SectionNumbersOn", None);
  DefMacro!("\\SectionNumbersOff", None);
  // achemso.cls:1091-1102 `\SectionsOff`/`\SectionsOn` and :1160-1169 `\AbstractOff`/`\AbstractOn` switch the
  // section headings and the abstract per manuscript type (preamble only); the content is kept either way, so
  // both are no-ops here. :1266-1269 the TOC graphic's box size, which documents set (`{tocentry}` is skipped).
  // Witnesses 1710.02414 (`\AbstractOn`), 2006.15922 and 2112.07721 (`\acs@tocentry@height`).
  DefMacro!("\\SectionsOn", None);
  DefMacro!("\\SectionsOff", None);
  DefMacro!("\\AbstractOn", None);
  DefMacro!("\\AbstractOff", None);
  RawTeX!(
    r"\newlength{\acs@tocentry@height}\newlength{\acs@tocentry@width}
\setlength{\acs@tocentry@height}{1.75in}\setlength{\acs@tocentry@width}{3.25in}"
  );
  DefMacro!("\\latin{}", "#1");
});
