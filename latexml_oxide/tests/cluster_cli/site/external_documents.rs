//! xr's `\externaldocument` in a site: the database answers for a declared document as its `.aux` does in TeX (public
//! issue 1025; OXIDIZED_DESIGN_DIVERGENCES #891). The numbers are pdflatex's, both documents run twice.
use super::{Folder, content, text};

fn declares(xr: &str, body: &str) -> String {
  format!(
    "\\documentclass{{article}}\\usepackage{{{xr}}}\\begin{{document}}\n{body}\n\\end{{document}}\n"
  )
}

/// `source.tex` as the document `Source` of the site at `o/`, on the page `o/source.html`.
fn place(source: &str) -> String {
  let page = source.to_lowercase();
  format!("--dbfile=o/s.db --documentid={source} --dest=o/{page}.html {source}.tex")
}

fn prescan(site: &Folder, sources: &[&str]) {
  for source in sources {
    site.run(&format!("--prescan {}", place(source))).clean();
  }
}

/// Where the references of a page lead, with their text.
fn leads(site: &Folder, page: &str) -> Vec<String> {
  let refs = site.refs(page).into_iter();
  let refs = refs.map(|shown| {
    shown
      .rsplit_once(" | ")
      .map_or(String::new(), |(r, _)| r.to_string())
  });
  refs.collect()
}

/// A declared document's labels and `\bibitem`s are read under the prefix, before the rest of the site and after the
/// document's own; of two declarations that give one name the later stands, and `nocite` keeps the entries out.
/// Red (MAIN1517): no prefix is known, and `\ref{x}` leads to C, the last document with the label, with a Warning.
/// Witnesses 1412.2668 (nine prefixes, one within another), 1603.00954 (no prefix), 1712.08411 (declares itself).
#[test]
fn a_declared_document_answers_under_its_prefix() {
  let a = declares(
    "xr",
    r"\section{One}\section{Two}\label{x}\label{log-y}\label{own} \cite{k}.
\begin{thebibliography}{9}\bibitem{j} J.\bibitem{k} K.\end{thebibliography}",
  );
  let l = declares(
    "xr",
    r"\section{One}\section{Two}\section{Three}\label{y}\label{z}",
  );
  let c = declares("xr", r"\section{Of C}\label{x}");
  let b = declares(
    r"xr}\externaldocument{A}\externaldocument[p-log-]{L}\externaldocument[p-]{A}\externalcitedocument[n-][nocite]{A}\externaldocument[self-]{B",
    r"\section{B}\label{own} \ref{x}, \ref{own}, \ref{p-x}, \ref{p-log-y}, \ref{p-log-z}, \ref{self-own}, \cite{p-k}, \cite{n-k}.",
  );
  let site = Folder::new(&[("A.tex", &a), ("L.tex", &l), ("C.tex", &c), ("B.tex", &b)]);
  prescan(&site, &["A", "L", "C", "B"]);
  site
    .run(&format!("--noscan {}", place("B")))
    .reports_one(&["Warning:expected:ids Missing Entry for citation: n-k"]);
  assert_eq!(leads(&site, "o/b.html"), [
    "a.html#S2 | 2",
    "#S1 | 1",
    "a.html#S2 | 2",
    "a.html#S2 | 2",
    "l.html#S3 | 3",
    "#S1 | 1",
    "a.html#bib.bib2 | 2",
    " | n-k"
  ]);
}

/// `{file}` is a path from the main source's folder, whichever file declares it, so one of two documents with one
/// name is meant; the site's Warning names each declared document it does not hold once, also one no `\ref` uses, a
/// prescan none, and without a database each declaration without an `.aux` has its own as before. Red (MAIN1517):
/// every declaration warns at each step. Witnesses 2203.16652, 1906.09200, 1301.0750 (`../GOE/airy2GOE`).
#[test]
fn a_declared_file_is_named_from_the_main_sources_folder() {
  let x = declares("xr", r"\section{X}\label{s}");
  let y = declares("xr", r"\section{Y}\section{Z}\label{s}");
  let main = declares(
    r"xr}\externaldocument[X-]{app}\input{../y/decl",
    r"\section{B} \ref{X-s}, \ref{Y-s}, \ref{N-s}.",
  );
  let declared =
    r"\externaldocument[Y-]{../y/app}\externaldocument[N-]{x/app}\externaldocument[M-]{x/app}";
  let site = Folder::new(&[]);
  for folder in ["x", "y"] {
    std::fs::create_dir(site.path(folder)).expect(folder);
  }
  for (name, source) in [
    ("x/app.tex", x.as_str()),
    ("y/app.tex", &y),
    ("x/main.tex", &main),
    ("y/decl.tex", declared),
  ] {
    site.write(name, source);
  }
  let runs = [("X", "x/app"), ("Y", "y/app"), ("B", "x/main")];
  let place = |(id, source): (&str, &str)| {
    format!(
      "--dbfile=o/s.db --sitedirectory=o --documentid={id} --dest=o/{source}.html {source}.tex"
    )
  };
  for document in runs {
    site.run(&format!("--prescan {}", place(document))).clean();
  }
  let run = site.run(&format!("--noscan {}", place(runs[2])));
  assert_eq!(run.reports(), [
    "Warning:missing_file:x/app.aux No file x/app.aux; labels not imported (xr)",
    "Warning:expected:ids Missing Target for Label: LABEL:N-s"
  ]);
  assert_eq!(leads(&site, "o/x/main.html"), [
    "app.html#S1 | 1",
    "../y/app.html#S2 | 2",
    " | LABEL:N-s"
  ]);
  let run = site.run("--dest=k/main.html x/main.tex");
  let no_file = |file: &str| {
    format!("Warning:missing_file:{file}.aux No file {file}.aux; labels not imported (xr)")
  };
  assert_eq!(run.reports(), [
    no_file("app"),
    no_file("../y/app"),
    no_file("x/app"),
    no_file("x/app"),
    "Warning:expected:ids Missing Target for Label: LABEL:N-s,LABEL:X-s,LABEL:Y-s".to_string()
  ]);
}

/// Beside an `.aux` the page gives link and number: a number of an older LaTeX run goes, one that agrees ("S3 (a)" too) keeps
/// this document's word for the type. The author's URL stays, unless it is a page of this site, where hyperref's anchor is
/// on none, or the label is this document's too; the text of an `.aux` whose document the site does not hold stays, whoever else has the label. Red
/// (MAIN1517): the prefixed references stay text, and `\ref{gone}` leads to C. Witnesses 1307.3388, 1412.2668, 2508.18808.
#[test]
fn the_site_links_what_an_aux_prints() {
  let a = declares(
    "hyperref,cleveref",
    r"\section{One}\label{x}\section{Two}\label{y}\renewcommand\thesection{S\arabic{section} (a)}\section{Three}\label{z}",
  );
  let c = declares("xr", r"\section{Of C}\label{gone}");
  let b = declares(
    r"xr-hyper,hyperref,cleveref}\crefname{section}{Sect.}{Sects.}\externaldocument[P-]{A}\externaldocument[U-]{A}[http://e.org/A.pdf]\externaldocument[H-]{A}[a.html]\externaldocument{A}[http://e.org/A.pdf]\externaldocument{old",
    r"\section{B}\label{x} \ref{P-x}, \cref{P-x}, \cref{P-z}, \cref{P-y}, \ref{U-x}, \ref{H-x}, \ref{gone}, \ref{x}.",
  );
  let record = |label: &str, n: &str| {
    format!(
      "\\newlabel{{{label}}}{{{{{n}}}{{1}}{{T}}{{section.{n}}}{{}}}}\n\\newlabel{{{label}@cref}}{{{{[section][{n}][]{n}}}{{[1][1][]1}}}}\n"
    )
  };
  let aux = [record("x", "1"), record("y", "7"), record("z", "S3 (a)")].concat();
  let site = Folder::new(&[
    ("A.tex", &a),
    ("C.tex", &c),
    ("B.tex", &b),
    ("A.aux", &aux),
    ("old.aux", "\\newlabel{gone}{{8}{1}}\n"),
  ]);
  prescan(&site, &["A", "C", "B"]);
  site.run(&format!("--noscan {}", place("B"))).clean();
  assert_eq!(leads(&site, "o/b.html"), [
    "a.html#S1 | 1",
    "a.html#S1 | Sect. 1",
    "a.html#S3 | Sect. S3 (a)",
    "a.html#S2 | section 2",
    "http://e.org/A.pdf#section.1 | 1",
    "a.html#S1 | 1",
    " | 8",
    "#S1 | 1"
  ]);
}

/// Each page of a split document knows what the whole declares, also where processes of their own render them, and
/// leads to the page that holds the label. Red (MAIN1517): every label is missing.
#[test]
fn split_pages_read_the_declaration() {
  let a = declares(
    "xr",
    r"\section{One}\section{Two}\label{x}\begin{equation}\label{e}a\end{equation}",
  );
  let b = declares(
    r"xr}\externaldocument[A-]{A",
    r"\newcount\n \loop\section{Unit}\ref{A-x} \ref{A-e}\advance\n1 \ifnum\n<65 \repeat",
  );
  let site = Folder::new(&[("A.tex", &a), ("B.tex", &b)]);
  let split = "--split --splitat=section";
  site
    .run(&format!("--prescan {split} {}", place("A")))
    .clean();
  site
    .run(&format!("--prescan {split} {}", place("B")))
    .clean();
  let args = format!("--noscan {split} {}", place("B"));
  let run = Folder::finish(site.command(&args).env("LATEXML_RENDER_JOBS", "2"));
  run.clean();
  assert!(run.log.contains("2 worker(s) over 66 pages"), "{}", run.log);
  for page in ["o/B.S1.html", "o/B.S65.html"] {
    assert_eq!(
      leads(&site, page),
      ["A.S2.html | 2", "A.S2.html#E1 | 1"],
      "{page}"
    );
  }
}

/// XML made in a first step keeps the declaration, no page shows it, and a title another document prints is read as
/// its own document declares. Entries made from a `.bib` answer once their document is rendered, without a false
/// Warning. Red (MAIN1517): no declaration in the XML, `A-x` in C's text, "Missing bibkeys: A-k". Witness 1312.7580.
#[test]
fn the_declaration_travels_with_the_document() {
  let a = declares(
    "xr",
    r"\section{One}\section{Zorn}\label{x} \cite{k}.\bibliographystyle{plain}\bibliography{refs}",
  );
  let b = declares(
    r#"xr}\externaldocument[A-]{A}\externaldocument[G&">-][nocite]{gone}[http://e.org/]\usepackage{nameref"#,
    r"\section{Proof of \ref{A-x}}\label{pf} \cite{A-k}.\bibliographystyle{plain}\bibliography{refs}",
  );
  let c = declares(
    r"xr,nameref}\externaldocument[B-]{B",
    r"\section{C} \nameref{B-pf}",
  );
  let bib = "@book{k, author={K. Kay}, title={T}, year=1984, publisher={P}}\n@book{l, author={L. Ell}, title={U}, year=1985, publisher={P}}\n";
  let site = Folder::new(&[
    ("A.tex", &a),
    ("B.tex", &b),
    ("C.tex", &c),
    ("refs.bib", bib),
  ]);
  let missing = |file: &str| {
    format!("Warning:missing_file:{file}.aux No file {file}.aux; labels not imported (xr)")
  };
  let step = site.run("--nopost --documentid=B --dest=B.xml B.tex");
  assert_eq!(step.reports(), [missing("A"), missing("gone")]);
  let xml = site.page("B.xml");
  let declared: Vec<&str> = xml
    .lines()
    .filter(|line| line.starts_with("<?latexml external"))
    .collect();
  assert_eq!(declared, [
    r#"<?latexml externaldocument="A" missing="A.aux" prefix="A-"?>"#,
    r#"<?latexml externaldocument="gone" missing="gone.aux" nocite="nocite" prefix="G&amp;&quot;&gt;-"?>"#
  ]);

  prescan(&site, &["A"]);
  let of_xml = "--dbfile=o/s.db --dest=o/b.html B.xml";
  site.run(&format!("--prescan {of_xml}")).clean();
  prescan(&site, &["C"]);
  site.run(&format!("--noscan {}", place("A"))).clean();
  assert_eq!(site.run(&format!("--noscan {of_xml}")).reports(), [
    missing("gone")
  ]);
  site.run(&format!("--noscan {}", place("C"))).clean();
  assert_eq!(leads(&site, "o/b.html"), [
    "a.html#S2 | 2",
    "a.html#A.bibA.bib.bib1 | 1"
  ]);
  assert!(!site.page("o/b.html").contains("externaldocument"));
  assert_eq!(text(&content(&site.page("o/c.html"))), "1 C Proof of 2");
}

/// A title's or caption's copy (contents, lists, `\nameref`) says the page's number too, not an older `.aux`'s, and an
/// `.aux`'s own where the site does not hold its document. (TeX's
/// `\nameref` in D reads D's own prefixes, OXIDIZED_DESIGN_DIVERGENCES #891.) Red (MAIN1517): each copy says 7 beside a
/// heading with 2.
#[test]
fn a_copied_title_says_the_pages_number() {
  let a = declares("xr", r"\section{One}\section{Two}\label{x}");
  let c = declares("xr", r"\section{Of C}\label{gone}");
  let b = declares(
    r"xr,nameref}\externaldocument[A-]{A}\externaldocument{A}\externaldocument{old",
    r"\tableofcontents\listoffigures\listoftables
\section{Of \ref{A-x}, \textbf{\ref{x}}, \ref{gone}}\label{pf}
\begin{figure}\caption{Fig \ref{A-x}}\label{f}\end{figure}\begin{table}\caption{Tab \ref{A-x}}\end{table}",
  );
  let d = declares(
    r"xr,nameref}\externaldocument[B-]{B",
    r"\section{D} \nameref{B-pf}. \nameref{B-f}.",
  );
  let site = Folder::new(&[
    ("A.tex", &a),
    ("C.tex", &c),
    ("B.tex", &b),
    ("D.tex", &d),
    ("A.aux", "\\newlabel{x}{{7}{1}}\n"),
    ("old.aux", "\\newlabel{gone}{{8}{1}}\n"),
  ]);
  prescan(&site, &["A", "C", "B", "D"]);
  site.run(&format!("--noscan {}", place("B"))).clean();
  site.run(&format!("--noscan {}", place("D"))).clean();
  assert_eq!(
    text(&content(&site.page("o/b.html"))),
    "Contents 1 Of 2, 2, 8 List of Figures 1 Fig 2 List of Tables 1 Tab 2 1 Of 2, 2, 8 Figure 1: Fig 2 Table 1: Tab 2"
  );
  assert_eq!(
    text(&content(&site.page("o/d.html"))),
    "1 D Of 2, 2, 8. Fig 2."
  );
}

/// A title of another document whose own `.aux` answered it keeps that number, whatever this document's declarations
/// say of the same label. Red (XRDBr1): "Proof of 1", the number of A.
#[test]
fn a_title_of_another_document_is_not_read_by_this_ones_declarations() {
  let a = declares("xr", r"\section{A}\label{t}");
  let b = declares(
    r"xr}\externaldocument{gone",
    r"\section{Proof of \ref{t}}\label{p}",
  );
  let c = declares(
    r"xr,nameref}\externaldocument{A}\externaldocument[B-]{B",
    r"\section{C} \nameref{B-p}, \ref{t}.",
  );
  let site = Folder::new(&[
    ("A.tex", &a),
    ("B.tex", &b),
    ("C.tex", &c),
    ("gone.aux", "\\newlabel{t}{{4}{1}}\n"),
  ]);
  prescan(&site, &["A", "B", "C"]);
  site.run(&format!("--noscan {}", place("C"))).clean();
  assert_eq!(text(&content(&site.page("o/c.html"))), "1 C Proof of 4, 1.");
}

/// The document's name in the site is the stem of the file opened, as TeX's `\jobname` is, not of the argument.
/// Red (XRDBr0): `v1.2` is stored as `v1`.
#[test]
fn the_opened_file_names_the_document() {
  let old = declares("xr", r"\section{Old}\label{x}");
  let new = declares("xr", r"\section{Old}\section{New}\label{x}");
  let b = declares(
    r"xr}\externaldocument[O-]{v1}\externaldocument[N-]{v1.2",
    r"\section{B} \ref{N-x}, \ref{O-x}.",
  );
  let site = Folder::new(&[("v1.tex", &old), ("v1.2.tex", &new), ("B.tex", &b)]);
  for (source, page) in [("v1", "old"), ("v1.2", "new")] {
    let args =
      format!("--dbfile=o/s.db --documentid={page} --dest=o/{page}.html --prescan {source}");
    site.run(&args).clean();
  }
  site.run(&place("B")).clean();
  assert_eq!(leads(&site, "o/b.html"), [
    "new.html#S2 | 2",
    "old.html#S1 | 1"
  ]);
}

/// A key that the citing document's declarations answer is missing in no bibliography: not in the one it leads to,
/// nor in its own document's. Red (MAIN1517): "Missing bibkeys: A-k", "Missing bibkeys: self-k".
#[test]
fn a_key_a_declaration_answers_is_not_missing() {
  let a = declares(
    r"xr}\externaldocument[self-]{A",
    r"\section{A} \cite{k}, \cite{self-k}.\bibliographystyle{plain}\bibliography{refs}",
  );
  let b = declares(r"xr}\externaldocument[A-]{A", r"\section{B} \cite{A-k}.");
  let bib = "@book{k, author={K. Kay}, title={T}, year=1984, publisher={P}}\n";
  let site = Folder::new(&[("A.tex", &a), ("B.tex", &b), ("refs.bib", bib)]);
  prescan(&site, &["A", "B"]);
  site.run(&format!("--noscan {}", place("A"))).clean();
  site.run(&format!("--noscan {}", place("B"))).clean();
  assert_eq!(leads(&site, "o/a.html")[..2], [
    "#A.bibA.bib.bib1 | 1",
    "#A.bibA.bib.bib1 | 1"
  ]);
  assert_eq!(leads(&site, "o/b.html"), ["a.html#A.bibA.bib.bib1 | 1"]);
}
