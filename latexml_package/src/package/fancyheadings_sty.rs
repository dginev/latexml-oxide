use crate::{prelude::*, shipped_class::shipped_file_has_code};

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: fancyheadings.sty.ltxml
  // Seems to be the same thing.
  RequirePackage!("fancyhdr");
  // The old file (version 1.98, :91-95) has registers where fancyhdr and today's fancyheadings.sty have macros: a paper
  // that ships it sets them with `\setlength` (2605.06836, 2602.16946, math9901055).
  for (name, value) in [
    ("\\headrulewidth", "0.4pt"),
    ("\\footrulewidth", "0pt"),
    ("\\plainheadrulewidth", "0pt"),
    ("\\plainfootrulewidth", "0pt"),
    ("\\footruleskip", ".3\\normalbaselineskip"),
  ] {
    if shipped_file_has_code("fancyheadings", "sty", &[&s!("\\newdimen{name}")]) {
      RawTeX!(&s!("\\let{name}\\@undefined\\newdimen{name}{name}{value}\\relax"));
    }
  }
});
