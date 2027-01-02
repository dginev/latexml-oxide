//! OmniBus.cls — fallback class for documents with unknown document classes.
//! Port of LaTeXML/Package/OmniBus.cls.ltxml (312 lines).
//!
//! Defines common frontmatter commands, theorem environments, natbib autoloads,
//! and various compatibility macros encountered in real-world arxiv submissions.
//!
//! ## Beyond Perl's OmniBus: `\orcid`, `\lefttitle`, `\righttitle`
//!
//! Perl's `OmniBus.cls.ltxml` defines none of these, so each errs there and its content is dropped; pdflatex prints
//! them (the ORCID as a link, the running heads in the page headers). `\orcid[name]{id}` (pasj02
//! `\def\orcid#1{…ORCID: #1…}`) is `\lx@add@orcid`, a `<ltx:contact role="orcid">` with an `orcid.org` link (as
//! `latexml_contrib/src/koma_script.rs` sends scrartcl's `\titlehead` to the frontmatter); the running-head registers
//! `\lefttitle`/`\righttitle` (jfm `\lefttitle#1{\gdef\@lefttitle{#1}}`) and the journal year `\jyear{…}` are no-ops.
//! Variant spellings (`\aff`, a superscript marker in jfm, not an affiliation; `\contribution`, `\correspondence`,
//! `\data`, `\ack`, `\reportnumber`) stay unbound pending per-class review. Guard
//! `omnibus_captures_orcid_and_drops_running_heads`. Witness 2402.19043 (WDM: 5 authors, one shared `\institute`, no
//! `\inst`); must not regress: 2608.11332 (shared `\email` under `\inst{1}`), 2603.23669 (two-author-per-creator
//! dedup), 2606.00313 (`\thanks`-abuse affiliations); the trailing-creator normalization is the markup the ar5iv CSS
//! comment anticipates ("Ideally latexml's schema should evolve to handle this via differently organized markup").
//! (OD #160)
use latexml_core::definition::origin::{
  DefinitionOrigin, OriginGuard, ProvideOnlyGuard, provide_only, with_origin,
};

use crate::{acknowledgements::headed_by, prelude::*};

/// Push the digested body of a `{keyword}`/`{keywords}` env directly into
/// the `frontmatter` map under `ltx:classification[scheme=keywords]`, the
/// way Perl LaTeXML's after_digest_keywords does it
/// (OmniBus.cls.ltxml `sub after_digest_keywords`). Avoids the
/// raw_tex(`#body`) workaround that mistakenly tokenized `#` as PARAM
/// and dumped the literal text "#body" into the output element.
fn push_keyword_body_to_frontmatter(whatsit: &mut Whatsit) -> Result<Vec<Digested>> {
  use latexml_core::{BoxOps, common::store::Stored};
  if let Some(body) = whatsit.get_body()? {
    let mut attrs: rustc_hash::FxHashMap<String, String> = rustc_hash::FxHashMap::default();
    attrs.insert("scheme".to_string(), "keywords".to_string());
    attrs.insert(
      "name".to_string(),
      digest_text(Tokens!(T_CS!("\\lx@keywords@name")))?.to_attribute(),
    );
    let entry = document::tag::TagData {
      tag:     "ltx:classification".to_string(),
      attr:    attrs,
      content: vec![document::tag::TagContent::Box(body)],
    };
    with_value_mut("frontmatter", |val_opt| {
      if let Some(Stored::HashTagData(frnt)) = val_opt {
        frnt
          .entry("ltx:classification".to_string())
          .or_default()
          .push(entry);
      }
    });
  }
  Ok(Vec::new())
}

/// True when `arg` (trimmed) is one or more ASCII digits and nothing else — the
/// signal that a `\affil{n}` / `\affiliation{n}{…}` uses AGU's numbered
/// superscript-reference convention rather than authblk/AAS affiliation text.
fn is_all_ascii_digits(arg: &Tokens) -> bool {
  let s = arg.to_string();
  let s = s.trim();
  !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

/// An `\authors` list with each `\affil{…}` whose argument is numbers (`1`, `1,2`) written `\inst{…}`: the request
/// of those numbered affiliations, read as llncs's mark is (`\authors`, below).
fn numbered_affil_marks(list: Tokens) -> Tokens {
  let tokens = list.unlist();
  let mut out = Vec::with_capacity(tokens.len());
  let mut at = 0;
  while at < tokens.len() {
    let t = tokens[at];
    at += 1;
    if t == T_CS!("\\affil") {
      let open = at
        + tokens[at..]
          .iter()
          .take_while(|t| t.get_catcode() == Catcode::SPACE)
          .count();
      if tokens
        .get(open)
        .is_some_and(|t| t.get_catcode() == Catcode::BEGIN)
        && let Some(close) = tokens[open + 1..]
          .iter()
          .position(|t| t.get_catcode() == Catcode::END)
          .map(|end| open + 1 + end)
      {
        let text = Tokens::new(tokens[open + 1..close].to_vec()).to_string();
        let numbers = text.chars().any(|c| c.is_ascii_digit())
          && text
            .chars()
            .all(|c| c.is_ascii_digit() || c == ',' || c == ' ');
        if numbers {
          out.push(T_CS!("\\inst"));
          continue;
        }
      }
    }
    out.push(t);
  }
  Tokens::new(out)
}

/// OmniBus over the base class a stand-in binding loaded as its real file does (OXIDIZED_DESIGN_DIVERGENCES #736):
/// provide-only ([`ProvideOnlyGuard`], as `\documentstyle` loads it over a class, sect01.rs), so it adds the frontmatter
/// commands and environments the base class leaves undefined (`{keywords}`, `\email`, `\affiliation`, …) and replaces
/// none of the base class's. A binding that once loaded OmniBus as its base (ceurart, atlasdoc, lmcs, pnas-new,
/// czipreprint) keeps what OmniBus gave it where the real base class (scrartcl, amsart, extarticle) has nothing:
/// ceurart's `{keywords}`, OmniBus's `ltx:classification`, which a trial without it lost (-10 to -15 words a paper;
/// ceurart witnesses 2509.11496, 2608.23214).
pub fn provide_over_base_class() -> Result<()> {
  let _provide_only = ProvideOnlyGuard::new();
  load_class("OmniBus", Vec::new(), Tokens!())
}

#[rustfmt::skip]
LoadDefinitions!({
  // Perl L33: LoadClass('article'). Loaded provide-only (`\compat@loadpackages`), a class is loaded already, and
  // article's numbering and layout are not that class's (`\documentstyle[foobarx]{report}` numbers "1.1", not "1").
  // Loaded as the fallback the class loader chose for a class with no binding (`fallback_target`, `load_class`), not
  // as the base of a named binding (bmvc2k_cls.rs, wileynjd_cls.rs): an unknown class may have chapters, so it keeps
  // the kernel's `\chapter` (OXIDIZED_DESIGN #179 (c), `settle_chapter_after_class_load`) — from article's return on,
  // so the packages the class's dependency scan loads after it see it too.
  if lookup_string("fallback_target") == "OmniBus" {
    assign_value("OmniBus:fallback", true, Some(Scope::Global));
    // Its guesses yield to the document's own definitions, locked ones too (`state::install_definition`; BM Q3.12).
    assign_value("GUESSES_REDEFINABLE", true, Some(Scope::Global));
  }
  if !provide_only() {
    LoadClass!("article");
  }
  // What OmniBus itself defines is a guess about a class it does not know: a document's own `\newcommand` of
  // the name wins over it (`DefinitionOrigin::Fallback`, `is_definable_latex`; OXIDIZED_DESIGN_DIVERGENCES #408).
  let _fallback = OriginGuard::new(DefinitionOrigin::Fallback);
  // Perl L34: ProcessOptions();
  ProcessOptions!();

  // Perl L37-45: Various common packages. inst_support (`\inst`, `\institute`) and aas_macros (`\apj`, `\mnras`) are
  // conventions guessed for the class, so they load as part of the guess (`Fallback`, `input_definitions`): a
  // document's own `\newcommand{\inst}` replaces them (2603.21740, cas-sc: whose class defines no `\inst`). epsf and
  // graphicx are packages whose commands are their own: they keep a binding's standing, and a document's
  // `\providecommand{\includegraphics}` stays declined.
  RequirePackage!("inst_support");
  with_origin(DefinitionOrigin::Binding, || -> Result<()> {
    RequirePackage!("epsf");
    RequirePackage!("graphicx");
    Ok(())
  })?;
  RequirePackage!("aas_macros");

  // Perl L48-51: natbib autoloads — `DefAutoload($trigger, 'natbib.sty.ltxml')`
  // for every obvious natbib macro. Route through the canonical, loop-safe
  // `def_autoload` (the same primitive TeX.pool uses for `\mathbb`→amssymb):
  // it clears the trigger GLOBALLY *before* loading natbib, then hoists
  // natbib's freshly-installed defs to global and re-emits the CS so the
  // re-try resolves to natbib's real def, not back to this stub.
  //
  // The earlier hand-rolled version (require_package → re-emit, with no
  // clear) re-fired the stub on every re-emit because natbib's local def
  // did NOT shadow it through the locked class frame — fully re-loading
  // natbib each iteration until the wall-clock watchdog (witness:
  // sn-jnl.cls → OmniBus → frontmatter `\citeyear` / body `\citep` →
  // 60s+ digest hang; 2603.06884 and the broad sn-jnl/omnibus-fallback
  // cluster). Clearing *after* the load (the even-earlier attempt) wiped
  // natbib's fresh def → 1403.6801 undefined-`\citep` cascade. `def_autoload`
  // clears *before* the load, which is correct for both. Task #260.
  for trigger in [
    "\\citet", "\\citep", "\\citealt", "\\citealp", "\\citenum",
    "\\citeauthor", "\\citefullauthor", "\\citeyear", "\\citeyearpar",
    "\\citeauthoryear", "\\setcitestyle", "\\bibpunct",
  ] {
    def_autoload(trigger, "natbib")?;
  }

  // Beyond Perl (Perl autoloads natbib but never biblatex): the same treatment
  // for biblatex's two unambiguous document-level commands.
  //
  // A paper whose CLASS loads biblatex on its behalf never says
  // `\usepackage{biblatex}` itself, so when the class has no binding and lands
  // here, `\addbibresource` is undefined and the bibliography is lost outright.
  // `maybe_require_dependencies` does scan the shipped `.cls` text for
  // `\RequirePackage` names, but cannot resolve a name built from macros —
  // now-journal.cls L267 is
  // `\IfFileExists{now-\now@journalkey-biblatex.sty}{\RequirePackage{now-\now@journalkey-biblatex}}{\RequirePackage{now-biblatex}}`,
  // and under OmniBus that line never executes either. Witnesses 2605.01204
  // (`\documentclass[sip,biber]{now-journal}`) and 2605.30377.
  //
  // Only these two: both are biblatex-only, and neither overlaps the natbib
  // trigger list above, so a document cannot pull in both backends through
  // them.
  for trigger in ["\\addbibresource", "\\printbibliography"] {
    def_autoload(trigger, "biblatex")?;
  }

  // Perl L52-57: save original \bibitem; redefine to auto-load natbib if the
  // argument uses \protect\citeauthoryear.
  Let!("\\lx@OmniBus@saved@bibitem", "\\bibitem");
  DefPrimitive!("\\lx@late@usepackage Semiverbatim", sub[(pkg)] {
    // This fires from inside `\bibitem` processing — i.e. inside the
    // `thebibliography` group. Package definitions installed at that frame are
    // popped on `\end{thebibliography}`, so natbib's real `\citep`/`\citet`
    // would vanish and `\citep` reverts to its (still-installed, now
    // `*.sty_loaded`-true) `def_autoload` trigger; a later body `\citep` then
    // re-fires the trigger's already-loaded early-return, re-emits `\citep`, and
    // loops to the token limit. Mirror `def_autoload`: snapshot the calling
    // frame's meanings, load, then hoist natbib's freshly-installed defs to
    // GLOBAL so they survive the group pop (matching a top-level
    // `\usepackage{natbib}`). Witness: 2209.11799 (sn-jnl, `\citep` after a
    // `\citeauthoryear` `\bibitem`-triggered natbib load). The hoist takes natbib's
    // `\let\bibitem` too, though the list had armed `\bibitem` in that frame: popped,
    // the next list's `\bibitem` re-ran this hook forever (2006.04387; Perl loops too,
    // KNOWN_PERL_ERRORS #1367).
    let pre_keys = snapshot_top_frame_keys();
    require_package(&pkg.to_string(), RequireOptions::default())?;
    hoist_top_frame_package_load(pre_keys);
  });
  // It extends the class's `\bibitem` (delegates to the one saved above), so a provide-only load installs it too:
  // a class without natbib and `[\protect\citeauthoryear…]` labels got natbib loaded inside the first bibitem's tag
  // otherwise (cond-mat9808262, crckapb: "<ltx:tags> isn't allowed in <ltx:tag>").
  // With natbib loaded already (`\documentstyle[preprint]{aastex}`: our aastex binding loads it, an option it does not
  // know this class beside it) the saved one is natbib's: `\bibitem` again was this macro, without end (1210.1979).
  DefMacro!("\\bibitem",
    "\\@ifnext@n{[\\protect\\citeauthoryear}{\\@ifpackageloaded{natbib}{\\lx@OmniBus@saved@bibitem}{\\lx@late@usepackage{natbib}\\bibitem}}{\\lx@OmniBus@saved@bibitem}",
    extends => true);

  // Perl L58-60: frontmatter section environments. Perl's DefEnvironments box the body in restricted horizontal
  // mode, where a `$$` is two empty inline formulas (TeX_Math.pool.ltxml:65) and the formula ran as text ("Script _
  // can only appear in math mode": a display in an IMS abstract, imsart's `{frontmatter}`). The classes these stand
  // for define them as markers (book.cls:284-298 `\frontmatter`/`\mainmatter`/`\backmatter`, page numbering) or as
  // plain environments (elsarticle.cls:1303 `\newenvironment{frontmatter}{}{\maketitle}`, imsart.sty:1802
  // `\def\frontmatter`), so the body stays in the mode around it, where `$$` is display math (tex.web:21715). The
  // bare `\frontmatter` (book-style memo-l papers, 1102.3639) is the same no-op.
  Let!("\\frontmatter",    "\\@empty");
  Let!("\\endfrontmatter", "\\@empty");
  Let!("\\mainmatter",     "\\@empty");
  Let!("\\endmainmatter",  "\\@empty");
  Let!("\\backmatter",     "\\@empty");
  Let!("\\endbackmatter",  "\\@empty");
  // …and the flag book.cls declares with them (book.cls:53 `\newif\if@mainmatter \@mainmattertrue`), which a
  // package that finds `\mainmatter` defined expects: scrlayer.sty:102-110 warns "\mainmatter defined without
  // \if@mainmatter!" otherwise, as it did on the ceurart papers whose base class is scrartcl with OmniBus provided over
  // it (`provide_over_base_class`; 111 of the 112 of 2506+2509: 2509.11492, 2509.11496), where pdflatex, whose
  // scrartcl has no `\mainmatter`, is quiet. A class that declares the flag keeps its own.
  RawTeX!(r"\@ifundefined{if@mainmatter}{\newif\if@mainmatter\@mainmattertrue}{}");

  // Perl L62-63
  DefMacro!("\\shorttitle{}", "\\lx@add@toctitle{#1}");
  DefMacro!("\\subtitle{}",   "\\lx@add@subtitle{#1}");

  // Perl L65-76: ignored/running title/author variants
  def_macro_noop("\\shortauthor{}")?;
  DefRegister!("\\titlerunning",  Tokens!());
  DefRegister!("\\authorrunning", Tokens!());
  Let!("\\runningauthor", "\\authorrunning");
  Let!("\\runauthor",     "\\authorrunning");
  // Running title / short authors — author metadata; preserve.
  DefMacro!("\\runningtitle{}",
    "\\lx@add@toctitle{#1}");
  Let!("\\runninghead", "\\runningtitle");
  // Perl `OmniBus.cls.ltxml` L75: `DefMacro('\shortauthors{}', Tokens())` —
  // gobble (redundant running head). Match Perl; preserving it errored on a
  // literal `&` in the running head. See 0709.4236 and aas_support_sty.rs.
  def_macro_noop("\\shortauthors{}")?;

  // Beyond-Perl (OXIDIZED_DESIGN #160): journal-class frontmatter spellings
  // that Perl's OmniBus.cls.ltxml leaves undefined (→ Error). We add only the
  // subset whose semantics are class-consistent and verified against the
  // bundled classes; the ambiguous/variant ones (\aff — a superscript ref
  // marker in jfm, NOT affiliation; \contribution, \correspondence, \data,
  // \ack, \reportnumber) stay unhandled pending per-class output review
  // (SYNC_STATUS.md 2026-08-23). Upstream the same to OmniBus.cls.ltxml.
  //
  // \orcid — a stored ORCID id (pasj02 `\def\orcid#1{…ORCID: #1…}`); some
  // classes spell it `\orcid[name]{id}` (aas-style), so accept the leading
  // optional and route the id to the canonical helper. Witness 2606.00213.
  DefMacro!("\\orcid[]{}", "\\lx@add@orcid{#2}");
  // Running heads (jfm `\lefttitle#1{\gdef\@lefttitle{#1}}`, `\righttitle`) —
  // presentational, correctly dropped (not content). Witness 2606.00645.
  def_macro_noop("\\lefttitle{}")?;
  def_macro_noop("\\righttitle{}")?;

  // \authors{author list} — the plural byline macro used by journal classes
  // (AGU's agujournal2019, ametsoc, …) as an alternative to \author. It holds
  // ONE comma-separated list of authors, the last joined with "and", each name
  // trailed by an `\affil{n}` superscript that cross-references a numbered
  // `\affiliation{n}{text}` block (see \affil / \affiliation below): separate
  // creators (never one merged blob, never the old side-margin `<note role=authors>`
  // — arXiv/html_feedback #6901, witness 2608.15512). The list goes whole to the
  // reading (`\lx@add@author@split`, as llncs's `\author`, OD #984), which parts it
  // at its commas and " and ". Inside it an `\affil` of numbers (`\affil{1}`,
  // `\affil{1,2}`) is the request of those affiliations, as llncs's `\inst{n}` is,
  // and is read as that mark (`\inst`, which every author's content makes the
  // request, `\lx@author@withinst`): read as an affiliation call it gave the
  // reading an entry "1" and left the numbered blocks on a nameless creator, and
  // the old split made `\affil{1,2}` the affiliation text "1,2" (2003.03010,
  // 2103.05990, 2209.10103). Any other `\affil{text}` stays the affiliation it is.
  // Witnesses 1810.04324, 1903.07205, 2108.10255, 2604.17795 (agutexSI2019).
  DefMacro!("\\authors{}", sub[(list)] {
    Ok(Invocation!(T_CS!("\\lx@add@author@split"), vec![None, Some(numbered_affil_marks(list))]))
  });
  def_macro_noop("\\alignauthor")?;
  // \correspondingauthor{name/email} — common journal-class CS used
  // inside author lists (AAS / AGU / AMS / many journals). aas_support
  // routes it to ltx:contact[role=correspondent]. Provide the same in
  // OmniBus so unbound classes (e.g. ametsocV5) which use the CS
  // directly inside `\authors{...}` don't trip Error:undefined.
  // Witness 2110.11200 (ametsocV5 fallback to OmniBus).
  DefMacro!("\\correspondingauthor{}", "\\lx@add@contact[role=correspondent]{#1}");
  // \datastatement — ametsocV5.cls L992:
  // `\def\datastatement{\paragraph*{Data availability statement.}}`.
  // Used as a no-arg standalone heading marker. Witness 2203.02657.
  DefMacro!("\\datastatement", "\\paragraph*{Data availability statement.}");

  // Perl (PR #2767): email / speaker
  DefMacro!("\\email{}",     "\\lx@add@email{#1}");
  DefMacro!("\\emailaddr{}", "\\lx@add@email{#1}");
  // Perl PR #2767 has `\lx@add@email{#2}` here — `#2` is the trailing
  // OPTIONAL, so `\ead{user@example.org}` would emit an empty email and
  // drop the address. Upstream typo for `#1`; see KNOWN_PERL_ERRORS #29.
  DefMacro!("\\ead{}[]",     "\\lx@add@email{#1}");

  DefMacro!("\\emailname", "E-mail");
  DefMacro!("\\speaker{}", "\\lx@add@creator[role=speaker]{#1}");

  // Perl (PR #2767): affiliations, like from aas
  aas_support_sty::altaffil_markup()?;

  DefMacro!("\\address[]{}", "\\lx@add@address{#2}");
  Let!("\\affaddr", "\\address");
  // \affil / \affiliation carry two incompatible conventions across unknown
  // classes, so dispatch resiliently on the argument (OmniBus must "do the best
  // with the available information"):
  //   * an ALL-DIGITS argument is AGU's `agujournal2019` superscript reference —
  //     `\affil{1}` marks its author as belonging to affiliation 1, and
  //     `\affiliation{1}{text}` declares that numbered block. Route them through
  //     the same label/annotation pair as \altaffilmark/\altaffiltext (and
  //     llncs \inst/\institute), so the mark cross-references the block.
  //   * any other argument is the authblk / AAS convention where the argument IS
  //     the affiliation text — keep the original `\lx@add@affiliation` behavior.
  // Witness 2608.15512 (AGU) for the numbered path; authblk papers for the text
  // path. arXiv/html_feedback #6901.
  DefMacro!("\\affil{}", sub[(arg)] {
    if is_all_ascii_digits(&arg) {
      Ok(Invocation!(T_CS!("\\lx@omnibus@affil@ref"), vec![Some(arg)]))
    } else {
      Ok(Invocation!(T_CS!("\\lx@add@affiliation"), vec![None, Some(arg)]))
    }
  });
  DefMacro!("\\lx@omnibus@affil@ref{}",
    "\\lx@request@frontmatter@annotation[affiliation]{#1}");
  DefMacro!("\\affiliation{}", sub[(arg)] {
    if is_all_ascii_digits(&arg) {
      // AGU's `\affiliation{n}{text}` — a second brace group follows. Grab it via
      // \@ifnextchar\bgroup so a bare numeric `\affiliation{5}` (no text block)
      // still falls back to single-arg text rather than swallowing what follows.
      Ok(Invocation!(T_CS!("\\lx@omnibus@affiliation@numbered"), vec![Some(arg)]))
    } else {
      Ok(Invocation!(T_CS!("\\lx@add@affiliation"), vec![None, Some(arg)]))
    }
  });
  DefMacro!("\\lx@omnibus@affiliation@numbered{}",
    "\\@ifnextchar\\bgroup{\\lx@omnibus@affiliation@numbered@ii{#1}}{\\lx@add@affiliation{#1}}");
  DefMacro!("\\lx@omnibus@affiliation@numbered@ii{}{}",
    "\\lx@add@contact[role=affiliation,label={affiliation:#1}]{#2}");
  DefRegister!("\\affilskip" => Dimension::new(0));

  // Perl L104-123: misc name macros, mostly no-ops
  def_macro_identity("\\prefix{}")?;
  def_macro_identity("\\suffix{}")?;
  def_macro_identity("\\fnms{}")?;
  def_macro_identity("\\snm{}")?;
  def_macro_identity("\\inits{}")?;
  def_macro_identity("\\printaddresses{}")?;
  // \printead{email} — printed email address; preserve as contact.
  DefMacro!("\\printead{}",
    "\\lx@add@frontmatter{ltx:note}[role=email]{#1}");
  // Page numbers — author metadata; preserve as ltx:note.
  DefMacro!("\\firstpage{}",       "\\lx@add@frontmatter{ltx:note}[role=firstpage]{#1}");
  DefMacro!("\\lastpage{}",        "\\lx@add@frontmatter{ltx:note}[role=lastpage]{#1}");
  // \runauthor / \runtitle are running-header SHORT forms, layout-only and
  // redundant with \author/\title. Perl OmniBus.cls.ltxml L114-115 GOBBLES both
  // (`DefMacro('\runauthor{}', Tokens())`); preserving them digests the
  // running-head content and errors on author typos (stray `\` before a name →
  // undefined CS). Gobble to match Perl; \author/\title keep the real content.
  def_macro_noop("\\runauthor{}")?;
  def_macro_noop("\\runtitle{}")?;
  // \corref{label} — marker for corresponding author. Preserve as note.
  DefMacro!("\\corref{}",          "\\lx@add@frontmatter{ltx:note}[role=corref]{#1}");
  DefMacro!("\\listofauthors{}",   "\\lx@add@frontmatter{ltx:note}[role=listofauthors]{#1}");
  DefMacro!("\\indexauthor{}",     "\\lx@add@frontmatter{ltx:note}[role=indexauthor]{#1}");
  def_macro_noop("\\preface")?;
  def_macro_noop("\\thankstext")?;
  def_macro_noop("\\numberofauthors{}")?;
  // \equalcontrib / \equalcont are defined kernel-level in
  // latex_constructs.rs — needed for ALL classes (not only OmniBus
  // fallback) because aaai22.sty etc. ride on \documentclass{article}.
  // Springer Nature `sn-jnl.cls` style author-name and org-address parts
  // (cls L519-525, L599-606). The cls defines them as low-level `\def`s
  // wrapped in `\leavevmode\hbox{...}`, but our raw-class load path skips
  // class .cls files by default (INCLUDE_CLASSES=false unless rawclasses
  // option is passed), so the user's `\author{\fnm{First} \sur{Last}}` hits
  // undefined CS. Stub at OmniBus level as passthrough — for unknown
  // Springer-style classes that fall through to OmniBus, the author name
  // renders as plain text in <ltx:personname>. Doesn't affect papers
  // where the cls binding IS loaded (those override). Driver: 2403.18604,
  // 2110.04544, ~40 sn-jnl papers in canvas pool.
  def_macro_identity("\\fnm{}")?;      // first name
  DefMacro!("\\sur{}",   " #1");     // surname (cls inserts ~)
  def_macro_identity("\\spfx{}")?;      // surname prefix (e.g. "van")
  def_macro_identity("\\pfx{}")?;      // name prefix (e.g. "Dr.")
  def_macro_identity("\\sfx{}")?;      // name suffix
  def_macro_identity("\\tanm{}")?;      // title-as-name
  // `\dgr` (Springer sn-jnl "degree", 1-arg) CONFLICTS with the common
  // physics-paper convention `\newcommand{\dgr}{\dagger}` (0-arg). Defining
  // it eagerly here blocks the user's `\newcommand` (already-defined) so a
  // later `c_i^\dgr c_j` consumed the following `c` as `\dgr`'s argument →
  // `c_i^{c}_j` → spurious `Double subscript` (witness 1603.02507, ×23; Perl
  // rc=0 — Perl's OmniBus never defines `\dgr`). Defer to \AtBeginDocument
  // with \providecommand so a user preamble definition wins, while the
  // Springer `\author{… \dgr{…} …}` (expanded at \maketitle, after
  // begin-document) still gets the 1-arg fallback. The hook keeps its code as written
  // (latex.ltx `\AtBeginDocument`: no macro body around it), so one `#`.
  RawTeX!(r"\AtBeginDocument{\providecommand{\dgr}[1]{#1}}");
  def_macro_identity("\\orgdiv{}")?;
  def_macro_identity("\\orgname{}")?;
  def_macro_identity("\\orgaddress{}")?;
  def_macro_identity("\\street{}")?;
  def_macro_identity("\\postcode{}")?;
  def_macro_identity("\\city{}")?;
  def_macro_identity("\\country{}")?;
  // `\state` is a TeX 4-token `\count` register inside many classes (article
  // declares it as `\newcount` for some configurations). We do NOT stub it
  // here — overlapping with the kernel register would break papers that
  // expect the integer. The few sn-jnl papers using `\state{...}` for
  // address components will keep that error; all the OTHER fields above
  // are non-conflicting. Same caution for `\affil` — already overloaded
  // by amsart and other classes; leaving it to specific class bindings.
  def_macro_noop("\\bibcommenthead")?;
  // sn-jnl.cls L479 `\def\jyear#1{\gdef\@jyear{#1}}`, TL's cjs-rcs-article.cls L751 `\newcommand*\jyear[1]`: a required
  // argument, else `{2021}` is typed as a body paragraph (ar5iv 353: 2304.08167, 301: 2212.13695).
  def_macro_noop("\\jyear{}")?;
  DefMacro!("\\resumen{}",         "\\lx@add@abstract{#1}");
  DefMacro!("\\ion{}{}",           "{#1 \\textsc{#2}}");
  Let!("\\fulladdresses", "\\address");
  DefMacro!("\\smonth{}", "\\month=#1\\relax");
  DefMacro!("\\syear{}",  "\\year=#1\\relax");

  // Perl (PR #2767): keyword macros
  DefMacro!("\\keywords{}", "\\lx@add@keywords{#1}");
  DefMacro!("\\kword{}",    "\\lx@add@keywords{#1}");
  // Each `\kwd{<entry>}` adds to the entries before it (`\begin{keyword}\kwd{a}\kwd{b}\end{keyword}`: "a, b, "), as
  // the classes defining `\kwd` list them (imsart.sty:1566 of 1410.4462's copy, bmcart.cls:1560 of 1507.06515's).
  // Perl's re-added the keywords with only its own entry, `\lx@add@keywords` clearing them first
  // (Base_Utility.pool.ltxml:613-615), so the last entry was all that was kept (KNOWN_PERL_ERRORS #1196). Found on
  // 1401.3408's `myimsart`, which now has imsart's own markup (ims_support_sty.rs `vtex_keyword_markup`): no live corpus
  // paper reaches this `\kwd`. The list is the document's, never reset: the entries of every block are one `<keywords>`,
  // in order, each once (`\lx@add@keywords` replaces the element it re-adds; a reset per block would drop the blocks
  // before it).
  RawTeX!(r"\gdef\lx@omnibus@kwd@list{}");
  DefMacro!(
    "\\kwd[]{}",
    "\\g@addto@macro\\lx@omnibus@kwd@list{#2, }\\expandafter\\lx@add@keywords\\expandafter{\\lx@omnibus@kwd@list}"
  );

  // Perl L133-156: {keyword}, {keywords} as environments, plus auto-variants
  // via `\keywords` that can be used as a section-like bare macro.
  // Push the digested body directly into the frontmatter map under
  // `ltx:classification[scheme=keywords]`, matching Perl's
  // after_digest_keywords (OmniBus.cls.ltxml:after_digest_keywords)
  // which does `push(@{ $$frontmatter{'ltx:classification'} }, [tag, attrs, @LaTeXML::LIST])`.
  //
  // History: the previous Rust binding called
  //   stomach::raw_tex("\\lx@add@frontmatter{ltx:classification}[scheme=keywords]{#body}")
  // which silently misused `#body` (a Constructor template placeholder
  // only valid inside a DefConstructor template string) inside a
  // raw_tex literal. The `#` was tokenized as PARAM and reached the
  // stomach — emitting `Error:misdefined:#` and dumping the literal
  // string `#body` as the classification element's text content.
  // Witness: ifacconf-class papers (2305.08080, 2305.09991 — 84 wp4
  // entries with `Error:misdefined:#` first-errors).
  DefEnvironment!("{keyword}", "",
    after_digest_body => sub[whatsit] {
      push_keyword_body_to_frontmatter(whatsit)
    });
  DefEnvironment!("{keywords}", "",
    after_digest_body => sub[whatsit] {
      push_keyword_body_to_frontmatter(whatsit)
    });
  // Perl L143: Let('\lx@begin@keywords', '\keywords'); — saved before overload
  Let!("\\lx@begin@keywords", "\\keywords");
  // Perl OmniBus.cls.ltxml L154. We differ from Perl's
  // `\begin{keywords}#1\end{keywords}` path because our `{keywords}` env
  // currently emits <ltx:classification> inline (a content-model error in
  // contexts like <ltx:abstract>). Routing directly through
  // `\@add@frontmatter` matches Perl's net effect — its after_digest_keywords
  // pushes the body into `frontmatter`{ltx:classification} — without the
  // inline detour that confuses the schema.
  // NOTE: unlike Perl L154 we do NOT append `\let\endkeyword\relax
  // \let\endkeywords\relax` here. Those `\let`s exist in Perl to neutralise the
  // ENV ending after its `\begin{keywords}#1\end{keywords}` one-shot. We route
  // through `\@add@frontmatter` (no env opened, see comment above), so the
  // `\let`s are vestigial — and harmful: a later BARE `\keywords text` opens a
  // classification whose auto-close hook is `\maybe@end@keywords`→`\endkeywords`,
  // and a persisted `\endkeywords=\relax` made that close a no-op, so the
  // classification stayed open and the following `\section` nested inside it
  // ("ltx:section isn't allowed in ltx:classification"). This bites whenever a
  // braced `\keywords{}` precedes a bare one — e.g. `\category{a}{b}{c}` expands
  // to `…\keywords{#4}` (empty #4) THEN the document's own `\keywords …`.
  // Witness 1601.07962 (sig-alternate, \category + bare \terms/\keywords).
  // Deliberate divergence from post-PR-2767 Perl (which uses
  // `\begin{keywords}#1\end{keywords}\let\endkeywords\relax`): the trailing
  // \lets persist and break a later bare `\keywords` (witness 1601.07962,
  // see the comment above). Keep the no-env direct call, expressed in the
  // new frontmatter API.
  DefMacro!("\\keywords@onearg{}",
    "\\lx@add@classification[scheme=keywords,name={\\lx@keywords@name}]{#1}");
  DefMacro!("\\maybe@end@keywords",
    "\\endkeywords\\let\\maybe@end@keywords\\relax");
  // Perl L145-153: `\keyword` / `\keywords` overloaded: with {...} arg, run
  // \keywords@onearg; otherwise hook a pending \endkeywords via the section-
  // start hook so `\keyword foo \section{bar}` auto-closes the keywords env.
  DefMacro!("\\keyword", sub[_args] {
    let next = read_token()?;
    if let Some(ref t) = next {
      unread(Tokens!(*t));
      if t.get_catcode() == Catcode::BEGIN {
        return Ok(Tokens!(T_CS!("\\keywords@onearg")));
      }
    }
    Ok(Tokens::new(vec![
      T_CS!("\\g@addto@macro"),
      T_CS!("\\lx@startsection@hook"),
      T_CS!("\\maybe@end@keywords"),
      T_CS!("\\lx@begin@keywords"),
    ]))
  });
  DefMacro!("\\keywords", sub[_args] {
    let next = read_token()?;
    if let Some(ref t) = next {
      unread(Tokens!(*t));
      if t.get_catcode() == Catcode::BEGIN {
        return Ok(Tokens!(T_CS!("\\keywords@onearg")));
      }
    }
    Ok(Tokens::new(vec![
      T_CS!("\\g@addto@macro"),
      T_CS!("\\lx@startsection@hook"),
      T_CS!("\\maybe@end@keywords"),
      T_CS!("\\lx@begin@keywords"),
    ]))
  });
  Let!("\\addto@keywords@list", "\\keyword");

  // Perl (PR #2767): classifications
  DefMacro!("\\classification{}", "\\lx@add@classification{#1}");
  DefMacro!("\\pacs{}",
    "\\lx@add@classification[scheme=pacs,name={PACS:~}]{#1}", locked => true);
  // \doi — frontmatter in preamble, url-like in body. A DOI is read as a url is (`HyperVerbatim`,
  // as revtex4_1_cls.rs's `\doi`): Perl's `\doi{}` (OmniBus.cls.ltxml:154) digests `_`, `~`, `%`
  // and `<…>` as TeX — "Script _ can only appear in math mode", `~` a space in the href. The
  // classes that fall to OmniBus (apa6, apa7) define no `\doi`, so it also stands in for the
  // package's (apacite's `\providecommand{\doi}`, apacite.sty:1812-1816) in their `.bbl`s.
  // The verbatim read starts only at a brace: `HyperVerbatim` scans ahead to the next `{`, so a
  // bare `\doi` would swallow the text up to it; without one `\doi` takes its token as `\doi{}`
  // did. In the frontmatter the characters are set in the ASCII encoding, as `\UrlFont` does.
  // (locked with OmniBus's other semantic frontmatter commands, at the end)
  DefMacro!("\\doi", "\\@ifnextchar\\bgroup\\lx@doi@verbatim\\lx@doi@token");
  // A DOI with a character TeX cannot set in text (`_`, `^`, `#`, `&`, `$`) is an
  // error under the `\doi` TeX would use when that reads its argument as TeX:
  // apacite's `\providecommand{\doi}[1]` (apacite.sty:1812-1816; a class falling
  // to OmniBus defines none) — pdflatex "Missing $ inserted", Perl
  // `Error:unexpected:_`. doi.sty's `\doi` reads a URL (no error). Read as a URL
  // here, it is a correct link, so the report is a Warning
  // (omnibus_doi_reads_as_a_url).
  DefMacro!("\\lx@doi@check{}", sub[(doi)] {
    if !package_loaded("apacite") || package_loaded("doi") {
      return Ok(Tokens!());
    }
    let doi = doi.to_string();
    // An escaped one (`10.1000/j\_x`) is text to TeX too.
    let mut escaped = false;
    let special = doi.chars().find(|&c| {
      let found = !escaped && matches!(c, '_' | '^' | '#' | '&' | '$');
      escaped = !escaped && c == '\\';
      found
    });
    if let Some(c) = special {
      Warn!(
        "unexpected",
        "\\doi",
        s!("The DOI '{doi}' holds '{c}', which TeX cannot set as text; it is kept as a link to the DOI")
      );
    }
    Ok(Tokens!())
  });
  DefMacro!("\\lx@doi@verbatim HyperVerbatim",
    "\\lx@doi@check{#1}\\if@in@preamble{\\lx@add@pubnote[role=doi]{{\\lx@fontencoding{ASCII}\\selectfont #1}}\
     \\else\\lx@doi{#1}\\fi");
  DefMacro!("\\lx@doi@token{}",
    "\\if@in@preamble{\\lx@add@pubnote[role=doi]{#1}\\else\\lx@doi{#1}\\fi");
  // INTENTIONAL DIVERGENCE (Rust supersedes): Perl OmniBus.cls.ltxml:157 has a
  // typo — `href="https:/doi.org/#1"` (single slash) — producing a broken DOI
  // link. We emit the valid `https://`. A DOI href is a functional link, so per
  // "fix simple Perl bugs in Rust" we keep the working URL. See
  // KNOWN_PERL_ERRORS.md #36. (Do NOT revert to the single-slash form.)
  DefConstructor!("\\lx@doi Semiverbatim",
    "<ltx:ref href='https://doi.org/#1'>#1</ltx:ref>",
    enter_horizontal => true);

  // Perl L167: \category (acm), under the heading sig-alternate.cls:814 prints
  DefMacro!("\\category{}{}{}[]",
    "\\lx@add@classification[scheme=category,name={Categories and Subject Descriptors~}]{#1 #2 #3}\\keywords{#4}");

  // Perl L169-219: theorem env autoloads — if a common theorem env name is
  // used without being declared, load amsthm and define a standard set.
  // Each only where the name is free: LaTeX's `\newtheorem` refuses a defined
  // name (latex.ltx:17174-17195 `\@ifdefinable`, amsthm.sty:78-80), and the
  // set, a fallback the author never wrote, refuses it silently. Perl defines
  // them all, so an author's `\newcommand{\conj}[1]{\overline{#1}}` became the
  // {conj} theorem at the first `\begin{theorem}`, and `\conj{y}` in math opened
  // a theorem there (1308.6566, 0811.3048; cs0511055 `\fact`). A name numbered within another's counter
  // (`\newtheorem{cor}[thm]{…}`) whose owner the set refused for an author's macro (`\newcommand{\thm}{…}`) has no
  // such counter: it gets its own (`\@ifundefined{c@thm}`), not an undefined `\thethm`.
  // The set runs with the document's origin (from the stub below, at the first undeclared `\begin{proof}`), so it
  // declares through `\lx@guess@newtheorem` (sect08.rs), which never claims a name: the author's own later
  // `\newtheorem{note}{Notation}` replaces the guessed {note} rather than being refused as a second declaration.
  // Guard `perfect_kernel_batch77v::omnibus_guess_yields_to_document_newtheorem`.
  let theorem_preload = concat!(
    "\\@ifundefined{theorem}{\\lx@guess@newtheorem{theorem}{Theorem}[section]}{}",
    "\\@ifundefined{conjecture}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{conjecture}{Conjecture}}{\\lx@guess@newtheorem{conjecture}[theorem]{Conjecture}}}{}",
    "\\@ifundefined{proposition}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{proposition}{Proposition}}{\\lx@guess@newtheorem{proposition}[theorem]{Proposition}}}{}",
    "\\@ifundefined{proof}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{proof}{Proof}}{\\lx@guess@newtheorem{proof}[theorem]{Proof}}}{}",
    "\\@ifundefined{lemma}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{lemma}{Lemma}}{\\lx@guess@newtheorem{lemma}[theorem]{Lemma}}}{}",
    "\\@ifundefined{corollary}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{corollary}{Corollary}}{\\lx@guess@newtheorem{corollary}[theorem]{Corollary}}}{}",
    "\\@ifundefined{example}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{example}{Example}}{\\lx@guess@newtheorem{example}[theorem]{Example}}}{}",
    "\\@ifundefined{exercise}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{exercise}{Exercise}}{\\lx@guess@newtheorem{exercise}[theorem]{Exercise}}}{}",
    "\\@ifundefined{definition}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{definition}{Definition}}{\\lx@guess@newtheorem{definition}[theorem]{Definition}}}{}",
    "\\@ifundefined{problem}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{problem}{Problem}}{\\lx@guess@newtheorem{problem}[theorem]{Problem}}}{}",
    "\\@ifundefined{question}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{question}{Question}}{\\lx@guess@newtheorem{question}[theorem]{Question}}}{}",
    "\\@ifundefined{remark}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{remark}{Remark}}{\\lx@guess@newtheorem{remark}[theorem]{Remark}}}{}",
    "\\@ifundefined{solution}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{solution}{Solution}}{\\lx@guess@newtheorem{solution}[theorem]{Solution}}}{}",
    "\\@ifundefined{step}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{step}{Step}}{\\lx@guess@newtheorem{step}[theorem]{Step}}}{}",
    "\\@ifundefined{note}{\\@ifundefined{c@theorem}{\\lx@guess@newtheorem{note}{Note}}{\\lx@guess@newtheorem{note}[theorem]{Note}}}{}",
    "\\@ifundefined{thm}{\\lx@guess@newtheorem{thm}{Theorem}}{}",
    "\\@ifundefined{cor}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{cor}{Corollary}}{\\lx@guess@newtheorem{cor}[thm]{Corollary}}}{}",
    "\\@ifundefined{lem}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{lem}{Lemma}}{\\lx@guess@newtheorem{lem}[thm]{Lemma}}}{}",
    "\\@ifundefined{claim}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{claim}{Claim}}{\\lx@guess@newtheorem{claim}[thm]{Claim}}}{}",
    "\\@ifundefined{axiom}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{axiom}{Axiom}}{\\lx@guess@newtheorem{axiom}[thm]{Axiom}}}{}",
    "\\@ifundefined{conj}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{conj}{Conjecture}}{\\lx@guess@newtheorem{conj}[thm]{Conjecture}}}{}",
    "\\@ifundefined{fact}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{fact}{Fact}}{\\lx@guess@newtheorem{fact}[thm]{Fact}}}{}",
    "\\@ifundefined{hypo}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{hypo}{Hypothesis}}{\\lx@guess@newtheorem{hypo}[thm]{Hypothesis}}}{}",
    "\\@ifundefined{assum}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{assum}{Assumption}}{\\lx@guess@newtheorem{assum}[thm]{Assumption}}}{}",
    "\\@ifundefined{prop}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{prop}{Proposition}}{\\lx@guess@newtheorem{prop}[thm]{Proposition}}}{}",
    "\\@ifundefined{crit}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{crit}{Criterion}}{\\lx@guess@newtheorem{crit}[thm]{Criterion}}}{}",
    // Guard `\theoremstyle{definition}` with `\@ifundefined` so the
    // stub does NOT error when the document deliberately undefined
    // `\theoremstyle` (e.g. `\let\theoremstyle\@undefined` followed
    // by a `\usepackage{amsthm}` that is a no-op because amsthm is already
    // loaded). The stub is a *fallback* for env auto-loading; if the document
    // chose to disable `\theoremstyle`, respect that choice instead
    // of resurrecting an undefined-error. Witness: arXiv:2603.11260,
    // 2603.11265 (ifacconf.cls -> theorem.sty, then user
    // `\let\theoremstyle\@undefined\usepackage{amsthm}`; since 67p the
    // theorem binding leaves amsthm unloaded, so that load is real).
    "\\@ifundefined{theoremstyle}{}{\\theoremstyle{definition}}",
    "\\@ifundefined{defn}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{defn}{Definition}}{\\lx@guess@newtheorem{defn}[thm]{Definition}}}{}",
    "\\@ifundefined{exmp}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{exmp}{Example}}{\\lx@guess@newtheorem{exmp}[thm]{Example}}}{}",
    "\\@ifundefined{rem}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{rem}{Remark}}{\\lx@guess@newtheorem{rem}[thm]{Remark}}}{}",
    "\\@ifundefined{prob}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{prob}{Problem}}{\\lx@guess@newtheorem{prob}[thm]{Problem}}}{}",
    "\\@ifundefined{prin}{\\@ifundefined{c@thm}{\\lx@guess@newtheorem{prin}{Principle}}{\\lx@guess@newtheorem{prin}[thm]{Principle}}}{}",
    "\\@ifundefined{alg}{\\lx@guess@newtheorem{alg}{Algorithm}}{}",
  );
  // Only install autoload stubs for CSes that aren't already defined. If
  // amsthm was pre-loaded (e.g. via dep-scan of a local .cls that
  // `\RequirePackage{amsthm}`), its own `\theoremstyle`/`\newtheorem`
  // definitions are already in place. Overwriting with our stub would
  // create an infinite loop:
  //   stub invokes → require_package('amsthm') no-ops (already loaded)
  //   → re-emits `\theoremstyle` → stub invokes again …
  // Observed in arxiv 0906.1883 where birkmult.cls's dep-scan pre-loaded
  // amsthm, and the resulting 163M-iteration pin loop blew the arena
  // past `u32::MAX` offset (SymStr wraparound → garbled error text).
  //
  // NB (2026-06-27 audit): these amsthm stubs intentionally keep the raw
  // require_package+re-emit closure (NOT the canonical `def_autoload` the
  // natbib triggers above now use). They are safe because they fire in
  // PREAMBLE / block context (`\theoremstyle`/`\newtheorem`/`\begin{thm}`),
  // where amsthm's freshly-loaded def DOES override the stub on re-emit — so
  // there is no clear-before-load + hoist needed. The natbib triggers needed
  // `def_autoload` precisely because cite CSes fire mid-body INSIDE math /
  // the locked frontmatter frame, where the stub shadowed natbib's def and
  // re-loaded on every re-emit. Verified: an unbound-class doc exercising all
  // three amsthm triggers loads amsthm exactly once, 0 errors. (And the
  // re-emit here differs from `def_autoload`'s — it prepends `theorem_preload`
  // — so `def_autoload` is not a drop-in anyway.)
  for env in [
    "conjecture", "theorem", "corollary", "definition", "example", "exercise",
    "lemma", "note", "problem", "proof", "proposition", "question", "remark",
    "solution",
    "thm", "cor", "lem", "claim", "axiom", "conj", "fact", "hypo", "assum",
    "prop", "crit", "defn", "exmp", "rem", "prob", "prin", "alg",
  ] {
    let beginenv = s!("\\begin{{{env}}}");
    let cs = T_CS!(&beginenv);
    if IsDefined!(&cs) { continue; }
    let beginenv_clone = beginenv.clone();
    let preload = theorem_preload.to_string();
    let env_cs = T_CS!(s!("\\{env}"));
    // (a stub, not a definition of the environment: it steps aside for the one a class declares, so a stand-in's copy
    // declaring it declares it whole — cimart.cls:295-315's `\newtheorem{theorem}[definition]`, whose `\begin{theorem}`
    // the binding kept and whose `\end{theorem}` stood, left a group open: 2412.00032, 2408.07575's `{example}`;
    // `state::note_copy_provides_assignment`)
    let _stub = OriginGuard::new(DefinitionOrigin::Stub);
    def_macro(cs, None,
      ExpansionBody::Closure(Rc::new(move |_args| {
        // The stub fires once: `\begin` looks it up before `\<env>`, so it steps aside for the environment the
        // set declares, or one declared since it was installed (a raw class's `\newenvironment{proof}`, tlp.cls:494;
        // cs0511055), which the set refuses; it would otherwise run again for ever. A name the set leaves alone (an
        // author's macro of that name) is then `\begin`'s ordinary lookup: the macro, or LaTeX's undefined environment.
        assign_meaning(&cs, Stored::None, Some(Scope::Global));
        if IsDefined!(&env_cs) {
          return Ok(mouth::tokenize_internal(TeXString::assembled(beginenv_clone.clone())));
        }
        require_package("amsthm", RequireOptions::default())?;
        let mut expanded = preload.clone();
        expanded.push_str(&beginenv_clone);
        Ok(mouth::tokenize_internal(TeXString::assembled(expanded)))
      })), None)?;
  }
  // Perl L216-219: newtheorem aliases auto-load amsthm
  for alias in ["\\newproclaim", "\\newdef", "\\newremark"] {
    let cs = T_CS!(alias);
    if IsDefined!(&cs) { continue; }
    def_macro(cs, None,
      ExpansionBody::Closure(Rc::new(move |_args| {
        require_package("amsthm", RequireOptions::default())?;
        Ok(Tokens!(T_CS!("\\newtheorem")))
      })), None)?;
  }
  // Perl L220: \theoremstyle autoloads amsthm
  {
    let cs = T_CS!("\\theoremstyle");
    if !IsDefined!(&cs) {
      def_macro(cs, None,
        ExpansionBody::Closure(Rc::new(move |_args| {
          require_package("amsthm", RequireOptions::default())?;
          Ok(Tokens!(T_CS!("\\theoremstyle")))
        })), None)?;
    }
  }

  // Perl L222-223: abstract aliases
  Let!("\\abstracts", "\\abstract");
  Let!("\\abst",      "\\abstract");
  // and their ends, for `\begin{abstracts}…\end{abstracts}` (nic-series, 2410.14397; Perl lets the begin only)
  Let!("\\endabstracts", "\\endabstract");
  Let!("\\endabst",      "\\endabstract");

  // Perl L226-235: acknowledgments
  DefConstructor!("\\acknowledgments", "<ltx:acknowledgements name='#name'>",
    properties => {
      headed_by(T_CS!("\\acknowledgmentsname"))
    });
  // \endacknowledgments: `\begin{acknowledgments} … \bibliography{…} \end{acknowledgments}` auto-closes the
  // element at the bibliography; the end then passes with a Warning naming it (OD #1275). Driver 2202.04803.
  DefConstructor!("\\endacknowledgments", sub[document, _whatsit, _props] {
    engine::latex_constructs::end_acknowledgements(document, "acknowledgments")?;
  });
  Tag!("ltx:acknowledgements", auto_close => true);
  DefMacro!("\\acknowledgmentsname", "Acknowledgements");
  Let!("\\acknowledgements",      "\\acknowledgments");
  Let!("\\endacknowledgements",   "\\endacknowledgments");
  Let!("\\theacknowledgments",    "\\acknowledgments");
  Let!("\\endtheacknowledgments", "\\endacknowledgments");

  // Perl (PR #2767): editorial metadata
  DefMacro!("\\editors{}",          "\\lx@add@editor{#1}");
  DefMacro!("\\received{}",         "\\lx@add@date[role=received]{#1}");
  DefMacro!("\\revised{}",          "\\lx@add@date[role=revised]{#1}");
  DefMacro!("\\accepted{}",         "\\lx@add@date[role=accepted]{#1}");
  DefMacro!("\\pubyear{}",          "\\lx@add@date[role=publication]{#1}");
  DefMacro!("\\copyrightyear{}",    "\\lx@add@copyrightyear{#1}");
  DefMacro!("\\communicated{}",     "\\lx@add@date[role=communicated]{#1}");
  DefMacro!("\\preprint{}",         "\\lx@add@pubnote[role=preprint]{#1}");
  DefMacro!("\\dedicated{}",        "\\lx@add@pubnote[role=dedication]{#1}");
  DefMacro!("\\presented{}",        "\\lx@add@date[role=presented]{#1}");
  DefMacro!("\\articletype{}",      "\\lx@add@pubnote[role=type]{#1}");
  DefMacro!("\\issue{}",            "\\lx@add@pubnote[role=issue]{#1}");
  DefMacro!("\\journal{}",          "\\lx@add@pubnote[role=journal]{#1}");
  DefMacro!("\\jname{}",            "\\lx@add@pubnote[role=journal]{#1}");
  DefMacro!("\\volume{}",           "\\lx@add@pubnote[role=volume]{#1}");
  DefMacro!("\\titlenote{}",        "\\lx@add@pubnote[role=note]{#1}");
  DefMacro!("\\terms{}",            "\\lx@add@keywords{#1}");
  DefMacro!("\\conferenceinfo{}{}", "\\lx@add@pubnote[role=conference]{#1 #2}");

  // Perl L257 gobbles to Tokens(); we surpass by rendering as
  // superscript (matches latex_constructs kernel-level treatment
  // and IEEE \IEEEauthorrefmark).
  DefMacro!("\\thanksref{}", "\\textsuperscript{#1}");

  // Perl L260-264: ACM variants
  Let!("\\CopyrightYear", "\\copyrightyear");
  DefRegister!("\\confinfo"     => Tokens!());
  DefRegister!("\\acmcopyr"     => Tokens!());
  DefRegister!("\\copyrightetc" => Tokens!());
  Let!("\\crdata", "\\acmcopyr");

  // Perl L266-280: \references constructor (works as env or bare macro).
  // Full port — `before_digest_bibliography`/`begin_bibliography` are public
  // (latex_constructs.rs), so the constructor sets the bibliography title
  // (`\refname`), xml:id and bib/cite-style exactly like Perl's
  // `beforeDigestBibliography`/`beginBibliography`, instead of a stub that
  // emitted a bare `<bibliography>` (no <title>, no id → ugly auto-id
  // `X-at-lx-at-bibliography0.bibN`). This OmniBus binding shadows
  // revtex4_support's identical `\references` on the `\documentstyle{revtex}`
  // path (where OmniBus is also loaded), so a REVTeX-3.x `\begin{references}`
  // now matches Perl. Witnesses: cond-mat9805405, hep-ex0007011.
  DefConstructor!("\\references",
    "<ltx:bibliography xml:id='#id' bibstyle='#bibstyle' citestyle='#citestyle' sort='#sort'><ltx:title font='#titlefont' _force_font='true'>#title</ltx:title><ltx:biblist>",
    before_digest => {
      engine::latex_constructs::before_digest_bibliography()
    },
    after_digest => sub[whatsit] {
      engine::latex_constructs::begin_bibliography(whatsit)?;
    },
    // Out of a float or a heading it cannot open in (OXIDIZED_DESIGN_DIVERGENCES #1099; cond-mat0303649).
    before_construct => sub[doc, _whatsit] {
      engine::latex_constructs::float_bibliography_out(doc)?;
    });
  DefConstructor!("\\endreferences", sub[document] {
    let _ = document.maybe_close_element("ltx:biblist");
    let _ = document.maybe_close_element("ltx:bibliography");
    document.restore_floated_backmatter();
  });
  Let!("\\reference", "\\bibitem");

  // Perl L282-284; the binding's declared drop (the title-page check wants none of it, OXIDIZED_DESIGN_DIVERGENCES #953
  // "106t")
  DefMacro!("\\comment{}", "", drops => [1]);
  DefMacro!("\\etal",         "\\textit{et al.}");
  def_macro_noop("\\firstsection")?;

  // Perl L286-297: math/package autoloads — when a trigger CS is used and
  // not yet defined, require the specified package/class and re-trigger.
  // The Perl `DefAutoload` macro registers this semantic; we implement it
  // inline. Perl encodes the target via the `.sty.ltxml` / `.cls.ltxml`
  // suffix; we mirror that by carrying an explicit "sty" / "cls" kind
  // alongside the bare name.
  //
  // Why the kind matters: `\thechapter` autoloads `book.cls.ltxml` in Perl,
  // not `book.sty`. Routing through `require_package("book")` instead
  // finds the obsolete `book.sty` shim (TL's 2.09-compat file) which
  // immediately fires `\LoadClass{book}` from inside the body — past the
  // preamble — and errors with "\LoadClass can only appear in the preamble".
  // Witness: arXiv:2602.10407 (`\documentclass{saunders}` + `\chapter` in
  // an `\include`'d chapter; saunders.cls is unbound so OmniBus takes over,
  // and the chapter trigger hits `\thechapter`). Perl handles it cleanly
  // by autoloading the class binding instead of the obsolete sty.
  //
  // An environment's trigger is its `\env`, as Perl's `DefAutoload('align', …)` makes it (Package.pm:1089-1090), and
  // `\begin` fires it before its hooks (`tex::fire_unfired_autoload`), so they run once with the package loaded
  // (latex.ltx:15346-15364); a `\begin{align}` trigger re-read `\begin{align}` and ran them twice (2108.00037). It
  // replaces TeX.pool's unfired `\align`/`\subequations` (tex.rs), so the load stays OmniBus's guess; a package
  // defining the name replaces the trigger (Perl clears it at the load, `ClearAutoLoad`, Package.pm:2334).
  for (trigger, name, ext, environment) in [
    ("\\align",                       "amsmath",      "sty", true),
    ("\\subequations",                "amsmath",      "sty", true),
    ("\\split",                       "amsmath",      "sty", true),
    ("\\multline",                    "amsmath",      "sty", false),
    ("\\csname multline*\\endcsname", "amsmath",      "sty", false),
    ("\\numberwithin",                "amsmath",      "sty", false),
    ("\\mathfrak",                    "amsfonts",     "sty", false),
    ("\\mathbb",                      "amsfonts",     "sty", false),
    ("\\deluxetable",                 "deluxetable",  "sty", true),
    ("\\curraddr",                    "ams_support",  "sty", false),
    ("\\subjclass",                   "ams_support",  "sty", false),
    ("\\thechapter",                  "book",         "cls", false),
  ] {
    let cs = T_CS!(trigger);
    if !IsDefined!(&cs) || (environment && engine::tex::unfired_autoload_package(&cs).is_some()) {
      let name_str = name.to_string();
      let is_cls = ext == "cls";
      def_macro(cs, None,
        ExpansionBody::Closure(Rc::new(move |_args| {
          // Already loaded, as `tex::def_autoload`'s guard: the firing name is a `\let` copy of the trigger taken
          // before the load (`\let\myalign\align`), so the name itself holds the package's meaning, re-read; only a
          // trigger outliving its load (a group) is cleared, to be undefined.
          let loaded = if is_cls {
            load_recorded(&s!("{name_str}.cls"))
          } else {
            load_recorded(&s!("{name_str}.sty"))
              || (name_str == "amsmath" && lookup_bool("amsmath.sty:beyond_original"))
          };
          if loaded {
            if get_current_token() == Some(cs) {
              assign_meaning(&cs, Stored::None, Some(Scope::Global));
            }
            return Ok(Tokens::new(vec![cs]));
          }
          // Perl's DefAutoload → ClearAutoLoad (Package.pm:1100-1105, :1111-1116): the trigger cleared, the file
          // loaded (what it installs in a group hoisted, as `tex::fire_autoload`), the trigger re-read.
          assign_meaning(&cs, Stored::None, Some(Scope::Global));
          let pre_keys = snapshot_top_frame_keys();
          if is_cls {
            load_class(
              &name_str, Vec::new(), Tokens::default())?;
          } else if name_str == "amsmath" {
            // A guess for a class we do not know: amsmath's environments, not its "Old form" error, which waits for a
            // real load (`amsmath_sty::require_amsmath_beyond_original`; KNOWN_PERL_ERRORS #993).
            amsmath_sty::require_amsmath_beyond_original(false, &[])?;
          } else {
            require_package(&name_str, RequireOptions::default())?;
          }
          hoist_top_frame_package_load(pre_keys);
          Ok(Tokens::new(vec![cs]))
        })), None)?;
      if environment {
        // (it reads undefined to `\@ifundefined` and `\newcommand` while unfired, as the pool's triggers)
        engine::tex::mark_autoload_trigger(&cs, name);
      }
    }
  }

  // Perl L295-302: old-style names, which no class defines, so any definition of the paper's or a package's wins
  // (`Stub`): `\Section{sec:a}` as "Section~\ref{…}" (2109.02367), `\def\Section{\S}` (2212.01716), cernall.sty's
  // `\providecommand` (1202.1391). Perl locks them against a `\let\section\Section` loop; `\@startsection` calls neither.
  {
    let _stub = OriginGuard::new(DefinitionOrigin::Stub);
    DefMacro!("\\Section",       "\\@startsection{section}{1}{}{}{}{}");
    DefMacro!("\\Subsection",    "\\@startsection{subsection}{2}{}{}{}{}");
    DefMacro!("\\Subsubsection", "\\@startsection{subsubsection}{3}{}{}{}{}");
    DefMacro!("\\Paragraph",     "\\@startsection{paragraph}{4}{}{}{}{}");
    DefMacro!("\\Subparagraph",  "\\@startsection{subparagraph}{5}{}{}{}{}");
  }

  // Perl L310: author block env
  DefEnvironment!("{aug}", "#body");

  // What OmniBus defines yields to the document's own definition (`DefinitionOrigin::Fallback`), but its
  // semantic frontmatter commands keep their markup against a file's (a package's `\providecommand{\doi}`, apacite)
  // and, provided over a named binding's base class, against the document's too (user ruling 2026-10-01); as the
  // fallback for an unknown class they yield to the document (`GUESSES_REDEFINABLE`, DG 2026-11-14: 2605.08630's
  // presentational `\newcommand{\orcid}`). Conveniences and aliases (`\abst`, `\etal`, `\corref`) and common words
  // (`\volume`, `\issue`, `\journal`) always yield (OXIDIZED_DESIGN_DIVERGENCES #408).
  for cs in [
    "\\doi", "\\orcid", "\\email", "\\emailaddr", "\\ead", "\\address", "\\affil", "\\affiliation",
    "\\keywords", "\\kword", "\\kwd", "\\begin{keyword}", "\\begin{keywords}", "\\classification",
    "\\correspondingauthor", "\\subtitle", "\\titlenote", "\\dedicated",
  ] {
    // Loaded provide-only (`\compat@loadpackages`), it locks only the names it provided.
    if !provide_only() || is_fallback_meaning(&T_CS!(cs)) {
      AssignValue!(&s!("{cs}:locked") => true, Some(Scope::Global));
    }
  }
});
