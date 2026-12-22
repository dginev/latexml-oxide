use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: adjustbox.sty.ltxml
  // adjustbox.sty `\RequirePackage{adjcalc}` + `\RequirePackage{calc}` at its top —
  // calc supplies \widthof/\heightof/\depthof. The raw InputDefinitions below does not
  // reliably propagate adjustbox's own `\RequirePackage{calc}`, so docs that use
  // \widthof (e.g. via enumitem `labelwidth=\widthof{...}`) without explicitly loading
  // calc get \widthof undefined. Load calc explicitly first (faithful — adjustbox
  // requires it). Witness 2401.06320. RUST-ONLY (Perl loads calc via adjustbox).
  RequirePackage!("calc");
  // Its trimclip reads the clipping driver graphics chose (`\Gin@driver`, graphics_sty.rs; trimclip.sty:24, :252-258):
  // tc-pdftex.def for PDF output, as pdflatex, and no pgf. With the driver empty it read its fall-back, tc-pgf.def,
  // and pgf, whose code a class leaving `|` active broke (sn-jnl's program.sty:521; 2202.10115, 2306.09847,
  // 2507.09618, 6 errors each): that load read `|` as other here before the driver was given.
  InputDefinitions!("adjustbox", noltxml => true, extension => Some(Cow::Borrowed("sty")));

  // Some strategic redefinitions
  // collectbox's approach to starting a block for environments isn't quite working; Force a \par
  Let!("\\lx@save@@adjustbox", "\\@adjustbox");
  DefMacro!("\\@adjustbox", "\\ifcollectboxenv\\par\\fi\\lx@save@@adjustbox");

  // A Gin key that adjustbox leaves to graphicx (adjustbox.sty:144) reaches no box here (row ADJBOXSIZE; Perl the same):
  // the box it should size or turn states nothing (`\Gscale@@box`). The lengths of `max width=` & co. are read before
  // the `\scalebox` they compute.
  RawTeX!(r"\let\lx@save@adjustbox@\adjustbox@
\def\adjustbox@{\def\KV@Gin@width##1{\lx@resize@unread}\let\KV@Gin@height\KV@Gin@width
  \let\KV@Gin@totalheight\KV@Gin@width\let\KV@Gin@angle\KV@Gin@width\lx@save@adjustbox@}
\let\lx@save@@minmaxsizebox\@minmaxsizebox
\def\@minmaxsizebox{\lx@hold@length@reads\lx@save@@minmaxsizebox}");

  // Redefined so the frame contains \BOXCONTENT, rather than (attempted) \hskip overlap
  // \adjbox@@frame{setframecolor}{fboxrule}{fboxsep}{???}
  DefMacro!("\\adjbox@@frame{}{}{}{}",
    "\\ifx\\@nnil#2\\@nnil\\else\\adjsetlength\\fboxrule{#2}\\fi\\ifx\\@nnil#3\\@nnil\\else\\adjsetlength\\fboxsep{#3}\\fi\\@framebox{\\BOXCONTENT}");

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
