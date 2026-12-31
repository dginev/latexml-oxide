//! The size file of a standard class (article.cls:113 `\input{size1\@ptsize.clo}`; report.cls, book.cls and extsizes'
//! copies alike) sets the page: it is read, and its registers are the class's.

use latexml_core::definition::origin::CopyProvidesGuard;

use super::*;

/// What a size file assigns outside its size commands (size10.clo:87-222; the same names in each), but `\textwidth`, the
/// declared page's (`declare_standard_class_page`), and what its last `\@listi` sets, the binding's lists'.
const REGISTERS: &str = r"\do\parindent\do\smallskipamount\do\medskipamount\do\bigskipamount
\do\headheight\do\headsep\do\topskip\do\footskip\do\maxdepth\do\textheight\do\marginparsep\do\marginparpush
\do\oddsidemargin\do\evensidemargin\do\marginparwidth\do\topmargin\do\footnotesep\do{\skip\footins}\do\floatsep
\do\textfloatsep\do\intextsep\do\dblfloatsep\do\dbltextfloatsep\do\@fptop\do\@fpsep\do\@fpbot\do\@dblfptop
\do\@dblfpsep\do\@dblfpbot\do\partopsep";

/// size10.clo's page on letter paper in one column, for a TeX tree without the size files.
const WITHOUT_FILE: &str = r"\parindent\if@twocolumn1em\else15pt\fi\headheight12pt\headsep25pt\topskip10pt\footskip30pt
\maxdepth5pt\marginparsep11pt\marginparpush5pt\oddsidemargin62pt\evensidemargin62pt\marginparwidth65pt\topmargin16pt
\footnotesep6.65pt\skip\footins9pt plus4pt minus2pt\relax";

/// Reads the size file of `points` that `class`, a copy of the standard class `base`, reads once its options have run,
/// in a group: its `\normalsize` is in force for its lines and ems, and the size commands stay the binding's
/// (`\lx@size@file@leading`: its `\baselineskip`, for a page package that counts lines: a4). False where there is none.
pub(super) fn read_size_file(class: &str, base: &str, points: &str, global: bool) -> Result<bool> {
  // (book.cls:117; extbook.cls:126-130 above 12pt or below 10pt: extsizes has no bk14.clo)
  let kind = if base == "book" && ["10", "11", "12"].contains(&points) {
    "bk"
  } else {
    "size"
  };
  let name = s!("{kind}{points}");
  if find_file(&s!("{name}.clo"), None).is_none() {
    Info!(
      "missing_file",
      name,
      s!("the TeX tree has no {name}.clo: the page of {class} is the one of its 10pt")
    );
    return Ok(false);
  }
  // (`\lx@nominal@fontsize` notes a class's own `\normalsize` past the group: the binding's stays the class's here)
  let own_normalsize = lookup_bool(CLASS_SET_NORMALSIZE);
  raw_tex(r"\begingroup")?;
  {
    // (the whole file, also where a copy the paper ships asks for it: `copy_loads_class`)
    let _whole = CopyProvidesGuard::new(0);
    input_definitions(&name, InputDefinitionOptions {
      extension: Some(Cow::Borrowed("clo")),
      reloadable: true,
      reread: true,
      ..InputDefinitionOptions::default()
    })?;
  }
  let global = if global { r"\global" } else { "" };
  raw_tex(&s!(
    r"\def\do#1{{{global}\noexpand#1=\the#1\relax}}\edef\lx@size@file{{\endgroup{REGISTERS}{global}\def\noexpand\lx@size@file@leading{{\the\baselineskip}}}}\lx@size@file"
  ))?;
  assign_value(CLASS_SET_NORMALSIZE, own_normalsize, Some(Scope::Global));
  // The height is the document's page where the class is the document's; one that loads it may set its own (`IEEEtran`).
  let height = lookup_dimension("\\textheight").map_or(0, |d| d.value_of());
  if is_document_class(class) {
    note_exact_register(pin!("\\textheight"), height);
  } else {
    note_inexact_register(pin!("\\textheight"), height);
  }
  Ok(true)
}

/// [`read_size_file`] for article, report or book, given the options it was (`standard_class_ptsize`).
/// Loaded by the document or a raw class (cimento.cls, 0801.3557), the class ends a line stretch after this file
/// (article.cls:116); for a binding of ours built on article's we end it before: REVTeX reads no size file and sets 1 (2303.17692).
pub(super) fn read_standard_size_file(class: &str, global: bool) -> Result<()> {
  if !global && lookup_string(DOCUMENT_CLASS_BINDING) != class {
    raw_tex(r"\def\baselinestretch{1}")?;
  }
  let points = ["10", "11", "12"][usize::from(standard_class_ptsize(class).min(2))];
  if !read_size_file(class, class, points, global)? {
    raw_tex(WITHOUT_FILE)?;
  }
  Ok(())
}
