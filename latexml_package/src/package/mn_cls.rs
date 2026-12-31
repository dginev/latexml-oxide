use crate::{
  prelude::*,
  shipped_class::{class_code_contains, shipped_class_text, shipped_file_text},
};

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: mn.cls.ltxml

  // Generally ignorable options
  for option in [
    "letters", "landscape", "galley", "referee",
  ].iter() {
    DeclareOption!(*option, None);
  }

  DeclareOption!("usenatbib", {
    AssignValue!("@usenatbib" => 1i64);
  });
  // mnras.cls:72-75 (and mn2e) `\ds@usedcolumn`, which mn2e_support reads as `@usedcolumn`; Perl mn.cls.ltxml:23
  // declares `usedcolum` and sets `@usedcolum`, so the option never loaded dcolumn (KNOWN_PERL_ERRORS #500). The
  // misspelling is kept as an alias.
  for option in ["usedcolumn", "usedcolum"] {
    DeclareOption!(option, {
      AssignValue!("@usedcolumn" => 1i64);
    });
  }
  DeclareOption!("usegraphicx", {
    AssignValue!("@usegraphicx" => 1i64);
  });

  // Anything else is for article.
  DeclareOption!(None, {
    Digest!("\\PassOptionsToClass{\\CurrentOption}{article}")?;
  });

  ProcessOptions!();
  LoadClass!("article");
  // mn.sty:1030, and mnras.cls:751, whose binding is this one's: paragraphs are numbered, "1.1.1.1"; Perl's bindings
  // keep article's depth of 3.
  SetCounter!("secnumdepth", Number::new(4));
  RequirePackage!("mn2e_support");
  // Notes in the class's symbols, ⋆ †. An `mn.cls` that is mn2e.cls under its older name (:606-615) numbers them from the
  // first `\section` on (0804.2294, 1401.6842, 1507.05334, astro-ph0406036). mnras's binding, which reuses these
  // definitions, makes the declaration after them itself: twice, `\section` would wrap itself.
  if Expand!(Tokens!(T_CS!("\\@currname"))).to_string().eq_ignore_ascii_case("mn") {
    mn2e_support_sty::declare_notes_by_symbol()?;
    // mn.sty (1104.5093's :1017, :1628-1633) has no `\fixfootnotes`, symbols throughout: the copy decides, and without one
    // `\documentstyle`, which reads mn.sty (57 of 58 census papers; astro-ph0408404)
    let copy = shipped_class_text("mn")?.or_else(|| shipped_file_text("mn", "sty"));
    let numbered = match copy {
      Some(text) => class_code_contains(&text, "\\fixfootnotes"),
      None => !lookup_bool("2.09_COMPATIBILITY"),
    };
    if !numbered {
      RawTeX!(r"\let\section\lx@mnras@section");
    }
  }
  // mn.sty's page, mn2e's (`declare_mn_page`).
  mn2e_cls::declare_mn_page()?;
  // (no pdflatex oracle on a supported TeX Live: no line or width is stated from this page, FIGURE_MODEL.md §7 row 2b;
  // mnras's binding, which reuses these definitions, declares its own after it)
  declare_page_unverified();

  // And some stuff not in the later version...
  def_macro_noop("\\NewSymbolFont{}{}")?;
  def_macro_noop("\\NewMathSymbol{}{}{}{}")?;
  def_macro_noop("\\NewMathDelimiter{}{}{}{}{}{}")?;
  def_macro_noop("\\NewMathAlphabet{}{}{}")?;
  def_macro_noop("\\NewTextAlphabet{}{}{}")?;
  def_macro_noop("\\UseAMStwoboldmath")?;
  RawTeX!("\\newif\\ifnfssone\\newif\\ifnfsstwo\\newif\\ifoldfss");
  DefRegister!("\\realparindent" => Dimension!("18pt"));
  def_macro_noop("\\resetsizehook{}{}{}{}")?;
});
