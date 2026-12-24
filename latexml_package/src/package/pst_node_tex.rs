//! pst-node.tex: PSTricks nodes, connections, labels and `{psmatrix}`, read raw by pst-node.sty, pst-tree, pst-circ,
//! pstricks-add and a document's own `\input`. What stands here is what the raw file leaves to PostScript.
use crate::prelude::*;

/// Where the last label at a point of a picture ends, in pixels: a working attribute of the element that set the point.
const LABELS_END: &str = "_labelsend";
/// The gap between two such labels, in pixels: more than a word space, for a page font wider than TeX's.
const LABEL_GAP: f64 = 8.0;

#[rustfmt::skip]
LoadDefinitions!({
  InputDefinitions!("pst-node", extension => Some(Cow::Borrowed("tex")), noltxml => true);

  // The connections (`\ncline`, `\nccircle`) and `{psmatrix}`'s alignment are the raw file's: a stub that missed an argument
  // form printed it (1304.4491), and a no-op `{psmatrix}` left its `&` stray (0705.2689, 1712.01407).

  // A label (pst-node.tex:838-905, :1080-1090, `\nput@ii`): the raw file sets it in a box of no size for PostScript to
  // move, so all the labels of a diagram lay over each other (1608.07260). Here it stands in the line at its own size,
  // apart from what is before it, and reverts to its command (1212.5853). Its place is not computed (row PSTLABELPLACE).
  // In a picture it moves nothing: a group at the current point, beside the labels that point has already.
  DefConstructor!("\\lx@pst@setlabel Undigested Undigested {}", sub[document, args, _props] {
      let Some(Some(label)) = args.get(2) else { return Ok(()); };
      let here = document.get_element();
      if document.findnode("ancestor-or-self::ltx:picture", here.as_ref()).is_none() {
        document.absorb(label, None)?;
        return Ok(());
      }
      let (width, height, depth, ..) = label.clone().get_size(None)?;
      let mut group = document.open_element("ltx:g",
        Some(map!("innerwidth" => width.to_attribute(), "innerheight" => height.to_attribute(),
          "innerdepth" => depth.to_attribute())), None)?;
      if let Some(mut point) = document.findnode("ancestor::*[self::ltx:picture or @transform][1]", Some(&group)) {
        let x = point.get_attribute(LABELS_END).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
        document.set_attribute(&mut group, "transform", &format!("translate({x:.2},0)"))?;
        let end = x + width.px_value(None) + LABEL_GAP;
        point.set_attribute(LABELS_END, &format!("{end:.2}"))?;
      }
      // One line of text: the pieces of `$=$ [Thm. 2]` would each stand at the group's origin (0910.0281 Fig. 7).
      document.open_element("ltx:text", None, None)?;
      document.absorb(label, None)?;
      document.close_element("ltx:text")?;
      document.close_element("ltx:g")?;
    },
    reversion => "#1{#2}", mode => "restricted_horizontal", enter_horizontal => true);
  // Nor is the place of what it draws: a legend's `\ncput{\psdot}` is no point of the plot (1501.02483, 2212.04324).
  DefPrimitive!("\\lx@pst@unplaced", { assign_value("lx_in_pspicture", Stored::Bool(false), None); });
  // In a `\pstree`, which sets `shortput=tab`, a label keeps TeX's width 0: pst-tree.tex:297 refuses a root wider than that
  // ("Extraneous space in root node", 2503.06763).
  RawTeX!(r"\begingroup\psset{shortput=tab}\global\let\lx@pst@tab\pst@shortput\endgroup
\long\def\lx@pst@label#1#2#3{\pst@killglue\begingroup\use@par\lx@ps@mathflag\lx@pst@unplaced
\ifx\pst@shortput\lx@pst@tab\hbox to\z@{\lx@pst@setlabel{#2}{#3}{\lx@ps@mathbox{#3}}\hss}%
\else\ifmmode\else\leavevmode\space\fi
\lx@pst@setlabel{#2}{#3}{\ifnum\lx@ps@mathmode>\z@\space\fi\lx@ps@mathbox{#3}}\fi\endgroup#1}
\def\ncput@i{\lx@pst@label\pst@shortput\ncput}
\def\naput@i{\lx@pst@label\pst@shortput\naput}
\def\nbput@i{\lx@pst@label\pst@shortput\nbput}
\def\Lput@v{\lx@pst@label\pst@shortput\ncput}
\def\tvput@i{\lx@pst@label\pst@shortput\tvput}
\def\tlput@i{\lx@pst@label\pst@shortput\tlput}
\def\trput@i{\lx@pst@label\pst@shortput\trput}
\def\thput@i{\lx@pst@label\pst@shortput\thput}
\def\taput@i{\lx@pst@label\pst@shortput\taput}
\def\tbput@i{\lx@pst@label\pst@shortput\tbput}
\def\nput@i#1#2{\lx@pst@label\ignorespaces{\nput{#1}{#2}}}");

  // A node with a body is its body: the raw boxes would put `\hbox{\hbox{$\textstyle{X}$}}` into a formula's `tex`.
  // The group is chosen before the body: xy-pic looks at the token after it, which may be no `\fi` (1609.02695).
  // Every node but `\rnode` is a `\pst@object` (pst-node.tex:241-397).
  RawTeX!(r"\def\rnode{\@ifstar{\lx@pst@node{}}{\lx@pst@node{}}}
\def\Rnode{\@ifstar{\lx@pst@node\lx@ps@object}{\lx@pst@node\lx@ps@object}}
\def\lx@pst@node#1{\@ifnextchar[{\lx@pst@node@i{#1}}{\lx@pst@node@i{#1}[]}}
\long\def\lx@pst@node@i#1[#2]#3#4{\csname lx@pst@body@\ifmmode\ifpsmathbox g\else h\fi\else g\fi\endcsname{#1#4}}
\long\def\lx@pst@body@g#1{{#1}}\def\lx@pst@body@h{\hbox}
\let\circlenode\Rnode \let\Circlenode\Rnode \let\ovalnode\Rnode \let\dianode\Rnode \let\trinode\Rnode");

  // `\fnode*[par](x,y){name}` (:466-503) writes its frame's PostScript itself, about its coordinate, or about the current
  // point in a box of its size (`nodealign`).
  RawTeX!(r"\let\lx@pst@fnode\fnode@ii
\def\fnode@ii(#1)#2{\begingroup\use@par\ifPst@nodealign\else\rput(#1){\begingroup
  \edef\lx@pst@corner{(-\psk@framewidth pt,-\psk@frameheight pt)(\psk@framewidth pt,\psk@frameheight pt)}%
  \if@star\def\lx@pst@star{*}\else\let\lx@pst@star\@empty\fi
  \expandafter\expandafter\expandafter\psframe@\expandafter\lx@pst@star\lx@pst@corner}\fi\endgroup\lx@pst@fnode(#1){#2}}");

  // `\cnodeput*[par]{angle}(x,y){name}{stuff}` (pst-node.tex:206-220): the body at its coordinate, by our `\rput`; the
  // raw one is a box of no width in the line (cs0702114). Guard `perfect_kernel_batch73a::cnodeput_reads_its_coordinate`.
  RawTeX!(r"\def\cnodeput{\@ifstar\lx@pst@cnodeput\lx@pst@cnodeput}
\def\lx@pst@cnodeput{\@ifnextchar[\lx@pst@cnodeput@opt\lx@pst@cnodeput@i}
\def\lx@pst@cnodeput@opt[#1]{\lx@pst@cnodeput@i}
\def\lx@pst@cnodeput@i{\@ifnextchar(\lx@pst@cnodeput@iii\lx@pst@cnodeput@ii}
\def\lx@pst@cnodeput@ii#1{\@ifnextchar(\lx@pst@cnodeput@iii{\lx@pst@cnodeput@iii(0,0)}}
\long\def\lx@pst@cnodeput@iii(#1)#2#3{\rput(#1){\hbox{#3}}}
\let\Cnodeput\cnodeput");

  // `\psspan{n}` counts on `\mscount`, which pst-node.tex:1161 lets to `\@multicnt`, the register latex.ltx's `\sp@n`
  // steps (:16753), only when `\mscount` is undefined. Stated unconditionally here, so a 2.09 document's `\mscount`
  // (latex209.def:236), where pdflatex loops, spans too (2503.06763). OXIDIZED_DESIGN_DIVERGENCES #1256.
  RawTeX!(r"\ifdefined\@multicnt\let\mscount\@multicnt\fi");
});
