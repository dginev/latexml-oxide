//! Stub for CEUR-WS ceurart.cls.
//!
//! ceurart.cls is built on top of scrartcl + expl3/xparse. The class
//! defines `\sep` via `\tex_def:D \sep{\unskip,}` inside an expl3 block,
//! which our raw-load can't reliably execute. Most user-facing
//! frontmatter macros (`\ead`, `\fnmark`, etc.) use `\NewDocumentCommand`
//! with expl3 bodies that don't fully unfurl either.
//!
//! Provide content-preserving stubs that route the author-supplied text
//! into either frontmatter notes (\tnotetext, \fntext, \cortext) or
//! contact entries (\ead, \orcidauthor), so no body material is dropped.
//!
//! Witness: 2501.13802, 2501.14238, 2501.16855, 2501.17381, 2502.01404,
//! 2502.02753, 2502.06743 — all `Error:undefined:\sep`.
//!
//! The base class is the one ceurart.cls loads, scrartcl (OXIDIZED_DESIGN_DIVERGENCES #736): the paper's copy, read
//! after the binding, finds it loaded, so its own `\LoadClass{scrartcl}` is a repeat and its KOMA calls
//! (`\KOMAoptions{DIV=10}`, :63-68) meet KOMA (2509.11496, 2608.23214, 2310.02658, 2505.16276). OmniBus, the base
//! this binding had before, is provided over it ([`provide_over_base_class`]): its `{keywords}` environment and the
//! frontmatter setters scrartcl leaves undefined.
use latexml_package::{package::omnibus_cls::provide_over_base_class, prelude::*};

LoadDefinitions!({
  // ceurart.cls:50-62: its own options (the layout and review switches) and every other option passed to scrartcl,
  // with `a4paper,twoside=false`, then `\LoadClass{scrartcl}`.
  for option in [
    "twocolumn",
    "hf",
    "singleblind",
    "doubleblind",
    "longmktitle",
    "final",
    "review",
  ] {
    DeclareOption!(option, None);
  }
  DeclareOption!(None, {
    Digest!("\\PassOptionsToClass{\\CurrentOption}{scrartcl}")?;
  });
  Digest!("\\PassOptionsToClass{a4paper,twoside=false}{scrartcl}")?;
  ProcessOptions!();
  LoadClass!("scrartcl");
  // ceurart.cls:2000
  latexml_package::engine::latex_constructs::declare_body_notes_in_arabic()?;
  provide_over_base_class()?;
  RequirePackage!("amsmath");
  RequirePackage!("amssymb");
  RequirePackage!("hyperref");
  RequirePackage!("xcolor");
  RequirePackage!("graphicx");
  RequirePackage!("etoolbox");
  RequirePackage!("booktabs");
  RequirePackage!("makecell");
  RequirePackage!("multirow");
  RequirePackage!("array");
  // ceurart.cls:88 `\RequirePackage{booktabs,makecell,multirow,array,colortbl,dcolumn,stfloats}` (every sampled copy):
  // papers shade cells with `\cellcolor` without loading colortbl (23 of run 353 with it undefined: 2212.08130,
  // 2212.10039, 2303.14461).
  RequirePackage!("colortbl");
  RequirePackage!("dcolumn");
  RequirePackage!("stfloats");
  RequirePackage!("xspace");
  RequirePackage!("calc");
  RequirePackage!("natbib");

  // The core separator — used in author/affiliation/keyword lists.
  DefMacro!("\\sep", ",");

  // Title notes / footnotes / corresp marks: route the user-supplied
  // text into ltx:note frontmatter so it's preserved in the XML output.
  // The optional [label] is ignored (LaTeXML auto-numbers notes).
  DefMacro!(
    "\\tnotetext[]{}",
    "\\@add@frontmatter{ltx:note}[role=titlenote]{#2}"
  );
  DefMacro!(
    "\\fntext[]{}",
    "\\@add@frontmatter{ltx:note}[role=footnote]{#2}"
  );
  DefMacro!(
    "\\cortext[]{}",
    "\\@add@frontmatter{ltx:note}[role=corresp]{#2}"
  );
  DefMacro!("\\nonumnote{}", "\\@add@frontmatter{ltx:note}{#1}");
  DefMacro!(
    "\\nonumtnotetext{}",
    "\\@add@frontmatter{ltx:note}[role=titlenote]{#1}"
  );

  // Mark macros: emit a footnote-like superscript with the optional
  // label preserved (defaults to empty if none provided).
  DefMacro!("\\tnotemark[]", "\\textsuperscript{#1}");
  DefMacro!("\\tnoteref[]{}", "\\textsuperscript{#2}");
  DefMacro!("\\fnmark[]", "\\textsuperscript{#1}");
  DefMacro!("\\fnref[]{}", "\\textsuperscript{#2}");
  DefMacro!("\\cormark[]", "\\textsuperscript{*#1}");
  DefMacro!("\\corref[]", "\\textsuperscript{*#1}");

  // Affiliation / address: ceurart.cls:1477 `\address[label]{text}[keys]` is
  // the affiliation of the authors whose `\author[labels]` name that label.
  // Routed as Perl routes aas affiliations (aas_support.sty.ltxml:118
  // `\lx@add@affiliation`), with the label matched against the creators'
  // annotations (the elsarticle mechanism, elsart_support_core.sty.ltxml:38-42),
  // so each lands as a `<contact role="affiliation">` inside its `<creator>`
  // instead of a document-level `<note>` (witness arXiv 2511.11770). Guard:
  // `binding_singletons_56::ceurart_contacts_attach_to_creators`.
  DefMacro!("\\affiliation[]{}", "\\lx@add@affiliation[label={#1}]{#2}");
  DefMacro!("\\address[]{}[]", "\\lx@add@affiliation[label={#1}]{#2}");

  // ceurart.cls:640-643 `\ead[opt]{addr}`: an email of the preceding author,
  // or its URL when an option is given (`\@uad`). Perl
  // aas_support.sty.ltxml:122 `\lx@add@email` (witness arXiv 2511.11770).
  DefMacro!(
    "\\ead[] Semiverbatim:typeset",
    "\\if\\relax\\detokenize{#1}\\relax\\lx@add@email{#2}\\else\\lx@add@url{#2}\\fi"
  );
  def_macro_noop("\\eadsep")?;
  def_macro_noop("\\eadauthor")?;

  // ceurart.cls L1247 `\RenewDocumentCommand\author{ O{} m O{} }` —
  // `\author[affil]{name}[orcid=…,email=…,url=…,…]`. The trailing keyval bracket
  // is the modern per-author metadata carrier. Our binding didn't define
  // `\author`, so it fell to OmniBus's `\author[]{}`, leaving the `[keyval]`
  // bracket unconsumed — it LEAKED as raw `orcid=…, email=…` text into the body.
  // Define the 3-arg form: route the name to a structured creator and parse the
  // keyval (ceurart.cls L1033-1061) so the content-bearing keys survive as
  // frontmatter notes (matching `\orcidauthor`/`\ead` above), while the
  // formatting/flag keys are gobbled — so `\setkeys` never hits an undefined
  // key. arXiv/html_feedback#6650, witness 2511.11770 (both authors'
  // `orcid=…,email=…` leaked).
  RequirePackage!("keyval");
  RawTeX!(
    r"\define@key{lx@ceur@au}{orcid}{\lx@add@orcid{#1}}%
\define@key{lx@ceur@au}{email}{\lx@add@email{#1}}%
\define@key{lx@ceur@au}{url}{\lx@add@url{#1}}%
\define@key{lx@ceur@au}{twitter}{\@add@frontmatter{ltx:note}[role=twitter]{#1}}%
\define@key{lx@ceur@au}{facebook}{\@add@frontmatter{ltx:note}[role=facebook]{#1}}%
\define@key{lx@ceur@au}{linkedin}{\@add@frontmatter{ltx:note}[role=linkedin]{#1}}%
\define@key{lx@ceur@au}{plus}{\@add@frontmatter{ltx:note}[role=gplus]{#1}}%
\define@key{lx@ceur@au}{gplus}{\@add@frontmatter{ltx:note}[role=gplus]{#1}}%
\define@key{lx@ceur@au}{prefix}{}\define@key{lx@ceur@au}{suffix}{}%
\define@key{lx@ceur@au}{degree}{}\define@key{lx@ceur@au}{role}{}%
\define@key{lx@ceur@au}{auid}{}\define@key{lx@ceur@au}{bioid}{}%
\define@key{lx@ceur@au}{alt}{}\define@key{lx@ceur@au}{style}{}%
\define@key{lx@ceur@au}{collab}{}\define@key{lx@ceur@au}{anon}{}%
\define@key{lx@ceur@au}{deceased}{}\define@key{lx@ceur@au}{type}{}"
  );
  DefMacro!(
    "\\author []{} []",
    "\\lx@add@creator[annotations={#1}]{#2}\\setkeys{lx@ceur@au}{#3}"
  );

  // ORCID/URL/email per-author. #1 is the author tag (cross-ref; ignored here);
  // #2 is the ORCID id. Route ORCID through `\lx@add@orcid` → `ltx:contact
  // [role=orcid]` → clickable orcid.org link + logo icon (vs a dagger note).
  // The contact attaches to the most-recent creator. html_feedback#6571.
  DefMacro!("\\orcidauthor{}{}", "\\lx@add@orcid{#2}");
  // ceurart.cls:665/689 `\urlauthor{url}{name}` / `\emailauthor{email}{name}`
  // (written to the .aux by `\ead`): the address is #1 (witness arXiv
  // 2511.11770).
  DefMacro!("\\urlauthor{}{}", "\\lx@add@url{#1}");
  DefMacro!("\\emailauthor{}{}", "\\lx@add@email{#1}");
  DefMacro!(
    "\\creditauthor{}{}",
    "\\@add@frontmatter{ltx:note}[role=credit]{#2}"
  );

  // "print*" commands typically emit a list of previously stashed
  // entries. Since our \ead/\orcidauthor/etc. already produce
  // frontmatter entries, these are now redundant — gobble cleanly.
  def_macro_noop("\\printcredits")?;
  def_macro_noop("\\printemails")?;
  def_macro_noop("\\printurls")?;
  def_macro_noop("\\printorcid")?;
  def_macro_noop("\\printtnotes")?;

  // Copyright year metadata. Author-supplied year goes to ltx:note.
  DefMacro!(
    "\\copyrightyear{}",
    "\\@add@frontmatter{ltx:note}[role=copyrightyear]{#1}"
  );

  // Subtitle — emit as a creator / extra-title fragment.
  DefMacro!("\\subtitle{}", "\\@add@frontmatter{ltx:subtitle}{#1}");
  // ceurart.cls:381-500 `\title[mode=<mode>]{…}`: every call adds a line to the title block (`\g_ceur_title_seq`, printed
  // in order by `\@title`), styled by its mode — `title` (the default, `O{mode = title}`), `sub`, `alt`, `trans`,
  // `transsub`, `ascii` — and `\subtitle{…}` is `\title[mode=sub]{…}` (:500). The optional argument is that key list,
  // never a short title. The main title is the `title` one; a `sub` call is the subtitle, a translated one a note, as
  // acmart's `\translatedtitle`/`\translatedsubtitle` (acmart_cls.rs). Under the kernel `\title` (locked; the copy's
  // `\RenewDocumentCommand\title` is refused) a `\title[mode=sub]{…}` replaced the main title (19 of the 112 ceurart
  // papers of 2506+2509: 2509.11496, 2509.11492).
  Let!("\\lx@ceur@title", "\\title");
  DefMacro!("\\title[]{}", sub[(keys, text)] {
    let mode = keys.as_ref().and_then(|keys| ceur_title_mode(&keys.to_string()));
    let head = match mode.as_deref() {
      Some("sub") => "\\@add@frontmatter{ltx:subtitle}",
      Some("transsub") => "\\@add@frontmatter{ltx:note}[role=translatedsubtitle]",
      Some("trans") => "\\@add@frontmatter{ltx:note}[role=translatedtitle]",
      Some("alt") => "\\@add@frontmatter{ltx:note}[role=alternativetitle]",
      Some("ascii") => "\\@add@frontmatter{ltx:note}[role=asciititle]",
      _ => "\\lx@ceur@title",
    };
    let mut out = TokenizeInternal!(head).unlist();
    out.push(T_BEGIN!());
    out.extend(text.unlist());
    out.push(T_END!());
    Ok(Tokens::new(out))
  }, locked => true);

  // CEUR-WS conference metadata. These DO carry author content (event
  // name, date, location, etc.) — preserve as ltx:note frontmatter.
  DefMacro!(
    "\\conference{}",
    "\\@add@frontmatter{ltx:note}[role=venue]{#1}"
  );
  DefMacro!(
    "\\copyrightclause{}",
    "\\@add@frontmatter{ltx:note}[role=copyright]{#1}"
  );
  DefMacro!(
    "\\ceurConference[]{}{}{}{}",
    "\\@add@frontmatter{ltx:note}[role=venue]{#2 #3 #4 #5}"
  );
  DefMacro!(
    "\\ceurEditors{}",
    "\\@add@frontmatter{ltx:note}[role=editors]{#1}"
  );
  DefMacro!(
    "\\ceurAuthors{}",
    "\\@add@frontmatter{ltx:note}[role=editors]{#1}"
  );
  DefMacro!(
    "\\ceurTitle{}",
    "\\@add@frontmatter{ltx:note}[role=ceur-title]{#1}"
  );
  DefMacro!(
    "\\ceurVolumeNr{}",
    "\\@add@frontmatter{ltx:note}[role=volume]{#1}"
  );
  DefMacro!("\\ceurLabel{}", "\\label{#1}");
  DefMacro!("\\ceurRef{}", "\\ref{#1}");
  DefMacro!(
    "\\ceurpubyear{}",
    "\\@add@frontmatter{ltx:note}[role=year]{#1}"
  );
  DefMacro!(
    "\\ceurwsurl{}",
    "\\@add@frontmatter{ltx:note}[role=url]{#1}"
  );
  DefMacro!(
    "\\ceurvolnr{}",
    "\\@add@frontmatter{ltx:note}[role=volume]{#1}"
  );
});

/// The `mode` key of a ceurart `\title[<keys>]` (ceurart.cls:381-382, a `.choice:`), trimmed; `None` without one.
fn ceur_title_mode(keys: &str) -> Option<String> {
  keys.split(',').find_map(|pair| {
    let (key, value) = pair.split_once('=')?;
    (key.trim() == "mode").then(|| value.trim().to_string())
  })
}
