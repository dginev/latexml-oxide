use crate::prelude::*;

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
