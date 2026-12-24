//! changepage.sty and chngpage.sty: `{adjustwidth}` keeps its body in the flow.
//!
//! changepage.sty's `{adjustwidth}` is a `\list` (changepage.sty:110-139). Perl has no binding, and `--includestyles`
//! builds it from the raw file as a tagless one-item `<itemize>`, in which a bibliography is malformed
//! (`<ltx:bibliography> isn't allowed in <ltx:item>`, the MDPI template's shape). The margins are layout; the body is
//! the document's text. This binding loads the package's macros raw and defines `{adjustwidth}`/`{adjustwidth*}` (and
//! chngpage's `{adjustwidth}[3]`) as a transparent body in internal vertical mode whose last paragraph closes before
//! the end, as the list's `\endtrivlist` does (latex.ltx:15915-15926). Its arguments are the list's margins, not text:
//! they set the list's registers (`adjustwidth_list`, OD #29), so `\linewidth` inside is the text's less both margins,
//! MDPI's `{-\extralength}{0cm}` (mdpi.cls:1486-1487, 4.61cm, `mdpi_cls.rs`) widening it, and the panels of a float set
//! in it are a row of that line (`list_sets_the_panel_line`; 2405.20768, 2408.06972). memoir up to 3.9.1 provides
//! changepage's commands (memoir.cls:12216) and the same list `{adjustwidth}` (memoir.cls:11267-11297): the binding
//! loads nothing and its environment replaces memoir's; memoir's `\checkoddpage` stays. From 3.9.2 (2026-12-21) memoir
//! requires changepage (memoir.cls:11024), which is then read as in any class. `\ch@ngetext`, which
//! `\changetext`/`\changepage` end with (changepage.sty:80-88, chngpage.sty:79-88, memoir.cls:11237-11245), halves
//! `\columnwidth` under `\if@twocolumn`; one shared override (`ONE_COLUMN_CH_NGETEXT`, installed by the changepage,
//! chngpage and memoir bindings) sets the line registers by the kernel's page rule (`\lx@column@registers`, OD #1329),
//! so a two-column class whose page is not known keeps its one line.
//! Witnesses 2605.02723 (a `width=\linewidth` figure, 0pt before), 2305.09826 (`$$` inside), 2006.09676
//! (`{adjustwidth*}`). Guards `perfect_kernel_batch56::{adjustwidth_ends_its_paragraph,
//! adjustwidth_margins_are_read_not_typeset, changepage_page_checks_are_the_packages,
//! changepage_under_memoir_keeps_memoirs, chngpage_is_its_own_package, changetext_halves_the_two_column_line,
//! changetext_under_memoir_halves_the_two_column_line}`. (OD #341)
use latexml_package::prelude::*;

/// `\ch@ngetext` by the kernel's page rule. changepage's (changepage.sty:80-88), chngpage's
/// (chngpage.sty:79-88) and memoir's (memoir.cls:11237-11245), which `\changetext`/`\changepage`
/// end with, halve `\columnwidth` under `\if@twocolumn`, as `\lx@column@registers` does where the page is
/// known (OXIDIZED_DESIGN_DIVERGENCES #1329; it kept one column before, #341): a two-column class whose page is not
/// known keeps the changed `\textwidth` as its line.
pub const ONE_COLUMN_CH_NGETEXT: &str = r"\DeclareRobustCommand{\ch@ngetext}{%
  \setlength{\@colht}{\textheight}\setlength{\@colroom}{\textheight}%
  \setlength{\vsize}{\textheight}\lx@column@registers}";

LoadDefinitions!({
  // memoir up to 3.9.1 has changepage's commands itself (`\EmulatedPackage{changepage}`, which a later `\RequirePackage`
  // then skips): its `\checkoddpage` and page macros stay. Its `{adjustwidth}` is the same list, so the environments
  // below are defined either way.
  if !(class_loaded("memoir") && is_defined("\\checkoddpage")) {
    // The page-check and page-layout macros are the package's own TeX: `[strict]` (:22),
    // `\ifoddpage`, the `cp@cntr` counter and `\cp@tempcnt` (:29-31; the dgruyter.sty that arXiv
    // 2605.13539 and 2605.16066 ship reads it), `\cplabel` (:32), `\checkoddpage` (:59-67; odd, on
    // LaTeXML's one page).
    InputDefinitions!("changepage", noltxml => true, extension => Some(Cow::Borrowed("sty")));
    RawTeX!(ONE_COLUMN_CH_NGETEXT);
  }
  // `{adjustwidth}` and `{adjustwidth*}` are lists (:110-139): the list's end closes the paragraph
  // (`\endtrivlist`'s `\ifhmode\unskip\par`, latex.ltx:15915-15926) and the text after it goes on in
  // the same logical paragraph (`\@doendpe`, :15939). The body stays in the flow — loaded raw it is
  // a tagless one-item <itemize>, in which a bibliography is malformed — and its last paragraph
  // closes before the end. `internal_vertical` keeps `$$` inside a display (witness 2305.09826);
  // `{adjustwidth*}` is its own environment (:122; witness 2006.09676). The margins are read, not
  // typeset: digested, `{-0.005\linewidth}` assigned `\linewidth` = 0pt (witness 2605.02723, a
  // figure at zero width). The ar5iv binding this replaced stubbed all of it (KPE #318); the
  // transparent body is a divergence from the raw list (OXIDIZED_DESIGN_DIVERGENCES #341).
  // Inside, `\linewidth` is the list's (`adjustwidth_list`).
  DefEnvironment!("{adjustwidth} Undigested Undigested", "#body",
    mode => "internal_vertical", after_digest_begin => sub[whatsit] { adjustwidth_list(whatsit, 1)?; },
    before_digest_end => { leave_horizontal()?; });
  DefEnvironment!("{adjustwidth*} Undigested Undigested", "#body",
    mode => "internal_vertical", after_digest_begin => sub[whatsit] { adjustwidth_list(whatsit, 1)?; },
    before_digest_end => { leave_horizontal()?; });
});

/// The registers of `{adjustwidth}`'s list (changepage.sty:110-120; chngpage.sty:113-129, memoir.cls:11267-11277 alike):
/// `\topsep\z@ \listparindent\parindent \parsep\parskip`, the margins its arguments `first` and `first + 1` give (an
/// empty one 0pt, `\@ifmtarg`), by which `\list` narrows `\linewidth` (`begin_list_registers`). `{adjustwidth*}`'s
/// margins are these on LaTeXML's one, odd, page. MDPI's `{adjustwidth}{-\extralength}{0cm}` figures.
pub fn adjustwidth_list(whatsit: &Whatsit, first: usize) -> Result<()> {
  let mut setup = TokenizeInternal!(r"\topsep\z@\listparindent\parindent\parsep\parskip").unlist();
  for (n, register) in [(first, "\\leftmargin"), (first + 1, "\\rightmargin")] {
    let margin: Vec<Token> = whatsit
      .get_arg(n)
      .and_then(|a| a.raw_tokens())
      .map(|t| t.clone().unlist())
      .unwrap_or_default();
    setup.extend([T_CS!("\\setlength"), T_CS!(register), T_BEGIN!()]);
    if margin.iter().all(|t| t.get_catcode() == Catcode::SPACE) {
      setup.push(T_CS!("\\z@"));
    } else {
      setup.extend(margin);
    }
    setup.push(T_END!());
  }
  step_list_depth()?;
  begin_list_registers(setup)?;
  end_list_registers()?;
  latexml_engine::latex_constructs::list_sets_the_panel_line()
}
