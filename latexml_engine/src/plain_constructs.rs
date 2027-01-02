// plain_constructs — "Semantic" constructs for plain.tex for LaTeXML.
// Corresponds to Perl Engine/plain_constructs.pool.ltxml.
//
// In Perl, this file provides LaTeXML-specific semantic overrides for plain TeX.
// It loads AFTER the plain dump and BEFORE LaTeX constructs.
// It ends by loading math_common (common math definitions).
use crate::{base_xmath::append_stretchy_fence, prelude::*, tex_paragraph::align_line};

/// The width of a `\tmspace` (latex.ltx:15669-15670 `\ifmmode\mskip#1#2\else\kern#1#3\fi`): in math the
/// muskip, as Perl stores it; in text the kern `text_width`, which `\lastkern` reads. Guard
/// `box_primitives::unskip_horizontal_glue`.
pub(crate) fn tmspace_width(muskip: &str, negative: bool, text_width: &str) -> Result<Stored> {
  if lookup_bool_sym(pin!("IN_MATH")) {
    if negative {
      Ok(lookup_dimension(muskip).unwrap_or_default().negate().into())
    } else {
      Ok(lookup_register(muskip, Vec::new())?.into())
    }
  } else {
    let width = Dimension::from_str(text_width)?;
    Ok(if negative { width.negate() } else { width }.into())
  }
}

/// The medium space `\>` (plain.tex), which `\:` is: U+2005 in text, the `\medmuskip` in math.
fn medspace() -> Result<Tbox> {
  Ok(Tbox::new(
    pin!("\u{2005}"),
    None,
    None,
    Tokens!(T_CS!("\\>")),
    stored_map!("name"  => "medspace", "isSpace" => true,
    "isKern" => !lookup_bool_sym(pin!("IN_MATH")),
    "width" => tmspace_width("\\medmuskip", false, "0.2222em")?),
  ))
}

/// plain.tex's `\,` `\!` `\:` `\;` (Perl plain_constructs.pool.ltxml L190-212; the kernel then lets `\:` be `\>`).
/// amsmath.sty:155-175 declares them again (`\let\!\@undefined` …), and so does its binding
/// ([`crate::latex_constructs::define_amsmath_tmspace_commands`]): tipa.sty:429-458 makes `\!` `\;` `\:` T3 text
/// accents, and amsmath loaded after it makes them the spacing commands again (witnesses 2603.03017, 2605.00529,
/// 2608.02769). Both LaTeX and amsmath declare them robust (latex.ltx:15671-15679), so that `\expandafter`
/// meets no mode test in `\,` (2402.04500). `\let\>=\:` is the kernel's alone (sect07.rs): amsmath leaves an author's
/// `\def\>{\right\rangle}` (2606.09904, 1906.10381).
pub(crate) fn define_tmspace_commands() -> Result<()> {
  define_plain_tmspaces()?;
  make_robust(T_CS!("\\,"))?;
  make_robust(T_CS!("\\!"))?;
  make_robust(T_CS!("\\:"))?;
  make_robust(T_CS!("\\;"))
}

#[rustfmt::skip]
pub(crate) fn define_plain_tmspaces() -> Result<()> {
  DefMacro!(
    "\\,",
    r"\ifmmode\lx@thinmuskip\else\lx@thinspace\fi",
    protected => true
  );

  DefPrimitive!("\\!", {
    Tbox::new(
      pin!("\u{200B}"),
      None,
      None,
      Tokens!(T_CS!("\\!")), // zero width space
      // A kern in text (latex.ltx:15673-15681), math glue in math.
      stored_map!("name"  => "negthinspace", "isSpace" => true,
      "isKern" => !lookup_bool_sym(pin!("IN_MATH")),
      "width" => tmspace_width("\\thinmuskip", true, "0.16667em")?),
    )
  });
  DefPrimitive!("\\:", { medspace()? });
  DefPrimitive!("\\;", {
    Tbox::new(
      pin!("\u{2004}"),
      None,
      None,
      Tokens!(T_CS!("\\;")),
      stored_map!("name"  => "thickspace", "isSpace" => true,
      "isKern" => !lookup_bool_sym(pin!("IN_MATH")),
      "width" => tmspace_width("\\thickmuskip", false, "0.2777em")?),
    )
  });
  Ok(())
}

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: plain_constructs.pool.ltxml L18
  Tag!("ltx:text", auto_open => true, auto_close => true);

  //======================================================================
  // \#, \&, \%, \$, \_ math/text dispatch family — relocated from
  // plain_base.rs to here so the dump path (where plain_base is skipped)
  // also gets the dispatch macros and their `\lx@(text|math)@*` targets.
  // Without this, dump's CharDef-38 for `\&` survives and breaks math-
  // mode `$\&\&$` (it injects ALIGN-catcode `&` into the math parser).
  // Mirrors plain_base.pool.ltxml:L70-77 (Perl uses Box-dispatching
  // DefPrimitives — Rust's explicit math/text split is the WISDOM #44
  // documented divergence). Rusts the dispatch via `\ifmmode` and routes
  // math-mode through DefMath entries with proper role/meaning, text-
  // mode through DefPrimitive emitting the literal char.
  // `protected => true`: keep these dispatch macros UNEXPANDED under
  // partial expansion (`\write`'s `XGeneralText`, `\edef`-without-
  // `\protected@edef`, etc.). Without this, `\write {\&}` partial-
  // expands `\&` → `\lx@text@amp` and `untex` serializes the
  // internal CS literally — when `\input` re-reads with `@` in
  // OTHER catcode, `\lx@text@amp` splits to `\lx` + `@text@amp`,
  // i.e. `Error:undefined:\lx`. Perl avoids this because Perl's
  // `\&` is a single `DefPrimitive`, not a dispatch macro; the
  // WISDOM #44 documented Rust divergence makes us split at gullet
  // time, so we need the protected flag to restore the round-trip
  // semantics. Witness: hep-th9306154 / hep-ph9803499 /
  // hep-th9203004 (harvmac `\listrefs` writing `\&` in references).
  // `\#` as a single mode-aware PRIMITIVE (Perl's Box-dispatching DefPrimitive),
  // not a protected dispatch MACRO. A primitive is non-expandable (survives the
  // `\write`/`\input` round-trip — harvmac) AND `\ifx`-stable, so a paper using
  // `\#` as a macro-stack sentinel (algochl.sty's `\alg@push`/`\alg@pop` —
  // `\xdef\alg@Sc{\#}` then `\ifx`-compares the popped top against `\#`) works:
  // the prior protected dispatch macro was NOT `\ifx`-stable in that context.
  // Routes by IN_MATH to the existing math/text helpers at digest time,
  // preserving rendering (and avoiding the dump CharDef's dropped-`#` in math).
  // Witness 1811.00200 (llncs + algochl.sty). WISDOM #44.
  // `\#`, `\&`, `\%` are latex.ltx L626-628 CHARDEFS. The former
  // IN_MATH-dispatching DefPrimitives preserved rendering but destroyed the
  // numeric \chardef value: `\catcode\#14` read 0 and silently failed, so
  // varindex.dtx's `#`-as-comment doc block leaked PARAM tokens to the
  // stomach (62 misdefined:# — Rust-only; Perl keeps the dump CharDef and
  // its CharDef.pm invoke is mode-aware). The Rust CharDef invoke is now
  // mode-aware too (register.rs: text \chardef IN math attaches unicode
  // math properties — the `$\&\&$` alignment-leak the old override guarded
  // against), so install the faithful CharDefs. Non-expandable → the
  // harvmac `\write` round-trip (at_in_cs_round_trip golden) and algochl's
  // `\ifx`-sentinel stability (1811.00200) hold as before.
  for (cs, code) in [("\\#", 35i64), ("\\&", 38), ("\\%", 37)] {
    let mut reg =
      Register::new_chardef(T_CS!(cs), Some(Number::new(code).into()));
    // Engine-installed: no source locator, so the CharDef reverts as its CS
    // (`tex="\&"`), not `\char 38\relax` (Perl CharDef.pm L52-55 "local").
    reg.locator = Locator::default();
    install_definition(reg, None);
  }
  DefPrimitive!("\\_", {
    let target = if lookup_bool_sym(pin!("IN_MATH")) {
      T_CS!("\\lx@math@underscore") } else { T_CS!("\\lx@text@underscore") };
    digest(Tokens!(target))?
  });
  DefPrimitive!(T_CS!("\\lx@text@hash"), None, "#",  alias => "\\#");
  DefPrimitive!(T_CS!("\\lx@text@amp"), None, "&",  alias => "\\&");
  DefPrimitive!(T_CS!("\\lx@text@percent"), None, "%",  alias => "\\%");
  DefPrimitive!(T_CS!("\\lx@text@dollar"), None,  "$", alias => "\\$");
  DefPrimitive!(T_CS!("\\lx@text@underscore"), None, "_",  alias => "\\_");
  DefMath!("\\lx@math@hash",  None, "#", alias => "\\#");
  DefMath!("\\lx@math@amp",   None, "&", role  => "ADDOP", meaning => "and", alias => "\\&");
  DefMath!("\\lx@math@percent", None, "%", role  => "POSTFIX", meaning => "percent", alias => "\\%");
  // Display char is literal "$" (same pattern as \# / \& / \% / \_ above using
  // literal chars, not escaped CS forms). Reverting to "\\$" via alias would
  // re-trigger the \ifmmode\lx@math@dollar\else… expansion in dual-revert
  // paths and recurse; reverting via the literal `$` char (which has MATH
  // catcode but is wrapped in a finished math Box) terminates cleanly. Mirrors
  // Perl `plain_base.pool.ltxml:76-77` `Box('$', undef, undef, T_CS('\$'),
  // role => 'OPERATOR', meaning => 'currency-dollar')` — the Box's text is
  // literal "$"; the T_CS('\$') reversion is a frozen token that is never
  // re-digested, so Perl sees no loop.
  DefMath!("\\lx@math@dollar", None, "$", role => "OPERATOR", meaning => "currency-dollar",
    alias => "\\$");
  DefMath!("\\lx@math@underscore", None, "_", alias => "\\_");

  //======================================================================
  // Perl: plain_constructs.pool.ltxml L20-21
  DefPrimitive!("\\L", "\u{0141}"); // LATIN CAPITAL LETTER L WITH STROKE
  DefPrimitive!("\\l", "\u{0142}"); // LATIN SMALL LETTER L WITH STROKE

  //======================================================================
  // Specific accents (see TeX-Character)
  // Perl: plain_constructs.pool.ltxml L29-53
  //----------------------------------------------------------------------
  DefAccent!("\\`", '\u{0300}', "\u{0060}"); // COMBINING GRAVE ACCENT & GRAVE ACCENT
  DefAccent!("\\'", '\u{0301}', "\u{00B4}"); // COMBINING ACUTE ACCENT & ACUTE ACCENT
  DefAccent!("\\^", '\u{0302}', "\u{02C6}"); // COMBINING CIRCUMFLEX ACCENT & MODIFIER LETTER CIRCUMFLEX ACCENT
  DefAccent!("\\\"", '\u{0308}', "\u{00A8}"); // COMBINING DIAERESIS & DIAERESIS
  DefAccent!("\\~", '\u{0303}', "\u{02DC}"); // COMBINING TILDE & SMALL TILDE
  DefAccent!("\\=", '\u{0304}', "\u{00AF}"); // COMBINING MACRON & MACRON
  DefAccent!("\\.", '\u{0307}', "\u{02D9}"); // COMBINING DOT ABOVE & DOT ABOVE
  DefAccent!("\\u", '\u{0306}', "\u{02D8}"); // COMBINING BREVE & BREVE
  DefAccent!("\\v", '\u{030C}', "\u{02C7}"); // COMBINING CARON & CARON
  DefAccent!("\\@ringaccent", '\u{030A}', "\u{02DA}"); // COMBINING RING ABOVE & RING ABOVE
  DefAccent!("\\r", '\u{030A}', "\u{02DA}"); // COMBINING RING ABOVE & RING ABOVE
  DefAccent!("\\H", '\u{030B}', "\u{02DD}"); // COMBINING DOUBLE ACUTE ACCENT & non-combining
  DefAccent!("\\c", '\u{0327}', "\u{00B8}", below => true); // COMBINING CEDILLA & CEDILLA
  // NOTE: The next two get define for math, as well; See below
  DefAccent!("\\@text@daccent", '\u{0323}', ".",       below => true, alias => "\\d"); // COMBINING DOT BELOW & DOT (?)
  // Perl plain_constructs.pool.ltxml L49: standalone is `_` (underscore),
  // not U+00AF (macron above). The combining char (U+0331) IS macron-below;
  // its standalone approximation is the underscore, not the above-form.
  DefAccent!("\\@text@baccent", '\u{0331}', "_", below => true, alias => "\\b"); // COMBINING MACRON BELOW & UNDERSCORE
  // COMBINING DOUBLE INVERTED BREVE & NBSP + combining char as standalone
  DefAccent!("\\t", '\u{0361}', "\u{00A0}\u{0361}");
  // this one"s actually defined in mathscinet.sty, but just stick it here!
  // COMBINING COMMA BELOW
  DefAccent!("\\lfhook", '\u{0326}', ",", below => true);

  // (as `DefAccent!` does: a plain macro over a protected one, `\b`'s meaning in LaTeX too: a cell that begins with one is
  // looked at unexpanded, and TikZ's `\tikzmath{\b1 = 2;}` asks whether `\meaning\b` starts with "macro", 2206.13919)
  DefMacro!("\\d", r"\lxaccentd");
  DefMacro!("\\b", r"\lxaccentb");
  DefMacro!(
    "\\lxaccentd{}",
    r"\ifmmode\@math@daccent{#1}\else\@text@daccent{#1}\fi",
    protected => true
  );
  DefMacro!(
    "\\lxaccentb{}",
    r"\ifmmode\@math@baccent{#1}\else\@text@baccent{#1}\fi",
    protected => true
  );

  // Perl plain_constructs.pool.ltxml L55-68 declares `mode => 'restricted_horizontal'`
  // for this constructor. Rust uses `mode => "text"` because Rust's digest path for
  // `\@math@daccent` invoked from math (`$\d$` → `\d` consumes closing `$` as arg)
  // generates an end-mode mismatch with the Perl-aliased mode. Investigated 2026-04-30:
  // changing mode to `restricted_horizontal` does NOT clear the cluster either; the
  // root cause is the `\d{}` 1-arg macro consuming the closing `$` of inline math.
  // Both Perl and Rust have the same `\d{}` definition; Perl handles the paper
  // cleanly via downstream digest behavior we have not yet replicated. Deferred.
  DefConstructor!("\\@math@daccent {}",
    "<ltx:XMApp><ltx:XMTok role='UNDERACCENT'>\u{22c5}</ltx:XMTok>\
     ?#textarg(<ltx:XMText>#textarg</ltx:XMText>)(<ltx:XMArg>#matharg</ltx:XMArg>)\
     </ltx:XMApp>",
    mode => "text", alias => "\\d",
    after_digest => sub[whatsit] {
      if let Some(arg) = whatsit.get_arg(1).cloned() {
        whatsit.set_property("textarg", arg);
      }
    });
  // Perl plain_constructs.pool.ltxml L70-83: mode => 'restricted_horizontal'.
  // See \@math@daccent comment above re: deferred faithful translation.
  DefConstructor!("\\@math@baccent {}",
    "<ltx:XMApp><ltx:XMTok role='UNDERACCENT'>\u{00AF}</ltx:XMTok>\
     ?#textarg(<ltx:XMText>#textarg</ltx:XMText>)(<ltx:XMArg>#matharg</ltx:XMArg>)\
     </ltx:XMApp>",
    mode => "text", alias => "\\b",
    after_digest => sub[whatsit] {
      if let Some(arg) = whatsit.get_arg(1).cloned() {
        whatsit.set_property("textarg", arg);
      }
    });

  //======================================================================
  // Perl: plain_constructs.pool.ltxml L86-91
  // Faithful to the real LaTeX kernel (latex.ltx L643/L644), NOT Perl's
  // `plain_constructs.pool.ltxml` L86-87 which drops the leading `\leavevmode`
  // and trailing `\kern\z@`. The `\leavevmode` is load-bearing: `\hrule` is a
  // vertical-mode command and the fill leader is horizontal, so LaTeX enters
  // horizontal mode FIRST (starts the paragraph). Only then does a following
  // `\vskip`/`\vspace*` fire TeX's `head_for_vmode` (tex.web L21160:
  // `hmode+vskip: head_for_vmode`) — the `\par` that ends the paragraph. Perl
  // gets away without it because `\hfill`'s `enterHorizontal` persists past
  // `\leaders` (a `bounded` constructor); Rust's does not, so the paragraph
  // never closed and a following float panel merged into the leader's `<p>`
  // (arXiv 2302.11635, WISDOM #38). Restoring the kernel definition fixes the
  // root, faithfully. Divergence recorded in OXIDIZED_DESIGN.
  DefMacro!("\\hrulefill", "\\leavevmode\\leaders\\hrule\\hfill\\kern\\z@");
  DefMacro!("\\dotfill", "\\leavevmode\\leaders\\hbox{.}\\hfill\\kern\\z@");
  DefMath!("\\leftarrowfill", None, "\u{2190}", role => "ARROW", stretchy => true);
  DefMath!("\\rightarrowfill", None, "\u{2192}", role => "ARROW", stretchy => true);
  DefMath!("\\upbracefill", None, "\u{23DF}", role => "ARROW", stretchy => true);
  DefMath!("\\downbracefill", None, "\u{23DE}", role => "ARROW", stretchy => true);

  //======================================================================
  // Perl: plain_constructs.pool.ltxml L96-117 — math alignments
  DefMacro!(
    "\\eqalign{}",
    r"\@@eqalign{\lx@begin@alignment#1\lx@end@alignment}"
  );
  DefConstructor!("\\@@eqalign{}", "#1",
    reversion => "\\eqalign{#1}", bounded => true,
    before_digest => {
      use crate::tex_tables::alignment_bindings;
      use latexml_core::alignment::template::{Align, TemplateConfig};
      use latexml_core::alignment::cell::Cell;
      let template = Template::new(TemplateConfig {
        columns: Some(vec![
          Cell { align: Some(Align::Right), ..Cell::default() },
          Cell { align: Some(Align::Left), ..Cell::default() },
        ]),
        ..TemplateConfig::default()
      });
      alignment_bindings(template, String::from("math"),
        SymHashMap::default(), string_map!("vattach" => "baseline"));
      crate::tex_tables::set_row_glue(crate::tex_tables::RowsSetBy::Opened { strut: true });
    });

  DefMacro!(
    "\\eqalignno{}",
    r"\@@eqalignno{\lx@begin@alignment#1\lx@end@alignment}"
  );
  DefConstructor!("\\@@eqalignno{}", "#1",
    reversion => "\\eqalignno{#1}", bounded => true,
    before_digest => {
      use crate::tex_tables::alignment_bindings;
      use latexml_core::alignment::template::{Align, TemplateConfig};
      use latexml_core::alignment::cell::Cell;
      let template = Template::new(TemplateConfig {
        columns: Some(vec![
          Cell { align: Some(Align::Right), ..Cell::default() },
          Cell { align: Some(Align::Left), ..Cell::default() },
          Cell { align: Some(Align::Left), ..Cell::default() },
        ]),
        ..TemplateConfig::default()
      });
      alignment_bindings(template, String::from("math"),
        SymHashMap::default(), string_map!("vattach" => "baseline"));
      crate::tex_tables::set_row_glue(crate::tex_tables::RowsSetBy::Opened { strut: false });
    });

  DefMacro!(
    "\\leqalignno{}",
    r"\@@leqalignno{\lx@begin@alignment#1\lx@end@alignment}"
  );
  DefConstructor!("\\@@leqalignno{}", "#1",
    reversion => "\\leqalignno{#1}", bounded => true,
    before_digest => {
      use crate::tex_tables::alignment_bindings;
      use latexml_core::alignment::template::{Align, TemplateConfig};
      use latexml_core::alignment::cell::Cell;
      let template = Template::new(TemplateConfig {
        columns: Some(vec![
          Cell { align: Some(Align::Right), ..Cell::default() },
          Cell { align: Some(Align::Left), ..Cell::default() },
          Cell { align: Some(Align::Left), ..Cell::default() },
        ]),
        ..TemplateConfig::default()
      });
      alignment_bindings(template, String::from("math"),
        SymHashMap::default(), string_map!("vattach" => "baseline"));
      crate::tex_tables::set_row_glue(crate::tex_tables::RowsSetBy::Opened { strut: false });
    });

  //======================================================================
  // Perl: plain_constructs.pool.ltxml L122-125
  DefMacro!("\\multispan{Number}", sub[(span)] {
    let n = span.value_of();
    let mut tks = vec![T_CS!("\\omit")];
    for _ in 1..n {
      tks.push(crate::tex_tables::frozen_span()); // the frozen `\span` (user ruling 2026-10-11)
      tks.push(T_CS!("\\omit"));
    }
    Ok(Tokens::new(tks))
  });

  //======================================================================
  // Perl: plain_constructs.pool.ltxml L128-144 — section/theorem
  // If folks start using plain TeX macros, and never load LaTeX.pool,
  // they might benefit from a ltx-plain.css?
  DefMacro!("\\beginsection Until:\\par", r"\@beginsection{{\bf #1}}");
  DefConstructor!(
    "\\@beginsection {}",
    "<ltx:section><ltx:title>#1</ltx:title>"
  );

  // POSSIBLY #1 is a name or reference number and  #2 is the theoremm TITLE
  //  If so, how do know when the theorem ends?
  // plain.tex:644 `{\bf#1.\enspace}`: the period, which Perl drops, ends the title, and a macro there may read it
  // (AHTOH.STY's `\probel`: 0708.2256, 2006.15523, 2405.01179; KNOWN_PERL_ERRORS #1733).
  DefMacro!(
    T_CS!("\\proclaim"),
    parse_def_parameters(&T_CS!("\\proclaim"), Tokenize!("#1. #2\\par"))?,
    Some(r"\@proclaim{{\bf #1.}}{{\sl #2}}".into())
  );
  DefConstructor!("\\@proclaim{}{}",
  "<ltx:theorem><ltx:title font='#titlefont' _force_font='true' >#title</ltx:title>#2",
  after_construct => sub[doc,_args] { doc.maybe_close_element("ltx:theorem")?; },
  properties     => sub[args] {
    if let Some(ref title) = args[0] {
      Ok(stored_map!("title" => title, "titlefont" => title.get_font()?))
    } else { Ok(SymHashMap::default()) }
  });

  //======================================================================
  // Perl: plain_constructs.pool.ltxml L147-160 — footnote

  // if the mark is not simple, we add it to the content of the note
  // otherwise, to the attribute.
  DefConstructor!("\\footnote{}{}",
    "^<ltx:note role='footnote' ?#mark(mark='#mark')()>?#prenote(#prenote )()#2</ltx:note>",
    mode => "internal_vertical",
    sizer => sub[whatsit] { note_size_in_line(whatsit) },
    before_digest => sub { neutralize_font(); },
    after_digest => sub[whatsit] {
      let mark_clone = whatsit.get_arg(1).cloned();
      if let Some(mark) = mark_clone {
        let mark_tks = mark.revert()?.unlist();
        let mut change = false;
        for token in mark_tks {
          if !matches!(token.get_catcode(), Catcode::LETTER | Catcode::SPACE | Catcode::OTHER) {
            change = true;
            break;
          }
        }
        whatsit.set_property(if change { "prenote" } else {"mark"}, mark);
      }
    }
  );

  //======================================================================
  // Perl: plain_constructs.pool.ltxml L162-176 — line alignment
  // Perl: plain_constructs.pool.ltxml L162-176 — line alignment constructors
  // Note: Perl uses \lx@leftline (not \ltx@leftline). base_deprecated aliases \ltx@* → \lx@*.
  // plain.tex:576-578 `\line{#1\hss}`, `\line{\hss#1\hss}`: the argument's last macro reads `\hss`, not the box's `}`
  // (tex.web §395); `\lx@box@text@end` stands in. `\rightline`'s `\hss#1` meets the `}`, as here.
  DefMacro!("\\leftline Undigested", r"\lx@leftline{\hbox{#1\lx@box@text@end}}");
  DefMacro!("\\rightline Undigested", r"\lx@rightline{\hbox{#1}}");
  DefMacro!("\\centerline Undigested", r"\lx@centerline{\hbox{#1\lx@box@text@end}}");
  DefConstructor!("\\lx@leftline{}", sub[doc,args,_props] {
      align_line(doc,args,"left")?;
    },
    alias => "\\leftline", bounded => true);
  DefConstructor!("\\lx@rightline{}", sub[doc,args,_props] {
      align_line(doc,args,"right")?;
    },
    alias => "\\rightline", bounded => true);
  DefConstructor!("\\lx@centerline{}", sub[doc,args,_props] {
      align_line(doc,args,"center")?;
    },
    alias => "\\centerline", bounded => true);

  // NOTE: eqalign, multispan, beginsection, proclaim, footnote, leftline/rightline/centerline,
  // matrix, bordermatrix, pmatrix, cases, font commands, pagination — still in plain.rs.
  // Will be moved here as Phase F continues.

  // Perl: plain_constructs.pool.ltxml L178-187
  // apparently the rest can appear in math.
  DefPrimitive!("\\lx@sectionsign",   "\u{00a7}", alias=>"\\S"); // SECTION SIGN
  DefPrimitive!("\\lx@paragraphsign", "\u{00B6}", alias=>"\\P"); // PILCROW SIGN
  DefMacro!("\\S", "\\lx@sectionsign");
  DefMacro!("\\P", "\\lx@paragraphsign");
  DefPrimitive!("\\dag", "\u{2020}"); // DAGGER
  DefPrimitive!("\\ddag", "\u{2021}"); // DOUBLE DAGGER
  DefPrimitive!("\\copyright", "\u{00A9}"); // COPYRIGHT SIGN
  DefPrimitive!("\\pounds", "\u{00A3}"); // POUND SIGN

  // Perl: plain_constructs.pool.ltxml L190-212
  DefPrimitive!("\\lx@thinmuskip", {
    Tbox::new(
      pin!(" "),
      None,
      None,
      Tokens!(T_CS!("\\,")),
      stored_map!("name"  => "thinspace", "isSpace" => true,
      "width" => lookup_register("\\thinmuskip", Vec::new())?),
    )
  });
  DefPrimitive!("\\lx@thinspace", {
    Tbox::new(
      pin!("\u{2009}"),
      None,
      None,
      Tokens!(T_CS!("\\,")),
      // In text `\,` is a kern (latex.ltx:15669-15671 `\tmspace`): `\unskip` leaves it, `\lastkern` reads it.
      stored_map!("name" => "thinspace", "width" => Dimension::from_str("0.16667em")?,
       "isSpace" => true, "isKern" => true),
    )
  });
  define_plain_tmspaces()?;
  // Perl plain_constructs.pool.ltxml L203-211: the box content is the actual
  // space glyph — U+2005 FOUR-PER-EM (medspace) for `\>`, U+2004 THREE-PER-EM
  // (thickspace) for `\;` — NOT a plain ASCII space. The earlier Rust port used
  // " ", so `\:`/`\>`/`\;` in TEXT mode collapsed to a regular space instead of
  // the wider Unicode space (matching `\,`→U+2009 and `\!`→U+200B above). In
  // MATH mode the content is irrelevant (isSpace+width → XMHint), so this only
  // corrects text-mode rendering.
  DefPrimitive!("\\>", { medspace()? });
  Let!("\\:", "\\>");


  //======================================================================
  // Perl: plain_constructs.pool.ltxml L217-218 — underscore
  DefPrimitive!("\\_", {
    enter_horizontal();
    Tbox::new(pin!("_"), None, None, Tokens!(T_CS!("\\_")), SymHashMap::default())
  });

  // Perl: plain_constructs.pool.ltxml L220 — active `~` → `\lx@NBSP`.
  // Required HERE (not just in plain_base.rs) so the override survives
  // the `LoadFormat('plain')` dump path: when `plain_dump` is loaded
  // instead of `plain_base`, the dump captures raw plain.tex's
  // `~` definition (`\penalty\@M\ ` or LaTeX kernel's
  // `\ifincsname...\nobreakspace`) — but plain_constructs runs AFTER
  // and re-establishes the LaTeXML semantic mapping to nbsp.
  // Mirrors Perl's identical L220 def. `protected => true` keeps
  // partial expansion (`\write`'s `XGeneralText`, …) from baking
  // the internal `\lx@NBSP` CS into aux files; see the matching
  // `\&` block above for the round-trip rationale.
  DefMacro!(T_ACTIVE!('~'), None, "\\lx@NBSP", protected => true);

  // plain.tex's `\prevdepth-1000\p@`, kept, and a mark for the box list, which is measured after `\prevdepth` is gone
  // (amssymb-like relations drawn as `\vcenter{\hbox{$<$}\nointerlineskip\hbox{$\sim$}}`).
  DefMacro!("\\nointerlineskip", r"\prevdepth-1000\p@\lx@no@interline@mark");
  DefPrimitive!("\\lx@no@interline@mark", {
    // On the box above, so that `\lastbox` finds it; in a `\noalign` that is no box of its list, and a `\copy` is the
    // register's own box.
    let marked = !crate::tex_tables::between_rows() && with_own_box_list(|list| {
      let last = list.last().filter(|last| last.strong_count() == 1);
      last.is_some_and(|last| last.try_set_property(font::NO_INTERLINE_SKIP, true))
    });
    if !marked && lookup_string_from_sym(pin!("MODE")) == "internal_vertical" {
      Ok(vec![Digested::from(Tbox::new(pin!(""), None, None, Tokens!(), stored_map!(
        "isEmpty" => true, "alignmentSkippable" => true, font::NO_INTERLINE_SKIP => true
      )))])
    } else {
      Ok(Vec::new())
    }
  });

  //======================================================================
  // Perl: plain_constructs.pool.ltxml L222-277 — matrix/cases
  //======================================================================
  // TeX Book, Appendix B. p. 362
  DefMacro!(
    "\\matrix{}",
    "\\lx@gen@plain@matrix{name=matrix,datameaning=matrix}{#1}"
  );

  DefMacro!(
    "\\bordermatrix{}", // Semantics?
    r"\lx@hack@bordermatrix{\lx@gen@plain@matrix{name=bordermatrix}{#1}}"
  );
  // HACK the newly created border matrix to add columns for the (spanned) parentheses!!!
  // Perl: adds empty XMCell columns for stretchy parens with rowspan
  DefConstructor!("\\lx@hack@bordermatrix{}", sub[document, args, _props] {
      let matrix = args[0].as_ref().unwrap();
      document.absorb(matrix, None)?;
      // Perl: Extract alignment dimensions for paren sizing
      // half = what TeX centres on the axis (latex.ltx:15639-15656), the rows under the first — symmetric strut height
      // shift = row0Height - half — yoffset to center parens on data rows
      // h1 = row[1] height — XMWrap height
      let (h1_sp, half_sp, shift_sp) = {
        let em = lookup_font().map(|f| f.get_em_width()).unwrap_or(655360); // 10pt default
        let mut found = (em, em, em); // default: all 1em
        for item in matrix.unlist() {
          if let Some(prop) = item.get_property("alignment")
            && let Stored::Digested(ref alignment_d) = *prop
              && let DigestedData::Alignment(alignment_rc) = alignment_d.data() {
                let alignment = alignment_rc.borrow();
                // Use row_heights from normalization
                let row_heights = alignment.get_row_heights();
                if row_heights.len() >= 2 {
                  let h0 = row_heights[0].value_of();
                  let glue = &alignment.row_glue;
                  let strut = glue.frame.as_ref().map_or(0, |frame| frame.strut.0);
                  let h1 = row_heights[1].value_of().max(strut);
                  if let Some(depth) = alignment.get_cached_depth() {
                    let half = depth.value_of() + glue.axis.unwrap_or_default();
                    found = (h1, half, h0 - half);
                  }
                }
              }
        }
        found
      };
      // DOM manipulation: add paren columns to the border matrix
      let marray = document.get_node().get_last_element_child();
      if let Some(marray) = marray {
        let rows = document.findnodes("ltx:XMRow", Some(&marray));
        let n = rows.len();
        if n >= 2 {
          // Add 2 empty cells to rows 0 and 1; move one to 2nd position. Rows 2.. are covered by
          // the rowspan fences of row 1 and get none, as Alignment omits covered cells (OD #1171).
          for mut row in rows.iter().take(2).cloned() {
            let mut nopad_attrs = HashMap::default();
            nopad_attrs.insert("class".to_string(), "ltx_nopad".to_string());
            let mut cell1 = document.open_element_at(&mut row, "ltx:XMCell", Some(nopad_attrs.clone()), None)?;
            document.close_element_at(&mut cell1)?;
            let _ = cell1.remove_attribute("align"); // Empty paren cell — no alignment
            let mut cell2 = document.open_element_at(&mut row, "ltx:XMCell", Some(nopad_attrs), None)?;
            document.close_element_at(&mut cell2)?;
            let _ = cell2.remove_attribute("align"); // Empty paren cell — no alignment
            // Move cell2 (last child) to 2nd position (after first child)
            if let Some(mut first_child) = row.get_first_element_child() {
              cell2.unlink_node();
              first_child.add_next_sibling(&mut cell2).ok();
            }
          }
          // Set rowspan and add parens on 2nd and last columns of row 1
          if let Some(row1) = rows.get(1) {
            let cols: Vec<_> = row1.get_child_elements();
            if cols.len() >= 2 {
              let rowspan_str = (n - 1).to_string();
              // 2nd column (index 1): open paren
              let mut col1 = cols[1].clone();
              col1.set_attribute("rowspan", &rowspan_str).ok();
              col1.set_attribute("class", "ltx_nopad").ok();
              // Perl: XMWrap { height=>h1, yoffset=>shift } holding the OPEN/CLOSE paren and a strut of
              // height=depth=half
              let paren_font = lookup_font()
                .map(|f| f.specialize("(")).unwrap_or_else(Font::text_default);
              let sizes = (Dimension::new(h1_sp), Dimension::new(shift_sp), Dimension::new(half_sp));
              append_stretchy_fence(document, &mut col1, "OPEN", "(", sizes, &paren_font)?;
              let mut coln = cols[cols.len() - 1].clone();
              coln.set_attribute("rowspan", &rowspan_str).ok();
              coln.set_attribute("class", "ltx_nopad").ok();
              append_stretchy_fence(document, &mut coln, "CLOSE", ")", sizes, &paren_font)?;
            }
          }
        }
      }
    },
    reversion => "#1");
  // DefConstructor('\lx@hack@bordermatrix{}', sub {
  //     my ($document, $matrix) = @_;
  //     $document->absorb($matrix);
  //     my $marray = $document->getNode->lastChild;
  //     my @rows   = $document->findnodes('ltx:XMRow', $marray);
  //     my ($h, $d) = (10.0 * $UNITY, 0);    # 10pts.
  //                                          # Contrived, since $matrix may be a List or...
  //     my ($alignment) = grep { $_ } map { $_->getProperty('alignment') } $matrix->unlist;
  //     if ($alignment) {
  //       my $arrayh = $alignment->getHeight->ptValue;
  //       my ($row0, $row1) = $alignment->rows;    # What's row 0 ?
  //       $h = $$row1{y}->valueOf;
  //       $d = $h - $arrayh; }
  //     my $md = Dimension(-$d);
  //     $h = Dimension($h); $d = Dimension($d);

  //     foreach my $row (@rows) {                  # Add empty cells for 2nd & last colum
  //       $document->openElementAt($row, 'ltx:XMCell');
  //       $document->openElementAt($row, 'ltx:XMCell');
  //       $row->insertAfter($row->lastChild, $row->firstChild);    # Move to 2nd pos!
  //     }
  //     my @cols = element_nodes($rows[1]);
  //     my $col1 = $cols[1];
  //     my $coln = $cols[-1];
  //     my $n    = scalar(@rows) - 1;
  //     $col1->setAttribute(rowspan => $n);
  //     $coln->setAttribute(rowspan => $n);
  //     $document->appendTree($col1,
  //       ['ltx:XMWrap', { depth => $d },
  //         ['ltx:XMTok', { role   => 'OPEN', height  => 0, depth => $d, yoffset => $md }, '('],
  //         ['ltx:XMTok', { height => $h,     yoffset => $md }, ' ']]);    # Effectively, a strut
  //     $document->appendTree($coln,
  //       ['ltx:XMWrap', {},
  //         ['ltx:XMTok', { role   => 'CLOSE', height => 0, depth => $d, yoffset => $md }, ')'],
  //         ['ltx:XMTok', { height => $h, yoffset => $md }, ' ']]);
  //     return; },
  //   reversion => '#1');

  // Perl plain_constructs.pool.ltxml L271-273
  DefMacro!(
    "\\pmatrix{}",
    r"\lx@gen@plain@matrix{name=pmatrix,datameaning=matrix,left=\lx@left(,right=\lx@right)}{#1}"
  );

  // Note that 2nd column in \cases is in text mode!
  // Perl plain_constructs.pool.ltxml L276-277
  DefMacro!(
    "\\cases{}",
    r"\lx@gen@plain@cases{meaning=cases,left=\lx@left\{,conditionmode=text,style=\textstyle}{#1}"
  );

  //======================================================================
  // Perl: plain_constructs.pool.ltxml L280-285 — pagination
  DefMacro!("\\eject", "\\par\\lx@newpage");
  DefMacro!("\\supereject", "\\par\\lx@newpage");
  Let!("\\newpage", "\\eject");
  Let!("\\end", "\\lx@end@document");
  // plain.tex:724 `\outer\def\bye{\par\vfill\supereject\end}`: a macro, so a paper's `\toks2=\expandafter{\bye}` holds
  // its body (math0605420, math9909119); ours is the `\end` alone, which ends the paragraph (KNOWN_PERL_ERRORS #1521).
  DefMacro!("\\bye", "\\lx@end@document", outer => true);

  //======================================================================
  // Perl: plain_constructs.pool.ltxml L293-317 — font commands
  DefPrimitive!("\\rm", None,
    font => {family => "serif", series => "medium", shape => "upright"});
  DefPrimitive!("\\sf", None,
    font => {family => "sansserif", series => "medium", shape => "upright"});
  DefPrimitive!("\\bf", None,
    font => {series => "bold", family => "serif", shape => "upright"});
  DefPrimitive!("\\it", None,
    font => {shape => "italic", family => "serif", series => "medium" });
  DefPrimitive!("\\tt", None,
    font => {family => "typewriter", series => "medium", shape => "upright" });
  // No effect in math for the following 2 ?
  DefPrimitive!("\\sl", None,
    font => {shape => "slanted", family => "serif", series => "medium" });
  DefPrimitive!("\\sc", None,
    font => {shape => "smallcaps", family => "serif", series => "medium" });
  // Perl: DefPrimitiveI('\cal', undef, sub {
  //   if (LookupValue('IN_MATH')) {
  //     MergeFont(family=>'caligraphic', series=>'medium', shape=>'upright', encoding=>'OMS');
  //     return Box(undef, undef, undef, T_CS('\cal')); } return; });
  DefPrimitive!("\\cal", {
    if lookup_bool_sym(pin!("IN_MATH")) {
      MergeFont!(family => "caligraphic", series => "medium",
        shape => "upright", encoding => "OMS");
    }
    Tbox::new(pin!(""), None, None, Tokens::from(T_CS!("\\cal")),
      SymHashMap::default())
  });
  DefPrimitive!("\\allowbreak", None);

  // \boldmath / \unboldmath — re-establish here (post-dump) so the
  // LaTeXML-semantic mathfont merging survives the dump path. The
  // raw latex.ltx `\boldmath → \@nomath\boldmath \mathversion{bold}`
  // chain captured in the dump doesn't actually toggle our
  // `mathfont` slot, so post-dump bold math output lost the
  // `font="bold italic"` attribute on math tokens. plain_base.rs
  // had identical defs, but it's replaced by plain_dump in dump
  // mode. plain_constructs runs in BOTH paths, so the override
  // wins after the dump load (mirroring our `~ → \lx@NBSP` and
  // `\nobreakspace → \lx@nobreakspace` pattern).
  DefPrimitive!("\\boldmath", None,
    before_digest => {
      let mf = lookup_mathfont().unwrap_or_else(|| Rc::new(Font::math_default()));
      let merged = mf.merge(Font { forcebold: Some(true), ..Font::default() });
      assign_value("mathfont", Stored::Font(Rc::new(merged)), Some(Scope::Local));
      crate::symbol_fonts::select_symbol_fonts("bold")?;
    },
    forbid_math => true);
  DefPrimitive!("\\unboldmath", None,
    before_digest => {
      let mf = lookup_mathfont().unwrap_or_else(|| Rc::new(Font::math_default()));
      let merged = mf.merge(Font { forcebold: Some(false), ..Font::default() });
      assign_value("mathfont", Stored::Font(Rc::new(merged)), Some(Scope::Local));
      crate::symbol_fonts::select_symbol_fonts("normal")?;
    },
    forbid_math => true);

  // Perl: plain_constructs.pool.ltxml L319 — load math_common last
  InnerPool!(math_common);
});
