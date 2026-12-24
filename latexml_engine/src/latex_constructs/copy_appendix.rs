//! `\appendix` of the standard classes: LaTeXML's opens the `<appendix>` units, and the paper's own copy of a class, if it
//! ships one, gives the numbers (OXIDIZED_DESIGN_DIVERGENCES #1566). Witnesses: 1912.01133, 1510.08179 (renames nothing),
//! 2012.02961 (sections go on); 2206.14396, 2412.10100, hep-th0203215 (`\newcommand`); two calls 1201.1947, 2211.13289.

use latexml_core::state::{copy_kept_meaning, copy_own_appendix};

use super::*;

/// Does the macro read an argument: the heading of one appendix (ws-procs9x6.cls's `\appendix{Title}`), after which the
/// sections stay sections?
fn reads_an_argument(meaning: &Stored) -> bool {
  let Stored::Expandable(defn) = meaning else {
    return false;
  };
  defn.get_parameters().is_some_and(|parameters| {
    parameters
      .get_parameters()
      .first()
      .is_some_and(|first| !first.optional)
  })
}

/// Is the unit's command, after the copy's `\appendix`, not ours any more: defined again by it (arximspdf.cls:1978,
/// 1302.5413) or wrapped by a package (2501.12044)? What it starts is an appendix still. Where no copy ran, a saved
/// `\section` (IEEEtran.cls:5695, apxproof.sty) starts a section.
pub(super) fn copy_starts_appendices(unit: &str) -> bool {
  is_defined("\\lx@copy@appendix")
    && x_equals(&T_CS!("\\lx@begin@appendix"), &T_CS!("\\relax"))
    && lookup_mapping("BACKMATTER_ELEMENT", "ltx:appendix") == Some(Stored::from(s!("ltx:{unit}")))
    && !x_equals(&T_CS!(s!("\\{unit}")), &T_CS!("\\@@appendix"))
}

pub(crate) fn load() -> Result<()> {
  // `\lx@class@appendix{<unit>}{<TeX code after \lx@begin@appendix>}`: the body of article's, report's and book's `\appendix`.
  DefMacro!("\\lx@class@appendix{}{}", sub[(unit, own)] {
    let unit = unit.to_string();
    let code = |tex: String| TokenizeInternal!(TeXString::assembled(tex)).unlist();
    if x_equals(&T_CS!("\\lx@begin@appendix"), &T_CS!("\\relax")) {
      // The appendices are open: a second `\appendix`, or the class's under the copy's (`\let\oldapp\appendix`), starts
      // the letters again (article.cls:439-442).
      let below = if unit == "chapter" { "section" } else { "subsection" };
      let mut tokens = code(s!(
        r"\setcounter{{{unit}}}\z@\setcounter{{{below}}}\z@\gdef\the{unit}{{\@Alph\c@{unit}}}"
      ));
      tokens.extend(own.unlist());
      return Ok(Tokens::new(tokens));
    }
    let Some(copys) = copy_own_appendix() else {
      let mut tokens = vec![T_CS!("\\lx@begin@appendix")];
      tokens.extend(own.unlist());
      return Ok(Tokens::new(tokens));
    };
    let (appendix, run) = (T_CS!("\\appendix"), T_CS!("\\lx@copy@appendix"));
    let in_force = copy_kept_meaning(&appendix).is_some();
    // (the copy's code may read on, `\@ifstar`: its command comes last)
    let tokens = if reads_an_argument(&copys) {
      vec![run]
    } else {
      code(s!(r"\lx@open@appendix{{{unit}}}\lx@copy@appendix"))
    };
    match copys {
      Stored::Tokens(body) => {
        DefMacro!(run, None, body, scope => Some(Scope::Global));
      },
      meaning => assign_meaning(&run, meaning, Some(Scope::Global)),
    }
    if in_force {
      // (a further `\appendix` is the copy's own; not where the paper has its own around the class's)
      let_i(&appendix, &run, Some(Scope::Global));
    }
    Ok(Tokens::new(tokens))
  });
  // Open the `<appendix>` units and leave the numbers of `#1` as they are, for code that sets them itself.
  DefMacro!(
    "\\lx@open@appendix{}",
    r"\xdef\lx@open@appendix@count{\the\csname c@#1\endcsname}%
\global\expandafter\let\expandafter\lx@open@appendix@the\csname the#1\endcsname\lx@begin@appendix
\global\csname c@#1\endcsname\lx@open@appendix@count\relax
\global\expandafter\let\csname the#1\endcsname\lx@open@appendix@the
\@ifundefined{fnum@appendix}{\gdef\fnum@appendix{\lx@open@appendix@number{#1}\lx@@fnum@@}}{}%
\@ifundefined{typerefnum@appendix}{\gdef\typerefnum@appendix{\lx@open@appendix@number{#1}\lx@@typerefnum@@}}{}"
  );
  // The unit's number after its name, "Appendix A" (`#2`), or alone: where `\the<unit>` holds the name (ws-ijmpa's
  // `\appendixname\ \Alph{section}`) and where the units keep their numbers.
  DefMacro!("\\lx@open@appendix@number{}{}", sub[(unit, named)] {
    let the = T_CS!(s!("\\the{unit}"));
    let number = Expand!(Tokens!(the)).to_string().to_lowercase();
    let name = Expand!(Tokens!(T_CS!("\\appendixname"))).to_string().to_lowercase();
    let alone = x_equals(&the, &T_CS!("\\lx@open@appendix@the"))
      || (!name.trim().is_empty() && number.contains(name.trim()));
    let mut tokens = if alone { vec![T_CS!("\\lx@the@@")] } else { named.unlist() };
    tokens.extend(TokenizeInternal!("{appendix}").unlist());
    Ok(Tokens::new(tokens))
  });
  Ok(())
}
