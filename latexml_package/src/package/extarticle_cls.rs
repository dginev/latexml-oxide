use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // extsizes' `extarticle` (extarticle.cls) is the standard `article` with more body sizes (8pt-20pt, extarticle.cls:51-58);
  // the sizes are page layout, every other option is `article`'s. Without a binding it fell to OmniBus, whose
  // guesses then blocked a raw class built on it (opticajnl.cls `\LoadClass{extarticle}` lost its `\journal`,
  // 2403.09007).
  // The size is kept in `\@ptsize` as points (extarticle.cls:25, 51-58; 10 by `\ExecuteOptions`, :80), which a raw class
  // built on it may test; the `article` binding sets its own `0`, so the chosen size is restored once it has loaded.
  Digest!("\\def\\lx@extsizes@ptsize{10}")?;
  DeclareOption!("8pt",  "\\def\\lx@extsizes@ptsize{8}");
  DeclareOption!("9pt",  "\\def\\lx@extsizes@ptsize{9}");
  DeclareOption!("10pt", "\\def\\lx@extsizes@ptsize{10}");
  DeclareOption!("11pt", "\\def\\lx@extsizes@ptsize{11}");
  DeclareOption!("12pt", "\\def\\lx@extsizes@ptsize{12}");
  DeclareOption!("14pt", "\\def\\lx@extsizes@ptsize{14}");
  DeclareOption!("17pt", "\\def\\lx@extsizes@ptsize{17}");
  DeclareOption!("20pt", "\\def\\lx@extsizes@ptsize{20}");
  DeclareOption!(None, {
    Digest!("\\PassOptionsToClass{\\CurrentOption}{article}")?;
  });
  ProcessOptions!();
  RawTeX!(r"\let\lx@extsizes@stretch\baselinestretch");
  LoadClass!("article");
  // extsizes' copy of article.cls's title block (`declare_fnsymbol_title_block`), when extarticle is the document's class.
  engine::latex_constructs::declare_fnsymbol_title_block("extarticle", Some(false))?;
  Let!("\\@ptsize", "\\lx@extsizes@ptsize");
  // The class's real `\normalsize` (size8.clo … size20.clo: `\@xipt` 10.95 for 11pt, `\@xivpt` 14.4, `\@xviipt` 17.28,
  // `\@xxpt` 20.74).
  let size = Expand!(T_CS!("\\lx@extsizes@ptsize")).to_string();
  engine::latex_constructs::declare_class_normal_size(match size.trim() {
    "11" => Some(10.95),
    "14" => Some(14.4),
    "17" => Some(17.28),
    "20" => Some(20.74),
    size => size.parse().ok(),
  });
  // (not under another binding, it reads its size file at the stretch in force, and ends that after it: extarticle.cls:143)
  let own_class = lookup_string(engine::latex_constructs::DOCUMENT_CLASS_BINDING) == "extarticle";
  if own_class {
    RawTeX!(r"\let\baselinestretch\lx@extsizes@stretch\normalsize");
  }
  // Its page, its size file's for the class's size, not article's 10pt.
  engine::latex_constructs::declare_extsizes_page("extarticle", "article")?;
  if own_class {
    RawTeX!(r"\def\baselinestretch{}");
  }
});
