use latexml_package::prelude::*;

LoadDefinitions!({
  LoadClass!("book");
  // ut-thesis.cls:78-96: the margins by option, 1in by default, and half an inch for the binding (:58-66).
  let (inner, outer) = match last_class_option(&[
    "narrowmargins",
    "normalmargins",
    "widemargins",
    "extrawidemargins",
  ]) {
    Some("narrowmargins") => ("1.25in", "0.75in"),
    Some("widemargins") => ("1.75in", "1.25in"),
    Some("extrawidemargins") => ("2in", "1.5in"),
    _ => ("1.5in", "1in"),
  };
  geometry_sty::set_page(&s!(
    "top={outer},bottom={outer},inner={inner},outer={outer}"
  ))?;
  RequirePackage!("setspace");
  RawTeX!(
    r"\newif\ifmargins@equal
\newlength{\margin@base}
\newlength{\margin@offset}
\setlength{\margin@offset}{0.5in}
\newcommand*{\degree}    [1]{\gdef\@degree{#1}}
\newcommand*{\gradyear}  [1]{\gdef\@gradyear{#1}}
\newcommand*{\department}[2][Department of]%
  {\gdef\@deptpre{#1}\gdef\@deptname{#2}}
\author    {(author)}
\title     {(title)}
\degree    {(degree)}
\gradyear  {(gradyear)}
\department{(department)}
\newenvironment*{dedication}%
  {\thispagestyle{plain}
   \null
   \vfill
   \begin{flushright}}%
  {\end{flushright}
   \vfill
   \vfill
   \clearpage}
\newenvironment*{acknowledgements}%
  {\thispagestyle{plain}
   \begin{center}
   \section*{Acknowledgements}
   \end{center}
   \begingroup}%
  {\endgroup\clearpage}
\let\ocleardoublepage\cleardoublepage
\def\cleardoublepage{{\newpage\pagestyle{plain}\ocleardoublepage}}
\newcommand{\headerstyle}[1]{\footnotesize\MakeUppercase{#1}}
\setlength\abovecaptionskip{1ex}
\setlength\belowcaptionskip{1ex}"
  );
});
