//! multibbl: the raw package, with its commands' first argument, the list, taken off.
//!
//! multibbl.sty:46-74 redefines `\@citex`, `\nocite`, `\bibliography` and `\bibliographystyle` to name the list first
//! (`\cite[<note>]{<list>}{<keys>}`, `\bibliography{<list>}{<files>}{<heading>}`), to write each list's aux file. The
//! kernel's are ours and locked, and read the list for the keys, the files or the style, the rest as text (1408.1718,
//! 1503.00960). A list is its `<list>.bbl` (:63), or without one its files.
use latexml_package::prelude::*;

/// Whether a package that redefines our command loaded after multibbl: the later definition is the one in force.
fn loaded_since(package: &str) -> bool {
  package_loaded(package) && !lookup_bool(&s!("multibbl@before:{package}"))
}

LoadDefinitions!({
  for name in ["cite", "nocite", "bibliographystyle"] {
    Let!(T_CS!(s!("\\lx@multibbl@{name}")), T_CS!(s!("\\{name}")));
  }
  for package in ["natbib", "cite"] {
    AssignValue!(&s!("multibbl@before:{package}") => package_loaded(package), Some(Scope::Global));
  }
  InputDefinitions!("multibbl", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  Let!("\\lx@multibbl@citex", "\\@citex");
  // multibbl.sty:46 redefines `\@citex`, never `\cite`: the list is read only while that `\@citex` is the one a
  // `\cite` reaches. natbib's `\cite` is its own in either order and resets `\@citex` (natbib.sty:645-674, :694;
  // revtex4, revtex4-1 load it), a later cite.sty redefines both (cite.sty:307): 2105.15180, 1206.3428, 1810.04475.
  DefMacro!("\\cite", {
    let list = x_equals(&T_CS!("\\@citex"), &T_CS!("\\lx@multibbl@citex")) && !loaded_since("cite");
    Tokens!(T_CS!(if list {
      "\\lx@multibbl@cite@list"
    } else {
      "\\lx@multibbl@cite"
    }))
  });
  DefMacro!("\\lx@multibbl@cite@list []{}{}", sub[(note, _list, keys)] {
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
  // `\nocite`: the later load wins (multibbl.sty:70; natbib.sty:750 and cite.sty:332 take the keys alone).
  DefMacro!("\\nocite", {
    let keys_only = loaded_since("natbib") || loaded_since("cite");
    Tokens!(T_CS!(if keys_only {
      "\\lx@multibbl@nocite"
    } else {
      "\\lx@multibbl@nocite@list"
    }))
  });
  DefMacro!("\\lx@multibbl@nocite@list{}{}", "\\lx@multibbl@nocite{#2}");
  DefMacro!(
    "\\bibliographystyle{}{}",
    "\\lx@multibbl@bibliographystyle{#2}"
  );
  DefMacro!(
    "\\bibliography{}{}{}",
    "\\lx@bibliography@ends@frontmatter\\def\\bibname{#3}\\def\\refname{#3}\\IfFileExists{#1.bbl}{\\@input@{#1.bbl}}{\\lx@bibliography{#2}}"
  );
});
