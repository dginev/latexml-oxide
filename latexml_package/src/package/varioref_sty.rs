use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: varioref.sty.ltxml
  // INCOMPLETE IMPLEMENTATION (as in Perl)
  // Perl varioref.sty.ltxml L24-29: all five CSes pass `locked => 1`
  // so later packages (cleveref, revtex, etc.) or user \renewcommand
  // calls can't silently override these stubs — the tests for whether
  // varioref is loaded already read true once these are defined, so a
  // quiet override would leave the references broken. The cleveref binding,
  // loaded after, gives `\vref` and `\vrefrange` its own page-less forms
  // (cleveref.sty:2573-2604; OXIDIZED_DESIGN #1144).
  // The real macros read optionals Perl's signatures lack: `\vref*[text]{l}`,
  // `\vpageref*[here][far]{l}`, `\vrefrange[here]{a}{b}`,
  // `\vpagerefrange*[here]{a}{b}` (varioref.sty:803-966); Perl leaves the `[…]`
  // as text and refs the label `[` (KPE #367). The bodies stay Perl's page-less
  // `\ref`: the page text they would add is page-layout relative. `\vrefrange`
  // prints `\reftextlabelrange`, as `\vrefrangedefaultformat` (varioref.sty:959). The
  // star `\vrefrange` does not read (:966) stays Perl's.
  DefMacro!("\\vref OptionalMatch:* [] Semiverbatim", "\\ref{#3}", locked => true);
  DefMacro!("\\vpageref OptionalMatch:* [] [] Semiverbatim", "\\ref{#4}", locked => true);
  DefMacro!("\\vrefrange OptionalMatch:* [] Semiverbatim Semiverbatim",
    "\\reftextlabelrange{#3}{#4}", locked => true);
  // The range stubs spell `\ref`, not `\vref` (Perl's L24-45): under cleveref `\vref` is `\cref` (OD #1144) and would
  // add type names the PDF does not print ("1 to 3", not "section 1–section 3").
  DefMacro!("\\vpagerefrange OptionalMatch:* [] Semiverbatim Semiverbatim",
    "\\ref{#3}--\\ref{#4}", locked => true);

  DefMacro!("\\vrefpagenum DefToken Semiverbatim", "\\def#1{\\ref{#2}}",
    locked => true);

  // Perl noops `\labelformat{}{}` ("Should use this, but...."). Since
  // 2019-10-01 the macro is the KERNEL's (latex.ltx:14978, defined in
  // latex_constructs.rs) and the refnum formatter applies the `\p@<ctr>` it
  // sets up, so the binding leaves it alone (KPE #160).

  Let!("\\Ref", "\\ref");
  Let!("\\Vref", "\\vref");

  def_macro_noop("\\refpagename")?;
  def_macro_noop("\\thevpagerefnum")?;

  // Ignorable?
  def_macro_noop("\\reftextafter")?;
  def_macro_noop("\\reftextbefore")?;
  def_macro_noop("\\reftextcurrent")?;
  def_macro_noop("\\reftextfaceafter")?;
  def_macro_noop("\\reftextfacebefore")?;
  // varioref.sty:123-125 (english): `\reftextfaraway#1` reads its label, whose page
  // text the page-less model drops; the two range texts take `#1`/`#2` (Perl's
  // `#2`/`#3` in a two-parameter macro refs the second label and an empty one). The
  // range stays Perl's language-neutral dash: varioref's word ("to", "bis", "tot", …)
  // comes from its per-language `\extras<lang>` table (:100-790), which the binding lacks.
  DefMacro!("\\reftextfaraway Semiverbatim", "");

  DefMacro!("\\reftextpagerange Semiverbatim Semiverbatim", "\\ref{#1}--\\ref{#2}");
  DefMacro!("\\reftextlabelrange Semiverbatim Semiverbatim", "\\ref{#1}--\\ref{#2}");

  def_macro_noop("\\reftextvario{}{}")?;

  // Ignorable warnings stuff
  // varioref.sty:917-920 `\fullref{l}` = `\ref{l} \reftextfaraway{l}`, page-less.
  DefMacro!("\\fullref Semiverbatim", "\\ref{#1}");
  def_macro_noop("\\vrefshowerrors")?;
  def_macro_noop("\\vrefwarning")?;
  // varioref.sty:58-68 `\vref@addto\extras<lang>{<code>}`: run the code and
  // append it to the language hook, creating the hook when undefined. Classes
  // call it (univie-ling-expose/-paper/-thesis; class census 2026-09-24). Its
  // `\@onlypreamble` is dropped: those classes call it from `\AtBeginDocument`.
  RawTeX!(r"\def\vref@addto#1#2{#2\@temptokena{#2}\ifx#1\undefined\edef#1{\the\@temptokena}\else\toks@\expandafter{#1}\edef#1{\the\toks@\the\@temptokena}\fi\@temptokena{}\toks@\@temptokena}");
  // varioref.sty:799-802: the `space`/`nospace` switch, true by default
  // (`\ExecuteOptions{english,final,space}`). zref-vario.sty:486 clears it in
  // its varioref setup (tikz-cookingsymbols-doc `\zvref`: undefined
  // `\@vrefhandlespacefalse`; Perl varioref.sty.ltxml lacks it too). The
  // binding models no page-reference spacing, so only the switch is needed.
  // Guard: `binding_singletons_56::varioref_handlespace_switch_exists`.
  RawTeX!(r"\newif\if@vrefhandlespace\@vrefhandlespacetrue");
  // varioref.sty:803, the counter cleveref's varioref support steps and reads (cleveref.sty:2386-2388; 1602.00476,
  // 2409.11413, 2505.14566). Perl's binding lacks it too.
  NewCounter!("vrcnt");
  // varioref.sty:810-813 verbatim, and `\@@vpageref` (:814-892) as its branch for a label on this page, the page-less
  // model's every label: `#1` or an `\unskip`. Under `nospace` TeX's `\unskip`+`\hskip\@tempskipa` keeps the space.
  // fancyref's `\fref`/`\Fref` call it (fancyref.sty:460-462, :483; witness 1507.00508; Perl lacks it, KPE #1393).
  // `\vpageref` stays Perl's stub.
  RawTeX!(r"\let\vref@space\space \let\vref@maybe@space\space
\def\@vpageref[#1]{\@ifnextchar[{\@@vpageref{#1}}{\@@vpageref{#1}[]}}
\def\@@vpageref#1[#2]#3{\leavevmode\global\advance\c@vrcnt\@ne\if@vrefhandlespace\unskip\vref@maybe@space\fi
\def\@tempc{#1}\ifx\@tempc\@empty\unskip\else#1\fi}");
});
