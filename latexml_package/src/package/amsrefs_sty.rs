//! amsrefs.sty, with the `{bibsection}` environment Perl's binding lacks.
//!
//! amsrefs.sty L1251/L1265: `{bibsection}[⟨heading⟩]` is the section-heading wrapper around `{biblist}`, and `{bibdiv}`
//! is defined as it in article mode (`\newenvironment{bibdiv}{\bibsection}{\endbibsection}`). Perl's
//! `amsrefs.sty.ltxml` binds `{bibdiv}` and `{biblist}` but not `{bibsection}`, so `\begin{bibsection}` (common in AMS
//! templates) errs there, the `<ltx:biblist>` floats in an `<ltx:p>` and the whole reference list is lost. Here
//! `{bibsection}[Default:\refname]` is the same `<ltx:bibliography>` container with the same digest hooks as
//! `{bibdiv}`, its optional argument the `<ltx:title>` (`\refname`, also `begin_bibliography_clean`'s fallback, so the
//! two render alike). Witness 2405.18501 (html_feedback #1393; `amsart`, `\usepackage[numeric]{amsrefs}`,
//! `\begin{bibsection}\begin{biblist}`): 2 errors and 0 bibitems before, 0 errors and 6 bibitems after. Guard
//! `06_cluster_bibliography::amsrefs_bibsection_environment_renders`. (OD #118)
use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // amsrefs typesets `\bib` titles verbatim; the BibTeX pool's default
  // `capitalize1` re-casing lowercases later words INCLUDING control-sequence
  // names (`\LaTeX` → `\latex`, `\AmS` → `\ams`: amslatex-primer/amshelp).
  // Perl's amsrefs.sty.ltxml never overrides it (SHARED); pdflatex clean.
  // Guard: `perfect_kernel_batch56::sweep46_single_name_gaps`.
  AssignValue!("BibTeX_title_case" => "asis");

  // What amsrefs.sty loads (Perl amsrefs.sty.ltxml loads nothing, KNOWN_PERL_ERRORS #627): url (:45-46, when
  // url.sty exists), ifoption (:159, `\IfOption`: 1707.00398, 1806.01802, 1812.07818, 1709.04732, 1707.03971),
  // rkeyval (:213, `\DefineSimpleKey`, `\DefineAdditiveKey`), and unless the `lite` option
  // (:179, :214-218) textcmds and mathscinet (`\cprime`, `\germ`, `\scr`, `\Dbar`: the MathSciNet
  // transliterations a `\bib` entry carries). ifoption, rkeyval and textcmds have no binding: they are read raw, so only
  // where raw loading is on (as `--preload=ar5iv.sty` has it). Witnesses 1907.08888, 2602.02342, math0410226,
  // 1503.01599, 1102.5022.
  DeclareOption!("lite", { AssignValue!("amsrefs@lite" => true, Scope::Global); });
  DeclareOption!("msc-links", { AssignValue!("amsrefs@msc-links" => true, Scope::Global); });
  // amsrefs.sty:164-173: a record of `\DefineJournal`, `\DefinePublisher` (below) gives its short form.
  DeclareOption!("short-journals", { AssignValue!("amsrefs@short-journals" => true, Scope::Global); });
  DeclareOption!("short-publishers", { AssignValue!("amsrefs@short-publishers" => true, Scope::Global); });
  DeclareOption!("abbrev", {
    AssignValue!("amsrefs@short-journals" => true, Scope::Global);
    AssignValue!("amsrefs@short-publishers" => true, Scope::Global);
  });
  DeclareOption!(None, {});
  ProcessOptions!();
  // amsrefs.sty:198-205: `msc-links` loads hyperref, whose `\href` its `\MRhref` (below) links with.
  if lookup_bool("amsrefs@msc-links") {
    RequirePackage!("hyperref");
  }
  RequirePackage!("url");
  if lookup_bool("INCLUDE_STYLES") {
    RequirePackage!("ifoption");
    RequirePackage!("rkeyval");
  }
  if !lookup_bool("amsrefs@lite") {
    if lookup_bool("INCLUDE_STYLES") {
      RequirePackage!("textcmds");
    }
    RequirePackage!("mathscinet");
  }
  // Perl: amsrefs.sty.ltxml — Leverage the BibTeX implementation

  // Perl: LoadPool('BibTeX');
  LoadPool!("BibTeX");

  // Perl: DefParameterType('BibURL', ...) — semiverbatim URL reading
  // Perl: DefKeyVal('amsrefs', 'url', 'BibURL');
  // TODO: BibURL parameter type and amsrefs keyval not yet ported

  // \bib{key}{type}{keyval-pairs}
  // Perl: DefMacro('\bib{}{} RequiredKeyVals:amsrefs', sub { ... });
  //
  // Reads the key + entry-type as strings and parses the keyval slot
  // via `parse_amsrefs_keyvals` into individual `BibEntry::add_raw_field`
  // calls. Mirrors Perl `amsrefs.sty.ltxml:42-51`: `lc()` on each key,
  // `UnTeX()` on each value (we use the raw source — close enough for
  // the downstream `\bib@field@<type>@<field>` dispatch since the
  // handlers themselves do the digestion).
  //
  // Emits `\ProcessBibTeXEntry{<key>}` (Perl L51) so the bibtex.rs
  // orchestration drives field dispatch + entry-type prepare/complete
  // and builds the `<ltx:bibentry>` XML.
  //
  // `\bib*{key}{type}{…}` (amsrefs.sty:661-702) stores the record for the entries that name its key and prints nothing;
  // read as an entry of key `*` it left a bibitem in the list, which then lost every entry (0811.2160, 1008.1592).
  DefMacro!("\\bib OptionalMatch:* {}{}{}", sub[(star, key, entry_type, list)] {
    use latexml_engine::bibtex::{
      BibEntry, amsrefs_name_as_bibtex, amsrefs_name_is_inverted, register_entry,
    };
    let key = key.to_string();
    let entry_type = entry_type.to_string();
    // Perl L48: `UnTeX(shift(@rawpairs), 1)`. `untex()` — NOT `to_string()`:
    // the tokenizer eats the space that terminates a control word, so a plain
    // token→string round-trip renders `661\ndash 693` as `661\ndash693`, and
    // that string is what the `<ltx:bib-data>` BibTeX dump reproduces verbatim.
    // `untex` re-inserts the separator at the letter boundary.
    let raw_kv = key_list_source(list);
    let mut problems: Vec<String> = Vec::new();
    let mut undefined: Vec<String> = Vec::new();
    let stores = star.is_some();
    let (entry_type, fields) = if stores {
      read_fields(&raw_kv, &mut problems);
      assign_value(&record_entry(&key), Stored::String(pin(&raw_kv)), Scope::Global);
      (entry_type, Vec::new())
    } else {
      entry_fields(entry_type, &raw_kv, &mut problems, &mut undefined)
    };
    let mut entry = BibEntry::new(key.clone(), entry_type);
    for Field { name, value, aux } in fields {
      if !is_name_key(&name) {
        entry.add_raw_field(name, value);
        continue;
      }
      let inverted = aux.is_some_and(|aux| amsrefs_name_is_inverted(&value, &aux));
      let in_order = amsrefs_name_as_bibtex(&value);
      entry.add_raw_field(name, in_order.unwrap_or(value));
      if inverted {
        entry.invert_last_raw_field();
      }
    }
    if !problems.is_empty() {
      let message = s!("Package rkeyval Error: {} in \\bib{{{key}}}", problems.join("; "));
      // amsrefs reads no uncited entry of a database (`\selective@bibdef`), and we do not know yet which are cited.
      if lookup_bool(&library_entry(&key)) {
        Warn!("latex", "(rkeyval)", message);
      } else {
        Error!("latex", "(rkeyval)", message);
      }
    }
    if stores {
      return Ok(Tokens!());
    }
    // amsrefs.sty:986-987
    for record in undefined {
      let message = s!("Package amsrefs Warning: Xref '{record}' undefined in \\bib{{{key}}}");
      if lookup_bool(&library_entry(&key)) {
        Info!("latex", "(amsrefs)", message);
      } else {
        Warn!("latex", "(amsrefs)", message);
      }
    }
    register_entry(&key, entry);
    // Emit `\ProcessBibTeXEntry{<key>}` to drive bibtex.rs orchestration.
    Ok(Invocation!(T_CS!("\\ProcessBibTeXEntry"),
      vec![Tokens::new(Explode!(&key))]))
  });

  // amsrefs.sty:1276-1290, :2638-2640, the short forms :2894-2909
  DefMacro!("\\DefineName{}{}", "\\bib*{#1}{name}{name={#2}}");
  if lookup_bool("amsrefs@short-journals") {
    DefMacro!("\\DefineJournal{}{}{}{}", "\\bib*{#1}{periodical}{issn={#2},journal={#3}}");
  } else {
    DefMacro!("\\DefineJournal{}{}{}{}", "\\bib*{#1}{periodical}{issn={#2},journal={#4}}");
  }
  if lookup_bool("amsrefs@short-publishers") {
    DefMacro!("\\DefinePublisher{}{}{}{}", "\\bib*{#1}{publisher}{publisher={#2},address={#4}}");
  } else {
    DefMacro!("\\DefinePublisher{}{}{}{}", "\\bib*{#1}{publisher}{publisher={#3},address={#4}}");
  }
  DefMacro!("\\etaltext", "et al.");
  RawTeX!(r"\DefineName{alii}{others}");

  // The fields of `book={title={…}, …}` and `conference={title={…}, …}`, which `entry_fields` names `book.title`, are
  // those the specs `innerbook` (amsrefs.sty:439-454) and `conference` (:434-437, :2565-2587) print: the host of the
  // entry and the event of that host, the markup of biblatex's `booktitle` and `eventtitle`. Any other stays data.
  for (entry_type, host) in [("default", "book"), ("inproceedings", "proceedings")] {
    for (field, handler) in [
      ("book.title", "\\bib@@booktitle{ltx:bib-title}"),
      ("book.part", "\\bib@@field{ltx:bib-part}[role=part]"),
      ("book.subtitle", "\\bib@@field{ltx:bib-subtitle}"),
      ("book.edition", "\\bib@@field{ltx:bib-edition}"),
      ("book.editor", "\\bib@@names{editor}"),
      ("book.translator", "\\bib@@names{translator}"),
      ("book.series", "\\bib@@field{ltx:bib-part}[role=series]"),
      ("book.volume", "\\bib@@field{ltx:bib-part}[role=volume]"),
      ("book.publisher", "\\bib@@field{ltx:bib-publisher}"),
      ("book.organization", "\\bib@@field{ltx:bib-organization}"),
      ("book.address", "\\bib@@field{ltx:bib-place}"),
      ("book.date", "\\bib@@field{ltx:bib-date}[role=publication]"),
      ("conference.title", "\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-title}"),
      ("conference.address", "\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-place}"),
      ("conference.date", "\\bib@addto@related{event}{event}\\bib@@field{ltx:bib-date}"),
    ] {
      let body = s!("\\bib@addto@related{{{host}}}{{host}}{handler}");
      DefMacro!(T_CS!(s!("\\bib@field@{entry_type}@{field}")), None, TokenizeInternal!(TeXString::assembled(body)));
    }
  }
  // The part of the entry itself (`entry_fields`), behind its title as amsrefs.sty:415 has it: an incollection prints the
  // part of its host only (1211.5294, 1708.00357).
  DefMacro!(T_CS!("\\bib@field@default@entry.part"), None, "\\bib@@field{ltx:bib-subtitle}");

  // \BibSpec — ignore
  def_macro_noop("\\BibSpec{}{}")?;
  // amsrefs.sty:339 `\BibSpecAlias{new}{old}` gives a type the print spec of another; we print by type
  // ourselves, so it is ignored as `\BibSpec` is.
  def_macro_noop("\\BibSpecAlias{}{}")?;
  // amsrefs.sty:2511 `\bysame`: the rule that stands for a repeated author list.
  DefMacro!("\\bysame", "\\leavevmode\\hbox to3em{\\hrulefill}\\thinspace\\kern\\z@");
  // amsrefs.sty:651 `\resetbiblist{widest label}` sets the label width of the list it is given to (as
  // `\begin{biblist}[\resetbiblist{99}]`); the width is presentation.
  def_macro_noop("\\resetbiblist{}")?;
  // amsrefs.sty:1564-1568, 3023-3026: `\ocite`/`\ocites` cite as an object of the sentence; they cite, by code of
  // their own: `\renewcommand{\cite}[1]{\ocite{#1}}` ends.
  DefMacro!("\\ocite", "\\lx@class@cite");
  DefMacro!("\\ocites", "\\lx@class@cite");

  // amsrefs.sty:1291-1316 `\bibselect{db1,db2}` (`\bibselect*`, `[bblname]`): with `\if@filesw` it reads
  // every `\bib` of each database `<db>.ltb` (else `.ltx`, `.tex`; `\ReadBibData`, :1324-1340, the
  // `\ReadBibLoop` executes the lines that start with `\bib`, :1348-1369), writes the selected ones —
  // the cited ones, all of them for `\bibselect*` — to `<bblname>.bbl` and inputs that. With no database
  // shipped the `.bbl` of the author's run is input as it is. The entries of a database are marked
  // `ltx_bib_library`, so the bibliography prints the cited ones (latexml_post make_bibliography), as a
  // `.bib` library; `\bibselect*` keeps them all. Perl has no `\bibselect` (KNOWN_PERL_ERRORS #627).
  // Witnesses 1904.05225 (`CF.ltb`), 2103.06687, 2508.05726 (the `.bbl`).
  DefMacro!("\\bibselect", "\\@ifstar{\\lx@amsrefs@bibselect{*}}{\\lx@amsrefs@bibselect{}}");
  DefMacro!("\\lx@amsrefs@bibselect{}[]{}", sub[(star, bblname, list)] {
    let select_all = star.to_string() == "*";
    let mut records = String::new();
    let mut found = false;
    for name in do_expand(list)?.to_string().split(',') {
      // pdfTeX opens the file without the quotes of its name (1411.3262, 1805.09506, 1704.06019, 1805.07365)
      let name = name.replace('"', "");
      let name = name.trim();
      if name.is_empty() {
        continue;
      }
      let text = ["ltb", "ltx", "tex"].iter().find_map(|ext| {
        find_file(name, Some(FindFileOptions {
          ext_type: Some(Cow::Borrowed(ext)),
          forbid_ltxml: true,
          ..Default::default()
        }))
        .filter(|path| path.ends_with(&format!(".{ext}")))
        .and_then(|path| std::fs::read(path).ok())
      });
      match text {
        Some(bytes) => {
          found = true;
          let text: String = String::from_utf8(bytes.clone())
            .unwrap_or_else(|_| bytes.iter().map(|&b| b as char).collect());
          for record in amsrefs_database_records(&text) {
            if !select_all && let Some(key) = amsrefs_entry_key(&record) {
              assign_value(&library_entry(&key), true, Scope::Global);
            }
            records.push_str(&record);
            records.push('\n');
          }
        },
        None => Info!("missing_file", name, s!("No data file {name}.ltb (.ltx, .tex) found")),
      }
    }
    if found {
      if !records.is_empty() {
        open_mouth(Mouth::new(&records, None)?, true);
      }
      return Ok(Tokens!());
    }
    let bbl = match bblname {
      Some(name) => name.to_string(),
      None => s!("{}", do_expand(Tokens!(T_CS!("\\jobname")))?.to_string()),
    };
    Ok(Tokens!(T_CS!("\\InputIfFileExists"), T_BEGIN!(), Explode!(s!("{bbl}.bbl")), T_END!(),
      T_BEGIN!(), T_END!(), T_BEGIN!(), T_END!()))
  });

  // \cites = \cite
  Let!("\\cites", "\\cite");
  // amsrefs.sty L1467: `\citelist{ \cite{key1} \cite{key2} ... }` —
  // grouped multi-citation where each `\cite` may carry `*{prenote}`.
  // Degrade to passing the body through; each inner `\cite` renders
  // independently. Witness 2404.11319.
  DefMacro!("\\citelist{}", "#1");

  // {bibdiv} environment — amsrefs.sty.ltxml L60-68.
  // beforeDigest: beforeDigestBibliography (preamble/counter/guard setup).
  // afterDigestBegin: beginBibliography_clean + Let('\par','\relax'). The
  // `_clean` variant skips setup_pseudo_bibitem because amsrefs bibliographies
  // always use explicit `\bibitem`; the pseudo-bibitem machinery rebinds
  // `\bibitem` and would break amsrefs' own `\bib{...}{...}{...}` entries.
  // The Let('\par','\relax') silences the implicit paragraph breaks between
  // entries (amsrefs items are sibling elements, not paragraphs).
  // The class `ltx_bibliography_inline` (also on `{bibsection}`, `{bibchapter}` and a standalone `{biblist}`) tells
  // MakeBibliography to number the entries where they stand, as amsrefs.sty:810 `\bib@print` does (OD #1223).
  DefEnvironment!("{bibdiv}",
    "<ltx:bibliography xml:id='#id' class='ltx_bibliography_inline' \
     bibstyle='#bibstyle' citestyle='#citestyle' sort='#sort'>\
     <ltx:title font='#titlefont' _force_font='true'>#title</ltx:title>\
     #body\
     </ltx:bibliography>",
    before_digest => {
      engine::latex_constructs::before_digest_bibliography()?;
    },
    after_digest_begin => sub[whatsit] {
      engine::latex_constructs::begin_bibliography_clean(whatsit)?;
      Let!("\\par", "\\relax");
    });

  // {bibsection}[heading] — real amsrefs.sty L1251. amsrefs defines `bibdiv`
  // AS `bibsection` in article mode (`\newenvironment{bibdiv}{\bibsection}
  // {\endbibsection}`, L1265): `bibsection` is the section-heading wrapper
  // around `{biblist}`, its optional arg the heading (default `\refname`).
  // Perl amsrefs.sty.ltxml binds only `bibdiv`/`biblist`, so a paper that opens
  // its references with `\begin{bibsection}` directly hit `Environment
  // {bibsection} is not defined` and lost the whole References list (the
  // `<ltx:biblist>` then floated in an `<ltx:p>`). Shared gap with Perl; this is
  // a faithful port of the real `.sty`. Same `<ltx:bibliography>` container and
  // hooks as `bibdiv`; the optional arg is the title (begin_bibliography_clean
  // also defaults an absent title to `\refname`, matching `[\refname]`).
  // html_feedback #1393, witness arXiv 2405.18501 (`\documentclass{amsart}`,
  // `\usepackage[numeric]{amsrefs}`, 6 `\bib` entries).
  // {bibchapter}[heading] — amsrefs.sty:1242-1250, the chapter-level heading `{bibdiv}` is under a class with chapters
  // (:1265-1269), titled `\bibname`; a book that opens its references with it directly met `{bibchapter}` undefined
  // (run 345's Fatal TooManyErrors in 1612.01009, 1706.05540). Both build the same bibliography.
  DefEnvironment!("{bibsection}[Default:\\refname]",
    "<ltx:bibliography xml:id='#id' class='ltx_bibliography_inline' \
     bibstyle='#bibstyle' citestyle='#citestyle' sort='#sort'>\
     <ltx:title font='#titlefont' _force_font='true'>#1</ltx:title>\
     #body\
     </ltx:bibliography>",
    before_digest => {
      engine::latex_constructs::before_digest_bibliography()?;
    },
    after_digest_begin => sub[whatsit] {
      engine::latex_constructs::begin_bibliography_clean(whatsit)?;
      Let!("\\par", "\\relax");
    });

  DefEnvironment!("{bibchapter}[Default:\\bibname]",
    "<ltx:bibliography xml:id='#id' class='ltx_bibliography_inline' \
     bibstyle='#bibstyle' citestyle='#citestyle' sort='#sort'>\
     <ltx:title font='#titlefont' _force_font='true'>#1</ltx:title>\
     #body\
     </ltx:bibliography>",
    before_digest => {
      engine::latex_constructs::before_digest_bibliography()?;
    },
    after_digest_begin => sub[whatsit] {
      engine::latex_constructs::begin_bibliography_clean(whatsit)?;
      Let!("\\par", "\\relax");
    });

  // {biblist} environment. amsrefs.sty:532-569 `\@biblist[#1]` takes the list's settings (`[\resetbiblist{99}]`),
  // which are presentation; `{biblist*}` (:538) is the list that continues the numbering.
  // The list stands alone (:532-538 open no heading and need no `{bibdiv}`): an author's `\section*{References}` and
  // `\begin{biblist}` is the document's bibliography as pdflatex prints it (the heading, then the list). Outside a
  // bibliography (`\if@lx@inbibliography`, set by `{bibdiv}`/`{bibsection}`/`{bibchapter}`) it opens one where the
  // backmatter goes, as a `\bibitem` outside one does (`\lx@mung@bibliography`): untitled, it takes the author's
  // heading before it (`absorb_bibliography_heading`) or its heading line (`head_implicit_bibliography`). Perl binds
  // `{biblist}` as a bare `ltx:biblist` (amsrefs.sty.ltxml:70), which is allowed in no section (KNOWN_PERL_ERRORS #939).
  // Witnesses 1002.1686, 1112.3058, 2111.14165, 0808.1974; guard `perfect_kernel_batch71a::amsrefs_biblist_without_bibdiv`.
  macro_rules! biblist {
    ($proto:literal) => {
    DefEnvironment!($proto,
      "?#standalone(<ltx:bibliography xml:id='#id' class='ltx_bibliography_inline' bibstyle='#bibstyle' \
       citestyle='#citestyle'>\
       <ltx:title font='#titlefont' _force_font='true'>#title</ltx:title>\
       <ltx:biblist>#body</ltx:biblist></ltx:bibliography>)(<ltx:biblist>#body</ltx:biblist>)",
      before_digest => {
        let standalone = !x_equals(&T_CS!("\\if@lx@inbibliography"), &T_CS!("\\iftrue"));
        AssignValue!("amsrefs@biblist@standalone" => standalone);
        if standalone {
          engine::latex_constructs::before_digest_bibliography()?;
          // the bibliography the list opens is its own (`\lx@mung@bibliography@pre`, sect11.rs): headed by the unit it
          // opens in or the heading line before it, else untitled and out of the TOC (`head_implicit_bibliography`)
          Digest!("\\lx@mung@bibliography@pre{implicit}")?
        } else {
          Digest!(Tokens::default())?
        }
      },
      after_digest_begin => sub[whatsit] {
        if lookup_bool("amsrefs@biblist@standalone") {
          engine::latex_constructs::begin_bibliography_clean(whatsit)?;
          whatsit.set_property("standalone", "true");
          Let!("\\par", "\\relax");
        }
      },
      before_construct => sub[document, whatsit] {
        if whatsit.get_property("standalone").is_some() {
          engine::latex_constructs::adjust_backmatter_element(document, whatsit)?;
        }
      });
    };
  }
  // amsrefs.sty:588 `\@biblist` ends with `\@ifstar{\@biblistsetup}{}`: `\begin{biblist}[…]*{labels=…,prefix=…}`,
  // the key list read after the star (2402.14969, whose `*{labels={numeric}}` became a bibitem and hid the 13 entries).
  DefParameterType!(AmsrefsBiblistSetup, sub[_inner, _extra] {
    skip_spaces()?;
    if if_next(T_OTHER!("*"))? {
      read_token()?;
      Some(read_arg(ExpansionLevel::Off)?)
    } else {
      None
    }
  }, optional => true,
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_OTHER!("*"), T_BEGIN!(), Tokens::new(arg).revert(), T_END!()))
  });
  biblist!("{biblist}[] AmsrefsBiblistSetup");
  biblist!("{biblist*}[] AmsrefsBiblistSetup");

  // \MR{...} — MathReviews link. Perl amsrefs.sty.ltxml L75-82:
  // properties closure patches old-style "12345 \# 67" → "12345:67" and
  // emits both mr= and href= AMS lookup URL. Ported directly with
  // a regex for the \# substitution.
  DefConstructor!("\\MR{}",
    "<ltx:ref href='#href' class='ltx_mathreviews'>MathReviews</ltx:ref>",
    enter_horizontal => true,
    properties => sub[args] {
      let raw = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
      static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
      let re = RE.get_or_init(|| Regex::new(r"\s+\\#\s*").unwrap());
      let mr = re.replace(&raw, ":").to_string();
      let href = format!("http://www.ams.org/mathscinet-getitem?mr={}", mr);
      Ok(stored_map!("mr" => mr, "href" => href))
    });

  // amsrefs.sty:2673-2690: the `\MR` internals a paper's own `\MR` re-dress calls (0806.1269:627-634, 1612.01009,
  // 1706.05540 and 2 more run-345 papers: `\strip@MRprefix#1\@nil`, then `\MRhref`), and `\MRhref`'s plain default;
  // with `msc-links` (which loads hyperref, above), :2933-2950's linking `\MRhref` and its `\parse@MR`.
  RawTeX!(r"\def\strip@MRprefix#1#2#3#4\@nil{\def\@tempa{#1#2#3#4}\if#1M\if#2R\def\@tempa{#3#4}\fi\fi}
\providecommand{\MRhref}[2]{#1}");
  if lookup_bool("amsrefs@msc-links") {
    RawTeX!(r"\@ifundefined{href}{}{\def\parse@MR#1 (#2)#3\@nil{\def\MR@url{http://www.ams.org/mathscinet-getitem?mr=#1}\def\@tempd{#1}\def\@tempe{#2}}\def\MRhref#1#2{\begingroup\parse@MR#1 ()\@empty\@nil\href{\MR@url}{\@tempd\vphantom{()}}\ifx\@tempe\@empty\else\ \href{\MR@url}{(\@tempe)}\fi\endgroup}}");
  }

  // \ndash, \mdash
  DefConstructor!("\\ndash", "\u{2013}"); // EN DASH
  DefConstructor!("\\mdash", "\u{2014}"); // EM DASH
});

/// The key list of an entry as source, a blank line between two fields a blank: rkeyval.sty:269-324 passes `\par` by.
/// Ours kept it in the next field's name, which lost the field (1306.2729).
fn key_list_source(list: Tokens) -> String {
  let par = T_CS!("\\par");
  let mut depth = 0usize;
  let mut passed = list.unlist();
  for token in &mut passed {
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ if depth == 0 && x_equals(token, &par) => *token = T_SPACE!(),
      _ => {},
    }
  }
  Tokens::new(passed).untex()
}

/// A field of an amsrefs entry, with the properties behind its value (`author={…}*{inverted={yes}}`).
#[derive(Clone)]
struct Field {
  name:  String,
  value: String,
  aux:   Option<String>,
}

/// The fields of a key list in their order; what rkeyval calls an error goes to `problems`, each once.
fn read_fields(source: &str, problems: &mut Vec<String>) -> Vec<Field> {
  use latexml_engine::bibtex::{AMSREFS_AUX, AMSREFS_PROBLEM, parse_amsrefs_keyvals};
  let mut fields: Vec<Field> = Vec::new();
  for (name, value) in parse_amsrefs_keyvals(source) {
    if name == AMSREFS_AUX {
      if let Some(field) = fields.last_mut() {
        field.aux = Some(value);
      }
    } else if name != AMSREFS_PROBLEM {
      fields.push(Field { name, value, aux: None });
    } else if !problems.contains(&value) {
      problems.push(value);
    }
  }
  fields
}

/// Is a field, of the entry or of its book (`book.editor`), a name (amsrefs.sty:223-225)?
fn is_name_key(name: &str) -> bool {
  matches!(
    name.rsplit('.').next(),
    Some("author" | "editor" | "translator")
  )
}

fn is_blank(value: &str) -> bool { value.trim().is_empty() }

fn gives(fields: &[Field], name: &str) -> bool {
  fields
    .iter()
    .any(|field| field.name == name && !is_blank(&field.value))
}

/// Gives the field `from` the name `to`.
fn rename(fields: &mut [Field], from: &str, to: &str) {
  for field in fields.iter_mut().filter(|field| field.name == from) {
    field.name = to.to_string();
  }
}

/// The fields of the record that `\bib*` stored under `key`.
fn record_fields(key: &str) -> Option<Vec<Field>> {
  match lookup_value(&record_entry(key)) {
    // (its problems were reported where it was read)
    Some(Stored::String(source)) => Some(read_fields(&to_string(source), &mut Vec::new())),
    _ => None,
  }
}

/// The value of a field, when it is not blank.
fn value_of(fields: &[Field], name: &str) -> Option<String> {
  fields
    .iter()
    .rfind(|field| field.name == name && !is_blank(&field.value))
    .map(|field| field.value.trim().to_string())
}

/// Puts the fields of a record where the level has none; names add up, and a second title is the title of the book
/// (`\xref@add@toks`, `\xref@append`, amsrefs.sty:959-985).
fn fill_from(record: Vec<Field>, own: &[Field], added: &mut Vec<Field>) {
  for mut field in record {
    if field.name == "title" && gives(own, "title") {
      field.name = "booktitle".to_string();
    }
    if accumulates(&field.name) || !gives(own, &field.name) {
      added.push(field);
    }
  }
}

/// `\bib@resolve@xrefs` (amsrefs.sty:861-985): the records a level names, by `xref={key,…}`, by an author, editor or
/// translator, a journal or a publisher that is all lower case. A name of no record stays as it is.
fn resolve_records(fields: &mut Vec<Field>, undefined: &mut Vec<String>) {
  if let Some(keys) = value_of(fields, "xref") {
    let mut added = Vec::new();
    for key in keys.split(',').map(str::trim) {
      match record_fields(key) {
        Some(record) => fill_from(record, fields, &mut added),
        None => undefined.push(key.to_string()),
      }
    }
    fields.extend(added);
  }
  let abbreviated = |value: &str| {
    if value.chars().any(|c| c.is_ascii_uppercase()) || is_blank(value) {
      return None;
    }
    let record = record_fields(value.trim());
    // (`others` ends a list of names in the pool itself)
    if record.is_none() && value.trim() != "others" {
      let message = s!("Package amsrefs Warning: Abbreviation '{value}' undefined");
      Info!("latex", "(amsrefs)", message);
    }
    record
  };
  for field in fields.iter_mut().filter(|field| is_name_key(&field.name)) {
    // the name comes with its properties (`\xref@check@ab`, :905-921)
    if let Some(name) = abbreviated(&field.value).and_then(|record| {
      record
        .into_iter()
        .rfind(|f| f.name == "name" && !is_blank(&f.value))
    }) {
      field.value = name.value;
      field.aux = name.aux;
    }
  }
  for name in ["journal", "publisher"] {
    if let Some(record) = value_of(fields, name).and_then(|value| abbreviated(&value)) {
      fields.retain(|field| field.name != name);
      let mut added = Vec::new();
      fill_from(record, fields, &mut added);
      fields.extend(added);
    }
  }
}

/// Do the values of this key add up (amsrefs.sty:223-230)?
fn accumulates(name: &str) -> bool {
  is_name_key(name)
    || matches!(
      name,
      "contribution" | "isbn" | "issn" | "review" | "partial"
    )
}

/// The fields of one level as TeX holds them: the last value that is not blank of a key that does not accumulate
/// (amsrefs.sty:223-230, rkeyval.sty `\DSK@redef`; 1208.4839, 1907.00876), what its records give, and `place` for a blank
/// `address` (`\bib@field@patches`, :1010-1012). The pool has handlers for `institution`, `school` and `year`.
fn level_fields(mut fields: Vec<Field>, undefined: &mut Vec<String>) -> Vec<Field> {
  last_values(&mut fields);
  resolve_records(&mut fields, undefined);
  last_values(&mut fields);
  if !gives(&fields, "address") {
    rename(&mut fields, "place", "address");
  }
  fields
}

fn last_values(fields: &mut Vec<Field>) {
  let mut kept: Vec<Field> = Vec::new();
  while let Some(field) = fields.pop() {
    if accumulates(&field.name)
      || (!kept.iter().any(|later| later.name == field.name)
        && !(is_blank(&field.value) && gives(fields, &field.name)))
    {
      kept.push(field);
    }
  }
  kept.reverse();
  *fields = kept;
}

/// The fields of a compound value, `book={title={…}, publisher={…}}`, or None for one that is no key list: amsrefs asks for
/// a `=` outside braces, and takes any other value for the key of a record (`\resolve@inner`, :2550-2561).
fn compound_fields(
  value: &str,
  problems: &mut Vec<String>,
  undefined: &mut Vec<String>,
) -> Option<Vec<Field>> {
  let mut depth = 0usize;
  let mut chars = value.chars();
  let is_key_list = loop {
    match chars.next() {
      None => break false,
      Some('\\') => {
        chars.next();
      },
      Some('{') => depth += 1,
      Some('}') => depth = depth.saturating_sub(1),
      Some('=') if depth == 0 => break true,
      _ => {},
    }
  };
  let fields = if is_key_list {
    read_fields(value, problems)
  } else {
    let record = record_fields(value.trim());
    if record.is_none() {
      undefined.push(value.trim().to_string());
    }
    record?
  };
  let mut inner = level_fields(fields, undefined);
  // `\bib@field@patches`, :1013-1028
  for (field, other) in [
    ("organization", "institution"),
    ("organization", "school"),
    ("date", "year"),
  ] {
    if !gives(&inner, field) {
      rename(&mut inner, other, field);
    }
  }
  Some(inner)
}

/// The type and the fields of an entry as `\bib@print` (amsrefs.sty:810-845) sees them. An article with a `booktitle`, `book`
/// or `conference` prints by the spec of `incollection`; there the fields of `book={…}` and `conference={…}` are read
/// too, named `book.title`. An `entry.…` field but `entry.part` is one that spec does not print: it stays data.
fn entry_fields(
  entry_type: String,
  source: &str,
  problems: &mut Vec<String>,
  undefined: &mut Vec<String>,
) -> (String, Vec<Field>) {
  let own = level_fields(read_fields(source, problems), undefined);
  let switched = entry_type == "article"
    && ["booktitle", "book", "conference"]
      .iter()
      .any(|name| gives(&own, name));
  // amsrefs.sty:513-520
  if !switched
    && !matches!(
      entry_type.as_str(),
      "incollection" | "inproceedings" | "collection.article" | "proceedings.article"
    )
  {
    return (entry_type, own);
  }
  let mut fields: Vec<Field> = Vec::new();
  for field in own {
    let inner = match field.name.as_str() {
      "book" | "conference" if !is_blank(&field.value) => {
        compound_fields(&field.value, problems, undefined)
      },
      _ => None,
    };
    match inner {
      Some(inner) => fields.extend(inner.into_iter().map(|part| Field {
        name: s!("{}.{}", field.name, part.name),
        ..part
      })),
      None => fields.push(field),
    }
  }
  // The book's date dates the entry (2109.02558, 2210.00383), its note stands behind it (1211.2120, 1305.3405).
  if !gives(&fields, "date") && !gives(&fields, "year") {
    rename(&mut fields, "book.date", "date");
  }
  rename(&mut fields, "book.note", "note");
  rename(&mut fields, "part", "entry.part");
  // A book with a title and a `booktitle` prints both, in this order (amsrefs.sty:419-420).
  if gives(&fields, "book.title") {
    rename(&mut fields, "booktitle", "book.subtitle");
  }
  // Of a field both give, amsrefs prints the book's (1308.4185).
  for name in [
    "editor",
    "edition",
    "series",
    "volume",
    "publisher",
    "organization",
    "address",
  ] {
    if gives(&fields, &s!("book.{name}")) {
      rename(&mut fields, name, &s!("entry.{name}"));
    }
  }
  // OD #1654: amsrefs does not print the journal of such an entry. We do, as the series its volume counts in, where no
  // level gives one; else its volume would be read as the book's (1902.02756).
  if switched && gives(&fields, "journal") {
    if ["series", "book.series", "book.volume"]
      .iter()
      .any(|name| gives(&fields, name))
    {
      for name in ["journal", "volume", "number"] {
        rename(&mut fields, name, &s!("entry.{name}"));
      }
    } else {
      rename(&mut fields, "journal", "series");
      // amsrefs.sty:1034-1041: an article's number stands for the volume it lacks (1005.0543).
      if !gives(&fields, "volume") {
        rename(&mut fields, "number", "volume");
      }
    }
  }
  let entry_type = if switched {
    "incollection".to_string()
  } else {
    entry_type
  };
  (entry_type, fields)
}

/// The records of an amsrefs database (`.ltb`) that `\ReadBibLoop` (amsrefs.sty:1348-1369) executes: it `\read`s
/// the file a record at a time — a line, extended while its braces are open — and executes the records whose first
/// token is `\bib` or expands to one; a record that starts with `\endinput` ends the file. A `%` comment is cut to its `%`.
fn amsrefs_database_records(text: &str) -> Vec<String> {
  let mut records = Vec::new();
  let mut record = String::new();
  let mut depth: i64 = 0;
  for line in text.lines() {
    // Strip the comment: the first `%` not escaped by a backslash.
    let mut code = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
      match c {
        '\\' => {
          code.push(c);
          if let Some(next) = chars.next() {
            code.push(next);
          }
        },
        // kept, so that the mouth joins the lines: `{Foo%` and `bar}` is "Foobar", and `}%` and `*{…}` a suffix
        '%' => {
          code.push(c);
          break;
        },
        '{' => {
          depth += 1;
          code.push(c);
        },
        '}' => {
          depth -= 1;
          code.push(c);
        },
        _ => code.push(c),
      }
    }
    record.push_str(&code);
    record.push('\n');
    if depth > 0 {
      continue;
    }
    depth = 0;
    let head = record.trim_start();
    if head.starts_with("\\endinput") && !head[9..].starts_with(|c: char| c.is_ascii_alphabetic()) {
      break;
    }
    if head.starts_with('\\') && starts_a_bib(head) {
      records.push(head.to_string());
    }
    record.clear();
  }
  records
}

/// The key of a database entry `\bib{key}{type}{…}`.
fn amsrefs_entry_key(record: &str) -> Option<String> {
  let rest = record.strip_prefix("\\bib")?.trim_start();
  let rest = rest.strip_prefix('{')?;
  rest
    .find('}')
    .map(|end| rest[..end].replace("%\n", "").trim().to_string())
}

/// The state value that holds the record of `\bib*{key}{type}{…}`, its key without blanks (`\BibItem`, amsrefs.sty:672).
fn record_entry(key: &str) -> String { s!("amsrefs@record:{}", key.replace(' ', "")) }

/// Does a database record start a `\bib`? `\ReadBibLoop` (amsrefs.sty:1362-1377) looks at its first token, and at what that
/// expands to: `\DefineName`, or a macro of the paper's own.
fn starts_a_bib(record: &str) -> bool {
  let name: String = record[1..]
    .chars()
    .take_while(char::is_ascii_alphabetic)
    .collect();
  if name == "bib" {
    return true;
  }
  let Ok(Some(definition)) = lookup_definition(&T_CS!(s!("\\{name}"))) else {
    return false;
  };
  matches!(definition.get_expansion(), Some(ExpansionBody::Tokens(body))
    if body.unlist_ref().first() == Some(&T_CS!("\\bib")))
}

/// The state value that marks a database entry, which the list prints only when it is cited (latexml_post).
fn library_entry(key: &str) -> String { s!("BIBENTRY_LIBRARY:{}", key.trim().to_lowercase()) }
