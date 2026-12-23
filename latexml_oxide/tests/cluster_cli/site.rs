//! Several documents of one site share a database (user issue 1025): `--dbfile`, `--prescan`, `--noscan`
//! (OXIDIZED_DESIGN_DIVERGENCES #1563). The expected links are Perl's, measured on the same sources with latexmlpost
//! 0.8.8 (its endless loop at Scan.pm:121 repaired, KNOWN_PERL_ERRORS #1581), where nothing else is said.

use std::{
  collections::BTreeSet,
  fs,
  path::{Path, PathBuf},
  process::{Command, Stdio},
};

use regex::Regex;

#[path = "site/external_documents.rs"]
mod external_documents;

/// A site's folder, and the binary run in it.
struct Folder(tempfile::TempDir);

struct Run {
  code: Option<i32>,
  log:  String,
  out:  String,
}

impl Run {
  /// Its Warning, Error and Fatal lines.
  fn reports(&self) -> Vec<&str> {
    let raised = |line: &&str| {
      ["Warning:", "Error:", "Fatal:"]
        .iter()
        .any(|level| line.starts_with(level))
    };
    self.log.lines().filter(raised).collect()
  }

  #[track_caller]
  fn clean(&self) -> &Self {
    assert_eq!(self.code, Some(0), "{}", self.log);
    assert_eq!(self.reports(), Vec::<&str>::new());
    self
  }

  /// One report, which holds `words`.
  #[track_caller]
  fn reports_one(&self, words: &[&str]) -> &Self {
    let reports = self.reports();
    assert_eq!(reports.len(), 1, "{reports:#?}");
    for word in words {
      assert!(reports[0].contains(word), "{word}: {}", reports[0]);
    }
    self
  }
}

impl Folder {
  fn new(files: &[(&str, &str)]) -> Self {
    let folder = Folder(tempfile::tempdir().expect("a folder"));
    for (name, text) in files {
      folder.write(name, text);
    }
    folder
  }

  fn path(&self, name: &str) -> PathBuf { self.0.path().join(name) }

  fn write(&self, name: &str, text: &str) { fs::write(self.path(name), text).expect(name); }

  fn command(&self, args: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"));
    command
      .current_dir(self.0.path())
      .env("NO_COLOR", "1")
      .args(args.split_whitespace());
    command
  }

  fn run(&self, args: &str) -> Run { Self::finish(self.command(args).stdin(Stdio::null())) }

  /// With `input` as standard input.
  fn run_on(&self, args: &str, input: &[u8]) -> Run {
    fs::write(self.path("stdin"), input).expect("the input");
    let input = fs::File::open(self.path("stdin")).expect("the input");
    Self::finish(self.command(args).stdin(input))
  }

  fn finish(command: &mut Command) -> Run {
    let output = command.output().expect("latexml_oxide runs");
    Run {
      code: output.status.code(),
      log:  String::from_utf8_lossy(&output.stderr).into_owned(),
      out:  String::from_utf8_lossy(&output.stdout).into_owned(),
    }
  }

  fn page(&self, name: &str) -> String { fs::read_to_string(self.path(name)).expect(name) }

  /// The page's `<link rel=…>` to other pages, and each reference of its text as `href | text | title`.
  fn rels(&self, name: &str) -> Vec<String> {
    let link = Regex::new(r#"<link rel="([^"]+)" href="([^"]+\.html[^"]*)""#).unwrap();
    let page = self.page(name);
    link
      .captures_iter(&page)
      .map(|c| format!("{} {}", &c[1], &c[2]))
      .collect()
  }

  fn refs(&self, name: &str) -> Vec<String> { refs(&content(&self.page(name))) }

  /// The names below `directory`, sorted, links and folders followed by their own.
  fn names(&self, directory: &str) -> Vec<String> {
    let mut names = Vec::new();
    list(&self.path(directory), "", &mut names);
    names.sort();
    names
  }

  /// The documents of the database, from the keys of its rows.
  fn documents(&self, dbfile: &str) -> Vec<String> {
    let bytes = fs::read(self.path(dbfile)).expect(dbfile);
    let key = Regex::new(r#"DOCUMENT:([\w/.-]+html)"#).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    let found: BTreeSet<_> = key.captures_iter(&text).map(|c| c[1].to_string()).collect();
    found.into_iter().collect()
  }
}

fn list(directory: &Path, prefix: &str, names: &mut Vec<String>) {
  for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
    let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
    if entry.path().is_dir() {
      list(&entry.path(), &format!("{name}/"), names);
    } else {
      names.push(name);
    }
  }
}

/// A page without its head, navigation header and footer.
fn content(page: &str) -> String {
  let start = page
    .find("<div class=\"ltx_page_content\"")
    .expect("a page");
  let end = page.find("<footer").unwrap_or(page.len());
  page[start..end].to_string()
}

/// The text of a piece of a page.
fn text(html: &str) -> String {
  let bare = Regex::new("<[^>]*>")
    .unwrap()
    .replace_all(html, "")
    .into_owned();
  bare.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn refs(html: &str) -> Vec<String> {
  // (a missing one is a `span`)
  let reference = Regex::new(
    r#"(?s)<a\b([^>]*class="ltx_ref(?: [^"]*)?"[^>]*)>(.*?)</a>|<span\b([^>]*class="ltx_ref [^"]*"[^>]*)>(.*?)</span>"#,
  )
  .unwrap();
  let attribute = |tag: &str, name: &str| {
    let found = Regex::new(&format!(r#"\b{name}="([^"]*)""#)).unwrap();
    found
      .captures(tag)
      .map_or(String::new(), |c| c[1].to_string())
  };
  reference
    .captures_iter(html)
    .map(|c| {
      let group = |a: usize| c.get(a).or(c.get(a + 2)).map_or("", |m| m.as_str());
      let (tag, shown) = (group(1), text(group(2)));
      format!(
        "{} | {shown} | {}",
        attribute(tag, "href"),
        attribute(tag, "title")
      )
    })
    .collect()
}

const MAIN: &str = r"\documentclass{article}
\usepackage{amsmath,hyperref,cleveref}
\title{Main}
\begin{document}
\maketitle
\section{Intro}\label{sec:intro}
R \ref{sec:a}. E \eqref{eq:a}. P \pageref{sec:a}. N \nameref{sec:a}. U \autoref{sec:a}. C \cref{sec:a}. T \ref{thm_x y}. K \cite{knuth}.
\end{document}
";

const SECOND: &str = r"\documentclass{article}
\usepackage{amsmath,hyperref,cleveref}
\newtheorem{thm}{Theorem}
\title{Doc A}
\begin{document}
\maketitle
\section{First}
\section{Second of A}\label{sec:a}
\begin{equation}\label{eq:a} a=b \end{equation}
\begin{thm}\label{thm_x y} T.\end{thm}
Back to \ref{sec:intro}. Own \cite{knuth}.
\begin{thebibliography}{9}
\bibitem{knuth} D. Knuth, The \TeX book.
\end{thebibliography}
\end{document}
";

/// MAIN's references once the site is known, SECOND's page being `b`.
fn leads_into(b: &str) -> Vec<String> {
  let section = "2 Second of A ‣ Doc A ‣ Main";
  vec![
    format!("{b}#S2 | 2 | {section}"),
    format!("{b}#S2.E1 | 1 | Equation 1 ‣ {section}"),
    format!("{b}#S2 | 2 | {section}"),
    format!("{b}#S2 | Second of A | In Doc A ‣ Main"),
    format!("{b}#S2 | section 2 | {section}"),
    format!("{b}#S2 | section 2 | {section}"),
    format!("{b}#Thmthm1 | 1 | Theorem 1 ‣ {section}"),
    format!("{b}#bib.bib1 | 1 | "),
  ]
}

/// Every kind of reference leads into the other document, whether the site was scanned first or converted twice.
#[test]
fn references_lead_into_the_sites_other_documents() {
  let site = Folder::new(&[("a.tex", MAIN), ("b.tex", SECOND)]);
  let a = "--dbfile=o/s.db --documentid=main --dest=o/a.html a.tex";
  let b = "--dbfile=o/s.db --documentid=A --dest=o/b.html b.tex";
  site.run(&format!("--prescan {a}")).clean();
  site.run(&format!("--prescan {b}")).clean();
  assert_eq!(site.names("o"), ["s.db"]);
  site.run(&format!("--noscan {a}")).clean();
  site.run(&format!("--noscan {b}")).clean();
  assert_eq!(site.refs("o/a.html"), leads_into("b.html"));
  assert_eq!(site.refs("o/b.html"), [
    "a.html#S1 | 1 | 1 Intro ‣ Main",
    "#bib.bib1 | 1 | "
  ]);
  assert_eq!(site.rels("o/a.html"), ["next b.html"]);
  assert_eq!(site.rels("o/b.html"), [
    "up a.html",
    "start a.html",
    "prev a.html"
  ]);

  // Without --prescan: the first document cannot know the second until the next round.
  let run = site.run(&a.replace("o/", "w/"));
  assert_eq!(run.reports(), [
    "Warning:expected:ids Missing Entry for citation: knuth",
    "Warning:expected:ids Missing Target for Label: LABEL:eq:a,LABEL:sec:a,LABEL:thm_x_y"
  ]);
  site.run(&b.replace("o/", "w/")).clean();
  site.run(&a.replace("o/", "w/")).clean();
  for page in ["a.html", "b.html"] {
    assert_eq!(
      site.page(&format!("w/{page}")),
      site.page(&format!("o/{page}"))
    );
  }
}

/// A document in a folder of the site, the paths given absolute, relative and through a link.
#[test]
fn a_document_in_a_folder_of_the_site() {
  let site = Folder::new(&[("a.tex", MAIN), ("b.tex", SECOND)]);
  let here = site.0.path().display();
  let a = "--documentid=main a.tex --dbfile=site/s.db";
  let b = "--documentid=A b.tex --dbfile=site/s.db";
  let rounds = [
    format!("--prescan {a} --sitedirectory={here}/site --dest=site/a.html"),
    format!("--prescan {b} --sitedirectory={here}/site --dest=./site/x/../sub/b.html"),
    format!("--noscan {a} --sitedirectory=site --dest={here}/site/a.html"),
    format!("--noscan {b} --sitedirectory=site --dest={here}/site/sub/b.html"),
  ];
  for round in rounds {
    site.run(&round).clean();
  }
  assert_eq!(site.refs("site/a.html"), leads_into("sub/b.html"));
  assert_eq!(
    site.refs("site/sub/b.html")[0],
    "../a.html#S1 | 1 | 1 Intro ‣ Main"
  );
  assert_eq!(site.rels("site/sub/b.html"), [
    "up ../a.html",
    "start ../a.html",
    "prev ../a.html"
  ]);
  assert_eq!(site.documents("site/s.db"), ["a.html", "sub/b.html"]);
}

/// A prescan touches nothing but the database; what makes no sense is refused in Perl's words (Config.pm:513-524),
/// with latexmlpost's exit code.
#[test]
fn a_prescan_writes_no_page() {
  let site = Folder::new(&[("a.tex", MAIN)]);
  site.run("--documentid=main --dest=o/a.html a.tex");
  let page = site.page("o/a.html");
  let before = site.names("o");
  site
    .run("--prescan --dbfile=n/s.db --documentid=main --dest=o/a.html a.tex")
    .clean();
  assert_eq!(
    (site.page("o/a.html"), site.names("o")),
    (page, before.clone())
  );
  // A destination of any kind, an archive too, names the document only.
  site
    .run("--prescan --dbfile=n/x.db --dest=o/y.xml a.tex")
    .clean();
  site
    .run("--prescan --dbfile=n/e.db --dest=o/y.epub a.tex")
    .clean();
  assert_eq!(site.names("o"), before);
  assert_eq!(site.names("n"), ["e.db", "s.db", "x.db"]);
  assert_eq!(site.documents("n/e.db"), ["OPS/y.xhtml"]);

  let refusals = [
    (
      "--prescan --noscan --dbfile=n/s.db --dest=o/q.html",
      "Makes no sense to --prescan with scanning disabled (--noscan)",
    ),
    (
      "--prescan --dest=o/q.html",
      "Cannot prescan documents (--prescan) without specifying --dbfile",
    ),
    (
      "--noscan --dest=o/q.html",
      "Cannot cross-reference (--crossref) without --scan or --dbfile ",
    ),
    (
      "--dbfile= --dest=o/q.html",
      "Option dbfile requires an argument",
    ),
    (
      "--prescan --dbfile=n/q.db",
      "Must supply --destination when using --prescan",
    ),
  ];
  for (options, message) in refusals {
    let run = site.run(&format!("{options} a.tex"));
    assert_eq!(
      (run.code, run.log),
      (Some(1), format!("Error: {message}\n")),
      "{options}"
    );
  }
  assert_eq!((site.names("o"), site.names("n").len()), (before, 3));
}

const SPLIT: &str = r"\documentclass{article}
\usepackage{makeidx}\makeindex
\title{Doc A}
\begin{document}
\maketitle
\section{Sec 1}\label{s1} Text\index{term1} \cite{knuth}.
\section{Sec 2}\label{s2} Text\index{term2} \cite{knuth}.
\bibliographystyle{plain}\bibliography{refs}
\printindex
\end{document}
";

const REFS: &str =
  "@book{knuth, author={Knuth, Donald}, title={The Texbook}, publisher={AW}, year=1984}
@book{lamport, author={Lamport, Leslie}, title={LaTeX}, publisher={AW}, year=1994}
@book{abel, author={Abel, Niels}, title={Works}, publisher={G}, year=1881}
";

/// Rendered from its earlier scan (`--noscan`), a document alone in its site is the page a run without a database
/// writes, its index and bibliography filled, split or not, named or not.
#[test]
fn noscan_renders_the_page_of_a_plain_run() {
  let site = Folder::new(&[("a.tex", SPLIT), ("refs.bib", REFS)]);
  let runs = [("--documentid=A --split --splitat=section", 5), ("", 1)];
  for (at, (options, pages)) in runs.into_iter().enumerate() {
    let a = format!("{options} a.tex --dest");
    site.run(&format!("{a}=k{at}/a.html")).clean();
    site
      .run(&format!("--prescan --dbfile=s{at}.db {a}=o{at}/a.html"))
      .clean();
    site
      .run(&format!("--noscan --dbfile=s{at}.db {a}=o{at}/a.html"))
      .clean();
    let names: Vec<_> = site.names(&format!("k{at}"));
    let html = |name: &&String| name.ends_with(".html");
    assert_eq!(names.iter().filter(html).count(), pages, "{names:?}");
    for name in names.iter().filter(html) {
      assert_eq!(
        site.page(&format!("o{at}/{name}")),
        site.page(&format!("k{at}/{name}")),
        "{name}"
      );
    }
  }
  assert_eq!(items(&site.page("o0/A.bib.html")), ["[1] Donald Knuth"]);

  // One scanned whole and rendered split, or the reverse, is told so.
  for (db, options) in [
    ("s0", "--documentid=A"),
    ("s1", "--split --splitat=section"),
  ] {
    let run = site.run(&format!(
      "--noscan --dbfile={db}.db {options} a.tex --dest={}/a.html",
      db.replace('s', "o")
    ));
    assert!(run.reports()[0].starts_with("Warning:unexpected:scan The scan in the site database "));
  }

  // A document the database does not hold is scanned after all.
  let run = site.run("--noscan --dbfile=s2.db a.tex --dest=o1/b.html");
  assert!(
    run.reports()[0].starts_with("Warning:expected:scan The site database "),
    "{}",
    run.log
  );
  assert!(
    run.reports()[0]
      .ends_with("s2.db has no scan of b.html; --noscan is ignored and the document is scanned")
  );
  assert_eq!(
    content(&site.page("o1/b.html")),
    content(&site.page("k1/a.html"))
  );
}

fn article(title: &str, body: &str) -> String {
  format!(
    "\\documentclass{{article}}\n\\title{{{title}}}\n\\begin{{document}}\n\\maketitle\n{body}\n\\end{{document}}\n"
  )
}

/// A label means the document's own first, else the last of the others, reported once; one an author removes is gone
/// (Perl keeps the last document's, silently, and a removed label's target).
#[test]
fn a_documents_own_labels_come_first() {
  let a = article(
    "Main",
    r"\section{Intro}\label{sec:intro} Own \ref{sec:intro}, A \ref{sec:a}.",
  );
  let b = article(
    "Doc A",
    r"\section{First}\section{Second}\label{sec:a}\label{sec:intro} Own \ref{sec:intro}.",
  );
  let c = article("Doc C", r"\section{Third} See \ref{sec:intro}.");
  let site = Folder::new(&[("a.tex", &a), ("b.tex", &b), ("c.tex", &c)]);
  let options = |id: &str| format!("--dbfile=o/s.db --documentid={id} --dest=o/{id}.html {id}.tex");
  site.run(&format!("--prescan {}", options("a"))).clean();
  site.run(&format!("--prescan {}", options("b"))).clean();
  site.run(&format!("--noscan {}", options("a"))).clean();
  site.run(&format!("--noscan {}", options("b"))).clean();
  assert_eq!(site.refs("o/a.html"), [
    "#S1 | 1 | 1 Intro ‣ Main",
    "b.html#S2 | 2 | 2 Second ‣ Doc A ‣ Main"
  ]);
  assert_eq!(site.refs("o/b.html"), ["#S2 | 2 | 2 Second ‣ Doc A ‣ Main"]);
  let run = site.run(&options("c"));
  run.reports_one(&[
    "Warning:unexpected:label Not defined here, but in several other documents of the site, so the link goes to the \
     last of them: LABEL:sec:intro (a.html, b.html)",
  ]);
  assert_eq!(site.refs("o/c.html"), [
    "b.html#S2 | 2 | 2 Second ‣ Doc A ‣ Main"
  ]);

  site.write("b.tex", &b.replace(r"\label{sec:a}", ""));
  site.run(&format!("--prescan {}", options("b"))).clean();
  site
    .run(&format!("--noscan {}", options("a")))
    .reports_one(&["Warning:expected:ids Missing Target for Label: LABEL:sec:a"]);
  assert_eq!(site.refs("o/a.html"), [
    "#S1 | 1 | 1 Intro ‣ Main",
    " | LABEL:sec:a | "
  ]);
}

/// Another document's title keeps that document's numbers, and the contents list the document's own sections.
#[test]
fn a_stored_title_keeps_its_own_references() {
  let a = article(
    "Main",
    r"\tableofcontents \section{Intro} See \ref{sec:p}. \section{Main theorem}\label{thm}",
  );
  let b = article(
    "Supplement",
    r"\section{First}\section{Second}\section{The theorem}\label{thm}\section{Proof of Theorem \ref{thm}}\label{sec:p}",
  );
  let site = Folder::new(&[("a.tex", &a), ("b.tex", &b)]);
  site
    .run("--prescan --dbfile=o/s.db --documentid=main --dest=o/a.html a.tex")
    .clean();
  site
    .run("--dbfile=o/s.db --documentid=A --dest=o/b.html b.tex")
    .clean();
  site
    .run("--noscan --dbfile=o/s.db --documentid=main --dest=o/a.html a.tex")
    .clean();
  assert_eq!(site.refs("o/a.html"), [
    "#S1 | 1 Intro | In Main",
    "#S2 | 2 Main theorem | In Main",
    "b.html#S4 | 4 | 4 Proof of Theorem 3 ‣ Supplement ‣ Main"
  ]);
  assert_eq!(site.refs("o/b.html"), [
    "#S3 | 3 | 3 The theorem ‣ Supplement ‣ Main"
  ]);
}

/// The index is the site's (Perl's too): what a document without one marks, which alone it never typesets
/// (OXIDIZED_DESIGN_DIVERGENCES #738), stands in the index another prints, once whatever is scanned again.
#[test]
fn an_index_lists_the_sites_marks() {
  let marks = |n: usize| {
    format!(r"\section{{Sec {n}}} T\index{{common}} and\index{{only{n}}}\index{{common!sub}}.")
  };
  let [a, b] = [1, 2].map(|n| article(&format!("Doc {n}"), &marks(n)));
  let c = article("Doc 3", &format!("{}\n\\printindex", marks(3)))
    .replace("\\title", "\\usepackage{makeidx}\\makeindex\\title");
  let site = Folder::new(&[("a.tex", &a), ("b.tex", &b), ("c.tex", &c)]);
  let options = |id: &str| format!("--dbfile=o/s.db --documentid={id} --dest=o/{id}.html {id}.tex");
  for id in ["a", "b", "c", "a"] {
    site.run(&format!("--prescan {}", options(id))).clean();
    if id == "b" {
      continue;
    }
    site.run(&format!("--noscan {}", options("c"))).reports();
  }
  let entry = Regex::new(r#"(?s)<li id="c\.idx\.([^"]*)"[^>]*>(.*?)(?:<ul|</li>)"#).unwrap();
  let page = site.page("o/c.html");
  let index: Vec<_> = entry
    .captures_iter(&page)
    .map(|c| {
      let to = Regex::new(r#"href="([^"]*)""#).unwrap();
      let links: Vec<_> = to.captures_iter(&c[2]).map(|l| l[1].to_string()).collect();
      format!("{}: {}", &c[1], links.join(" "))
    })
    .collect();
  let all = "a.html#S1.p1 b.html#S1.p1 #S1.p1";
  assert_eq!(index, [
    format!("common: {all}"),
    format!("common.sub: {all}"),
    "only1: a.html#S1.p1".to_string(),
    "only2: b.html#S1.p1".to_string(),
    "only3: #S1.p1".to_string(),
  ]);
}

/// "see b" and "see also b" are two cross-references of one entry, each printed once (row INDEXSEETWICE).
#[test]
fn an_index_prints_see_and_see_also() {
  let marks = r"X\index{a|see{b}}\index{a|seealso{b}}\index{a|see{b}}\index{b}.\printindex";
  let a = article("A", marks).replace("\\title", "\\usepackage{makeidx}\\makeindex\\title");
  let site = Folder::new(&[("a.tex", &a)]);
  site.run("--dest=a.html a.tex").clean();
  let entry = Regex::new(r#"(?s)<li id="idx\.a"[^>]*>(.*?)</li>"#).unwrap();
  assert_eq!(
    text(&entry.captures(&site.page("a.html")).unwrap()[1]),
    "a, see b, see also b"
  );
}

/// The bibliography's items, each its label and the authors.
fn items(page: &str) -> Vec<String> {
  let item = Regex::new(r#"(?s)<li id="[^"]*" class="ltx_bibitem.*?</li>"#).unwrap();
  let short = |item: &str| {
    text(item)
      .split(" (")
      .next()
      .unwrap_or_default()
      .to_string()
  };
  item.find_iter(page).map(|m| short(m.as_str())).collect()
}

/// A bibliography lists what its own document cites and what the documents without one cite; a document with a
/// bibliography keeps its citations to itself, unreported. An entry made while rendering outlives a later scan.
#[test]
fn a_bibliography_serves_the_documents_without_one() {
  let bib = r"\bibliographystyle{plain}\bibliography{refs}";
  let a = article("A", &format!(r"\section{{One}} Here \cite{{knuth}}.{bib}"));
  let b = article("B", &format!(r"\section{{Two}} There \cite{{abel}}.{bib}"));
  let c = article("C", r"\section{Three} None here, but \cite{lamport}.");
  let site = Folder::new(&[
    ("a.tex", &a),
    ("b.tex", &b),
    ("c.tex", &c),
    ("refs.bib", REFS),
  ]);
  let options = |id: &str| format!("--dbfile=o/s.db --documentid={id} --dest=o/{id}.html {id}.tex");
  for id in ["a", "b"] {
    site.run(&format!("--prescan {}", options(id))).clean();
  }
  for id in ["a", "b"] {
    site.run(&format!("--noscan {}", options(id))).clean();
  }
  assert_eq!(items(&site.page("o/a.html")), ["[1] Donald Knuth"]);
  assert_eq!(items(&site.page("o/b.html")), ["[1] Niels Abel"]);

  // The chapter's entry is known once a bibliography has been rendered, and stays known through the next scan.
  site
    .run(&options("c"))
    .reports_one(&["Warning:expected:ids Missing Entry for citation: lamport"]);
  site.run(&format!("--noscan {}", options("a"))).clean();
  assert_eq!(items(&site.page("o/a.html")), [
    "[1] Donald Knuth",
    "[2] Leslie Lamport"
  ]);
  site.run(&format!("--prescan {}", options("a"))).clean();
  site.run(&format!("--noscan {}", options("c"))).clean();
  assert_eq!(site.refs("o/c.html"), [
    "a.html#a.biba.bib.bib2 | 2 | LaTeX"
  ]);
}

/// A `\bibitem` its own document never cites has the number another's `\cite` prints.
#[test]
fn a_bibitem_only_another_document_cites_is_numbered() {
  let a = article("A", r"See \cite{y} and \cite[p. 3]{x}.");
  let b = article(
    "B",
    r"\begin{thebibliography}{9}\bibitem{x} X.\bibitem[Yy]{y} Y.\end{thebibliography}",
  );
  let site = Folder::new(&[("a.tex", &a), ("b.tex", &b)]);
  site
    .run("--prescan --dbfile=o/s.db --documentid=b --dest=o/b.html b.tex")
    .clean();
  site
    .run("--dbfile=o/s.db --documentid=a --dest=o/a.html a.tex")
    .clean();
  assert_eq!(site.refs("o/a.html"), [
    "b.html#bib.bibx1 | Yy | ",
    "b.html#bib.bib1 | 1 | "
  ]);
}

/// Two documents with ids in common, one named as the other's section or both unnamed: each run ends, says so once,
/// and a link leads to the document meant (Perl never ends, or links the document's own section 1).
#[test]
fn documents_with_ids_in_common() {
  let a = article("Main", r"\section{Intro}\label{sec:intro} See \ref{sec:a}.");
  let b = article(
    "Supplement",
    r"\section{First}\section{Second}\label{sec:a} Back to \ref{sec:intro}.",
  );
  let site = Folder::new(&[("a.tex", &a), ("b.tex", &b)]);
  for (db, id) in [("one", "--documentid=S1"), ("two", "")] {
    let b = format!("--dbfile={db}/s.db {id} --dest={db}/b.html b.tex");
    let a = format!("--dbfile={db}/s.db --dest={db}/a.html a.tex");
    site.run(&format!("--prescan {b}")).clean();
    site.run(&format!("--prescan {a}")).reports_one(&[
      "Warning:unexpected:id",
      "a.html",
      "b.html",
      "ids in common",
      "--documentid",
    ]);
    site.run(&format!("--noscan {a}")).clean();
    site.run(&format!("--noscan {b}")).clean();
    assert_eq!(
      site.refs(&format!("{db}/a.html")),
      ["b.html#S2 | 2 | 2 Second ‣ Supplement"],
      "{db}"
    );
    assert_eq!(
      site.refs(&format!("{db}/b.html")),
      ["a.html#S1 | 1 | 1 Intro ‣ Main"],
      "{db}"
    );
  }
}

/// Two chapters swap their ids, the first being the site's root: the book hung under the second's new id, so the last run
/// never ended. It ends, and two rounds later each page stands where its id says.
#[test]
fn chapters_that_swap_their_ids() {
  let site = Folder::new(&[
    ("m.tex", &article("Book", r"\section{M one}\label{m}")),
    ("s.tex", &article("S", r"\section{S one}\label{s}")),
    (
      "t.tex",
      &article("T", r"\section{T one}\label{t} See \ref{s}."),
    ),
  ]);
  let run = |id: &str, page: &str, source: &str| {
    let run = site.run(&format!(
      "--timeout=20 --dbfile=o/s.db --documentid={id} --dest=o/{page}.html {source}.tex"
    ));
    assert_eq!(run.code, Some(0), "{id} {page}: {}", run.log);
    assert!(!run.log.contains("Fatal:"), "{id} {page}: {}", run.log);
  };
  run("book.ch1", "one", "s");
  run("book", "index", "m");
  run("book.ch2", "two", "t");
  run("book.ch2", "one", "s");
  run("book.ch1", "two", "t");
  assert_eq!(site.refs("o/two.html"), ["one.html#S1 | 1 | 1 S one ‣ S"]);
  for _round in 0..2 {
    run("book", "index", "m");
    run("book.ch1", "two", "t");
    run("book.ch2", "one", "s");
  }
  assert_eq!(site.rels("o/two.html"), [
    "up index.html",
    "up up one.html",
    "start one.html",
    "prev index.html"
  ]);
}

/// The database is never written over by the page, the archive or the log, however either is spelled: refused before
/// anything is made, and the database is as it was.
#[test]
fn a_database_is_no_page_and_no_log() {
  let site = Folder::new(&[("a.tex", &article("A", "a"))]);
  for db in ["o/s.db", "o/full.zip", "o/a.latexml.log"] {
    site
      .run(&format!("--dbfile={db} --dest=o/a.html a.tex"))
      .clean();
  }
  fs::copy(site.path("o/s.db"), site.path("a.latexml.log")).expect("a database");
  let mut same = vec![
    ("o/s.db", "--dest=o/s.db", "--destination"),
    ("o/s.db", "--dest=./o/../o/s.db", "--destination"),
    ("o/full.zip", "--dest=o/full.zip", "--destination"),
    (
      "o/full.zip",
      "--whatsout=archive --dest=o/full.html",
      "--destination",
    ),
    ("o/s.db", "--dest=o/a.html --log=o/s.db", "--log"),
    ("a.latexml.log", "--dest=o/a.html", "--log"),
  ];
  if cfg!(unix) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(site.path("o"), site.path("link")).expect("a link");
    same.push(("o/s.db", "--dest=link/s.db", "--destination"));
    same.push(("link/s.db", "--prescan --dest=o/s.db", "--destination"));
  }
  for (db, options, named) in same {
    let (before, names) = (fs::read(site.path(db)).unwrap(), site.names("."));
    let run = site.run(&format!("--dbfile={db} {options} a.tex"));
    assert_eq!(run.code, Some(1), "{options}: {}", run.log);
    let refusal = format!("Error: --dbfile and {named}");
    let refusal = refusal.replace("and --log", "and the log (--log)");
    assert!(run.log.starts_with(&refusal), "{options}: {}", run.log);
    assert!(fs::read(site.path(db)).unwrap() == before, "{options}");
    assert_eq!(site.names("."), names, "{options}");
  }
}

/// Two documents whose destinations are one name in the site share its entry: each run that finds the other there says
/// so, by its source or by its folder, and names the cure. A source renamed on purpose is said once.
#[test]
fn two_documents_of_one_name_in_the_site() {
  let site = Folder::new(&[("a.tex", &article("A", "a")), ("b.tex", &article("B", "b"))]);
  let run = |step: &str, dbfile: &str, dest: &str, source: &str| {
    site.run(&format!(
      "{step} --dbfile={dbfile} --dest={dest}/index.html {source}.tex"
    ))
  };
  let shared = [
    "Warning:unexpected:id",
    "index.html",
    "they share one entry",
    "--sitedirectory",
  ];
  run("--prescan", "w/s.db", "w/a", "a").clean();
  run("--prescan", "w/s.db", "w/b", "b").reports_one(&shared);
  run("--noscan", "w/s.db", "w/a", "a").reports_one(&shared);
  // The same source name in each document's folder.
  run("--prescan", "x/s.db", "x/a", "a").clean();
  run("--prescan", "x/s.db", "x/b", "a").reports_one(&shared);
  run("--noscan", "x/s.db", "x/b", "a").clean();
  for step in ["--prescan", "--noscan"] {
    for (dest, source) in [("y/a", "a"), ("y/b", "b")] {
      let options = format!("--sitedirectory=y --documentid={source} {step}");
      run(&options, "y/s.db", dest, source).clean();
    }
  }
  run("--prescan", "z/s.db", "z", "a").clean();
  run("--prescan", "z/s.db", "z", "b").reports_one(&shared);
  run("--noscan", "z/s.db", "z", "b").clean();
  run("", "z/s.db", "z", "b").clean();
}

/// A scan of another id than the page's leads nowhere: `--noscan` says so, and a new scan of the new id is no mistake.
#[test]
fn a_scan_of_another_id() {
  let site = Folder::new(&[(
    "m.tex",
    &article("M", r"\section{One}\label{s} See \ref{s}."),
  )]);
  let run = |step: &str, id: &str| {
    site.run(&format!(
      "{step} {id} --split --splitat=section --dbfile=o/s.db --dest=o/m.html m.tex"
    ))
  };
  run("--prescan", "--documentid=m").clean();
  run("--noscan", "--documentid=m").clean();
  let other = [
    "Warning:unexpected:id",
    "m.html",
    "whose id is m",
    "is Document",
    "--documentid",
  ];
  run("--noscan", "").reports_one(&other);
  run("--scan", "").clean();
  run("--noscan", "").clean();
}

/// Every document of a site prints its date, titled or not, though a link leads up from it; the pages split from one
/// print the document's nowhere else (Perl prints a date only where no link leads up).
#[test]
fn a_document_of_a_site_prints_its_date() {
  let titled = |title: &str| {
    let body = r"\section{One} x \section{Two} y";
    article(title, body).replace("\\begin{doc", "\\author{Au}\\date{May 2020}\\begin{doc")
  };
  let untitled = titled("").replace("\\title{}\n", "");
  let site = Folder::new(&[
    ("a.tex", &titled("A")),
    ("b.tex", &titled("B")),
    ("c.tex", &untitled),
  ]);
  let dates = Regex::new(r#"<div class="ltx_dates">([^<]*)</div>"#).unwrap();
  let dates = |page: &str| -> Vec<String> {
    let page = site.page(page);
    let found = dates.captures_iter(&page).map(|c| c[1].to_string());
    found.collect()
  };
  for id in ["a", "b", "c"] {
    site.run(&format!(
      "--split --splitat=section --dbfile=o/s.db --documentid={id} --dest=o/{id}.html {id}.tex"
    ));
    site.run(&format!(
      "--split --splitat=section --documentid={id} --dest=alone/{id}.html {id}.tex"
    ));
    for folder in ["o", "alone"] {
      assert_eq!(
        dates(&format!("{folder}/{id}.html")),
        ["May 2020"],
        "{folder}/{id}"
      );
      // (without a title no link leads up from a section, and Perl's rule prints the date there too)
      for section in ["S1", "S2"].iter().filter(|_| id != "c") {
        let page = format!("{folder}/{id}.{section}.html");
        assert_eq!(dates(&page), Vec::<String>::new(), "{page}");
      }
    }
  }
  assert_eq!(site.rels("o/b.html")[..1], ["up a.html"]);
}

/// A source that is all comments has no page in its scan (2504.00496's supplement): `--noscan` reports no other split.
#[test]
fn a_document_of_comments_only() {
  let site = Folder::new(&[("a.tex", "% \\documentclass{article}\n% \\begin{document}\n")]);
  for step in ["--prescan", "--noscan"] {
    site
      .run(&format!(
        "{step} --dbfile=o/s.db --documentid=a --dest=o/a.html a.tex"
      ))
      .clean();
  }
}

/// A theorem's id has no document's id before it (`Thmthm1`, Perl's too), so every document of a site has the same: each
/// link leads to the theorem meant, and nothing is reported.
#[test]
fn theorems_of_the_same_id() {
  let theorem = |label: &str, other: &str| {
    let body = format!(
      r"\begin{{thm}}\label{{{label}}} T.\end{{thm}} Own \ref{{{label}}}, other \ref{{{other}}}."
    );
    article(label, &body).replace("\\title", "\\newtheorem{thm}{Theorem}\\title")
  };
  let site = Folder::new(&[("a.tex", &theorem("x", "y")), ("b.tex", &theorem("y", "x"))]);
  for step in ["--prescan", "--noscan"] {
    for id in ["a", "b"] {
      site
        .run(&format!(
          "{step} --dbfile=o/s.db --documentid={id} --dest=o/{id}.html {id}.tex"
        ))
        .clean();
    }
  }
  assert_eq!(site.refs("o/a.html"), [
    "#Thmthm1 | 1 | Theorem 1 ‣ x",
    "b.html#Thmthm1 | 1 | Theorem 1 ‣ y ‣ x"
  ]);
  assert_eq!(site.refs("o/b.html"), [
    "#Thmthm1 | 1 | Theorem 1 ‣ y ‣ x",
    "a.html#Thmthm1 | 1 | Theorem 1 ‣ x"
  ]);
}

/// A reference leads to the page its target was split onto; the split document is one document of the site.
#[test]
fn a_reference_into_a_split_document() {
  let main = article(
    "Main",
    r"\section{Intro}\label{sec:intro} See \ref{sec:a} and \ref{eq:a}.",
  );
  let site = Folder::new(&[("a.tex", &main), ("b.tex", SECOND)]);
  let b = "--dbfile=o/s.db --documentid=A --split --splitat=section --dest=o/b.html b.tex";
  site
    .run("--prescan --dbfile=o/s.db --documentid=main --dest=o/a.html a.tex")
    .clean();
  site.run(&format!("--prescan {b}")).clean();
  assert_eq!(site.names("o"), ["s.db"]);
  site
    .run("--noscan --dbfile=o/s.db --documentid=main --dest=o/a.html a.tex")
    .clean();
  site.run(&format!("--noscan {b}")).clean();
  assert_eq!(site.refs("o/a.html"), [
    "A.S2.html | 2 | 2 Second of A ‣ Doc A ‣ Main",
    "A.S2.html#E1 | 1 | Equation 1 ‣ 2 Second of A ‣ Doc A ‣ Main"
  ]);
  assert_eq!(site.rels("o/a.html"), ["next b.html"]);
  assert_eq!(site.refs("o/A.S2.html"), [
    "a.html#S1 | 1 | 1 Intro ‣ Main",
    "A.bib.html#bib1 | 1 | "
  ]);
  assert_eq!(site.rels("o/A.S2.html")[..3], [
    "up b.html",
    "up up a.html",
    "start a.html"
  ]);
}

/// A database that cannot be used costs the links, never the page; a prescan has nothing else to do, and fails.
#[test]
fn a_database_that_cannot_be_used() {
  let site = Folder::new(&[
    ("a.tex", &article("A", "Text.")),
    ("junk.db", "not a database\n"),
  ]);
  fs::create_dir(site.path("folder")).unwrap();
  let run = |db: &str, more: &str| {
    let _ = fs::remove_file(site.path("o/a.html"));
    site.run(&format!("--dbfile={db} --dest=o/a.html {more} a.tex"))
  };
  // (its folder is made; of two files the last is meant)
  run("new/dir/s.db", "").clean();
  run("one.db", "--dbfile=two.db").clean();
  assert_eq!(
    (site.names("new/dir").len(), site.path("one.db").exists()),
    (1, false)
  );
  assert_eq!(site.documents("two.db"), ["a.html"]);
  for db in ["junk.db", "folder", "a.tex/s.db"] {
    let used = run(db, "");
    assert_eq!(used.code, Some(0), "{db}: {}", used.log);
    used.reports_one(&["Warning:I/O:dbfile Can't use the site database"]);
    assert!(site.page("o/a.html").contains("Text."), "{db}");
  }
  let scanned = run("junk.db", "--prescan");
  assert_eq!(scanned.reports()[1..].len(), 1, "{}", scanned.log);
  assert!(scanned.reports()[1].starts_with("Error:I/O:dbfile The prescan could not be stored in "));
  assert!(scanned.log.contains("1 error"), "{}", scanned.log);
  assert!(!site.path("o/a.html").exists());
  assert_eq!(site.page("junk.db"), "not a database\n");
}

/// What an archive packs is a site of its own, and a document of the database by its place in the archive, never by
/// the folder it is made in. Neither option changes the archive (a site directory was a Fatal).
#[test]
fn an_archive_is_a_document_of_the_site() {
  let b = SECOND.replace(r"Back to \ref{sec:intro}.", "");
  let site = Folder::new(&[("b.tex", &b)]);
  let members = |dest: &str| {
    let file = fs::File::open(site.path(dest)).expect(dest);
    let mut archive = zip::ZipArchive::new(file).expect(dest);
    let mut page = String::new();
    let names: BTreeSet<_> = archive
      .file_names()
      .map(|name| name.expect(dest).into_owned())
      .collect();
    let name = names
      .iter()
      .find(|name| name.contains("z."))
      .expect("a page")
      .clone();
    std::io::Read::read_to_string(&mut archive.by_name(&name).expect("a page"), &mut page)
      .expect("text");
    (names, page)
  };
  for (dest, key) in [("z.zip", "z.html"), ("z.epub", "OPS/z.xhtml")] {
    let run =
      |options: &str| site.run(&format!("--split --splitat=section {options}/{dest} b.tex"));
    run("--dest=plain").clean();
    run("--sitedirectory=. --dest=o").clean();
    run(&format!("--dbfile={dest}.db --dest=d")).clean();
    let plain = members(&format!("plain/{dest}"));
    assert!(
      plain.0.iter().any(|name| name.ends_with("LaTeXML.css")),
      "{:?}",
      plain.0
    );
    assert_eq!(members(&format!("o/{dest}")), plain);
    assert_eq!(members(&format!("d/{dest}")), plain);
    assert!(
      site
        .documents(&format!("{dest}.db"))
        .iter()
        .any(|i| i == key)
    );
    let db = fs::read(site.path(&format!("{dest}.db"))).expect("the database");
    assert!(!String::from_utf8_lossy(&db).contains(".tmp"));
  }
}

/// Without a destination a document has no place in the site: it reads the others, and none reads it.
#[test]
fn without_a_destination_the_site_is_read_only() {
  let site = Folder::new(&[("a.tex", MAIN), ("b.tex", SECOND)]);
  site
    .run("--prescan --dbfile=s.db --documentid=A --dest=b.html b.tex")
    .clean();
  let run = site.run("--dbfile=s.db --format=html5 --documentid=main a.tex");
  run.reports_one(&[
    "Warning:expected:destination Without --destination this document has no place in the site",
  ]);
  let title = "2 Second of A ‣ Doc A";
  assert_eq!(
    refs(&content(&run.out))[0],
    format!("b.html#S2 | 2 | {title}")
  );
  assert_eq!(site.documents("s.db"), ["b.html"]);
}

/// The render workers of a page-heavy split read the site too: its links, and a report made once for the run.
#[test]
fn render_workers_read_the_site() {
  let body: String = (1..=70)
    .map(|n| format!("\\section{{S{n}}} See \\ref{{other}} and \\ref{{both}}.\n"))
    .collect();
  let target = |title| article(title, r"\section{Far}\label{both}");
  let site = Folder::new(&[
    ("many.tex", &article("Many", &body)),
    (
      "b.tex",
      &target("B").replace(r"\label{both}", r"\label{both}\label{other}"),
    ),
    ("c.tex", &target("C")),
  ]);
  for id in ["b", "c"] {
    site
      .run(&format!(
        "--prescan --dbfile=s.db --documentid={id} --dest={id}.html {id}.tex"
      ))
      .clean();
  }
  let split = "--documentid=m --split --splitat=section --dest=m.html many.tex --dbfile=s.db";
  let run = Folder::finish(site.command(split).env("LATEXML_RENDER_JOBS", "3"));
  run.reports_one(&["Warning:unexpected:label", "LABEL:both (b.html, c.html)"]);
  for page in ["m.S1.html", "m.S70.html"] {
    assert_eq!(site.refs(page), [
      "b.html#S1 | 1 | 1 Far ‣ B",
      "c.html#S1 | 1 | 1 Far ‣ C ‣ B"
    ]);
  }
}

/// `-` is standard input (Perl bin/latexml:173-175), read as a file of the working directory: its bytes decoded, its
/// `\input`s found, whatever its text ends with.
#[test]
fn a_source_of_standard_input() {
  let site = Folder::new(&[("part.tex", "Neighbour text.")]);
  let body = |text: &str| {
    format!(
      "\\documentclass{{article}}\\begin{{document}}\n{text}\\input{{part}}\n\\end{{document}}"
    )
  };
  let run = site.run_on("--dest=o/a.html -", body("Caf\u{e9}. ").as_bytes());
  run.clean();
  assert_eq!(
    text(&content(&site.page("o/a.html"))),
    "Caf\u{e9}. Neighbour text."
  );
  let mut latin1 =
    b"\\documentclass{article}\\usepackage[latin1]{inputenc}\\begin{document}\nCaf".to_vec();
  latin1.extend(b"\xe9.\n\\end{document}\nsee a.zip");
  site.run_on("--dest=o/b.html -", &latin1).clean();
  assert_eq!(text(&content(&site.page("o/b.html"))), "Caf\u{e9}.");
  // A converted core document, and the log named as Perl's.
  let core = site.run_on("-", body("Core. ").as_bytes());
  assert!(core.out.starts_with("<?xml"), "{}", core.out);
  site
    .run_on("--dest=o/c.html --source=-", core.out.as_bytes())
    .clean();
  assert_eq!(
    text(&content(&site.page("o/c.html"))),
    "Core. Neighbour text."
  );
  assert!(site.path("latexml.log").exists(), "{:?}", site.names("."));
  assert!(
    !site.names(".").iter().any(|name| name.contains("texput")),
    "{:?}",
    site.names(".")
  );
}
