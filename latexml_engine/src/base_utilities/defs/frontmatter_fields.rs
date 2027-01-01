//! `LoadDefinitions!` part 3: the frontmatter field macros (author markup, field marks, abstract, keywords, contacts,
//! ORCID, thanks, notes).

use latexml_core::util::msc;

use super::*;

mod contacts;
pub(in crate::base_utilities) use contacts::*;
mod names;
pub(in crate::base_utilities) use names::*;

use crate::base_utilities::{
  defs::frontmatter_api::spacing_formulas_as_space,
  frontmatter::{
    LIST_MARK, MARK_FROM_COUNTER, MARK_UNKNOWN,
    classify::title_code::{reads_arguments, title_code_author_definitions},
    observer::events::{
      self, Event, EventKind, events_text, lex_body_with_inks, lex_events, opening_ink,
    },
  },
};

pub(in crate::base_utilities) fn load() -> Result<()> {
  //======================================================================
  // Some shorthands?

  // The classes set the title, subtitle and date in a `center`, where `\\` is LaTeX's again (article.cls:240-251,
  // llncs.cls:1019-1027, latex.ltx:15407-15410): a field is queued with that where the document made `\\` another
  // command (2502.19049's `\def\\#1{\backslash{#1}}`), where LaTeX is loaded (not `\input amstex`: 0907.3409,
  // alg-geom9611007, math0102159, math9809098). Perl runs the document's.
  DefMacro!("\\lx@with@latex@cr{}{}", sub[(content, setter)] {
    // (a field of spaces stays void: `\lx@add@frontmatter`)
    let void = content.unlist_ref().iter().all(is_space_or_implicit_space);
    let mut call = setter.unlist();
    call.push(T_BEGIN!());
    let latex_cr = T_CS!("\\@normalcr");
    if !void && is_defined_token(&latex_cr) && !x_equals(&T_CS!("\\\\"), &latex_cr) {
      call.extend([T_CS!("\\let"), T_CS!("\\\\"), T_CS!("\\@normalcr")]);
    }
    call.extend(content.unlist());
    call.push(T_END!());
    Ok(Tokens::new(call))
  });
  DefMacro!(
    "\\lx@add@title[]{}",
    "\\lx@with@latex@cr{#2}{\\lx@clear@frontmatter{ltx:title}\\lx@add@frontmatter{ltx:title}[#1]}"
  );
  DefMacro!(
    "\\lx@add@toctitle[]{}",
    "\\lx@clear@frontmatter{ltx:toctitle}\\lx@add@frontmatter{ltx:toctitle}[#1]{#2}"
  );
  DefMacro!(
    "\\lx@add@subtitle[]{}",
    "\\lx@with@latex@cr{#2}{\\lx@clear@frontmatter{ltx:subtitle}\\lx@add@frontmatter{ltx:subtitle}[#1]}"
  );

  // careful: the "name", #2, can contain much more than just the name!
  // Rust-only (OXIDIZED_DESIGN_DIVERGENCES #967): a membership grade the name writes after its comma (`Cat Cole,
  // \textit{Fellow, IEEE}`, 2107.05093, 2302.11403, 2602.16174) is the author's `membership` contact, no part of the
  // name (`membership_read_out`). An author's whole content that is a collaboration framed as a remark (elsarticle's
  // `\author{On behalf of the KM3NeT Consortium}`, 1201.5050) is the reading's collaboration of the authors before it
  // (`frames_the_names`). Perl: both the personname's text.
  DefMacro!("\\lx@add@creator [] {}", sub[(attr, name)] { creator_call(attr, name) });
  DefMacro!("\\lx@add@author[]{}", sub[(attr, name)] { creator_call(attr, name) });
  // Author content is digested at `\author` time, before a class's title
  // box can define `\inst` (bfhsciposter.cls:445,476 sets it to a
  // superscript inside its title box; beamerbasetitle.sty:262
  // `\providecommand\inst[1]{}`), so `\inst` is provided for the author
  // content ONLY — the shape of Perl's `\lx@author@withsup`
  // (Base_Utility.pool.ltxml:729) — and with its frontmatter MEANING: an
  // affiliation-link request (llncs.cls.ltxml:50
  // `\lx@request@frontmatter@annotation[affiliation]`), never a typeset
  // superscript — except a footnote-SYMBOL mark (`\inst{*}`, `\inst{\dagger}`:
  // an equal-contribution note, not an affiliation number), which keeps its
  // glyph exactly as `rewrite_symbol_superscripts` keeps `$^{*}$` (OXIDIZED
  // #52), so the poster's `*` stays visible as pdflatex renders it.
  // `\providecommand`, so a class binding's own `\inst` wins; scoped, so a
  // class's later `\newcommand\inst` (ptptex.cls:616) is not blocked.
  // SURPASS, KNOWN_PERL_ERRORS #201 (Perl: `undefined:\inst` on the poster
  // witness, whose class defines `\inst` only inside its title box).
  // `\def`, not `\providecommand`: inside author content `\inst{n}` ALWAYS
  // means "link to affiliation n" (llncs' own `\inst` is this same request),
  // and K11 may have rerouted a raw class's document-level `\inst` (the
  // affiliation LIST setter, ptptex/jpsj2) before any author is read. A
  // save/restore pair, not a group: author content may carry a `\\` line
  // break (keyval2e-guide `\author{Name \Email{…}\\Preston, …}`), and an
  // extra `\bgroup…\egroup` around it adds one more mode-check error per
  // author. An ORCID link in the name is the author's ORCID (`\lx@author@href`, batch 103b; a defined `\href` only,
  // and saved once, so a nested author restores the document's).
  DefMacro!(
    "\\lx@author@withinst{}",
    "\\let\\lx@saved@inst\\inst\\def\\inst##1{\\lx@inst@mark{##1}}\\ifx\\href\\lx@author@href\\else\\let\\lx@saved@href\\href\\ifx\\href\\@undefined\\else\\let\\href\\lx@author@href\\fi\\fi\\lx@author@markup@begin\\expandafter\\lx@author@markup@run\\expandafter{\\lx@author@markup@unprovide}{#1}\\let\\inst\\lx@saved@inst\\let\\href\\lx@saved@href"
  );
  // A raw class's own author markup — `\fnms`/`\snm`/`\inits`/`\degs`/`\roles`, its `\orcid` — is often defined only
  // inside the class's `\author` (IOS-Book-Article.cls:1146-1184, econsocart.cls:2095-2160), which the locked kernel
  // `\author` replaces, so the author content met it undefined (IOS: 2407.04130, 2609.06231, 13776, 15113, 28673;
  // econsocart: 2609.06865; OXIDIZED_DESIGN_DIVERGENCES #444). Only when the lock refused an `\author`
  // (`\author:redefined`), each one still undefined takes, for the author content, OmniBus's meaning
  // (OmniBus.cls.ltxml:97-102: `\prefix`, `\suffix`, `\fnms`, `\snm`, `\inits`; `\orcid`, omnibus_cls.rs) or the
  // classes' own identity one (`\degs`, `\roles`: IOS-Book-Article.cls:1153-1174; `\particle`: econsocart.cls:2104) and
  // is undefined again after it; a class's or binding's own definition stands, and elsewhere an undefined one still
  // errors as in pdflatex. The restore list is captured before the content runs, so a nested author keeps it.
  DefMacro!(
    "\\lx@author@markup@provide{}{}",
    "\\ifx#1\\@undefined\\let#1#2\\expandafter\\def\\expandafter\\lx@author@markup@unprovide\\expandafter{\\lx@author@markup@unprovide\\let#1\\@undefined}\\fi"
  );
  DefMacro!("\\lx@author@markup@begin", sub[()] { Ok(author_markup_begin(false)?.begin) });
  DefMacro!("\\lx@author@markup@run{}{}", "#2#1");
  DefMacro!("\\lx@author@orcid[]{}", "\\lx@add@orcid{#2}");
  DefMacro!("\\lx@inst@mark{}", sub[(label)] {
    let call = if is_footnote_symbol_operand(label.unlist_ref()) {
      Tokens::new(keepsup(label.unlist()))
    } else {
      Invocation!(
        T_CS!("\\lx@request@frontmatter@annotation"),
        vec![Some(Tokens!(T_LETTER!("a"), T_LETTER!("f"), T_LETTER!("f"), T_LETTER!("i"), T_LETTER!("l"), T_LETTER!("i"), T_LETTER!("a"), T_LETTER!("t"), T_LETTER!("i"), T_LETTER!("o"), T_LETTER!("n"))), Some(label)]
      )
    };
    Ok(call)
  });
  DefMacro!(
    "\\lx@add@editor[]{}",
    "\\lx@add@frontmatter{ltx:creator}[role=editor,#1]{\\lx@personname{#2}}"
  );
  DefMacro!(
    "\\lx@add@translator[]{}",
    "\\lx@add@frontmatter{ltx:creator}[role=translator,#1]{\\lx@personname{#2}}"
  );

  DefMacro!(
    "\\lx@add@date[]{}",
    "\\lx@with@latex@cr{#2}{\\lx@clear@frontmatter{ltx:date}[role=created,#1]\\lx@add@frontmatter{ltx:date}[role=created,#1]}"
  ); // no duplicates w/same role
  DefMacro!("\\lx@copyright@holder", "");
  DefMacro!("\\lx@copyright@date", "");
  DefMacro!("\\lx@add@copyright{}", "\\lx@add@date[role=copyright]{#1}");
  // Next two are for when copyright holder & year are given by 2 separate macros
  DefMacro!(
    "\\lx@add@copyrightholder{}",
    "\\gdef\\lx@copyright@holder{#1}\\lx@add@copyright{\\lx@copyright@holder\\ \\lx@copyright@date}"
  );
  // A year with no holder is the year alone: Perl's `\ifx.\lx@copyright@holder.` (Base_Utility.pool
  // .ltxml:606-608; aipproc's `\copyrightyear`) compares `.` with the macro and never holds, so it read ", 2020" (KPE #418).
  DefMacro!(
    "\\lx@add@copyrightyear{}",
    "\\gdef\\lx@copyright@date{#1}\\lx@add@copyright{\\ifx\\lx@copyright@holder\\@empty\\else\\lx@copyright@holder, \\fi\\lx@copyright@date}"
  );

  // Where the abstract SITS in the source: an empty internal marker constructed at
  // the current point when the abstract is queued (both the `{abstract}` env and a
  // class's `\abstract{…}` store route through the two macros below). The
  // abstract-only fallback reads it to tell title-page LAYOUT (what precedes the
  // abstract) from BODY (what follows it) — the flush point (first `\section`, or
  // `\end{document}`) cannot: a sectionless manual would otherwise see its whole
  // body as cover. `_Capture_`-suffixed names are admitted anywhere by the model
  // (model.rs) so no paragraph is auto-opened; every marker is removed by
  // `insert_frontmatter`/`remove_frontmatter_marks` before output. OXIDIZED_DESIGN #246.
  //
  // A LATE abstract — queued after `\maketitle`'s flush (`\lx@frontmatterhere`'s `after_digest`), which placed it
  // with the head of the frontmatter (the eager build digests the whole queue there) or leaves it to
  // `insert_late_frontmatter` (a streamed one) — gets a marker of its own (`LATE_ABSTRACT_MARK`): the title-page text
  // printed between `\maketitle` and it is its cover, and the abstract goes behind that (`place_abstract_after_cover`,
  // OXIDIZED_DESIGN_DIVERGENCES #903; AAAI's `\affiliations` in its `\@maketitle` deposit, 2011.04405, 2102.01904;
  // hand-typeset lines, 1302.5352, 1702.07128). Settled at once where the abstract is placed, so no marker outlives
  // its reader (s107: 8 docs leaked `<_Frontmatter_Capture_>`; lips' `\DocInput`-ed `\begin{abstract}` after
  // `\maketitle`).
  DefConstructor!("\\lx@frontmatter@mark{}", sub[document, _args, props] {
    // Only once there is an open element to sit in: a preamble `\abstract{…}`
    // (svjour's setter, fixture structure/svabstract) is constructed BEFORE the
    // whatsit that opens <ltx:document>, and inserting anything there auto-creates
    // the root early (a duplicated RelaxNGSchema PI). Construction runs after
    // digestion, so the digest-time `inPreamble` flag is useless here — ask the
    // tree via the current element (which, unlike the root element, also holds
    // inside a streaming fragment; 114_streaming_structure faketitlepage).
    if document.get_element().is_none() {
      return Ok(());
    }
    if !lookup_bool("frontmatter_done") {
      document.insert_mark(FRONTMATTER_MARK, None)?;
    } else if prop_bool!(props, "late") {
      let ordinal = match props.get("late_mark") {
        Some(&Stored::Int(n)) => n.to_string(),
        _ => String::new(),
      };
      let attrib: HashMap<String, String> =
        [(LATE_MARK_ORDINAL.to_string(), ordinal)].into_iter().collect();
      let marker = document.insert_element(LATE_ABSTRACT_MARK, Vec::new(), Some(attrib))?;
      settle_late_abstract_mark(document, marker)?;
    }
  },
  // (each late marker's ordinal, which the abstract its command adds carries: [`LATE_MARK_ORDINAL`])
  properties => {
    Ok(if lookup_bool("lx_frontmatter_here_digested") {
      let ordinal = lookup_int(LATE_MARKS) + 1;
      set_late_mark(ordinal);
      stored_map!("late" => true, "late_mark" => Stored::Int(ordinal))
    } else {
      SymHashMap::default()
    })
  });
  // Field provenance (frontmatter model M3, stage S1): `\lx@field@mark<prefix><store>{<field>}` — the store, a macro
  // without parameters, redefined (`<prefix>` `\def` or `\gdef`, the store's own scope at the setter) with the same
  // tokens, each now carrying out-of-band provenance "token <i> of field <field>" (`Token::prov`). Nothing is added to
  // the store: every token operation sees exactly the tokens pdflatex sees (`\ifx\@title\same`, `\equal`, xstring's
  // `\StrLen`/`\StrLeft`, `\pdfstrcmp`, `\@gobble`, `\@car`, `\csname`, `\write`), since token equality and every
  // character form ignore the provenance. What expands from a stamped token inherits it and what is digested from
  // one carries it (`fieldProv`), so the document's own print of the store is known for the field's ink by
  // construction (core `Document::absorb`'s field runs; [`lift_marked_field_ink`]). The kernel `\title` and `\author`
  // (sect05.rs) call it after the frontmatter took its copy. An empty or blank value is left as it is; anything but
  // a parameterless macro is left alone. OXIDIZED_DESIGN #715.
  DefMacro!("\\lx@field@mark Token DefToken {}", sub[(prefix, store, field)] {
    let field = field.to_string();
    let Some(field_id) = field_id(field.trim()) else {
      return Ok(Tokens::default());
    };
    let Some(defn) = lookup_definition(&store)? else {
      return Ok(Tokens::default());
    };
    if defn.get_parameters().is_some_and(|p| !p.get_parameters().is_empty()) {
      return Ok(Tokens::default());
    }
    let Some(ExpansionBody::Tokens(value)) = defn.get_expansion() else {
      return Ok(Tokens::default());
    };
    if value.unlist_ref().iter().all(|t| t.get_catcode() == Catcode::SPACE) {
      return Ok(Tokens::default());
    }
    // Each call's positions follow the previous call's (`lx_field_base_<id>`), so a copy of an earlier value
    // (`\let\old\@title`, then `\title{Short}`) is never taken for a print of this one (review finding 7).
    let base = usize::try_from(lookup_int(&s!("lx_field_base_{field_id}"))).unwrap_or(0);
    let len = value.unlist_ref().len();
    if base + len > usize::from(FIELD_PROV_POS_MASK) {
      // out of positions: this value is not stamped, and no earlier copy can be whole of it
      assign_value(&s!("lx_field_extent_{field_id}"), String::new(), Some(Scope::Global));
      assign_value(&s!("lx_field_range_{field_id}"), String::new(), Some(Scope::Global));
      // (the frontmatter observer's ledger: OXIDIZED_DESIGN_DIVERGENCES #837)
      note_field_stamp(field_id, None, len);
      return Ok(Tokens::default());
    }
    assign_value(&s!("lx_field_base_{field_id}"), (base + len) as i64, Some(Scope::Global));
    // this call's positions: a print is of the value it sets only within them (an earlier call's print or copy, r12,
    // r13, is not joined with it, [`field_ink_runs`])
    assign_value(
      &s!("lx_field_range_{field_id}"),
      s!("{base}:{}", base + len),
      Some(Scope::Global),
    );
    // The field's extent: the position of every token of the value that bears ink or makes it (a character, a
    // control sequence, an active character; a macro's expansion and a primitive's arguments are covered from its
    // position, core `gullet::field_cover_of`), which a whole print covers, all of them: a fragment the document
    // takes of the value (`\StrLeft{\@title}{5}` of `About \nm`, `\@car`, `\@gobble`) leaves some out (review
    // finding 2). Not a space, a brace, `$`, `^`, `_`, `&`, `#`: what they make is covered by the tokens around them.
    // (as `start:end` intervals, end exclusive, joined by `,`: the form of a run's cover, [`field_ink_runs`])
    // The value's characters (a letter, an other character) are kept apart too: a print digests each once, so a run
    // that holds one twice read the value again ([`field_ink_runs`]).
    let mut extent: Vec<(usize, usize)> = Vec::new();
    let mut chars: Vec<(usize, usize)> = Vec::new();
    let push = |intervals: &mut Vec<(usize, usize)>, at: usize| match intervals.last_mut() {
      Some((_, end)) if *end == at => *end += 1,
      _ => intervals.push((at, at + 1)),
    };
    for (i, t) in value.unlist_ref().iter().enumerate() {
      let code = t.get_catcode();
      if matches!(
        code,
        Catcode::LETTER | Catcode::OTHER | Catcode::CS | Catcode::ACTIVE
      ) {
        push(&mut extent, base + i);
      }
      if matches!(code, Catcode::LETTER | Catcode::OTHER) {
        push(&mut chars, base + i);
      }
    }
    if extent.is_empty() {
      return Ok(Tokens::default());
    }
    let joined = |intervals: &[(usize, usize)]| {
      intervals
        .iter()
        .map(|(start, end)| s!("{start}:{end}"))
        .collect::<Vec<_>>()
        .join(",")
    };
    assign_value(&s!("lx_field_extent_{field_id}"), joined(&extent), Some(Scope::Global));
    assign_value(&s!("lx_field_chars_{field_id}"), joined(&chars), Some(Scope::Global));
    document::note_field_prov_stamped();
    note_field_stamp(field_id, Some(base), len);
    let mut out = vec![prefix, store, T_BEGIN!()];
    for (i, t) in value.unlist_ref().iter().enumerate() {
      let stamped = Token { prov: field_prov(field_id, base + i), ..*t };
      // A `#` in the value is text here, not a parameter of the definition (as `\lx@deposit@field`).
      if t.get_catcode() == Catcode::PARAM {
        out.push(stamped);
      }
      out.push(stamped);
    }
    out.push(T_END!());
    Ok(Tokens::new(out))
  });
  // The frontmatter observer (FM S2, OXIDIZED_DESIGN_DIVERGENCES #837): `\lx@field@stamp{<field>}{<tokens>}` — the
  // tokens of an argument, each stamped with its position in field <field> as `\lx@field@mark` stamps a store's
  // value, the positions following the field's earlier stamps (`lx_field_base_<id>`): M3's "marked field argument",
  // for a binding's `\lx@add@authors*` call, whose argument no store holds. Nothing else changes (the extent and the
  // range of the field's current call are a store's, `\lx@field@mark`'s). An unknown field, a blank argument or one
  // past the field's positions comes back unstamped. No call site yet: the observer's ledger projects these
  // positions for the bindings' calls (`record_author_call`), and stage S2b stamps them.
  DefMacro!("\\lx@field@stamp{}{}", sub[(field, tokens)] {
    let Some(field_id) = field_id(field.to_string().trim()) else {
      return Ok(tokens);
    };
    if tokens.unlist_ref().iter().all(|t| t.get_catcode() == Catcode::SPACE) {
      return Ok(tokens);
    }
    let len = tokens.unlist_ref().len();
    let base = usize::try_from(lookup_int(&s!("lx_field_base_{field_id}"))).unwrap_or(0);
    if base + len > usize::from(FIELD_PROV_POS_MASK) {
      return Ok(tokens);
    }
    assign_value(&s!("lx_field_base_{field_id}"), (base + len) as i64, Some(Scope::Global));
    document::note_field_prov_stamped();
    Ok(field_stamped(field_id, base, tokens.unlist_ref()))
  });
  DefMacro!(
    "\\lx@add@abstract[]{}",
    "\\lx@frontmatter@mark{ltx:abstract}\\lx@clear@frontmatter{ltx:abstract}\\lx@add@frontmatter{ltx:abstract}[#1]{#2}"
  );
  DefMacro!(
    "\\lx@add@keywords[]{}",
    "\\lx@clear@frontmatter{ltx:keywords}\\lx@add@frontmatter{ltx:keywords}[#1]{#2}"
  );
  DefMacro!(
    "\\lx@add@classification[]{}",
    "\\lx@add@frontmatter{ltx:classification}[#1]{#2}"
  );
  // `\lx@msc@infer{<print>}{<declared>}{<label>}{<codes>}`: the MSC edition the codes support, from the texts of the
  // class's print, the call's year (`msc2000` names 2000, `2011` none), and the author's label the class discards
  // (`util::msc`, OXIDIZED_DESIGN_DIVERGENCES #1168). `\lx@msc@edition` is that edition where it corrects the print, else
  // empty.
  DefPrimitive!("\\lx@msc@infer{}{}{}{}", sub[(print, declared, label, codes)] {
    let declared = declared.untex();
    let mut def = vec![T_CS!("\\def"), T_CS!("\\lx@msc@edition"), T_BEGIN!()];
    if let Some(print) = msc::Edition::named_in(&print.untex()) {
      let year = source_date_epoch()
        .and_then(|epoch| chrono::DateTime::from_timestamp(epoch, 0))
        .and_then(|date| u16::try_from(chrono::Datelike::year(&date)).ok());
      let evidence = msc::Evidence {
        print,
        declared: msc::Edition::named_in(&declared),
        label: msc::Edition::named_in(&label.untex()),
        year,
      };
      let inference = msc::infer(msc::codes(&codes.untex()), &evidence);
      for (name, text) in inference.notes(&evidence) {
        Info!("frontmatter", name, text);
      }
      if let Some(e) = inference.correction(&evidence) {
        // (the class's year and the call's, no longer in the output, are counted by the Info)
        note_info_counted(&format!("{print} {declared}"));
        def.extend(Explode!(e.year()));
      }
    }
    def.push(T_END!());
    unread(Tokens::new(def));
  });
  // `\lx@msc@year{<year>}\cs` gives `\cs{<the inferred edition, else year>}`, the year frozen at the call; "none" is
  // `\lx@msc@empty`, not `\empty`, which papers renew (`\def\empty{\emptyset}`).
  DefMacro!("\\lx@msc@empty", "");
  DefMacro!(
    "\\lx@msc@year{}{}",
    "\\ifx\\lx@msc@edition\\lx@msc@empty\\def\\lx@msc@year@{#1}\\else\\let\\lx@msc@year@\\lx@msc@edition\\fi\
     \\expandafter#2\\expandafter{\\lx@msc@year@}"
  );
  // To handle the above as environments
  // (the body's first token, `\lx@abstract@class@setters`, defines there the keywords setters a raw class's refused
  // abstract defines for its body: frontmatter_stores.rs, 68n — wiley-article 1706.00599, astlb 1202.2889, mtt
  // 1310.0585)
  DefMacro!(
    "\\lx@begin@abstract[]",
    "\\lx@frontmatter@mark{ltx:abstract}\\lx@clear@frontmatter{ltx:abstract}\\lx@add@frontmatter@until{ltx:abstract}[#1]{\\lx@end@abstract}\\lx@abstract@class@setters"
  );

  // Like \let \relax, but \relax not def yet!
  // The until-body terminals: no-ops when the body's loop sees them; inside a
  // nested group they end the body from there (stomach.rs).
  // A keywords body a command form opened inside the abstract ends with it: ieeeconf's `\keywords` is a label with no
  // extent (`\begin{abstract} … \keywords \MyKeywords \end{abstract}`, 1401.5657), and read as the open body it kept the
  // abstract open past its `\end{abstract}`, so the whole document went into `<ltx:keywords>`.
  DefPrimitive!("\\lx@end@abstract", {
    if lookup_token("lx@until@terminal") == Some(T_CS!("\\lx@end@keywords")) {
      unread(Tokens!(
        T_CS!("\\lx@end@keywords"),
        T_CS!("\\lx@end@abstract")
      ));
      return Ok(Vec::new());
    }
    until_terminal_inside_group(&T_CS!("\\lx@end@abstract"))?;
  });

  DefMacro!(
    "\\lx@begin@keywords[]",
    "\\lx@clear@frontmatter{ltx:keywords}\\lx@add@frontmatter@until{ltx:keywords}[#1]{\\lx@end@keywords}"
  );

  DefPrimitive!("\\lx@end@keywords", {
    until_terminal_inside_group(&T_CS!("\\lx@end@keywords"))?;
  });

  // `\fnmsep` in frontmatter content (`digest_frontmatter_item`): nothing before a mark the frontmatter turns into a
  // link or a note, the class's comma (`#1`, its saved meaning) otherwise. webofc's `\fnsep` (webofc.cls:217) is the
  // same separator under another name (2301.07438, 1411.7792).
  DefMacro!(
    "\\lx@frontmatter@marksep{}",
    r"\@ifnextchar\thanks{}{\@ifnextchar\inst{}{\@ifnextchar\footnote{}{\@ifnextchar\thanksref{}{#1}}}}"
  );
  DefMacro!(
    "\\lx@frontmatter@fnmsep",
    r"\lx@frontmatter@marksep\lx@saved@fnmsep"
  );
  DefMacro!(
    "\\lx@frontmatter@fnsep",
    r"\lx@frontmatter@marksep\lx@saved@fnsep"
  );

  // A note the title block of a class whose `\thanks` is `\footnotemark` and its text makes (article, report, book,
  // mnras, lni: `lx_title_counts_footnotes`, latex_constructs `declare_title_footnote_counting`) steps the footnote counter, as the
  // `\maketitle` digests it (`lx_frontmatter_explicit`): `\thanks` and `\footnote` in the title, an author or the date
  // (`lx_frontmatter_item`), so a `\footnotemark[\arabic{footnote}]` after one prints its mark (2201.11183, 2111.13260;
  // KNOWN_PERL_ERRORS #1060, OXIDIZED_DESIGN_DIVERGENCES #851). A flush without `\maketitle` typesets no title, and
  // steps nothing.
  DefPrimitive!("\\lx@title@footnote@step", sub[_args] {
    let titles = matches!(lookup_string("lx_frontmatter_item").as_str(), "ltx:title" | "ltx:date");
    // (a title's or date's note: its number, which a name's `\footnotemark[n]` may name, `insert::link_marked_notes`;
    // `?` for one TeX counts and the reading does not, which leaves the authors' numbers off by it, MARKKEY1c)
    let value = if title_note_steps() {
      step_counter("footnote", false)?;
      titles.then(|| counter_value("footnote").map(|count| count.value_of().to_string())).transpose()?
    } else {
      titles.then(|| "?".to_string())
    };
    if let Some(value) = value {
      let values = lookup_string(TITLE_NOTE_VALUES);
      let values = if values.is_empty() { value } else { s!("{values},{value}") };
      assign_value(TITLE_NOTE_VALUES, values, Some(Scope::Global));
    }
    Ok(())
  });
  // The footnote step of a bare mark the title prints that no name writes, its glyph lost and counted: the mark typed
  // into a box no one uses, so the counter moves as the title's `\footnotemark` moves it (`emit::mark_dropped`, OD #1057).
  DefMacro!("\\lx@title@mark@step{}", r"{\setbox0\hbox{#1}}");
  // An author block's `\thefootnote` declaration holds in its cell of the `\@author` tabular (latex.ltx:17219-17222):
  // the emitter keys each one it runs ahead of the names to its cell's name, `<flush>:<creator>`
  // (`latex_constructs::title_cell_declared`, `title_cell_enter`; 1807.02791).
  DefPrimitive!("\\lx@title@cell@declared Semiverbatim", sub[(key)] {
    crate::latex_constructs::title_cell_declared(&key.to_string());
  });
  DefPrimitive!("\\lx@title@cell@enter Semiverbatim", sub[(key)] {
    crate::latex_constructs::title_cell_enter(&key.to_string());
  });
  // A creator's note after its step, marked as its title prints it (`title_notes_print_marks`; article.cls:205, :241);
  // an unmarked `\footnote` Perl's contact (Base_Utility.pool.ltxml:663). OD #1053; 2502.19103, 1911.13299, 2301.00220.
  DefPrimitive!("\\lx@title@thanks []{}", sub[(attr, body)] {
    title_note(false, attr, body)?;
  });
  DefPrimitive!("\\lx@title@footnote []{}", sub[(attr, body)] {
    title_note(true, attr, body)?;
  });
  // A script character an author block's rehearsal read outside math, as a piece of the block holds it
  // (`observer::emitter::content`'s `Field::content_cut`): TeX errs there (Missing $), the digestion's recovery prints the
  // character (`tex_math`: "Script ^ can only appear in math mode"); written back as a script, the piece erred once more
  // (2204.01080's `\textbf{Ningkai Mo} ^1`). The character, as the recovery prints it, the recovery a Warning.
  DefMacro!("\\lx@fm@script@char{}", sub[(c)] {
    let c = c.to_string();
    let c = c.trim();
    Warn!(
      "unexpected",
      c,
      s!("Script {c} can only appear in math mode; the frontmatter writes it as its character")
    );
    Ok(Tokens!(if c == "^" { T_CS!("\\textasciicircum") } else { T_CS!("\\_") }))
  });
  // Add random notes about the document itself
  DefMacro!(
    "\\lx@add@pubnote[]{}",
    "\\lx@title@footnote@step\\lx@add@frontmatter{ltx:pubnote}[#1]{#2}"
  );
  // (named by the role's default, `\lx@pubnote@thanks@name`: none, as LaTeX prints a title's `\thanks`, or the label a
  // class's binding sets for it — resphilosophica's "Acknowledgments")
  DefMacro!(
    "\\lx@add@pubnote@thanks[]{}",
    "\\lx@title@footnote@step\\lx@add@frontmatter{ltx:pubnote}[role=thanks,#1]{#2}"
  );

  // Rust-only: run a title-page note list where the class prints it (acmart.cls:2245-2247, revtex4-2.cls:3020-3022,
  // amsaddr.sty:113): footnote texts become notes, the footnote count is restored (OD #1036; 2605.28175, 2402.16516);
  // what else it prints is a note at the title block (`\lx@fm@list@note`).
  DefMacro!(
    "\\lx@frontmatter@footnotes{}",
    r"\edef\lx@fm@footnote{\the\c@footnote}\begingroup\let\footnotetext\lx@fm@footnotetext\let\@footnotetext\lx@fm@@footnotetext\lx@fm@list@note{#1}\endgroup\global\c@footnote\lx@fm@footnote\relax"
  );
  // Rust-only (OD #1054): what a title-page list prints beside its footnote texts is a note at the title block, or, led by
  // a mark names show and holding no other, those names' note (2606.06621, 2605.22682, 2605.08232).
  DefPrimitive!("\\lx@fm@list@note{}", sub[(list)] {
    let mut body = vec![T_CS!("\\vbox"), T_BEGIN!()];
    body.extend(list.unlist());
    body.push(T_END!());
    assign_value(LIST_LABELS, Stored::String(pin("")), Some(Scope::Global));
    let stuff = digest(Tokens::new(body))?;
    if leaves_no_ink(&stuff) {
      return Ok(Vec::new());
    }
    // (the mark it opens with, the only one it holds, and the authors a `\maketitle` placed whose names show it)
    let events = lex_body_with_inks(&stuff).0;
    let opening: Vec<&Event> = events.iter().collect();
    let marks = events.iter().filter(|e| e.kind == EventKind::Mark).count();
    let labels = lookup_string(LIST_LABELS);
    // (or a footnote symbol not raised, where an item sets a label: cnf.sty's `\noindent$\ast$~…`)
    let symbol = |e: &Event| {
      let text = e.text.trim();
      !labels.is_empty() && !text.is_empty() && text.chars().all(events::is_fnsymbol)
    };
    let led = opening_ink(&opening)
      .filter(|e| (e.kind == EventKind::Mark && marks == 1) || (symbol(e) && marks == 0))
      .map(|e| e.text.trim().to_string())
      .filter(|mark| !mark.is_empty() && !mark.contains(','))
      .map(|mark| {
        let carriers = creators_showing(&mark, &labels);
        (mark, carriers)
      })
      .filter(|(_, carriers)| !carriers.is_empty());
    let n = lookup_int("lx_fm_list_notes") + 1;
    assign_value("lx_fm_list_notes", Stored::Int(n), Some(Scope::Global));
    assign_value(&s!("lx_fm_list_note_{n}"), Stored::Digested(stuff), Some(Scope::Global));
    let box_call = s!("\\lx@fm@list@box{{{n}}}");
    let calls: Vec<(String, String)> = match led {
      Some((mark, carriers)) => {
        let kind = classify_thanks(&events_text(&opening));
        carriers
          .iter()
          .map(|carrier| {
            (
              s!("role=thanks,label={{{carrier}}}"),
              s!(
                "\\lx@fm@entry@attr{{mark}}{{{mark}}}\\lx@fm@entry@attr{{class}}{{ltx_note_frontmatter ltx_thanks_{kind}}}\\lx@fm@entry@attr{{{LIST_MARK}}}{{{mark}}}{box_call}"
              ),
            )
          })
          .collect()
      },
      None => vec![(s!("role=note,label=addresses:block"), box_call)],
    };
    let mut out: Vec<Token> = Vec::new();
    for (keys, content) in calls {
      out.extend(
        Invocation!(T_CS!("\\lx@annotate@frontmatter"), vec![
          Some(mouth::tokenize_internal("ltx:creator")),
          Some(mouth::tokenize_internal("ltx:note")),
          Some(mouth::tokenize_internal(TeXString::assembled(keys))),
          Some(mouth::tokenize_internal(TeXString::assembled(content)))
        ])
        .unlist(),
      );
    }
    unread(Tokens::new(out));
    Ok(Vec::new())
  });
  // Rust-only (OD #1054): the attribute `#1` (the note's `mark`, its `class`; a list note's mark, `_listmark`, and a
  // class's footnote mark, `_fnmark`, read by `shared_notes`' Kind steps) with the value `#2`, set on the frontmatter note or contact it is
  // digested in — carried in the content, which the frontmatter emitter writes as given where it writes a call's keys
  // anew. It prints nothing, its arguments no ink.
  DefConstructor!("\\lx@fm@entry@attr Semiverbatim Semiverbatim", "",
  after_construct => sub[document, whatsit] {
    let read = |at: usize| whatsit.get_arg(at).map(|arg| arg.to_string()).unwrap_or_default();
    let (key, value) = (read(1), read(2));
    set_entry_attribute(document, key.trim(), value.trim())?;
  });
  // Rust-only (OD #1054): the label a list's item sets (`cor:cor1`, elsarticle's `\elsLabel` in cnf.sty's `\@cornotes`),
  // whose names carry the item, as pdflatex prints its mark on them (2605.08232, 2606.15628).
  DefPrimitive!("\\lx@fm@list@label{}", sub[(label)] {
    let labels = s!("{},{}", lookup_string(LIST_LABELS), label.to_string().trim());
    assign_value(LIST_LABELS, Stored::String(pin(labels)), Some(Scope::Global));
  });
  // (the box's list, as `\unvbox` gives it: queued, it is digested where the frontmatter is)
  DefPrimitive!("\\lx@fm@list@box{}", sub[(n)] {
    let n = n.to_string();
    let Some(Stored::Digested(stuff)) = lookup_value(&s!("lx_fm_list_note_{}", n.trim())) else {
      return Ok(Vec::new());
    };
    // (the one item of the list `\lx@fm@list@note` digested is its `\vbox`)
    let items = stuff.unlist();
    Ok(match items.as_slice() {
      [vbox] => match vbox.data() {
        DigestedData::Whatsit(w) => w.borrow().get_arg(2).map(Digested::unlist).unwrap_or_default(),
        _ => items,
      },
      _ => items,
    })
  });
  DefMacro!(
    "\\lx@fm@footnotetext[]{}",
    "\\lx@add@pubnote[role=note,name={}]{#2}"
  );
  DefMacro!(
    "\\lx@fm@@footnotetext{}",
    "\\lx@add@pubnote[role=note,name={}]{#1}"
  );

  // Other kinds of notes?

  // The following add various forms of contact information to a creator
  DefMacro!(
    "\\lx@add@contact []{}",
    "\\lx@annotate@frontmatter{ltx:creator}{ltx:contact}[#1]{#2}"
  );

  DefMacro!(
    "\\lx@add@affiliation[]{}",
    "\\lx@annotate@frontmatter{ltx:creator}{ltx:contact}[role=affiliation,#1]{\\lx@affiliation@withinst{#2}}"
  );
  // The affiliation-side twin of `\lx@author@withinst`: inside affiliation
  // content `\inst{n}` SETS the affiliation's label (beamerbasetitle.sty:148
  // `\institute{\inst{1}Univ A \and \inst{2}Univ B}` marks each institute
  // with the number the authors' `\inst{1}` request) — the meaning
  // `\lx@affiliation@withsup` gives a `\textsuperscript` mark, never a
  // typeset `<sup>`; `\def`, as in `\lx@author@withinst` (a class's
  // document-level `\inst` is the affiliation LIST, not a label). The author markup is in force here too: an
  // affiliation line of the author block is author content (`$^{3}$Chan Zuckerberg Biohub \\ \email Correspondence:
  // …` under auth_detailed.sty's `\@maketitle` definitions, 2406.07496).
  DefMacro!(
    "\\lx@affiliation@withinst{}",
    "\\let\\lx@saved@inst\\inst\\def\\inst##1{\\lx@sup@setlabel@affiliation{##1}}\\lx@author@markup@begin\\expandafter\\lx@author@markup@run\\expandafter{\\lx@author@markup@unprovide}{#1}\\let\\inst\\lx@saved@inst"
  );
  DefMacro!(
    "\\lx@add@altaffiliation[]{}",
    "\\lx@annotate@frontmatter{ltx:creator}{ltx:contact}[role=altaffiliation,#1]{#2}"
  );
  DefMacro!(
    "\\lx@add@address[]{}",
    "\\lx@annotate@frontmatter{ltx:creator}{ltx:contact}[role=address,#1]{#2}"
  );
  DefMacro!(
    "\\lx@add@altaddress[]{}",
    "\\lx@annotate@frontmatter{ltx:creator}{ltx:contact}[role=altaddress,#1]{#2}"
  );
  DefMacro!(
    "\\lx@add@currentaddress[]{}",
    "\\lx@annotate@frontmatter{ltx:creator}{ltx:contact}[role=currentaddress,#1]{#2}"
  );
  // (Rust-only, OXIDIZED_DESIGN_DIVERGENCES #972: the address as TeX prints it, a brace set in math a brace —
  // `\email{$\{$a,b$\}$@x}` prints "{a,b}@x", which the class's verbatim reading kept as "${$a,b$}$@x": llncs's
  // 1106.2694, 2308.00146, 1602.04934 — [`math_braces_as_printed`]; a formula of glyphs its glyphs, `$\sim$` "∼",
  // 1301.1466, math0608476 — [`address_as_printed`])
  DefMacro!("\\lx@add@email [] Semiverbatim:typeset", sub[(attr, address)] {
    let address: Tokens = address;
    let mut keyvals: Vec<Token> = mouth::tokenize_internal("role=email,").unlist();
    if let Some(attr) = attr {
      keyvals.extend(attr.unlist());
    }
    Ok(Invocation!(T_CS!("\\lx@annotate@frontmatter"), vec![
      Some(mouth::tokenize_internal("ltx:creator")),
      Some(mouth::tokenize_internal("ltx:contact")),
      Some(Tokens::new(keyvals)),
      Some(address_as_printed(&address))
    ]))
  });
  // Rust-only (OXIDIZED_DESIGN_DIVERGENCES #901): an address of the e-mail line under a whole row of names, placed by
  // the label the frontmatter emitter gives it (`classify::entry_email_cut`), `#2` set in the class command's font. A
  // class whose own e-mail contact has a name of its own sets it here (llncs's `\emailname`).
  DefMacro!("\\lx@row@email{}{}", "\\lx@add@email[label={#1}]{#2}");
  // Rust-only (OXIDIZED_DESIGN_DIVERGENCES #901): such an address under the e-mail label printed before it (`Email:
  // \email{\{a,b\}@x}`, 2602.18622), which names it whatever name the class's own e-mail contact has, as an e-mail
  // line's label names its contacts (`named_email_calls`): `#2` the label.
  DefMacro!(
    "\\lx@row@email@named{}{}{}",
    "\\lx@add@email[name={#2~},label={#1}]{#3}"
  );
  // Rust-only: a contact a class's command gives apart from the names (OSA's `\email{x@y}` and `\homepage{…}` after
  // the author groups, opex3.sty:52/:57), placed among the queued authors by [`placed_contact_owner`] (`label=author:N`,
  // or the mark's own label, or `label=addresses:block`, the shared creator of #159). `#1` is the contact's keyvals
  // (its `role`, its `name`), `#2` the operand of the mark written on it (`$^*$x@y`: `*`; empty for none), `#3` its
  // content, already read.
  DefMacro!("\\lx@add@contact@placed[]{}{}", sub[(attr, mark, content)] {
    let mark: Tokens = mark;
    let content: Tokens = content;
    // (`owner=first` in the keyvals: a contact that names no one goes to the group's first author, not to the block —
    // AASTeX's `\authoremail` given before the authors, aas_support_sty.rs)
    let attr_text = attr.as_ref().map(ToString::to_string).unwrap_or_default();
    let owner_first = attr_text.split(',').any(|kv| kv.trim() == "owner=first");
    // (`owner=sequence`: one of a class's list of addresses printed apart from the names, in the order the document
    // gives them — jheppub's `\emailAdd`, iopart's `\ead`: placed as below unless the list proves to be the authors'
    // in order, which the frontmatter's flush decides, `sequenced_contact_labels`)
    let owner_sequence = attr_text.split(',').any(|kv| kv.trim() == "owner=sequence");
    // (`mark=address`: a contact the class prints as an address block of its own right after the address before it —
    // iopart's `\ead`, iopart.cls:363 `\def\ead#1{\vspace*{5pt}\address{E-mail: \mailto{#1}}}` —, whose mark is that
    // address's (`\lx@address@mark@set`): weaker evidence than the spelling, so it places only an address that spells
    // no one)
    let flushing = lookup_bool("lx_frontmatter_flushing");
    let under_address = attr_text.split(',').any(|kv| kv.trim() == "mark=address");
    let attr_rest: Vec<&str> = attr_text
      .split(',')
      .map(str::trim)
      .filter(|kv| !kv.is_empty() && !["owner=first", "owner=sequence", "mark=address"].contains(kv))
      .collect();
    let (mark, weak_mark) = match lookup_value("lx_address_mark") {
      Some(Stored::Tokens(address_mark)) if under_address && mark.is_empty() && !flushing => {
        (address_mark, true)
      },
      _ => (mark, false),
    };
    // (an address list's contact digested within another entry, `\author[a]{Ann Able \emailAdd{x}}`, `\address{…
    // \ead{x}}`, is that entry's, as any contact digested there: no list's and placed by nothing of its own, rev78f
    // probes j13, i04)
    if owner_sequence && flushing {
      return Ok(Invocation!(T_CS!("\\lx@annotate@frontmatter"), vec![
        Some(mouth::tokenize_internal("ltx:creator")),
        Some(mouth::tokenize_internal("ltx:contact")),
        Some(mouth::tokenize_internal(TeXString::assembled(attr_rest.join(",")))),
        Some(content)
      ]));
    }
    // (`label=` and `_answers=` are fixed text; a value is a mark's label and is text: tokenized, `$^{1\#}$`'s `#` was
    // a parameter token and a `%` a comment, so each of its characters is taken as it is)
    let (value, answers) = match placed_contact_owner(&mark, &content, weak_mark)? {
      ContactOwner::Mark(label) => (label, None),
      // (placed by a footnote-symbol mark its author requests: the contact answers that mark on that author,
      // `settle_name_marks`)
      ContactOwner::Author(author) => (s!("author:{author}"), answered_symbol_key(mark.unlist_ref())),
      ContactOwner::Block if owner_first => (s!("author:{}", frontmatter_group_first()), None),
      ContactOwner::Block => (s!("addresses:block"), None),
    };
    let mut keyvals: Vec<Token> = mouth::tokenize_internal("label=").unlist();
    keyvals.extend(text_tokens(&value));
    if let Some(key) = answers {
      keyvals.extend(mouth::tokenize_internal(",_answers=").unlist());
      keyvals.extend(text_tokens(&key));
    }
    if owner_sequence {
      keyvals.extend(
        mouth::tokenize_internal(TeXString::assembled(format!(",_sequence={}", lookup_int("lx_sequence_call"))))
          .unlist(),
      );
      // (the authors it may be of, for the corresponding-author step of `sequenced_contact_labels`, as queue
      // positions: its author group's, where the class marks groups (iopart's `\author`,
      // `\lx@frontmatter@group@start`), and those requesting the mark of the address it is printed under (`_marks`,
      // read where the document writes an e-mail between its addresses); rev78f2 probes i1, i2)
      if lookup_value("lx_frontmatter_group_first").is_some() {
        let group: Vec<String> = (frontmatter_group_first()..=queued_author_positions()?)
          .map(|at| at.to_string())
          .collect();
        keyvals.extend(mouth::tokenize_internal(",_group=").unlist());
        keyvals.extend(text_tokens(&group.join(";")));
      }
      if weak_mark {
        let requesting: Vec<String> = queued_requesters(mark.unlist_ref())?
          .iter()
          .map(ToString::to_string)
          .collect();
        if !requesting.is_empty() {
          keyvals.extend(mouth::tokenize_internal(",_marks=").unlist());
          keyvals.extend(text_tokens(&requesting.join(";")));
        }
      }
      // (placed by its address's mark: where it goes without it, for a document whose addresses are all before its
      // e-mails, `sequenced_contact_labels`)
      if weak_mark {
        let unmarked = match placed_contact_owner(&Tokens::new(Vec::new()), &content, false)? {
          ContactOwner::Author(author) => s!("author:{author}"),
          ContactOwner::Mark(label) => label,
          ContactOwner::Block => s!("addresses:block"),
        };
        if unmarked != value {
          keyvals.extend(mouth::tokenize_internal(",_unmarked=").unlist());
          keyvals.extend(text_tokens(&unmarked));
        }
      }
    }
    if owner_first || owner_sequence || under_address {
      if !attr_rest.is_empty() {
        keyvals.push(T_OTHER!(","));
        keyvals.extend(mouth::tokenize_internal(TeXString::assembled(attr_rest.join(","))).unlist());
      }
    } else if let Some(attr) = attr.as_ref().filter(|a| !a.is_empty()) {
      keyvals.push(T_OTHER!(","));
      keyvals.extend(attr.unlist_ref().iter().copied());
    }
    Ok(Invocation!(T_CS!("\\lx@annotate@frontmatter"), vec![
      Some(mouth::tokenize_internal("ltx:creator")),
      Some(mouth::tokenize_internal("ltx:contact")),
      Some(Tokens::new(keyvals)),
      Some(content)
    ]))
  });
  // Rust-only (OXIDIZED_DESIGN_DIVERGENCES #808): the mark of a class's address block, for the contact the class prints
  // right after it as a block of its own (`\lx@add@contact@placed[mark=address]`: iopart's `\ead` after its `\address`,
  // iopart.cls:240-248, :363): the operand of the block's one leading mark (`$^1$ Waseda University`: 1), else none — an
  // unmarked block, or one of several marked lines (`\address{$^1$ A \\ $^2$ B}`), names no one. `\lx@address@mark@set{}`
  // clears it (a class's `\author`, after which an address-list contact is under no address).
  DefPrimitive!("\\lx@address@mark@set{}", sub[(line)] {
    let line: Tokens = line;
    let marks = author_mark_operands(line.unlist_ref());
    let text = |m: &Vec<Token>| Tokens::new(m.clone()).to_string();
    let one = marker_leads(&line)
      && marks.first().is_some_and(|first| marks.iter().all(|m| text(m) == text(first)));
    let mark = if one { Tokens::new(marks[0].clone()) } else { Tokens::new(Vec::new()) };
    assign_value("lx_address_mark", Stored::Tokens(mark), Some(Scope::Global));
  });
  // Rust-only: one call of a class's address-list command (jheppub's `\emailAdd{a, b}`, iopart's `\ead`), whose
  // addresses `\lx@add@contact@placed[owner=sequence]` places: the n-th call is the n-th author's when the list is the
  // authors' in order (`sequenced_contact_labels`).
  DefPrimitive!("\\lx@sequence@call", {
    let call = lookup_int("lx_sequence_call") + 1;
    assign_value("lx_sequence_call", Stored::Int(call), Some(Scope::Global));
  });
  // Rust-only: a class's address-list command's body (`\emailAdd{#1}` = `\lx@add@contact@list{\lx@jhep@email}{#1}`):
  // one call (`\lx@sequence@call`) of `op{address}` for each address of the list (`\lx@split@addresses`). A frontmatter
  // call by its name, so an author line holding the command (`\author[a]{Ann Able \emailAdd{x}}`) keeps it as the
  // name's annotation, as the `\lx@add@contact` body it replaced was (`adds_to_frontmatter`, `is_note_macro`).
  DefMacro!(
    "\\lx@add@contact@list{}{}",
    "\\lx@sequence@call\\lx@split@addresses{#1}{#2}"
  );
  // Rust-only: the start of an author group of a class whose `\author` adds a group per call (OSA's, each typesetting
  // its names where it stands): a contact placed after it ([`placed_contact_owner`]) is the group's only author's
  // (`\author{D. L. Boiko}\address{…}\email{…}\author{N. J. Gunther}…`, 0906.4563; guard
  // `perfect_kernel_batch64u::osa_group_only_author_owns_the_email`).
  DefPrimitive!("\\lx@frontmatter@group@start", {
    let first = queued_author_positions()? + 1;
    assign_value(
      "lx_frontmatter_group_first",
      Stored::Number(Number::new(first as i64)),
      Some(Scope::Global),
    );
  });
  // Rust-only (OXIDIZED_DESIGN #479): what the document says about an author but does not print (AASTeX 7's `\email`
  // without `[show]`, aastex701.cls:13341-13353; 2608.05283) — an `ltx:rdf` annotation of the creator, `property` the
  // RDFa term and `content` the value, hidden in HTML. An empty value records nothing (AASTeX 7's `\email{}` placeholder).
  DefMacro!("\\lx@add@creator@rdf [] {} Semiverbatim", sub[(attr, property, value)] {
    // The value as written, without the spaces around it (2608.13718 `\email{koberg@cfa.harvard.edu }`)
    let mut value = value.unlist();
    while value.last().is_some_and(|t| t.get_catcode() == Catcode::SPACE) {
      value.pop();
    }
    let lead = value.iter().take_while(|t| t.get_catcode() == Catcode::SPACE).count();
    value.drain(..lead);
    if value.is_empty() {
      return Ok(Tokens!());
    }
    let mut opts = mouth::tokenize_internal("property=").unlist();
    opts.push(T_BEGIN!());
    opts.extend(property.unlist());
    opts.push(T_END!());
    opts.extend(mouth::tokenize_internal(",content=").unlist());
    opts.push(T_BEGIN!());
    opts.extend(value);
    opts.push(T_END!());
    if let Some(a) = attr.as_ref().filter(|a| !a.is_empty()) {
      opts.push(T_OTHER!(","));
      opts.extend(a.unlist_ref().iter().copied());
    }
    Ok(Invocation!(T_CS!("\\lx@annotate@frontmatter"),
      vec![Some(mouth::tokenize_internal("ltx:creator")),
           Some(mouth::tokenize_internal("ltx:rdf")),
           Some(Tokens::new(opts)), Some(Tokens!())]))
  });
  DefMacro!(
    "\\lx@add@email@metadata [] Semiverbatim",
    "\\lx@add@creator@rdf[#1]{schema:email}{#2}"
  );
  // (Rust-only, OXIDIZED_DESIGN_DIVERGENCES #972: the address as TeX prints it, a formula of glyphs its glyphs —
  // `http://www.zebra.edu/$\sim$ann` prints "http://www.zebra.edu/∼ann", the Semiverbatim reading kept the dollars:
  // 1301.1466, math0608476 — [`address_as_printed`])
  DefMacro!("\\lx@add@url [] Semiverbatim", sub[(attr, address)] {
    let address: Tokens = address;
    let mut keyvals: Vec<Token> = mouth::tokenize_internal("role=url,").unlist();
    if let Some(attr) = attr {
      keyvals.extend(attr.unlist());
    }
    Ok(Invocation!(T_CS!("\\lx@annotate@frontmatter"), vec![
      Some(mouth::tokenize_internal("ltx:creator")),
      Some(mouth::tokenize_internal("ltx:contact")),
      Some(Tokens::new(keyvals)),
      Some(address_as_printed(&address))
    ]))
  });
  // Rust-only (OXIDIZED_DESIGN_DIVERGENCES #972): an address a binding prints itself, as the e-mail and URL contacts read
  // it ([`address_as_printed`]: a formula of glyphs its glyphs) — imsart's `\printead` in an address printed in place.
  DefMacro!("\\lx@address@printed Semiverbatim:typeset", sub[(address)] {
    Ok(address_as_printed(&address))
  });
  // Rust-only: an email or web address set as a class sets it with `\url`, `\texttt` or `\ttfamily` — url.sty's
  // `\UrlFont` (url_sty.rs `\UrlFont`): the typewriter family, in the identity ASCII encoding. A class that reads the
  // address with `_` and `~` made other (revtex4.cls:4476-4493 `\sanitize@url` … `\href{mailto:#2}{#2}`, `\href` the
  // `\url` = `\texttt` of :4490-4493) prints them as cmtt does, '_' and '~'; the same characters in the roman OT1 font
  // are its dot and tilde accents (Perl TeX_Fonts.pool.ltxml:214), "ann˙able@a.edu" (1001.1076). A class binding
  // passes its address through this only where the class sets it in typewriter type.
  DefMacro!(
    "\\lx@address@urlfont{}",
    "{\\lx@fontencoding{ASCII}\\ttfamily #1}"
  );
  // Rust-only: an email or web address a class sets in the current (roman) font — revtex4-1/4-2's `\href`, which
  // without hyperref is `\@href` (revtex4-1.cls:1959-1961), AASTeX's, svjour3's, jmlr's — in that font, but in the
  // identity ASCII encoding: its `_` and `~` print as typed. In the OT1 font pdflatex prints them as the dot and tilde
  // accents ("ann˙able@a.edu", 2301.03570, 2301.03067); the address is the author's, not the accident of the font (user
  // ruling 2026-10-11).
  DefMacro!("\\lx@address@textfont{}", "{\\lx@fontencoding{ASCII}#1}");
  // The ORCID iD logo — the green "iD" badge — as ONE self-contained SVG asset,
  // defined in the kernel so every orcid rendering path reuses it (orcidlink.sty's
  // \orcidlogo aliases this; \lx@add@orcid embeds it). Adapted from
  // https://orcid.org/assets/vectors/orcid.logo.icon.svg; the viewBox exactly
  // frames the 72×72 disk and the `.ltx_orcidlogo` CSS rule sizes it to the text
  // (1em), so it renders as an inline glyph — not the oversized 1.7em badge that
  // overflowed the line (html_feedback #6895, #6016, #5789, #2176, #5615).
  DefConstructor!("\\lx@orcidlogo", sub[document, _args, _props] {
    document.open_element("svg:svg", Some(string_map!(
      "class" => "ltx_orcidlogo", "width" => "1em", "height" => "1em",
      "viewBox" => "0 0 72 72", "version" => "1.1")), None)?;
    document.open_element("svg:path", Some(string_map!(
      "fill" => "#A6CE39",
      "d" => "M72,36 C72,55.884375 55.884375,72 36,72 C16.115625,72 0,55.884375 0,36 C0,16.115625 16.115625,0 36,0 C55.884375,0 72,16.115625 72,36 Z")), None)?;
    document.close_element("svg:path")?;
    document.open_element("svg:g", Some(string_map!(
      "fill" => "#FFFFFF", "transform" => "translate(18.868966, 12.910345)")), None)?;
    document.open_element("svg:polygon", Some(string_map!(
      "points" => "5.03734929 39.1250878 0.695429861 39.1250878 0.695429861 9.14431787 5.03734929 9.14431787 5.03734929 22.6930505 5.03734929 39.1250878")), None)?;
    document.close_element("svg:polygon")?;
    document.open_element("svg:path", Some(string_map!(
      "d" => "M11.409257,9.14431787 L23.1380784,9.14431787 C34.303014,9.14431787 39.2088191,17.0664074 39.2088191,24.1486995 C39.2088191,31.846843 33.1470485,39.1530811 23.1944669,39.1530811 L11.409257,39.1530811 L11.409257,9.14431787 Z M15.7511765,35.2620194 L22.6587756,35.2620194 C32.49858,35.2620194 34.7541226,27.8438084 34.7541226,24.1486995 C34.7541226,18.1301509 30.8915059,13.0353795 22.4332213,13.0353795 L15.7511765,13.0353795 L15.7511765,35.2620194 Z")), None)?;
    document.close_element("svg:path")?;
    document.open_element("svg:path", Some(string_map!(
      "d" => "M5.71401206,2.90182329 C5.71401206,4.441452 4.44526937,5.72914146 2.86638958,5.72914146 C1.28750978,5.72914146 0.0187670918,4.441452 0.0187670918,2.90182329 C0.0187670918,1.33420133 1.28750978,0.0745051096 2.86638958,0.0745051096 C4.44526937,0.0745051096 5.71401206,1.36219458 5.71401206,2.90182329 Z")), None)?;
    document.close_element("svg:path")?;
    document.close_element("svg:g")?;
    document.close_element("svg:svg")?;
  });
  // A link to https://orcid.org/<#1> wrapping content #2 (class ltx_orcid). Shared
  // by \lx@add@orcid and orcidlink.sty's \orcidlink family. Perl orcidlink #2681.
  DefConstructor!(
    "\\lx@orcidlink{}{}",
    "<ltx:ref title='ORCID #1' class='ltx_orcid' href='https://orcid.org/#1'>#2</ltx:ref>"
  );
  // The single canonical author-ORCID frontmatter macro: a `ltx:contact[role=orcid]`
  // (consistent with \lx@add@email / \lx@add@affiliation &c.) whose value is the iD
  // logo linked to the author's orcid.org page. The id is preserved in the href for
  // the metadata. Every class binding routes its \orcid here (html_feedback #6571).
  // An iD given as its orcid.org address (`https://orcid.org/0000-…`, with or without the scheme or `www.`) is the iD:
  // its link was `https://orcid.org/https://orcid.org/0000-…` (2104.12510, 2304.13458, 2407.18715 `\orcidauthor`;
  // DIVERGENCES #616). Perl's contact holds the text as given (Base_Utility.pool.ltxml:659-660).
  DefMacro!(
    "\\lx@add@orcid [] Semiverbatim",
    "\\lx@annotate@frontmatter{ltx:creator}{ltx:contact}[role=orcid,#1]{\\expandafter\\lx@orcidlink\\expandafter{\\lx@orcid@id{#2}}{\\lx@orcidlogo}}"
  );
  DefMacro!("\\lx@orcid@id Semiverbatim", sub[(id)] { Ok(orcid_id(id)) });
  // (the iD's link of [`orcid_icon_link`], the icon as printed)
  DefMacro!(
    "\\lx@orcid@href[]{}{}",
    "\\expandafter\\lx@orcidlink\\expandafter{\\lx@orcid@known}{#3}"
  );

  // Rust-only (OXIDIZED_DESIGN_DIVERGENCES #960): an `\href` to an ORCID record in an author's name that prints no
  // word — the TikZ "iD" icon of the `\orcidicon` template (`\newcommand{\orcidA}{\href{https://orcid.org/…}
  // {\orcidicon}}`, `\author{M. Ahumada \orcidA{}}`: 2507.12319, 2503.04867, 2406.08258), a logo graphic — is the
  // author's ORCID, the contact `\lx@add@orcid` makes, and its ink no part of the name (Perl: the link and its picture
  // stay in the personname). One printing a letter or a digit outside a picture is printed text and stays: the linked
  // name (`\href{https://orcid.org/…}{T.J.C. Bezerra}`, 2606.03745; 2301.02927, 2312.16289, 2601.06085), the ORCID read
  // off it as before, or the iD printed (`\href{https://orcid.org/0000-0002-1825-0097}{0000-0002-1825-0097}`, review
  // rev103b S1). A creator holding the iD already keeps one contact of it (`drop_repeated_orcids`: acmart's `\orcid{…}`
  // beside the name's link, 2501.02380). In force for the name's content only (`\lx@author@withinst`), not for a note
  // or contact digested inside it (`creator_name_in_progress`: `\thanks{See \href{https://orcid.org/…}{his record}.}`
  // keeps its words), nor for a mark — a label's operand read for its printed text (`reading_label`:
  // `\inst{1,\href{…}{iD}}`), a mark's math, which the marks reader shows again from its tokens
  // (`$^{1,\href{…}{\orcidicon}}$`) — where a contact made was lost: the mark keeps what it printed before. Any other
  // link — another address, `\href`'s options — is the `\href` it was. A primitive: what the ink prints is read by
  // digesting it (`ink_prints_text`). A separator the ink prints after the icon (`{icon, }` between two names,
  // 2110.07418) stays where it prints.
  DefPrimitive!("\\lx@author@href[]{}{}", sub[(options, url, ink)] {
    if options.is_none()
      && !lookup_bool("IN_MATH")
      && !reading_label()
      && creator_name_in_progress()
      && url.to_string().to_ascii_lowercase().contains("orcid.org/")
    {
      // (the address expanded, as hyperref expands it: the template's `\xdef` ran before the iD's macro was defined,
      // `https://orcid.org/\orcidauthorA`, 2507.12319)
      let address = Expand!(url.clone());
      let id = orcid_id(address.clone());
      if !id.unlist_ref().is_empty()
        && id.to_string() != address.to_string()
        && ink_prints_text(&ink)? == Some(false)
      {
        // (a separator the link prints after its icon is the name list's, kept where it prints: `\href{…}{icon, }`
        // between two names, 2110.07418 — its ", " was lost with the link)
        let v = ink.unlist_ref();
        let tail = v.len()
          - v
            .iter()
            .rev()
            .take_while(|t| **t == T_SPACE!() || **t == T_OTHER!(",") || **t == T_OTHER!(";"))
            .count();
        let mut out = Invocation!(T_CS!("\\lx@add@orcid"), vec![None, Some(id)]).unlist();
        if v[tail..].iter().any(|t| *t != T_SPACE!()) {
          out.extend_from_slice(&v[tail..]);
        }
        unread(Tokens::new(out));
        return Ok(Vec::new());
      }
    }
    let mut out = vec![T_CS!("\\lx@saved@href")];
    if let Some(options) = options {
      out.push(T_OTHER!("["));
      out.extend(options.unlist());
      out.push(T_OTHER!("]"));
    }
    out.push(T_BEGIN!());
    out.extend(url.unlist());
    out.push(T_END!());
    out.push(T_BEGIN!());
    out.extend(ink.unlist());
    out.push(T_END!());
    unread(Tokens::new(out));
  });
  // Beyond-Perl (OXIDIZED_DESIGN #52): the arXiv "\thanks abuse" idiom smuggles
  // affiliations into an author \thanks{...}, linking them to authors by a
  // leading superscript mark ($^{n}$ / \textsuperscript{n}). \thanks is
  // semantically an acknowledgement, so we re-route ONLY when the content BEGINS
  // with such a mark (the abuse signature — a genuine acknowledgement never
  // starts with a bare superscript); every other \thanks stays a role=thanks
  // note. When detected we feed each $^{n}$-delimited segment through
  // \lx@affiliation@withsup, which sets the affiliation:N label that the authors'
  // own marks already request (relocate_annotations then links
  // author<->affiliation). Witness arXiv:2606.00313.
  // The argument is an ordinary one, as LaTeX's `\thanks` reads it and as a title's `\thanks`
  // (`\lx@add@pubnote@thanks`) does: Perl's Semiverbatim (Base_Utility.pool.ltxml:661) froze `$`, `^`, `_` to
  // catcode other, so an author's `\thanks{... 10 m$^{2}$ lab.}` printed its math as text (KNOWN_PERL_ERRORS #515;
  // repro sectioning-frontmatter/author_thanks_and_footnote_keep_their_math).
  DefMacro!("\\lx@add@thanks [] {}", sub[(attr, content)] {
    if starts_with_affiliation_mark(&content) {
      let mut calls: Vec<Token> = vec![T_CS!("\\lx@title@footnote@step")];
      for seg in split_wrapped_affiliation_marks(content)? {
        if spacing_end(seg.unlist_ref()) == 0 {
          continue;
        }
        let withsup = Invocation!(T_CS!("\\lx@affiliation@withsup"), vec![Some(seg)]);
        calls.extend(
          Invocation!(T_CS!("\\lx@add@affiliation"), vec![None, Some(withsup)]).unlist());
      }
      Ok(Tokens::new(calls))
    } else {
      // SURPASS over Perl (OXIDIZED_DESIGN #156): render an author-attached `\thanks`
      // as a MARKED note (a superscript mark on the author name + margin/footnote
      // content) instead of a `role=thanks` CONTACT that reads inline like an
      // affiliation next to the name. Route to `<ltx:note role="thanks">` so the
      // existing `ltx:note` footnote template (mark + `ltx_note_outer`/`ltx_note_content`)
      // renders it, and attach semantic CSS hooks so a theme can style each kind of
      // thanks content: `ltx_note_frontmatter` (the ar5iv frontmatter-note hook) plus a
      // best-effort content-kind class `ltx_thanks_<kind>` from `classify_thanks`. Perl
      // keeps the inline contact (SHARED readability gap). Witnesses arXiv 2512.24601
      // (correspondence), 1510.02728 (funding).
      let mut calls = vec![T_CS!("\\lx@title@footnote@step")];
      calls.extend(title_note_call(false, attr, note_body(content))?);
      Ok(Tokens::new(calls))
    }
  });
  // An ordinary argument, as `\lx@add@thanks` (an author's `\footnote`; KNOWN_PERL_ERRORS #515). Its keys are the
  // `\footnote`'s number where the author's `Let` gives one (`\footnote[1]{…}`), a footnote that steps no counter
  // (`GIVEN_PART`, the front-matter footnotes' count: OD #1054).
  DefMacro!("\\lx@add@note [] {}", sub[(attr, content)] {
    let attr = attr.map(|a| {
      let given = !a.clone().untex().contains('=');
      let mut keys = a.unlist();
      if given {
        keys.extend(mouth::tokenize_internal(TeXString::assembled(s!(",{FOOTNOTE_PART}={GIVEN_PART}"))).unlist());
      }
      Tokens::new(keys)
    });
    let mut calls = vec![T_CS!("\\lx@title@footnote@step")];
    calls.extend(title_note_call(true, attr, note_body(content))?);
    Ok(Tokens::new(calls))
  });
  Ok(())
}

/// The footnote numbers of the title's and the date's notes, as `\lx@title@footnote@step` stepped them (`1,4`): their
/// pubnote prints no mark here, so a name's `\footnotemark[n]` naming one is answered by a note the page does not mark
/// (`insert::link_marked_notes`). `?` for one its class's notes step no counter for here (llncs's `\title{T\thanks{…}}`):
/// the reading's count of the authors' notes is then not TeX's.
pub(in crate::base_utilities) const TITLE_NOTE_VALUES: &str = "lx_title_note_values";

/// `\lx@title@thanks` and `\lx@title@footnote` (`footnote`): the note's call, marked where its title marks it.
fn title_note(footnote: bool, attr: Option<Tokens>, body: Tokens) -> Result<()> {
  // (the counter's mark after the step, never a given number's: `\footnote[2]` is not marked so here; `\thefootnote`, the
  // class's as the field began, `latex_constructs::enter_title_footnotes`, or the field's own: 1807.02791)
  let mark = if title_note_steps() && title_notes_print_marks(footnote, false) {
    let mark = digest(Tokens!(T_CS!("\\thefootnote")))?.to_string();
    Some(mark.trim().to_string()).filter(|mark| !mark.is_empty())
  } else {
    None
  };
  let (tag, keys) = match mark {
    None if footnote => ("ltx:contact", s!("role=note")),
    mark => {
      let class = classify_thanks(body.clone().untex_string().as_ref());
      // (none where the mark the title prints is unknown here, flagged so: `insert::count_unknown_marks`)
      let marked = mark.map_or_else(
        || {
          if crate::latex_constructs::title_marks_unknown(false) {
            s!(",{MARK_UNKNOWN}=true")
          } else {
            String::new()
          }
        },
        |mark| s!(",mark={{{mark}}},{MARK_FROM_COUNTER}=true"),
      );
      (
        "ltx:note",
        s!("role=thanks,class=ltx_note_frontmatter ltx_thanks_{class}{marked}"),
      )
    },
  };
  let mut opts = mouth::tokenize_internal(TeXString::assembled(keys)).unlist();
  if let Some(a) = &attr {
    opts.push(T_OTHER!(","));
    opts.extend(a.unlist_ref().iter().copied());
  }
  unread(Invocation!(T_CS!("\\lx@annotate@frontmatter"), vec![
    Some(mouth::tokenize_internal("ltx:creator")),
    Some(mouth::tokenize_internal(tag)),
    Some(Tokens::new(opts)),
    Some(body)
  ]));
  Ok(())
}

/// The footnote step of a bare mark no name of the title writes (`emit::mark_dropped`): `\lx@title@mark@step{<mark>}`.
pub(in crate::base_utilities) const TITLE_MARK_STEP: &str = "\\lx@title@mark@step";

/// Whether a note made in the title block steps the footnote counter there (`\lx@title@footnote@step`): the class's
/// title marks its notes (`lx_title_counts_footnotes`, `latex_constructs::declare_title_footnote_counting`) and its
/// `\maketitle` digests the field (`lx_frontmatter_explicit`), or a cover printed it ([`RECOUNTING_PRINTED`]) — the
/// title, an author or the date.
fn title_note_steps() -> bool {
  (lookup_bool(RECOUNTING_PRINTED)
    || (lookup_bool("lx_title_counts_footnotes") && lookup_bool("lx_frontmatter_explicit")))
    && matches!(
      lookup_string("lx_frontmatter_item").as_str(),
      "ltx:creator" | "ltx:title" | "ltx:date"
    )
}

/// Whether the title block prints its declared mark (`latex_constructs::TITLE_THEFOOTNOTE`) for a note made in it, a
/// name's `\footnote` (`footnote`) unless the class marks those its own way (`lx_title_footnote_own_marks`), or, given
/// no number (`given`), at a counter other commands step that the reading does not count
/// (`lx_title_footnote_given_marks_only`: REVTeX 4.0's `\thanks`, `\email`, `\altaffiliation`). OD #1053. Under a
/// binding that numbers its front-matter footnotes ([`FOOTNOTE_MARKS`], REVTeX's `\@AF@join`), only a number given in
/// the source: the rest are that binding's pass's (`number_footnote_parts`, OD #1054), a name's `\thanks` unmarked. Only
/// under the class's own `\maketitle` ([`title_marks_declared`](crate::latex_constructs::title_marks_declared)): a
/// document's or a package's prints marks unknown here, none written (`maketitle_redefined_prints_no_marks`).
pub(in crate::base_utilities) fn title_notes_print_marks(footnote: bool, given: bool) -> bool {
  lookup_bool("lx_frontmatter_explicit")
    && (given || lookup_string(FOOTNOTE_MARKS).is_empty())
    && !(footnote
      && (lookup_bool("lx_title_footnote_own_marks")
        || (!given && lookup_bool("lx_title_footnote_given_marks_only"))))
    && crate::latex_constructs::title_marks_declared()
}

/// `\lx@title@thanks[attr]{content}`, or `\lx@title@footnote` (`footnote`): a creator's note after its step.
fn title_note_call(footnote: bool, attr: Option<Tokens>, content: Tokens) -> Result<Vec<Token>> {
  let cs = if footnote {
    "\\lx@title@footnote"
  } else {
    "\\lx@title@thanks"
  };
  Ok(Invocation!(T_CS!(cs), vec![attr, Some(content)]).unlist())
}

/// The author markup in force for the author content ([`author_markup_begin`]).
pub(in crate::base_utilities) struct AuthorMarkup {
  /// `\lx@author@markup@begin`'s expansion
  pub begin:      Tokens,
  /// the commands of the class's title code it defines
  pub title_code: Vec<Token>,
}

/// `content` under the author markup, as `\lx@author@withinst` digests the author content: its definitions undone after it,
/// the list of them taken before it runs (a nested author keeps it).
pub(in crate::base_utilities) fn under_author_markup(content: Vec<Token>) -> Vec<Token> {
  let mut out = TokenizeInternal!(
    r"\lx@author@markup@begin\expandafter\lx@author@markup@run\expandafter{\lx@author@markup@unprovide}"
  )
  .unlist();
  out.push(T_BEGIN!());
  out.extend(content);
  out.push(T_END!());
  out
}

/// `\lx@author@markup@begin`: the author markup in force for the author content; with `rehearsal`, the frontmatter
/// observer's rehearsal's (observer/reading.rs), in which a title-code definition reading no argument stays undefined,
/// its held Error the reading's (`reads_arguments`; OXIDIZED_DESIGN_DIVERGENCES #802, #941).
pub(in crate::base_utilities) fn author_markup_begin(rehearsal: bool) -> Result<AuthorMarkup> {
  // A binding's author markup for a class that defines its own only where its title code prints the author list
  // (`\lx@author@markup@class`, `\lx@author@markup@provide` calls: vmsta.cls:278-291 `\name@m@front`, which prints
  // `\fnm`/`\snm` as "Yuliya~Mishura" and drops `\inits`; latexml_contrib vmsta_cls.rs) comes first, before
  // OmniBus's identity meanings would take the names it gives.
  let mut out = TokenizeInternal!(r"\def\lx@author@markup@unprovide{}").unlist();
  if IsDefined!(&T_CS!("\\lx@author@markup@class")) {
    out.push(T_CS!("\\lx@author@markup@class"));
  }
  out.extend(if lookup_bool("\\author:redefined") {
    TokenizeInternal!(
      r"\lx@author@markup@provide\prefix\@firstofone\lx@author@markup@provide\suffix\@firstofone\lx@author@markup@provide\particle\@firstofone\lx@author@markup@provide\fnms\@firstofone\lx@author@markup@provide\snm\@firstofone\lx@author@markup@provide\inits\@firstofone\lx@author@markup@provide\degs\@firstofone\lx@author@markup@provide\roles\@firstofone\lx@author@markup@provide\orcid\lx@author@orcid"
    )
    .unlist()
  } else {
    Vec::new()
  });
  // The author markup a class defines only where its title code reads `\@author` is in force for the author content
  // too: melba.cls:279-283 `{\def\aff{…}\def\name{…}\@author …}` (2405.09787, 2407.21368, 2105.14711), dmlr2e.sty:
  // 249-251 (2404.08403), amta2024.sty:77-78 (2405.16969), ssArxiv.sty:109-111 (2503.22625), a preamble's own
  // `\@maketitle` (2601.05137). In pdflatex `\@author` expands inside that group, while here the author content is
  // read at the frontmatter, before the title code runs. Each definition of a control sequence still undefined runs,
  // in source order, for the author content, which it is undefined again after, as the OmniBus author markup is
  // (#444); a definition already in force stands. Perl errs the same (`undefined:\name`).
  let definitions = title_code_author_definitions();
  let applies: Vec<bool> = definitions
    .iter()
    .map(|(definee, statement)| {
      lookup_meaning(definee).is_none() && (!rehearsal || reads_arguments(definee, statement))
    })
    .collect();
  let mut title_code = Vec::new();
  for ((definee, statement), applies) in definitions.into_iter().zip(applies) {
    if !applies {
      continue;
    }
    title_code.push(definee);
    out.extend(statement);
    out.extend(
      TokenizeInternal!(r"\expandafter\def\expandafter\lx@author@markup@unprovide\expandafter{\lx@author@markup@unprovide\let")
        .unlist(),
    );
    out.extend([definee, T_CS!("\\@undefined"), T_END!()]);
  }
  Ok(AuthorMarkup {
    begin: Tokens::new(out),
    title_code,
  })
}

/// `\lx@add@author[attr]{name}` and `\lx@add@creator[attr]{name}` (Base_Utility.pool.ltxml `\lx@add@creator`): the
/// creator `\lx@add@frontmatter{ltx:creator}[role=author,attr]{\lx@personname{\lx@author@withinst{name}}}`, its
/// name's written membership grade taken out as its contact ([`membership_read_out`]). A collaboration a creator's
/// content names is the reading's to read (`resolver::lines::frames_the_names`).
fn creator_call(attr: Option<Tokens>, name: Tokens) -> Result<Tokens> {
  let name = membership_read_out(name);
  let mut out = TokenizeInternal!(r"\lx@add@frontmatter{ltx:creator}[role=author,").unlist();
  if let Some(attr) = attr {
    out.extend(attr.unlist());
  }
  out.extend(TokenizeInternal!(r"]{\lx@personname{\lx@author@withinst{").unlist());
  out.extend(name.unlist());
  out.extend([T_END!(), T_END!(), T_END!()]);
  Ok(Tokens::new(out))
}

/// An address as TeX prints it where its argument holds a formula ([`math_braces_as_printed`], then
/// [`math_glyphs_as_printed`]): the reading of every e-mail and URL contact (`\lx@add@email`, `\lx@add@url`), for
/// every binding (OXIDIZED_DESIGN_DIVERGENCES #972).
pub(in crate::base_utilities) fn address_as_printed(address: &Tokens) -> Tokens {
  math_glyphs_as_printed(&math_braces_as_printed(address))
}

/// An address's formula as TeX prints it where the formula is glyphs: a pair of math shifts — read as characters (a
/// Semiverbatim argument made `$` other: the API's `\lx@add@url`/`\lx@add@email`, Perl's `neutralize`) or as shifts —
/// round a run of characters, of character commands ([`text_glyph`]: `\_`, `\{`) and of math symbols that each print
/// one glyph ([`math_symbol_glyph`]: `\sim`, `\cdot`) is the run, each command its glyph, the shifts and spaces dropped as math drops spaces:
/// `http://www.zebra.edu/$\sim$ann` prints "http://www.zebra.edu/∼ann", as pdflatex, where the dollars printed
/// (1301.1466's `\ead[label=u2,url]{http://www.math.duke.edu/$\sim$omer}`, math0608476's
/// `www.math.wisc.edu/$\sim$swanson`). The glyph is a character of the address, in its font (TeX takes it from the
/// math font), so the address stays one text and its link whole. The shifts pair left to right, as TeX pairs them: a
/// pair round a script (`^`, `_`: `$^*$x@y`'s mark), a command of another kind or nothing (`$$`) stays as it is,
/// whole, and the next pair opens after its closing shift — `$^a$a@x, $^b$b@y` keeps both marks and the text between
/// them (2508.20055's `ej$_$dresselhaus@berkeley.edu, s$_$g@berkeley.edu`). A pair round spacing alone
/// ([`spacing_formulas_as_space`]: `$~\quad$`, `$\,$`) is glue, no glyph: a space between printed text, none at an
/// edge (2205.14113's `$~\quad~~$`).
pub(in crate::base_utilities) fn math_glyphs_as_printed(address: &Tokens) -> Tokens {
  let address = spacing_formulas_as_space(address.clone());
  let v = address.unlist_ref();
  let shift = |t: &Token| *t == T_OTHER!("$") || t.get_catcode() == Catcode::MATH;
  let script = |t: &Token| [T_OTHER!("^"), T_OTHER!("_")].contains(t);
  let glyphs = |t: &Token| -> Option<Vec<Token>> {
    match t.get_catcode() {
      Catcode::SPACE => Some(Vec::new()),
      Catcode::LETTER | Catcode::OTHER if !shift(t) && !script(t) => Some(vec![*t]),
      Catcode::CS => text_glyph(t)
        .map(|glyph| vec![glyph])
        .or_else(|| math_symbol_glyph(t).map(|glyph| text_tokens(&glyph))),
      _ => None,
    }
  };
  let mut out: Vec<Token> = Vec::with_capacity(v.len());
  let mut at = 0;
  while at < v.len() {
    // the shifts pair left to right, as TeX pairs them: a pair that is not glyphs (a script, the empty `$$`) stays as
    // read, whole, and the next pair starts after its closing shift (2508.20055's `ej$_$d@x, s$_$g@y`)
    if shift(&v[at])
      && let Some(len) = v[at + 1..].iter().position(shift)
    {
      let pair = &v[at..at + len + 2];
      match pair[1..=len]
        .iter()
        .map(glyphs)
        .collect::<Option<Vec<Vec<Token>>>>()
      {
        Some(printed) if printed.iter().any(|glyph| !glyph.is_empty()) => {
          out.extend(printed.into_iter().flatten())
        },
        _ => out.extend_from_slice(pair),
      }
      at += len + 2;
      continue;
    }
    out.push(v[at]);
    at += 1;
  }
  Tokens::new(out)
}

/// The command a character command prints its character with in text, where it prints the same character in math
/// (latex.ltx's `\_`, `\{`, `\}`, `\#`, `\%`, `\&`; `\lbrace` and `\rbrace` the braces): `$\{a,b\}$@w.edu` prints
/// "{a,b}@w.edu", `p$\_$r` "p_r". `None` for any other command.
fn text_glyph(t: &Token) -> Option<Token> {
  // (each command and the one it prints with in text)
  const GLYPHS: [(&str, &str); 8] = [
    ("\\_", "\\_"),
    ("\\{", "\\{"),
    ("\\}", "\\}"),
    ("\\#", "\\#"),
    ("\\%", "\\%"),
    ("\\&", "\\&"),
    ("\\lbrace", "\\{"),
    ("\\rbrace", "\\}"),
  ];
  GLYPHS
    .iter()
    .find(|(command, _)| *t == T_CS!(*command))
    .map(|(_, glyph)| T_CS!(*glyph))
}

/// The glyph a math symbol prints: the text of the one box a math primitive without arguments makes (`\sim` "∼",
/// `def_math_primitive`), which reads the current font and changes nothing. `None` for any other command.
pub fn math_symbol_glyph(t: &Token) -> Option<String> {
  let Ok(Some(Stored::MathPrimitive(math))) = lookup_definition_stored(t) else {
    return None;
  };
  if math.nargs.unwrap_or(0) != 0 {
    return None;
  }
  let boxes = (math.replacement.as_ref()?)(Vec::new()).ok()?;
  match boxes.as_slice() {
    [only] => match only.data() {
      DigestedData::TBox(b) => {
        let text = b.borrow().get_string().ok()?.to_string();
        (!text.is_empty() && text.chars().count() == 1).then_some(text)
      },
      _ => None,
    },
    _ => None,
  }
}

/// Rust-only (OXIDIZED_DESIGN_DIVERGENCES #960): an ORCID contact whose link prints no word (`\href{https://orcid.org/…}
/// {\orcidicon}`, the TikZ "iD" icon of the `\orcidicon` template, a logo graphic), as the frontmatter emitter writes it
/// from the document's `tokens`: the kernel's ORCID link to `id`, the iD the reading read (a template's `\xdef` may leave
/// the iD's macro in the address, `https://orcid.org/\orcidauthorSKP`), its iD in the link and its title, the icon as
/// printed — `\href` let to `\lx@orcid@href` for the contact, as `\lx@author@href` makes a name's link the contact
/// (2008.02173, 2009.11534; the link had been written plain, the iD's title lost).
pub(in crate::base_utilities) fn orcid_icon_link(id: &str, tokens: &[Token]) -> Vec<Token> {
  let mut content = vec![
    T_BEGIN!(),
    T_CS!("\\def"),
    T_CS!("\\lx@orcid@known"),
    T_BEGIN!(),
  ];
  content.extend(mouth::tokenize_internal(TeXString::assembled(id.to_string())).unlist());
  content.extend([
    T_END!(),
    T_CS!("\\let"),
    T_CS!("\\href"),
    T_CS!("\\lx@orcid@href"),
  ]);
  content.extend_from_slice(tokens);
  content.push(T_END!());
  content
}

/// Sets `key` on the frontmatter note or contact the document is in (`\lx@fm@entry@attr`).
fn set_entry_attribute(document: &mut Document, key: &str, value: &str) -> Result<()> {
  if key.is_empty() {
    return Ok(());
  }
  let mut node = Some(document.get_node().clone());
  while let Some(at) = node.as_ref()
    && !matches!(
      at.get_name().as_str(),
      "note" | "contact" | "creator" | "document"
    )
  {
    node = at.get_parent();
  }
  if let Some(mut entry) = node.filter(|at| matches!(at.get_name().as_str(), "note" | "contact")) {
    document.set_attribute(&mut entry, key, value)?;
  }
  Ok(())
}

/// The list labels its items set (`\lx@fm@list@label`), comma-led.
const LIST_LABELS: &str = "lx_fm_list_labels";

/// The labels (`author:N`) of the author creators a `\maketitle` placed whose names show `mark` (`Windt$^\ddagger$`, a
/// mark of a list: `$^{1,\ddagger}$`), as their events read them; none showing it, the one label the list's items set
/// (`cor:cor1`, which the names requesting it carry).
fn creators_showing(mark: &str, labels: &str) -> Vec<String> {
  let showing = creators_where(|creator| {
    creator.content.iter().any(|part| {
      matches!(part, TagContent::Box(d) if lex_events(d)
        .iter()
        .any(|e| e.kind == EventKind::Mark && e.text.split(',').any(|item| mark_key(item) == mark_key(mark))))
    })
  });
  let labels: Vec<&str> = labels
    .split(',')
    .filter(|label| !label.is_empty())
    .collect();
  match labels.as_slice() {
    [label] if showing.is_empty() => vec![(*label).to_string()],
    _ => showing,
  }
}

/// The labels (`author:N`) of the author creators a `\maketitle` placed that `test` takes.
fn creators_where(test: impl Fn(&TagData) -> bool) -> Vec<String> {
  with_value("frontmatter", |v| match v {
    Some(Stored::HashTagData(frontmatter)) => frontmatter
      .get("ltx:creator")
      .map(|creators| {
        creators
          .iter()
          .filter(|c| c.attr.get("role").map(String::as_str) == Some("author"))
          .filter(|c| test(c))
          .filter_map(|c| {
            c.attr
              .get("_annotations")?
              .split(',')
              .find(|label| label.starts_with("author:"))
              .map(str::to_string)
          })
          .collect()
      })
      .unwrap_or_default(),
    _ => Vec::new(),
  })
}

/// A mark as a name shows it and a note carries it: its asterisk forms one.
fn mark_key(mark: &str) -> String { mark.trim().replace('∗', "*") }
