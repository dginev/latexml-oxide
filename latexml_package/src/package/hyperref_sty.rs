//! hyperref.sty, with the internals papers call that Perl's binding leaves undefined.
//!
//! ## `\hyperpage`
//!
//! hyperref.sty:8019-8068 `\hyperpage{95}` (makeindex's encap under `hyperindex`) parses ranges and lists as hyperref
//! does but sets each page number as text: `\HyInd@pagelink` (:8062) links it to the PDF page anchor `page.95`, which
//! an XML document has none of, so the link would dangle. Perl defines it not (KNOWN_PERL_ERRORS #750). Witnesses
//! 0712.1142, 1011.1558. Guard `perfect_kernel_batch68b::hyperref_internals_called_by_papers`; url's half of the entry
//! is in `url_sty.rs`. (OD #608)
use latexml_core::{
  binding::counter::dialect::is_counter_alias,
  common::error::Result as CoreResult,
  document::{Document, can_contain_qsym, get_node_qname},
};
use latexml_engine::{
  hyper_url::{ADDRESS_HOLDS_VERB, normalise_hyper_url},
  latex_constructs::{
    BIBCITE_LABEL_END, BIBCITE_LABEL_END_BIBCITE, BIBITEM_LABEL_UNTYPESET, external_label_field,
    external_label_tex, external_ref_properties_with,
  },
  setup_binding_language::{accent_composite, accent_inner_name},
};
use libxml::tree::NodeType;

use crate::{package::url_sty::LEADING_BACKSLASH_RE, prelude::*};

/// Run `load` with each of `chars` at the category code LaTeX reads a package under, then give each its own back.
fn with_package_catcodes<T>(
  chars: impl Iterator<Item = char>,
  load: impl FnOnce() -> Result<T>,
) -> Result<T> {
  let package_catcode = |c: char| match c {
    '\\' => Catcode::ESCAPE,
    '{' => Catcode::BEGIN,
    '}' => Catcode::END,
    '$' => Catcode::MATH,
    '&' => Catcode::ALIGN,
    '\r' => Catcode::EOL,
    '#' => Catcode::PARAM,
    '^' => Catcode::SUPER,
    '_' => Catcode::SUB,
    ' ' | '\t' => Catcode::SPACE,
    '~' => Catcode::ACTIVE,
    '%' => Catcode::COMMENT,
    c if c.is_ascii_alphabetic() => Catcode::LETTER,
    _ => Catcode::OTHER,
  };
  let saved: Vec<(char, Catcode)> = chars
    .map(|c| (c, lookup_catcode(c).unwrap_or(package_catcode(c))))
    .collect();
  for &(c, _) in &saved {
    assign_catcode(c, package_catcode(c), Some(Scope::Local));
  }
  let result = load();
  for (c, was) in saved {
    assign_catcode(c, was, Some(Scope::Local));
  }
  result
}

/// Read `load` under hyperref's own catcodes, `\Hy@SetCatcodes` (hyperref.sty:55-80, set at :107 while the package is
/// read, `\Hy@RestoreCatcodes` after), then give each character back the catcode it had: a document that makes `<` or
/// `>` active before `\usepackage{hyperref}` leaves hyperref's `\csname<>-…\endcsname` and `\ifnum…>\z@` intact
/// (2109.07098).
fn with_hyperref_catcodes<T>(load: impl FnOnce() -> Result<T>) -> Result<T> {
  with_package_catcodes(r#"`=$&^_|:()[]/!<>.;+-"'"#.chars(), load)
}

/// Read `load`, commands of hyperref's supplied where the document first uses one, as in a preamble: the group of that
/// use may have any character active or category 12 (a `{Verbatim}`, where the space is).
pub fn with_preamble_catcodes<T>(load: impl FnOnce() -> Result<T>) -> Result<T> {
  with_package_catcodes("\t\r".chars().chain(' '..='~'), load)
}

LoadDefinitions!({
  // (hyperref.sty:4597-4660 expands an address, a `\verb` in it too)
  assign_value(ADDRESS_HOLDS_VERB, false, Some(Scope::Global));
  // hyperref.sty:4066 reads its options with `\ProcessKeyvalOptions`, which marks them processed: `\@curroptions` stays as it was.
  key_options_processed()?;
  // hyperref.sty:2472-2475 `psdextra` loads psdextra.def (:767-776), whose `\psdmapshortnames` (psdextra.def:75) and
  // `\psdaliasnames` hyperref runs in every PDF string (:488-491). Their `\let`s map names to PU-encoded text
  // commands for bookmarks, which an XML document has none of; a document adds its own maps to them (1801.02767,
  // 1710.02246, 1809.07440, 1908.10510, 1908.03268: `\addtomacro\psdmapshortnames{\let#1#2}`), so they start empty.
  // Run for the option and for the `\hypersetup` key.
  RawTeX!(
    r"\def\lx@hyperref@psdextra{\providecommand*\psdmapshortnames{}\providecommand*\psdaliasnames{}}"
  );
  // hyperref.sty:2234-2248: an option that can no longer take effect is
  // redefined to warn (novel-pdfx.sty:487-488 `\Hy@DisableOption{pdfauthor}`;
  // TeX Live class census 2026-09-24).
  RawTeX!(
    r"\def\Hy@DisableOption#1{\@ifundefined{KV@Hyp@#1@default}{\define@key{Hyp}{#1}}{\define@key{Hyp}{#1}[]}{\Hy@WarnOptionDisabled{#1}}}
\def\Hy@WarnOptionDisabled#1{\PackageWarning{hyperref}{Option `#1' has already been used,\MessageBreak setting the option has no effect}}"
  );
  // hyperref.sty:2190-2205 `\IfHyperBooleanExists`/`\IfHyperBoolean`
  // (enumext.sty:455 `\IfHyperBoolean{hyperfootnotes}`; lua-tikz3dtools,
  // whatsnote). Undefined `\Hy@…false`/defaults fall to the false branch.
  RawTeX!(
    r"\def\IfHyperBooleanExists#1{%
  \@ifundefined{Hy@#1false}\@secondoftwo{%
    \@ifundefined{KV@Hyp@#1@default}\@secondoftwo\@firstoftwo
  }%
}
\@namedef{KV@Hyp@stoppedearly@default}{}
\def\IfHyperBoolean#1{%
  \IfHyperBooleanExists{#1}{%
    \csname ifHy@#1\endcsname
      \expandafter\@firstoftwo
    \else
      \expandafter\@secondoftwo
    \fi
  }\@secondoftwo
}"
  );
  // Perl #2736: newer hyperref.sty depends on etoolbox.sty
  RequirePackage!("iftex");
  RequirePackage!("etoolbox");
  // Perl: loads these packages to match hyperref's real dependencies
  RequirePackage!("ltxcmds");
  //RequirePackage("pdftexcmds");  // not ported
  //RequirePackage("infwarerr");   // not ported
  RequirePackage!("keyval");
  RequirePackage!("kvsetkeys");
  RequirePackage!("kvdefinekeys");
  //RequirePackage("pdfescape");   // not ported
  //RequirePackage("hycolor");     // not ported
  // hyperref loaded letltxmacro until v7.01h (ChangeLog 2023-12-19 "remove letltxmacro package"), so papers of its
  // years use `\LetLtxMacro` with hyperref alone (2106.06828, 1911.11856); one binding serves every version of the
  // package, the union of what they provide. Perl comments the load out.
  RequirePackage!("letltxmacro");
  // Loaded by hyperref until TeX Live 2024 (hyperref.sty 2023 :119), the union as above.
  RequirePackage!("auxhook");
  RequirePackage!("kvoptions");
  //RequirePackage("intcalc");     // not ported
  //RequirePackage("etexcmds");    // not ported
  RequirePackage!("nameref");
  RequirePackage!("url");
  // hyperref.sty:4797 keeps url.sty's `\url` before redefining it (`define_hyper_urls`).
  Let!("\\HyOrg@url", "\\url");
  RequirePackage!("bitset");
  // NOTE: do NOT eager-load `color` here. Perl hyperref.sty.ltxml loads color
  // ONLY on `colorlinks` — in the package-options handler (L476-477, our colorlinks
  // option arm below) and in `\hypersetup{colorlinks=true}` (L114-115, our
  // `\hypersetup` primitive). After `\usepackage[citecolor=blue]{hyperref}` (no
  // colorlinks) Perl leaves `\color`/`\definecolor`/`\textcolor` UNDEFINED.
  //
  // A prior unconditional `RequirePackage!("color")` here diverged from Perl: it
  // pre-defined `\color`, so a document that redefines it — e.g. arXiv:1606.06730
  // `\newcommand{\color}{\mbox{$\mathsf{Col}$}}` after loading hyperref — had its
  // `\newcommand` ignored ("Ignoring redefinition of \color"), then every body
  // `\color` ran the color primitive and read `;`/`]` as a color name ("Can't find
  // color named …"). Perl leaves `\color` undefined there, so `\newcommand{\color}`
  // succeeds (verified: `\ifdefined\color`→UNDEFINED, result→user macro).
  //
  // The eager load was added to mask a `\definecolor`-before-`\hypersetup{colorlinks}`
  // pattern — but Perl ERRORS on that exact pattern too (`\definecolor` undefined,
  // verified), so masking it made Rust *surpass* Perl rather than match it. Papers
  // that pass `colorlinks` in the load-OPTIONS still get color via the option arm
  // below (color is in scope before any later `\definecolor`), matching Perl.
  //RequirePackage("atbegshi");    // not ported

  // Can we load hyperref, to get all it's random sundry definitions?
  // No, too many weird extra packages loaded.
  //// InputDefinitions('hyperref', type => 'sty', noltxml => 1);

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Follow hyperref's manual.pdf
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // 3. Package Options
  // Most (all?) options currently ignored; seen handling at end. But:
  //  * the various color ones should be used for styling
  //  * The metadata could be used to augment the RDFa
  for &option in HYPERREF_OPTIONS {
    DeclareOption!(option, None);
    // hyperref reads its options as keys (kvoptions), never as `\ds@<option>`; the binding processes none, so each
    // handler is let to `\relax` at once, as a processed one is: left defined, a later package's undeclared `pdftex`
    // or `draft` ran it instead of its own `\DeclareOption*` (content.rs `process_options_by`).
    let_i(&T_CS!(&s!("\\ds@{option}")), &T_RELAX!(), None);
  }
  // `\hypersetup` and its keys, shared with the ar5iv preload's provide on first use (`define_hypersetup`).
  define_hypersetup()?;

  // hyperref.sty:4067-4083: `\Hy@xspace@end` is an empty macro, or `\@gobble{end for xspace}` and an exception of
  // xspace's, loaded before hyperref or by `\begin{document}` (`\Hy@AtBeginDocument`'s hook; repro index-bib rows).
  // It ends a `\ref`'s link too, so it is our `\lx@ref@end` (tags_refnums.rs): a number ending in `\xspace` takes no space.
  RawTeX!(
    r"\def\Hy@xspace@end{}\@ifundefined{xspaceaddexceptions}{\AtBeginDocument{\@ifundefined{xspaceaddexceptions}{}{%
\def\Hy@xspace@end{\@gobble{end for xspace}}\let\lx@ref@end\Hy@xspace@end
\xspaceaddexceptions{\Hy@xspace@end,\hyper@linkend,\hyper@anchorend}}}}{%
\def\Hy@xspace@end{\@gobble{end for xspace}}\let\lx@ref@end\Hy@xspace@end
\xspaceaddexceptions{\Hy@xspace@end,\hyper@linkend,\hyper@anchorend}}"
  );
  // hyperref.sty:7439-7473 unless `\hyper@nopatch@bib` or `\NAT@parse`: `\@lbibitem` typesets labels (pasj00_cls.rs);
  // `\bibcite`, a body of its own so `\@gobbletwo` is not `\ifx`-equal, ends a `\cite`'s label `\Hy@xspace@end`
  // (hpdftex.def:403; 1611.08415) while it is `\bibcite` when the `.aux` is read (`\Hy@bibcite`, babel's choice).
  if !is_defined("\\hyper@nopatch@bib") && !is_defined("\\NAT@parse") {
    assign_value(BIBITEM_LABEL_UNTYPESET, false, Some(Scope::Global));
    RawTeX!(
      r"\def\bibcite#1#2{\@gobble{hyperref's bibcite}}\let\Hy@bibcite\bibcite
\@ifundefined{bbl@cite@choice}{}{\g@addto@macro\bbl@cite@choice{\let\bibcite\Hy@bibcite}}"
    );
    let_i(
      &T_CS!(BIBCITE_LABEL_END_BIBCITE),
      &T_CS!("\\Hy@bibcite"),
      None,
    );
    assign_value(
      BIBCITE_LABEL_END,
      Tokens!(T_CS!("\\Hy@xspace@end")),
      Some(Scope::Global),
    );
  }

  // hyperref.sty:7709-7760 defines `\addcontentsline` anew, over a style's empty one (1402.4624's icml2014.sty,
  // 1911.08522, 2007.16006, 2203.08174) and an author's wrapper, which calls itself when made again (2510.23476).
  RawTeX!(r"\@ifundefined{hyper@nopatch@toc}{\let\addcontentsline\lx@addcontentsline}{}");

  // The PDF info-string macros hyperref keeps beside the keyvals
  // (hyperref.sty:3979-3992): `\pdfstringdef\@pdf<key>{…}` in each metadata
  // key handler (L3543-3596, L3853 `\edef\@pdflang`), defaulting to `\@empty`.
  // Downstream packages read them directly — nlctuserguide.sty:1630/1646
  // `author={\@pdfauthor}` (glossaries-extra-manual.tex:48 `\hypersetup{
  // pdfauthor={…}}`). Perl leaves them undefined. Guard:
  // `perfect_kernel_batch53::hypersetup_defines_pdf_info_macros`.
  for cs in [
    "\\@pdftitle",
    "\\@pdfauthor",
    "\\@pdfcreationdate",
    "\\@pdfmoddate",
    "\\@pdfsubject",
    "\\@pdfkeywords",
    "\\@pdftrapped",
    "\\@pdfpagescrop",
    "\\@pdflang",
  ] {
    Let!(T_CS!(cs), "\\@empty");
  }
  Let!("\\@pdfproducer", "\\relax");
  DefMacro!("\\@pdfcreator", "LaTeX with hyperref");
  DefMacro!("\\@pdfstartview", "/Fit");
  DefMacro!("\\@pdfremotestartview", "/Fit");
  DefMacro!("\\@pdfstartpage", "1");

  // The options of a later `\usepackage[…]{hyperref}` are keys `\hypersetup` takes (the repeat load after a
  // class binding's own hyperref load; binding/content.rs `apply_new_options_on_reload`).
  AssignValue!("hyperref.sty_keyval_setter" => "\\hypersetup", Scope::Global);

  // (once: a second load — the document's own after the revtex classes' preload, revtex4_support_sty.rs — wrote
  // every triple twice; 1105.3660, 1511.07709)
  if !lookup_bool("hyperref:rdfa@scheduled") {
    push_value("@at@end@document", T_CS!("\\@add@PDF@RDFa@triples"))?;
    AssignValue!("hyperref:rdfa@scheduled" => true, Some(Scope::Global));
  }

  // \@add@PDF@RDFa@triples — emit <ltx:rdf> elements for PDF metadata
  {
    let replacement: ReplacementClosure = Rc::new(
      |document: &mut Document, _args: &Vec<Option<Digested>>, _props: &SymHashMap<Stored>| {
        // pdfkey -> (property, object_attr)
        let pdfkey_property: &[(&str, &str, &str)] = &[
          ("pdfauthor", "dcterms:creator", "content"),
          ("pdfkeywords", "dcterms:subject", "content"),
          ("pdflang", "dcterms:language", "content"),
          ("pdfsubject", "dcterms:subject", "content"),
          ("pdftitle", "dcterms:title", "content"),
          ("pdfcopyright", "dcterms:rights", "content"),
          ("pdflicenseurl", "cc:licence", "resource"),
        ];

        let mut root = match document.document.get_root_element() {
          Some(r) => r,
          None => return Ok(()),
        };

        let mut keys = with_mapping_keys("Hyperref_options", |keys| {
          keys.into_iter().map(to_string).collect::<Vec<_>>()
        });
        keys.sort();
        for key_str in &keys {
          if let Some((_, property, object_attr)) =
            pdfkey_property.iter().find(|(k, ..)| k == key_str)
            && let Some(value) = lookup_mapping("Hyperref_options", key_str)
          {
            let value_str = value.to_string();
            let mut attrs = HashMap::default();
            attrs.insert("property".to_string(), property.to_string());
            attrs.insert(object_attr.to_string(), value_str);
            let mut node = document.open_element_at(&mut root, "ltx:rdf", Some(attrs), None)?;
            // Must set about="" directly — setAttribute omits empty attributes
            node.set_attribute("about", "")?;
            document.close_element_at(&mut node)?;
          }
        }
        Ok(())
      },
    );
    let cs = T_CS!("\\@add@PDF@RDFa@triples");
    def_constructor(cs, None, Some(replacement), ConstructorOptions::default());
  }

  // Need some work here!?!?
  DefMacro!("\\pdfcatalog{}", None);
  DefRegister!("\\pdfcompresslevel", Number::new(0));

  // #%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // # Additional User Macros

  define_hyper_urls(true, true)?;

  // \XeTeXLinkBox{content} — hyperref.sty L4915/4947 wraps content in
  // a XeTeX hyperlink target box. We don't model XeTeX-specific link
  // boxes — pass content through. Used by orcidlink.sty, newpax.sty.
  // Witness 2408.00362 (orcidlink-using paper).
  DefMacro!("\\XeTeXLinkBox{}", "#1");

  // hyperref's low-level URL chain, reached by raw packages and manual
  // definitions (biblatex.tex:170-171 `\DeclareRobustCommand\fnurl
  // {\hyper@normalise\fnurl@}` → `\footnote{\url@{#1}}`; btxdockit `\href`):
  // hyperref.sty:4604 `\hyper@normalise` makes `#`/`%`/`~`/`_`/`&`/`$`
  // catcode-neutral before reading the URL group, then :4648 hands
  // `\X{url}` on — the `HyperSemiverbatim` reader is that read; :4802 `\url@#1` =
  // `\hyper@linkurl{\Hurl{#1}}{#1}`; hpdftex.def:407 `\hyper@linkurl{content}
  // {target}` = the hyperlink (`<ltx:ref href>`); :4798 `\Hurl` typesets the
  // URL text (url.sty:81 `\Url`). Perl's hyperref.sty.ltxml omits the chain
  // (its `\url` uses its own reader): biblatex, biblatex-trad. Guard:
  // `perfect_kernel_batch54::hyperref_normalise_chain_links_urls`.
  // As :4604 and :4632, the outer macro takes no parameters and opens the group its reader `\hyper@n@rmalise` closes: a
  // class patches the outer by expanding it once (iosart2x.cls `\preto\hyper@normalise{\let\texttildelow\hyper@tilde}`:
  // 2309.17333, 2401.11848, 1510.02787, 2209.06877, 1904.13196) or brings its own (revtex4-2.cls:2022-2081).
  DefMacro!("\\hyper@normalise", "\\begingroup\\hyper@n@rmalise");
  DefMacro!(
    "\\hyper@n@rmalise Token HyperSemiverbatim",
    "\\endgroup#1{#2}"
  );
  DefMacro!(T_CS!("\\hyper@tilde"), None, T_OTHER!("~"));
  DefMacro!("\\url@ Semiverbatim", "\\hyper@linkurl{\\Hurl{#1}}{#1}");
  DefConstructor!("\\hyper@linkurl {} Semiverbatim",
  "<ltx:ref href='#href' class='ltx_url'>#1</ltx:ref>",
  bounded => true, enter_horizontal => true,
  properties => sub[args] {
    unref!(args => _content, url);
    Ok(stored_map!("href" => compose_url(&lookup_string("BASE_URL"), &url.to_string(), None)))
  });
  DefMacro!("\\Hurl Semiverbatim", "\\texttt{#1}");

  // Internals raw hyperref-dependent packages test or call. `\Hy@driver` is the driver file hyperref.sty's
  // `\Hy@AtEndOfPackage` (:4246-4407) settles on, from the output mode the persona gives (`\pdfoutput`, K6) — not a
  // constant `hpdftex`: a shipped siamart copy (siamart251216.cls:1302-1336) loads hypdvips.sty under `\ifpdf…\else`,
  // and hypdvips.sty:27-36 errs unless the driver is `hdvips` (2605.04427, 2606.08053, 1703.08345, 14 papers of the
  // arXiv 2605/2606 reruns). hrefhide.sty:154 compares it against `hpdftex`; scrartcl.cls:1018-1027, hyperxmp.sty:2118
  // and ctex-engine-pdftex.def:503 test it too. `\Hy@PutCatalog` is the driver's catalog writer, called at
  // `\AtEndDocument` by hypdvips.sty:3091-3108: every driver's writes a PDF object (hpdftex.def:40-42
  // `\pdfcatalog`, pdfmark.def:57 `\pdfmark`), none of which we make, so it is hpdftex.def's draft-mode `\@gobble`.
  // :1788 `\HyPsd@UTFviii` is the PDF-string UTF-8 octet setup — no pdfstrings here (dvdcoll/pdfnotiz.sty:263,
  // ucalgmthesis). Guards: `perfect_kernel_batch101a::{hyperref_driver_follows_the_output_mode,
  // siamart_copy_loads_hypdvips_in_dvi_mode}`.
  RawTeX!(&hyperref_driver_tex());
  RawTeX!(r"\let\Hy@PutCatalog\@gobble");
  // hyperref.sty:6317 the page count of the shipped pages, which stays 0 here: hypdvips.sty:3042's
  // `\BeforeClearDocument{\setcounter{pp@PL@pagenum}{\Hy@abspage}…}` reads it (QA47B; 2605.04427, 2606.08053).
  RawTeX!(r"\newcount\Hy@abspage");
  def_macro_noop("\\HyPsd@UTFviii")?;
  // hyperref.sty:1185 `\let\HyPsd@AMSclassfix\relax` and the PDF-string
  // conversion routines pdfnotiz.sty:251-351 calls raw (dvdcoll).
  Let!("\\HyPsd@AMSclassfix", "\\relax");
  // :1168 `\HyPsd@LetUnexpandableSpace#1` and :643 `\HyPsd@ConvertToUnicode#1`
  // take the macro they act on.
  def_macro_noop("\\HyPsd@LetUnexpandableSpace{}")?;
  def_macro_noop("\\HyPsd@ConvertToUnicode{}")?;
  // pdfmark.def:474 `\pdfmark[<opt>]{<key=value list>}` — the dvips-branch
  // PostScript pdfmark writer movie15.sty:1143 reaches under our
  // `\pdfoutput=0` persona: no PDF objects here, and the `Raw={…}` PostScript
  // must not leak as text (`_` scripts).
  RawTeX!(r"\def\pdfmark{\@ifnextchar[\lx@pdfmark{\lx@pdfmark[]}}\long\def\lx@pdfmark[#1]#2{}");
  // hyperref.sty:6832-6877 `\hyper@makecurrent{type}`, the anchor namer, as the file has it (with its internals, :348-363,
  // :6777-6826): raw callers run it (dvdcoll/pdfnotiz.sty:263, ucalgmthesis), and a document's `\patchcmd` of its body —
  // tex.sx 149807's appendix autoref, `\patchcmd{\hyper@makecurrent}{\ifx\Hy@param\Hy@chapterstring
  // \let\Hy@param\Hy@chapapp \fi}{…}{}{\errmessage{failed to patch}}` — must find the text (129 run-336 papers:
  // 2608.07656, 2606.29844, 2606.30452; an empty stub failed the patch). Our anchors do not call it.
  RawTeX!(
    r"\def\Hy@GlobalStepCount#1{\global\advance#1 by 1 }\newcount\Hy@linkcounter
\def\Hy@safe@activestrue{\csname @safe@activestrue\endcsname}\def\Hy@safe@activesfalse{\csname @safe@activesfalse\endcsname}
\begingroup\expandafter\expandafter\expandafter\endgroup\expandafter\ifx\csname chapter\endcsname\relax
\def\Hy@chapterstring{section}\else\def\Hy@chapterstring{chapter}\fi
\def\Hy@appendixstring{appendix}\def\Hy@chapapp{\Hy@chapterstring}
\def\Hy@Test@alph#1{\ifcase#1\or a\or b\or c\or d\or e\or f\or g\or h\or i\or j\or k\or l\or m\or n\or o\or p\or q\or r\or s\or t\or u\or v\or w\or x\or y\or z\else\@ctrerr\fi}
\def\Hy@Test@Alph#1{\ifcase#1\or A\or B\or C\or D\or E\or F\or G\or H\or I\or J\or K\or L\or M\or N\or O\or P\or Q\or R\or S\or T\or U\or V\or W\or X\or Y\or Z\else\@ctrerr\fi}
\def\hyper@makecurrent#1{\begingroup\Hy@safe@activestrue\edef\Hy@param{#1}\ifx\Hy@param\Hy@chapterstring\let\Hy@param\Hy@chapapp\fi
\ifHy@hypertexnames\let\@number\@firstofone\def\@fnsymbol##1{fnsymbol\number##1}\def\@arabic##1{\number##1}%
\ifx\@alph\Hy@Test@alph\else\def\@alph{alph\number}\fi\ifx\@Alph\Hy@Test@Alph\else\def\@Alph{Alph\number}\fi
\ifHy@naturalnames\let\textlatin\@firstofone\xdef\HyperGlobalCurrentHref{\csname the#1\endcsname}%
\else\xdef\HyperGlobalCurrentHref{\csname the\expandafter\ifx\csname theH#1\endcsname\relax\else H\fi#1\endcsname}\fi
\xdef\HyperGlobalCurrentHref{\Hy@param.\expandafter\strip@prefix\meaning\HyperGlobalCurrentHref}%
\else\Hy@GlobalStepCount\Hy@linkcounter\xdef\HyperGlobalCurrentHref{\Hy@param.\the\Hy@linkcounter}\fi
\endgroup\let\HyperLocalCurrentHref\HyperGlobalCurrentHref
\ifHy@localanchorname\let\@currentHref\HyperLocalCurrentHref\else\global\let\@currentHref\HyperGlobalCurrentHref\fi
\UseHook{__hyp/target/setname}}"
  );
  // The `\theH<counter>` names it builds anchors from are the kernel's (2024-11-01 on), made by
  // every counter (`define_hyper_counter_name`, latexml_core counter/dialect.rs), so
  // hyperref.sty:6607's `\providecommand` list for an older format is skipped here as there.

  // \nolinkurl{url} — Perl L197-199: enterHorizontal=>1. The address through `\hyper@normalise` (hyperref.sty:4799), so a
  // `%` is a character (2105.09302).
  DefConstructor!(
    "\\nolinkurl HyperSemiverbatim",
    "<ltx:ref href='#1' class='ltx_nolink' >#1</ltx:ref>",
    enter_horizontal => true
  );

  // hyperref.sty:3331 `\let\@baseurl\@empty` — the load-time default a URL
  // builder expands (biblatex-chicago in cms-dates-intro); the `baseurl` key
  // and `\hyperbaseurl` redefine it.
  RawTeX!(r"\let\@baseurl\@empty");
  // Storage macros raw hyperref-dependent packages expand directly (Perl's
  // hyperref.sty.ltxml omits them too; pdflatex clean): hyperref.sty:3298-3311
  // `\Hy@temp{link}{red}` … defines `\@<kind>color`, :3973-3979 the border
  // colours and `\@pdfhighlight`, :3213 `\@pdfborder` — movie15.sty:1417
  // `/C [\@urlbordercolor] /H \@pdfhighlight`, hrefhide.sty:92-104
  // `\definecolor{…}{rgb}{\@citebordercolor}` (overlay-example, hrefhide-example).
  // The driver-level link pair, :4092-4093 in the no-driver branch
  // (`\let\hyper@linkstart\@gobbletwo`, `\hyper@linkend`) and the natbib
  // integration :7424-7438 — raw `\pagenote`-style callers (ucalgmthesis) and
  // nmbib's `\hyper@natlinkstart`. Guard:
  // `perfect_kernel_batch56::hyperref_storage_and_driver_link_internals`.
  define_hyper_anchors()?;
  RawTeX!(
    r"\def\@linkcolor{red}\def\@anchorcolor{black}\def\@citecolor{green}\def\@filecolor{cyan}
\def\@urlcolor{magenta}\def\@menucolor{red}\def\@runcolor{\@filecolor}
\def\@linkbordercolor{1 0 0}\def\@urlbordercolor{0 1 1}\def\@menubordercolor{1 0 0}
\def\@filebordercolor{0 .5 .5}\def\@runbordercolor{0 .7 .7}\def\@citebordercolor{0 1 0}
\def\@pdfhighlight{/I}\def\@pdfborder{0 0 0}\let\@pdfborderstyle\@empty
\let\hyper@linkstart\@gobbletwo \def\hyper@linkend{\Hy@xspace@end}
\def\hyper@linkfile#1#2#3{#1\Hy@xspace@end}
\@ifundefined{Hy@backout}{\let\Hy@backout\@gobble}{}
\def\hyper@natlinkstart#1{\Hy@backout{#1}\hyper@linkstart{cite}{cite.#1}\def\hyper@nat@current{#1}}
\def\hyper@natlinkend{\hyper@linkend}
\def\hyper@natlinkbreak#1#2{\hyper@linkend#1\hyper@linkstart{cite}{cite.#2}}
\def\hyper@natanchorstart#1{}\def\hyper@natanchorend{}"
  );
  // 68b: hyperref internals papers call directly (binding gaps G3), each as hyperref.sty (TL 2025) defines it.
  // - :130-135 the message shorthands (derksen.sty:628 `\Hy@Info{…}`, 1310.6851, 1712.03838, 1901.10472);
  // - :357-361 the conditional-return helpers the index parser below uses;
  // - :2078-2090 the raised-link hooks and the space-factor pair a document's copy of `\Hy@raisedlink` uses
  //   (2403.10429, 2501.18381, 2501.18773, 2507.16055, 2510.01943, 2602.21138: `\Hy@raisedlink@left`);
  // - :6655-6658 `\if@hyper@item`/`\if@skiphyperref` (1806.02596 `\@skiphyperreftrue` around an algorithm float);
  // - :6312-6314 `\thispdfpagelabel` (pdfpagelabels, on by default; 1810.05756, 2002.05778);
  // - :6727-6733 `\hyper@refstepcounter` (2102.05485 witharrows' `{DispWithArrows}`, 2303.09820, 2405.07080,
  //   2505.07323): the anchor it makes is the kernel's (`\hyper@anchorstart` is gobbled here), so it sets
  //   `\@currentHref` through `\hyper@makecurrent` and typesets nothing. Omitted: `\HyCnt@ProvideTheHCounter{#1}`
  //   (:6735, a `\theH<counter>` for a counter without one; the `\hyper@makecurrent` above falls back to
  //   `\the<counter>`) and the `\Hy@ifnotmeasuring` test (amsmath's measuring pass, which the conversion does not
  //   make);
  // - hpdftex.def:396 `\hyper@link{category}{name}{text}`, the driver link `\hyperlink` (:4793-4796) reaches through
  //   `\hyper@@link` (1403.6472, 1502.05411, 1509.00838, 1612.08986, 1907.10062: `\hyperlinkcite`); the
  //   category picks only the border colour;
  // - :7443 `\@extra@b@citeb`, which hyperref provides when natbib is absent (natbib.sty:1104 otherwise;
  //   hep-ph0412159, hep-ph0703293, 2202.05188);
  // - :7886-7901 and :8019-8068 the index page-number links of a makeindex `.ind` (`hyperindex`, on by default):
  //   `\hyperpage{95}`, `\hyperpage{3--5}`, `\hyperpage{3, 5}`, `\hyperindexformat{\textbf}{42}`
  //   (0712.1142, 0804.2154, 0907.3749, 1011.1558, 1310.3213, 1707.07140). The page number stays text:
  //   `\HyInd@pagelink` links it to the PDF page anchor `page.<n>` (:8062), which an XML document has none of.
  // (:8126-8134, the starred references `\@refstar` …, are nameref_sty.rs's.)
  with_hyperref_catcodes(|| {
    RawTeX!(
      r"\def\Hy@Error{\PackageError{hyperref}}\def\Hy@Warning{\PackageWarning{hyperref}}
\def\Hy@WarningNoLine{\PackageWarningNoLine{hyperref}}\def\Hy@Info{\PackageInfo{hyperref}}
\def\Hy@InfoNoLine#1{\PackageInfo{hyperref}{#1\@gobble}}
\let\Hy@ReturnEnd\@empty
\long\def\Hy@ReturnAfterFi#1\fi{\fi#1}
\long\def\Hy@ReturnAfterElseFi#1\else#2\fi{\fi#1}
\long\def\Hy@ReturnAfterFiFiEnd#1\fi#2\Hy@ReturnEnd{\fi\fi#1}
\long\def\Hy@ReturnAfterElseFiFiEnd#1\else#2\Hy@ReturnEnd{\fi\fi#1}
\let\HyperRaiseLinkHook\@empty
\def\HyperRaiseLinkDefault{\baselineskip}
\newcount\Hy@SavedSpaceFactor
\def\Hy@SaveSpaceFactor{\global\Hy@SavedSpaceFactor=\ifhmode\spacefactor\else\z@\fi}
\def\Hy@RestoreSpaceFactor{\relax\ifhmode\ifnum\Hy@SavedSpaceFactor>\z@\spacefactor=\Hy@SavedSpaceFactor\fi\fi}
\newif\if@hyper@item \newif\if@skiphyperref \@hyper@itemfalse \@skiphyperreffalse
\def\thispdfpagelabel#1{\gdef\HyPL@thisLabel{#1}}\global\let\HyPL@thisLabel\relax
\def\hyper@refstepcounter#1{\hyper@makecurrent{#1}\Hy@raisedlink{\hyper@anchorstart{\@currentHref}\hyper@anchorend}}
\def\hyper@link#1#2#3{\begingroup\edef\x{\endgroup\noexpand\hyperlink{#2}}\x{#3}}
\providecommand*\@extra@b@citeb{}
\def\HyInd@ParenLeft{(}\def\HyInd@ParenRight{)}
\def\hyperxindexformat#1#2{\let\HyOrg@hyperpage\hyperpage\let\hyperpage\@firstofone
  #1{\HyOrg@hyperpage{#2}}\let\hyperpage\HyOrg@hyperpage}
\let\hyperindexformat\hyperxindexformat
\def\nohyperpage#1{#1}
\def\hyperpage#1{\HyInd@hyperpage#1\nohyperpage{}\@nil}
\def\HyInd@hyperpage#1\nohyperpage#2#3\@nil{\HyInd@@hyperpage{#1}#2\def\Hy@temp{#3}%
  \ifx\Hy@temp\@empty\else\Hy@ReturnAfterFi{\HyInd@hyperpage#3\@nil}\fi}
\def\HyInd@@hyperpage#1{\@hyperpage#1----\\}
\def\@hyperpage#1--#2--#3\\{\ifx\\#2\\\@commahyperpage{#1}\else\HyInd@pagelink{#1}--\HyInd@pagelink{#2}\fi}
\def\@commahyperpage#1{\@@commahyperpage#1, ,\\}
\def\@@commahyperpage#1, #2,#3\\{\ifx\\#2\\\HyInd@pagelink{#1}\else\HyInd@pagelink{#1}, \HyInd@pagelink{#2}\fi}
\def\HyInd@pagelink#1{\begingroup\toks@={}\HyInd@removespaces#1 \@nil\endgroup}
\def\HyInd@removespaces#1 #2\@nil{\toks@=\expandafter{\the\toks@#1}%
  \ifx\\#2\\\edef\x{\the\toks@}\ifx\x\@empty\else\the\toks@\fi
  \else\Hy@ReturnAfterFi{\HyInd@removespaces#2\@nil}\fi}
"
    );
    Ok(())
  })?;
  // \hyperbaseurl{url}
  DefPrimitive!("\\hyperbaseurl Semiverbatim", sub[(url)] {
  AssignValue!("BASE_URL" => url.to_string()); });

  // \hyperimage{imageurl}{text} — Perl L205-207: enterHorizontal=>1
  DefConstructor!(
    "\\hyperimage HyperSemiverbatim {}",
    "<ltx:graphic graphic='#1' description='#2'/>",
    enter_horizontal => true
  );

  define_hyper_links()?;

  // Perl L224-226: \htmlref{text}{label} (latex2html's; hyperref.sty has no
  // such command): the first argument is the link text, ordinary material,
  // read `{}` for the reason `\hyperref@@iv` above is.
  DefConstructor!("\\htmlref {} Semiverbatim",
  "<ltx:ref labelref='#label'>#1</ltx:ref>",
  bounded => true, enter_horizontal => true, sizer => "#1",
  properties => sub[args] {
    let label = args[1].as_ref().map(|a| a.to_string()).unwrap_or_default();
    Ok(stored_map!("label" => clean_label(&label, None).into_owned()))
  });

  // hyperref.sty:5121 `\hyper@@anchor{name}{text}`, the anchor `\hypertarget` (:4805-4811) and the
  // driver-level code packages call directly (cmsendnotes.sty:227 inside `\Hy@raisedlink`) — the
  // anchor counterpart of `\hyper@@link` above. Perl defines neither (KNOWN_PERL_ERRORS #393).
  // An empty name anchors nothing: only the text is typeset (hyperref.sty:5122-5124
  // `\ifx\\#1\\#2\else…`).
  DefMacro!(
    "\\hyper@@anchor{}{}",
    "\\ifx\\\\#1\\\\#2\\else\\hypertarget{#1}{#2}\\fi"
  );
  // hyperref.sty:6114: the footnote anchor name footnotehyper's saved notes pass to `\hyper@@anchor`
  // inside `\Hy@raisedlink` (footnotehyper manual: `Error:undefined:\Hy@footnote@currentHref`).
  Let!("\\Hy@footnote@currentHref", "\\@empty");
  // hyperref.sty:7127/:7147 keep the kernel's footnote texts before hyperref's own wrap them (which
  // this binding does not); footnotehyper takes its saved-note texts from them (footnotehyper.sty:63
  // `\let\FNH@H@@footnotetext\H@@footnotetext` — undefined, an error per saved note). The minipage
  // one is the kernel's note too: latex.ltx's raw `\@mpfootnotetext` fills a box nothing outputs.
  RawTeX!(r"\let\H@@footnotetext\@footnotetext\let\H@@mpfootnotetext\@footnotetext");

  // Perl L258-265: \hyperdef{category}{name}{text} and \hypertarget{name}{text}.
  // hyperref's default (`\Hy@nestingfalse`, hyperref.sty:323) sets a point destination and then the
  // text (`\hyper@@anchor{#1}{\relax}#2`, :4805-4810); with nesting on the text is inside the anchor
  // (:4834-4845). LaTeXML keeps the anchor-holds-its-text shape where it is valid: where the insertion
  // point admits `ltx:anchor` (running text), horizontal text becomes the anchor's content and other
  // text follows a bare destination (`anchor_own_text`). Perl emits `#3`/`#2` and
  // afterConstruct-walks from the insertion point for the first node an anchor may hold
  // (`localized_anchor`), which mid-paragraph is the paragraph's running text: "A
  // \hyperdef{cat}{nm}{Target} b." anchored "A Target" (shared with Perl; guard
  // `perfect_kernel_gemini::hyperdef_anchor_holds_only_its_text`). That walk stays the fallback
  // where the insertion point admits no anchor, so Pandoc-style
  // `\hypertarget{n}{\section{T}}` hoists the section out — the section structure stays intact
  // and the anchor lands inside the section title text rather than illegally wrapping the
  // section itself.
  // hyperref.sty:4833 `\hyperdef{\@ifnextchar[{\label@hyperdef}{\@hyperdef}}`, :4864-4876
  // `\label@hyperdef[#1]#2#3#4`: an optional label, first (a label name, read verbatim as
  // `\hyperref@@ii`'s — `sec_a` is no subscript); Perl's three `Semiverbatim`s
  // (hyperref.sty.ltxml:261) split `[lab]` into the category and name. The label is read and
  // not recorded, as in Perl, so a `\ref` to it stays unresolved (KNOWN_PERL_ERRORS #335).
  // The text is typeset as `\hypertarget`'s is (`target_and_text`), not read verbatim as Perl's (KNOWN_PERL_ERRORS #1662).
  DefMacro!("\\hyperdef OptionalSemiverbatim Semiverbatim Semiverbatim {}", sub[(label, category, name, text)] {
    let mut anchor = vec![T_CS!("\\lx@hyperdef")];
    if let Some(label) = label {
      anchor.push(T_OTHER!("["));
      anchor.extend(label.unlist());
      anchor.push(T_OTHER!("]"));
    }
    for arg in [category, name] {
      push_braced(&mut anchor, arg);
    }
    target_and_text(anchor, text)
  });
  DefConstructor!("\\lx@hyperdef OptionalSemiverbatim Semiverbatim Semiverbatim {}",
  sub[document, args, props] {
    anchor_own_text(document, &prop_string!(props, "id"), args[3].as_ref())?;
  },
  properties => sub[args] {
    let cat = args[1].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let name = args[2].as_ref().map(|a| a.to_string()).unwrap_or_default();
    // hyperref.sty:4835-4839: an empty category names the anchor by `name` alone.
    let anchor = if cat.is_empty() { name } else { format!("{cat}.{name}") };
    Ok(stored_map!("id" => clean_id(&anchor)))
  }, sizer => "#4", alias => "\\hyperdef");
  define_hyper_targets()?;

  // Raw class/package code pokes this hyperref internal directly to create a
  // named anchor and set `\@currentHref` (real hyperref: `\edef\@currentHref
  // {#1}` + a raised `\hyper@anchor`). l3doc.cls L1126 calls it for every
  // function-description block, so the entire l3doc-built manual family
  // errored `undefined \Hy@MakeCurrentHref` (8 TL doc bundles; Perl 0.8.8
  // shares the gap — it models `\@currentHref` nowhere either). LaTeXML
  // creates its own anchors, so keeping `\@currentHref` current is all the
  // internal needs to do here.
  DefMacro!("\\Hy@MakeCurrentHref{}", "\\edef\\@currentHref{#1}");
  // hyperref.sty:237-242: `\Hy@AtBeginDocument{code}` appends to a hook run
  // once after `\begin{document}` (`\AfterBeginDocument`, :248-251);
  // `\Hy@AtEndOfPackage` likewise at end of package. Documents poke them
  // directly (biblatex2bibitem-hyperref.tex:12 `\Hy@AtBeginDocument{\def
  // \@pdfborder{0 0 1}}`; Perl errors too).
  // Parameterless, as :237-242 (`\Hy@LocalAppendToMacro\Hy@AtBeginDocumentHook`): the code is the next macro's argument.
  DefMacro!("\\Hy@AtBeginDocument", "\\AtBeginDocument");
  DefMacro!("\\Hy@AtEndOfPackage", "\\AtEndOfPackage");

  // No `\footref` of its own: hyperref.sty:7288-7300 keeps the kernel's mark (latex.ltx:17702-17707), where Perl's
  // `Let('\footref','\ref')` (hyperref.sty.ltxml:275, "# ?") printed a bare reference (issue #1211).

  DefConditional!("\\ifHy@stoppedearly");
  DefConditional!("\\ifHy@typexml");
  DefConditional!("\\ifHy@activeanchor");
  DefConditional!("\\ifHy@backref");
  DefConditional!("\\ifHy@bookmarks");
  DefConditional!("\\ifHy@bookmarksnumbered");
  DefConditional!("\\ifHy@bookmarksopen");
  DefConditional!("\\ifHy@breaklinks");
  DefConditional!("\\ifHy@pdfcenterwindow");
  DefConditional!("\\ifHy@CJKbookmarks");
  DefConditional!("\\ifHy@colorlinks");
  DefConditional!("\\ifHy@destlabel");
  DefConditional!("\\ifHy@draft");
  Let!("\\Hy@finaltrue", "\\Hy@draftfalse");
  Let!("\\Hy@finalfalse", "\\Hy@drafttrue");
  DefConditional!("\\ifHy@pdfescapeform");
  DefConditional!("\\ifHy@hyperfigures");
  DefConditional!("\\ifHy@pdffitwindow");
  DefConditional!("\\ifHy@frenchlinks");
  DefConditional!("\\ifHy@hyperfootnotes");
  DefConditional!("\\ifHy@hyperindex");
  DefConditional!("\\ifHy@hypertexnames");
  DefConditional!("\\ifHy@implicit");
  DefConditional!("\\ifHy@linktocpage");
  DefConditional!("\\ifHy@localanchorname");
  DefConditional!("\\ifHy@pdfmenubar");
  DefConditional!("\\ifHy@naturalnames");
  DefConditional!("\\ifHy@nesting");
  DefConditional!("\\ifHy@pdfnewwindowset");
  DefConditional!("\\ifHy@pdfnewwindow");
  DefConditional!("\\ifHy@ocgcolorlinks");
  DefConditional!("\\ifHy@pageanchor");
  DefConditional!("\\ifHy@pdfpagelabels");
  DefConditional!("\\ifHy@pdfstring");
  DefConditional!("\\ifHy@plainpages");
  DefConditional!("\\ifHy@psize");
  DefConditional!("\\ifHy@raiselinks");
  DefConditional!("\\ifHy@seminarslides");
  DefConditional!("\\ifHy@setpagesize");
  DefConditional!("\\ifHy@texht");
  DefConditional!("\\ifHy@psdextra");
  DefConditional!("\\ifHy@pdftoolbar");
  DefConditional!("\\ifHy@unicode");
  DefConditional!("\\ifHy@pdfusetitle");
  DefConditional!("\\ifHy@verbose");
  Let!("\\Hy@debugtrue", "\\Hy@verbosetrue");
  Let!("\\Hy@debugfalse", "\\Hy@verbosefalse");
  DefConditional!("\\ifHy@pdfwindowui");
  DefConditional!("\\ifHy@pdfdisplaydoctitle");
  DefConditional!("\\ifHy@pdfa");
  TeX!(
    r"\Hy@backreffalse
\Hy@bookmarksnumberedfalse
\Hy@bookmarksopenfalse
\Hy@bookmarkstrue
\Hy@breaklinksfalse
\Hy@pdfcenterwindowfalse
\Hy@CJKbookmarksfalse
\Hy@destlabelfalse
\Hy@pdfescapeformfalse
\Hy@hyperfiguresfalse
\Hy@pdffitwindowfalse
\Hy@hyperfootnotestrue
\Hy@hyperindextrue
\Hy@hypertexnamestrue
\Hy@implicittrue
\Hy@linktocpagefalse
\Hy@localanchornamefalse
\Hy@pdfmenubartrue
\Hy@naturalnamesfalse
\Hy@nestingfalse
\Hy@pdfnewwindowsetfalse
\Hy@pdfnewwindowfalse
\Hy@pageanchortrue
\Hy@pdfpagelabelstrue
\Hy@pdfstringfalse
\Hy@plainpagesfalse
\Hy@raiselinksfalse
\Hy@setpagesizetrue
\Hy@texhtfalse
\Hy@psdextrafalse
\Hy@pdftoolbartrue
\Hy@typexmlfalse
\Hy@unicodetrue
"
  );
  DefMacro!("\\@bookmarksopenlevel", "\\maxdimen");
  define_autoref()?;

  // hyperref.sty:8183-8203 `\autopageref{label}` = `\hyperref[{label}]
  // {\HyRef@autopagerefname\pageref*{label}}` — "page <n>" with the
  // language's `\pageautorefname` (or `\pagename`). Absent in Perl's
  // hyperref.sty.ltxml (KPE #164; abntex2cite.tex:1367). `\pageref` is the
  // kernel's `\ref` alias, so the ref itself carries the link.
  RawTeX!(
    r"\def\HyRef@autopagerefname{\@ifundefined{pageautorefname}{\@ifundefined{pagename}{}{\pagename\nobreakspace}}{\pageautorefname\nobreakspace}}"
  );
  DefMacro!(
    "\\autopageref OptionalMatch:* Semiverbatim",
    "\\HyRef@autopagerefname\\pageref{#2}"
  );

  Let!("\\HyOrg@addtoreset", "\\@addtoreset");
  // hyperref.sty:7302 keeps the original `\maketitle` as `\HyOrg@maketitle` before wrapping it for its footnotes; a class
  // that undoes the wrapping relies on it: pittetd.cls `\AtBeginDocument{\let\maketitle\HyOrg@maketitle}` left
  // `\maketitle` undefined (1509.06375: 101 errors then Fatal; Perl's binding saves none either).
  Let!("\\HyOrg@maketitle", "\\maketitle");
  // hyperref.sty:6785-6808 keeps the class's `\appendix` before wrapping it; a class carrying hyperref's own wrapper
  // calls it (JASA.cls:1045-1050 `\def\appendix{\xdef\Hy@chapapp{\Hy@appendixstring}\HyOrg@appendix}`: 2111.09493,
  // 2201.08583, 2202.04150).
  RawTeX!(r"\@ifundefined{appendix}{}{\let\HyOrg@appendix\appendix}");
  // The kernel's own, whatever `\refstepcounter` is now, as hyperref.sty:6651 `\let\H@refstepcounter
  // \@kernel@refstepcounter`: our kernel's is `\lx@kernel@refstepcounter` (latex_constructs/sect08.rs; the dump's
  // `\@kernel@refstepcounter` is latex.ltx:14969's raw macro, which bypasses the binding's counter and ID handling).
  // Loaded again — a document's own `\usepackage{hyperref}` after the revtex classes' preload, revtex4_support_sty.rs
  // — `\H@refstepcounter` saved as `\refstepcounter` called itself, a PushbackLimit Fatal under cleveref (2207.13707).
  Let!("\\H@refstepcounter", "\\lx@kernel@refstepcounter");
  // hyperref.sty:6662-6673's `hyperref/fixcleveref` plug, for cleveref v0.21.4 and here any copy
  // (cleveref.sty:2044-2054 sets its label data only in `\H@refstepcounter`; OXIDIZED_DESIGN_DIVERGENCES #1100): the
  // update after the kernel's step (latex2e-first-aid-for-external-files.ltx:238-247), in cleveref's
  // `\refstepcounter@noarg` copy too (2403.15855). Defined once, before the hook below; needed only where cleveref took
  // its hyperref branch (cleveref.sty:2026-2036), as its own `\refstepcounter` sets the same data otherwise (cleveref
  // first: 1811.08194, 1909.08399). An undefined flag (cleveref v0.15.3, shipped unused in 1107.1648's source) installs
  // it: that version's hyperref branch needs it.
  RawTeX!(
    r"\ifdefined\lx@hyperref@fixcleveref\else\def\lx@hyperref@fixcleveref{\let\lx@hyperref@fixcleveref\relax
\ifx\refstepcounter@noarg\cref@old@refstepcounter\def\refstepcounter@noarg{\cref@old@refstepcounter}\fi
\let\lx@hyperref@cref@step\cref@old@refstepcounter
\def\cref@old@refstepcounter##1{\lx@hyperref@cref@step{##1}\cref@constructprefix{##1}{\cref@result}%
\@ifundefined{cref@##1@alias}{\def\@tempa{##1}}{\def\@tempa{\csname cref@##1@alias\endcsname}}%
\protected@edef\cref@currentlabel{[\@tempa][\arabic{##1}][\cref@result]\csname p@##1\endcsname\csname the##1\endcsname}}}\fi"
  );
  // hyperref.sty:6658-6714: a format from 2024-11-01 keeps the kernel's `\refstepcounter` (latex.ltx:14951-14968's
  // sockets), so a document's `\let\H@refstepcounter\refstepcounter` is no cycle (2609.30372); an older one dispatches
  // through `\H@refstepcounter`, as Perl never does (hyperref.sty.ltxml:385; OXIDIZED_DESIGN_DIVERGENCES #1100).
  RawTeX!(
    r"\@ifl@t@r\fmtversion{2024/11/01}{\AddToHook{package/cleveref/after}{\@ifpackagelater{cleveref}{2018/03/28}{}%
{\ifx\if@cref@hyperrefloaded\iffalse\else\lx@hyperref@fixcleveref\fi}}}{\def\refstepcounter#1{\H@refstepcounter{#1}}}"
  );

  // Blech...
  DefMacro!(
    T_CS!("\\@itemiautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\@itemiiautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\@itemiiiautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\@itemivautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\@itemvautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\@itemviautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\enumiautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\enumiiautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\enumiiiautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\enumivautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\@desciautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\@desciiautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\@desciiiautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\@descivautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\@descvautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );
  DefMacro!(
    T_CS!("\\@descviautorefname"),
    None,
    T_CS!("\\itemautorefname")
  );

  // Covered in LaTeX.pool, but non-ref character is ignored.
  // \ref*{label}
  // \pageref*{label}

  // \pdfstringdef{macroname}{texstring} — hyperref.sty:386/619 defines the
  // macro GLOBALLY (`\begingroup…\xdef#1`), so a definition made inside a
  // box survives: pdfcomment.sty:2566/2820-2833 runs `\pdfstringdef` in a
  // `\setbox\hbox{…}` and reads `\pc@pdfenc@author` afterwards (math
  // tooltips). Expanded as hyperref does (`\lx@pdfstringdef`, below), `\texorpdfstring`'s PDF branch
  // taken: accsupp.sty:319-325 `\edef`s the result, which met a robust `\BeginAccSupp` (2611.18145 looped).
  // Then only its characters are kept, as `\HyPsd@CheckCatcodes` keeps them (hyperref.sty:571-576, :1411-1527), an
  // active one as itself: babel's `"` shorthands typeset (`Gr"o"se` "Größe"), where hyperref encodes them.
  DefMacro!(
    "\\pdfstringdef{Token}{}",
    "\\lx@pdfstringdef#1{#2}\\lx@pdfstringdef@text#1"
  );
  DefPrimitive!("\\lx@pdfstringdef@text Token", sub[(cs)] {
    let string = pdf_string_tokens(&defined_tokens(&cs)?)?;
    def_macro(cs, None, string,
      Some(ExpandableOptions { scope: Some(Scope::Global), ..Default::default() }))?;
  });
  // hyperref.sty:790-798: `\pdfstringdefDisableCommands{…}` reads its argument with `@` a letter
  // and appends it to `\pdfstringdefPreHook` for bookmark strings; it is never typeset. Perl's
  // 0-argument no-op (hyperref.sty.ltxml:403) left the group to run in place: without
  // `\makeatletter`, `\let\cite\@gobble` typeset "gobble" (36 papers of the 3,003-paper A/B call it).
  RawTeX!(
    r"\def\pdfstringdefDisableCommands{\begingroup\makeatletter\lx@pdfstringdef@disable}
\long\def\lx@pdfstringdef@disable#1{\g@addto@macro\pdfstringdefPreHook{#1}\endgroup}"
  );
  define_pdfbookmarks()?;
  // Modern hyperref / pdfmanagement automatically loads bookmark.sty when bookmarks are enabled;
  // stub user-facing bookmark macros so documents relying on implicit loading (e.g. tagpdf/tagpdf)
  // or PDF outline metadata process without undefined macro errors.
  def_macro_noop("\\bookmark[]{}")?;
  def_macro_noop("\\bookmarksetup{}")?;
  def_macro_noop("\\bookmarksetupnext{}")?;
  def_macro_noop("\\bookmarkdefinestyle{}{}")?;
  def_macro_noop("\\bookmarkget{}")?;
  def_macro_noop("\\BookmarkAtEnd{}")?;
  // `\Hy@raisedlink`: with the anchor layer above (`define_hyper_anchors`).

  //======================================================================
  // 4.1 Replacement macros

  define_texorpdfstring()?;

  // Perl hyperref.sty.ltxml L413-416: guard against redefinition, then Let
  // the pdfstringdef hooks to sensible no-ops. The guard matters: dhucs /
  // kotexutf define `\pdfstringdefPreHook` before hyperref loads and
  // memhangul-ucs.sty:509 has already `\g@addto@macro`ed into it.
  if lookup_definition(&T_CS!("\\pdfstringdefPreHook"))?.is_none() {
    Let!("\\pdfstringdefPreHook", "\\@empty");
  }
  if lookup_definition(&T_CS!("\\pdfstringdefPostHook"))?.is_none() {
    Let!("\\pdfstringdefPostHook", "\\@gobble");
  }
  // hyperref.sty:6269 `\Hy@UseMaketitleInfos` (pdf title/author infos from
  // `\@title`/`\@author`); hypdoc.sty:80 appends to it with
  // `\g@addto@macro`, which requires the target to exist.
  DefMacro!("\\Hy@UseMaketitleInfos", "");
  DefMacro!("\\Hy@SaveLastskip", "");
  DefMacro!("\\Hy@RestoreLastskip", "");

  //======================================================================
  // 4.2 Utility macros
  // Perl L420-423: \hypercalcbp{dimen} — convert a dimension to its
  // value in big points (bp). Perl: Explode($dimen->valueOf / convertUnit('bp')).
  // In Rust, Dimension::value_of returns sp (scaled points); state::convert_unit("bp")
  // returns sp/bp. Their quotient is the bp value. Explode tokenizes the stringified
  // float into character tokens.
  // The argument is a `\dimexpr` expression (hyperref.sty:364-366
  // `\dimexpr(#1)\relax`), so `\hypercalcbp{\linewidth-2cm}` is one length —
  // a `{Dimension}` read `\linewidth` and put `-2cm` back in the input
  // (OXIDIZED_DESIGN #317).
  DefMacro!("\\hypercalcbp {}", sub[(expression)] {
    let mut tokens = vec![T_CS!("\\dimexpr"), T_OTHER!("(")];
    let expression: Tokens = expression;
    tokens.extend(expression.unlist());
    tokens.extend([T_OTHER!(")"), T_CS!("\\relax")]);
    let (dimen, _) = read_braced(Tokens::new(tokens), read_dimension)?;
    let sp = dimen.value_of() as f64;
    let bp = sp / convert_unit("bp");
    Ok(Tokens::new(Explode!(format!("{}", bp))))
  });

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // 5 Acrobat-specific behaviour

  // \Acrobatmenu{menuoption}{text}
  // These create buttons that activate Acrobat Reader or Exchange actions.
  // It's doubtful that they have meaningful analogs in our context?
  DefMacro!("\\Acrobatmenu{}{}", "[#1 Button: #2]");

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // 6 PDF and HTML forms
  // hmm... we might actually want to do this?
  // But, we need schema support!

  //----------------------------------------------------------------------
  // Fields:
  // hycolor.sty internals raw packages poke (pdfcomment): color-spec
  // converters for PDF annotation keys — 4-arg absorbers (hycolor.sty
  // L332/L405 \HyColor@XZeroOneThreeFour + its \HyColor@Field* aliases).
  // hycolor.sty:332 DEFINES its second argument (the normalized PDF color
  // spec) — pdfcomment.sty:2815-2817 then reads `\pc@hyenc@color`; a pure
  // absorber left it undefined.
  DefMacro!("\\HyColor@XZeroOneThreeFour{}{Token}{}{}", "\\def#2{#1}");
  def_macro_noop("\\HyColor@FieldColor{}{}{}{}")?;
  def_macro_noop("\\HyColor@FieldBColor{}{}{}{}")?;
  def_macro_noop("\\HyColor@HyperrefColor{}{}{}{}")?;
  // {Form} — hyperref's PDF-form wrapper environment (one per document);
  // fields inside render via the \TextField family below. Transparent.
  DefEnvironment!("{Form}[]", "#body");
  // \TextField[parameters]{label}
  // \CheckBox[parameters]{label}
  // \ChoiceMenu[parameters]{label}{choices}
  // \PushButton[parameters]{label}
  // \Submit[parameters]{label}
  // \Reset[parameters]{label}
  //----------------------------------------------------------------------
  // Layout:
  //  typically:  "#1 #2"
  // \LayoutTextField{label}{field}
  // \LayoutChoiceField{label}{field}
  // \LayoutCheckField{label}{field}
  //----------------------------------------------------------------------
  // What to show
  // \MakeRadioField{width}{height}
  // \MakeCheckField{width}{height}
  // \MakeChoiceField{width}{height}
  // \MakeButtonField{text}
  // Perl hyperref.sty.ltxml L442-451 leaves the whole family as comments
  // (shared gap). Render fields as readable placeholders: the label plus a
  // blank rule / checkbox glyph — our XML has no form model, but the text
  // must not error (hyperbar example: 60 errs from \TextField and the
  // \Fld@ dimens its options machinery pokes).
  DefMacro!("\\TextField[]{}", "#2~\\rule{6em}{0.4pt}");
  DefMacro!("\\CheckBox[]{}", "[~]~#2");
  DefMacro!("\\ChoiceMenu[]{}{}", "#2:~#3");
  DefMacro!("\\PushButton[]{}", "[#2]");
  DefMacro!("\\Submit[]{}", "[#2]");
  DefMacro!("\\Reset[]{}", "[#2]");
  DefMacro!("\\LayoutTextField{}{}", "#1~#2");
  DefMacro!("\\LayoutChoiceField{}{}", "#1~#2");
  DefMacro!("\\LayoutCheckField{}{}", "#1~#2");
  DefRegister!("\\Fld@charsize", Dimension!("10pt"));
  // The `Field` keyval family real hyperref declares for the form-field
  // options (hpdftex.def \define@key{Field}{…} block) — declare them as
  // value-absorbing no-ops so raw styles' \kvsetkeys{Field}{…} passes.
  // Driver-level internals raw form code pokes when it takes over field
  // rendering (hpdftex.def surface) — inert stubs. RULE: a stub carries the
  // ARITY of its hpdftex.def / hyperref.sty definition (they emit only
  // PDF-dictionary fragments, so a no-op of the right arity is faithful);
  // one argument too many swallows the token after the call — a 1-arg
  // `\HyField@AddToFields` ate hyperbar.sty:175's closing `\endgroup`, so
  // `\end{Form}` met an open group ("Attempt to end mode restricted_
  // horizontal", hyperbar/example; Perl defines none of these). Arities:
  // `\PDFForm@Name` hpdftex.def:1289 (0), `\HyField@FlagsAnnot` hyperref.sty:
  // 5427 (1), `\HyField@FlagsText` :5488 (0), `\HyField@FlagsCheckBox` :5459
  // (0), `\HyField@FlagsChoice` :5520 (0), `\HyField@FlagsPushButton` :5445
  // (0), `\HyField@FlagsSubmit` :5393 (0), `\HyField@FlagsRadioButton` :5472
  // (0), `\HyField@AddToFields` hpdftex.def:837 (0), `\HyField@UseFlag`
  // :5257 / `\HyField@SetFlag` :5267 / `\HyField@PrintFlags` :5275 (2),
  // `\PDFForm@{Check,Push,List,Radio,Text,Submit,Reset}` hpdftex.def:1373-
  // 1575 (0). Guard: `perfect_kernel_batch56::hyperref_form_internals_keep_driver_arity`.
  def_macro_noop("\\PDFForm@Name")?;
  def_macro_noop("\\HyField@FlagsAnnot{}")?;
  def_macro_noop("\\HyField@FlagsText")?;
  def_macro_noop("\\HyField@FlagsCheckBox")?;
  def_macro_noop("\\HyField@FlagsChoice")?;
  def_macro_noop("\\HyField@FlagsPushButton")?;
  def_macro_noop("\\HyField@FlagsSubmit")?;
  def_macro_noop("\\HyField@FlagsRadioButton")?;
  def_macro_noop("\\HyField@AddToFields")?;
  def_macro_noop("\\HyField@UseFlag{}{}")?;
  def_macro_noop("\\HyField@SetFlag{}{}")?;
  def_macro_noop("\\HyField@PrintFlags{}{}")?;
  for name in ["Check", "Push", "List", "Radio", "Text", "Submit", "Reset"] {
    def_macro_noop(&s!("\\PDFForm@{name}"))?;
  }
  def_macro_identity("\\Hy@escapeform{}")?;
  def_macro_noop("\\HyAnn@AbsPageLabel")?;
  def_macro_noop("\\Fld@pageobjref")?;
  def_macro_identity("\\Hy@escapestring{}")?;
  DefConditional!("\\ifFld@hidden");
  DefConditional!("\\ifFld@multiline");
  DefConditional!("\\ifFld@readonly");
  DefConditional!("\\ifFld@checked");
  DefConditional!("\\ifFld@comb");
  // Real hyperref's Field keys store into `\Fld@<key>` macros the field
  // renderers read back (`\ifnum\Fld@rotation=90`, …). Define each key as
  // exactly that, with `[true]` valueless default, plus the numeric
  // defaults hyperref initializes.
  for field_key in [
    "readonly",
    "noexport",
    "multiline",
    "password",
    "radio",
    "hidden",
    "format",
    "validate",
    "calculate",
    "keystroke",
    "onfocus",
    "onblur",
    "onclick",
    "name",
    "width",
    "height",
    "maxlen",
    "menulength",
    "combo",
    "popdown",
    "radiosymbol",
    "bordercolor",
    "backgroundcolor",
    "bordersep",
    "borderwidth",
    "color",
    "value",
    "default",
    "align",
    "accesskey",
    "tabkey",
    "rotation",
    "checkboxsymbol",
    "checked",
    "disabled",
    "altname",
    "mappingname",
    "donotspellcheck",
    "donotscroll",
    "comb",
    "print",
    "export",
  ] {
    digest(TokenizeInternal!(TeXString::assembled(format!(
      "\\define@key{{Field}}{{{field_key}}}[true]{{\\def\\Fld@{field_key}{{#1}}}}"
    ))))?;
  }
  digest(TokenizeInternal!(TeXString::assembled(
    "\\def\\Fld@rotation{0}\\def\\Fld@maxlen{0}\\def\\Fld@menulength{4}\\def\\Fld@align{0}\\def\\Fld@borderwidth{1}\\def\\Fld@flags{}\\def\\Fld@color{}\\def\\Fld@borderstyle{S}\\def\\Fld@bordercolor{}\\def\\Fld@bordersep{1}\\def\\Fld@backgroundcolor{}\\def\\Fld@annotflags{}\\def\\Fld@annotnames{}\\def\\Fld@bcolor{}\\def\\Fld@additionalactions{}"
      .to_string()
  )))?;

  //======================================================================
  // 6.1 Forms environment parameters
  //   action   URL
  //   encoding name
  //   method   name (post|get)
  //======================================================================
  // 6.2 Forms optional parameters
  //  [a bunch] colors, events, etc; See the doc when we actually support.

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // hyperref uses KeyVals for options!
  // until we come up with a nice, clean formal scheme, just hack through...

  // Process hyperref package options (keyval-style)
  // hyperref.sty:2762-2810 and :4587-4589: the `backref` (`section`, `slide`, `page`, `none`/`false`; bare =
  // `section`) and `pagebackref` (`true`/`false`; bare = `true`) options load backref with its `hyperref` or
  // `hyperpageref` option once the options are read (witness 1809.07574, `[pagebackref]{hyperref}` and then
  // `\backrefparscanfalse` in the bibliography). The last of the two options given wins, as `\Hy@backref` does.
  let mut backref_option: Option<&str> = None;
  if let Some(Stored::VecDequeStored(vdq)) = lookup_value("opt@hyperref.sty") {
    for entry in vdq {
      // Each entry is Stored::Strings from PassOptionsToPackage/\usepackage
      let opt_strs: Vec<String> = match entry {
        Stored::Strings(syms) => syms.iter().map(|s| to_string(*s)).collect(),
        Stored::String(sym) => vec![to_string(sym)],
        other => vec![other.to_string()],
      };
      for option in &opt_strs {
        let (name, given) = match option.find('=') {
          Some(eq_pos) => (
            option[..eq_pos].trim(),
            Some(option[eq_pos + 1..].trim().to_lowercase()),
          ),
          None => (option.trim(), None),
        };
        if name == "backref" {
          backref_option = match given.as_deref().unwrap_or("section") {
            "" | "section" | "slide" => Some("hyperref"),
            "page" => Some("hyperpageref"),
            "none" | "false" => None,
            _ => backref_option,
          };
        } else if name == "pagebackref" {
          backref_option = match given.as_deref().unwrap_or("true") {
            "" | "true" => Some("hyperpageref"),
            "false" => None,
            _ => backref_option,
          };
        }
        if option == "colorlinks" {
          RequirePackage!("color");
        } else if option == "psdextra" || option == "psdextra=true" {
          TeX!(r"\lx@hyperref@psdextra");
        } else if let Some(eq_pos) = option.find('=') {
          let key = option[..eq_pos].trim();
          let mut value = option[eq_pos + 1..].trim();
          // `\usepackage[pdftitle={Test Hyperref Metadata}]{hyperref}`
          // (hypertest.tex:5): the `opt@hyperref.sty` entry keeps the
          // option text verbatim, as LaTeX's `\@classoptionslist` does, so
          // the braces reach us. Perl digests `\usepackage`'s option arg
          // (latex_constructs.pool.ltxml:793 DefConstructor digests
          // `OptionalSemiverbatim`; ToString of the boxes drops the group
          // braces) and its regex then sees `pdftitle=Test Hyperref
          // Metadata`. keyval strips exactly one outer brace level
          // (keyval.sty `\KV@@sp@def`), which is what pdflatex hands
          // hyperref's kvoptions key handler.
          if value.len() >= 2 && value.starts_with('{') && value.ends_with('}') {
            value = value[1..value.len() - 1].trim();
          }
          // an information string is `\pdfstringdef`'d as `\hypersetup` records it (hyperref.sty:3543-3600):
          // `pdftitle={On the \$q\$}`, whose option text holds `\protect\$`, is "On the $q$"
          let recorded = if matches!(
            key,
            "pdftitle" | "pdfauthor" | "pdfsubject" | "pdfkeywords" | "pdfcopyright"
          ) {
            pdf_string(mouth::tokenize(TeXString::assembled(value.to_string())))?
          } else {
            value.to_string()
          };
          assign_mapping("Hyperref_options", key, Some(recorded));
          if key == "baseurl" {
            AssignValue!("BASE_URL" => value.to_string());
          }
          // Perl hyperref.sty.ltxml L114-115: `if ($key eq 'colorlinks' and
          // ToString($value) eq 'true') { RequirePackage('color'); }`. Earlier
          // Rust port handled the bare `colorlinks` form but missed the
          // `colorlinks=true` keyval — papers passing the option as
          // `\usepackage[colorlinks=true]{hyperref}` had \textcolor undefined.
          // Witness: 0902.2912.
          if key == "colorlinks" && (value == "true" || value.is_empty()) {
            RequirePackage!("color");
          }
        }
      }
    }
  }

  // hyperref.sty:2775-2804 `\Hy@backreftrue` with the option, so `\ifHy@backref` is true while backref is loaded.
  // backref's back-reference lists are generated navigation, not author content, and Perl ignores the option
  // silently (KNOWN_PERL_ERRORS #619): loaded through hyperref's option, the backref stub reports itself as an Info,
  // not the Warning a direct `\usepackage{backref}` gives (OXIDIZED_DESIGN_DIVERGENCES #547; witness 2203.07162).
  if let Some(option) = backref_option {
    TeX!(r"\Hy@backreftrue");
    AssignValue!("BACKREF_LOADED_BY_HYPERREF" => true);
    RequirePackage!("backref", options => vec![option.to_string()]);
  }

  TeX!(
    r#"
% hyperref.sty:3106-3120 \HyLang@addto: babel-language hooks; classes call it
% (unbtex; class census 2026-09-24).
\def\HyLang@addto#1#2{#2\@temptokena{#2}\ifx#1\relax\let#1\@empty\fi
  \ifx#1\@undefined\edef#1{\the\@temptokena}\else\toks@\expandafter{#1}\edef#1{\the\toks@\the\@temptokena}\fi
  \@temptokena{}\toks@\@temptokena}
\def\HyLang@afrikaans{%
  \def\equationautorefname{Vergelyking}%
  \def\footnoteautorefname{Voetnota}%
  \def\itemautorefname{Item}%
  \def\figureautorefname{Figuur}%
  \def\tableautorefname{Tabel}%
  \def\partautorefname{Deel}%
  \def\appendixautorefname{Bylae}%
  \def\chapterautorefname{Hoofstuk}%
  \def\sectionautorefname{Afdeling}%
  \def\subsectionautorefname{Subafdeling}%
  \def\subsubsectionautorefname{Subsubafdeling}%
  \def\paragraphautorefname{Paragraaf}%
  \def\subparagraphautorefname{Subparagraaf}%
  \def\FancyVerbLineautorefname{Lyn}%
  \def\theoremautorefname{Teorema}%
  \def\pageautorefname{Bladsy}%
}
\def\HyLang@english{%
  \def\equationautorefname{Equation}%
  \def\footnoteautorefname{footnote}%
  \def\itemautorefname{item}%
  \def\figureautorefname{Figure}%
  \def\tableautorefname{Table}%
  \def\partautorefname{Part}%
  \def\appendixautorefname{Appendix}%
  \def\chapterautorefname{chapter}%
  \def\sectionautorefname{section}%
  \def\subsectionautorefname{subsection}%
  \def\subsubsectionautorefname{subsubsection}%
  \def\paragraphautorefname{paragraph}%
  \def\subparagraphautorefname{subparagraph}%
  \def\FancyVerbLineautorefname{line}%
  \def\theoremautorefname{Theorem}%
  \def\pageautorefname{page}%
}
\def\HyLang@french{%
  \def\equationautorefname{\'equation}%
  \def\footnoteautorefname{note}%
  \def\itemautorefname{item}%
  \def\figureautorefname{figure}%
  \def\tableautorefname{tableau}%
  \def\partautorefname{partie}%
  \def\appendixautorefname{annexe}%
  \def\chapterautorefname{chapitre}%
  \def\sectionautorefname{section}%
  \def\subsectionautorefname{sous-section}%
  \def\subsubsectionautorefname{sous-sous-section}%
  \def\paragraphautorefname{paragraphe}%
  \def\subparagraphautorefname{sous-paragraphe}%
  \def\FancyVerbLineautorefname{ligne}%
  \def\theoremautorefname{th\'eor\`eme}%
  \def\pageautorefname{page}%
}
\def\HyLang@german{%
  \def\equationautorefname{Gleichung}%
  \def\footnoteautorefname{Fu\ss note}%
  \def\itemautorefname{Punkt}%
  \def\figureautorefname{Abbildung}%
  \def\tableautorefname{Tabelle}%
  \def\partautorefname{Teil}%
  \def\appendixautorefname{Anhang}%
  \def\chapterautorefname{Kapitel}%
  \def\sectionautorefname{Abschnitt}%
  \def\subsectionautorefname{Unterabschnitt}%
  \def\subsubsectionautorefname{Unterunterabschnitt}%
  \def\paragraphautorefname{Absatz}%
  \def\subparagraphautorefname{Unterabsatz}%
  \def\FancyVerbLineautorefname{Zeile}%
  \def\theoremautorefname{Theorem}%
  \def\pageautorefname{Seite}%
}
\def\HyLang@italian{%
  \def\equationautorefname{Equazione}%
  \def\footnoteautorefname{nota}%
  \def\itemautorefname{punto}%
  \def\figureautorefname{Figura}%
  \def\tableautorefname{Tabella}%
  \def\partautorefname{Parte}%
  \def\appendixautorefname{Appendice}%
  \def\chapterautorefname{Capitolo}%
  \def\sectionautorefname{sezione}%
  \def\subsectionautorefname{sottosezione}%
  \def\subsubsectionautorefname{sottosottosezione}%
  \def\paragraphautorefname{paragrafo}%
  \def\subparagraphautorefname{sottoparagrafo}%
  \def\FancyVerbLineautorefname{linea}%
  \def\theoremautorefname{Teorema}%
  \def\pageautorefname{Pag.\@}%
}
\def\HyLang@magyar{%
  \def\equationautorefname{Egyenlet}%
  \def\footnoteautorefname{l\'abjegyzet}%
  \def\itemautorefname{Elem}%
  \def\figureautorefname{\'Abra}%
  \def\tableautorefname{T\'abl\'azat}%
  \def\partautorefname{R\'esz}%
  \def\appendixautorefname{F\"uggel\'ek}%
  \def\chapterautorefname{fejezet}%
  \def\sectionautorefname{szakasz}%
  \def\subsectionautorefname{alszakasz}%
  \def\subsubsectionautorefname{alalszakasz}%
  \def\paragraphautorefname{bekezd\'es}%
  \def\subparagraphautorefname{albekezd\'es}%
  \def\FancyVerbLineautorefname{sor}%
  \def\theoremautorefname{T\'etel}%
  \def\pageautorefname{oldal}%
}
\def\HyLang@portuges{%
  \def\equationautorefname{Equa\c c\~ao}%
  \def\footnoteautorefname{Nota de rodap\'e}%
  \def\itemautorefname{Item}%
  \def\figureautorefname{Figura}%
  \def\tableautorefname{Tabela}%
  \def\partautorefname{Parte}%
  \def\appendixautorefname{Ap\^endice}%
  \def\chapterautorefname{Cap\'itulo}%
  \def\sectionautorefname{Se\c c\~ao}%
  \def\subsectionautorefname{Subse\c c\~ao}%
  \def\subsubsectionautorefname{Subsubse\c c\~ao}%
  \def\paragraphautorefname{par\'agrafo}%
  \def\subparagraphautorefname{subpar\'agrafo}%
  \def\FancyVerbLineautorefname{linha}%
  \def\theoremautorefname{Teorema}%
  \def\pageautorefname{P\'agina}%
}
\def\HyLang@russian{%
  \def\equationautorefname{\cyr\cyrv\cyrery\cyrr.}%
  \def\footnoteautorefname{%
    \cyr\cyrp\cyro\cyrd\cyrs\cyrt\cyrr.\ \cyrp\cyrr\cyri\cyrm.%
  }%
  \def\itemautorefname{\cyr\cyrp.}%
  \def\figureautorefname{\cyr\cyrr\cyri\cyrs.}%
  \def\tableautorefname{\cyr\cyrt\cyra\cyrb\cyrl.}%
  \def\partautorefname{\cyr\cyrch.}%
  \def\chapterautorefname{\cyr\cyrg\cyrl.}%
  \def\sectionautorefname{\cyr\cyrr\cyra\cyrz\cyrd.}%
  \def\appendixautorefname{\cyr\cyrp\cyrr\cyri\cyrl.}%
  \def\subsectionautorefname{\cyr\cyrr\cyra\cyrz\cyrd.}%
  \def\subsubsectionautorefname{\cyr\cyrr\cyra\cyrz\cyrd.}%
  \def\paragraphautorefname{\cyr\cyrp.}%
  \def\subparagraphautorefname{\cyr\cyrp.}%
  \def\FancyVerbLineautorefname{\cyr\cyrs\cyrt\cyrr.}%
  \def\theoremautorefname{\cyr\cyrt\cyre\cyro\cyrr.}%
  \def\pageautorefname{\cyr\cyrs.}%
}
\def\HyLang@spanish{%
  \def\equationautorefname{Ecuaci\'on}%
  \def\footnoteautorefname{Nota a pie de p\'agina}%
  \def\itemautorefname{Elemento}%
  \def\figureautorefname{Figura}%
  \def\tableautorefname{Tabla}%
  \def\partautorefname{Parte}%
  \def\appendixautorefname{Ap\'endice}%
  \def\chapterautorefname{Cap\'itulo}%
  \def\sectionautorefname{Secci\'on}%
  \def\subsectionautorefname{Subsecci\'on}%
  \def\subsubsectionautorefname{Subsubsecci\'on}%
  \def\paragraphautorefname{P\'arrafo}%
  \def\subparagraphautorefname{Subp\'arrafo}%
  \def\FancyVerbLineautorefname{L\'inea}%
  \def\theoremautorefname{Teorema}%
  \def\pageautorefname{P\'agina}%
}
\def\HyLang@catalan{%
\def\equationautorefname{Equaci\'o}%
\def\footnoteautorefname{Nota al peu de p\`agina}%
\def\itemautorefname{Element}%
\def\figureautorefname{Figura}%
\def\tableautorefname{Taula}%
\def\partautorefname{Part}%
\def\appendixautorefname{Ap\`endix}%
\def\chapterautorefname{Cap\'itol}%
\def\sectionautorefname{Secci\'o}%
\def\subsectionautorefname{Subsecci\'o}%
\def\subsubsectionautorefname{Subsubsecci\'o}%
\def\paragraphautorefname{Par\`agraf}%
\def\subparagraphautorefname{Subpar\`agraf}%
\def\FancyVerbLineautorefname{L\'inia}%
\def\theoremautorefname{Teorema}%
\def\pageautorefname{P\`agina}%
}
\def\HyLang@vietnamese{%
  \def\equationautorefname{Ph\uhorn{}\ohorn{}ng tr\`inh}%
  \def\footnoteautorefname{Ch\'u th\'ich}%
  \def\itemautorefname{m\d{u}c}%
  \def\figureautorefname{H\`inh}%
  \def\tableautorefname{B\h{a}ng}%
  \def\partautorefname{Ph\`\acircumflex{}n}%
  \def\appendixautorefname{Ph\d{u} l\d{u}c}%
  \def\chapterautorefname{ch\uhorn{}\ohorn{}ng}%
  \def\sectionautorefname{m\d{u}c}%
  \def\subsectionautorefname{m\d{u}c}%
  \def\subsubsectionautorefname{m\d{u}c}%
  \def\paragraphautorefname{\dj{}o\d{a}n}%
  \def\subparagraphautorefname{\dj{}o\d{a}n}%
  \def\FancyVerbLineautorefname{d\`ong}%
  \def\theoremautorefname{\DJ{}\d{i}nh l\'y}%
  \def\pageautorefname{Trang}%
}
% hyperref.sty:3016-3105, the languages the blocks above lack.
\def\HyLang@greek{%
    \def\equationautorefname{\textEpsilon\textxi\acctonos\textiota\textsigma\textomega\textsigma\texteta}%
    \def\footnoteautorefname{\textupsilon\textpi\textomicron\textsigma\texteta\textmu\textepsilon\acctonos\textiota\textomega\textsigma\texteta}%
    \def\itemautorefname{\textalpha\textnu\texttau\textiota\textkappa\textepsilon\acctonos\textiota\textmu\textepsilon\textnu\textomicron}%
    \def\figureautorefname{\textSigma\textchi\acctonos\texteta\textmu\textalpha}%
    \def\tableautorefname{\textPi\acctonos\textiota\textnu\textalpha\textkappa\textalpha}%
    \def\partautorefname{\textMu\acctonos\textepsilon\textrho\textomicron\textvarsigma}%
    \def\appendixautorefname{\textPi\textalpha\textrho\acctonos\textalpha\textrho\texttau\texteta\textmu\textalpha}%
    \def\chapterautorefname{\textkappa\textepsilon\textphi\acctonos\textalpha\textlambda\textalpha\textiota\textomicron}%
    \def\sectionautorefname{\textepsilon\textnu\acctonos\textomicron\texttau\texteta\texttau\textalpha}%
    \def\subsectionautorefname{\textupsilon\textpi\textomicron\textepsilon\textnu\acctonos\textomicron\texttau\texteta\texttau\textalpha}%
    \def\subsubsectionautorefname{\textupsilon\textpi\textomicron-\textupsilon\textpi\textomicron\textepsilon\textnu\acctonos\textomicron\texttau\texteta\texttau\textalpha}%
    \def\paragraphautorefname{\textpi\textalpha\textrho\acctonos\textalpha\textgamma\textrho\textalpha\textphi\textomicron\textvarsigma}%
    \def\subparagraphautorefname{\textupsilon\textpi\textomicron\textpi\textalpha\textrho\acctonos\textalpha\textgamma\textrho\textalpha\textphi\textomicron\textvarsigma}%
    \def\FancyVerbLineautorefname{\textgamma\textrho\textalpha\textmu\textmu\acctonos\texteta}%
    \def\theoremautorefname{\textTheta\textepsilon\acctonos\textomega\textrho\texteta\textmu\textalpha}%
    \def\pageautorefname{\textsigma\textepsilon\textlambda\acctonos\textiota\textdelta\textalpha}%
}
\def\HyLang@dutch{%
    \def\equationautorefname{Vergelijking}%
    \def\footnoteautorefname{voetnoot}%
    \def\itemautorefname{punt}%
    \def\figureautorefname{Figuur}%
    \def\tableautorefname{Tabel}%
    \def\partautorefname{Deel}%
    \def\appendixautorefname{Bijlage}%
    \def\chapterautorefname{hoofdstuk}%
    \def\sectionautorefname{paragraaf}%
    \def\subsectionautorefname{deelparagraaf}%
    \def\subsubsectionautorefname{deel-deelparagraaf}%
    \def\paragraphautorefname{alinea}%
    \def\subparagraphautorefname{deelalinea}%
    \def\FancyVerbLineautorefname{regel}%
    \def\theoremautorefname{Stelling}%
    \def\pageautorefname{pagina}%
}
\def\HyLang@norsk{%
    \def\equationautorefname{Ligning}%
    \def\footnoteautorefname{fotnote}%
    \def\itemautorefname{element}%
    \def\figureautorefname{Figur}%
    \def\tableautorefname{Tabell}%
    \def\partautorefname{Del}%
    \def\appendixautorefname{Tillegg}%
    \def\chapterautorefname{kapittel}%
    \def\sectionautorefname{seksjon}%
    \def\subsectionautorefname{underseksjon}%
    \def\subsubsectionautorefname{under-underseksjon}%
    \def\paragraphautorefname{avsnitt}%
    \def\subparagraphautorefname{underavsnitt}%
    \def\FancyVerbLineautorefname{Linje}%
    \def\theoremautorefname{Teorem}%
    \def\pageautorefname{side}%
}
\def\HyLang@danish{%
  \def\equationautorefname{Ligning}%
  \def\footnoteautorefname{fodnote}%
  \def\itemautorefname{element}%
  \def\figureautorefname{Figur}%
  \def\tableautorefname{Tabel}%
  \def\partautorefname{Del}%
  \def\appendixautorefname{Bilag}%
  \def\chapterautorefname{kapitel}%
  \def\sectionautorefname{sektion}%
  \def\subsectionautorefname{under-sektion}%
  \def\subsubsectionautorefname{under-under-sektion}%
  \def\paragraphautorefname{afsnit}%
  \def\subparagraphautorefname{underafsnit}%
  \def\FancyVerbLineautorefname{linje}%
  \def\theoremautorefname{Teorem}%
  \def\pageautorefname{side}%
}
\def\HyLang@swedish{%
  \def\equationautorefname{Ekvation}%
  \def\footnoteautorefname{fotnot}%
  \def\itemautorefname{punkt}%
  \def\figureautorefname{Figur}%
  \def\tableautorefname{Tabell}%
  \def\partautorefname{Del}%
  \def\appendixautorefname{Bilaga}%
  \def\chapterautorefname{kapitel}%
  \def\sectionautorefname{avsnitt}%
  \def\subsectionautorefname{underavsnitt}%
  \def\subsubsectionautorefname{under-underavsnitt}%
  \def\paragraphautorefname{paragraf}%
  \def\subparagraphautorefname{underparagraf}%
  \def\FancyVerbLineautorefname{linje}%
  \def\theoremautorefname{Teorem}%
  \def\pageautorefname{sida}%
}
% hyperref.sty:3120-3180: a babel language present at load gets its names through `\extras<lang>`, which babel
% runs at `\begin{document}` and at every `\selectlanguage` (babel.sty:1149-1157); the others become `Hyp` keys, which
% the option loop above does not set yet (RED singletons/hyperref_language_option_names).
\def\HyLang@DeclareLang#1#2#3{%
  \ifcsname extras#1\endcsname
    \expandafter\HyLang@addto
        \csname extras#1\expandafter\endcsname
        \csname HyLang@#2\endcsname
    \begingroup
      \edef\x{\endgroup
        #3%
      }%
    \x
    \@namedef{HyLang@#1@done}{}%
  \fi
  \begingroup
    \edef\x##1##2{%
      \noexpand\ifx##2\relax
        \errmessage{No definitions for language #2' found!}%
      \noexpand\fi
      \endgroup
      \noexpand\define@key{Hyp}{#1}[]{%
        \noexpand\@ifundefined{HyLang@#1@done}{%
          \noexpand\HyLang@addto{\noexpand##1}{\noexpand##2}%
          #3%
          \noexpand\@namedef{HyLang@#1@done}{}%
        }{}%
      }%
    }%
  \expandafter\x\csname extras#1\expandafter\endcsname
                \csname HyLang@#2\endcsname
}
\HyLang@DeclareLang{english}{english}{}
\HyLang@DeclareLang{UKenglish}{english}{}
\HyLang@DeclareLang{british}{english}{}
\HyLang@DeclareLang{USenglish}{english}{}
\HyLang@DeclareLang{american}{english}{}
\HyLang@DeclareLang{german}{german}{}
\HyLang@DeclareLang{austrian}{german}{}
\HyLang@DeclareLang{ngerman}{german}{}
\HyLang@DeclareLang{naustrian}{german}{}
\HyLang@DeclareLang{nswissgerman}{german}{}
\HyLang@DeclareLang{swissgerman}{german}{}
\HyLang@DeclareLang{russian}{russian}{\noexpand\hypersetup{unicode}}
\HyLang@DeclareLang{brazil}{portuges}{}
\HyLang@DeclareLang{brazilian}{portuges}{}
\HyLang@DeclareLang{portuguese}{portuges}{}
\HyLang@DeclareLang{spanish}{spanish}{}
\HyLang@DeclareLang{catalan}{catalan}{}
\HyLang@DeclareLang{afrikaans}{afrikaans}{}
\HyLang@DeclareLang{french}{french}{}
\HyLang@DeclareLang{frenchb}{french}{}
\HyLang@DeclareLang{francais}{french}{}
\HyLang@DeclareLang{acadian}{french}{}
\HyLang@DeclareLang{canadien}{french}{}
\HyLang@DeclareLang{italian}{italian}{}
\HyLang@DeclareLang{magyar}{magyar}{}
\HyLang@DeclareLang{hungarian}{magyar}{}
\HyLang@DeclareLang{greek}{greek}{}
\HyLang@DeclareLang{dutch}{dutch}{}
\HyLang@DeclareLang{norsk}{norsk}{}
\HyLang@DeclareLang{norwegian}{norsk}{}
\HyLang@DeclareLang{danish}{danish}{}
\HyLang@DeclareLang{swedish}{swedish}{}
"#
  );
  define_autoref_names()?;

  // hyperref.sty:6147-6177 \NoHyper/\endNoHyper temporarily disables
  // hyperlinking. In our XML output it's a no-op group. The macros
  // themselves too: asmeconf.cls:2033/2045 writes `\NoHyper\footnotemark[#1]
  // \endNoHyper` directly, which left both undefined (asmeconf-template).
  // Witness 2406.02150.
  DefMacro!(T_CS!("\\begin{NoHyper}"), None, "");
  DefMacro!(T_CS!("\\end{NoHyper}"), None, "");
  DefMacro!("\\NoHyper", "");
  DefMacro!("\\endNoHyper", "");

  // hyperref \let\ltx@label\label when loaded. Make available as
  // alias for downstream packages (smartref, nccmath) that check.
  // Witness 2406.01269.
  Let!("\\ltx@label", "\\label");
  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // hyperref.sty:229-230 — the `\AfterBeginDocument` fallback when no
  // scrlfile/KOMA defined it (iodhbwm under skdoc).
  RawTeX!(r"\@ifundefined{AfterBeginDocument}{\def\AfterBeginDocument{\AtBeginDocument}}{}");
  // hyperref.sty:2172-2189 — the document-properties store (unless the kernel
  // provides `\AddToDocumentProperties`). tudapub.cls:993-999 copies
  // `\g__hyp_documentproperties_prop` into `\l_tmpa_prop` to test for a
  // `pdftitle`; left undefined, the copy made `\l_tmpa_prop` undefined too
  // (DEMO-TUDaReport, once 56he replayed its `\maketitle[1][1]`).
  // The store is ltcmd and expl3, which the kernel dump always has; on the no-dump branch (no dump,
  // or no TeX tree to build one) neither is loaded, and the block raised 4 undefined-macro Errors, or
  // 32 with no expl3 to read `\ExplSyntaxOn`. Perl's binding has no store at all.
  if IsDefined!(&T_CS!("\\NewDocumentCommand")) {
    RawTeX!(
      r"\ExplSyntaxOn
\@ifundefined{AddToDocumentProperties}
  {
   \prop_new:N \g__hyp_documentproperties_prop
   \NewDocumentCommand\AddToDocumentProperties{O{\@currname}mm}
    {
      \exp_args:NNx
      \prop_gput:Nnn \g__hyp_documentproperties_prop
        {
          \tl_if_blank:eTF {#1}{top-level/}{#1/} #2
        }
        { #3}
    }
   \NewExpandableDocumentCommand\GetDocumentProperties{m}
     {
       \prop_item:Nn \g__hyp_documentproperties_prop {#1}
     }
  }{}
\ExplSyntaxOff"
    );
  }
});

/// hyperref's DVI-mode driver options and the driver file each selects (hyperref.sty:2578-2718: `nativepdf`,
/// `pdfmark`, `ps2pdf` are `hdvips`; `dvipdfm` is `hdvipdfm`). The PDF-mode and engine options (`pdftex`, `luatex`,
/// `xetex`, `vtex`, `hitex`) are absent: in DVI mode they select no driver (an Error in hyperref, which we do not raise)
/// and leave the default.
const HYPERREF_DVI_DRIVER_OPTIONS: [(&str, &str); 11] = [
  ("dvips", "hdvips"),
  ("nativepdf", "hdvips"),
  ("pdfmark", "hdvips"),
  ("ps2pdf", "hdvips"),
  ("dvipdfm", "hdvipdfm"),
  ("dvipdfmx", "hdvipdfm"),
  ("hypertex", "hypertex"),
  ("dviwindo", "hdviwind"),
  ("dvipsone", "hdvipson"),
  ("textures", "htexture"),
  ("tex4ht", "htex4ht"),
];

/// The TeX that sets `\Hy@driver` as hyperref.sty's `\Hy@AtEndOfPackage` (:4246-4407) leaves it. In PDF mode (`\ifpdf`,
/// which follows `\pdfoutput`) the driver is forced to `hpdftex` (`hluatex` under the `luatex` profile, hyperref's
/// `\pdfextension` test; :4251-4265), whatever option was given; under XeTeX to `hxetex` (:4280-4292). In DVI mode the
/// last driver option given wins, kvoptions' `\ProcessKeyvalOptions{Hyp}` (:4066) reading the class's global options
/// before the package's own; with none, `\Hy@defaultdriver` = `hdvips` (:4339, :4371).
fn hyperref_driver_tex() -> String {
  let mut given: Vec<String> = Vec::new();
  for key in ["class_options", "opt@hyperref.sty"] {
    for item in lookup_vecdeque(key).unwrap_or_default() {
      match item {
        Stored::String(s) => given.push(with(s, |s| s.trim().to_string())),
        Stored::Strings(ss) => given.extend(ss.iter().map(|s| with(*s, |s| s.trim().to_string()))),
        _ => {},
      }
    }
  }
  let dvi_driver = given
    .iter()
    .rev()
    .find_map(|option| {
      HYPERREF_DVI_DRIVER_OPTIONS
        .iter()
        .find(|(name, _)| name == option)
        .map(|(_, driver)| *driver)
    })
    .unwrap_or("hdvips");
  s!(
    "\\ifpdf\\ifluatex\\def\\Hy@driver{{hluatex}}\\else\\def\\Hy@driver{{hpdftex}}\\fi\\else\\ifxetex\\def\\Hy@driver{{hxetex}}\\else\\def\\Hy@driver{{{dvi_driver}}}\\fi\\fi"
  )
}

/// The text accents of a PDF string and their combining characters (puenc.def's `\DeclareTextAccent`s).
const PDF_ACCENTS: &[(&str, char)] = &[
  ("`", '\u{0300}'),
  ("'", '\u{0301}'),
  ("^", '\u{0302}'),
  ("~", '\u{0303}'),
  ("=", '\u{0304}'),
  ("u", '\u{0306}'),
  (".", '\u{0307}'),
  ("\"", '\u{0308}'),
  ("r", '\u{030A}'),
  ("H", '\u{030B}'),
  ("v", '\u{030C}'),
  ("d", '\u{0323}'),
  ("c", '\u{0327}'),
  ("k", '\u{0328}'),
  ("b", '\u{0331}'),
];

/// The control sequences a PDF string spells out (hyperref.sty:423-434 for the logos, `\and` as in its
/// `pdfusetitle` author, :6255) that stay unexpanded here (locked definitions, character definitions); puenc.def's
/// letters (`\ss`, `\i`, …) are defined as their characters in `\lx@pdfstringdef`'s group.
const PDF_GLYPHS: &[(&str, &str)] = &[
  ("TeX", "TeX"),
  ("LaTeX", "LaTeX"),
  ("LaTeXe", "LaTeX2e"),
  ("and", "; "),
  ("&", "&"),
  ("%", "%"),
  ("$", "$"),
  ("#", "#"),
  ("_", "_"),
];

/// The text of a PDF information string: `tokens` expanded by `\lx@pdfstringdef`, its characters kept (a control
/// sequence left unexpanded, a brace, a math shift, a script mark dropped, hyperref.sty `\HyPsd@RemoveBraces`,
/// `\HyPsd@CheckCatcodes`) and its spaces collapsed.
fn pdf_string(tokens: Tokens) -> Result<String> {
  let target = T_CS!("\\lx@hyp@pdfstring");
  let mut call = vec![T_CS!("\\lx@pdfstringdef"), target, T_BEGIN!()];
  call.extend(tokens.unlist());
  call.push(T_END!());
  digest(Tokens::new(call))?;
  pdf_string_text(&defined_tokens(&target)?)
}

/// The body of the macro `cs` (none for anything else).
fn defined_tokens(cs: &Token) -> Result<Tokens> {
  Ok(match lookup_definition(cs)? {
    Some(defn) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => body.clone(),
      _ => Tokens!(),
    },
    None => Tokens!(),
  })
}

/// A piece of a filtered PDF string: its characters, or an active character `\pdfstringdef` keeps as itself.
enum PdfPiece {
  Text(String),
  Active(Token),
}

/// The text of an expanded PDF string (`\hypersetup`'s keys): [`pdf_string_pieces`], an active character as its
/// character (`\string#1`, hyperref.sty:1440-1445: babel french's `:` `;` `!`).
fn pdf_string_text(expansion: &Tokens) -> Result<String> {
  let mut text = String::new();
  for piece in pdf_string_pieces(expansion, false)? {
    match piece {
      PdfPiece::Text(chars) => text.push_str(&chars),
      PdfPiece::Active(token) => text.push_str(&token.to_string()),
    }
  }
  Ok(text)
}

/// The tokens `\pdfstringdef` defines: [`pdf_string_pieces`]'s characters, an active character the token itself.
fn pdf_string_tokens(expansion: &Tokens) -> Result<Tokens> {
  let mut tokens = Vec::new();
  for piece in pdf_string_pieces(expansion, true)? {
    match piece {
      PdfPiece::Text(chars) => tokens.extend(ExplodeText!(chars)),
      PdfPiece::Active(token) => tokens.push(token),
    }
  }
  Ok(Tokens::new(tokens))
}

/// The characters of an expanded PDF string, as `\HyPsd@CheckCatcodes` keeps them (hyperref.sty:1411-1527): its
/// letters, other and active characters and spaces; a control sequence (a `\pdfstringdefWarn` token among them) is dropped
/// unreported, but for the text accents and [`PDF_GLYPHS`], and `\kern`, `\hskip`, `\penalty` with their
/// arguments ([`pdf_string_skip`]); braces, math shifts and script marks are dropped. Spaces are collapsed.
fn pdf_string_pieces(expansion: &Tokens, keep_active: bool) -> Result<Vec<PdfPiece>> {
  let mut raw = Vec::new();
  let mut text = String::new();
  let mut tokens = expansion.clone().unlist();
  let mut i = 0;
  while i < tokens.len() {
    let token = tokens[i];
    i += 1;
    match token.get_catcode() {
      Catcode::ACTIVE if keep_active => {
        raw.push(PdfPiece::Text(std::mem::take(&mut text)));
        raw.push(PdfPiece::Active(token));
      },
      Catcode::LETTER | Catcode::OTHER | Catcode::ACTIVE => text.push_str(&token.to_string()),
      Catcode::SPACE => text.push(' '),
      Catcode::CS
        if ["\\kern", "\\hskip", "\\penalty"]
          .iter()
          .any(|cs| x_equals(&token, &T_CS!(*cs))) =>
      {
        let started = !text.is_empty() || !raw.is_empty();
        let (space, left) = pdf_string_skip(&token, tokens.split_off(i), started)?;
        tokens = left;
        i = 0;
        if space {
          text.push(' ');
        }
      },
      Catcode::CS => {
        let name = token.to_string();
        let name = name.strip_prefix('\\').unwrap_or(&name);
        // the text accents, on the next character (`\"o`, `\"{o}`), as the PU encoding composes them
        // (an accent expands to its inner control sequence, `\"` to `\lxaccentumlaut`: `accent_inner_name`)
        let accent = PDF_ACCENTS.iter().find(|(accent, _)| {
          *accent == name || accent_inner_name(&s!("\\{accent}")) == token.to_string()
        });
        if let Some(&(_, combiner)) = accent {
          while i < tokens.len()
            && matches!(tokens[i].get_catcode(), Catcode::BEGIN | Catcode::SPACE)
          {
            i += 1;
          }
          if let Some(&letter) = tokens
            .get(i)
            .filter(|t| matches!(t.get_catcode(), Catcode::LETTER | Catcode::OTHER))
          {
            i += 1;
            // an accent on the dotless `\i`, `\j` is on i, j (puenc.def:172-264 `\DeclareTextCompositeCommand{\'}{PU}
            // {\i}{\80\355}`, í); `\.{\i}` is a plain i (:172)
            let letter = match letter.to_string().as_str() {
              "ı" if combiner == '\u{0307}' => {
                text.push('i');
                continue;
              },
              "ı" => T_LETTER!("i"),
              "ȷ" => T_LETTER!("j"),
              _ => letter,
            };
            match accent_composite(&[letter], combiner) {
              Some(composed) => text.push_str(&composed.to_string()),
              None => {
                text.push_str(&letter.to_string());
                text.push(combiner);
              },
            }
          }
        } else if let Some(&(cs, glyph)) = PDF_GLYPHS.iter().find(|(cs, _)| *cs == name) {
          if cs == "and" {
            text.truncate(text.trim_end().len());
          }
          text.push_str(glyph);
        }
      },
      _ => {},
    }
  }
  raw.push(PdfPiece::Text(text));
  // Each run of spaces one space, none at the ends.
  let mut pieces = Vec::new();
  let (mut started, mut space) = (false, false);
  for piece in raw {
    let chars = match piece {
      PdfPiece::Text(chars) => chars,
      PdfPiece::Active(token) => {
        if space {
          pieces.push(PdfPiece::Text(s!(" ")));
        }
        (started, space) = (true, false);
        pieces.push(PdfPiece::Active(token));
        continue;
      },
    };
    let chars = decode_pdf_escapes(&chars);
    // the ligatures hyperref substitutes in the expanded string (hyperref.sty:620-623 `\HyPsd@Subst{---}\textemdash`,
    // `{--}\textendash`, ``{!`}\textexclamdown``, ``{?`}\textquestiondown``)
    let chars = chars
      .replace("---", "\u{2014}")
      .replace("--", "\u{2013}")
      .replace("!`", "\u{00A1}")
      .replace("?`", "\u{00BF}");
    let mut kept = String::new();
    for c in chars.chars() {
      if c.is_whitespace() {
        space = started;
      } else {
        if space {
          kept.push(' ');
        }
        (started, space) = (true, false);
        kept.push(c);
      }
    }
    pieces.push(PdfPiece::Text(kept));
  }
  Ok(pieces)
}

/// `\kern`, `\hskip` or `\penalty` in a PDF string with what follows it, `rest`: its number, dimension or glue read
/// as TeX reads it (hyperref.sty:1416-1437 `\count@=#2`), and whether it stands for a space — a kern or skip over 1ex
/// once the string has begun (`started`); a penalty, a smaller kern or skip vanish (:1486-1509). The tokens left after it.
fn pdf_string_skip(token: &Token, rest: Vec<Token>, started: bool) -> Result<(bool, Vec<Token>)> {
  let kind = *token;
  reading_from_mouth(Mouth::new("", None)?, move || {
    unread_vec(rest);
    let size = if x_equals(&kind, &T_CS!("\\penalty")) {
      read_number()?;
      None
    } else if x_equals(&kind, &T_CS!("\\kern")) {
      Some(read_dimension()?.value_of())
    } else {
      Some(read_glue()?.value_of())
    };
    let mut left = Vec::new();
    while let Some(token) = read_token()? {
      left.push(token);
    }
    let space = match size {
      Some(size) if started => {
        unread_vec(Explode!("1ex"));
        size > read_dimension()?.value_of()
      },
      _ => false,
    };
    Ok((space, left))
  })
}

/// PDFDocEncoding's codes 0x80-0xA0 (PDF 32000-1 Annex D.2); from 0xA1 it is Latin-1. 0x9F is unassigned.
const PDF_DOC_0X80: [char; 33] = [
  '\u{2022}', '\u{2020}', '\u{2021}', '\u{2026}', '\u{2014}', '\u{2013}', '\u{0192}', '\u{2044}',
  '\u{2039}', '\u{203A}', '\u{2212}', '\u{2030}', '\u{201E}', '\u{201C}', '\u{201D}', '\u{2018}',
  '\u{2019}', '\u{201A}', '\u{2122}', '\u{FB01}', '\u{FB02}', '\u{0141}', '\u{0152}', '\u{0160}',
  '\u{0178}', '\u{017D}', '\u{0131}', '\u{0142}', '\u{0153}', '\u{0161}', '\u{017E}', '\u{FFFD}',
  '\u{20AC}',
];

/// The PDF string escapes a document writes in its text: `\ddd` the PDFDocEncoding code (`\374` ü), and hyperref's
/// UTF-16 forms, `\8d\ddd` and `\9ddd\ddd` (puenc.def `\81\122` Œ). Anything else stays as it is written.
fn decode_pdf_escapes(text: &str) -> String {
  if !text.contains('\\') {
    return text.to_string();
  }
  let chars: Vec<char> = text.chars().collect();
  let octal = |from: usize, count: usize| -> Option<u32> {
    let digits = chars.get(from..from + count)?;
    digits
      .iter()
      .try_fold(0, |value, digit| Some(value * 8 + digit.to_digit(8)?))
  };
  let low_byte =
    |from: usize| -> Option<u32> { (chars.get(from) == Some(&'\\')).then(|| octal(from + 1, 3))? };
  let mut out = String::with_capacity(text.len());
  let mut i = 0;
  while i < chars.len() {
    if chars[i] == '\\' {
      let decoded = match chars.get(i + 1) {
        Some('8') => octal(i + 2, 1)
          .zip(low_byte(i + 3))
          .map(|(high, low)| (char::from_u32(high << 8 | low), 7)),
        Some('9') => octal(i + 2, 3)
          .zip(low_byte(i + 5))
          .map(|(high, low)| (char::from_u32(high << 8 | low), 9)),
        _ => octal(i + 1, 3).filter(|code| *code <= 0o377).map(|code| {
          let glyph = match code {
            0x80..=0xA0 => Some(PDF_DOC_0X80[code as usize - 0x80]),
            _ => char::from_u32(code),
          };
          (glyph, 4)
        }),
      };
      if let Some((Some(glyph), width)) = decoded {
        out.push(glyph);
        i += width;
        continue;
      }
    }
    out.push(chars[i]);
    i += 1;
  }
  out
}

/// Emit a bare, self-closed `<ltx:anchor xml:id=id/>` destination at the current
/// insertion point — for a `\hypertarget`/`\hyperdef` with no content to localize
/// onto. See [`localized_anchor`].
fn insert_bare_anchor(document: &mut Document, id: &str) -> CoreResult<()> {
  document.insert_element("ltx:anchor", vec![], Some(string_map!("xml:id" => id)))?;
  Ok(())
}

/// The body of `\hyperdef`/`\hypertarget`: anchor the construct's own `text`, never the words before it.
/// hyperref's default `\Hy@nestingfalse` (hyperref.sty:323) is a point destination, then the text
/// (`\hyper@@anchor{#1}{\relax}#2`, :4805-4810); case 2's wrapping is LaTeXML's convention, the
/// nesting-on shape (:4834-4845), kept where the anchor may hold the text.
///   1. Guard 1 (see [`localized_anchor`]): empty text is a pure hyperlink destination with nothing
///      to wrap — localizing would only capture unrelated surrounding content (or the open note of
///      the "linked footnote" idiom, OXIDIZED_DESIGN #104) — so a bare anchor at the insertion point.
///   2. Where the insertion point admits `ltx:anchor` (running text) and the text is all horizontal
///      material, the anchor is inserted there with the text as its content — unless the text holds a
///      link or destination, which then follows a point destination ([`point_before_links`]).
///   3. Where it admits the anchor but the text holds non-horizontal material — a display
///      (`A \hypertarget{d}{\[x=1\]} b.`), a list, a tabular, a footnote, a `\par` — the anchor is a
///      point destination before the text, hyperref's order, since such material cannot sit inside
///      `ltx:anchor`. Wrapping a display's `ltx:Math` put the anchor inside `ltx:equation`
///      (philexmanual, schema-invalid; Perl the same).
///   4. Otherwise (vertical context: `\hypertarget{x}{\section{…}}`, a `\parbox`, an `\item`, a
///      `quote`, a `p{}` cell) the text is absorbed and the anchor localized by Perl's walk, which lands
///      it in the section title; for a block (a display, a table, a figure's content) it finds nothing
///      wrappable and the destination goes in the paragraph after the block — one block late.
fn anchor_own_text(document: &mut Document, id: &str, text: Option<&Digested>) -> CoreResult<()> {
  // A name that comes to nothing anchors nothing (hyperref.sty:5122-5124 typesets only the text of
  // an empty name): an `ltx:anchor` without an id is no destination.
  if id.is_empty() {
    if let Some(text) = text {
      document.absorb(text, None)?;
    }
    return Ok(());
  }
  let text = match text {
    Some(text) if !text.is_empty()? => text,
    _ => return insert_bare_anchor(document, id),
  };
  // The element at the insertion point: mid-paragraph the insertion point is the running text
  // node, whose `ltx:p` is what must admit the anchor.
  let admits_anchor = document
    .get_element()
    .is_some_and(|element| admits_anchored_text(&element));
  if admits_anchor && is_horizontal_material(text) {
    let anchor =
      document.insert_element("ltx:anchor", vec![text], Some(string_map!("xml:id" => id)))?;
    point_before_links(document, anchor)
  } else if admits_anchor {
    insert_bare_anchor(document, id)?;
    document.absorb(text, None)?;
    Ok(())
  } else {
    document.absorb(text, None)?;
    localized_anchor(document, id)
  }
}

/// Whether an anchor around text may stand in `element`: not in a float (it holds a `ltx:caption`), where the anchor of
/// a destination takes no room and a panel is no anchor's content.
fn admits_anchored_text(element: &Node) -> bool {
  let qname = get_node_qname(element);
  can_contain_qsym(qname, pin!("ltx:anchor")) && !can_contain_qsym(qname, pin!("ltx:caption"))
}

/// An anchor holding a link (`ltx:ref`; `ltx:bibref`, a `ref` after CrossRef; `ltx:glossaryref`) or
/// another destination (`ltx:anchor`) — each an `<a>` in the HTML, which no `<a>` may hold — becomes
/// hyperref's default shape, a point destination before its text (`\hyper@@anchor{#1}{\relax}#2`,
/// hyperref.sty:4805-4810); Perl's wraps the text (OXIDIZED_DESIGN_DIVERGENCES #1245).
fn point_before_links(document: &mut Document, mut anchor: Node) -> CoreResult<()> {
  if !holds_link(&anchor) {
    return Ok(());
  }
  // The anchor's `_font` styles its text at finalize (`{\bfseries \hypertarget{b}{bold \ref{y}}}`); text moved
  // into a parent set in another font or colour keeps it in an `ltx:text` (Inline, as the anchor is), as text
  // inserted there would open one; its elements carry their own `_font`.
  let children = anchor.get_child_nodes();
  if children
    .iter()
    .any(|child| child.get_type() == Some(NodeType::TextNode))
    && anchor
      .get_parent()
      .is_some_and(|parent| document.get_node_font(&parent) != document.get_node_font(&anchor))
  {
    document.wrap_nodes("ltx:text", children)?;
  }
  // Last child first, each straight after the anchor; libxml2 merges a text node into a text
  // neighbour and frees it, so that merge is done here (as `Document::replace_node` does).
  for mut child in anchor.get_child_nodes().into_iter().rev() {
    child.unlink();
    match anchor.get_next_sibling() {
      Some(mut next)
        if child.get_type() == Some(NodeType::TextNode)
          && next.get_type() == Some(NodeType::TextNode) =>
      {
        next.set_content(&format!("{}{}", child.get_content(), next.get_content()))?;
        document.discard_subtree(child);
      },
      _ => anchor.add_next_sibling(&mut child)?,
    }
  }
  Ok(())
}

/// Whether `node` holds an element the HTML makes an `<a>` (LaTeXML-inline-xhtml.xsl).
fn holds_link(node: &Node) -> bool {
  let mut child = node.get_first_child();
  while let Some(element) = child {
    if element.get_type() == Some(NodeType::ElementNode) {
      let qname = get_node_qname(&element);
      if qname == pin!("ltx:ref")
        || qname == pin!("ltx:bibref")
        || qname == pin!("ltx:glossaryref")
        || qname == pin!("ltx:anchor")
        || holds_link(&element)
      {
        return true;
      }
    }
    child = element.get_next_sibling();
  }
  false
}

/// Whether every box in `text` was digested in a horizontal or math mode — the family
/// `repack_horizontal` (Perl Stomach.pm:440-454) gathers into a paragraph. A display (`\[…\]`,
/// `equation`), a list or a `\par` in the text leaves that family: such material is a block and
/// cannot sit inside `ltx:anchor`.
fn is_horizontal_material(text: &Digested) -> bool {
  if let DigestedData::List(list) = text.data() {
    return list.borrow().boxes.iter().all(is_horizontal_material);
  }
  match text.get_property("mode").as_deref() {
    Some(Stored::String(mode)) => with(*mode, |mode| {
      matches!(mode, "horizontal" | "restricted_horizontal" | "math")
    }),
    _ => true,
  }
}

// Perl: hyperref.sty.ltxml `localized_anchor`. DFS walks the current node's
// subtree and wraps the first descendant that ltx:anchor is allowed to
// contain. The traversal mirrors Perl's pop+unshift order: candidates are
// popped from the back and child nodes are unshifted to the front, so we
// visit the rightmost element of each level before descending.
//
// Surpass-Perl (OXIDIZED_DESIGN #104, issue #526): the base Perl walk both
// (a) has no content-empty short-circuit and (b) will wrap a still-OPEN node,
// so an empty `\hypertarget{id}{}` at the head of a floating `ltx:note` (the
// "linked footnote" idiom, `\footnotetext{\hypertarget{..}{}..}`) selects and
// prematurely closes the open note, emptying it and orphaning the footnote text
// (`malformed:ltx:anchor`/`malformed:ltx:note`). Perl fails identically. Two
// general guards fix the whole class — no per-constructor special-case:
//   1. empty localizable content ⇒ a pure destination, emit a bare anchor (checked by the
//      caller, `anchor_own_text`, before any walk);
//   2. never wrap an open node; if nothing wrappable is found, emit a bare anchor.
//   3. wrap a node only where its parent may hold the `ltx:anchor` that replaces it — the condition
//      Perl's `wrapNodes` (Document.pm:1972-1995) assumes without checking: an `ltx:Math` is
//      anchor content, but its `ltx:equation` holds no anchor (philexmanual's
//      `\parbox{…}{\centering\hypertarget{compo}{\[…\]}}`, philex.sty:136).
fn localized_anchor(document: &mut Document, id: &str) -> CoreResult<()> {
  let parent_admits_anchor = |node: &Node| {
    node
      .get_parent()
      .is_some_and(|parent| admits_anchored_text(&parent))
  };
  let mut candidates: Vec<Node> = vec![document.get_node().clone()];
  let mut found: Option<Node> = None;
  while let Some(candidate) = candidates.pop() {
    match candidate.get_type() {
      Some(NodeType::ElementNode) => {
        let qname = get_node_qname(&candidate);
        // Guard 2. Wrap a candidate only when ltx:anchor may legally contain it
        // AND it is not still open. Wrapping an OPEN node (e.g. a floating
        // ltx:note whose body is mid-digestion) would close it prematurely and
        // orphan the rest of its content.
        if can_contain_qsym(pin!("ltx:anchor"), qname) && !document.is_open(&candidate) {
          if parent_admits_anchor(&candidate) {
            found = Some(candidate);
            break;
          }
          // Guard 3: anchor content whose parent holds no anchor — a display's `ltx:Math`, an
          // `ltx:graphics` or `ltx:tabular` in a block — is one unit. Its insides (math `XMText`, table
          // cells) are no place for its destination: a text or a cell in it is not the whole.
          continue;
        }
        // Generated material is never a destination: the numbering (`ltx:tags` — a figure's `typerefnum`
        // tag would hide it) and a math fork's presentation alternative (`ltx:MathBranch`, an `align`'s
        // cells: the destination would land in its last cell).
        if qname == pin!("ltx:tags") || qname == pin!("ltx:MathBranch") {
          continue;
        }
        // Perl: unshift(@candidates, $candidate->childNodes); pushes the child
        // list to the front, so the rightmost child is popped next.
        let children = candidate.get_child_nodes();
        for child in children.into_iter().rev() {
          candidates.insert(0, child);
        }
      },
      // Perl: any non-element node short-circuits; the candidate (text node)
      // is then wrapped, which works because anchor.model = Inline allows text —
      // where its parent may hold the anchor (guard 3).
      _ if parent_admits_anchor(&candidate) => {
        found = Some(candidate);
        break;
      },
      _ => {},
    }
  }
  // Wrap the located target in an anchor; if the walk found nothing wrappable
  // (or wrap_nodes declines it), drop a bare destination anchor instead — one
  // fallback for both "no target" and "target refused".
  let anchor = match found {
    Some(target) => document.wrap_nodes("ltx:anchor", vec![target])?,
    None => None,
  };
  match anchor {
    Some(mut anchor) => {
      document.set_attribute(&mut anchor, "xml:id", id)?;
      if document.is_open(&anchor) {
        document.close_node(&anchor)?;
      }
      point_before_links(document, anchor)?;
    },
    None => insert_bare_anchor(document, id)?,
  }
  Ok(())
}

/// `\texorpdfstring{TeXString}{PDFstring}` outside a PDF string (inside one, `\pdfstringdef` keeps #2). The PDF string
/// goes to the bookmarks only; nothing of it is printed: the binding's declared drop, which the title-page check wants
/// none of (OXIDIZED_DESIGN_DIVERGENCES #953 "106t"; 2306.06741's `{$Y(4230)…$}{Lg}`, 2306.06006). The ar5iv preload
/// provides it to a document that never loaded hyperref (`ar5iv_sty.rs`, OXIDIZED_DESIGN #588; hep-th0702068).
pub fn define_texorpdfstring() -> Result<()> {
  DefMacro!("\\texorpdfstring{}{}", "#1", drops => [2]);
  Ok(())
}

/// hyperref's no-op anchor layer, which packages call directly once they see hyperref loaded:
/// - the anchors as `\NoHyper` sets them (hyperref.sty 7.01o :6152-6154): `\hyper@anchor` and `\hyper@anchorstart`
///   gobble the name, `\hyper@anchorend` is `\Hy@xspace@end` (hyperref's own empty macro, `\relax` for the preload);
/// - `\Hy@raisedlink`: hyperref.sty:2100-2118 typesets its argument (raised, outside vertical mode), and the non-PDF
///   drivers `\let\Hy@raisedlink\@empty` (hdvips.def:40), which leaves the braced argument to run. Either way the
///   argument — an anchor (`\hyper@@anchor`, `\hypertarget`) — is kept; a no-op swallowing it lost the target of every
///   back-link to it. Both our and Perl's hyperref bindings lacked the macro. Witnesses: arXiv:2308.06254v1
///   (`\Hy@raisedlink{\hypertarget{#1}{}}`, main.tex:1442/:1489; 43 dangling idrefs), biblatex-chicago
///   cms-noteref-demo (cmsendnotes.sty:214-236 endnote marks, 18).
///
/// The ar5iv preload's provided `\href` (`ar5iv_sty.rs`, OXIDIZED_DESIGN #588) provides them too: a shipped
/// algorithm2e.sty 3.6 takes `\@ifundefined{href}` as "no hyperref" and otherwise calls
/// `\Hy@raisedlink{\hyper@anchorstart{AlgoLine…}\hyper@anchorend}` (its :740-748; cs0602002).
pub fn define_hyper_anchors() -> Result<()> {
  if !IsDefined!(&T_CS!("\\Hy@xspace@end")) {
    Let!("\\Hy@xspace@end", "\\relax");
  }
  Let!("\\hyper@anchor", "\\@gobble");
  Let!("\\hyper@anchorstart", "\\@gobble");
  DefMacro!("\\hyper@anchorend", "\\Hy@xspace@end");
  Let!("\\Hy@raisedlink", "\\@empty");
  Ok(())
}

/// hyperref's `\href` and its `\url` (hyperref.sty:4801 `\DeclareRobustCommand*{\url}`), with the reader and the
/// constructor they share; `href`/`url` choose which of the two user commands are defined. The ar5iv preload gives a
/// document that never loaded hyperref the ones it lacks at `\begin{document}`, as arXiv's build,
/// which tried LaTeX papers with hyperref first (the AutoTeX era), does (`ar5iv_sty.rs`, OXIDIZED_DESIGN #588).
pub fn define_hyper_urls(href: bool, url: bool) -> Result<()> {
  if href {
    // \href{url}{text}
    //
    // `protected => true`: in real hyperref `\href` is a *robust* command
    // (`\DeclareRobustCommand`/`\protected`), so an `\edef`/`\xdef` over it
    // leaves the literal `\href{url}{text}` in the macro body rather than
    // expanding it. LaTeXML's expansion re-emits `\href` itself (for the
    // `\lx@hyper@url@` reversion `#1`), so WITHOUT the protected flag a
    // partial-expansion context re-expands that re-emitted `\href` forever:
    // `\href` → `\lx@hyper@url@\href{}{}…` → (constructor kept) → `\href` →
    // … an unbounded expansion loop. Perl LaTeXML omits the flag and so
    // *hangs* on `\xdef\x{\href{u}{t}}` (rc=124); marking it protected is
    // both faithful to real-TeX robustness and fixes the loop. At top-level
    // digestion `fully_expand` is true, so normal `\href{…}{…}` still
    // expands exactly as before — only edef-family contexts defer it.
    // Witness 2110.10227 (ems-journal.sty `\Emsaffil`→`\build@ffil`'s
    // `\xdef\ems@temp{…\href{mailto:…}{\mbox{…}}…}`).
    //
    // The `protected` flag alone is NOT enough, because one seam legitimately
    // expands protected macros: `Parameter::digest`'s semiverbatim
    // pre-expansion (`parameter.rs`, Perl `Core/Parameter.pm` L123-132 —
    // "If semiverbatim, Expand (before digest), so tokens can be neutralized")
    // calls `readXToken` with `$toplevel=1`, hence `fully_expand=1`, hence
    // protected macros DO expand there (Perl `Core/Gullet.pm` L408-409). That
    // pass linearizes tokens one at a time and never reaches
    // `\lx@hyper@url@`'s parameter list — `\lx@hyper@url@` is a Constructor, so
    // it is kept as-is and the next token read is the re-emitted `\href`, which
    // expands again. Rust matches Perl at that seam, so the flag cannot be the
    // fix.
    //
    // So the reversion slot carries the command NAME rather than the live
    // command: an OTHER-catcode `\href` is inert to every expansion regime
    // while stringifying and reverting exactly as the control sequence did.
    // This is what the sibling `\url` path (`\lx@hyper@url` below) has always
    // done — `Tokens!(cmd.as_other())` — so the two now agree, and the
    // self-reference is structurally impossible rather than flag-dependent.
    //
    // Witnesses: `doi = {\href{https://doi.org/…}{…}}` in a `.bib` reaches
    // `\bib@field@default@doi Semiverbatim` and looped until the gullet cycle
    // guard fired — 2605.00181, 2605.19650, 2606.06645 (all
    // `Fatal:Timeout:Recursion`, bibliography lost, document aborted). Perl
    // `latexmlc` HANGS on the same input, so this is a shared upstream bug
    // (`KNOWN_PERL_ERRORS.md`). Guard:
    // `latexml_oxide/tests/59_href_semiverbatim_loop.rs`.
    //
    // Kept as a Token body (not a closure) so the definition still serializes
    // into a dump (CLAUDE.md strict-LoadFormat rule 3); `T_OTHER!` is the only
    // thing a `DefMacro!` string literal cannot spell.
    {
      let (href_cs, href_params) = parse_prototype("\\href HyperVerbatim {}", true)?;
      def_macro(
        href_cs,
        href_params,
        ExpansionBody::Tokens(Tokens!(
          T_CS!("\\lx@hyper@url@"),
          T_OTHER!("\\href"),
          T_BEGIN!(),
          T_END!(),
          T_BEGIN!(),
          T_END!(),
          T_BEGIN!(),
          T_ARG!(1),
          T_END!(),
          T_BEGIN!(),
          T_ARG!(2),
          T_END!()
        )),
        Some(ExpandableOptions {
          protected: true,
          ..ExpandableOptions::default()
        }),
      )?;
    }
  }

  // Redefine \url{url} from url.sty...
  // It's slightly different in that it expands the argument
  // Redefine \@url to sanitize the argument less
  DefMacro!("\\lx@hyper@url Token", sub[(cmd)] {
    // `\url` requires a following delimiter/argument token; on input-exhaustion
    // `read_token_required` emits the parity "file ended while scanning use of
    // \url" error (real TeX "Emergency stop"). Don't panic — close the
    // `\begingroup` `\url` opened (see the `\url` def below) and emit nothing.
    let Some(open) = read_token_required(&cmd.to_string())? else {
      return Ok(Tokens::new(vec![T_CS!("\\endgroup")]));
    };
    // Read as `\href` reads its address (`normalise_hyper_url`). A character a shorthand package made active is other
    // here (`begin_semiverbatim`): quotes.sty's `"` (1910.09629, `\url{"http://…"}`), French babel's `:`.
    begin_semiverbatim(Some(&['%']));
    let raw = if open.get_catcode() == Catcode::BEGIN {
      read_balanced(ExpansionLevel::Off, false, false)?
    } else {
      Tokens!(open)
    };
    end_semiverbatim()?;
    let (open, close) = (T_OTHER!("{"), T_OTHER!("}"));
    let toks : Vec<Token> = normalise_hyper_url(raw)?.unlist().into_iter()
      .filter(|t| t.get_catcode() != Catcode::SPACE)
      .map(|t| t.as_other())
      .collect();
    let mut url_wrapped = vec![T_CS!("\\UrlFont"), T_CS!("\\UrlLeft")];
    url_wrapped.extend(toks.clone());
    url_wrapped.push(T_CS!("\\UrlRight"));
    let mut invocation_tokens = Invocation!(T_CS!("\\lx@hyper@url@"),vec![
        Tokens!(cmd.as_other()),
        Tokens!(open),
        Tokens!(close),
        Tokens::new(toks),
        Tokens::new(url_wrapped)]).unlist();
    invocation_tokens.push(T_CS!("\\endgroup"));
    Tokens::new(invocation_tokens)
  });

  // RE-define from url w. Robust, as hyperref.sty:4801
  // `\DeclareRobustCommand*{\url}` (see url_sty.rs).
  if url {
    DefMacro!("\\url", "\\begingroup\\lx@hyper@url\\url", locked => true, protected => true);
  }

  // Perl hyperref.sty.ltxml L187-194: bounded + enterHorizontal both
  // present. enter_horizontal => true was missing in the Rust port —
  // a `\url{...}` between paragraphs at top level opened <ltx:ref>
  // outside any <ltx:p>, producing invalid block-level structure.
  DefConstructor!("\\lx@hyper@url@ Undigested {}{} Semiverbatim {}",// Allow this to work in Math!
    "?#isMath(<ltx:XMWrap class='#class' href='#href'>#5</ltx:XMWrap>)(<ltx:ref href='#href' class='#class'>#5</ltx:ref>)",
    bounded   => true, enter_horizontal => true,
    properties => sub[args] {
      unref!(args => cmd, _open, _close, url, _formattedurl);
      let ltx_cmd = s!("ltx_{}", LEADING_BACKSLASH_RE.replace(&cmd.to_string(),""));
      Ok(stored_map!(
        "href" => compose_url(&lookup_string("BASE_URL"), &url.to_string(), None),
        "class"=> ltx_cmd
      ))
    },
    sizer     => "#5",
    reversion => "#1#2#4#3");
  Ok(())
}

/// What `\autoref` prints for a label only another document holds, from the `\r@<label>` xr imported
/// (`record_external_label`): hyperref's name of the anchor's type, `\<type>autorefname` or `\<type>name` (a trailing
/// `*` stripped next), before an active `~`, then the label's text and `\null` (hyperref.sty:8211-8278
/// `\HyRef@autosetref`, `\HyRef@testreftype`, the type being the anchor up to its first `.`: `theorem.3`, `figure.caption.1`).
/// A name that is no name noun is not run, as at a target of this document (`\lx@autorefnum@@`); a label with no anchor
/// (the other document without hyperref) prints its text alone, as pdflatex does with "No autoref name". Witness
/// 2402.05535 (`\autoref*` to its `srds-` labels).
fn external_autoref_text(label: &str) -> Result<Option<Digested>> {
  let Some(text) = external_label_tex(label, "label") else {
    return Ok(None);
  };
  // (`\null`, the empty box after the number, prints nothing: `\relax` here, so it leaves no empty element, and it still
  // ends a name's `~#1\null` argument, a delimiter being matched by the token)
  let mut tokens = vec![
    T_CS!("\\begingroup"),
    T_CS!("\\let"),
    T_CS!("\\null"),
    T_CS!("\\relax"),
  ];
  let anchor = external_label_field(label, "anchor").unwrap_or_default();
  let ty = anchor.split('.').next().unwrap_or_default();
  if !ty.is_empty() {
    let unstarred = ty.strip_suffix('*').unwrap_or(ty);
    let name = [
      s!("\\{ty}autorefname"),
      s!("\\{ty}name"),
      s!("\\{unstarred}autorefname"),
      s!("\\{unstarred}name"),
    ]
    .into_iter()
    .find(|cs| is_defined(cs));
    match name {
      // (a name that names itself errs here, where the reference prints it: `names_itself`)
      Some(cs) if names_itself(T_CS!(&cs)) => {
        tokens.extend([T_CS!("\\lx@selfnamed"), T_CS!(cs), T_ACTIVE!('~')])
      },
      Some(cs) if cs.ends_with("autorefname") || is_name_noun_cs(&cs) => {
        tokens.extend([T_CS!(cs), T_ACTIVE!('~')])
      },
      Some(_) => tokens.push(T_ACTIVE!('~')),
      None => {},
    }
  }
  tokens.extend(text.unlist());
  tokens.extend([T_CS!("\\null"), T_CS!("\\endgroup")]);
  Ok(Some(digest(Tokens::new(tokens))?))
}

/// hyperref's options (manual §3), declared as package options and as `\hypersetup` keys.
const HYPERREF_OPTIONS: &[&str] = &[
  // 3.1 General Options
  "draft",
  "final",
  "debug",
  "verbose",
  "implicit",
  // \\hypersetup{hidelinks} disables visible borders + colors. We
  // don't render PDF borders anyway so it's effectively a no-op,
  // but accept the key so papers passing it don't trip the
  // unknown-Hyp-key warning. Witness 2502.17260.
  "hidelinks",
  "hypertexnames",
  "naturalnames",
  "a4paper",
  "a5paper",
  "b5paper",
  "letterpaper",
  "legalpaper",
  "executivepaper",
  "setpagesizes",
  // 3.2 Configuration Options
  "raiselinks",
  "breaklinks",
  "pageanchor",
  "plainpages",
  "nesting",
  // 3.3 Backend Drivers
  "dvipdfm",
  "dvipdfmx",
  "dvips",
  "dvipsone",
  "dviwindo",
  "hypertex",
  "latex2html",
  "nativepdf",
  "pdfmark",
  "pdftex",
  "ps2pdf",
  "tex4ht",
  "textures",
  "vtex",
  "vtexpdfmark",
  "xetex",
  // 3.4 Extension Options
  "extension",
  "hyperfigures",
  "backref",
  "pagebackref",
  "hyperindex",
  "pageanchors",
  "plainpages",
  "hyperfootnotes",
  "encap",
  "linktocpage",
  "breaklinks",
  "colorlinks",
  "linkcolor",
  "anchorcolor",
  "citecolor",
  "filecolor",
  "menucolor",
  // hyperref.sty:3312 `\Hy@temp{run}{\@filecolor}` (phfnote.sty:822-828's link options; 2207.13707)
  "runcolor",
  "pagecolor",
  "urlcolor",
  "frenchlinks",
  // 3.5 PDF-specific display options
  "bookmarks",
  "bookmarksopen",
  "bookmarksopenlevel",
  "bookmarksnumbered",
  "bookmarstype",
  "CJKbookmarks",
  "pdfhighlight",
  "citebordercolor",
  "filebordercolor",
  "linkbordercolor",
  "menubordercolor",
  "pagebordercolor",
  "urlbordercolor",
  "runbordercolor",
  "pdfborder",
  // 3.6 PDF display and information options
  "baseurl",
  "pdfpagemode",
  "pdfview",
  "pdfstartpage",
  "pdfstartview",
  "pdfpagescrop",
  "pdfcenterwindow",
  "pdfdirection",
  "pdfdisplaydoctitle",
  "pdfduplex",
  "pdffitwindow",
  "pdfmenubar",
  "pdfnewwindow",
  "pdfnonfullscreenpagemode",
  "pdfnumcopies",
  "pdfpagelayout",
  "pdfpagelabels",
  "pdfpagetransition",
  "pdfpicktrackbypdfsize",
  "pdfprintarea",
  "pdfprintclip",
  "pdfprintpagerange",
  "pdfprintscaling",
  "pdftoolbar",
  "pdfviewarea",
  "pdfviewclip",
  "pdfprintpagerange",
  "pdfprintscaling",
  "pdftoolbar",
  "pdfviewarea",
  "pdfviewclip",
  "pdfwindowui",
  "unicode",
  // PDF display and information options that provide interesting Metadata
  "pdftitle",
  "pdfauthor",
  "pdfsubject",
  "pdfcreator",
  "pdfproducer",
  "pdfkeywords",
  "pdflang",
  // hyperref.sty (TL 2025) `\define@key{Hyp}{…}` keys newer than the manual
  // sections Perl's list follows: accepted and ignored like the rest, so the
  // Warn below stays meaningful (`allcolors=` in 4 papers of arXiv 2606,
  // e.g. 2606.17809; `linktoc`, `pdfborderstyle`).
  "addtopdfcreator",
  "allbordercolors",
  "allcolors",
  "bookmarksdepth",
  "bookmarkstype",
  "bordercolor",
  "customdriver",
  "destlabel",
  "driverfallback",
  "linkfileprefix",
  "linktoc",
  "localanchorname",
  "ocgcolorlinks",
  "pdfa",
  "pdfborderstyle",
  "pdfcreationdate",
  "pdfencoding",
  "pdfescapeform",
  "pdfinfo",
  "pdflinkmargin",
  "pdfmoddate",
  "pdfpageduration",
  "pdfremotestartview",
  "pdftrapped",
  "pdfusetitle",
  "pdfversion",
  "psdextra",
  "setpagesize",
];

/// `\hypersetup{keyvals}` with its keys (hyperref's options, `baseurl`, hyperxmp's) and the `\lx@pdfstringdef` its
/// metadata keys read through: the binding's, and what the ar5iv preload provides on first use to a document that uses
/// `\hypersetup` without loading hyperref (`ar5iv_sty.rs`, OXIDIZED_DESIGN #588; math0202134, hep-th0308186).
pub fn define_hypersetup() -> Result<()> {
  for &option in HYPERREF_OPTIONS {
    // Rust-only divergence (paired with `21e730e71e` Info→Warn promotion):
    // also register each hyperref option as a Hyp keyval so `\hypersetup{
    // colorlinks=true,citecolor=…}` doesn't trip the unknown-key Warn path.
    // Perl `hyperref.sty.ltxml:110` only registers `baseurl`; everything
    // else falls through `KeyVals.pm:97` at Info level (silent). Without
    // this registration, every hyperref-using paper emits 3-10 Warn lines
    // per `\hypersetup`. Driver: 2304.12803 (4 Hyp warnings, all the
    // common color-link options).
    //
    // `Semiverbatim` value type: identifier-shape values like
    // `linkcolor=tab_blue` (with `_`) or pdf-string values with `^`
    // are read with `_`/`^`/`~`/`&`/`$`/`#`/`'` neutralized to OTHER
    // catcode so the value doesn't bleed SUB-tokens into the digester
    // and trip `script_handler`'s text-mode error path. Surpass-Perl:
    // Perl only declares `baseurl` Semiverbatim and errors on every
    // other `_`-containing value. Witness: 2602.11111 `linkcolor=
    // tab_blue` (4 errors → 0).
    //
    // EXCEPTION — the PDF *metadata-string* keys (pdftitle/pdfauthor/
    // pdfsubject/pdfkeywords/pdflang) are DIGESTED later (hypersetup's
    // `\@add@PDF@RDFa@triples`) and routinely carry inline math, e.g.
    // `pdftitle={Contractions of $\Mznb$}` where `\Mznb` expands to
    // `\overline{\mathrm M}_{0,n}`. Semiverbatim neutralizes `$` to OTHER,
    // so that digest runs `\Mznb`'s `_{0,n}` in TEXT mode →
    // "Script _ can only appear in math mode" (driver 1508.03915; Perl=0,
    // since Perl reads the raw value with `$` live). Register these with the
    // default value type (`""`) so `$…$` stays math; the key is still
    // registered, so the Warn-suppression still holds.
    if matches!(
      option,
      "pdftitle" | "pdfauthor" | "pdfsubject" | "pdfkeywords" | "pdflang"
    ) {
      DefKeyVal!("Hyp", option, "");
    } else {
      DefKeyVal!("Hyp", option, "Semiverbatim");
    }
  }

  // \hypersetup{keyvals} configures various parameters,
  // for each pdf keyword, provide [property,(content|resource),datatype]
  DefKeyVal!("Hyp", "baseurl", "Semiverbatim");

  // hyperxmp extension keys. Perl `hyperref.sty.ltxml:99-105` lists
  // these inside the `%pdfkey_property` hash but never calls DefKeyVal
  // for them — they ride on the Info-level pass-through for unknown
  // keys. Register them on the Rust side for the same Warn-suppression
  // rationale as the main option loop above.
  for key in [
    "pdfauthortitle",
    "pdfcaptionwriter",
    "pdfcopyright",
    "pdflicenseurl",
    "pdfmetalang",
    // Other documented hyperref keys not in Perl's option list:
    "pdfinfo",
    "pdfremotestartview",
    "pdfencoding",
    "pdfescapeform",
    "psdextra",
    "pdfa",
    "pdfua",
    "pdfsuffix",
  ] {
    // Same surpass-Perl rationale as the main option loop above; the texts among them keep their shorthands.
    let text = matches!(key, "pdfauthortitle" | "pdfcaptionwriter" | "pdfcopyright");
    DefKeyVal!(
      "Hyp",
      key,
      if text {
        "Semiverbatim:typeset"
      } else {
        "Semiverbatim"
      }
    );
  }
  // `\lx@pdfstringdef\cs{<text>}`: hyperref's `\pdfstringdef` (hyperref.sty:386-560) in brief, OXIDIZED_DESIGN #824 —
  // `\protect` left as it is (:386-570; 0812.2921 1104.1704 1201.4321 1303.2471 1405.1922 1510.06427), the digit
  // commands their PDF escapes (:388-396; fnlineno:44), `\{ \} \# \$ \% \& \_` their characters (:405-413), the fonts,
  // sizes, spaces, `\texorpdfstring` (with `\Hy@pdfstringtrue`, :530), `\textcolor`, `\hspace`, `\href` (:484, :513, :517,
  // :1175-1183, :1201), labels, notes and errors made harmless (:550-552,
  // `\Hy@UseMaketitleString`), the text glyphs and symbols their characters, `\string`'d (puenc.def, latex.ltx:564,
  // :416-418; bibleref-german's active ß), `\pdfstringdefPreHook`; then
  // :545-549's `\@ifnextchar`, `\@ifstar` (latex.ltx:1775) and `\@protected@testopt` gobbling (`Expandable::testopt_call`),
  // the arrows' `\lx@long@arrow` (KPE #1302), and :555-565's `\HyPsd@DefCommand`/`\HyPsd@LetCommand` (2001.10451).
  // [`pdf_string_pieces`] keeps the result's characters, for `\hypersetup` (its text) and `\pdfstringdef` (its tokens);
  // the `\pdfstringdefWarn` tokens ("Token not allowed") drop unreported.
  with_hyperref_catcodes(|| {
    RawTeX!(
      r#"\long\def\lx@pdfstringdef#1#2{\begingroup
\escapechar`\\\edef\0{\string\0}\edef\1{\string\1}\edef\2{\string\2}\edef\3{\string\3}\edef\8{\string\8}\edef\9{\string\9}%
\let\thanks\@gobble\let\footnote\@gobble\let\footnotemark\@empty\let\footnotetext\@gobble
\lx@pdfstringdef@setters
\let\label\@gobble\let\index\@gobble\let\glossary\@gobble\long\def\texorpdfstring##1##2{##2}\csname Hy@pdfstringtrue\endcsname
\edef\{{\expandafter\@gobble\string\{}\edef\}{\expandafter\@gobble\string\}}\edef\#{\expandafter\@gobble\string\#}%
\edef\${\expandafter\@gobble\string\$}\edef\%{\expandafter\@gobble\string\%}\edef\&{\expandafter\@gobble\string\&}%
\edef\_{\expandafter\@gobble\string\_}\def\\{ }\def\newline{ }\def~{ }\def\nobreakspace{ }\def\ { }\def\,{ }\def\quad{ }%
\let\emph\@firstofone\let\textnormal\@firstofone\let\textrm\@firstofone\let\textsf\@firstofone
\let\texttt\@firstofone\let\textbf\@firstofone\let\textmd\@firstofone\let\textit\@firstofone
\let\textsc\@firstofone\let\textsl\@firstofone\let\textup\@firstofone\let\mbox\@firstofone
\let\ensuremath\@firstofone\let\normalfont\@empty\let\rmfamily\@empty\let\sffamily\@empty
\let\ttfamily\@empty\let\bfseries\@empty\let\mdseries\@empty\let\itshape\@empty\let\scshape\@empty
\let\slshape\@empty\let\upshape\@empty\let\em\@empty\let\rm\@empty\let\bf\@empty\let\it\@empty
\let\Huge\@empty\let\huge\@empty\let\LARGE\@empty\let\Large\@empty\let\large\@empty
\let\normalsize\@empty\let\small\@empty\let\footnotesize\@empty\let\scriptsize\@empty\let\tiny\@empty
\let\phantom\@gobble\let\hphantom\@gobble\let\vphantom\@gobble\let\leavevmode\@empty
\def\textcolor##1##{\@secondoftwo}\let\hspace\HyPsd@hspace\let\href\HyPsd@href
\let\GenericError\@gobblefour\let\GenericWarning\@gobbletwo\let\GenericInfo\@gobbletwo
\def\ss{\string ß}\def\SS{SS}\def\i{\string ı}\def\j{\string ȷ}\def\o{\string ø}\def\O{\string Ø}\def\ae{\string æ}\def\AE{\string Æ}\def\oe{\string œ}\def\OE{\string Œ}\def\aa{\string å}\def\AA{\string Å}%
\def\l{\string ł}\def\L{\string Ł}\def\dh{\string ð}\def\DH{\string Ð}\def\dj{\string đ}\def\DJ{\string Đ}\def\th{\string þ}\def\TH{\string Þ}\def\ng{\string ŋ}\def\NG{\string Ŋ}\def\ij{\string ĳ}\def\IJ{\string Ĳ}%
\def\textendash{\string–}\def\textemdash{\string—}\def\textsection{\string§}\let\S\textsection\def\textparagraph{\string¶}\let\P\textparagraph
\def\textdagger{\string†}\let\dag\textdagger\def\textdaggerdbl{\string‡}\let\ddag\textdaggerdbl\def\textcopyright{\string©}%
\let\copyright\textcopyright\def\textregistered{\string®}\def\texttrademark{\string™}\def\textsterling{\string£}\let\pounds\textsterling
\def\textellipsis{\string…}\let\ldots\textellipsis\let\dots\textellipsis\def\textquoteleft{\string‘}\def\textquoteright{\string’}%
\def\textquotedblleft{\string“}\def\textquotedblright{\string”}\def\quotesinglbase{\string‚}\def\quotedblbase{\string„}\def\textquotedbl{\string"}%
\def\guillemotleft{\string«}\let\guillemetleft\guillemotleft\def\guillemotright{\string»}\let\guillemetright\guillemotright
\def\guilsinglleft{\string‹}\def\guilsinglright{\string›}\def\textdegree{\string°}\def\textbullet{\string•}\def\textexclamdown{\string¡}%
\def\textquestiondown{\string¿}%
\csname pdfstringdefPreHook\endcsname
\def\@ifnextchar{\HyPsd@ifnextchar\@ifnextchar}\def\kernel@ifnextchar{\HyPsd@ifnextchar\kernel@ifnextchar}%
\def\new@ifnextchar{\HyPsd@ifnextchar\new@ifnextchar}\def\@ifstar##1{\@ifnextchar*{\@firstoftwo{##1}}}%
\let\@protected@testopt\HyPsd@protected@testopt\let\@protected@testopt@xargs\HyPsd@protected@testopt
\let\lx@long@arrow\@gobbletwo% (the amsmath binding's internal, its extensible arrows')
\let\Hy@temp\xdef\let\def\HyPsd@DefCommand\let\gdef\HyPsd@DefCommand\let\edef\HyPsd@DefCommand
\let\xdef\HyPsd@DefCommand\let\futurelet\HyPsd@LetCommand\let\let\HyPsd@LetCommand\Hy@temp#1{#2}\endgroup}
\def\pdfstringdefWarn#1{\expandafter\noexpand\csname<>-\string#1\endcsname}
\begingroup\def\x#1#2{\endgroup\let#1\def
\def\HyPsd@DefCommand##1##2##{#1\expandafter\noexpand\csname\expandafter\@gobble\string##1\@empty\endcsname\@gobble}%
\let#2\let
\def\HyPsd@@LetCommand##1{\expandafter\ifx\csname##1\expandafter\endcsname\csname iftrue\endcsname
\pdfstringdefWarn\let\expandafter\@gobble\else\expandafter\ifx\csname##1\expandafter\endcsname\csname iffalse\endcsname
\pdfstringdefWarn\let\expandafter\expandafter\expandafter\@gobble\else
#2\expandafter\noexpand\csname##1\expandafter\expandafter\expandafter\endcsname\fi\fi}}%
\expandafter\x\csname <def>-command\expandafter\endcsname\csname <let>-command\endcsname
\def\HyPsd@LetCommand#1{\expandafter\expandafter\expandafter\HyPsd@@LetCommand
\expandafter\expandafter\expandafter{\expandafter\@gobble\string#1\@empty}}
\def\HyPsd@ifnextchar#1{\pdfstringdefWarn#1\expandafter\@gobbletwo\@gobble}
\def\HyPsd@protected@testopt#1{\pdfstringdefWarn#1\@gobbletwo}
\def\HyPsd@hspace#1{\HyPsd@@hspace#1*\END}\def\HyPsd@@hspace#1*#2\END{\ifx\\#2\\\HyPsd@hspacetest{#1}\else
\expandafter\HyPsd@hspacetest\fi}\def\HyPsd@hspacetest#1{\ifdim\dimexpr#1\relax>\z@\space\fi}
\def\HyPsd@href#1#{\@secondoftwo}"#
    );
    Ok(())
  })?;
  // `\author`/`\title` are gobbled, as :545-549 gobble the optional-argument setters of authblk.sty:114 and
  // amsart.cls:457-459: the bindings' `\author[]{}` ran the frontmatter machinery inside the `\xdef`
  // (`pdfauthor={\author}`: 2106.01149, 2407.09052; amsart `pdftitle={\title}`: 1904.11039). They are locked, so
  // the group's `\let`s are made unlocked, as a document's are not.
  RawTeX!(
    r"\def\lx@pdfstringdef@author{\HyPsd@protected@testopt\author\relax{}}
\def\lx@pdfstringdef@title{\HyPsd@protected@testopt\title\relax{}}"
  );
  DefPrimitive!("\\lx@pdfstringdef@setters", {
    let _unlocked = local_state_unlocked_guard(true);
    Let!("\\author", "\\lx@pdfstringdef@author");
    Let!("\\title", "\\lx@pdfstringdef@title");
  });
  // Digest & store the options
  // Perl: DefPrimitive('\hypersetup RequiredKeyVals:Hyp', sub {
  //   hyperref_setoption($key, Digest($value)); });
  DefPrimitive!("\\hypersetup RequiredKeyValsWhole:Hyp", sub[(kv)] {
    for (key, value) in kv.get_pairs() {
      let value_str = value.to_string();
      // A bare `colorlinks` is `colorlinks=true`: hyperref.sty:3204
      // `\define@key{Hyp}{colorlinks}[true]` (ltnews's driver `\hypersetup
      // {colorlinks}`, whose issues then use `\color`). Beyond Perl's
      // `eq 'true'` guard (hyperref.sty.ltxml:114-115), which the bare form
      // fails, so Perl leaves `\color` undefined there.
      if key == "colorlinks" && (value_str == "true" || value_str.is_empty()) {
        RequirePackage!("color");
      }
      if key == "psdextra" && value_str != "false" {
        TeX!(r"\lx@hyperref@psdextra");
      }
      // Perl (PR #2767): don't digest \hypersetup keyvals, since they are
      // restricted to plain text(?) — `hyperref_setoption($key, ToString($value))`.
      // (This actually needs some sort of "safe" digestion, recognizing
      // unicode, but no macros.)
      // The PDF information strings hyperref expands as it sets them (`\pdfstringdef\@pdf<key>{#1}`,
      // hyperref.sty:3543-3600): the metadata `\@add@PDF@RDFa@triples` records is their text, not the source
      // (`pdftitle={\mytitle}` was `content="\mytitle"`; 1210.7805 `\OfficialTitle`). Perl records `ToString`
      // (hyperref.sty.ltxml:133; KNOWN_PERL_ERRORS #1050). Guard `perfect_kernel_batch78i::hyperref_metadata_is_expanded`.
      let recorded = if matches!(
        key.as_str(),
        "pdftitle" | "pdfauthor" | "pdfsubject" | "pdfkeywords" | "pdfcopyright"
      ) {
        pdf_string(value.revert()?)?
      } else {
        value_str.clone()
      };
      assign_mapping("Hyperref_options", key, Some(recorded));
      if key == "baseurl" {
        AssignValue!("BASE_URL" => value_str);
      }
      // hyperref.sty:3543-3596 — `\pdfstringdef\@pdf<key>{#1}` (ours is a
      // plain `\def`, see §4.1 below), `\edef\@pdflang{#1}` at L3853.
      if matches!(
        key.as_str(),
        "pdftitle"
          | "pdfauthor"
          | "pdfproducer"
          | "pdfcreator"
          | "pdfsubject"
          | "pdfkeywords"
          | "pdfcreationdate"
          | "pdfmoddate"
          | "pdflang"
      ) {
        def_macro(
          T_CS!(&format!("\\@{key}")),
          None,
          ExpansionBody::Tokens(value.revert()?),
          None,
        )?;
      }
    }
  });
  Ok(())
}

/// `\hyperref` (both forms), `\hyperlink` and its driver-level `\hyper@@link`: the binding's, and the ar5iv preload's
/// provide on first use (OXIDIZED_DESIGN #588; 0807.4242).
pub fn define_hyper_links() -> Result<()> {
  // (hyperref.sty:4812 `\DeclareRobustCommand*{\hyperref}`)
  DefMacro!("\\hyperref", "\\@ifnextchar[\\hyperref@@ii\\hyperref@@iv", robust => true);
  // Perl L211-215: 2 argument form \hyperref[label]{text}
  // `sizer => '#2'` (Perl L216, L234 for `\hyperlink`): the link is as wide as its text, not text plus label (2401.04242).
  DefConstructor!("\\hyperref@@ii OptionalSemiverbatim {}",
  "<ltx:ref labelref='#label'>#2</ltx:ref>",
  bounded => true, enter_horizontal => true, sizer => "#2",
  properties => sub[args] {
    let label = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    Ok(stored_map!("label" => clean_label(&label, None).into_owned()))
  });
  // Perl L217-222: 4 argument form \hyperref{url}{category}{name}{text}, the address through `\hyper@normalise`
  // (:4824; 2611.00732's `%`), the category and the name ordinary arguments (2402.10276, 2512.23213).
  // hyperref.sty:4825-4832 reads only the first three (`\@@hyperref#1#2#3`)
  // and hands the text to `\hyper@@link{#1}{<anchor>}` as ordinary material,
  // so it is `{}` here: Perl's fourth `Semiverbatim` expanded the text fully
  // before digesting it, and a font switch in it (`\textbf` → `\fontseries`
  // → `\edef\f@series`, the `\f@series` expanded to `m`) made a definition
  // named `m` (univie-ling, fixdif-zh-cn; Perl drops the bold). The link is
  // the URL with the anchor `\ifx\\#2\\\else#2.\fi#3` (:4827) as its
  // fragment, prefixed by `\hyperbaseurl` as Perl's ComposeURL does (Perl keeps
  // the URL: `ComposeURL(BASE_URL, $_[1], …)`); the earlier Rust port left it
  // out (`#X.`). KNOWN_PERL_ERRORS
  // #284. Guard: `sweep125_roots::hyperref_four_argument_text_is_material`.
  DefConstructor!("\\hyperref@@iv HyperSemiverbatim Semiverbatim Semiverbatim {}",
  "<ltx:ref href='#href'>#4</ltx:ref>",
  bounded => true, enter_horizontal => true, sizer => "#4",
  properties => sub[args] {
    let url = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let cat = args[1].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let name = args[2].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let anchor = if cat.is_empty() { name } else { s!("{cat}.{name}") };
    Ok(stored_map!("href" => compose_url(&lookup_string("BASE_URL"), &url, Some(&anchor))))
  });
  // Perl L228-230: \hyperlink{name}{text}. `bounded` as in Perl (L234): the
  // link text is digested in its own group, so a font switch inside it —
  // abntexto.tex:61 `\hyperlink{…}{\color{blue}\ttfamily\tmp}` — ends with
  // the argument instead of leaking `\f@family=cmtt` into the rest of the
  // document (and into the bibliography, whose entries then came out
  // typewriter-wrapped and malformed). Guard:
  // `cluster_package_guards::hyperlink_text_is_a_bounded_group`.
  DefConstructor!("\\hyperlink Semiverbatim {}",
  "<ltx:ref idref='#id'>#2</ltx:ref>",
  enter_horizontal => true,
  bounded => true,
  sizer => "#2",
  properties => sub[args] {
    let name = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    Ok(stored_map!("id" => clean_id(&name)))
  });
  DefMacro!("\\hyper@@link{}{}{}", "\\hyperlink{#2}{#3}");
  Ok(())
}

/// `anchor`, the call of a destination short of its text, and the `text`: a point destination and then the text, as
/// hyperref.sty:4805-4811 has it, in math, in an alignment's cell and where the text is no piece of its own
/// ([`closes_what_it_opens`]; 1312.7645, 2607.05509); elsewhere the anchor holds the text.
fn target_and_text(anchor: Vec<Token>, text: Tokens) -> Result<Tokens> {
  let mut point = anchor.clone();
  push_braced(&mut point, Tokens!());
  point.extend(text.unlist_ref().iter().copied());
  if stands_in_a_cell() || !closes_what_it_opens(&text) {
    return Ok(Tokens::new(point));
  }
  let mut holding = anchor;
  push_braced(&mut holding, text);
  let mut call =
    TokenizeInternal!(r"\relax\ifmmode\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi")
      .unlist();
  push_braced(&mut call, Tokens::new(point));
  push_braced(&mut call, Tokens::new(holding));
  Ok(Tokens::new(call))
}

fn push_braced(call: &mut Vec<Token>, argument: Tokens) {
  call.push(T_BEGIN!());
  call.extend(argument.unlist());
  call.push(T_END!());
}

/// Does `text`, read outside math, close each environment, formula and group it opens, and none it did not open? Only what
/// stands in no braces of its own counts; a `$$` is one sign (tex.web §1138).
fn closes_what_it_opens(text: &Tokens) -> bool {
  let pairs = [
    (r"\begin", r"\end"),
    (r"\[", r"\]"),
    (r"\(", r"\)"),
    (r"\begingroup", r"\endgroup"),
    (r"\bgroup", r"\egroup"),
  ]
  .map(|(opener, closer)| (T_CS!(opener), T_CS!(closer)));
  let mut open = [0; 5];
  let mut formula: Option<usize> = None;
  let mut braces = 0;
  let mut tokens = text.unlist_ref().iter().peekable();
  while let Some(token) = tokens.next() {
    match token.get_catcode() {
      Catcode::BEGIN => braces += 1,
      Catcode::END => braces -= 1,
      _ if braces > 0 => {},
      Catcode::MATH => {
        let mut signs = 1;
        while signs < formula.unwrap_or(2)
          && tokens
            .next_if(|next| next.get_catcode() == Catcode::MATH)
            .is_some()
        {
          signs += 1;
        }
        formula = formula.is_none().then_some(signs);
      },
      Catcode::CS => {
        for ((opener, closer), open) in pairs.iter().zip(&mut open) {
          if x_equals(token, opener) {
            *open += 1;
          } else if x_equals(token, closer) {
            *open -= 1;
          }
          if *open < 0 {
            return false;
          }
        }
      },
      _ => {},
    }
  }
  formula.is_none() && open == [0; 5]
}

/// Whether an `&` or `\\` read next ends an alignment's cell: no `{` of the cell is open in the input (the alignment count 0,
/// tex.web §309, or 1000000 at the cell's start, §785, §788). A command's argument there counts, its braces read already.
fn stands_in_a_cell() -> bool {
  has_reading_alignment() && matches!(align_group_count(), 0 | 1000000)
}

/// `\hypertarget` with its constructor and `\phantomsection`: the binding's, and the ar5iv preload's provide on first use
/// (OXIDIZED_DESIGN #588; 0807.4242).
pub fn define_hyper_targets() -> Result<()> {
  // The anchor itself is a zero-size whatsit (hyperref.sty:5121 `\hyper@@anchor`); only the text is
  // typeset. Without a sizer the name was measured as text (Whatsit's default sums every argument):
  // `\hbox{\hypertarget{averylongtargetname}{}}` was 91.2pt wide where pdflatex gives 0pt, and each
  // glossaries-extra target grew its tcolorbox by 10pt. Perl L266 has no sizer either
  // (KNOWN_PERL_ERRORS #393).
  // hyperref.sty:4805-4811 is not math-specific: with nesting off (its default, :323) it sets the
  // anchor and puts #2 after it in the current list (`\hyper@@anchor{#1}{\relax}#2`) in every mode.
  // The mode split is ours. In text, the anchor still holds its text (Perl's shape, above). In math,
  // #2 follows an empty anchor, because the anchor holds no math. So a brace-less call takes one
  // token there (`\hypertarget{e1}` before `\left( \frac{n}{p}\right)`, 2606.15438: its `\left(`
  // read as the target's own text was closed at that argument's end, and the real `\right)` was
  // "Extra").
  // #2 is placed after the conditional, not inside it. hyperref's own #2 sits before `\fi`, so a
  // brace-less `\hypertarget{e1}\frac{n}{p}` has `\frac` read `\fi` as its numerator (pdflatex:
  // an empty-over-n fraction, then p).
  // `\ifmmode` is tested when the macro expands, so inside an `\edef` the expansion-time mode decides. `\relax` comes
  // first, as amstex.tex:72's `\RIfM@`: at an alignment cell's start TeX is still expanding in search of `\omit`, before
  // the cell's math begins, so without it a row-initial call in `align`/`aligned`/`array` took the text branch and
  // its brace-less `\left(` was closed at the argument's end ("Extra \right.").
  // An `&` or `\\` of the enclosing table in the text, or in a macro of it, ends a cell or a row there too (1512.07304).
  DefMacro!("\\hypertarget Semiverbatim {}", sub[(name, text)] {
    let mut anchor = vec![T_CS!("\\lx@hypertarget")];
    push_braced(&mut anchor, name);
    target_and_text(anchor, text)
  });
  DefConstructor!("\\lx@hypertarget Semiverbatim {}",
  sub[document, args, props] {
    anchor_own_text(document, &prop_string!(props, "id"), args[1].as_ref())?;
  },
  properties => sub[args] {
    let name = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    Ok(stored_map!("id" => clean_id(&name)))
  }, sizer => "#2", reversion => "\\hypertarget{#1}{#2}");

  // # Should create an anchor with automatically chosen name;
  // # But it's to be used where LaTeXML already would have created an anchor & link...
  // # Should leverage
  DefMacro!("\\phantomsection", None);
  Ok(())
}

/// `\autoref` and the autoref tag every numbered target builds from then on (`type_tag_formatter`): the binding's, and
/// the ar5iv preload's provide on first use (OXIDIZED_DESIGN #588; 0803.2070).
pub fn define_autoref() -> Result<()> {
  // This only approximates the "contextual label" that should precede the number,
  // and ignores the user-definable macros.
  // But, we normally defer such bookkeeping until postprocessing....sigh
  // TODO: The star forms prevent nested double links.
  // Perl hyperref.sty.ltxml:367-370 `enterHorizontal => 1` (hyperref.sty:8202-8204
  // `\NewDocumentCommand\autoref{s}{\leavevmode…}`): a paragraph-initial `\autoref` starts the
  // paragraph, so the space after it is an inter-word space, not skipped in vertical mode
  // (tex.web §1045; 33 papers of the 3,003-paper A/B, witness 2605.02640).
  // A label only another document holds prints what hyperref prints there from the text and anchor xr imported for it
  // (`external_autoref_text`).
  DefConstructor!("\\autoref OptionalMatch:* Semiverbatim",
  "?#reftext(<ltx:ref class='#refclass' show='autoref' labelref='#label' ?#refhref(href='#refhref')() _force_font='true'>\
   #reftext</ltx:ref>)(<ltx:ref ?#1(class='ltx_refmacro_autoref ltx_nolink')(class='ltx_refmacro_autoref')
    show='autoref' labelref='#label' _force_font='true'/>)",
  enter_horizontal => true,
  properties => sub[args] {
    let refarg = &args[1];
    let label = clean_label(&refarg.as_ref().unwrap().to_string(), None).to_string();
    let mut props = stored_map!("label" => label.clone());
    if let Some(text) = external_autoref_text(&label)? {
      let star = args[0].is_some();
      external_ref_properties_with(&label, star, text, &mut props);
      let class = if star {
        "ltx_refmacro_autoref ltx_nolink ltx_ref_external"
      } else {
        "ltx_refmacro_autoref ltx_ref_external"
      };
      props.insert("refclass", Stored::String(pin(class)));
    }
    Ok(props)
  });

  // Surpass-perl: mirror real hyperref's `\HyRef@autosetref` /
  // `\HyRef@testreftype` (hyperref.sty:8211-8268) rather than Perl LaTeXML's
  // simplified `\lx@autorefnum@@` (hyperref.sty.ltxml:373-382). Real hyperref
  // feeds the autoref text as
  //     \<type>autorefname  <ACTIVE ~>  <number>  \null
  // where the separator is the ACTIVE `~` (catcode 13, `\noexpand~`, line 8247)
  // and a trailing `\null` (line 8226) terminates it. That exact shape is what
  // the documented delimited-argument idiom
  //     \def\equationautorefname~#1\null{(#1)\null}
  // consumes to wrap the number in parens → `(1.1)`. Perl LaTeXML used
  // `\nobreakspace` (a control sequence, not the active `~`) with no trailing
  // `\null`, so the idiom's `~` delimiter never matched and its `\null`
  // terminator was never found — BOTH engines emitted the broken `() 1.1`.
  // Active `~` is bound to `\lx@NBSP` (same nbsp `\u{00A0}`@0.333em as
  // `\nobreakspace`→`\lx@nobreakspace`), so the default `Equation 1.1` /
  // `section 1` rendering is unchanged; the trailing `\null` (=`\hbox{}`)
  // digests to nothing. Witness: ar5iv #607 (arXiv 2607.12124).
  // See docs/parity/OXIDIZED_DESIGN.md.
  // The name is hyperref's `\HyRef@testreftype` (hyperref.sty:8236-8278) on the anchor's type, which is the counter:
  // `\<ctr>autorefname`, `\<ctr>name`, then both with a trailing `*` stripped, else none — so a proposition numbered
  // with `[theorem]` is a "Theorem" (2605.01034, 2605.28533, 2605.30447) and `\newtheorem{lemma}{\lemmaname}` a
  // "Lemma". The environment's own `\<type>autorefname` comes first: the target is named when it is numbered (user
  // ruling 2026-10-02), so an author's `\claimautorefname` names a claim that shares the theorem counter, where
  // pdflatex says "Theorem". An alias counter (aliascnt's `\newaliascnt`, llncs.cls v2.16+'s `\@spothm`:
  // `register_counter_alias`) is the counter `\refstepcounter` is passed, so hyperref's type is the alias and the
  // names are its own: "Lemma 2" under llncs's envcountsame (2202.10090), and no name for an aliascnt lemma without a
  // `\lemmaautorefname`/`\lemmaname`, as pdflatex prints it; the root's "Theorem" never.
  // plain.tex's `\null`, which the autoref tag runs whatever the document made of `\null` (below)
  DefMacro!("\\lx@autoref@null", "\\hbox{}");
  DefMacro!("\\lx@autorefnum@@{}", sub[(ttype)] {
    autoref_tag(&ttype.unwrap().to_string(), false)
  });

  AssignMapping!("type_tag_formatter", "autoref" => "\\lx@autorefnum@@");
  // The name is typeset only where an `\autoref` prints it (hyperref.sty:8202-8278): its diagnostics wait for that
  // (`\lx@tag@intags@held`, ruling 7e).
  AssignMapping!("type_tag_deferred", "autoref" => true);
  Ok(())
}

/// The text `\autoref` prints for a target of type `type_s`: hyperref's name, its `~`, the number. Under `capital`
/// (thm-autoref's `\Autoref`, thm-autoref.sty:60-95) the name is the type's `\<type>Autorefname`, and a type without
/// one has no text: `\Autoref` prints `\autoref`'s there (`\HyRef@Testreftype`).
pub(crate) fn autoref_tag(type_s: &str, capital: bool) -> Result<Tokens> {
  let counter_str = with_mapping("counter_for_type", type_s, |mapping_opt| {
    mapping_opt.map(ToString::to_string)
  })
  .unwrap_or_else(|| type_s.to_string());
  let name_type = if is_counter_alias(type_s) {
    type_s
  } else {
    &counter_str
  };
  let unstarred = name_type.strip_suffix('*').unwrap_or(name_type);
  if capital {
    let Some(name) = [s!("\\{type_s}Autorefname"), s!("\\{name_type}Autorefname")]
      .into_iter()
      .find(|cs| is_defined(cs))
    else {
      return Ok(Tokens::new(Vec::new()));
    };
    return autoref_tag_with_name(Some(name), &counter_str);
  }
  // A `\<ctr>name` that is no name noun — a drawing command sharing the spelling, argumentation.sty:403 `\afname`
  // — is not run, as for the other tags (`\iflx@namenoun`, KNOWN_PERL_ERRORS #194): at every target it drew a
  // `\node` outside a picture (argumentation-doc, sweep #136). The `*autorefname`s are hyperref's own and may
  // read their `~#1\null` themselves (`\def\equationautorefname~#1\null{(#1)\null}`, DIVERGENCES #98), so they
  // are taken as they are, unless they name themselves (`names_itself`).
  let name = [
    s!("\\{type_s}autorefname"),
    s!("\\{name_type}autorefname"),
    s!("\\{name_type}name"),
    s!("\\{unstarred}autorefname"),
    s!("\\{unstarred}name"),
  ]
  .into_iter()
  .find(|cs| is_defined(cs));
  autoref_tag_with_name(name, &counter_str)
}

/// hyperref's autoref text from the `name` its `\HyRef@testreftype` found (none: the number alone).
fn autoref_tag_with_name(name: Option<String>, counter_str: &str) -> Result<Tokens> {
  // The trailing `\null` is the kernel's empty box whatever the author made of it (`\lx@autoref@null`): this text is
  // built at every target, where pdflatex runs `\null` only where an `\autoref` prints, so `\def\null0{…}` hiding a
  // subsection (1501.00090) ran its `\subsection` in every `\section`'s tag, a Fatal recursion. The token still ends
  // a name's `~#1\null` argument, a delimiter being matched by the token. The document's `\null` is saved and put
  // back by `\let`, with no group, which a name opening a `\bgroup` would meet (78j).
  let mut tokens = vec![
    T_CS!("\\let"),
    T_CS!("\\lx@autoref@savednull"),
    T_CS!("\\null"),
    T_CS!("\\let"),
    T_CS!("\\null"),
    T_CS!("\\lx@autoref@null"),
  ];
  tokens.extend(match name {
    // A name whose definition names itself (`\renewcommand{\subsectionautorefname}{\sf \subsectionautorefname}`) is
    // not run: pdflatex loops on it only where an `\autoref` prints it, ours at every target (a Fatal at the first
    // `\subsection`; 2205.00761, 2103.03515, 2408.15153, 1807.07417, 2208.01343); the same through an alias, hyperref's
    // own `\enumiautorefname` → `\itemautorefname` (`names_itself`). Its Error (`\lx@selfnamed`) is held as the name's are.
    Some(cs) if names_itself(T_CS!(&cs)) => {
      vec![T_CS!("\\lx@selfnamed"), T_CS!(cs), T_ACTIVE!('~')]
    },
    Some(cs)
      if cs.ends_with("autorefname") || cs.ends_with("Autorefname") || is_name_noun_cs(&cs) =>
    {
      vec![T_CS!(cs), T_ACTIVE!('~')]
    },
    // hyperref sets the first defined name before the `~` whatever it is: amsthm's `\let\thmname\@iden`
    // (amsthm.sty:152) takes the `~` and prints it back, "~1.1", as here; the name itself is not run, since it is
    // built at every target (DIVERGENCES #418): a text-bearing name that takes a required argument prints its text
    // in pdflatex ("Hh1") and " 1" here, traded for never running a drawing command.
    Some(_) => vec![T_ACTIVE!('~')],
    None => Vec::new(),
  });

  let pcounter = T_CS!(s!("\\p@{counter_str}",));
  let thecounter = T_CS!(s!("\\the{counter_str}"));
  if lookup_definition(&pcounter)?.is_some() {
    tokens.push(pcounter);
  }
  tokens.push(thecounter);
  tokens.extend([
    T_CS!("\\null"),
    T_CS!("\\let"),
    T_CS!("\\null"),
    T_CS!("\\lx@autoref@savednull"),
  ]);
  Ok(Tokens::new(tokens))
}

/// The bookmark commands, which make nothing outside a PDF: the binding's, and the ar5iv preload's provide on first use
/// (OXIDIZED_DESIGN #588).
pub fn define_pdfbookmarks() -> Result<()> {
  def_macro_noop("\\pdfbookmark[]{}{}")?;
  // hyperref.sty:2077 `\def\Hy@writebookmark#1#2#3#4#5{}` — the driver-less
  // default a class may call directly (shtthesis.cls; Perl lacks it too).
  RawTeX!(r"\def\Hy@writebookmark#1#2#3#4#5{}");
  def_macro_noop("\\currentpdfbookmark{}{}")?;
  def_macro_noop("\\subpdfbookmark{}{}")?;
  def_macro_noop("\\belowpdfbookmark{}{}")?;
  Ok(())
}

/// hyperref's English `\<type>autorefname`s, only where nothing (a class, the document, a language) set one: the
/// binding's, and the ar5iv preload's provide on first use with `\autoref` (OXIDIZED_DESIGN #588).
pub fn define_autoref_names() -> Result<()> {
  RawTeX!(
    r"% hyperref.sty:8293-8312: the English names, only where nothing (a class, the document, a language) set one.
\providecommand*\AMSautorefname{\equationautorefname}
\providecommand*\Hfootnoteautorefname{\footnoteautorefname}
\providecommand*\Itemautorefname{\itemautorefname}
\providecommand*\itemautorefname{item}
\providecommand*\equationautorefname{Equation}
\providecommand*\footnoteautorefname{footnote}
\providecommand*\itemautorefname{item}
\providecommand*\figureautorefname{Figure}
\providecommand*\tableautorefname{Table}
\providecommand*\partautorefname{Part}
\providecommand*\appendixautorefname{Appendix}
\providecommand*\chapterautorefname{chapter}
\providecommand*\sectionautorefname{section}
\providecommand*\subsectionautorefname{subsection}
\providecommand*\subsubsectionautorefname{subsubsection}
\providecommand*\paragraphautorefname{paragraph}
\providecommand*\subparagraphautorefname{subparagraph}
\providecommand*\FancyVerbLineautorefname{line}
\providecommand*\theoremautorefname{Theorem}
\providecommand*\pageautorefname{page}"
  );
  Ok(())
}
