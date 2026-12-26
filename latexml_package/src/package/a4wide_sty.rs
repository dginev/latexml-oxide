use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl's a4wide.sty.ltxml sets nothing; a4wide.sty loads a4, then widens its page by `\@ptsize`.
  a4_sty::read_page_file("a4wide")?;
});
