//! `latex_constructs` section 3: C.3 Sentences and Paragraphs
//!
//! Split verbatim from the single `LoadDefinitions!` body (2026-09-03); the
//! definitions run in the original order from `super::load_definitions`.

use super::*;
use crate::text_box_args::{follow_nfss_text_size, text_box_properties};

/// Keeps in `\lx@last@counted@note` the id of a note or mark that took its number off the footnote counter: a class's
/// `\@footnotemark\@footnotetext` at that number names it again (`\sidenote[1]` after note 1).
fn note_counted(note_type: &str, given: Option<&Digested>) -> Result<()> {
  if note_type == "footnote" && given.is_none() {
    let id = do_expand(T_CS!("\\thefootnote@ID"))?;
    def_macro(
      T_CS!("\\lx@last@counted@note"),
      None,
      id,
      Some(ExpandableOptions {
        scope: Some(Scope::Global),
        ..Default::default()
      }),
    )?;
  }
  Ok(())
}

/// The line breaks of a note's text: `\\` is `\@normalcr` (`\@parboxrestore`, latex.ltx:16288). `\tabularnewline` stays the
/// table's in a body table's note, where TeX errs, and is none in the title's ([`enter_title_note`]).
fn note_line_breaks() {
  if in_title_field() {
    enter_title_note();
  } else {
    Let!("\\\\", "\\@normalcr");
  }
}

#[rustfmt::skip]
pub(crate) fn load() -> Result<()> {
  // ======================================================================
  // C.3 Sentences and Paragraphs
  // ======================================================================

  //======================================================================
  // C.3.1 Making Sentences
  //======================================================================
  // quotes;  should these be handled in DOM/construction?
  // dashes:  We'll need some sort of Ligature analog, or something like
  // Omega's OTP, to combine sequences of "-" into endash, emdash,
  // Perhaps it also applies more semantically?
  // Such as interpreting certain sequences as section headings,
  // or math constructs.

  // Spacing; in TeX.pool.ltxml

  // Special Characters; in TeX.pool.ltxml

  // Logos
  // \TeX is in TeX.pool.ltxml
  DefMacro!("\\LaTeX", "LaTeX");
  DefMacro!("\\LaTeXe", "LaTeX2e");
  // Perl: enterHorizontal => 1
  DefConstructor!("\\LaTeX","<ltx:text class='ltx_LaTeX_logo' cssstyle='letter-spacing:-0.2em; margin-right:0.1em'
  >L<ltx:text cssstyle='font-variant:small-caps;' yoffset='0.4ex'
  >a</ltx:text
  >T<ltx:text cssstyle='font-variant:small-caps;font-size:120%' yoffset='-0.2ex'
  >e</ltx:text
  >X</ltx:text>",
  enter_horizontal => true,
  sizer => { Ok((Dimension!("2.6em"), Dimension!("1.6ex"), Dimension!("0.5ex"))) });

  // Perl: enterHorizontal => 1
  DefConstructor!("\\LaTeXe","<ltx:text class='ltx_LaTeX_logo' cssstyle='letter-spacing:-0.2em; margin-right:0.1em'
  >L<ltx:text cssstyle='font-variant:small-caps;' yoffset='0.4ex'
  >a</ltx:text
  >T<ltx:text cssstyle='font-variant:small-caps;font-size:120%' yoffset='-0.2ex'
  >e</ltx:text
  >X\u{2002}2<ltx:text cssstyle='font-style:italic' yoffset='-0.3ex'
  >\u{03B5}</ltx:text></ltx:text>",
  enter_horizontal => true,
  sizer => { Ok((Dimension!("3.7em"), Dimension!("1.6ex"), Dimension!("0.5ex"))) });

  // \fmtname / \fmtversion are intentionally NOT (re)defined here. Perl defines
  // them once, in latex_base.pool (↔ our latex_base.rs); this constructs-phase
  // copy was a Rust-only duplicate. Crucially, `constructs` runs AFTER the dump
  // apply (LoadFormat: bootstrap → dump → constructs), so re-hardcoding here
  // CLOBBERED the real per-TL-year kernel value the dump already carries
  // (e.g. \fmtversion 2025-11-01 on TL2025), pinning every \@ifl@t@r\fmtversion
  // check to the stale 2018/12/01 (issue #739). The dump is authoritative; the
  // no-dump/base path falls back to latex_base.rs's Perl-faithful value.

  DefMacro!("\\today", { ExplodeText!(Today!()) });

  // Use fonts (w/ special flag) to propogate emphasis as a font change,
  // but preserve it's "emph"-ness.
  // Perl latex_constructs.pool.ltxml L401-408: mode => 'restricted_horizontal',
  //   enterHorizontal => 1, font => { emph => 1 }, alias => '\emph', beforeDigest => {...}.
  // Perl emits `<ltx:text>` inside math context, `<ltx:emph>` outside —
  // dispatch via `findnodes('ancestor::ltx:Math')` in the body sub.
  // Rust template `?#isMath(...)(...)` is the equivalent gate (same
  // pattern used by `\newline`, `\thinspace`, etc.) — ported 2026-05-01.
  // The earlier note here claimed a Rust-only `$$`-in-`\emph{}` math
  // leak; verified 2026-05-03 it is SHARED-FAILURE with Perl, not a
  // Rust-only divergence. Both engines treat `$$` inside
  // `restricted_horizontal` as two inline-math toggles (per the
  // `BOUND_MODE =~ /vertical$/` gate in `\lx@dollar@default`). See
  // SYNC_STATUS.md Gate 2.A. mode "text" here is fine; flipping to
  // "restricted_horizontal" is a stylistic difference but does not
  // change the parity-relevant behavior.
  // The `?#isMath` branch is Perl's reading of `\emph` in math; since 62b the argument is text
  // there too (OXIDIZED_DESIGN_DIVERGENCES #440), so it no longer fires — kept as Perl's template.
  DefConstructor!("\\emph{}",
    "?#isMath(<ltx:text _force_font='1'>#1)(<ltx:emph _force_font='1'>#1)",
    // NB: no `mode => "text"` — Perl's \emph (latex_constructs.pool.ltxml:411) uses
    // only `enterHorizontal => 1, bounded => 1`. Adding `mode => "text"` digested
    // the argument in restricted_horizontal mode, so BOUND_MODE was not "vertical"
    // and the `$$` display-math probe in \lx@dollar@default was skipped — `$$…$$`
    // inside \emph{…} (common in theorem bodies) degraded to two empty inline `$`
    // and its sub/superscripts errored "Script _/^ can only appear in math mode"
    // (witness 2203.05327: 34 spurious errors; Perl 0).
    bounded        => true,
    enter_horizontal => true,
    font=> { emph => true },
    alias => "\\emph",
    properties => { text_box_properties() },
    // In math, `\DeclareTextFontCommand`'s `\emph` typesets its argument as text (latex.ltx
    // `\text@command` → `\nfss@text`, an `\mbox`), as `\textit@math` does: in
    // `$\emph{P$\bar{3}$m1}$` the inner `$` opens a formula, not closes the outer one (2502.18190,
    // run 306 error, then TooManyErrors; Perl alike). Outside math no mode, as above.
    before_digest => {
      if lookup_bool_sym(pin!("IN_MATH")) {
        begin_mode("restricted_horizontal")?;
        follow_nfss_text_size();
        assign_frame_value("lx@emph@text", Stored::Bool(true));
        // Leaving math restores the text font from before the formula, over the emphasis the
        // declared `font` merged just before: toggle it again, so `$\emph{G}$` in an italic
        // theorem is upright, as `\nfss@text` gives.
        merge_font(Font { emph: Some(true), ..Font::default() });
      }
    },
    after_digest => sub[_whatsit] {
      if is_value_bound("lx@emph@text", Some(0)) {
        end_mode("restricted_horizontal")?;
      }
    },
    // Perl's `\f@shape` it/n toggle (latex_constructs.pool.ltxml:414-416) is
    // subsumed by the font merge's NFSS sync (content.rs `merge_font_ref`).
    after_construct => sub[doc,_args] {
      doc.maybe_close_element("ltx:emph")?; }
  );

  //======================================================================
  // C.3.2 Making Paragraphs
  //======================================================================
  // \noindent, \indent, \par in TeX.pool.ltxml

  Let!("\\@@par", "\\par");
  DefMacro!("\\@par", r"\let\par\@@par\par");
  DefMacro!("\\@restorepar", r"\def\par{\@par}");

  // Style parameters
  // \parindent, \baselineskip, \parskip alreadin in TeX.pool.ltxml

  // latex.ltx:10525-10526: `\linespread` sets the stretch the next `\selectfont` applies (and the
  // size switches, whose leading is multiplied by `\baselinestretch`, 58c). Perl's is a no-op.
  // Witnesses 2605.17464 (`\linespread{0.96}`), 2605.26733 (`{0.9}`).
  DefMacro!("\\linespread{}", "\\set@fontsize{#1}\\f@size\\f@baselineskip", robust => true);

  // NOTE: do NOT define `\geometry`/`\newgeometry` at the kernel level.
  // Perl only defines them when geometry.sty loads (geometry.sty.ltxml), so
  // `\ifcsname geometry\endcsname` is FALSE until then — a guard documents
  // legitimately use to detect whether the geometry package is loaded.
  // Defining `\geometry` unconditionally here made that guard always true:
  // witness 2005.03740, whose definitions.tex does
  // `\ifcsname geometry\endcsname \ingfxfiletrue \else \ingfxfilefalse
  // \usepackage{geometry}\fi` and then defines all its theorem environments
  // only in the \else branch — the false-positive guard skipped every
  // `\newtheorem` → cascade of "environment {theorem} is not defined" (Perl 0).
  // Classes/packages that genuinely page-set with geometry pull it in via
  // `\RequirePackage{geometry}` (geometry_sty.rs provides the no-op `\geometry`),
  // including the WileyMSP-template binding (the prior witness 2306.02129).

  // latex.ltx:15515-15521 `\@noligs`: before every verbatim line (fancyvrb.sty:379
  // `\FV@GetLine`, `\@verbatim`, `\verb`) the six ligature-prone chars become
  // active and print themselves. That also NEUTRALISES a document-level active
  // char inside verbatim — l3doc's `\begin{function}` makes `<` a `\meta`
  // scanner that reads to `>` (l3doc.dtx:2570-2581); with `\@noligs` a no-op
  // (Perl latex_constructs.pool.ltxml:426 too) an `<=` in a verbatim example
  // scanned across lines, executed the body and closed the fallback's group
  // (interface3 ×5, source3, source2e; pdflatex clean). Guard:
  // `perfect_kernel_batch56::noligs_neutralises_active_chars_in_verbatim`.
  DefMacro!("\\verbatim@nolig@list", r"\do\`\do\<\do\>\do\,\do\'\do\-");
  DefMacro!(
    "\\do@noligs{}",
    r"\catcode`#1\active \begingroup\lccode`\~`#1\relax \lowercase{\endgroup\def~{\leavevmode\kern\z@\char`#1}}"
  );
  DefMacro!("\\@noligs", r"\let\do\do@noligs \verbatim@nolig@list");
  DefConditional!("\\if@endpe");
  def_macro_noop("\\@doendpe")?;
  DefMacro!("\\@bsphack", "\\relax"); // what else?
  DefMacro!("\\@esphack", "\\relax");
  DefMacro!("\\@Esphack", "\\relax");

  //======================================================================
  // C.3.3 Footnotes
  //======================================================================

  // Footnote counters + \thefootnote / \thempfn / \thempfootnote +
  // \footnotesep register all defined in `latex_constructs_rust_only.rs`
  // section 8 (Perl `latex_base.pool.ltxml` L268-273; dump-path coverage
  // there is the authoritative copy).
  DefMacro!("\\footnotetyperefname", "\\lx@latin@name{footnote}");

  // The note's text begins with `\lx@note@reset` (empty): setspace makes it single-spaced, as its
  // `\@footnotetext` patch does (setspace.sty:442-480; LaTeX's `\footnotesize` is not applied — notes
  // keep the surrounding size).
  def_macro_noop("\\lx@note@reset")?;
  // The note's line (latex.ltx:17661-17663 `\@footnotetext`, :16394 `\@mpfootnotetext`: `\hsize\columnwidth
  // \@parboxrestore`, :16278-16281): a footnote in a list is as wide as the column, its paragraphs unspaced.
  DefMacro!("\\lx@note@line", r"\hsize\columnwidth\linewidth\hsize\@totalleftmargin\z@\parskip\z@skip");
  def_macro_noop("\\ext@footnote")?;
  DefConstructor!("\\lx@note[]{} OptionalUndigested {}",
  "^<ltx:note role='#role' mark='#mark' _fnvalue='#fnvalue' _fngiven='#fngiven' _fncounted='#fncounted' _fnseries='#fnseries' _markunknown='#markunknown' xml:id='#id' inlist='#list'>#tags#4</ltx:note>",
  // Perl #2798: footnotes are inline blocks — internal_vertical, no leaveHorizontal.
  mode         => "inline_internal_vertical",
  sizer        => sub[whatsit] { note_size_in_line(whatsit) },
  // The note's text is set by `\@footnotetext`'s `\@parboxrestore` (latex.ltx:17663, :16288), so its `\\` is the
  // line break `\@normalcr` whatever the surrounding `\\` is: a note in a `p` cell or a longtable caption row
  // (2201.11330's `\caption{…}\footnote{… seconds.\\ calls: …}` in {xltabular}) ended the row there, the table lost.
  before_digest => {
    take_note_series()?;
    begin_note_text()?;
    neutralize_font();
    note_line_breaks();
    sect12::restore_accents_in_parbox();
    digest(Tokens!(T_CS!("\\lx@note@line")))?;
    digest(Tokens!(T_CS!("\\lx@note@reset")))?; },
  properties   => sub [args] {
    let arg1 = args[0].as_ref();
    let arg2 = args[1].as_ref();
    let note_type = arg2.map(type_name).unwrap_or_default();
    let number = given_footnote_number(&note_type, args[2].as_ref())?;
    let arg3 = footnote_tag(&note_type, args[2].as_ref(), &number)?;
    let mut props = note_step::begun_note_tags(&note_type, arg1, arg3)?;
    footnote_pairing(&mut props, &note_type, args[2].as_ref(), &number)?;
    note_counted(&note_type, args[2].as_ref())?;
    drop_unknown_title_mark(&mut props);
    props.insert("list", digest_text(Tokens!(T_CS!(s!("\\ext@{note_type}"))))?.into());
    props.insert("role", note_type.into());
    Ok(props)
  },
  reversion => "");

  DefConstructor!("\\lx@notemark[]{} OptionalUndigested",
  "^<ltx:note role='#role' mark='#mark' _fnvalue='#fnvalue' _fngiven='#fngiven' _fncounted='#fncounted' _fnseries='#fnseries' _markunknown='#markunknown' xml:id='#id' inlist='#list'>#tags</ltx:note>",
  mode       => "text", enter_horizontal => true,
  before_digest => { take_note_series()?; },
  sizer => sub[whatsit] { note_size_in_line(whatsit) },
  // In a class's title block the marks are its own (`enter_title_footnotes`, as the field begins); `[<n>]` is
  // `\thefootnote` at `<n>` (`numbered_footnote_mark`, latex.ltx:17678-17682); an unknown one none
  // (`drop_unknown_title_mark`).
  properties => sub[args] {
    let arg1 = args[0].as_ref();
    let arg2 = args[1].as_ref();
    let note_type = arg2.map(type_name).unwrap_or_default();
    let number = given_footnote_number(&note_type, args[2].as_ref())?;
    let arg3 = match args[2].as_ref() {
      Some(given) => Some(Cow::Owned(numbered_footnote_mark(given, &number)?)),
      None => None,
    };
    let mut props = make_note_tags(&note_type, arg1, arg3)?;
    footnote_pairing(&mut props, &note_type, args[2].as_ref(), &number)?;
    note_counted(&note_type, args[2].as_ref())?;
    drop_unknown_title_mark(&mut props);
    props.insert("role", s!("{note_type}mark").into());
    props.insert("list", digest_text(Tokens!(T_CS!(s!("\\ext@{note_type}"))))?.into());
    Ok(props)
  },
  reversion => "");

  // `OptionalSemiverbatim` on the first `[]` (the `xml:id`) so a paper
  // writing `\fntext[footnote_label2]{…}` (literal `_` in the label —
  // technically invalid TeX) doesn't blow up with `_ Script outside
  // math` when the digester sees the SUB-catcode `_`. Semiverbatim
  // reads `_` (and `^`, `~`, `&`, `$`, `#`, `'`) as OTHER, so the id
  // is a literal text token list. Paper-quality fix that surpasses
  // Perl LaTeXML (which still reads with default catcodes and errors
  // identically). Witness: 2604.00193 `\fntext[footnote_label2]` —
  // Rust before: 1 error; after: 0 errors. Same pattern surfaces on
  // most of the 79-paper math-mode-first cluster (SHARED-FAILURE
  // classification in SYNC_STATUS — this is the surpass-Perl path).
  DefConstructor!("\\lx@notetext OptionalSemiverbatim {} OptionalUndigested {}",
  "^<ltx:note role='#role' mark='#mark' _fnvalue='#fnvalue' _fngiven='#fngiven' _fncounted='#fncounted' _fnseries='#fnseries' _markunknown='#markunknown' xml:id='#id'>#4</ltx:note>",
  // Perl #2798: footnote text is an inline block — internal_vertical, no leaveHorizontal.
  mode       => "inline_internal_vertical",
  sizer      => sub[_whatsit] { Ok(out_of_line_size()) },
  before_digest => {
    take_note_series()?;
    begin_note_text()?;
    note_line_breaks();
    sect12::restore_accents_in_parbox();
    digest(Tokens!(T_CS!("\\lx@note@line")))?;
    digest(Tokens!(T_CS!("\\lx@note@reset")))?;
  },
  properties => sub [args] {
    let arg1 = args[0].as_ref();
    let arg2 = args[1].as_ref();
    let arg3 = args[2].as_ref();
    let note_type = arg2.map(type_name).unwrap_or_default();
    // `\footnotetext[<n>]` is `\thefootnote` at `<n>` (latex.ltx:17694-17699, `numbered_footnote_mark`).
    let number = given_footnote_number(&note_type, arg3)?;
    let arg3_ready = if let Some(v) = arg3 { Cow::Owned(numbered_footnote_mark(v, &number)?) } else {
      Cow::Owned(
        note_step::one_mark(|| digest(T_CS!(s!("\\the{note_type}"))))?
      )
    };
    let mut props = note_step::begun_note_tags(&note_type, arg1, Some(arg3_ready))?;
    footnote_pairing(&mut props, &note_type, arg3, &number)?;
    drop_unknown_title_mark(&mut props);
    props.insert("role", s!("{note_type}text").into());
    Ok(props)
  },
  // (the frontmatter observer reads a footnote's text for the `\footnotemark` an author block printed:
  // OXIDIZED_DESIGN_DIVERGENCES #837 "S2a.2 r5"; witness 1108.5155, `Name\footnotemark[1]` and a later `\footnotetext`)
  after_digest => sub[whatsit] {
    fm_record_note_text(whatsit);
  },
  reversion => "");

  DefConstructor!("\\lx@note@live OptionalSemiverbatim {} OptionalUndigested",
  "^<ltx:note role='#role' mark='#mark' _fnvalue='#fnvalue' _fngiven='#fngiven' _fncounted='#fncounted' _fnseries='#fnseries' xml:id='#id' inlist='#list'>#tags#body</ltx:note>",
  sizer => sub[whatsit] { note_size_in_line(whatsit) },
  before_digest => {
    take_note_series()?;
    neutralize_font();
    begin_mode("inline_internal_vertical")?;
    begin_note_text()?;
    note_line_breaks();
    sect12::restore_accents_in_parbox();
    digest(Tokens!(T_CS!("\\lx@note@line")))?;
    digest(Tokens!(T_CS!("\\lx@note@reset")))?;
  },
  properties   => sub [args] {
    let arg1 = args[0].as_ref();
    let arg2 = args[1].as_ref();
    let note_type = arg2.map(type_name).unwrap_or_default();
    let number = given_footnote_number(&note_type, args[2].as_ref())?;
    let arg3 = footnote_tag(&note_type, args[2].as_ref(), &number)?;
    let mut props = note_step::begun_note_tags(&note_type, arg1, arg3)?;
    footnote_pairing(&mut props, &note_type, args[2].as_ref(), &number)?;
    props.insert("list", digest_text(Tokens!(T_CS!(s!("\\ext@{note_type}"))))?.into());
    props.insert("role", note_type.into());
    Ok(props)
  },
  capture_body => true,
  reversion => "");

  DefConstructor!("\\lx@notetext@live OptionalSemiverbatim {} OptionalUndigested",
  "^<ltx:note role='#role' mark='#mark' _fnvalue='#fnvalue' _fngiven='#fngiven' _fncounted='#fncounted' _fnseries='#fnseries' xml:id='#id'>#body</ltx:note>",
  sizer => sub[_whatsit] { Ok(out_of_line_size()) },
  before_digest => {
    take_note_series()?;
    neutralize_font();
    begin_mode("inline_internal_vertical")?;
    begin_note_text()?;
    note_line_breaks();
    sect12::restore_accents_in_parbox();
    digest(Tokens!(T_CS!("\\lx@note@line")))?;
    digest(Tokens!(T_CS!("\\lx@note@reset")))?;
  },
  properties => sub [args] {
    let arg1 = args[0].as_ref();
    let arg2 = args[1].as_ref();
    let arg3 = args[2].as_ref();
    let note_type = arg2.map(type_name).unwrap_or_default();
    // `\footnotetext[<n>]` is `\thefootnote` at `<n>` (latex.ltx:17694-17699, `numbered_footnote_mark`).
    let number = given_footnote_number(&note_type, arg3)?;
    let arg3_ready = if let Some(v) = arg3 { Cow::Owned(numbered_footnote_mark(v, &number)?) } else {
      Cow::Owned(
        note_step::one_mark(|| digest(T_CS!(s!("\\the{note_type}"))))?
      )
    };
    let mut props = note_step::begun_note_tags(&note_type, arg1, Some(arg3_ready))?;
    footnote_pairing(&mut props, &note_type, arg3, &number)?;
    props.insert("role", s!("{note_type}text").into());
    Ok(props)
  },
  capture_body => true,
  reversion => "");

  DefConstructor!(T_CS!("\\lx@note@live@end"), None, None,
    before_digest => {
      end_mode("inline_internal_vertical")?;
    });

  DefMacro!("\\lx@note@standard", "\\lx@note{footnote}");
  DefMacro!("\\lx@notetext@standard", "\\lx@notetext{footnote}");
  DefMacro!("\\lx@current@footnote", "\\lx@note@standard");
  DefMacro!("\\lx@current@footnotetext", "\\lx@notetext@standard");

  // OXIDIZED_DESIGN #192: fancyvrb/fancybox expose the public command; the
  // kernel owns only the locked activation helper so the package surface does
  // not leak into documents that loaded neither package.
  Let!("\\lx@temp", "\\relax");

  DefMacro!("\\lx@VerbatimFootnotes",
    "\\let\\lx@current@footnote\\lx@vfootnote\\let\\lx@current@footnotetext\\lx@vfootnotetext",
    locked => true);

  DefMacro!("\\lx@vfootnote",
    "\\@ifnextchar[{\\lx@vfootnote@opt}{\\lx@vfootnote@noopt}");
  DefMacro!("\\lx@vfootnote@opt[]",
    "\\lx@note@live{footnote}[#1]\\afterassignment\\lx@vfootnote@start\\let\\lx@temp");
  DefMacro!("\\lx@vfootnote@noopt",
    "\\lx@note@live{footnote}\\afterassignment\\lx@vfootnote@start\\let\\lx@temp");
  DefMacro!("\\lx@vfootnote@start",
    "\\bgroup\\aftergroup\\lx@note@live@end");

  DefMacro!("\\lx@vfootnotetext",
    "\\@ifnextchar[{\\lx@vfootnotetext@opt}{\\lx@vfootnotetext@noopt}");
  DefMacro!("\\lx@vfootnotetext@opt[]",
    "\\lx@notetext@live{footnote}[#1]\\afterassignment\\lx@vfootnote@start\\let\\lx@temp");
  DefMacro!("\\lx@vfootnotetext@noopt",
    "\\lx@notetext@live{footnote}\\afterassignment\\lx@vfootnote@start\\let\\lx@temp");

  DefMacro!("\\footnote", "\\lx@current@footnote", locked => true);
  DefMacro!("\\footnotemark",  "\\lx@notemark{footnote}", locked => true);
  DefMacro!("\\footnotetext", "\\lx@current@footnotetext", locked => true);
  // latex.ltx:17658's `\@footnotetext#1` takes no `[…]`: one is the layout argument of the class definition this lock
  // displaced (tufte-common.def:1001/1063 `\renewcommand\@footnotetext[2][0pt]`, a vertical offset; xtufte-common.def,
  // bidituftesidenote.sty), dropped, not read as a mark (2004.05631; 2007.14442, 2309.03201, 2512.12049).
  // That class sets `\@thefnmark` before the call (tufte-common.def:1062/1068, `\sidenote[7]` at 7), which the kernel's
  // prints (latex.ltx:17658-17672); we have no default `\@thefnmark` (the `Let` below finds no `\lx@notemark{footnote}`).
  // Its mark printed (`\@footnotemark`, :1063/:1070), the note is a series of its own (OD #1311).
  DefMacro!("\\@footnotetext", "\\@ifnextchar[\\lx@footnotetext@classopt\\lx@current@footnotetext", locked => true);
  DefMacro!("\\lx@footnotetext@classopt[]",
    "\\def\\lx@note@series{lx@classmarked}\\ifx\\@thefnmark\\@undefined\\expandafter\\lx@current@footnotetext\\else\\expandafter\\lx@footnotetext@fnmark\\fi");
  DefMacro!("\\lx@footnotetext@fnmark", "\\lx@current@footnotetext[\\@thefnmark]");
  // we don't implement the internals directly, so lock them to the latexml variant
  Let!("\\@thefnmark", "\\lx@notemark{footnote}");

  // latex.ltx:17649-17657: `\footnote` ends in `\@footnotemark\@footnotetext{…}`, which note commands copy (tufte-common.def:1063,
  // suftesi.cls:2809): one marked note, not a superscript and a note printing the mark again. A mark alone stays latex.ltx's.
  // `\lx@note@tail`: what a binding sets at its end (tufte's citations). `\@footnotetext` let to `\@gobble` is that one's.
  Let!("\\lx@kernel@footnotemark", "\\@footnotemark");
  Let!("\\lx@kernel@footnotetext", "\\@footnotetext");
  DefMacro!("\\@footnotemark", r"\futurelet\@let@token\lx@footnotemark@or@pair");
  Let!("\\lx@footnotemark", "\\@footnotemark");
  DefMacro!("\\lx@footnotemark@or@pair",
    r"\ifx\@let@token\lx@kernel@footnotetext\expandafter\lx@footnote@pair\else\expandafter\lx@kernel@footnotemark\fi");
  DefMacro!("\\lx@footnote@pair DefToken", r"\@ifnextchar[\lx@footnote@pair@opt\lx@footnote@pair@");
  DefMacro!("\\lx@footnote@pair@opt[]", "\\lx@footnote@pair@");
  def_macro_noop("\\lx@note@tail")?;
  // The mark is the counter's, which no note has taken yet: give the step back to `\footnote`, for its id and label.
  // Else it is given, printed as it is, in a minipage too.
  def_macro_noop("\\lx@last@counted@note")?;
  // The note stands in the paragraph it begins (`\leavevmode`, latex.ltx:17684), where text would: in front of the first
  // word, not under the heading (2309.03201, 2203.04155 note 45). Opened by hand, as the note is allowed outside it too.
  DefConstructor!("\\lx@begin@line", sub[document] {
    if document.drops_whitespace_here()
      && document::can_contain_node_somehow(document.get_node(), "#PCDATA").is_some()
    {
      let line = document.find_insertion_point("#PCDATA", None)?;
      document.set_node(&line);
    }
  }, enter_horizontal => true, reversion => "");
  DefMacro!("\\lx@footnote@pair@{}",
    r"\ifmmode\else\lx@begin@line\fi\begingroup\protected@xdef\lx@notemark@counted{\thempfn}\xdef\lx@note@next@id{\thefootnote@ID}\endgroup
      \if\ifx\lx@notemark@counted\@thefnmark\ifx\lx@note@next@id\lx@last@counted@note1\else0\fi\else1\fi0%
        \addtocounter{\@mpfn}{\m@ne}\lx@current@footnote{#1\lx@note@tail}%
      \else\begingroup\def\@mpfn{footnote}\lx@current@footnote[\@thefnmark]{#1\lx@note@tail}\endgroup\fi");

  // \@makefntext: article.cls L207/609 wraps the footnote body content
  // (mark + text) for emission inside the footnote area. Packages like
  // babel hyphenrules and class-conditional code reference it before
  // the class loads its definition. Provide a content-preserving stub
  // so the body (#1) is emitted as plain text rather than triggering
  // an undefined-CS error. Witness: 2503.15258 (elsarticle via babel)
  // and 2503.16849 (ieeeconf via babel).
  def_macro_identity("\\@makefntext{}")?;
  // No `\@makefnmark`: as in Perl, latex.ltx:17639's `\hbox{\@textsuperscript{…\@thefnmark}}` stands, so `\footref`'s
  // mark (latex.ltx:17702-17707) is a superscript (issue #1211).

  Tag!("ltx:emph", auto_close => true);
  // (and an unmarked note of e-mail addresses in the abstract, the authors' contacts: OD #1071, 2506.06941)
  Tag!("ltx:note", after_close => sub[doc, node] {
    relocate_footnote(doc, node)?;
    address_note_contacts(doc, node)?;
  });
  Tag!("ltx:document", after_close => sub[doc, _node] { relocate_inner_footnotes(doc)?; });

  // Style parameters
  // \footnotesep register lives in `latex_constructs_rust_only.rs` section 8.
  def_primitive_noop("\\footnoterule")?;
  Let!("\\lx@footnoterule", "\\footnoterule");

  Ok(())
}
