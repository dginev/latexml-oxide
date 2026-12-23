//! multibbl: the raw package, with its commands' first argument, the list, taken off.
//!
//! multibbl.sty:41-74 redefines `\cite`, `\nocite`, `\bibliography` and `\bibliographystyle` to name the list first
//! (`\cite[<note>]{<list>}{<keys>}`, `\bibliography{<list>}{<files>}{<heading>}`), to write each list's aux file. The
//! kernel's are ours and locked, and read the list for the keys, the files or the style, the rest as text (1408.1718,
//! 1503.00960). A list is its `<list>.bbl` (:63), or without one its files.
use latexml_package::prelude::*;

LoadDefinitions!({
  for name in ["cite", "nocite", "bibliographystyle"] {
    Let!(T_CS!(s!("\\lx@multibbl@{name}")), T_CS!(s!("\\{name}")));
  }
  InputDefinitions!("multibbl", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  DefMacro!("\\cite []{}{}", sub[(note, _list, keys)] {
    let mut cite = vec![T_CS!("\\lx@multibbl@cite")];
    if let Some(note) = note {
      cite.push(T_OTHER!("["));
      cite.extend(note.unlist());
      cite.push(T_OTHER!("]"));
    }
    cite.push(T_BEGIN!());
    cite.extend(keys.unlist());
    cite.push(T_END!());
    Ok(Tokens::new(cite))
  });
  DefMacro!("\\nocite{}{}", "\\lx@multibbl@nocite{#2}");
  DefMacro!(
    "\\bibliographystyle{}{}",
    "\\lx@multibbl@bibliographystyle{#2}"
  );
  DefMacro!(
    "\\bibliography{}{}{}",
    "\\lx@bibliography@ends@frontmatter\\def\\bibname{#3}\\def\\refname{#3}\\IfFileExists{#1.bbl}{\\@input@{#1.bbl}}{\\lx@bibliography{#2}}"
  );
});
