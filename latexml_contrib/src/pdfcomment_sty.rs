//! pdfcomment.sty — PDF annotations (sticky notes, tooltips, markup
//! comments) as `ltx:note`s.
//!
//! The real package (pdfcomment.sty:1353-1370) picks a hyperref driver by
//! `\ifpdf`; with `\pdfoutput=0` it takes the dvips branch and emits raw
//! `\pdfmark` dictionaries, so raw-loading it left every comment's text
//! buried in `pdfmark=/ANN,Subtype=/Text,…/Contents (…)` body text plus
//! `undefined:\pdfmark`, `\pc@hyenc@color`, `\textCR`, `\pc@pdfenc@*` (the
//! pdfcomment manuals example/example_math_markup/example_latex_dvips_ps2pdf,
//! 5 errors each; Perl has no binding and dies earlier in the dependency
//! stack). An annotation is metadata attached to the text: an `ltx:note`
//! with `role` = the command's kind — the shape acmart's `\Description` and
//! endnotes already use. Public API per pdfcomment.sty:1418-2703.
use latexml_package::prelude::*;

LoadDefinitions!({
  // pdfcomment.sty:1330 reads its options with `\ProcessOptionsX`, which marks them processed: `\@curroptions` stays as it was.
  key_options_processed()?;
  // pdfcomment.sty:25, 1332-1350: the packages it loads, which a document
  // using it can rely on — calc's expressions above all (dataref-doc.tex:120
  // `\begin{minipage}{#1-2\fboxsep}`, pdfcomment its only loader of calc).
  // zref-savepos and soulpos place the PDF annotations; datetime2 dates them.
  RequirePackage!("xkeyval");
  RequirePackage!("etoolbox");
  RequirePackage!("refcount");
  RequirePackage!("ifthen");
  RequirePackage!("calc");
  RequirePackage!("marginnote");
  RequirePackage!("ifpdf");
  RequirePackage!("ifluatex");
  // pdfcomment.sty:1350 `\RequirePackage{soulpos}`: the registers soulpos.sty:12-16 allocates, which a document's
  // own copy of its end-of-document pass reads (2606.00625 `\AddToHook{enddocument/afterlastpage}{\ulp@cnt\z@…}`);
  // the annotations it places are this binding's notes, so the package itself (and its soulutf8) is not loaded.
  RawTeX!(r"\newcount\ulp@subcnt\newcount\ulp@cnt\newwrite\ulp@out\newread\ulp@in");
  RequirePackage!("hyperref");
  // pd1enc.def:82 `\DeclareTextCommand{\textCR}{PD1}{\015}` — a line break
  // inside an annotation's text (example.tex:144): that character, active, which a PDF string keeps
  // and at which the note breaks.
  DefMacro!(T_CS!("\\textCR"), None, Tokens!(T_ACTIVE!('\r')));
  // Setup and declarations carry only PDF presentation keys.
  def_macro_noop("\\pdfcommentsetup{}")?;
  def_macro_noop("\\defineavatar{}{}")?;
  def_macro_noop("\\definestyle{}{}")?;
  def_macro_noop("\\defineliststyle{}{}")?;
  def_macro_noop("\\listofpdfcomments[]")?;
  // The note body is text even when the annotation sits in math
  // (`$x\pdftooltip{y}{tip}$`, example_math_markup). `^` floats the note to
  // the nearest ancestor that admits one, as the kernel footnote does
  // (sect03.rs `^<ltx:note …>`, Perl plain_constructs.pool.ltxml:148): inside
  // math the marked text opens an `<XMText>`, whose model has no `note`, so
  // an unfloated note was schema-invalid (5 sweep-78 manuals). Guard:
  // `cluster_schema::pdfcomment_note_floats_out_of_math`.
  // No `tex=` reversion, as the kernel's footnote note (sect03.rs): an
  // annotation is not part of the math it sits in, and the internal name
  // `\lx@pdfcomment@note{…}` must not leak into a `<Math tex=…>` attribute.
  // The text is encoded as a PDF string (pdfcomment.sty:2801-2833 `\pc@encode@PDF`), never typeset, so nothing in it
  // errs (1705.03368, 1706.08954). T1 prints an ASCII `_ < { |` as itself, OT1 does not. No group around it, whose braces a
  // formula's `tex=` would keep.
  DefMacro!(
    "\\lx@pdfcomment@note{}{}",
    "\\pdfstringdef\\lx@pdfcomment@text{#2}\\lx@pdfcomment@note@{#1}{\\lx@pdfcomment@text}"
  );
  DefConstructor!("\\lx@pdfcomment@note@{}{}", "^<ltx:note role='#1'>#2</ltx:note>",
    mode => "text", font => { encoding => "T1" }, reversion => "",
    before_digest => { Let!(T_ACTIVE!('\r'), T_CS!("\\newline")); },
    sizer => sub[_whatsit] { Ok(out_of_line_size()) });
  // Single-body annotations: the text IS the note.
  DefMacro!("\\pdfcomment[]{}", "\\lx@pdfcomment@note{pdfcomment}{#2}");
  DefMacro!(
    "\\pdfmargincomment[]{}",
    "\\lx@pdfcomment@note{pdfmargincomment}{#2}"
  );
  DefMacro!(
    "\\pdffreetextcomment[]{}",
    "\\lx@pdfcomment@note{pdffreetextcomment}{#2}"
  );
  DefMacro!(
    "\\pdfsquarecomment[]{}",
    "\\lx@pdfcomment@note{pdfsquarecomment}{#2}"
  );
  DefMacro!(
    "\\pdfcirclecomment[]{}",
    "\\lx@pdfcomment@note{pdfcirclecomment}{#2}"
  );
  DefMacro!(
    "\\pdflinecomment[]{}",
    "\\lx@pdfcomment@note{pdflinecomment}{#2}"
  );
  DefMacro!("\\pdfreply[]{}", "\\lx@pdfcomment@note{pdfreply}{#2}");
  // Two-body forms: the marked/visible text stays in the flow, the comment
  // follows it as the note.
  DefMacro!(
    "\\pdfmarkupcomment[]{}{}",
    "#2\\lx@pdfcomment@note{pdfmarkupcomment}{#3}"
  );
  DefMacro!("\\pdftooltip[]{}{}", "#2\\lx@pdfcomment@note{tooltip}{#3}");
  // pdfcomment.sty:2255 `{pdfsidelinecomment}[opts]{comment}`: the body is
  // typeset with a side line, the comment annotates it.
  RawTeX!(
    r"\newenvironment{pdfsidelinecomment}[2][]{\leavevmode\lx@pdfcomment@note{pdfsidelinecomment}{#2}}{}"
  );
});
