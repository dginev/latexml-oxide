//! `latex_constructs` section 4: C.4 Sectioning and Table of Contents
//!
//! Split verbatim from the single `LoadDefinitions!` body (2026-09-03); the
//! definitions run in the original order from `super::load_definitions`.

use super::{
  heading_number::{ByHand, HEADING_COUNTER, NumberedBy, Titleless},
  *,
};
use crate::latex_constructs_rust_only::complete_list_copy;

#[rustfmt::skip]
pub(crate) fn load() -> Result<()> {
  // ======================================================================
  // C.4 Sectioning and Table of Contents
  // ======================================================================

  //======================================================================
  // C.4.1 Sectioning Commands.
  //======================================================================
  // Note that LaTeX allows fairly arbitrary stuff in \the<ctr>, although
  // it can get you in trouble.  However, in almost all cases, the result
  // is plain text.  So, I'm putting refnum as an attribute, where I like it!
  // You want something else? Redefine!

  // Also, we're adding an id to each, that is parallel to the refnum, but
  // valid as an ID.  You can tune the representation by defining, eg. \thesection@ID

  // A little more messy than seems necessary:
  //  We don't know whether to step the counter and update \@currentlabel until we see the '*',
  // but we have to know it before we digest the title, since \label can be there!

  // These are defined in terms of \@startsection so that
  // casual user redefinitions work, too.
  DefMacro!("\\chapter", "\\@startsection{chapter}{0}{}{}{}{}", locked=>true);
  // The same definition kept under a name of LaTeXML's own: what the "has chapters" step puts back when a binding's
  // class has chapters, and what a binding that `\let`s to the kernel's chapter reads, whether or not `\chapter`
  // exists (sect01.rs `settle_chapter_after_class_load`, OXIDIZED_DESIGN #179).
  DefMacro!("\\lx@kernel@chapter", "\\@startsection{chapter}{0}{}{}{}{}");
  // …and what the lock puts back in place of a class's own `\chapter` it refused while the class loaded (sect01.rs
  // `retract_chapter_before_class_load`): a class that defines its `\chapter` may make no chapter counter of LaTeXML's
  // kind (a `\providecommand\chapter` whose body steps none), so LaTeXML's chapter standing in for it makes its own at
  // the first call, as report.cls.ltxml's (`undefined:\thechapter` otherwise, KNOWN_PERL_ERRORS #962).
  DefMacro!("\\lx@kernel@chapter@counted", {
    if lookup_definition(&T_CS!("\\c@chapter"))?.is_none() {
      NewCounter!("chapter", "document", idprefix => "Ch");
    }
    Ok(Tokens!(T_CS!("\\lx@kernel@chapter")))
  });
  // OXIDIZED_DESIGN #734: what a `\chapter` call reads in a class without chapters, where `\chapter` stays undefined
  // (`\begin{document}` names it as the undefined `\chapter`'s stand-in, sect02.rs). TeX stops there with an
  // undefined control sequence; LaTeXML keeps the author's chapter, with one Warning per document saying so.
  DefMacro!("\\lx@chapterless@chapter", {
    let stood_in = lookup_string("\\chapter:class@stood@in");
    let message = if stood_in.is_empty() {
      s!("The class defines no \\chapter, so TeX stops here with an undefined control sequence; LaTeXML's \\chapter is used")
    } else {
      // (a class the paper does not ship; 0909.2812's mn_thesis.cls, once so answered by `mn`, is read as itself, #1560)
      s!("The binding answering class {stood_in} defines no \\chapter; LaTeXML's \\chapter is used")
    };
    kernel_chapter_with_warning("undefined", &message)
  });

  // not locked since sometimes redefined as partition?
  DefMacro!("\\part", "\\@startsection{part}{-1}{}{}{}{}");
  // The back matter belongs to no part (book.cls:292-299 `\backmatter`; DG ruling 2026-11-23): a binding's `\backmatter`
  // closes the open part and chapter where a new `\part` would. Perl's leaves them open (KNOWN_PERL_ERRORS #1320).
  DefConstructor!("\\lx@begin@backmatter", sub[document] {
    if document.is_openable("ltx:part") {
      let point = document.find_insertion_point("ltx:part", None)?;
      document.set_node(&point);
    }
  });
  DefMacro!("\\section", "\\@startsection{section}{1}{}{}{}{}", locked=>true);
  DefMacro!("\\subsection", "\\@startsection{subsection}{2}{}{}{}{}", locked => true);
  DefMacro!(
    "\\subsubsection",
    "\\@startsection{subsubsection}{3}{}{}{}{}",
    locked => true);
  DefMacro!("\\paragraph", "\\@startsection{paragraph}{4}{}{}{}{}", locked => true);
  DefMacro!("\\subparagraph", "\\@startsection{subparagraph}{5}{}{}{}{}", locked => true);
  // (as `\lx@kernel@chapter`: what TeX's heading is once a definition replaces a class's wrapper round it, as titlesec's does)
  for sec in ["section", "subsection", "subsubsection", "paragraph", "subparagraph"] {
    Let!(T_CS!(s!("\\lx@kernel@{sec}")), T_CS!(s!("\\{sec}")));
  }

  Tag!("ltx:part", auto_close=>true);
  Tag!("ltx:chapter", auto_close=>true);
  Tag!("ltx:section", auto_close=>true);
  Tag!("ltx:subsection", auto_close=>true);
  Tag!("ltx:subsubsection", auto_close=>true);
  Tag!("ltx:paragraph", auto_close=>true);
  Tag!("ltx:subparagraph", auto_close=>true);
  // Also auto-close structural/backmatter containers so papers that open
  // `\acknowledgments` / `\appendix` / `\index` without a matching `\end...`
  // (common in mn/jheppub/pos classes) don't leave the element open until
  // `\end{document}` and produce schema-violation errors when a following
  // bibliography or section is emitted.
  // Perl: ltx:bibliography already has autoClose=1 (latex_constructs L4078);
  // these siblings match its container-with-trailing-content semantics.
  // arXiv-fork: acknowledgements joins the navigation TOC (see the
  // ltx:abstract Tag above for the design note).
  Tag!("ltx:acknowledgements", auto_close => true,
    after_open => sub[document, node] {
      document.set_attribute(node, "inlist", "toc")?;
      document.generate_id(node, "acknowledgements")?;
  });
  Tag!("ltx:appendix", auto_close => true);
  Tag!("ltx:index", auto_close => true);
  // NOTE: tried Tag!("ltx:itemize"/"ltx:enumerate"/"ltx:description",
  // auto_close=>true) to address schema errors like "ltx:bibitem in
  // <ltx:itemize>" from malformed user input (e.g. 0801.4271). That
  // BROKE the 10_expansion/partial test because itemize would close
  // immediately before items are added. Perl's L1337 only marks
  // `ltx:item` as autoClose/autoOpen — container remains
  // explicit-close-only. Leaving these alone for now.

  // latex.ltx:16187 `\def\secdef#1#2{\@ifstar{#2}{\@dblarg{#1}}}` — the
  // unstarred form doubles the title into the `[#1]` slot. Perl's shortcut
  // (`($_[3] ? $_[2] : $_[1])`, pool:567) drops the `\@dblarg`, so a raw
  // `\long\def\@book[#1]#2` reached from memoir.cls:2787 `\secdef\@book\@sbook`
  // (srbook-mem Test/TestLight/SerbianBookMem `\book{…}`) scanned to EOF for
  // its `[` (`Until:]`). Only raw callers reach `\secdef` — our
  // `\@startsection` dispatches natively. Guard:
  // `perfect_kernel_batch54::secdef_doubles_the_title_for_the_unstarred_form`.
  DefMacro!("\\secdef{}{}", "\\@ifstar{#2}{\\@dblarg{#1}}");

  // What the kernel hangs on a heading has a name of its own: `\@startsection@hook` (Perl's name,
  // latex_constructs.pool.ltxml) is one AASTeX and REVTeX copies define for themselves (`{}`, or `\maketitle@trigger`:
  // 2501.18580, 2601.04245), and a heading runs it after the kernel's.
  def_macro_noop("\\lx@startsection@hook")?;
  def_macro_noop("\\@startsection@hook")?;

  // latex.ltx:17332 `\newcount\c@secnumdepth` leaves it 0, as Perl does (latex_base.pool.ltxml:312): the class sets
  // it (article.cls 3, report/book 2), and letter.cls sets nothing, so a letter's `\section` is unnumbered and needs no
  // `\thesubsection` (the rawclasses lever's 11 letter papers, 0907.4214; regression study R8). The kernel's own 3
  // (Rust-only since #220) numbered them. Guard `perfect_kernel_batch68u::a_letter_section_is_unnumbered`.
  NewCounter!("secnumdepth");
  DefMacro!(
    "\\@startsection{}{}{}{}{}{} OptionalMatch:*",
    sub[(type_tokens, level_arg, indent_arg, before_arg, after_arg, last_arg, flag)] {
      // A heading met in an open formula: latex.ltx:17231-17233 `\@startsection` runs `\par`, tex.web §1046-1047 —
      // "Missing $ inserted", the formula's end and this heading read again (stomach.rs `insert_dollar_sign`). Ending
      // the mode from here lost the formula's last box with no Error (`$ a = b + c + d` + `\section{Next}`). OD 1625.
      if lookup_bool_sym(pin!("IN_MATH")) {
        let mut again = vec![T_CS!("\\lx@startsection")];
        for arg in [&type_tokens, &level_arg, &indent_arg, &before_arg, &after_arg, &last_arg] {
          again.push(T_BEGIN!());
          again.extend(arg.unlist_ref().iter().cloned());
          again.push(T_END!());
        }
        if flag.is_some() {
          again.push(T_OTHER!("*"));
        }
        if insert_dollar_sign(Tokens::new(again))? {
          return Ok(Tokens!());
        }
      }
      // Aside: Guard mode
      // Never start sections in math mode -- this is a good recovery point for broken documents
      if lookup_bool_sym(pin!("IN_MATH")) {
        let mode = lookup_string_from_sym(pin!("MODE"));
        if mode.contains("math") { // double-check we're really in math
          end_mode(&mode)?;
        } else { // otherwise, just unset the flag?
          assign_value("IN_MATH", false, Some(Scope::Global));
        }
      }
      // Main logic. The level is a TeX <number> — latex.ltx `\@sect` compares
      // it with `\ifnum #2>\c@secnumdepth` — so a non-literal level is READ as
      // one: scrartcl.cls L3421/L3425 pass every heading's level as
      // `{\numexpr #2\relax}` with `#2` = `\csname <name>numdepth\endcsname`.
      // Perl's `$level > …` string-coerces that to 0, numbering every KOMA
      // heading down to `\subparagraph` (witness tudaexercise / any raw KOMA
      // class; guard `perfect_kernel_batch53::startsection_level_is_a_tex_number`).
      // An empty or unreadable level still coerces to 0 as in Perl.
      let level_int = section_level(&level_arg);
      let secnumdepth = CounterValue!("secnumdepth").value_of();
      // A section type the schema does not know (`\DeclareSectionCommand`
      // headings) is bound to the element of its level here — the only place
      // the level is visible; see `section_element_for_type`.
      let stype = strip_trailing_cs(type_tokens.to_string().trim());
      if !stype.is_empty() && !is_known_section_type(&stype) && stype != "app" {
        assign_mapping("SECTION_ELEMENT", &stype, Some(pin(section_element_for_level(level_int))));
      }
      // `\chapter` and `\part` set their heading through `\secdef` (book.cls, amsbook.cls:968-971): where the caller let it
      // away, they are the page break alone (amsbook.cls:1025 `\let\secdef\@gobbletwo \chapter`; math0110244), the head
      // then set by `\@makeschapterhead` (the starred form here).
      if flag.is_none() && matches!(stype.as_str(), "chapter" | "part")
        && x_equals(&T_CS!("\\secdef"), &T_CS!("\\@gobbletwo"))
      {
        return Ok(Tokens!(T_CS!("\\par")));
      }
      // An empty type names no unit and no counter — latex.ltx `\@sect` reaches `\refstepcounter{#1}` only at a level
      // within secnumdepth, where pdflatex rejects an empty one (`\refstepcounter{}`: no counter '') — so the heading
      // is an unnumbered `subparagraph`, the lowest unit, which closes nothing above it: amsart's `\@starttoc` heads its
      // lists with `\@startsection{}\@M…`, exframe.sty:538 its problems with `\@startsection{}{}…*` (an empty level,
      // read as 0, made every later section a chapter's). Kept empty, `RefStepID`'s `NewCounter` would define `\the`
      // and `\p@` themselves, and every later `\the` printed 0 (an amsart-copy class, 1102.4889: 94 errors; Perl the
      // same, KNOWN_PERL_ERRORS #483).
      let empty_type = stype.is_empty();
      let type_tokens = if empty_type {
        Tokens::new(Explode!("subparagraph"))
      } else if copy_appendix::copy_starts_appendices(&stype) {
        Tokens::new(Explode!("appendix"))
      } else {
        type_tokens.clone()
      };
      // (a redefinition the lock refused says itself whether it takes a title, and whether it numbers the heading)
      let by_hand = match if flag.is_none() { heading_number::titleless(&stype, level_int <= secnumdepth, &last_arg)? } else { None } {
        Some(Titleless::Run(definition)) => return Ok(definition),
        Some(Titleless::Numbered(by_hand)) => Some(by_hand),
        None => None,
      };
      let counter = by_hand.as_ref().map(|by_hand| by_hand.counter.clone()).filter(|counter| *counter != stype);
      let numbered = (by_hand.as_ref().is_some_and(|by_hand| by_hand.always)
          || heading_number::numbered_by_refused_definition(&stype, &last_arg, secnumdepth)
            .unwrap_or(level_int <= secnumdepth))
        && !empty_type
        // (a binding's `\frontmatter` until the main matter begins, by a class's own `\mainmatter` too: 1510.08532)
        && !(lookup_bool("no_number_sections") && !(lookup_bool("unnumbered_front_matter") && in_main_matter()))
        // (the chapter level, an appendix's too; the other levels are numbered still, "0.1")
        && !(level_int == 0 && matches!(stype.as_str(), "chapter" | "appendix")
          && !in_main_matter() && chapters_wait_for_main_matter());
      // (the title a definition by hand gives, and its steps of other counters)
      let by_hand = |heading: Vec<Token>| {
        let Some(ByHand { before, title, after, .. }) = by_hand else {
          return Tokens::new(heading);
        };
        let title = std::iter::once(T_BEGIN!()).chain(title.unlist()).chain([T_END!()]);
        Tokens::new(before.into_iter().chain(heading).chain(title).chain(after).collect())
      };
      if let Some(tokens) = heading_in_title::heading_in_title(&type_tokens, flag.is_some(), numbered) {
        return Ok(by_hand(tokens.unlist()));
      }
      // The heading ends the trivlists begun in its group (`\lx@trivlist@end@group`, sect06.rs; KNOWN_PERL_ERRORS
      // #456): an unended `\trivlist\item[Proof.]` does not hold the section, nor the lists after it.
      let mut tokens: Vec<Token>;
      if flag.is_some() { // No number, not in TOC
        tokens = vec![
          T_CS!("\\par"), T_CS!("\\lx@trivlist@end@group"), T_CS!("\\@startsection@hook"), T_CS!("\\lx@startsection@hook"), T_CS!("\\@@unnumbered@section"),
        T_BEGIN!()];
        tokens.extend(type_tokens.unlist());
        tokens.extend(vec![T_END!(), T_BEGIN!(), T_END!()]);
      } else if !numbered {
        // No number, but in TOC
        tokens = vec![
          T_CS!("\\par"), T_CS!("\\lx@trivlist@end@group"), T_CS!("\\@startsection@hook"), T_CS!("\\lx@startsection@hook"), T_CS!("\\@@unnumbered@section"),
        T_BEGIN!()];
        tokens.extend(type_tokens.unlist());
        tokens.extend(vec![T_END!(), T_BEGIN!(), T_OTHER!("toc"), T_END!()]);
      } else { // Number and in TOC
        tokens = vec![T_CS!("\\par"), T_CS!("\\lx@trivlist@end@group"), T_CS!("\\@startsection@hook"), T_CS!("\\lx@startsection@hook")];
        if let Some(counter) = counter {
          tokens.extend([T_CS!("\\lx@heading@counter"), T_BEGIN!()]);
          tokens.extend(Explode!(counter));
          tokens.push(T_END!());
        }
        tokens.extend([T_CS!("\\@@numbered@section"), T_BEGIN!()]);
        tokens.extend(type_tokens.unlist());
        tokens.extend(vec![T_END!(), T_BEGIN!(), T_OTHER!("toc"), T_END!()]);
      };
      // At section level or above, a heading inside an abstract or keywords ends it first, but not from a group in a
      // `\begin{abstract}` (`\lx@heading@ends@frontmatter`, sect05.rs; user ruling 2026-10-18), nor a starred one that
      // is the abstract's first content (DG 2026-12-20; a section, which the abstract's sectional block holds).
      if level_int <= 1 {
        tokens.insert(0, if flag.is_some() && level_int == 1 {
          T_CS!("\\lx@starred@heading@ends@frontmatter")
        } else {
          T_CS!("\\lx@heading@ends@frontmatter")
        });
      }
      Ok(by_hand(tokens))
    },
    locked => true
  );
  // The next numbered heading takes this counter's number (`heading_number::titleless`).
  DefPrimitive!("\\lx@heading@counter{}", sub[(counter)] {
    assign_value(HEADING_COUNTER, counter.to_string(), Some(Scope::Global));
  });
  // (`heading_in_title`: `[short]{title}`, unnumbered and numbered)
  DefMacro!("\\lx@title@of@heading[]{}", "{#2}");
  DefMacro!("\\lx@numbered@title@of@heading{}[]{}", r"\refstepcounter{#1}\lx@format@title@@{#1}{#3}");
  // The dispatcher under a name of its own, which the class-level workers a raw `\@startsection` calls back
  // (`\@sect`, `\@part`, …; latex_constructs_rust_only.rs) route to: a class that re-lets `\@startsection` to a
  // latex.ltx-style worker ending in `\@sect` (cup-journal.cls:1066-1076) otherwise ran `\@sect` → its worker →
  // `\@sect` until the recursion limit, a Fatal (2112.11969).
  Let!("\\lx@startsection", "\\@startsection");

  DefConstructor!(
    "\\@@numbered@section{} Undigested OptionalUndigested Undigested",
    sub[document, args, props] {
      // args:=(stype,inlist,toctitle,title)
      // Sanitize stype: under some upstream conditions (figure-block + section
      // sequencing — see math0010095 / Cluster A) the {} parameter reader picks
      // up a trailing \par token that pollutes the section type identifier.
      // \par should never appear inside a section type; strip any trailing
      // backslash-prefixed CS to recover the bare identifier.
      let stype = type_name(args[0].as_ref().unwrap());
      let inlist = args[1].as_ref().unwrap().to_string();
      // TODO: This bizarre argument API interaction needs to be simplified down to Perl's
      // intuitive level of:       let (x,y,z, ...) = @args;
      // If backmatter, find insertion point as if inserting the backmatter element type
      if let Some(asif) = props.get("backmatterelement") {
        let target = backmatter_insertion_target(
          document, &asif.to_string(),
          &section_element_for_type_maybe(&stype).unwrap_or_else(|| "ltx:section".into()));
        let point = document.find_insertion_point(&target, None)?;
        document.set_node(&point);
      }
      let clean_id = prop_string!(props,"id"); // TODO: CleanID($id);
      // Mirror Perl `latex_constructs.pool.ltxml:599-607`: sanitize the type
      // name so we don't open arbitrary elements outside the schema. Perl
      // checks `isKnownTag(ltx:$type)`; if unknown, special-cases `ltx:app
      // → ltx:appendix`, otherwise falls back to `ltx:section` and warns.
      // Without this guard, papers that do
      // `\newcommand\Proof{\@startsection{Proof}{5}{...}}` (e.g.
      // mst-stylefile.sty in 1608.04650) opened `<ltx:Proof>` and cascaded
      // 1500+ malformed errors on every nested element.
      let mut tagname = section_element_for_type(&stype, true);
      let mut attrs = string_map!("xml:id" => clean_id, "inlist" => inlist);
      // An appendix unit in a float body goes into its inline sectional block (document.rs `AUTO_OPEN_BRIDGES`),
      // which holds sections, not appendices: a section of class `ltx_appendix`, its letter, id and labels kept
      // (2609 witnesses, 41 of the 117 errors). So does one in a list item's block (2507.22160's appendix subfile,
      // whose unclosed `itemize` holds its last `\section`).
      if tagname == "ltx:appendix"
        && (props.get("in_float_body").is_some()
          || document::sectioning_unit_lands_in_a_block(document.get_node()))
      {
        tagname = "ltx:section".into();
        attrs.insert("class".to_string(), "ltx_appendix".to_string());
      }
      let section = document.open_element(&tagname, Some(attrs), None)?;
      // TODO: Another instance where the immutability of props causes endless cloning
      //       which is slow and wasteful.
      // The big problem is that for props to be mutable, the entire parent whatsit needs to
      // be mutable, and Rust hits a mutability conflict between the parent, and the
      // "args" and "props" children ... will come back here after performance becomes
      // an issue again
      //
      // Part 2: I have now, with great attention and profiling, solidified the position that
      //       Whatsits are immutable during the absorption phase -- and hence
      // the args and props passed in here will remain immutable in latexml_oxide.
      // Hence, for this absorb call to run correctly, it must either:
      // 1) Accept a cloned value as currently, paying with performance
      // 2) Accept immutable references to digested objects,
      // which may lead to far-reaching borrowing constraints
      //   e.g. unlist()-ing a digested List will have to produce box references,
      //  rather than provide the owned boxes directly.
      //   would have to experiment with this - as it is of course much lighter on performance
      //

      // Update 2022: The notes are generally still accurate,
      // but cloning a Digested object is now cheap enough,
      // as each enum variant is guarded by an Rc reference counter. Rc<Tbox>, Rc<List>, etc.
      if let Some(Stored::Digested(tags)) = props.get("tags") {
        document.absorb(tags, None)?;
      }
      let title = prop_digested!(props, "title");
      document.insert_element("ltx:title", title, None)?;

      let toctitle = prop_digested!(props, "toctitle");
      if !toctitle.is_empty() {
        document.insert_element("ltx:toctitle", toctitle, None)?;
      }
      precede_heading_with_its_pagebreaks(&section)?;
    },
    properties => sub[args] {
      // The document body begins: the frontmatter digested so far is the paper's (`seal_digested_frontmatter`).
      seal_digested_frontmatter();
      let stype = args[0].as_ref().unwrap();
      // let inlist = args[1].as_ref().unwrap();
      let toctitle_arg = args[2].as_ref();
      let title = args[3].as_ref().unwrap();

      maybe_peek_label()?;
      // See Cluster A note in the body closure above; sanitize identical here.
      let stype_str = type_name(stype);
      pin_float_id_before_its_sectioning()?;
      let mut numbered_by = NumberedBy::of(&stype_str);
      let mut props = ref_step_counter_by_meaning(&stype_str)?;
      if let Some(by) = &mut numbered_by {
        by.print_number()?;
      }
      // Digested in a float body (the constructor, which runs after the float, reads it for an appendix unit).
      if lookup_bool("lx@in@float") {
        props.insert("in_float_body", Stored::Bool(true));
      }
      // For appendix, look up the backmatter element mapping
      if stype_str == "appendix"
        && let Some(bme) = lookup_mapping("BACKMATTER_ELEMENT", &s!("ltx:{stype_str}")) {
          props.insert("backmatterelement", bme);
        }
      let short = toctitle_arg.filter(|v| !v.to_string().is_empty());
      let toctitle = short.unwrap_or(title);
      // Cluster A: rebuild tokens from sanitized stype_str so the trailing
      // \par token doesn't propagate into \lx@format@title@@'s body.
      let stype_clean_tokens = Tokens::new(Explode!(stype_str));
      // The title font is handed the title as a braced group, as latex.ltx:17256-17259 `\@sect` hands `#6` its
      // `{\@hangfrom…#8\@@par}`: a style ending in a one-argument command (sectsty's `\sectionfont{\large\centering
      // \uppercase}`, 1509.02957: "Expected opening '{'") takes the whole title; the group is transparent for a
      // declaration. A caption is not braced: `\@makecaption` sets its text in one `\sbox` with no font argument
      // (2206.05542, 2407.00688). Guard `perfect_kernel_batch73b::section_font_ending_in_a_command_takes_the_title`.
      // `\lx@empty` stands in for the group's `\@@par` (latex.ltx:17259), which the title's last macro reads (§395);
      // `\unskip` for that paragraph end's removal of a last glue (tex.web §816: xspace's space, a `\section{Title }`).
      let title_tokens = Tokens::new(
        std::iter::once(T_BEGIN!())
          .chain(title.revert()?.unlist())
          .chain([T_CS!("\\lx@empty"), T_CS!("\\unskip"), T_END!()])
          .collect(),
      );
      let invoked_title =
        Invocation!(T_CS!("\\lx@format@title@@"), vec![stype_clean_tokens.clone(), title_tokens]);
      let xtitle    = picture_text::digest_title(invoked_title)?;
      // Without a `[short]` the toc copy re-reads the title, which the heading typesets: `\lx@reread@copy` (a Warning for
      // one source occurrence is given there only: OXIDIZED_DESIGN_DIVERGENCES #721; guard
      // `perfect_kernel_batch71a::undelimited_argument_warning_once_per_occurrence`). A `[short]` is its own source,
      // digested here only.
      let mut toctitle_tokens = toctitle.revert()?;
      if short.is_none() {
        toctitle_tokens = Tokens::new(
          std::iter::once(T_CS!("\\lx@reread@copy")).chain(toctitle_tokens.unlist()).collect(),
        );
      }
      // (an empty `[short]` writes an empty entry: latex.ltx `\@sect`)
      let empty_short = toctitle_arg.is_some() && short.is_none();
      let mut toctitle_tokens = toctitle_tokens.unlist();
      complete_list_copy(&mut toctitle_tokens, || Ok(!empty_short))?;
      let toctitle_tokens = Tokens::new(toctitle_tokens);
      let invoked_toctitle = Invocation!(T_CS!("\\lx@format@toctitle@@"),
          vec![stype_clean_tokens, toctitle_tokens]);
      let xtoctitle = picture_text::digest_title(invoked_toctitle)?;

      // The title's `\unskip` (above) is the heading's: a toc copy differing only by that last space is the title.
      if xtoctitle.to_string().trim_end() != xtitle.to_string().trim_end() {
        props.insert("toctitle", xtoctitle.into());
      }
      props.insert("title", xtitle.into());

      Ok(props)
    },
    after_digest => sub[whatsit] { after_heading_hook(whatsit)?; }
  );

  // No tags, at all? Consider...
  DefConstructor!("\\@@unnumbered@section{} Undigested OptionalUndigested Undigested",
  sub[document, args, props] {
      let stype = args[0].as_ref().unwrap();
      let inlist = args[1].as_ref().unwrap();
      // If backmatter, find insertion point as if inserting the backmatter element type
      if let Some(asif) = props.get("backmatterelement") {
        let target = backmatter_insertion_target(
          document, &asif.to_string(),
          &section_element_for_type_maybe(&type_name(stype))
            .unwrap_or_else(|| "ltx:section".into()));
        let point = document.find_insertion_point(&target, None)?;
        document.set_node(&point);
      }
      let id = prop_string!(props, "id");
      // Mirror the same schema sanitization as \@@numbered@section above.
      // Cluster A: strip trailing CS (e.g. \par) from stype.
      let stype_str = type_name(stype);
      let mut tagname = section_element_for_type(&stype_str, false);
      let mut attrs = string_map!(
          "xml:id" => clean_id(&id),
          "inlist"  => inlist.to_string()
        );
      // An appendix unit in a float body or a list item's block, as in `\@@numbered@section` (a `\section*` after
      // `\appendix` in a figure: 2605.02378, 2605.25534).
      if tagname == "ltx:appendix"
        && (props.get("in_float_body").is_some()
          || document::sectioning_unit_lands_in_a_block(document.get_node()))
      {
        tagname = "ltx:section".into();
        attrs.insert("class".to_string(), "ltx_appendix".to_string());
      }
      let section = document.open_element(&tagname, Some(attrs), None)?;
      let title = prop_digested!(props, "title");
      document.insert_element("ltx:title", title, None)?;

      let toctitle = prop_digested!(props, "toctitle");
      if !toctitle.is_empty() {
        document.insert_element("ltx:toctitle", toctitle, None)?;
      }
      precede_heading_with_its_pagebreaks(&section)?;
    },
    properties => sub[args] {
      use DigestedData::*;
      // The document body begins (`seal_digested_frontmatter`), as for a numbered unit.
      seal_digested_frontmatter();
      let stype = args[0].as_ref().unwrap();
      // let inlist = args[1].as_ref().unwrap();
      let toctitle_arg = args[2].as_ref();
      let title = args[3].as_ref().unwrap();
      maybe_peek_label()?;
      // Cluster A sanitization (see \@@numbered@section).
      let stype_str = type_name(stype);
      let mut props = RefStepID!(&stype_str)?;
      // Digested in a float body, as for a numbered unit.
      if lookup_bool("lx@in@float") {
        props.insert("in_float_body", Stored::Bool(true));
      }
      // For appendix, look up the backmatter element mapping
      if stype_str == "appendix"
        && let Some(bme) = lookup_mapping("BACKMATTER_ELEMENT", &s!("ltx:{stype_str}")) {
          props.insert("backmatterelement", bme);
        }
      let title_digested = if let Postponed(tokens) = title.data() {
        // TODO: is .clone() on the tokens before they are unlisted a sign that
        // the DigestedData::Postponed variant isn't ideal?
        // should we be draining it? Or is there a better conceptual organization?
        // In the class's title font, as a numbered unit's (`\lx@format@title@@`): Perl
        // latex_constructs.pool.ltxml:666-670 (IEEEtran's small-caps `\section*{Acknowledgment}`, sectsty's
        // `\allsectionsfont`; witnesses 2605.04767, 2605.05014, 2605.13768). Guard
        // `perfect_kernel_batch78a::unnumbered_section_takes_the_title_font`.
        // A titlesec format sets a numberless title whole, without the label (`\lx@format@title@numberless@@`,
        // titlesec_sty.rs): its before-code and after-code (tufte-common.def:1613-1619's `\begin{fullwidth}` …).
        let format = Invocation!(T_CS!("\\lx@format@title@numberless@@"),
          vec![Tokens::new(Explode!(&stype_str)), tokens.clone()]);
        picture_text::digest_title(Tokens!(T_CS!("\\lx@hidden@bgroup"), format, T_CS!("\\lx@hidden@egroup")))?
      } else {
        title.clone()
      };
      props.insert("title", title_digested.into());

      if let Some(toctitle) = toctitle_arg
        && let Postponed(toctokens) = toctitle.data()
          && !toctokens.is_empty() {
            let font = Invocation!(T_CS!("\\lx@format@toctitle@font@@"), vec![Tokens::new(Explode!(&stype_str))]);
            // (a starred heading writes none: latex.ltx `\@ssect`)
            let mut toctokens = toctokens.clone().unlist();
            let listed = args[1].as_ref().is_some_and(|list| !list.to_string().is_empty());
            complete_list_copy(&mut toctokens, || Ok(listed))?;
            let toctitle_digested = picture_text::digest_title(
              Tokens!(T_CS!("\\lx@hidden@bgroup"), font,
                T_BEGIN!(), toctokens, T_END!(), T_CS!("\\lx@hidden@egroup")))?;
            props.insert("toctitle", toctitle_digested.into());
          }
      Ok(props)
    },
    after_digest => sub[whatsit] { after_heading_hook(whatsit)?; }
  );

  //----------------------------------------------------------------------
  // The following macros provide a few layers of customization
  // in particular for supporting localization for different languages.
  //----------------------------------------------------------------------
  // \lx@format@title@@{type}{title} — implemented in base_utilities.rs
  // \lx@format@toctitle@@{type}{toctitle} — implemented in base_utilities.rs
  // \lx@@compose@title{}{} — implemented in base_utilities.rs
  // \lx@tag[][ ]{}{} — implemented in base_utilities.rs
  //
  // \@@section{type}{id}{refnum}{formattedrefnum}{toctitle}{title}

  // DefConstructor!(
  //   "\\@@section{}{}{}{}{}{}",
  //   replacement!(document, args, props, inner{
  //     unpack!(args => stype, id, refnum_arg, frefnum_arg, toctitle, title);
  //     let refnum = refnum_arg.to_string();
  //     let mut frefnum = frefnum_arg.to_string();
  //     if frefnum == refnum {
  //       frefnum = String::new();
  //     }

  //     let clean_id = id; // TODO: CleanID($id);
  //     let has_toctitle =
  //       !toctitle.to_string().is_empty() && (toctitle.to_string() != title.to_string());
  //     document.open_element(
  //       &s!("ltx:{}", stype.to_string()),
  //       Some(string_map!("xml:id" => clean_id, "refnum" => refnum, "frefnum" => frefnum)),
  //       None,
  //       inner_state::
  //     )?;
  //     document.insert_element("ltx:title", vec![title], None, inner_state::?;
  //     if has_toctitle {
  //       document.insert_element("ltx:toctitle", vec![toctitle], None, inner_state::?;
  //     }
  //   }),
  //   state
  // );

  // Not sure if this is best, but if no explicit \section'ing...
  //### Tag('ltx:section',autoOpen=>1);

  //======================================================================
  // C.4.2 The Appendix
  //======================================================================
  // Handled in article,report or book.
  // \appendixname / \appendixesname / \@@appendix all live in
  // `latex_constructs_rust_only.rs` section 8 / 7a (Perl
  // `latex_base.pool.ltxml` L287 + sandbox-derived helpers).

  //======================================================================
  // C.4.3 Table of Contents
  //======================================================================
  // Insert stubs that will be filled in during post processing.
  // \contentsname lives in `latex_constructs_rust_only.rs` section 8.
  // Real latex.ltx defines `\tableofcontents` (and the \listof* pair) as
  // MACROS; packages patch them (`\appto{\tableofcontents}{\bigskip}`,
  // algxpar-doc via packdoc). Both engines historically bound the
  // constructor to the user name directly, so etoolbox's `\expandonce`
  // (= expand once) got the UNEXPANDABLE constructor token back and built
  // a self-recursive def ("expands into itself", TOC lost; Perl shares).
  // Layer: user name = macro delegating to the internal constructor, so
  // one-step expansion yields a patchable body — the real kernel shape.
  // The body also carries the kernel's `\@starttoc{toc}` (book.cls/article.cls
  // `\tableofcontents`, likewise `{lof}`/`{lot}`) as the argument of
  // `\lx@kernel@listbody`, which discards it: classes patch that call
  // (exam-zh.cls:272 `\patchcmd{\tableofcontents}{\@starttoc{toc}}{…}{}{\fail}`,
  // whose failure branch runs an undefined `\fail`; TeX Live class census
  // 2026-09-24), but running it would add a second, untitled list (sect08.rs `\@starttoc`) and read a stale
  // `\jobname.toc` from disk. The TOC element is built in post-processing.
  // The three begin as the heading they are in article.cls, report.cls and amsart.cls (`\section*{\contentsname…}`,
  // `\chapter*` in book.cls): a paragraph ends, and the sectioning hooks run (`\lx@startsection@hook`, sect04.rs
  // `\@@unnumbered@section`), so a TOC after an unclosed `\abstract` or `\abstract{…` ends it as a `\section` does
  // (sect05.rs `\abstract`; 2007.03709, 2202.05904, 2512.04732, hep-lat9910044). OXIDIZED_DESIGN_DIVERGENCES #753.
  // The heading is in `\lx@kernel@<name>`, `\protected` as the `\section*` it stands for is robust, and the user
  // name's first token: an `\edef` that expands the user name meets that one token and stops, as before.
  // tocbasic.sty:1175-1179's `\edef\@tempa{\noexpand\newcommand*\csname listof\tb@nt@types\endcsname{…}}` (KOMA's
  // `\DeclareNewTOC{lof}`, scrbook.cls:7341) expands `\listoffigures` there: with a second token the `\newcommand`
  // named the first, and its body group was typeset in the preamble, a starred chapter
  // (`perfect_kernel_batchint23::scrbook_front_matter_chapters_are_unnumbered`).
  // `\lx@kernel@listof{<ext>}{<title>}`: the list of `<ext>` headed `<title>` (untitled when empty), for the kernel's
  // three, a raw `\@starttoc` (sect08.rs; untitled, titled by the AMS classes' second argument) and a binding whose class
  // runs `\@starttoc` (memoir_cls.rs `\newlistof`), the title in a group of its own
  // (`perfect_kernel_batch65a::contents_name_font_stays_in_the_toc_title`). The names: `latex_constructs_rust_only.rs` §8.
  RawTeX!(r"\long\def\lx@kernel@listbody#1{}");
  RawTeX!(r"\protected\long\def\lx@kernel@listof#1#2{\par\@startsection@hook\lx@startsection@hook
    \if\relax\detokenize{#2}\relax\lx@kernel@listof@element{#1}\else\lx@kernel@listof@element[{{#2}}]{#1}\fi}");
  RawTeX!(r"\protected\def\lx@kernel@tableofcontents{\lx@kernel@listof{toc}{\contentsname}}");
  RawTeX!(r"\protected\def\lx@kernel@listoffigures{\lx@kernel@listof{lof}{\listfigurename}}");
  RawTeX!(r"\protected\def\lx@kernel@listoftables{\lx@kernel@listof{lot}{\listtablename}}");
  DefMacro!("\\tableofcontents", "\\lx@kernel@tableofcontents\\lx@kernel@listbody{\\@starttoc{toc}}");
  DefMacro!("\\listoffigures", "\\lx@kernel@listoffigures\\lx@kernel@listbody{\\@starttoc{lof}}");
  DefMacro!("\\listoftables", "\\lx@kernel@listoftables\\lx@kernel@listbody{\\@starttoc{lot}}");
  // Perl latex_constructs.pool.ltxml:725-743 "<ltx:TOC lists='toc' scope='global' select='#select'><ltx:title>#name
  // </ltx:title></ltx:TOC>" (no `select` for lof/lot), placed by `insert_toc` (a TOC inside an abstract goes after it);
  // untitled without `[<title>]` (tocbibind_sty.rs `\tocfile` under a numbered heading). `<ext>` is a name, read
  // `Undigested`: typeset under a Greek font it read "τος" (0712.0401). It is expanded, as `\@starttoc`'s
  // `\jobname.#1` is (float.sty:132 `\@starttoc{\@nameuse{ext@#1}}`); an empty name lists nothing.
  DefConstructor!("\\lx@kernel@listof@element[] Undigested", sub[document, args, props] {
      let lists = prop_string!(props, "lists");
      if lists.is_empty() {
        return Ok(());
      }
      let title = args[0].as_ref().map(|title| vec![title]);
      insert_toc(document, &lists, Some(prop_string!(props, "select")), title)?;
    },
    // (no internal name in a `tex=`: `$x\hbox{\tableofcontents}$`)
    reversion => "",
    properties => sub[args] {
      let lists = match args[1].as_ref() {
        Some(ext) => match ext.raw_tokens() {
          Some(tokens) => do_expand(tokens.clone())?.to_string(),
          None => ext.to_string(),
        },
        None => String::new(),
      };
      let select = if lists == "toc" { toc_select()? } else { String::new() };
      Ok(stored_map!("lists" => lists, "select" => select))
    }
  );

  // arXiv-fork (23771504 + 085c9fb6): abstract and acknowledgements carry
  // `inlist="toc"` + a generated xml:id so the navigation TOC (Post::Scan +
  // CrossRef gen_toc) can list them. The user-visible `\tableofcontents`
  // select list above is deliberately EXEMPT (the fork reverted that half).
  Tag!("ltx:abstract", after_open => sub[document, node] {
    document.set_attribute(node, "inlist", "toc")?;
    document.generate_id(node, "abstract")?;
  });

  // \listfigurename / \listtablename live in `latex_constructs_rust_only.rs` section 8.

  // The three under names of their own, for a binding that interprets a package raw and puts them back (tocloft_sty.rs:
  // tocloft's own run `\@starttoc` under a styled heading, an untitled list; 1811.09408).
  Let!("\\lx@tableofcontents", "\\tableofcontents");
  Let!("\\lx@listoffigures", "\\listoffigures");
  Let!("\\lx@listoftables", "\\listoftables");

  def_primitive_noop("\\numberline{}{}")?;
  def_primitive_noop("\\addtocontents{}{}")?;

  // The title (#3) is `Undigested`: TeX's `\addcontentsline` (latex.ltx
  // L17351-17363) hands #3 to `\protected@write`, where `\protect` is
  // `\@unexpandable@protect` and the text is written to the .toc, NEVER
  // typeset. Perl digests it (latex_constructs.pool.ltxml L749 `{}{}{}`) and
  // discards the result — dead work that hangs on LaTeX's write-only
  // self-`\protect` idiom `\def\appfmt#1{\protect\appfmt{#1}}`
  // (nlctuserguide.sty L1553 `\@loe@disable@cmds`): `\protect`=`\relax`
  // under digestion, so the macro re-expands to itself forever. Witness
  // glossaries-user (Fatal:Timeout:Recursion / TokenLimit, reached once the
  // raw KOMA `\numberline` became 1-arg and stopped swallowing the title).
  // Perl hangs on the 8-line repro. KNOWN_PERL_ERRORS #120; guard
  // `perfect_kernel_batch53::addcontentsline_title_is_not_digested`.
  // The file extension and the unit type (#1, #2) are only written too (`\@writefile{#1}` and
  // `\contentsline{#2}`), so they are read as names, not digested: a template's leftover
  // `\addcontentsline{file}{sec_unit}{entry}` raised "Script _ can only appear in math mode" where
  // pdflatex is silent (1204.2781, 2402.17181; Perl digests both, KNOWN_PERL_ERRORS #986).
  DefConstructor!("\\addcontentsline Semiverbatim Semiverbatim Undigested", sub[document,args] {
      if let [inlist,_vtype,_title @ ..] = args.as_slice() {
        // Note that the node can be inlist $inlist.
        // Could conceivably want to add $title as toctitle???
        if let Some(savenode) = document.float_to_label() {
          // DG: The Document+Node mutability API is strange
          //     w.r.t the original Perl ergonomics.
          // if we use `.get_node_mut()` we can no longer `doc.set_attribute(node)`,
          // as it induces TWO simultaneous mutable pointers into document.
          // cloning Node is now cheap enough (as the Node data lives in C's libxml)
          // but it's not yet an idiomatic Rust interface. Something to ponder...
          let mut node  = document.get_node().clone();
          let inlist_str = inlist.as_ref().map(|v|v.to_string()).unwrap_or_default();
          // A list the node is already in is not added again (Perl latex_constructs.pool.ltxml:755-757 appends it
          // regardless): amsart's `\@tocwriteb` (ams_support_sty.rs), which a paper's own sectioning calls, adds
          // `toc` to a section the kernel already put in the contents, which read `inlist="toc toc"` (2004.14791).
          let inlist_v = match node.get_attribute("inlist") {
            Some(lists) if lists.split_whitespace().any(|list| list == inlist_str) => lists,
            Some(lists) if !lists.is_empty() => s!("{lists} {inlist_str}"),
            _ => inlist_str,
          };
          document.set_attribute(&mut node, "inlist", &inlist_v)?;
          document.set_node(&savenode);
        }
      }
    }
  );
  // The kernel's own under a private name, for hyperref, which defines the command anew when it loads (hyperref_sty.rs).
  Let!("\\lx@addcontentsline", "\\addcontentsline");

  //======================================================================
  // C.4.4 Style registers
  //======================================================================
  NewCounter!("tocdepth");

  Ok(())
}

/// A page break digested INSIDE a section heading — titlesec's `\titleformat{…}
/// {\clearpage…}` runs its format while the title is built — floats out of
/// `<ltx:title>` and lands between the title and the `<ltx:toctitle>`, where the
/// section model has no room for it (bmstu-iu8/bmstu-example,
/// IU8-02-construction.sty:26-27: `element "toctitle" not allowed here`; SHARED,
/// Perl places it identically). In TeX the break comes BEFORE the heading, so each
/// `<ltx:pagination>` among the section's leading heading elements is moved in front
/// of the section when its parent admits it, else after the headings. Content-free:
/// nothing visible moves. OXIDIZED_DESIGN #264. Guard `perfect_kernel_batch56::pagebreak_in_a_title_format_precedes_the_section`.
fn precede_heading_with_its_pagebreaks(section: &Node) -> Result<()> {
  use latexml_core::document::{can_contain_qsym, get_node_qname};
  let heading = |q: SymStr| {
    q == pin_static("ltx:tags") || q == pin_static("ltx:title") || q == pin_static("ltx:toctitle")
  };
  let pagination = pin_static("ltx:pagination");
  let kids: Vec<Node> = section
    .get_child_nodes()
    .into_iter()
    .filter(|c| c.get_type() == Some(NodeType::ElementNode))
    .collect();
  // The leading run of headings and page breaks; only breaks BEFORE the last heading move.
  let run = kids
    .iter()
    .take_while(|k| {
      let q = get_node_qname(k);
      heading(q) || q == pagination
    })
    .count();
  let Some(last_heading) = kids[..run].iter().rposition(|k| heading(get_node_qname(k))) else {
    return Ok(());
  };
  let breaks: Vec<Node> = kids[..last_heading]
    .iter()
    .filter(|k| get_node_qname(k) == pagination)
    .cloned()
    .collect();
  if breaks.is_empty() {
    return Ok(());
  }
  let parent_admits = section
    .get_parent()
    .is_some_and(|p| can_contain_qsym(get_node_qname(&p), pagination));
  let mut anchor = kids[last_heading].clone();
  for mut b in breaks {
    b.unlink();
    if parent_admits {
      let mut s = section.clone();
      s.add_prev_sibling(&mut b)?;
    } else {
      anchor.add_next_sibling(&mut b)?;
      anchor = b;
    }
  }
  Ok(())
}

/// latex.ltx's chapter heads (`\@makechapterhead`) and a class's own (svmult.cls:620-649 `\processchapauthor`,
/// `\processmotto`) set material of the unit after its title. A binding that has some defines
/// `\lx@startsection@afterhook{<type>}{<inlist>}` — `<inlist>` empty for a starred heading, whose class head may set less
/// (svmult's `\@makeschapterhead` only the motto, :649) — and the heading puts it back to be read right after itself,
/// inside the new unit (0911.4644 `\motto`, 1010.1304 `\chapauthor`). Undefined in the kernel, so no heading reads
/// anything more.
fn after_heading_hook(whatsit: &mut Whatsit) -> Result<()> {
  if has_meaning(&T_CS!("\\lx@startsection@afterhook"))
    && let Some(stype) = whatsit.get_arg(1)
  {
    let inlist = whatsit
      .get_arg(2)
      .map(|inlist| inlist.revert().map(|t| t.to_string()).unwrap_or_default())
      .unwrap_or_default();
    let mut tokens = vec![T_CS!("\\lx@startsection@afterhook"), T_BEGIN!()];
    tokens.extend(Explode!(type_name(stype)));
    tokens.push(T_END!());
    tokens.push(T_BEGIN!());
    tokens.extend(Explode!(inlist.trim()));
    tokens.push(T_END!());
    unread(Tokens::new(tokens));
  }
  Ok(())
}

/// The `select` of a table of contents: the sectional units down to `tocdepth`, then the appendix, index and
/// bibliography. Perl latex_constructs.pool.ltxml L727-733: `$td = tocdepth+1`, clamp to the last section-type index,
/// then take `s[0 .. $td]`. Perl's `0 .. $td` is an EMPTY range when `$td < 0`, so `\setcounter{tocdepth}{-1}` (parts
/// only) yields `[part]` and `{-2}` or lower yields `select=''`, which [`insert_toc`] drops: the ToC lists everything,
/// where TeX's is empty. Computed in SIGNED space: `tocdepth` is a signed counter, so the old `value_of() as usize`
/// wrapped on negatives — a debug overflow panic.
pub fn toc_select() -> Result<String> {
  let units = toc_select_levels(-1, CounterValue!("tocdepth").value_of());
  Ok(toc_select_with_units(units, true))
}

/// The sectional units of levels `start` to `depth` (part -1 to subparagraph 5, latex.ltx's `\l@<unit>` levels), for a
/// table that starts below the top (titletoc's `\printcontents` start level, titletoc_sty.rs).
pub fn toc_select_levels(start: i64, depth: i64) -> Vec<&'static str> {
  let s = [
    "ltx:part",
    "ltx:chapter",
    "ltx:section",
    "ltx:subsection",
    "ltx:subsubsection",
    "ltx:paragraph",
    "ltx:subparagraph",
  ];
  let td = (depth + 1).min((s.len() - 1) as i64);
  let take = usize::try_from(td + 1).unwrap_or(0);
  let skip = usize::try_from(start + 1).unwrap_or(0);
  s.into_iter().take(take).skip(skip).collect()
}

/// `units`, then the appendix, index and bibliography when `backmatter` and `units` is not empty, joined as `select`.
pub fn toc_select_with_units(mut units: Vec<&'static str>, backmatter: bool) -> String {
  if backmatter && !units.is_empty() {
    units.extend(["ltx:appendix", "ltx:index", "ltx:bibliography"]);
  }
  units.join(" | ")
}

/// A `\chapter` call TeX would refuse, read as LaTeXML's chapter (OXIDIZED_DESIGN #734, the OD #721 precedent: a TeX
/// error whose recovery keeps the author's content is a Warning): one Warning per document (`category`, `message`
/// saying what TeX does there), a chapter counter of its own where the class made none (report.cls.ltxml's, without its
/// reset of the sections: the class's own numbering stands; Perl's kernel `\chapter` in an article raises
/// `undefined:\thechapter`, KNOWN_PERL_ERRORS #962), then `\lx@kernel@chapter`. The chapterless class's stand-in
/// (`\lx@chapterless@chapter`) and jmlr's article `\chapter` (jmlr.cls:743-745 `\artchapter`'s ClassError) read it.
/// That counter is the stand-in's, marked so (`\chapter:stand@in@counter`): it is no chapter counter of the class's
/// for [`has_chapter_counter`](super::has_chapter_counter), so an `\appendix` after it is lettered as the class
/// letters it — jmlr's `\artappendix` (jmlr.cls:720-729) "Appendix A", not "Appendix 1.A" — and every binding that
/// reuses this helper is covered.
pub fn kernel_chapter_with_warning(category: &str, message: &str) -> Result<Tokens> {
  if !lookup_bool("\\chapter:fallback@warned") {
    assign_value("\\chapter:fallback@warned", true, Some(Scope::Global));
    Warn!(category, "\\chapter", message);
  }
  if lookup_definition(&T_CS!("\\c@chapter"))?.is_none() {
    NewCounter!("chapter", "document", idprefix => "Ch");
    assign_value("\\chapter:stand@in@counter", true, Some(Scope::Global));
  }
  Ok(Tokens!(T_CS!("\\lx@kernel@chapter")))
}

/// The end of a binding's acknowledgements environment (`\endacks`, `\endacknowledgements`, …; Perl's
/// `"</ltx:acknowledgements>"`): closes the open `ltx:acknowledgements`. When a sectional unit, a bibliography or a float
/// closed it already (the element auto-closes; pdflatex prints the environment whole), the end passes and a Warning
/// names the element that follows it: a `\section*` in `{acks}` (2402.11895), a `\bibliography` in aa's
/// `{acknowledgements}` (0709.0411). OXIDIZED_DESIGN_DIVERGENCES #1275. With none in the document, the begin opened
/// none — a class redefined it (openjournal.cls:716-717 over revtex4-1) — and the end passes silently, as revtex's `\par`
/// (revtex4-2.cls:6586-6588); Perl errs (KNOWN_PERL_ERRORS 1491): 2605.05203, 2605.14065, 2606.04578, 2606.06270,
/// 2606.17270.
pub fn end_acknowledgements(document: &mut Document, env: &str) -> Result<()> {
  let current = document.get_node().clone();
  if document
    .findnode("ancestor-or-self::ltx:acknowledgements", Some(&current))
    .is_none()
  {
    let Some(acks) = document.findnode("(//ltx:acknowledgements)[last()]", None) else {
      return Ok(());
    };
    let after = document
      .findnode("following::*[1]", Some(&acks))
      .map_or_else(|| current.get_name(), |n| n.get_name());
    Warn!(
      "malformed",
      "ltx:acknowledgements",
      s!(
        "\\end{{{env}}}: <ltx:{after}> closed the acknowledgements before their end; it and what follows stand after them"
      )
    );
    return Ok(());
  }
  document.close_element("ltx:acknowledgements")?;
  Ok(())
}

/// The kernel's `\tableofcontents`/`\listoffigures`/`\listoftables` element, `<ltx:TOC lists=… scope='global'
/// [select=…]><ltx:title>name</ltx:title></ltx:TOC>` (Perl latex_constructs.pool.ltxml:725-743). Inside a frontmatter
/// container, whose model refuses it (`ltx:abstract`, Block.model), it goes to the nearest open ancestor that admits
/// it, after the container, and what follows stays in the container (`Document::float_out_of_frontmatter`, Perl's
/// `floatToElement`): pdflatex prints it inside the abstract's quotation, where the schema has no place for it — a
/// LyX abstract that ends with `\tableofcontents{}` (1011.3976, 1310.0349, 1509.04736), one with it mid-abstract
/// (1602.08755). OXIDIZED_DESIGN_DIVERGENCES #753.
pub fn insert_toc(
  document: &mut Document,
  lists: &str,
  select: Option<String>,
  title: Option<Vec<&Digested>>,
) -> Result<()> {
  let save = document.float_out_of_frontmatter("ltx:TOC")?;
  let mut attrs = string_map!("lists" => lists.to_string(), "scope" => "global".to_string());
  if let Some(select) = select.filter(|s| !s.is_empty()) {
    attrs.insert("select".to_string(), select);
  }
  document.open_element("ltx:TOC", Some(attrs), None)?;
  if let Some(title) = title {
    document.insert_element("ltx:title", title, None)?;
  }
  document.close_element("ltx:TOC")?;
  if let Some(save) = save {
    document.set_node(&save);
  }
  Ok(())
}

/// Whether `\if@mainmatter` holds; so it does in a class without the flag.
fn in_main_matter() -> bool { !x_equals(&T_CS!("\\if@mainmatter"), &T_CS!("\\iffalse")) }

/// Whether a chapter has a number in the main matter only: a `\@chapter` that tests `\if@mainmatter` (book.cls:355-366)
/// says so, one that steps the counter untested does not (report.cls; 1501.00202, 1812.04149, astro-ph0110361), and
/// LaTeXML's own, or one wrapped around it, does as the class's binding says (book_cls.rs).
fn chapters_wait_for_main_matter() -> bool {
  let worker = |name: &str| body_mentions(&T_CS!("\\@chapter"), name);
  let steps = worker("\\refstepcounter") || worker("\\stepcounter");
  worker("\\if@mainmatter") || (!steps && lookup_bool("chapters_wait_for_main_matter"))
}

/// The level a `\@startsection` call states, read as the TeX number it is.
pub(super) fn section_level(level_arg: &Tokens) -> i64 {
  let level = level_arg.to_string();
  match level.trim().parse::<i64>() {
    Ok(n) => n,
    Err(_) if level.trim().is_empty() => 0,
    Err(_) => Mouth::new("", None)
      .and_then(|mouth| {
        let level_tokens = level_arg.clone();
        reading_from_mouth(mouth, move || {
          unread(level_tokens);
          read_number()
        })
      })
      .map(|n| n.value_of())
      .unwrap_or(0),
  }
}
