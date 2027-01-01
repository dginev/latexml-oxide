//! `latex_constructs` section 2: C.2 The Structure of the Document
//!
//! Split verbatim from the single `LoadDefinitions!` body (2026-09-03); the
//! definitions run in the original order from `super::load_definitions`.

use super::*;

#[rustfmt::skip]
pub(crate) fn load() -> Result<()> {
  // latex.ltx:14326 `\normalsize` placeholder ("font size command not defined"), before any class.
  Let!("\\lx@kernel@normalsize", "\\normalsize");
  // The text of a float starts at the body size (latex.ltx `\@floatboxreset`, `begin_float`).
  DefMacro!("\\lx@floatbox@reset", "\\reset@font\\normalsize");
  // The next `{table}`/`{figure}` a binding opens is not a LaTeX float: no reset (`reset_float_box`).
  DefPrimitive!("\\lx@float@keepsize", {
    assign_value("lx@float@keepsize", true, Some(Scope::Global));
  });
  // ======================================================================
  // C.2 The Structure of the Document
  // ======================================================================

  //**********************************************************************
  // C.2. The Structure of the Document
  //**********************************************************************
  //   prepended files (using filecontents environment)
  //   preamble (starting with \documentclass)
  //   \begin{document}
  //    text
  //   \end{document}

  // Perl: PushValue('@at@begin@document', $_[1]->unlist)
  // latex.ltx:18901 `\DeclareRobustCommand\AtBeginDocument{\AddToHook
  // {begindocument}}` (and `\AtEndDocument` = `\AddToHook{enddocument}`):
  // the TeX-level macro IS the L3 hook under the current default label, so
  // `\RemoveFromHook{begindocument}[l3doc]` (source2edoc.cls:12) can cancel
  // l3doc.cls:511's `\AtBeginDocument{\MakeShortVerb\"}`. Perl
  // (latex_constructs.pool.ltxml:296-297, 93f875a6) keeps a private
  // `@at@begin@document` store that ignores the label and that
  // `\RemoveFromHook` never sees, so the shortverb stayed live and
  // `"` scanned across ltoutenc.dtx's macrocode blocks (base/source2e, 30
  // errors; SHARED, pdflatex clean). With the hook system loaded, route
  // through `\AddToHook` (honouring an explicit `[label]`); the private
  // store stays the fallback for the format-less path and for the Rust
  // bindings' `AtBeginDocument()` helper (prelude.rs:28), which fires just
  // before the L3 `begindocument` hook (below).
  // Guard: `perfect_kernel_batch56::atbegindocument_joins_the_l3_begindocument_hook`.
  DefMacro!("\\AtBeginDocument[]{}", sub[(label, rules)] {
    at_document_hook("begindocument", "@at@begin@document", label, rules)
  });
  DefMacro!("\\AtEndDocument[]{}", sub[(label, rules)] {
    at_document_hook("enddocument", "@at@end@document", label, rules)
  });

  // Like  "<ltx:document xml:id='#id'>#body</ltx:document>",
  // But more complicated due to id, at begin/end document and so forth.
  // AND, lower-level so that we can cope with common errors at document end.
  DefConstructor!(T_CS!("\\begin{document}"), None, sub[document, _args, props] {
    // Perl `ToString($props{id})`: the expanded `\thedocument@ID` (after_digest), a token list.
    let id = props.get("id").map(|id| id.to_string()).unwrap_or_default();
    // Already (auto) created?
    match document.findnode("/ltx:document", None) { Some(mut docel) => {
      if !id.is_empty() {
        document.set_attribute(&mut docel, "xml:id", &id)?;
      }
      // The document was opened by the PREAMBLE: whatever it holds now was built
      // before `\begin{document}` — an undefined command's `<ERROR>` and its
      // argument text, a mis-emulated engine primitive's parameters. LaTeX forbids
      // typesetting there (`\@nodocument`, latex.ltx `\everypar` in the preamble:
      // "Missing \begin{document}"), so none of it is body. Mark it for the
      // frontmatter placement pass, which moves it below the frontmatter and never
      // reads it as a cover (OXIDIZED_DESIGN #262).
      // Its open paragraph stays open: `\begin{document}` issues no `\par`, so
      // the first body words continue it, as in TeX.
      mark_preamble_residue(&docel);
    } _ => {
      let props = string_map!("xml:id" => id.as_str());
      document.open_element("ltx:document", Some(props), None)?;
    }}
  },
  after_digest => sub[whatsit] {
    // (a document without a class declaration: the locks hold from its body on, OXIDIZED_DESIGN_DIVERGENCES #1195)
    locks_take_hold();
    // Perl: beginMode('internal_vertical', 1) — noframe=1
    // Begin internal_vertical mode WITHOUT pushing a stack frame, keeping level=0
    begin_mode_opt("internal_vertical", true)?;
    // we need to re-bind in order to nest calls to the binding macro machinery
    // (`\@currenvline` too, as latex.ltx:15351 `\begin` sets it before `\document`)
    set_currenvir(TokenizeInternal!("document"))?;
    assign_value("current_environment", "document", None);
    let expanded_id = Expand!(T_CS!("\\thedocument@ID"));
    whatsit.set_property("id", expanded_id);
    Let!("\\@nodocument", "\\relax", Scope::Global);
    // A misplaced alignment command in the preamble starts no cascade in the body (OXIDIZED_DESIGN_DIVERGENCES #540).
    crate::tex_tables::end_misplaced_alignment_cascade();
    // latex.ltx `\document` (:9491-9494): the `.aux` is opened under the job's name and starts with `\relax`, so a
    // class `\enddocument` that `\input`s `\jobname.aux` (jpsj3.cls:90-96, bio.cls, lamuphys.sty:1240-1247,
    // caosp.sty:916) finds it. Perl's `\begin{document}` opens none; its only open, `latex_base`'s
    // `\openout\@mainaux\jobname.aux` (latex_base.pool.ltxml:722), runs when LaTeX.pool loads: at `\documentclass`
    // without a preload, after `\jobname` (Core.pm:152), so plain Perl finds the `.aux`; with the format preloaded
    // (`ar5iv.sty`) at state initialization (Core.pm:143), before `\jobname`. Ours (latex_base.rs:743) ran at that early
    // point or, under a dump, at the dump's build, whose streams the dump does not keep, and the `.aux` was missing:
    // `Error:missing_file:<jobname>.aux` (witnesses 2605.24927, 2605.04825, 2605.28673, 2605.20125, cond-mat9607109, astro-ph9805185).
    // Repro loader/jobname_aux_exists_after_begin_document. Opened whatever `\if@filesw` says, as Perl's: under
    // `\nofiles` (sect11.rs) the labels written to it are still read back in the single pass (astro-ph0207376).
    TeX!(r"\immediate\openout\@mainaux\jobname.aux \immediate\write\@mainaux{\relax}");
    // Clear \everypar at document start (Perl `AssignRegister('\everypar', Tokens(), 'global')`,
    // latex_constructs.pool L319) through its current meaning, as latex.ltx:9498 `\everypar{}`
    // does. A package that re-pointed `\everypar` in the preamble at a register chained from the
    // kernel's (arabicore.sty:123-128, babel's rlbabel.def:121-125) has that register emptied and
    // its chain kept; one that redefined it as a macro (rlbicig.sty:62-64, witness: montex manual)
    // has the macro run, so its own prefix stays, as in pdflatex — Perl's by-name assignment warned
    // "not a register" (KNOWN_PERL_ERRORS #415). The register the paragraph hook runs is
    // `\lx@para@everypar` (stomach.rs `pending_everypar`).
    // A `\let` to a register of another type takes the digest path, which reports what TeX reports.
    // No corpus witness yet for the preamble chain; the macro shape is the montex manual's.
    let mut boxes = Vec::new();
    if lookup_register_definition(&T_CS!("\\everypar"))
      .is_some_and(|register| matches!(register.register_type, RegisterType::Tokens))
    {
      assign_register("\\everypar", RegisterValue::Tokens(Tokens!()), Some(Scope::Global), Vec::new())?;
    } else {
      boxes.push(digest(Tokens!(T_CS!("\\everypar"), T_BEGIN!(), T_END!()))?);
    }
    // latex.ltx:9497 `\normalsize` (beside :9498's `\everypar{}`): the body starts at the class's
    // body size and its leading — a preamble `\setlength{\baselineskip}{1.5cm}` does not reach the
    // body (witness 2605.29990). Only a class's `\normalsize`: one that defines none (amsppt) leaves
    // latex.ltx:14326's error placeholder, kept as `\lx@kernel@normalsize`. Perl's
    // `\begin{document}` runs no size command. Guard
    // `perfect_kernel_batch58::size_switches_set_the_leading`.
    if lookup_bool("inPreamble")
      && !x_equals(&T_CS!("\\normalsize"), &T_CS!("\\lx@kernel@normalsize"))
    {
      settle_body_size_of_copy()?;
      digest(Tokens!(T_CS!("\\normalsize")))?;
      // The body size is whatever `\normalsize` gives here, by LaTeX's definition: the nominal size
      // output sizes are measured against (as `\lx@nominal@fontsize` records it for a
      // `\@setfontsize\normalsize`), so a `\renewcommand\normalsize{\fontsize{11}{13}\selectfont}` does
      // not wrap the body in `fontsize="110%"`.
      let body = Expand!(T_CS!("\\f@size")).to_string().trim().parse::<f64>().ok().filter(|p| *p > 0.0);
      if let Some(points) = body {
        AssignValue!("NOMINAL_FONT_SIZE", Float(points));
      }
      // The points an em-sized picture's root em stands for, from the class as the body starts
      // (OXIDIZED_DESIGN_DIVERGENCES #1300), and the body's `\f@size` there.
      freeze_root_em_points(body);
    }
    // latex.ltx:9479-9485: `\columnwidth\textwidth`, halved less `\columnsep` under `\if@twocolumn`, then `\hsize` and
    // `\linewidth` the column (`set_column_registers`). Perl (#2798, latex_constructs.pool.ltxml:320-323) keeps the
    // text width, undoing article.cls.ltxml:32-33's halving: every two-column page's line was 345pt where pdflatex's
    // is 229.5pt (article), 252pt (IEEEtran), 244pt (mnras). OXIDIZED_DESIGN_DIVERGENCES #1329; guards
    // `perfect_kernel_batchtwocolpage`. Witnesses 1506.02515, 2112.06692, 2602.19673 ("Dimension too large").
    // (its hooks' `\twocolumn`/`\onecolumn` set them again: `set_document_column_registers`)
    note_preamble_errors();
    set_document_column_registers()?;
    // latex.ltx:9477-9478 `\@colht\textheight \@colroom\textheight \vsize\textheight`; the format's `\vsize = 1000pt`
    // (:22065) stays the preamble's (Perl keeps it in the body too, KNOWN_PERL_ERRORS #1401).
    if let Some(textheight) = lookup_register("\\textheight", Vec::new())? {
      assign_register("\\@colht", textheight.clone(), None, Vec::new())?;
      assign_register("\\@colroom", textheight.clone(), None, Vec::new())?;
      assign_register("\\vsize", textheight, None, Vec::new())?;
    }
    // Rust-only divergence (OXIDIZED_DESIGN "Frontmatter / locked-macro protection
    // at begin-document"; reproducer docs/reproducers/frontmatter_maketitle_double.tex):
    // digest the begin-document hook lists (\AtBeginDocument via @at@begin@document,
    // and @document@preamble@atend) with the state RE-LOCKED.
    //
    // These hooks carry RAW document/package TeX. A constructor's after-digest runs
    // state-UNLOCKED (execute_after_digest, definition.rs) so bindings can rebind/load
    // within their own before/after methods — but that unlock leaks into this nested
    // raw-TeX digest, letting a raw `\def`/`\let` of a binding-LOCKED macro (e.g.
    // `\AtBeginDocument{\def\maketitle{...}}`) silently win. LaTeXML deliberately owns
    // `\maketitle` (locked) so that `\title`/`\author` produce SEMANTIC frontmatter and
    // the class's visual `\@maketitle` reconstruction is suppressed; when a class's raw
    // redefinition slips the lock, the title is emitted twice (once semantic, once
    // visual). Perl shares this bug on an inline `\AtBeginDocument` (both engines double
    // vs pdflatex's single); it only escapes on acl.sty because its lock incidentally
    // holds for a raw-loaded `.sty`. Re-locking here enforces the intended rule — a
    // binding-locked macro is never redefined from the raw TeX layer — generally, for
    // every begin-document hook, so LaTeXML's own `\maketitle` runs and the frontmatter
    // is emitted exactly once (matching Perl's acl output, incl. `ltx_authors_1line`,
    // and surpassing Perl on the inline case). Scope is narrow: only these two nested
    // hook digests, not the general before/after-digest unlock.
    // Leave the preamble (`inPreamble=0`) only AFTER the begindocument hooks below —
    // the pre-#2846 latex.ltx placement (`\@preamblecmds` disables the \@onlypreamble
    // commands at L9522, AFTER firing the begindocument hook at L9512). So
    // `\RequirePackage`/`\usepackage` deferred to \AtBeginDocument runs while still
    // `inPreamble=1` and stays legal. Paragraph-breaking inside \AtBeginDocument
    // (upstream #2754) does NOT depend on this timing: `\par` (tex_paragraph.rs) closes
    // a paragraph whenever one is being built in the `document` environment — the hooks
    // run with `current_environment=document` — so a blank line after some
    // \AtBeginDocument text (horizontal mode) breaks a paragraph even while
    // `inPreamble=1`. That makes upstream #2846's early clear — and the
    // `inBeginDocumentHook` guard-decouple it forced (#2848) — unnecessary; one flag,
    // one transition. Ground truth: pdflatex
    // AND same-host Perl accept both a paragraph-splitting and a `\RequirePackage`-
    // loading \AtBeginDocument (reproducers atbegindocument_requirepackage.tex + the
    // #2754 book example; corpus witnesses arXiv:2605.00022 / 2605.00119).
    // KNOWN_PERL_ERRORS #43.
    // `\document` is `\@onlypreamble` and its hooks are `\UseOneTimeHook`s
    // (latex.ltx:9512/9537): a SECOND `\begin{document}` — ltnews.tex:236/296
    // and l3news.tex:109/177 `\renewenvironment{document}` then `\input` each
    // issue file with its own `\begin{document}` — fires nothing. Re-firing
    // ran csquotes' end-preamble block twice, whose hooks it `\undef`s after
    // use (csquotes.sty:2434-2446 `\csq@hook@nomultilang`/`@hyperref`; Perl
    // pool:304-335 re-fires too). Guard:
    // `perfect_kernel_batch54::second_begin_document_fires_no_hooks`.
    let first_begin = lookup_bool("inPreamble");
    // latex.ltx:9537 `\@onlypreamble\document`: a second `\begin{document}` meets `\@notprerr` (OD #226).
    if !first_begin {
      boxes.push(digest(Tokens!(T_CS!("\\@notprerr")))?);
    }
    if first_begin
      && let Some(ops) = lookup_tokens("@document@preamble@atend") {
      boxes.push(digest_relocked(ops)?);
    }
    // Fire the L3 hook system for begindocument/before, then begindocument.
    // Modern LaTeX (with expl3) fires these in order at \begin{document}:
    //   1. \hook_use_once:n {begindocument/before}  — pre-init hook, STILL preamble
    //   2. @at@begin@document + \hook_use_once:n {begindocument}  — \AtBeginDocument,
    //      STILL preamble (latex.ltx disables \@onlypreamble only afterwards)
    //   3. leave the preamble  (inPreamble=0, AFTER the hooks — see below)
    // begindocument/before therefore fires while inPreamble=1: it carries
    // last-minute preamble setup (deferred `\RequirePackage`, translations.sty's
    // language initialiser) that must precede leaving the preamble — firing it
    // after inPreamble=0 wrongly rejects a deferred `\RequirePackage`.
    // Driver for begindocument/before: translations.sty L73-85 wraps its
    //   `\def\@trnslt@current@language{\languagename}` initialiser in
    //   `\AddToHook{begindocument/before}{…}`. Without this dispatch the
    //   .trsl dictionary loads (queued via `\AtBeginDocument`) inside the
    //   subsequent begindocument firing reference an undefined CS.
    // Witnesses: stage-2/3 of 100k warning corpus (2603.25051, 2604.07448).
    //
    // NOTE: this is a Rust-only deviation from Perl (Perl does not fire a
    // begindocument hook dispatch), but it's load-bearing because our raw
    // expl3-code.tex load path *does* define `\hook_use_once:n` and enqueues
    // real hook code against it. Keep until the kernel-parity direction
    // either (a) stops loading raw expl3-code.tex, or (b) ports l3hooks
    // natively with storage. See SYNC_STATUS.md "l3hooks parity".
    // Hook code runs RE-LOCKED like the sibling lists above: Perl runs every
    // begin-document hook under `$UNLOCKED=0` (State.pm:502-514 ignores a
    // redefinition of a `:locked` cs) and never fires the L3 hook at all, so a
    // binding-locked kernel macro must not be replaceable from here —
    // polyglossia.sty:1442-1456 `\cs_set:Npn \@caption #1 [#2] #3` in the
    // `begindocument` hook overrode our locked `\@caption` and its `[`-scan
    // overshot every figure (beamerdarkthemes guide, 101 caption errors).
    if first_begin && lookup_definition(&T_CS!("\\hook_use_once:n"))?.is_some() {
      boxes.push(digest_relocked(hook_use_once_tokens("begindocument/before"))?);
    }
    // latex.ltx `\document` L9471: `\@kernel@after@begindocument@before`, whose
    // `\reinstall@nfss@defs` (:12513-12514) makes the shape switches
    // `\protected` for the body (latex_constructs_rust_only.rs).
    // Its first step (:9532-9535): `env/document/begin` has run, its code `\let` to `\@empty` (in lthooks' document
    // mode a later `\UseHook` of it runs nothing).
    if first_begin && is_defined_token(&T_CS!("\\__hook env/document/begin")) {
      Let!("\\__hook env/document/begin", "\\@empty", Scope::Global);
    }
    if first_begin && lookup_definition(&T_CS!("\\reinstall@nfss@defs"))?.is_some() {
      boxes.push(digest_relocked(Tokens!(T_CS!("\\reinstall@nfss@defs")))?);
    }
    // The hook's other half (latex.ltx:12513-12514), `\init@series@setup` (:13902-13920): `\reset@font`, then
    // `\mdseries` and `\let\seriesdefault\f@series` while `\seriesdefault` is the kernel's. A font switch of the
    // preamble or the class body (`\itshape\bfseries`, a class's `\usefont`) does not reach the body: pdflatex
    // sets it upright medium in the document's `\familydefault` (`\reset@font` is `\normalfont`, sect13.rs; a
    // `\renewcommand\familydefault{\sfdefault}` body is sans). Perl runs neither half (its body kept the preamble's
    // font, `<text font="bold italic">`). OXIDIZED_DESIGN_DIVERGENCES #315 addendum, #779; guards
    // `perfect_kernel_batch77u::{preamble_font_switch_does_not_reach_the_body,
    // class_body_font_does_not_reach_the_body, family_default_survives_a_preamble_switch}`.
    if first_begin && lookup_definition(&T_CS!("\\init@series@setup"))?.is_some() {
      boxes.push(digest_relocked(Tokens!(T_CS!("\\init@series@setup")))?);
    }
    // latex.ltx `\document` L9472: right after begindocument/before, the
    // kernel loads the expl3 BACKEND — `\@expl@sys@load@backend@@` →
    // `\sys_load_backend:n {}` unless one was chosen — raw-inputting
    // `l3backend-<driver>.def`, which defines the `\__color_backend_*` /
    // `\__pdf_backend_*` function families that l3color / l3pdf / raw
    // package code call at runtime. The embedded dump cannot carry these:
    // backend selection is a job-start decision (exactly why the kernel
    // defers it to `\document`), so without this firing every dump-mode
    // conversion left them undefined (witnesses: prettytok / spath3 manuals,
    // `Error:undefined:\__color_backend_reset:`; TL doc corpus 2026-08-31).
    //
    // The kernel's `\@expl@sys@load@backend@@` (expl3.ltx:130-134) is
    // `\str_if_exist:NF \c_sys_backend_str { \sys_load_backend:n {} }`;
    // `\lx@sys@load@backend` (latex_constructs_rust_only.rs) is that guard
    // with the DVI case named: in our default `\pdfoutput=0` state a
    // `\documentclass[pdftex]` option maps to `pdfmode` (expl3-code.tex:8352)
    // and `\__sys_load_backend_check:N` (:7992) rejects it with a counted
    // "inconsistent … using 'dvips'" (elpres, scidoc), so DVI names `dvips`
    // outright; a document that set `\pdfoutput=1` (commath, isorot, thinsp,
    // webguide, quantum-bibliographystyle-demo) gets the blank auto-select
    // (pdftex), and one whose preamble already loaded a backend
    // (quantum-template) is left alone. All RUST-ONLY: Perl never fires the
    // loader. Guards: `perfect_kernel_batch56::{backend_load_names_the_dvi_backend,
    // backend_load_follows_pdfoutput_and_prior_choice}`.
    // Both pick pdftex under `\pdfoutput>0`, dvips otherwise. With no TeX tree (the embedded dump) that `.def` is
    // missing: skip an unchosen backend's load, as expl3_sty.rs does its raw load (row NOTEX-L3BACKEND; guard
    // `perfect_kernel_batchrelwf0::notex_dump_skips_the_backend_load`).
    let backend_load_may_run = || -> Result<bool> {
      if is_defined_token(&T_CS!("\\c_sys_backend_str")) {
        return Ok(true);
      }
      let pdf = lookup_register("\\pdfoutput", Vec::new())?.is_some_and(|v| Number::from(&v).value_of() > 0);
      let def = if pdf { "l3backend-pdftex.def" } else { "l3backend-dvips.def" };
      let found = find_file(def, None).is_some();
      if !found {
        Info!("missing_file", def, "no TeX tree holds it; the expl3 backend is not loaded");
      }
      Ok(found)
    };
    if first_begin && lookup_definition(&T_CS!("\\lx@sys@load@backend"))?.is_some() {
      if backend_load_may_run()? {
        boxes.push(digest(Tokens!(T_CS!("\\lx@sys@load@backend")))?);
      }
    } else if first_begin
      && lookup_definition(&T_CS!("\\@expl@sys@load@backend@@"))?.is_some()
      && backend_load_may_run()?
    {
      boxes.push(digest(Tokens!(T_CS!("\\@expl@sys@load@backend@@")))?);
    }
    // latex.ltx:9489 reads the `.aux` file here, after `begindocument/before` and before the `begindocument` hook.
    if first_begin {
      sect11::sample_bibcite_at_aux_read();
    }
    // latex.ltx:9511 `\@kernel@before@begindocument` (since 2020-10, :1076-1081), before the `begindocument` hook; its
    // sibling after it, below.
    if first_begin && lookup_definition(&T_CS!("\\@kernel@before@begindocument"))?.is_some() {
      boxes.push(digest_relocked(Tokens!(T_CS!("\\@kernel@before@begindocument")))?);
    }
    // @at@begin@document (\AtBeginDocument) + the begindocument hook. `inPreamble`
    // is STILL 1 here (we leave the preamble only after this block), so a deferred
    // `\RequirePackage`/`\usepackage` remains legal (corpus witnesses
    // arXiv:2605.00022 / 2605.00119: inconsolata.sty →
    // `\AtBeginDocument{...\usepackage{upquote}}` → upquote.sty's `\RequirePackage
    // {textcomp}`). A blank line here still splits paragraphs (fixes #2754): the hooks
    // run inside the `document` environment, so `\par` is active (only the RAW preamble,
    // where `document` is not yet on the env stack, no-ops it) regardless of
    // `inPreamble` (tex_paragraph.rs).
    // Raw `#`-bearing `\AtBeginDocument` chunks (see `at_document_hook`) run
    // first — before the L3 hook that holds the later, `#`-free raw chunks.
    // (what the hooks below define is a class default for the unclaimed-text net, frontmatter_stores.rs
    // `note_document_hooks`)
    if first_begin {
      crate::frontmatter_stores::note_document_hooks(true);
    }
    if first_begin && let Some(ops) = lookup_tokens("@at@begin@document@rawparam") {
      boxes.push(digest_relocked(ops)?);
    }
    // Order: the L3 `begindocument` hook (raw packages' `\AtBeginDocument`,
    // routed there since batch 56i) fires FIRST, then the bindings' private
    // `@at@begin@document` store — bindings outrank raw: cleveref_sty.rs
    // defers `\let\label\lx@cleverref@label` here, and the raw cleveref.sty:66
    // hook's `\def\label{\@ifnextchar[\label@optarg\label@noarg}` must not
    // shadow it (its `\cref@override@label@type` `[#1][#2]` scan ran to EOF:
    // crossreftools_driver, test-autonum fatal; RUST-ONLY, Perl has no raw
    // cleveref). Guard: `perfect_kernel_batch56::binding_begin_document_code_outranks_raw_hook`.
    if first_begin && lookup_definition(&T_CS!("\\hook_use_once:n"))?.is_some() {
      boxes.push(digest_relocked(hook_use_once_tokens("begindocument"))?);
    }
    if first_begin && let Some(ops) = lookup_tokens("@at@begin@document") {
      boxes.push(digest_relocked(ops)?);
    }
    // latex.ltx:9513 `\@kernel@after@begindocument`: its `\__hook_cmd_begindocument_code:` (:6865-6873) applies the
    // preamble's `cmd/<name>/<hook>` hooks (a binding's are counted, `\__hook_patch_command:Nnn`) and patches later
    // ones at once. Witnesses 2602.09577, 2510.06714, 2411.13565, 2511.21986, 2603.08400.
    if first_begin && lookup_definition(&T_CS!("\\@kernel@after@begindocument"))?.is_some() {
      boxes.push(digest_relocked(Tokens!(T_CS!("\\@kernel@after@begindocument")))?);
    }
    // The begin-document hooks have run (their tests of `\chapter` got TeX's answer): a `\chapter` the class left
    // undefined reads LaTeXML's chapter from here, with one Warning (OXIDIZED_DESIGN #734).
    if first_begin {
      sect01::supply_chapter_fallback();
    }
    // Leave the preamble now — AFTER the begindocument hooks (the `\@preamblecmds`
    // point, latex.ltx L9522). This single transition both (a) disables the
    // \@onlypreamble commands (`disable_preamble_commands`: pdflatex's Error for a body-level
    // `\usepackage`, `\documentclass`, a second `\begin{document}`, …), and (b) restores the
    // pre-#2846 placement — `\AtBeginDocument` above ran while still `inPreamble=1`.
    // `\par` paragraph-breaking is governed by mode + the `document` env, not this flag.
    assign_value("inPreamble", false, None);
    disable_preamble_commands()?;
    // latex.ltx:9521-9522: the `\@preamblecmds` walk leaves `\@preamblecmds`
    // itself `\let` to `\@notprerr` (it is `\@onlypreamble`, latex.ltx:1228; listed only by the dump's list).
    // Raw code probes exactly that (lppl.tex:44) to detect a running document;
    // see `\@notprerr` in sect05.rs.
    binding::preamble_commands::disable_preamble_command(&T_CS!("\\@preamblecmds"));
    // latex.ltx:9525 `\UseOneTimeHook{begindocument/end}` — AFTER the
    // preamble is left. jwjournal.cls:643-650 wraps the whole body in a `+b`
    // environment from this hook (and closes it from `enddocument`); without
    // it the markdown body typeset raw (`##` reaching the stomach, 4 docs).
    // Guard: `perfect_kernel_batch54::begindocument_end_and_enddocument_hooks_fire`.
    // UNREAD onto the main stream rather than digest in a string mouth: a
    // `+b` environment opened from this hook must read its body from the
    // document file, not from the hook's own (empty) mouth.
    // Collected with the other inline hook below and unread once, in order.
    let mut inline_hooks: Vec<Token> = Vec::new();
    if first_begin && lookup_definition(&T_CS!("\\hook_use_once:n"))?.is_some() {
      inline_hooks.extend(hook_use_once_tokens("begindocument/end").unlist());
    }
    // Preamble cleanup: force `\ExplSyntaxOff` if `_` is still LETTER at
    // document start. LaTeX restores expl3 syntax per file (the kernel's
    // `\@expl@push@filename@@`/`\@expl@pop@filename@@`), so a package's
    // unmatched `\ExplSyntaxOn` never reaches the document; packages like
    // mhchem.sty end with one (its tail, "legacy" block), and this cleanup
    // restores the catcodes before the document body where ours did not.
    // Without this, `\sum_{...}` tokenizes as the CS `\sum_` (letter `_`)
    // rather than `\sum` + `_` + `{...}`.
    if lookup_catcode('_') == Some(Catcode::LETTER)
      && lookup_definition(&T_CS!("\\ExplSyntaxOff"))?.is_some()
    {
      boxes.push(digest(Tokens!(T_CS!("\\ExplSyntaxOff")))?);
    }
    // Fire babel language activation AFTER all hooks (including babel's own
    // \selectlanguage call). This runs even if babel's hook code has errors.
    // Use T_CS! directly since @ is OTHER catcode at \begin{document} time.
    if lookup_definition(&T_CS!("\\lx@babel@activate@mainlang"))?.is_some() {
      boxes.push(digest(Tokens!(T_CS!("\\lx@babel@activate@mainlang")))?);
    }
    // @document@preamble@afterend (etoolbox `\AfterEndPreamble`) runs after
    // the \@preamblecmds point (both inPreamble=0 and the hook window closed
    // above), so onlyPreamble commands here are already disabled — matching
    // latex.ltx's begindocument/end, which it IS under a 2020+ format
    // (etoolbox.sty:1745) and which the legacy `\@afterendpreamblehook` runs
    // INLINE from `\document` (:1774-1776). Unread with `begindocument/end`,
    // not digested in a string mouth: modernposter.cls opens its
    // document-spanning `tikzpicture[overlay]` here, and a box reader opened
    // in an isolated mouth runs dry before the body ("`\hbox` Attempt to end
    // mode restricted_horizontal", modernposter/demo). Guard:
    // `perfect_kernel_batch56::atenddocument_closer_reaches_the_galley_box`.
    if first_begin
      && let Some(ops) = lookup_tokens("@document@preamble@afterend") {
      inline_hooks.extend(ops.unlist());
    }
    // `begindocument/end` has run: a later `\AfterEndPreamble` runs its code at once (etoolbox_sty.rs).
    if first_begin {
      assign_value("@document@preamble@afterend@done", true, Some(Scope::Global));
    }
    // (what the hooks made, `begindocument/end`'s too, is a class default for the unclaimed-text net: read after them,
    // frontmatter_stores.rs `note_document_hooks`)
    // (and a `\maketitle` a raw class appended to `\document`, which latex.ltx runs at its very end, after
    // `begindocument/end`: its print noted for the title-page check, `\lx@note@title@page`; cup-journal 2207.13252)
    let title_page = first_begin && lookup_bool("lx_title_page_at_begin_document");
    if !inline_hooks.is_empty() {
      if first_begin {
        inline_hooks.push(T_CS!("\\lx@net@document@hooks@done"));
      }
      if title_page {
        inline_hooks.push(T_CS!("\\lx@note@title@page"));
      }
      unread(Tokens::new(inline_hooks));
    } else {
      if first_begin {
        crate::frontmatter_stores::note_document_hooks(false);
      }
      if title_page {
        unread(Tokens!(T_CS!("\\lx@note@title@page")));
      }
    }
    whatsit.set_font(lookup_font().unwrap()); // Start w/ whatever font was last selected.
    leave_horizontal_internal();
    boxes
  });

  // \document is used directly in e.g. expl3.sty. A macro, as latex.ltx:9469's, so an expand-once capture of it
  // (standalone.cls:1072-1077) holds the constructor, not `\document` itself (Perl `Let`, pool:345; OD #232).
  Let!("\\lx@begin@document", "\\begin{document}", Scope::Global);
  DefMacro!("\\document", "\\lx@begin@document", protected => true);
  // The ORIGINAL, for `\begin{document}`'s user-redefinition test
  // (sect01.rs `is_user_document_macro`): a binding may later redefine the
  // `\begin{document}` CS itself (subfiles), so "still the original" cannot
  // be read off that CS.
  Let!("\\lx@orig@document", "\\document", Scope::Global);

  /// `\hook_use_once:n {name}` as explicit tokens: `Tokenize!` runs under the
  /// runtime catcodes, where `:` is OTHER and `/` must stay OTHER inside the
  /// name. latex.ltx runs each document hook with `\UseOneTimeHook` (=
  /// `\hook_use_once:n`, :6729): `begindocument/before` (:9470), `begindocument`
  /// (:9512), `begindocument/end` (:9525), `enddocument` (:15257). Code added to
  /// such a hook once it has run executes at once (lthooks), so an
  /// `\AtBeginDocument` issued from the begin-document hook itself — a package
  /// loaded there, `\AtBeginDocument{\usepackage{underscore}}` — still runs; under
  /// `\hook_use:n` it was appended to a hook never used again, and dropped. Guard:
  /// `perfect_kernel_batch77j::begin_document_code_added_by_the_hook_runs`.
  fn hook_use_once_tokens(name: &str) -> Tokens {
    let mut toks = vec![T_CS!("\\hook_use_once:n"), T_BEGIN!()];
    for c in name.chars() {
      toks.push(if c.is_ascii_alphabetic() {
        T_LETTER!(c.to_string())
      } else {
        T_OTHER!(c.to_string())
      });
    }
    toks.push(T_END!());
    Tokens::new(toks)
  }

  // latex.ltx:15255-15259 `\enddocument`: the end-document hooks run INLINE
  // in the main token stream (`\UseOneTimeHook{enddocument}`, preceded by the
  // legacy `\AtEndDocument` list) and only then `\@checkend{document}` and
  // the final cleanup. They were digested here in an isolated mouth, so a
  // box reader suspended in the galley — modernposter.cls's document-spanning
  // `tikzpicture[overlay]` opened from `\AfterEndPreamble` and closed by
  // `\AtEndDocument{\end{tikzpicture}}`: the pgfpicture `\setbox\hbox\bgroup`
  // and every node box — never received its `\egroup`; its loop ran dry and
  // `end_mode` met pgf's `\begingroup` on top ("`\hbox` Attempt to end mode
  // restricted_horizontal", modernposter/demo 14; Perl 15 — SHARED; pdflatex
  // clean). The opener side already unreads `begindocument/end` (above, the
  // jwjournal `+b` environment); this is the closer side. The hooks are
  // unread once (`lx@enddocument@hooks@fired`), followed by the finalizer.
  // Guard: `perfect_kernel_batch56::atenddocument_closer_reaches_the_galley_box`.
  // …and the expansion ENDS with `\@@end` as latex.ltx:15278's does
  // (`\deadcycles\z@\@@end`): morewrites.sty:550-557's `\AtEndDocument` hook
  // `\__morewrites_close_all_at_end:nw #1#2 \@@end` grabs the rest of
  // `\enddocument` up to that token and re-emits it after closing its
  // streams — without the token the scan ran to the end of the file
  // (cntperchap_example, runcode_troubleshoot: "Missing argument
  // Until:\@@end", sweep 54). Our `\@@end` is the job-end primitive
  // (sect13.rs `end_the_job`), not reached: the finalizer before it flushes the input.
  // Never reaches `\@kernel@after@enddocument@afterlastpage` (latex.ltx:20226-20260, in the
  // dump): it does `\tex_shipout:D\vbox to\textheight{…}` with the
  // "Temporary page!" text (latex.ltx:20261-20269), which the `\shipout`
  // primitive would now emit in place (DIVERGENCES #314).
  // The tail after the hooks has latex.ltx:15258-15277's shape, `\@checkend{document}\clearpage…\begingroup…\endgroup`,
  // the late hooks in their slots: ltxutil.sty:262-282's `\AddToHook{enddocument}{\rvtx@enddocument@patch{}}` grabs
  // `#2\@checkend#3` and then `#2\clearpage#3\endgroup` from it and re-emits them; without the delimiters the scan ran
  // to the end of the file ("Missing argument Until:\@checkend", `Fatal:Mouth:EoF`; revtex/ltxgrid users 2004.09405,
  // 2401.03827, 2502.03242). Guard: `perfect_kernel_batchregfixj::enddocument_hook_scans_the_kernel_tail`.
  // `protected`: an `\edef` keeps it whole, as it kept the inert primitives the expansion had before; expanded there,
  // the tail's `\@checkend` and `\clearpage` ran at edef time (an `\edef` that ran away to the end of the file, a
  // `\let…\enddocument` in it: 1012.2852, `Fatal:Timeout:PushbackLimit`).
  // Guard `perfect_kernel_batchregfixj::enddocument_expanded_in_an_edef_stays_whole`.
  DefMacro!(
    T_CS!("\\end{document}"),
    None,
    r"\lx@end@open@frontmatter\lx@enddocument@hooks\lx@enddocument@tail\@checkend{document}\clearpage\lx@enddocument@late@box\lx@enddocument@late{enddocument/afterlastpage}\begingroup\lx@enddocument@late{enddocument/afteraux}\endgroup\lx@enddocument@late{enddocument/end}\lx@enddocument@late@endbox\lx@finalize@document\@@end",
    protected => true
  );
  // What the tail's `\@checkend` and `\clearpage` (and a scanning hook's re-emitted ones) do in TeX is done here by
  // the finalizer: it reports an environment left open (Perl's Warning, latex_constructs.pool.ltxml:385), and the last
  // page has nothing to ship, so the tail emits no `ltx:pagination`. The late hooks get the real ones back.
  // (`\clearpage`'s `\@doclearpage` errs for a box left on `\@currlist`, latex.ltx:20600-20604: with no output routine,
  // each a document put there with `\@cons`, whose text is lost; row RAWXFLOAT)
  DefMacro!(
    "\\lx@enddocument@tail",
    r"\ifx\@currlist\@empty\else\@latex@error{Float(s) lost}\@ehb\global\let\@currlist\@empty\fi\let\lx@enddocument@checkend\@checkend\let\lx@enddocument@clearpage\clearpage\let\@checkend\@gobble\let\clearpage\relax"
  );
  // A frontmatter body still open at `\end{document}` — an unclosed `\begin{abstract}`, `\abstract{`, or a brace-less
  // `\abstract` no sectioning command ended (`\lx@add@frontmatter@until`, base_utilities.rs) — ends first: its terminal
  // is read before the end-document code, which then runs at the document's level, so the abstract keeps its text as an
  // unclosed `{itemize}` keeps its list (65c; the open environment's Warning stays). Read inside the body, the finalizer
  // closed the document within the abstract's box, which nothing placed: an empty `<document/>` with 0 errors.
  // (none of the document's end runs in a speculative digestion: `gullet::speculative_digestion`)
  DefPrimitive!("\\lx@end@open@frontmatter", {
    if in_speculative_digestion() {
      return Ok(Vec::new());
    }
    if let Some(terminal) = lookup_token("lx@until@terminal")
      && (terminal == T_CS!("\\lx@end@abstract") || terminal == T_CS!("\\lx@end@keywords"))
    {
      // One body per pass, re-read after its terminal, so keywords left open inside an abstract end both (int26
      // review p8); a body its terminal did not end (the same depth again) stops the passes.
      let depth = match lookup_value("lx@until@depth") {
        Some(Stored::Number(n)) => n.0 + 1,
        _ => 0,
      };
      let last = lookup_int("lx_end_open_frontmatter_depth");
      if last != 0 && depth >= last {
        return Ok(Vec::new());
      }
      assign_value("lx_end_open_frontmatter_depth", Stored::Int(depth), Some(Scope::Global));
      // (a body opened as a command that the document's end closes: an abstract may keep only its first paragraph,
      // `lx_abstract_ended_late`, `\lx@add@frontmatter@until`; set per pass, so an environment's is never flagged)
      let late = if begun_environment().is_none() { Stored::from("end") } else { Stored::None };
      assign_value("lx_abstract_ended_late", late, Some(Scope::Global));
      // An environment's body left open is LaTeX's error (latex.ltx `\@checkend`: "\begin{abstract} on input line …
      // ended by \end{document}"; Perl errs too), raised once, for the innermost open environment (`\@currenvir`), on
      // the first pass. A begin code called as a command opens no environment LaTeX checks (`begun_environment`): the
      // brace-less `\abstract`, mn2e's `\keywords{…}` (1004.2791), spconf's `\keywords …` (2309.07195) — no
      // diagnostic in pdflatex; an unbalanced `\abstract{` reports its open group (`until_terminal_inside_group`).
      if last == 0
        && let Some(name) = begun_environment()
      {
        let message = s!("\\begin{{{name}}} ended by \\end{{document}}: the {name} ends here");
        environment_left_open(&name, &message)?;
      }
      // (the body so ended swallowed the main matter: `\lx@add@frontmatter@until` marks its entry, OD #1097)
      assign_value("lx_frontmatter_open_at_end", true, Some(Scope::Global));
      unread(Tokens!(terminal, T_CS!("\\lx@end@open@frontmatter")));
    } else if lookup_bool("lx_abstract_owes_end") {
      // a `\begin{abstract}` a heading ended (`\lx@heading@ends@frontmatter`, sect05.rs) whose `\end{abstract}` never came
      assign_value("lx_abstract_owes_end", false, Some(Scope::Global));
      environment_left_open("abstract", "\\begin{abstract} ended by \\end{document}")?;
    }
  });
  DefPrimitive!("\\lx@enddocument@hooks", sub[_args] {
    if in_speculative_digestion() || lookup_bool("lx@enddocument@hooks@fired") {
      return Ok(Vec::new());
    }
    AssignValue!("lx@enddocument@hooks@fired" => true, Some(Scope::Global));
    let mut toks: Vec<Token> = Vec::new();
    if let Some(ops) = lookup_tokens("@at@end@document") {
      toks.extend(ops.unlist());
    }
    // latex.ltx:15257 `\UseOneTimeHook{enddocument}` (the lthooks slot; the
    // legacy `\AtEndDocument` list above is `@at@end@document`).
    if lookup_definition(&T_CS!("\\hook_use_once:n"))?.is_some() {
      toks.extend(hook_use_once_tokens("enddocument").unlist());
    }
    // Rust-only: a binding's code that must see what every end-document hook did (prelude.rs
    // `after_end_document_hooks`; biblatex's hidden bibliography, built only when no hook printed one).
    if let Some(ops) = lookup_tokens("@after@enddocument@hooks") {
      toks.extend(ops.unlist());
    }
    // Another document of the site may print what this one does not (OXIDIZED_DESIGN_DIVERGENCES #738).
    if lookup_bool("SITE_DOCUMENT") {
      toks.push(T_CS!("\\lx@deferred@print@pending"));
    }
    unread(Tokens::new(toks));
    Ok(Vec::new())
  });
  // latex.ltx:15262-15277 `enddocument/afterlastpage`, `/afteraux`, `/end` run after the last page shipped: what they
  // typeset goes nowhere (pdflatex), so the document's own code (lthooks' top-level slot) runs for its side effects in
  // a box that is dropped. A package's code there keeps the `.aux` and the page model, which LaTeXML has not: acro's
  // property lists (2502.06996, a Fatal), pageslts' numbering check (a false Warning); `enddocument/info` is the
  // kernel's file list and rerun warnings. Once each, as `\lx@enddocument@hooks`.
  DefPrimitive!("\\lx@enddocument@late{}", sub[(hook)] {
    let fired = s!("lx@enddocument@late@fired@{}", hook.to_string());
    if in_speculative_digestion() || lookup_bool(&fired) {
      return Ok(Vec::new());
    }
    assign_value(&fired, true, Some(Scope::Global));
    let toplevel = T_CS!(s!("\\__hook_toplevel {}", hook.to_string()));
    if hook_slot_has_code(&toplevel) {
      if lookup_bool("lx@enddocument@late@open") {
        unread(Tokens!(toplevel));
      } else {
        // (the shared box's opener was dropped by a hook that scanned the tail)
        let mut toks = late_box_open();
        toks.extend([toplevel, T_END!()]);
        unread(Tokens::new(toks));
      }
    }
    Ok(Vec::new())
  });
  // The three slots share ONE dropped box, the tail's `\begingroup…\endgroup` inside it, so their local definitions
  // scope as in TeX's `\enddocument`: `/afterlastpage`'s reach `/afteraux` and `/end`, `/afteraux`'s do not reach `/end`.
  DefPrimitive!("\\lx@enddocument@late@box", {
    if in_speculative_digestion() || lookup_bool("lx@enddocument@late@open") {
      return Ok(Vec::new());
    }
    let has_code = ["enddocument/afterlastpage", "enddocument/afteraux", "enddocument/end"]
      .iter()
      .any(|hook| hook_slot_has_code(&T_CS!(s!("\\__hook_toplevel {hook}"))));
    if has_code {
      assign_value("lx@enddocument@late@open", true, Some(Scope::Global));
      unread(Tokens::new(late_box_open()));
    }
  });
  DefPrimitive!("\\lx@enddocument@late@endbox", {
    if lookup_bool("lx@enddocument@late@open") {
      assign_value("lx@enddocument@late@open", false, Some(Scope::Global));
      unread(Tokens!(T_END!()));
    }
  });

  // The `\@checkend{document}` + `final_cleanup` half of `\enddocument`:
  // abandon open groups (tex.web §1335), end the document's mode, close
  // `ltx:document`.
  DefConstructor!(T_CS!("\\lx@finalize@document"), None, sub[document,_args,_props] {
      // Idempotent: an `\end{document}` digested inside a deferred body (the
      // unbalanced `\abstract{…` of OXIDIZED_DESIGN #207) is replayed when
      // that body is inserted; the document is closed once.
      if lookup_bool("lx@document@closed") {
        return Ok(());
      }
      AssignValue!("lx@document@closed" => true, Some(Scope::Global));
      // #246/#247 position markers never reach the output (the core finalize
      // sweeps stragglers too).
      remove_frontmatter_marks(document);
      // A cover beside a printed title block that does not print it all stands for no title (first: its class's
      // `\title` print then goes, below).
      settle_covers_beside_the_title(document)?;
      // A class's `\title` print on a cover stays only beside a top-level `ltx:titlepage` (OXIDIZED_DESIGN #629).
      settle_cover_title_ink(document)?;
      // A field print no placement settled keeps its ink (`\lx@field@mark`, OXIDIZED_DESIGN #715).
      settle_field_marks(document);
      // When groups or environments were abandoned (before_digest below),
      // this whatsit may sit inside the innermost one's body, built before the
      // constructors around it close their elements: the `ltx:document` close
      // then waits until the whole document is absorbed
      // (`close_abandoned_document`, core_interface.rs), so every element
      // still open closes with it, close-time hooks included (repros
      // boxes-groups/abandoned_document_close_*; tikz-optics,
      // jpnedumathsymbols-doc).
      if !lookup_bool("lx@end@document@abandoned") {
        document.close_element("ltx:document")?;
      }
    },
    before_digest => {
      let mut boxes : Vec<Digested> = Vec::new();
      if in_speculative_digestion() {
        return Ok(boxes);
      }
      bibcite_store::report_unconfirmed();
      // Should we try to indent the last paragraph? If so, it goes like this:
      boxes.push(digest(T_CS!("\\lx@normal@par"))?);
      // Pop unclosed groups and environments back to the document frame
      // so endMode's strict BOUND_MODE check sees the right frame at the
      // top. Mirrors Perl latex_constructs.pool.ltxml L350-374. Without
      // this loop, papers with a dangling `\begingroup` inside the body
      // (e.g. `\providecommand{\href}[2]{#2}\begingroup\raggedright
      // \begin{thebibliography}{99}`) trigger
      // "Attempt to end mode `internal_vertical` in `internal_vertical`"
      // because the top frame is the dangling group, not the document.
      let top_is_document = is_value_bound("current_environment", Some(0))
        && lookup_string("current_environment") == "document";
      // The groups abandoned here end with no closer of their own (§1335): what a
      // group's end checks (setspace_sty.rs `\lx@setspace@check`, run by
      // `abandon_stack_frame`'s beforeAfterGroup hooks) does not apply. Set even when
      // nothing is unwound, so it also covers the document frame's own hooks at its
      // close (`end_mode_opt`).
      AssignValue!("lx@ending@document" => true, Some(Scope::Global));
      // (the abstract `\lx@end@open@frontmatter` ended for a `\stop`, see `environment_left_open`)
      let ended_environment = lookup_string("lx@ending@job@environment");
      if !top_is_document || if_stack_depth() > 0 || !ended_environment.is_empty() {
        let mut popped_lines: Vec<String> = Vec::new();
        let mut plain_groups = 0usize;
        while !(is_value_bound("current_environment", Some(0))
          && lookup_string("current_environment") == "document")
          && get_frame_depth() > 0
        {
          // Perl: `ToString($tok) . ' ' . $loc` (latex_constructs.pool.ltxml:364-372).
          let initiator = lookup_token("groupInitiator")
            .map_or_else(|| "<unknown>".to_string(), |token| token.to_string());
          let locator = match lookup_value("groupInitiatorLocator") {
            Some(Stored::Locator(locator)) => locator.to_string(),
            _ => "<unknown>".to_string(),
          };
          let env_bound = is_value_bound("current_environment", Some(0));
          let env_name = if env_bound {
            lookup_string("current_environment")
          } else {
            String::new()
          };
          if !env_name.is_empty() {
            popped_lines.push(s!("Environment {env_name} opened by {initiator} {locator}"));
          } else {
            // tex.web §1335 `final_cleanup`: a plain group still open at `\end`
            // is reported ("(\end occurred inside a group at level N)") and
            // simply abandoned — its `\aftergroup` list never runs.
            plain_groups += 1;
            popped_lines.push(s!("Group opened by {initiator} {locator}"));
          }
          // Abandon the STACK frame (frame + its `boxing` entry), not only the
          // undo frame: a `{` left open by an unbalanced `\abstract{…`
          // (screenplay-pkg.tex:67) otherwise kept `boxing` one deeper than
          // the frames, and the bounded primitive reading that body closed
          // the document frame instead of its own. The abandoned group's
          // `\aftergroup` tokens are discarded (§1335), and every body still
          // digesting inside it ends as at end of input, keeping its boxes
          // (`abandon_stack_frame`).
          abandon_stack_frame()?;
        }
        let abandoned_frames = popped_lines.len();
        if !ended_environment.is_empty() {
          popped_lines.push(s!("Environment {ended_environment}"));
        }
        // Perl latex_constructs.pool.ltxml:374-377: conditionals still open
        // are closed and reported ("(\end occurred when \iftrue on line N was
        // incomplete)", tex.web §1335).
        while let Some(frame) = pop_if_frame() {
          let frame = frame.borrow();
          popped_lines.push(s!("Conditional {} started {}", frame.token, frame.start));
        }
        if abandoned_frames > 0 {
          // Read by the constructor above: the `ltx:document` close is
          // deferred to the end of the build.
          AssignValue!("lx@end@document@abandoned" => true, Some(Scope::Global));
          // Every construct still digesting never ended (OXIDIZED_DESIGN #542; 1611.05714).
          end_inside_groups();
        }
        // tex.web §1335 reports ONE line with the total level count.
        let level_note = if plain_groups > 0 {
          s!(" (\\end occurred inside a group at level {plain_groups})")
        } else {
          String::new()
        };
        let message = s!(
          "Attempt to end document with open groups, environments or conditionals{level_note}"
        );
        // Perl passes the lines as the warning's details, one per line after
        // the locator.
        // (§1335 says nothing where nothing is open: a class's `\document` that starts with `\endgroup`, tADP2e.cls:1092,
        // leaves no document frame to find)
        if !popped_lines.is_empty() {
          Warn!("unexpected", "\\end{document}", message, popped_lines.join("\n\t"));
        }
      }
      // Perl: endMode('internal_vertical', 1) — noframe=1
      // End mode without popping stack frame (executes beforeAfterGroup).
      //
      // Skip the end-mode call if the document frame was never opened (e.g.
      // AmsTeX papers using `\input amstex` + `\documentstyle{amsppt}` +
      // `\enddocument` — they never call `\begin{document}`, so no
      // `internal_vertical` mode-frame exists to close). Recognized by:
      // current_environment is bound-on-top with value "document". Without
      // this guard, AmsTeX papers fail with `Attempt to end mode
      // 'internal_vertical' in 'vertical'` at the very last token.
      let in_document_env = is_value_bound("current_environment", Some(0))
        && lookup_string("current_environment") == "document";
      if in_document_env {
        end_mode_opt("internal_vertical", true)?;
      }
      flush();
      boxes
    },
    // Perl's constructor is `\end{document}` itself; this internal half reverts to nothing
    // (a math left open to `\end{document}` reverts through it into its `tex=`).
    reversion => "");

  // \enddocument is used directly in e.g. standalone.cls
  Let!("\\enddocument", "\\end{document}", Scope::Global);
  // The ORIGINAL (see `\lx@orig@document` above): docmute and subfiles
  // redefine the `\end{document}` CS to end the FILE while `\enddocument`
  // keeps this definition.
  Let!("\\lx@orig@enddocument", "\\end{document}", Scope::Global);

  Ok(())
}

/// Reports the environment `name` that the document's end closed: LaTeX's error at `\end{document}` (latex.ltx:15394
/// `\@checkend`). `\stop` and a class's own `\enddocument` check none, and TeX only notes the open groups (tex.web §1335):
/// a line of the finalizer's Warning.
fn environment_left_open(name: &str, message: &str) -> Result<()> {
  if lookup_bool("lx@ending@job") {
    assign_value(
      "lx@ending@job@environment",
      name.to_string(),
      Some(Scope::Global),
    );
  } else {
    Error!("unexpected", "\\end{document}", message);
  }
  Ok(())
}

/// Opens the late end-document hooks' dropped box, `\setbox\@tempboxa\vbox{`, inside which `\@checkend` and
/// `\clearpage` are the kernel's again (`\lx@enddocument@tail` saved them; a hook that dropped the tail saved nothing).
fn late_box_open() -> Vec<Token> {
  let mut toks = vec![
    T_CS!("\\setbox"),
    T_CS!("\\@tempboxa"),
    T_CS!("\\vbox"),
    T_BEGIN!(),
  ];
  if is_defined_token(&T_CS!("\\lx@enddocument@clearpage")) {
    toks.extend([
      T_CS!("\\let"),
      T_CS!("\\@checkend"),
      T_CS!("\\lx@enddocument@checkend"),
      T_CS!("\\let"),
      T_CS!("\\clearpage"),
      T_CS!("\\lx@enddocument@clearpage"),
    ]);
  }
  toks
}

/// Digest begin-document code with the state RE-LOCKED (see `\begin{document}`): a binding-locked macro is never
/// redefined from it.
fn digest_relocked(tokens: Tokens) -> Result<Digested> {
  local_state_unlocked(false);
  let r = digest(tokens);
  expire_state_unlocked();
  r
}

/// `\AtBeginDocument[label]{code}` / `\AtEndDocument`: `\AddToHook{hook}
/// [label]{code}` when the L3 hook system is loaded, else the private store.
fn at_document_hook(
  hook: &str,
  store: &str,
  label: Option<Tokens>,
  rules: Tokens,
) -> Result<Tokens> {
  // (a stand-in's copy registers no document-time code: `state::copy_provides_defers`)
  if copy_provides_defers(if hook == "begindocument" {
    "\\AtBeginDocument"
  } else {
    "\\AtEndDocument"
  }) {
    return Ok(Tokens!());
  }
  // A standalone sub-file's preamble (under `subpreambles`), or its `[tikz]` class options' packages, run inside the
  // main document only for their definitions (standalone_sty.rs `\@standalone@documentclass`; real
  // standalone.sty:602-704 gobbles the preamble, OXIDIZED_DESIGN_DIVERGENCES #63, #65, #463): its
  // begin-document code is not run, as before the document hooks were one-time hooks and as in Perl (its
  // `\AtBeginDocument` list has already run). The main one-time `begindocument` hook would execute it at once, in the
  // middle of the package that adds it — babel.sty:1140-1162 before babel's own internals are defined (2405.01743,
  // six undefined `\bbl@…`); run later, at the sub-file's `\begin{document}`, its `\selectlanguage` leaves an
  // `\aftergroup\bbl@pop@language` the binding does not define.
  if hook == "begindocument"
    && matches!(
      lookup_value("lx@subpreamble@begindocument"),
      Some(Stored::Bool(true))
    )
  {
    return Ok(Tokens!());
  }
  // INTERIM (K3 correctness item, KERNEL_CAPABILITIES.md): a parameter-
  // bearing chunk under a package label (pm-isomath.sty's
  // `\AtBeginDocument{…\NewDocumentCommand\vectorsymbol{s m}{…#2…}}`)
  // takes lthooks' labeled `\exp_args:Nx` cleanup path (latex.ltx:5375,
  // 5401-5416), whose x-expansion our gullet does not yet reproduce: a
  // `\noexpand`-family `\tl_if_empty:nTF` surfaced inside the
  // `\csname g__hook_…` (euclideangeometry-man 100× + Fatal, sweep #41).
  // Until the gullet is faithful there, such chunks stay in the private
  // store (pre-56i behaviour); `#`-free chunks and explicitly labeled ones
  // go through lthooks, which is what `\RemoveFromHook` and the top-level-
  // last order need. Guard: `perfect_kernel_batch56::hashful_begin_document_chunk_under_a_package_label`.
  let has_param = rules
    .unlist_ref()
    .iter()
    .any(|t| t.get_catcode() == Catcode::PARAM);
  if has_param && label.is_none() && hook == "begindocument" {
    // K7 (KERNEL_CAPABILITIES.md): latex.ltx keeps ONE FIFO `\@begindocumenthook`
    // (`\AtBeginDocument` = `\AddToHook{begindocument}`). A `#`-bearing chunk
    // cannot go through lthooks' cleanup here (K3), so it is stored under a
    // fresh `\lx@bdhook@N` macro — its body unpacked, so `##` stays `##`,
    // exactly what the private store replayed (2003.11645) — and THAT `#`-free
    // name is what lthooks receives, at the chunk's registration position:
    // alphabeta.sty:103-699's `#`-chunk before hep-math-font.sty:150-202's
    // `#`-free one (hep-paper-documentation; a separate first-fired store
    // inverted the opposite order, italian.ldf:156's nested `##1` hook running
    // before verifica.cls:65's earlier class hook — Gemini T5). Without
    // lthooks (plain-derived formats) the private store keeps the old order.
    // Guards: `perfect_kernel_batch56::{raw_hashful_begin_document_chunk_keeps_fifo_order,
    // begin_document_hooks_run_in_registration_order}`.
    if lookup_meaning(&T_CS!("\\hook_gput_code:nnn")).is_some() {
      use std::sync::atomic::{AtomicUsize, Ordering};
      static BDHOOK_SEQ: AtomicUsize = AtomicUsize::new(0);
      let n = BDHOOK_SEQ.fetch_add(1, Ordering::Relaxed);
      let cs = T_CS!(s!("\\lx@bdhook@{n}"));
      sect05::store_code(cs, rules, Some(Scope::Global))?;
      let mut out = vec![T_CS!("\\AddToHook"), T_BEGIN!()];
      out.extend(ExplodeText!(hook));
      out.push(T_END!());
      out.push(T_BEGIN!());
      out.push(cs);
      out.push(T_END!());
      return Ok(Tokens::new(out));
    }
    push_value("@at@begin@document@rawparam", rules)?;
    return Ok(Tokens!());
  }
  if lookup_meaning(&T_CS!("\\hook_gput_code:nnn")).is_some() && (label.is_some() || !has_param) {
    let mut out = vec![T_CS!("\\AddToHook"), T_BEGIN!()];
    out.extend(ExplodeText!(hook));
    out.push(T_END!());
    if let Some(label) = label {
      out.push(T_OTHER!("["));
      out.extend(label.unlist());
      out.push(T_OTHER!("]"));
    }
    out.push(T_BEGIN!());
    out.extend(rules.unlist());
    out.push(T_END!());
    Ok(Tokens::new(out))
  } else {
    push_value(store, rules)?;
    Ok(Tokens!())
  }
}
