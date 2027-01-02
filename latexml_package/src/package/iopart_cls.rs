use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: iopart.cls.ltxml

  // foreach my $option (qw()) { DeclareOption($option, undef); }
  // (empty list — no ignorable options)

  // Anything else gets passed to article.
  DeclareOption!(None, {
    Digest!("\\PassOptionsToClass{\\CurrentOption}{article}")?;
  });

  LoadClass!("article");
  // iopart.cls:442-452: its enumerate labels, (i), (a), 1., (A), and the references they make, i, (i)a, (i.a)1
  // (2304.11174); Perl's iopart.cls.ltxml leaves article's.
  RawTeX!(r"\def\theenumi{\roman{enumi}}\def\theenumii{\alph{enumii}}\def\theenumiii{\arabic{enumiii}}\def\theenumiv{\Alph{enumiv}}
\def\labelenumi{(\theenumi)}\def\labelenumii{(\theenumii)}\def\labelenumiii{\theenumiii.}\def\labelenumiv{(\theenumiv)}
\def\p@enumii{(\theenumi)}\def\p@enumiii{(\theenumi.\theenumii)}\def\p@enumiv{(\theenumi.\theenumii.\theenumiii)}");
  RequirePackage!("iopart_support");
  // iopart.cls:302-307: `\footnote[n]` sets the counter to `n`, and the notes after it go on from there (1303.3219). An
  // argument that is no number prints as given, as the kernel's does (OD #851). A heading's list copy, which makes no
  // note (`\lx@toc@copy@neutralize`), sets none.
  RawTeX!(r"\def\@xfootnote[#1]{\setcounter{footnote}{#1}\addtocounter{footnote}{-1}\footnote}");
  DefMacro!("\\footnote []", sub[(given)] {
    let Some(given) = given else {
      return Ok(Tokens!(T_CS!("\\lx@current@footnote")));
    };
    let restarts = !lookup_bool(latexml_engine::tex_math::WRITTEN_COPY) && is_footnote_number(&given)?;
    let call = if restarts { "\\@xfootnote" } else { "\\lx@current@footnote" };
    let mut note = vec![T_CS!(call), T_OTHER!("[")];
    note.extend(given.unlist());
    note.push(T_OTHER!("]"));
    Ok(Tokens::new(note))
  }, locked => true);
  // The page a float's panels are set in rows against (the panel grid rule, `declare_panel_page`): iopart's one
  // column, as its size files set it (iopart10.clo:72 `\textwidth{31pc}`, iopart12.clo:73 `{37.2pc}`, `11pt` reading
  // iopart12.clo, iopart.cls:41-43) — 372pt, or 446.4pt at 11pt and 12pt. The registers' 345pt read as the page broke
  // two `height=6cm` graphics with a `\qquad` into two rows where the PDF sets one (2109.08525 Fig 3).
  if is_document_class("iopart") {
    let (text, body) = match last_declared_class_option(&["10pt", "11pt", "12pt"]) {
      Some("11pt" | "12pt") => (446.39996, 12.0),
      _ => (372.0, 10.0),
    };
    declare_panel_page(text, text, false)?;
    declare_panel_body_size(body);
  }
  take_page_of_copy()?;
});

/// Does the `\setcounter` of the class's `\@xfootnote` (iopart.cls:306) find a number at the front of a footnote's `[…]`:
/// the kernel's (`read_footnote_number`), or a numeric register and what goes on from it, `\value{footnote}-1`, which calc
/// evaluates (calc.sty:60)? A look alone, silent: `\setcounter` reads it again and reports.
fn is_footnote_number(given: &Tokens) -> Result<bool> {
  let hold = util::logger::DiagnosticsHold::begin();
  let mut number = latexml_engine::latex_constructs::read_footnote_number(given)?.is_some();
  if !number && let (Some(first), _) = read_braced(given.clone(), read_non_blank_non_call)? {
    number = lookup_definition(&first)?
      .is_some_and(|definition| matches!(definition.register_type(), Some(RegisterType::Number)));
  }
  hold.discard();
  Ok(number)
}
