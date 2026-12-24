use latexml_package::prelude::*;

use crate::shipped_class::{class_code_contains, shipped_class_text};

LoadDefinitions!({
  LoadClass!("OmniBus");
  InputDefinitions!("tlp", noltxml => true, extension => Some(Cow::Borrowed("cls")));
  // new_tlp.cls:284-293 `\appendix` numbers equations "A1", figures and tables "A 1" in each appendix (1608.00730,
  // 2401.16124), the 2004 class's equations "A 1" too (cs0405076's :237-246). OmniBus's `\appendix` stood.
  let spaced = shipped_class_text("tlp")?.is_some_and(|text| {
    class_code_contains(&text, r"\theequation{\thesection\,\@arabic\c@equation}")
  });
  RawTeX!(if spaced {
    r"\def\lx@tlp@eqsep{\,}"
  } else {
    r"\def\lx@tlp@eqsep{}"
  });
  RawTeX!(
    r"\def\appendix{\par\lx@begin@appendix\@addtoreset{equation}{section}\@addtoreset{figure}{section}%
\@addtoreset{table}{section}\setcounter{section}\z@
\renewcommand\theequation{\@Alph\c@section\lx@tlp@eqsep\@arabic\c@equation}%
\renewcommand\thefigure{\@Alph\c@section\,\@arabic\c@figure}%
\renewcommand\thetable{\@Alph\c@section\,\@arabic\c@table}}"
  );
  DefMacro!("\\citeauthoryear{}{}{}", "#2 #3");
});
