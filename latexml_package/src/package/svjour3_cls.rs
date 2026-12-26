use latexml_core::definition::origin::{DefinitionOrigin, OriginGuard};

use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: svjour3.cls.ltxml `LoadClass('svjour')`. svjour3.cls (svjour1.cls, svjour2.cls) loads no svjour.cls: the
  // svjour binding's definitions are made in this class's load, so `\@ifclassloaded{svjour}` is false and the paper's
  // older svjour.cls is never read (its :93 "No valid journal specified": 2101.09497, 2110.05134, 2408.12532;
  // KNOWN_PERL_ERRORS #1300); the paper's svjour2.cls declaring svjour is (hep-ph0608235: `svjour_definitions`).
  let class = Expand!(Tokens!(T_CS!("\\@currname"))).to_string();
  svjour_cls::svjour_definitions(&class)?;
  // The page a float's panels are set in rows against (the panel grid rule, `declare_panel_page`) under `twocolumn`
  // (svjour3.cls:42, :1414 `\columnsep{1.5cc}`), as pdflatex gives it: 495pt in two 238.964pt columns, where the
  // registers' 345pt read as the column and twice it as the text (review rev79c2 finding 1). In one column 338pt under
  // `smallextended`, else 347pt at 9.5pt (svglov3.clo:42-57, :92-104).
  if is_document_class("svjour3") {
    let given = |name: &str| given_class_options().iter().any(|option| option == name);
    let (column, text, body) = if given("twocolumn") {
      (238.96417, 495.0, 10.0)
    } else if given("smallextended") {
      (338.0, 338.0, 10.0)
    } else {
      (347.0, 347.0, 9.5)
    };
    declare_panel_page(column, text, given("twocolumn"))?;
    declare_panel_body_size(body);
  }
  take_page_of_copy()?;
  // What editions of svjour3.cls papers ship add (run 347: 42 svjour3 papers), a copy without one leaving it to the
  // paper (`DefinitionOrigin::Fallback`):
  // - the economics edition's `\JEL{codes}` (6 copies, v3.2 and v3.3, 1402.2599's :314-317 "JEL Classification", its
  //   codes separated by `\and`), as `\subclass`: 1402.2599, 2110.08612, 2401.08594, 2404.18137, 2409.15978;
  // - the 2023 edition's back-matter statements (3 copies, 2411.13175's :1133-1159, 1315-1317): `{funding}`/`{Funding}`
  //   "Funding", `{dataavailability}`/`{data}` "Data Availability", `{conflict}`/`{Conflict}` "Conflict of interest",
  //   each a run-in bold heading over its text (2307.15129, 2411.13175, 2001.01655, 2403.11828).
  {
    let _class = OriginGuard::new(DefinitionOrigin::Fallback);
    DefMacro!("\\JELname", "JEL Classification");
    DefMacro!(
      "\\JEL{}",
      "\\lx@add@classification[scheme=JEL,name={\\JELname: }]{\\lx@sv@list@and#1}"
    );
    RawTeX!(r"\def\fundname{Funding}
\def\dataname{Data Availability}
\def\conflictname{Conflict of interest}
\def\funding{\par\small\rmfamily\trivlist\if!\fundname!\item[]\else\item[\hskip\labelsep{\bfseries\fundname}]\fi}
\def\endfunding{\endtrivlist}
\newenvironment{Funding}{\begin{funding}}{\end{funding}}
\def\dataavailability{\par\small\rmfamily\trivlist\if!\dataname!\item[]\else\item[\hskip\labelsep{\bfseries\dataname}]\fi}
\def\enddataavailability{\endtrivlist}
\newenvironment{data}{\begin{dataavailability}}{\end{dataavailability}}
\def\conflict{\par\small\rmfamily\trivlist\if!\conflictname!\item[]\else\item[\hskip\labelsep{\bfseries\conflictname}]\fi}
\def\endconflict{\endtrivlist}
\newenvironment{Conflict}{\begin{conflict}}{\end{conflict}}");
  }
  // svepjc3.clo:318-325 (the `epjc3` option's file, every census copy): the appendix equations restart once, "A.1" and
  // on through the appendices ("B.2"); the floats run on. 2203.00467.
  if crate::shipped_class::class_option_given("epjc3")? {
    RawTeX!(r"\def\appendix{\par\lx@begin@appendix\setcounter{section}{0}\setcounter{subsection}{0}\setcounter{equation}{0}%
\def\theequation{\@Alph\c@section.\@arabic\c@equation}}");
  }
  // svjour3.cls:304-322 (1401.6947's, 1402.2599's): `\keywords`, `\subclass`, `\PACS`, `\CRclass` and `\JEL` set their
  // items' `\and` to a centred dot (upstream #2263; KNOWN_PERL_ERRORS #1272).
  DefMacro!("\\lx@sv@list@and", "\\def\\and{\\ifhmode\\unskip\\nobreak\\fi\\ $\\cdot$ }");
  // svjour3.cls :474-478 (every copy, 0712.0031's) `\lastand`, the separator before the last author in the title (", and"),
  // which papers write in `\author` (`\author{Silvia Chiappa\thanks{…} \lastand Ulrich Paquet}`, 1907.12906): an `\and`
  // (Perl's binding lacks it: KNOWN_PERL_ERRORS #813).
  Let!("\\lastand", "\\and");
  // The astronomical journal abbreviations 9 copies paste in (0812.0839, 1111.3868, 1406.4364).
  crate::shipped_class::provide_shipped_aas_macros("svjour3")?;
});
