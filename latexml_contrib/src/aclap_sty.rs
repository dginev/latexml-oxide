//! The 1994-2000 ACL and COLING proceedings styles, none in TeX Live: aclap.sty (ANLP-94), colacl.sty (COLING-ACL
//! 1998), and eaclap.sty and colap.sty, whose papers cite alike (no copy found). One binding for the family
//! (FIDELITY_CHARTER §5). A paper's own copy is read after it as a stand-in's (author_files.rs;
//! OXIDIZED_DESIGN_DIVERGENCES #731): the binding's forms hold over the copy's, whose `\newcite` reads the `\b@key`
//! data our `\bibitem` does not write ("?)", cs0102021).
//! The citations are natbib's author-year ones, borrowed (no style loads natbib): the `.bbl` label
//! `\protect\citename{Names}Year` (acl.bst) is natbib's `\citename` label (natbib_sty.rs `\lx@NAT@parselabel`).
//! Witnesses cmp-lg9504027, cmp-lg9605007 (aclap), cs0008014, cmp-lg9805008 (colacl).
use latexml_package::{package::natbib_sty::natbib_invocation, prelude::*};

/// The style's citation `cs` (one of natbib's private forms) over `keys`, its one optional argument the note after the
/// list, in the style's punctuation for this citation alone: "(", ")", ";" between entries, ", " before the year and
/// before the note (aclap.sty:146-151 `\@citex`, :158-160, :172 `\@newcite`, :178 `\@cite`).
pub(crate) fn acl_citation(cs: &str, args: Vec<ArgWrap>) -> Result<Tokens> {
  let mut it = args.into_iter();
  let note: Option<Tokens> = it.next().unwrap().into();
  let keys: Tokens = it.next().unwrap().into();
  let mut tokens = vec![T_CS!("\\bgroup"), T_CS!("\\lx@aclap@citepunct")];
  tokens.extend(natbib_invocation(cs, None, note, None, keys).unlist());
  tokens.push(T_CS!("\\egroup"));
  Ok(Tokens::new(tokens))
}

/// natbib borrowed and the forms the family shares with fullname.sty: `\cite` "(A, Y; B, Z)" and `\shortcite` "(Y)"
/// (aclap.sty:158-159, colacl.sty:265-266, fullname.sty `\cite`/`\shortcite`). A document's own `\citet`/`\citep`
/// stand, as in LaTeX, where these styles define neither.
pub(crate) fn define_citation_forms() -> Result<()> {
  let natbib_before = package_loaded("natbib");
  if !natbib_before && !lookup_bool("natbib.sty:borrowed") {
    require_package_borrowed("natbib")?;
  }
  DefPrimitive!("\\lx@aclap@citepunct", {
    for (key, value) in [
      ("CITE_OPEN", "("),
      ("CITE_CLOSE", ")"),
      ("CITE_SEPARATOR", ";"),
      ("CITE_YY_SEPARATOR", ";"),
      ("CITE_AY_SEPARATOR", ","),
      ("CITE_NOTE_SEPARATOR", ","),
    ] {
      assign_value(key, Stored::Token(T_OTHER!(value)), None);
    }
    assign_value("CITE_STYLE", pin("authoryear"), None);
  });
  DefMacro!("\\cite[] Semiverbatim", sub[args] {
    acl_citation("\\lx@natbib@cite@parenthetical", args)
  });
  DefMacro!("\\shortcite[] Semiverbatim", sub[args] {
    acl_citation("\\lx@natbib@citeyearpar", args)
  });
  if !natbib_before {
    for cs in ["\\citet", "\\citep"] {
      assign_value(&s!("{cs}:locked"), false, Some(Scope::Global));
    }
  }
  Ok(())
}

LoadDefinitions!({
  define_citation_forms()?;
  // `\newcite` "Names (Y)" (aclap.sty:160, colacl.sty:267).
  DefMacro!("\\newcite[] Semiverbatim", sub[args] {
    acl_citation("\\lx@natbib@citet", args)
  });
  // The author separators of `\@maketitle` (aclap.sty:100-105, colacl.sty:221-225): `\And` the next column, `\AND`
  // the next row.
  Let!("\\And", "\\and");
  Let!("\\AND", "\\and");
  // aclap.sty:76, colacl.sty:178-179: the title block's height, which papers set.
  RawTeX!(r"\newlength\titlebox \setlength\titlebox{2.25in}");
  // aclap.sty:198-211, colacl.sty:312-322: a second bibliography, of the sources of attested examples.
  RawTeX!(
    r"\def\thesourcebibliography{\def\lx@bibliography@title{Sources of Attested Examples}\thebibliography}
\let\endthesourcebibliography\endthebibliography"
  );
});
