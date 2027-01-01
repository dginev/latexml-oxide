use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: lscape.sty.ltxml
  // lscape.sty:35 `\RequirePackage{graphics}`: a paper that loads lscape has `\includegraphics`, `\scalebox`,
  // `\resizebox` without loading graphics itself (Perl's binding lacks the load, KNOWN_PERL_ERRORS #692; witnesses
  // 0710.2354, 0802.0639, 1007.2821).
  RequirePackage!("graphics");
  // Conceivably could be useful to add "pagination markers"
  // (empty elements that are normally ignored) at beginning and end
  DefEnvironment!("{landscape}", "#body",
    mode => "internal_vertical", // lscape.sty:38-41 `\clearpage\begingroup` (`\moveright5mm\vbox{…}`, 0803.2463)
    // The begin code opens a `\begingroup` (a semi_simple_group) of its own: lscape.sty:38-42 `\begingroup`.
    tex_group => { TexGroup::SemiSimple },
    before_digest_end => { leave_horizontal()?; }, // :56-57 `\clearpage\endgroup`
    // (its line is the page's height, lscape.sty:43-48, which the registers here are not: no float in it states a line)
    before_digest => { declare_page_unknown_here(); });
});
