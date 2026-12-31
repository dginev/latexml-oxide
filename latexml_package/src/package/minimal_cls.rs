use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: minimal.cls.ltxml — loads article class
  // (minimal.cls sets no `\baselinestretch`, so one the paper set stands)
  RawTeX!(r"\let\lx@minimal@stretch\baselinestretch");
  LoadClass!("article");
  Let!("\\baselinestretch", "\\lx@minimal@stretch");
  // minimal.cls runs no size file: the registers are the format's (latex.ltx:536 `\parindent`), not article's
  // (`latex_constructs::read_size_file`); :38 `\textheight`.
  RawTeX!(r"\parindent=20pt\headheight\z@\headsep\z@\footskip\z@\topskip10pt\maxdepth4pt\marginparsep\z@\marginparpush\z@
\oddsidemargin\z@\evensidemargin\z@\marginparwidth\z@\topmargin\z@\footnotesep\z@
\skip\footins12pt plus4pt minus4pt\setlength{\textheight}{8in}");
});
