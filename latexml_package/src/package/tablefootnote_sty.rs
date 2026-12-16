use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // tablefootnote.sty:50-52 and :331-332 (`\IfFileExists{etoolbox.sty}`) require these; a document may use them
  // through tablefootnote alone (`\ifthenelse`, 2509.20986). Perl's binding loads none (KNOWN_PERL_ERRORS #1457).
  RequirePackage!("ltxcmds");
  RequirePackage!("letltxmacro");
  RequirePackage!("xifthen");
  RequirePackage!("etoolbox");
  // Perl: tablefootnote.sty.ltxml
  Let!("\\tablefootnote", "\\footnote");
});
