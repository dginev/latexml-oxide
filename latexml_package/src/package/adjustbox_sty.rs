use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: adjustbox.sty.ltxml
  // No calc: the adjcalc.sty adjustbox reads loads it on its `calc` option or without e-TeX only (adjcalc.sty:24-43), so
  // `p{4.2cm\ttfamily\tiny}` keeps TeX's own reading and `\widthof` is undefined, as in pdflatex (2310.11324, 2308.05984,
  // 2308.04030). 2401.06320's `\setlist{labelwidth=\widthof{…}}` is for a list it never begins (enumitem_sty.rs).
  // Its trimclip reads the clipping driver graphics chose (`\Gin@driver`, graphics_sty.rs; trimclip.sty:24, :252-258):
  // tc-pdftex.def for PDF output, as pdflatex, and no pgf. With the driver empty it read its fall-back, tc-pgf.def,
  // and pgf, whose code a class leaving `|` active broke (sn-jnl's program.sty:521; 2202.10115, 2306.09847,
  // 2507.09618, 6 errors each): that load read `|` as other here before the driver was given.
  InputDefinitions!("adjustbox", noltxml => true, extension => Some(Cow::Borrowed("sty")));

  // No `\par` before the environment, which Perl forces (adjustbox.sty.ltxml:31, KNOWN_PERL_ERRORS #1583): the box
  // stands in its line (adjustbox.sty:94-126, collectbox.sty:205-216 `\noindent`), in a formula too (2306.01527).

  // A Gin key that adjustbox leaves to graphicx (adjustbox.sty:144) reaches no box here (row ADJBOXSIZE; Perl the same):
  // the box it should size or turn states nothing (`\Gscale@@box`). The lengths of `max width=` & co. are read before
  // the `\scalebox` they compute.
  RawTeX!(r"\let\lx@save@adjustbox@\adjustbox@
\def\adjustbox@{\def\KV@Gin@width##1{\lx@resize@unread\let\Gin@ewidth\@empty\let\Gin@eheight\@empty}\let\KV@Gin@height\KV@Gin@width
  \let\KV@Gin@totalheight\KV@Gin@width\let\KV@Gin@angle\KV@Gin@width\lx@save@adjustbox@}
\let\lx@save@@minmaxsizebox\@minmaxsizebox
\def\@minmaxsizebox{\lx@hold@length@reads\lx@save@@minmaxsizebox}");

  // adjustbox.sty:719-731 `center`, `left`, `right`, `inner` and `outer` set `\hb@xt@<width>{#2\BOXCONTENT#3}`, an `\hss`
  // on the free sides: `\makebox`'s box, whose markup states where its content stands (2111.01192). The sides are run to
  // count the `\hss`, for `outer` asks for the page first.
  RawTeX!(r"\def\@adjbox@halign#1#2#3{\begingroup\adjsetlength\@tempdima{#1}%
  \let\lx@adjbox@hss\hss\@tempcnta\z@\def\hss{\advance\@tempcnta\@ne}#2\multiply\@tempcnta\tw@#3\let\hss\lx@adjbox@hss
  \@makebox[\@tempdima][\ifcase\@tempcnta l\or l\or r\else c\fi]{\BOXCONTENT}\lx@adjbox@center@images\endgroup}");
  // The images of the centred box just built are centred as `\centering` marks them: the stylesheets set an image as a
  // block, which the box's `align` does not move (2111.01192).
  DefConstructor!("\\lx@adjbox@center@images", "", sizer => "0", alias => "",
  after_construct => sub[document, _whatsit] {
    if let Some(node) = document.get_node().get_last_child()
      && node.get_attribute("align").as_deref() == Some("center")
    {
      for mut child in node.get_child_elements() {
        if document::get_node_qname(&child) == pin!("ltx:graphics") {
          document.add_class(&mut child, "ltx_centering")?;
        }
      }
    }
  });

  // adjustbox.sty:999-1004 centres `valign=c` on the math axis by `$\vcenter{\hbox{…}}$` (tex.web §736). In text the box is
  // raised to there, as `valign=M` is (:993), and is no formula: a caption in it stays the float's (2508.10585).
  // `\check@mathfonts` is the `$`'s: `\textfont2` is the size's.
  RawTeX!(r"\let\lx@save@adjbox@valign@c\adjbox@valign@c
\def\adjbox@valign@c{\ifmmode\expandafter\lx@save@adjbox@valign@c\else\expandafter\lx@adjbox@valign@c\fi}
\def\lx@adjbox@valign@c{\@collectbox{\leavevmode\hbox{\check@mathfonts
  \raise\dimexpr.5\dp\collectedbox-.5\ht\collectedbox+\fontdimen22\textfont2\relax\copy\collectedbox}\lx@adjbox@inline@images}}");
  // An image in it keeps the class the formula gave its box: the stylesheets set one in a plain box on a line of its own.
  DefConstructor!("\\lx@adjbox@inline@images", "", sizer => "0", alias => "",
  after_construct => sub[document, _whatsit] {
    if let Some(mut node) = document.get_node().get_last_child()
      && document::get_node_qname(&node) == pin!("ltx:text")
      && node
        .get_child_elements()
        .iter()
        .any(|child| document::get_node_qname(child) == pin!("ltx:graphics"))
    {
      document.add_class(&mut node, "ltx_markedasmath")?;
    }
  });

  // Redefined so the frame contains \BOXCONTENT, rather than (attempted) \hskip overlap
  // \adjbox@@frame{setframecolor}{fboxrule}{fboxsep}{???}
  DefMacro!("\\adjbox@@frame{}{}{}{}",
    "#1\\ifx\\@nnil#2\\@nnil\\else\\adjsetlength\\fboxrule{#2}\\fi\\ifx\\@nnil#3\\@nnil\\else\\adjsetlength\\fboxsep{#3}\\fi\\@framebox{\\BOXCONTENT}");

  // Since adjustbox is adapting the already digested content in \BOXCONTENT,
  // and we encode color & bgcolor in the font, which is already incorporated into the box
  // we need to RE-digest the box, to apply the changed color!
  DefMacro!("\\@bgcolorbox{}", "{\\let\\color\\pagecolor\\hbox{#1\\lx@RE@BOXCONTENT}}");

  // Perl L44-48: looks up \collectedbox register, reverts & re-digests the box.
  DefPrimitive!("\\lx@RE@BOXCONTENT", sub[_args] {
    if let Ok(Some(cbox_val)) = lookup_register("\\collectedbox", Vec::new()) {
      let box_name = s!("box{}", cbox_val.value_of());
      if let Some(Stored::Digested(d)) = lookup_value(&box_name) {
        let reverted = d.revert()?;
        return digest(reverted).map(|d| vec![d]);
      }
    }
    Ok(Vec::new())
  });
});
