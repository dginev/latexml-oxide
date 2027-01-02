//! elsart_support_core.sty — Elsevier journal article support (core)
//! Perl: elsart_support_core.sty.ltxml — 191 lines
//! Shared by elsart.cls and elsarticle.cls
use latexml_core::definition::native;

use super::elsarticle_cls::els_settle_note_labels;
use crate::{
  acknowledgements::headed_by, engine::base_utilities::reading_author_fields, prelude::*,
};

/// This binding's frontmatter conventions (the observer's, OXIDIZED_DESIGN_DIVERGENCES #837), declared at its load
/// (`declare_frontmatter_conventions`, user ruling 2026-10-28: each binding declares its own): the kernel's reading,
/// written (97e, OD #948), for the `\author[keys]{…}` of elsarticle, elsart and the classes keeping this binding's
/// (entics, arxbj; not autart, which loads OmniBus, its own `\address` and its own copy of the `\thanks`/`\thanksref`
/// pair — an unlabelled `\thanks` stays a document note there — autart_cls.rs, and only this binding's keyword markup): their title prints its notes in the body's arabic `\thefootnote` (elsarticle.cls:819, :836
/// `\gdef\thefootnote{\arabic{footnote}}`, no `\@fnsymbol` in its `\maketitle`; elsart.cls v2.18 :1107-1108
/// `\xarabic{footnote}` for the authors' notes), so `M.~Pesce-Rollins\footnotemark[1]` shows "1", not the kernel's "∗";
/// and an `\address[key]`/`\affiliation[key]` key is never printed — the class prints the entry's place, `\theaffn`
/// (elsarticle.cls:656-662), `\theaddress` (elsart.cls :1135-1164) —, so no footnote's mark answers it (`keyed_labels`;
/// 1108.0201's `\address[*]{current address}`, which pdflatex prints "bb current address" and no author requests); the
/// authors' keys do, and a mark typed by hand, as keys in order spell the places printed (0907.5014). Not handled (rare):
/// old elsart's proofing switch prints the key itself (`\if@Elproofing \def\@eltag{#4}`, elsart.cls v2.12 :1026), where
/// `keyed_labels` is wrong
pub const FRONTMATTER_CONVENTIONS: FmConventions = FmConventions {
  name: "elsart",
  binding: "elsart_support_core.sty",
  title_marks: FmTitleMarks::Body,
  keyed_labels: true,
  // (elsarticle's title page prints `\elsauthors`, never `\@author`, a setter of its own there: elsarticle.cls:247-288,
  // :805, :848 — a document's tail on `\@author` prints nowhere, FX27b; not old elsart.cls's, unverified)
  title_page: FmTitlePageDecl {
    author: FmAuthorPage::Own(&["elsarticle.cls"]),
    // (its `\maketitle` never runs `\@maketitle`, `\elsarticleprelims\pprintMaketitle` and its journal variants:
    // elsarticle.cls:918-989; a document's own prints nowhere, TP1b)
    maketitle_runs: &[(
      "elsarticle.cls",
      FmMaketitleRuns::Never,
      "elsarticle.cls:918-989",
    )],
    ..FM_KERNEL_CONVENTIONS.title_page
  },
  cite: "elsarticle.cls:656-662, :819, :836; elsart.cls v2.18 :1107-1108, :1135-1164; OD #948 (1108.0201)",
  ..FM_KERNEL_CONVENTIONS
};

#[rustfmt::skip]
LoadDefinitions!({
  // (this binding's frontmatter conventions, first: OXIDIZED_DESIGN_DIVERGENCES #837)
  declare_frontmatter_conventions(&FRONTMATTER_CONVENTIONS);
  // Frontmatter environment (Perl PR #2767)
  DefPrimitive!(T_CS!("\\begin{frontmatter}"), None, None);
  // (run by name, as documents extend it: 2606.06896; Perl has the environment's end alone. Not while `\frontmatter` is
  // the document's: `\begin{frontmatter}` runs none of it, and its `\end{center}` would stand alone)
  Let!("\\endfrontmatter", "\\@empty");
  DefMacro!(T_CS!("\\end{frontmatter}"), None, r"\ifx\frontmatter\@empty\expandafter\endfrontmatter\fi");
  // The environment's begin macro, which `\newenvironment{frontmatter}{}{\maketitle}` (elsarticle.cls:1303) defines
  // empty: a bare `\frontmatter` before `\maketitle` is a no-op (1111.1604, 2007.04268, 1309.1731), as OmniBus's.
  Let!("\\frontmatter", "\\@empty");
  // Locked against the class and package files, as the kernel's `\endabstract` (sect05.rs): a journal style's copy runs
  // elsart.cls's internals, which are not here (yjsco.sty:206: math0510615, 0708.3431, 1109.3656; adnd.sty:354: 0904.2362,
  // 0905.2086, 0907.1629, 0909.0864).
  AssignValue!("\\frontmatter:locked@files" => true, Some(Scope::Global));
  AssignValue!("\\endfrontmatter:locked@files" => true, Some(Scope::Global));

  // The author block: elsart.cls's, elsarticle.cls's and ifacconf.cls's (`define_author_block`).
  define_author_block()?;
  DefMacro!("\\corauthref{}", "\\lx@request@frontmatter@annotation[corauth]{#1}");
  DefMacro!("\\corauth OptionalSemiverbatim {}",
    "\\lx@add@contact[label={corauth:#1},role=correspondent]{#2}");
  // \ead[kind]{address} gives the preceding \author (no marks used) an address ([`ead_contact`]), set in typewriter
  // type (elsarticle.cls:215-219 `{\ttfamily\expandafter\strip@prefix\meaning\@@tmp}`, :232-235 a `[url]`'s;
  // 1601.03650 `vuongbv_56@…`)
  DefMacro!("\\ead [] Semiverbatim:typeset", sub[(kind, address)] { ead_contact(kind.as_ref(), address) });
  // \affiliation[label]{text-OR-keyvals} !!  (Perl PR #2767)
  DefMacro!("\\affiliation OptionalSemiverbatim {}",
    "\\lx@els@record@place{#1}\\lx@els@shared{\\lx@add@contact[label={#1},role=affiliation]}\
     {\\lx@add@contact[label={#1},role=affiliation,annotate=run]}{\\lx@els@parse@affiliation{#2}}");

  // The affiliation as the class prints it from its `stm/affiliation` keys ([`stm_affiliation`]).
  DefMacro!("\\lx@els@parse@affiliation {}", sub[(raw)] { stm_affiliation(raw, true) });

  // These pairs add various contact information to authors.  (Perl PR #2767)
  // The \<XXX>ref forms are used within the \author text to anchor the connection
  // the \<XXX>text forms supply the text (& and role) for the contact that will be attached.
  // (a `\corref` outside an `\author`'s name recorded where it is read, one inside it by `\lx@els@record@author`)
  // (an outside one recorded with the group level it is read at, for elsarticle's first name: `ELS_OUTSIDE`)
  DefMacro!("\\corref{}",     "\\lx@els@record@corref{#1}\\lx@els@request{cor}{#1}");
  DefPrimitive!("\\lx@els@record@corref{}", sub[(key)] {
    let key = key.to_string();
    if !reading_author_fields() {
      els_read_mark_key("corref", &key);
    }
    record_els_cor_key(&key);
    record_els_mark("cor", &key);
  });
  // (elsarticle's `\cormark[k]` records the key alone: it prints its ∗ where it is read and sets no `\@corref`
  // (elsarticle.cls:174-176), so one outside a name marks no name)
  DefPrimitive!("\\lx@els@record@cormark{}", sub[(key)] {
    let key = key.to_string();
    if !reading_author_fields() {
      els_read_mark_key("cormark", &key);
    }
    record_els_cor_key(&key);
  });
  // (the annotation a `\corref`/`\cormark` requests: none for elsarticle's key list, which prints no mark, `els_mark_list`;
  // a key with a comma that names an entry is one label, `els_label_key`)
  DefMacro!("\\lx@els@request{}{}", sub[(kind, keys)] {
    let whole = keys.to_string();
    if !lookup_bool(ELS_NOTE_LABELS) || !whole.contains(',') {
      return Ok(Invocation!(T_CS!("\\lx@request@frontmatter@annotation"), vec![Some(kind), Some(keys)]));
    }
    if els_mark_list(&whole) {
      return Ok(Tokens::default());
    }
    let key = Tokens::new(ExplodeText!(&els_label_key(&whole)));
    Ok(Invocation!(T_CS!("\\lx@request@frontmatter@annotation"), vec![Some(kind), Some(key)]))
  });
  DefMacro!("\\fnref{}",      "\\lx@els@record@fnref{#1}\\lx@request@frontmatter@annotation[fn]{#1}");
  DefPrimitive!("\\lx@els@record@fnref{}", sub[(keys)] {
    let keys = keys.to_string();
    record_els_mark("fn", &keys);
    keys.split(',').for_each(|key| set_els_route(key, "fn"));
  });
  DefMacro!("\\tnoteref{}",   "\\lx@request@frontmatter@annotation[tnote]{#1}"); // Possibly for title, not author?
  DefMacro!("\\cortext OptionalSemiverbatim {}",
    "\\lx@add@contact[label={cor:#1},role=correspondent]{#2}");
  DefMacro!("\\fntext OptionalSemiverbatim {}",
    "\\lx@add@contact[label={fn:#1},role=note]{#2}");
  DefMacro!("\\tnotetext OptionalSemiverbatim {}",
    "\\lx@add@contact[label={tnote:#1},role=note]{#2}"); // title note?

  // Title/metadata (Perl PR #2767)
  // \runauthor / \runtitle are running-header SHORT forms (real elsart.cls
  // L1235 just stores them for `\@oddhead`; never typeset in the body). Perl
  // gobbles both — layout-only and redundant with `\author`/`\title`. Prior
  // over-preservation digested the running-head content, so an author typo
  // (stray `\` before a name) hit undefined-CS. Witness 1503.06349.
  def_macro_noop("\\runauthor{}")?;
  def_macro_noop("\\runtitle{}")?;
  DefMacro!("\\subtitle{}", "\\lx@add@subtitle{#1}");
  DefMacro!("\\sep", "\\unskip,\\space");
  DefMacro!("\\received{}", "\\lx@add@date[role=received]{#1}");
  DefMacro!("\\revised{}", "\\lx@add@date[role=revised]{#1}");
  DefMacro!("\\accepted{}", "\\lx@add@date[role=accepted]{#1}");
  DefMacro!("\\communicated{}", "\\lx@add@date[role=communicated]{#1}");
  // No label, as elsart.cls prints none (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #921) (quant-ph0004056's copy): :1165-1168 the
  // dedication centred in italics, :1131 the article's type, :1080-1081 and :1203 the volume in "Article published in
  // J V (year) pages", the issue stored, not printed (elsarticle.cls defines none of the four). `\journal` below keeps
  // the role's label: what the class prints around it depends on the version (SYNC_STATUS, the 92e row).
  DefMacro!("\\dedicated{}", "\\lx@add@pubnote[role=dedication,name={}]{#1}");
  DefMacro!("\\presented{}", "\\lx@add@date[role=presented]{#1}");
  DefMacro!("\\articletype{}", "\\lx@add@pubnote[role=type,name={}]{#1}");
  DefMacro!("\\issue{}", "\\lx@add@pubnote[role=issue,name={}]{#1}");
  // elsarticle.cls:1301-1302 (TL v3.4c; elsart.cls v2.18:1215 alike): `\journal` stores the journal's name in
  // `\@journal`, empty until set (elsarticle.cls:1302 `\let\@journal\@empty`, after :32's "Elsevier Ltd" served its
  // `\ProvidesClass` line; elsart.cls keeps its publisher, v2.18:28 "Elsevier Science", which elsart_cls.rs sets), which
  // the class's first-page footer prints ("Preprint submitted to \@journal") and papers' own footers and title code read (run-347 inventory: 48 elsarticle papers, 32 with a copy of their own, 13 elsart;
  // 1212.6083, 1007.3192, 0812.4577): the frontmatter keeps it as a note, the store as the class keeps it.
  RawTeX!(r"\let\@journal\@empty");
  DefMacro!("\\journal{}", "\\gdef\\@journal{#1}\\lx@add@pubnote[role=journal]{#1}");
  DefMacro!("\\volume{}", "\\lx@add@pubnote[role=volume,name={}]{#1}");
  DefMacro!("\\pubyear{}", "\\lx@add@date[role=publication]{#1}");
  def_macro_noop("\\FullCopyrightText")?;
  DefMacro!("\\copyear{}", "\\lx@add@copyrightyear{#1}");
  DefMacro!("\\copyrightholder{}", "\\lx@add@copyrightholder{#1}");
  Let!("\\copyrightyear", "\\copyear");
  def_macro_noop("\\RUNART")?;
  def_macro_noop("\\RUNDATE")?;
  def_macro_noop("\\RUNJNL")?;
  // Round-34 surpass-Perl: company/article-id are author metadata.
  DefMacro!("\\company{}",
    "\\lx@add@frontmatter{ltx:note}[role=company]{#1}");
  DefMacro!("\\aid{}",
    "\\lx@add@frontmatter{ltx:note}[role=article-id]{#1}");
  def_macro_noop("\\ssdi{}{}")?;
  def_macro_noop("\\readRCS Until:$ Until:$")?;
  def_macro_noop("\\RCSdate")?;
  def_macro_noop("\\RCSfile")?;
  def_macro_noop("\\RCSversion")?;
  DefMacro!("\\firstpage{}",
    "\\lx@add@frontmatter{ltx:note}[role=firstpage]{#1}");
  DefMacro!("\\lastpage{}",
    "\\lx@add@frontmatter{ltx:note}[role=lastpage]{#1}");
  def_macro_noop("\\preface")?;
  def_macro_noop("\\theHaddress")?;
  def_macro_noop("\\theaddress")?;
  Let!("\\ESpagenumber", "\\arabic");

  // Acknowledgements — Perl L123-125, without the heading (elsart.cls `\def\ack{\section*{Acknowledgements}…`;
  // KNOWN_PERL_ERRORS #1691)
  DefConstructor!("\\ack", "<ltx:acknowledgements name='#name'>",
    properties => { headed_by(Tokenize!("Acknowledgements")) });
  // Perl "</ltx:acknowledgements>"; the end passes when a sectional unit closed it (OD #1275).
  DefConstructor!("\\endack", sub[document, _whatsit, _props] {
    engine::latex_constructs::end_acknowledgements(document, "ack")?;
  });

  // Acknowledgements tag — Perl L125
  // ltx:acknowledgements Tag (autoClose + inlist=toc) is global — set in
  // latex_constructs.rs (arXiv-fork 23771504 removed the binding-local copies).

  // Keywords — Perl L130-153 (`define_keyword_markup`, which autart.cls's binding shares: autart.cls carries
  // elsart.cls's `{keyword}`, autart.cls:1248-1258 of 1106.2518's copy).
  define_keyword_markup()?;

  // Document structure — Perl L158-163
  DefMacro!("\\theparagraph", "\\thesubsubsection.\\arabic{paragraph}");
  DefMacro!("\\thesubparagraph", "\\theparagraph.\\arabic{subparagraph}");

  // Per-section equation numbering — Perl L161-163.
  // Emit `\@addtoreset{equation}{section}` + per-section
  // `\theequation` when the `seceqn` class option is active.
  if lookup_bool("@seceqn") {
    RawTeX!(r"\@addtoreset{equation}{section}");
    DefMacro!("\\theequation", "\\thesection.\\arabic{equation}");
  }

  // Theorems — Perl elsart_support_core.sty.ltxml L200-204: `{thm}` is elsart.cls's, declared by elsart_support_sty.rs;
  // elsarticle.cls has none (its own `\newdefinition` :1154, `\newproof` :1200), so an elsarticle preamble's
  // `\newcommand{\thm}` stands (2212.01438; Perl gives elsarticle the `{thm}` too, KNOWN_PERL_ERRORS #965).
  Let!("\\newdefinition", "\\newtheorem");
  Let!("\\newproof", "\\newtheorem");

  // Registers — Perl L180-183
  DefRegister!("\\eqnarraycolsep" => Dimension!("1pt"));
  DefRegister!("\\eqnbaselineskip" => Glue!("14pt"));
  DefRegister!("\\eqnlineskip" => Glue!("2pt"));
  DefRegister!("\\eqntopsep" => Glue!("12pt"));

  // Figures — Perl L186-191
  def_macro_noop("\\printfigures{}")?;
  def_macro_noop("\\printtables{}")?;
  def_macro_noop("\\MARK{}")?;
  def_macro_noop("\\mpfootnotemark")?;

  // No `\note`: elsarticle.cls has none, entics.cls's is its `{note}` theorem (:504; old elsart's is its bibliography's,
  // elsart_support_sty.rs), so one a paper does not define is undefined, as in TeX, and a paper's own stands (2006.06087's
  // `\newcommand\note`). Perl's `DefMacro('\note{}', "<ltx:note>#1</ltx:note>")` (…core.sty.ltxml:222) prints the tags.

  // Float environment
  DefEnvironment!("{esmark}",  "#body");
  def_macro_noop("\\figmark{}{}")?;
  def_macro_noop("\\tabmark{}{}")?;

  // \qed (proof end-of-proof marker). Previously only in elsart_support
  // (NOT loaded by elsarticle.cls — only by elsart.cls), so plain
  // elsarticle papers using \qed got `Error:undefined:\qed`. Move the
  // def here so all elsart_*-loading classes (elsarticle + elsart)
  // have it. Witness 2306.02411 (elsarticle Pfaffian paper).
  DefMacro!("\\qed", "\\ltx@qed");
  // Sized as elsart.cls:457's `$\Box$` and TL elsarticle.cls:1238 `\hbox{}\hfill$\Box$` (`\Box` from latexsym — lasy10
  // "32, 0.747225 × 0.444446 em — or amssymb — msam10 `\square`, .777781 × .675 em: a glyph box of comparable size), so
  // a cell or `\mbox` holding only it is not dropped as empty (Perl Alignment.pm:458-470). Synthetic: 1905.10621's
  // cells keep amsthm's `\qed` (krudces.sty:188 loads amsthm after the class), sized by `openbox_size`.
  DefConstructor!("\\ltx@qed",
    "?#isMath(<ltx:XMTok role='PUNCT'>\u{220E}</ltx:XMTok>)(\u{220E})",
    enter_horizontal => true,
    reversion => "\\qed",
    sizer => sub[whatsit] {
      Ok(engine::latex_constructs::symbol_box_size(
        whatsit,
        0.747225,
        0.444446,
        engine::latex_constructs::FontUnit::Em,
      ))
    });
});

/// The separator slots of the `stm/affiliation` keys, in [`stm_affiliation`]'s order.
const STM_ORGANIZATION: usize = 0;
const STM_ADDRESS_LINE: usize = 1;
const STM_CITY: usize = 2;
const STM_POSTAL_CODE: usize = 3;
const STM_STATE: usize = 4;
const STM_COUNTRY: usize = 5;

/// The contact `\ead[kind]{address}` adds: the optional argument is a switch, never a role (elsarticle.cls:204 and
/// cas-common.sty:308-310 send any `[…]` to the URL list): absent, empty or `email` is an e-mail; anything else a URL
/// as written (`[url]{www.cvr.cc, cvr@sayahna.org}`, 2306.13794) unless it is ONE e-mail address (`[label1]{x@y}`, 1703.00398).
pub fn ead_contact(kind: Option<&Tokens>, address: Tokens) -> Result<Tokens> {
  let kind = kind.map(ToString::to_string).unwrap_or_default();
  let text = address.to_string();
  let one_address = !text.trim().contains([',', ';', ' ', '\t', '\n']);
  let is_mail = one_address && text.contains('@') && !text.contains("://");
  let mut call = if is_mail || matches!(kind.trim(), "" | "email") {
    TokenizeInternal!(r"\lx@add@contact[role=email]").unlist()
  } else {
    TokenizeInternal!(r"\lx@add@contact[role=url]").unlist()
  };
  call.push(T_BEGIN!());
  call.extend(Invocation!(T_CS!("\\lx@address@urlfont"), vec![Some(address)]).unlist());
  call.push(T_END!());
  Ok(Tokens::new(call))
}

/// `\affiliation`'s argument printed as elsarticle.cls:387-440 and cas-common.sty:1118-1160 print their
/// `stm/affiliation` keys (the value commands at elsarticle.cls:330-356, cas-common.sty:1061-1090): `organization`
/// (`o`, `or`, and in elsarticle `organisation`), `addressline` (`a`, `ad`), `city` (`c`, `ci`), `postcode` (`p`,
/// `pc`) and `state` (`s`, `st`) as the value, its separator — `,` unless `<key>sep` (`op`, `ap`, `cp`, `pp`, `sp`,
/// `orp`, …) gave another — and a space; `country` (`cy`) as the value and its own separator (`cyp`, none by
/// default); a key the set does not know as its value, or, given none, its own text, and a space. So
/// `organization={X}, city={Y}, citysep={}, postcode={1}` is "X, Y 1" (2609.01851), and a braced `{ARTORG Center,}`
/// part is kept (2609.04891). Three departures from the PDF (OXIDIZED_DESIGN_DIVERGENCES #472): an argument with no
/// key at all (`Univ, City, Country`) is kept as written, its commas with it, where the class reads each part as an
/// unknown key and drops them; the separator the class leaves after a last part that is not a country ("Univ A,") is
/// not kept; a key's own text is typeset, not printed as its string. Perl (PR #2767) joined the known values with
/// ", " and dropped the rest (KNOWN_PERL_ERRORS #545). `elsarticle` selects that class's set, which cas-common lacks
/// two keys of (`organisation`, `oraganisationsep`).
pub fn stm_affiliation(raw: Tokens, elsarticle: bool) -> Result<Tokens> {
  let items = top_level_items(raw.unlist_ref(), ',');
  if items
    .iter()
    .all(|item| top_level_items(item, '=').len() < 2)
  {
    return Ok(Tokens::new(as_key_text(raw.unlist_ref())));
  }
  // `\__reset_affiliation:` (cas-common.sty:1164-1172) before each `\affiliation`
  let mut separators: [Vec<Token>; 6] = [
    vec![T_OTHER!(",")],
    vec![T_OTHER!(",")],
    vec![T_OTHER!(",")],
    vec![T_OTHER!(",")],
    vec![T_OTHER!(",")],
    Vec::new(),
  ];
  // Each value is set down with its separator's macro (`\ca_aff_city[\l_city_punc_tl]{…}`), which the class expands
  // only when it assembles the affiliation (cas-common.sty:1262 `\csxdef`): a `citysep={}` after the `city` still
  // applies. So the parts are kept with their separator slot, and the separators read at the end.
  let mut parts: Vec<(Vec<Token>, Option<usize>)> = Vec::new();
  for item in items {
    let (key, value) = match top_level_items(&item, '=').as_slice() {
      [key] => (unbraced(key), None),
      [key, value @ ..] => (unbraced(key), Some(unbraced(&value.join(&T_OTHER!("="))))),
      [] => continue,
    };
    if key.is_empty() && value.is_none() {
      continue;
    }
    let name = Tokens::new(key.clone()).to_string();
    let separator_key = match name.as_str() {
      "op" | "oraganizationsep" | "orp" => Some(STM_ORGANIZATION),
      "oraganisationsep" if elsarticle => Some(STM_ORGANIZATION),
      "ap" | "addresslinesep" | "adp" => Some(STM_ADDRESS_LINE),
      "cp" | "citysep" | "cip" => Some(STM_CITY),
      "pp" | "postcodesep" | "pcp" => Some(STM_POSTAL_CODE),
      "sp" | "statesep" | "stp" => Some(STM_STATE),
      "cyp" => Some(STM_COUNTRY),
      _ => None,
    };
    if let Some(slot) = separator_key {
      separators[slot] = value.unwrap_or_default();
      continue;
    }
    let value_key = match name.as_str() {
      "o" | "or" | "organization" => Some(STM_ORGANIZATION),
      "organisation" if elsarticle => Some(STM_ORGANIZATION),
      "a" | "ad" | "addressline" => Some(STM_ADDRESS_LINE),
      "c" | "ci" | "city" => Some(STM_CITY),
      "p" | "pc" | "postcode" => Some(STM_POSTAL_CODE),
      "s" | "st" | "state" => Some(STM_STATE),
      "cy" | "country" => Some(STM_COUNTRY),
      _ => None,
    };
    match value_key {
      Some(slot) => parts.push((value.unwrap_or_default(), Some(slot))),
      // the unknown key's value, or its own text (`\l_keys_key_tl`, a string)
      None => {
        let text = value.filter(|v| !v.is_empty());
        parts.push((text.unwrap_or_else(|| as_key_text(&key)), None));
      },
    }
  }
  // A separator separates: none follows a last part that is not the country, where the class, expecting a `country`
  // there, prints one with nothing after it ("Univ A," for a lone `organization`); the country's own (`cyp`) stays.
  let mut out: Vec<Token> = Vec::new();
  let count = parts.len();
  for (i, (value, slot)) in parts.into_iter().enumerate() {
    out.extend(value);
    if i + 1 == count && slot != Some(STM_COUNTRY) {
      break;
    }
    if let Some(slot) = slot {
      out.extend(separators[slot].iter().copied());
    }
    if slot != Some(STM_COUNTRY) {
      out.push(T_SPACE!());
    }
  }
  while out
    .last()
    .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
  {
    out.pop();
  }
  Ok(Tokens::new(out))
}

/// `tokens`, a key's own text, its bare `&`, `_`, `^` and `#` outside math as characters: l3keys hands a key on as its string
/// (elsarticle.cls:423-433 `\l_keys_key_tl`), where they mean nothing (2410.13041, 2505.12466, 2507.04851, 2512.14155). The rest is
/// typeset (OXIDIZED_DESIGN_DIVERGENCES #472), so what a formula, an `\ensuremath` or an environment holds keeps its meaning.
fn as_key_text(tokens: &[Token]) -> Vec<Token> {
  let is = |t: &Token, cs: &str| t.get_catcode() == Catcode::CS && t.defined_as(&T_CS!(cs));
  // (`math`: the formula's `$` or `\(` not closed yet; `own`: the environments open; `group`: how deep in the `\ensuremath`'s)
  let (mut math, mut own, mut group, mut ensured) = (false, 0usize, 0i32, false);
  let mut out = Vec::with_capacity(tokens.len());
  for t in tokens {
    let kept = math || own > 0 || group > 0;
    match t.get_catcode() {
      Catcode::MATH => math = !math,
      Catcode::CS if is(t, "\\(") || is(t, "\\[") => math = true,
      Catcode::CS if is(t, "\\)") || is(t, "\\]") => math = false,
      Catcode::CS if is(t, "\\begin") => own += 1,
      Catcode::CS if is(t, "\\end") => own = own.saturating_sub(1),
      Catcode::BEGIN | Catcode::END if ensured || group > 0 => group += t.group_step(),
      Catcode::ALIGN | Catcode::SUB | Catcode::SUPER | Catcode::PARAM if !kept => {
        out.push(T_OTHER!(t.with_str(ToString::to_string)));
        continue;
      },
      _ => {},
    }
    ensured = is(t, "\\ensuremath") || (ensured && t.get_catcode() == Catcode::SPACE);
    out.push(*t);
  }
  out
}

/// `tokens` split at each brace-depth-0 character `c`, each part without its surrounding spaces.
fn top_level_items(tokens: &[Token], c: char) -> Vec<Vec<Token>> {
  let delimiter = pin(c.to_string());
  let mut parts: Vec<Vec<Token>> = vec![Vec::new()];
  let mut depth: i32 = 0;
  for t in tokens {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth -= 1,
      Catcode::OTHER if depth == 0 && t.text == delimiter => {
        parts.push(Vec::new());
        continue;
      },
      _ => {},
    }
    parts.last_mut().unwrap().push(*t);
  }
  parts.into_iter().map(|part| trimmed(&part)).collect()
}

/// `tokens` without leading or trailing spaces.
fn trimmed(tokens: &[Token]) -> Vec<Token> {
  let start = tokens
    .iter()
    .position(|t| t.get_catcode() != Catcode::SPACE)
    .unwrap_or(tokens.len());
  let end = tokens
    .iter()
    .rposition(|t| t.get_catcode() != Catcode::SPACE)
    .map_or(start, |e| e + 1);
  tokens[start..end].to_vec()
}

/// `tokens` trimmed, and without the braces of a group that is all of it (`{ARTORG Center,}`), as the key-value
/// parser strips one level.
fn unbraced(tokens: &[Token]) -> Vec<Token> {
  let tokens = trimmed(tokens);
  if tokens.len() >= 2
    && tokens[0].get_catcode() == Catcode::BEGIN
    && tokens[tokens.len() - 1].get_catcode() == Catcode::END
  {
    // the first brace must close at the very end
    let mut depth = 0;
    for (i, t) in tokens.iter().enumerate() {
      match t.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => {
          depth -= 1;
          if depth == 0 && i + 1 < tokens.len() {
            return tokens;
          }
        },
        _ => {},
      }
    }
    return tokens[1..tokens.len() - 1].to_vec();
  }
  tokens
}

/// The author block of the classes built from Elsevier's esl.dtx, `\author[keys]`, `\address[key]`, `\collab`,
/// `\thanks[key]` and `\thanksref`: elsart.cls, elsarticle.cls and, over its raw class, ifacconf.cls (ifacconf_cls.rs).
#[rustfmt::skip]
pub fn define_author_block() -> Result<()> {
  // \author[mark]{name}
  // One \author per author! possibly with a mark to connect to affiliation
  // It either should be followed by \affiliation,
  // or both should get matching marks
  // (elsarticle prints the argument as written, so a name list in one `\author{Ann Able, Bob Baker}` is several people:
  // read as the per-author classes read theirs, each name given the marks; Perl's elsart_support_core.sty.ltxml:35-36
  // makes one creator. 2511.07560, 2401.02456)
  // (the keys an author lists and the `\corref`/`\cormark` keys its name holds, recorded for elsarticle's `\cortext` mark,
  // which depends on the route its names reach it by: `\lx@els@cormark`, 2512.04868)
  DefMacro!("\\author OptionalSemiverbatim {}",
    "\\lx@els@record@author{#1}{#2}\\if\\relax\\detokenize{#1}\\relax\\else\\gdef\\lx@els@labelled{}\\fi\\lx@els@author{#1}{#2}");
  // elsarticle.cls:126-131, :159-165, :188-190, :250-265: every route to a key gets the label form it was first read by
  // (`els_route`); the first name shows the outside mark read last (`els_settle_marks`; 1501.03323, 1508.05262,
  // 2201.04925, 2606.17032, 2606.22682; OD #1067).
  // (keep in elsart_support_core: `policy_for` takes its conventions from here, OD #1067)
  DefMacro!("\\lx@els@author{}{}", sub[(keys, name)] {
    let listed: Vec<String> =
      keys.to_string().split(',').map(str::trim).filter(|k| !k.is_empty()).map(String::from).collect();
    let first = lookup_int(ELS_AUTHOR_COUNT) == 1;
    let tokens = name.clone().unlist();
    let (correfs, fnrefs) = (
      ref_spans(&tokens, &T_CS!("\\corref"), &T_CS!("\\cormark")),
      ref_spans(&tokens, &T_CS!("\\fnref"), &T_CS!("\\fnmark")),
    );
    for key in &listed {
      set_els_route(key, "");
    }
    let mut labels: Vec<String> = listed.iter().map(|key| els_route_label(key, "")).collect();
    // (a `\corref`/`\fnref` naming a key a name listed first is that key: the request dropped, the key annotated)
    let mut dropped: Vec<std::ops::Range<usize>> = Vec::new();
    for (kind, spans) in [("cor", &correfs), ("fn", &fnrefs)] {
      for (span, refs, _) in spans.iter() {
        if refs.iter().any(|key| els_route(key).as_deref() == Some("")) {
          labels.extend(refs.iter().map(|key| els_route_label(key, kind)));
          dropped.push(span.clone());
        }
      }
    }
    for (kind, spans) in [("cor", &correfs), ("fn", &fnrefs)] {
      spans.iter().flat_map(|(_, refs, _)| refs).for_each(|key| set_els_route(key, kind));
    }
    if first {
      // (each kind it sets no mark of itself: the outside mark the class's `\@corref`/`\@fnmark` holds when the names
      // print, read at the flush, `els_settle_marks`; its own `\corref`/`\fnref`/`\fnmark` replaces it, its own
      // `\cormark` prints beside it, :174-176)
      for (kind, own) in [("cor", &correfs), ("fn", &fnrefs)] {
        if !own.iter().any(|(span, ..)| kind == "fn" || tokens[span.start] == T_CS!("\\corref")) {
          labels.push(s!("{LABEL_REF}{{{}}}", els_first_mark_key(kind)));
        }
      }
    }
    let named: Vec<Token> = tokens
      .iter()
      .enumerate()
      .filter(|(at, _)| !dropped.iter().any(|span| span.contains(at)))
      .map(|(_, t)| *t)
      .collect();
    let mut call = mouth::tokenize_internal(TeXString::assembled(s!(
      "\\lx@add@authors@append[annotations={{{}}}]",
      labels.join(",")
    )))
    .unlist();
    call.push(T_BEGIN!());
    call.extend(named);
    call.push(T_END!());
    Ok(Tokens::new(call))
  });
  // (and the keys an `\address`/`\affiliation` labels: a key a note's text shares prints whichever `\elsLabel` wrote
  // it last, elsarticle.cls:126-131 — 1711.08299's `\cortext[a]` beside `\address[a]`, its names printing "a")
  DefPrimitive!("\\lx@els@record@place{}", sub[(key)] {
    let key = key.to_string();
    record_els_keys(ELS_PLACE_KEYS, std::iter::once(key.as_str()));
    els_settle_key(&key);
  });
  DefPrimitive!("\\lx@els@record@author{}{}", sub[(keys, name)] {
    let keys = keys.to_string();
    record_els_keys(ELS_AUTHOR_KEYS, keys.split(','));
    let tokens = name.unlist_ref();
    // (each key whole, as `\elsRef{#1}` reads it; a key list is warned of once the keys are read, `els_read_mark_key`)
    let correfs: Vec<String> = ref_spans(tokens, &T_CS!("\\corref"), &T_CS!("\\cormark"))
      .into_iter()
      .map(|(span, _, whole)| {
        let cs = if tokens[span.start] == T_CS!("\\corref") { "corref" } else { "cormark" };
        els_read_mark_key(cs, &whole);
        whole
      })
      .collect();
    record_els_keys(ELS_CORREF_KEYS, correfs.iter().map(String::as_str));
    // (a `\cortext` whose key an `\fntext` takes is a name's once a `\corref` names it, `els_note_shadowed`)
    correfs.iter().for_each(|key| els_settle_note_labels(key));
    // (each author's keys and the `\fnref`s of its name: the marks it prints side by side; and the group
    // level the names are read at, an outside mark's)
    let fnrefs = keys_in(tokens, &T_CS!("\\fnref"), &T_CS!("\\fnmark"));
    let keys: Vec<&str> = keys.split(',').map(str::trim).filter(|k| !k.is_empty()).collect();
    let mut authors = lookup_string(ELS_AUTHORS);
    authors.push_str(&s!("{}|{};", keys.join(","), fnrefs.join(",")));
    assign_value(ELS_AUTHORS, Stored::String(pin(&authors)), Scope::Global);
    assign_value(ELS_AUTHOR_COUNT, lookup_int(ELS_AUTHOR_COUNT) + 1, Scope::Global);
    assign_value(ELS_NAMES_LEVEL, i64::try_from(get_frame_depth()).unwrap_or(0), Scope::Global);
    els_settle_marks();
  });

  // (elsarticle puts an `\address` into the author list after the authors before it, elsarticle.cls:665-668, and an
  // `\affiliation` into the address list after all of them, :647-653; with no labels to link them, an unlabelled one is
  // read by authoring order: the run of authors with none yet, `annotate=run` as `\lx@els@shared` chooses (2609.06522,
  // 2609.07632). Once an author is labelled, an unlabelled one names no author — `corresponding author={…}`,
  // 2609.07780 — and stays the last's, as in Perl; a labelled one is found by its label, which `annotate` leaves alone)
  DefMacro!("\\lx@els@shared",
    "\\ifdefined\\lx@els@labelled\\expandafter\\@firstoftwo\\else\\expandafter\\@secondoftwo\\fi");
  DefMacro!("\\address OptionalSemiverbatim {}",
    "\\lx@els@record@place{#1}\\lx@els@shared{\\lx@add@contact[label={#1},role=address]}{\\lx@add@contact[label={#1},role=address,annotate=run]}{#2}");

  // Is this significantly different?
  // Perl elsart_support_core.sty.ltxml: body is `\author{#1}` but in
  // the `OptionalMatch:* {}` signature `#1` is the star flag and `#2` is
  // the content — the author name is silently dropped. Documented as a
  // Perl bug in docs/parity/KNOWN_PERL_ERRORS.md #16 (same root cause as
  // aipproc.cls.ltxml's \tablenote). Rust deliberately uses `#2` so the
  // author content reaches \author correctly.
  // (its block marked a collaboration's when digested, as revtex's `\collaboration`: one group's name, no list)
  DefMacro!("\\collab OptionalMatch:* {}", "\\lx@collaboration@on\\author{#2}\\lx@collaboration@off");
  DefPrimitive!("\\lx@collaboration@on", sub[_args] {
    assign_value("lx_author_collaboration", true, Some(Scope::Global));
  });
  DefPrimitive!("\\lx@collaboration@off", sub[_args] {
    assign_value("lx_author_collaboration", false, Some(Scope::Global));
  });
  Let!("\\collaboration", "\\collab");

  // The \<XXX>ref forms are used within the \author text to anchor the connection, the \<XXX>text ones supply the text.
  DefMacro!("\\thanksref{}",  "\\lx@request@frontmatter@annotation[thanks]{#1}");
  DefMacro!("\\thanks OptionalSemiverbatim {}",
    "\\lx@add@contact[label={thanks:#1},role=thanks]{#2}");
  Ok(())
}

/// Whether `\author` calls were read and none lists `key` ([`define_author_block`]).
pub fn els_no_author_lists(key: &str) -> bool {
  lookup_int(ELS_AUTHOR_COUNT) > 0 && !recorded_els_key(ELS_AUTHOR_KEYS, key)
}

/// elsart.cls's `\appendix` and `\appendix*` (elsart_cls.rs), which autart.cls:301-333 carries: each appendix section
/// numbers its equations, figures and tables "A.1".
pub fn define_appendix_numbering() -> Result<()> {
  RawTeX!(
    r"\def\app@number#1{\setcounter{#1}{0}\@addtoreset{#1}{section}\@namedef{the#1}{\thesection.\arabic{#1}}}
\def\appendix{\lx@begin@appendix\@ifstar{\appendix@star}{\appendix@nostar}}
\def\appendix@nostar{\setcounter{section}{0}\def\thesection{\Alph{section}}%
  \setcounter{subsection}{0}\setcounter{subsubsection}{0}\setcounter{paragraph}{0}%
  \app@number{equation}\app@number{figure}\app@number{table}}
\def\appendix@star{\appendix@nostar\gdef\fnum@appendix{\appendixname}}"
  );
  Ok(())
}

/// elsart.cls's `{keyword}` markup: the keywords, then the `\PACS`, `\MSC`, `\JEL` and `\UK` classifications that
/// cut them, `\sep` between the entries (Perl elsart_support_core.sty.ltxml:130-153). autart.cls carries elsart.cls's
/// (autart.cls:1248-1258 of 1106.2518's copy), so its binding defines the same (autart_cls.rs).
#[rustfmt::skip]
pub fn define_keyword_markup() -> Result<()> {
  // keyword environment and macros with XUntil pattern
  // Perl L135-152: \begin{keyword}/\end{keyword} use DefMacroI with begingroup/endgroup,
  // NOT DefEnvironment!, to properly scope the XUntil delimiter reading.
  DefMacro!(T_CS!("\\begin{keyword}"), None, "\\begingroup\\@keyword");
  DefMacro!(T_CS!("\\end{keyword}"), None, "\\@keyword@cut\\endgroup");
  // Perl elsart_support_core.sty.ltxml L138-141: `\keyword{...}` (1-arg
  // form) reads a balanced group and wraps with `\@keyword <arg>
  // \@keyword@cut` so XUntil terminates at the inserted token.
  //
  // History — DO NOT switch this back to `read_balanced(_, _, false)`:
  // commit 09bc60c2 ("\keyword absorbs trailing unbalanced }") tried to
  // mirror Perl's `$gullet->readBalanced` with no args (require_open=
  // false → level starts at 1) to absorb the legacy unbalanced-`}`
  // idiom from arXiv:1710.03688 / hep-ph0702114, where the abstract
  // ends:
  //     \keyword{Keyword1; ...} \vskip ...\noindent{...e3}}
  // (a trailing literal `}` past the keyword arg). For that input
  // alone, `require_open=false` correctly consumes `{...} }` and stops.
  //
  // BUT for the common balanced form — `\keyword{Higgs; Boson}` with
  // no trailing extra `}` (the test fixture
  // `tests/babel/elsart_keyword_brace_form.tex` and the vast majority
  // of real-world usage) — `require_open=false` reads past the
  // matching `}`, walks through `\end{abstract}` (raw `\end` is a CS
  // and CC_END count is unchanged across that expansion), then
  // `\end{frontmatter}`, … all the way to EOF. The reader's pushback
  // grows unboundedly on the way; in CI we observed a single
  // `memory allocation of 21743271936 bytes failed` (21 GB) → SIGABRT
  // before the test could even report. The cost of one paper's
  // 1-error reduction is the entire test suite OOM-aborting at
  // `81_babel::elsart_keyword_brace_form_test`.
  //
  // RESOLVED 2026-05-30 via the design note's first suggestion: keep the
  // strict balanced read of the keyword argument, then peek past spaces and
  // gobble an OPTIONAL trailing `}` (catcode END). This reproduces Perl's
  // lenient `readBalanced` *result* (it absorbs the legacy unbalanced `}`)
  // for the trailing-`}` idiom — abstract bodies that end
  //     \keyword{Kw1; Kw2; …}   <comments/spaces>   }   \end{abstract}
  // (the stray `}` is the orphaned close of a commented-out brace group;
  // witness 1601.01227, also 1710.03688 / hep-ph0702114) — WITHOUT the
  // speculative read-to-EOF that OOM'd the balanced fixture: for the common
  // `\keyword{Higgs; Boson}\end{abstract}` form the token after the strict
  // read is `\end` (a CS, not `}`), so nothing is gobbled. The peek is
  // bounded to one token, never crossing `\end`.
  // Skip leading spaces and blank-line `\par`s, then gobble a single trailing
  // `}` (catcode END) if one is there — Perl's `readBalanced` reads straight
  // through the `\par` from a blank line before the stray brace (witness
  // 1705.01354 separates `\keyword{…}` and the orphaned `}` by a blank line).
  // The skipped whitespace/`\par` tokens are buffered and FULLY RESTORED when
  // no trailing `}` follows, so the common `\keyword{…}\end{abstract}` form
  // (and `\keyword{…}<blank>\end{abstract}`) is left byte-for-byte untouched.
  // Bounded: stops at the first non-space, non-`\par` token; never crosses
  // `\end`.
  // Perl's `readBalanced` (L140) reads tokens up to the next UNMATCHED `}`
  // (tracking brace depth), absorbing that stray `}` as its terminator —
  // regardless of what non-brace material (spaces, `\par`, `\vskip <dimen>`,
  // `\noindent`, …) sits between `\keyword{…}` and the orphaned brace. The
  // earlier version only skipped spaces/`\par`s, so it stopped at the first
  // real token (e.g. `\vskip`) and left the stray `}` to hit the abstract's
  // mode-switch frame (`ltx:para`-free `}` → "close a group that switched to
  // mode internal_vertical"; witness 1604.00855:
  // `\keyword{…} \vskip 0.5\baselineskip}`).
  //
  // Walk forward tracking brace depth: an unmatched `}` (depth 0) is the
  // stray terminator — DROP it, re-inject everything else (so the `\vskip`
  // etc. still render, content-preserving). Bound the scan at `\end` (depth
  // 0) — the env terminator — and a hard token cap, so the common
  // `\keyword{Higgs; Boson}\end{abstract}` form (no stray `}`) reads one
  // token (`\end`), restores it, and is left untouched (this is also what
  // averts the read-to-EOF OOM a naive `readBalanced` hit). Witnesses:
  // 1604.00855, 1601.01227, 1705.01354, 1710.03688, hep-ph0702114.
  DefPrimitive!("\\lx@elsart@gobble@optbrace", {
    let mut skipped: Vec<Token> = Vec::new();
    let mut depth: i32 = 0;
    let mut count: usize = 0;
    while let Some(tok) = read_token()? {
      count += 1;
      if count > 4096 {
        skipped.push(tok); // safety cap: restore everything, gobble nothing
        break;
      }
      let cc = tok.get_catcode();
      if cc == Catcode::BEGIN {
        depth += 1;
        skipped.push(tok);
      } else if cc == Catcode::END {
        if depth == 0 {
          break; // unmatched stray `}` — drop it (absorbed, like readBalanced)
        }
        depth -= 1;
        skipped.push(tok);
      } else if depth == 0 && tok == T_CS!("\\end") {
        skipped.push(tok); // env end reached before any stray `}` — restore all
        break;
      } else {
        skipped.push(tok);
      }
    }
    // Re-inject everything we buffered, in order. The only token ever removed
    // is the stray `}` (which is never pushed onto `skipped`).
    for tok in skipped.into_iter().rev() {
      unread_one(tok);
    }
  });
  DefMacro!("\\keyword{}", "\\@keyword #1 \\@keyword@cut\\lx@elsart@gobble@optbrace");
  DefMacro!("\\endkeyword", "\\@keyword@cut");
  DefMacro!("\\PACS", "\\@keyword@cut\\@PACS");
  DefMacro!("\\MSC[]", "\\@keyword@cut\\@MSC{#1}");
  DefMacro!("\\JEL", "\\@keyword@cut\\@JEL");
  DefMacro!("\\UK", "\\@keyword@cut\\@UK");

  // Perl L148-152 reads each part to `\@keyword@cut` with expansion (XUntil); here unexpanded (`read_keyword_part`).
  DefConstructor!("\\@keyword@cut", "");
  DefMacro!("\\@keyword", sub[_args] { keyword_part(TokenizeInternal!(r"\lx@add@keywords")) });
  DefMacro!("\\@PACS", sub[_args] { keyword_part(TokenizeInternal!(r"\lx@add@classification[scheme=PACS,name={PACS:~}]")) });
  DefMacro!("\\@MSC{}", sub[(edition)] {
    // (elsarticle.cls:744 prints "2010 MSC:", the edition in the label)
    let mut edition = edition.unlist();
    if !edition.is_empty() {
      edition.push(T_SPACE!());
    }
    let mut setter = TokenizeInternal!(r"\lx@add@classification[scheme=").unlist();
    setter.push(T_BEGIN!());
    setter.extend(edition.iter().copied());
    setter.extend(TokenizeInternal!(r"MSC},name={").unlist());
    setter.extend(edition);
    setter.extend(TokenizeInternal!(r"MSC:~}]").unlist());
    keyword_part(Tokens::new(setter))
  });
  DefMacro!("\\@JEL", sub[_args] { keyword_part(TokenizeInternal!(r"\lx@add@classification[scheme=JEL,name={JEL:~}]")) });
  DefMacro!("\\@UK", sub[_args] { keyword_part(TokenizeInternal!(r"\lx@add@classification[scheme=UK,name={UK:~}]")) });
  Ok(())
}

/// The frontmatter call `setter` with the keyword part that follows as its argument.
fn keyword_part(setter: Tokens) -> Result<Tokens> {
  let mut call = setter.unlist();
  call.push(T_BEGIN!());
  call.extend(read_keyword_part()?);
  call.push(T_END!());
  Ok(Tokens::new(call))
}

/// The text up to the next `\@keyword@cut`, unexpanded, as the class sets it in a box (elsarticle.cls:741-747): a size or
/// a robust command in it runs when it is typeset (2604.22328, 2109.01744, 1211.3187, 2511.15592). What is expanded on
/// the way is what may hold the cut: `\end` (the kernel's by meaning: knowledge.sty:1680 wraps it, 2410.10643,
/// 2603.16375), a conditional, and a macro that runs a cut (1802.04963), as `\end{keyword}` does; and `\verb`, or a short
/// form of it, which reads its text from the input itself (2509.12381). No cut before the document's end: one Error.
fn read_keyword_part() -> Result<Vec<Token>> {
  let cut = T_CS!("\\@keyword@cut");
  let end = T_CS!("\\end");
  let verb = T_CS!("\\verb");
  let is_end = |token: &Token| native::own_name(token) == Some(end);
  let runs_here = |token: &Token| {
    token.get_catcode().is_active_or_cs()
      && (*token == end
        || is_end(token)
        || token.defined_as(&verb)
        || lookup_conditional(token).is_some()
        || native::runs(token, |_| true, |t| *t == cut || t.defined_as(&verb)))
  };
  let mut part = Vec::new();
  let mut closed = false;
  while let Some(token) = read_token()? {
    if token == cut {
      closed = true;
      break;
    }
    if token.get_catcode() == Catcode::BEGIN {
      part.push(token);
      part.extend(read_balanced(ExpansionLevel::Off, false, false)?.unlist());
      part.push(T_END!());
      continue;
    }
    if token.get_catcode() == Catcode::CS && is_end(&token) {
      let name = read_arg(ExpansionLevel::Off)?;
      let document = name.to_string() == "document";
      unread_one(T_END!());
      unread(name);
      unread_one(T_BEGIN!());
      if document {
        unread_one(token);
        break;
      }
    }
    if !(runs_here(&token) && expand_once_partial(token)?) {
      part.push(token);
    }
  }
  if !closed {
    Error!(
      "expected",
      "\\@keyword@cut",
      "The keywords have no end before the document's; what follows them was read as keywords"
    );
  }
  Ok(part)
}

/// The global values (one per key, [`record_els_keys`]) holding the keys `\author[…]` calls list.
pub(crate) const ELS_AUTHOR_KEYS: &str = "@elsarticle@authorkeys";
/// The global values holding the keys `\corref`/`\cormark` name, each whole (`\elsRef{#1}`, elsarticle.cls:174-176,
/// :188-190).
pub(crate) const ELS_CORREF_KEYS: &str = "@elsarticle@correfs";
/// The global values holding the keys `\address[…]`/`\affiliation[…]` label.
pub(crate) const ELS_PLACE_KEYS: &str = "@elsarticle@placekeys";
/// The global value holding each author's `\author[…]` keys and its name's `\fnref` keys, in reading order
/// (`<keys>|<fnrefs>;` each).
pub(crate) const ELS_AUTHORS: &str = "@elsarticle@authors";
/// The global value counting the `\author` calls read.
const ELS_AUTHOR_COUNT: &str = "@elsarticle@authorcount";
/// The global value holding the group level the `\author` calls are read at.
pub(crate) const ELS_NAMES_LEVEL: &str = "@elsarticle@nameslevel";
/// The prefix of the global values holding the keys of the last `\corref`/`\fnref` read at each group level
/// (`<prefix>@<kind>@<level>`): one read outside every name, at the names' level, is the first name's
/// (`\lx@els@author`).
const ELS_OUTSIDE: &str = "@elsarticle@marks";
/// The global flag set where the class prints the names (`\end{frontmatter}`, `\maketitle`: [`els_names_printed`]).
const ELS_NAMES_PRINTED: &str = "@elsarticle@namesprinted";
/// The prefix of the global values holding the outside marks the first name printed (`<prefix>@<kind>`).
const ELS_PRINTED_MARKS: &str = "@elsarticle@printedmarks";
/// The global value holding the outside `\corref` key the notes' labels were last settled for ([`els_settle_marks`]).
const ELS_SETTLED_COR: &str = "@elsarticle@settledcor";
/// The global value holding the `\corref`/`\cormark` arguments with a comma read before the names print
/// (`<cs>\x1f<key>\x1e` each), whose key-list Warning waits for the keys ([`els_read_mark_key`]).
const ELS_PENDING_LISTS: &str = "@elsarticle@pendinglists";
/// The prefix of the global values holding the route each key was first read by (`<prefix>@<key>`, [`els_route`]).
const ELS_ROUTES: &str = "@elsarticle@routes";

/// The route `key` was first read by: `""` an `\author[…]` list, `"cor"` a `\corref`, `"fn"` an `\fnref` — the label form
/// elsarticle_cls.rs gives every later route of the key, so all of them meet.
pub(crate) fn els_route(key: &str) -> Option<String> {
  let name = s!("{ELS_ROUTES}@{}", key.trim());
  lookup_value(&name).map(|_| lookup_string(&name))
}

/// Record `route` for `key` unless a route was read for it before ([`els_route`]).
pub(crate) fn set_els_route(key: &str, route: &str) {
  let key = key.trim();
  if key.is_empty() || els_route(key).is_some() {
    return;
  }
  assign_value(
    &s!("{ELS_ROUTES}@{key}"),
    Stored::String(pin(route)),
    Scope::Global,
  );
}

/// The global values holding the keys `\cortext[…]` labels.
pub(crate) const ELS_CORTEXT_KEYS: &str = "@elsarticle@cortextkeys";
/// The global values holding the keys `\fntext[…]` labels.
pub(crate) const ELS_FNTEXT_KEYS: &str = "@elsarticle@fntextkeys";

/// An `\author` call as [`ELS_AUTHORS`] records it.
pub(crate) struct ElsAuthor {
  pub keys:   Vec<String>,
  pub fnrefs: Vec<String>,
}

/// The `\author` calls read so far, in order.
pub(crate) fn els_authors() -> Vec<ElsAuthor> {
  let list = |part: &str| -> Vec<String> {
    part
      .split(',')
      .map(str::trim)
      .filter(|k| !k.is_empty())
      .map(String::from)
      .collect()
  };
  lookup_string(ELS_AUTHORS)
    .split(';')
    .filter(|entry| !entry.is_empty())
    .map(|entry| {
      let mut parts = entry.split('|');
      let mut next = || list(parts.next().unwrap_or_default());
      ElsAuthor { keys: next(), fnrefs: next() }
    })
    .collect()
}

/// The keys of the authors whose `\author[…]` list holds `key`, each author's in its own list (its `\author[…]` keys
/// and its name's `\fnref`s: the marks it prints side by side).
pub(crate) fn els_carriers(key: &str) -> Vec<Vec<String>> {
  let key = key.trim();
  els_authors()
    .into_iter()
    .map(|author| {
      author
        .keys
        .into_iter()
        .chain(author.fnrefs)
        .collect::<Vec<_>>()
    })
    .filter(|keys| keys.iter().any(|k| k == key))
    .collect()
}

/// Record a `\corref` (`kind` "cor") or `\fnref` ("fn") read outside the author fields, at its group level
/// ([`ELS_OUTSIDE`]).
fn record_els_mark(kind: &str, keys: &str) {
  if reading_author_fields() {
    return;
  }
  assign_value(
    &s!("{ELS_OUTSIDE}@{kind}@{}", get_frame_depth()),
    Stored::String(pin(keys.trim())),
    Scope::Global,
  );
  els_settle_marks();
}

/// The keys (as written) of the last `\corref` (`kind` "cor") or `\fnref` ("fn") read outside every name, at the level
/// the names are read at: the class's `\@corref`/`\@fnmark`, set where it is read and shown by the first name printed
/// (elsarticle.cls :159-165, :188-190, :256-264); one in a brace group of its own sets it for that group alone
/// (1909.01114). Once the names print, the one they printed ([`els_names_printed`]).
pub(crate) fn els_outside_mark(kind: &str) -> String {
  if lookup_bool(ELS_NAMES_PRINTED) {
    return lookup_string(&s!("{ELS_PRINTED_MARKS}@{kind}"));
  }
  lookup_string(&s!("{ELS_OUTSIDE}@{kind}@{}", lookup_int(ELS_NAMES_LEVEL)))
}

/// The global flag elsarticle sets: its `\cortext`/`\fntext` label their notes by key and route (elsarticle_cls.rs).
pub(crate) const ELS_NOTE_LABELS: &str = "@elsarticle@notelabels";

/// The deferred label (`\lx@label@ref`) of the outside mark of kind `kind` the first name shows, where its own sets none.
fn els_first_mark_key(kind: &str) -> String { s!("els@first@{kind}") }

/// Record, as the first name's deferred labels ([`els_first_mark_key`], read at the flush), the outside marks read last
/// at the names' level ([`els_outside_mark`]): elsarticle prints the class's `\@corref`/`\@fnmark` beside the first
/// name only when the names print (elsarticle.cls:159-165, :188-190, :256-264), so a mark read after its call still
/// moves it, until the names print (OD #1067). `\corref` reads its key whole: a key list prints no mark
/// ([`els_mark_list`]). And the labels of the notes the outside `\corref` names and named before (`els_note_shadowed`).
fn els_settle_marks() {
  if reading_author_fields() || lookup_bool(ELS_NAMES_PRINTED) {
    return;
  }
  let cor = els_outside_mark("cor");
  let cor_label = if cor.trim().is_empty() || els_mark_list(&cor) {
    String::new()
  } else {
    els_route_label(&cor, "cor")
  };
  set_label_ref(&els_first_mark_key("cor"), &cor_label);
  let fn_labels: Vec<String> = els_outside_mark("fn")
    .split(',')
    .map(str::trim)
    .filter(|key| !key.is_empty())
    .map(|key| els_route_label(key, "fn"))
    .collect();
  set_label_ref(&els_first_mark_key("fn"), &fn_labels.join(","));
  let settled = lookup_string(ELS_SETTLED_COR);
  if settled != cor {
    assign_value(ELS_SETTLED_COR, Stored::String(pin(&cor)), Scope::Global);
    els_settle_note_labels(&settled);
    els_settle_note_labels(&cor);
  }
}

/// Settle what `key`, just read as a note's, an address's or a `\corref`'s key, decides: its notes' labels and the first
/// name's marks ([`els_settle_marks`]).
pub(crate) fn els_settle_key(key: &str) {
  if reading_author_fields() {
    return;
  }
  els_settle_note_labels(key);
  els_settle_marks();
}

/// Where the class prints the names (`\end{frontmatter}`, `\maketitle`; elsarticle.cls:1303, :805): each name's
/// `\@corref`/`\@fnmark` is read there and cleared after the first (:256-265), so the first name's marks are frozen as
/// they stand, and a mark read later moves no name (revELSARTc r09, r13, r14; a second `frontmatter` reprints the
/// names, which one creator list does not model, r02). The key lists read so far are warned of.
pub(crate) fn els_names_printed() {
  if reading_author_fields() || lookup_bool(ELS_NAMES_PRINTED) {
    return;
  }
  els_settle_marks();
  for kind in ["cor", "fn"] {
    let printed = els_outside_mark(kind);
    assign_value(
      &s!("{ELS_PRINTED_MARKS}@{kind}"),
      Stored::String(pin(&printed)),
      Scope::Global,
    );
  }
  assign_value(ELS_NAMES_PRINTED, true, Scope::Global);
  els_warn_pending_lists();
}

/// Record a key a `\corref`/`\cormark` names, whole, and its route ([`els_route`]).
fn record_els_cor_key(key: &str) {
  record_els_keys(ELS_CORREF_KEYS, std::iter::once(key));
  set_els_route(key, "cor");
  els_settle_key(key);
}

/// Whether `key`, a `\corref`'s or `\cormark`'s argument, is a key list under elsarticle: the class looks the argument up
/// whole (`\elsRef{#1}`, elsarticle.cls:174-176, :188-190), so one with a comma that no `\cortext`, `\fntext` or
/// address labels prints no mark and names no note.
pub(crate) fn els_mark_list(key: &str) -> bool {
  let key = key.trim();
  lookup_bool(ELS_NOTE_LABELS)
    && key.contains(',')
    && ![ELS_CORTEXT_KEYS, ELS_FNTEXT_KEYS, ELS_PLACE_KEYS]
      .iter()
      .any(|list| recorded_els_key(list, key))
}

/// Note `\<cs>{key}` read (`cs` "corref" or "cormark"): a key list ([`els_mark_list`]) is warned of once the keys it
/// could name are read, where the names print ([`els_names_printed`]) or at the document's end.
fn els_read_mark_key(cs: &str, key: &str) {
  if !lookup_bool(ELS_NOTE_LABELS) || !key.contains(',') {
    return;
  }
  if lookup_bool(ELS_NAMES_PRINTED) {
    els_warn_mark_list(cs, key);
  } else {
    let mut pending = lookup_string(ELS_PENDING_LISTS);
    pending.push_str(&s!("{cs}\u{1f}{}\u{1e}", key.trim()));
    assign_value(
      ELS_PENDING_LISTS,
      Stored::String(pin(&pending)),
      Scope::Global,
    );
  }
}

/// Warn of the key lists read and not yet warned of ([`els_read_mark_key`]).
pub(crate) fn els_warn_pending_lists() {
  let pending = lookup_string(ELS_PENDING_LISTS);
  if pending.is_empty() {
    return;
  }
  assign_value(ELS_PENDING_LISTS, Stored::String(pin("")), Scope::Global);
  for entry in pending.split('\u{1e}').filter(|entry| !entry.is_empty()) {
    if let Some((cs, key)) = entry.split_once('\u{1f}') {
      els_warn_mark_list(cs, key);
    }
  }
}

/// The Warning for `\<cs>{key}` when it is a key list ([`els_mark_list`]).
fn els_warn_mark_list(cs: &str, key: &str) {
  if !els_mark_list(key) {
    return;
  }
  let call = if cs == "cormark" {
    s!("\\cormark[{}]", key.trim())
  } else {
    s!("\\{cs}{{{}}}", key.trim())
  };
  Warn!(
    "frontmatter",
    "elsarticle_mark_list",
    s!(
      "elsarticle: {call} names a key list, for which the class prints no mark; its notes are the block's"
    )
  );
}

/// The form of `key` in a label: its commas, which part a label list, spelled `‚` (U+201A), so that a key `\corref` and
/// `\cortext` read whole stays one label.
pub(crate) fn els_label_key(key: &str) -> String { key.trim().replace(',', "\u{201A}") }

/// Record each of `keys` (trimmed, non-empty) under the global values of `list`.
pub(crate) fn record_els_keys<'a>(list: &str, keys: impl Iterator<Item = &'a str>) {
  for key in keys.map(str::trim).filter(|key| !key.is_empty()) {
    assign_value(&s!("{list}@{key}"), true, Scope::Global);
  }
}

/// Whether `list` records `key` ([`record_els_keys`]).
pub(crate) fn recorded_els_key(list: &str, key: &str) -> bool {
  lookup_bool(&s!("{list}@{}", key.trim()))
}

/// The keys `<braced>{<keys>}` and `<bracketed>[<keys>]` name in `tokens`, an `\author`'s argument (`\corref` and
/// `\cormark`, `\fnref` and `\fnmark`), each comma-separated list split.
pub(crate) fn keys_in(tokens: &[Token], braced: &Token, bracketed: &Token) -> Vec<String> {
  ref_spans(tokens, braced, bracketed)
    .into_iter()
    .flat_map(|(_, keys, _)| keys)
    .collect()
}

/// Each `<braced>{<keys>}` and `<bracketed>[<keys>]` in `tokens`: its token range, its keys and its argument whole
/// (trimmed).
pub(crate) fn ref_spans(
  tokens: &[Token],
  braced: &Token,
  bracketed: &Token,
) -> Vec<(std::ops::Range<usize>, Vec<String>, String)> {
  let mut spans = Vec::new();
  for (at, t) in tokens.iter().enumerate() {
    let (open, close) = if t == braced {
      (Catcode::BEGIN, Catcode::END)
    } else if t == bracketed {
      (Catcode::OTHER, Catcode::OTHER)
    } else {
      continue;
    };
    let mut i = at + 1;
    while tokens
      .get(i)
      .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
    {
      i += 1;
    }
    if !tokens
      .get(i)
      .is_some_and(|t| t.get_catcode() == open && (open == Catcode::BEGIN || t.to_string() == "["))
    {
      continue;
    }
    let start = i + 1;
    let mut depth = 0;
    let mut end = start;
    while let Some(t) = tokens.get(end) {
      depth += t.group_step();
      let closed = if close == Catcode::END {
        depth < 0
      } else {
        depth == 0 && t.to_string() == "]"
      };
      if closed {
        break;
      }
      end += 1;
    }
    let key = Tokens::new(tokens[start..end.min(tokens.len())].to_vec()).to_string();
    let keys = key
      .split(',')
      .map(str::trim)
      .filter(|k| !k.is_empty())
      .map(String::from)
      .collect();
    spans.push((
      at..(end + 1).min(tokens.len()),
      keys,
      key.trim().to_string(),
    ));
  }
  spans
}

/// The label a route of kind `kind` (`""` an `\author[…]` key, `"cor"`, `"fn"`) gives `key`: the form the key was first
/// read by ([`els_route`]), so that all its routes meet.
fn els_route_label(key: &str, kind: &str) -> String {
  let key = key.trim();
  match els_route(key).as_deref().unwrap_or(kind) {
    "" => key.to_string(),
    route => s!("{route}:{}", els_label_key(key)),
  }
}
