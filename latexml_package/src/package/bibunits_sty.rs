use crate::prelude::*;

LoadDefinitions!({
  DefRegister!("\\@bibunitauxcnt", Number::new(0));
  DefMacro!("\\bu@unitname", None, "bu\\the\\@bibunitauxcnt");
  def_macro_noop("\\bu@bibdata")?;
  DefMacro!("\\bu@bibstyle", "plain");

  DeclareOption!("globalcitecopy", {
    AssignValue!("CITE_UNIT_GLOBAL" => true);
  });
  DeclareOption!("labelstoglobalaux", {});
  DeclareOption!("sectionbib", {
    AssignMapping!("BACKMATTER_ELEMENT", "ltx:bibliography" => "ltx:section");
  });
  DeclareOption!("subsectionbib", {
    AssignMapping!("BACKMATTER_ELEMENT", "ltx:bibliography" => "ltx:subsection");
  });
  ProcessOptions!();

  Let!("\\std@cite", "\\cite");
  DefMacro!(
    "\\bu@cite",
    "\\@ifstar{\\lx@bibunits@setglobal\\std@cite}{\\lx@bibunits@resetglobal\\std@cite}"
  );
  Let!("\\cite", "\\bu@cite");

  // Perl: sets CITE_UNIT to "bibliography buN" if not global — but only inside a unit: outside one
  // `\cite` is the kernel's (bibunits.sty: only `\bibunit` lets it to `\bu@cite`), so it keeps the
  // list it had outside units (none: the main list). KNOWN_PERL_ERRORS #1223.
  DefPrimitive!("\\lx@bibunits@setglobal", {
    if !lookup_bool("CITE_UNIT_GLOBAL") && in_bibunit() {
      let unit = Digest!("\\bu@unitname")?.to_string();
      assign_value("CITE_UNIT", pin(s!("bibliography {unit}")), None);
    }
  });
  // Perl: sets CITE_UNIT to "buN" if not global; inside a unit only, as above.
  DefPrimitive!("\\lx@bibunits@resetglobal", {
    if !lookup_bool("CITE_UNIT_GLOBAL") && in_bibunit() {
      let unit = Digest!("\\bu@unitname")?.to_string();
      assign_value("CITE_UNIT", pin(&unit), None);
    }
  });

  DefMacro!(
    "\\defaultbibliography Semiverbatim",
    "\\gdef\\bu@bibdata{#1}"
  );
  DefMacro!("\\defaultbibliographystyle{}", "\\gdef\\bu@bibstyle{#1}");

  // bibunits.sty:304-322: `\@endbibunit` gives the last call's command its meaning back before the next call takes its
  // own; without it a second `[\section]` copies `\@bibunit` into `\old@bibunit`, which calls itself for ever (1407.6163,
  // KNOWN_PERL_ERRORS #1738).
  RawTeX!(
    r"\let\old@bibunit\@gobble
\def\@endbibunit{}
\def\bibliographyunit{\@endbibunit
  \@ifnextchar[{\@bibliographyunit}{\global\let\old@bibunit\@gobble
    \global\let\bibliography\std@bibliography\global\let\bibliographystyle\std@bibliographystyle
    \lx@endbibunit\gdef\@endbibunit{}}}
\def\@bibliographyunit[#1]{\global\let\bibliography\bu@bibliography\global\let\bibliographystyle\bu@bibliographystyle
  \global\let\old@bibunit#1\global\let#1\@bibunit
  \gdef\@endbibunit{\global\let#1\old@bibunit}\lx@bibunits@element#1}
\let\std@bibliographystyle\bibliographystyle
\AtBeginDocument{\ifx\bibliography\bu@bibliography\else\let\std@bibliography\bibliography\fi}
\def\bu@bibliography{\@ifstar\defaultbibliography\@bu@bibliography}
\def\bu@bibliographystyle{\@ifstar\defaultbibliographystyle\@bu@bibliographystyle}
\def\@bu@bibliographystyle#1{\defaultbibliographystyle{#1}\std@bibliographystyle{#1}}"
  );
  // (:206-245: while the units run, `\bibliography{…}` names their default files too, `\bibliography*{…}` only theirs)
  DefMacro!(
    "\\@bu@bibliography Semiverbatim",
    "\\defaultbibliography{#1}\\std@bibliography{#1}"
  );
  // (Perl: the unit's bibliography is one level below the sectioning command)
  DefPrimitive!("\\lx@bibunits@element DefToken", sub[(unit)] {
    let element = match unit.to_string().as_str() {
      "\\part" => Some("ltx:chapter"),
      "\\chapter" => Some("ltx:section"),
      "\\section" => Some("ltx:subsection"),
      "\\subsection" => Some("ltx:subsubsection"),
      "\\subsubsection" => Some("ltx:paragraph"),
      "\\paragraph" => Some("ltx:subparagraph"),
      _ => None,
    };
    if let Some(element) = element {
      AssignMapping!("BACKMATTER_ELEMENT", "ltx:bibliography" => element);
    }
  });
  DefPrimitive!("\\lx@endbibunit", {
    end_bibunit();
  });
  DefMacro!("\\@bibunit", "\\lx@startbibunit\\old@bibunit");

  DefPrimitive!("\\lx@startbibunit", {
    start_bibunit(&Expand!(T_CS!("\\bu@bibstyle")).to_string())?;
  });

  // Perl bibunits.sty.ltxml L72-76: {bibunit}[] env has afterDigestBegin
  // that reads the optional arg (falling back to \bu@bibstyle), applies it
  // via setBibstyle, and then startBibunit()s the counter/CITE_UNIT dance.
  // Prior Rust stub was "#body" with no hooks, so `\begin{bibunit}[style]`
  // didn't step counters nor switch the bib style — nested bibliographies
  // all shared the global CITE_UNIT and original BIBSTYLE.
  DefEnvironment!("{bibunit}[]", "#body",
  after_digest_begin => sub[whatsit] {
    let arg_style = whatsit.get_arg(1).map(|a| a.to_string()).unwrap_or_default();
    let arg_style = arg_style.trim().to_string();
    let style = if !arg_style.is_empty() {
      arg_style
    } else {
      do_expand(T_CS!("\\bu@bibstyle")).map(|t| t.to_string()).unwrap_or_default()
    };
    if !style.is_empty() {
      engine::latex_constructs::set_bibstyle(&style);
    }
    start_bibunit(&style)?;
  },
  before_digest_end => { end_bibunit(); },
  // `{bibunit}` wraps block-level bibliography content — and, via apxproof
  // (default `bibliography=separate`), whole deferred appendix bodies — so it
  // is a vertical block. Without a vertical BOUND_MODE, `$$…$$` inside the
  // wrapped body is not recognized as display math (`tex_math.rs` mirror of
  // `TeX_Math.pool.ltxml:65`: `$$` consumed only when BOUND_MODE ends in
  // "vertical"): the second `$` closes the first as empty inline math and the
  // body lands in text mode, so the equation renders as `<ltx:p>` text (a
  // semantic-markup loss) and subscripts error `unexpected:_`. Same fix as
  // `{center}`/`{flushleft}` (sect06.rs) and `{figure}` (sect09.rs). Surpasses
  // Perl (`bibunits.sty.ltxml:72` has no `mode =>`, sharing the bug); witnesses:
  // apxproof papers, e.g. 2605.02787 (5 `unexpected:_` → 0, display math restored).
  mode => "internal_vertical");

  // Perl: `\putbib[]` -> `\lx@bibliography[\bu@unitname]{...}`, i.e. the `.bib`
  // route only. But the real package inputs the per-unit `.bbl`
  // (`bibunits.sty` L324-330: the optional argument only feeds the `.aux`
  // `\bibdata` record, then `\@input@{\@bibunitname.bbl}` unconditionally) —
  // the exact shape `\bibliography` has with `\jobname.bbl`, and the reason
  // pdflatex renders these bibliographies. arXiv ships the generated
  // `bu1.bbl`/`bu2.bbl` precisely because it does not run bibtex, and the
  // named `.bib` is usually absent, so the `.bib` route finds nothing and the
  // References section comes out empty. Prefer the shipped `.bbl` and keep
  // Perl's route as the fallback. OXIDIZED_DESIGN #87; audit family F3(c),
  // witnesses 2606.04416, 2605.21570, 2605.26693.
  DefMacro!(
    "\\putbib[]",
    "\\lx@bibunits@startorrelax\\lx@bibunits@ifusebbl{\\input{\\bu@unitname.bbl}}\
     {\\lx@bibliography[\\bu@unitname]{\\if.#1.\\bu@bibdata\\else#1\\fi}}"
  );
  // bibunits.sty `\@putbib` starts with `\@startbibunitorrelax`, undefined before the first unit opens (`\bibunit`),
  // so TeX errs on a `\putbib` outside every unit; Perl is silent.
  DefPrimitive!("\\lx@bibunits@startorrelax", sub[_args] {
    if !has_meaning(&T_CS!("\\@startbibunitorrelax")) {
      Error!(
        "undefined",
        "\\@startbibunitorrelax",
        "bibunits' \\putbib outside every unit: TeX stops on the undefined \\@startbibunitorrelax"
      );
    }
  });

  // Takes the `.bbl` clause when `<bibunitname>.bbl` is on disk, else the
  // `.bib` clause. Mirrors `\lx@ifusebbl` (`latex_constructs.rs`), which does
  // the same test for `\jobname.bbl`.
  DefMacro!("\\lx@bibunits@ifusebbl{}{}", sub[(bbl_clause, bib_clause)] {
    let unit = Expand!(T_CS!("\\bu@unitname")).to_string();
    if FindFile!(&unit, type => "bbl").is_some() {
      Ok(bbl_clause)
    } else {
      Ok(bib_clause)
    }
  });

  // Perl: make \bibliography reset the backmatter element
  Let!("\\bu@orig@bibliography", "\\bibliography");
  // Store original backmatter element for bibliography
  if let Some(orig) = lookup_mapping("BACKMATTER_ELEMENT", "ltx:bibliography") {
    assign_value("ORIG_BIBUNIT", orig, None);
  }
  DefMacro!("\\bibliography", "\\lx@reset@bibunit\\bu@orig@bibliography");
  // (:211, there at `\begin{document}` only: units begun in the preamble leave TeX without end at a `\bibliography`)
  Let!("\\std@bibliography", "\\bibliography");
  DefPrimitive!("\\lx@reset@bibunit", {
    if let Some(orig) = lookup_value("ORIG_BIBUNIT") {
      assign_mapping("BACKMATTER_ELEMENT", "ltx:bibliography", Some(orig));
    }
  });
});

/// Perl `startBibunit`: step the counter and stamp `CITE_UNIT`. The unit opens globally, as
/// bibunits.sty's `\bibunit` does `\global\let\cite\bu@cite`, whatever group it starts in. `style` is the unit's, not the
/// document's (:258, :277; `plain` by default, :231).
fn start_bibunit(style: &str) -> Result<()> {
  Digest!("\\global\\advance\\@bibunitauxcnt1")?;
  let unit = Digest!("\\bu@unitname")?.to_string();
  engine::aux_record::note_style_of(&unit, style);
  let cite_unit = if lookup_bool("CITE_UNIT_GLOBAL") {
    s!("bibliography {unit}")
  } else {
    unit
  };
  if !in_bibunit() {
    let outside = lookup_value("CITE_UNIT").unwrap_or(Stored::None);
    assign_value("BIBUNIT_OUTSIDE_CITE_UNIT", outside, Some(Scope::Global));
  }
  assign_value("CITE_UNIT", pin(&cite_unit), Some(Scope::Global));
  assign_value("BIBUNIT_OPEN", Stored::from(true), Some(Scope::Global));
  // bibunits.sty:252: the unit's `\cite` is bibunits' own, whatever the document made of it since.
  let_i(&T_CS!("\\cite"), &T_CS!("\\bu@cite"), Some(Scope::Global));
  // bibunits.sty `\@startbibunit`: the unit's `\putbib` and every later one read `\relax`.
  let_i(
    &T_CS!("\\@startbibunitorrelax"),
    &T_CS!("\\relax"),
    Some(Scope::Global),
  );
  Ok(())
}

/// bibunits.sty `\endbibunit` (`\end{bibunit}`, an argless `\bibliographyunit`): `\cite` is
/// `\std@cite` again, globally, so a cite goes where it did before the unit (main, or chapterbib's).
fn end_bibunit() {
  if in_bibunit() {
    let outside = lookup_value("BIBUNIT_OUTSIDE_CITE_UNIT").unwrap_or(Stored::None);
    assign_value("CITE_UNIT", outside, Some(Scope::Global));
    assign_value("BIBUNIT_OPEN", Stored::None, Some(Scope::Global));
    let_i(&T_CS!("\\cite"), &T_CS!("\\std@cite"), Some(Scope::Global));
  }
}

/// A unit is open: bibunits.sty's `\cite` is `\bu@cite` between `\bibunit` and `\endbibunit`.
fn in_bibunit() -> bool { lookup_bool("BIBUNIT_OPEN") }
