//! latex_base — LaTeX kernel base definitions (infrastructure, no constructors)
//!
//! Perl: latex_base.pool.ltxml (865 lines)
//! Loaded BEFORE latex_dump in the Perl loading order.
//! Contains DefMacro, Let, DefPrimitive, DefRegister, DefConditional, RawTeX —
//! NO DefConstructor or DefEnvironment (those are in latex_constructs).
//!
//! This file collects base definitions that were previously scattered across
//! latex_other_in_appendices.rs, latex_ch*.rs, and latex_semi_undocumented.rs.
//! Definitions are ordered to match the Perl file's section structure.
use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  //======================================================================
  // C.0 Preliminaries & Shorthands
  // Perl: latex_base.pool.ltxml lines 31-114
  //======================================================================

  // \@empty — fundamental LaTeX macro, expands to nothing.
  // \lx@empty is already available from Base_Schema (loaded with TeX pool).
  Let!("\\@empty", "\\lx@empty");

  // RawTeX utilities — Perl: latex_base L55-64 + latex_other_in_appendices
  TeX!(
    r"
    \def\@namedef#1{\expandafter\def\csname #1\endcsname}
    \def\@nameuse#1{\csname #1\endcsname}
    \def\@cons#1#2{\begingroup\let\@elt\relax\xdef#1{#1\@elt #2}\endgroup}
    \def\@car#1#2\@nil{#1}
    \def\@cdr#1#2\@nil{#2}
    \def\@carcube#1#2#3#4\@nil{#1#2#3}
    \def\nfss@text#1{{\mbox{#1}}}
    \def\@sect#1#2#3#4#5#6[#7]#8{}
    "
  );

  // \@arrayparboxrestore — INTENTIONAL DIVERGENCE from Perl (which has
  // `\let\@arrayparboxrestore\relax`, latex_base L55-64). Raw-loaded packages
  // (tcolorbox, and every kernel parbox-alike) call \@parboxrestore to reset
  // the paragraph state inside a box; the load-bearing line for our
  // sizing-driven picture drawing is `\linewidth\hsize`: tcolorbox sets
  // \hsize for its content vbox and relies on the kernel restore to copy it
  // into \linewidth, from which a NESTED tcolorbox takes its default width.
  // With the Perl stub, the nested box reads the stale page \linewidth and
  // draws itself full-outer-width, overflowing the parent frame (arXiv
  // 2605.02240 innercode-in-responsebox; probe: pdflatex INNER
  // hsize=linewidth=282.40pt vs stub 313.70/345.0). Ported from latex.ltx
  // \@arrayparboxrestore, minus the pieces LaTeXML manages itself:
  // `\let\if@nobreak\iffalse \let\if@noskipsec\iffalse` (if-lets). The saved
  // accents and hyphen are ours (latex_constructs/sect08.rs, sect12.rs), and the
  // bindings' own boxes restore them by `sect12::restore_accents_in_parbox`.
  // See OXIDIZED_DESIGN.
  TeX!(
    r"
    \def\@arrayparboxrestore{%
      \let\par\@@par
      \let\-\@dischyph
      \let\'\@acci\let\`\@accii\let\=\@acciii
      \parindent\z@ \parskip\z@skip
      \everypar{}%
      \linewidth\hsize
      \@totalleftmargin\z@
      \leftskip\z@skip
      \rightskip\z@skip
      \@rightskip\z@skip
      \parfillskip\@flushglue
      \lineskip\normallineskip
      \lineskiplimit\normallineskiplimit
      \baselineskip\normalbaselineskip
      \sloppy}
    "
  );

  // The following Perl-latex_constructs entries previously lived here
  // and were misplaced; all have been relocated to latex_constructs.rs
  // (Phase 25 cleanup, 2026-04-27):
  //   * `\@elt` (Perl L1018) — at latex_constructs.rs:3848
  //   * `\@begindocumenthook` (Perl L5510)
  //   * `\@qend`, `\@qrelax`, `\@spaces`, `\@sptoken` (Perl L5536-5539)
  //   * Float-page stubs (Perl L1015-1028): `\@topnewpage`, `\@next`,
  //     `\@xnext`, `\@freelist`, `\@currbox`, `\@toplist`, `\@botlist`,
  //     `\@midlist`, `\@currlist`, `\@deferlist`, `\@dbltoplist`,
  //     `\@dbldeferlist`, `\@startcolumn`
  //   * Aux file stubs (Perl L5796-5800): `\bibdata`, `\bibcite`,
  //     `\citation`, `\contentsline`, `\newlabel`
  //   * `\@preamblecmds` (Perl L5511)
  //   * `\nocorrlist`, `\text@command`, `\check@nocorr@`,
  //     `\ifmaybe@ic`, `\maybe@ic`, `\maybe@ic@`, `\sw@slant`,
  //     `\fix@penalty` (Perl L5814-5826)
  //   * `\@finalstrut` (Perl L4857)

  // Perl L35-36
  Let!("\\@pushfilename", "\\lx@pushfilename");
  Let!("\\@popfilename", "\\lx@popfilename");

  // Perl L38
  DefMacro!("\\@ehc", "I can't help");
  // latex.ltx L7180: \gdef\@ehd{You're in trouble here.  \space\@ehc}
  // The error-help default text used by \@latex@error / \PackageError when
  // no specific help is given. Rust had \@ehc but not its sibling \@ehd, so
  // packages referencing it directly (e.g. subfig, hypdvips) errored
  // (undefined:\@ehd). Help text is log-only (not rendered) but must exist.
  // Faithful port; Perl defines it via the kernel.
  DefMacro!("\\@ehd", r"You're in trouble here.  \space\@ehc");
  // latex.ltx:8956 `\gdef\@eha{Your command was ignored. …}` — the help text
  // behind `\@notprerr` (latex.ltx:9019) and `\@latex@error{…}\@eha` sites;
  // `\GenericError` expands the help slot, so it must exist like `\@ehd`.
  DefMacro!(
    "\\@eha",
    r"Your command was ignored.\MessageBreak Type  I <command> <return>  to replace it with another command,\MessageBreak or  <return>  to continue without it."
  );

  // Perl L40-47: gobble/firstof/secondof macros
  def_macro_noop("\\@gobble{}")?;
  def_macro_noop("\\@gobbletwo{}{}")?;
  def_macro_noop("\\@gobblefour{}{}{}{}")?;
  // Perl latex.ltx uses `\long\def\@firstofone#1{#1}` etc., overriding the
  // closure-version defined in latex_base.pool.ltxml L46-48. The dump
  // therefore captures these as token-list bodies (see latex_dump.pool.ltxml
  // L3771 `\@thirdofthree T(A(3))`). Using token-list form here matches
  // Perl's end-state AND lets these CSes survive dump-only mode dump loading.
  DefMacro!("\\@firstofone{}", "#1");
  Let!("\\@iden", "\\@firstofone");
  DefMacro!("\\@firstoftwo{}{}", "#1");
  DefMacro!("\\@secondoftwo{}{}", "#2");
  DefMacro!("\\@thirdofthree{}{}{}", "#3");
  // Perl L48: `\@expandtwoargs{}{}{}` — closure body. Closures can't be
  // serialized into the dump, but `_base.rs` is always loaded before
  // the dump, so the closure is always available. The dump carries it
  // as a self-alias (`PA`), which the dump reader skips.
  DefMacro!("\\@expandtwoargs{}{}{}", sub[(first,second,third)] {
    let mut tks = first.unlist();
    tks.push(T_BEGIN!());
    tks.append(&mut Expand!(second).unlist());
    tks.push(T_END!());
    tks.push(T_BEGIN!());
    tks.append(&mut Expand!(third).unlist());
    tks.push(T_END!());
    tks });

  // Perl L50-52: `\@makeother` — closure.
  DefMacro!("\\@makeother {}", sub[(arg)] {
    let arg_str = arg.to_string();
    let mut arg_chars = arg_str.chars();
    let arg_c = match arg_chars.next() {
      Some('\\') => arg_chars.next().unwrap(),
      Some(other) => other,
      None => {
        Warn!("expected","character","\\@makeother called on empty argument?");
        return Ok(Tokens!());
      }};
    assign_catcode(arg_c, Catcode::OTHER, Some(Scope::Local));
  });

  // Perl L55-64: obeycr/restorecr.
  //
  // `RawTeX!()` (runtime tokenisation), not `TeX!()`: the `\gdef\obeycr{...}`
  // body contains literal `^^M` (CR) tokens whose catcode must be 13
  // (ACTIVE) at definition-tokenisation time, so the inner `\def^^M{...}`
  // actually rebinds the active CR token. `TeX!()`'s compile-time
  // tokeniser sees `^^M` at default catcode 5 (END_OF_LINE) and consumes
  // it as a newline, so the `\def^^M{...}` would never store an active CR
  // token. The runtime `\catcode`\^^M=13` only matters if tokenisation is
  // deferred to runtime — which is exactly what `RawTeX!()` provides.
  // (`\obeycr` is also re-bound as a Rust `DefPrimitive` in
  // `latex_constructs.rs`, so the visible end-user behaviour was masked,
  // but the bootstrap definition is still worth getting right.)
  RawTeX!(
    r"{\catcode`\^^M=13 \gdef\obeycr{\catcode`\^^M13 \def^^M{\\\relax}%
    \@gobblecr}%
    {\catcode`\^^M=13 \gdef\@gobblecr{\@ifnextchar
    \@gobble\ignorespaces}}%
    \gdef\restorecr{\catcode`\^^M5 }}"
  );

  // Perl L73-90: strip@pt, sanitize, dospecials.
  //
  // `\rem@pt` MUST be defined via `RawTeX!()` (runtime tokenisation), not
  // `TeX!()` (compile-time tokenisation). The
  //   \catcode`P=12 \catcode`T=12 \lowercase{\def\x{\def\rem@pt##1.##2PT{...}}}
  //   \expandafter\endgroup\x
  // dance only works if the inner `\def\x{...}` body is tokenised AFTER
  // `\catcode`P=12 \catcode`T=12` has taken effect. `TeX!()` calls the
  // proc-macro `compile_tokenize_internal!`, which tokenises the whole
  // string at compile time against the fixed sty-state cattable, so the
  // runtime `\catcode` directives never re-tokenise the already-baked
  // token sequence and `\rem@pt`'s stored `pt` delimiter ends up at
  // cat-LETTER. `\the\<dimen>` emits cat-OTHER chars (Explode!), so the
  // cat-LETTER pattern never matches and `\strip@pt\<dimen>` produces
  // garbage like `43362pt`. `RawTeX!()` re-tokenises at runtime, so the
  // catcode trick survives — making `\rem@pt`'s pattern faithfully
  // cat-OTHER and `\strip@pt` Perl-equivalent.
  RawTeX!(
    r"\begingroup
  \catcode`P=12
  \catcode`T=12
  \lowercase{
    \def\x{\def\rem@pt##1.##2PT{##1\ifnum##2>\z@.##2\fi}}}
  \expandafter\endgroup\x
  \def\strip@pt{\expandafter\rem@pt\the}
  \def\strip@prefix#1>{}
  \def\@sanitize{\@makeother\ \@makeother\\\@makeother\$\@makeother\&%
  \@makeother\#\@makeother\^\@makeother\_\@makeother\%\@makeother\~}
  \def \@onelevel@sanitize #1{%
    \edef #1{\expandafter\strip@prefix
            \meaning #1}%
  }
  \def\dospecials{\do\ \do\\\do\{\do\}\do\$\do\&%
    \do\#\do\^\do\_\do\%\do\~}"
  );

  // Perl L92-114: \nfss@catcodes
  DefMacro!(
    "\\nfss@catcodes",
    r###"\makeatletter
    \catcode`\ 9%
    \catcode`\^^I9%
    \catcode`\^^M9%
    \catcode`\\\z@
    \catcode`\{\@ne
    \catcode`\}\tw@
    \catcode`\#6%
    \catcode`\^7%
    \catcode`\%14%
    \@makeother\<%
    \@makeother\>%
    \@makeother\*%
    \@makeother\.%
    \@makeother\-%
    \@makeother\/%
    \@makeother\[%
    \@makeother\]%
    \@makeother\`%
    \@makeother\'%
    \@makeother\"%
    "###
  );

  // Perl L116-127: dimension/skip shorthands + special chars
  DefMacro!("\\@height", None, "height");
  DefMacro!("\\@width", None, "width");
  DefMacro!("\\@depth", None, "depth");
  DefMacro!("\\@minus", None, "minus");
  DefMacro!("\\@plus", None, "plus");
  DefMacro!("\\hb@xt@", None, "\\hbox to");
  DefMacro!("\\hmode@bgroup", None, "\\leavevmode\\bgroup");

  DefMacro!(T_CS!("\\@backslashchar"), None, T_OTHER!("\\"));
  DefMacro!(T_CS!("\\@percentchar"), None, T_OTHER!("%"));
  DefMacro!(T_CS!("\\@charlb"), None, T_LETTER!("{"));
  DefMacro!(T_CS!("\\@charrb"), None, T_LETTER!("}"));

  // Perl L129-153: font size macros
  DefMacro!(T_CS!("\\@vpt"), None, T_OTHER!("5"));
  DefMacro!(T_CS!("\\@vipt"), None, T_OTHER!("6"));
  DefMacro!(T_CS!("\\@viipt"), None, T_OTHER!("7"));
  DefMacro!(T_CS!("\\@viiipt"), None, T_OTHER!("8"));
  DefMacro!(T_CS!("\\@ixpt"), None, T_OTHER!("9"));
  DefMacro!("\\@xpt", "10");
  DefMacro!("\\@xipt", "10.95");
  DefMacro!("\\@xiipt", "12");
  DefMacro!("\\@xivpt", "14.4");
  DefMacro!("\\@xviipt", "17.28");
  DefMacro!("\\@xxpt", "20.74");
  DefMacro!("\\@xxvpt", "24.88");
  // LaTeX 209 size aliases
  DefMacro!("\\vpt", r"\edef\f@size{\@vpt}\rm");
  DefMacro!("\\vipt", r"\edef\f@size{\@vipt}\rm");
  DefMacro!("\\viipt", r"\edef\f@size{\@viipt}\rm");
  DefMacro!("\\viiipt", r"\edef\f@size{\@viiipt}\rm");
  DefMacro!("\\ixpt", r"\edef\f@size{\@ixpt}\rm");
  DefMacro!("\\xpt", r"\edef\f@size{\@xpt}\rm");
  DefMacro!("\\xipt", r"\edef\f@size{\@xipt}\rm");
  DefMacro!("\\xiipt", r"\edef\f@size{\@xiipt}\rm");
  DefMacro!("\\xivpt", r"\edef\f@size{\@xivpt}\rm");
  DefMacro!("\\xviipt", r"\edef\f@size{\@xviipt}\rm");
  DefMacro!("\\xxpt", r"\edef\f@size{\@xxpt}\rm");
  DefMacro!("\\xxvpt", r"\edef\f@size{\@xxvpt}\rm");

  //======================================================================
  // C.1.3 Fragile Commands
  // Perl: latex_base.pool.ltxml lines 177-237
  //======================================================================
  TeX!(
    r"
\def\@ignorefalse{\global\let\if@ignore\iffalse}
\def\@ignoretrue {\global\let\if@ignore\iftrue}
\def\zap@space#1 #2{%
  #1%
  \ifx#2\@empty\else\expandafter\zap@space\fi
  #2}
\def\@unexpandable@protect{\noexpand\protect\noexpand}
\def\x@protect#1{%
   \ifx\protect\@typeset@protect\else
      \@x@protect#1%
   \fi
}
\def\@x@protect#1\fi#2#3{%
   \fi\protect#1%
}
\let\@typeset@protect\relax
% Not in Perl: latex.ltx:9865-9870 and :9893-9896, the text symbols' dispatch (sect08.rs `def_text_symbol`).
\def\@current@cmd#1{%
   \ifx\protect\@typeset@protect
      \@inmathwarn#1%
   \else
      \noexpand#1\expandafter\@gobble
   \fi}
\def\@inmathwarn#1{%
   \ifmmode
      \@latex@warning{Command \protect#1 invalid in math mode}%
   \fi}
\def\set@display@protect{\let\protect\string}
\def\set@typeset@protect{\let\protect\@typeset@protect}
\def\protected@edef{%
   \let\@@protect\protect
   \let\protect\@unexpandable@protect
   \afterassignment\restore@protect
   \edef
}
\def\protected@xdef{%
   \let\@@protect\protect
   \let\protect\@unexpandable@protect
   \afterassignment\restore@protect
   \xdef
}
\def\unrestored@protected@xdef{%
   \let\protect\@unexpandable@protect
   \xdef
}
\def\restore@protect{\let\protect\@@protect}
\set@typeset@protect
\def\@nobreakfalse{\global\let\if@nobreak\iffalse}
\def\@nobreaktrue {\global\let\if@nobreak\iftrue}
\@nobreakfalse

\newif\ifv@
\newif\ifh@
\newif\ifdt@p
\newif\if@pboxsw
\newif\if@rjfield
\newif\if@firstamp
\newif\if@negarg
\newif\if@ovt
\newif\if@ovb
\newif\if@ovl
\newif\if@ovr
\newdimen\@ovxx
\newdimen\@ovyy
\newdimen\@ovdx
\newdimen\@ovdy
\newdimen\@ovro
\newdimen\@ovri
\newif\if@noskipsec \@noskipsectrue
"
  );

  // Kernel definitions our constructs call where Perl's do not (`\end`, `\lx@stepcounter@within`, `\@ensuremath`,
  // tikz_sty.rs), as latex.ltx has them (TL 2025 :15253, :10138, :15807, :9167-9169); OXIDIZED_DESIGN_DIVERGENCES #1095.
  TeX!(
    r"
\@ignorefalse
\def\@stpelt#1{\global\csname c@#1\endcsname \m@ne\stepcounter{#1}}%
\long\def\@ensuredmath#1{$\relax#1$}
\let \IfDocumentMetadataTF \@secondoftwo
\let \IfDocumentMetadataT \@gobble
\let \IfDocumentMetadataF \@firstofone
"
  );

  //======================================================================
  // C.3. Sentences and Paragraphs
  // Perl: latex_base.pool.ltxml lines 248-277
  //======================================================================
  // C.3.1 Making Sentences (Perl L255-256)
  DefMacro!("\\fmtname", "LaTeX2e");
  DefMacro!("\\fmtversion", "2018/12/01");

  // C.3.2 Making Paragraphs (Perl L261-263)
  Let!("\\@@par", "\\par");
  DefMacro!("\\@par", r"\let\par\@@par\par");
  DefMacro!("\\@restorepar", r"\def\par{\@par}");

  // C.3.3 Footnotes (Perl L268-273)
  NewCounter!("footnote");
  DefMacro!("\\thefootnote", "\\arabic{footnote}");
  NewCounter!("mpfootnote");
  DefMacro!("\\thempfn", "\\thefootnote");
  DefMacro!("\\thempfootnote", "\\arabic{mpfootnote}");
  DefRegister!("\\footnotesep" => Dimension::new(0));

  //======================================================================
  // C.4 Sectioning and Table of Contents
  // Perl: latex_base.pool.ltxml lines 279-300
  //======================================================================
  // C.4.2 The Appendix (Perl L287-288)
  // `\appendixname` is also in Perl latex_constructs L5783 (Perl-faithful
  // dup); Rust mirrors with a 2nd entry in latex_constructs.rs (~L9055).
  DefMacro!("\\appendixname", "Appendix");
  DefMacro!("\\appendixesname", "Appendixes");

  // C.4.3 Table of Contents — label macros (Perl L294-296)
  DefMacro!("\\contentsname", "Contents");
  DefMacro!("\\listfigurename", "List of Figures");
  DefMacro!("\\listtablename", "List of Tables");


  // C.4.4 Style registers (Perl L300)
  NewCounter!("tocdepth");

  // C.5.1 Document Class — page registers (Perl L309-311)
  DefRegister!("\\columnsep"     => Dimension::new(0));
  DefRegister!("\\columnseprule" => Dimension::new(0));
  DefRegister!("\\mathindent"    => Dimension::new(0));
  // C.5.1 secnumdepth (Perl L312)
  NewCounter!("secnumdepth");

  // C.5.2 Packages — version parsing helpers (Perl L317-331)
  TeX!(
    r"\def\@ifl@t@r#1#2{%
  \ifnum\expandafter\@parse@version@#1//00\@nil<%
        \expandafter\@parse@version@#2//00\@nil
    \expandafter\@secondoftwo
  \else
    \expandafter\@firstoftwo
  \fi}
\def\@parse@version@#1{\@parse@version0#1}
\def\@parse@version#1/#2/#3#4#5\@nil{%
\@parse@version@dash#1-#2-#3#4\@nil
}
\def\@parse@version@dash#1-#2-#3#4#5\@nil{%
  \if\relax#2\relax\else#1\fi#2#3#4 }"
  );

  //======================================================================
  // C.5 Classes, Packages and Page Styles
  // Perl: latex_base.pool.ltxml lines 302-347
  //======================================================================
  // \columnsep, \columnseprule, \mathindent — still in latex_constructs.rs (C.5)
  // NewCounter('secnumdepth') — still in latex_constructs.rs (C.5)

  // C.5.4 Title Page mark stubs (Perl L343-347)
  def_macro_noop("\\sectionmark{}")?;
  def_macro_noop("\\subsectionmark{}")?;
  def_macro_noop("\\subsubsectionmark{}")?;
  def_macro_noop("\\paragraphmark{}")?;
  def_macro_noop("\\subparagraphmark{}")?;

  //======================================================================
  // C.8.1 Defining Commands
  // Perl: latex_base.pool.ltxml lines 350-368
  //======================================================================
  // Perl L357
  DefMacro!("\\@tabacckludge {}", "\\csname\\string#1\\endcsname");

  // Perl L359-368: DeclareTextAccent family (no-op stubs)
  def_primitive_noop("\\DeclareTextAccent DefToken {}{}")?;
  def_primitive_noop("\\DeclareTextAccentDefault{}{}")?;
  def_primitive_noop("\\DeclareTextComposite{}{}{}{}")?;
  def_primitive_noop("\\DeclareTextCompositeCommand{}{}{}{}")?;

  //======================================================================
  // C.9.1 Figures and Tables — float parameters
  // Perl: latex_base.pool.ltxml lines 384-417
  //======================================================================
  // Perl L391-392
  def_primitive_noop("\\flushbottom")?;
  def_primitive_noop("\\suppressfloats[]")?;

  // Perl L394-403: float counters and fractions
  NewCounter!("topnumber");
  DefMacro!("\\topfraction", "0.25");
  NewCounter!("bottomnumber");
  DefMacro!("\\bottomfraction", "0.25");
  NewCounter!("totalnumber");
  DefMacro!("\\textfraction", "0.25");
  DefMacro!("\\floatpagefraction", "0.25");
  NewCounter!("dbltopnumber");
  DefMacro!("\\dbltopfraction", "0.7");
  DefMacro!("\\dblfloatpagefraction", "0.25");

  // Perl L404-414: float separators and extents
  DefRegister!("\\floatsep"        => Glue!("12.0pt plus 2.0pt minus 2.0pt"));
  DefRegister!("\\textfloatsep"    => Glue!("20.0pt plus 2.0pt minus 4.0pt"));
  DefRegister!("\\intextsep"       => Glue!("12.0pt plus 2.0pt minus 2.0pt"));
  DefRegister!("\\dblfloatsep"     => Glue!("12.0pt plus 2.0pt minus 2.0pt"));
  DefRegister!("\\dbltextfloatsep" => Glue!("20.0pt plus 2.0pt minus 4.0pt"));
  DefRegister!("\\@fptop"          => Glue::new(0));
  DefRegister!("\\@fpsep"          => Glue::new(0));
  DefRegister!("\\@fpbot"          => Glue::new(0));
  DefRegister!("\\@dblfptop"       => Glue::new(0));
  DefRegister!("\\@dblfpsep"       => Glue::new(0));
  DefRegister!("\\@dblfpbot"       => Glue::new(0));

  // Perl L415-417: figure rules (Lets to \relax)
  Let!("\\topfigrule", "\\relax");
  Let!("\\botfigrule", "\\relax");
  Let!("\\dblfigrule", "\\relax");

  //======================================================================
  // C.11.4 Splitting the input / C.13 Boxes
  // Perl: latex_base.pool.ltxml lines 454-486
  //======================================================================
  // \DeclareRobustCommand (Perl L454-456) — closure body uses
  // convert_latex_args from prelude
  DefPrimitive!("\\DeclareRobustCommand OptionalMatch:* SkipSpaces DefToken [Number][]{}",
  sub[(_star,cs,nargs,opt,body)] {
    let nargs = nargs.value_of();
    let cs_args = convert_latex_args(nargs, opt)?;
    DefMacro!(cs, cs_args, body, robust => true);
  });

  // savebox RawTeX block (Perl L457-486)
  TeX!(
    r#"""\def\newsavebox#1{\@ifdefinable{#1}{\newbox#1}}
  \DeclareRobustCommand\savebox[1]{%
    \@ifnextchar(%)
      {\@savepicbox#1}{\@ifnextchar[{\@savebox#1}{\sbox#1}}}%
  \DeclareRobustCommand\sbox[2]{\setbox#1\hbox{%
    \color@setgroup#2\color@endgroup}}
  \def\@savebox#1[#2]{%
    \@ifnextchar [{\@isavebox#1[#2]}{\@isavebox#1[#2][c]}}
  \long\def\@isavebox#1[#2][#3]#4{%
    \sbox#1{\@imakebox[#2][#3]{#4}}}
  \def\@savepicbox#1(#2,#3){%
    \@ifnextchar[%]
      {\@isavepicbox#1(#2,#3)}{\@isavepicbox#1(#2,#3)[]}}
  \long\def\@isavepicbox#1(#2,#3)[#4]#5{%
    \sbox#1{\@imakepicbox(#2,#3)[#4]{#5}}}
  \def\lrbox#1{%
    \edef\reserved@a{%
      \endgroup
      \setbox#1\hbox{%
        \begingroup\aftergroup}%
          \def\noexpand\@currenvir{\@currenvir}%
          \def\noexpand\@currenvline{\on@line}}%
    \reserved@a
      \@endpefalse
      \color@setgroup
        \ignorespaces}
  \def\endlrbox{\unskip\color@endgroup}
  \DeclareRobustCommand\usebox[1]{\leavevmode\copy #1\relax}
  """#
  );
  // latex.ltx:16368 saves the primitive before its robust `\underline` (between `\rule` and `\raisebox`); the dump
  // records it (`M \@@underline PA \underline`), Perl latex_base.pool.ltxml has no copy, so without a dump
  // `\@@underline` was undefined (KNOWN_PERL_ERRORS #987).
  Let!("\\@@underline", "\\underline");

  //======================================================================
  // Error/Warning/Info infrastructure
  // Perl: latex_base.pool.ltxml lines 516-593
  //======================================================================
  // `\ltx@hard@MessageBreak` moved to `latex_constructs_rust_only.rs`
  // (Rust-only; not in Perl latex_*.pool.ltxml).
  // Perl-parity: `\@onlypreamble`, `\GenericError/Warning/Info` are
  // closure-backed primitives defined in `latex_constructs.pool.ltxml`
  // (L5645-5648), not latex_base. Relocated there 2026-04-18 so they
  // survive the dump/base mutual-exclusivity flip.

  Let!("\\MessageBreak", "\\relax");
  TeX!(
    r"\gdef\PackageError#1#2#3{%
       \GenericError{%
           (#1)\@spaces\@spaces\@spaces\@spaces
        }{%
           Package #1 Error: #2%
        }{%
           See the #1 package documentation for explanation.%
        }{#3}%
     }
     \def\PackageWarning#1#2{%
       \GenericWarning{%
           (#1)\@spaces\@spaces\@spaces\@spaces
        }{%
           Package #1 Warning: #2%
        }%
     }
     \def\PackageWarningNoLine#1#2{%
       \PackageWarning{#1}{#2\@gobble}}
     \def\PackageInfo#1#2{%
       \GenericInfo{%
           (#1) \@spaces\@spaces\@spaces
        }{%
           Package #1 Info: #2%
        }%
     }
     \def\PackageNote#1#2{%
       \GenericWarning{%
           (#1) \@spaces\@spaces\@spaces
        }{%
           Package #1 Info: #2%
        }%
     }
     \def\PackageNoteNoLine#1#2{\PackageNote{#1}{#2\@gobble}}
     \def\ClassError#1#2#3{%
       \GenericError{%
           (#1) \space\@spaces\@spaces\@spaces
        }{%
           Class #1 Error: #2%
        }{%
           See the #1 class documentation for explanation.%
        }{#3}%
     }
     \def\ClassWarning#1#2{%
       \GenericWarning{%
           (#1) \space\@spaces\@spaces\@spaces
        }{%
           Class #1 Warning: #2%
        }%
     }
     \def\ClassWarningNoLine#1#2{%
       \ClassWarning{#1}{#2\@gobble}}
     \def\ClassInfo#1#2{%
       \GenericInfo{%
           (#1) \space\space\@spaces\@spaces
        }{%
           Class #1 Info: #2%
        }%
     }
     \def\@latex@error#1#2{%
       \GenericError{%
           \space\space\space\@spaces\@spaces\@spaces
        }{%
           LaTeX Error: #1%
        }{%
           See the LaTeX manual or LaTeX Companion for explanation.%
        }{#2}%
     }
     \def\@latex@warning#1{%
       \GenericWarning{%
           \space\space\space\@spaces\@spaces\@spaces
        }{%
           LaTeX Warning: #1%
        }%
     }
     \def\@latex@warning@no@line#1{%
       \@latex@warning{#1\@gobble}}
     \def\@latex@info#1{%
       \GenericInfo{%
           \@spaces\@spaces\@spaces
        }{%
           LaTeX Info: #1%
        }%
     }
     \def\@latex@info@no@line#1{%
       \@latex@info{#1\@gobble}}
     "
  );
  // `\hexnumber@`, `\on@line`, `\@warning`, `\@@warning`,
  // `\G@refundefinedtrue`, `\@nomath`, `\@font@warning` moved to
  // latex_constructs.rs (Perl L5653-5666). `\@latexbug` moved to
  // `latex_constructs_rust_only.rs`.

  //======================================================================
  // Perl: latex_base.pool.ltxml lines 601-608
  // Math chardef constants and fontenc load list
  //======================================================================
  TeX!(
    r"\chardef\@xxxii=32
    \mathchardef\@Mi=10001
    \mathchardef\@Mii=10002
    \mathchardef\@Miii=10003
    \mathchardef\@Miv=10004
    \def\@fontenc@load@list{\@elt{T1}\@elt{OT1}}"
  );

  // Perl L622-628: temp macros and script ratios
  def_macro_noop("\\@tempa")?;
  def_macro_noop("\\@tempb")?;
  def_macro_noop("\\@tempc")?;
  def_macro_noop("\\@gtempa")?;

  DefMacro!("\\defaultscriptratio", None, ".7");
  DefMacro!("\\defaultscriptscriptratio", None, ".5");

  // latex.ltx:15683-15698, over plain's (Perl's base has none)
  DefMacro!("\\active@math@prime", r"^\bgroup\prim@s");
  Let!(&T_ACTIVE!('\''), T_CS!("\\active@math@prime"));
  TeX!(
    r"\def\prim@s{\prime\futurelet\@let@token\pr@m@s}
\def\pr@m@s{%
  \ifx'\@let@token
    \expandafter\pr@@@s
  \else
    \ifx^\@let@token
      \expandafter\expandafter\expandafter\pr@@@t
    \else
      \egroup
    \fi
  \fi}
\def\pr@@@s#1{\prim@s}
\def\pr@@@t#1#2{#2\egroup}"
  );

  //======================================================================
  // Perl: latex_base.pool.ltxml lines 630-802
  // Large RawTeX block: registers, conditionals, iteration, lists
  //======================================================================
  TeX!(
    r"
    \long\def\loop#1\repeat{%
      \def\iterate{#1\relax\expandafter\iterate\fi}%
      \iterate%
      \let\iterate\relax}
    \newdimen\@ydim
    \let\@@hyph=\-
    \newbox\@arstrutbox
    \newbox\@begindvibox
    \newcount\@botnum
    \newdimen\@botroom
    \newcount\@chclass
    \newcount\@chnum
    \newdimen\@clnht
    \newdimen\@clnwd
    \newdimen\@colht
    \newcount\@colnum
    \newdimen\@colroom
    \newbox\@curfield
    \newbox\@curline
    \newcount\@currtype
    \newcount\@curtab
    \newcount\@curtabmar
    \newbox\@dashbox
    \newcount\@dashcnt
    \newdimen\@dashdim
    \newcount\@dbltopnum
    \newdimen\@dbltoproom
    \let\@dischyph=\-
    \newcount\@enumdepth
    \newcount\@floatpenalty
    \newdimen\@fpmin
    \newcount \@fpstype
    \newcount\@highpenalty
    \newcount\@hightab
    \newbox\@holdpg
    \newcount\@lastchclass
    \newbox\@leftcolumn
    \newbox\@linechar
    \newdimen\@linelen
    \newcount\@lowpenalty
    \newdimen\@maxdepth
    \newcount\@medpenalty
    \newdimen\@mparbottom \@mparbottom\z@
    \newcount\@mplistdepth
    \newcount\@multicnt
    \newcount\@nxttabmar
    \newbox\@outputbox
    \newdimen\@pagedp
    \newdimen\@pageht
    \newbox\@picbox
    \newdimen\@picht
    \newdimen \@reqcolroom
    \newskip\@rightskip \@rightskip \z@skip
    \newcount\@savsf
    \newdimen\@savsk
    \newcount\@secpenalty
    \def\@sqrt[#1]{\root #1\of}
    \newbox\@tabfbox
    \newcount\@tabpush
    \newdimen \@textfloatsheight
    \newdimen\@textmin
    \newcount\@topnum
    \newdimen\@toproom
    \newcount\@xarg
    \newdimen\@xdim
    \newcount\@yarg
    \newdimen\@ydim
    \newcount\@yyarg
    \newtoks\every@math@size
    \newif \if@fcolmade
    \newdimen\lower@bound
    \newcount\par@deathcycles
    \newdimen\upper@bound
    \newif\if@insert
    \newif\if@colmade
    \newif\if@specialpage   \@specialpagefalse
    \newif\if@firstcolumn   \@firstcolumntrue
    \newif\if@twocolumn     \@twocolumnfalse
    \newif\if@twoside       \@twosidefalse
    \newif\if@reversemargin \@reversemarginfalse
    \newif\if@mparswitch    \@mparswitchfalse
    \newcount\col@number    \@ne
    \newread\@inputcheck
    \newwrite\@unused
    \newwrite\@mainaux
    \newwrite\@partaux
    \let\@auxout=\@mainaux
    \openout\@mainaux\jobname.aux
    \newcount\@clubpenalty
    \@clubpenalty \clubpenalty
    \newif\if@filesw \@fileswtrue
    \newif\if@partsw \@partswfalse
    \def\@tempswafalse{\let\if@tempswa\iffalse}
    \def\@tempswatrue{\let\if@tempswa\iftrue}
    \let\if@tempswa\iffalse
    \newcount\@tempcnta
    \newcount\@tempcntb
    \newif\if@tempswa
    \newdimen\@tempdima
    \newdimen\@tempdimb
    \newdimen\@tempdimc
    \newbox\@tempboxa
    \newskip\@tempskipa
    \newskip\@tempskipb
    \newtoks\@temptokena
    \newskip\@flushglue \@flushglue = 0pt plus 1fil
    \newif\if@afterindent\@afterindenttrue
    \newbox\rootbox

    \newcount\@eqcnt
    \newcount\@eqpen
    % LaTeX 2021+: stack-trace verbosity counter for debug output.
    % Defined in TL `latex.ltx` (`\newcount\tracingstacklevels`). Papers
    % from arXiv occasionally tweak it directly (witness:
    % arXiv:2501.11294). Pre-bind here so paper-side
    % `\tracingstacklevels=...` doesn't surface as undefined-CS.
    \newcount\tracingstacklevels
    \newif\if@eqnsw\@eqnswtrue
    \newskip\@centering
    \@centering = 0pt plus 1000pt
    \let\@eqnsel=\relax

     \long\def\@whilenum#1\do #2{\ifnum #1\relax #2\relax\@iwhilenum{#1\relax
          #2\relax}\fi}
     \long\def\@iwhilenum#1{\ifnum #1\expandafter\@iwhilenum
              \else\expandafter\@gobble\fi{#1}}
     \long\def\@whiledim#1\do #2{\ifdim #1\relax#2\@iwhiledim{#1\relax#2}\fi}
     \long\def\@iwhiledim#1{\ifdim #1\expandafter\@iwhiledim
             \else\expandafter\@gobble\fi{#1}}
     \long\def\@whilesw#1\fi#2{#1#2\@iwhilesw{#1#2}\fi\fi}
     \long\def\@iwhilesw#1\fi{#1\expandafter\@iwhilesw
              \else\@gobbletwo\fi{#1}\fi}
    \def\@nnil{\@nil}
    \def\@fornoop#1\@@#2#3{}
    \long\def\@for#1:=#2\do#3{%
      \expandafter\def\expandafter\@fortmp\expandafter{#2}%
      \ifx\@fortmp\@empty \else
        \expandafter\@forloop#2,\@nil,\@nil\@@#1{#3}\fi}
    \long\def\@forloop#1,#2,#3\@@#4#5{\def#4{#1}\ifx #4\@nnil \else
           #5\def#4{#2}\ifx #4\@nnil \else#5\@iforloop #3\@@#4{#5}\fi\fi}
    \long\def\@iforloop#1,#2\@@#3#4{\def#3{#1}\ifx #3\@nnil
           \expandafter\@fornoop \else
          #4\relax\expandafter\@iforloop\fi#2\@@#3{#4}}
    \def\@tfor#1:={\@tf@r#1 }
    \long\def\@tf@r#1#2\do#3{\def\@fortmp{#2}\ifx\@fortmp\space\else
        \@tforloop#2\@nil\@nil\@@#1{#3}\fi}
    \long\def\@tforloop#1#2\@@#3#4{\def#3{#1}\ifx #3\@nnil
           \expandafter\@fornoop \else
          #4\relax\expandafter\@tforloop\fi#2\@@#3{#4}}
    \long\def\@break@tfor#1\@@#2#3{\fi\fi}
    \def\remove@to@nnil#1\@nnil{}
    \def\remove@angles#1>{\set@simple@size@args}
    \def\remove@star#1*{#1}
    \def\@defaultunits{\afterassignment\remove@to@nnil}

    \newif\ifmath@fonts \math@fontstrue
    \newbox\@labels
    \newif\if@inlabel \@inlabelfalse
    \newif\if@newlist   \@newlistfalse
    \newif\if@noparitem \@noparitemfalse
    \newif\if@noparlist \@noparlistfalse
    \newif\if@noitemarg \@noitemargfalse
    \newif\if@nmbrlist  \@nmbrlistfalse

    \def\glb@settings{}%
    "
  );
  // The inserts and the free list of float boxes, in latex.ltx's order (:16343, :17629, :20334-20352, :21365), so each
  // has the number it has in the format. Perl's base has `\newinsert\@mpfootins` and `\@kludgeins` (L666, L675) alone.
  TeX!(
    r"\count20=255
    \mathchardef\e@alloc@top=32767
    \let\e@alloc@chardef\mathchardef
    \let\float@count\e@alloc@top
    \chardef\e@insert@top255
    \gdef\e@ch@ck#1#2#3#4{%
      \ifnum#1<#2\else
        \ifnum#1=#2\relax
          \global#1\@cclvi
          \ifx\count#4\global\advance#1 10 \fi
        \fi
        \ifnum#1<#3\relax
        \else
          \errmessage{No room for a new \string#4}%
        \fi
      \fi}%
    \def\extrafloats#1{%
    \ifnum#1>\z@
    \count@\numexpr\float@count-1\relax
      \ifnum\count@<266 \ch@ck0\m@ne\insert\fi
      \ch@ck0\count@\count
      \ch@ck1\count@\dimen
      \ch@ck2\count@\skip
      \ch@ck4\count@\box
    \global\e@alloc@chardef\float@count\count@
    \global\expandafter\e@alloc@chardef
                \csname bx@\the\float@count\endcsname\float@count
    \@cons\@freelist{\csname bx@\the\float@count\endcsname}%
    \expandafter\extrafloats\expandafter{\the\numexpr#1-1\expandafter}%
    \fi}%
    \def\newinsert#1{%
    \@tempswafalse
    \global\advance\insc@unt\m@ne
    \ifnum\count10<\insc@unt
    \ifnum\count11<\insc@unt
    \ifnum\count12<\insc@unt
    \ifnum\count14<\insc@unt
      \@tempswatrue
    \fi\fi\fi\fi
    \if@tempswa
    \allocationnumber\insc@unt
    \else
    \global\advance\insc@unt\@ne
      \extrafloats\@ne
      \@next\@currbox\@freelist
        {\ifnum\@currbox<\e@insert@top
          \allocationnumber\@currbox
         \else
         \ch@ck0\m@ne\insert
         \fi}%
         {\ch@ck0\m@ne\insert}%
    \fi
    \global\chardef#1\allocationnumber
    \wlog{\string#1=\string\insert\the\allocationnumber}%
    }
    \newinsert\@mpfootins
    \newinsert\footins
    \let\@elt\newinsert
    \def\@freelist{%
      \@elt\bx@A\@elt\bx@B\@elt\bx@C\@elt\bx@D\@elt\bx@E
      \@elt\bx@F\@elt\bx@G\@elt\bx@H\@elt\bx@I\@elt\bx@J
      \@elt\bx@K\@elt\bx@L\@elt\bx@M\@elt\bx@N
      \@elt\bx@O\@elt\bx@P\@elt\bx@Q\@elt\bx@R
      \@elt\bx@S\@elt\bx@T\@elt\bx@U\@elt\bx@V
      \@elt\bx@W\@elt\bx@X\@elt\bx@Y\@elt\bx@Z
      \@elt\bx@AA\@elt\bx@BB\@elt\bx@CC\@elt\bx@DD\@elt\bx@EE
      \@elt\bx@FF\@elt\bx@GG\@elt\bx@HH\@elt\bx@II\@elt\bx@JJ
      \@elt\bx@KK\@elt\bx@LL\@elt\bx@MM\@elt\bx@NN
      \@elt\bx@OO\@elt\bx@PP\@elt\bx@QQ\@elt\bx@RR
      \@elt\bx@SS\@elt\bx@TT\@elt\bx@UU\@elt\bx@VV
      \@elt\bx@WW\@elt\bx@XX\@elt\bx@YY\@elt\bx@ZZ}
    \@freelist
    \let\@elt\relax
    \newinsert\@kludgeins"
  );

  //======================================================================
  // Perl L809: \loggingall
  //======================================================================
  // `\loggingoutput`, `\tracingfonts`, `\showoverfull`, `\showoutput`
  // moved to latex_constructs.rs (Perl L5676-5679); only `\loggingall`
  // belongs here per Perl L809.
  def_macro_noop("\\loggingall")?;
  // `\wlog` moved to `latex_constructs_rust_only.rs`.

  //======================================================================
  // Perl L829-863: Expl3 / L3 hook stubs + kernel conditionals
  // (moved from latex_semi_undocumented.rs)
  //======================================================================

  // Perl-parity: `\@ifnextchar` and `\kernel@ifnextchar` are
  // defined in latex_constructs.pool.ltxml L5687 (closure-backed, can't
  // round-trip through the dump). Relocated there 2026-04-18.
  // (upstream #2833 removed the mistaken kernel `\@ifnext` alias; it is
  // deliberately not defined here.)

  // Perl-parity: `\makeatletter` / `\makeatother` are defined in
  // latex_constructs.pool.ltxml L5765-5766. Relocated there 2026-04-18.

  // L3 hook stubs — Perl latex_base L829-855
  // Perl L829: DefMacroI(T_CS('\hook_gput_code:nnn'), '{}{}{}', '');
  // Use the `DefMacroI`-style branch (`$cs:expr, $parameters:literal,
  // $expansion:literal`) via `T_CS!` so the CS name is built as a single
  // pre-tokenized Token — bypassing the string-prototype tokenizer which
  // would otherwise split on `_` (SUB) and `:` (OTHER) under default
  // catcodes.
  DefMacro!(T_CS!("\\hook_gput_code:nnn"), "{}{}{}", "");
  def_macro_noop("\\NewHook{}")?;
  def_macro_noop("\\NewReversedHook{}")?;
  def_macro_noop("\\NewMirroredHookPair{}{}")?;
  def_macro_noop("\\ActivateGenericHook{}")?;
  def_macro_noop("\\DisableGenericHook{}")?;
  def_macro_noop("\\AddToHook{}[]{}")?;
  def_macro_noop("\\AddToHookNext{}{}")?;
  def_macro_noop("\\ClearHookNext{}")?;
  def_macro_noop("\\RemoveFromHook{}[]")?;
  def_macro_noop("\\SetDefaultHookLabel{}")?;
  def_macro_noop("\\PushDefaultHookLabel{}")?;
  def_macro_noop("\\PopDefaultHookLabel")?;
  def_macro_noop("\\UseHook{}")?;
  def_macro_noop("\\UseOneTimeHook{}")?;
  def_macro_noop("\\ShowHook{}")?;
  def_macro_noop("\\LogHook{}")?;
  def_macro_noop("\\DebugHooksOn")?;
  def_macro_noop("\\DebugHooksOff")?;
  def_macro_noop("\\DeclareHookRule{}{}{}{}")?;
  def_macro_noop("\\DeclareDefaultHookRule{}{}{}")?;
  def_macro_noop("\\ClearHookRule{}{}{}")?;
  DefMacro!("\\IfHookEmptyTF{}{}{}", "#3");
  DefMacro!("\\IfHookExistsTF{}{}{}", "#3");
  DefMacro!("\\MakeTextLowercase", "\\lowercase");
  DefMacro!("\\MakeTextUppercase", "\\uppercase");

  // Perl latex_base L856-862: kernel conditionals and Lets
  DefConditional!("\\if@includeinrelease");
  Let!("\\@kernel@after@enddocument", "\\@empty");
  Let!("\\@kernel@after@enddocument@afterlastpage", "\\@empty");
  Let!("\\@kernel@before@begindocument", "\\@empty");
  Let!("\\@kernel@after@begindocument", "\\@empty");
  Let!("\\conditionally@traceon", "\\@empty");
  Let!("\\conditionally@traceoff", "\\@empty");

  //======================================================================
  // Additional base definitions not in Perl's latex_base but needed early
  //======================================================================

  // Perl-parity: `\check@mathfonts`, `\fontsize`, `\@setfontsize` are
  // defined in latex_constructs.pool.ltxml L5670-5673 (serialize-able
  // token-list bodies). Relocated there 2026-04-18 — required to fix
  // the `\fontsize` undefined error under LATEXML_DUMP_ONLY=1 where
  // the dump reader's @-internal safety filter rejects public-CS
  // macros whose definitions normally come from `_base.rs`.

  // Class internals used by raw TeX classes
  // `\@bls` moved to `latex_constructs_rust_only.rs`.
  // `\@maxlistdepth` also in `latex_constructs_rust_only.rs`.

  // LaTeX kernel: \nofiles
  DefMacro!("\\nofiles", "\\@fileswfalse");

  // The following Perl-latex_constructs entries previously lived here
  // and were misplaced; all have been relocated to latex_constructs.rs
  // (Phase 25 cleanup, 2026-04-27):
  //   * Aux file stubs (Perl L5796-5800)
  //   * `\ignorespacesafterend`/`\mathgroup`/`\mathalpha` (Perl L5803-5805)
  //   * Hyphenation `\newlanguage\l@*` (Perl L5836-5886)
});
