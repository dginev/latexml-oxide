use crate::prelude::*;

LoadDefinitions!({
  DefEnvironment!("{alltt}", "<ltx:verbatim font='#font'>#body</ltx:verbatim>",
  font => {family => "typewriter", series => "medium", shape => "upright"},
  // alltt.sty:57 `\trivlist`: the paragraph before it ends, and its lines, each a paragraph, are a vertical list's
  mode => "internal_vertical",
  properties => { Ok(stored_map!(font::JOINS_LIST => true)) },
  before_digest => {
    for c in &['$', '&', '#', '^', '_', '%', '~'] {
      AssignCatcode!(*c, Catcode::OTHER);
    }
    AssignCatcode!(' ', Catcode::ACTIVE);
    Let!(&T_ACTIVE!(' '), T_CS!("\\space"));
    AssignCatcode!('\r' => Catcode::ACTIVE);    // Variant of \obeylines
    Let!("\\if@tempswa", "\\iffalse");
    Let!(&T_ACTIVE!('\r'), T_CS!("\\lx@verbatim@par"));
    AssignValue!("PRESERVE_NEWLINES", 1);
    // \@noligs: This SHOULD inhibit ligature substitution! (eg quotes, dots, etc!!!)
    // \frenchspacing\@vobeyspaces1
  },
  // (a line may begin with spaces, alltt.sty's `\leavevmode\null`)
  after_digest_begin => { enter_horizontal(); },
  // alltt.sty's `\trivlist`: the line of an aligning environment ends before and after it (OXIDIZED_DESIGN_DIVERGENCES
  // #1200)
  before_construct => sub[document, _whatsit] { note_aligned_line_end(document, "env")?; },
  after_construct => sub[document, _whatsit] { note_aligned_line_end(document, "env")?; });
});
