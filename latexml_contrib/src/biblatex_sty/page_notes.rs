//! A citation's postnote is printed by its field format, `\DeclareFieldFormat{postnote}` — by default "p." or "pp."
//! before page numbers (biblatex.def:482 `\mkpageprefix`) — as biblatex's own definitions do it, read from the
//! installed biblatex.sty. (The localisation strings that prefix is made of: `strings`.)
use latexml_core::binding::own_file::tree_text;

use super::*;

/// What prints a page note in biblatex.sty, read from the installed file: each region from the line that begins with the first string up to
/// the line that begins with the second (TeX Live 2022-2026 have them all). `\ifinteger`; `\ifnumeral` and `\mkpageprefix`; the range
/// macros; `\DeclareFieldFormat`; `\DeclareFieldAlias`, with `\blx@getformat`, which a style may call (jura2.cbx:198).
const REGIONS: [(&str, &str); 7] = [
  (
    r"\protected\long\def\blx@imc@ifinteger#1{",
    r"\protected\def\blx@defcomputableequivalent",
  ),
  (
    r"\protected\def\blx@imc@ifnumeral{",
    r"\newrobustcmd*{\blx@imc@mkpagetotal}",
  ),
  (r"\newcounter{mincomprange}", r"\newcommand*{\ppspace}"),
  (
    r"\newrobustcmd*{\DeclareFieldFormat}",
    r"\newrobustcmd*{\DeclareIndexFieldFormat}",
  ),
  (r"\def\blx@defformat#1", r"\long\def\blx@defnameformat"),
  (r"\def\blx@defalias#1", r"\newrobustcmd*{\savefieldformat}"),
  (
    r"\newrobustcmd*{\DeclareFieldAlias}",
    r"\newrobustcmd*{\DeclareIndexFieldAlias}",
  ),
];

/// The [`REGIONS`] of TeX Live's biblatex.sty, never a paper's own copy (12 of 23 shipped ones, all before 3.17, lack a region).
fn own_definitions() -> Option<String> {
  let text = tree_text("biblatex/biblatex.sty")?;
  let mut lines = text.lines();
  let mut regions = String::new();
  for (first, end) in REGIONS {
    let mut line = lines.find(|line| line.starts_with(first))?;
    while !line.starts_with(end) {
      regions.push_str(line);
      regions.push('\n');
      line = lines.next()?;
    }
  }
  Some(regions)
}

/// Defines the formats and range macros before the styles are read, which declare their
/// own; once, though the binding may load twice (biblatex-chicago, then `\usepackage{biblatex}`).
pub(super) fn load() -> Result<()> {
  if lookup_bool("blx@page@notes") {
    return Ok(());
  }
  assign_value("blx@page@notes", true, Some(Scope::Global));
  // `\printfield{postnote}` (biblatex.def:2708), and `\pnfmt` (biblatex.sty:4369). A citation begins with `\blx@blxinit`,
  // where a style installs its own tests (biblatex-sbl.def 2.0:17-29 `\ifpaginationequalstr`); biblatex itself sets its public names
  // there from `\blx@imc@…` (biblatex.sty:1139), which a style may have patched by then (biblatex-sbl.def 2.0:1268 `\mkpageprefix`).
  RawTeX!(
    r"\protected\long\def\lx@blx@printnote#1#2{\ifcsundef{abx@ffd@*@#1}{#2}{\begingroup\lx@blx@page@macros\blx@blxinit\csuse{abx@ffd@*@#1}{#2}\endgroup}}
\let\lx@blx@page@macros\relax
\protected\def\pnfmt{\lx@blx@printnote{postnote}}
\protected\def\ppspace{\unskip\nobreakspace}\let\sqspace\ppspace
\protected\def\bibrangedash{\textendash}\protected\def\bibrangessep{,\space}
\providetoggle{blx@pagecomp}\providetoggle{blx@pagesq}\providetoggle{blx@allpagesq}\providetoggle{blx@twopagesq}"
  );
  if let Some(definitions) = own_definitions() {
    // (biblatex.sty:122: `&` ends a macro's argument there, and is no alignment tab. A format for one entry type is not modelled, so
    // a `*` has none to reset. `\mkautorange` is of 2025: before, biblatex.def:482 names `\mknormrange`.)
    raw_tex(&s!(
      r"\edef\lx@blx@restore{{\catcode`\noexpand\&=\the\catcode`\&\relax}}\catcode`\&=3
{definitions}\lx@blx@restore
\def\lx@blx@page@macros{{\let\ifinteger\blx@imc@ifinteger\let\ifnumeral\blx@imc@ifnumeral
\let\ifnumerals\blx@imc@ifnumerals\let\ifpages\blx@imc@ifpages\let\mkpageprefix\blx@imc@mkpageprefix}}%
\lx@blx@page@macros
\def\blx@imc@thefield#1{{\csuse{{abx@field@#1}}}}%
\let\blx@resetformat\@gobbletwo
\providecommand*\mkautorange{{\mknormrange}}
\DeclareFieldFormat{{postnote}}{{\mkpageprefix[pagination][\mkautorange]{{#1}}}}
\DeclareFieldAlias{{multipostnote}}{{postnote}}
\let\lx@blx@DeclareFieldFormat\DeclareFieldFormat"
    ))?;
    // (the body also goes to the hook that looks for an `\addtocategory`, as every declaration's: `def_discarded_hook`)
    DefMacro!(
      "\\DeclareFieldFormat OptionalMatch:* []{}{}",
      r"\biblatex@discarded@hook{#4}\ifx\relax#2\relax\lx@blx@DeclareFieldFormat{#3}{#4}\else\lx@blx@DeclareFieldFormat[#2]{#3}{#4}\fi"
    );
  } else {
    Info!(
      "missing_file",
      "biblatex.sty",
      "no biblatex.sty of a known form in the TeX tree: page notes are printed as written"
    );
    without_own_definitions()?;
  }
  // `\renewbibmacro{postnote}` whose body prints by a format of its own (mla.cbx:285-290 `\printfield[ibidpostnote]{postnote}`).
  DefPrimitive!("\\lx@blx@note@macro{}{}", sub[(name, body)] {
    let (name, body) = (name.to_string(), body.to_string());
    if let Some((_, call)) = body.split_once("\\printfield[")
      && let Some((format, field)) = call.split_once(']')
      && field.starts_with(&s!("{{{name}}}"))
    {
      assign_value(&s!("blx@note@format@{name}"), Stored::from(format.to_string()), Some(Scope::Global));
    }
  });
  Ok(())
}

/// The names of the [`REGIONS`] where there is no biblatex.sty to read: a declaration does nothing, a range or note is its text, a test is
/// false.
fn without_own_definitions() -> Result<()> {
  def_discarded_hook("\\DeclareFieldFormat OptionalMatch:* []{}{}")?;
  def_macro_noop("\\DeclareFieldAlias[]{}[]{}")?;
  for declaration in ["NumChars", "RangeChars", "RangeCommands", "PageCommands"] {
    def_macro_noop(&s!("\\Declare{declaration} OptionalMatch:* {{}}"))?;
  }
  for setup in ["Num", "Nums", "Pages"] {
    def_macro_noop(&s!("\\{setup}CheckSetup{{}}"))?;
  }
  RawTeX!(
    r"\def\do#1{\@namedef{#1}{\@ifstar{\lx@blx@range}{\lx@blx@range}}}%
\docsvlist{mkpageprefix,mknormrange,mkcomprange,mkseqrange,mkautorange,mkfirstpage}%
\newcommand\lx@blx@range[1][]{\lx@blx@range@i}\newcommand\lx@blx@range@i[2][]{#2}%
\def\do#1{\long\@namedef{#1}##1##2##3{##3}}\docsvlist{ifinteger,ifnumeral,ifnumerals,ifpages}"
  );
  Ok(())
}

/// `note` printed by the field format `format` when it is typeset (biblatex.def:2704-2722 `\printfield{postnote}`). A note of spaces is
/// none (2210.12082's `\citep[e.g.][ ]{x}`), a `~` is one.
pub(super) fn formatted(format: &str, note: Option<Tokens>) -> Option<Tokens> {
  let note = note.filter(|note| {
    note
      .unlist_ref()
      .iter()
      .any(|t| t.get_catcode() != Catcode::SPACE)
  })?;
  let own = lookup_string(&s!("blx@note@format@{format}"));
  let format = if own.is_empty() { format } else { &own };
  let mut out = vec![T_CS!("\\lx@blx@printnote"), T_BEGIN!()];
  out.extend(Explode!(format));
  out.extend([T_END!(), T_BEGIN!()]);
  out.extend(note.unlist());
  out.push(T_END!());
  Some(Tokens::new(out))
}
