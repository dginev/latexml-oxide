## Rows

Residuals found by ZEROPICPAINT's probes and review (pdflatex TL 2025). Placement by the row-inflow rule
(SYNC_STATUS.md:115, DG 2026-12-09): MAKEBOX00TOP is wrong visible content with no corpus witness
measured, and ZEROPICWRAP a design successor whose shapes have no corpus witness (the advisor's recommendation, DG to rule), so the v0.8.2 list.

v0.8.2:

  - ZEROPICWRAP — [css] ZEROPICPAINT's 1px floor sits on the svg, so it fights each container's auto margins one case at
    a time (OD #1314) and grows a panel cell by 1px, which wraps two zero pictures in a `\centering` panel figure's cell
    (133/267px under LaTeXML.css) or a zero picture between two `minipage` panels (68px under ar5iv.css); no corpus
    witness of either wrap. Fix: wrap the floored svg in a zero-size box, `<span class="{the svg's classes}
    ltx_picture_zero" style="display:inline-block;width:{w}px;height:{h}px"><svg width/height floored to 1.00, no class,
    style="display:block;margin-right:{w-floored}px">`, the inner `<g transform>` as Perl writes it (the inner
    `margin-right` keeps right-to-left text exact). The inner svg is never positioned, floated or a flex item (an
    absolutely positioned one covered the labels picture after it). The span loses three rules that select the svg, to
    be mirrored onto `.ltx_picture_zero`: LaTeXML.css:834 `.ltx_centering{display:block;margin:auto}` (the inline
    `display` wins; unmirrored 409px), ar5iv.css `.ltx_para>svg:only-child{…;margin:auto;display:block}` (416px),
    ar5iv.css `svg{z-index:var(--z-below)}` (the drawing paints over the text, 1104.2983 S1.F1 in Firefox). Measured by
    the ZEROPICPAINT advisor on the 67 changed papers: wrapper + the mirrors 0.00px in 67/67 (Chrome) and 66/67
    (Firefox, the 2606.23979 noise) under both sheets, and 0.00 on both probes; the shipped design ≤ 1px on 67, 65, 66
    and 64 of 67 by the advisor's measure and 67, 64, 66 and 65 by round 3's corpus check (LaTeXML.css Chrome, Firefox;
    ar5iv.css Chrome, Firefox; Firefox noise moves between the columns), each exception listed in OD #1314. Needs an
    ar5iv-css release and pin bump (DG); with it `svg.rs` returns to Perl's sizes and `atom_box_parts`'s give-back goes; 3

  - MAKEBOX00TOP — [binding] a `\makebox(0,0){…}` in running text, outside any picture, becomes a 67.65px-wide svg
    where TeX's box takes no room, the text after it is drawn inside that svg as an `svg:text`, and a `\color` in it
    is lost: `c\makebox(0,0){\color{red}\rule{40pt}{2pt}}d` (pdflatex "cd" touching, the red rule over them; ours
    a black rule, "c", a gap, "d"; MAIN1362 and after ZEROPICPAINT alike). Synthetic (no corpus witness measured), not
    classified against Perl; 1
