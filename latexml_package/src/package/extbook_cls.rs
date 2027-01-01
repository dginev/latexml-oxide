use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // extsizes' `extbook` (extbook.cls) is the standard `book` with more body sizes (8pt-20pt, extbook.cls:37-44);
  // the sizes are page layout, every other option is `book`'s. Without a binding it fell to OmniBus (see
  // `extarticle`, whose OmniBus guesses blocked opticajnl.cls's `\journal`, 2403.09007).
  // The size is kept in `\@ptsize`, 0, 1, 2 for 10, 11, 12pt, else points (extbook.cls:37-44; 0 at first, :9), which a raw class
  // built on it may test; the `book` binding sets its own `0`, so the chosen size is restored once it has loaded.
  Digest!("\\def\\lx@extsizes@ptsize{0}")?;
  DeclareOption!("8pt",  "\\def\\lx@extsizes@ptsize{8}");
  DeclareOption!("9pt",  "\\def\\lx@extsizes@ptsize{9}");
  DeclareOption!("10pt", "\\def\\lx@extsizes@ptsize{0}");
  DeclareOption!("11pt", "\\def\\lx@extsizes@ptsize{1}");
  DeclareOption!("12pt", "\\def\\lx@extsizes@ptsize{2}");
  DeclareOption!("14pt", "\\def\\lx@extsizes@ptsize{14}");
  DeclareOption!("17pt", "\\def\\lx@extsizes@ptsize{17}");
  DeclareOption!("20pt", "\\def\\lx@extsizes@ptsize{20}");
  DeclareOption!(None, {
    Digest!("\\PassOptionsToClass{\\CurrentOption}{book}")?;
  });
  ProcessOptions!();
  RawTeX!(r"\let\lx@extsizes@stretch\baselinestretch");
  LoadClass!("book");
  // extsizes' copy of book.cls's title block (`declare_fnsymbol_title_block`), when extbook is the document's class.
  engine::latex_constructs::declare_fnsymbol_title_block("extbook", Some(true))?;
  Let!("\\@ptsize", "\\lx@extsizes@ptsize");
  // (not under another binding, it reads its size file at the stretch in force, and ends that after it: extbook.cls:134)
  let own_class = lookup_string(engine::latex_constructs::DOCUMENT_CLASS_BINDING) == "extbook";
  if own_class {
    RawTeX!(r"\let\baselinestretch\lx@extsizes@stretch\normalsize");
  }
  // Its page, its size file's for the class's size, not book's 10pt.
  engine::latex_constructs::declare_extsizes_page("extbook", "book")?;
  if own_class {
    RawTeX!(r"\def\baselinestretch{}");
  }
});
