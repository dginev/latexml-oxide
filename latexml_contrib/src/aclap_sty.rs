//! The 1994-2000 ACL and COLING styles (in no TeX tree): aclap.sty, colacl.sty, eaclap.sty, colap.sty, one binding
//! (FIDELITY_CHARTER §5); a paper's own copy is read after it (OD #731). Witnesses cmp-lg9504027, cmp-lg9605007 (aclap),
//! cs0008014, cmp-lg9805008, cs0102021 (colacl), cmp-lg9704011 (aclap with fullname.sty).
use latexml_package::{
  package::natbib_sty::{
    CITENAME_WHOLE, DATE_PLACE_KEPT_UNMERGED, keep_date_place, natbib_punctuated,
  },
  prelude::*,
};

/// The style's citation `cs` (one of natbib's private forms) in the style's punctuation: "(", ")", ";" between entries,
/// ", " before the year and before the note (aclap.sty:146-151 `\@citex`, :158-160, :172 `\@newcite`, :178 `\@cite`).
pub(crate) fn acl_citation(cs: &str, args: Vec<ArgWrap>) -> Result<Tokens> {
  natbib_punctuated("\\lx@aclap@citepunct", cs, args)
}

/// A form through LaTeX's own `\cite` (aclap.sty:157 `\let\@internalcite\cite`, fullname.sty:34): a blank key list, which
/// that `\cite` makes a `\space` key (latex.ltx:17756-17760 `\@citex@checkblank`), prints "?" and warns "Citation ` '
/// undefined" (:17767-17770); ours cites nothing, and the Warning counts it.
pub(crate) fn acl_internal_citation(cs: &str, args: Vec<ArgWrap>) -> Result<Tokens> {
  let blank = matches!(args.get(1), Some(ArgWrap::Tokens(keys))
    if keys.unlist_ref().iter().all(|t| t.get_catcode() == Catcode::SPACE));
  if blank && lookup_meaning(&T_CS!("\\@citex@checkblank")).is_some() {
    Warn!(
      "expected",
      "citation",
      "Citation ` ' undefined: a blank key cites nothing"
    );
  }
  acl_citation(cs, args)
}

/// natbib borrowed and the forms the family shares with fullname.sty: `\cite` "(A, Y; B, Z)" and `\shortcite` "(Y)"
/// (aclap.sty:158-159, colacl.sty:265-266, fullname.sty `\cite`/`\shortcite`). A document's own `\citet`/`\citep`
/// stand, as in LaTeX, where these styles define neither.
pub(crate) fn define_citation_forms() -> Result<()> {
  let natbib_before = package_loaded("natbib");
  if !natbib_before && !lookup_bool("natbib.sty:borrowed") {
    require_package_borrowed("natbib")?;
  }
  // The acl.bst/fullname.bst label `\protect\citename{Names}Year` names its authors whole (aclap.sty:158).
  assign_value(CITENAME_WHOLE, true, Some(Scope::Global));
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
    // (aclap.sty:158 `\citename{Names}, ` before whatever follows it, each entry whole: "(Smith, 2001; Smith, )")
    keep_date_place(DATE_PLACE_KEPT_UNMERGED);
  });
  DefMacro!("\\cite[] Semiverbatim", sub[args] {
    acl_internal_citation("\\lx@natbib@cite@parenthetical", args)
  });
  DefMacro!("\\shortcite[] Semiverbatim", sub[args] {
    acl_internal_citation("\\lx@natbib@citeyearpar", args)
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
