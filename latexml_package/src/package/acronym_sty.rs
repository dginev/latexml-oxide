use std::cell::RefCell;

use crate::{
  engine::latex_constructs::{adjust_backmatter_element, note_backmatter_element},
  prelude::*,
};

/// Close the list's open entry, its item text trimmed as a paragraph's is: its `definition` phrase stays open after
/// `\acro` and `\item` to take the text that follows, and does not close by itself (a block in it is an inline block).
fn close_open_entry(document: &mut Document) -> Result<()> {
  if let Some(phrase) = document.maybe_close_element("ltx:glossaryphrase")? {
    document.trim_node_whitespace(&phrase)?;
    document.maybe_close_element("ltx:glossaryentry")?;
  }
  Ok(())
}

thread_local! {
  /// The insertion point a definition in the list left ([`leave_open_entry`]), until it is constructed.
  static ENTRY_POINT: RefCell<Option<Node>> = const { RefCell::new(None) };
}

/// A definition written in the list (`\acrodef`, `\acroplural`, …) is no text of the open entry: it is constructed
/// from the list, where it floats out to the glossary as before any entry, and the entry's text goes on after it.
fn leave_open_entry(document: &mut Document) -> Result<()> {
  // Every use writes the point, so a node an aborted conversion left on this thread is never returned to.
  ENTRY_POINT.set(None);
  if document.is_closeable("ltx:glossaryphrase").is_some() {
    let point = document.float_to_element("ltx:glossaryentry", false)?;
    ENTRY_POINT.set(point);
  }
  Ok(())
}

fn return_to_open_entry(document: &mut Document) {
  if let Some(point) = ENTRY_POINT.with_borrow_mut(Option::take) {
    document.set_node(&point);
  }
}

LoadDefinitions!({
  // acronym.sty:46 `\RequirePackage{suffix,xstring}`, for a paper's own `\IfEqCase`, `\IfStrEq`, `\WithSuffix` (2508.18082,
  // 2603.19019, 2603.19020, 2603.19021, 2607.19293). No bindings: read raw, only where styles are (acmart_cls.rs).
  if lookup_bool("INCLUDE_STYLES") {
    RequirePackage!("suffix");
    RequirePackage!("xstring");
  }
  //======================================================================
  // Font wrappers — identity by default
  def_macro_identity("\\acsfont{}")?;
  def_macro_identity("\\acffont{}")?;
  def_macro_identity("\\acfsfont{}")?;

  // Package flags
  DefConditional!("\\ifAC@footnote");
  DefConditional!("\\ifAC@nohyperlinks");
  DefConditional!("\\ifAC@printonlyused");
  DefConditional!("\\ifAC@withpage");
  DefConditional!("\\ifAC@smaller");
  DefConditional!("\\ifAC@dua"); // dua = don't use acronyms
  DefConditional!("\\ifAC@nolist");
  DefConditional!("\\ifAC@starred");

  def_macro_noop("\\AC@placelabel{}")?;

  // acronym.sty:44-84: the options set their switches; `smaller` also loads relsize, whose `\textsmaller` sets the
  // short forms (`\acsfont`) and whose `\smaller` the document may use itself (1806.02261's `\acro{\smaller KLD}`).
  DeclareOption!("footnote", "\\AC@footnotetrue");
  DeclareOption!("nohyperlinks", "\\AC@nohyperlinkstrue");
  DeclareOption!("printonlyused", "\\AC@printonlyusedtrue");
  DeclareOption!("withpage", "\\AC@withpagetrue");
  DeclareOption!("smaller", "\\AC@smallertrue");
  DeclareOption!("dua", "\\AC@duatrue");
  DeclareOption!("nolist", "\\AC@nolisttrue\\AC@nohyperlinkstrue");
  for option in ["printonlyreused", "nolinebreak", "noacroprefix"] {
    DeclareOption!(option, None);
  }
  ProcessOptions!();
  RawTeX!(r"\ifAC@smaller\RequirePackage{relsize}\def\acsfont#1{\textsmaller{#1}}\fi");

  //======================================================================
  // Whether an acronym is used or not
  DefPrimitive!("\\lx@AC@used{}", sub[(id)] {
    let key = s!("ACROUSED@{}", id.to_string());
    if !lookup_bool(&key) {
      assign_value(&key, true, Some(Scope::Global));
      push_value("ACROUSED", Stored::from(key))?;
    }
  });
  DefMacro!("\\lx@AC@ifused{}{}{}", sub[(id, used, unused)] {
    Ok(if lookup_bool(&s!("ACROUSED@{}", id.to_string())) { used } else { unused })
  });
  DefPrimitive!("\\AC@logged{}", sub[(_id)] {}); // no-op

  // acronym.sty:763-765, :172-179 (`\AC@clearlist`).
  DefMacro!("\\acused{}", "\\lx@AC@used{#1}");
  DefMacro!("\\acronymused{}", "\\AC@logged{#1}");
  DefPrimitive!("\\acresetall", {
    if let Some(used) = lookup_vecdeque("ACROUSED") {
      for key in used {
        assign_value(&key.to_string(), false, Some(Scope::Global));
      }
    }
    assign_value("ACROUSED", Stored::None, Some(Scope::Global));
  });

  //======================================================================
  // Acronyms in the Text

  // \lx@acronym{acronym}{listname}{showform}.
  // Perl acronym.sty.ltxml has `enterHorizontal=>1`. Same vertical-
  // mode-leak class as hyperref \url cycle 87 / xcolor \fcolorbox
  // cycle 91: a bare `\ac{ABC}` between paragraphs at top level
  // emits <ltx:glossaryref> outside any <ltx:p>, producing a
  // structurally invalid block-level glossaryref node.
  // An acronym's key is a name (acronym.sty builds `\csname fn@#1\endcsname` from it), never typeset, so the
  // constructors read it Semiverbatim: `\acro{gcc_phat}[GCC-PHAT]{…}` raised "Script _ can only appear in math mode"
  // where pdflatex is silent (2003.05548, 2603.23723; Perl acronym.sty.ltxml:60, :164, :177, :197 digests it).
  DefConstructor!("\\lx@acronym Undigested Semiverbatim {}{}",
    "<ltx:glossaryref key='#2' inlist='#3' show='#4'/>",
    mode => "text", enter_horizontal => true,
    reversion => "#1{#2}"
  );

  DefMacro!("\\AC@acs{}", "\\lx@acronym{\\acs}{#1}{acronym}{short}");
  DefMacro!("\\AC@acl{}", "\\lx@acronym{\\acl}{#1}{acronym}{long}");
  DefMacro!(
    "\\AC@acsp{}",
    "\\lx@acronym{\\acsp}{#1}{acronym}{short-plural}"
  );
  DefMacro!(
    "\\AC@aclp{}",
    "\\lx@acronym{\\aclp}{#1}{acronym}{long-plural}"
  );
  DefMacro!(
    "\\AC@acsi{}",
    "\\lx@acronym{\\acsi}{#1}{acronym}{short-indefinite}"
  );
  DefMacro!(
    "\\AC@aclI{}",
    "\\lx@acronym{\\aclI}{#1}{acronym}{long-indefinite}"
  );

  // acronym.sty:440 `\AC@get{\fn@<key>}{\@firstoftwo or \@secondoftwo}{<key>}` prints the short or the long form, which
  // a document's own `\AC@acs` calls to drop the `\mbox` (1912.02083).
  RawTeX!(
    r"\newcommand*\AC@get[3]{\ifx#2\@secondoftwo\lx@acronym{\acl}{#3}{acronym}{long}\else\lx@acronym{\acs}{#3}{acronym}{short}\fi}"
  );

  // Short form
  DefMacro!(
    "\\acs OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\acsa"
  );
  DefMacro!("\\acsa{}", "\\@acs{#1}");
  DefMacro!(
    "\\@acs{}",
    "\\acsfont{\\AC@acs{#1}}\\ifAC@starred\\else\\AC@logged{#1}\\fi"
  );

  // Long form
  DefMacro!(
    "\\acl OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\@acl"
  );
  DefMacro!(
    "\\@acl{}",
    "\\acsfont{\\AC@acl{#1}}\\ifAC@starred\\else\\AC@logged{#1}\\fi"
  );

  // Full form: Long (short)
  DefMacro!(
    "\\acf OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\acfa"
  );
  DefMacro!("\\acfa{}", "\\@acf{#1}");
  DefMacro!(
    "\\@acf{}",
    "\\ifAC@footnote\\acsfont{\\AC@acs{#1}}\\footnote{\\AC@placelabel{#1} \\AC@acl{#1}}\n\\else\\acffont{\\AC@placelabel{#1} \\AC@acl{#1} \\acfsfont{(\\acsfont{\\AC@acs{#1}})}}\\fi\n\\ifAC@starred\\else\\lx@AC@used{#1}\\fi"
  );

  // Italicized long (short)
  DefMacro!(
    "\\acfi OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\acfia"
  );
  DefMacro!(
    "\\acfia{}",
    "{\\itshape\\AC@acl{#1} }(\\ifAC@starred\\acs*{#1}\\else\\lx@AC@used{#1}\\acs{#1}\\fi)"
  );

  // Italicized long plural (short plural), acronym.sty:741-753.
  DefMacro!(
    "\\acfip OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\acfipa"
  );
  DefMacro!(
    "\\acfipa{}",
    "{\\itshape\\AC@aclp{#1} }(\\ifAC@starred\\acsp*{#1}\\else\\lx@AC@used{#1}\\acsp{#1}\\fi)"
  );

  // Auto form: only the full form marks the acronym used, and not starred (acronym.sty:600-609, `\AC@placelabel` :554-562).
  DefMacro!(
    "\\ac OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\@ac"
  );
  DefMacro!(
    "\\@ac{}",
    "\\ifAC@dua\\ifAC@starred\\acl*{#1}\\else\\acl{#1}\\fi\\else\\lx@AC@ifused{#1}{\\ifAC@starred\\acs*{#1}\\else\\acs{#1}\\fi}{\\ifAC@starred\\acf*{#1}\\else\\acf{#1}\\fi}\\fi"
  );

  // Capital-first forms. acronym.sty (v1.50) defines `\Acl` (:470), `\Acf` (:566), `\Ac` (:598), `\Aclp` (:655),
  // `\Acfp` (:665), `\Acp` (:697), `\Acfi` (:721), `\Acfip` (:743), `\Aclu` (:772), `\AC@Acl` (:452) and `\AC@Aclp`
  // (:414) capitalising the first letter; the binding lets each to its lower-case form, losing the capital (Perl's binding defines none;
  // KNOWN_PERL_ERRORS #490). Witnesses 2402.03202 (`\Ac`), 2509.12083 (`\Acf`), 2609.00863 and
  // 2406.11493 (`\Acp`, 62t).
  //
  // PERL-FAITHFUL: defer the aliases to `\AtBeginDocument` and guard
  // each with `\@ifundefined`. Pre-defining at binding-load time
  // shadows user `\newcommand{\Ac}{...}` (e.g. 1102.0244 defines
  // `\Ac` as `\{A(k)\}` for math notation) — our
  // `is_definable_latex` then refuses the user's redefinition,
  // leaving `\Ac` pointing at `\ac` and cascading `\lx@acronym`
  // mode-mismatch errors in `$\Ac$` math contexts. Perl emits no
  // `\Ac` default at all (acronym papers using `\Ac` undefined just
  // error there); we provide it only as a deferred-default so the
  // common case still works without trampling user redefinitions.
  raw_tex(
    "\\AtBeginDocument{\
       \\@ifundefined{Ac}{\\let\\Ac\\ac}{}\
       \\@ifundefined{Acf}{\\let\\Acf\\acf}{}\
       \\@ifundefined{Acl}{\\let\\Acl\\acl}{}\
       \\@ifundefined{Acs}{\\let\\Acs\\acs}{}\
       \\@ifundefined{Acfi}{\\let\\Acfi\\acfi}{}\
       \\@ifundefined{Acp}{\\let\\Acp\\acp}{}\
       \\@ifundefined{Aclp}{\\let\\Aclp\\aclp}{}\
       \\@ifundefined{Acfp}{\\let\\Acfp\\acfp}{}\
       \\@ifundefined{Aclu}{\\let\\Aclu\\aclu}{}\
       \\@ifundefined{Acfip}{\\let\\Acfip\\acfip}{}}",
  )?;

  // Indefinite article form
  DefMacro!(
    "\\iac OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\@iac"
  );
  DefMacro!(
    "\\Iac OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\@Iac"
  );
  // acronym.sty:624-637 `\@iaci{<acronym>}`, the indefinite article `\iac`/`\Iac` put before the acronym:
  // the one `\acrodefindefinite`/`\newacroindefinite` gave it (`\fn@<acronym>@IL` before the long form,
  // the first use or under `dua`; `\fn@<acronym>@IS` once used), else "a"; `\@firstupper@maybe` (:212-218)
  // capitalizes it under `\ifAC@upper`. :208-211 `\@firstupper{<text>}` capitalizes the first character
  // of its expansion (xstring's `\StrSplit`), as `\Iac` uses it. Perl's binding calls both and defines
  // neither (acronym.sty.ltxml:103-118, the definition commented out). Run 340: `\@iaci` 110, `\@firstupper`
  // 11 first errors (witnesses 1904.05584, 2406.06101, 2406.05175, 2407.19212, 1708.09121, 2411.15479).
  DefConditional!("\\ifAC@upper");
  RawTeX!(
    r"\newcommand*{\@iaci}[1]{\ifcsname fn@#1@IL\endcsname%
\ifAC@dua\@firstupper@maybe{\csname fn@#1@IL\endcsname}%
\else\lx@AC@ifused{#1}{\csname fn@#1@IS\endcsname}{\@firstupper@maybe{\csname fn@#1@IL\endcsname}}\fi%
\else a\fi}
\newcommand{\@firstupper@maybe}{\ifAC@upper\expandafter\@firstupper\else\expandafter\@firstofone\fi}
\newcommand{\@firstupper}[1]{\begingroup\protected@edef\lx@AC@tmp{#1}\expandafter\lx@AC@firstupper\lx@AC@tmp\@empty\@nil}
\def\lx@AC@firstupper#1#2\@nil{\endgroup\MakeUppercase{#1}#2}"
  );
  // acronym.sty:127 `\AtBeginDocument{\providecommand\texorpdfstring[2]{#1}}` — the package's own
  // `\texorpdfstring`, which papers loading acronym without hyperref call (run 340: 17 first errors,
  // witnesses 2508.18123, 2406.15258, 2303.16307).
  RawTeX!(
    r"\AtBeginDocument{\providecommand\texorpdfstring[2]{#1}\providecommand\pdfstringdefDisableCommands[1]{}}"
  );
  DefMacro!(
    "\\@iac{}",
    "\\@iaci{#1} \\ifAC@starred\\ac*{#1}\\else\\ac{#1}\\fi"
  );
  DefMacro!(
    "\\@Iac{}",
    "\\@firstupper{\\@iaci{#1}} \\ifAC@starred\\ac*{#1}\\else\\ac{#1}\\fi"
  );

  // Plural forms
  DefMacro!(
    "\\acsp OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\acspa"
  );
  DefMacro!("\\acspa{}", "\\@acsp{#1}");
  DefMacro!(
    "\\@acsp{}",
    "\\acsfont{\\AC@acsp{#1}}\\ifAC@starred\\else\\AC@logged{#1}\\fi"
  );

  DefMacro!(
    "\\aclp OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\@aclp"
  );
  DefMacro!(
    "\\@aclp{}",
    "\\AC@aclp{#1}\\ifAC@starred\\else\\AC@logged{#1}\\fi"
  );

  DefMacro!(
    "\\acfp OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\acfpa"
  );
  DefMacro!("\\acfpa{}", "\\@acfp{#1}");
  DefMacro!(
    "\\@acfp{}",
    "\\ifAC@footnote\\acsfont{\\AC@acsp{#1}}\\footnote{\\AC@placelabel{#1}\\AC@aclp{#1}}\n\\else\\acffont{\\AC@placelabel{#1}\\AC@aclp{#1} \\acfsfont{(\\acsfont{\\AC@acsp{#1}})}}\\fi\n\\ifAC@starred\\else\\lx@AC@used{#1}\\fi"
  );

  DefMacro!(
    "\\acp OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\@acp"
  );
  // The full form at first, as `\ac` (acronym.sty:699-708); Perl prints the long plural alone (KNOWN_PERL_ERRORS #490).
  DefMacro!(
    "\\@acp{}",
    "\\ifAC@dua\\ifAC@starred\\aclp*{#1}\\else\\aclp{#1}\\fi\\else\\lx@AC@ifused{#1}{\\ifAC@starred\\acsp*{#1}\\else\\acsp{#1}\\fi}{\\ifAC@starred\\acfp*{#1}\\else\\acfp{#1}\\fi}\\fi"
  );

  DefMacro!(
    "\\acsu OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\acsua"
  );
  DefMacro!(
    "\\acsua{}",
    "\\ifAC@starred\\acs*{#1}\\else\\acs{#1}\\fi\\acused{#1}"
  );
  DefMacro!(
    "\\aclu OptionalMatch:*",
    "\\ifx.#1.\\AC@starredfalse\\else\\AC@starredtrue\\fi\\aclua"
  );
  DefMacro!(
    "\\aclua{}",
    "\\ifAC@starred\\acl*{#1}\\else\\acl{#1}\\fi\\acused{#1}"
  );

  //======================================================================
  // Defining Acronyms
  // (`\acrodef` in the list defines and prints nothing, acronym.sty:231-238; Perl's is the item: KNOWN_PERL_ERRORS #1657)
  DefEnvironment!("{acronym}[]",
    "<ltx:glossary lists='acronym' class='ltx_acronym'><ltx:glossarylist>#body</ltx:glossarylist></ltx:glossary>",
    before_digest => {
      Let!("\\acro", "\\lx@acro@item");
      Let!("\\acroextra", "\\@firstofone");
      Let!("\\item", "\\lx@acro@list@item");
    },
    before_digest_end => { digest(Tokens!(T_CS!("\\lx@acro@end@entry")))? },
    after_digest => sub[whatsit] {
      note_backmatter_element(whatsit, "ltx:glossary");
    },
    before_construct => sub[doc, whatsit] {
      adjust_backmatter_element(doc, whatsit)?;
    }
  );

  // acronym.sty:252, :257: it prints in the list alone.
  def_macro_noop("\\acroextra{}")?;

  // \lx@acro@item{key}{short}{long}
  DefMacro!(
    "\\lx@acro@item{}[]{}",
    "\\lx@acro@@item{#1}{\\if\\relax\\detokenize{#2}\\relax#1\\else#2\\fi}{#3}"
  );
  DefMacro!(
    "\\lx@acro@@item{}{}{}",
    "\\lx@acro@@@item{#1}{#2}{#3}{{\\let\\acroextra\\@gobble #2}}{{\\let\\acroextra\\@gobble #3}}"
  );
  // The environment is a list (acronym.sty:239-257 `AC@deflist`, `\acro`'s `\item`): what follows an entry, up to the
  // next `\acro`, `\item` or the end, is that item's text, here the entry's open `definition` phrase; an author's own
  // `\item[label]` is an entry too (2207.00849, 2209.02052; Perl errs, KNOWN_PERL_ERRORS #1723).
  DefConstructor!(
    "\\lx@acro@@@item Semiverbatim {}{}{}{}",
    "<ltx:glossaryentry inlist='acronym' key='#1'>\
     <ltx:glossaryphrase role='label'>#2</ltx:glossaryphrase>\
     <ltx:glossaryphrase role='short'>#4</ltx:glossaryphrase>\
     <ltx:glossaryphrase role='long'>#5</ltx:glossaryphrase>\
     <ltx:glossaryphrase role='definition'>#3",
    before_construct => sub[document, _whatsit] { close_open_entry(document)?; }
  );
  DefMacro!("\\lx@acro@list@item []", "\\lx@acro@list@@item{#1}");
  DefConstructor!(
    "\\lx@acro@list@@item {}",
    "<ltx:glossaryentry>\
     ?#1(<ltx:glossaryphrase role='label'>#1</ltx:glossaryphrase>)()\
     <ltx:glossaryphrase role='definition'>",
    before_construct => sub[document, _whatsit] { close_open_entry(document)?; }
  );
  DefConstructor!("\\lx@acro@end@entry", sub[document, _args, _props] { close_open_entry(document)?; });
  Tag!("ltx:glossaryentry", after_close => sub[document, node] {
    document.generate_id(node, "")?;
  });

  // A preamble definition (a macro's in acronym.sty:225-229) is queued to `\begin{document}`, its key expanded at once,
  // its long form run in a group (OXIDIZED_DESIGN_DIVERGENCES #293). Witnesses 2309.14859, 2110.04717, 2511.23135,
  // 2409.11305, 2602.21037, 1211.2618.
  RawTeX!(
    r"\newif\iflx@acro@defer \global\lx@acro@defertrue
\def\lx@acro@define{\iflx@acro@defer\expandafter\lx@acro@push\else\expandafter\lx@acro@now\fi}
\def\lx@acro@push#1{\lx@queue@gpush{acronym}{{#1}}}\def\lx@acro@now#1{{#1}}
\AtBeginDocument{\global\lx@acro@deferfalse\lx@queue@use{acronym}\lx@queue@clear{acronym}}"
  );
  // acronym.sty writes a definition to the .aux with `\protected@write` (:235, :354, :382-403), expanding it at the call;
  // its `\newacro…` form stores the text as typed (:228, :349, :369-373).
  RawTeX!(
    r"\long\def\lx@acro@written#1#2{\protected@edef\lx@acro@args{#2}\expandafter#1\lx@acro@args}"
  );
  // The written short form is read back as a braced argument, not up to the first `]`: today's expandable
  // `\MakeUppercase` leaves `[]` in it, where the robust one of the paper's year passed whole (1403.3425,
  // `\acrodef{VME}[\allcaps{vme}]{…}`; OXIDIZED_DESIGN_DIVERGENCES #1624).
  DefMacro!(
    "\\acrodef{}[]{}",
    "\\lx@acro@written\\lx@acro@newacro{{#1}{#2}{#3}}"
  );
  DefMacro!(
    "\\newacro ExpandedPartially []{}",
    "\\lx@acro@newacro{#1}{#2}{#3}"
  );
  DefMacro!(
    "\\lx@acro@newacro{}{}{}",
    "\\lx@acro@define{\\lx@acro@@def{#1}{\\if\\relax\\detokenize{#2}\\relax#1\\else#2\\fi}{#3}}"
  );
  DefMacro!(
    "\\lx@acro@@def{}{}{}",
    "\\lx@acro@@@def{#1}{#2}{#3}{{\\let\\acroextra\\@gobble #2}}{{\\let\\acroextra\\@gobble #3}}"
  );
  // ^ float-up, as for the plural below: `\newacro` inside `{acronym}` defines and prints no item (acronym.sty:225-229;
  // 2210.15428, 2102.06220; Perl errs, KNOWN_PERL_ERRORS #1657)
  DefConstructor!(
    "\\lx@acro@@@def Semiverbatim {}{}{}{}",
    "^ <ltx:glossarydefinition inlist='acronym' key='#1'>\
     <ltx:glossaryphrase role='label'>#2</ltx:glossaryphrase>\
     <ltx:glossaryphrase role='short'>#4</ltx:glossaryphrase>\
     <ltx:glossaryphrase role='long'>#5</ltx:glossaryphrase>\
     <ltx:glossaryphrase role='definition'>#3</ltx:glossaryphrase>\
     </ltx:glossarydefinition>",
    before_construct => sub[document, _whatsit] { leave_open_entry(document)?; },
    after_construct => sub[document, _whatsit] { return_to_open_entry(document); }
  );
  Tag!("ltx:glossarydefinition", after_close => sub[document, node] {
    document.generate_id(node, "")?;
  });

  // `\acro` is the acronym environment's (acronym.sty:254 `\providecommand*{\acro}{\AC@acro}` in `\acronym`, its
  // group), undefined outside it as in pdflatex: Perl's `\acro` = `\acrodef` here (acronym.sty.ltxml:189) took the
  // tokens after an outside `\acro{\smaller KLD}` for its long form, in a display's superscript (1806.02261: the
  // IEEEeqnarray rows broken, four labels lost). KNOWN_PERL_ERRORS #1176.

  // Non-standard definite articles
  DefMacro!(
    "\\lx@acro@phrase{}{}{}",
    "{\\let\\acroextra\\@gobble\\lx@@acro@phrase{#1}{#2}{#3}}"
  );
  // ^ float-up: glossarydefinition floats out of glossarylist to glossary
  DefConstructor!(
    "\\lx@@acro@phrase Semiverbatim {}{}",
    "^ <ltx:glossarydefinition inlist='acronym' key='#1'>\
     <ltx:glossaryphrase role='#2'>#3</ltx:glossaryphrase>\
     </ltx:glossarydefinition>",
    before_construct => sub[document, _whatsit] { leave_open_entry(document)?; },
    after_construct => sub[document, _whatsit] { return_to_open_entry(document); }
  );

  // The indefinite articles are also `\fn@<acronym>@IS`/`@IL`, which `\@iaci` reads: acronym.sty:348-351
  // `\newacroindefinite` defines them, `\acrodefindefinite` (:352-356) through the .aux (one pass here).
  DefMacro!(
    "\\acrodefindefinite{}{}{}",
    "\\lx@acro@written\\newacroindefinite{{#1}{#2}{#3}}"
  );
  DefMacro!(
    "\\newacroindefinite ExpandedPartially {}{}",
    "\\expandafter\\gdef\\csname fn@#1@IS\\endcsname{#2}\\expandafter\\gdef\\csname fn@#1@IL\\endcsname{#3}\\lx@acro@define{\\lx@acro@phrase{#1}{short-indefinite}{#2}\\lx@acro@phrase{#1}{long-indefinite}{#3}}"
  );
  Let!("\\acroindefinite", "\\acrodefindefinite");

  // Non-standard plural forms
  // Without `[short]` only the long plural is set, and the short form takes an "s" (acronym.sty:363-374, :419-425);
  // `\acroplural` of the list sets the short form as its plural (:401-406).
  DefMacro!(
    "\\acroplural{}[]{}",
    "\\lx@acro@written\\lx@acro@plural{{#1}{#2}{#3}}"
  );
  DefMacro!(
    "\\lx@acro@plural ExpandedPartially {}{}",
    "\\lx@acro@define{\\lx@acro@phrase{#1}{short-plural}{\\if\\relax\\detokenize{#2}\\relax#1\\else#2\\fi}\\lx@acro@phrase{#1}{long-plural}{#3}}"
  );
  DefMacro!(
    "\\acrodefplural{}[]{}",
    "\\lx@acro@written\\lx@acro@newacroplural{{#1}{#2}{#3}}"
  );
  DefMacro!(
    "\\newacroplural ExpandedPartially []{}",
    "\\lx@acro@newacroplural{#1}{#2}{#3}"
  );
  DefMacro!(
    "\\lx@acro@newacroplural{}{}{}",
    "\\if\\relax\\detokenize{#2}\\relax\\lx@acro@define{\\lx@acro@phrase{#1}{long-plural}{#3}}\\else\\lx@acro@plural{#1}{#2}{#3}\\fi"
  );

  // acronym.sty gives these commands their starred forms with suffix.sty's `\WithSuffix` (acronym.sty:596-…), which
  // redefines each one `\protected\def` (suffix.sty:53): they pass an expanding read whole. siunitx's `S` cell
  // `\protected@edef`s its text (siunitx.sty:5730-5741), and `\ac{MAE}` there expanded its star test and `\newif`
  // switch: "Missing `\fi`", the table left open (witness 2607.15705). The capital forms are let to these at
  // `\begin{document}` (above) and keep the flag. Guard
  // `perfect_kernel_batch80a::acronym_commands_pass_a_siunitx_column_whole`.
  for name in [
    "ac", "Ac", "acf", "Acf", "acfi", "Acfi", "acfip", "Acfip", "acfp", "Acfp", "acl", "Acl",
    "aclp", "Aclp", "aclu", "Aclu", "acp", "Acp", "acs", "acsp", "acsu", "iac", "Iac",
  ] {
    if let Some(Stored::Expandable(definition)) = lookup_meaning(&T_CS!(&format!("\\{name}"))) {
      let mut definition = (*definition).clone();
      definition.is_protected = true;
      install_definition(definition, None);
    }
  }
});
