## Rows

Residuals of PICFOLABEL (REV_PICFOLABEL, PFLWIDTH); each is the same on its base (INLINETIKZBASE).

LONG_TAIL:

  - GUARDNBSPNORM — [tests] `normalize_markup` (`latexml_oxide/src/util/test.rs`, under `xml_elements` and
    `assert_element`) treats an NBSP as collapsible whitespace (Rust `char::is_whitespace`) and erases a whitespace run
    holding a newline at a tag boundary, so a whole-element guard cannot see an NBSP line ("\u{a0}\n"): minimal
    `normalize_markup("<a>\u{a0}\n<b/></a>") == "<a><b/></a>"`. Fix shape: collapse only ASCII whitespace; repins the
    guards that embed NBSPs. `perfect_kernel_batchinlinetikzbase` counts NBSP texts in the raw page meanwhile. 1
  - RAWMTEXTNBSP — [post] raw markup in an `m:mtext` (the `_` arm of post `mathml/mod.rs`, a `\raisebox`ed or
    `\fbox`ed `minipage` in a formula) turns an authored edge space of its texts into an NBSP
    (`rebuild_text_subtree_with_doc(node, true, …)`), where Perl clones it verbatim (Post/MathML.pm:1064-1073). No
    minimal input found yet (a one-paragraph `minipage` in a formula goes through `mpadded`/`pmml_text_aux`); a
    visible difference is unlikely (an NBSP for a space at a text edge). Synthetic; 1
  - PICFOLABELEVEN — [post] in a picture or boxed `minipage` inside a formula, an authored line end followed by an even
    number of spaces next to markup (`\fbox{t}<EOL>\ \ \fbox{u}`; `\obeyspaces` with two spaces at a line's start) has
    the core serializer's indentation shape ("\n" + 2k spaces), so `is_serializer_indentation` keeps it as whitespace
    where Perl `latexmlc` gives one NBSP (OXIDIZED_DESIGN_DIVERGENCES #1295). Renders the same between inline boxes;
    differs at a block edge. The cure is the handoff: give post the tree without indentation, as Perl's in-memory DOM.
    Repros `scratch_revPICFOLABEL1/p/ob.tex`, the m16 probe of the PICFOLABEL round-1 report. Synthetic; 1
  - PFLBINLSPACE — [post] after an atom rewrapped for negative space, a following Bin `<mo>` keeps its
    dictionary `lspace` though the mpadded's width already holds TeX's space before it (Perl adjust_pair,
    Post/MathML.pm:1256-1260, adds the space to the mpadded and leaves the mo): the 0.222em before `\otimes` counts
    twice, the operator 0.2em right of pdflatex's. Minimal: the KNOWN_PERL_ERRORS #1446 trigger (repro
    `graphics-tikz/picture_before_negative_space_in_formula_keeps_its_width`). Perl-origin; synthetic; 1
  - PFLRPAD — [core] eight `\!` in a formula give the XMath an `rpadding` of -13.6pt where TeX's eight -3mu are
    -13.33pt (each `\!` -1.7pt, rounded?): the mpadded after a picture is 0.03em narrower than pdflatex's box
    (1.862em vs 1.889em, same repro). Perl -13.3pt. Uninvestigated; synthetic; 1

## Closes

  - PICFOLABEL (new: a node label in a box — `\scalebox`, `\resizebox`, `\rotatebox`, `\parbox`, a tabular — in a picture
    inside a formula, and a boxed `minipage` in a formula, carried the core serializer's indentation into the `m:mtext`
    as NBSPs: the label ~19 px above its shape's centre, a tabular label beside its frame (2001.07488 ar5iv issue 30,
    2404.07016); an indentation run stays whitespace, OXIDIZED_DESIGN_DIVERGENCES #1295, KNOWN_PERL_ERRORS #1444 for
    Perl's `latexmlpost`-from-file path; guards `perfect_kernel_batchinlinetikzbase`)
  - PFLWIDTH (new in PICFOLABEL round 1, and wrong on its base: the `m:mpadded` around a picture followed by negative
    space measured the svg's label text and indentation, 0em on the base and up to 48.8em for a 10em picture with the
    indentation kept (2607.15091, 2312.16301, 1611.07444, hep-th0208058); an svg, graphic or rule counts its declared
    width, OXIDIZED_DESIGN_DIVERGENCES #1296, KNOWN_PERL_ERRORS #1446 for Perl's 882.794em; guard
    `perfect_kernel_batchinlinetikzbase::picture_before_negative_space_in_formula_keeps_its_width`)
