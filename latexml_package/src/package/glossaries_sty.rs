//! glossaries.sty — strict translation of Perl `glossaries.sty.ltxml` (126L).
//!
//! Perl raw-loads real TL glossaries.sty (~8700 lines) via
//! `InputDefinitions(noltxml=>1)`, then layers surgical overrides:
//!   - wrap `\@gls@link` output in `<ltx:glossaryref>`
//!   - hook `\@newglossaryentryposthook` to emit `<ltx:glossarydefinition>`
//!   - redefine `\printglossary` to emit `<ltx:glossary>`
//!
//! This Rust file mirrors the Perl 1:1.

use latexml_core::{
  definition::argument::ArgWrap,
  digested::DigestedData,
  stomach::{digest_if_it_ends, digest_speculatively},
};

use crate::{
  engine::{
    latex_constructs::{adjust_backmatter_element, note_backmatter_element},
    text_box_args::digest_stored_entry,
  },
  prelude::*,
};

/// The State key of the glossary entries referenced so far (`\gls`, `\glsadd`; global).
const GLO_REFERENCED: &str = "lx@glossaries@referenced";
/// The State key set once a glossary is printed (`\printglossary`; global).
const GLO_PRINTED: &str = "lx@glossaries@printed";

/// The label an entry's held definition diagnostics answer to (logger.rs `defer_to_label`).
fn glossary_entry_label(key: &str) -> String { s!("glossary:{key}") }

/// An entry referenced (`\gls`, `\glsadd`): a glossary printed or yet to be prints its definition, whose held
/// diagnostics are then raised (`\lx@glossaries@newentry`).
fn glossary_entry_referenced(key: &str) -> Result<()> {
  if lookup_bool(GLO_PRINTED) {
    util::logger::note_label_use(&glossary_entry_label(key), "glossary");
  } else {
    push_value(GLO_REFERENCED, Stored::from(key.to_string()))?;
  }
  Ok(())
}

/// Does the glossary's style print `\glspostdescription`? The style is the call's `style=` (glossaries.sty:7554) or the
/// current one, whose `\glossentry` calls it directly (glossary-list.sty:74-77) or through a helper
/// (`\glslistdesc`, glossaries-extra-stylemods.sty:110; glossary-longextra.sty:50; `tree*`, glossary-tree.sty:619-621);
/// `long3col` (glossary-long.sty:102-105) and glosmathtools' `glosmath@glostyle` (glosmathtools.sty:228) print none.
/// A style that errs while applied (pdflatex errs too: an undefined style, 1409.6985's `\glossarystyle`, gone from
/// glossaries.sty) leaves the list in the current style, whose `\glossentry` then decides, as pdflatex prints it.
fn glossary_style_prints_postdescription(style: Option<Tokens>) -> Result<bool> {
  if let Some(style) = style {
    let mut set = vec![T_CS!("\\setglossarystyle"), T_BEGIN!()];
    set.extend(style.unlist());
    set.push(T_END!());
    let hold = util::logger::DiagnosticsHold::begin();
    let applied = digest(Tokens::new(set));
    let errors = hold.errors_raised();
    let fatal = hold.fatal_raised();
    hold.commit();
    let failed = applied.is_err();
    if fatal || (failed && errors == 0) {
      applied?;
    }
  }
  let mut seen = Vec::new();
  macro_calls_postdescription(&T_CS!("\\glossentry"), 0, &mut seen)
    .map(|calls| calls.unwrap_or(true))
}

/// Does the macro `cs` call `\glspostdescription`, in its body or in the body of a macro it calls (three levels
/// down)? `None` when `cs` is no macro with a token body.
fn macro_calls_postdescription(
  cs: &Token,
  depth: usize,
  seen: &mut Vec<Token>,
) -> Result<Option<bool>> {
  let Some(definition) = lookup_definition(cs)? else {
    return Ok(None);
  };
  let Some(ExpansionBody::Tokens(body)) = definition.get_expansion() else {
    return Ok(None);
  };
  let call = T_CS!("\\glspostdescription");
  for token in body.unlist_ref() {
    if *token == call {
      return Ok(Some(true));
    }
    if depth < 3 && token.is_executable() && !seen.contains(token) {
      seen.push(*token);
      if macro_calls_postdescription(token, depth + 1, seen)? == Some(true) {
        return Ok(Some(true));
      }
    }
  }
  Ok(Some(false))
}

/// `keyvals` without the fields whose record never ends (`symbol={\glssymbol{wi}}` in the entry `wi`, 2006.02337): TeX can
/// print one only where the state has changed by then (`\glsunset`). `record` is the call that digests a list of fields.
fn fields_that_end(
  key: &str,
  keyvals: Tokens,
  record: impl Fn(Tokens) -> Result<Tokens>,
) -> Result<Tokens> {
  let mut kept = Vec::new();
  for field in split_tokens(keyvals, vec![T_OTHER!(",").into()]) {
    let run = digest_speculatively(record(field.clone())?, |_| ())?;
    if run.is_none_or(|run| run.read.is_some()) {
      kept.extend(field.unlist());
      kept.push(T_OTHER!(","));
    } else {
      let field = field.to_string();
      let name = field.split('=').next().unwrap_or_default().trim();
      Warn!(
        "recursion",
        "glossaries",
        s!(
          "The {name} of the glossary entry '{key}' leads back to itself and is left out of the glossary"
        )
      );
    }
  }
  Ok(Tokens::new(kept))
}

#[rustfmt::skip]
LoadDefinitions!({
  // Pre-define \@gls@removedoption BEFORE glossaries.sty raw-loads.
  // Real glossaries.sty L688 defines it via \newcommand and calls
  // \PackageError on the obsolete acronym-style options (footnote /
  // description / smallcaps / smaller / dua) — but this fires during
  // package option processing, which happens DURING the raw-load. So
  // a post-load override is too late.
  //
  // Pre-defining means \newcommand's check (\ifx\foo\relax-style)
  // sees a non-relax definition and skips redefining. Use \def so
  // our override is in place when option processing fires.
  //
  // The "error" is a PDF-rendering hint, not a structural failure.
  // For XML output these options are moot. Downgrade to a warning.
  // Witness 2110.10804 (\usepackage[smallcaps]{glossaries}).
  // Perl emits 0 errors on the same input.
  DefMacro!("\\@gls@removedoption{}",
    "\\PackageWarning{glossaries}{obsolete package option #1 ignored}");

  // Perl L18-19.
  InputDefinitions!("glossaries", extension => Some(Cow::Borrowed("sty")), noltxml => true);
  RequirePackage!("xspace");

  // Perl L21: Silence pointless warnings.
  def_macro_noop("\\glsnoidxstripaccents")?;

  // Post-load: re-apply override in case raw-load's \newcommand
  // overrode our pre-def. \newcommand errors if already defined, but
  // \def silently overrides — but to be safe, reapply after load.
  DefMacro!("\\@gls@removedoption{}",
    "\\PackageWarning{glossaries}{obsolete package option #1 ignored}");

  //======================================================================
  // Perl L26-37: wrap `\@gls@link` in `<ltx:glossaryref>`.
  // In math the term is typeset by the original alone, beside a location-only
  // reference (`\lx@glossaries@glsadd`, below) that sits after the formula. The
  // wrap there was an `XMText` atom of the formula: `alttext` and `tex=` spelled
  // `\lx@glossaries@gls@link{symbols}{v}{…}` and the term was an
  // `<mtext>` holding a nested `<math>` (`$\gls{v}=\frac{d\gls{v}}{dt}$`; Perl
  // identical, with an "XMTok isn't allowed in glossaryref" error;
  // KNOWN_PERL_ERRORS #276).
  Let!("\\lx@orig@glossaries@gls@link", "\\@gls@link");
  DefMacro!("\\@gls@link[]{}{}",
    "\\ifmmode\\expandafter\\lx@glossaries@gls@link@math\
\\else\\expandafter\\lx@glossaries@gls@link@text\\fi[#1]{#2}{#3}");
  DefMacro!("\\lx@glossaries@gls@link@text[]{}{}",
    "\\lx@glossaries@gls@link{\\csname glo@#2@type\\endcsname}{#2}{\\lx@orig@glossaries@gls@link[#1]{#2}{#3}}");
  DefMacro!("\\lx@glossaries@gls@link@math[]{}{}",
    "\\lx@glossaries@glsadd{\\csname glo@#2@type\\endcsname}{#2}\\lx@orig@glossaries@gls@link[#1]{#2}{#3}");
  // glossaries-extra replaces `\@gls@link` with its own
  // (glossaries-extra.sty:3465 `\def\@gls@link[#1]#2#3`), which dropped this
  // wrap: no `\gls` of a glossaries-extra document made a reference, so its
  // `\printglossary` listed nothing (Perl identical). The copy is re-applied
  // over the new definition once glossaries-extra loads (below).
  Let!("\\lx@glossaries@wrap@gls@link", "\\@gls@link");
  // The entry label (arg 2) is only a `key=` string: read it as
  // ExpandedSemiverbatim, never digested, as `\label` reads its label. A
  // digested `beat_frequency` raised "_ can only appear in math mode" per entry
  // (arXiv 2605.01773: 122 underscore labels in a notations glossary, Fatal;
  // Perl's binding digests it too, glossaries.sty.ltxml:30/:89).
  DefConstructor!("\\lx@glossaries@gls@link{} ExpandedSemiverbatim {}",
    "<ltx:glossaryref inlist='#list' key='#2'>#3</ltx:glossaryref>",
    enter_horizontal => true,
    after_digest => sub[whatsit] {
      if let Some(key) = whatsit.get_arg(2) {
        glossary_entry_referenced(&key.to_string())?;
      }
    },
    properties => sub[args] {
      // Perl: $list = ToString($_[1]); $list = 'main' unless $_[1];
      let list = args[0].as_ref().map(|t| t.to_string()).unwrap_or_default();
      let list = if list.is_empty() { "main".to_string() } else { list };
      Ok(stored_map!("list" => list))
    });

  //======================================================================
  // `\glsadd[opts]{label}` (glossaries.sty:5280-5292) writes the entry to the
  // glossary file through `\@@do@wrglossary` (:6299), the writer `\gls` reaches
  // through `\@gls@link` (:3813 → :6246); `\glsaddall` (:5295) and
  // `\glsaddallunused` (:5302) call `\glsadd` per entry. makeindex lists every
  // entry that was written, and `\glsadd` prints no text. Perl wraps only
  // `\@gls@link` (glossaries.sty.ltxml:26-37), and MakeIndex lists an entry
  // only when an `ltx:glossaryref` refers to it (MakeIndex.pm:468), so an entry
  // added by `\glsadd`/`\glsaddall` alone was never listed (ualberta: its whole
  // Glossary and List of Acronyms, 243 words; Perl identical). The wrap emits a
  // location-only reference, `show='none'`: CrossRef leaves it empty and the
  // XSLT renders nothing for it (KNOWN_PERL_ERRORS #276). `\glsadd` is robust
  // (`\newrobustcmd*`), so the wrap is protected too. The reference is emitted
  // only for a defined entry; the original raises the undefined-entry error.
  // In the preamble (`\iflx@glossaries@defer`) the reference is queued with its
  // list and label EXPANDED — `\glsaddall` passes the loop variable
  // `\@glo@entry` — and emitted in the first paragraph of the body (below).
  // In math the reference is placed after the formula (see
  // `\lx@glossaries@glsadd`): an element inside it was an `XMText` atom of the
  // formula (`$\glsadd{x}a+b$` parsed as "[] * a + b").
  // glossaries-extra replaces `\glsadd` with one that calls its `\@glsadd`
  // (glossaries-extra.sty:3571-3604), as do `\glsaddeach` and `\glsstartrange`
  // (:3605, :3617), so the wrap moves to `\@glsadd` once it loads (v1.48, TeX Live 2022, has no `\@glsadd` and its
  // `\glsaddeach` calls `\glsadd`, :2690-2723: `\glsadd` is wrapped again), and the
  // `\@gls@link` wrap is re-applied (above). OXIDIZED_DESIGN_DIVERGENCES #320.
  Let!("\\lx@orig@glossaries@glsadd", "\\glsadd");
  DefMacro!("\\glsadd[]{}",
    "\\ifglsentryexists{#2}{\\lx@glossaries@glsadd@ref{#2}}{}\\lx@orig@glossaries@glsadd[#1]{#2}",
    protected => true);
  RawTeX!(r"\def\lx@glossaries@glsadd@ref#1{\iflx@glossaries@defer
  \edef\lx@glo@add{\noexpand\lx@glossaries@glsadd{\csname glo@#1@type\endcsname}{#1}}%
  \expandafter\lx@glossaries@pushref\expandafter{\lx@glo@add}%
  \else\lx@glossaries@glsadd{\csname glo@#1@type\endcsname}{#1}\fi}%
\def\lx@glossaries@xtr@glsadd#1#2{\ifglsentryexists{#2}{\lx@glossaries@glsadd@ref{#2}}{}%
  \lx@orig@glossaries@@glsadd{#1}{#2}}%
\let\lx@glossaries@wrap@glsadd\glsadd
\AddToHook{package/glossaries-extra/after}{%
  \ifdefined\@glsadd
    \let\lx@orig@glossaries@@glsadd\@glsadd\let\@glsadd\lx@glossaries@xtr@glsadd
  \else
    \let\lx@orig@glossaries@glsadd\glsadd\let\glsadd\lx@glossaries@wrap@glsadd
  \fi
  \let\lx@orig@glossaries@gls@link\@gls@link\let\@gls@link\lx@glossaries@wrap@gls@link}");
  // The location-only reference. Digested in math (a `\gls` or `\glsadd` in a
  // formula), it goes where a `^` float puts an element: the nearest enclosing
  // level that admits it, after the formula (the `p` of inline math). A display
  // formula's `ltx:equation` admits no bare inline element but admits `ltx:text`,
  // so there the reference goes in a `ltx:text` of the equation, after the formula,
  // rather than an `XMText` in it; an entry named only in display math was not
  // listed (silent-loss inventory #20). It reverts to nothing, so the formula's
  // `tex=` is the term's.
  DefConstructor!("\\lx@glossaries@glsadd{} ExpandedSemiverbatim",
    sub[document, args, props] {
      let key = args[1].as_ref().map(|d| d.to_string()).unwrap_or_default();
      let attrs = string_map!("inlist" => prop_string!(props, "list"), "key" => key,
        "show" => "none");
      if prop_bool!(props, "math") {
        if let Some(save) = document.float_to_element("ltx:glossaryref", false)? {
          document.insert_element("ltx:glossaryref", Vec::new(), Some(attrs))?;
          document.set_node(&save);
        } else if let Some(save) = document.float_to_element("ltx:text", false)? {
          document.open_element("ltx:text", None, None)?;
          document.insert_element("ltx:glossaryref", Vec::new(), Some(attrs))?;
          document.close_element("ltx:text")?;
          document.set_node(&save);
        }
      } else {
        document.insert_element("ltx:glossaryref", Vec::new(), Some(attrs))?;
      }
    },
    enter_horizontal => true,
    reversion => "",
    after_digest => sub[whatsit] {
      if let Some(key) = whatsit.get_arg(2) {
        glossary_entry_referenced(&key.to_string())?;
      }
    },
    properties => sub[args] {
      let list = args[0].as_ref().map(|t| t.to_string()).unwrap_or_default();
      let list = if list.is_empty() { "main".to_string() } else { list };
      let math = mode_ends_with("math");
      Ok(stored_map!("list" => list, "math" => math))
    });

  //======================================================================
  // Perl L40-42: skip over hyperref wrapping; we handle it.
  DefMacro!("\\glsdohyperlink{}{}",   "#2");
  DefMacro!("\\glsdonohyperlink{}{}", "#2");
  // Only the link half: glossaries.sty:4302-4306 `\glsdisablehyper` also turns the targets off
  // (`\@glstarget` = `\@secondoftwo`), and glossaries-extra.sty:5204-5210 turns links back on
  // when `\hyperlink` exists but restores `\@glstarget` only if it still is `\glsdohypertarget`
  // (:6558) — so every `\glshyperlink` (:5185; nlctuserguide's `\targetorhyperlink`, :2216-2228)
  // pointed at an anchor `\glstarget` never made. The target choice glossaries.sty itself made
  // (:4295-4301) is kept. Perl L42 disables both (KNOWN_PERL_ERRORS #392). Witnesses:
  // glossaries-extra-manual 1,838 dangling idrefs, datatool-user 1,235, glossaries-user 969,
  // glossariesbegin 44, mfirstuc-manual 32 — every one a destination in the golden PDF.
  RawTeX!(r"\let\lx@glossaries@glstarget\@glstarget\glsdisablehyper\let\@glstarget\lx@glossaries@glstarget");

  // Perl L45: This seems necessary, although it ought to be built in???
  DefMacro!("\\glspostlinkhook", "\\xspace");

  // `\\nopostdesc` in a description prints nothing and drops that entry's `\\glspostdescription`
  // (glossaries.sty:1512-1518, made active by `\\printglossary`, :6558); glossaries-extra's `\\glsxtrnopostpunc`
  // likewise (glossaries-extra.sty:6455). Digested in a definition's description phrase, it classes the phrase, which
  // the list then ends without one (`\\lx@printglossary`).
  DefConstructor!("\\lx@glossaries@nopostdesc", sub[document, _args, _props] {
    let mut node = document.get_element();
    while let Some(element) = node {
      if with(document::get_node_qname(&element), |q| q == "ltx:glossaryphrase") {
        if element.get_attribute("role").as_deref() == Some("description") {
          document.add_class(&mut element.clone(), "ltx_glossary_nopostdesc")?;
        }
        break;
      }
      node = element.get_parent();
    }
  }, reversion => "\\nopostdesc");
  Let!("\\nopostdesc", "\\lx@glossaries@nopostdesc");
  RawTeX!(r"\AddToHook{package/glossaries-extra/after}{\let\glsxtrnopostpunc\lx@glossaries@nopostdesc}");

  //======================================================================
  // Perl L52-83: hook `\@newglossaryentryposthook` so each entry produces
  // a structured `<ltx:glossarydefinition>` with one `<ltx:glossaryphrase>`
  // per field. The keys mirror Perl exactly; the closing `}` is required
  // because the hook body is interpreted as a single argument group.
  // The field macros are copied before the keyvals are digested: they are
  // digested in key order, `description` first, and a `\gls{…}` inside a
  // description runs glossaries' `\ifglshasshort`/`\ifglshaslong`
  // (glossaries.sty:2166-2180), which `\letcs` the same `\@glo@short`/`\@glo@long`
  // to ANOTHER entry's value (undefined when it has none): "\@glo@short
  // undefined" and a wrong short form (Talbot's user guides, whose term
  // descriptions reference abbreviations).
  //
  // In the preamble (`\iflx@glossaries@defer`) the call is queued instead, with
  // the field VALUES, in the `glossaries` token queue (latex_constructs_rust_only.rs
  // §13), and the queue runs at
  // `\begin{document}`. LaTeX typesets a field only in `\printglossary`, once
  // every entry exists, so a field may name an entry defined after it:
  // `\newacronym{endc}{EN-DC}{E-UTRAN-\gls{nr} …}` before `\newacronym{nr}…`
  // (arXiv 2605.14032, 2605.21831), nlctuserguide's `\desc{… \idx{exclusion} …}`
  // before `\gidx{exclusion}` (bib2gls's `.glstex` defines all entries before
  // anything is typeset). Digested at definition each raised "Glossary entry
  // `nr' has not been defined" and lost the reference's text. Entries defined
  // in the body are emitted at once. OXIDIZED_DESIGN_DIVERGENCES #293; guard
  // `class_census::glossaries_preamble_forward_reference`. (A conversion that
  // never reaches `\begin{document}` emits no preamble definitions.)
  // (`\@glo@<field>` suffix, key)
  const GLO_FIELDS: [(&str, &str); 17] = [
    ("name", "name"), ("desc", "description"), ("symbol", "symbol"),
    ("symbolplural", "symbolplural"), ("text", "text"), ("plural", "plural"),
    ("first", "first"), ("firstplural", "firstplural"), ("sort", "sort"),
    ("counter", "counter"), ("see", "see"), ("parent", "parent"),
    ("prefix", "prefix"), ("short", "short"), ("shortpl", "shortplural"),
    ("long", "long"), ("longpl", "longplural"),
  ];
  let snapshot: String = GLO_FIELDS.iter()
    .map(|(f, _)| format!("\\let\\lx@glo@{f}\\@glo@{f}")).collect();
  let by_macro: Vec<String> = GLO_FIELDS.iter()
    .map(|(f, k)| format!("{k}=\\lx@glo@{f}")).collect();
  let by_value: Vec<String> = GLO_FIELDS.iter()
    .map(|(f, k)| format!("{k}={{\\unexpanded\\expandafter{{\\@glo@{f}}}}}")).collect();
  // The references of a preamble `\glsadd` are queued apart and carried into the
  // first paragraph that opens, through a one-shot `\everypar` that restores the
  // one it replaced: emitted at the flush, a reference opened a paragraph LaTeX
  // does not have, an empty `ltx:para` whenever the body starts with vertical
  // material (`\maketitle`, `\section`), which shifted every later document-level
  // paragraph id. When no paragraph opens (or the `\everypar` is replaced first),
  // they are emitted at `\end{document}`. The `\everypar` is restored only
  // while it still holds just the one-shot: code that added to it meanwhile
  // (`\everypar\expandafter{\the\everypar\foo}`) keeps its addition, and the
  // one-shot left in it does nothing once it has fired.
  RawTeX!(r"\newif\iflx@glossaries@defer
\global\lx@glossaries@defertrue
\newif\iflx@glossaries@carry
\newtoks\lx@glossaries@everypar
\def\lx@glossaries@push{\lx@queue@gpush{glossaries}}%
\def\lx@glossaries@pushref{\global\lx@glossaries@carrytrue\lx@queue@gpush{glossaries@refs}}%
\def\lx@glossaries@flush{\global\lx@glossaries@deferfalse
  \lx@queue@use{glossaries}\lx@queue@clear{glossaries}%
  \iflx@glossaries@carry
    \global\lx@glossaries@everypar\everypar\global\everypar{\lx@glossaries@parrefs}%
  \fi}%
\def\lx@glossaries@userefs{\global\lx@glossaries@carryfalse
  \lx@queue@use{glossaries@refs}\lx@queue@clear{glossaries@refs}}%
\def\lx@glossaries@parrefs{\iflx@glossaries@carry\expandafter\lx@glossaries@parrefs@fire\fi}%
\def\lx@glossaries@parrefs@only{\lx@glossaries@parrefs}%
\def\lx@glossaries@parrefs@fire{\lx@glossaries@userefs
  \edef\lx@glo@everypar{\the\everypar}%
  \ifx\lx@glo@everypar\lx@glossaries@parrefs@only
    \global\everypar\lx@glossaries@everypar\expandafter\the\expandafter\everypar
  \fi}%
\AtBeginDocument{\lx@glossaries@flush}%
\AtEndDocument{\iflx@glossaries@carry\lx@glossaries@userefs\fi}");
  // The sort key recorded is the entry's own, `\\glo@<label>@sort` (`\\@gls@defsort`): `\\@glo@storeentry` has just
  // rewritten `\\@glo@sort` with makeindex's quote character before each special one (glossaries.sty:3204-3209,
  // `\\@gls@checkmkidxchars` :3923; xindy's `\\"` escapes), which makeindex strips again before it compares. Repro
  // index-bib/glossary_sort_key_is_its_string.
  DefMacro!("\\@newglossaryentryposthook",
    "\\expandafter\\let\\expandafter\\@glo@sort\\csname glo@\\@glo@label @sort\\endcsname\
\\iflx@glossaries@defer\\expandafter\\lx@glossaries@deferentry\
\\else\\expandafter\\lx@glossaries@postentry\\fi");
  // The display keys a package adds with `\\glsaddkey` (glossaries.sty:2748, each with its `\\glsentry…`
  // accessors; glosmathtools.sty:185 `descseclang`, a second-language description its glossary style prints) are
  // recorded too: each with its default, and an entry's value becomes a phrase when it differs from that default
  // (`\\ifx` of the two macros). `\\glsaddstoragekey` keys (glossaries.sty:2720-2747) hold data for code and are
  // never printed (glossaries-extra's `category`/`alias`/`seealso`, :2503-2504, :9845; glosmathtools' `dot`, whose
  // default `\\glsadd`s), so they stay unrecorded. The user-level command is wrapped: glossaries-extra replaces the
  // internal `\\@glsaddkey` (glossaries-extra.sty:4771). Perl keeps the fixed key list (glossaries.sty.ltxml:56-82;
  // KNOWN_PERL_ERRORS #442). Repro index-bib/glossary_user_keys_and_parents.
  RawTeX!(r"\let\lx@glossaries@userkeys\@empty
\def\lx@glossaries@addkey#1#2#3{\key@ifundefined{glossentry}{#2}%
  {\csdef{lx@glo@default@#2}{#3}\appto\lx@glossaries@userkeys{,#2}}{}#1{#2}{#3}}%
\renewcommand*{\glsaddkey}{\@ifstar{\lx@glossaries@addkey\@sglsaddkey}{\lx@glossaries@addkey\@glsaddkey}}%
\def\lx@glossaries@userkv{\let\lx@glo@userkv\@empty
  \@for\lx@glo@k:=\lx@glossaries@userkeys\do{\ifx\lx@glo@k\@empty\else
    \expandafter\ifx\csname @glo@\lx@glo@k\expandafter\endcsname\csname lx@glo@default@\lx@glo@k\endcsname\else
      \eappto\lx@glo@userkv{,\lx@glo@k={\expandafter\expandonce\csname @glo@\lx@glo@k\endcsname}}\fi\fi}}");
  RawTeX!(&s!("\\def\\lx@glossaries@postentry{{{snapshot}\
\\lx@glossaries@userkv\\expandafter\\lx@glossaries@postentry@\\expandafter{{\\lx@glo@userkv}}}}"));
  RawTeX!(&s!("\\def\\lx@glossaries@postentry@#1{{\
\\lx@glossaries@newentry{{\\@glo@type}}{{\\glslabel}}{{{}#1}}}}", by_macro.join(",")));
  RawTeX!(&s!("\\def\\lx@glossaries@deferentry{{\\lx@glossaries@userkv\\edef\\lx@glo@entry{{\
\\noexpand\\lx@glossaries@newentry{{\\@glo@type}}{{\\glslabel}}{{{}\\unexpanded\\expandafter{{\\lx@glo@userkv}}}}}}\
\\expandafter\\lx@glossaries@push\\expandafter{{\\lx@glo@entry}}}}", by_value.join(",")));

  // Perl L85-97: DefConstructor that emits the structured definition.
  // Iterate the keyvals in sorted-by-key order and insert one
  // `<ltx:glossaryphrase>` per non-empty value (matches Perl's
  // `if ToString($value)` guard).
  // Arg 2, the label `\glslabel`, is ExpandedSemiverbatim (see `\lx@glossaries@gls@link`).
  // An entry's fields are its stored data, which LaTeX typesets only where the entry is used — in a glossary
  // `\printglossary` prints, at a `\gls` (glossaries.sty:2341-2346 stores them by `\def`). The
  // definition is digested here for the glossary list the post-processor builds from it, so the diagnostics of that
  // digest are held (logger.rs `DiagnosticsHold::defer`) and raised only once a printed glossary holds the entry: a
  // referenced entry (`glossary_entry_referenced`) and a `\printglossary` (`\lx@printglossary`). An entry never used
  // raises nothing, as in pdflatex (2104.09252: `name={$J_p_p$}` unused, a "Double subscript" Error; Perl shares it,
  // KNOWN_PERL_ERRORS #1093; OXIDIZED_DESIGN_DIVERGENCES #859). A use itself typesets the field from its macros and errs there, as pdflatex does.
  // Repro index-bib/unused_glossary_entry_raises_nothing.
  DefPrimitive!("\\lx@glossaries@newentry{}{}{}", sub[(list, key, keyvals)] {
    let key_text = Expand!(key.clone()).to_string();
    let record = |fields: Tokens| -> Result<Tokens> {
      let entry = Invocation!(T_CS!("\\lx@glossaries@newentry@"), vec![list.clone(), key.clone(), fields]);
      // (a `{` would show in the `tex` of a formula around the entry: 1009.5431)
      let entry = [&[T_CS!("\\begingroup"), T_CS!("\\lx@glossaries@all@used")], entry.unlist_ref().as_slice(), &[T_CS!("\\endgroup")]]
        .concat();
      Ok(Invocation!(T_CS!("\\lx@glossaries@stored"), vec![Tokens::new(entry)]))
    };
    // (a note in a field is numbered where the glossary prints it, not here)
    let notes = counter_value("footnote")?;
    let hold = util::logger::DiagnosticsHold::begin();
    let digested = digest_if_it_ends(record(keyvals.clone())?).and_then(|entry| match entry {
      Some(entry) => Ok(entry),
      None => {
        let entry = record(fields_that_end(&key_text, keyvals, record)?)?;
        digest_if_it_ends(entry.clone())?.map_or_else(|| digest(entry), Ok)
      },
    });
    set_counter("footnote", notes)?;
    if hold.errors_raised() + hold.warnings_raised() == 0 {
      hold.commit();
    } else if let Some(deferred) = hold.defer() {
      let id = util::logger::keep_deferred(deferred);
      util::logger::defer_to_label(&glossary_entry_label(&key_text), "glossary", id);
    }
    Ok(vec![digested?])
  });
  // A printed glossary lists the entries the document used, so a `\gls` in a field prints there as one used before:
  // `long={machine learning (\gls{ml})}` in the entry `ml` ends (glossaries.sty:2054).
  // Nor does the entry's record use one up: LaTeX has not typeset it yet (KPE #1587).
  RawTeX!(r"\def\lx@glossaries@all@used{\def\ifglsused##1##2##3{##2}\let\glsunset\@gobble\let\glslocalunset\@gobble
  \let\glsreset\@gobble\let\glslocalreset\@gobble}");
  // (an entry made in a formula is no part of it: 1009.5431)
  DefPrimitive!("\\lx@glossaries@stored{}", sub[(entry)] { Ok(vec![digest_stored_entry(entry)?]) });
  DefConstructor!("\\lx@glossaries@newentry@{} ExpandedSemiverbatim RequiredKeyVals",
    sub[document, args, _props] {
      let list = args[0].as_ref().map(|d| d.to_string()).unwrap_or_else(|| "main".to_string());
      let key  = args[1].as_ref().map(|d| d.to_string()).unwrap_or_default();
      document.open_element("ltx:glossarydefinition",
        Some(string_map!("key" => key, "inlist" => list)), None)?;
      if let Some(kv_digested) = args[2].as_ref()
        && let DigestedData::KeyVals(ref kvs) = *kv_digested.data() {
          // Sort by role (Perl: `sort keys %$hash`).
          let mut pairs: Vec<(String, ArgWrap)> = kvs.get_pairs()
            .map(|(k, v)| (k.clone(), v.clone())).collect();
          pairs.sort_by(|a, b| a.0.cmp(&b.0));
          for (role, val) in pairs {
            let val_str = val.to_string();
            if val_str.is_empty() { continue; }
            // Insert <ltx:glossaryphrase key=key role=role>val</ltx:glossaryphrase>.
            // Perl inserts the DIGESTED value (glossaries.sty.ltxml:96,
            // `insertElement('ltx:glossaryphrase', $value, …)` after
            // KeyVals::beDigested), so a `$\alpha$` name is math and an
            // `\emph` description is emphasis; absorbing `val_str` wrote the
            // TeX source (`\emph{in}`) as text. The string is the fallback.
            let digested = kvs.get_value_digested(&role).cloned();
            // A key outside the fixed fields is a recorded `\\glsaddkey` display key (`\\lx@glossaries@userkv`):
            // classed, so the glossary list prints it and no other phrase role.
            let mut attributes = string_map!("key" => key.clone(), "role" => role.clone());
            if !GLO_FIELDS.iter().any(|(_, field)| *field == role) {
              attributes.insert("class".to_string(), "ltx_glossary_userkey".to_string());
            }
            document.open_element("ltx:glossaryphrase", Some(attributes), None)?;
            // The `sort` and `parent` values are data, compared as strings (makeindex's sort key, the parent's
            // label): their source text, not set in the font (OT1 prints the sanitized `\\` and `"` as `“` `”`). Repro
            // index-bib/glossary_sort_key_is_its_string.
            match digested {
              Some(value) if matches!(role.as_str(), "sort" | "parent") => {
                document.absorb_string(&value.untex()?, NO_PROPERTIES)?;
              },
              Some(value) => document.absorb(&value, None)?,
              None => {
                document.absorb_string(&val_str, NO_PROPERTIES)?;
              },
            }
            document.close_element("ltx:glossaryphrase")?;
          }
        }
      document.close_element("ltx:glossarydefinition")?;
    },
    // The fields are the entry's stored data, which LaTeX typesets only where the entry is used (`\gls`, the glossary
    // `\printglossary` prints): an `&` in one (`\newacronym{cisa}{CISA}{Cybersecurity & Infrastructure Security
    // Agency}`, never used, 2602.09131) is no alignment tab here but the character, as in an index entry
    // (sect11.rs `\@index`; ruling 2026-10-10 on stored metadata, OXIDIZED_DESIGN_DIVERGENCES #679). A use still
    // typesets the field from its macros: `\gls{cisa}` errs as pdflatex does. Perl digests them as text (KNOWN_PERL_ERRORS
    // #892). Guard `perfect_kernel_batch69a::glossary_entry_ampersand_is_stored_text`.
    before_digest => {
      Let!(T_ALIGN!(), T_CS!("\\&"));
      increment_align_group_count();
    },
    after_digest => {
      decrement_align_group_count();
    },
    bounded => true,
    reversion => ""
  );

  //======================================================================
  // Perl L101-104: redefine `\printglossary` to dispatch to our constructor.
  DefMacro!("\\printglossary",
    "\\global\\let\\warn@noprintglossary\\relax\
\\@ifnextchar[{\\lx@printglossary}{\\lx@printglossary[type=main]}");
  // Perl L105.
  Let!("\\printnoidxglossary", "\\printglossary");

  // Perl L107-117: emit `<ltx:glossary>` placeholder with computed id,
  // list, and title. The XSLT pipeline later expands it into the actual
  // rendered glossary entries.
  // The list's styles print `\\glspostdescription` after each entry's description (glossaries.sty:305-309: a period
  // unless `nopostdot`; glossaries-extra.sty:57 passes `nopostdot`, :538-554 `postdot`/`postpunc`). It is digested
  // here, under the call's own `nopostdot` key (:7587) and style, and carried in a `ltx_glossary_postdescription`
  // definition the post-processor appends to each description and removes (MakeIndex). Perl prints none
  // (glossaries.sty.ltxml:107-123, MakeIndex.pm:479-481; OXIDIZED_DESIGN_DIVERGENCES #1180). Witnesses 2311.07621,
  // 2510.09447 (renewed to empty).
  DefConstructor!("\\lx@printglossary OptionalKeyVals",
    "<ltx:glossary xml:id='#id' lists='#list'>\
<ltx:title font='#titlefont' _force_font='true'>#title</ltx:title>\
?#postdesc(<ltx:glossarydefinition class='ltx_glossary_postdescription'>\
<ltx:glossaryphrase role='postdescription'><ltx:text font='#postdescfont' _force_font='true'>\
<ltx:text font='#postdescfont' _force_font='true'>#postdesc</ltx:text></ltx:text></ltx:glossaryphrase></ltx:glossarydefinition>)()\
</ltx:glossary>",
    properties => sub[args] {
      // Perl L113-117 — compute type (default 'main'), title (digest
      // \@glotype@<type>@title), and id (docid + ".glo." + cleaned type).
      let keyval = |key: &str| args[0].as_ref().and_then(|d| {
        if let DigestedData::KeyVals(ref kvs) = *d.data() {
          kvs.get_value(key).map(|v| v.revert().unwrap_or_default())
        } else { None }
      });
      let typ = keyval("type").map(|v| v.to_string()).unwrap_or_else(|| "main".to_string());
      // glossaries.sty:7546-7548: `title=` sets `\glossarytitle`, which the heading prints instead of the type's
      // title (:6529-6552; glosmathtools `\printglossary[title=...]`). Perl reads only `type` (SHARED).
      let title_tokens = keyval("title").unwrap_or_else(|| Tokens!(T_CS!(s!("\\@glotype@{typ}@title"))));
      let title = digest(title_tokens)
        .map(|d| d.to_string()).unwrap_or_default();
      let docid = lookup_value("thedocument@ID")
        .and_then(|v| match v { Stored::String(s) => Some(to_string(s)), _ => None })
        .unwrap_or_default();
      let cleaned = typ.chars().filter(|c| c.is_alphanumeric()).collect::<String>();
      let id = if docid.is_empty() {
        format!("glo.{cleaned}")
      } else {
        format!("{docid}.glo.{cleaned}")
      };
      let mut props = stored_map!("list" => typ, "id" => id, "title" => title);
      begin_mode("restricted_horizontal")?;
      let postdesc = (|| {
        // the call's `nopostdot` through glossaries' own choice key (:7587; xkeyval errs on a value other than
        // true/false, our `\define@choicekey` does not, as Perl's: OD #1180)
        if let Some(value) = keyval("nopostdot") {
          let mut set = TokenizeInternal!("\\setkeys{printgloss}{nopostdot").unlist();
          if !value.to_string().trim().is_empty() {
            set.push(T_OTHER!("="));
            set.extend(value.unlist());
          }
          set.push(T_END!());
          digest(Tokens::new(set))?;
        }
        if glossary_style_prints_postdescription(keyval("style"))? {
          digest(Tokens!(T_CS!("\\glspostdescription"))).map(Some)
        } else {
          Ok(None)
        }
      })();
      end_mode("restricted_horizontal")?;
      if let Some(postdesc) = postdesc?
        && !postdesc.to_string().trim().is_empty()
      {
        // (the list's font is the outer text's, which the descriptions, digested where defined, do not carry: 1806.05026's
        // backmatter list is small sans; the inner text holds the renewal's own font, `\textbf{!}`, relative to it)
        if let Some(font) = lookup_font() {
          props.insert("postdescfont", Stored::Font(font));
        }
        props.insert("postdesc", Stored::from(postdesc));
      }
      Ok(props)
    },
    after_digest => sub[whatsit] {
      // Perl L114: noteBackmatterElement(<whatsit>, 'ltx:glossary');
      note_backmatter_element(whatsit, "ltx:glossary");
      // the entries referenced so far (and every later one) are printed: their definitions' held diagnostics are raised
      if !lookup_bool(GLO_PRINTED) {
        assign_value(GLO_PRINTED, true, Some(Scope::Global));
        for key in lookup_vecdeque(GLO_REFERENCED).unwrap_or_default() {
          util::logger::note_label_use(&glossary_entry_label(&key.to_string()), "glossary");
        }
      }
    },
    before_construct => sub[doc, whatsit] {
      // Perl L117: adjustBackmatterElement($_[0], $_[1]);
      adjust_backmatter_element(doc, whatsit)?;
    }
  );

  // glossaries-extra's label-prefix commands are NOT stubbed here: the raw
  // glossaries-extra-bib2gls.sty (:430-452) defines them, and `\dgls`
  // (:564-576) resolves a label through the list they build. No-op stubs here
  // (batch 22) kept that list empty, so every `\dgls`/`\idx` reference of the
  // Talbot manuals fell back to "??" (nlctuserguide's `\idx` = `\dgls`).
});
