## Rows

Residuals of PICFOLABEL (REV_PICFOLABEL); both are the same on its base (INLINETIKZBASE).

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

## Closes

  - PICFOLABEL (new: a node label in a box — `\scalebox`, `\resizebox`, `\rotatebox`, `\parbox`, a tabular — in a picture
    inside a formula, and a boxed `minipage` in a formula, carried the core serializer's indentation into the `m:mtext`
    as NBSPs: the label ~19 px above its shape's centre, a tabular label beside its frame (2001.07488 ar5iv issue 30,
    2404.07016); an indentation run stays whitespace, OXIDIZED_DESIGN_DIVERGENCES #1295, KNOWN_PERL_ERRORS #1444 for
    Perl's `latexmlpost`-from-file path; guards `perfect_kernel_batchinlinetikzbase`)
