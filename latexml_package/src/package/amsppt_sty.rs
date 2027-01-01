//! amsppt.sty — AMSTeX plain TeX compatibility
//! Perl: amsppt.sty.ltxml — 500 lines
//! Document class for AMSTeX-style plain TeX documents.
//! Provides frontmatter, theorem environments, bibliography.
use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // amsppt.sty:12-16, :54-62 with Perl's version (amsppt.sty.ltxml:29-32): the loader re-runs a binding on `\input`, so
  // a loaded amsppt (`\csname amsppt.sty\endcsname`, :1271) ends here, keeping the document's definitions (math0606311).
  RawTeX!(r"\def\filename{amsppt.sty}\def\fileversion{2.1h}\def\filedate{1997/02/02}
\expandafter\ifx\csname amsppt.sty\endcsname\endinput
  \expandafter\def\csname amsppt.sty\endcsname{2.1h (1997/02/02)}\fi
\xdef\fileversiontest{\fileversion\space(\filedate)}");
  if x_equals(&T_CS!("\\amsppt.sty"), &T_CS!("\\fileversiontest")) {
    Info!("ignore", "amsppt.sty", "[already loaded]");
    return Ok(());
  }
  RawTeX!(r"\expandafter\ifx\csname\filename\endcsname\relax\else\errmessage{Discrepancy in `\filename' file versions:
  version \csname\filename\endcsname\space already loaded, trying now to load version \fileversiontest}\fi");
  // amsppt loads the AmSTeX pool — Perl L27.
  // The `\documentstyle{amsppt}` path in tex_job.rs already takes care
  // of LoadPool('AmSTeX'). The `\input amsppt.sty` direct-load path
  // does NOT — papers like arXiv:hep-th9312119 start with `\input
  // amsppt.sty` and hit undefined `\document`, `\newline`, `\flushpar`
  // etc. that the AmSTeX pool would have provided. Load the pool
  // explicitly here so both entry paths produce the same definition
  // set.
  if !lookup_bool("AmSTeX.pool_loaded") {
    let _ = input_definitions("AmSTeX", InputDefinitionOptions {
      extension: Some(Cow::Borrowed("pool")),
      ..InputDefinitionOptions::default()
    });
  }
  // amsppt.sty is an AMS-TeX style (it uses amstex.tex's macros throughout): an `\input amsppt.sty` or
  // `\documentstyle{amsppt}` document is an AMS-TeX one (amstex.rs `enter_amstex_format`: plain's `\+`), also without
  // `\input amstex`; a LaTeX document loading it as a package (`\usepackage{amsppt}`, `\documentstyle[amsppt]{article}`,
  // which name it in `\@currname`/`\@currext` while it loads, latex.ltx `\@onefilewithoptions`) stays a LaTeX one.
  let package_load = |cs: &str| -> Result<String> {
    Ok(if IsDefined!(&T_CS!(cs)) { do_expand(T_CS!(cs))?.to_string() } else { String::new() })
  };
  let is_package = package_load("\\@currname")? == "amsppt" && package_load("\\@currext")? == "sty";
  if !is_package {
    latexml_engine::amstex::enter_amstex_format()?;
    // The amsthm trigger is no AMS-TeX command: label.def tests `\theoremstyle` before it makes its own (0902.2281).
    if latexml_engine::tex::unfired_autoload_package(&T_CS!("\\theoremstyle")).is_some() {
      assign_meaning(&T_CS!("\\theoremstyle"), Stored::None, Some(Scope::Global));
    }
    // The pool's `\diagram` only stands in for a macro file's: a document may name its own so (math0312174).
    AssignValue!("\\diagram:locked" => false, Some(Scope::Global));
    // Nor are LaTeX's sectioning commands: a document's own are its own (label.def's `\newhead\section`, whose
    // `\theorem[\subsection{…}]` heads a theorem: math0102077), unless a LaTeX class is loaded.
    let class = lookup_string("lx@document@class");
    if class.is_empty() || class.starts_with("amsppt") {
      for cs in ["\\section", "\\subsection", "\\subsubsection", "\\paragraph", "\\appendix"] {
        AssignValue!(&s!("{cs}:locked") => false, Some(Scope::Global));
      }
    }
  }
  // AmSTeX pool is partially ported (~30%); residual undefined-CS
  // errors on amsppt papers (\text, \proof, \theorem env, \endmatrix,
  // \foldedtext, \eightbf, \AmSTeX, \DN@, \frills@, etc — see
  // LaTeXML/lib/LaTeXML/Engine/AmSTeX.pool.ltxml) trace to the
  // missing pool. Tested RequirePackage("amsmath") — covers \text but
  // exposes more AmS-TeX-specific CSes on math0111087 (54 undef →
  // worse-looking in absolute count). Proper fix is a real port of
  // AmSTeX.pool.ltxml; quick amsmath shim deferred.

  // Frontmatter — Perl L32-80. Original (pre-LaTeX) AMSPPT syntax uses
  // `\title Foo \endtitle` (tokens terminated by `\endtitle`, not a
  // `{…}` group). Prior Rust stubbed these as naked DefMacro expanding
  // to `\@add@frontmatter{ltx:X}`, which only works when the user writes
  // `\title{Foo}` (LaTeX-ish form). Switch to the `Until:\endX` delimiter
  // form the Perl port uses, with the `\endX` `Let`-ed to `\relax`.
  def_macro_noop("\\makeheadline")?;
  def_macro_noop("\\makefootline")?;

  // LaTeX2e typesetting commands users sometimes mix into AmS-TeX
  // sources (the AmSTeX.pool path doesn't load latex_constructs). Stub
  // as no-ops — vertical/horizontal spacing and font-size selection
  // have no XML meaning. Perl LaTeXML Fatals on these undefined CSes;
  // we emit a clean document by absorbing the argument (where one
  // exists) or treating the CS as a benign no-op.
  // Witnesses (stage-4 of 100k warning corpus):
  //   arXiv:funct-an9211012/13 — \\vspace{1\\jot} inside aligned equations
  //   arXiv:funct-an9312004    — \\scriptsize font-size
  DefMacro!("\\vspace OptionalMatch:* {}", None);
  DefMacro!("\\hspace OptionalMatch:* {}", None);
  // LaTeX2e font-size and font-family CSes (no-op in AMSTeX mode).
  for sz in ["\\tiny", "\\scriptsize", "\\footnotesize", "\\small",
             "\\normalsize", "\\large", "\\Large", "\\LARGE",
             "\\huge", "\\Huge",
             // Font-family selectors (NFSS; absent in AmSTeX)
             "\\normalfont", "\\rmfamily", "\\sffamily", "\\ttfamily",
             "\\mdseries", "\\bfseries", "\\upshape", "\\itshape",
             "\\slshape", "\\scshape"] {
    if !has_meaning(&T_CS!(sz)) {
      def_macro(T_CS!(sz), None, None, None)?;
    }
  }
  // Specific front matter commands (Perl PR #2767; amsppt.sty:298-414, which amstex.tex leaves undefined)
  // A document's own copy of amsppt's setters (:309-412, :506) gives way to ours: math9903009, math9903027,
  // math9903039, math0603463, math9806037, math9903192. A primitive, as label.def puts `\topmatter`'s expansion in an
  // `\edef` of its own (0907.1809).
  DefMacro!("\\topmatter", "\\lx@amsppt@topmatter");
  DefPrimitive!("\\lx@amsppt@topmatter", { take_back_topmatter()?; });
  DefMacro!("\\title Until:\\endtitle", "\\lx@add@title{#1}");
  Let!("\\endtitle", "\\relax");
  // amsppt.sty:322-326 `\author#1\endauthor` sets ONE centred box: a paper's authors are one name list there
  // (`\author Nobuo Hara and Kei-ichi Watanabe\endauthor`, math0002054; `S.Yu.Orevkov, V.M.Kharlamov`, math0002213;
  // `D. Tamarkin and\n B. L. Tsygan`, math0002116), which Perl adds as one creator (amsppt.sty.ltxml:57) and the
  // `merged_creators` check flagged. The block is parsed as a per-author class's `\author` is (amsart's,
  // ams_support_sty.rs `\lx@ams@author`): `\lx@add@authors@append`, one creator a name, split only where the line
  // reads as names. The names a block made are counted for the contacts after it (below). OXIDIZED_DESIGN #624; guard
  // `perfect_kernel_batch68r::amsppt_author_list_is_one_creator_a_name`.
  // (a list written in braces, `\author{Huai-Dong Cao \footnotemark and Lei Ni\footnotemark }` before a line end, is the
  // same list: the group only bounds the box's fonts — math0211283, math0301047, math0408166)
  DefMacro!("\\author Until:\\endauthor", sub[(names)] {
    let mut names: Vec<Token> = names.unlist();
    while names.last().is_some_and(|t| t.get_catcode() == Catcode::SPACE) {
      names.pop();
    }
    let start = names.iter().position(|t| t.get_catcode() != Catcode::SPACE).unwrap_or(names.len());
    let names: Vec<Token> = if names.get(start).is_some_and(|t| t.get_catcode() == Catcode::BEGIN)
      && names.last().is_some_and(|t| t.get_catcode() == Catcode::END)
      && {
        // the group that opens the list closes it
        let mut depth = 0usize;
        names[start..].iter().position(|t| {
          match t.get_catcode() {
            Catcode::BEGIN => depth += 1,
            Catcode::END => depth = depth.saturating_sub(1),
            _ => {},
          }
          depth == 0
        }) == Some(names.len() - 1 - start)
      } {
      names[start + 1..names.len() - 1].to_vec()
    } else {
      names
    };
    // A byline's "by" before the names (`\author by Arkadiusz P\l{}oski \endauthor`, alg-geom9305006) is the list's text,
    // which TeX prints, and no name: the first creator's `before`, as the separators after it are the others'.
    let lead = names.iter().position(|t| t.get_catcode() != Catcode::SPACE).unwrap_or(names.len());
    let byline = (names.get(lead) == Some(&T_LETTER!("b")) || names.get(lead) == Some(&T_LETTER!("B")))
      && names.get(lead + 1) == Some(&T_LETTER!("y"))
      && names.get(lead + 2) == Some(&T_SPACE!())
      && names[lead + 2..].iter().any(|t| t.get_catcode() == Catcode::LETTER);
    let mut out = vec![T_CS!("\\lx@amsppt@author@begin"), T_CS!("\\lx@add@authors@append")];
    let names: Vec<Token> = if byline {
      out.extend(mouth::tokenize_internal("[before={").unlist());
      out.extend([names[lead], names[lead + 1], T_CS!("\\ ")]);
      out.extend(mouth::tokenize_internal("}]").unlist());
      names[lead + 2..].iter().copied().skip_while(|t| *t == T_SPACE!()).collect()
    } else {
      names
    };
    out.push(T_BEGIN!());
    out.extend(names);
    out.extend([T_END!(), T_CS!("\\lx@amsppt@author@end")]);
    Ok(Tokens::new(out))
  });
  DefPrimitive!("\\lx@amsppt@author@begin", {
    AssignValue!("lx_amsppt_creators_before" => queued_creator_count() as i64, Some(Scope::Global));
    AssignValue!("lx_amsppt_block" => lookup_int("lx_amsppt_block") + 1, Some(Scope::Global));
  });
  DefPrimitive!("\\lx@amsppt@author@end", {
    let before = lookup_int("lx_amsppt_creators_before");
    let names = (queued_creator_count() as i64 - before).max(0);
    let block = lookup_int("lx_amsppt_block");
    AssignValue!("lx_amsppt_block_names" => names, Some(Scope::Global));
    AssignValue!(&s!("lx_amsppt_block_names:{block}") => names, Some(Scope::Global));
    AssignValue!(&s!("lx_amsppt_block_addresses:{block}") => 0i64, Some(Scope::Global));
  });
  Let!("\\endauthor", "\\relax");
  // The kernel's separators between the creators, as amsart's (ams_support_sty.rs `\@@and`), where its default joins
  // them with `\qquad` (sect05.rs `\lx@author@conj`): ", " between names and " and " before the last, synthesized from
  // the creators' order, not the ones the list was written with: the kernel's reading drops each name's separator
  // (a qualifier rejoined to the name before it) and its flush sets every later creator's `before` from these
  // two (base_utilities.rs), so `Roger Temam$^{1, 2}$ \& Shouhong Wang$^1$` (chao-dyn9304004) reads "… and …" and
  // `A and B and C` "A, B and C" (OXIDIZED_DESIGN #624).
  DefMacro!("\\lx@author@sep", ",\\ ");
  DefMacro!("\\lx@author@conj", "\\ and\\ ");
  // amsppt keeps the addresses apart from the names: `\address` numbers each in `\addresscount@` (:330-335),
  // `\curraddr` joins the current one, `\email` and `\urladdr` pair with it under the same number (:336-370,
  // amsppt.doc:852 "since they should pair up"), and `\enddocument@text` prints them all, in that order, after the
  // paper (:1106-1116); `\affil` is one box under the names (:327-329). amsguide.tex:547 has each author tagged
  // separately, followed by the address(es) associated with that author: the contacts after an `\author` block are
  // that block's. A block naming one person is followed by that person's contacts, as Perl attaches them (to the last
  // creator). After a block naming several, nothing in amsppt says whose an address is: when the block is followed by
  // as many addresses as it names people, the i-th address (and the `\curraddr`, `\email`, `\urladdr` paired with it)
  // is the block's i-th person's (`label=author:N`), otherwise they are the block's shared contacts, on the shared
  // creator below the authors (#159, `label=addresses:block`), as the PDF prints them; the `\affil` box is the block's
  // (shared). The count is the block's own, known once its contacts are read: each contact's label is
  // `\lx@amsppt@paired`, read when the frontmatter is digested. Before, all of them went to the last name
  // (math0002213's three addresses to V.M.Kharlamov). OXIDIZED_DESIGN #624; guards
  // `perfect_kernel_batch68r::amsppt_author_list_is_one_creator_a_name`, `…::amsppt_extra_address_is_shared`,
  // `…::amsppt_author_blocks_pair_their_addresses`.
  DefMacro!("\\lx@amsppt@contact{}{}", sub[(command, content)] {
    let several = lookup_int("lx_amsppt_block_names") >= 2;
    let block = lookup_int("lx_amsppt_block");
    let first = command.unlist_ref().first().copied();
    let mut out: Vec<Token> = command.unlist();
    if several {
      let addresses_key = s!("lx_amsppt_block_addresses:{block}");
      let mut number = lookup_int(&addresses_key);
      if first == Some(T_CS!("\\lx@add@address")) {
        number += 1;
        AssignValue!(&addresses_key => number, Some(Scope::Global));
      }
      let label = if first == Some(T_CS!("\\lx@add@affiliation")) || number == 0 {
        // (the `\affil` box; an `\email` before any `\address`, amsppt's `\email0`, which it never prints: kept, shared)
        s!("label=addresses:block")
      } else {
        s!("label=\\lx@amsppt@paired{{{block}}}{{{number}}}")
      };
      out.push(T_OTHER!("["));
      out.extend(mouth::tokenize_internal(TeXString::assembled(label)).unlist());
      out.push(T_OTHER!("]"));
    }
    out.push(T_BEGIN!());
    out.extend(content.unlist());
    out.push(T_END!());
    Ok(Tokens::new(out))
  });
  // The label of the `#2`-th address of block `#1` (and what pairs with it), read as the frontmatter is digested, the
  // block's names before its contacts: its person's (`author:N`, the block's last name being the author digested last)
  // when the block has as many addresses as names, otherwise the shared creator's.
  DefMacro!("\\lx@amsppt@paired{}{}", sub[(block, number)] {
    let block = block.to_string();
    let number: i64 = number.to_string().trim().parse().unwrap_or(0);
    let names = lookup_int(&s!("lx_amsppt_block_names:{block}"));
    let addresses = lookup_int(&s!("lx_amsppt_block_addresses:{block}"));
    let label = if names == addresses && number >= 1 && number <= names {
      s!("author:{}", digested_author_count() - names + number)
    } else {
      s!("addresses:block")
    };
    Ok(mouth::tokenize_internal(TeXString::assembled(label)))
  });
  DefMacro!("\\affil Until:\\endaffil", "\\lx@amsppt@contact{\\lx@add@affiliation}{#1}");
  Let!("\\endaffil", "\\relax");
  // (the numbered store stays empty: a document's own `\curraddr` reads it, :338-346)
  DefMacro!("\\address Until:\\endaddress",
    "\\global\\advance\\addresscount@\\@ne\\expandafter\\gdef\\csname address\\number\\addresscount@\\endcsname{}\
     \\lx@amsppt@contact{\\lx@add@address}{#1}");
  Let!("\\endaddress", "\\relax");
  DefMacro!("\\curraddr Until:\\endcurraddr", "\\lx@amsppt@contact{\\lx@add@currentaddress}{#1}");
  Let!("\\endcurraddr", "\\relax");
  DefMacro!("\\email Until:\\endemail", "\\lx@amsppt@contact{\\lx@add@email}{#1}");
  Let!("\\endemail", "\\relax");
  DefMacro!("\\urladdr Until:\\endurladdr", "\\lx@amsppt@contact{\\lx@add@url}{#1}");
  Let!("\\endurladdr", "\\relax");

  // No label, as the style prints none (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #921): amsppt.sty:373 sets `\thanks…\endthanks` as a
  // first-page footnote, :504 `\dedicatory…\enddedicatory` centred in italics — the role stays.
  DefMacro!("\\thanks Until:\\endthanks", "\\lx@add@pubnote[role=thanks,name={}]{#1}");
  Let!("\\endthanks", "\\relax");
  DefMacro!("\\date Until:\\enddate", "\\lx@add@date{#1}");
  Let!("\\enddate", "\\relax");
  DefMacro!("\\dedicatory Until:\\enddedicatory", "\\lx@add@pubnote[role=dedication,name={}]{#1}");
  Let!("\\enddedicatory", "\\relax");
  DefMacro!("\\translator Until:\\endtranslator", "\\lx@add@translator{#1}");
  Let!("\\endtranslator", "\\relax");
  DefMacro!("\\keywords Until:\\endkeywords", "\\lx@add@keywords{#1}");
  Let!("\\endkeywords", "\\relax");
  // amsppt.sty:391-401 `\subjclassyear{<year>}`: the edition of the Mathematics Subject Classification `\subjclass`
  // names (1991, the default, or 2000; any other is reported and taken as 1991), verbatim; :403-411 `\subjclass` prints
  // `\subjyear@\space{\it Mathematics Subject Classification}.\enspace` before the codes, the year as it stands when
  // the topmatter is set (`\noexpand\subjyear@`). That edition is the classification's scheme and its label, as for
  // amsart's `\subjclass[2000]` (ams_support.sty.ltxml:134-137); Perl's amsppt binding has neither (undefined
  // `\subjclassyear`: cs0201007, math0205233, math0209036; KNOWN_PERL_ERRORS #814). Guard
  // `perfect_kernel_batch68r::amsppt_subjclassyear_names_the_scheme`. The year the author gave is kept
  // (`\lx@ppt@subjyear@given`): the edition the codes are read against (`\lx@msc@infer`, OXIDIZED_DESIGN_DIVERGENCES
  // #1168), declared when the style takes it, else the author's label it discards; read, as the year is, at
  // `\endtopmatter` (:515), which sets `\thesubjclass@`.
  RawTeX!(r"\def\xci@{1991}
\def\mm@{2000}
\def\subjclassyear#1{%
   \def\subjyear@{#1}\def\lx@ppt@subjyear@given{#1}%
   \ifx\subjyear@\mm@
   \else \ifx\subjyear@\xci@
   \else \message{AmS-TeX warning: Unknown edition (#1) of
       Mathematics Subject Classification; using 1991 edition}%
     \def\subjyear@{1991}%
   \fi\fi}
\subjclassyear{1991}\def\lx@ppt@subjyear@given{}
\def\lx@ppt@year{\subjyear@}
\let\lx@ppt@subjclass@infer\relax
\def\lx@ppt@subjclass#1{\xdef\lx@ppt@subjclass@infer{\noexpand\lx@ppt@infer{\unexpanded{#1}}}\lx@add@classification
  [scheme={\lx@ppt@year\space Mathematics Subject Classification},name={\lx@ppt@year\space Mathematics Subject Classification.\space}]{#1}}
\def\lx@ppt@infer#1{%
  \edef\lx@ppt@infer@call{\noexpand\lx@msc@infer{\subjyear@}%
    {\ifx\subjyear@\lx@ppt@subjyear@given\subjyear@\fi}%
    {\ifx\subjyear@\lx@ppt@subjyear@given\else\lx@ppt@subjyear@given\fi}}%
  \lx@ppt@infer@call{#1}\expandafter\lx@msc@year\expandafter{\subjyear@}\lx@ppt@setyear}
\def\lx@ppt@setyear#1{\gdef\lx@ppt@year{#1}}");
  // `\subjclass\nofrills …` (:411 `\nofrillscheck`, :80-83): the prefix is `\frills@`'s, which `\nofrills` eats, and the
  // author writes their own (0804.1078's `{{\rm 2000}{\it Mathematics Subject Classification}.\usualspace}`, 1107.2266's
  // `{\it Mathematics Subject Classification \rm(2000).}`): no scheme or name, which said "1991" above the author's
  // "2000". Guard `perfect_kernel_batch68r::amsppt_subjclassyear_names_the_scheme`.
  DefMacro!("\\subjclass Until:\\endsubjclass", sub[(codes)] {
    let nofrills = codes.unlist_ref().iter().find(|t| t.get_catcode() != Catcode::SPACE)
      == Some(&T_CS!("\\nofrills"));
    let call = if nofrills { "\\lx@add@classification" } else { "\\lx@ppt@subjclass" };
    let mut out = mouth::tokenize_internal(call).unlist();
    out.push(T_BEGIN!());
    out.extend(codes.unlist());
    out.push(T_END!());
    Ok(Tokens::new(out))
  });
  Let!("\\endsubjclass", "\\relax");
  // (`\endabstract` ends the `\abstract` that ran: ours, or a copy's boxes, as :420 does)
  RawTeX!(r"\def\abstract{\let\lx@amsppt@end@abstract\lx@amsppt@our@endabstract \lx@begin@abstract}
\def\endabstract{\lx@amsppt@end@abstract}
\def\lx@amsppt@end@abstract{\par\unskip\egroup$$\egroup}
\def\lx@amsppt@our@endabstract{\lx@end@abstract\let\maybe@end@abstract\relax}");
  // AMS-TeX's `\abstract … \endabstract` is not the LaTeX kernel's environment, whose lock (sect05.rs) it would
  // otherwise inherit: Perl's is unlocked (amsppt.sty.ltxml:70; AMS-TeX loads no LaTeX.pool there), and TL
  // amsppt1.tex:57's AMS-TeX 1.x shim `\let\ab@\abstract \long\def\abstract#1{\ab@#1\endabstract}` was refused, so
  // `\abstract{…}` read `Until:\endabstract` past `\document` (Fatal `Document:Malformed`: alg-geom9505028,
  // alg-geom9606011, 2310.08131, q-alg9505010, q-alg9507011). OXIDIZED_DESIGN #571; guard
  // `perfect_kernel_batch66d::amsppt1_abstract_shim_is_kept`.
  AssignValue!("\\abstract:locked" => false, Some(Scope::Global));
  // amsppt.sty's own state, which TL amsppt1.tex:105-135 reads when it redefines `\enddocument` (it does so only when
  // `\add@missing` is defined, and otherwise keeps its older `\runaway@{proclaim}` version, a macro gone since amsppt
  // 2.0): the environment-end tracker `\add@missing`/`\envir@end` (amsppt.sty:107-111; `\envir@end` a sentinel for
  // :125-126's `\enddocument␣`, a name with a space), the address count (:330-331), `\ifmonograph@` (:441) and
  // `\thetranslator@` (:506). Undefined, they were 4 errors in every
  // `\input amsppt1` paper (alg-geom9505028, alg-geom9606011, 2310.08131, q-alg9505010, q-alg9507011; Perl the same).
  RawTeX!(r"\def\add@missing#1{\expandafter\ifx\envir@end#1\Err@{You seem to have a missing or misspelled
\expandafter\string\envir@end ...}\envir@end\fi}%
\begingroup\catcode`\ =11 \xdef\enddocument {\string\enddocument}\global\let\envir@end\enddocument \endgroup
\newcount\addresscount@ \addresscount@\z@ \newif\ifmonograph@ \def\thetranslator@{}");
  // The stores (:309-447) and the internals that copies of the top matter call (:96-106, :162, :332, :776, :856, :1122,
  // :1174; math0603463, math9903192). The logo is the style's own "Typeset by AmS-TeX": none here.
  RawTeX!(r"\newbox\titlebox@ \newbox\authorbox@ \newbox\affilbox@ \newbox\abstractbox@ \newbox\tocbox@
\newbox\tocheadbox@ \newbox\tocsubheadbox@ \newif\ifsyntax@
\def\thedate@{}\def\thethanks@{}\def\thekeywords@{}\def\thesubjclass@{}
\def\refsfont@{\lx@amsppt@rm}\def\refsheadfont@{\headfont@}\def\addressfont@{\eightpoint}
\def\headlinefont@{\eightpoint}\def\foliofont@{\eightrm}
\def\raggedcenter@{\let\\\linebreak}\def\uppercasetext@#1{#1}
\def\makefootnote@#1#2{\insert\footins{\leavevmode{#1}\ignorespaces#2\unskip}}
\def\inslogo@{}\def\logo@{}");
  // :515-543 `\endtopmatter`: what a document stored itself (math0312500), then its text in a hook (:526-542;
  // math9201256, math9204222). Only such text sets the front matter here, and out of the preamble, where `\par` does
  // nothing (math0006230's e-mail is two lines); its font ends there, as `\document`'s `\tenpoint` has it (:549).
  // (a LaTeX document's preamble ends at its own `\begin{document}`)
  DefPrimitive!("\\lx@amsppt@in@document", sub[_args] {
    if !is_package { AssignValue!("inPreamble" => false); }
  });
  DefPrimitive!("\\lx@amsppt@hand@over", { unread(stored_topmatter()?); });
  RawTeX!(r"\newbox\lx@amsppt@titlebox \newbox\lx@amsppt@authorbox \newbox\lx@amsppt@affilbox
\newbox\lx@amsppt@abstractbox
\def\lx@amsppt@box#1#2#3{\ifvoid#1\else\global\setbox#2\box#1#3\fi}
\def\lx@amsppt@deliver{\add@missing\endabstract
  \lx@ppt@subjclass@infer\global\let\lx@ppt@subjclass@infer\relax
  \lx@amsppt@box\titlebox@\lx@amsppt@titlebox{\lx@add@title{\unvbox\lx@amsppt@titlebox}}%
  \lx@amsppt@box\authorbox@\lx@amsppt@authorbox{\lx@add@author{\unvbox\lx@amsppt@authorbox}}%
  \lx@amsppt@box\affilbox@\lx@amsppt@affilbox{\lx@amsppt@contact{\lx@add@affiliation}{\unvbox\lx@amsppt@affilbox}}%
  \lx@amsppt@hand@over
  \lx@amsppt@box\abstractbox@\lx@amsppt@abstractbox{\lx@add@abstract[name={}]{\unvbox\lx@amsppt@abstractbox}}}
\def\lx@amsppt@hook#1{\ifx#1\relax\else\ifx#1\empty@\else \lx@amsppt@set@here#1\par\tenpoint\fi\fi}
\def\lx@amsppt@set@here{\lx@amsppt@in@document{\lx@amsppt@end@font\lx@frontmatterhere}}
\def\lx@amsppt@end@font{\ifmmode\else\lx@amsppt@tenpoint\fi}
\def\endtopmatter{\lx@amsppt@deliver \lx@amsppt@hook\pretitle \lx@amsppt@hook\preauthor
  \lx@amsppt@hook\preaffil \lx@amsppt@hook\predate \lx@amsppt@hook\preabstract \lx@amsppt@hook\prepaper}
\let\lx@amsppt@endtopmatter\endtopmatter");
  // amsppt.sty:78, :112-134 utilities macro files read (label.def: math0606311, 1007.3028, 0902.2281, math0102077,
  // 0712.2290, 0907.1809, 1306.2002, 1907.04792); undefined, its `\if\@undefined…\true@` tests loop, as in TeX. Perl
  // lacks them. `\revert@envir` tests the sentinel `\enddocument␣` above, as :120-124 do.
  RawTeX!(r"\def\identity@#1{#1}
\newtoks\revert@
\def\envir@stack#1{\toks@\expandafter{\envir@end}\edef\next@{\def\noexpand\envir@end{\the\toks@}\revert@{\the\revert@}}%
\revert@\expandafter{\next@}\def\envir@end{#1}}
\begingroup\catcode`\ =11 \gdef\revert@envir#1{\expandafter\ifx\envir@end#1\the\revert@%
\else\ifx\envir@end\enddocument \Err@{Extra \string#1}%
\else\expandafter\add@missing\envir@end\revert@envir#1\fi\fi}\endgroup
\def\first@#1#2\end{#1}\def\true@{TT}\def\false@{TF}\def\empty@{}
\begingroup\catcode`\-=3 \long\gdef\notempty#1{\expandafter\ifx\first@#1-\end-\empty@ \false@\else \true@\fi}\endgroup");
  // amsppt.sty:820-836 `\topcaption#1#2\endcaption`/`\botcaption#1#2\endcaption`: the label in the caption font
  // (`\captionfont@`, `\smc`), `.\enspace` when both label and text are given, then the text in `\rm`, all in a group
  // as there; a paragraph of its own, not centred (amsppt centres it), since `\midinsert`/`\topinsert` are no-ops here
  // (plain_base.rs). Perl's binding has neither: 2
  // undefined-macro errors in q-alg9505010, q-alg9507011 (KNOWN_PERL_ERRORS #642). Guard
  // `perfect_kernel_batch66d::amsppt_captions_are_paragraphs`.
  DefMacro!("\\captionfont@", "\\smc");
  DefMacro!("\\topcaption{} Until:\\endcaption", sub[(label, text)] {
    let blank = |t: &Tokens| t.unlist_ref().iter().all(|t| t.get_catcode() == Catcode::SPACE);
    let mut toks = vec![T_CS!("\\par"), T_BEGIN!(), T_CS!("\\noindent"), T_BEGIN!(), T_CS!("\\captionfont@")];
    toks.extend(label.unlist_ref().iter().copied());
    toks.push(T_END!());
    if !blank(&label) && !blank(&text) {
      toks.extend([T_OTHER!("."), T_CS!("\\enspace")]);
    }
    toks.extend([T_CS!("\\rm"), T_CS!("\\ignorespaces")]);
    toks.extend(text.unlist_ref().iter().copied());
    toks.extend([T_CS!("\\par"), T_END!()]);
    Ok(Tokens::new(toks))
  });
  Let!("\\botcaption", "\\topcaption");

  // Section structure, Perl amsppt.sty.ltxml:94-140. A head (:573-617) leaves its unit open to the next one or the
  // document's end, where an open block or list ends with TeX's one error (`\add@missing`, :1091-1097). It starts in a
  // font of its own (`{\headfont@…}`, :580, :587, :603, :616), not in one the body left on (math0312117, math0502011).
  RawTeX!(r"\def\lx@amsppt@close@blocks{\add@missing\endroster \add@missing\enddefinition
  \add@missing\enddemo \add@missing\endexample \add@missing\endproclaim}");
  if !is_package {
    Let!("\\lx@amsppt@enddocument", "\\enddocument");
    RawTeX!(r"\def\lx@amsppt@close@all{\add@missing\endroster \add@missing\endproclaim \add@missing\enddefinition
  \add@missing\enddemo \add@missing\endremark \add@missing\endexample}");
    // (a closure: `\end{document}`, plain's `\end` here, runs no check: math0309287)
    // A top matter still waiting is set in `\tenpoint` (:309-329), not in a font the body left on (math0312117); so at
    // a `\bye` or `\end`. An open `\ref` ends first (:1091).
    DefMacro!("\\enddocument", sub[_args] {
      Ok(Tokens!(T_CS!("\\add@missing"), T_CS!("\\endref"), T_CS!("\\lx@amsppt@close@all"), T_CS!("\\lx@amsppt@end@font"),
        T_CS!("\\lx@amsppt@enddocument")))
    });
    RawTeX!(r"\let\lx@amsppt@end@document\lx@end@document
\def\lx@end@document{\lx@amsppt@end@font\lx@amsppt@end@document}");
  }
  NewCounter!("chapter", "document", idprefix => "C", nested => vec!["section"]);
  NewCounter!("section", "chapter", idprefix => "S", nested => vec!["subsection"]);
  NewCounter!("subsection", "section", idprefix => "SS", nested => vec!["subsubsection"]);
  NewCounter!("subsubsection", "subsection", idprefix => "SSS", nested => vec!["paragraph"]);
  Tag!("ltx:chapter", auto_close => true);
  Tag!("ltx:section", auto_close => true);
  Tag!("ltx:subsection", auto_close => true);
  Tag!("ltx:subsubsection", auto_close => true);

  DefMacro!("\\specialhead", "\\lx@amsppt@close@blocks\\lx@amsppt@specialhead");
  DefConstructor!("\\lx@amsppt@specialhead Until:\\endspecialhead",
    "<ltx:chapter inlist='toc' xml:id='#id'>#tags<ltx:title>#1</ltx:title>",
    bounded => true, font => {family => "serif", series => "medium", shape => "upright"},
    properties => sub[_args] { RefStepID!("chapter") });
  Let!("\\endspecialhead", "\\relax");
  DefMacro!("\\head", "\\lx@amsppt@close@blocks\\lx@amsppt@head");
  DefConstructor!("\\lx@amsppt@head Until:\\endhead",
    "<ltx:section inlist='toc' xml:id='#id'>#tags<ltx:title>#1</ltx:title>",
    bounded => true, font => {family => "serif", series => "medium", shape => "upright"},
    properties => sub[_args] { RefStepID!("section") });
  Let!("\\endhead", "\\relax");
  DefMacro!("\\heading Until:\\endheading", "\\head#1\\endhead");
  Let!("\\endheading", "\\relax");
  DefMacro!("\\subhead", "\\lx@amsppt@close@blocks\\lx@amsppt@subhead");
  DefConstructor!("\\lx@amsppt@subhead Until:\\endsubhead",
    "<ltx:subsection inlist='toc' xml:id='#id'>#tags<ltx:title>#1</ltx:title>",
    bounded => true, font => {family => "serif", series => "medium", shape => "upright"},
    properties => sub[_args] { RefStepID!("subsection") });
  Let!("\\endsubhead", "\\relax");

  // amsppt.sty:563-569: an optional `\nofrills` (`\FN@`, no space skipped), then ONE undelimited argument. Perl's
  // `Until:\endsubheading` without a `{` next read to the end (KNOWN_PERL_ERRORS #1344; 1412.5856, alg-geom9709005).
  DefMacro!("\\subheading", sub[_args] {
    let next = read_token()?;
    let nofrills = next == Some(T_CS!("\\nofrills"));
    if let Some(t) = next {
      unread(Tokens!(t));
    }
    if nofrills {
      Ok(Tokens!(T_CS!("\\subheading@")))
    } else {
      // (amsppt.sty's `\empty@` first argument, an empty group here)
      Ok(Tokens!(T_CS!("\\subheading@"), T_BEGIN!(), T_END!()))
    }
  }, locked => true);
  DefMacro!("\\subheading@{}{}", "\\subhead#1#2\\endsubhead");

  DefMacro!("\\subsubhead", "\\lx@amsppt@close@blocks\\lx@amsppt@subsubhead");
  DefConstructor!("\\lx@amsppt@subsubhead Until:\\endsubsubhead",
    "<ltx:subsubsection inlist='toc' xml:id='#id'>#tags<ltx:title>#1</ltx:title>",
    bounded => true, font => {family => "serif", series => "medium", shape => "upright"},
    properties => sub[_args] { RefStepID!("subsubsection") });
  Let!("\\endsubsubhead", "\\relax");

  // Theorem-like blocks (amsppt.sty:618-690; Perl amsppt.sty.ltxml:157-235). The close rides on the block's stack entry,
  // so whatever pops the entry closes it: an own name (math9802092, math-ph9811002, 1403.0435), an end command redefined
  // over `\revert@envir` (math-ph0206031, 0902.2281, 0812.3258). One counter numbers all (math9201249; KPE #1269, #1558).
  NewCounter!("theorem", "document", idprefix => "Thm");
  DefConstructor!("\\lx@amsppt@theorem{}{}",
    "<ltx:theorem class='ltx_theorem_#1' xml:id='#id'>#tags<ltx:title>#2</ltx:title>",
    properties => sub[_args] { RefStepID!("theorem") });
  DefConstructor!("\\lx@amsppt@end@theorem", sub[doc, _args, _props] { doc.maybe_close_element("ltx:theorem")?; });
  // The heading is typeset once, before the body, in a group (1403.3323 `Theorem \tba`, math0302148 `\let\{\relax Proof`),
  // as text of the roman font: the stylesheet draws a title. `\nofrills` (:80-85) stands before it (0903.3673). The
  // body starts in the block's font (:632, :647), not in one left on before it (math9811176).
  RawTeX!(r"\def\nofrills@@#1{\DN@{#1}\ifx\next\nofrills \let\frills@\eat@
  \expandafter\expandafter\expandafter\next@\expandafter\eat@
  \else \let\frills@\identity@\expandafter\next@\fi}
\def\nofrillscheck#1{\def\nofrills@{\nofrills@@{#1}}\futurelet\next\nofrills@}
\def\proclaimheadfont@{\bf}\def\remarkheadfont@{\it}
\def\lx@amsppt@stack#1#2{\envir@stack#1\revert@\expandafter{\the\revert@#2}}
\def\lx@amsppt@kinds{\def\lx@amsppt@remark@kind{remark}\def\lx@amsppt@definition@kind{definition}}
\lx@amsppt@kinds
\def\lx@amsppt@block#1#2{\par\lx@amsppt@rm
  \lx@amsppt@theorem{#1}{{\lx@amsppt@rm\ignorespaces#2\unskip}}\lx@amsppt@kinds\ignorespaces}
\def\proclaim{\add@missing\endroster \add@missing\enddefinition \add@missing\endproclaim
  \lx@amsppt@stack\endproclaim{\par\lx@amsppt@end@theorem}\nofrillscheck{\lx@amsppt@block{proclaim}}}
\def\endproclaim{\revert@envir\endproclaim \par\rm}
\def\remark{\add@missing\endroster \add@missing\endproclaim
  \lx@amsppt@stack\endremark{\par\lx@amsppt@end@theorem}\nofrillscheck{\lx@amsppt@block\lx@amsppt@remark@kind}}
\def\endremark{\par\revert@envir\endremark}
\def\definition{\add@missing\endproclaim \add@missing\endroster \add@missing\enddefinition
  \lx@amsppt@stack\enddefinition{\par\lx@amsppt@end@theorem}\nofrillscheck{\lx@amsppt@block\lx@amsppt@definition@kind}}
\def\enddefinition{\revert@envir\enddefinition \par}
\def\demo{\DN@{\def\lx@amsppt@remark@kind{demonstration}%
  \ifx\next\nofrills \DN@####1####2{\remark####1{####2}\envir@stack\enddemo \ignorespaces}%
  \else \DN@####1{\remark{####1}\envir@stack\enddemo \ignorespaces}\fi \next@}\FN@\next@}
\def\enddemo{\par\revert@envir\enddemo \endremark}
\def\example{\DN@{\def\lx@amsppt@definition@kind{example}%
  \ifx\next\nofrills \DN@####1####2{\definition####1{####2}\envir@stack\endexample \ignorespaces}%
  \else \DN@####1{\definition{####1}\envir@stack\endexample \ignorespaces}\fi \next@}\FN@\next@}
\def\endexample{\revert@envir\endexample \enddefinition}
");

  // Lists (amsppt.sty:699-751; math0104021, alg-geom9502009): `\roster` opens no group, and its stack entry closes the
  // list at any group depth (an item's `{\it` left open: alg-geom9511013, math0511546, math9901010; `\roster {\item`:
  // math0309287). The outer `\item` is plain's after an unbraced inner roster (:744).
  NewCounter!("roster", "document", idprefix => "I");
  NewCounter!("rosteritem", "roster", idprefix => "i");
  // An item closes the one before it, as latex_constructs' Tag has it (latex_constructs.pool.ltxml:1284), which plain
  // AmS-TeX does not load: each item opened inside its predecessor's paragraph, malformed (KNOWN_PERL_ERRORS #1301;
  // math0006111, gr-qc9610061, math9809193).
  Tag!("ltx:item", auto_close => true, auto_open => true);
  DefMacro!("\\therosteritem{}", "\\rom{(#1)}");
  // The `\@roster@ID` an outer roster's items number by comes back at the inner one's end (math9506206).
  DefConstructor!("\\lx@amsppt@roster", "<ltx:enumerate xml:id='#id' _roster='#roster_level'>",
    before_digest => {
      leave_horizontal()?;
      open_roster()?;
    },
    properties => sub[_args] {
      let mut props = RefStepID!("roster")?;
      props.insert("roster_level", Stored::from(get_frame_depth().to_string()));
      Ok(props)
    });
  DefConstructor!("\\lx@amsppt@end@roster",
    sub[doc, _args, _props] { doc.maybe_close_element("ltx:enumerate")?; },
    before_digest => {
      leave_horizontal()?;
      end_rosters(1)?;
    });
  // `\envir@stack` is local (amsppt.sty:113-117): the end of the group a `\roster` was opened in forgets it, and the list ends
  // there (math-ph0105031, math-ph0105032, math0109056, math9808099, math9909135, math9910052, math9910051,
  // math0406482).
  DefConstructor!("\\lx@amsppt@roster@group@ends",
    sub[doc, _args, props] {
      let level = props.get("roster_level").and_then(|l| l.to_string().parse().ok()).unwrap_or(usize::MAX);
      close_rosters_deeper_than(doc, level)?;
    },
    before_digest => {
      let deeper = rosters_deeper_than(get_frame_depth());
      if deeper > 0 {
        leave_horizontal()?;
        end_rosters(deeper)?;
      }
    },
    properties => sub[_args] { Ok(stored_map!("roster_level" => Stored::from(get_frame_depth().to_string()))) });
  DefConstructor!("\\lx@amsppt@roster@item{}",
    "<ltx:item xml:id='#id'>?#1(<ltx:tags><ltx:tag>#1</ltx:tag></ltx:tags>)",
    bounded => true, // (amsppt's `\itembox@` is an `\hbox`: a label's `\bf` ends with it, math9901010)
    properties => sub[_args] { RefStepID!("rosteritem") });
  // :704-736: `\item[n]` sets the count, `\item"label"` prints `{\rm label}`, a bare `\item` steps the count; the label
  // is the item's tag (amsppt's `\itembox@`). A `\runinitem` right after `\roster` is its first item (:705-718).
  DefMacro!("\\lx@amsppt@roster@start", sub[_args] {
    Ok(match read_token()? {
      Some(t) if t == T_CS!("\\runinitem") => Tokens!(T_CS!("\\item")),
      Some(t) => Tokens!(t),
      None => Tokens!(),
    })
  });
  RawTeX!(r###"\newcount\rostercount@ \newdimen\rosteritemwd \rosteritemwd16pt
\let\plainitem@\item
\def\roster{\lx@amsppt@stack\endroster\lx@amsppt@end@roster \aftergroup\lx@amsppt@roster@group@ends \rostercount@\z@ \def\item{\FN@\rosteritem@}%
  \lx@amsppt@roster \lx@amsppt@roster@start}
\def\endroster{\revert@envir\endroster \global\rosteritemwd16\p@ \let\item\plainitem@}
\def\rosteritem@{\DNii@[##1]{\rostercount@##1\relax\lx@amsppt@roster@item{\therosteritem{\number\rostercount@}}}%
 \def\nextiii@"##1"{\lx@amsppt@roster@item{\rm##1}}%
 \def\nextiv@{\advance\rostercount@\@ne\lx@amsppt@roster@item{\therosteritem{\number\rostercount@}}}%
 \ifx\next[\let\next@\nextii@\else\ifx\next"\let\next@\nextiii@\else\let\next@\nextiv@\fi\fi\next@}"###);
  // amsppt.sty:733-735 `\itembox@`, which the items above stand in for and a macro file extends (label.def's
  // `\toks@\expandafter{\itembox@}`: math0606311, math0102077, 1907.04792, 1007.3028); these items do not call it.
  RawTeX!(r"\def\itembox@{\llap{\hbox to\rosteritemwd{\hss\kern\z@\therosteritem@}\enspace}\ignorespaces}");

  // Perl amsppt.sty.ltxml L261-263: \block — simple block-quote container.
  // Previously unported. DigestUntil parameter type landed in 27cc66b60
  // makes this a direct translation.
  DefConstructor!(
    "\\block DigestUntil:\\endblock",
    "<ltx:quote>#1</ltx:quote>"
  );
  Let!(T_CS!("\\endblock"), T_CS!("\\relax"));

  // Footnotes — Perl L305-350
  // Perl amsppt L276 is `DefConstructor('\footnote', <ltx:note role='footnote'>)`
  // — a direct constructor. Rust delegates to `\lx@note{footnote}` (a
  // helper in `latex_constructs.rs` that already carries the same
  // ltx:note wrapper + role attr). Intentional DefConstructor →
  // DefMacro kind divergence via delegation (WISDOM #44).
  // Perl amsppt.sty.ltxml L272-304 — footnote infrastructure. AmS-TeX flow
  // (via `\input amstex \documentstyle{amsppt}`) does NOT load
  // latex_constructs.rs's `\lx@note*` helpers, so naive delegation fails.
  // We mirror Perl L272-304 directly: NewCounter sets up `\c@footnote` +
  // default `\thefootnote`; `\footnote`/`\footnotemark`/`\footnotetext`
  // are self-contained DefConstructors. When latex_constructs IS loaded
  // (e.g. via `\usepackage{amsppt}` after a LaTeX `\documentclass`), these
  // override the locked latex_constructs versions with amsppt's own
  // definitions — same as Perl's behavior in that flow.
  NewCounter!("footnote");
  // amsppt.sty:786-787, :816: the footnote mark's count, which label.def saves and restores (1007.3028, 0902.2281,
  // 0712.2290); it is the binding's `footnote` counter, so a note steps it.
  RawTeX!(r"\let\footmarkcount@\c@footnote \def\adjustfootnotemark#1{\advance\footmarkcount@#1\relax}");
  // Perl L273 redefines \thefootnote as a sub reading \c@footnote directly;
  // NewCounter already gives us the same behavior via `\arabic{footnote}`.
  // The closure form would only differ in tokenization corner cases not
  // exercised by amsppt.
  // amsppt.sty:807-815 `\footnote` reads its text with `\nextiv@##1` (`\DNii@[##1]##2` after a `[`), neither `\long`:
  // the text stops at a paragraph's end, "Paragraph ended before \footnote was complete" (tex.web §396), the note
  // dropped and the paragraphs after it kept as paragraphs. Perl's `\footnote[]{}` constructor reads it `\long`, so
  // a note whose `}` never comes took every later paragraph (repro amstex/amsppt_footnote_argument_runs_past_par).
  // `\footnotetext` (:798-806) alike. Guard `perfect_kernel_batch77v::amsppt_footnote_argument_runs_past_par`.
  DefMacro!("\\footnote[]{}", sub[(mark, text)] {
    Ok(amsppt_note_call("\\lx@amsppt@footnote", mark, text))
  }, short => true);
  DefMacro!("\\footnotetext[]{}", sub[(mark, text)] {
    Ok(amsppt_note_call("\\lx@amsppt@footnotetext", mark, text))
  }, short => true);
  // Reverted as the author's `\footnote` (`[<mark>]` only when one was given), not the internal name, in a formula's
  // `tex=`. Guard `perfect_kernel_batch77v::amsppt_footnote_in_math_reverts_as_footnote`.
  DefConstructor!("\\lx@amsppt@footnote[]{}",
    "<ltx:note role='footnote' mark='#mark' xml:id='#id'>#2</ltx:note>",
    alias => "\\footnote",
    mode => "internal_vertical",
    sizer => sub[whatsit] { note_size_in_line(whatsit) },
    before_digest => { neutralize_font(); },
    properties => sub [args] {
      let mark: Stored = match args[0].as_ref() {
        Some(m) => m.clone().into(),
        None => {
          ref_step_counter("footnote", false)?;
          digest_text(Tokens!(T_CS!("\\thefootnote")))?.into()
        },
      };
      let mut props = SymHashMap::default();
      props.insert("mark", mark);
      Ok(props)
    });
  DefConstructor!("\\footnotemark[]",
    "<ltx:note role='footnotemark' mark='#mark' xml:id='#id'/>",
    mode => "text", enter_horizontal => true,
    sizer => sub[whatsit] { note_size_in_line(whatsit) },
    properties => sub [args] {
      let mark: Stored = match args[0].as_ref() {
        Some(m) => m.clone().into(),
        None => {
          ref_step_counter("footnote", false)?;
          digest_text(Tokens!(T_CS!("\\thefootnote")))?.into()
        },
      };
      let mut props = SymHashMap::default();
      props.insert("mark", mark);
      Ok(props)
    });
  // Perl L298-304: \footnotetext does NOT step the counter; reads
  // current \thefootnote value directly.
  DefConstructor!("\\lx@amsppt@footnotetext[]{}",
    "<ltx:note role='footnotetext' mark='#mark' xml:id='#id'>#2</ltx:note>",
    alias => "\\footnotetext",
    mode => "internal_vertical",
    sizer => sub[_whatsit] { Ok(out_of_line_size()) },
    properties => sub [args] {
      let mark: Stored = match args[0].as_ref() {
        Some(m) => m.clone().into(),
        None => digest_text(Tokens!(T_CS!("\\thefootnote")))?.into(),
      };
      let mut props = SymHashMap::default();
      props.insert("mark", mark);
      Ok(props)
    });
  // Perl L306: same Tag-afterClose hook as latex_constructs.rs:3195
  Tag!("ltx:note", after_close => sub[doc, node] { relocate_footnote(doc, node)?; });

  // Bibliography — Perl L355-500
  // Complex Perl closure system for reference formatting
  // Perl L359, L456: amsppt extends ltx:biblist + ltx:bibblock with
  // autoOpen so a bibitem child without an explicit \begin{biblist}
  // wrapper still nests correctly. Core latex_constructs already sets
  // auto_close on biblist/bibblock; here we add auto_open on top to
  // reach amsppt's documented spec.
  Tag!("ltx:biblist",  auto_open => true, auto_close => true);
  Tag!("ltx:bibblock", auto_open => true, auto_close => true);

  // Perl amsppt.sty.ltxml L167-168, L358: auto_close on theorem/proof/
  // bibliography so AmSTeX's implicit structure (no explicit \end) still
  // closes on the next block-level open. AmSTeX documents rely on this
  // because the top-level CSes like \proclaim and \demo don't pair with
  // \end markers. Without these, a `\proclaim` followed by a top-level
  // paragraph would try to nest the paragraph inside the theorem.
  Tag!("ltx:theorem",      auto_close => true);
  Tag!("ltx:proof",        auto_close => true);
  Tag!("ltx:bibliography", auto_close => true);
  // Perl L306 also registers `Tag('ltx:note', afterClose => \&relocate
  // Footnote)` — the closure walks the node tree to re-parent stray
  // footnotes onto their originating paragraph. Deferred: requires the
  // full relocateFootnote infra. No amsppt test in the suite, so leaving
  // note-handling unported is acceptable for now.

  // Perl amsppt.sty.ltxml L457-458: token-valued \holdoverbox register
  // and 1-arg \holdover{#1} no-op. AmSTeX bib entries use \holdover{...}
  // to bounce a partial field to the next entry; the token register
  // accumulates the held tokens across the bib-block. Rust doesn't run
  // the accumulation (stubbed), but both CSes must still resolve so
  // bibliographies using \holdover don't hit undefined-CS.
  DefRegister!("\\holdoverbox" => Tokens!());
  def_macro_noop("\\holdover{}")?;

  // Bibliography — full Perl-faithful port of amsppt.sty.ltxml L340-495.
  //
  // Architecture: AmS-TeX bibliography uses field-marker macros
  // (`\key`, `\by`, `\paper`, `\jour`, etc.) that each terminate the
  // previous field via `\@end@bibfield` and start the next via
  // `\@bibfield{<name>}`. `\@bibfield` digests the field up to the next
  // `\@end@bibfield` and stores it under `amsbibitem@<field>` (below).
  // After all fields are read, `\endref` calls
  // `\@fill@bibitem` which reads the captured fields back from state
  // and emits formatted output via `\@bibitem@field` and `\@bibitem@tag`
  // constructors.
  //
  // The `\@auto@Refs` indirection lets bare `\ref … \endref` work
  // outside an explicit `\Refs … \endRefs` wrapper by auto-opening the
  // bibliography on first invocation, then redefining `\@auto@Refs`
  // empty so subsequent `\ref`s don't re-open.
  NewCounter!("@bibitem", "bibliography", idprefix => "bib");
  DefMacro!("\\the@bibitem", "\\number\\c@@bibitem");
  // Perl L338: id resolves to <docid>.bib if document has an id,
  // else just "bib".
  DefMacro!("\\the@lx@bibliography@ID",
    "\\ifx.\\thedocument@id.\\thedocument@id.bib\\else bib\\fi");

  // Perl L340-348: \@auto@Refs / \Refs / \endRefs. `\Refs` sets the list in a group and a font of its own (:870, :874),
  // which no font left on by the body reaches (math0404177); `\endRefs` closes that group and no other (math9204232,
  // math9410218). A `\ref` without `\Refs` opens none.
  DefMacro!("\\@auto@Refs", "\\lx@amsppt@auto@Refs");
  RawTeX!(r"\def\lx@amsppt@auto@Refs{\@Refs\def\@auto@Refs{}}
\def\lx@amsppt@refs@level{-1}
\def\lx@amsppt@Refs{\def\@auto@Refs{}\begingroup\edef\lx@amsppt@refs@level{\the\currentgrouplevel}\refsfont@\@Refs}
\def\lx@amsppt@end@Refs{\end@Refs \ifnum\lx@amsppt@refs@level=\currentgrouplevel\endgroup\fi
  \def\@auto@Refs{\lx@amsppt@auto@Refs}}");
  DefMacro!("\\Refs", "\\add@missing\\endroster\\add@missing\\endproclaim\\lx@amsppt@Refs");
  // (amsppt.sty:874: its `\par` closes a reference left open, `\add@missing\endref` there)
  DefMacro!("\\endRefs", "\\add@missing\\endref\\lx@amsppt@end@Refs");
  // The bibliography is back matter, at the place of amsppt's top unit (`\specialhead`'s chapter): amsppt.sty:862-869 sets
  // `\Refs` as a head, so it closes the open heads (as LaTeX's, latex_constructs.pool.ltxml:3935-3946) instead of
  // nesting in the last one, and a heading unit before it heads it (`absorb_bibliography_heading`; math0304264).
  DefConstructor!("\\@Refs",
    "<ltx:bibliography xml:id='#id'>\
       <ltx:title>References</ltx:title>\
       <ltx:biblist>",
    properties => sub[_args] {
      let id_str = digest_text(Tokens!(T_CS!("\\the@lx@bibliography@ID")))?
        .to_string();
      let mut props = SymHashMap::default();
      props.insert("id", Stored::String(pin(&id_str)));
      props.insert("backmatterelement", Stored::String(pin("ltx:chapter")));
      props.insert("backmatterself", Stored::String(pin("ltx:bibliography")));
      Ok(props)
    },
    before_construct => sub[document, whatsit] {
      latexml_engine::latex_constructs::adjust_backmatter_element(document, whatsit)?;
    });
  DefConstructor!("\\end@Refs", "</ltx:bibliography>");

  // Perl L375-379: `\@bibitem` / `\@bibblock` constructors. RefStepID
  // assigns `xml:id` from the @bibitem counter.
  DefConstructor!("\\@bibitem", "<ltx:bibitem xml:id='#id'>",
    properties => sub[_args] { ref_step_id("@bibitem") });
  DefConstructor!("\\@end@bibitem", "</ltx:bibitem>");
  DefConstructor!("\\@bibblock", "<ltx:bibblock>");
  DefConstructor!("\\@end@bibblock", "</ltx:bibblock>");

  // A field is digested up to the next field's `\@end@bibfield`, as amsppt.sty:956-965 `\makerefbox` sets it in a box
  // (`\setbox\curbox\vbox\bgroup`), its assignments executed; it is kept when it has ink (`\ifdim\wd\@ne>\z@`, below)
  // and printed by `\lx@amsppt@field`. Perl's `XUntil` read (L439-446) expands it, and a `\global\@fwdreftrue` in it is
  // read as a conditional (KNOWN_PERL_ERRORS #1298; math0610862's `\noOf`, math0205237).
  DefPrimitive!("\\@bibfield{}", sub[(field)] {
    // (a marker inside a box, `\@end@bibfield`)
    if lookup_bool("amsbibitem@inert") {
      assign_value("amsbibitem@inert", Stored::Bool(false), Some(Scope::Global));
      return Ok(Vec::new());
    }
    let field = field.to_string();
    assign_value("amsbibitem@nofrills@here", Stored::Bool(false), Some(Scope::Global));
    let depth = lookup_int("amsbibitem@depth") + 1;
    assign_value("amsbibitem@depth", Stored::Int(depth), Some(Scope::Global));
    assign_value("amsbibitem@ended", Stored::Int(0), Some(Scope::Global));
    begin_mode("restricted_horizontal")?;
    assign_value("amsbibitem@open", Stored::Bool(true), None);
    let mut body = digest_next_body(Some(T_CS!("\\@end@bibfield")))?;
    end_mode("restricted_horizontal")?;
    assign_value("amsbibitem@depth", Stored::Int(depth - 1), Some(Scope::Global));
    // A field the input ended in (a stray `\key` after `\Refs`: math9204232; a `\ref` the document ends in) is printed
    // where it stands: what it holds was the rest of the document. Its "expected" Warning counts it.
    if lookup_int("amsbibitem@ended") != depth {
      return Ok(body);
    }
    // (the field's spaces and paragraph ends at either end, as Perl trims its tokens; TeX's `\endgraf` and
    // `\unskip\unskip`)
    let trimmed = |d: &Digested| is_spacing_item(d) || is_par_item(d);
    while body.last().is_some_and(trimmed) {
      body.pop();
    }
    let lead = body.iter().take_while(|d| trimmed(d)).count();
    body.drain(..lead);
    if lookup_bool("amsbibitem@nofrills@here") {
      assign_value(&format!("amsbibitem@{field}@nofrills"), Stored::Bool(true), None);
    }
    // (TeX keeps a box of width; ink is kept here: a rule, `\bysame`'s `\hrulefill`, but no blank space. Text first,
    // the cheap test.)
    if body.iter().any(typesets_content) || !body.iter().all(leaves_no_ink) {
      let mut value = vec![T_CS!("\\lx@amsppt@field")];
      value.extend(braced_name(&field));
      assign_value(&format!("amsbibitem@{field}"), Stored::Tokens(Tokens::new(value)), None);
      assign_value(&format!("amsbibitem@{field}@boxes"), Stored::VecDigested(body), None);
    }
    Ok(Vec::new())
  });
  // (Perl L447 `\relax`; the depth of the field it ends, for `\@bibfield`.) A field marker met inside a group the field
  // opened: TeX's `\makerefbox` `\egroup` closes that group, not the field's box, and loses the field (`\by {\smc A.
  // Author\paper …}`). Here a `{` or `\begingroup` is closed first, as tex.web §1064 `off_save` inserts its closer; inside
  // a box the marker's field is read as part of the box, its words kept. Either with a Warning.
  DefPrimitive!("\\@end@bibfield", {
    while lookup_bool("amsbibitem@open") && !is_value_bound("amsbibitem@open", Some(0)) {
      let Some(closer) = off_save_closer() else {
        let next = read_token()?;
        let marker = next == Some(T_CS!("\\@bibfield"));
        if let Some(next) = next {
          unread_one(next);
        }
        if marker {
          Warn!("unexpected", "\\@end@bibfield", "A reference field marker inside a box; its field stays in the box");
          assign_value("amsbibitem@inert", Stored::Bool(true), Some(Scope::Global));
          return Ok(Vec::new());
        }
        break;
      };
      Warn!("unexpected", "\\@end@bibfield", s!("A reference field ends inside a group it opened; inserting {}",
        if closer == T_END!() { "}" } else { "\\endgroup" }));
      // (a `}` ends the `{` group's own digestion, which then reads this marker again)
      if closer == T_END!() {
        unread(Tokens!(closer, T_CS!("\\@end@bibfield")));
        return Ok(Vec::new());
      }
      invoke_token(&closer)?;
    }
    assign_value("amsbibitem@ended", Stored::Int(lookup_int("amsbibitem@depth")), Some(Scope::Global));
  });
  // The field `\@bibfield` set, where `\@fill@bibitem` prints it (amsppt.sty:1053-1066 `\unhbox`).
  DefPrimitive!("\\lx@amsppt@field{}", sub[(field)] {
    match remove_value(&format!("amsbibitem@{field}@boxes")) {
      Some(Stored::VecDigested(boxes)) => Ok(boxes),
      _ => Ok(Vec::new()),
    }
  });
  // amsppt.sty:877 `\nofrills` in a reference marks the field being filled (`\xdef\nofrills@list{…\do\curbox}`);
  // elsewhere it is the AmSTeX pool's no-op (amstex.rs).
  DefPrimitive!("\\lx@amsppt@nofrills", {
    assign_value("amsbibitem@nofrills@here", Stored::Bool(true), Some(Scope::Global));
  });

  // Perl L442-445: \@bibitem@field / \@bibitem@tag constructors.
  DefConstructor!("\\@bibitem@field{}{}",
    "<ltx:text class='#class' _noautoclose='1'>#2</ltx:text>",
    enter_horizontal => true,
    properties => sub [args] {
      let field_name = args[0].as_ref().map(|d| d.to_string()).unwrap_or_default();
      let class_str = format!("ltx_bib_{}", field_name);
      let mut props = SymHashMap::default();
      props.insert("class", Stored::String(pin(&class_str)));
      Ok(props)
    });
  // Perl L445.
  DefConstructor!("\\@bibitem@tag{}",
    "^key='#1'<ltx:tags><ltx:tag role='refnum'>#1</ltx:tag></ltx:tags>");

  // Perl L381-424: `\@fill@bibitem` — emits the formatted bib entry by
  // reading captured `amsbibitem@*` fields from state and building
  // Invocation tokens for `\@bibitem@tag` and `\@bibitem@field` per the
  // case dispatch (book / paper-in-book / paper-in-journal / random).
  DefMacro!("\\@fill@bibitem", sub[_args] {
    fn lookup_field(field: &str) -> Option<Tokens> {
      match lookup_value(&format!("amsbibitem@{}", field)) {
        Some(Stored::Tokens(t)) => Some(t),
        _ => None,
      }
    }
    // A field printed is emptied, as `\unhbox` empties its box (amsppt.sty:1053-1066 `\ppunbox@`): fields an `\endref`
    // printed outside a reference (after a blank line closed it) are not printed again by the next one.
    fn take_field(field: &str) -> Option<Tokens> {
      match remove_value(&format!("amsbibitem@{field}")) {
        Some(Stored::Tokens(t)) => Some(t),
        _ => None,
      }
    }

    // The entry as amsppt.sty's `\endref@` (:1001-1052) sets it, field by field (`\ppunbox@`, :1053-1066). `bare` is
    // TeX's `\lastkern` of -1sp: the next field's punctuation is dropped. `\endref@` opens with it (`\kern-\tw@
    // sp\kern\m@ne sp`), so the first field printed has none (a reference without `\by` opened ", Title"; a
    // `\moreref` part ", Second Paper"), and a `\nofrills` field (`\frills@{#4\eat@}{\kern\m@ne sp}`) leaves it after
    // itself, its own frills dropped: `\transl\nofrills English transl., \jour …` is "English transl., Soviet Math.
    // Dokl.", not "English transl.,, Soviet Math. Dokl." (math0406143, 41 references).
    // `start` is TeX's further -2sp kern there (`\prespace@` = `\ignorespaces`): the first field printed has no space
    // before it either (a `\moreref` part's bibblock opened with one).
    struct Fill {
      body: Vec<Token>,
      bare: bool,
      start: bool,
    }
    impl Fill {
      // Append `\@bibitem@field{<field>}{<value>}` invocation.
      fn push_field(&mut self, field: &str, value: Tokens) {
        self.body.push(T_CS!("\\@bibitem@field"));
        self.body.extend(braced_name(field));
        self.body.push(T_BEGIN!());
        self.body.extend(value.unlist());
        self.body.push(T_END!());
      }
      // Perl `ppunbox` — emit `[punct][pre]<field>[post]` if non-empty; for a `\nofrills` field, a space for
      // `[pre]` and no `[post]` (`\frills@{#2\eat@}\space`, `\frills@{#4\eat@}`).
      fn pp(&mut self, punct: Option<&str>, pre: Option<Tokens>, field: &str, post: Option<Tokens>) {
        let Some(value) = take_field(field) else { return };
        let nofrills = lookup_bool(&format!("amsbibitem@{field}@nofrills"));
        if let Some(p) = punct.filter(|_| !self.bare) {
          self.body.extend(Explode!(p));
        }
        let pre: Vec<Token> = match pre {
          Some(pre_tk) if !nofrills || pre_tk.is_empty() => pre_tk.unlist(),
          _ => vec![T_SPACE!()],
        };
        let skip = if self.start {
          pre.iter().take_while(|t| **t == T_SPACE!() || **t == T_CS!("\\space")).count()
        } else {
          0
        };
        self.body.extend(pre.into_iter().skip(skip));
        self.push_field(field, value);
        if let Some(post_tk) = post.filter(|_| !nofrills) {
          self.body.extend(post_tk.unlist());
        }
        self.bare = nofrills;
        self.start = false;
      }
      // Perl `commaunbox`: `ppunbox(',', '\space', <field>, undef)`.
      fn comma(&mut self, field: &str) {
        self.pp(Some(","), Some(Tokens!(T_CS!("\\space"))), field, None);
      }
    }
    let mut fill = Fill { body: Vec::new(), bare: true, start: true };

    // Tag at start (skip if this is a `\moreref` continuation).
    // (a reference without `\key` or `\no` has no label: amsppt.sty:1011 prints a set key box only; Perl L379's
    // `\the@bibitem`, a counter nothing steps, tagged each "0": 1609.00533, q-alg9707017, math-ph0103029)
    let is_moreref = take_field("moreref").is_some();
    if !is_moreref
      && let Some(tag_value) = [take_field("key"), take_field("refnum")].into_iter().flatten().next()
    {
      fill.body.push(T_CS!("\\@bibitem@tag"));
      fill.body.push(T_BEGIN!());
      fill.body.extend(tag_value.unlist());
      fill.body.push(T_END!());
    }
    // Authors / editors fallback (Perl L387-389; amsppt.sty:1006-1010, whose `(\edtext)` is the editors' frill).
    if lookup_field("authors").is_none()
      && let Some(eds) = lookup_field("editors") {
        let mut combined: Vec<Token> = eds.unlist();
        if !lookup_bool("amsbibitem@editors@nofrills") {
          // `\space(\edtext)` suffix.
          combined.push(T_CS!("\\space"));
          combined.push(T_OTHER!("("));
          combined.push(T_CS!("\\edtext"));
          combined.push(T_OTHER!(")"));
        }
        assign_value("amsbibitem@authors",
          Stored::Tokens(Tokens::new(combined)), None);
        // amsppt.sty:1006-1010 sets the editors in the authors' place with `\unhbox\edbox@`, which empties their box:
        // they print once. Left set, the book branch printed them again, its `\nofrills` eating the comma after them
        // ("J. Editor, ed., Book10 J. Editor, ed. Pub10"; Perl L381-382 the same duplicate). Guard
        // `perfect_kernel_batch68r::amsppt_transl_nofrills_drops_the_frills` (its editors-only book).
        remove_value("amsbibitem@editors");
        remove_value("amsbibitem@editors@nofrills");
      }
    // The text before a part's first field (`\@bibfield{random}`): a `\moreref`'s or `\transl`'s (amsppt.sty:1076-1088)
    // is boxed in `\morerefbox@`, which `\endref@` prints first (amsppt.doc:2401-2410; math0002213's "English
    // translation:" before the translation's journal), and the fields after it are printed as for any reference. A
    // `\ref`'s goes to box 0 (:886-898 `\setbox\z@\vbox`), which amsppt never prints; it is author text, kept as Perl
    // keeps it, after the fields with a comma (below; math0703285's `\ref{CH}` was glued to the authors, "CHA. Casson").
    // Perl's binding (L398-429) printed that text in place of the journal fields and dropped them: the translation's
    // journal, volume, year and pages in every `\transl` reference (math0002213, math-ph0003008, math0003031;
    // KNOWN_PERL_ERRORS #817). Guards `perfect_kernel_batch68r::amsppt_transl_continues_the_reference`,
    // `…::amsppt_transl_nofrills_drops_the_frills`.
    if is_moreref {
      fill.comma("random");
    }
    fill.pp(None, None, "authors", None);

    // The kind of reference is amsppt.sty's `\ifbook@`/`\ifprocpaper@`, which `\jour`, `\book` and `\inbook` set
    // (:919-936) and only `\ref` resets (:897): a `\moreref`/`\transl` part that names none is printed as the part
    // before it (math0111124's `\book … \transl English transl. \publ … \bookinfo Grundlehren …`), one that names one
    // as that (hep-th9812173's `\book … \moreref \paper … \jour …`). Perl's `\moreref` closes the reference's group, and
    // a book's continuation, read as a journal article, lost its `\bookinfo` (KNOWN_PERL_ERRORS #817).
    let own = |field: &str| lookup_field(field).is_some();
    let (is_book, is_inbook) = if is_moreref && !(own("book") || own("inbook") || own("journal")) {
      (lookup_bool("amsbibitem@kind@book"), lookup_bool("amsbibitem@kind@inbook"))
    } else {
      (own("book"), own("inbook"))
    };
    assign_value("amsbibitem@kind@book", Stored::Bool(is_book), Some(Scope::Global));
    assign_value("amsbibitem@kind@inbook", Stored::Bool(is_inbook), Some(Scope::Global));

    // (the `~` after "vol.", "pp.", "no." is the active tie of Perl's `Tokenize('\space\pagestext~')`: an other-catcode
    // `~` was printed as a tilde, "pp.˜414–452", in every amsppt reference with pages — math0002213)
    if is_book {
      // Case 1: Book.
      fill.comma("book");
      fill.comma("bookinfo");
      fill.pp(None, Some(Tokens!(T_CS!("\\space"), T_OTHER!("("))),
         "proceedingsinfo", Some(Tokens!(T_OTHER!(")"))));
      fill.pp(Some(","), Some(Tokens!(T_CS!("\\space"),
        T_OTHER!("v"), T_OTHER!("o"), T_OTHER!("l"), T_OTHER!("."), T_ACTIVE!('~'))),
         "volume", None);
      fill.pp(None, Some(Tokens!(T_CS!("\\space"), T_OTHER!("("))),
         "editors",
         Some(Tokens!(T_OTHER!(","), T_CS!("\\space"), T_CS!("\\edtext"), T_OTHER!(")"))));
      fill.comma("publisher");
      fill.comma("publisheraddr");
      fill.comma("year");
      fill.pp(Some(","),
         Some(Tokens!(T_CS!("\\space"), T_CS!("\\pagestext"), T_ACTIVE!('~'))),
         "pages", None);
    } else {
      // Case 2: Paper.
      fill.comma("paper");
      fill.comma("paperinfo");
      if is_inbook {
        // Case 2a: Paper in book.
        fill.comma("inbook");
        fill.pp(None, Some(Tokens!(T_CS!("\\space"), T_OTHER!("("))),
           "proceedingsinfo", Some(Tokens!(T_OTHER!(")"))));
        fill.pp(None, Some(Tokens!(T_CS!("\\space"), T_OTHER!("("))),
           "editors",
           Some(Tokens!(T_OTHER!(","), T_CS!("\\space"), T_CS!("\\edtext"), T_OTHER!(")"))));
        fill.comma("bookinfo");
        fill.pp(Some(","),
           Some(Tokens!(T_CS!("\\space"), T_CS!("\\voltext"), T_ACTIVE!('~'))),
           "volume", None);
        fill.comma("publisher");
        fill.comma("publisheraddr");
        fill.comma("year");
        fill.pp(Some(","),
           Some(Tokens!(T_CS!("\\space"), T_CS!("\\pagestext"), T_ACTIVE!('~'))),
           "pages", None);
      } else {
        // Case 2b: Paper in journal.
        fill.comma("journal");
        fill.pp(None, Some(Tokens!(T_CS!("\\space"))), "volume", None);
        fill.pp(None, Some(Tokens!(T_CS!("\\space"), T_OTHER!("("))),
           "year", Some(Tokens!(T_OTHER!(")"))));
        fill.pp(Some(","),
           Some(Tokens!(T_CS!("\\space"), T_CS!("\\issuetext"), T_ACTIVE!('~'))),
           "issue", None);
        fill.comma("publisher");
        fill.comma("publisheraddr");
        fill.comma("pages");
      }
    }
    // (a `\ref`'s text before its first field, after the fields: above)
    if !is_moreref {
      fill.comma("random");
    }
    fill.comma("finalinfo");
    fill.pp(None, Some(Tokens!(T_CS!("\\space"), T_OTHER!("("))),
       "note", Some(Tokens!(T_OTHER!(")"))));
    // (`\finalpunct`, :1047-1048: no period after a `\nofrills` field)
    if !fill.bare {
      fill.body.push(T_OTHER!("."));
    }
    fill.bare = false;
    fill.pp(None, Some(Tokens!(T_CS!("\\space"), T_OTHER!("("))),
       "language", Some(Tokens!(T_OTHER!(")"))));
    fill.comma("mathreview");
    fill.body.push(T_CS!("\\defaultreftexts"));

    Ok(Tokens::new(fill.body))
  });

  // Perl L367-373: `\ref` / `\endref` / `\moreref` orchestrate
  // capturing-then-emitting a bibitem.
  // amsppt.sty:886-889: a reference opens with `\par` and, inside it, `\par` is `\add@missing\endref`, so a blank line
  // or the next `\ref` closes a reference left open, with an Error, its fields kept (the `\par` that opens one is
  // `\add@missing\endref` here: in the bibliography's vertical list it ends nothing else). `\newline` is amstex.tex:215's line
  // break there, not the pool's `\par` (math0003031's URL on a line of its own).
  DefMacro!("\\lx@amsppt@ref@group",
    "\\begingroup\\def\\envir@end{\\endref}\\def\\par{\\add@missing\\endref}\\let\\newline\\\\\
     \\let\\nofrills\\lx@amsppt@nofrills");
  DefMacro!("\\ref",
    "\\add@missing\\endref\\@auto@Refs\\lx@amsppt@ref@group\\@bibitem\\@bibfield{random}");
  DefMacro!("\\endref",
    "\\@end@bibfield\\@fill@bibitem\\@end@bibitem\\endgroup");
  DefMacro!("\\moreref",
    "\\@end@bibfield\\@fill@bibitem\\@end@bibblock\\endgroup\
     \\lx@amsppt@ref@group\\@bibblock\\@bibfield{moreref}nonempty\\@end@bibfield\
     \\@bibfield{random}");
  // amsppt.sty:1088 `\def\transl{\moreref}` (amsppt.doc:2578-2585: "for setting translation information", a
  // reference's translation as a further part of it, `\transl English translation: \jour …`). Perl's binding leaves it
  // out (amsppt.sty.ltxml:489 `# \transl ????`): undefined in math0002213, math-ph0003008, math0003031
  // (KNOWN_PERL_ERRORS #815). Guard `perfect_kernel_batch68r::amsppt_transl_continues_the_reference`.
  DefMacro!("\\transl", "\\moreref");

  // Perl L460-493: field-marker macros — each terminates the current
  // field and opens the next. The trailing `\it`/`\bf` for paper/book/
  // vol is the field's first, digested with it (amsppt.sty's `\makerefbox` #3).
  DefMacro!("\\key",       "\\@end@bibfield\\@bibfield{key}");
  DefMacro!("\\no",        "\\@end@bibfield\\@bibfield{refnum}");
  DefMacro!("\\by",        "\\@end@bibfield\\@bibfield{authors}");
  DefMacro!("\\bysame",    "\\by  ---");
  Let!("\\manyby", "\\by");
  DefMacro!("\\ed",        "\\@end@bibfield\\@bibfield{editors}");
  DefMacro!("\\eds",       "\\gdef\\edtext{eds.}\\@end@bibfield\\@bibfield{editors}");
  DefMacro!("\\paper",     "\\@end@bibfield\\@bibfield{paper}\\it");
  DefMacro!("\\paperinfo", "\\@end@bibfield\\@bibfield{paperinfo}");
  DefMacro!("\\inbook",    "\\@end@bibfield\\@bibfield{inbook}");
  DefMacro!("\\book",      "\\@end@bibfield\\@bibfield{book}\\it");
  DefMacro!("\\bookinfo",  "\\@end@bibfield\\@bibfield{bookinfo}");
  DefMacro!("\\procinfo",  "\\@end@bibfield\\@bibfield{proceedingsinfo}");
  DefMacro!("\\finalinfo", "\\@end@bibfield\\@bibfield{finalinfo}");
  DefMacro!("\\jour",      "\\@end@bibfield\\@bibfield{journal}");
  DefMacro!("\\vol",       "\\@end@bibfield\\@bibfield{volume}\\bf");
  DefMacro!("\\issue",     "\\@end@bibfield\\@bibfield{issue}");
  DefMacro!("\\yr",        "\\@end@bibfield\\@bibfield{year}");
  DefMacro!("\\page",      "\\gdef\\pagestext{p.}\\@end@bibfield\\@bibfield{pages}");
  DefMacro!("\\pages",     "\\@end@bibfield\\@bibfield{pages}");
  DefMacro!("\\lang",      "\\@end@bibfield\\@bibfield{language}");
  DefMacro!("\\publ",      "\\@end@bibfield\\@bibfield{publisher}");
  // (the field `\@fill@bibitem` prints, `publisheraddr`: Perl's `\publaddr` stored `publisheraddress`, which nothing
  // reads, and every publisher's address was lost — math0111124's "Moscow", "Berlin etc."; KNOWN_PERL_ERRORS #818)
  DefMacro!("\\publaddr",  "\\@end@bibfield\\@bibfield{publisheraddr}");
  DefMacro!("\\miscnote",  "\\@end@bibfield\\@bibfield{note}");
  DefMacro!("\\toappear",  "\\miscnote to appear");
  DefMacro!("\\MR",        "\\@end@bibfield\\@bibfield{mathreview}MR ");
  DefMacro!("\\AMSPPS",    "\\@end@bibfield\\@bibfield{ams-preprint}AMS-PPS ");
  DefMacro!("\\CMP",       "\\@end@bibfield\\@bibfield{CMP}CMP ");

  // amsppt.sty:910-965: a document's own field command, `\def\paper{\makerefbox\paper\paperbox@\it}`, fills the field
  // of its command, else of its box (`\no` and `\key` share one, as `\book` and `\inbook`; math0312500).
  RawTeX!(r"\newbox\keybox@ \newbox\bybox@ \newbox\paperbox@ \newbox\paperinfobox@ \newbox\jourbox@ \newbox\issuebox@
\newbox\yrbox@ \newbox\pagesbox@ \newbox\edbox@ \newbox\bookbox@ \newbox\bookinfobox@ \newbox\publbox@
\newbox\publaddrbox@ \newbox\procinfobox@ \newbox\finalinfobox@ \newbox\miscnotebox@ \newbox\langbox@
\newbox\volbox@ \newbox\MRbox@ \newif\ifbook@ \newif\ifprocpaper@");
  DefMacro!("\\makerefbox{}{}{}", sub[(command, register, start)] {
    let mut out = vec![T_CS!("\\@end@bibfield"), T_CS!("\\@bibfield")];
    out.extend(braced_name(refbox_field(&command.to_string(), &register.to_string(), &start)));
    out.extend(start.unlist());
    Ok(Tokens::new(out))
  });

  // Miscellaneous — Perl L480-500
  def_macro_noop("\\nologo")?;
  def_macro_noop("\\NoBlackBoxes")?;

  // AmSTeX pool compatibility stubs — Perl AmSTeX.pool.ltxml L75-114.
  // amsppt.sty (Perl) implicitly loads the AmSTeX pool, which provides
  // these as author-ignorable no-ops. Rust doesn't port AmSTeX pool
  // (~30% ported per L10 comment), so documents using bare amsppt risk
  // undefined-CS on these formatting controls. Adding as empty stubs
  // keeps documents compile without altering XML output.
  def_macro_noop("\\NoPageNumbers")?;
  def_macro_noop("\\BlackBoxes")?;
  // (`\TagsAsMath`/`\TagsAsText` are the pool's own switches, amstex.tex:590-593, which `\tag` reads.)
  // (`\TagsOnLeft`/`\TagsOnRight` are the pool's, amstex.tex:587-590, which choose the tags' side.)
  def_macro_noop("\\CenteredTagsOnSplits")?;
  def_macro_noop("\\TopOrBottomTagsOnSplits")?;
  def_macro_noop("\\LimitsOnInts")?;
  def_macro_noop("\\NoLimitsOnInts")?;
  def_macro_noop("\\LimitsOnNames")?;
  def_macro_noop("\\NoLimitsOnNames")?;
  def_macro_noop("\\LimitsOnSums")?;
  def_macro_noop("\\NoLimitsOnSums")?;
  def_macro_noop("\\UseAMSsymbols")?;
  def_macro_noop("\\loadbold")?;
  def_macro_noop("\\loadeufb")?;
  def_macro_noop("\\loadeufm")?;
  def_macro_noop("\\loadeurb")?;
  def_macro_noop("\\loadeurm")?;
  def_macro_noop("\\loadeusb")?;
  def_macro_noop("\\loadeusm")?;
  def_macro_noop("\\loadmathfont")?;
  def_macro_noop("\\loadmsam")?;
  def_macro_noop("\\loadmsbm")?;
  def_macro_noop("\\boldnotloaded{}")?;
  def_macro_noop("\\galleys")?;
  // Perl AmSTeX.pool L114: \flushpar = \par\noindent
  DefMacro!("\\flushpar", "\\par\\noindent");

  // Page-layout no-ops — Perl AmSTeX.pool L116-119.
  def_macro_noop("\\pagewidth{Dimension}")?;
  def_macro_noop("\\pageheight{Dimension}")?;
  def_macro_noop("\\hcorrection{Dimension}")?;
  def_macro_noop("\\vcorrection{Dimension}")?;

  // Perl L186: \tie = \unskip\nobreak\␣ (non-breaking space with
  // preceding skip-absorption).
  DefMacro!("\\tie", "\\unskip\\nobreak\\ ");

  // Perl L299-300: math superscript accents via manual ^{...}.
  // Siblings \spcheck/\sptilde are already in Rust plain_base.
  DefMacro!("\\spacute", "^{'}");
  DefMacro!("\\spgrave", "^{`}");

  // Perl L256-257: set-braces via \overbrace/\underbrace with the
  // "label" part from before `\to` as superscript/subscript.
  DefMacro!("\\oversetbrace Until:\\to {}",  "\\overbrace{#2}^{#1}");
  DefMacro!("\\undersetbrace Until:\\to {}", "\\underbrace{#2}^{#1}");

  // (`\thickfrac`, `\thickfracwithdelims`, `\Cal`, `\italic`, `\slanted`, `\boldkey`, `\topsmash`, `\botsmash`,
  // `\textfonti` and `\textfontii` are the pool's: stubs of theirs here set `\Cal E` in italic, math9405204.)

  // Perl AmSTeX.pool L34: \AmSTeX — logo constructor; render as plain text.
  DefMacro!("\\AmSTeX", "AMSTeX");
  // Perl L175-184: page/line/math break hints — all empty (layout-only).
  def_macro_noop("\\bigpagebreak")?;
  def_macro_noop("\\allowlinebreak")?;
  def_macro_noop("\\allowmathbreak")?;
  def_macro_noop("\\allowdisplaybreak")?;
  def_macro_noop("\\allowdisplaybreaks")?;
  // Perl L395: \botaligned = \aligned[b] (bottom-vertically-aligned).
  DefMacro!("\\botaligned", "\\lx@ams@aligned[b]");

  // Perl L173-182: more layout-hint empty stubs.
  def_macro_noop("\\smallpagebreak")?;
  def_macro_noop("\\medpagebreak")?;
  def_macro_noop("\\mathbreak")?;
  def_macro_noop("\\nomathbreak")?;
  def_macro_noop("\\nomultlinegap")?;
  def_macro_noop("\\MultlineGap Dimension")?;

  // Perl L350-353: top/bot shave — pass-through text wrappers
  // (Perl DefConstructor with enterHorizontal, flattened to DefMacro
  // identity since the wrapper is decorative).
  def_macro_identity("\\botshave{}")?;
  def_macro_identity("\\topshave{}")?;

  // Perl L354: \pretend Until:\haswidth {body} — body is #1 up through
  // \haswidth, then {width} follows. Drop the width spec, keep body.
  def_macro_identity("\\pretend Until:\\haswidth {}")?;

  // Perl L303-308: spdddot / spddddot / spbar / spvec / spbreve —
  // math superscript accents (siblings of existing \spcheck/\sptilde/
  // \spacute/\spgrave). Complete the family.
  DefMacro!("\\spdddot", "^{...}");
  DefMacro!("\\spddddot", "^{....}");
  DefMacro!("\\spbar", "^{-}");
  DefMacro!("\\spvec", "^{\\rightarrow}");

  // Perl L348, L356, L393, L456-458: more empty stubs and aliases.
  def_macro_noop("\\ResetBuffer")?;
  def_macro_noop("\\snug")?;
  def_macro_noop("\\printoptions")?;
  def_macro_noop("\\showallocations")?;
  def_macro_noop("\\syntax")?;
  // Perl L393: \topaligned = \aligned[t] (sibling of \botaligned).
  DefMacro!("\\topaligned", "\\lx@ams@aligned[t]");

  // Perl L349: \shave{#1} → #1 (sibling of \botshave/\topshave).
  def_macro_identity("\\shave{}")?;

  // (Perl amsppt.sty.ltxml L460-495 \@bibfield/\@end@bibfield/\key/\no/
  // \inbook/\procinfo/\MR/\AMSPPS/\CMP are now defined above in the
  // Perl-faithful bibliography port — no duplicate stubs needed here.)

  // Perl L169: \spreadlines {Dimension} — line-spacing dimension
  // consumer, no output (DefConstructor with empty emission).
  def_macro_noop("\\spreadlines{}")?;
  // Perl L360: \spreadmatrixlines Dimension — same shape, Dimension
  // param.
  def_macro_noop("\\spreadmatrixlines Dimension")?;


  DefMacro!("\\redefine", "\\def");
  DefMacro!("\\define", "\\def");

  // Identity / version metadata — Perl amsppt.sty.ltxml L33-35 (L29-32 at the top, the reload guard).
  DefMacro!("\\styname", "AMSPPT");
  DefMacro!("\\styversion", "\\fileversion");
  DefMacro!("\\plainend", "\\end");

  // Page-layout no-ops — Perl L40-52. Running-head tokens + page-contents
  // are TeX plain-format hooks with no LaTeXML analogue; swallow their
  // args.
  def_macro_noop("\\leftheadline")?;
  def_macro_noop("\\rightheadline")?;
  // Round-34 surpass-Perl: \leftheadtext/\rightheadtext carry author
  // text for running heads; \cvolyear/\issueinfo are journal metadata.
  DefMacro!("\\leftheadtext{}",
    "\\lx@add@frontmatter{ltx:note}[role=lefthead]{#1}");
  DefMacro!("\\rightheadtext{}",
    "\\lx@add@frontmatter{ltx:note}[role=righthead]{#1}");
  Let!("\\flheadline", "\\hfil");
  Let!("\\frheadline", "\\hfil");
  def_macro_noop("\\headmark{}")?;
  def_macro_noop("\\pagecontents")?;
  DefMacro!("\\cvolyear{}",
    "\\lx@add@frontmatter{ltx:note}[role=cvolyear]{#1}");
  DefMacro!("\\issueinfo{}{}{}{}",
    "\\lx@add@frontmatter{ltx:note}[role=issueinfo]{#1 #2 #3 #4}");
  def_macro_noop("\\NoRunningHeads")?;
  def_macro_noop("\\Monograph")?;

  // Per-field "pre" hooks — Perl L90-95. No-ops; user can `\def` to override.
  Let!("\\pretitle", "\\relax");
  Let!("\\preauthor", "\\relax");
  Let!("\\preaffil", "\\relax");
  Let!("\\predate", "\\relax");
  Let!("\\preabstract", "\\relax");
  Let!("\\prepaper", "\\relax");

  // AMS Fonts + QED — Perl L320-330. `\rom` drops its arg into rm.
  // `\qed` emits `\ltx@qed`, which is isMath-aware (end-of-proof symbol).
  // `\tildechar` is the amsppt literal `~` in typewriter (bibliography
  // key separator).
  DefMacro!("\\rom{}", "{\\rm #1}");
  def_macro_noop("\\PSAMSFonts")?;
  RawTeX!("\\newif\\ifPSAMSFonts\\PSAMSFontstrue");
  DefMacro!("\\qed", "\\ltx@qed");
  DefConstructor!(
    "\\ltx@qed",
    "?#isMath(<ltx:XMTok role='PUNCT'>\u{220E}</ltx:XMTok>)(\u{220E})",
    reversion => "\\qed"
  );
  // Perl L327: DefPrimitiveI('\tildechar', undef, "~", font => { family => 'typewriter' })
  // — emits a literal `~` other-token in typewriter family, immediately during
  // digestion, with no expansion. Prior Rust DefMacro!("\\tildechar",
  // "\\texttt{\\textasciitilde}") routed through textcomp's font dispatch,
  // changing both the CS class (macro vs primitive) and producing different
  // token structure (\texttt opens a bounded font scope; the literal `~` does
  // not). Restored to faithful primitive form.
  DefPrimitive!("\\tildechar", "~", font => { family => "typewriter" });
  def_macro_noop("\\breakcheck")?;
  // amsppt.sty:405 `{\rm\enspace}` (the prefix's space, :346 `\space` in the `\nofrills` form): a space. Perl's
  // `DefMacro('\usualspace', ' ')` (amsppt.sty.ltxml:322) tokenizes its body as a line holding only a space — an
  // empty line, so `\par` (Mouth.pm:324-326) — which in a frontmatter item is a line break (OXIDIZED_DESIGN_DIVERGENCES
  // #766; 0804.1078's `\subjclass\nofrills{… Classification}.\usualspace}`); KNOWN_PERL_ERRORS #984.
  DefMacro!(T_CS!("\\usualspace"), None, Tokens!(T_SPACE!()));
  DefMacro!("\\@", "@"); // Perl PR #2767
  // Perl L329: \normalparindent — zero-Dimension register. Without it,
  // `\the\normalparindent` fails on amsppt documents that probe it.
  DefRegister!("\\normalparindent" => Dimension::new(0));

  // References section — Perl L333, L361-365.
  DefMacro!("\\Refsname", "References");
  DefRegister!("\\refindentwd" => Dimension::new(0));
  def_macro_noop("\\refstyle{}")?;
  def_macro_identity("\\keyformat{}")?;
  def_macro_noop("\\refbreaks")?;
  // amsppt.sty:883-885, run where a reference ends (:1051): `\eds` and `\page` change the texts of theirs alone.
  RawTeX!(r"\def\defaultreftexts{\gdef\edtext{ed.}\gdef\pagestext{pp.}\gdef\voltext{vol.}\gdef\issuetext{no.}}
\defaultreftexts");

  // Perl L335: \cite for plain-AMSTeX documents.
  // amsppt is a plain-TeX style, so the latex cite machinery isn't
  // loaded; this DefConstructor provides the minimal cite→bibref
  // surface that \Refs/\bibitem pair against. amsppt.sty:847 `\rom{[…]}` is text: it starts the paragraph
  // (OXIDIZED_DESIGN_DIVERGENCES #1079).
  DefConstructor!("\\cite Semiverbatim",
    "<ltx:cite>[<ltx:bibref show='refnum' bibrefs='#1'/>]</ltx:cite>", enter_horizontal => true);

  // Head-toks and head-skip registers — Perl L44-45, L151-158. Token
  // registers for running-head content; eight length/glue registers
  // controlling head spacing. All default to zero — amsppt uses them
  // to drive its plain-format page layout, which LaTeXML ignores but
  // user code may still `\the...` or `\setlength` them.
  DefRegister!("\\leftheadtoks"        => Tokens!());
  DefRegister!("\\rightheadtoks"       => Tokens!());
  DefRegister!("\\aboveheadskip"       => Glue::new(0));
  DefRegister!("\\belowheadskip"       => Dimension::new(0));
  DefRegister!("\\abovespecialheadskip" => Glue::new(0));
  DefRegister!("\\subheadskip"         => Glue::new(0));
  DefRegister!("\\subsubheadskip"      => Glue::new(0));
  DefRegister!("\\headlineheight"      => Dimension::new(0));
  DefRegister!("\\headlinespace"       => Dimension::new(0));
  DefRegister!("\\dropfoliodepth"      => Dimension::new(0));
  def_macro_noop("\\widestnumber Token {}")?;
  def_macro_noop("\\toc Until:\\endtoc")?;
  Let!("\\endtoc", "\\relax");
  // amsppt.sty:456-487: `\toc@` sets the contents in a box, dropped here as `\toc` is; the box's group holds what the
  // contents redefine (label.def's `\contents` makes `\section` a contents line: 1306.2002).
  RawTeX!(r"\def\toc@#1{\setbox\z@\vbox\bgroup\def\endtoc{\par\egroup}}");
  // amsppt.sty:553-557, :561, :572, :594, :607, the heads' internals that documents' own heads and macro files use
  // (math-ph0206031's `\subhead`, label.def's `\make@toc`: 1306.2002, 0712.2290); the binding's heads do not read them.
  RawTeX!(r"\def\headfont@{\smc}\def\specialheadfont@{\bf}\def\subheadfont@{\bf}\def\subsubheadfont@{\it}
\def\penaltyandskip@#1#2{\par\skip@#2\relax
  \ifdim\lastskip<\skip@\relax\removelastskip
      \ifnum#1=\z@\else\penalty@#1\relax\fi\vskip\skip@
  \else\ifnum#1=\z@\else\penalty@#1\relax\fi\fi}
\let\penalty@\penalty");

  // Theorem-block skip registers and fonts — Perl L178-232 (the blocks are defined with the section heads).
  DefRegister!("\\preproclaimskip"     => Glue::new(0));
  DefRegister!("\\postproclaimskip"    => Glue::new(0));
  DefMacro!("\\proclaimfont", "\\it");
  DefRegister!("\\remarkskip"          => Glue::new(0));
  DefRegister!("\\postdemoskip"        => Glue::new(0));
  DefRegister!("\\predefinitionskip"   => Glue::new(0));
  DefRegister!("\\postdefinitionskip"  => Glue::new(0));
  DefMacro!("\\definitionfont", "\\rm");
  DefMacro!("\\definitionname", "Definition");
  DefMacro!("\\remarkfont", "\\rm");
  DefMacro!("\\remarkname", "Remark");
  DefMacro!("\\demonstrationname", "Demonstration");
  // Perl amsppt.sty.ltxml:218 titles `\example` with an undefined `\examplename`; defined as its siblings are, for a
  // document that uses it (the blocks' titles are their argument, KNOWN_PERL_ERRORS #1269).
  DefMacro!("\\examplename", "Example");

  // Layout dimens — Perl L265-270. (`\rosteritemwd` is registered with
  // \roster above as part of the faithful Perl L246 port.)
  DefRegister!("\\pagenumwd"           => Dimension::new(0));
  DefRegister!("\\indenti"             => Dimension::new(0));
  DefRegister!("\\indentii"            => Dimension::new(0));
  def_macro_noop("\\linespacing Number")?;
  def_macro_noop("\\endquotes")?;

  // Perl amsppt.sty.ltxml L497: \smc (smallcaps) — plain-TeX font
  // switch used in AMSTeX running heads and bib entries.
  DefPrimitive!("\\smc", None, font => { shape => "smallcaps" });
  // amsppt.sty:153-214: `\tenpoint` and `\eightpoint` switch the whole text and math font set to 10pt / 8pt and end
  // in roman (`\normalbaselines\rm` / `\eightrm`); the style sets addresses, footnotes, references and running heads
  // in `\eightpoint` (:332, :856, :1123), and papers use it for small print (hep-th9306127, adap-org9410001,
  // solv-int9306003). The roman is the text font: the math families are only resized (`\textfont\@ne\eighti`, math
  // italic), so in math (`$$\eightpoint \split … $$`, 1306.2523, math0210423) only the size changes.
  DefPrimitive!("\\lx@amsppt@tenpoint", { amsppt_point_size(10.0); });
  DefPrimitive!("\\lx@amsppt@eightpoint", { amsppt_point_size(8.0); });
  // :159-161/:190-192 make `\rm \it \sl \bf \smc \tt` through `\textonlyfont@` (amstex.rs; label.def's: math0606311)
  // from the fixed fonts `\tenrm`…, here switches with plain's specs, which no `\def\rm` reaches; `\tenpoint` ends in
  // `\rm` in text (:182), `\eightpoint` in `\eightrm` (:213).
  DefPrimitive!("\\lx@amsppt@rm", None,
    font => {family => "serif", series => "medium", shape => "upright"}, alias => "\\rm");
  DefPrimitive!("\\lx@amsppt@it", None,
    font => {shape => "italic", family => "serif", series => "medium"}, alias => "\\it");
  DefPrimitive!("\\lx@amsppt@sl", None,
    font => {shape => "slanted", family => "serif", series => "medium"}, alias => "\\sl");
  DefPrimitive!("\\lx@amsppt@bf", None,
    font => {series => "bold", family => "serif", shape => "upright"}, alias => "\\bf");
  DefPrimitive!("\\lx@amsppt@smc", None, font => {shape => "smallcaps"}, alias => "\\smc");
  DefPrimitive!("\\lx@amsppt@tt", None,
    font => {family => "typewriter", series => "medium", shape => "upright"}, alias => "\\tt");
  RawTeX!(r"\def\lx@amsppt@textonlyfonts{\textonlyfont@\rm\lx@amsppt@rm \textonlyfont@\it\lx@amsppt@it
  \textonlyfont@\sl\lx@amsppt@sl \textonlyfont@\bf\lx@amsppt@bf \textonlyfont@\smc\lx@amsppt@smc
  \textonlyfont@\tt\lx@amsppt@tt}
\newtoks\tenpoint@ \newtoks\eightpoint@
\def\tenpoint{\lx@amsppt@tenpoint\lx@amsppt@textonlyfonts\RIfM@\else\rm\fi\the\tenpoint@}
\def\eightpoint{\lx@amsppt@eightpoint\lx@amsppt@textonlyfonts\the\eightpoint@}");
  // amsppt.sty:136-151, :284; `\font@` amstex.tex:1759: the fixed fonts a document names (1306.2002's `{\eightrm(a)}`).
  RawTeX!(r"\font\tensmc=cmcsc10 \font\sevenit=cmti7 \font\eightrm=cmr8 \font\sixrm=cmr6 \font\eighti=cmmi8
\font\sixi=cmmi6 \font\eightsy=cmsy8 \font\sixsy=cmsy6 \font\eightbf=cmbx8 \font\sixbf=cmbx6 \font\eightit=cmti8
\font\eightsl=cmsl8 \font\eighttt=cmtt8 \font\eightsmc=cmcsc8 ");
  // amsppt.sty:87-88, a size's hook `\addto\tenpoint{…}` (math0210423, math0206177, math-ph0206031); an `\addto`
  // already defined (babel's, loaded first) is kept, so `\addto\captionsenglish` works; it appends to `\tenpoint` too.
  RawTeX!(r"\expandafter\ifx\csname addto\endcsname\relax
\def\addto#1#2{\csname \expandafter\eat@\string#1@\endcsname
  \expandafter{\the\csname \expandafter\eat@\string#1@\endcsname#2}}\fi");
  // amsppt.sty:63-66, :1271: the loaded mark, read by the reload guard at the top and by macro files (label.def:6).
  RawTeX!(r"\expandafter\xdef\csname amsppt.sty\endcsname{\fileversiontest}");
  for (setter, ..) in STORED_SETTERS.iter().chain([&("\\endabstract", "", "")]) {
    Let!(our_setter(setter), T_CS!(*setter));
  }
});

/// The top matter's setters that are ours again when a document copies them, each with its terminator and the store it
/// fills (amsppt.sty:309-419, :506-514). `\subjclass`, `\date`, `\thanks`, `\keywords` are not here: a copy of theirs
/// holds the author's own words (math0404180, math0112286), which `stored_topmatter` hands over.
const STORED_SETTERS: [(&str, &str, &str); 9] = [
  ("\\title", "\\endtitle", "\\titlebox@"),
  ("\\author", "\\endauthor", "\\authorbox@"),
  ("\\affil", "\\endaffil", "\\affilbox@"),
  ("\\address", "\\endaddress", "\\addresscount@"),
  ("\\curraddr", "\\endcurraddr", "\\addresscount@"),
  ("\\email", "\\endemail", "\\addresscount@"),
  ("\\urladdr", "\\endurladdr", "\\addresscount@"),
  ("\\translator", "\\endtranslator", "\\thetranslator@"),
  ("\\abstract", "\\endabstract", "\\abstractbox@"),
];

/// The name this binding keeps its own definition of a setter under.
fn our_setter(setter: &str) -> Token { T_CS!(s!("\\lx@amsppt@our{setter}")) }

/// The replacement text of a macro, `None` for anything else.
fn macro_body(cs: &Token) -> Option<Vec<Token>> {
  let defn = lookup_definition(cs).ok()??;
  match defn.get_expansion() {
    Some(ExpansionBody::Tokens(body)) => Some(body.unlist_ref().to_vec()),
    _ => None,
  }
}

/// Whether a document's `setter` is a copy of amsppt's: it fills amsppt's `store` and reads amsppt's argument,
/// `#1<terminator>`, itself (`\author`, :322) or in a macro it makes (`\title`, :311); `\abstract` leaves a box open for
/// `\endabstract` (:415). One that reads `{…}` or `[…]` is the document's.
fn copies_amsppt(setter: &str, terminator: &str, store: &str) -> bool {
  let (cs, terminator) = (T_CS!(setter), T_CS!(terminator));
  let Some(body) = macro_body(&cs).filter(|body| body.contains(&T_CS!(store))) else {
    return false;
  };
  let inked = |tokens: &[Token]| -> Vec<Token> {
    let space = |t: &&Token| t.get_catcode() != Catcode::SPACE;
    tokens.iter().filter(space).copied().collect()
  };
  let defn = lookup_definition(&cs).ok().flatten();
  match defn.as_ref().and_then(|defn| defn.get_parameters()) {
    Some(params) => {
      matches!(params.get_parameters(), [only] if only.extra.len() == 1
        && inked(only.extra[0].unlist_ref()) == [terminator])
    },
    None if setter == "\\abstract" => body.contains(&T_CS!("\\bgroup")),
    None => inked(&body).windows(4).any(|read| {
      read[0].get_catcode() == Catcode::CS
        && read[1].get_catcode() == Catcode::PARAM
        && read[2] == T_OTHER!("1")
        && read[3] == terminator
    }),
  }
}

/// `\topmatter`: a setter the document copied from amsppt is ours again, and its own `\endtopmatter` runs after our
/// front matter, where the stores are empty and it prints what it adds (math9903009).
fn take_back_topmatter() -> Result<()> {
  for (setter, terminator, store) in STORED_SETTERS {
    if copies_amsppt(setter, terminator, store) {
      let_i(&T_CS!(setter), &our_setter(setter), None);
      if setter == "\\abstract" {
        let_i(&T_CS!("\\endabstract"), &our_setter("\\endabstract"), None);
      }
    }
  }
  let end = T_CS!("\\endtopmatter");
  let ours_first = [T_CS!("\\lx@amsppt@deliver"), T_CS!("\\lx@amsppt@set@here")];
  let wrapped =
    macro_body(&end).is_some_and(|body| body.len() == 3 && body.starts_with(&ours_first));
  if !wrapped && !x_equals(&end, &T_CS!("\\lx@amsppt@endtopmatter")) {
    // (a name for each: a later one may call the one before it)
    let count = lookup_int("lx_amsppt_own_endtopmatters") + 1;
    assign_value(
      "lx_amsppt_own_endtopmatters",
      Stored::Int(count),
      Some(Scope::Global),
    );
    let own = T_CS!(s!("\\lx@amsppt@own@endtopmatter{count}"));
    let_i(&own, &end, None);
    let [deliver, set_here] = ours_first;
    def_macro(end, None, Tokens!(deliver, set_here, own), None)?;
  }
  Ok(())
}

/// The texts a document put in amsppt's stores itself, each in the call of its field; the stores are emptied.
fn stored_topmatter() -> Result<Tokens> {
  let mut calls = Vec::new();
  let mut hand_over = |store: Token, call: &'static str| {
    let Some(body) = macro_body(&store).filter(|body| !body.is_empty()) else {
      return;
    };
    calls.extend(mouth::tokenize_internal(call).unlist());
    calls.push(T_BEGIN!());
    calls.extend(body);
    calls.push(T_END!());
    let_i(&store, &T_CS!("\\empty@"), Some(Scope::Global));
  };
  hand_over(T_CS!("\\thesubjclass@"), "\\lx@add@classification[name={}]");
  hand_over(T_CS!("\\thekeywords@"), "\\lx@add@keywords[name={}]");
  hand_over(
    T_CS!("\\thethanks@"),
    "\\lx@add@pubnote[role=thanks,name={}]",
  );
  hand_over(T_CS!("\\thedate@"), "\\lx@add@date");
  let addresses = lookup_register("\\addresscount@", Vec::new())?.map_or(0, |n| n.value_of());
  for n in 1..=addresses {
    hand_over(
      T_CS!(s!("\\address{n}")),
      "\\lx@amsppt@contact{\\lx@add@address}",
    );
    hand_over(
      T_CS!(s!("\\email{n}")),
      "\\lx@amsppt@contact{\\lx@add@email}",
    );
    hand_over(
      T_CS!(s!("\\urladdr{n}")),
      "\\lx@amsppt@contact{\\lx@add@url}",
    );
  }
  // (a creator: the contacts before it are the authors')
  hand_over(T_CS!("\\thetranslator@"), "\\lx@add@translator");
  Ok(Tokens::new(calls))
}

/// The field of a reference that `\makerefbox<command><box><start>` fills (amsppt.sty:910-954). `\bookbox@` is a book
/// in place of a paper only for `\book` or a start that sets `\ifbook@` (:919-936, :1013). A box of the document's own is
/// the reference's further text, as what stands before its first field is.
fn refbox_field(command: &str, register: &str, start: &Tokens) -> &'static str {
  match (command, register) {
    ("\\inbook", _) => "inbook",
    ("\\no", _) => "refnum",
    (_, "\\keybox@") => "key",
    (_, "\\bybox@") => "authors",
    (_, "\\paperbox@") => "paper",
    (_, "\\paperinfobox@") => "paperinfo",
    (_, "\\jourbox@") => "journal",
    (_, "\\issuebox@") => "issue",
    (_, "\\yrbox@") => "year",
    (_, "\\pagesbox@") => "pages",
    (_, "\\edbox@") => "editors",
    ("\\book", _) => "book",
    (_, "\\bookbox@") if start.unlist_ref().contains(&T_CS!("\\book@true")) => "book",
    (_, "\\bookbox@") => "inbook",
    (_, "\\bookinfobox@") => "bookinfo",
    (_, "\\publbox@") => "publisher",
    (_, "\\publaddrbox@") => "publisheraddr",
    (_, "\\procinfobox@") => "proceedingsinfo",
    (_, "\\finalinfobox@") => "finalinfo",
    (_, "\\miscnotebox@") => "note",
    (_, "\\langbox@") => "language",
    (_, "\\volbox@") => "volume",
    (_, "\\MRbox@") => "mathreview",
    _ => "random",
  }
}

/// `{<field>}`, a reference field's name as the argument of `\lx@amsppt@field` and `\@bibitem@field`.
fn braced_name(field: &str) -> Vec<Token> {
  let mut tokens = vec![T_BEGIN!()];
  tokens.extend(Explode!(field));
  tokens.push(T_END!());
  tokens
}

/// The rosters open, innermost last: each one's group level, with the `\@roster@ID` and the item count of the one around
/// it, which its end puts back.
const OPEN_ROSTERS: &str = "amsppt@open@rosters";

/// Records a roster opened in the current group.
fn open_roster() -> Result<()> {
  let level = get_frame_depth();
  end_rosters(rosters_deeper_than(level))?;
  let mut outer = SymHashMap::default();
  outer.insert("level", Stored::Int(level as i64));
  outer.insert(
    "id",
    lookup_meaning(&T_CS!("\\@roster@ID")).unwrap_or(Stored::None),
  );
  let items = lookup_number("\\c@UNrosteritem")
    .unwrap_or_default()
    .value_of();
  outer.insert("items", Stored::Int(items));
  push_value(OPEN_ROSTERS, Stored::HashStored(outer))
}

/// How many of the open rosters were opened in a group deeper than `level`.
fn rosters_deeper_than(level: usize) -> usize {
  let deeper = |roster: &&Stored| {
    matches!(roster, Stored::HashStored(outer)
      if matches!(outer.get("level"), Some(Stored::Int(own)) if *own > level as i64))
  };
  with_value(OPEN_ROSTERS, |open| match open {
    Some(Stored::VecDequeStored(open)) => open.iter().rev().take_while(deeper).count(),
    _ => 0,
  })
}

/// Ends the innermost `count` rosters: the items after them are numbered in the roster around them.
fn end_rosters(count: usize) -> Result<()> {
  for _ in 0..count {
    let Some(Stored::HashStored(outer)) = pop_value(OPEN_ROSTERS)? else {
      return Ok(());
    };
    if let Some(id) = outer.get("id") {
      assign_meaning(&T_CS!("\\@roster@ID"), id.clone(), Some(Scope::Global));
    }
    if let Some(Stored::Int(items)) = outer.get("items") {
      let items = RegisterValue::Number(Number::new(*items));
      assign_register("\\c@UNrosteritem", items, Some(Scope::Global), vec![])?;
    }
  }
  Ok(())
}

/// Closes the open rosters whose group, deeper than `level`, has ended.
fn close_rosters_deeper_than(document: &mut Document, level: usize) -> Result<()> {
  let mut outermost = None;
  let mut node = Some(document.get_node().clone());
  while let Some(current) = node {
    let own = current.get_attribute("_roster");
    if own
      .and_then(|own| own.parse::<usize>().ok())
      .is_some_and(|own| own > level)
    {
      outermost = Some(current.clone());
    }
    node = current.get_parent();
  }
  if let Some(roster) = outermost {
    document.maybe_close_node(&roster)?;
  }
  Ok(())
}

/// Whether a field's item is a paragraph end (a blank line, `\endgraf`), which `\makerefbox`'s `\endgraf` and
/// `\lastbox` read past at the field's end (amsppt.sty:956-958).
fn is_par_item(d: &Digested) -> bool {
  matches!(d.data(), DigestedData::Whatsit(w)
    if matches!(w.borrow().get_definition().get_cs_name().as_ref(), "\\par" | "\\lx@normal@par"))
}

/// amsppt's `\tenpoint` / `\eightpoint` (amsppt.sty:153-214): the size, and in text the roman they end in.
fn amsppt_point_size(size: f64) {
  if lookup_bool("IN_MATH") {
    merge_font(Font {
      size: Some(size),
      ..Font::default()
    });
  } else {
    merge_font(Font {
      family: Some(Cow::Borrowed("serif")),
      series: Some(Cow::Borrowed("medium")),
      shape: Some(Cow::Borrowed("upright")),
      size: Some(size),
      ..Font::default()
    });
  }
}

/// `<constructor>[<mark>]{<text>}`, or `<constructor>{<text>}` without a mark: amsppt's `\footnote`/`\footnotetext`
/// handing the text they read to the note's constructor.
fn amsppt_note_call(constructor: &str, mark: Option<Tokens>, text: Tokens) -> Tokens {
  let mut out = vec![T_CS!(constructor)];
  if let Some(mark) = mark {
    out.push(T_OTHER!("["));
    out.extend(mark.unlist());
    out.push(T_OTHER!("]"));
  }
  out.push(T_BEGIN!());
  out.extend(text.unlist());
  out.push(T_END!());
  Tokens::new(out)
}
