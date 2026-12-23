use crate::prelude::*;
#[rustfmt::skip]
LoadDefinitions!( {
  LoadPool!("LaTeX");
  // The text family slides.cls:104-106 sets, kept by the lock of `\rmdefault` & co. for `text_metrics_known`.
  RawTeX!(r"\def\lx@dropped@rmdefault{lcmss}\def\lx@dropped@sfdefault{lcmss}\def\lx@dropped@ttdefault{lcmtt}");
  //**********************************************************************
  // Option handling
  for option in [
    "letterpaper",
    "legalpaper",
    "executivepaper",
    "a4paper",
    "a5paper",
    "b5paper",
    "landscape",
    "clock",
    "final",
    "draft",
    "titlepage",
    "notitlepage",
    "onecolumn",
    "twocolumn",
  ]
  .iter()
  {
    DeclareOption!(*option, None);
  }

  DeclareOption!("leqno", sub { AssignMapping!("DOCUMENT_CLASSES", "ltx_leqno" => true); });
  // `\input{fleqn.clo}` (fleqn_sty.rs `fleqn_clo`).
  DeclareOption!("fleqn", sub { fleqn_sty::fleqn_clo()?; });

  ProcessOptions!();

  //**********************************************************************
  // Document structure.
  RelaxNGSchema!("LaTeXML");

  DefConditional!("\\if@bw");
  DefConditional!("\\if@clock");
  DefConditional!("\\if@makingslides");
  DefConditional!("\\if@onlynotesw");
  DefConditional!("\\if@onlyslidesw");
  DefConditional!("\\if@titlepage");
  DefConditional!("\\if@visible");

  DefMacro!("\\ifourteenpt",   "13.82");
  DefMacro!("\\iseventeenpt",  "16.59");
  DefMacro!("\\itwentypt",     "19.907");
  DefMacro!("\\itwentyfourpt", "23.89");
  DefMacro!("\\itwentyninept", "28.66");
  DefMacro!("\\ithirtyfourpt", "34.4");
  DefMacro!("\\ifortyonept",   "41.28");

  // \newifg Token — just delegates to \newif
  DefMacro!("\\newifg Token", "\\newif#1");
  DefConditional!("\\ifG@slidesw");

  Let!("\\@topfil", "\\vfil");
  Let!("\\@botfil", "\\vfil");

  DefConstructor!("\\addtime Number", "<ltx:note>add time #1</ltx:note>", sizer => sub[_whatsit] { Ok(out_of_line_size()) });
  DefConstructor!("\\settime Number", "<ltx:note>set time #1</ltx:note>", sizer => sub[_whatsit] { Ok(out_of_line_size()) });

  // Hmm... should be saving the color and restoring upon visible.
  // CSS3 has an opacity property (0--1)
  DefPrimitive!("\\invisible", None, font => {opacity => "0" });
  DefPrimitive!("\\visible",   None, font => {opacity => "1" });

  // Perl slides.cls.ltxml:82-85: a Note of the current font, no box.
  DefPrimitive!("\\showfont", {
    Note!(s!("FONT IS: {}", lookup_font().map(|f| f.stringify()).unwrap_or_default()));
  });

  RequirePackage!("color");
  def_macro_noop("\\blackandwhite")?;
  def_macro_noop("\\colors{}")?;
  def_macro_noop("\\colorslides{}")?;

  def_macro_noop("\\setupcounters")?;

  def_macro_noop("\\ps@headings")?;
  def_macro_noop("\\ps@note")?;
  def_macro_noop("\\ps@overlay")?;
  def_macro_noop("\\ps@slide")?;

  //**********************************************************************
  // The core sectioning commands are defined in LaTeX.pm
  // but the counter setup, etc, depends on slides
  NewCounter!("slide",   "document", idprefix => "s",  nested => vec!["overlay"]);
  NewCounter!("overlay", "slide",    idprefix => "o");
  NewCounter!("note",    "document", idprefix => "n");

  DefMacro!("\\theslide",   "\\arabic{slide}");
  DefMacro!("\\thenote",    "\\arabic{note}");
  DefMacro!("\\theoverlay", "\\theslide.\\arabic{overlay}");

  NewCounter!("equation", "document", idprefix => "E");
  DefMacro!("\\theequation", "\\arabic{equation}");

  NewCounter!("@itemizei", "document", idprefix => "I");

  DefMacro!("\\theenumi",   "\\arabic{enumi}");
  DefMacro!("\\theenumii",  "\\alph{enumii}");
  DefMacro!("\\theenumiii", "\\roman{enumiii}");
  DefMacro!("\\theenumiv",  "\\Alph{enumiv}");
  DefMacro!("\\labelenumi", "\\theenumi.");
  DefMacro!("\\labelenumii", "(\\theenumii)");
  DefMacro!("\\labelenumiii", "\\theenumiii.");
  DefMacro!("\\labelenumiv", "\\theenumiv.");

  //**********************************************************************

  AssignValue!("DOSLIDES" => true, Some(Scope::Global));
  AssignValue!("DONOTES"  => true, Some(Scope::Global));

  DefPrimitive!("\\onlynotes", {
    AssignValue!("DONOTES"  => true,  Some(Scope::Global));
    AssignValue!("DOSLIDES" => false, Some(Scope::Global));
  });

  DefPrimitive!("\\onlyslides", {
    AssignValue!("DONOTES"  => false, Some(Scope::Global));
    AssignValue!("DOSLIDES" => true,  Some(Scope::Global));
  });

  DefEnvironment!("{slide}",
    "<ltx:slide xml:id='#id'>#tags#body</ltx:slide>",
    properties => { RefStepCounter!("slide") }
  );

  DefEnvironment!("{overlay}",
    "<ltx:slide xml:id='#id'>#tags#body</ltx:slide>",
    properties => { RefStepCounter!("overlay") }
  );

  DefEnvironment!("{note}",
    "<ltx:note xml:id='#id'>#tags#body</ltx:note>",
    properties => { RefStepCounter!("note") }
  );

  //======================================================================
  DefPrimitive!("\\tiny",         None, font => {size => 5 });
  DefPrimitive!("\\scriptsize",   None, font => {size => 7 });
  DefPrimitive!("\\footnotesize", None, font => {size => 8 });
  DefPrimitive!("\\small",        None, font => {size => 9 });
  DefPrimitive!("\\normalsize",   None, font => {size => 10 });
  DefPrimitive!("\\large",        None, font => {size => 12 });
  DefPrimitive!("\\Large",        None, font => {size => 14.4 });
  DefPrimitive!("\\LARGE",        None, font => {size => 17.28 });
  DefPrimitive!("\\huge",         None, font => {size => 20.74 });
  DefPrimitive!("\\Huge",         None, font => {size => 29.8 });
  // size10.clo:54 (every `size*.clo`): `\normalsize` is EXECUTED right after
  // the size commands are defined, which is what sets `\@currsize` to the size
  // command itself (latex.ltx:14107 `\let\@currsize#1` via `\@setfontsize`;
  // our size switch lets it in dialect.rs). `\ifx\@currsize\normalsize` then
  // holds from the start (ltugboat's `\SMC` cascade, latex-doc-ptr; Gemini L5).
  Digest!("\\normalsize")?;
});
