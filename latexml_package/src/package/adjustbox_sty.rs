use latexml_core::common::color;

use crate::{package::color_sty, prelude::*};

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

  // adjustbox.sty:999-1004 centres `valign=c` on the math axis by `$\vcenter{\hbox{…}}$`, and so do we; but a caption
  // can't leave our formula for its float (2508.10585): in text its box is centred by `\parbox`, the same `\vcenter`
  // (latex.ltx `\@iiiparbox`).
  DefConditional!("\\iflx@adjbox@captioned", { collected_box().is_some_and(|collected| a_caption_leaves(&collected)) });
  RawTeX!(r"\let\lx@save@adjbox@valign@c\adjbox@valign@c
\def\adjbox@valign@c{\ifmmode\expandafter\lx@save@adjbox@valign@c\else\expandafter\lx@adjbox@valign@c\fi}
\def\lx@adjbox@valign@c{\@collectbox{\iflx@adjbox@captioned\parbox{\wd\collectedbox}{\unhcopy\collectedbox}\else
  \lx@save@adjbox@valign@c{\unhcopy\collectedbox}\fi}}");

  // Redefined so the frame contains \BOXCONTENT, rather than (attempted) \hskip overlap
  // \adjbox@@frame{setframecolor}{fboxrule}{fboxsep}{???}
  // adjustbox.sty:1202-1209 colours the frame alone, in a group, the content beside it. Our `\@framebox` takes its colour from
  // the font, so the content states its own again: the whole may be digested again (`\@bgcolorbox`).
  DefMacro!("\\adjbox@@frame{}{}{}{}",
    "\\ifx\\@nnil#1\\@nnil\\lx@adjbox@frame{#2}{#3}{}\\else{\\lx@adjbox@keep@color#1\\lx@adjbox@frame{#2}{#3}{\\lx@adjbox@kept@color}}\\fi");
  DefMacro!("\\lx@adjbox@frame{}{}{}",
    "\\ifx\\@nnil#1\\@nnil\\else\\adjsetlength\\fboxrule{#1}\\fi\\ifx\\@nnil#2\\@nnil\\else\\adjsetlength\\fboxsep{#2}\\fi\\@framebox{#3\\BOXCONTENT}");
  DefPrimitive!("\\lx@adjbox@keep@color", {
    if let Some(font) = lookup_font() {
      assign_value("adjbox_kept_font", Stored::Font(font), None);
    }
  });
  DefPrimitive!("\\lx@adjbox@kept@color", sub[_args] {
    // (no colour package: adjustbox.sty has said so, and there is no colour to keep)
    if !is_defined("\\lx@color") {
      return Ok(Vec::new());
    }
    let color = match lookup_value("adjbox_kept_font") {
      Some(Stored::Font(font)) => font.color.unwrap_or(color::BLACK),
      _ => color::BLACK,
    };
    merge_font(fontmap!(color => color));
    Ok(vec![color_sty::color_box(&color)?])
  });

  // Since adjustbox is adapting the already digested content in \BOXCONTENT,
  // and we encode color & bgcolor in the font, which is already incorporated into the box
  // we need to RE-digest the box, to apply the changed color!
  // `\color` means the background in `#1` only. In the box digested again, the `\color[rgb]{…}` of its coloured text and the
  // `\pagecolor[model]{spec}` of a `\colorbox` are ours, whatever the document's commands read.
  DefMacro!(
    "\\@bgcolorbox{}",
    "{\\let\\color\\lx@pagecolor\\hbox{#1\\let\\color\\lx@color\\let\\pagecolor\\lx@pagecolor\\lx@RE@BOXCONTENT}}"
  );

  // Perl L44-48: looks up \collectedbox register, reverts & re-digests the box.
  DefPrimitive!("\\lx@RE@BOXCONTENT", sub[_args] {
    if let Some(collected) = collected_box() {
      let reverted = collected.revert()?;
      return digest(reverted).map(|d| vec![d]);
    }
    Ok(Vec::new())
  });
});

/// The box register `\collectedbox` holds (collectbox.sty).
fn collected_box() -> Option<Digested> {
  let number = lookup_register("\\collectedbox", Vec::new()).ok()??;
  match lookup_value(&s!("box{}", number.value_of())) {
    Some(Stored::Digested(collected)) => Some(collected),
    _ => None,
  }
}

/// Whether a caption in `collected` leaves it for the float around: one in a vertical box, where TeX sets a caption (our
/// `\captionbox` makes none), at any depth. A sub-float's caption stays in it, as one in a table's cell does.
fn a_caption_leaves(collected: &Digested) -> bool {
  let mut seen = rustc_hash::FxHashSet::default();
  let mut open = vec![(collected.clone(), false)];
  while let Some((item, vertical)) = open.pop() {
    // (a box may hold its content both as an argument and as a property)
    if item.has_property("floatwidth") || !seen.insert((item.as_ptr(), vertical)) {
      continue;
    }
    let inside = vertical || item.get_property_string("mode").ends_with("vertical");
    let mut content = Vec::new();
    match item.data() {
      DigestedData::List(list) => content.clone_from(&list.borrow().boxes),
      DigestedData::Whatsit(whatsit) => {
        let whatsit = whatsit.borrow();
        if vertical && whatsit.get_definition().get_cs_name() == "\\lx@@caption" {
          return true;
        }
        content.extend(whatsit.get_args().iter().flatten().cloned());
        for (_, property) in whatsit.get_properties() {
          match property {
            Stored::Digested(inner) => content.push(inner.clone()),
            Stored::VecDigested(inner) => content.extend(inner.iter().cloned()),
            _ => {},
          }
        }
      },
      _ => {},
    }
    open.extend(content.into_iter().map(|item| (item, inside)));
  }
  false
}
