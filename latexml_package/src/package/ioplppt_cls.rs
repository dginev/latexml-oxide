//! ioplppt.sty — IOP Publishing's preprint style of 1993, the LaTeX 2.09 ancestor of iopart.cls: it lends its markup to
//! [`super::iopart_support_sty`], and what the old style does otherwise is here. Perl has no binding. TeX Live has no
//! copy; line numbers are of the 915-line file "Version 1.1 20 September 1993" (nucl-ex9808007, nucl-ex9707004,
//! gr-qc9804005), with its size file iopl12.sty and its option iopfts.sty.
//! Witnesses hep-ph9602260, adap-org9704001, physics9908057, quant-ph9906100.
use crate::prelude::*;

/// `\cs{…}…[opt]`: `args` arguments, then an option where a `[` follows at once (the style's `\futurelet\next`, :363-367,
/// :507, :568: after a space it is text), handed to `to[opt]{…}…`.
fn def_option_after(cs: &str, args: usize, to: &str) -> Result<()> {
  let (cs, params) = parse_prototype(&format!("{cs}{}", "{}".repeat(args)), true)?;
  let to = T_CS!(to);
  let body = ExpansionBody::Closure(Rc::new(move |args: Vec<ArgWrap>| {
    let option = if if_next(T_OTHER!("["))? {
      read_optional(None)?
    } else {
      None
    };
    let mut call = vec![Some(option.unwrap_or_default())];
    call.extend(
      args
        .iter()
        .map(|arg| Some(Tokens::new(arg.unlist_cow().to_vec()))),
    );
    Ok(Invocation!(to, call))
  }));
  def_macro(cs, params, body, None)
}

#[rustfmt::skip]
LoadDefinitions!({
  // :56-69, and `iopfts`, whose file holds the bold Greek letters and AMS symbols. Any other option is a style of its own
  // (`[12pt,epsfig]`), which LaTeX 2.09 loads after the class: no catch-all.
  for option in ["10pt", "11pt", "12pt", "twoside", "twocolumn", "titlepage", "draft"] {
    DeclareOption!(option, { Digest!("\\PassOptionsToClass{\\CurrentOption}{article}")?; });
  }
  DeclareOption!("iopfts", { AssignValue!("lx@ioplppt@iopfts" => true, Scope::Global); });
  ProcessOptions!();
  LoadClass!("article");
  // Lent: a name the old style lacks is the paper's to define (`\newenvironment{keywords}`); its own environments are not.
  require_package_borrowed("iopart_support")?;
  for name in ["harvard", "indented", "numparts", "numrefs", "refs", "thereferences"] {
    claim_borrowed_meanings(&[&s!("\\{name}"), &s!("\\end{name}")]);
  }
  if lookup_bool("lx@ioplppt@iopfts") {
    RequirePackage!("iopams");
    // iopfts.sty:770-776
    DefPrimitive!("\\opentri", "\u{25B3}");
    DefPrimitive!("\\opentridown", "\u{25BD}");
    DefPrimitive!("\\fulltri", "\u{25B2}");
    DefPrimitive!("\\fulltridown", "\u{25BC}");
  }

  // Counters, flags and lengths a paper may set (:71-88), and :118-131 the list labels
  RawTeX!(r"\newif\ifpmb\newcounter{firstpage}\newcounter{jnl}\newcounter{yr}\setcounter{yr}{93}\newcounter{eqnval}
\newcounter{tabtype}\newcounter{figtype}\newlength{\varind}\newlength{\figdepth}\newlength{\figwidth}\newlength{\secfigwidth}
\newlength{\digitwidth}\newlength{\indentedwidth}\setlength{\indentedwidth}{26pc}
\def\labelenumi{(\theenumi)}\def\theenumi{\roman{enumi}}\def\labelenumii{(\theenumii)}\def\theenumii{\alph{enumii}}
\def\labelenumiii{\theenumiii.}\def\theenumiii{\arabic{enumiii}}\def\labelenumiv{\theenumiv.}\def\theenumiv{\arabic{enumiv}}
\def\p@enumii{\theenumi.}\def\p@enumiii{\p@enumii.\theenumii}\def\p@enumiv{\p@enumiii.\theenumiii}");
  // iopl12.sty:92-95 the heading's number ends with a point; :552-562 so does a caption's label
  RawTeX!(r"\def\fnum@section{\thesection.}\def\fnum@subsection{\thesubsection.}\def\fnum@subsubsection{\thesubsubsection.}
\def\format@title@figure#1{\lx@tag[][. ]{\lx@fnum@@{figure}}#1}\def\format@title@table#1{\lx@tag[][. ]{\lx@fnum@@{table}}#1}");
  // iopl12.sty:121-138: the appendix leaves the equations counted as they were (iopart's numbers them by section)
  Let!("\\appendix", "\\lx@iopart@appendix@star");

  // :226-250 the marks are signs, counted from 1 (so the title page's first is the second sign) and again on each page.
  // A document of ours has no pages: after the title page's `\newpage` they start again, and after the ninth they repeat.
  RawTeX!(r"\setcounter{footnote}{1}\def\thefootnote{\fnsymbol{footnote}}
\def\@fnsymbol#1{\ifnum#1>\z@\lx@ioplppt@sign{\numexpr#1-9*((#1-5)/9)\relax}\fi}
\def\lx@ioplppt@sign#1{\ifcase#1\or\TextOrMath\textdagger\dagger\or\TextOrMath\textdaggerdbl\ddagger\or\TextOrMath\textsection\mathsection
\or\TextOrMath\textbardbl\|\or\TextOrMath\textparagraph\mathparagraph\or+\or*\or\TextOrMath{♯}\sharp
\or\TextOrMath{\textdagger\textdagger}{\dagger\dagger}\fi}
\newcommand\ftnote[1]{\setcounter{footnote}{#1}\addtocounter{footnote}{-1}\footnote}");

  // :279-314 the journals, not iopart's from the ninth on
  RawTeX!(r"\newcommand{\jl}[1]{\setcounter{jnl}{#1}\ifnum\thejnl=12\global\pmbtrue\fi\ifnum\thejnl=15\global\pmbtrue\fi}
\def\journal{\ifcase\c@jnl Institute of Physics Publishing\or J. Phys.\ A: Math.\ Gen.\or J. Phys.\ B: At.\ Mol.\ Opt.\ Phys.\or
J. Phys.:\ Condens. Matter\or J. Phys.\ G: Nucl.\ Part.\ Phys.\or Inverse Problems\or Class. Quantum Grav.\or Network\or
Nonlinearity\or Quantum Opt.\or Waves in Random Media\or Pure Appl. Opt.\or Phys. Med. Biol.\or
Modelling Simul.\ Mater.\ Sci.\ Eng.\or Plasma Phys. Control. Fusion\or Physiol. Meas.\or Sov.\ Lightwave Commun.\or
High Perform.\ Polym.\or J.\ Hard Mater.\or J.\ Phys.\ D: Appl.\ Phys.\or Supercond.\ Sci.\ Technol.\or
Semicond.\ Sci.\ Technol.\or Nanotechnology\or Meas.\ Sci.\ Technol.\or Plasma Source Sci.\ Technol.\or
Smart Mater.\ Struct.\or J.\ Micromech.\ Microeng.\or Distrib.\ Syst.\ Engng\else Institute of Physics Publishing\fi}");
  // :404-406, :336-341 `\submitted` names the journal where `\maketitle` prints, which then turns the page
  RawTeX!(r"\def\@submitted{}\def\submitted{\def\@submitted{\lx@add@pubnote[role=journal,name={Submitted to:~}]{\journal}}}
\let\lx@ioplppt@maketitle\maketitle\def\maketitle{\@submitted\lx@ioplppt@maketitle\setcounter{footnote}{0}}");
  // :316-329 the copyright line at the foot of the title page
  RawTeX!(r"\def\catchline{}\def\cpyrtline{}\def\cpyrt#1{\lx@add@frontmatter{ltx:note}[role=copyright]{\copyright\ 19\theyr\ #1}}
\def\USG{\cpyrt{US Government}}\def\BCC{\cpyrt{British Crown Copyright}}\def\AEA{\cpyrt{AEA Technology}}
\def\HMSO{\cpyrt{Controller HMSO}}\def\Euratom{\cpyrt{EURATOM}}");

  // :345-382 the titles, each with its short form after it; the types of article as the style prints them
  Let!("\\lx@ioplppt@title", "\\title");
  Let!("\\lx@ioplppt@article", "\\article");
  def_option_after("\\title", 1, "\\lx@ioplppt@title")?;
  Let!("\\paper", "\\title");
  def_option_after("\\article", 2, "\\lx@ioplppt@article")?;
  RawTeX!(r"\def\review#1{\article{REVIEW \ifpmb\else ARTICLE\fi}{#1}}\def\topical#1{\article{TOPICAL REVIEW}{#1}}
\def\ireview#1{\article{INTRODUCTORY REVIEW}{#1}}\def\comment#1{\article{COMMENT}{#1}}\def\note#1{\article{NOTE}{#1}}
\def\prelim#1{\article{PRELIMINARY COMMUNICATION}{#1}}\def\letter#1{\article{LETTER TO THE EDITOR}{#1}}");
  // :390-402, :409-424, :438-461 the classifications and the abstracts in other languages
  RawTeX!(r"\def\ams#1{\lx@add@classification[scheme=ams,name={AMS classification scheme numbers:~}]{#1}}
\def\pacno#1{\lx@add@classification[scheme=pacs,name={PACS number:~}]{#1}}
\def\pacs#1{\lx@add@classification[scheme=pacs,name={PACS numbers:~}]{#1}}
\def\frenchabs#1{\lx@add@frontmatter{ltx:abstract}[name={R\'esum\'e}]{#1}}
\def\germanabs#1{\lx@add@frontmatter{ltx:abstract}[name={Zusammenfassung}]{#1}}
\def\englishabs#1{\lx@add@frontmatter{ltx:abstract}[name={Abstract}]{#1}}
\def\resume#1{\section*{R\'esum\'e}#1\par}\def\zus#1{\section*{Zusammenfassung}#1\par}");

  // :469-471, :497-501, :545-551, :749 displays and tables (:741 `\cases` is plain's in `\displaystyle`)
  RawTeX!(r"\def\ceqno{\begin{equation}\begin{array}{@{}*{4}{l}}\dsty}\def\endceqno{\end{array}\end{equation}}
\def\centre#1#2{\multicolumn{#1}{c}{#2}}\def\crule#1{\multispan{#1}{\hrulefill}}\def\mat#1{\underline{\underline{\bf #1}}}
\def\lineup{\def\0{\hbox{\phantom{\footnotesize\rm 0}}}\def\m{\hbox{$\phantom{-}$}}\def\-{\llap{$-$}}}
\def\varindent#1{\indented}\let\endvarindent\endindented\def\nonum{\item[]}");
  // :505-539, :564-633, :737-739 the floats, their place after the caption
  DefMacro!("\\lx@ioplppt@table[]{}", "\\begin{table}\\caption{#2}\\lineup\\begin{tabular}{@{}l*{15}{l}}");
  DefMacro!("\\lx@ioplppt@figure[]{}", "\\begin{figure}\\caption{#2}\\end{figure}");
  DefMacro!("\\lx@ioplppt@sidecap[]{}{}{}", "\\Figure{#4}");
  DefMacro!("\\lx@ioplppt@side[]{}{}{}", "\\Figure{#3}\\Figure{#4}");
  DefMacro!("\\lx@ioplppt@varside[]{}{}{}{}", "\\Figure{#4}\\Figure{#5}");
  for table in ["\\Table", "\\widetable", "\\fulltable"] {
    def_option_after(table, 1, "\\lx@ioplppt@table")?;
  }
  def_option_after("\\Figure", 1, "\\lx@ioplppt@figure")?;
  def_option_after("\\sidecap", 3, "\\lx@ioplppt@sidecap")?;
  def_option_after("\\side", 3, "\\lx@ioplppt@side")?;
  def_option_after("\\varside", 4, "\\lx@ioplppt@varside")?;
  RawTeX!(r"\def\endtab{\end{tabular}\end{table}}\let\endTable\endtab\let\endwidetable\endtab\let\endfulltable\endtab
\def\tabnotes{\end{tabular}\indented}\def\endtabnotes{\endindented\end{table}}\def\ptwofigures#1#2#3#4{\Figure{#2}\Figure{#4}}
\def\figblank{\addtocounter{figure}{1}}\def\tabblank{\addtocounter{table}{1}}
\def\Tables{\newpage\section*{Tables and table captions}}\def\Figures{\newpage\section*{Figure captions}}");

  // :735-756 `\i` and `\d` are the roman letters of mathematics, `\ii` and `\du` the dotless i and the accent. In text the
  // style's two err; there they keep LaTeX's meaning. (`\protected`: a cell's first token is not expanded, tex.web §782.)
  Let!("\\ii", "\\i");
  Let!("\\du", "\\d");
  DefMath!("\\lx@ioplppt@d", "\u{2146}", role => "DIFFOP", meaning => "differential-d", alias => "\\d");
  DefMath!("\\lx@ioplppt@i", "\u{2148}", role => "ID", meaning => "imaginary-i", alias => "\\i");
  RawTeX!(r"\protected\def\i{\ifmmode\lx@ioplppt@i\else\ii\fi}\protected\def\d{\ifmmode\expandafter\lx@ioplppt@d\else\expandafter\du\fi}");
  // :725-733, :785-788, :845 letters and signs
  RawTeX!(r"\let\scap\sc\def\sc{\protect\scriptsize}\def\itsc{\protect\scriptsize\it}\def\bfsc{\protect\scriptsize\bf}
\newcommand{\text}[1]{\mbox{#1}}\newcommand{\bold}[1]{{\bf #1}}\newcommand{\nohyphens}{}\newcommand{\dash}{------}
\newcommand{\NET}{{\em Network\/} }\newcommand{\ZP}{{\em Z. Phys.} }
\def\do#1#2{\def#1{\mathbf{#2}}}\do\bGamma\Gamma\do\bDelta\Delta\do\bTheta\Theta\do\bLambda\Lambda\do\bXi\Xi\do\bPi\Pi
\do\bSigma\Sigma\do\bUpsilon\Upsilon\do\bPhi\Phi\do\bPsi\Psi\do\bOmega\Omega\let\do\relax");
  DefPrimitive!("\\opencirc", "\u{25CB}");
  DefPrimitive!("\\opensqr", "\u{25A1}");
  DefPrimitive!("\\fullcirc", "\u{25CF}");
  DefPrimitive!("\\fullsqr", "\u{25A0}");

  // iopl10.sty:41, iopl12.sty:41: the page a float's panels are set against, as iopart's
  if is_document_class("ioplppt") {
    let (text, body) = match last_declared_class_option(&["10pt", "11pt", "12pt"]) {
      Some("11pt" | "12pt") => (446.39996, 12.0),
      _ => (372.0, 10.0),
    };
    declare_panel_page(text, text, false)?;
    declare_panel_body_size(body);
  }
});
