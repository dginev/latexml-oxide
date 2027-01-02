//! Cluster regressions in bibliography handling — `.bib`/`.bbl` reading, the
//! recursive BibTeX session, citation styles and rendered `References`.
//!
//! Split out of `06_cluster_regressions`; shares its helpers via
//! [`mod cluster`](cluster).

mod cluster;
use cluster::{
  convert_and_post, convert_and_post_clean, convert_and_post_contrib_clean,
  convert_and_post_contrib_expecting, convert_and_post_contrib_logging, convert_and_post_logging,
  convert_to_xml, convert_to_xml_ar5iv, convert_to_xml_contrib, convert_to_xml_contrib_clean,
  convert_to_xml_contrib_clean_logging, post_with,
};
use latexml::util::test::{Requirements, check_requirements};

/// bbl/bib precedence matrix for `\lx@ifusebbl` (latex_constructs.rs) — the
/// decision seam behind `\bibliography`. The clauses are arbitrary tokens, so
/// marker text pins WHICH phase was chosen without running the full BibTeX
/// pipeline. Covers the cb8b648784 fallback (bbl-first config + no .bbl on
/// disk → use the real .bib) and Perl's first-phase-only rule.
#[test]
fn cluster_bbl_bib_precedence() {
  // Default config ['bib','bbl']: refs.bib AND <jobname>.bbl both exist —
  // the bib phase is first and all bibs exist → BIB wins.
  let x = convert_to_xml("tests/cluster_regressions/bblbib/both.tex");
  assert!(
    x.contains("BIBCHOSEN") && !x.contains("BBLCHOSEN"),
    "default config with both files should choose bib, got:\n{x}"
  );
  // Default config, requested norefs.bib is MISSING but <jobname>.bbl exists
  // → falls to the bbl clause (Perl: "Couldn't find all bib files").
  let x = convert_to_xml("tests/cluster_regressions/bblbib/bblwins.tex");
  assert!(
    x.contains("BBLCHOSEN") && !x.contains("BIBCHOSEN"),
    "default config with missing .bib should choose bbl, got:\n{x}"
  );
  // nobibtex config ['bbl'] with <jobname>.bbl on disk → BBL wins,
  // even though refs.bib also exists.
  let x = convert_to_xml("tests/cluster_regressions/bblbib/bblfirst.tex");
  assert!(
    x.contains("BBLCHOSEN") && !x.contains("BIBCHOSEN"),
    "nobibtex config with .bbl present should choose bbl, got:\n{x}"
  );
  // nobibtex config ['bbl'] and NO <jobname>.bbl: Perl's first-phase-only
  // rule — no 'bib' phase configured, so NEITHER clause fires (empty +
  // Info:expected:bbl), not a spurious empty bibliography.
  let x = convert_to_xml("tests/cluster_regressions/bblbib/bblnone.tex");
  assert!(
    !x.contains("BBLCHOSEN") && !x.contains("BIBCHOSEN"),
    "nobibtex config without .bbl should choose neither, got:\n{x}"
  );
  // ar5iv profile (bibconfig=bbl,bib) but NO <jobname>.bbl: falls through to
  // the configured bib phase because refs.bib exists (cb8b648784; witness
  // 2605.16562 — refs.bib and no .bbl under the ar5iv fleet profile).
  let x = convert_to_xml_ar5iv("tests/cluster_regressions/bblbib/bblfallback.tex");
  assert!(
    x.contains("BIBCHOSEN") && !x.contains("BBLCHOSEN"),
    "ar5iv bbl-first config without .bbl should fall back to bib, got:\n{x}"
  );
}

/// `\bibliography{}` — an EMPTY argument — still inputs `\jobname.bbl`, because
/// that is what `latex.ltx` does: the argument feeds the `.aux` `\bibdata`
/// record, not the decision to read the `.bbl`. Measured under pdflatex on
/// `docs/parity/bib_absence_2026-07-29/repros/f3_empty_arg_bbl/`: "References /
/// [1] A. Uthor. A paper. 2020.", with `\cite` resolving to `[1]`.
///
/// Perl stops at `return unless $bib_files` (`latex_constructs.pool.ltxml`
/// L3901) and says nothing, so the references are dropped in silence — this
/// port did the same until OXIDIZED_DESIGN #86. 7 papers in the 2605+2606
/// sandboxes share one template that writes `\bibliography{}` and ships the
/// `.bbl` (the GWTC-5 LIGO set); witness 2605.27226.
///
/// The second half is the load-bearing one: with no `\jobname.bbl` on disk
/// there is nothing to input, so neither clause may fire — an empty argument
/// must not conjure a placeholder bibliography.
#[test]
fn bib_empty_argument_still_reads_the_jobname_bbl() {
  let x = convert_to_xml("tests/cluster_regressions/bblbib/emptyarg.tex");
  assert!(
    x.contains("BBLCHOSEN") && !x.contains("BIBCHOSEN"),
    "empty \\bibliography{{}} beside a <jobname>.bbl should read the bbl, got:\n{x}"
  );
  let x = convert_to_xml("tests/cluster_regressions/bblbib/emptyargnobbl.tex");
  assert!(
    !x.contains("BBLCHOSEN") && !x.contains("BIBCHOSEN"),
    "empty \\bibliography{{}} without a .bbl should choose neither, got:\n{x}"
  );
}
/// `\nocite{*}` includes the whole library, as bibtex does.
///
/// Queueing per BIBLABEL record cannot express that: in a document whose only
/// citation is `\nocite{*}` the sole record IS `*`, Step 3 skips that key by
/// name, and the outcome was "N bibentries, **0 cited**" over an empty
/// References list — while `pdflatex`+`bibtex` on the same source prints the
/// full list (measured 2 against our 0 on a 2-entry `.bib`).
///
/// Perl skips the star key the same way (`MakeBibliography.pm` L279-313), so
/// this is deliberately beyond Perl. 7 papers of the 2605+2606 residual are
/// `\nocite{*}`-only, all recovered: 2605.24970 0 -> 46, 2606.05528 0 -> 42,
/// 2605.28000 0 -> 39.
#[test]
fn bib_nocite_star_includes_the_whole_library() {
  let x = convert_and_post("tests/cluster_regressions/bib_nocite_star.tex");
  let n = x.matches("<bibitem").count();
  assert_eq!(
    n, 2,
    "\\nocite{{*}} did not include the whole library: {n} entries\n{x}"
  );
  assert!(
    x.contains("First starred entry") && x.contains("Second starred entry"),
    "an uncited-but-starred entry is missing:\n{x}"
  );
}

/// `\DeclareCiteCommand` must actually define the command it declares.
///
/// It is biblatex's own API for a custom citation command and papers use it
/// heavily. As a pure no-op it consumed its arguments and defined NOTHING, so
/// every call raised `Error:undefined:\foo`, no citation record was made, and
/// `MakeBibliography` reported "N bibentries, **0 cited**" over an empty
/// References list — the bibliography was read and then discarded for want of a
/// `\cite`. Witness 2605.02115 (`\DeclareCiteCommand{\citeq}` at main.tex
/// L321, used 83 times): 14 entries read, 0 rendered; now 11 cited and
/// rendered, and pdflatex renders the list too.
///
/// The declared command is aliased to biblatex's `\cite`, keeping the citation
/// semantics and dropping only the author's bespoke label format.
#[test]
fn biblatex_declarecitecommand_defines_its_command() {
  // The `.bbl`'s entries are formatted in post, as a `.bib`'s are
  // (biblatex_sty.rs `bbl_flush`); the rendered bibitem is pinned.
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/biblatex_ay/declarecite.tex");
  assert!(
    !x.contains("ERROR"),
    "the declared cite command stayed undefined:\n{x}"
  );
  // citations made with the declared command did not select any entry: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="smith2020" type="article" xml:id="bib.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_author" role="authors">Smith</tag><tag class="ltx_bib_year" role="year">2020</tag><tag class="ltx_bib_title" role="title">A study of things</tag><tag class="ltx_bib_author-year" role="refnum">Smith (2020)</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">J. Smith</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A study of things</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal of Testing</text> <text class="ltx_bib_volume">12</text>, <text class="ltx_bib_pages">pp. 1–20</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  assert!(
    x.contains("Smith"),
    "citations made with the declared command did not select any entry:\n{x}"
  );
}

/// docmute must strip an included stand-alone document's preamble and turn its
/// `\end{document}` into `\endinput`.
///
/// docmute exists so a paper can `\input` files that are each a complete
/// document. The real package hooks `\let\documentclass=…` and
/// `\renewenvironment{document}`; neither reaches us, because `\begin{document}`
/// and `\end{document}` are their own control sequences here rather than the
/// `document` environment docmute patches — so raw-loading docmute.sty is inert.
/// The included preamble then leaks (`\usepackage … can only appear in the
/// preamble`, once per line) and the included `\end{document}` terminates the
/// OUTER document, discarding everything after the `\input` with the
/// bibliography in it.
///
/// Witness 2606.09184: 0 -> 18 entries, and pdflatex renders 17 under
/// "References" from a clean extract. 6 papers in the residual load docmute.
/// Perl has no docmute binding either, so this is surpass-Perl with the arXiv
/// PDF as ground truth. Red/green is the bibliography length; 0 is red.
#[test]
fn bib_docmute_input_keeps_the_outer_document() {
  let x = convert_to_xml("tests/cluster_regressions/docmute/outer.tex");
  let n = x.matches("<bibitem").count();
  assert!(
    n >= 2,
    "docmute: the included \\end{{document}} ended the outer document: {n} entries\n{x}"
  );
  assert!(
    x.contains("AFTERTEXT reached"),
    "content after the \\input was discarded:\n{x}"
  );
  // The included body must still be spliced in — stripping the preamble must
  // not throw away the file's content.
  assert!(
    x.contains("INNERBODY"),
    "the included document's body was lost:\n{x}"
  );
}

/// pnas-new must declare the booleans its own style files switch.
///
/// The real class does `\RequirePackage{xifthen}` (pnas-new.cls L97) and then
/// `\newboolean{shortarticle}` and friends (L98-118). Our binding replaces the
/// class, so it has to do both: without them the FIRST line of
/// `pnasresearcharticle.sty` — `\setboolean{shortarticle}{true}` — raises
/// `Error:undefined:\setboolean` and is defined as `<ltx:ERROR/>`, the
/// article-type style unravels, and the document loses its tail with the
/// bibliography in it. The class ships with the paper and is absent from TeX
/// Live, so nothing else declares them.
///
/// 6 papers in the 2605+2606 cohort, every one `\documentclass{pnas-new}` and
/// every one 0 entries before: 2606.02411 0 -> 45, 2606.29674 0 -> 60,
/// 2605.07504 0 -> 53. Red/green is the bibliography length; 0 is red.
#[test]
fn bib_pnas_setboolean_keeps_the_document_tail() {
  let x = convert_to_xml_contrib("tests/cluster_regressions/bib_pnas_setboolean.tex");
  let n = x.matches("<bibitem").count();
  assert!(
    n >= 2,
    "pnas \\setboolean failure swallowed the bibliography: {n} entries\n{x}"
  );
}

/// achemso's `{tocentry}` must not swallow the rest of the document.
///
/// It used to be suppressed with `\begin{tocentry}` → `\iffalse` and
/// `\end{tocentry}` → `\fi`. Conditional skipping matches `\fi` by MEANING and
/// expands nothing on the way (TeX's rule, and `skip_conditional_body`'s), so
/// an `\end{tocentry}` whose macro *body* is `\fi` is invisible to it: the skip
/// ran to end of file and took the rest of the paper with it, `\bibliography`
/// included. It surfaced as `Error:expected:\fi \iffalse` pointing at EOF,
/// which reads like a source defect and is not one — the `\iffalse` was ours.
///
/// 42 of the 342 residual papers in the 2605+2606 bibliography-absence cohort
/// lost their whole bibliography to this one line. Witness 2606.14933
/// (0 -> 69 entries). Perl never reaches it: no achemso binding, OmniBus
/// fallback, `{tocentry}` simply undefined.
///
/// The body is skipped as RAW LINES (comment.sty's idiom), not digested:
/// digesting it and dropping the result turned three papers from "no
/// bibliography" into no OUTPUT at all — 2606.08929, 2606.12056, 2606.15422
/// went from 1 error to 513 and a fatal, because these graphics are TikZ /
/// `\includegraphics` blocks that error out of context.
///
/// Red/green is the bibliography length — 0 entries is red. The third
/// assertion keeps the suppression honest: the graphic's text must stay out of
/// the body.
#[test]
fn bib_achemso_tocentry_does_not_swallow_the_bibliography() {
  let x = convert_to_xml_contrib("tests/cluster_regressions/bib_achemso_tocentry.tex");
  let n = x.matches("<bibitem").count();
  assert!(
    n >= 2,
    "{{tocentry}} swallowed the bibliography: {n} entries\n{x}"
  );
  assert!(
    x.contains("Body cites"),
    "the document body after {{tocentry}} was swallowed:\n{x}"
  );
  assert!(
    !x.contains("graphic caption"),
    "the tocentry graphic leaked into the body:\n{x}"
  );
}

/// `\captionof{lstlisting}` must not swallow the rest of the document.
///
/// Perl's binding wraps the caption in the named environment — "it isn't
/// necessarily IN a figure or any float, so we'll wrap it in an otherwise empty
/// one!" (`caption.sty.ltxml` L124-125) — which is fatal when that environment
/// reads its body verbatim: `\begin{lstlisting}` makes listings scan the raw
/// INPUT for `\end{lstlisting}`, never the token stream, so it finds no
/// terminator and consumes the rest of the file. The tail — `\bibliography`
/// included — comes out as line-numbered listing text.
///
/// Real caption.sty never opens the environment: `\caption@of` is
/// `\setcaptiontype*{#2}#1` (caption.sty L391), i.e. it only sets the type, and
/// pdflatex renders such papers correctly.
///
/// The red/green signal is the bibliography length — 0 entries is red. Witness
/// 2606.08339: one such line cost all 30 of its entries (verified 0 -> 30).
/// OXIDIZED_DESIGN #89.
#[test]
fn bib_captionof_verbatim_env_does_not_swallow_the_bibliography() {
  let x = convert_to_xml("tests/cluster_regressions/bib_captionof_listing.tex");
  let n = x.matches("<bibitem").count();
  assert!(
    n >= 2,
    "\\captionof{{lstlisting}} swallowed the bibliography: {n} entries\n{x}"
  );
  assert!(
    x.contains("Tail text after the figure"),
    "the document tail after the figure was swallowed:\n{x}"
  );
}

/// A raw `\def\cite` must not displace LaTeXML's binding.
///
/// arXiv submissions ship their conference style, and under `--includestyles`
/// it is raw-loaded — aaai/iccc/flairs/kr/achicago/fixbib all `\def\cite`.
/// The replacement records no citation, so MakeBibliography selects nothing
/// and the References section renders empty while the body shows bold `?`
/// markers: "N bibentries, **0 cited**". The core `\cite` is now `locked`,
/// exactly as natbib locks its own variants (`natbib.sty.ltxml` L151), so raw
/// `.sty`/`.cls` and document redefinitions are ignored while native bindings
/// — which load UNLOCKED (`content.rs`, Perl `Package.pm:loadLTXML` L2318) —
/// still override freely.
///
/// Deliberately beyond Perl, and beyond the PDF: these submissions ship no
/// `.bbl` and arXiv does not run bibtex, so the official PDF has no reference
/// list either. Keeping the semantic `ltx:cite` is what makes the HTML usable.
/// 13 of 15 witnesses recovered, all 0 before: 2605.07102 (0 -> 50),
/// 2606.21959 (0 -> 54), 2605.00671 (0 -> 44), 2605.09519 (0 -> 24).
/// OXIDIZED_DESIGN #88; audit family F9(a).
#[test]
fn bib_raw_cite_redefinition_is_ignored() {
  let x = convert_and_post("tests/cluster_regressions/bib_cite_clobber.tex");
  assert!(
    !x.contains("CLOBBERED"),
    "a raw \\def\\cite displaced the binding:\n{x}"
  );
  // the bibliography did not survive the clobber attempt: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem key="knuth" xml:id="bib.bib1" fragid="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag></tags><bibblock> D. Knuth. </bibblock><bibblock>The TeXbook. </bibblock><bibblock>1984.</bibblock></bibitem>"##,
  );
}

/// The flip side of `bib_raw_cite_redefinition_is_ignored`: etoolbox's
/// `\pretocmd`/`\apptocmd` on the LOCKED core `\cite` must assign THROUGH the
/// lock. Unlike a raw `\def\cite`/`\renewcommand\cite` (which stays refused),
/// the hooks wrap the original via `\expandonce#2`, so they are non-destructive
/// and legitimate. Witness ar5iv 2606.01320 does
/// `\pretocmd{\cite}{\stepcounter{cite}}` then gates its whole bibliography on
/// `\ifnum\value{cite}>0`; pre-fix the refused assignment left the counter at 0
/// and the References vanished with no diagnostic. The hook opens a scoped
/// unlock window (`\lx@etb@unlock`/`\lx@etb@relock`, `etoolbox_sty.rs`). The
/// lock is Rust-only (OXIDIZED_DESIGN #88), so this accommodation is too.
#[test]
fn etoolbox_pretocmd_assigns_through_cite_lock() {
  let x = convert_to_xml("tests/cluster_regressions/etoolbox_pretocmd_cite_counter.tex");
  assert!(
    x.contains("GATED-REFERENCES-VISIBLE"),
    "\\pretocmd{{\\cite}}{{\\stepcounter{{cite}}}} was refused by the \\cite \
     CS-lock, so the counter stayed 0 and the counter-gated content vanished:\n{x}"
  );
}

/// natbib citations of a numeric `.bbl` must render as the bracketed number
/// `[N]`/`[N, M]`, not the raw citation key.
///
/// Witness arXiv:2308.06262 (html_feedback#62): `neurips_2023.sty` loads natbib
/// in its default author-year mode, `\bibliographystyle{unsrt}` sits AFTER all
/// the `\cite`s, and the shipped `.bbl` is numeric (plain `\bibitem{key}`, no
/// `[author(year)]` label). Real pdflatex/bibtex handle this via natbib's
/// `\NAT@force@numbers`: a numeric `.bbl` forces numbers mode GLOBALLY, so every
/// `\cite` prints `[N]` regardless of the late `\bibliographystyle`. Golden
/// pdflatex: `[1]`, `[2]`, `[1, 2]`.
///
/// Single-pass LaTeXML freezes the bibref's author-year `show` at `\cite` time,
/// and Perl `CrossRef.pm:542` keeps it (its `|| $keytag` guard is always
/// satisfied), so BOTH engines render the raw key (`alpha ()` / `alpha `). This
/// is the surpass-Perl fix (OXIDIZED_DESIGN #123, KNOWN_PERL_ERRORS #89): when a
/// frozen author-year bibref resolves to entries that are all numeric-only, we
/// collapse to natbib's bracketed number.
#[test]
fn cluster_bib_natbib_late_numeric_style_forces_numbers() {
  // Text content of each `<cite>` in document order, inner tags stripped and
  // whitespace normalized ("[<ref>1</ref>, <ref>2</ref>]" -> "[1, 2]").
  fn cite_texts(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find("<cite") {
      let after = &rest[i..];
      let open_end = after.find('>').map(|e| e + 1).unwrap_or(after.len());
      let close = after.find("</cite>").unwrap_or(after.len());
      let inner = &after[open_end..close.max(open_end)];
      let (mut txt, mut depth) = (String::new(), 0);
      for c in inner.chars() {
        match c {
          '<' => depth += 1,
          '>' => depth -= 1,
          _ if depth == 0 => txt.push(c),
          _ => {},
        }
      }
      out.push(txt.split_whitespace().collect::<Vec<_>>().join(" "));
      rest = &after[close.min(after.len())..];
      rest = rest.strip_prefix("</cite>").unwrap_or(rest);
    }
    out
  }
  let x = convert_and_post("tests/cluster_regressions/natbib_late_numeric_style.tex");
  assert_eq!(
    cite_texts(&x),
    vec!["[1]", "[2]", "[1, 2]"],
    "numeric .bbl cited before a late \\bibliographystyle{{unsrt}} must render \
     as the bracketed number, not the raw key:\n{x}"
  );
}

/// arXiv/html_feedback#6742 — a CVPR paper's References showed author-year labels
/// ("Mo et al. [2022]") instead of the numeric `[N]` its PDF prints.
///
/// `cvpr.sty` does `\RequirePackage[numbers,sort&compress]{natbib}` (cvpr.sty L37),
/// so pdflatex+bibtex render numeric citations and a numeric References list. Perl
/// has no cvpr binding, raw-loads cvpr.sty, and gets `numbers` from that first
/// natbib load. Our contrib cvpr binding eagerly pre-loaded natbib WITHOUT options
/// (`cvpr_sty.rs` L30) BEFORE the raw cvpr.sty's `[numbers]` load, which then no-ops
/// as a repeat load (classic `\DeclareOption` clash-and-drop) — leaving `CITE_STYLE`
/// at the default `authoryear`. The fix mirrors the `xcolor` pre-load right above it
/// (which already passes `[dvipsnames,table]` for the same reason): pre-load natbib
/// with the `[numbers,sort&compress]` options cvpr always uses. GENUINE-RUST-ONLY.
#[test]
fn cvpr_natbib_numbers_option_forces_numeric_labels() {
  let x = convert_to_xml_contrib("tests/cluster_regressions/cvpr_natbib_numbers.tex");
  // Bibliography labels are the entry NUMBER `[N]`, not the author-year form.
  assert!(
    x.contains(r#"<tag role="refnum">[1]</tag>"#) && x.contains(r#"<tag role="refnum">[2]</tag>"#),
    "cvpr's [numbers]natbib must label the References [1]/[2], not author-year:\n{x}"
  );
  assert!(
    !x.contains(r#"<tag role="refnum">Mo et al."#),
    "the author-year refnum label leaked — numbers mode was not applied:\n{x}"
  );
  // The inline \cite is in numbers mode too (show="Number"), not author-year.
  assert!(
    x.contains(r#"show="Number""#) && !x.contains(r#"show="Authors Phrase1YearPhrase2""#),
    "inline citations stayed in author-year mode:\n{x}"
  );
}

/// arXiv/html_feedback#6876 (arXiv:2311.15365v3): the witness's biblatex
/// `\DeclareSourcemap{…\maps{…\map{…\step[…\regexp{…}]}}}` block preceded a
/// preamble that an older binary dumped literally into the body (the reporter saw
/// the raw source start exactly at `\DeclareSourcemap\maps`). Guard that the
/// sourcemap block is consumed and the body after it survives, with none of its
/// internals (`\regexp`/`\maps`/`\step`) leaking into the document.
#[test]
fn biblatex_declaresourcemap_does_not_leak_the_preamble() {
  let x = convert_to_xml_contrib("tests/cluster_regressions/biblatex_sourcemap.tex");
  for leak in [
    "DeclareSourcemap",
    "regexp",
    "\\maps",
    "\\step",
    "fieldsource",
  ] {
    assert!(
      !x.contains(leak),
      "the biblatex sourcemap preamble leaked `{leak}` into the document:\n{x}"
    );
  }
  assert!(
    x.contains("BODYAFTERSOURCEMAP"),
    "the document body after the \\DeclareSourcemap block was lost:\n{x}"
  );
}

/// A `refcontext` block must not eat the `\printbibliography` inside it, and
/// `\addbibresource` must accept its optional argument.
///
/// Both are argument-signature bugs in surrogate code Perl does not have.
/// `\refcontext`/`\newrefcontext` read a mandatory group ONLY IF one follows —
/// `\refcontext@i` guards it with `\@ifnextchar\bgroup` and supplies `{}`
/// itself otherwise (biblatex L10437-10445) — so declaring the group
/// unconditionally made the noop swallow whatever came next, which in the
/// idiomatic block IS the bibliography:
///
/// ```text
/// \begin{refcontext}[sorting=nyt]
///     \printbibliography
/// \end{refcontext}
/// ```
///
/// And `\blx@addbib` does `\@ifnextchar[` before the resource
/// (biblatex L11285-11288), so `\addbibresource[location=local]{refs.bib}` is
/// valid; without the `[]` the `[` became the resource name.
///
/// Both lost the whole bibliography in silence. Witnesses 2606.11276 (0 -> 24
/// entries), 2606.02676 (0 -> 93), 2605.27263 (0 -> 58). Audit family F4(a)/(b).
#[test]
fn biblatex_refcontext_block_keeps_its_printbibliography() {
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/biblatex_ay/refctx.tex");
  // refcontext swallowed \\printbibliography — no bibliography at all: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="smith2020" type="article" xml:id="bib.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_author" role="authors">Smith</tag><tag class="ltx_bib_year" role="year">2020</tag><tag class="ltx_bib_title" role="title">A study of things</tag><tag class="ltx_bib_author-year" role="refnum">Smith (2020)</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">J. Smith</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A study of things</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal of Testing</text> <text class="ltx_bib_volume">12</text>, <text class="ltx_bib_pages">pp. 1–20</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  assert!(
    x.contains("Smith"),
    "the cited entry is missing from the bibliography:\n{x}"
  );
}

/// bibunits' `\putbib` inputs the per-unit `bu<N>.bbl`.
///
/// The real package does exactly that (`bibunits.sty` L324-330): the optional
/// argument only feeds the `.aux` `\bibdata` record, then
/// `\@input@{\@bibunitname.bbl}` runs unconditionally — the same shape
/// `\bibliography` has with `\jobname.bbl`. Perl's binding
/// (`bibunits.sty.ltxml` L78) routes to `\lx@bibliography` only, so it looks
/// for a `.bib` that arXiv submissions do not ship (they ship the generated
/// `bu1.bbl`/`bu2.bbl`, because arXiv does not run bibtex) and the References
/// section comes out empty.
///
/// 15 papers measured across the 2605+2606 sandboxes, every one 0 entries
/// before and complete after — 2606.04416 (79), 2606.28854 (180), 2605.21570
/// (46 = bu1's 34 + bu2's 12, matching each unit's own
/// `\begin{thebibliography}{N}`). Audit family F3(c); OXIDIZED_DESIGN #87.
#[test]
fn bibunits_putbib_reads_the_per_unit_bbl() {
  let x = convert_to_xml("tests/cluster_regressions/bblbib/bibunits.tex");
  assert!(
    x.contains("First unit reference"),
    "\\putbib did not input bu1.bbl, got:\n{x}"
  );
}

/// A bibliography file that cannot be found must be an **Error**, not an Info.
///
/// Perl raises `Error:missing_file` (`Post/MakeBibliography.pm` L138-140) and
/// then falls through to the `Info:expected` below it, so both reach the log.
/// This port hoisted the raw-`.bib` lookup out of that branch and lost the
/// raise, leaving only the Info — which is why a whole family of lost
/// bibliographies reported telemetry `ok` and stayed invisible to every
/// error-keyed sweep: 14 silent papers in the 2605+2606 sandboxes and 691
/// corpus-wide. Witness 2606.04416 (bibunits — the shipped `bu1.bbl` is never
/// consulted and the named `.bib` does not exist; Perl loses the bibliography
/// too, but says so). Audit family F2.
#[test]
fn bib_missing_file_is_an_error_not_just_an_info() {
  let (_xml, log) = convert_and_post_logging("tests/cluster_regressions/bib_missing_file.tex");
  assert!(
    log.contains("Error:missing_file:"),
    "a missing bibliography must raise Error:missing_file, log was:\n{log}"
  );
  // The name that could not be resolved has to be in the message — a bare
  // "couldn't find a bibliography" is not actionable for a multi-`.bib`
  // document. (Perl's `Info:expected` fallthrough is emitted too, but Info
  // sits below this harness's log threshold, so it is not asserted here.)
  assert!(
    log.contains("no_such_bibliography_file"),
    "the raise must name the unresolved bibliography, log was:\n{log}"
  );
  assert_eq!(latexml::util::test::error_count(&log), 1, "{log}");
  assert!(!log.contains("Fatal:"), "{log}");
}

/// A biber `.bbl` with more than one `\datalist` (biblatex's apa style asks for
/// two sorting schemes, so the same references are emitted twice) used to hang
/// the engine: each `\enddatalist` expanded to a bare
/// `\thebibliography…\endthebibliography`, neither of which opens a group, so
/// the second one re-entered `setupPseudoBibitem` while the first arming was
/// live and captured `\save@bibitem` ← `\restoring@bibitem` — a self-referential
/// `\let` that expands forever (`Fatal:Timeout:TokenLimit`, 1e9 tokens).
/// The blank line after `\printbibliography` covers the second half: a `\par`
/// there must not deposit a stray empty bibitem outside the biblist. Witness:
/// arXiv 2605.17646 (Perl converts it — its biblatex binding never defines
/// `\printbibliography`, so upstream never reaches this — but Perl hangs
/// identically on the bare-CS form; KNOWN_PERL_ERRORS #57).
///
/// `\printbibliography` prints ONE of the datalists, the default refcontext's
/// (`nyt/global//global/global/global`; biblatex-apa's `nyt/apasortcite//…`
/// sorts citations), as biblatex does — each of its entries once, as an
/// `ltx:bibentry` MakeBibliography formats (biblatex_sty.rs `bbl_flush`); no
/// `\bibitem` machinery is involved.
#[test]
fn cluster_biblatex_two_datalists() {
  let x =
    convert_to_xml_contrib_clean("tests/cluster_regressions/biblatex_two_datalists/twolists.tex");
  // One bibliography, of the default refcontext's datalist.
  assert_eq!(
    x.matches("<bibliography").count(),
    1,
    "expected the one <bibliography> \\printbibliography prints:\n{x}"
  );
  assert_eq!(
    x.matches("<biblist>").count(),
    1,
    "expected one <biblist>:\n{x}"
  );
  // Its 2 entries, once each, and NOT a stray bibitem from the trailing blank line.
  assert_eq!(
    x.matches("<bibentry ").count(),
    2,
    "expected exactly the 2 entries of the printed datalist:\n{x}"
  );
  assert_eq!(x.matches("<bibitem").count(), 0, "a stray bibitem:\n{x}");
}
/// biblatex must NOT globally define `\type` (nor `\subtype`). Real biblatex
/// defines `\def\type#1{type=#1}` only inside a `\begingroup` bibliography-filter
/// body (biblatex.sty L9380-9388), so in the document body `\type` is undefined
/// and a user's `\newcommand{\type}{\mathrm{type}}` — a ubiquitous math macro —
/// takes effect. Our binding mirrored ar5iv's global `DefMacro('\type{}',
/// Tokens())`, an arg-grabbing noop that shadowed the user macro AND ate the
/// token after it: `\(\type\)` consumed the closing `\)`, inline math never
/// closed, and every following display equation nested as `<ltx:equation> isn't
/// allowed in <ltx:XMath>` — the document came out "half missing". The `_clean`
/// helper's 0-error gate is the red→green signal. arXiv/html_feedback#6681,
/// witness 2606.22155.
#[test]
fn biblatex_does_not_shadow_user_type_macro() {
  let x = convert_to_xml_contrib_clean("tests/cluster_regressions/biblatex_type_macro_math.tex");
  // The content AFTER the display equation survives (math mode closed) — the
  // "half missing" symptom is gone.
  assert!(
    x.contains("Body text after the display equation"),
    "content after the display equation was swallowed (math mode left open):\n{x}"
  );
  // The user's `\type` rendered as its math (`\mathrm{type}`), and the display
  // equation is a proper sibling equation, not a malformed nested one.
  assert!(
    x.contains("type") && x.matches("<equation").count() == 1,
    "expected the user \\type to render and exactly one display <equation>:\n{x}"
  );
}
/// arXiv/html_feedback#6797 — an author-year bibliography built from a `.bib`
/// used the FULL author list as the entry's refnum LABEL (5104 characters on the
/// witness, arXiv 2607.21432); and because the author-year branch also skipped
/// the first block, the authors appeared ONLY there.
///
/// pdflatex is the ground truth for the shape: `aa.bst` over the witness emits
/// `\bibitem[{Abitbol {et~al.}(2025)Abitbol, …all surnames…}]` — natbib's SHORT
/// form is the citation label, the long list is only natbib's optional
/// full-author form and is never printed — and shows the authors in the entry
/// BODY. Perl is byte-identical to the old Rust (`do_names` truncates only for a
/// literal BibTeX `and others`), so this is a deliberate divergence,
/// OXIDIZED_DESIGN #71.
#[test]
fn cluster_bib_long_author_list_refnum() {
  let x = convert_and_post("tests/cluster_regressions/bib_long_author_list.tex");
  // The refnum tag of the <bibitem> that carries a given entry's title. NOTE
  // the refnum is pushed LAST within <tags>, so it follows the title — scope to
  // the enclosing bibitem rather than searching backwards from the title.
  // Search the bibliography only: every citation link carries its entry's
  // title as `title=` (Perl CrossRef.pm:555-557), ahead of the list.
  let bib = x.find("<bibliography").expect("a bibliography");
  let refnum = |title: &str| -> String {
    let i = bib
      + x[bib..]
        .find(title)
        .unwrap_or_else(|| panic!("no entry titled {title} in:\n{x}"));
    let start = x[..i].rfind("<bibitem").unwrap_or(0);
    let end = x[start..]
      .find("</bibitem>")
      .map(|e| start + e)
      .unwrap_or(x.len());
    let s = start
      + x[start..end]
        .find(r#"role="refnum""#)
        .unwrap_or_else(|| panic!("no refnum in the bibitem for {title}:\n{x}"));
    let open = x[s..].find('>').expect("tag open") + s + 1;
    let close = x[open..].find("</tag>").expect("tag close") + open;
    let (mut out, mut depth) = (String::new(), 0);
    for c in x[open..close].chars() {
      match c {
        '<' => depth += 1,
        '>' => depth -= 1,
        _ if depth == 0 => out.push(c),
        _ => {},
      }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
  };
  // >2 authors: the label is natbib's short form, NOT the full list.
  assert_eq!(
    refnum("science goals and forecasts"),
    "Abitbol et al. (2025)",
    "long-author label:\n{x}"
  );
  // 2 and 1 author are unaffected by the short form.
  assert_eq!(
    refnum("On examples"),
    "Jones and Brown (2019)",
    "2-author:\n{x}"
  );
  assert_eq!(
    refnum("A single-author paper"),
    "Berg (2018)",
    "1-author:\n{x}"
  );
  // A literal BibTeX `and others` already produced "et al." — still does.
  //
  // The needle is the SENTENCE-CASED title ("BibTeX" -> "bibtex"): `.bib` field
  // values now go through the engine's `\bib@@title`, which re-cases per
  // `BibTeX_title_case` exactly as Perl does (BibTeX.pool.ltxml L281-333). The
  // deleted string route left the author's capitalization alone, so this needle
  // used to read "BibTeX". Verified against same-host `latexmlc`: all four
  // rendered titles are byte-identical between the engines.
  assert_eq!(
    refnum("An explicit bibtex others entry"),
    "Smith et al. (2020)",
    "explicit others:\n{x}"
  );
  // The full author list must NOT be lost: with a short label the first block
  // (the authors) is no longer redundant and must appear in the entry body.
  assert!(
    x.contains("Abril-Cabezas") && x.contains("Agrawal"),
    "the full author list must survive in the entry body:\n{x}"
  );
  // ...but the RENDERED first block must not re-print the year the label
  // already carries. Perl dropped the whole block to avoid that redundancy; we
  // keep it and drop only its year field, matching the shipped biblatex
  // author-year rendering (`[Smith (2020)] John Smith “A study…”`).
  //
  // Scoped to the first <bibblock> on purpose: `2025` also legitimately occurs
  // as the `<tags>` metadata year (CrossRef reads it, and the numeric style
  // emits it too), in `key="Collab2025"`, and as this entry's journal VOLUME.
  let first_block = {
    let i = bib + x[bib..].find("science goals and forecasts").expect("entry");
    let start = x[..i].rfind("<bibitem").expect("bibitem start");
    let b = start + x[start..].find("<bibblock").expect("first bibblock");
    let e = b + x[b..].find("</bibblock>").expect("bibblock end");
    &x[b..e]
  };
  assert!(
    first_block.contains(r#"class="ltx_bib_author""#),
    "the first block should carry the authors:\n{first_block}"
  );
  assert!(
    !first_block.contains(r#"class="ltx_bib_year""#),
    "the first block must not re-emit the year the label already carries:\n{first_block}"
  );
}
/// biblatex author-year support (ar5iv-bindings PRs #20/#21 + repair
/// 0911aec): style=apa documents with a biber .bbl get "Surname (Year)"
/// labels, one schema-valid role-tagged <ltx:tags> per bibitem, and the
/// three citation families; style=numeric documents keep sequential
/// labels, core [ ] brackets, and plain-\cite fallbacks (multicite keys
/// comma-joined). The `.bbl`'s entries are formatted in post by
/// MakeBibliography's author-year path, as a `.bib`'s are (biblatex_sty.rs
/// `bbl_flush`), so the tags are those of the formatted bibitems.
#[test]
fn cluster_biblatex_authoryear() {
  let p = convert_and_post_contrib_clean("tests/cluster_regressions/biblatex_ay/ay.tex");
  // Structured tags with author/year roles (single-author, 2-author "and",
  // 3+-author "et al." short form vs full list, prefix-name surname).
  for (tag, what) in [
    (
      r#"<tag class="ltx_bib_year" role="year">2020</tag>"#,
      "year tag",
    ),
    (
      r#"<tag class="ltx_bib_author" role="authors">Smith</tag>"#,
      "authors tag",
    ),
    (
      r#"<tag class="ltx_bib_author-year" role="refnum">Smith (2020)</tag>"#,
      "refnum tag",
    ),
    (
      r#"<tag class="ltx_bib_author" role="authors">Jones and Brown</tag>"#,
      "2-author tag",
    ),
    (
      r#"<tag class="ltx_bib_author" role="authors">Adams<text class="ltx_bib_etal"> et al.</text></tag>"#,
      "et-al short form",
    ),
    (
      r#"<tag class="ltx_bib_author" role="fullauthors">Adams, Baker and Clark</tag>"#,
      "fullauthors",
    ),
    (
      r#"<tag class="ltx_bib_author" role="authors">van den Berg</tag>"#,
      "prefix-name surname",
    ),
  ] {
    assert!(p.contains(tag), "{what} missing:\n{p}");
  }
  let x = convert_to_xml_contrib("tests/cluster_regressions/biblatex_ay/ay.tex");
  // Citation families: parenthetical vs textual vs bare, with show= specs.
  assert!(
    x.contains("citemacro_citep"),
    "parenthetical cite class missing:\n{x}"
  );
  assert!(
    x.contains("citemacro_citet"),
    "textual cite class missing:\n{x}"
  );
  assert!(
    x.contains(r#"show="Authors Phrase1{}{}YearPhrase2""#),
    "textual show spec missing:\n{x}"
  );
  assert!(
    x.contains(r#"show="FullAuthorsPhrase1{}{}Year""#),
    "starred full-author show missing:\n{x}"
  );
  // Multicite: two bibrefs inside one cite, "; "-joined.
  assert!(
    x.contains(r#"bibrefs="smith2020""#) && x.contains(r#"bibrefs="jones2019""#),
    "multicite per-group bibrefs missing:\n{x}"
  );
  // arxiv-readability#10 / ar5iv-bindings#4: \parencite[see][]{key} — a
  // present-but-EMPTY second optional must NOT demote the prenote to a
  // postnote ("(see Smith, 2020)", never "(Smith, 2020, see)").
  assert!(
    x.matches("(see ").count() >= 2,
    "issue-4 prenote missing:\n{x}"
  );
  assert!(
    !x.contains(", see)"),
    "issue-4 prenote demoted to postnote:\n{x}"
  );

  let x = convert_to_xml_contrib("tests/cluster_regressions/biblatex_ay/num.tex");
  // Numeric style: sequential labels, NO author-year relabeling, and the
  // fallback \cite path (keys preserved). A multicite list sets each group's
  // label apart by numeric.cbx:6's `\multicitedelim` ", " in one pair of brackets
  // (numeric.cbx:156), not every key in one `\cite` as Perl's `_joined_keys`
  // (KNOWN_PERL_ERRORS #1477).
  assert!(
    x.contains(r#"bibrefs="smith2020""#),
    "numeric fallback lost keys:\n{x}"
  );
  assert!(
    x.contains(
      r#"Multi: <cite class="ltx_citemacro_cite">[<bibref bibrefs="smith2020" separator="," yyseparator=","/>, <bibref bibrefs="jones2019" separator="," yyseparator=","/>]</cite>."#
    ),
    "numeric multicite groups not set apart by the style's delimiter:\n{x}"
  );
  assert!(
    !x.contains("Smith, 2020"),
    "numeric doc must not get author-year labels:\n{x}"
  );
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/biblatex_ay/num.tex");
  // (Its bibitems carry `authors`/`fullauthors` tags, as every formatted entry
  // does — MakeBibliography.pm:431-448 — but its labels are numbers.)
  assert!(
    !x.contains("ltx_bib_author-year"),
    "numeric doc must not get author-year labels:\n{x}"
  );
  assert!(
    x.contains(r#"<tag class="ltx_bib_key" close="]" open="[" role="refnum">1</tag>"#),
    "numeric doc must get sequential labels:\n{x}"
  );
}

/// A biblatex *style/variant* package — `biblatex-chicago` here, but the whole
/// `biblatex-<style>` family (`-apa`/`-ieee`/`-nature`/`-science`/`-phys`/…) —
/// must load the biblatex binding, because each such `.sty` in reality does
/// `\RequirePackage{biblatex}` and then only configures it. Its configuration
/// commands (`\DeclareFieldFormat`, `\DeclareFieldAlias`) run in the preamble,
/// so if the variant name is unbound they are undefined at use, and every biber
/// `.bbl` `\endinput`s itself at its `\@ifundefined{ver@biblatex.sty}` guard —
/// emptying the References list outright. html_feedback #6601, witness arXiv
/// 2605.11180 (`\usepackage[authordate,backend=biber]{biblatex-chicago}` via
/// `biblatex-aer.tex`): 13 errors and 0 bibitems before the fix, 0 errors and a
/// full bibliography after. Guards both halves: the preamble `\DeclareFieldFormat`
/// does not leak/error, and the `.bbl` renders its entries.
#[test]
fn cluster_bib_biblatex_variant_loads_and_renders() {
  let x = convert_to_xml_contrib("tests/cluster_regressions/biblatex_ay/chicago.tex");
  assert!(
    !x.contains("DeclareFieldFormat"),
    "preamble \\DeclareFieldFormat leaked raw / errored (biblatex-chicago did not load biblatex):\n{x}"
  );
  assert!(
    x.contains(r#"<bibentry key="smith2020""#),
    "biblatex-chicago produced no References (biber .bbl guard emptied the list):\n{x}"
  );
  assert!(
    x.contains("Smith"),
    "biblatex-chicago bibitem missing its author text:\n{x}"
  );
}

/// apacite spells its citation pre-note in ANGLE brackets:
/// `\cite<pre-note>[post-note]{key-list}` (apacite.sty L259-311 dispatch
/// `\@ifnextchar< {\@cite} {\@cite<>}`, L313-327 `\def\@cite<#1>`). Without that
/// form the kernel/natbib `\cite` takes the single token `<` as its whole key
/// list: the citation renders as a dangling `[<]`, the REAL keys are never cited
/// (so they are silently absent from the References) and `see>` leaks into the
/// body text. Witness 2605.10951 (`\cite<see>{Gangopadhyay02,Ferris25}`,
/// agujournal2019), 2606.16518, 2606.19048, 2606.21531, 2606.24563.
///
/// Guards BOTH halves of the fix: the pre-note form resolves its keys, AND the
/// pre-note-ABSENT case does not swallow a later `>`. The latter is why this
/// uses the real `OptionalAngled` parameter type rather than
/// `OptionalMatch:< OptionalUntil:>` — `Until` never checks for the OPENING
/// delimiter, so with no `<` it scanned to the next `>` anywhere downstream and
/// `\citeA{Gangopadhyay02} and $a > b$` reported the key as `b`.
#[test]
fn apacite_angled_prenote_cites_keys_and_does_not_swallow_gt() {
  let x = convert_to_xml_contrib("tests/cluster_regressions/cite_angled_prenote/ap.tex");
  // `\cite<see>{Gangopadhyay02,Ferris25}` cites BOTH real keys, not `<`.
  assert!(
    x.contains("Gangopadhyay02,Ferris25"),
    "\\cite<see>{{...}} lost its keys (apacite angle-bracket pre-note):\n{x}"
  );
  assert!(
    !x.contains(r#"bibrefs="&lt;""#) && !x.contains(r#"bibrefs="<""#),
    "`<` was parsed as the citation key list:\n{x}"
  );
  // Pre-note absent + a later `>`: the cite keeps its key and the math survives.
  assert!(
    !x.contains(r#"bibrefs="b""#),
    "an absent angle pre-note swallowed the cite and the following `$a > b$`:\n{x}"
  );
}
/// Real sn-jnl.cls loads natbib for EVERY reference style (L1649/1652/1662/…:
/// `\usepackage[numbers,sort&compress]{natbib}` / `\usepackage[authoryear]{natbib}`),
/// but our binding `LoadClass!("OmniBus")`es — which short-circuits the
/// unbound-class dependency scan — and OmniBus only `def_autoload`s natbib off
/// `\citet`/`\citep`/`\citeyear`/…, deliberately NOT off `\cite` (the kernel
/// already defines it). So a paper citing solely via natbib's TWO-optional
/// `\cite[pre][post]{keys}` never triggered the autoload and the kernel's
/// single-optional `\cite[] Semiverbatim` read `[` as the whole key list — the
/// real keys were dropped (silently absent from the References) and `]{keys}`
/// leaked as body text. Witness 2605.23484 (sn-mathphys-num), 2606.10002
/// (sn-basic), 2606.10215, 2606.11534.
#[test]
fn sn_jnl_natbib_two_optional_cite_keeps_its_keys() {
  let x = convert_to_xml_contrib("tests/cluster_regressions/sn_jnl_cite/sn.tex");
  assert!(
    x.contains("Melrose1980"),
    "sn-jnl `\\cite[e.g.][]{{Melrose1980}}` lost its key (natbib not loaded):\n{x}"
  );
  assert!(
    !x.contains(r#"bibrefs="[""#) && !x.contains(r#"bibrefs="&#91;""#),
    "`[` was parsed as the citation key list — natbib's two-optional \
     \\cite[pre][post]{{keys}} did not parse:\n{x}"
  );
  assert!(
    x.contains("Zhang2021"),
    "`\\cite[see][chap.~2]{{Zhang2021}}` lost its key:\n{x}"
  );
}
/// amsrefs writes the bibliography INTO the document —
/// `\begin{bibdiv}\begin{biblist}\bib{key}{article}{...}` — instead of into an
/// external `.bib`. The engine digests that correctly into
/// `ltx:biblist`/`ltx:bibentry` (see the `amsrefs_basic` structure test), but
/// upstream `MakeBibliography::getBibEntries` collects entries ONLY from
/// `getBibliographies()`, which resolves `//ltx:bibliography/@files` — an
/// amsrefs bibliography has no `@files`, so nothing is collected, and `process`
/// then executes its unconditional `removeNodes(//ltx:bibentry)`, deleting every
/// entry it never converted. The whole bibliography vanishes with ZERO errors:
/// empty References plus every `\cite` dangling.
///
/// PARITY with installed AND vendored Perl 0.8.8 (rev 51fea96a) — fixed here
/// rather than reproduced (OXIDIZED_DESIGN #57, KNOWN_PERL_ERRORS #49).
/// Witness 2605.01646 (AIPFa.tex; Perl: 0 bibitems / 81 dangling citations,
/// Rust now 23 / 0), 2605.00783, 2605.03852.
///
/// NOTE the structure test `amsrefs_basic` asserts only on the ENGINE's XML and
/// so never exercised MakeBibliography — which is exactly how this stayed
/// silent. This test runs the full pipeline.
#[test]
fn amsrefs_inline_bibliography_is_not_dropped() {
  let x = convert_and_post("tests/cluster_regressions/amsrefs_inline_bibliography.tex");
  // The inline entries became real bibitems (post ran and collected them).
  // amsrefs inline bibliography was dropped whole — no bibitem survived: the WHOLE <bibitem> of Bartnik is pinned,
  // third as amsrefs prints it (the oracle for the order: pdflatex, 3 passes, prints Bei87, JS20, Bar86). Its refnum
  // `3` is a known gap: the fixture loads amsrefs' `alphabetic` option, so the PDF labels it [Bar86] (amsrefs.sty:1113,
  // row AMSREFSALPHA). Its id is its own (`bib.bib3`, with the `fragid` that gives the HTML list item its id): the
  // inline entry releases its id before formatting (make_bibliography.rs `process`); it had been renamed `bib.bib3a`
  // on a clash with the entry, and every citation link to it dangled.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[r#"key="Bartnik""#],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib3" key="Bartnik" type="article" xml:id="bib.bib3"><tags><tag class="ltx_bib_number" role="number">3</tag><tag class="ltx_bib_author" role="authors">Bartnik</tag><tag class="ltx_bib_year" role="year">1986</tag><tag class="ltx_bib_title" role="title">The mass of an asymptotically flat manifold</tag><tag class="ltx_bib_key" close="]" open="[" role="refnum">3</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">R. Bartnik</text><text class="ltx_bib_year"> (1986)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">The mass of an asymptotically flat manifold</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Comm. Pure Appl. Math.</text>, <text class="ltx_bib_pages">pp. 661–693</text>.</bibblock><bibblock xml:space="preserve">External Links: <text class="ltx_bib_links"><ref class="ltx_bib_external" href="https://doi.org/10.1002/cpa.3160390505">Link</ref>,<text class="ltx_bib_external">Review <ref class="ltx_mathreviews" href="http://www.ams.org/mathscinet-getitem?mr=849427">MathReviews</ref></text></text></bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  // Both entries, with their content, are present. amsrefs titles keep their
  // case ("On Examples"; OXIDIZED_DESIGN #201 — Perl sentence-cased them).
  for needle in ["Beilinson", "Height pairing", "On Examples", "Smith"] {
    assert!(
      x.contains(needle),
      "amsrefs entry content `{needle}` missing from the References:\n{x}"
    );
  }
  // No leftover uncollected bibentry (they were converted, not deleted).
  assert!(
    !x.contains("<bibentry"),
    "an ltx:bibentry survived unconverted:\n{x}"
  );
  // A `\bib` field value is TeX, not literal text: Perl `BibTeX.pool.ltxml`
  // `\bibentry@create` (L134-166) hands the assembled entry to a fresh Mouth, so
  // `\ndash`/`\MR{…}` tokenize as control sequences. Building a pre-tokenized
  // catcode-12 stream instead leaked them verbatim (`661\ndash693` and the OT1
  // rendering `Review “MR–849427˝`) and left `pages` empty. Witness 2508.17585.
  assert!(
    x.contains("661–693"),
    "`pages={{661\\ndash 693}}` did not render as an en-dashed range — the field \
     value never reached the handlers as live TeX:\n{x}"
  );
  // MakeBibliography must clone bib-review's CHILDREN (Perl `do_links`
  // L655-667 `cloneNodes($node->childNodes)`), not collapse them to text, or
  // the `\MR` MathSciNet link is dropped on the floor.
  assert!(
    x.contains("mathscinet-getitem?mr=849427"),
    "the `review={{\\MR{{849427}}}}` MathSciNet link vanished — bib-review's \
     children were flattened to plain text:\n{x}"
  );
}

/// The keys of each bibliography's items, in order (one list per `<bibliography>`).
fn bibliography_keys(x: &str) -> Vec<Vec<String>> {
  x.split("<bibliography")
    .skip(1)
    .map(|bib| {
      bib
        .match_indices("<bibitem ")
        .filter_map(|(at, _)| {
          let tag = &bib[at..at + bib[at..].find('>')?];
          let key = tag.split(" key=\"").nth(1)?;
          key.split('"').next().map(str::to_string)
        })
        .collect()
    })
    .collect()
}

/// An amsrefs `biblist` typesets every `\bib` in it, cited or not (1012.2719: 34 entries, 29 cited, the PDF lists 34):
/// the document's own inline entries are its References, not a library to select the cited ones from (63g). Repro
/// index-bib/amsrefs_uncited_entries_kept.
#[test]
fn amsrefs_uncited_entries_kept() {
  let (x, log) =
    convert_and_post_logging("tests/cluster_regressions/amsrefs_uncited_entries_kept.tex");
  assert_eq!(
    (
      latexml::util::test::error_count(&log),
      latexml::util::test::warning_count(&log)
    ),
    (0, 0),
    "{log}"
  );
  assert_eq!(bibliography_keys(&x), [["Able", "Baker", "Cole"]], "{x}");
}

/// 65r: amsrefs.sty:1291-1340 `\bibselect{db}` reads the `\bib` records of `db.ltb` and prints the cited ones, as a
/// library (witness 1904.05225, `CF.ltb`). Repro index-bib/amsrefs_bibselect_database.
#[test]
fn amsrefs_bibselect_database() {
  let (x, log) =
    convert_and_post_logging("tests/cluster_regressions/amsrefs_bibselect_database.tex");
  assert_eq!(
    (
      latexml::util::test::error_count(&log),
      latexml::util::test::warning_count(&log)
    ),
    (0, 0),
    "{log}"
  );
  assert_eq!(bibliography_keys(&x), [["A"]], "{x}");
}

/// 65r: `\bibselect*` keeps every record of the database (amsrefs.sty:1291-1296 `\copy@bibdef`). Repro
/// index-bib/amsrefs_bibselect_star_database.
#[test]
fn amsrefs_bibselect_star_database() {
  let (x, log) =
    convert_and_post_logging("tests/cluster_regressions/amsrefs_bibselect_star_database.tex");
  assert_eq!(
    (
      latexml::util::test::error_count(&log),
      latexml::util::test::warning_count(&log)
    ),
    (0, 0),
    "{log}"
  );
  assert_eq!(bibliography_keys(&x), [["A", "B"]], "{x}");
}

/// 63g: each amsrefs bibliography prints its own entries — two `bibdiv`s, two lists — not every inline entry of the
/// document. Repro index-bib/amsrefs_two_bibdivs_each_their_own.
#[test]
fn amsrefs_two_bibdivs_each_their_own() {
  let (x, log) =
    convert_and_post_logging("tests/cluster_regressions/amsrefs_two_bibdivs_each_their_own.tex");
  assert_eq!(
    (
      latexml::util::test::error_count(&log),
      latexml::util::test::warning_count(&log)
    ),
    (0, 0),
    "{log}"
  );
  assert_eq!(
    bibliography_keys(&x),
    [["Able", "Baker"], ["Cole", "Dunn"]],
    "{x}"
  );
}

/// 63g: a citation whose key differs from its `\bib` only in case (`\cite{able}`, `\bib{Able}`) is that entry, printed
/// once (under the key as cited, as any cited entry is) and reported missing by no one. Repro
/// index-bib/amsrefs_case_variant_cite.
#[test]
fn amsrefs_case_variant_cite() {
  let (x, log) =
    convert_and_post_logging("tests/cluster_regressions/amsrefs_case_variant_cite.tex");
  assert_eq!(
    (
      latexml::util::test::error_count(&log),
      latexml::util::test::warning_count(&log)
    ),
    (0, 0),
    "{log}"
  );
  assert_eq!(bibliography_keys(&x), [["able", "Baker"]], "{x}");
}

/// amsrefs papers commonly open their references with `\begin{bibsection}`
/// rather than `\begin{bibdiv}` — in real `amsrefs.sty` (L1251/L1265) `bibdiv`
/// IS `bibsection` in article mode, the section-heading wrapper around
/// `{biblist}`. Perl (and, before this, the Rust port) bound only `bibdiv`, so
/// `\begin{bibsection}` was an undefined environment: the `<ltx:biblist>`
/// floated in an `<ltx:p>` (schema-invalid) and the entire References list was
/// lost. The environment now renders the same `<ltx:bibliography>` container as
/// `bibdiv`, titled from its optional arg (default `\refname`). Shared gap with
/// Perl, faithful port of the real `.sty`. html_feedback #1393, witness arXiv
/// 2405.18501 (`\documentclass{amsart}`, `\usepackage[numeric]{amsrefs}`).
#[test]
fn amsrefs_bibsection_environment_renders() {
  let x = convert_and_post("tests/cluster_regressions/amsrefs_bibsection.tex");
  // \\begin{{bibsection}} produced no References (environment undefined?): the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="CG" type="article" xml:id="bib.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_author" role="authors">Chakerian</tag><tag class="ltx_bib_year" role="year">1983</tag><tag class="ltx_bib_title" role="title">Convex bodies of constant width</tag><tag class="ltx_bib_key" close="]" open="[" role="refnum">1</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">G. D. Chakerian</text><text class="ltx_bib_year"> (1983)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Convex bodies of constant width</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">J. Math</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  assert!(
    !x.contains("<bibentry"),
    "an ltx:bibentry survived unconverted from the bibsection list:\n{x}"
  );
  for needle in ["References", "Chakerian", "Gruber", "Convex"] {
    assert!(
      x.contains(needle),
      "bibsection entry content `{needle}` missing:\n{x}"
    );
  }
}

/// apacite's OLD `.bbl` format (pre-2012 apacite.bst) labels each `\bibitem` with
/// `\BCAY{full}{short}{year}` and formats entries with `\Bem` (emphasis) and
/// `\BBACOMMA`. The modern format (`\citeauthoryear` + `\APACrefauthors`) already
/// converts; these old compat macros were undefined, so a `theapa`/apacite `.bbl`
/// flooded `Error:undefined:\BCAY`/`\Bem`/`\BBACOMMA` and leaked the macro names.
/// apacite_sty now defines them (`\Bem`=`\emph`, `\BCAY`→author label,
/// `\BBACOMMA`=","). Perl ships no apacite binding — Rust surpasses. Related
/// html_feedback#6489 (arXiv 2304.11127, multibib+theapa). The `_clean` helper
/// gates on 0 post-stage errors — the primary red→green signal.
#[test]
fn cluster_apacite_old_bbl_format_renders() {
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/apacite_old_bbl.tex");
  // No old-format macro leaks into the rendered bibliography as raw text.
  for leak in ["BCAY", "\\Bem", "BBACOMMA"] {
    assert!(
      !x.contains(leak),
      "apacite old-format macro `{leak}` leaked into the output:\n{x}"
    );
  }
  // Entries render their real content (authors, title, journal, year).
  for needle in [
    "Smith",
    "Doe",
    "A study of things",
    "Journal of Testing",
    "2020",
  ] {
    assert!(
      x.contains(needle),
      "apacite bibitem content `{needle}` missing:\n{x}"
    );
  }
}
/// `sn-jnl.cls` (Springer Nature journal class) with the `sn-apa` reference
/// style loads apacite for its APA-formatted bibliography — sn-jnl.cls L1683
/// `\if@APA@refstyle \usepackage[natbibapa]{apacite} \fi`. Our class binding
/// short-circuits the raw `.cls`, so it must reproduce that conditional load;
/// before the fix it required only natbib, leaving the `.bbl`'s apacite macros
/// (`\APACinsertmetastar`, `\BOthers`, `\BDBL`, `{APACrefauthors}`,
/// `\APACrefYearMonthDay`, `\APACjournalVolNumPages`, `\PrintBackRefs`, …)
/// undefined — an `Error:undefined:` flood, References as raw macro names.
/// Now `sn_jnl_cls`'s `DeclareOption("sn-apa", RequirePackage("apacite"))`
/// loads the apacite binding. The `_clean` helper gates on
/// 0 errors — the red→green signal. Perl ships no sn-jnl/apacite binding →
/// Rust surpasses. arXiv/html_feedback#1261, witness 2404.15224. Since 57m the
/// entry prints apacite.sty's own text: the label year `\APACyear{2018}` is
/// "2018" (:1498), `\BDBL` is ", … " (:2136), the journal is `\Bem` italic and
/// the empty-pages field `{,}` prints after ", " (`\APACjournalVolNumPages`, :1275-1289).
#[test]
fn sn_jnl_apa_option_loads_apacite_bibliography_macros() {
  let x = convert_to_xml_contrib_clean("tests/cluster_regressions/sn_jnl_apacite_bbl.tex");
  // No apacite macro name leaks into the rendered bibliography as raw text.
  for leak in [
    "APACinsertmetastar",
    "BOthers",
    "APACrefYearMonthDay",
    "APACjournalVolNumPages",
    "PrintBackRefs",
    "APACrefauthors",
  ] {
    assert!(
      !x.contains(leak),
      "sn-jnl/apacite macro `{leak}` leaked into the output (apacite not loaded):\n{x}"
    );
  }
  // The entry renders its real content (authors, title, arXiv id).
  for needle in ["Ottersten", "survey on deep learning", "1808.01462"] {
    assert!(
      x.contains(needle),
      "sn-jnl/apacite bibitem content `{needle}` missing:\n{x}"
    );
  }
  // And it is a structured bibitem, not leaked body text.
  // sn-jnl/apacite bibliography did not produce a <bibitem>: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem key="survey2018" xml:id="bib.bib1"><tags><tag role="number">1</tag><tag role="year">2018</tag><tag role="authors">Ahmed et al.</tag><tag role="fullauthors">Ahmed et al.</tag><tag role="refnum">Ahmed et al. (2018)</tag><tag role="key">survey2018</tag></tags><bibblock>Ahmed, E., Saint, A., … Ottersten, B. </bibblock><bibblock>(2018).</bibblock><bibblock>A survey on deep learning.</bibblock><bibblock><emph font="italic">arXiv preprint arXiv:1808.01462</emph>, ,</bibblock><bibblock></bibblock></bibitem>"##,
  );
}
/// Loading `bibunits` — even without ever opening a `bibunit` environment —
/// made EVERY citation dangle: `\cite` stamped `CITE_UNIT=bu0` and CrossRef
/// searched the unit list only (OD #59, KNOWN_PERL_ERRORS #50; witness
/// 2303.06077: 93 bibitems, 93 keys dangling, 0 links). Outside every unit
/// `\cite` is the kernel's (bibunits.sty: only `\bibunit` lets it to
/// `\bu@cite`, globally), so its bibref carries no `inlist` (KNOWN_PERL_ERRORS
/// #1223, BM Q2.7); inside a unit it keeps `bu1`, `\cite*` adds the main list.
/// Rows: no unit; a `{bibunit}` with cites before and after it;
/// `\bibliographyunit[\section]` ended by an argless call (the
/// `\lx@startbibunit` path); a section unit opened inside a group; a
/// `{bibunit}` in a chapterbib chapter. Each row: the core's bibrefs in order,
/// then each cite's link after post.
#[test]
fn bibunits_cite_resolves_against_the_main_bibliography() {
  const FREE: &str = r#"separator="," yyseparator=",""#;
  let rows: [(&str, Vec<String>, &[&str]); 5] = [
    (
      "tests/cluster_regressions/bibunits_cite.tex",
      vec![format!(r#"<bibref bibrefs="Smith2020" {FREE}/>"#)],
      &["bib.bib1"],
    ),
    (
      "tests/cluster_regressions/bibunits_unit_twin.tex",
      vec![
        format!(r#"<bibref bibrefs="Smith2020" {FREE}/>"#),
        // (no `ltx_cite_sort`: the unit's `plain` orders its list, not a citation, and no cite.sty or natbib `sort`
        // is loaded; the class came from reading the style's CITE_SORT as theirs, GA3)
        format!(r#"<bibref bibrefs="zeta" inlist="bu1" {FREE}/>"#),
        format!(r#"<bibref bibrefs="alpha" inlist="bibliography bu1" {FREE}/>"#),
        format!(r#"<bibref bibrefs="mid" {FREE}/>"#),
      ],
      // `bib` is the unit's (Abel, Zimmer), `biba` the main one; its Zimmer (biba.bib2) is
      // `bibunits_main_list_holds_unit_cites_red.tex`.
      &["biba.bib1", "bib.bib1", "biba.bib3", "biba.bib4"],
    ),
    (
      "tests/cluster_regressions/bibunits_sectionunit.tex",
      vec![
        format!(r#"<bibref bibrefs="Smith2020" {FREE}/>"#),
        format!(r#"<bibref bibrefs="zeta" inlist="bu1" {FREE}/>"#),
        format!(r#"<bibref bibrefs="mid" {FREE}/>"#),
      ],
      &["biba.bib1", "bib.bib1", "biba.bib3"],
    ),
    (
      // The unit opened inside `{multicols}` still holds the cite after it: a unit is open globally.
      "tests/cluster_regressions/bibunits_sectionunit_group.tex",
      vec![
        format!(r#"<bibref bibrefs="alpha" inlist="bu1" {FREE}/>"#),
        format!(r#"<bibref bibrefs="zeta" inlist="bu1" {FREE}/>"#),
      ],
      // The ids follow the `.bib`'s order (zeta first); the References print Abel [1], as plain does.
      &["bib.bib2", "bib.bib1"],
    ),
    (
      // `\end{bibunit}` gives the cite back to the list it had before the unit: chapterbib's.
      "tests/cluster_regressions/bibunits_chapterbib/bibunits_chapterbib.tex",
      vec![
        format!(r#"<bibref bibrefs="alpha" {FREE}/>"#),
        format!(r#"<bibref bibrefs="zeta" inlist="bibunits_chapterbib_chapter" {FREE}/>"#),
        format!(r#"<bibref bibrefs="mid" inlist="bu1" {FREE}/>"#),
        format!(r#"<bibref bibrefs="Smith2020" inlist="bibunits_chapterbib_chapter" {FREE}/>"#),
      ],
      // The unit's (`bib`), the chapter's (`biba`: Smith, Zimmer), the main one (`bibb`).
      &["bibb.bib3", "biba.bib2", "bib.bib1", "biba.bib1"],
    ),
  ];
  let attr = |el: &str, name: &str| -> Option<String> {
    let at = el.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(el[at..at + el[at..].find('"')?].to_string())
  };
  for (src, bibrefs, links) in rows {
    let (core, log) = convert_to_xml_contrib_clean_logging(src);
    assert_eq!(
      latexml::util::test::warning_count(&log),
      0,
      "{src}: warnings\n{log}"
    );
    let got: Vec<&str> = core
      .match_indices("<bibref ")
      .map(|(i, _)| &core[i..i + core[i..].find("/>").unwrap() + 2])
      .collect();
    assert_eq!(got, bibrefs, "{src}: the bibrefs' unit lists");
    latexml_core::util::logger::bind_log();
    let x = post_with(&core, None);
    let post_log = latexml_core::util::logger::flush_log();
    assert_eq!(
      (
        latexml::util::test::error_count(&post_log),
        latexml::util::test::warning_count(&post_log)
      ),
      (0, 0),
      "{src}: post E/W\n{post_log}"
    );
    let cites: Vec<String> = x
      .split("<cite ")
      .skip(1)
      .filter_map(|c| attr(&c[..c.find("</cite>").unwrap()], "idref"))
      .collect();
    assert_eq!(cites, links, "{src}: each cite's bibitem\n{x}");
    assert!(
      !x.contains("ltx_missing_citation"),
      "{src}: a cite dangles:\n{x}"
    );
    if src.ends_with("bibunits_cite.tex") {
      // The entry reaches the References either way — the defect was the LINK.
      latexml::util::test::assert_element(
        &x,
        "bibitem",
        &[],
        r##"<bibitem class="ltx_bib_article" key="Smith2020" type="article" xml:id="bib.bib1" fragid="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Smith</tag><tag class="ltx_bib_year" role="year">2020</tag><tag class="ltx_bib_title" role="title">On examples</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">John Smith</text><text class="ltx_bib_year"> (2020)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">On examples</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">J. Repro</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
      );
    }
  }
}
/// Witness 2605.00490: a JabRef `.bib` self-declaring `% Encoding: Cp1252`.
/// MakeBibliography read it with `read_to_string`, which hard-errors on the
/// first non-UTF-8 byte, so the whole bibliography was dropped and the paper
/// rendered an empty References section with NO `Error:` — a silent, total
/// loss. Real `bibtex` 0.99d is 8-bit clean and Perl passes raw bytes through
/// (`Mouth.pm` L75-80).
///
/// This exercises the POST path (`convert_bib_file_to_xml`), which is where
/// the production failure actually happened; `pre_bibtex`'s own
/// `non_utf8_bib_file_is_read_not_rejected` covers the engine-side reader.
#[test]
fn non_utf8_bib_file_still_yields_a_bibliography() {
  let x = convert_and_post("tests/cluster_regressions/cp1252_bib.tex");
  // cp1252 .bib: the whole bibliography was dropped on a non-UTF-8 byte: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_article" key="Cafe2020" type="article" xml:id="bib.bib1" fragid="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Café</tag><tag class="ltx_bib_year" role="year">2020</tag><tag class="ltx_bib_title" role="title">On legacy encodings</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">André Café</text><text class="ltx_bib_year"> (2020)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">On legacy encodings</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal of Bytes</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  // The Latin-1 fallback is lossless byte -> char, so the accent survives to
  // the rendered entry rather than collapsing to U+FFFD. Only the SURNAME is
  // asserted: the fixture's `author = {Café, André}` is BibTeX's `Last, First`
  // form, and plain.bst:191 `{ff~}` spells the given name out ("André Café").
  assert!(
    x.contains("Café"),
    "cp1252 .bib: the accented surname did not survive the decode:\n{x}"
  );
}
/// Witness arXiv 2607.00045 (sn-jnl): 44 of its 78 rendered entries carry
/// `note = {\url{...}}`, and every one of them rendered as the dead literal text
/// `\urlhttps://…` instead of a link.
///
/// Two independent flatten-to-text steps had to be fixed, and EITHER of them
/// alone keeps the bug alive:
///
/// 1. `convert_bib_file_to_xml` stringified the digested field
///    (`interpret_tex_text`), and a Whatsit stringifies to its REVERSION — so
///    `\url{…}` came back as its own TeX source, which `strip_braces` then
///    mashed into `\urlhttps://…`. `\href{u}{text}` was worse: the reversion
///    drops the second argument, so the link TEXT was lost outright.
/// 2. `apply_formatter` then took `get_content()` of the field node, discarding
///    any element children. Perl's formatters are `do_any`-shaped and return
///    `$doc->cloneNodes(@nodes)` (`MakeBibliography.pm` L525-531, L550-552), so
///    the markup reaches the bibitem.
///
/// Same-host Perl renders all three of these correctly, so this was
/// GENUINE-RUST-ONLY, not a parity gap.
/// The `.bbl` standard fallbacks: a `.bib` field may use `\url`/`\doi` in a
/// document that loads NOTHING defining them. BibTeX would copy the field into
/// a `.bbl` whose preamble provides them; we digest the raw field one step
/// earlier, so `make_bibliography` supplies the same `\providecommand` block.
///
/// Red before that block existed: `Error:undefined:\url` raised from the field
/// digest (`at Anonymous String`). Witness 2605.01149 — no hyperref, no
/// url.sty, no .bbl, one `howpublished = {\url{...}}`; 1 error -> 0 with the
/// URL still recovered. On the 2026-07-26 sandbox rerun the missing block cost
/// 90 `no_problem -> error` papers in sandbox-arxiv-2605.
///
/// The sibling `bib_field_markup_survives_into_the_bibliography` covers the
/// other side: with hyperref loaded, hyperref's `\url` must still win
/// (`\providecommand` defers), so the link keeps its `href`.
#[test]
fn bib_field_bbl_fallbacks_render_without_a_url_package() {
  let x = convert_and_post("tests/cluster_regressions/bib_field_no_url_package.tex");
  // bbl fallbacks: no bibliography at all: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_misc" key="urlnopkg" type="misc" xml:id="bib.bib1" fragid="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Doe</tag><tag class="ltx_bib_year" role="year">2026</tag><tag class="ltx_bib_title" role="title">A web thing</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Jane Doe</text><text class="ltx_bib_year"> (2026)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A web thing</text>.</bibblock><bibblock xml:space="preserve">Note: <text class="ltx_bib_note"><ref href="https://example.org/nopkg" font="typewriter" class="ltx_nolink ltx_url">https://example.org/nopkg</ref></text></bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  // The recovered content must be THERE ...
  assert!(
    x.contains("https://example.org/nopkg"),
    "the howpublished URL must survive into the entry:\n{x}"
  );
  assert!(
    x.contains("10.1000/xyz123"),
    "the note's DOI must survive into the entry:\n{x}"
  );
  // `%` is a comment in TeX but literal data in a `.bib`: a percent-encoded URL
  // must survive whole, not be truncated at the first `%` (which also took the
  // closing brace, surfacing as `expected:}`). See `tokenize_bib_field`.
  assert!(
    x.contains("B130936%20Law%20of%20War.pdf"),
    "percent-encoded URL was truncated at the first %:\n{x}"
  );
  // ... and no TeX source may leak, exactly as in the hyperref sibling.
  for leak in ["\\url", "\\doi"] {
    assert!(
      !x.contains(leak),
      "raw {leak} leaked into the rendered bibliography:\n{x}"
    );
  }
}
#[test]
fn bib_field_markup_survives_into_the_bibliography() {
  let x = convert_and_post("tests/cluster_regressions/bib_field_markup.tex");
  // bib markup: no bibliography at all: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_article" key="urlnote2020" type="article" xml:id="bib.bib1" fragid="bib.bib1"><tags><tag>[1]</tag><tag role="autoref">1</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Doe</tag><tag class="ltx_bib_year" role="year">2020</tag><tag class="ltx_bib_title" role="title">A plain title</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Jane Doe</text><text class="ltx_bib_year"> (2020)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A plain title</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal of Things</text>.</bibblock><bibblock xml:space="preserve">Note: <text class="ltx_bib_note"><ref class="ltx_url" href="https://example.org/a" font="typewriter">https://example.org/a</ref></text></bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  // The whole point: no TeX source may leak into the rendered entries.
  for leak in ["\\urlhttps", "\\url{", "\\href", "\\emph"] {
    assert!(
      !x.contains(leak),
      "bib markup: {leak:?} leaked as literal text into the bibliography:\n{x}"
    );
  }
  // `\url` becomes a real link carrying the URL as its own text.
  assert!(
    x.contains("href=\"https://example.org/a\""),
    "bib markup: \\url in a note did not become a link:\n{x}"
  );
  // `\href`'s SECOND argument is the link text — the reversion path lost it.
  assert!(
    x.contains("href=\"https://example.org/b\"") && x.contains("the link text"),
    "bib markup: \\href lost its href or its link text:\n{x}"
  );
  // Markup inside a title survives as markup, not as flattened text.
  assert!(
    x.contains("<emph") && x.contains("emphasis"),
    "bib markup: the emphasized title lost its markup:\n{x}"
  );
  // The fragment is spliced as SERIALIZED XML, so an unescaped `&` in a text
  // node would make the generated bibliography unparseable and drop every
  // entry — the other three entries above are the canary for that.
  assert!(
    x.contains("an ampersand"),
    "bib markup: `\\&` in a marked-up title broke the field:\n{x}"
  );
  // A wholly plain field survives intact — the markup handling cannot silently
  // restructure the 99% case.
  //
  // (plain.bst leaves a book's title as entered)
  assert!(
    x.contains("Wholly Plain Title") && x.contains("Plain Publisher"),
    "bib markup: a plain field was damaged:\n{x}"
  );
  // Block-level content closes the `ltx:text` wrapper and continues as a
  // sibling. Serializing only the wrapper's children dropped everything past
  // that point — silently, with zero errors. The content must survive (the
  // fallback renders it as flattened text, which is the pre-existing
  // behaviour); losing it is the regression being guarded.
  for needle in ["INSIDELIST", "afterblock", "AFTERPAR"] {
    assert!(
      x.contains(needle),
      "bib markup: {needle:?} was silently dropped — block content escaped the \
       wrapper and the fragment was spliced anyway:\n{x}"
    );
  }
  // Fields that reached NO emit branch at all, so their content never appeared
  // in the References. Perl emits every one of them and the format specs
  // already query the matching `ltx:bib-*` elements — only the emitter was
  // missing. `howpublished` is the important one: it is how a @misc carries its
  // URL, and that URL was simply gone.
  for needle in [
    "BIGINSTITUTE",
    "TECHMEMO",
    "LECTURENOTES",
    "SECONDED",
    "BERLINPLACE",
    "SOMEUNIVERSITY",
  ] {
    assert!(
      x.contains(needle),
      "bib fields: {needle:?} never reached the bibliography — its field is \
       parsed but emitted by no branch:\n{x}"
    );
  }
  assert!(
    x.contains("href=\"https://example.org/howpub\""),
    "bib fields: a @misc lost the URL its `howpublished` carries:\n{x}"
  );
}
/// Witness 2605.00184 (`warm-ref.bib`, a Mendeley export): a bare `%` in an
/// `abstract` field comments out the rest of the line INCLUDING the field's
/// closing brace, so the entry's group never closes and every following entry is
/// swallowed. 52 entries, 0 emitted, 102 errors — the whole bibliography, not
/// just the entry that carried the `%`.
///
/// Real BibTeX never lets this happen: a `.bst` declares a closed ENTRY field
/// list and the standard styles omit `abstract`/`keywords`, so bibtex(1) drops
/// them from the `.bbl` (verified against bibtex 0.99d). Same-host Perl is worse
/// than Rust here — 101 errors plus a `too_many_errors` Fatal and no output —
/// so reading these three fields Verbatim is a shared-bug fix. The keys stay
/// supported and still emit `ltx:bib-extract[@role]` exactly as Perl does.
/// OXIDIZED_DESIGN #73.
#[test]
fn bib_abstract_percent_does_not_sink_the_entry() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_abstract_percent.tex");
  // abstract percent: no bibliography at all: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_article" key="emptyabstract" type="article" xml:id="bib.bib4" fragid="bib.bib4"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Chen</tag><tag class="ltx_bib_year" role="year">2025</tag><tag class="ltx_bib_title" role="title">An entry whose abstract field is empty</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Wei Chen</text><text class="ltx_bib_year"> (2025)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">An entry whose abstract field is empty</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">J. Bibliographies</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  // Containment is the whole point: the entry AFTER the runaway must survive.
  // Before the fix every one of these was gone together.
  for needle in ["Gilakjani", "Okonkwo", "Lindqvist", "Chen"] {
    assert!(
      x.contains(needle),
      "abstract percent: {needle:?} was swallowed by a runaway field:\n{x}"
    );
  }
  assert!(
    x.contains("The entry after the runaway"),
    "abstract percent: the trailing entry's title was lost:\n{x}"
  );
  // Nothing renders `ltx:bib-extract`, so the prose must not surface as visible
  // bibliography text either — reading it Verbatim keeps it out of harm's way,
  // it does not promote it into the entry.
  assert!(
    !x.contains("ablation study"),
    "abstract percent: abstract prose leaked into the rendered entry:\n{x}"
  );
}
/// `\&amp;` in a `.bib` field is a doubly escaped ampersand, and renders as one.
///
/// A reference manager rendered the field to HTML (`&` -> `&amp;`) and a second
/// pass TeX-escaped that entity's own ampersand, so the file carries four
/// characters the author never wrote. TeX has no way to know: `\&` is the glyph,
/// `amp;` is ordinary text, and the entry reads "Computer Engineering, &amp;
/// Applied Computing". pdflatex prints exactly the same, so this is neither a
/// Perl gap nor a pdflatex gap — it is corrupt input, and reading `.bib`
/// directly is what puts us in a position to undo it. OXIDIZED_DESIGN #74.
///
/// All three spellings are real; found by scanning 6000 arXiv/2605 sources.
/// `titleentity` is the one that needs its own decode: `\bib@@title` re-reads
/// the raw field for case conversion instead of using the argument it was
/// handed, so it bypasses the decode done while assembling the entry.
///
/// RED before the fix: `&amp;amp;` for the first three entries.
#[test]
fn bib_escaped_amp_entity_decodes_to_one_ampersand() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_escaped_amp_entity.tex");
  // The XML escape of a literal `&` is `&amp;`, so the doubled entity shows up
  // as `&amp;amp;`. Assert on that serialized form directly — unescaping first
  // would make the two cases indistinguishable.
  assert!(
    !x.contains("&amp;amp;"),
    "escaped amp entity: a doubled `&amp;` survived into the bibliography:\n{x}"
  );
  // Not merely absent — decoded. Each entry keeps ONE ampersand, with the text
  // on both sides intact (a decode that ate the neighbouring word would also
  // satisfy the assertion above).
  for needle in [
    "Computer Engineering, &amp; Applied Computing",
    "the A&amp;AS all-sky survey",
    "shake &amp; bake generation",
    // Control: an ordinary `\&` was already right and must stay right.
    "Crime &amp; Delinquency",
  ] {
    assert!(
      x.contains(needle),
      "escaped amp entity: expected {needle:?} in the bibliography:\n{x}"
    );
  }
  // Near miss: "amp;" that is NOT preceded by an ampersand is ordinary text.
  assert!(
    x.contains("amp; token and amplitude modulation"),
    "escaped amp entity: a literal `amp;` unrelated to an ampersand was eaten:\n{x}"
  );
}
/// A bare `&` in a `.bib` field is the literal character, not an alignment tab.
///
/// `publisher = {Taylor & Francis}` is real: seven arXiv/2605 papers ship it
/// (per-witness provenance in the fixture header). BibTeX's lexer has no
/// alignment, so the `&` it hands back is a character in a publisher's or a
/// journal's name — but TeX reads catcode 4, raises `Error:unexpected:&`, and
/// DROPS the character, so the entry printed "Taylor Francis".
///
/// Deliberately ahead of every other engine, which is why the before-numbers
/// matter: same-host `latexmlc` raised the same one-error-per-`&` (2605.03054
/// 1/1, 2605.06249 3/3, 2605.00462 1/1, 2605.06624 1/1, 2605.08753 1/1,
/// 2605.10409 1/1), and bibtex 0.99d + pdflatex agree — under `plain` and
/// `abbrvnat` the bare `&` reaches the `.bbl`, pdflatex stops with "Misplaced
/// alignment tab character &" and prints "Taylor Francis". Reading `.bib`
/// directly is what lets us decide otherwise. OXIDIZED_DESIGN #74.
///
/// Neutralized at the per-entry Mouth beside the `%` of #74 — regime A, because
/// `&` derails alignment in ANY field and these fields have no Perl
/// Semiverbatim precedent to follow.
///
/// RED before the fix: 5 post-stage errors, and "Taylor Francis".
#[test]
fn bib_bare_ampersand_is_literal_data() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_bare_ampersand.tex");
  // The ampersand is KEPT, with the text on both sides of it — a neutralization
  // that swallowed the rest of the field would still be error-free.
  for needle in [
    "Taylor &amp; Francis",
    "Information Processing &amp; Management",
    "Knowledge Discovery &amp; Data Mining",
  ] {
    assert!(
      x.contains(needle),
      "bare ampersand: expected the literal {needle:?} in the bibliography:\n{x}"
    );
  }
  // Containment: every entry still renders, including the one after the run of
  // bad fields. The sibling `%` bug (#73) took the whole bibliography down.
  for needle in ["Author", "Builder", "Coder", "Crespi", "Draper", "Ericsson"] {
    assert!(
      x.contains(needle),
      "bare ampersand: {needle:?} was lost from the bibliography:\n{x}"
    );
  }
  assert!(
    x.contains("The entry after the stray ampersands"),
    "bare ampersand: the trailing entry's title was lost:\n{x}"
  );
}
/// Making `&` ordinary must not flatten the live TeX beside it.
///
/// The boundary the mouth-level neutralization has to hold: it downgrades ONE
/// catcode, so everything else in the same field keeps working. `\emph` still
/// marks up, `$x_1+x_2$` still parses as math with `_` a subscript INSIDE math
/// (the neutralization is not a blanket verbatim), and the space-form accents
/// PR #399 recovered still resolve — all in the entry that also carries a bare
/// `&`, so a regression cannot hide behind a separate clean fixture.
#[test]
fn bib_bare_ampersand_leaves_live_markup_alone() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_bare_ampersand.tex");
  // Lower-cased by plain.bst — the point here is the `&`, which survives.
  assert!(
    x.contains("ampere &amp; ohm"),
    "markup boundary: the ampersand in the boundary entry was lost:\n{x}"
  );
  assert!(
    x.contains(">emphasized</emph>"),
    "markup boundary: \\emph stopped producing markup:\n{x}"
  );
  // `_` keeps its subscript meaning INSIDE math — the neutralization downgrades
  // one catcode in the `.bib` text, it is not a blanket verbatim. The parsed
  // form is a subscript application, not the literal characters.
  assert!(
    x.contains(r#"role="SUBSCRIPTOP""#),
    "markup boundary: inline math stopped parsing (`_` must still subscript \
     inside math):\n{x}"
  );
  for needle in ["\u{160}pakov", "Gon\u{e7}alves"] {
    assert!(
      x.contains(needle),
      "markup boundary: space-form accent {needle:?} regressed (PR #399):\n{x}"
    );
  }
}

/// An unmatched `$` in a `.bib` field is a currency sign, not a math shift.
///
/// Witness 2605.00166 (`annote = {… of the order of $10 million …}`): **0
/// errors** before the raw `.bib` became a real conversion, **103 and a Fatal**
/// after. A `.bib` is digested as ONE unit, so the never-closed inline-math
/// group crossed `\end{bib@entry}` and every subsequent element landed inside
/// `<ltx:XMath>` — `<ltx:bib-organization> isn't allowed in <ltx:XMath>` ~100
/// times, tripping the 100-error cap. Across the 2605+2606 sandboxes, 33 of the
/// 69 papers whose bibliography sub-conversion newly failed carry an odd `$`.
///
/// Authorized surpass-Perl (OXIDIZED_DESIGN #79): same-host Perl cascades
/// identically (`latexmlc` on 2605.00166 gives 102 errors,
/// `Fatal:too_many_errors:100`, rc=1), because `\bibentry@create` interpolates
/// the field raw into a fresh Mouth. Upstream already agrees an unmatched `$`
/// is not math — `\bib@@title` errors and DELETES it — it just applies that to
/// one field and drops the character. Nothing is suppressed here: the cascade
/// is gone because the entry is well-formed, and `convert_and_post_clean`
/// enforces the zero-post-error gate.
///
/// The load-bearing assertion is `aftermath`, the LAST entry: containment. If a
/// stray `$` leaks again it is the first thing to disappear.
#[test]
fn bib_unmatched_dollar_does_not_leak_math() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_unmatched_dollar.tex");
  // unmatched $: no bibliography at all: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_article" key="straynodigit" type="article" xml:id="bib.bib3" fragid="bib.bib3"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Diallo</tag><tag class="ltx_bib_year" role="year">2021</tag><tag class="ltx_bib_title" role="title">A stray $ shift with no amount after it</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">C. Diallo</text><text class="ltx_bib_year"> (2021)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A stray $ shift with no amount after it</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Typesetting Notes</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  // Every entry survives — `aftermath` sits after all three stray-`$` entries.
  for needle in [
    "Okonkwo",
    "Lindqvist",
    "Diallo",
    "Park",
    "Raghavan",
    "containment canary",
  ] {
    assert!(
      x.contains(needle),
      "unmatched $: {needle:?} was swallowed by a leaked math group:\n{x}"
    );
  }
  // The currency amount survives as TEXT rather than being absorbed into math.
  assert!(
    x.contains("10 million"),
    "unmatched $: the currency amount vanished:\n{x}"
  );
  // …while a genuinely balanced span is still parsed as math: `$x_1+x_2$` in
  // `mathandcurrency` keeps its subscript, so demoting the later `$8` did not
  // disturb the earlier pair.
  assert!(
    x.contains(r#"role="SUBSCRIPTOP""#),
    "unmatched $: balanced `$x_1+x_2$` stopped being math:\n{x}"
  );
}

/// A `.bib` field's content is DATA, not TeX: a bare `_`, `&`, `#` or `%` is
/// the literal character. `AT&T` renders "AT&T"; `AT1G01010_v2` renders
/// "AT1G01010_v2". Witnesses: 2605.06926 (8 `unexpected:_`, four `eprint` PDF
/// URLs), 2605.01936, 2605.04604, 2605.08986, 2605.11300, and the `&` half in
/// 2605.01936 / 2605.06249 (`publisher = {Taylor & Francis}`).
///
/// Authorized surpass-Perl AND surpass-pdflatex (OXIDIZED_DESIGN #74): real
/// BibTeX has a DATA regime and a TeX regime, and we collapse them because we
/// read `.bib` directly with no `.bst` in the loop. That `bibtex(1)` +
/// `pdflatex` also break on these characters is a property of that toolchain,
/// not a semantic we are obliged to reproduce.
///
/// ONE fixture for all of it, because the whole risk is that fixing one case
/// breaks another. This asserts, together: the four specials bare render
/// literally; already-escaped `\&`/`\%`/`\_`/`\#` render IDENTICALLY and are not
/// double-escaped; `$x_1+x_2$` still parses as math with a real `<msub>`;
/// `\emph` still produces markup; a space-form accent still reverts (PR #399);
/// and `%20` inside `\url{…}` is untouched, since url.sty reads that argument
/// verbatim. The `\\&` hazard is pinned separately, by the
/// `escape_bib_data_specials` unit tests in `latexml_engine/src/bibtex.rs` —
/// see the fixture header for why it cannot live end-to-end.
#[test]
fn bib_field_specials_are_data_not_tex() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_field_specials.tex");
  // bib specials: no bibliography at all: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_article" key="preescaped" type="article" xml:id="bib.bib6" fragid="bib.bib6"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Bergström</tag><tag class="ltx_bib_year" role="year">2025</tag><tag class="ltx_bib_title" role="title">At&amp;t dataset at1g01010_v2 at 95% with #3 replicates ^ caret</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Nils Bergström</text><text class="ltx_bib_year"> (2025)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">At&amp;t dataset at1g01010_v2 at 95% with #3 replicates ^ caret</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">J. Bibliographies</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  // All ten entries arrive — `Gilakjani` is the containment canary.
  for needle in [
    "Okonkwo",
    "Lindqvist",
    "Chen",
    "Park",
    "Diallo",
    "Bergstr",
    "Raghavan",
    "Osman",
    "Gilakjani",
  ] {
    assert!(
      x.contains(needle),
      "bib specials: {needle:?} was swallowed:\n{x}"
    );
  }
  // The rendered `<text class="ltx_bib_title">` of the entry with a given key.
  let title_of = |key: &str| -> String {
    let i = x
      .find(&format!("key=\"{key}\""))
      .unwrap_or_else(|| panic!("bib specials: no entry keyed {key:?} in:\n{x}"));
    let block = &x[i..];
    let s = block
      .find("class=\"ltx_bib_title\">")
      .expect("a rendered bib-title")
      + "class=\"ltx_bib_title\">".len();
    let e = block[s..].find("</text>").expect("bib-title close") + s;
    block[s..e].to_string()
  };
  // 1. The five specials, bare, are literal text. `&` is XML-escaped on the way
  //    out, which is the correct rendering of the character. plain.bst
  //    prints "At&t dataset at1g01010_v2".
  //    The trailing `^` is the one whose escape is NOT `\` + the character:
  //    `\^` is the circumflex accent, so a generic escape would have rendered
  //    the following letter accented ("ĉaret") instead of a caret.
  let bare = "At&amp;t dataset at1g01010_v2 at 95% with #3 replicates ^ caret";
  assert_eq!(
    title_of("barespecials"),
    bare,
    "bib specials: bare `& _ % # ^` did not render literally:\n{x}"
  );
  // 2. Idempotency: the entry that already wrote `\&`/`\_`/`\%`/`\#`/
  //    `\textasciicircum{}` renders the SAME string. Had the escaper
  //    double-escaped, `\&` would have become `\\&` — a line break followed by
  //    an ampersand.
  assert_eq!(
    title_of("preescaped"),
    title_of("barespecials"),
    "bib specials: the pre-escaped title must render identically to the bare \
     one:\n{x}"
  );
  assert!(
    !x.contains(r"\&") && !x.contains(r"\_") && !x.contains(r"\%"),
    "bib specials: an escaping backslash leaked into the output:\n{x}"
  );
  // 3. Math survives WITH its subscript, and 4. markup survives.
  //    `convert_and_post_clean` stops at the post-processed `ltx` XML with
  //    `pmml: false`, so the subscript shows as XMath's SUBSCRIPTOP rather than
  //    an `<m:msub>`.
  assert!(
    x.contains(r#"role="SUBSCRIPTOP""#),
    "bib specials: `$x_1+x_2$` in a title lost its subscript:\n{x}"
  );
  assert!(
    x.contains("<emph font=\"italic\">Drosophila</emph>"),
    "bib specials: `\\emph` in a title stopped producing markup:\n{x}"
  );
  // 5. Space-form accents still revert (PR #399).
  assert!(
    x.contains("Špakov") && x.contains("Gonçalves"),
    "bib specials: a space-form accent stopped reverting:\n{x}"
  );
  // 6. A percent-encoded URL inside `\url{…}` is a nested DATA region.
  assert!(
    x.contains("http://example.org/a%20b"),
    "bib specials: `%20` inside `\\url{{…}}` was escaped into the href:\n{x}"
  );
  // And a Verbatim/Semiverbatim-read FIELD is passed through raw, so neither
  // the `url` href nor the `doi` id picks up a backslash.
  assert!(
    x.contains("https://example.org/a%20b?x=1&amp;y=2_3"),
    "bib specials: the `url` field was escaped:\n{x}"
  );
  assert!(
    x.contains("10.1007/3-540-44886-1%5F25"),
    "bib specials: the `doi` id lost its percent-encoding:\n{x}"
  );
  // 7. The original cluster: both spellings of the AIP `eprint` URL land as a
  //    plain `_`.
  for needle in ["18931574/1876_1_online.pdf", "15540793/184110_1_online.pdf"] {
    assert!(
      x.contains(needle),
      "bib specials: {needle:?} did not reach the rendered links:\n{x}"
    );
  }
  // 8. The `&` half of the cluster.
  assert!(
    x.contains("Taylor &amp; Francis"),
    "bib specials: a bare `&` in `publisher` did not render:\n{x}"
  );
  assert!(
    x.contains("IEEE Communications Surveys &amp; Tutorials"),
    "bib specials: a bare `&` in `journal` did not render:\n{x}"
  );
}
/// A space-form accent in an author name must survive reversion.
///
/// `{\v S}pakov` / `Gon{\c c}alves` / `\" Ozturk` are ordinary BibTeX — the
/// accent command separated from its argument by a space rather than braced.
/// The space is what TERMINATES the control word, and the tokenizer consumes
/// it, so by token-time it is gone as data. Reverting tokens back to a string
/// therefore has to re-emit it: `UnTeX` does, plain concatenation does not.
///
/// `\bib@@names` reverted with `to_string()` where Perl uses
/// `UnTeX($names, 1)` (`BibTeX.pool.ltxml` L277) — and `Display for Tokens`
/// says outright that it is "NOT for creating valid TeX (use revert or UnTeX
/// for that!)". So `\v` and `S` were welded into `\vS`, a control sequence that
/// exists in no LaTeX: `Error:undefined:\vS`, rendered as literal `\vSpakov`.
///
/// RED before the fix, on exactly this content: 2 errors
/// (`undefined:\vS`, `undefined:\cc`) and `O. \vSpakov and A. Gon\ccalves`.
/// Same-host `latexmlc`: 0 errors, `O. Špakov and A. Gonçalves` —
/// GENUINE-RUST-ONLY. Found by the 2026-07-26 sweep of sandbox-arxiv-2605/2606,
/// where it cost ~+2800 error documents per corpus; the guard suite was green
/// throughout, because every bibliography fixture was ASCII.
#[test]
fn bib_name_space_form_accent_survives_reversion() {
  let x = convert_and_post("tests/cluster_regressions/bib_accent_space_form.tex");
  // accent fixture: no bibliography at all: one WHOLE <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"cedilla\""],
    r##"<bibitem class="ltx_bib_article" key="cedilla" type="article" xml:id="bib.bib2" fragid="bib.bib2"><tags><tag>[2]</tag><tag role="refnum">2</tag><tag class="ltx_bib_author" role="authors">Gonçalves</tag><tag class="ltx_bib_year" role="year">2025</tag><tag class="ltx_bib_title" role="title">Cedilla, space form</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Ana Gonçalves</text><text class="ltx_bib_year"> (2025)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Cedilla, space form</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">J. Accents</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  // The accents must have COMPOSED, not merely survived as source.
  for (name, ch) in [
    ("Špakov", 'Š'),    // {\v S} — space form, braced group
    ("Gonçalves", 'ç'), // {\c c} — space form, braced group
    ("Özturk", 'Ö'),    // \" O   — space form, no braces at all
    ("Švec", 'Š'),      // \v{S}  — braced argument, never broken
    ("Grégoire", 'é'),  // {\'e}  — braced argument, never broken
  ] {
    assert!(
      x.contains(name),
      "accent fixture: {name:?} (composing {ch:?}) is missing — the accent \
       command did not apply:\n{x}"
    );
  }
  // And no welded control sequence may leak. These are the exact shapes the
  // bug produced; each is a CS that exists in no LaTeX.
  for welded in ["\\vS", "\\cc", "\\\"O", "\\vSpakov", "\\ccalves"] {
    assert!(
      !x.contains(welded),
      "accent fixture: {welded:?} leaked — a control word was welded to its \
       argument, so reversion dropped the terminating space:\n{x}"
    );
  }
}
/// A blank line or a `\\` inside a `.bib` FIELD VALUE must not start a new
/// bibliography item.
///
/// `{bibtex@bibliography}` inherited Perl's `setupPseudoBibitem`
/// (`latex_constructs.pool.ltxml` L4028-4047), which `\let`s BOTH `\par` and
/// `\\` to `\par@in@bibliography` — a heuristic that emits a fresh
/// `\save@bibitem{}` whenever it fires. It rescues HAND-WRITTEN
/// `thebibliography` lists whose author used blank lines instead of
/// `\bibitem`; a `.bib`-derived bibliography is machine-generated
/// (`Pre::BibTeX::toTeX` writes one `\ProcessBibTeXEntry{key}` per line) and
/// has no missing `\bibitem` to rescue, so it can only misfire. It did:
/// `<ltx:bibitem>` was opened inside `<ltx:surname>` / `<ltx:bib-title>` /
/// `<ltx:bib-note>`, which the model rejects, and it never closed — every
/// later entry then nested inside the dangling element.
///
/// Note the diagnostic trap: the element in the error message is NOT unclosed
/// at fault. `<ltx:surname>` is opened and closed exactly as its constructor
/// says; it is merely the insertion context when the spurious item is opened.
///
/// Same-host Perl 0.8.8 over this very `.bib` emits the same 6
/// `malformed:ltx:bibitem` errors (it names `<ltx:givenname>` where Rust names
/// `<ltx:surname>` — a name-split nuance, same cluster), so pdflatex is the
/// ground truth: bibtex 0.99d compresses white-space runs in a field value to a
/// single space (the blank line never reaches TeX) and copies `\\` through,
/// where `thebibliography` renders it as a line break inside the item.
/// OXIDIZED_DESIGN #75.
///
/// RED before the fix on exactly this fixture: 6 post-stage
/// `malformed:ltx:bibitem` errors — 2 in `<ltx:surname>`, 2 in
/// `<ltx:bib-note>`, 1 in `<ltx:bib-title>`, 1 cascading into the injected
/// item's own `<ltx:bibblock>`. Witnesses 2605.03313 7 -> 0,
/// 2605.03693 7 -> 1 (residual is an unrelated text-mode `^`),
/// 2605.11080 1 -> 0; final rendered HTML byte-identical on all three.
#[test]
fn bib_field_blank_line_does_not_inject_a_bibitem() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_field_blank_line.tex");
  // blank line: no bibliography at all: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_misc" key="BertiRingdown" type="misc" xml:id="bib.bib4" fragid="bib.bib4"><tags><tag>[1]</tag><tag role="refnum">1</tag></tags><bibblock xml:space="preserve">Note: <text class="ltx_bib_note"><ref href="https://pages.jh.edu/eberti2/ringdown" class="ltx_nolink ltx_url" font="typewriter">https://pages.jh.edu/eberti2/ringdown</ref> <break/><ref font="typewriter" href="https://centra.tecnico.ulisboa.pt/network/grit/files/ringdown" class="ltx_nolink ltx_url">https://centra.tecnico.ulisboa.pt/network/grit/files/ringdown</ref></text></bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  // Every entry must arrive, including the canary AFTER the injected item.
  for needle in ["Tao", "Santos", "Girolami", "Fixture"] {
    assert!(
      x.contains(needle),
      "blank line: {needle:?} was lost to an injected bibliography item:\n{x}"
    );
  }
  assert!(
    x.contains("The entry after the injected item"),
    "blank line: the containment canary's title was lost:\n{x}"
  );
  // The blank line inside `title` is whitespace, so the title must read as ONE
  // phrase; before the fix everything past it moved into an injected item.
  assert!(
    x.contains("top-k range reporting"),
    "blank line: the title was split at the blank line:\n{x}"
  );
  // The blank lines inside `author` must not damage the name split either:
  // `MacDonald` is the SECOND name, the one that followed a blank line.
  assert!(
    x.contains("MacDonald"),
    "blank line: a name following a blank line was lost:\n{x}"
  );
  // Both `\\`-separated URLs of the 2605.11080 note must survive in one entry.
  for url in ["pages.jh.edu/eberti2/ringdown", "grit/files/ringdown"] {
    assert!(
      x.contains(url),
      "blank line: {url:?} was lost — `\\\\` started a new item:\n{x}"
    );
  }
  // Resilience half: an EMPTY name part is the other way an `<ltx:surname>`
  // could be left open, since `insert_element(tag, [], attrs)` opens and leaves
  // open on empty content (Perl `insertElement($tag, undef, ...)`). It cannot
  // happen through this path — `\bib@@names` skips an empty part outright — and
  // these five entries pin that. Each one's title must arrive, which it cannot
  // if a preceding entry left an element open.
  for title in [
    "Wholly empty author",
    "Surname then nothing",
    "Nothing then given",
    "A trailing and",
    "Two ands in a row",
  ] {
    assert!(
      x.contains(title),
      "blank line: {title:?} lost — an empty name part left an element open:\n{x}"
    );
  }
  // The parts that DO exist are still split correctly around the empty ones.
  // `, John` is deliberately absent from this list: a givenname-only author
  // renders as nothing at all, which is a MakeBibliography formatting nuance
  // shared with Perl (bibtex's `{f.}` would print "J."), not this cluster. Its
  // ENTRY still arrives — asserted by title above — which is what containment
  // means here.
  for name in ["Smith", "Brown", "Green"] {
    assert!(
      x.contains(name),
      "blank line: {name:?} lost — an empty sibling part ate a real one:\n{x}"
    );
  }
}

/// A document that leaves `@` catcode-ACTIVE at end-of-file must still get its
/// bibliography. Witness arXiv:2606.03480.
///
/// The paper makes `@` active for a `\def@#1@{...}` red-annotation shorthand and
/// leaves an unmatched `\shorthandon` (3 on vs 2 off), so `@` is active at EOF.
/// Our `.bib` post-session REUSES the core State (`bib_session.rs`); Perl builds
/// a FRESH `catcodes => 'standard'` State per `.bib` (`Core.pm:39`), where `@` is
/// catcode OTHER. So the leaked active `@` reached the emitted
/// `\begin{bibtex@bibliography}` wrapper and EXPANDED inside the environment name
/// (`\def@#1@` scans forward for the next `@`) → `Gullet->readBalanced ran out of
/// input`, and the bibliography was destroyed (0 bibitems). The fix resets `@` to
/// its standard catcode for the `.bib` digestion, matching Perl.
///
/// RED before the fix: 6 post-stage `readBalanced ran out of input` errors and 0
/// `<bibitem>` on this fixture (and on the witness, 30 → 0 bibentries). The body
/// `@an inline annotation@` still renders bold, proving the fix is scoped to the
/// `.bib` digestion and does not disturb the document's own active-`@` shorthand.
#[test]
fn active_at_catcode_does_not_corrupt_bibtex_wrapper() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_active_at_catcode.tex");
  // active-@: bibliography destroyed by a leaked active `@`: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_article" key="alpha" type="article" xml:id="bib.bib1" fragid="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Anderson</tag><tag class="ltx_bib_year" role="year">2020</tag><tag class="ltx_bib_title" role="title">Alpha title</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">A. Anderson</text><text class="ltx_bib_year"> (2020)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Alpha title</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal One</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  // Both entries must arrive — the `@` in `\begin{bibtex@bibliography}` no longer
  // eats the wrapper. Titles are recased (MakeBibliography lowercases all but the
  // first word, Perl parity), so "Alpha Title" renders as "Alpha title".
  for needle in ["Alpha title", "Anderson", "Beta title", "Baker"] {
    assert!(
      x.contains(needle),
      "active-@: {needle:?} lost — the bibtex wrapper was corrupted:\n{x}"
    );
  }
  // The document's own active-`@` shorthand still works where it is intended.
  assert!(
    x.contains("an inline annotation"),
    "active-@: the body `@...@` annotation was lost:\n{x}"
  );
}

/// A `%` inside a `.bib` field value is data, not a comment.
///
/// BibTeX's lexer has no comment syntax inside an entry — `Pre::BibTeX` only
/// skips `%` in the junk BETWEEN entries — so the value it stores keeps its
/// `%`. LaTeXML then re-injects that value as TeX source, where catcode 14
/// makes it comment out the rest of its line, closing brace included: the
/// entry's group never closes and every later entry nests inside the unclosed
/// element (`<ltx:bibentry> isn't allowed in <ltx:bibentry>`).
///
/// Two paths, one per entry in the fixture: `doi` goes through the per-entry
/// Mouth `\ProcessBibTeXEntry` opens, `title` does NOT — `\bib@@title` re-reads
/// the raw field and tokenizes it itself. Fixing only the mouth left the
/// `title` half broken (it went 28 → 37 errors on the witness, surfacing an
/// `Extra \endcsname` once the value was no longer truncated), so both call
/// sites read `%` as OTHER. OXIDIZED_DESIGN #74.
///
/// RED before the fix: witnesses 2605.01196 (`doi={%doi:10.1017/jfm.2016.420}`)
/// and 2605.02131 (percent-encoded URL in a `title`'s `\href`) at **28 errors
/// each**; same-host `latexmlc` 29 / 31 on the same inputs, so this is a shared
/// bug and a surpass-Perl fix, not a Rust-only defect. Both are 0 after.
/// `convert_and_post_clean`, not `convert_and_post`: the bibliography is built
/// in POST, and a text-presence assertion still finds text INSIDE an unclosed
/// element — the plain helper passes on a structurally broken document.
#[test]
fn bib_field_percent_is_an_ordinary_character() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_field_percent.tex");
  // Containment: four entries, four bibitems. Before the fix the runaway
  // swallowed its followers into its own unclosed <ltx:bibentry>.
  assert_eq!(
    x.matches("<bibitem").count(),
    4,
    "percent field: expected four bibitems, one per entry:\n{x}"
  );
  assert!(
    x.contains("The entry after the runaway"),
    "percent field: the canary entry after the runaway is missing:\n{x}"
  );
  // The `%` is DATA: it must survive into the output, not be dropped along
  // with everything after it on its line.
  // (the doi becomes an href, so its own `%`/`:` are URL-escaped there —
  // `%25doi%3A` IS the surviving `%doi:`.)
  assert!(
    x.contains("dx.doi.org/%25doi%3A10.1017/jfm.2016.420"),
    "percent field: the doi value was truncated at its percent sign:\n{x}"
  );
  assert!(
    x.contains("https://cdn.example.org/20240723%20IPWG%20Item%2004b%20DRAFT.pdf"),
    "percent field: the percent-encoded URL lost its escapes:\n{x}"
  );
  assert!(
    x.contains("A linked title behind a percent-encoded URL"),
    "percent field: the linked title did not render:\n{x}"
  );
  // Neutralizing `%` must not flatten the field: markup, math and accents in
  // the SAME field still have to work (the boundary PR #399 established).
  assert!(
    x.contains("Yield rose <emph") && x.contains(">sharply</emph>"),
    "percent field: \\emph in a percent-bearing title lost its markup:\n{x}"
  );
  assert!(
    x.contains("tex=\"x_{1}+x_{2}\"") && x.contains("<XMApp>"),
    "percent field: inline math in a percent-bearing title did not parse:\n{x}"
  );
  assert!(
    x.contains("Špakov"),
    "percent field: the space-form accent in the same entry stopped \
     composing:\n{x}"
  );
  // No entry may nest inside another, and no element may be left open.
  assert!(
    !x.contains("<bibentry"),
    "percent field: a raw <bibentry> survived post-processing — \
     MakeBibliography could not read the entry:\n{x}"
  );
}

/// A space-form accent in a `MRREVIEWER` / `ZBLREVIEWER` field must survive the
/// Tokens->string round trip.
///
/// `current_entry_field` returns `Tokens`; `to_string()` drops the space that
/// terminates a control word, so `Fran\c cois` welded to `\ccois` — an undefined
/// macro where a reviewer's name belongs. Perl cannot hit this: its
/// `currentBibEntryField` returns a plain string (`Pre/BibTeX/Entry.pm` L38), so
/// `Tokenize($mrreviewer)` has no round trip. GENUINE-RUST-ONLY; the fix is
/// `untex()`, the same one PR #399 applied to `\bib@@names`.
///
/// Witness 2605.11579: 5 errors -> 1, and the survivor (`undefined:\Dbar`, a
/// MathSciNet glyph macro LaTeXML genuinely lacks) is now an honest diagnostic
/// rather than a fabricated one.
#[test]
fn bib_mr_reviewer_accent_survives_reversion() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_mr_reviewer_accent.tex");
  // The welds this guards against, one per accent shape in the witness.
  for weld in ["ccois", "cprimefand", "\\ic", "\\io"] {
    assert!(
      !x.contains(weld),
      "MR reviewer: accent welded to the following text ({weld:?}):\n{x}"
    );
  }
  // ... and the names must actually be there, in both the MR and Zbl paths.
  assert!(
    x.matches("Digne").count() >= 2,
    "MR reviewer: the cedilla name is missing from one of the MR/Zbl paths:\n{x}"
  );
  for needle in ["fand", "lu"] {
    assert!(
      x.contains(needle),
      "MR reviewer: {needle:?} lost from a reviewer name:\n{x}"
    );
  }
}

/// The `mathscinet.sty` binding, on the load path a document actually uses.
///
/// `\Dbar` (Đ), `\cprime` (ь) and friends are not kernel commands: they belong
/// to `mathscinet.sty`, AMS v1.05, shipped in the amsrefs bundle. Perl LaTeXML
/// has `amsrefs.sty.ltxml` but no `mathscinet.sty.ltxml`, so the binding is a
/// Rust-only addition — ported from the real `.sty`, whose T1 branches say what
/// each glyph IS (`\Dbar`->`\DJ`, `\cprime`->`\tprime`) rather than how the
/// Default branches draw it with `\accent` and `\hbox` kerning.
///
/// Both arrival points in one fixture: body prose (2508.13753 uses `\cprime`
/// there, at L2131) and a `.bib` `MRREVIEWER` (2605.11579's `biblo.bib` L2059).
/// All three `\cprime` witnesses load the package by name — 2508.13753 L7,
/// 2508.20226 L3, 2509.07628 L13 — which is the evidence that moved the family
/// out of `latex_constructs.rs` and into this binding.
#[test]
fn bib_mathscinet_package_supplies_its_transliteration_glyphs() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_mathscinet_package.tex");
  // Composed characters, not source and not a silently-dropped letter.
  for (needle, what) in [
    ("Kondratʹev", "`\\cprime` in body prose"),
    ("Đokovi", "`\\Dbar` in a bib reviewer field"),
  ] {
    assert!(
      x.contains(needle),
      "mathscinet: {what} did not compose ({needle:?} missing):\n{x}"
    );
  }
  for leaked in ["Dbar", "cprime"] {
    assert!(
      !x.contains(leaked),
      "mathscinet: `\\{leaked}` leaked into the output as source:\n{x}"
    );
  }
  // mathscinet: no bibliography at all: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_article" key="dbarrev" type="article" xml:id="bib.bib1" fragid="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">2025</tag><tag class="ltx_bib_title" role="title">A mathscinet glyph macro in a reviewer name</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">E. Author</text><text class="ltx_bib_year"> (2025)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A mathscinet glyph macro in a reviewer name</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">J. Reviews</text>.</bibblock><bibblock xml:space="preserve">External Links: <text class="ltx_bib_links"><ref class="ltx_bib_mr ltx_bib_external" href="https://www.ams.org/mathscinet-getitem?mr=MR4567890">MathReview (Dragomir Ž. Đoković)</ref></text></bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
}

/// A document that does NOT load mathscinet keeps its own `\Dbar` — and nothing
/// loads the package on its behalf.
///
/// Two things are pinned here, and the second is the one that is easy to lose.
///
/// 1. The binding must not become an always-present kernel definition. That
///    would run BEFORE the document's preamble, and LaTeXML's `\newcommand` over
///    an already-defined CS silently keeps the OLD meaning — no error, no
///    warning — so the author's macro would be shadowed with nothing in the log.
///    Measured on 4,000 papers of arXiv 2605: six define `\Dbar` themselves
///    (four with `\newcommand`) against two that use it undefined, and all
///    twelve `\dbar` definitions mean a thermodynamic differential or a barred
///    derivative, never a Croatian letter.
/// 2. The recursive `.bib` session must not auto-load the package either. It
///    would be tempting — the session already loads `url.sty` that way — but
///    `\Dbar` has no `.bst` behind it: witness 2605.11579 uses
///    `\bibliographystyle{alpha}` and `alpha.bst` contains no `Dbar`, so real
///    pdflatex raises the same undefined control sequence. Auto-loading would
///    lower an error count below what the author's own build produces.
#[test]
fn bib_mathscinet_macro_yields_to_the_authors_own_definition() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_mathscinet_author_macro.tex");
  // The author's own `\Dbar` is a barred D in math, and must survive verbatim.
  assert!(
    x.contains("<XMApp>"),
    "author `\\Dbar`: the barred-D math did not render as math:\n{x}"
  );
  assert!(
    !x.contains("Đ"),
    "author `\\Dbar`: MathSciNet's Đ shadowed the author's own \
     `\\newcommand{{\\Dbar}}` — the binding must not reach a document that \
     never loads the package:\n{x}"
  );
  // …and the bibliography still renders, so the guard cannot pass by losing it.
  // author `\\Dbar`: no bibliography at all: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem class="ltx_bib_article" key="plainref" type="article" xml:id="bib.bib1" fragid="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">2025</tag><tag class="ltx_bib_title" role="title">An entry with nothing special in it</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">F. Author</text><text class="ltx_bib_year"> (2025)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">An entry with nothing special in it</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">J. Reviews</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
}

/// A `.bib`'s `@preamble` is TeX source, executed once before any entry.
///
/// This is the one part of a `.bib` that `bibtex(1)` does not treat as data: it
/// copies the block verbatim to the top of the `.bbl` (plain.bst `begin.bib`,
/// `preamble$ write$`, ahead of `\begin{thebibliography}`), so pdflatex has the
/// definitions before the first `\bibitem`. It is how a `.bib` ships the macros
/// its own fields use, and MathSciNet's exporter emits one routinely —
/// `@preamble{"\def\cprime{$'$} "}` in 2605.00097's `referLiu.bib` (L11) and
/// fourteen times over in 2605.11579's `biblo.bib` (L4768, L6910, …).
///
/// We read `.bib` directly, so performing that copy is ours to do: Perl
/// `Pre/BibTeX.pm::toTeX` L118-122 joins the preamble lines ahead of
/// `\begin{bibtex@bibliography}`, and `pre_bibtex::to_tex` mirrors it. Verified
/// end to end against same-host `latexmlc` on this exact fixture: both engines
/// 0 errors, both expand every macro.
///
/// Under the two-treatment frame (`docs/parity/BIBLIOGRAPHY_WORKLIST.md`) the
/// preamble belongs to treatment 2 — the TeX regime — and must therefore NOT
/// pass through `escape_bib_data_specials`, which would turn `\def\cprime{$'$}`
/// into inert text. Nothing else guards that: `to_tex_includes_preamble`
/// (`pre_bibtex.rs`) asserts on the emitted STRING, so it stays green even if
/// the string is never executed, is escaped on the way to the tokenizer, or is
/// read under `Mouth::with_bib_data_literals`.
///
/// The fixture's macro names are unique to it on purpose. `\cprime` is defined
/// always-on in `latex_constructs_rust_only.rs`, so probing with it would pass
/// whether or not the preamble ran at all.
#[test]
fn bib_preamble_defines_macros_for_the_whole_bibliography() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_preamble.tex");
  // A parameter survives: `#` reaches the tokenizer at catcode 6, so
  // `\newcommand{\bibpreamblearg}[1]{[[#1]]}` is a real one-argument macro.
  assert!(
    x.contains("[[ARGWORKS]]"),
    "@preamble: the parameterized macro did not expand:\n{x}"
  );
  // `\&` and `\%` in the preamble are TeX escapes, not data to be re-escaped.
  assert!(
    x.contains("Taylor &amp; Francis"),
    "@preamble: `\\&` in a preamble macro body did not render:\n{x}"
  );
  // The SECOND entry uses a preamble macro: the definitions are installed once,
  // before the entries, not scoped to whichever entry happens to be first.
  assert!(
    x.contains("100%"),
    "@preamble: the second entry lost the preamble macro — definitions must \
     outlive the first entry:\n{x}"
  );
  // The MathSciNet shape verbatim, in the field it actually occupies: a name.
  // `$'$` composes to a prime, and no source leaks.
  assert!(
    x.contains("Gel\u{2032}fand"),
    "@preamble: `\\def\\bibpreambleprime{{$'$}}` did not compose in a name:\n{x}"
  );
  assert!(
    !x.contains("bibpreamble"),
    "@preamble: a preamble macro leaked into the output as source:\n{x}"
  );
}
/// The secondary `MakeBibliography` parity gaps (docs/parity/BIBLIOGRAPHY_WORKLIST.md, item 2), on one
/// alpha-styled document: the swapped `citestyle` mapping, the disambiguation
/// key read off the wrong name string, collating `unisort`, format-order
/// numbering — and the fourth audit item that turned out NOT to be a gap. See
/// `bib_alpha_style.tex` for the list and `bib_alpha_style_refs.bib` for why
/// each entry is present.
///
/// Every expectation here is ground-truthed against same-host Perl LaTeXML
/// 0.8.8 on this exact fixture, after which the two engines' bibliographies are
/// byte-identical on it.
#[test]
fn cluster_bib_alpha_style_labels() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_alpha_style.tex");

  // Every bibitem in document order, as (refnum class, refnum text).
  let mut labels: Vec<(String, String)> = Vec::new();
  let mut rest = x.as_str();
  while let Some(i) = rest.find("<bibitem") {
    let item_end = rest[i..]
      .find("</bibitem>")
      .map(|e| i + e)
      .unwrap_or(rest.len());
    let item = &rest[i..item_end];
    if let Some(r) = item.find(r#"role="refnum""#) {
      let tag_start = item[..r].rfind("<tag").expect("refnum tag start");
      let tag = &item[tag_start..];
      let class = tag
        .find(r#"class=""#)
        .map(|c| {
          let c = tag_start + c + 7;
          let e = item[c..].find('"').expect("class end") + c;
          item[c..e].to_string()
        })
        .unwrap_or_default();
      let open = tag.find('>').expect("tag open") + tag_start + 1;
      let close = item[open..].find("</tag>").expect("tag close") + open;
      labels.push((class, item[open..close].to_string()));
    }
    rest = &rest[item_end..];
  }

  // Gap 1 — `\bibliographystyle{alpha}` (CITE_STYLE=AY) is Perl's ABBREVIATED
  // label branch, not the spelled-out author-year one.
  assert!(
    !x.contains("ltx_bib_author-year"),
    "an alpha bibliography must not emit author-year refnums:\n{x}"
  );

  // The order and the labels are alpha.bst's own, as pdflatex + bibtex print them (BSTRUN1): `sort.format$` counts the
  // bytes of `Ångström`, so it comes after every ASCII letter, and the label's half `n…` is `Ån`.
  // Perl's own: "ADA01", "ÅNG02", "BAK03", "SBC99a", "SDE99b".
  let texts: Vec<&str> = labels.iter().map(|(_, t)| t.as_str()).collect();
  assert_eq!(
    texts,
    vec!["Ada01", "Bak03", "SBC99", "SDE99", "\u{c5}n02"],
    "bibitem order and alpha labels:\n{x}"
  );

  // Gap 3 was NOT a gap — KNOWN_PERL_ERRORS #67. Perl's `do_year` reads the
  // ARRAY `@…::SUFFIX` while `formatBibEntry` binds the SCALAR `$…::SUFFIX`,
  // so the letter never reaches the entry body; same-host Perl 0.8.8 prints
  // ` (1999)` here, and `alpha.bst` agrees. Pinned so a future reader of
  // L613-615 does not "fix" it back.
  // Search the bibliography only: every citation link carries its entry's
  // title as `title=` (Perl CrossRef.pm:555-557), ahead of the list.
  let bib = x.find("<bibliography").expect("a bibliography");
  for needle in ["An alpha study", "A beta study"] {
    let i = bib
      + x[bib..]
        .find(needle)
        .unwrap_or_else(|| panic!("no entry titled {needle} in:\n{x}"));
    let start = x[..i].rfind("<bibitem").expect("bibitem start");
    let end = x[start..]
      .find("</bibitem>")
      .map(|e| start + e)
      .unwrap_or(x.len());
    let item = &x[start..end];
    assert!(
      item.contains("(1999)") && !item.contains("(1999a)") && !item.contains("(1999b)"),
      "the entry body of {needle} should carry the bare year, as Perl does:\n{item}"
    );
  }
}

/// `\xpatchcmd` must not swallow the rest of the document.
///
/// xpatch is an expl3 package: each public command is a `\NewDocumentCommand`
/// dispatching to `\xpatch_main:NN`, which re-reads the target's body delimited
/// by a sentinel token list, `\c__xpatch_bizarre_tl` = `**)-(**/**]-[**`. With
/// no binding, `--includestyles` raw-loaded it and that delimited scan ran to
/// end-of-file, so everything after the first `\xpatchcmd` was discarded — with
/// **zero** diagnostics.
///
/// Witness 2605.25157: `\xpatchcmd{\@tocline}` in the preamble, output truncated
/// mid-proof at source line 1292 of 1749, its own `\begin{thebibliography}` with
/// 33 `\bibitem`s never reached; now 33 entries and no errors. Perl truncates
/// identically (it raises `Error:expected:Until:**)-(**/**]-[**` twice, so our
/// silence was strictly worse) — beyond-Perl, ground truth the arXiv PDF.
/// 10 papers of the 2605+2606 residual load xpatch.
///
/// The `comment` environment here is the original witness's shape and is what
/// made the loss visible: its raw-line body skip found the mouth already at EOF
/// and reported "Skipped comment (0 lines)".
///
/// Note what this guards: the runaway needs the RAW `.sty`, which only
/// `--includestyles` loads, and a registered binding now wins over the raw load.
/// So this pins the binding — that every `\x…` command is defined and leaves the
/// document intact — which is what keeps the raw-load path unreachable.
#[test]
fn bib_xpatch_does_not_truncate_the_document() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_xpatch_truncation.tex");
  assert!(
    x.contains("After the comment block"),
    "\\xpatchcmd swallowed the rest of the document:\n{x}"
  );
  let n = x.matches("<bibitem").count();
  assert_eq!(
    n, 2,
    "expected both bibitems past the \\xpatchcmd, got {n}\n{x}"
  );
  assert!(
    !x.contains("suppressed line"),
    "the comment environment's body leaked into the output:\n{x}"
  );
}

/// A `comment` whose `\end{comment}` carries text before it on the same line
/// must not overrun and swallow the rest of the document. Witness arXiv:2606.11493.
///
/// comment.sty / pdflatex detect `\end{comment}` mid-line (like verbatim.sty's
/// `\verbatim@`) and drop the rest of that line. Perl comment.sty.ltxml matches
/// only a whole `\end{comment}` line (`/^\s*\end{comment}\s*$/`), and our prior
/// port did too (`line.trim() == end_mark`), so `…text.\end{comment}` overran to
/// EOF — in 2606.11493 it swallowed a 31-`\bibitem` thebibliography, leaving 0
/// entries with NO diagnostic. Both LaTeXML engines lose it, pdflatex keeps it;
/// the fix matches real comment.sty (surpass-Perl, OXIDIZED_DESIGN #133).
///
/// RED before the fix: 0 `<bibitem>` and "After the comment block" absent.
#[test]
fn comment_midline_end_runs_to_eof_like_pdflatex() {
  // comment.sty ends a comment only on a whole `\end{comment}` line; a
  // mid-line `…text.\end{comment}` is not an end, the comment runs to EOF and
  // pdflatex aborts ("File ended while scanning use of \next", no PDF —
  // verified 2026-09-05, which retracted OXIDIZED_DESIGN #133). We report
  // TeX's error and, like TeX, keep nothing after the open comment.
  // exactly one core error: TeX's "File ended while scanning use of \next"
  let x = cluster::convert_expecting_errors("tests/cluster_regressions/comment_midline_end.tex", 1);
  assert_eq!(x.matches("<bibitem").count(), 0, "{x}");
  assert!(!x.contains("commented reasoning"), "{x}");
}

/// A physics.sty `\qty(...)` whose argument holds a `(` inside a `{…}` group
/// must not run away and swallow the document. Witness arXiv:2605.19817.
///
/// `phys_read_arg` matched the fenced `(`/`)` by token, counting even parens
/// nested inside braces (the tracked brace level was unused), so
/// `\qty(\frac12 D_{(\alpha}…)` — physics symmetrization notation `D_{(\alpha}` —
/// never reached delimiter level 0. The read ran to EOF and pulled the following
/// `\section` and the `thebibliography` INTO the math argument (58
/// `malformed:ltx` errors, 0 bibitems, no other diagnostic). TeX's
/// delimited-argument matching skips balanced `{…}` groups; making the match
/// brace-level-aware recovers the document (Perl errors but recovers similarly).
///
/// RED before the fix: 0 `<bibitem>`, "After The Math" swallowed into the math.
#[test]
fn physics_qty_braced_paren_does_not_run_away() {
  let x = convert_and_post_clean("tests/cluster_regressions/physics_qty_braced_paren.tex");
  // physics \\qty ran away and swallowed the bibliography: the WHOLE first <bibitem> element is pinned.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &[],
    r##"<bibitem key="a" xml:id="bib.bib1" fragid="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag></tags><bibblock> First entry.</bibblock></bibitem>"##,
  );
  assert!(
    x.contains("First entry"),
    "physics \\qty: the bib entry was lost:\n{x}"
  );
  // The section AFTER the equation must render as document structure, not be
  // pulled into the math argument.
  assert!(
    x.contains("After The Math"),
    "physics \\qty swallowed the following section into the math:\n{x}"
  );
}

/// A `&` inside a delimiter-fenced macro argument must not end an alignment cell.
///
/// `tex.web` §394 `macro_call` sets `align_state:=1000000` while it scans a
/// macro's parameters, so an argument's `&` is an ordinary token. Neither Perl
/// nor this port modelled that, and the brace form hid it — cell scanning skips
/// balanced groups, but `(…)` is not a group. So `\myfence( a &0 \\ 0 &b )`
/// inside an `eqnarray` split the row mid-argument, orphaned the fences, and the
/// alignment could not close its group:
/// `Error:unexpected:\lx@begin@alignment Attempt to close a group that switched
/// to mode restricted_horizontal`. The document was truncated there and the
/// bibliography went with it.
///
/// Perl raises the identical error (11 on the 14-line repro), so `pdflatex` —
/// which renders it silently — is the ground truth. Divergence #90. This was the
/// largest cluster of the 2026-07-29 bibliography-absence residual, 28 papers;
/// witnesses 2605.05903 and 2007.06211 (revtex4-1 + physics `\mqty`).
#[test]
fn alignment_fenced_amp_does_not_split_a_row() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_alignment_fenced_amp.tex");
  assert!(
    x.contains("After the equation"),
    "the fenced `&` truncated the document:\n{x}"
  );
  let n = x.matches("<bibitem").count();
  assert_eq!(
    n, 2,
    "expected both bibitems past the alignment, got {n}\n{x}"
  );
}

/// A `\columncolor` in a p/m column, followed by a cell whose content starts with
/// `\lbrack` (then a CS `\let` to `[`), made colortbl's overhang-arg gobble run forward
/// past the row's `\\`, cascading the paragraph-column mode
/// (`\@end@tabular … internal_vertical`) — truncating the document and dropping the
/// bibliography below. `\toprule[1pt]` (a booktabs rule with an optional-width arg)
/// completes the trigger. Reading the overhang args with LaTeXML's optional reader
/// (literal `[` only, never a `\lbrack` CS) keeps the cell content, as pdflatex
/// renders it. Rust-only; witness arXiv:2606.02077 (0 -> 15 bibitems, matching Perl). Since batch 66d `\lbrack` is a
/// macro (latex.ltx:562), so `\@ifnextchar[` no longer matches it at all; the test keeps the witness's outcome.
#[test]
fn columncolor_lbrack_cell_does_not_cascade_the_column_mode() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_columncolor_lbrack_overhang.tex");
  assert!(
    x.contains("[3]") && x.contains("second cell"),
    "the `\\lbrack` cell content was eaten as a colortbl overhang arg:\n{x}"
  );
  let n = x.matches("<bibitem").count();
  assert_eq!(
    n, 1,
    "the paragraph-column mode cascade truncated the bibliography, got {n}\n{x}"
  );
}

/// chapterbib's per-unit bibliography `lists` id must be the RAW unit name so it
/// matches the citation-side `<ltx:bibref inlist=...>`; otherwise MakeBibliography
/// selects nothing (0 cited) and the References render empty. An `\include`
/// basename with `_` was the trigger: `\lx@cb@unitname` explodes it to catcode-12
/// OTHER tokens, but the digested `[unit]` arg then rendered `_` through the active
/// OT1 font (slot 0x5F = `˙` U+02D9), so `lists="chap˙one"` no longer equalled
/// `inlist="chap_one"`. Building `lists` from the arg's reverted SOURCE fixes it,
/// matching Perl (which keeps `_`). Rust-only; witness arXiv:2605.15421 (0 -> 101
/// bibitems). The `\include`d `chap_one.tex` + `refs.bib` sit in the fixture's own
/// subdir so the non-recursive `cluster_regressions` streaming sweep skips them.
#[test]
fn chapterbib_underscore_unit_lists_matches_inlist() {
  let x = convert_and_post_clean("tests/cluster_regressions/chapterbib_underscore/main.tex");
  let n = x.matches("<bibitem").count();
  assert_eq!(
    n, 1,
    "underscore unit name dropped the cited entry (lists/inlist OT1 mismatch), got {n}\n{x}"
  );
}

/// A class we have no binding for must still get biblatex when the document
/// asks for it.
///
/// A paper whose CLASS loads biblatex on its behalf never writes
/// `\usepackage{biblatex}` itself. With no binding for that class the document
/// falls back to OmniBus, `\addbibresource` is undefined, and the bibliography
/// is lost outright. `maybe_require_dependencies` does scan the shipped `.cls`
/// text for `\RequirePackage` names, but cannot resolve one built from macros —
/// now-journal.cls L267 asks for `now-\now@journalkey-biblatex` — and under
/// OmniBus that line never executes either.
///
/// OmniBus now `def_autoload`s biblatex from `\addbibresource` and
/// `\printbibliography`: both are biblatex-only and neither overlaps the natbib
/// trigger list beside it, so no document can pull in both backends this way.
/// Perl autoloads natbib but never biblatex (`OmniBus.cls.ltxml` L48-51), so
/// this is beyond Perl.
///
/// 7 papers of the 2026-07-29 residual recovered, 548 entries: 2606.06995
/// 0 -> 250, 2606.06922 0 -> 76, 2606.10538 0 -> 66, 2605.09073 0 -> 59,
/// 2605.01204 0 -> 46 (`\documentclass[sip,biber]{now-journal}`), 2605.06766
/// 0 -> 46, 2605.30377 0 -> 5 (which cites exactly 5 keys of a 19-entry
/// `.bib` — bibtex emits only what is cited). Four of those had an unrelated
/// first error (`\alsoaffiliation`, `\maintitleauthorlist`), a reminder that the
/// first error is often incidental to the loss.
#[test]
fn bib_biblatex_autoloads_under_an_unbound_class() {
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/bib_biblatex_autoload.tex");
  let n = x.matches("<bibitem").count();
  assert_eq!(
    n, 2,
    "biblatex did not autoload under the fallback class: {n} entries\n{x}"
  );
  assert!(
    x.contains("autoloaded biblatex entry") && x.contains("second autoloaded entry"),
    "the autoloaded entries did not render their titles:\n{x}"
  );
}

/// The recursive `.bib` session must mint `bib`-rooted entry ids, so a
/// single-bibliography document's anchors come out `bib.bibN` — byte-identical
/// to same-host Perl (`<li id="bib.bib1">`).
///
/// Perl builds a FRESH State per `.bib` (`MakeBibliography.pm` L181-215), so
/// its inner session always sees `n_bibliographies == 0` and names ids
/// `bib<radix_alpha(0)>` = `bib`. We deliberately SHARE the live State
/// (`bib_session.rs` module docs — the enhancement Perl's own comment asks
/// for), which leaked the outer document's count into
/// `begin_bibliography_clean` (`latex_constructs.rs:2392-2398`): the inner
/// session saw 1, minted `biba`, and every anchor came out `biba.bibN` — the
/// SECOND slot of the multi-bibliography sequence, on a document with one
/// bibliography. `bib_session::convert` now hides that count for the duration
/// of the recursive digestion.
///
/// Post then strips `^bib` and re-prepends the OUTER bibliography's id
/// (`MakeBibliography.pm` L407-415), which is why the inner ids must be
/// `bib`-rooted whichever bibliography they land in — `structure/crazybib`
/// covers the multi-bibliography sequence (`bib` / `biba` / `bibb`).
#[test]
fn bib_entry_ids_are_bib_rooted_like_perl() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_abstract_percent.tex");
  assert!(
    x.contains(r#"xml:id="bib.bib1""#),
    "first bibitem must be bib.bib1 (Perl parity), got ids: {:?}",
    x.match_indices("xml:id=\"bib")
      .map(|(i, _)| x[i..(i + 24).min(x.len())].to_string())
      .take(6)
      .collect::<Vec<_>>()
  );
  assert!(
    !x.contains(r#"xml:id="biba."#),
    "no entry may use the SECOND bibliography's prefix in a one-bibliography document"
  );
  // The citation links must agree with the anchors they point at.
  for n in 1..=4 {
    let id = format!("bib.bib{n}");
    assert!(
      x.contains(&format!(r#"xml:id="{id}""#)),
      "missing bibitem anchor {id}"
    );
  }

  // The enclosing biblist needs a `fragid` as well as an `xml:id`: the HTML5
  // XSLT's `add_id` emits the HTML `id` from `@fragid` ALONE, and `fragid` is
  // stamped by `CrossRef::fill_in_frags` only for nodes carrying an ObjectDB
  // `ID:` entry. Without MakeBibliography registering the list, Perl's
  // `<ul id="bib.L1" class="ltx_biblist">` came out here as a bare `<ul>`.
  assert!(
    x.contains(r#"xml:id="bib.L1""#),
    "biblist must keep its xml:id"
  );
  assert!(
    x.contains(r#"fragid="bib.L1""#),
    "biblist must receive a fragid, or the HTML <ul> loses its id entirely"
  );
}

/// Id-bearing markup CLONED INTO a bibliography entry (here `$E=mc^2$` in a
/// title) must keep an id all the way to HTML.
///
/// Perl's `Collector::rescan` (Collector.pm L97, called from
/// MakeBibliography.pm L71/L78) re-runs the whole Scan over the generated
/// bibliography, so such nodes get an ObjectDB entry — which is the
/// precondition `CrossRef::fill_in_frags` needs before it stamps `fragid`,
/// and the HTML5 XSLT emits the HTML `id` from `@fragid` alone. This port has
/// no rescan, so the cloned `ltx:Math` reached HTML with no id at all
/// (measured against same-host Perl 0.8.8, which emits `bib.bib1.m1a`).
/// MakeBibliography now registers every id-bearing node of the generated
/// subtree.
///
/// The id NAME is allowed to differ from Perl's: Perl's trailing `a` is a
/// `uniquifyID` artifact of cloning while the source bibentry still carried
/// the same id, which it then deletes. What must hold is that the node keeps
/// an id and that nothing dangles.
#[test]
fn bib_entry_cloned_markup_keeps_its_id() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_title_math.tex");
  let math_ids: Vec<&str> = x
    .match_indices("<Math")
    .filter_map(|(i, _)| {
      let tail = &x[i..(i + 200).min(x.len())];
      tail
        .find("xml:id=\"")
        .map(|j| &tail[j + 8..])
        .and_then(|s| s.find('"').map(|e| &s[..e]))
    })
    .collect();
  assert!(
    math_ids.iter().any(|id| id.starts_with("bib.")),
    "the math cloned into the bib title must keep a bib-rooted xml:id, got {math_ids:?}"
  );
  // …and the fragid that turns it into an HTML id.
  for id in math_ids.iter().filter(|i| i.starts_with("bib.")) {
    assert!(
      x.contains(&format!(r#"fragid="{id}""#)),
      "cloned bib markup {id} must receive a fragid"
    );
  }
}

/// Issue #410: a space-form cedilla accent `\c c` in a `.bib` field — the
/// MathSciNet `Fran\c cois` idiom — must digest to "François", NOT weld into an
/// undefined `\ccois` control sequence (the control-word-terminating space
/// dropped). The recursive BibTeX session digests EVERY field of a cited entry
/// including the non-rendered `MRREVIEWER`, so a weld surfaces as an
/// `undefined:\ccois` Error that `convert_and_post_clean`'s 0-error gate
/// catches; the rendered AUTHOR field pins the visible "François". This was
/// GENUINE-RUST-ONLY at filing (same-host Perl 0.8.8 renders "François"); the
/// expl3-cedilla catcode fix + the bib-absence campaign resolved it, and this
/// guards the `.bib` field path specifically (the `expl3_accent_catcode` test
/// only covers the INLINE accent, not the BibTeX session). Witness
/// arXiv:2605.11579 (`MRREVIEWER = {Fran\c cois\ Digne}`, 9 errors + empty
/// bibliography → 0 errors + 36 cited entries).
#[test]
fn cluster_bib_review_field_cedilla_not_welded() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_accent_review.tex");
  assert!(
    x.contains("François"),
    "the .bib AUTHOR `Digne, Fran\\c cois` must render François:\n{x}"
  );
  assert!(
    !x.contains("ccois"),
    "the space-form accent `\\c c` welded into an undefined `\\ccois` \
     (control-word-terminating space lost in the .bib field path):\n{x}"
  );
}

/// html_feedback #6720 (arXiv:2607.03177): a biblatex `\DeclareSourcemap`
/// preamble block (a biber source-mapping stage LaTeXML does not run) must not
/// break the conversion. `\DeclareSourcemap` was undefined, so its nested
/// `\maps`/`\map`/`\step`/`\regexp` reached the stomach as undefined control
/// sequences and cascaded into math-mode/`\fi` fatals. It (and its
/// `\DeclareStyleSourcemap` sibling) now gobble the rule argument as a no-op;
/// the 0-error gate below catches any regression of that cascade.
#[test]
fn cluster_biblatex_declaresourcemap_is_a_noop() {
  let x = convert_to_xml_contrib_clean("tests/cluster_regressions/biblatex_declaresourcemap.tex");
  // The document body survives — the citation and its bibresource are intact.
  assert!(
    x.contains(r#"bibrefs="beta""#),
    "the \\cite survived the sourcemap preamble:\n{x}"
  );
}

// ===========================================================================
// Citation ⇄ reference label CONSISTENCY cluster.
//
// BibTeX's core guarantee: the label of an inline citation matches the label
// printed next to that entry in the References list, in whatever style the
// bibliography uses (numeric `[N]`, or author-year `Author (Year)`). Perl
// LaTeXML's CrossRef fill phase (`make_bibcite`) honors this by reading the
// bibitem's author/year tags from the ObjectDB (populated by Scan's
// `bibitem_handler`, re-run over the generated bibliography by `rescan`) and
// interleaving them with the bibref's `<ltx:bibrefphrase>` markup.
//
// Minimal reproductions for the class of arXiv html_feedback reports where the
// inline citation does NOT match the list — the "bucket A" inline-vs-list
// mismatch: #6276 ("citations are numbered but bibliography is not"), #6302
// ("reference to [number] but hard to tell which one"), #6307 (inline by number,
// bibliography by author-year), #6534 (inline `[5]`, list "name et al" with no
// number), #6026 (list "Sensoy et al. [2018]", unclear which in-text cite maps).
// All are the same root cause: in author-year mode the inline `\cite` fell back
// to a bare number because the bibitem's author/year tags were never registered
// into the CrossRef DB. Expand this cluster with a new fixture per distinct
// reproducer.
//
// Reference numbering ORDER for citation-order styles (`unsrt`/`IEEEtran`,
// #6294/#5930) is a sibling cluster guarded just below
// (`cluster_bib_*_citation_order`): those styles number by first-citation
// appearance, not alphabetically — a deliberate surpass-Perl (Perl always
// alphabetizes, OXIDIZED_DESIGN divergence).
//
// NOT this cluster (distinct root causes, separate work): raw citekeys leaking
// from an un-emulated cite command (#6203/#6355/#6549/#6050), genuine
// non-resolution `?`/`[undef]` (#6489/#6601/#6222), a missing/empty References
// list (#6432/#6288/#6179).
// ===========================================================================

/// Tag-stripped text of each inline `<ltx:cite>` in post XML.
fn inline_cite_texts(xml: &str) -> Vec<String> {
  let mut out = Vec::new();
  let mut rest = xml;
  while let Some(s) = rest.find("<cite") {
    let after = &rest[s..];
    let Some(e) = after.find("</cite>") else {
      break;
    };
    let seg = &after[..e];
    let mut txt = String::new();
    let mut in_tag = false;
    for c in seg.chars() {
      match c {
        '<' => in_tag = true,
        '>' => in_tag = false,
        _ if !in_tag => txt.push(c),
        _ => {},
      }
    }
    out.push(txt.trim().to_string());
    rest = &after[e + "</cite>".len()..];
  }
  out
}

/// A purely numeric citation label (`2` or `[2]`) — the numeric style. In
/// author-year mode an inline cite that reduces to this is the bug: it can no
/// longer be matched to the `Author (Year)` label the References list shows.
fn numeric_label(s: &str) -> Option<u32> {
  let t = s
    .trim()
    .trim_start_matches('[')
    .trim_end_matches(']')
    .trim();
  if t.is_empty() { None } else { t.parse().ok() }
}

/// html_feedback #6276/#6302 — natbib AUTHOR-YEAR mode: the inline `\cite`/
/// `\citet`/`\citep` must render the author-year label the References list
/// shows, NOT a bare number.
///
/// The bug was GENUINE-RUST-ONLY: MakeBibliography registered only the bibitem
/// `number` into the CrossRef DB — never `authors`/`year` — so
/// `crossref::fill_in_bibrefs` fell back to the number for a `show="Authors …"`
/// bibref (inline `2` vs the list's `Beta (2002)`). Perl 0.8.8 renders
/// `Beta (2002)` inline. Fix: the rescan registers the bibitem's tags via the
/// shared `bibitem_tag_props`, and `fill_in_bibrefs` interleaves author/year
/// with the `<ltx:bibrefphrase>` children (`Beta (2002)` for `\citet`,
/// `(Beta, 2002)` for `\citep`), matching Perl `CrossRef::make_bibcite`.
#[test]
fn cluster_cite_authoryear_inline_matches_reference_label() {
  let x = convert_and_post_clean("tests/cluster_regressions/cite_labels_authoryear.tex");
  assert!(
    x.contains("ltx_bib_author-year"),
    "expected an author-year References list:\n{x}"
  );
  let cites = inline_cite_texts(&x);
  assert!(!cites.is_empty(), "no inline citations were rendered:\n{x}");
  // Every author-year inline cite carries the AUTHOR NAME (matching the list) —
  // none collapses to a bare/bracketed number.
  assert!(
    cites.iter().all(|c| numeric_label(c).is_none()),
    "an author-year inline citation rendered as a bare number, mismatching the \
     References list label: {cites:?}\n{x}"
  );
  // \citet{beta} → "Beta (2002)"; \citep{beta} → "(Beta, 2002)".
  assert!(
    cites
      .iter()
      .any(|c| c.contains("Beta") && c.contains("(2002)")),
    "\\citet should render \"Beta (2002)\": {cites:?}\n{x}"
  );
  assert!(
    cites.iter().any(|c| c.contains("(Beta, 2002)")),
    "\\citep should render \"(Beta, 2002)\": {cites:?}\n{x}"
  );
}

/// Control + regression guard for the numeric path: numeric natbib mode is
/// already consistent (inline `[N]` indexes the numbered list), and the
/// author-year fix must not disturb it.
#[test]
fn cluster_cite_numeric_inline_matches_reference_label() {
  let x = convert_and_post_clean("tests/cluster_regressions/cite_labels_numeric.tex");
  assert!(
    !x.contains("ltx_bib_author-year"),
    "numeric mode must not produce an author-year list:\n{x}"
  );
  let cites = inline_cite_texts(&x);
  assert!(!cites.is_empty(), "no inline citations were rendered:\n{x}");
  // Each inline numeric cite is the entry number (bracketed) indexing the list.
  assert!(
    cites.iter().all(|c| numeric_label(c).is_some()),
    "numeric inline citations should be numbers indexing the list: {cites:?}\n{x}"
  );
}

/// The same consistency guarantee for biblatex author-year (style=apa): the fix
/// is at the shared CrossRef/Scan layer, so a biblatex `\parencite`/`\textcite`
/// renders the author-year label the biblatex list shows — not a bare number.
/// The sibling `cluster_biblatex_authoryear` guards the CORE `<ltx:tag>`s; this
/// guards the POST inline-cite fill phase. (Reuses the rich biblatex_ay/ay.tex.)
#[test]
fn cluster_biblatex_authoryear_inline_matches_reference_label() {
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/biblatex_ay/ay.tex");
  // The `.bbl`'s entries are formatted by MakeBibliography's author-year path,
  // as a `.bib`'s are (biblatex_sty.rs `bbl_flush`): "Jones and Brown (2019)"
  // where biblatex-apa prints "Jones & Brown, 2019".
  assert!(
    x.contains("Smith (2020)") && x.contains("Jones and Brown (2019)"),
    "expected author-year labels in the biblatex References list:\n{x}"
  );
  let cites = inline_cite_texts(&x);
  // `\parencite{smith2020}` → "(Smith, 2020)"; `\textcite{jones2019}` →
  // "Jones & Brown (2019)" — the author-year label, matching the list entries
  // "Smith (2020)" / "Jones & Brown (2019)".
  assert!(
    cites.iter().any(|c| c.contains("(Smith, 2020)")),
    "\\parencite should render author-year \"(Smith, 2020)\": {cites:?}\n{x}"
  );
  assert!(
    cites
      .iter()
      .any(|c| c.contains("Jones") && c.contains("(2019)")),
    "\\textcite should render \"Jones & Brown (2019)\": {cites:?}\n{x}"
  );
  // The raw citekeys must never leak into the inline text.
  assert!(
    !x.contains(">smith2020<") && !cites.iter().any(|c| c.contains("smith2020")),
    "a raw biblatex citekey leaked into an inline citation:\n{x}"
  );
}

/// html_feedback #6609: the whole REVTeX4 family (`revtex4`, `revtex4-1`,
/// `revtex4-2`) must render NUMERIC citations BY DEFAULT — bracketed `[N]` inline
/// and a numbered reference list, like the published PDF — NOT natbib's
/// author-year default.
///
/// The real classes default to `numerical` (revtex4-2.cls L6024, revtex4-1.cls
/// L6003 → `\@booleanfalse\authoryear@sw`; revtex4 4.0 is numeric via
/// `\NAT@citenum`). Perl gives author-year for `revtex4`/`revtex4-1` and only
/// stumbles onto numeric for `revtex4-2` via a version-fallback to `revtex.cls`
/// — so this is a deliberate surpass-Perl to match the real class + PDF. Oxide
/// preloads natbib[numbers] in the class before revtex4_support pulls natbib in.
/// Witness arXiv 2606.09494 (`\bibliography{references/references}`, 65 cited).
#[test]
fn cluster_bib_revtex4_family_numeric_by_default() {
  for (tex, class) in [
    ("revtex4_2_numeric_cite.tex", "revtex4-2"),
    ("revtex4_1_numeric_cite.tex", "revtex4-1"),
    ("revtex4_numeric_cite.tex", "revtex4"),
  ] {
    let path = format!("tests/cluster_regressions/{tex}");
    // Root cause is the engine-stage citestyle attribute.
    let core = convert_to_xml(&path);
    assert!(
      core.contains(r#"citestyle="numbers""#),
      "{class} must default to citestyle=\"numbers\":\n{core}"
    );
  }
  if !check_requirements(&["apsrev4-2.bst"]) {
    return;
  }
  // Full render for the witness class: numeric refnum (`ltx_bib_key` `[N]`),
  // never author-year.
  let x = convert_and_post_clean("tests/cluster_regressions/revtex4_2_numeric_cite.tex");
  assert!(
    !x.contains("ltx_bib_author-year"),
    "revtex4-2 rendered an author-year bibliography instead of numeric:\n{x}"
  );
  assert!(
    x.contains(r#"<tag role="refnum">[1]</tag>"#),
    "revtex4-2 bibliography is missing the numeric `[N]` refnum:\n{x}"
  );
}

/// The `author-year` class option (revtex4-1.cls L6001, revtex4-2.cls L6022) is
/// the option set that overrides the numeric default where the society reads it:
/// `\documentclass[aip,author-year]` must render author-year (aip4-1.rtx:615-636;
/// without `aip` pdflatex prints numbers, aps4-1.rtx:450-452). Guards that the
/// numeric preload is a DEFAULT the class option can still flip — not a hardcoded
/// force-numbers. (`\setcitestyle` / `\bibpunct` overrides are verified against
/// Perl separately.)
#[test]
fn cluster_bib_revtex4_author_year_option_is_honored() {
  let core = convert_to_xml("tests/cluster_regressions/revtex4_authoryear_cite.tex");
  assert!(
    core.contains(r#"citestyle="authoryear""#),
    "\\documentclass[aip,author-year]{{revtex4-1}} must render author-year:\n{core}"
  );
}

/// The `<tag role="refnum">` of the reference-list `<bibitem>` carrying the given
/// `key`, from core XML.
fn bbl_refnum(xml: &str, key: &str) -> String {
  let needle = format!("key=\"{key}\"");
  for chunk in xml.split("<bibitem").skip(1) {
    if !chunk[..chunk.find('>').unwrap_or(chunk.len())].contains(&needle) {
      continue;
    }
    let entry = &chunk[..chunk.find("</bibitem>").unwrap_or(chunk.len())];
    let open = entry
      .find(r#"<tag role="refnum">"#)
      .unwrap_or_else(|| panic!("no refnum tag for {key}:\n{entry}"))
      + r#"<tag role="refnum">"#.len();
    let close = entry[open..].find("</tag>").unwrap() + open;
    return entry[open..close].to_string();
  }
  panic!("no bibitem with key {key}:\n{xml}");
}

/// html_feedback#4295 (arXiv:2410.05202, revtex4-2 / apsrev4-2 numeric): a
/// numeric-mode natbib `.bbl` (the pre-formatted `thebibliography` path, NOT the
/// `.bib`/MakeBibliography path guarded by `cluster_bib_revtex4_family_numeric_by_default`)
/// must label its References with the entry NUMBER `[N]` — matching the inline
/// `[N]` cites and pdflatex+bibtex — even for entries whose `\bibitem[{Name(Year)}]`
/// label carries an author AND a year.
///
/// SURPASS-PERL (OXIDIZED_DESIGN #126): Perl's `\NAT@wrout` (`natbib.sty.ltxml`
/// L612-613) only forces number style on an EMPTY author/year — its `$style eq
/// 'number'` guard never matches the plural `CITE_STYLE` `'numbers'`/`'super'` —
/// so a numeric `.bbl` entry with a year keeps an author-year label. Verified
/// same-host: Perl 0.8.8 emits `Shor [1994]` (numbers) / `Shor 1994` (super)
/// identically, so matching the PDF is a deliberate divergence. The empty-year
/// entry already numbered `[N]` in both engines (KNOWN_PERL_ERRORS #86 neighbour).
#[test]
fn cluster_bib_natbib_bbl_numeric_refnum() {
  // numbers mode: BOTH entries are the bracketed entry number, never author-year.
  let x = convert_to_xml("tests/cluster_regressions/natbib_bbl_numeric_refnum.tex");
  assert_eq!(
    bbl_refnum(&x, "shor_1994"),
    "[1]",
    "numbers-mode .bbl refnum must be the entry number, not an author-year label:\n{x}"
  );
  assert_eq!(
    bbl_refnum(&x, "gidney_2021"),
    "[2]",
    "empty-year numbers-mode entry stays the entry number:\n{x}"
  );

  // super mode: bare number (empty CITE_OPEN/CLOSE), never `Shor 1994`.
  let x = convert_to_xml("tests/cluster_regressions/natbib_bbl_super_refnum.tex");
  assert_eq!(
    bbl_refnum(&x, "shor_1994"),
    "1",
    "super-mode .bbl refnum must be the bare entry number:\n{x}"
  );

  // Control: author-year mode KEEPS the author-year label (fix is scoped).
  let x = convert_to_xml("tests/cluster_regressions/natbib_bbl_authoryear_refnum.tex");
  assert_eq!(
    bbl_refnum(&x, "shor_1994"),
    "Shor (1994)",
    "author-year mode must keep its author-year label:\n{x}"
  );
  assert_eq!(
    bbl_refnum(&x, "gidney_2021"),
    "(2)",
    "author-year mode empty-year entry falls back to the number:\n{x}"
  );
}

// ===========================================================================
// Citation-ORDER numbering for unsorted bibliography styles (html_feedback
// #6294, IEEE `\bibliographystyle{IEEEtran}`; sibling #5930).
//
// bibtex's own guarantee: an UNSORTED `.bst` (`unsrt`, `unsrtnat`, `ieeetr`,
// `IEEEtran`) numbers the References in the order entries are first cited, NOT
// alphabetically. LaTeXML's MakeBibliography always `unisort`s — so a paper
// whose figure captions hard-code "[2], [3], [4]" (baked into the PDF) gets a
// mismatched, alphabetized list. Both Perl AND oxide alphabetize here, so this
// is a deliberate surpass-Perl: oxide honors the `sort='false'` flag
// (OXIDIZED_DESIGN divergence). Perl even maps `IEEEtran`→`sort='true'`
// (IEEEtran.cls.ltxml L331), itself unfaithful to `IEEEtran.bst`; oxide maps
// `IEEEtran`/`ieeetr`→`sort='false'` to match the real `.bst` and the PDF.
//
// Witness arXiv 2510.05438 (`\documentclass{IEEEtran}`,
// `\bibliographystyle{IEEEtran}`, `\bibliography{...}`, 17 entries).
// ===========================================================================

/// `(refnum, key)` of each reference-list `<bibitem>`, in list order, from
/// post-processed ltx XML — enough to prove WHICH bib key received `[1]`.
fn reference_list_order(xml: &str) -> Vec<(u32, String)> {
  let mut out = Vec::new();
  let mut rest = xml;
  while let Some(s) = rest.find("<bibitem") {
    let after = &rest[s..];
    let end = after.find("</bibitem>").unwrap_or(after.len());
    let seg = &after[..end];
    let key = seg
      .find("key=\"")
      .map(|i| {
        let tail = &seg[i + "key=\"".len()..];
        tail[..tail.find('"').unwrap_or(tail.len())].to_string()
      })
      .unwrap_or_default();
    // Content of the `role="refnum"` tag (the `>` after `role="refnum"` closes
    // the opening `<tag …>`; attributes never contain `>`, so this is robust to
    // attribute order).
    let refnum = seg
      .find("role=\"refnum\"")
      .and_then(|i| seg[i..].find('>').map(|j| &seg[i + j + 1..]))
      .and_then(|tail| tail.find('<').map(|k| &tail[..k]))
      .and_then(numeric_label);
    if let Some(n) = refnum {
      out.push((n, key));
    }
    rest = &after[end..];
  }
  out
}

/// html_feedback #6294 — `\bibliographystyle{unsrt}` and `{IEEEtran}` number the
/// References list by CITATION ORDER, and the inline `[N]` cites index that
/// order. Body cites in the order gamma, alpha, beta, so the fixed list is
/// gamma=[1], alpha=[2], beta=[3] (alphabetical would be alpha/beta/gamma).
#[test]
fn cluster_bib_unsrt_citation_order() {
  for (tex, bst) in [
    ("cite_order_unsrt.tex", "unsrt.bst"),
    ("cite_order_ieeetran.tex", "IEEEtran.bst"),
  ] {
    if !check_requirements(&[bst]) {
      continue;
    }
    let x = convert_and_post_clean(&format!("tests/cluster_regressions/{tex}"));
    // Inline cites in reading order (gamma, alpha, beta) read [1], [2], [3].
    let nums: Vec<u32> = inline_cite_texts(&x)
      .iter()
      .filter_map(|c| numeric_label(c))
      .collect();
    assert_eq!(
      nums,
      vec![1, 2, 3],
      "{tex}: inline citations must follow citation order (gamma=1, alpha=2, \
       beta=3), got {nums:?}\n{x}"
    );
    // The References list itself is ordered gamma, alpha, beta — the first-cited
    // entry (Gamma) is [1] and appears first.
    let order = reference_list_order(&x);
    assert_eq!(
      order.len(),
      3,
      "{tex}: expected 3 reference entries, got {order:?}\n{x}"
    );
    assert_eq!(
      order,
      vec![
        (1, "gamma".to_string()),
        (2, "alpha".to_string()),
        (3, "beta".to_string()),
      ],
      "{tex}: the References list must be numbered by citation order \
       (gamma=[1], alpha=[2], beta=[3]), got {order:?}\n{x}"
    );
  }
}

/// The engine half of the fix: `\bibliographystyle{IEEEtran}` (and `{unsrt}`)
/// reach the core `<ltx:bibliography>` as `bibstyle="…"`, `citestyle="numbers"`
/// and the style's order, `sort` (the engine's CITE_SORT, the one fact post
/// numbers by; GA3, OXIDIZED_DESIGN_DIVERGENCES #116). `IEEEtran` in particular
/// must be KNOWN (it maps to numeric+unsorted); before the fix it was an "unknown
/// bibstyle".
#[test]
fn cluster_bib_bibstyle_is_known_numeric() {
  for (tex, bibstyle, sort) in [
    ("cite_order_unsrt.tex", "unsrt", "false"),
    ("cite_order_ieeetran.tex", "IEEEtran", "false"),
    ("cite_order_plain.tex", "plain", "true"),
  ] {
    let core = convert_to_xml(&format!("tests/cluster_regressions/{tex}"));
    assert_bibliography_attributes(tex, &core, &[
      &format!(r#" bibstyle="{bibstyle}""#),
      r#" citestyle="numbers""#,
      &format!(r#" sort="{sort}""#),
    ]);
  }
}

/// Every one of `attributes` on the document's (first) `<bibliography>` tag.
fn assert_bibliography_attributes(tex: &str, xml: &str, attributes: &[&str]) {
  let tag = xml
    .find("<bibliography ")
    .map(|i| &xml[i..i + xml[i..].find('>').unwrap_or(0)])
    .unwrap_or_default();
  for attribute in attributes {
    assert!(
      tag.contains(attribute),
      "{tex}: expected{attribute} on ltx:bibliography, got {tag}\n{xml}"
    );
  }
}

/// The style's order is one fact, `sort` on `ltx:bibliography`, and a citation's own sorting another (`CITE_SORTCITES`,
/// natbib's `sort` and cite.sty's): a style named in the preamble sorts no citation (`plain` once printed "[1, 3]" for
/// pdflatex's "[3, 1]"), natbib's `sort` still does, and a bibunit's style reaches its own list. Rows: fixture, the
/// tag's style attributes, the citations, the list's keys in order (pdflatex+bibtex, each fixture's header).
#[test]
fn cluster_bib_order_is_the_styles_sort_fact() {
  type Row<'a> = (&'a str, [&'a str; 3], [&'a str; 2], [&'a str; 3]);
  let rows: [Row; 4] = [
    (
      "cite_order_plain_preamble",
      [
        r#" bibstyle="plain""#,
        r#" citestyle="numbers""#,
        r#" sort="true""#,
      ],
      ["[3, 1]", "[2]"],
      ["alpha", "beta", "gamma"],
    ),
    (
      "natbib_plainnat_preamble",
      [
        r#" bibstyle="plainnat""#,
        r#" citestyle="numbers""#,
        r#" sort="true""#,
      ],
      ["[3, 1]", "[2]"],
      ["alpha", "beta", "gamma"],
    ),
    (
      "natbib_sort_unsrtnat_preamble",
      [
        r#" bibstyle="unsrtnat""#,
        r#" citestyle="numbers""#,
        r#" sort="false""#,
      ],
      ["[1, 2]", "[3]"],
      ["gamma", "alpha", "beta"],
    ),
    (
      "bibunits_unsrt_order",
      [
        r#" bibstyle="unsrt""#,
        r#" citestyle="numbers""#,
        r#" sort="false""#,
      ],
      ["[1, 2]", "[3]"],
      ["gamma", "alpha", "beta"],
    ),
  ];
  for (tex, attributes, cites, keys) in rows {
    let x = convert_and_post_clean(&format!("tests/cluster_regressions/{tex}.tex"));
    assert_bibliography_attributes(tex, &x, &attributes);
    assert_eq!(inline_cite_texts(&x), cites, "{tex}: the citations\n{x}");
    assert_eq!(
      reference_list_keys(&x),
      keys,
      "{tex}: the list's order\n{x}"
    );
  }
  // multibib's lists after natbib took `\bibstyle` (`\lx@mb@open`, multibib_sty.rs; revGA3): each list's style
  // attributes, then its keys in order among those pdflatex prints in it (every list holds every cited entry, MBAL).
  type ListRow<'a> = (&'a str, [([&'a str; 2], &'a [&'a str]); 2]);
  let multibib: [ListRow; 2] = [
    ("multibib_natbib_list_unsrtnat", [
      ([r#" bibstyle="plainnat""#, r#" sort="true""#], &["d"]),
      ([r#" bibstyle="unsrtnat""#, r#" sort="false""#], &[
        "c", "a", "b",
      ]),
    ]),
    ("multibib_natbib_list_plainnat", [
      ([r#" bibstyle="unsrtnat""#, r#" sort="false""#], &["d"]),
      ([r#" bibstyle="plainnat""#, r#" sort="true""#], &[
        "a", "b", "c",
      ]),
    ]),
  ];
  for (tex, expected) in multibib {
    let x = convert_and_post_contrib_clean(&format!("tests/cluster_regressions/{tex}.tex"));
    let bibs: Vec<String> = x
      .split("<bibliography ")
      .skip(1)
      .map(|b| format!("<bibliography {b}"))
      .collect();
    assert_eq!(bibs.len(), 2, "{tex}: two lists\n{x}");
    for (bib, (attributes, keys)) in bibs.iter().zip(expected) {
      assert_bibliography_attributes(tex, bib, &attributes);
      let listed: Vec<String> = reference_list_keys(bib)
        .into_iter()
        .filter(|k| keys.contains(&k.as_str()))
        .collect();
      assert_eq!(listed, keys, "{tex}: a list's order\n{x}");
    }
  }
}

/// Control: a SORTED style (`plain`) must stay ALPHABETICAL — the citation-order
/// path must not leak into the default. Body cites gamma, alpha, beta, so the
/// list stays alpha=[1], beta=[2], gamma=[3] and the inline cites read
/// [3], [1], [2].
#[test]
fn cluster_bib_plain_stays_alphabetical() {
  let x = convert_and_post_clean("tests/cluster_regressions/cite_order_plain.tex");
  let nums: Vec<u32> = inline_cite_texts(&x)
    .iter()
    .filter_map(|c| numeric_label(c))
    .collect();
  assert_eq!(
    nums,
    vec![3, 1, 2],
    "plain must stay alphabetical (alpha=1, beta=2, gamma=3), so inline cites \
     gamma/alpha/beta read [3],[1],[2], got {nums:?}\n{x}"
  );
  let order = reference_list_order(&x);
  assert_eq!(
    order,
    vec![
      (1, "alpha".to_string()),
      (2, "beta".to_string()),
      (3, "gamma".to_string()),
    ],
    "plain: the References list must stay ALPHABETICAL (alpha=[1], beta=[2], \
     gamma=[3]), got {order:?}\n{x}"
  );
}

// ===========================================================================
// Citation-ORDER numbering reaches the natbib/revtex arm (html_feedback
// #5930/#6095): revtex4-2 / natbib papers with `\bibliographystyle{ieeetr}`.
//
// natbib drops the bibstyle name at `\bibstyle` — its `[numbers]`/`nobibstyle`
// option does `\let\bibstyle\@gobble`, and its author-year `\bibstyle` has no
// `\bibstyle@ieeetr` preset — so the #6294 fix (which reads the bibstyle name)
// saw nothing. The kernel `\bibliographystyle` now records the name BEFORE
// dispatching, so an unsorted NUMERIC natbib/revtex list is numbered in citation
// order too. Author-year natbib lists stay alphabetical (the citestyle guard).
// Witness arXiv 2602.00643 (revtex4-2 + ieeetr; oxide now matches bibtex .bbl
// key-for-key across all 10 entries).
// ===========================================================================

/// The bib `key`s of the reference-list `<bibitem>`s in list order (works for
/// numeric AND author-year lists, unlike `reference_list_order`).
fn reference_list_keys(xml: &str) -> Vec<String> {
  let mut out = Vec::new();
  let mut rest = xml;
  while let Some(s) = rest.find("<bibitem") {
    let after = &rest[s..];
    let end = after.find('>').unwrap_or(after.len());
    let tag = &after[..end];
    if let Some(i) = tag.find("key=\"") {
      let tail = &tag[i + "key=\"".len()..];
      out.push(tail[..tail.find('"').unwrap_or(tail.len())].to_string());
    }
    rest = &after[end..];
  }
  out
}

/// html_feedback #5930/#6095 — `[numbers]natbib` (and revtex4-2) with an unsorted
/// numeric style numbers the References by citation order. Body cites
/// gamma/alpha/beta, so the fixed list is gamma=[1], alpha=[2], beta=[3].
#[test]
fn cluster_bib_natbib_numeric_citation_order() {
  let x = convert_and_post_clean("tests/cluster_regressions/natbib_num_ieeetr.tex");
  let nums: Vec<u32> = inline_cite_texts(&x)
    .iter()
    .filter_map(|c| numeric_label(c))
    .collect();
  assert_eq!(
    nums,
    vec![1, 2, 3],
    "[numbers]natbib+ieeetr inline cites must follow citation order: {nums:?}\n{x}"
  );
  assert_eq!(
    reference_list_order(&x),
    vec![
      (1, "gamma".to_string()),
      (2, "alpha".to_string()),
      (3, "beta".to_string()),
    ],
    "[numbers]natbib+ieeetr References must be numbered by citation order\n{x}"
  );
}

/// Control 1: `[numbers]natbib + plainnat` is numeric but SORTED, so it stays
/// ALPHABETICAL — the citation-order path is gated on an UNSORTED `.bst`, not on
/// natbib-numeric alone.
#[test]
fn cluster_bib_natbib_numeric_sorted_stays_alphabetical() {
  let x = convert_and_post_clean("tests/cluster_regressions/natbib_num_plainnat.tex");
  assert_eq!(
    reference_list_keys(&x),
    vec!["alpha", "beta", "gamma"],
    "[numbers]natbib+plainnat (sorted) must stay alphabetical\n{x}"
  );
}

/// Control 2: the `.bst` alone orders the list, whatever natbib prints: author-year natbib + ieeetr is in citation
/// order, as pdflatex + bibtex print it, "(1), then (2), and finally (3)" (BSTRUN1; before, alphabetical).
#[test]
fn cluster_bib_natbib_authoryear_keeps_the_style_s_order() {
  let x = convert_and_post_clean("tests/cluster_regressions/natbib_ay_ieeetr.tex");
  assert_eq!(
    reference_list_keys(&x),
    vec!["gamma", "alpha", "beta"],
    "ieeetr does not sort\n{x}"
  );
  // (a label natbib finds no names in is a number: `\NAT@force@numbers`; 2604.21752, 2605.09054)
  assert_eq!(cites(&x), vec!["1", "2", "3"], "{x}");
  // (and says no year, so the entries do, as in the PDF; before, they had none: 2512.00205)
  let years = latexml::util::test::xml_elements(&x, "text", &["class=\"ltx_bib_year\""]);
  let years: Vec<String> = years
    .iter()
    .map(|year| latexml::util::test::markup_text(year))
    .collect();
  assert_eq!(years, vec!["(2021)", "(2019)", "(2020)"], "{x}");
}

/// biblatex's public formatting family (`\mkbibemph`, `\mkbibbold`, …) and its
/// punctuation-buffer no-ops (`\nopunct`, `\isdot`, `\newunit`) are defined by the
/// binding (biblatex.sty:13084-13093 `\newrobustcmd`; `\blx@regimcs` :1137 is
/// stubbed, so the names must exist directly). biblatex-chicago's dates-test.bib
/// uses them inside `title`/`note` fields; the undefined `\mkbibemph` leaked its
/// argument unemphasized in 7 corpus manuals and `\nopunct` errored in 4. The
/// whole first `<bibitem>` is pinned: the emphasis and bold reach the title, the
/// note ends cleanly.
#[test]
fn biblatex_formatting_family_renders_in_bib_fields() {
  let x =
    convert_and_post_contrib_clean("tests/cluster_regressions/biblatex_formatting_family.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"marlin\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="marlin" type="article" xml:id="bib.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">2020</tag><tag class="ltx_bib_title" role="title">Review of The Last Marlin and Others</tag><tag class="ltx_bib_key" close="]" open="[" role="refnum">1</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Ann Author</text><text class="ltx_bib_year"> (2020)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Review of <emph font="italic">The Last Marlin</emph> and <text font="bold">Others</text></text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal of Testing</text>.</bibblock><bibblock xml:space="preserve">Note: <text class="ltx_bib_note">from a broadcast on</text></bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
}

/// A biblatex document reads titles AS ENTERED (`BibTeX_title_case` = `asis`,
/// like amsrefs): biber never runs BibTeX's `change.case$`, whose "t" mode
/// lowercases unbraced control sequences too (`\H`→`\h`, `\TeX`→`\tex`) —
/// that breakage is real and SHARED for classic `\bibliography` documents, but
/// a biblatex+biber PDF renders `Erdős` and `TeX`. Witnesses biblatex2bibitem
/// (`\h` ×3), aomsample/abntexto-style `\TeX` titles under biblatex.
#[test]
fn biblatex_title_case_is_as_entered() {
  let x =
    convert_and_post_contrib_clean("tests/cluster_regressions/biblatex_formatting_family.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"erdos\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib2" key="erdos" type="article" xml:id="bib.bib2"><tags><tag class="ltx_bib_number" role="number">2</tag><tag class="ltx_bib_author" role="authors">Writer</tag><tag class="ltx_bib_year" role="year">2021</tag><tag class="ltx_bib_title" role="title">On a Question of Erdős and Ulam About TeX</tag><tag class="ltx_bib_key" close="]" open="[" role="refnum">2</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Bob Writer</text><text class="ltx_bib_year"> (2021)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">On a Question of Erdős and Ulam About <text class="ltx_TeX_logo" cssstyle="letter-spacing:-0.2em; margin-right:0.2em">T<text cssstyle="font-variant:small-caps;font-size:120%;" yoffset="-0.2ex">e</text>X</text></text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal of Testing</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
}

/// Batch 56cd: a `.bib` field's marked-up content is deep-cloned into the
/// rendered entry (`clone_subtree`, latexml_post/src/document.rs), and that
/// clone used to copy attributes out of a HashMap — so `note={\url{…}}`'s
/// `<ref class="ltx_url" href=… font=…>` came out in a different attribute
/// order on every run (all six permutations observed while pinning the
/// snapshots above; the core XML and a body `\url` were stable). Perl's
/// `Post.pm:1259` `cloneNode(1)` keeps the source order, which the core
/// builder emits sorted; the clone now sorts too. Four runs must agree
/// byte-for-byte on the whole start tag.
#[test]
fn cloned_bib_field_markup_has_deterministic_attribute_order() {
  let mut tags = Vec::new();
  for _ in 0..4 {
    let x = convert_and_post("tests/cluster_regressions/bib_field_markup.tex");
    let r = latexml::util::test::xml_element(&x, "ref", &["ltx_url", "https://example.org/a"])
      .unwrap_or_default();
    let start = r[..r.find('>').map_or(r.len(), |i| i + 1)].to_string();
    tags.push(start);
  }
  assert!(
    tags.iter().all(|t| t == &tags[0]),
    "attribute order varied across runs: {tags:?}"
  );
  assert_eq!(
    tags[0], "<ref class=\"ltx_url\" font=\"typewriter\" href=\"https://example.org/a\">",
    "{tags:?}"
  );
}

/// Batch 56ce: the recursive `.bib` digestion runs in the DOCUMENT's default
/// font. The monolithic pipeline reuses the live State (so preamble macros
/// reach the fields), and a body that leaves `\ttfamily` in force — abntexto's
/// doc-point macro through an unbounded `\hyperlink` — made every field a
/// `<text font="typewriter">` wrapper that broke the `<bibentry>` nesting
/// (99 `#PCDATA isn't allowed in <ltx:bibentry>`; Perl's fresh per-`.bib`
/// state starts at the default font, 0 errors). `\normalfont` before the
/// entries; the whole first `<bibitem>` is pinned, note nested, no font wrapper.
#[test]
fn bib_entries_digest_in_the_default_font() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_font_state.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"a\""],
    r##"<bibitem class="ltx_bib_book" fragid="bib.bib1" key="a" type="book" xml:id="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">2000</tag><tag class="ltx_bib_title" role="title">First Title</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Alpha Author</text><text class="ltx_bib_year"> (2000)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">First Title</text>.</bibblock><bibblock xml:space="preserve"> <text class="ltx_bib_publisher">P</text>.</bibblock><bibblock xml:space="preserve">Note: <text class="ltx_bib_note">visible, nested</text></bibblock></bibitem>"##,
  );
  assert!(x.contains("key=\"b\""), "second entry lost:\n{x}");
}

/// The `.bib` session digests its entries in the font the document's `\normalfont` selects where `\bibliography`
/// stands (sect11.rs `\lx@bibliography` records it; OXIDIZED_DESIGN_DIVERGENCES #779): a
/// `\renewcommand\familydefault{\sfdefault}` document's entries are sans (pdflatex CMSS10), while one that switches
/// to sans only after its bibliography keeps them serif (pdflatex CMR10; cmpj3.sty's `\ukrainianpart`, 2603.23615),
/// where the session, run after the document in its live state, read the defaults of the document's end.
#[test]
fn bib_entries_take_the_defaults_where_the_bibliography_stands() {
  let after = convert_and_post_clean(
    "tests/cluster_regressions/bib_font_defaults_after_the_bibliography.tex",
  );
  latexml::util::test::assert_element(
    &after,
    "bibitem",
    &["key=\"a\""],
    r##"<bibitem class="ltx_bib_book" fragid="bib.bib1" key="a" type="book" xml:id="bib.bib1"><tags><tag><text font="sansserif">[1]</text></tag><tag role="refnum"><text font="sansserif">1</text></tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">2001</tag><tag class="ltx_bib_title" role="title">Serif Title</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Alpha Author</text><text class="ltx_bib_year"> (2001)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Serif Title</text>.</bibblock><bibblock xml:space="preserve"> <text class="ltx_bib_publisher">P</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  // The sans document's title and publisher are sans, as the PDF. Its author names and year, which the post stage
  // builds (`ltx_bib_author`, `ltx_bib_year`), are not yet: SYNC_STATUS "Font-Selection Chain Residuals" 5, left out
  // here rather than pinned wrong.
  let sans =
    convert_and_post_clean("tests/cluster_regressions/bib_font_defaults_sans_document.tex");
  latexml::util::test::assert_element(
    &sans,
    "text",
    &["class=\"ltx_bib_title\""],
    r##"<text class="ltx_bib_title"><text font="sansserif">Sans Title</text></text>"##,
  );
  latexml::util::test::assert_element(
    &sans,
    "text",
    &["class=\"ltx_bib_publisher\""],
    r##"<text class="ltx_bib_publisher"><text font="sansserif">P</text></text>"##,
  );
}

/// Surpass #229: a `.bib` field value ending in an escaped space keeps it.
/// `type={Memo No.\ }` trimmed to a lone `\` welded with the splice's closing
/// brace and swallowed the next entries (asmejour, 23 malformed; real bibtex
/// misbehaves the same way). Both entries are pinned whole.
#[test]
fn bib_field_trailing_control_space_survives_trimming() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_trailing_space.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"a\""],
    r##"<bibitem class="ltx_bib_report" fragid="bib.bib1" key="a" type="report" xml:id="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">1958</tag><tag class="ltx_bib_title" role="title">Report title</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">X Author</text><text class="ltx_bib_year"> (1958)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Report title</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_type">Memo No. </text></bibblock><bibblock xml:space="preserve"> <text class="ltx_bib_number">5</text>,  <text class="ltx_bib_publisher">Inst</text>,  <text class="ltx_bib_place">City</text>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"b\""],
    r##"<bibitem class="ltx_bib_book" fragid="bib.bib2" key="b" type="book" xml:id="bib.bib2"><tags><tag>[2]</tag><tag role="refnum">2</tag><tag class="ltx_bib_author" role="authors">Writer</tag><tag class="ltx_bib_year" role="year">2000</tag><tag class="ltx_bib_title" role="title">Book Title</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Y Writer</text><text class="ltx_bib_year"> (2000)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Book Title</text>.</bibblock><bibblock xml:space="preserve"> <text class="ltx_bib_publisher">Pub</text>.</bibblock></bibitem>"##,
  );
}

/// Surpass #231: a `.bib` written by `filecontents` lives only in the session's
/// virtual file store; MakeBibliography served it from there (Perl's
/// `pathname_find` misses it, MakeBibliography.pm:92-93 — docsurvey, chet,
/// xreview, koma-moderncvclassic, rub-kunstgeschichte, chemplants).
#[test]
fn filecontents_bib_feeds_the_bibliography() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_from_filecontents.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"a\""],
    r##"<bibitem class="ltx_bib_book" fragid="bib.bib1" key="a" type="book" xml:id="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">2001</tag><tag class="ltx_bib_title" role="title">Written Inline</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Alpha Author</text><text class="ltx_bib_year"> (2001)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Written Inline</text>.</bibblock><bibblock xml:space="preserve"> <text class="ltx_bib_publisher">P</text>.</bibblock></bibitem>"##,
  );
}

/// A `.bib` named with a directory that does not exist beside the document
/// (`\addbibresource{../bibtex/bib/x.bib}`: biblatex-apa-test.tex:69 mirrors
/// the TeX Live source tree while the file ships next to the `.tex`) is found
/// by its basename once the exact path misses (make_bibliography.rs; Perl's
/// `pathname_find` misses the same way). The whole `<bibitem>` is pinned.
#[test]
fn pathful_bib_resource_falls_back_to_its_basename() {
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/biblatex_pathful_family.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"pathful\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="pathful" type="article" xml:id="bib.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">2001</tag><tag class="ltx_bib_title" role="title">A Pathful Resource</tag><tag class="ltx_bib_key" close="]" open="[" role="refnum">1</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Ann Author</text><text class="ltx_bib_year"> (2001)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A Pathful Resource</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal of Paths</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
}

/// `\begin{refsection}[resources]` registers its resources
/// (biblatex.sty:10757 `\blx@refsection` records them; biblatex-apa6-test:444
/// declares its only `.bib` this way): the entry cited inside resolves.
#[test]
fn refsection_optional_argument_registers_its_resources() {
  let x =
    convert_and_post_contrib_clean("tests/cluster_regressions/biblatex_refsection_family.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"sectioned\""],
    r##"<bibitem class="ltx_bib_book" fragid="bib.bib1" key="sectioned" type="book" xml:id="bib.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_author" role="authors">Writer</tag><tag class="ltx_bib_year" role="year">2002</tag><tag class="ltx_bib_title" role="title">Sectioned Reading</tag><tag class="ltx_bib_key" close="]" open="[" role="refnum">1</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Wil Writer</text><text class="ltx_bib_year"> (2002)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Sectioned Reading</text>.</bibblock><bibblock xml:space="preserve"> <text class="ltx_bib_publisher">Press</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
}

/// abntex2cite.sty:375 redefines `\bibliography` to `\@input@{\jobname.bbl}`,
/// a file only a bibtex run produces, so the reference list vanished at 0
/// errors (its manual is half bibliography; Perl has no binding and loses it
/// too). The contrib binding repoints `\bibliography` at the native
/// `\lx@ifusebbl` route, as Perl does for bibunits (#87). Whole `<bibitem>`.
#[test]
fn abntex2cite_bibliography_runs_the_bib_session() {
  if !check_requirements(&["abntex2cite.sty"]) {
    return;
  }
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/abntex2cite_family.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"abnt1\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="abnt1" type="article" xml:id="bib.bib1"><tags><tag>1  </tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">2003</tag><tag class="ltx_bib_title" role="title">A numbered reference</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">A. Author</text><text class="ltx_bib_year"> (2003)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A numbered reference</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal of Standards</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "para",
    &[],
    r##"<para fragid="p1" xml:id="p1"><p>Text <cite class="ltx_cite_numeric ltx_citemacro_cite">[<ref href="#bib.bib1" idref="bib.bib1" title="A numbered reference">1</ref>]</cite>.</p></para>"##,
  );
}

/// abntex2cite's own `.bib` fields reach the reference list as its `.bst`s print
/// them (abntex2-num.bst:26-49, :597-605, :993-1001): `furtherresp` and `abnt-note` as notes, an
/// empty `illustrated` as "il.", `dimensions`, `urlaccessdate` as the access date, the `url`
/// shown; the style is recorded, so `abntex2-num` numbers by first citation (its `presort`
/// drops the sort key, :2021-2022 — Faria, cited first, is [1] though Central sorts first) and
/// abbreviates given names (`#0 'abnt.full.initials`, :2045). `\citeyear`/`\citeauthoronline`
/// read values only a real BibTeX run leaves in the `.aux` (:927, :1019) and printed "??"; they
/// are the kernel's bibrefs. pdflatex+bibtex: "Veja (1) e (2): em 1994, Faria." / "1 FARIA, J.
/// E. Direitos humanos. São Paulo: Malheiros, 1994." / "2 CENTRAL do Brasil. Roteiro de Marcos
/// Bernstein. Riofilme, 1998. il., 21 cm. Disponível em: …". Pinned residuals: the kernel's
/// "[1]" brackets, the upper-case author. Witness: the abntex2cite manual
/// (recall 80.5 → 87.9 %). Whole `<bibitem>`s and `<para>`.
#[test]
fn abntex2cite_prints_its_fields_and_year_citations() {
  if !check_requirements(&["abntex2cite.sty"]) {
    return;
  }
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/abntex2cite_fields.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"alpha1994\""],
    r##"<bibitem class="ltx_bib_book" fragid="bib.bib2" key="alpha1994" type="book" xml:id="bib.bib2"><tags><tag>1  </tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Faria</tag><tag class="ltx_bib_year" role="year">1994</tag><tag class="ltx_bib_title" role="title">Direitos humanos</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">J. E. Faria</text><text class="ltx_bib_year"> (1994)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Direitos humanos</text>.</bibblock><bibblock xml:space="preserve"> <text class="ltx_bib_publisher">Malheiros</text>, <text class="ltx_bib_place">São Paulo</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"zeta1998\""],
    r##"<bibitem class="ltx_bib_book" fragid="bib.bib1" key="zeta1998" type="book" xml:id="bib.bib1"><tags><tag>2  </tag><tag role="refnum">2</tag><tag class="ltx_bib_year" role="year">1998</tag><tag class="ltx_bib_title" role="title">CENTRAL do Brasil</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_year"> (1998)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">CENTRAL do Brasil</text>.</bibblock><bibblock xml:space="preserve"> <text class="ltx_bib_publisher">Riofilme</text>.</bibblock><bibblock xml:space="preserve">Note: <text class="ltx_bib_note">Roteiro de Marcos Bernstein. il. 21 cm. Filme premiado em Berlim</text></bibblock><bibblock xml:space="preserve">Accessed: <text class="ltx_bib_accessed">10 mar. 2002</text></bibblock><bibblock xml:space="preserve">External Links: <text class="ltx_bib_links"><ref class="ltx_bib_external" href="http://www.example.org/filme">http://www.example.org/filme</ref></text></bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "para",
    &[],
    r##"<para fragid="p1" xml:id="p1"><p>Veja <cite class="ltx_cite_numeric ltx_citemacro_cite">[<ref href="#bib.bib2" idref="bib.bib2" title="Direitos humanos">1</ref>]</cite> e <cite class="ltx_cite_numeric ltx_citemacro_cite">[<ref href="#bib.bib1" idref="bib.bib1" title="CENTRAL do Brasil">2</ref>]</cite>: em <cite class="ltx_citemacro_citeyear"><ref href="#bib.bib2" idref="bib.bib2" title="Direitos humanos">1994</ref></cite>, <cite class="ltx_citemacro_citeauthor"><ref href="#bib.bib2" idref="bib.bib2" title="Direitos humanos">Faria</ref></cite>.</p></para>"##,
  );
}

/// The same citations with the `.bbl` BibTeX wrote (abntex2-num.bst over abntex2cite_fields.bib; no
/// `.bib` beside it, so no `.bib` session): each entry's author and year come from its
/// `\abntrefinfo{EXPL}{IMPL}{YEAR}` (abntex2-num.bst:1375), which tags the bibitem, so
/// `\citeyear`/`\citeauthoronline` print them — the 57cm binary printed the refnum ("em 2, 2.")
/// and `Error:undefined:\abntnextkey`. pdflatex: "Veja (1) e (2): em 1994, Faria." Whole
/// `<bibitem>`s and `<para>`.
#[test]
fn abntex2cite_bbl_carries_author_and_year() {
  if !check_requirements(&["abntex2cite.sty"]) {
    return;
  }
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/abntex2cite_bbl.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"alpha1994\""],
    r##"<bibitem fragid="bib.bib2" key="alpha1994" xml:id="bib.bib2"><tags><tag>2  </tag><tag role="refnum">2</tag><tag role="authors">Faria</tag><tag role="year">1994</tag></tags><bibblock>FARIA, J. E. <emph font="italic">Direitos humanos</emph>. São Paulo: Malheiros, 1994.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"zeta1998\""],
    r##"<bibitem fragid="bib.bib1" key="zeta1998" xml:id="bib.bib1"><tags><tag>1  </tag><tag role="refnum">1</tag><tag role="authors">Central…</tag><tag role="year">1998</tag></tags><bibblock>CENTRAL do Brasil. Roteiro de Marcos Bernstein. Riofilme, 1998. il., 21 cm. Disponível em: <ref class="ltx_nolink ltx_url" font="typewriter" href="http://www.example.org/filme">&lt;http://www.example.org/filme&gt;</ref>. Acesso em: 10 mar. 2002.<note fragid="footnote1" mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>Filme premiado em Berlim</note></bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "para",
    &[],
    r##"<para fragid="p1" xml:id="p1"><p>Veja <cite class="ltx_cite_numeric ltx_citemacro_cite">[<ref idref="bib.bib1">1</ref>]</cite> e <cite class="ltx_cite_numeric ltx_citemacro_cite">[<ref idref="bib.bib2">2</ref>]</cite>: em <cite class="ltx_citemacro_citeyear"><ref idref="bib.bib2">1994</ref></cite>, <cite class="ltx_citemacro_citeauthor"><ref idref="bib.bib2">Faria</ref></cite>.</p></para>"##,
  );
}

/// abntex2cite's author-date system (`alf`, abntex2cite.sty:600): `\cite` is parenthetical,
/// several works separated by ";" (:453, :637), and `\citeonline`/`\citen` textual (:722-723),
/// with the page after the year — pdflatex+bibtex "Veja (FARIA, 1994, p. 5); Faria (1994, p. 7):
/// em 1994, FARIA. Ambos (FARIA, 1994; SILVA; SOUZA, 2000); Silva e Souza (2000)." Pinned
/// residuals: the upper-case parenthetical author, "and" for "e". Whole `<para>`.
#[test]
fn abntex2cite_alf_cites_author_and_year() {
  if !check_requirements(&["abntex2cite.sty"]) {
    return;
  }
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/abntex2cite_alf_fields.tex");
  latexml::util::test::assert_element(
    &x,
    "para",
    &[],
    r##"<para fragid="p1" xml:id="p1"><p>Veja <cite class="ltx_citemacro_citep">(Faria, <ref href="#bib.bib1" idref="bib.bib1" title="Direitos humanos">1994</ref>, p. 5)</cite>; <cite class="ltx_citemacro_citet">Faria (<ref href="#bib.bib1" idref="bib.bib1" title="Direitos humanos">1994</ref>, p. 7)</cite>: em <cite class="ltx_citemacro_citeyear"><ref href="#bib.bib1" idref="bib.bib1" title="Direitos humanos">1994</ref></cite>, <cite class="ltx_citemacro_citeauthor"><ref href="#bib.bib1" idref="bib.bib1" title="Direitos humanos">Faria</ref></cite>. Ambos <cite class="ltx_citemacro_citep">(Faria, <ref href="#bib.bib1" idref="bib.bib1" title="Direitos humanos">1994</ref>; Silva and Souza, <ref href="#bib.bib2" idref="bib.bib2" title="Cidades">2000</ref>)</cite>; <cite class="ltx_citemacro_citet">Silva and Souza (<ref href="#bib.bib2" idref="bib.bib2" title="Cidades">2000</ref>)</cite>.</p></para>"##,
  );
}

/// directory.sty:235 `\directory[ext]{bibs}` inputs a `.bbl` only bibtex
/// produces and the `.bib` list lives nowhere else; the contrib binding runs
/// the kernel `\lx@bibliography` over every entry (a directory is the whole
/// address list, directory.sty:321 `\nodir{*}`). Whole `<bibitem>`.
#[test]
fn directory_lists_every_entry_from_its_bib() {
  if !check_requirements(&["directory.sty"]) {
    return;
  }
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/directory_family.tex");
  latexml::util::test::assert_element(&x, "bibitem", &["key=\"dir1\""], ALL_ENTRIES_BIBITEM);
  assert_nocite_star_leaves_no_trace(&x);
}

/// figbib.sty:330 `\fbList{bibs}` inputs `\jobname.figbib.bbl` (:122), a
/// bibtex product listing the figures cited through the private `.aux`
/// stream (:271); the contrib binding cites each figure's key where the figure
/// command stands and runs the kernel `\lx@bibliography` over them (60h). Whole
/// `<bibitem>` of the `@fig` entry, "Cited by" the figure's paragraph. (The figure's
/// "Figure `dir1' … undefined" warning, from its next-run `.aux` data, is figbib's own.)
#[test]
fn figbib_lists_the_cited_figure_sources_from_its_bib() {
  if !check_requirements(&["figbib.sty"]) {
    return;
  }
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/figbib_family.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"dir1\""],
    r##"<bibitem class="ltx_bib_misc" fragid="bib.bib1" key="dir1" type="misc" xml:id="bib.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_title" role="title">A listed entry</tag><tag class="ltx_bib_key" close="]" open="[" role="refnum">1</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_title">A listed entry</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  assert_unprinted(&x, r##"<cite class="ltx_citemacro_cite"/>"##);
}

/// mciteplus: a starred key joins the previous entry's group — written to the aux in its place, so bibtex lists it,
/// but left out of the citation the text prints (mciteplus.sty:567-568, :757-764). pdflatex + bibtex: "Combined [1, 3].
/// Later [5]." over Alpha, Bravo, Charlie, Delta, Echo; the binding passed `*b` through as a key ("Missing bibkeys:
/// *b", Bravo dropped). Whole `<bibitem>` of a starred entry (number 2) and the citations' paragraph. (The binding's
/// "minimally stubbed" warning is its own notice.) Repro index-bib/mciteplus_starred_keys.
#[test]
fn mciteplus_starred_keys_join_the_bibliography() {
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/mciteplus_starred_family.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"b\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib2" key="b" type="article" xml:id="bib.bib2"><tags><tag>[2]</tag><tag role="refnum">2</tag><tag class="ltx_bib_author" role="authors">Bravo</tag><tag class="ltx_bib_year" role="year">2001</tag><tag class="ltx_bib_title" role="title">Starred tail entry</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Bob Bravo</text><text class="ltx_bib_year"> (2001)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Starred tail entry</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">J</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "para",
    &["xml:id=\"p1\""],
    r##"<para fragid="p1" xml:id="p1"><p>Combined <cite class="ltx_cite_numeric ltx_citemacro_cite">[<cite class="ltx_citemacro_cite"/><ref href="#bib.bib1" idref="bib.bib1" title="Head entry">1</ref>, <ref href="#bib.bib3" idref="bib.bib3" title="Third entry">3</ref>]</cite>. Later <cite class="ltx_cite_numeric ltx_citemacro_cite">[<ref href="#bib.bib5" idref="bib.bib5" title="Later entry">5</ref>]</cite>.</p></para>"##,
  );
}

/// 60n: a `\nocite` an `\AtEndDocument` hook runs (wsemclassic's `\makebib`) cites its keys where it stands, once
/// `\end{document}` has read the end-document list; pushed onto it, the keys were never cited and the bibliography
/// was empty. KNOWN_PERL_ERRORS #447. Repro index-bib/nocite_in_atenddocument_cites.
#[test]
fn nocite_in_atenddocument_cites() {
  let x = convert_and_post_clean("tests/cluster_regressions/nocite_atenddocument_family.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"sloman\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="sloman" type="article" xml:id="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Sloman</tag><tag class="ltx_bib_year" role="year">1999</tag><tag class="ltx_bib_title" role="title">Review of affective computing</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Aaron Sloman</text><text class="ltx_bib_year"> (1999)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Review of affective computing</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">AI Magazine</text>.</bibblock></bibitem>"##,
  );
}

/// An unsorted style lists the entries no citation places in database order (bibtex: `\nocite{*}` takes the `.bib`
/// order after the citations before it): `\cite{d5}` then `\nocite{*}` under `unsrt` is d5, d1, d2, d3, d4 — the
/// titles sort d4, d3, d2, d1, the order Perl and earlier Rust gave (DIVERGENCES #116).
#[test]
fn unsrt_nocite_star_lists_the_rest_in_database_order() {
  let x = convert_and_post_clean("tests/cluster_regressions/unsrt_nocite_star_family.tex");
  let order: Vec<usize> = ["d5", "d1", "d2", "d3", "d4"]
    .iter()
    .map(|key| {
      x.find(&format!("key=\"{key}\""))
        .unwrap_or_else(|| panic!("{key} not listed:\n{x}"))
    })
    .collect();
  assert!(
    order.windows(2).all(|w| w[0] < w[1]),
    "not d5, d1, d2, d3, d4:\n{x}"
  );
}

/// Perl CrossRef.pm:507-508 replaces a `\nocite` bibref (`show='nothing'`) by
/// nothing; the Rust fill-in printed its keys — a visible `*` marked as a
/// missing citation. One `<bibliography>`, the `<cite>` emptied, no `*`.
fn assert_nocite_star_leaves_no_trace(x: &str) { assert_unprinted(x, r##"<cite/>"##); }

/// The same for a citation that stands where a figure does and prints nothing (`\lx@mark@cite`): its emptied `<cite>`
/// names the citing command, which is why the entry's "Cited by" names the place.
fn assert_unprinted(x: &str, cite: &str) {
  assert_eq!(
    x.matches("<bibliography").count(),
    1,
    "one reference list:\n{x}"
  );
  assert!(
    !x.contains("ltx_missing_citation") && !x.contains(">*<"),
    "the \\nocite{{*}} marker leaked into the rendering:\n{x}"
  );
  latexml::util::test::assert_element(x, "cite", &[], cite);
}

/// The `\nocite{*}` + `\lx@bibliography` rendering of the one-entry family
/// `.bib` shared by the directory and figbib fixtures (numeric labels, no
/// citation, so no "Cited by" block).
const ALL_ENTRIES_BIBITEM: &str = r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="dir1" type="article" xml:id="bib.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">2003</tag><tag class="ltx_bib_title" role="title">A listed entry</tag><tag class="ltx_bib_key" close="]" open="[" role="refnum">1</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">A. Author</text><text class="ltx_bib_year"> (2003)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A listed entry</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal of Directories</text>.</bibblock></bibitem>"##;

/// nmbib.sty:72 `\multibibliography{bibs}` only records the list into per-view
/// `.aux` files and each `\printbibliography{type}` (:383) inputs a bibtex
/// `.bbl`; the contrib binding saves the list at package-load timing and runs
/// the kernel `\lx@bibliography` once, at the first `\printbibliography`, with
/// natbib's citations selecting the entries and the kernel `\@biblabel`
/// restored over nmbib.sty:92's `\NAT@biblabel` alias. Whole `<bibitem>`, and
/// exactly one bibliography for the two `\printbibliography` calls.
#[test]
fn nmbib_prints_the_saved_bib_list_once() {
  if !check_requirements(&["nmbib.sty"]) {
    return;
  }
  let x = convert_and_post_contrib_clean("tests/cluster_regressions/nmbib_family.tex");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"dir1\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="dir1" type="article" xml:id="bib.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">2003</tag><tag class="ltx_bib_title" role="title">A listed entry</tag><tag class="ltx_bib_author-year" role="refnum">Author (2003)</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">A. Author</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A listed entry</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal of Directories</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  assert_eq!(
    x.matches("<bibliography").count(),
    1,
    "the two \\printbibliography views must render one list:\n{x}"
  );
}

/// A class's raw `\def\bibliography#1{…\@input{\jobname.bbl}}` (paper.cls:933
/// for sfee, ltugboat.cls:1683, abntex2cite.sty:375) inputs a file only a
/// bibtex run produces, and the `.bib` list lives nowhere else — the native
/// `\bibliography` is locked against it (#236), so the `.bib` session runs.
/// Whole `<bibitem>`.
#[test]
fn raw_bibliography_override_cannot_lose_the_bib_session() {
  let x = convert_and_post_contrib_clean(
    "tests/cluster_regressions/bibliography_raw_override_family.tex",
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"abnt1\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="abnt1" type="article" xml:id="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Author</tag><tag class="ltx_bib_year" role="year">2003</tag><tag class="ltx_bib_title" role="title">A numbered reference</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Ann Author</text><text class="ltx_bib_year"> (2003)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A numbered reference</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Journal of Standards</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
}

/// The `Warning:` lines of a log.
fn warnings(log: &str) -> usize {
  log
    .lines()
    .filter(|line| line.starts_with("Warning:"))
    .count()
}

/// 60p: biblatex's `\fullcite` typesets the entry where it is cited (biblatex.def:2481-2495), the notes around it and
/// no brackets — the binding set a bare citation (`[1]`; "Missing Entry" with no `\printbibliography`, KNOWN_PERL_ERRORS
/// #448). `\footfullcite`/`\footcite` set their citation in a footnote (`\mkbibfootnote`), `\footcitetext` in the
/// marked one; a numeric `\footcite` is the bare label (numeric.cbx:77, no `\mkbibbrackets`). pdflatex + biber: "See see
/// Bettina Just. Quantum Computing Compact. Berlin: Springer, 2022, p. 3.", two keys joined by ", ", an `@incollection`
/// with its crossref'd parent's editor and publisher ("In: ed. by Ed Itor. Pub"), three footnotes, no bibliography. Pinned here: the entries
/// (MakeBibliography's formatting, ruling 7b), from a bibliography the document never prints — one, `ltx_nodisplay`,
/// out of the TOC; the `\footcite` label "3" as in the PDF (biber's `mincrossrefs=2` leaves the parent `coll` out of
/// the list). Repro index-bib/biblatex_fullcite_prints_the_entry.
#[test]
fn biblatex_fullcite_prints_the_entry() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_fullcite_family.tex");
  assert_eq!(warnings(&log), 0, "{log}");
  let para = r##"<para fragid="S1.p1" xml:id="S1.p1"><p>See <cite class="ltx_citemacro_fullcite">see <text class="ltx_bib_author">Bettina Just</text><text class="ltx_bib_year"> (2022)</text> <text class="ltx_bib_title">Quantum Computing Compact</text>.  <text class="ltx_bib_publisher">Springer</text>, <text class="ltx_bib_place">Berlin</text>, p.~3</cite>. Also<note fragid="footnote1" mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags><cite class="ltx_citemacro_fullcite"><text class="ltx_bib_author">Jane Doe</text><text class="ltx_bib_year"> (2020)</text> <text class="ltx_bib_title">On Things</text>. <text class="ltx_bib_journal">J. Stuff</text> <text class="ltx_bib_volume">3</text></cite></note> and<note fragid="footnote2" mark="2" role="footnote" xml:id="footnote2"><tags><tag>2</tag><tag role="refnum">2</tag><tag role="typerefnum">footnote 2</tag></tags><cite class="ltx_cite_numeric ltx_citemacro_cite"><ref href="#bib.bib1" idref="bib.bib1" title="Quantum Computing Compact">3</ref></cite></note>. Both <cite class="ltx_citemacro_fullcite"><text class="ltx_bib_author">Bettina Just</text><text class="ltx_bib_year"> (2022)</text> <text class="ltx_bib_title">Quantum Computing Compact</text>.  <text class="ltx_bib_publisher">Springer</text>, <text class="ltx_bib_place">Berlin</text>, <text class="ltx_bib_author">Jane Doe</text><text class="ltx_bib_year"> (2020)</text> <text class="ltx_bib_title">On Things</text>. <text class="ltx_bib_journal">J. Stuff</text> <text class="ltx_bib_volume">3</text></cite>. Part <cite class="ltx_citemacro_fullcite"><text class="ltx_bib_author">Art Hor</text><text class="ltx_bib_year"> (2019)</text> <text class="ltx_bib_title">A Part</text>.  <text class="ltx_bib_editor">Ed Itor (Ed.)</text>,  <text class="ltx_bib_publisher">Pub</text>, <text class="ltx_bib_pages">pp.~1–9</text></cite>. Marked<note fragid="footnote3" mark="3" role="footnote" xml:id="footnote3"><tags><tag>3</tag><tag role="refnum">3</tag><tag role="typerefnum">footnote 3</tag></tags><cite class="ltx_cite_numeric ltx_citemacro_cite"><ref href="#bib.bib2" idref="bib.bib2" title="On Things">1</ref></cite></note>.</p></para>"##
    .replace('~', "\u{a0}");
  latexml::util::test::assert_element(&x, "para", &["xml:id=\"S1.p1\""], &para);
  latexml::util::test::assert_element(
    &x,
    "TOC",
    &[],
    r##"<TOC lists="toc" scope="global" select="ltx:part | ltx:chapter | ltx:section | ltx:subsection | ltx:subsubsection | ltx:appendix | ltx:index | ltx:bibliography"><title>Contents</title><toclist><tocentry class="ltx_tocentry_section"><ref idref="S1" show="toctitle"><text class="ltx_ref_title"><tag close=" ">1</tag>One</text></ref></tocentry></toclist></TOC>"##,
  );
  assert_eq!(x.matches("<bibliography").count(), 1, "{x}");
  let open = x
    .find("<bibliography ")
    .map(|at| &x[at..at + x[at..].find('>').unwrap() + 1]);
  assert_eq!(
    open,
    Some(
      r#"<bibliography bibstyle="biblatex" citestyle="numbers" class="ltx_nodisplay" files="biblatex_fullcite_family.bib" xml:id="bib" fragid="bib">"#
    ),
    "{x}"
  );
}

/// 60p: a `\printbibliography` the document's own `\AtEndDocument` runs counts as printed — the hidden bibliography's
/// check runs after every end-document hook (prelude.rs `after_end_document_hooks`): one bibliography, in the TOC.
#[test]
fn biblatex_fullcite_with_a_printed_bibliography() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_fullcite_printed_family.tex",
  );
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(x.matches("<bibliography").count(), 1, "{x}");
  let open = x
    .find("<bibliography ")
    .map(|at| &x[at..at + x[at..].find('>').unwrap() + 1]);
  assert_eq!(
    open,
    Some(
      r#"<bibliography bibstyle="biblatex" citestyle="numbers" files="biblatex_fullcite_family.bib" inlist="toc" xml:id="bib" fragid="bib">"#
    ),
    "{x}"
  );
  latexml::util::test::assert_element(
    &x,
    "cite",
    &["class=\"ltx_citemacro_fullcite\""],
    r##"<cite class="ltx_citemacro_fullcite"><text class="ltx_bib_author">Bettina Just</text><text class="ltx_bib_year"> (2022)</text> <text class="ltx_bib_title">Quantum Computing Compact</text>.  <text class="ltx_bib_publisher">Springer</text>, <text class="ltx_bib_place">Berlin</text></cite>"##,
  );
}

/// 60p: under an author-year style the bibliography's first block leaves the year to the label; the full citation puts
/// it back (pdflatex + biber: "See Bettina Just (2022). Quantum Computing Compact. Berlin: Springer."), and an undated
/// entry gets none (biber's "Ann Undated (n.d.)": the style's own words, ruling 7b). An entry with no author or editor
/// is labelled by key, its year kept in its first block where MakeBibliography sets it: "(2021) Anonymous Piece"
/// (pdflatex "Anonymous Piece (2021)"; the formatter's order, ruling 7b).
#[test]
fn biblatex_fullcite_keeps_the_author_year_year() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_fullcite_authoryear_family.tex",
  );
  assert_eq!(warnings(&log), 0, "{log}");
  latexml::util::test::assert_element(
    &x,
    "para",
    &["xml:id=\"p1\""],
    r##"<para fragid="p1" xml:id="p1"><p>See <cite class="ltx_citemacro_fullcite"><text class="ltx_bib_author">Bettina Just</text><text class="ltx_bib_year"> (2022)</text> <text class="ltx_bib_title">Quantum Computing Compact</text>.  <text class="ltx_bib_publisher">Springer</text>, <text class="ltx_bib_place">Berlin</text></cite>. Undated <cite class="ltx_citemacro_fullcite"><text class="ltx_bib_author">Ann Undated</text> <text class="ltx_bib_title">Timeless Notes</text></cite>. Anonymous <cite class="ltx_citemacro_fullcite"><text class="ltx_bib_year"> (2021)</text> <text class="ltx_bib_title">Anonymous Piece</text></cite>.</p></para>"##,
  );
}

/// 60p: a note citation in a footnote's text is set in parentheses with biblatex's "Nested notes" warning
/// (biblatex.sty:13227-13238 `\blx@mkbibfootnote`, the `blx@footnote` toggle a note's text sets): pdflatex + biber
/// "See (1)." in footnote 1, no note within the note. (The doubled space is the binding's `\addspace` = `\space` after the
/// source's own; biblatex's `\unspace` would remove it. HTML collapses it.)
#[test]
fn biblatex_footcite_in_a_footnote_is_parenthesized() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_footcite_nested_family.tex",
  );
  assert_eq!(warnings(&log), 1, "{log}");
  assert!(
    log.contains("Package biblatex Warning: Nested notes"),
    "{log}"
  );
  assert_eq!(x.matches("<note ").count(), 1, "{x}");
  let note = r##"<note fragid="footnote1" mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>See  (<cite class="ltx_cite_numeric ltx_citemacro_cite"><ref href="#bib.bib1" idref="bib.bib1" title="Quantum Computing Compact">1</ref></cite>).</note>"##.replace('~', "\u{a0}");
  latexml::util::test::assert_element(&x, "note", &["xml:id=\"footnote1\""], &note);
}

/// 60p: an author-title or notes style's note citation is no bare label (`blx_is_labelstyle`): verbose.cbx sets the
/// entry's author and title in the note (pdflatex + biber: "Bettina Just. Quantum Computing Compact. Berlin: Springer,
/// 2022."), which the binding does not render — the note holds the bracketed citation (KNOWN_PERL_ERRORS #448 residual).
#[test]
fn biblatex_footcite_in_a_notes_style_keeps_its_brackets() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_footcite_verbose_family.tex",
  );
  assert_eq!(warnings(&log), 0, "{log}");
  let note = r##"<note fragid="footnote1" mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags><cite class="ltx_cite_numeric ltx_citemacro_cite">[<ref href="#bib.bib1" idref="bib.bib1" title="Quantum Computing Compact">1</ref>]</cite></note>"##.replace('~', "\u{a0}");
  latexml::util::test::assert_element(&x, "note", &["xml:id=\"footnote1\""], &note);
}

/// 60p: a style built on numeric is a label style through its `\RequireCitationStyle` chain (ieee.cbx:13
/// `numeric-verb`, a numeric style): its `\footcite` is the bare label (pdflatex + biber: footnote "1."). The chain
/// lookup itself is pinned by `biblatex_footcite_style_chain_decides_the_label` (hermetic styles).
#[test]
fn biblatex_footcite_in_a_numeric_based_style_is_the_bare_label() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_footcite_ieee_family.tex");
  assert_eq!(warnings(&log), 0, "{log}");
  let note = r##"<note fragid="footnote1" mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags><cite class="ltx_cite_numeric ltx_citemacro_cite"><ref href="#bib.bib1" idref="bib.bib1" title="Quantum Computing Compact">1</ref></cite></note>"##.replace('~', "\u{a0}");
  latexml::util::test::assert_element(&x, "note", &["xml:id=\"footnote1\""], &note);
}

/// 60p: the label-style lookup (`blx_cite_style_labels`) reads the citation style's `.cbx` — here written by
/// `filecontents`, so the answer cannot come from the not-found default (numeric): `xnotes` inherits verbose (a notes
/// style; pdflatex + biber footnote "Bettina Just. Quantum Computing Compact. Berlin: Springer, 2022."), `xbare` has no
/// parent and a bare `\cite` (footnote "Just, Quantum Computing Compact."). Neither note is a bare label: both hold the
/// bracketed citation (the style's own rendering is ruling 7b).
#[test]
fn biblatex_footcite_style_chain_decides_the_label() {
  for fixture in [
    "tests/cluster_regressions/biblatex_footcite_style_chain_family.tex",
    "tests/cluster_regressions/biblatex_footcite_style_chain_bare_family.tex",
  ] {
    let (x, log) = convert_and_post_contrib_logging(fixture);
    assert_eq!(warnings(&log), 0, "{fixture}: {log}");
    let note = r##"<note fragid="footnote1" mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags><cite class="ltx_cite_numeric ltx_citemacro_cite">[<ref href="#bib.bib1" idref="bib.bib1" title="Quantum Computing Compact">1</ref>]</cite></note>"##.replace('~', "\u{a0}");
    latexml::util::test::assert_element(&x, "note", &["xml:id=\"footnote1\""], &note);
  }
}

/// 60q: `\printbibliography[title=…, prenote=…]` (biblatex.sty:9688-9716): the heading is the `title=` text and the
/// `\defbibnote` named by `prenote=` is an unindented paragraph between it and the list (biblatex.sty:10050-10058),
/// as pdflatex + biber print it ("Primary Sources" / "Works consulted, with one entry." / the entry). The `.bib`
/// route: MakeBibliography appends the list after the note. Repro index-bib/biblatex_printbibliography_title_prenote.
#[test]
fn biblatex_printbibliography_title_and_prenote() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_printbibliography_title_family.tex",
  );
  assert_eq!(warnings(&log), 0, "{log}");
  latexml::util::test::assert_element(
    &x,
    "bibliography",
    &[],
    r#"<bibliography bibstyle="biblatex" citestyle="authoryear" files="biblatex_fullcite_family.bib" fragid="bib" inlist="toc" xml:id="bib"><title>Primary Sources</title><para class="ltx_noindent" fragid="bib.p1" xml:id="bib.p1"><p>Works consulted, with <emph font="italic">one</emph> entry.</p></para><biblist fragid="bib.L1" xml:id="bib.L1"><bibitem class="ltx_bib_book" fragid="bib.bib1" key="just22" type="book" xml:id="bib.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_author" role="authors">Just</tag><tag class="ltx_bib_year" role="year">2022</tag><tag class="ltx_bib_title" role="title">Quantum Computing Compact</tag><tag class="ltx_bib_author-year" role="refnum">Just (2022)</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Bettina Just</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Quantum Computing Compact</text>.</bibblock><bibblock xml:space="preserve"> <text class="ltx_bib_publisher">Springer</text>, <text class="ltx_bib_place">Berlin</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem></biblist></bibliography>"#,
  );
}

/// 60q: the same options when a biber `.bbl` is read (`\biblatex@bbl@thebibliography`, its `#preamble` slot).
#[test]
fn biblatex_bbl_printbibliography_title_and_prenote() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_printbibliography_title_bbl_family.tex",
  );
  assert_eq!(warnings(&log), 0, "{log}");
  latexml::util::test::assert_element(
    &x,
    "bibliography",
    &[],
    r#"<bibliography bibstyle="biblatex" citestyle="authoryear" fragid="bib" inlist="toc" sort="false" xml:id="bib"><title>Primary Sources</title><para class="ltx_noindent" fragid="bib.p1" xml:id="bib.p1"><p>Works consulted, with <emph font="italic">one</emph> entry.</p></para><biblist fragid="bib.L1" xml:id="bib.L1"><bibitem class="ltx_bib_book" fragid="bib.bib1" key="just22" type="book" xml:id="bib.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_author" role="authors">Just</tag><tag class="ltx_bib_year" role="year">2022</tag><tag class="ltx_bib_title" role="title">Quantum Computing Compact</tag><tag class="ltx_bib_author-year" role="refnum">Just (2022)</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Bettina Just</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Quantum Computing Compact</text>.</bibblock><bibblock xml:space="preserve"> <text class="ltx_bib_publisher">Springer</text>, <text class="ltx_bib_place">Berlin</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem></biblist></bibliography>"#,
  );
}

/// The `.bib` beside the 60q in-process guards.
const BIB_K: (&str, &str) = (
  "x.bib",
  "@book{k, author={Alpha Writer}, title={Zebra Book}, year={2001}}\n",
);

/// A document of class `class` citing `k` and printing `\printbibliography<opts>`, converted in-process with
/// [`BIB_K`]; asserts no warning and `errors` errors, and returns (log, XML).
fn printbibliography(class: &str, opts: &str, errors: usize) -> (String, String) {
  let tex = format!(
    "\\documentclass{{{class}}}\n\\usepackage{{biblatex}}\n\\addbibresource{{x.bib}}\n\\defbibnote{{empty}}{{}}\n\\begin{{document}}\nText \\cite{{k}}.\n\\printbibliography{opts}\n\\end{{document}}\n"
  );
  let (log, xml) = latexml::util::test::convert_files_with(&tex, &[BIB_K], None);
  assert_eq!(
    latexml::util::test::error_count(&log),
    errors,
    "{class} {opts}: {log}"
  );
  assert_eq!(
    latexml::util::test::warning_count(&log),
    0,
    "{class} {opts}: {log}"
  );
  (log, xml)
}

/// 60q: a `title=` that names the default title — `title={\refname}` (MIT-Thesis.tex:379) — is that name: biblatex
/// keeps the title in `\blx@thetitle` (biblatex.sty:9694) and its language strings define `\refname` and `\bibname`
/// in any class (:5781-5789), so a report says "References". Redefining `\refname` to the title looped. With no
/// `title=` the class's default stands (a book's `\bibname`, biblatex.def:2239).
#[test]
fn biblatex_printbibliography_title_names_the_default() {
  for (class, opts, expected) in [
    (
      "report",
      "[title={\\refname},heading=bibintoc]",
      r#"<bibliography bibstyle="biblatex" citestyle="numbers" files="x.bib" inlist="toc" xml:id="bib"><title>References</title></bibliography>"#,
    ),
    (
      "book",
      "[title={\\bibname}]",
      r#"<bibliography bibstyle="biblatex" citestyle="numbers" files="x.bib" inlist="toc" xml:id="bib"><title>Bibliography</title></bibliography>"#,
    ),
    (
      "book",
      "",
      r#"<bibliography bibstyle="biblatex" citestyle="numbers" files="x.bib" inlist="toc" xml:id="bib"><title>Bibliography</title></bibliography>"#,
    ),
    (
      "article",
      "[title={\\refname{} (primary)}]",
      r#"<bibliography bibstyle="biblatex" citestyle="numbers" files="x.bib" inlist="toc" xml:id="bib"><title>References (primary)</title></bibliography>"#,
    ),
  ] {
    let (_, xml) = printbibliography(class, opts, 0);
    latexml::util::test::assert_element(&xml, "bibliography", &[], expected);
  }
}

/// 60q: a `prenote=` naming no `\defbibnote` is biblatex's error (biblatex.sty:9703-9709 `\blx@key@bibnote`), once;
/// the bibliography keeps its heading, without a note.
#[test]
fn biblatex_printbibliography_undefined_prenote_is_an_error() {
  let (log, xml) = printbibliography("article", "[prenote=missing]", 1);
  assert!(
    log.contains("Package biblatex Error: Note 'missing' not found"),
    "{log}"
  );
  latexml::util::test::assert_element(
    &xml,
    "bibliography",
    &[],
    r#"<bibliography bibstyle="biblatex" citestyle="numbers" files="x.bib" inlist="toc" xml:id="bib"><title>References</title></bibliography>"#,
  );
}

/// 60q: an empty note prints nothing (`\blx@bibnote`'s `\ifdefempty`, biblatex.sty:10051), and the empty name is
/// biblatex's predefined empty note (:9702) — no error, no paragraph.
#[test]
fn biblatex_printbibliography_empty_prenote_prints_nothing() {
  for opts in ["[prenote=empty]", "[prenote={}]"] {
    let (_, xml) = printbibliography("article", opts, 0);
    latexml::util::test::assert_element(
      &xml,
      "bibliography",
      &[],
      r#"<bibliography bibstyle="biblatex" citestyle="numbers" files="x.bib" inlist="toc" xml:id="bib"><title>References</title></bibliography>"#,
    );
  }
}

/// 60q: natbib's `\bibpreamble` (natbib.sty:1063-1066) is typeset after the heading of a bibliography read from its
/// `.bib` too — the `.bbl` it becomes is a `thebibliography` (OXIDIZED_DESIGN #429; KNOWN_PERL_ERRORS #325). The tag
/// carries plainnat's order, `sort="true"` (GA3, OXIDIZED_DESIGN_DIVERGENCES #116; one entry, no order to differ).
#[test]
fn natbib_bib_bibliography_prints_its_bibpreamble() {
  let (log, xml) = latexml::util::test::convert_files_with(
    "\\documentclass{article}\n\\usepackage{natbib}\n\\renewcommand\\bibpreamble{Preamble prose here.}\n\\begin{document}\nText \\citet{k}.\n\\bibliographystyle{plainnat}\n\\bibliography{x}\n\\end{document}\n",
    &[BIB_K],
    None,
  );
  assert_eq!(
    (
      latexml::util::test::error_count(&log),
      latexml::util::test::warning_count(&log)
    ),
    (0, 0),
    "{log}"
  );
  latexml::util::test::assert_element(
    &xml,
    "bibliography",
    &[],
    r#"<bibliography bibstyle="plainnat" citestyle="authoryear" files="x" inlist="toc" sort="true" xml:id="bib"><title>References</title><para xml:id="bib.p1"><p>Preamble prose here.</p></para></bibliography>"#,
  );
}

/// 61b: jurabib's citations are bibrefs (jurabib_sty.rs): its `\@citex` reads `\b@<key>` records only jurabib.bst's
/// `.aux` holds, so every citation printed `?, .` and selected no entry (Perl alike). pdflatex after bibtex: "Brox Rn.
/// 78." / "Soergel/Leptien § 167, Rn. 38." in footnotes, both entries listed. Witness jbtest (recall 10 → 81 %).
/// `~` in the expected markup stands for the tie's U+00A0.
#[test]
fn jurabib_citations_are_bibrefs() {
  if !check_requirements(&["jurabib.bst"]) {
    return;
  }
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/jurabib_citations_family.tex");
  assert_eq!(warnings(&log), 0, "{log}");
  latexml::util::test::assert_element(
    &x,
    "note",
    &[r#"xml:id="footnote1""#],
    &r##"<note fragid="footnote1" mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags><cite class="ltx_citemacro_cite"><ref href="#bib.bib1" idref="bib.bib1" title="Allgemeiner Teil des Bürgerlichen Gesetzbuches">Brox</ref> Rn.~78</cite>.</note>"##
      .replace('~', "\u{a0}"),
  );
  latexml::util::test::assert_element(
    &x,
    "note",
    &[r#"xml:id="footnote2""#],
    &r##"<note fragid="footnote2" mark="2" role="footnote" xml:id="footnote2"><tags><tag>2</tag><tag role="refnum">2</tag><tag role="typerefnum">footnote 2</tag></tags><cite class="ltx_citemacro_cite"><ref href="#bib.bib2" idref="bib.bib2" title="Kommentar zum Bürgerlichen Gesetzbuch">Soergel</ref>/Leptien §~167, Rn.~38</cite>.</note>"##
      .replace('~', "\u{a0}"),
  );
  // `\footcite*` is `\jbfootcitenotitle` (jurabib.sty:3881); a postnote's own period is followed by the footnote's
  // `\unskip.` (:5704): pdflatex "4 Soergel." / "5 Brox Rn. 5..".
  latexml::util::test::assert_element(
    &x,
    "note",
    &[r#"xml:id="footnote4""#],
    r##"<note fragid="footnote4" mark="4" role="footnote" xml:id="footnote4"><tags><tag>4</tag><tag role="refnum">4</tag><tag role="typerefnum">footnote 4</tag></tags><cite class="ltx_citemacro_cite"><ref href="#bib.bib2" idref="bib.bib2" title="Kommentar zum Bürgerlichen Gesetzbuch">Soergel</ref></cite>.</note>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "note",
    &[r#"xml:id="footnote5""#],
    &r##"<note fragid="footnote5" mark="5" role="footnote" xml:id="footnote5"><tags><tag>5</tag><tag role="refnum">5</tag><tag role="typerefnum">footnote 5</tag></tags><cite class="ltx_citemacro_cite"><ref href="#bib.bib1" idref="bib.bib1" title="Allgemeiner Teil des Bürgerlichen Gesetzbuches">Brox</ref> Rn.~5.</cite>.</note>"##
      .replace('~', "\u{a0}"),
  );
  assert_eq!(x.matches("<bibitem ").count(), 2, "{x}");
  assert!(
    x.contains(r#"key="broxbgb""#) && x.contains(r#"key="soergel""#),
    "{x}"
  );
}

/// 61b: `jurabiborder` swaps annotator and postnote only when both optionals are given; a lone optional stays the
/// postnote (jurabib.sty `\@citex`, :5719-5752). pdflatex: "1 Brox S. 5." / "2 Soergel/Leptien S. 7.".
#[test]
fn jurabib_order_swaps_two_optionals_only() {
  if !check_requirements(&["jurabib.bst"]) {
    return;
  }
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/jurabib_citations_order.tex");
  assert_eq!(warnings(&log), 0, "{log}");
  latexml::util::test::assert_element(
    &x,
    "note",
    &[r#"xml:id="footnote1""#],
    &r##"<note fragid="footnote1" mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags><cite class="ltx_citemacro_cite"><ref href="#bib.bib1" idref="bib.bib1" title="Allgemeiner Teil des Bürgerlichen Gesetzbuches">Brox</ref> S.~5</cite>.</note>"##
      .replace('~', "\u{a0}"),
  );
  latexml::util::test::assert_element(
    &x,
    "note",
    &[r#"xml:id="footnote2""#],
    &r##"<note fragid="footnote2" mark="2" role="footnote" xml:id="footnote2"><tags><tag>2</tag><tag role="refnum">2</tag><tag role="typerefnum">footnote 2</tag></tags><cite class="ltx_citemacro_cite"><ref href="#bib.bib2" idref="bib.bib2" title="Kommentar zum Bürgerlichen Gesetzbuch">Soergel</ref>/Leptien S.~7</cite>.</note>"##
      .replace('~', "\u{a0}"),
  );
}

/// 61m: `\printbiblist[title=,prenote=]{shorthand}` prints its heading and prenote (biblatex.sty:10258-10327,
/// `heading=biblist`; `heading=none` prints none); it was a no-op (cms-legal-sample's "Legal Authority Shorthands" and its note lost). The
/// shorthand list's entries are not printed (residual). pdflatex + biber: "Legal Authority Shorthands / Shorthands
/// are used unless noted. / [FB] Ann Alpha. First Book. 2001."
#[test]
fn biblatex_printbiblist_prints_its_heading_and_prenote() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_printbiblist.tex");
  assert_eq!(warnings(&log), 0, "{log}");
  latexml::util::test::assert_element(
    &x,
    "section",
    &[r#"xml:id="Sx1""#],
    r#"<section fragid="Sx1" xml:id="Sx1"><title>Legal Authority Shorthands</title><para class="ltx_noindent" fragid="Sx1.p1" xml:id="Sx1.p1"><p>Shorthands are used unless noted.</p></para></section>"#,
  );
  assert!(!x.contains("Untitled List"), "{x}");
}

/// 61o: every `\printbibliography` prints its list; on the `.bib` route a later call in the same refsection prints from
/// the first one's resources, where an `ltx:bibliography` can stand. A filtered call (`type=book`) is not repeated:
/// the binding applies no filter. pdflatex + biber: "Primary List", "Second List", "Sub List" (one book; residual).
/// Witness xurl. Repro index-bib/second_printbibliography_reaches_the_html.
#[test]
fn biblatex_second_printbibliography_prints_its_list() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_second_printbibliography.tex",
  );
  assert_eq!(warnings(&log), 0, "{log}");
  for (id, title) in [("bib", "Primary List"), ("biba", "Second List")] {
    assert!(
      x.contains(&format!(
        r#"xml:id="{id}" fragid="{id}">
    <title>{title}</title>"#
      )),
      "{id}: {title}\n{x}"
    );
  }
  assert!(!x.contains("<title>Sub List</title>"), "{x}");
  latexml::util::test::assert_element(
    &x,
    "bibliography",
    &[r#"xml:id="biba""#],
    r#"<bibliography bibstyle="biblatex" citestyle="numbers" files="biblatex_second_printbibliography.bib" fragid="biba" inlist="toc" xml:id="biba"><title>Second List</title><biblist fragid="biba.L1" xml:id="biba.L1"><bibitem class="ltx_bib_book" fragid="biba.bib1" key="k1" type="book" xml:id="biba.bib1"><tags><tag class="ltx_bib_number" role="number">1</tag><tag class="ltx_bib_author" role="authors">Alpha</tag><tag class="ltx_bib_year" role="year">2001</tag><tag class="ltx_bib_title" role="title">First Book</tag><tag class="ltx_bib_key" close="]" open="[" role="refnum">1</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Ann Alpha</text><text class="ltx_bib_year"> (2001)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">First Book</text>.</bibblock><bibblock xml:space="preserve"> <text class="ltx_bib_publisher">Pub</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem><bibitem class="ltx_bib_article" fragid="biba.bib2" key="k2" type="article" xml:id="biba.bib2"><tags><tag class="ltx_bib_number" role="number">2</tag><tag class="ltx_bib_author" role="authors">Beta</tag><tag class="ltx_bib_year" role="year">2002</tag><tag class="ltx_bib_title" role="title">Second Paper</tag><tag class="ltx_bib_key" close="]" open="[" role="refnum">2</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Bob Beta</text><text class="ltx_bib_year"> (2002)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Second Paper</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Jour</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem></biblist></bibliography>"#,
  );
}

/// 61o: a repeated list is printed only where an `ltx:bibliography` can stand: not in a list item (`ltx:itemize` does
/// not close on its own) nor in a box (`ltx:inline-block`); each such call leaves an Info. (biblatex-cv's lists in
/// `itemize` items, biblatex-ext's in tcolorbox examples raised `isn't allowed` errors unguarded.)
#[test]
fn biblatex_repeated_bibliography_only_where_it_can_stand() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_repeat_placement.tex");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(x.matches("<bibliography ").count(), 1, "{x}");
  assert!(x.contains("<title>Primary List</title>"), "{x}");
  assert_eq!(
    log.matches("Info:ignore:\\printbibliography").count(),
    2,
    "{log}"
  );
  for kept in ["In a list:", "more."] {
    assert!(x.contains(kept), "{kept}\n{x}");
  }
}

/// 61o: `refsection=chapter` opens a refsection at each `\chapter` (biblatex.sty:16172-16181): each list is that
/// chapter's, so none repeats the previous one (which would print the whole bibliography again).
#[test]
fn biblatex_refsection_option_does_not_repeat() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_refsection_option.tex");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(x.matches("<bibliography ").count(), 1, "{x}");
  // The list is chapter One's: it comes before chapter Two.
  let list = x.find("<bibliography ").unwrap_or(usize::MAX);
  let two = x.find(">Two</title>").unwrap_or(0);
  assert!(list < two, "{x}");
}

/// MathSciNet's `\cprime` and `\cftil` in a cited entry's FJOURNAL/MRREVIEWER fields, the `.bib` carrying no
/// `@preamble` for them, are provided while the bibliography's entries are digested (bibtex.rs
/// `provide_mathscinet_export_macros`; user ruling 2026-10-06; witnesses 2609.00627, 2609.11266), and only there.
#[test]
fn bib_mathscinet_fields_without_preamble() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_mathscinet_fields.tex");
  // Before the bibliography: not always-on (the retracted stub); the environment's group ends the provision.
  assert!(
    x.contains("CPRIME-UNDEFINED"),
    "\\cprime is defined outside the bibliography:\n{x}"
  );
  // The reviewer shows in the review line MRNUMBER brings; FJOURNAL is digested, not shown.
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"arsenev\""],
    r#"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="arsenev" type="article" xml:id="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Ivanov</tag><tag class="ltx_bib_year" role="year">1990</tag><tag class="ltx_bib_title" role="title">On a boundary problem</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Ivan Ivanov</text><text class="ltx_bib_year"> (1990)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">On a boundary problem</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Differ. Uravn.</text></bibblock><bibblock xml:space="preserve">External Links: <text class="ltx_bib_links"><ref class="ltx_bib_mr ltx_bib_external" href="https://www.ams.org/mathscinet-getitem?mr=1234567">MathReview (Nguyễn Quôc Tháng)</ref></text></bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"#,
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"second\""],
    r#"<bibitem class="ltx_bib_article" fragid="bib.bib2" key="second" type="article" xml:id="bib.bib2"><tags><tag>[2]</tag><tag role="refnum">2</tag><tag class="ltx_bib_author" role="authors">Petrov</tag><tag class="ltx_bib_year" role="year">1991</tag><tag class="ltx_bib_title" role="title">Another problem</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Petr Petrov</text><text class="ltx_bib_year"> (1991)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Another problem</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">Mat. Sb.</text></bibblock><bibblock xml:space="preserve">External Links: <text class="ltx_bib_links"><ref class="ltx_bib_mr ltx_bib_external" href="https://www.ams.org/mathscinet-getitem?mr=7654321">MathReview (A. A. Arsenʹev)</ref></text></bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"#,
  );
}

/// A `doi` field's TeX escapes and grouping braces are not part of the identifier: MathSciNet's `…3\{_}10`,
/// `{\_}` and `\_` all give the DOI with `_`, and the entry after them is intact (bibtex.rs `identifier_data`;
/// witnesses 2601.01900, 2511.01040, 2601.01772).
#[test]
fn bib_doi_with_escaped_brace() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_doi_escaped_brace.tex");
  for (doi, href) in [
    (
      "10.1007/978-3-642-29849-3_10",
      "https://dx.doi.org/10.1007/978-3-642-29849-3%5F10",
    ),
    ("10.1000/a_b", "https://dx.doi.org/10.1000/a%5Fb"),
    ("10.1000/c_d", "https://dx.doi.org/10.1000/c%5Fd"),
  ] {
    assert!(x.contains(&format!("href=\"{href}\"")), "{doi}: {x}");
  }
  assert_eq!(x.matches("<bibitem").count(), 4, "{x}");
  assert!(x.contains("The entry after the identifiers"), "{x}");
}

/// A C0, DEL or C1 control character in a field read as data (`doi`, `url`) is dropped, one counted Warning per field naming
/// the entry, the field and the character, where inputenc's active error character erred though the `.bst` never prints
/// the field (bibtex.rs `raw_field_data`; 2606.13031's U+0002 doi). A form feed no longer reads as `\par` in the doi.
#[test]
fn bib_control_characters_in_identifiers_are_dropped() {
  let xml = convert_to_xml("tests/cluster_regressions/bib_ctl_identifiers.tex");
  latexml_core::util::logger::bind_log();
  let x = post_with(&xml, None);
  let log = latexml_core::util::logger::flush_log();
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
  assert_eq!(
    warnings,
    [
      "Warning:unexpected:U+0002 The doi field of the bibliography entry N06 holds the control character U+0002, dropped",
      "Warning:unexpected:U+0096 The doi field of the bibliography entry C1 holds the control character U+0096, dropped",
      "Warning:unexpected:U+0096 The url field of the bibliography entry C1 holds the control character U+0096, dropped",
      "Warning:unexpected:U+000C The doi field of the bibliography entry FF holds the control character U+000C, dropped",
      "Warning:unexpected:U+007F The doi field of the bibliography entry DEL holds the control character U+007F, dropped",
      "Warning:unexpected:U+007F The url field of the bibliography entry DEL holds the control character U+007F, dropped",
    ],
    "{log}"
  );
  for href in [
    "https://dx.doi.org/10.1073pnas.0601602103",
    "https://dx.doi.org/10.1000/ab",
    "https://dx.doi.org/10.1000/cd",
    "https://example.org/ab",
    "https://dx.doi.org/10.1000/ef",
    "https://example.org/ef",
  ] {
    assert!(x.contains(&format!("href=\"{href}\"")), "{href}: {x}");
  }
  assert!(!x.contains("%5Cpar"), "{x}");
}

/// TeX's escapes in a `url` are not part of the link: the href drops them, the printed URL (a `*nat` style prints it)
/// keeps them as TeX prints the Verbatim field; a URL without a backslash is untouched (issue 808).
#[test]
fn bib_url_escapes_leave_the_href() {
  let x = convert_and_post_clean("tests/cluster_regressions/bib_url_escapes.tex");
  let links: Vec<&str> = x
    .split("<ref ")
    .skip(1)
    .filter(|r| r.contains("ltx_bib_external"))
    .map(|r| r.split("</ref>").next().unwrap_or_default())
    .collect();
  assert_eq!(
    links,
    [
      r#"class="ltx_bib_external" href="https://example.org/a_b%20c#frag&amp;q=1~x">https://example.org/a\_b\%20c\#frag\&amp;q=1\~x"#,
      r#"class="ltx_bib_external" href="https://example.org/a_b%20c">https://example.org/a_b%20c"#,
      r#"class="ltx_bib_doi ltx_bib_external" href="https://dx.doi.org/10.1162/tacl%5Fa%5F00276">Document"#,
    ],
    "{x}"
  );
}

/// The bibliographies a document shows, each as its title and the keys of its items, in order — not a hidden
/// (`ltx_nodisplay`) one ([`hidden_bib_items`]).
fn bib_lists(x: &str) -> Vec<(String, Vec<String>)> {
  x.split("<bibliography ")
    .skip(1)
    .filter(|list| {
      !list
        .split('>')
        .next()
        .unwrap_or_default()
        .contains("ltx_nodisplay")
    })
    .map(|list| {
      let list = list.split("</bibliography>").next().unwrap_or_default();
      let title = list
        .split("<title")
        .nth(1)
        .and_then(|t| t.split('>').nth(1))
        .and_then(|t| t.split("</title").next())
        .unwrap_or_default()
        .to_string();
      let keys = list
        .split("<bibitem ")
        .skip(1)
        .filter_map(|item| item.split("key=\"").nth(1)?.split('"').next())
        .map(str::to_string)
        .collect();
      (title, keys)
    })
    .collect()
}

/// `expected` as [`bib_lists`] returns it.
fn lists_of(expected: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
  expected
    .iter()
    .map(|(title, keys)| {
      (
        title.to_string(),
        keys.iter().map(|key| key.to_string()).collect(),
      )
    })
    .collect()
}

/// The log lines starting with `prefix` that contain `text`.
fn lines_with(log: &str, prefix: &str, text: &str) -> usize {
  log
    .lines()
    .filter(|line| line.starts_with(prefix) && line.contains(text))
    .count()
}

/// 77a (silent-loss #21): `\printbibliography`'s entry filters select from the `.bbl`'s datalist as biblatex does
/// (biblatex.sty:9526-9615 `\blx@key@type` … `\blx@key@notcategory`, ANDed, datalist order): `type=book` keeps the
/// books, `nottype=book` the rest, `keyword=primary` the `\keyw{primary}` entries, `category=selected` the keys
/// `\addtocategory` filed (an unknown `notkeyword=` value is a no-op), and `type=online`, which no entry has, prints
/// no bibliography and biblatex's two Warnings ("Type 'online' not found", "Empty bibliography"). Before, every list
/// printed all four entries. pdflatex + biber: Books {goossens, knuth}, Articles {lamport, mittelbach}, Primary
/// {knuth, mittelbach}, Selected {knuth, lamport}. Repro
/// `tools/perfect_kernel/repros/index-bib/biblatex_printbibliography_filters.tex`; witness arXiv 2406.00136.
#[test]
fn biblatex_printbibliography_filters_select_entries() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_printbibliography_filters.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!(warnings(&log), 2, "{log}");
  assert_eq!(
    lines_with(&log, "Warning:", "Type 'online' not found"),
    1,
    "{log}"
  );
  assert_eq!(
    lines_with(&log, "Warning:", "Empty bibliography"),
    1,
    "{log}"
  );
  assert_eq!(
    bib_lists(&x),
    lists_of(&[
      ("Books", &["goossens", "knuth"]),
      ("Articles", &["lamport", "mittelbach"]),
      ("Primary", &["knuth", "mittelbach"]),
      ("Selected", &["knuth", "lamport"]),
    ]),
    "{x}"
  );
  assert!(!x.contains("<title>Online</title>"), "{x}");
  // 77a r3: one entry has one label in every list — its place in the refsection's datalist, as biblatex numbers with
  // `defernumbers=false` (biblatex.sty:8891-8923) — so the citations are pdflatex's "[2, 3, 1, 4]"; r2 restarted at
  // [1] in every list ("[1, 2, 1, 2]"). No entry is left out of every list, so nothing is hidden.
  assert_eq!(cites(&x), vec!["2,3,1,4"], "{x}");
  assert_eq!(
    bib_items(&x),
    items_of(&[
      ("Books", &[("1", "goossens"), ("2", "knuth")]),
      ("Articles", &[("3", "lamport"), ("4", "mittelbach")]),
      ("Primary", &[("2", "knuth"), ("4", "mittelbach")]),
      ("Selected", &[("2", "knuth"), ("3", "lamport")]),
    ]),
    "{x}"
  );
  assert!(hidden_bib_items(&x).is_empty(), "{x}");
  // Each key is listed once per list that selects it, and nowhere else.
  for (key, n) in [
    ("goossens", 1),
    ("knuth", 3),
    ("lamport", 2),
    ("mittelbach", 2),
  ] {
    assert_eq!(
      x.matches(&format!("key=\"{key}\"")).count(),
      n,
      "{key}\n{x}"
    );
  }
}

/// 77a r2: a category's keys are the whole document's — biblatex files them through the `.aux`, so pdflatex prints
/// `category=selected` with the keys an `\addtocategory` after the list filed (biblatex.sty:11226-11242); the binding
/// decides category membership once the document is digested (r4: each entry deferred to the end, `\biblatex@select`;
/// r2-r3 when the bibliography was built). `subtype=`/`notsubtype=`
/// select on `entrysubtype`. pdflatex + biber: Selected {web, goossens}, All, OldBooks {knuth}, Mag {mittelbach},
/// NotMag {goossens, knuth, lamport}, All2. Round 1 printed no Selected list. Repro
/// `tools/perfect_kernel/repros/index-bib/biblatex_category_filter_timing.tex`; witness arXiv 2406.00136.
#[test]
fn biblatex_category_filled_after_the_list_counts() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_category_filter_timing.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  let all: &[&str] = &["web", "goossens", "knuth", "lamport", "mittelbach"];
  assert_eq!(
    bib_lists(&x),
    lists_of(&[
      ("Selected", &["web", "goossens"]),
      ("All", all),
      ("OldBooks", &["knuth"]),
      ("Mag", &["mittelbach"]),
      ("NotMag", &["goossens", "knuth", "lamport"]),
      ("All2", all),
    ]),
    "{x}"
  );
}

/// 77a r2: `\bibbycategory` prints one list per declared category under the heading named after it — the title of
/// the author's `\defbibheading` (biblatex.sty:9983 `\blx@key@heading{…}{#1}`) — and skips a category with no keys
/// silently (:9984); a repeated `notcategory=` ANDs (:9608-9615). pdflatex + biber: My Books {goossens, knuth}, My
/// Papers {lamport, mittelbach}, Other {web}. Round 1 titled both lists References and applied only the last
/// `notcategory`. Repro `tools/perfect_kernel/repros/index-bib/biblatex_bibbycategory_headings.tex`.
#[test]
fn biblatex_bibbycategory_prints_each_category_under_its_heading() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_bibbycategory_headings.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    bib_lists(&x),
    lists_of(&[
      ("My Books", &["goossens", "knuth"]),
      ("My Papers", &["lamport", "mittelbach"]),
      ("Other", &["web"]),
    ]),
    "{x}"
  );
}

/// 77a r2: categories an `\addtocategory` in a hook the binding never runs fills (`\AtEveryCitekey`, as
/// hagenberg-thesis hgbbib.sty:113 does for its default `\MakeBibliography`) cannot be known: `\bibbycategory` prints
/// the one unfiltered list it printed before categories were modelled, with an Info naming them — never an empty
/// result pdflatex would fill (Literature {knuth, lamport}, Online {web}). Round 1 printed no bibliography. Repro
/// `tools/perfect_kernel/repros/index-bib/biblatex_category_hook_filled.tex`.
#[test]
fn biblatex_category_filled_by_a_hook_prints_unfiltered() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_category_hook_filled.tex");
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    lines_with(
      &log,
      "Info:",
      "categories 'literature', 'online' are filled by a hook"
    ),
    1,
    "{log}"
  );
  assert_eq!(
    bib_lists(&x),
    lists_of(&[("References", &["web", "knuth", "lamport"])]),
    "{x}"
  );
}

/// 77a r2: declaring a category twice and filing in an undeclared one are biblatex's two errors
/// (biblatex.sty:11207-11222), raised by the primitives; the bibliography is unaffected. pdflatex + biber: the same two
/// errors, References {knuth}. Repro `tools/perfect_kernel/repros/index-bib/biblatex_category_errors.tex`.
#[test]
fn biblatex_category_declaration_errors() {
  let (x, log) =
    convert_and_post_contrib_expecting("tests/cluster_regressions/biblatex_category_errors.tex", 2);
  assert_eq!(latexml::util::test::error_count(&log), 2, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    lines_with(
      &log,
      "Error:",
      "Package biblatex Error: Category 'a' already declared"
    ),
    1,
    "{log}"
  );
  assert_eq!(
    lines_with(
      &log,
      "Error:",
      "Package biblatex Error: Category 'b' not declared"
    ),
    1,
    "{log}"
  );
  assert_eq!(
    bib_lists(&x),
    lists_of(&[("References", &["knuth"])]),
    "{x}"
  );
}

/// 77a r2: a repeated filter key filters again (biblatex.sty:9580-9615: `keyword=old,keyword=primary` ANDs,
/// `notkeyword` twice drops both), but `type` and `subtype` share one toggle (:9532-9566 `blx@tempb`): the second of
/// them is biblatex's error "'…' used multiple times" and an empty list ("Empty bibliography"). pdflatex + biber:
/// OldPrimary {knuth}, Neither {web, goossens}, PlainArticles {lamport}, the two errors and two warnings. Round 1
/// applied only a key's last value. Repro `tools/perfect_kernel/repros/index-bib/biblatex_filter_repeated_keys.tex`;
/// witness arXiv 2406.11014.
#[test]
fn biblatex_repeated_filter_keys_and() {
  let (x, log) = convert_and_post_contrib_expecting(
    "tests/cluster_regressions/biblatex_filter_repeated_keys.tex",
    2,
  );
  assert_eq!(latexml::util::test::error_count(&log), 2, "{log}");
  assert_eq!(
    lines_with(
      &log,
      "Error:",
      "Package biblatex Error: 'type' used multiple times"
    ),
    1,
    "{log}"
  );
  assert_eq!(
    lines_with(
      &log,
      "Error:",
      "Package biblatex Error: 'subtype' used multiple times"
    ),
    1,
    "{log}"
  );
  assert_eq!(warnings(&log), 2, "{log}");
  assert_eq!(
    lines_with(&log, "Warning:", "Empty bibliography"),
    2,
    "{log}"
  );
  assert_eq!(
    bib_lists(&x),
    lists_of(&[
      ("OldPrimary", &["knuth"]),
      ("Neither", &["web", "goossens"]),
      ("PlainArticles", &["lamport"]),
    ]),
    "{x}"
  );
}

/// 77a r2: `\bibbycategory` whose one category has no keys prints no bibliography and biblatex's "Empty bibliography"
/// (biblatex.sty:9997-9998), as pdflatex + biber do. Round 1 printed nothing, silently. Repro
/// `tools/perfect_kernel/repros/index-bib/biblatex_bibbycategory_empty.tex`.
#[test]
fn biblatex_bibbycategory_without_keys_is_empty() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_bibbycategory_empty.tex");
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 1, "{log}");
  assert_eq!(
    lines_with(&log, "Warning:", "Empty bibliography"),
    1,
    "{log}"
  );
  assert!(bib_lists(&x).is_empty(), "{x}");
}

/// 77a r2: with no `.bbl` the binding reads the `.bib` and applies no filter: `\bibbycategory` prints the one list it
/// printed before 77a (the later category lists are filtered, so none repeats it). Round 1 printed nothing, as no
/// category had keys. Repro `tools/perfect_kernel/repros/index-bib/biblatex_bibbycategory_no_bbl.tex`.
#[test]
fn biblatex_bibbycategory_without_a_bbl_prints_the_bib() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_bibbycategory_no_bbl.tex");
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    bib_lists(&x),
    lists_of(&[("References", &["knuth", "lamport"])]),
    "{x}"
  );
}

/// 77a r2: each `\printbibliography` prints its own refsection's list (biblatex.sty:9827 `\blx@tempe`, the refsection
/// numbered as biblatex numbers them, :10776-10778), so a filter never runs, nor warns, on another refsection's
/// entries. pdflatex + biber: S1Books {knuth}, S1Rest {lamport}, S2All {web, mittelbach}, S2Magazine {mittelbach}.
/// Round 1 printed both refsections under every list and warned "Type 'book' not found" / "Subtype 'magazine' not
/// found". Repro `tools/perfect_kernel/repros/index-bib/biblatex_filter_refsections.tex`.
#[test]
fn biblatex_filters_print_their_own_refsection() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_filter_refsections.tex");
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    bib_lists(&x),
    lists_of(&[
      ("S1Books", &["knuth"]),
      ("S1Rest", &["lamport"]),
      ("S2All", &["web", "mittelbach"]),
      ("S2Magazine", &["mittelbach"]),
    ]),
    "{x}"
  );
}

/// The citations of the body (before the first bibliography), each as its reference labels joined by "," — or, for a
/// citation with no reference (a `\fullcite`), its text.
fn cites(x: &str) -> Vec<String> {
  let body = x.split("<bibliography ").next().unwrap_or_default();
  body
    .split("<cite ")
    .skip(1)
    .map(|cite| {
      let cite = cite.split("</cite>").next().unwrap_or_default();
      let cite = cite.split_once('>').map_or("", |(_, rest)| rest);
      let refs: Vec<String> = cite
        .split("<ref ")
        .skip(1)
        .filter_map(|r| Some(r.split_once('>')?.1.split("</ref>").next()?.to_string()))
        .collect();
      if refs.is_empty() {
        strip_tags(cite)
      } else {
        refs.join(",")
      }
    })
    .collect()
}

/// `text` without its markup.
fn strip_tags(text: &str) -> String {
  let mut out = String::new();
  let mut in_tag = false;
  for c in text.chars() {
    match c {
      '<' => in_tag = true,
      '>' => in_tag = false,
      c if !in_tag => out.push(c),
      _ => {},
    }
  }
  out
}

/// One bibliography's items, each as its refnum label and key.
fn items(list: &str) -> Vec<(String, String)> {
  list
    .split("<bibitem ")
    .skip(1)
    .filter_map(|item| {
      let key = item.split("key=\"").nth(1)?.split('"').next()?;
      let refnum = item
        .split("role=\"refnum\">")
        .nth(1)?
        .split("</tag>")
        .next()?;
      Some((refnum.to_string(), key.to_string()))
    })
    .collect()
}

/// [`bib_lists`] with each item's refnum label.
fn bib_items(x: &str) -> Vec<(String, Vec<(String, String)>)> {
  x.split("<bibliography ")
    .skip(1)
    .filter(|list| {
      !list
        .split('>')
        .next()
        .unwrap_or_default()
        .contains("ltx_nodisplay")
    })
    .map(|list| {
      let list = list.split("</bibliography>").next().unwrap_or_default();
      let title = list
        .split("<title")
        .nth(1)
        .and_then(|t| t.split('>').nth(1))
        .and_then(|t| t.split("</title").next())
        .unwrap_or_default()
        .to_string();
      (title, items(list))
    })
    .collect()
}

/// The items of the hidden (`ltx_nodisplay`) bibliographies, each as its refnum label and key.
fn hidden_bib_items(x: &str) -> Vec<(String, String)> {
  x.split("<bibliography ")
    .skip(1)
    .filter(|list| {
      list
        .split('>')
        .next()
        .unwrap_or_default()
        .contains("ltx_nodisplay")
    })
    .flat_map(|list| items(list.split("</bibliography>").next().unwrap_or_default()))
    .collect()
}

/// The expected [`bib_items`].
fn items_of(expected: &[(&str, &[(&str, &str)])]) -> Vec<(String, Vec<(String, String)>)> {
  expected
    .iter()
    .map(|(title, items)| {
      (
        title.to_string(),
        items
          .iter()
          .map(|(label, key)| (label.to_string(), key.to_string()))
          .collect(),
      )
    })
    .collect()
}

/// 77a r3: an entry every list leaves out keeps its label and its `\fullcite`: biblatex reads the whole `.bbl` at
/// `\begin{document}` and numbers each refsection's datalist once, so pdflatex prints "See Donald Knuth. The TeXbook.
/// AW, 1984. Also [3, 2, 1, 4]." under `\printbibliography[notcategory=self]` — cs-techrep's design (arXiv 2405.19762,
/// `notcategory=selfref` and "Please cite as: \fullcite{selfref}"). The binding builds the entries no list printed in
/// a hidden (`ltx_nodisplay`) list at the end. r2 gave "See knuth." and "[2, knuth, 1, 3]". Repros
/// `tools/perfect_kernel/repros/index-bib/biblatex_filtered_out_{fullcite,type_fullcite}.tex` (review probes 1, 2).
#[test]
fn biblatex_entry_left_out_of_every_list_is_built_hidden() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_filtered_out_fullcite.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert!(
    x.contains(r##"<p>See <cite class="ltx_citemacro_fullcite"><text class="ltx_bib_author">Donald Knuth</text><text class="ltx_bib_year"> (1984)</text> <text class="ltx_bib_title">The TeXbook</text>.  <text class="ltx_bib_publisher">AW</text></cite>. Also <cite class="ltx_cite_numeric ltx_citemacro_cite">[<ref href="#bib.bib2" idref="bib.bib2" title="LaTeX paper">3</ref>, <ref href="#biba.bib1" idref="biba.bib1" title="The TeXbook">2</ref>, <ref href="#bib.bib1" idref="bib.bib1" title="The LaTeX Companion">1</ref>, <ref href="#bib.bib3" idref="bib.bib3" title="Mittelbach paper">4</ref>]</cite>.</p>"##),
    "{x}"
  );
  assert_eq!(
    bib_items(&x),
    items_of(&[("References", &[
      ("1", "goossens"),
      ("3", "lamport"),
      ("4", "mittelbach")
    ])]),
    "{x}"
  );
  assert_eq!(
    hidden_bib_items(&x),
    vec![("2".to_string(), "knuth".to_string())],
    "{x}"
  );

  // `nottype=book` leaves out both books: the full citation and the labels are pdflatex's ("See Michel Goossens. The
  // LaTeX Companion. AW, 1994. Also [3, 2, 1, 4].").
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_filtered_out_type_fullcite.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    cites(&x),
    vec!["Michel Goossens (1994) The LaTeX Companion.  AW", "3,2,1,4"],
    "{x}"
  );
  assert_eq!(
    bib_items(&x),
    items_of(&[("References", &[("3", "lamport"), ("4", "mittelbach")])]),
    "{x}"
  );
  assert_eq!(
    hidden_bib_items(&x),
    vec![
      ("1".to_string(), "goossens".to_string()),
      ("2".to_string(), "knuth".to_string())
    ],
    "{x}"
  );
}

/// 77a r3: with `defernumbers=true` biblatex numbers the entries as the lists print them, continuing across the lists of
/// a refsection, and an entry keeps the number it got first (biblatex.sty:9216-9283 `\blx@addlabelnumber`);
/// `resetnumbers=true` restarts at 1 and `resetnumbers=<n>` at n, for entries not yet numbered (:9759-9765); an entry no
/// list printed is labelled 0 (:8898-8909). pdflatex + biber: "[4, 1, 3, 2]" with Articles [1][2], Books [3][4],
/// Primary [4][2]; with `resetnumbers` "[2, 1, 1, 2]"; `notcategory=self` "[2, 0, 1, 3]". Witnesses arXiv 2405.09412,
/// 2405.11316, 2406.11014 (style=ieee, defernumbers=true), 2406.15218 (resetnumbers=true). Repros
/// `tools/perfect_kernel/repros/index-bib/biblatex_defernumbers{,_resetnumbers,_unprinted}.tex`.
#[test]
fn biblatex_defernumbers_numbers_in_print_order() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_defernumbers.tex");
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(cites(&x), vec!["4,1,3,2"], "{x}");
  assert_eq!(
    bib_items(&x),
    items_of(&[
      ("Articles", &[("1", "lamport"), ("2", "mittelbach")]),
      ("Books", &[("3", "goossens"), ("4", "knuth")]),
      ("Primary", &[("4", "knuth"), ("2", "mittelbach")]),
    ]),
    "{x}"
  );
  assert!(hidden_bib_items(&x).is_empty(), "{x}");

  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_defernumbers_resetnumbers.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(cites(&x), vec!["2,1,1,2"], "{x}");
  assert_eq!(
    bib_items(&x),
    items_of(&[
      ("Articles", &[("1", "lamport"), ("2", "mittelbach")]),
      ("Books", &[("1", "goossens"), ("2", "knuth")]),
      ("Primary", &[("2", "knuth"), ("2", "mittelbach")]),
    ]),
    "{x}"
  );

  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_defernumbers_unprinted.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    cites(&x),
    vec!["Donald Knuth (1984) The TeXbook.  AW", "2,0,1,3"],
    "{x}"
  );
  assert_eq!(
    bib_items(&x),
    items_of(&[("References", &[
      ("1", "goossens"),
      ("2", "lamport"),
      ("3", "mittelbach")
    ])]),
    "{x}"
  );
  assert_eq!(
    hidden_bib_items(&x),
    vec![("0".to_string(), "knuth".to_string())],
    "{x}"
  );
}

/// 77a r3: `resetnumbers` without `defernumbers=true` is biblatex's Warning, and ignored (biblatex.sty:9766-9768), for
/// any value — `resetnumbers=false` too (r4; r3 returned before the check); pdflatex + biber: two Warnings, "[2, 3, 1,
/// 4]", Articles [3][4], Books [1][2], All [1]-[4]. Repro
/// `tools/perfect_kernel/repros/index-bib/biblatex_resetnumbers_needs_defernumbers.tex`.
#[test]
fn biblatex_resetnumbers_needs_defernumbers() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_resetnumbers_needs_defernumbers.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 2, "{log}");
  assert_eq!(
    lines_with(
      &log,
      "Warning:",
      "Option 'resetnumbers' requires 'defernumbers=true'. Ignoring 'resetnumbers=true'"
    ),
    2,
    "{log}"
  );
  assert_eq!(cites(&x), vec!["2,3,1,4"], "{x}");
  assert_eq!(
    bib_items(&x),
    items_of(&[
      ("Articles", &[("3", "lamport"), ("4", "mittelbach")]),
      ("Books", &[("1", "goossens"), ("2", "knuth")]),
      ("All", &[
        ("1", "goossens"),
        ("2", "knuth"),
        ("3", "lamport"),
        ("4", "mittelbach")
      ]),
    ]),
    "{x}"
  );
}

/// 77a r3: an `\addtocategory` in a declaration whose code the binding never runs — `\DeclareBibliographyDriver`
/// (historian.bbx, publist.bbx), `\DeclareCiteCommand`'s loop code (musuos.cbx), `\DeclareFieldFormat`,
/// `\DeclareIndexNameFormat`, `\defbibcheck` — or one whose category is a macro parameter (`\addtocategory{#1}{…}`)
/// leaves that category's filter unapplied, with an Info: the list prints unfiltered (fail-safe), where r2 applied the
/// filter to the empty category and printed nothing — every citation "Missing Entry" (review probe 6). pdflatex
/// prints probe 6's list empty (the driver files the keys while the list prints) and the parameter case's {knuth,
/// lamport}. Repros `tools/perfect_kernel/repros/index-bib/biblatex_category_{unrun_declarations,hook_parameter}.tex`.
#[test]
fn biblatex_category_filled_by_unrun_code_prints_unfiltered() {
  for (fixture, title, keys) in [
    (
      "biblatex_category_unrun_declarations",
      "Sel",
      &["goossens", "knuth", "lamport", "mittelbach"][..],
    ),
    (
      "biblatex_category_hook_parameter",
      "Cited",
      &["goossens", "knuth", "lamport"][..],
    ),
  ] {
    let (x, log) =
      convert_and_post_contrib_logging(&format!("tests/cluster_regressions/{fixture}.tex"));
    assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
    assert_eq!(warnings(&log), 0, "{fixture}\n{log}");
    assert_eq!(
      lines_with(
        &log,
        "Info:",
        "is filled by a hook the binding does not run"
      ),
      1,
      "{fixture}\n{log}"
    );
    assert_eq!(bib_lists(&x), lists_of(&[(title, keys)]), "{fixture}\n{x}");
    assert!(!x.contains("Missing Entry"), "{fixture}\n{x}");
  }
}

/// 77a r3: `\ifentrycategory{<entrykey>}{<category>}{<true>}{<false>}` (biblatex.sty:2895-2902) takes four arguments
/// and asks the categories filed so far; read as three it printed both branches. pdflatex + biber: "A IN B OUT C [1,
/// 2].". Repro `tools/perfect_kernel/repros/index-bib/biblatex_ifentrycategory.tex`.
#[test]
fn biblatex_ifentrycategory_takes_one_branch() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_ifentrycategory.tex");
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert!(x.contains("<p>A IN B OUT C <cite"), "{x}");
  assert_eq!(cites(&x), vec!["1,2"], "{x}");
}

/// 77a r3: a biblatex entry with a `shorthand` is labelled by it and takes no label number (biblatex.sty:8897-8923;
/// make_bibliography.rs `given_label`), the others numbered in datalist order without it. pdflatex + biber: "[TB, 2,
/// 1, 3]", Books [1] goossens [TB] knuth, Articles [2] lamport [3] mittelbach. Witness arXiv 2406.00136 ([HTT] [HA]
/// [SAG] [Ker], then [1]-[17]). Repro `tools/perfect_kernel/repros/index-bib/biblatex_shorthand_label.tex`.
#[test]
fn biblatex_shorthand_is_the_label() {
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_shorthand_label.tex");
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(cites(&x), vec!["TB,2,1,3"], "{x}");
  assert_eq!(
    bib_items(&x),
    items_of(&[
      ("Books", &[("1", "goossens"), ("TB", "knuth")]),
      ("Articles", &[("2", "lamport"), ("3", "mittelbach")]),
    ]),
    "{x}"
  );
}

/// Every citation of the document outside its bibliographies, as its refnums and the bibitems they link to.
fn cite_links(x: &str) -> Vec<(String, Vec<String>)> {
  let mut body = String::new();
  for (n, part) in x.split("<bibliography ").enumerate() {
    let part = if n == 0 {
      part
    } else {
      part
        .split_once("</bibliography>")
        .map_or("", |(_, rest)| rest)
    };
    body.push_str(part);
  }
  body
    .split("<cite ")
    .skip(1)
    .map(|cite| {
      let cite = cite.split("</cite>").next().unwrap_or_default();
      let refs: Vec<(String, String)> = cite
        .split("<ref ")
        .skip(1)
        .filter_map(|r| {
          let idref = r.split("idref=\"").nth(1)?.split('"').next()?.to_string();
          let text = r.split_once('>')?.1.split("</ref>").next()?.to_string();
          Some((text, idref))
        })
        .collect();
      (
        refs
          .iter()
          .map(|(text, _)| text.as_str())
          .collect::<Vec<_>>()
          .join(","),
        refs.into_iter().map(|(_, idref)| idref).collect(),
      )
    })
    .collect()
}

/// 77a r4: each refsection numbers its own list (biblatex.sty:8891-8923, per `\c@refsection`), and a `\cite` refers
/// to its own refsection's entry. MakeBibliography formats a key two lists print from the list's own `ltx:bibentry`
/// (r3 took the document's last copy: refsection 1 read [3] Knuth with refsection 2's number), and a refsection's
/// citations name its list (`inlist`/`lists` `refsection<n>`; before 77a the citation of a key both refsections print
/// linked to refsection 2's). pdflatex + biber: "A [1, 2]." S1 [1] knuth [2] lamport; "B [2, 1, 3]." S2 [1] web [2]
/// mittelbach [3] knuth. Witnesses arXiv 2308.00515 (12 chapter refsections: 10 lists out of sequence in r3),
/// 2507.16315. Repro `tools/perfect_kernel/repros/index-bib/biblatex_refsection_own_numbers.tex`.
#[test]
fn biblatex_refsection_lists_number_and_cite_their_own() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_refsection_own_numbers.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    bib_items(&x),
    items_of(&[
      ("S1", &[("1", "knuth"), ("2", "lamport")]),
      ("S2", &[("1", "web"), ("2", "mittelbach"), ("3", "knuth")]),
    ]),
    "{x}"
  );
  let link = |text: &str, ids: &[&str]| {
    (
      text.to_string(),
      ids.iter().map(|id| id.to_string()).collect(),
    )
  };
  assert_eq!(
    cite_links(&x),
    vec![
      link("1,2", &["bib.bib1", "bib.bib2"]),
      link("2,1,3", &["biba.bib2", "biba.bib1", "biba.bib3"]),
    ],
    "{x}"
  );
  assert_eq!(x.matches("lists=\"refsection1\"").count(), 1, "{x}");
  assert_eq!(x.matches("lists=\"refsection2\"").count(), 1, "{x}");
}

/// 77a r4: an entry is digested once per list that prints it. The hidden (`ltx_nodisplay`) list holds only the entries
/// no list printed (r3 rebuilt every entry and dropped the printed ones when the bibliography was built, raising their
/// errors twice). The `.bbl` titles of the two books carry a `\PackageError` on purpose. pdflatex + biber: `type=book`
/// 2 errors, References [1] goossens [2] knuth; `nottype=book` 0 errors, References [3] lamport [4] mittelbach.
/// Pinned residual: under `nottype=book` the hidden list builds the two books, so their citations resolve, and raises
/// their 2 errors (pdflatex never typesets them). Review probes e1 (r3: 4 errors), e3. Repros
/// `tools/perfect_kernel/repros/index-bib/biblatex_filtered_{entries_digested_once,out_entries_errors}.tex`.
#[test]
fn biblatex_hidden_list_holds_only_unprinted_entries() {
  for (fixture, printed, hidden) in [
    (
      "biblatex_filtered_entries_digested_once",
      [("1", "goossens"), ("2", "knuth")],
      [("3", "lamport"), ("4", "mittelbach")],
    ),
    (
      "biblatex_filtered_out_entries_errors",
      [("3", "lamport"), ("4", "mittelbach")],
      [("1", "goossens"), ("2", "knuth")],
    ),
  ] {
    let (x, log) =
      convert_and_post_contrib_expecting(&format!("tests/cluster_regressions/{fixture}.tex"), 2);
    assert_eq!(
      latexml::util::test::error_count(&log),
      2,
      "{fixture}\n{log}"
    );
    assert_eq!(
      lines_with(&log, "Error:", "Package xx Error: boomA"),
      1,
      "{fixture}\n{log}"
    );
    assert_eq!(
      lines_with(&log, "Error:", "Package xx Error: boomB"),
      1,
      "{fixture}\n{log}"
    );
    assert_eq!(warnings(&log), 0, "{fixture}\n{log}");
    assert_eq!(cites(&x), vec!["3,2,1,4"], "{fixture}\n{x}");
    assert_eq!(
      bib_items(&x),
      items_of(&[("References", &printed[..])]),
      "{fixture}\n{x}"
    );
    let hidden: Vec<(String, String)> = hidden
      .iter()
      .map(|(n, key)| (n.to_string(), key.to_string()))
      .collect();
    assert_eq!(hidden_bib_items(&x), hidden, "{fixture}\n{x}");
  }
}

/// 77a r4: a list filtered by categories digests only the entries it keeps. Its entries wait for the end of the document,
/// when every `\addtocategory` is filed (biblatex files them through the `.aux`), and are built in place if they pass
/// (latexml_core `defer_print`, list `biblatex@category`); r3 digested every entry and decided when the bibliography
/// was built (6 errors: four in `Sel`, none kept, two more in the hidden list). pdflatex + biber: 3 errors (boomB in
/// Sel, boomA and boomB in All), Sel [2] knuth, All [1]-[4]. Witnesses arXiv 2405.19762, 2406.00136. Repro
/// `tools/perfect_kernel/repros/index-bib/biblatex_category_list_digests_selected.tex`.
#[test]
fn biblatex_category_list_builds_only_selected_entries() {
  let (x, log) = convert_and_post_contrib_expecting(
    "tests/cluster_regressions/biblatex_category_list_digests_selected.tex",
    3,
  );
  assert_eq!(latexml::util::test::error_count(&log), 3, "{log}");
  assert_eq!(
    lines_with(&log, "Error:", "Package xx Error: boomA"),
    1,
    "{log}"
  );
  assert_eq!(
    lines_with(&log, "Error:", "Package xx Error: boomB"),
    2,
    "{log}"
  );
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(cites(&x), vec!["3,2,1,4"], "{x}");
  assert_eq!(
    bib_items(&x),
    items_of(&[
      ("Sel", &[("2", "knuth")]),
      ("All", &[
        ("1", "goossens"),
        ("2", "knuth"),
        ("3", "lamport"),
        ("4", "mittelbach")
      ]),
    ]),
    "{x}"
  );
  assert!(hidden_bib_items(&x).is_empty(), "{x}");
}

/// 77a r4: a `.bib` field `labelnumber` is no label outside biblatex (make_bibliography.rs `given_number` reads it only
/// in a biblatex bibliography); r3 printed lamport's `labelnumber={9}` as [9] under natbib/plainnat. pdflatex + bibtex:
/// "Text [2, 3, 1]." [1] goossens [2] knuth [3] lamport. Review probe nonblx/n1. Repro
/// `tools/perfect_kernel/repros/index-bib/natbib_labelnumber_field_is_no_label.tex`.
#[test]
fn natbib_labelnumber_field_is_no_label() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/natbib_labelnumber_field_is_no_label.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(cites(&x), vec!["2,3,1"], "{x}");
  assert_eq!(
    bib_items(&x),
    items_of(&[("References", &[
      ("[1]", "goossens"),
      ("[2]", "knuth"),
      ("[3]", "lamport")
    ])]),
    "{x}"
  );
}

/// 77a r5: a `.bib` field `shorthand` is data outside biblatex. biblatex's label fields (`shorthand`, `labelalpha`)
/// are digested by handlers the biblatex binding defines (biblatex_sty.rs, with the BibTeX pool's loading); r4 defined
/// `\bib@field@default@shorthand` in the pool for every route, so natbib + plainnat digested
/// `shorthand={\undefinedmacro TB}` and raised `Error:undefined:\undefinedmacro`. As in Perl (BibTeX.pool
/// `\bib@field@default@default`) the field is raw `bib-data`. pdflatex + bibtex 0 errors: "X [Knuth, 1984]." Review
/// probe n5. Repro `tools/perfect_kernel/repros/index-bib/natbib_shorthand_field_is_raw_data.tex`.
#[test]
fn natbib_shorthand_field_is_raw_data() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/natbib_shorthand_field_is_raw_data.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    cite_links(&x),
    vec![("1984".to_string(), vec!["bib.bib1".to_string()])],
    "{x}"
  );
  assert_eq!(
    bib_items(&x),
    items_of(&[("References", &[("Knuth [1984]", "knuth")])]),
    "{x}"
  );
  // The BibTeX reader without biblatex (the `.bib` converted on its own): the field is the bare `bib-data` of its
  // source text, at 0 errors.
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::copy(
    "tests/cluster_regressions/natbib_shorthand_field_is_raw_data.bib",
    workdir.path().join("t.bib"),
  )
  .expect("copy the .bib");
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["t.bib", "--dest", "t.xml", "--nocomments", "--timeout=110"])
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!(latexml::util::test::error_count(&stderr), 0, "{stderr}");
  assert_eq!(warnings(&stderr), 0, "{stderr}");
  let bib = std::fs::read_to_string(workdir.path().join("t.xml")).unwrap_or_default();
  assert_eq!(
    bib
      .matches(r#"<bib-data role="shorthand">\undefinedmacro TB</bib-data>"#)
      .count(),
    1,
    "{bib}"
  );
}

/// 77a r5: a `.bib` field `labelalpha` is no label outside biblatex (make_bibliography.rs `given_label` reads
/// `labelalpha`/`extraalpha`/`shorthand` only in a biblatex bibliography, as `given_number` reads `labelnumber`). r4
/// printed natbib's [1] Goossens [Knu84] Knuth and cited "[, 1]". pdflatex + bibtex: "X [2, 1]." [1] goossens
/// [2] knuth. Review probe n6. Repro `tools/perfect_kernel/repros/index-bib/natbib_labelalpha_field_is_no_label.tex`.
#[test]
fn natbib_labelalpha_field_is_no_label() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/natbib_labelalpha_field_is_no_label.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    cite_links(&x),
    vec![("2,1".to_string(), vec![
      "bib.bib1".to_string(),
      "bib.bib2".to_string()
    ])],
    "{x}"
  );
  assert_eq!(
    bib_items(&x),
    items_of(&[("References", &[("[1]", "goossens"), ("[2]", "knuth")])]),
    "{x}"
  );
}

/// 77a r5: a citation after `\end{refsection}` is refsection 0's and links to the default list, and the `refsegment`
/// environment opens a segment and prints nothing (biblatex.sty:10902-10918; `\refsegment` is a no-op as
/// `\newrefsegment` is — r4 had no `\refsegment`: `Error:undefined:{refsegment}`). pdflatex + biber 0 errors:
/// "One [2, 3]. Seg [1]." S1 [1] goossens [2] knuth [3] lamport; "Zero [1]." S0 [1] lamport. Review probe q5. Repro
/// `tools/perfect_kernel/repros/index-bib/biblatex_refsection_zero_after_refsection.tex`.
#[test]
fn biblatex_refsection_zero_after_refsection() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_refsection_zero_after_refsection.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    bib_items(&x),
    items_of(&[
      ("S1", &[("1", "goossens"), ("2", "knuth"), ("3", "lamport")]),
      ("S0", &[("1", "lamport")]),
    ]),
    "{x}"
  );
  let link = |text: &str, ids: &[&str]| {
    (
      text.to_string(),
      ids.iter().map(|id| id.to_string()).collect::<Vec<_>>(),
    )
  };
  assert_eq!(
    cite_links(&x),
    vec![
      link("2,3", &["bib.bib2", "bib.bib3"]),
      link("1", &["bib.bib1"]),
      link("1", &["biba.bib1"]),
    ],
    "{x}"
  );
}

/// 77a r5: category lists inside `\newrefsection`. Each refsection numbers its datalist once, and each list prints the
/// entries of its own refsection the (whole-document) category selects: knuth, filed in refsection 2, is Cat1's too.
/// pdflatex + biber 0 errors: "One [1, 2]." Cat1 [1] knuth, Rest1 [2] lamport; "Two [1, 3, 2]." Cat2 [3] knuth,
/// Rest2 [1] web [2] goossens. Review probe q4. Repro
/// `tools/perfect_kernel/repros/index-bib/biblatex_category_lists_in_newrefsection.tex`.
#[test]
fn biblatex_category_lists_in_newrefsection() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_category_lists_in_newrefsection.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    bib_items(&x),
    items_of(&[
      ("Cat1", &[("1", "knuth")]),
      ("Rest1", &[("2", "lamport")]),
      ("Cat2", &[("3", "knuth")]),
      ("Rest2", &[("1", "web"), ("2", "goossens")]),
    ]),
    "{x}"
  );
  let link = |text: &str, ids: &[&str]| {
    (
      text.to_string(),
      ids.iter().map(|id| id.to_string()).collect::<Vec<_>>(),
    )
  };
  assert_eq!(
    cite_links(&x),
    vec![
      link("1,2", &["bib.bib1", "biba.bib1"]),
      link("1,3,2", &["bibc.bib1", "bibb.bib1", "bibc.bib2"]),
    ],
    "{x}"
  );
  assert!(hidden_bib_items(&x).is_empty(), "{x}");
}

/// 77a r6: biblatex's `\bibliographystyle` is ignored, its error reported as a Warning (blx-compat.def:13-17; 64zf;
/// biblatex_sty.rs). The
/// kernel's, left after `\printbibliography` by a natbib template, rewrote the bibliography's `bibstyle` to `plain`,
/// so the list was no longer a biblatex one and lost its alphabetic labels and shorthand (r5: [1]-[5], cited
/// "[5, 2, 1, 3, 4]", 0 errors). pdflatex + biber 1 error: "X [Knu84; Böt01; Balbes & Dwinger; Goo94a; Goo94b]."
/// (`,` here where biblatex prints `;`, an existing gap). Review probe bs/a_alphabetic. Repro
/// `tools/perfect_kernel/repros/index-bib/biblatex_bibliographystyle_ignored.tex`.
#[test]
fn biblatex_bibliographystyle_is_ignored_with_a_warning() {
  let (x, log) = convert_and_post_contrib_expecting(
    "tests/cluster_regressions/biblatex_bibliographystyle_ignored.tex",
    0,
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(
    lines_with(
      &log,
      "Warning:",
      "Package biblatex Warning: '\\bibliographystyle' invalid for 'biblatex'"
    ),
    1,
    "{log}"
  );
  assert_eq!(warnings(&log), 1, "{log}");
  assert_eq!(
    cite_links(&x),
    vec![(
      "Knu84,Böt01,Balbes &amp; Dwinger,Goo94a,Goo94b".to_string(),
      ["bib.bib5", "bib.bib2", "bib.bib1", "bib.bib3", "bib.bib4"]
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
    )],
    "{x}"
  );
  assert_eq!(
    bib_items(&x),
    items_of(&[("References", &[
      ("Balbes &amp; Dwinger", "balbes"),
      ("Böt01", "boet"),
      ("Goo94a", "goossens"),
      ("Goo94b", "goossens2"),
      ("Knu84", "knuth"),
    ])]),
    "{x}"
  );
  assert!(x.contains(r#"bibstyle="biblatex"#), "{x}");
  assert!(hidden_bib_items(&x).is_empty(), "{x}");
}

/// 77a r6: on the `.bib` route (biblatex without a `.bbl`, the BibTeX reader's entries) an entry with a `shorthand`
/// takes no number, as on the `.bbl` route: the list numbers only the entries that print one
/// (make_bibliography.rs `number_entry`); the ids are the entries' own (`bib.bib<n>`, in citation order). r5 printed
/// `[Balbes & Dwinger] [2] [3] [4] [5]`, cited "[5, 2, Balbes & Dwinger, 3, 4]". pdflatex + biber 0 errors:
/// "X [4, 1, Balbes & Dwinger, 2, 3]."; [Balbes & Dwinger] balbes [1] boet [2] goossens [3] goossens2 [4] knuth.
/// Review probe bibroute/b_numeric. Repro `tools/perfect_kernel/repros/index-bib/biblatex_bib_route_shorthand_unnumbered.tex`.
#[test]
fn biblatex_bib_route_shorthand_takes_no_number() {
  let (x, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_bib_route_shorthand_unnumbered.tex",
  );
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    cite_links(&x),
    vec![(
      "4,1,Balbes &amp; Dwinger,2,3".to_string(),
      ["bib.bib1", "bib.bib2", "bib.bib3", "bib.bib4", "bib.bib5"]
        .iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
    )],
    "{x}"
  );
  assert_eq!(
    bib_items(&x),
    items_of(&[("References", &[
      ("Balbes &amp; Dwinger", "balbes"),
      ("1", "boet"),
      ("2", "goossens"),
      ("3", "goossens2"),
      ("4", "knuth"),
    ])]),
    "{x}"
  );
}

/// A `.bib` field's `$$` whose display TeX never closes ("Display math should end with $$", tex.web §1197) is read as
/// Perl's restricted horizontal `{bib@entry}` reads it, an empty formula, with one Warning per entry
/// (OXIDIZED_DESIGN_DIVERGENCES #1335): a Google Scholar title's `$$$\backslash$Lambda $$` (2605.03831, 2606.15603) and
/// `$$\backslash$alpha $-magnet` (2605.00125) keep their words as text, not a display swallowing the rest of the field
/// (2 to 3 errors before). The well-formed `$x^2$` beside them is unchanged.
#[test]
fn bib_field_display_dollars_are_an_empty_formula() {
  let (x, log) =
    convert_and_post_logging("tests/cluster_regressions/bib_field_data_display_dollars.tex");
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(latexml::util::test::warning_count(&log), 2, "{log}");
  for key in ["o", "m"] {
    assert!(
      log.contains(&format!(
        "Display math should end with $$ in a field of bibliography entry '{key}'"
      )),
      "{key}: {log}"
    );
  }
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"o\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="o" type="article" xml:id="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Kou</tag><tag class="ltx_bib_year" role="year">2025</tag><tag class="ltx_bib_title" role="title">Sensitivity of \lambda  moments</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">E Kou</text><text class="ltx_bib_year"> (2025)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Sensitivity of <Math fragid="bib.bib1.m2" mode="inline" tex="\backslash" text="backslash" xml:id="bib.bib1.m2"><XMath><XMTok name="backslash" role="MULOP">\</XMTok></XMath></Math>lambda  moments</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">EPJC</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"w\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib2" key="w" type="article" xml:id="bib.bib2"><tags><tag>[3]</tag><tag role="refnum">3</tag><tag class="ltx_bib_author" role="authors">Wu</tag><tag class="ltx_bib_year" role="year">2024</tag><tag class="ltx_bib_title" role="title">Well x2 formed</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Q Wu</text><text class="ltx_bib_year"> (2024)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Well <Math fragid="bib.bib2.m1" mode="inline" tex="x^{2}" text="x ^ 2" xml:id="bib.bib2.m1"><XMath><XMApp><XMTok role="SUPERSCRIPTOP" scriptpos="post1"/><XMTok font="italic" role="UNKNOWN">x</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMath></Math> formed</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">JHEP</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"m\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib3" key="m" type="article" xml:id="bib.bib3"><tags><tag>[2]</tag><tag role="refnum">2</tag><tag class="ltx_bib_author" role="authors">Lee</tag><tag class="ltx_bib_year" role="year">2026</tag><tag class="ltx_bib_title" role="title">Bunches enabled by a \⁢alpha-magnet and photoinjector</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">M Lee</text><text class="ltx_bib_year"> (2026)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Bunches enabled by a \<Math fragid="bib.bib3.m2" mode="inline" tex="alpha" text="a * l * p * h * a" xml:id="bib.bib3.m2"><XMath><XMApp><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok font="italic" role="UNKNOWN">a</XMTok><XMTok font="italic" role="UNKNOWN">l</XMTok><XMTok font="italic" role="UNKNOWN">p</XMTok><XMTok font="italic" role="UNKNOWN">h</XMTok><XMTok font="italic" role="UNKNOWN">a</XMTok></XMApp></XMath></Math>-magnet and photoinjector</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">PRAB</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
}

/// No-regression guard: a `.bib` field's real display, `$$x^2$$`, `$$\ell_1$$` or `\[a+b=c\]`, which pdflatex sets as
/// a display (0 `!` lines with bibtex), stays a display with its MathML and no diagnostic: the field rule
/// (OXIDIZED_DESIGN_DIVERGENCES #1335) reads as an empty formula only the `$$` TeX never closes.
#[test]
fn bib_field_real_displays_stay_displays() {
  let (x, log) =
    convert_and_post_logging("tests/cluster_regressions/bib_field_data_real_displays.tex");
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(latexml::util::test::warning_count(&log), 0, "{log}");
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"a1\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="a1" type="article" xml:id="bib.bib1"><tags><tag>[1]</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Smith</tag><tag class="ltx_bib_year" role="year">2001</tag><tag class="ltx_bib_title" role="title">On x2things</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Anna Smith</text><text class="ltx_bib_year"> (2001)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">On <inline-block><equation fragid="S0.Ex1" xml:id="S0.Ex1"><Math fragid="S0.Ex1.m1" mode="display" tex="x^{2}" text="x ^ 2" xml:id="S0.Ex1.m1"><XMath><XMApp><XMTok role="SUPERSCRIPTOP" scriptpos="post1"/><XMTok font="italic" role="UNKNOWN">x</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMath></Math></equation><p>things</p></inline-block></text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">J. One</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"a2\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib2" key="a2" type="article" xml:id="bib.bib2"><tags><tag>[2]</tag><tag role="refnum">2</tag><tag class="ltx_bib_author" role="authors">Smith</tag><tag class="ltx_bib_year" role="year">2002</tag><tag class="ltx_bib_title" role="title">The ℓ1norm andα-stable laws</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Bob Smith</text><text class="ltx_bib_year"> (2002)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">The <inline-block><equation fragid="S0.Ex2" xml:id="S0.Ex2"><Math fragid="S0.Ex2.m1" mode="display" tex="\ell_{1}" text="ell _ 1" xml:id="S0.Ex2.m1"><XMath><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="post1"/><XMTok name="ell" role="UNKNOWN">ℓ</XMTok><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok></XMApp></XMath></Math></equation><p>norm and</p><equation fragid="S0.Ex3" xml:id="S0.Ex3"><Math fragid="S0.Ex3.m1" mode="display" tex="\alpha" text="alpha" xml:id="S0.Ex3.m1"><XMath><XMTok font="italic" name="alpha" role="UNKNOWN">α</XMTok></XMath></Math></equation><p>-stable laws</p></inline-block></text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">J. Two</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"a3\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib3" key="a3" type="article" xml:id="bib.bib3"><tags><tag>[3]</tag><tag role="refnum">3</tag><tag class="ltx_bib_author" role="authors">Smith</tag><tag class="ltx_bib_year" role="year">2003</tag><tag class="ltx_bib_title" role="title">Plain</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Cy Smith</text><text class="ltx_bib_year"> (2003)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Plain</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">J. Three</text>.</bibblock><bibblock xml:space="preserve">Note: <text class="ltx_bib_note">Display <inline-block><equation fragid="S0.Ex4" xml:id="S0.Ex4"><Math fragid="S0.Ex4.m1" mode="display" tex="a+b=c" text="a + b = c" xml:id="S0.Ex4.m1"><XMath><XMApp><XMTok meaning="equals" role="RELOP">=</XMTok><XMApp><XMTok meaning="plus" role="ADDOP">+</XMTok><XMTok font="italic" role="UNKNOWN">a</XMTok><XMTok font="italic" role="UNKNOWN">b</XMTok></XMApp><XMTok font="italic" role="UNKNOWN">c</XMTok></XMApp></XMath></Math></equation><p>in a note</p></inline-block></text></bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
}

/// In a `.bib` field an argument scan meeting a `}` takes it as the argument, as Perl's readArg does (Gullet.pm:732),
/// with a Warning naming the entry, where document text raises tex.web §395's Error and inserts a `\par`
/// (OXIDIZED_DESIGN_DIVERGENCES #1335; `G{\"}unther` 2605.18416, `{\'}electrons` 2605.08032, a one-argument `\href`
/// 2605.22989). Every entry keeps its fields and the one after them is whole.
#[test]
fn bib_field_extra_brace_is_a_warning_and_keeps_the_entry() {
  let (x, log) =
    convert_and_post_logging("tests/cluster_regressions/bib_field_data_extra_brace.tex");
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(latexml::util::test::warning_count(&log), 3, "{log}");
  for key in ["g", "e", "h"] {
    assert!(
      log.contains(&format!(
        "has an extra }} in a field of bibliography entry '{key}'"
      )),
      "{key}: {log}"
    );
  }
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"g\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib1" key="g" type="article" xml:id="bib.bib1"><tags><tag>[1]</tag><tag role="autoref">1</tag><tag role="refnum">1</tag><tag class="ltx_bib_author" role="authors">Dissertori</tag><tag class="ltx_bib_year" role="year">2024</tag><tag class="ltx_bib_title" role="title">A title</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">G¨unther Dissertori</text><text class="ltx_bib_year"> (2024)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A title</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">JHEP</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"e\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib2" key="e" type="article" xml:id="bib.bib2"><tags><tag>[4]</tag><tag role="autoref">4</tag><tag role="refnum">4</tag><tag class="ltx_bib_author" role="authors">Smith</tag><tag class="ltx_bib_year" role="year">2023</tag><tag class="ltx_bib_title" role="title">Hot ´electrons</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">A Smith</text><text class="ltx_bib_year"> (2023)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">Hot ´electrons</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">PRL</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"h\""],
    r##"<bibitem class="ltx_bib_misc" fragid="bib.bib3" key="h" type="misc" xml:id="bib.bib3"><tags><tag>[3]</tag><tag role="autoref">3</tag><tag role="refnum">3</tag><tag class="ltx_bib_author" role="authors">Roe</tag><tag class="ltx_bib_year" role="year">2022</tag><tag class="ltx_bib_title" role="title">A page</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">R Roe</text><text class="ltx_bib_year"> (2022)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">A page</text>.</bibblock><bibblock xml:space="preserve">Note: <text class="ltx_bib_note"><ref class="ltx_href" href="http://example.org/a"/></text></bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
  latexml::util::test::assert_element(
    &x,
    "bibitem",
    &["key=\"n\""],
    r##"<bibitem class="ltx_bib_article" fragid="bib.bib4" key="n" type="article" xml:id="bib.bib4"><tags><tag>[2]</tag><tag role="autoref">2</tag><tag role="refnum">2</tag><tag class="ltx_bib_author" role="authors">Günther</tag><tag class="ltx_bib_year" role="year">2021</tag><tag class="ltx_bib_title" role="title">The next entry stays whole</tag></tags><bibblock xml:space="preserve"><text class="ltx_bib_author">Z Günther</text><text class="ltx_bib_year"> (2021)</text></bibblock><bibblock xml:space="preserve"><text class="ltx_bib_title">The next entry stays whole</text>.</bibblock><bibblock xml:space="preserve"><text class="ltx_bib_journal">PRB</text>.</bibblock><bibblock class="ltx_bib_cited">Cited by: <ref idref="p1" show="typerefnum">p1</ref>.</bibblock></bibitem>"##,
  );
}

/// A broken `.bib` field stays in its own entry (OXIDIZED_DESIGN_DIVERGENCES #1335): each repro's
/// `% html:` rows give the Error and Warning counts and every entry's whole text, in the order of the list. One repro
/// per mechanism: an argument cut by the field's `}`, braces BibTeX counts and TeX does not, a group left open, an undefined
/// name, `\verb`. `bib_nocite_is_no_citation`: a `\nocite` gives no "Cited by".
#[test]
fn broken_bib_fields_stay_in_their_entries() {
  html_rows_hold(convert_and_post_logging, &[
    "bib_field_cuts_an_argument",
    "bib_field_cuts_two_accents",
    "bib_field_cuts_an_optional_argument",
    "bib_field_braces_count_for_bibtex",
    "bib_field_leaves_a_group_open",
    "bib_field_undefined_name",
    "bib_field_verbatim_arguments",
    "bib_nocite_is_no_citation",
    "bib_address_behind_a_colour",
    "bib_address_behind_a_colour_under_pagecolor",
  ]);
}

/// biblatex prints an entry's `type`, `pubstate`, `version` and `language` by its localisation strings (biblatex.def:578-653), from
/// a `.bbl` and from a `.bib`, in the document's language; a report's number stands after its type (plain.bst:445-454).
#[test]
fn biblatex_fields_print_their_strings() {
  html_rows_hold(convert_and_post_contrib_logging, &[
    "biblatex_field_strings_bbl",
    "biblatex_field_strings_bib",
    "biblatex_field_strings_french",
    "biblatex_string_commands",
    "biblatex_style_strings",
    "bib_report_number_follows_its_type",
  ]);
}

/// Do the `% html:` rows of these `repros/index-bib/` files hold: the Error and Warning counts, every entry's whole text?
fn html_rows_hold(convert: fn(&str) -> (String, String), names: &[&str]) {
  let mut failed = Vec::new();
  for name in names {
    let path = format!("../tools/perfect_kernel/repros/index-bib/{name}.tex");
    let source = std::fs::read_to_string(&path).expect("the repro");
    let requires: Vec<&str> = source
      .lines()
      .filter_map(|line| line.strip_prefix("% requires:"))
      .flat_map(str::split_whitespace)
      .collect();
    if !Requirements::packages(&requires).check(name) {
      continue;
    }
    let (xml, log) = convert(&path);
    let entries: Vec<String> = latexml::util::test::xml_elements(&xml, "bibitem", &[])
      .iter()
      .map(|entry| {
        let body = entry.split_once("</tags>").map_or("", |(_, body)| body);
        latexml::util::test::markup_text(body)
      })
      .collect();
    let rows: Vec<&str> = source
      .lines()
      .filter_map(|line| line.strip_prefix("% html:").map(str::trim))
      .collect();
    let stated = |row: &str| rows.contains(&row);
    let texts: Vec<&str> = rows
      .iter()
      .filter(|row| row.starts_with("item "))
      .filter_map(|row| row.split('`').nth(1))
      .collect();
    let errors = format!("errors {}", latexml::util::test::error_count(&log));
    let warnings = format!("warnings {}", latexml::util::test::warning_count(&log));
    let counts =
      stated(&errors) && (stated(&warnings) || !rows.iter().any(|row| row.starts_with("warnings")));
    // (post's blocks stand on lines of their own, so white space is not compared, nor the word joiner)
    let solid = |text: &str| text.replace(|c: char| c.is_whitespace() || c == '\u{2060}', "");
    let same = entries
      .iter()
      .map(|e| solid(e))
      .eq(texts.iter().map(|t| solid(t)));
    if !counts || !same {
      failed.push(format!("{name}: {errors}, {warnings}\n{entries:#?}\n{log}"));
    }
  }
  assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// No-regression guard: a shipped `.bbl` is document text in arXiv's build, and pdflatex errs on its content (8 `!`
/// lines on this `{thebibliography}`, a `.bbl`'s), so its errors stay: 2 for the `$$` display, 2 for `G{\"}unther`
/// (tex.web §395 and the inserted `\par`). The field rule (OXIDIZED_DESIGN_DIVERGENCES #1335) is the `.bib`'s alone.
#[test]
fn bib_field_shapes_in_thebibliography_keep_their_errors() {
  cluster::convert_expecting_errors(
    "tests/cluster_regressions/bib_field_data_in_thebibliography.tex",
    4,
  );
}

/// A biber `.bbl`'s entries reach `{bib@entry}` through biblatex's `\ProcessBibTeXEntry` (biblatex_sty.rs), but the
/// `.bbl` is document text pdflatex reads and prints (6 `!` lines on this one): its `$$` title and `G{\"}unther` keep
/// TeX's 4 errors. The field rule (OXIDIZED_DESIGN_DIVERGENCES #1335) holds inside `{bibtex@bibliography}` only.
#[test]
fn bib_field_shapes_in_a_biber_bbl_keep_their_errors() {
  convert_and_post_contrib_expecting("tests/cluster_regressions/bib_field_data_biber_bbl.tex", 4);
}

/// A biber entry whose displays hold formulas in a box or an `{array}`, or end in a lone `$`, keeps its year, and the
/// next entry is whole: its `$` are read by count, as `escape_bib_data_specials` pairs them (OD 1625, `BIB_ENTRY`).
#[test]
fn displays_in_a_biber_bbl_leave_the_entry_whole() {
  let source = "tests/cluster_regressions/bib_field_displays_biber_bbl.tex";
  let (xml, _) = cluster::convert_to_xml_contrib_logging_expecting(source, 7);
  for year in 1971..=1977 {
    let date = format!(r#"<bib-date role="publication">{year}</bib-date>"#);
    assert_eq!(xml.matches(&date).count(), 1, "{xml}");
  }
}

/// The bibliography a `.bib` becomes is the list the document's BibTeX style makes: `tools/perfect_kernel/repros/index-bib/
/// bst_*.tex`, each with the list and the citations pdflatex and bibtex print in its header (`% list:`, `% cites:`).
/// Where BibTeX makes no list, one Warning and our own list. A biblatex document's list is biber's: `blx_*.tex`, whose
/// `% html:` rows say what label and title each entry has. Tests share the files by their first letters, to run side by
/// side. OXIDIZED_DESIGN_DIVERGENCES #116, #1590.
fn lists_follow_their_style(initials: std::ops::RangeInclusive<char>) {
  // (harvard.sty has no binding; multibib's citations, and a `.bib`'s refsections, share one list unit)
  const OPEN: [&str; 3] = [
    "bst_harvard_package",
    "bst_multibib_two_styles",
    "blx_two_refsections",
  ];
  // (about an entry's text, in `perfect_kernel_batch78i`)
  const NO_LIST: [&str; 1] = ["bst_declared_biblatex_field_is_printed"];
  let dir = "../tools/perfect_kernel/repros/index-bib";
  let mut names: Vec<String> = std::fs::read_dir(dir)
    .expect("the repros")
    .filter_map(|file| file.ok()?.file_name().into_string().ok())
    .filter_map(|file| file.strip_suffix(".tex").map(str::to_string))
    .filter(|name| {
      let initial = name
        .strip_prefix("bst_")
        .or_else(|| name.strip_prefix("blx_"))
        .and_then(|rest| rest.chars().next());
      initial.is_some_and(|c| initials.contains(&c.to_ascii_lowercase()))
        && !OPEN.contains(&name.as_str())
        && !NO_LIST.contains(&name.as_str())
    })
    .collect();
  names.sort();
  let mut failures = Vec::new();
  for name in names {
    let path = format!("{dir}/{name}.tex");
    let source = String::from_utf8_lossy(&std::fs::read(&path).expect("a repro")).into_owned();
    let header = |field: &str| {
      let line = source.lines().find_map(|line| line.strip_prefix(field));
      line.map(|value| value.trim().to_string())
    };
    let biblatex = name.starts_with("blx_");
    let (list, cites) = (header("% list:"), header("% cites:"));
    // (other `blx_` files are about a style's own code)
    if biblatex && list.is_none() {
      continue;
    }
    let (Some(list), true) = (list, biblatex || cites.is_some()) else {
      failures.push(format!("{name}: no `% list:` and `% cites:` lines"));
      continue;
    };
    let cites = cites.unwrap_or_default();
    let requires = header("% requires:").unwrap_or_default();
    let mut requires: Vec<&str> = requires.split_whitespace().collect();
    requires.extend(biblatex.then_some("biblatex.def"));
    if !Requirements::packages(&requires).check(&name) {
      continue;
    }
    let (xml, log) = convert_and_post_contrib_logging(&path);
    let keys = bibliography_keys(&xml).concat().join(" ");
    let warnings = latexml::util::test::warning_count(&log);
    let entries: Vec<String> = latexml::util::test::xml_elements(&xml, "bibitem", &[])
      .iter()
      .map(|entry| {
        let label = latexml::util::test::xml_elements(entry, "tag", &["role=\"refnum\""]);
        let label = label
          .first()
          .map(|tag| latexml::util::test::markup_text(tag));
        format!(
          "[{}] {}",
          label.unwrap_or_default(),
          latexml::util::test::markup_text(entry)
        )
      })
      .collect();
    // `% html: item K `text``
    let holds = |row: &str| {
      let mut row = row.split('`');
      let place: usize = row.next()?.trim().parse().ok()?;
      Some(entries.get(place - 1)?.contains(row.next()?))
    };
    let rows = source
      .lines()
      .filter_map(|line| line.strip_prefix("% html: item "));
    let wrong: Vec<&str> = rows.filter(|row| holds(row) != Some(true)).collect();
    if !wrong.is_empty() {
      failures.push(format!("{name}: {wrong:?} in {entries:#?}"));
    }
    if list.starts_with("(none") {
      if warnings != 1 || keys.is_empty() || log.contains("Fatal:") || log.contains("Error:") {
        failures.push(format!("{name}: {warnings} warnings, list {keys}\n{log}"));
      }
      continue;
    }
    let text = page_text(&xml);
    // (a cited key without an entry is "?" in TeX, its name here)
    let missing = cites.contains('?');
    // (no two works of a biblatex list share an author and year)
    let labels = latexml::util::test::xml_elements(&xml, "tag", &["class=\"ltx_bib_author-year\""]);
    let mut labels: Vec<_> = labels
      .iter()
      .map(|tag| latexml::util::test::markup_text(tag))
      .collect();
    let count = labels.len();
    labels.sort();
    labels.dedup();
    if biblatex && labels.len() < count {
      failures.push(format!("{name}: {count} works under the labels {labels:?}"));
    }
    if keys != list || !(missing || text.contains(&cites)) || !(missing || warnings == 0) {
      failures.push(format!(
        "{name}: list {keys}, not {list}; text {text}, not {cites}; {warnings} warnings\n{log}"
      ));
    }
  }
  assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// biber warns of a `crossref` that names no entry of the files, and lists the entry.
#[test]
fn biblatex_crossref_to_no_entry_warns() {
  let (xml, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/biblatex_crossref_to_no_entry.tex");
  let warnings: Vec<&str> = log.lines().filter(|l| l.contains("Warning:")).collect();
  assert_eq!(warnings.len(), 1, "{warnings:#?}");
  assert!(
    warnings[0].contains("The crossref 'nokey' of the entry 'w' is no entry: ignored"),
    "{warnings:#?}"
  );
  assert_eq!(bibliography_keys(&xml).concat(), ["u", "v", "w"]);
}

/// biblatex decides how it cites, whatever a class's binding made natbib say before (2604.27106).
#[test]
fn biblatex_numeric_after_a_binding_that_loads_natbib() {
  let (xml, log) = convert_and_post_contrib_logging(
    "tests/cluster_regressions/biblatex_numeric_after_natbib_binding.tex",
  );
  // (tcolorbox, which the binding loads, is not read here)
  let warnings = log.lines().filter(|line| line.contains("Warning:"));
  let others: Vec<&str> = warnings
    .filter(|line| !line.contains("missing_file:pgfcore"))
    .collect();
  assert_eq!(others, [] as [&str; 0]);
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(bibliography_keys(&xml).concat(), ["b", "a"]);
  let text = page_text(&xml);
  assert!(text.ends_with("See [1] and [2]."), "{text}");
}

/// natbib with a numeric style has no author and year to take from a `\bibitem{key}`: the citations are numbers, and
/// `\citeauthor`, `\citeyear` and an entry's `crossref` phrase name the work by its `.bib` entry, not by its key or
/// number (natbib prints "(author?)").
#[test]
fn numeric_labels_leave_the_names_to_the_bib() {
  let (xml, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/natbib_numeric_crossref.tex");
  assert_eq!(latexml::util::test::warning_count(&log), 0, "{log}");
  assert_eq!(
    page_text(&xml),
    "A [3], (3), Zed and Bo, 2001, parent [2] and [2]."
  );
  let see: Vec<String> = xml
    .split("<bibblock")
    .filter(|block| block.contains("ltx_bib_crossref"))
    .map(|block| page_text(&format!("<bibblock{block}")))
    .collect();
  assert_eq!(see, ["See Proc Of X, Ed,", "See Proc Of X, Ed,"]);
}

/// The text before the bibliography, its white space single spaces.
fn page_text(xml: &str) -> String {
  let body = xml.split("<bibliography").next().unwrap_or_default();
  let mut text = String::new();
  for piece in body.split('<').skip(1) {
    text.push_str(piece.split_once('>').map_or("", |(_, text)| text));
  }
  text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn lists_follow_their_style_a_to_m() { lists_follow_their_style('a'..='m'); }

#[test]
fn lists_follow_their_style_n() { lists_follow_their_style('n'..='n'); }

#[test]
fn lists_follow_their_style_o_to_z() { lists_follow_their_style('o'..='z'); }

/// The class tokens of a converted and post-processed document, sorted, each once; every one `ltx_`-prefixed and valid
/// (Font Awesome's own `fa`, `fa-<name>` stay).
fn class_tokens(x: &str) -> Vec<String> {
  let valid =
    regex::Regex::new(r"^(ltx_[\p{L}\p{N}_.:-]+|fa[srb]?|fa-[a-z0-9-]+)$").expect("a regex");
  let doc = roxmltree::Document::parse(x).expect("XML");
  let mut tokens: Vec<String> = doc
    .descendants()
    .filter_map(|n| n.attribute("class"))
    .flat_map(str::split_whitespace)
    .map(str::to_string)
    .collect();
  let invalid: Vec<&String> = tokens.iter().filter(|t| !valid.is_match(t)).collect();
  assert!(invalid.is_empty(), "{invalid:?}\n{x}");
  tokens.sort_unstable();
  tokens.dedup();
  tokens
}

/// Every class token the converter makes is `ltx_`-prefixed and one valid token (issues 1687, 1688): link schemes
/// (`ltx_bib_doi`), an entry type `@my+type`, a picture's `\makebox`, the text `\cancel`s, float types named with a
/// space, an icon. The one Warning is the name that is no icon's (`Git Hub`), which gives no token.
#[test]
fn every_class_token_is_prefixed_and_valid() {
  if !check_requirements(&["caption.sty", "float.sty", "cancel.sty"]) {
    return;
  }
  let (x, log) = convert_and_post_contrib_logging("tests/cluster_regressions/class_tokens.tex");
  assert_eq!(warnings(&log), 1, "{log}");
  // (`\cancel` rises, `\bcancel` falls, `\xcancel` both: cancel.sty:10-12, the MathML notation's directions)
  for (word, class) in [
    ("struck", "ltx_cancel_up"),
    ("back", "ltx_cancel_down"),
    ("ex", "ltx_cancel_up ltx_cancel_down"),
  ] {
    let del = format!(r#"<del class="{class}"><text>{word}</text></del>"#);
    assert!(x.contains(&del), "{del}\n{x}");
  }
  assert_eq!(
    class_tokens(&x),
    [
      "fa",
      "fa-github",
      "ltx_bib_article",
      "ltx_bib_author",
      "ltx_bib_cited",
      "ltx_bib_doi",
      "ltx_bib_external",
      "ltx_bib_isbn",
      "ltx_bib_issn",
      "ltx_bib_journal",
      "ltx_bib_lccn",
      "ltx_bib_links",
      "ltx_bib_mr",
      "ltx_bib_mytype",
      "ltx_bib_title",
      "ltx_bib_year",
      "ltx_binding_resource",
      "ltx_cancel_down",
      "ltx_cancel_up",
      "ltx_cite_numeric",
      "ltx_citemacro_cite",
      "ltx_float_MyScheme",
      "ltx_float_SupplementaryFigure",
      "ltx_makebox",
      "ltx_ref_tag",
    ],
    "{x}"
  );
}

/// An IEEE biography, with or without a photo, is a float of class `ltx_float_biography` (Perl's bare `biography`).
#[test]
fn a_biography_float_is_class_ltx_float_biography() {
  if !check_requirements(&["IEEEtran.cls"]) {
    return;
  }
  let (x, log) =
    convert_and_post_contrib_logging("tests/cluster_regressions/class_tokens_biography.tex");
  assert_eq!(warnings(&log), 0, "{log}");
  assert_eq!(
    x.matches(r#"<float class="ltx_float_biography""#).count(),
    2,
    "{x}"
  );
  assert_eq!(
    class_tokens(&x),
    ["ltx_float_biography", "ltx_font_bold"],
    "{x}"
  );
}
