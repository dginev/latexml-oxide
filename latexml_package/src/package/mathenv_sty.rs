//! mathenv.sty — TWO different packages ship under this name; the binding
//! raw-loads the self-contained one and loads only `mdwtab` for the mdwtools one.
//!
//! * **Bosisio's "Extended math environments"** (Francesco Bosisio, 1997) — self-contained, defines
//!   `\newenvironment{EqSystem}`/`{Equation}` and an active-`&` system-of-equations machinery. NOT
//!   in TeX Live (papers ship it locally). Perl LaTeXML has no `mathenv.sty.ltxml`, so under the
//!   ar5iv gate (`INCLUDE_STYLES=true`) it RAW-LOADS this file and converts cleanly (witness
//!   1710.07800 → 92 errors here without the raw-load, 0 with it).
//!
//! * **Mark Wooding's mdwtools `mathenv`** — opens with `\RequirePackage{mdwtab}` (a full `tabular`
//!   rewrite). Our `mdwtab` binding can't supply its `\tab@*` internals, so raw-loading Wooding's
//!   mathenv cascades (`\tab@setstate` / `\tab@preamble` / … undefined → ~42 errors; witness
//!   0910.3293). The binding does not raw-load it; it loads our `mdwtab` binding as mathenv.sty:53
//!   does, whose `array` the document then uses (rc_struct3 E2), and defines `{cases}`, `{smcases}` and the nine
//!   matrices (mathenv.sty:351-363, :419-422) over amsmath's own machinery, so that they read as amsmath's. Its
//!   `eqnarray` rewrite, `spliteqn`, `eqlines` and `script` are left to the kernel's. The principled fix for THIS
//!   variant is a working `mdwtab` port.
//!
//! Distinguish the two by the `mdwtab` requirement (Bosisio's file never mentions it; Wooding's
//! does `\RequirePackage{mdwtab}`): raw-load the self-contained Bosisio variant like Perl; for the
//! mdwtools one load only `mdwtab`, where Perl (no binding for either) raw-loads both.
//! (Task #273 — prefer raw-load over stubs; here the stub is kept ONLY for the variant whose
//! dependency we can't yet raw-load.)
use latexml_core::alignment::{
  cell::Cell,
  template::{Align, Template, TemplateConfig},
};

use crate::{package::amsmath_sty, prelude::*};

LoadDefinitions!({
  let requires_mdwtab = find_file(
    "mathenv",
    Some(FindFileOptions {
      ext_type: Some(Cow::Borrowed("sty")),
      ..Default::default()
    }),
  )
  .and_then(|p| std::fs::read_to_string(&p).ok())
  .is_some_and(|content| content.contains("mdwtab"));
  if !requires_mdwtab {
    // Bosisio's self-contained mathenv → raw-load it, matching Perl.
    InputDefinitions!("mathenv", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  } else {
    // Wooding's mdwtools mathenv → no raw load (avoid the broken-mdwtab cascade), but its
    // `\RequirePackage{mdwtab}` (mathenv.sty:53) loads our mdwtab binding, whose `array` the document then uses.
    RequirePackage!("mdwtab");
    define_cases_and_matrices()?;
  }
});

/// mathenv.sty:351-363 and :419-422: `{cases}`, `{smcases}` and the matrices, `\def`s that win over an amsmath loaded
/// before and lose to one loaded after (1706.06858, 2207.10230; 2604.21432). Left to the kernel, `\begin{cases}` ran
/// plain TeX's `\cases` on one token (2210.08074, 1903.05670; Perl too, KNOWN_PERL_ERRORS #1777).
#[rustfmt::skip]
fn define_cases_and_matrices() -> Result<()> {
  amsmath_sty::define_ams_matrix_base()?;
  // `\left\{\,\array{@{}lTl@{}}`: the second column is text. mdwtab's `\\` looks for its `[` past spaces, as the kernel's.
  DefMacro!("\\lx@mathenv@cases{}",
    "\\lx@gen@cases@bindings{#1}\\lx@ams@cases@{#1}\\lx@begin@alignment");
  DefMacro!("\\endcases", "\\lx@hidden@cr{}\\lx@end@alignment\\lx@end@gen@cases");
  Let!("\\endsmcases", "\\endcases");
  DefMacro!("\\cases",
    "\\lx@mathenv@cases{name=cases,meaning=cases,left=\\lx@left\\lbrace,conditionmode=text}");
  DefMacro!("\\smcases",
    "\\lx@mathenv@cases{name=smcases,meaning=cases,left=\\lx@left\\lbrace,conditionmode=text,style=\\lx@math@scriptsize}");

  // `\genmatrix`'s preamble, `[c` by default (:313): the letters of its columns, those after a `[` repeated for ever.
  DefPrimitive!("\\lx@mathenv@matrix@columns{}", sub[(preamble)] {
    set_matrix_columns(&preamble)?;
  });
  // mathenv.sty:308-313: in text a matrix is a formula of its own, closed after its `\right`. The `\relax` ends the
  // search for `\omit` of a cell that starts with a matrix: the test runs inside the cell's template (tex.web §788).
  RawTeX!(r"\def\lx@mathenv@math{\relax\ifmmode\let\lx@mathenv@out\relax\else$\def\lx@mathenv@out{$}\fi}
\def\lx@mathenv@matrix#1{\@ifnextchar[{\lx@mathenv@matrix@{#1}}{\lx@mathenv@matrix@@{#1}{[c}}}
\def\lx@mathenv@matrix@#1[#2]{\lx@mathenv@matrix@@{#1,alignment={#2}}{#2}}
\def\lx@mathenv@matrix@@#1#2{\lx@gen@matrix@bindings{#1}\lx@mathenv@matrix@columns{#2}\lx@ams@matrix@{#1}\lx@begin@alignment}
\def\lx@mathenv@fenced#1#2#3{\def\lx@mathenv@close{\right#3}\left#2\lx@mathenv@matrix{#1}}");
  for (name, keys) in [
    ("matrix", ""), ("smatrix", SMALL), ("smatrix*", SMALL),
    ("pmatrix", PARENS), ("spmatrix", SMALL_PARENS), ("spmatrix*", SMALL_PARENS),
  ] {
    let (begin, end) = (T_CS!(s!("\\{name}")), T_CS!(s!("\\end{name}")));
    let call = s!("\\lx@mathenv@math\\lx@mathenv@matrix{{name={name},datameaning=matrix{keys}}}");
    def_macro(begin, None, mouth::tokenize_internal(TeXString::assembled(call)), None)?;
    def_macro(end, None, mouth::tokenize_internal("\\lx@end@ams@matrix\\lx@mathenv@out"), None)?;
  }
  // `{dmatrix}{<left>}{<right>}`: the delimiters are the document's.
  for (name, inner, keys) in [
    ("dmatrix", "matrix", ""), ("sdmatrix", "smatrix", SMALL), ("sdmatrix*", "smatrix*", SMALL),
  ] {
    let (begin, end) = (T_CS!(s!("\\{name}")), T_CS!(s!("\\end{name}")));
    let call = s!("\\lx@mathenv@math\\lx@mathenv@fenced{{name={inner},datameaning=matrix{keys}}}");
    def_macro(begin, None, mouth::tokenize_internal(TeXString::assembled(call)), None)?;
    def_macro(end, None, mouth::tokenize_internal("\\lx@end@ams@matrix\\lx@mathenv@close\\lx@mathenv@out"), None)?;
  }
  Ok(())
}

const SMALL: &str = ",style=\\lx@math@scriptsize,class=ltx_scriptstyle_array";
const PARENS: &str = ",left=\\lx@left(,right=\\lx@right)";
const SMALL_PARENS: &str =
  ",style=\\lx@math@scriptsize,class=ltx_scriptstyle_array,left=\\lx@left(,right=\\lx@right)";

/// Gives the matrix just opened the columns of mathenv's `preamble` (mathenv.sty:373-391): `l`, `c`, `r`, `T` before a
/// letter for text, `[` before the columns that repeat.
fn set_matrix_columns(preamble: &Tokens) -> Result<()> {
  let Some(alignment) = lookup_alignment() else {
    return Ok(());
  };
  let Some(alignment) = alignment.alignment_cell() else {
    return Ok(());
  };
  let Some(base) = alignment
    .borrow_mut()
    .get_template_mut()
    .get_column(1)
    .cloned()
  else {
    return Ok(());
  };
  // (the cell's style, all but the centring of the uniform template)
  let style: Vec<Token> = base
    .before
    .map(|before| before.unlist())
    .unwrap_or_default();
  let style: Vec<Token> = style
    .into_iter()
    .filter(|t| *t != T_CS!("\\hfil"))
    .collect();
  let (mut columns, mut repeated, mut repeating, mut text) = (Vec::new(), Vec::new(), false, false);
  for letter in preamble
    .to_string()
    .chars()
    .filter(|c| !c.is_whitespace() && !"{}".contains(*c))
  {
    let align = match letter {
      'l' => Align::Left,
      'c' => Align::Center,
      'r' => Align::Right,
      'T' => {
        text = true;
        continue;
      },
      '[' => {
        repeating = true;
        continue;
      },
      _ => {
        Error!(
          "unexpected",
          letter.to_string(),
          s!("Unknown column type '{letter}' in a mathenv matrix")
        );
        continue;
      },
    };
    let mut before = Vec::new();
    if letter != 'l' {
      before.push(T_CS!("\\hfil"));
    }
    before.extend(style.iter().copied());
    let mut after = Vec::new();
    if text {
      before.push(T_CS!("\\lx@cases@condition"));
      after.extend([
        T_CS!("\\lx@column@trimright"),
        T_CS!("\\lx@cases@end@condition"),
      ]);
    }
    if letter != 'r' {
      after.push(T_CS!("\\hfil"));
    }
    text = false;
    let cell = Cell {
      align: Some(align),
      before: Some(Tokens::new(before)),
      after: Some(Tokens::new(after)),
      empty: true,
      ..Cell::default()
    };
    if repeating {
      repeated.push(cell)
    } else {
      columns.push(cell)
    }
  }
  *alignment.borrow_mut().get_template_mut() = Template::new(TemplateConfig {
    columns: Some(columns),
    repeated,
    ..TemplateConfig::default()
  });
  Ok(())
}
