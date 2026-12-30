//! Red/green guards for batch PICCAP: a `\caption` closing a minipage in a picture's `\put`, `\makebox(w,h)` or
//! `\framebox(w,h)` in a figure. The caption hoist (`insert_block_as`, `tail_home`) climbed out of the drawing to the
//! figure and left the insertion point there, while `\put`'s and `\makebox`'s `ltx:g` were still being built:
//! `Attempt to close </ltx:g>, which isn't open` per `\makebox`, and the next `\put` landed in a second picture after
//! the caption, silently. A caption leaving a LaTeX picture's drawing now goes to its float only when
//! `picture_caption_hoist_is_safe` holds, and the insertion point stays in the drawing, where Perl's ends
//! (TeX_Box.pool.ltxml:477 `closeToNode($context, 1)`); otherwise the caption stays in its box as a figure panel,
//! Perl's place. A TikZ node's caption keeps its hoist (`perfect_kernel_batch77s::captionof_subtype_is_refused`,
//! 2008.05535). Repros `tools/perfect_kernel/repros/captions-floats/caption_in_a_picture_box_{moves_to_its_float,
//! refusals}.tex`; witness 1007.1727. OXIDIZED_DESIGN_DIVERGENCES #529.
use latexml::util::test::assert_element;

use super::perfect_kernel_batch46::{convert_with, error_count, warning_count};

const MOVES: &str = include_str!(
  "../../../tools/perfect_kernel/repros/captions-floats/caption_in_a_picture_box_moves_to_its_float.tex"
);
const REFUSALS: &str = include_str!(
  "../../../tools/perfect_kernel/repros/captions-floats/caption_in_a_picture_box_refusals.tex"
);

/// The caption a picture's box closes is its figure's own, after the picture, and the picture stays whole: a
/// `\makebox(w,h)` with a `\label` (the `ltx:g` its constructor closes; the label on the figure), a bare `\put`
/// followed by another `\put` (`LATER` in the same picture: the insertion point stayed in the drawing), the
/// `\framebox(w,h)` twin (its frame `ltx:rect` kept). Two captioned boxes in one picture keep Perl's panels, two
/// numbers in source order, never one float. The HTML holds every caption's text.
#[test]
fn caption_in_a_picture_box_moves_to_its_float() {
  let (log, xml) = convert_with(MOVES, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_eq!(xml.matches("<picture").count(), 4, "{xml}");
  assert_element(
    &xml,
    "figure",
    &[r#"xml:id="S0.F1""#],
    r##"<figure inlist="lof" labels="LABEL:f:boxed" panelcolumn="34.5" panelline="1" placement="htbp" xml:id="S0.F1">
      <tags>
        <tag>Figure 1</tag>
        <tag role="refnum">1</tag>
        <tag role="typerefnum">Figure 1</tag>
      </tags>
      <picture fill="none" height="5.0pt" panelwidth="0.029" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic1">
        <g innerdepth="0.0pt" innerheight="18.9pt" innerwidth="142.3pt" transform="translate(12.45,0)">
          <g class="ltx_makebox" innerdepth="0.0pt" innerheight="18.9pt" innerwidth="142.3pt" transform="translate(-94.97,0)"/>
        </g>
      </picture>
      <toccaption><tag close=" ">1</tag>Boxed.</toccaption>
      <caption><tag close=": ">Figure 1</tag>Boxed.</caption>
    </figure>"##,
  );
  assert_element(
    &xml,
    "figure",
    &[r#"xml:id="S0.F2""#],
    r##"<figure inlist="lof" panelcolumn="34.5" panelline="1" xml:id="S0.F2">
      <tags>
        <tag>Figure 2</tag>
        <tag role="refnum">2</tag>
        <tag role="typerefnum">Figure 2</tag>
      </tags>
      <picture cssstyle="font-size:10pt;--svg-text-size:10pt" fill="none" height="5.0pt" panelwidth="0.029" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic2">
        <g innerdepth="6.9pt" innerheight="11.9pt" innerwidth="142.3pt" transform="translate(12.45,0)"/>
        <g innerdepth="0.0pt" innerheight="6.8pt" innerwidth="34.3pt" transform="translate(1.38,1.38)">
          <text xml:id="pic2.1">LATER</text>
        </g>
      </picture>
      <toccaption><tag close=" ">2</tag>Bare.</toccaption>
      <caption><tag close=": ">Figure 2</tag>Bare.</caption>
    </figure>"##,
  );
  assert_element(
    &xml,
    "figure",
    &[r#"xml:id="S0.F3""#],
    r##"<figure inlist="lof" panelcolumn="34.5" panelline="1" xml:id="S0.F3">
      <tags>
        <tag>Figure 3</tag>
        <tag role="refnum">3</tag>
        <tag role="typerefnum">Figure 3</tag>
      </tags>
      <picture cssstyle="font-size:10pt;--svg-text-size:10pt" fill="none" height="5.0pt" panelwidth="0.029" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic3">
        <g innerdepth="0.0pt" innerheight="18.9pt" innerwidth="142.3pt" transform="translate(12.45,0)">
          <rect fill="none" height="4.0pt" stroke="#000000" stroke-width="0.4" width="5.0pt" x="0" y="0"/>
          <g class="ltx_makebox" innerdepth="0.0pt" innerheight="18.9pt" innerwidth="142.3pt" transform="translate(-94.97,0)"/>
        </g>
        <g innerdepth="0.0pt" innerheight="6.8pt" innerwidth="34.3pt" transform="translate(1.38,1.38)">
          <text xml:id="pic3.1">LATER</text>
        </g>
      </picture>
      <toccaption><tag close=" ">3</tag>Framed.</toccaption>
      <caption><tag close=": ">Figure 3</tag>Framed.</caption>
    </figure>"##,
  );
  assert_element(
    &xml,
    "figure",
    &[r#"xml:id="fig1""#],
    r##"<figure panelcolumn="34.5" panelline="1" xml:id="fig1">
      <picture cssstyle="font-size:10pt;--svg-text-size:10pt" fill="none" height="5.0pt" panelwidth="0.029" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic4">
        <g innerdepth="0.0pt" innerheight="18.8pt" innerwidth="85.4pt" transform="translate(0,0)">
          <g class="ltx_makebox" innerdepth="0.0pt" innerheight="18.8pt" innerwidth="85.4pt" transform="translate(-55.6,0)">
            <inline-logical-block class="ltx_minipage" vattach="bottom" width="85.4pt" xml:id="pic4.1">
              <figure class="ltx_figure_panel" inlist="lof" xml:id="S0.F4">
                <tags>
                  <tag>Figure 4</tag>
                  <tag role="refnum">4</tag>
                  <tag role="typerefnum">Figure 4</tag>
                </tags>
                <toccaption><tag close=" ">4</tag>First.</toccaption>
                <caption><tag close=": ">Figure 4</tag>First.</caption>
              </figure>
            </inline-logical-block>
          </g>
        </g>
        <g innerdepth="0.0pt" innerheight="18.9pt" innerwidth="85.4pt" transform="translate(6.92,0)">
          <g class="ltx_makebox" innerdepth="0.0pt" innerheight="18.9pt" innerwidth="85.4pt" transform="translate(-55.6,0)">
            <inline-logical-block class="ltx_minipage" vattach="bottom" width="85.4pt" xml:id="pic4.2">
              <figure class="ltx_figure_panel" inlist="lof" xml:id="S0.F5">
                <tags>
                  <tag>Figure 5</tag>
                  <tag role="refnum">5</tag>
                  <tag role="typerefnum">Figure 5</tag>
                </tags>
                <toccaption><tag close=" ">5</tag>Second.</toccaption>
                <caption><tag close=": ">Figure 5</tag>Second.</caption>
              </figure>
            </inline-logical-block>
          </g>
        </g>
      </picture>
    </figure>"##,
  );
  let html = latexml::util::test::convert_to_html_page(MOVES).expect("HTML");
  let body = &html[html.find("<body").expect("a body")..];
  for (n, caption) in ["Boxed.", "Bare.", "Framed.", "First.", "Second."]
    .iter()
    .enumerate()
  {
    let shown = format!(
      r#"<span class="ltx_tag ltx_tag_figure">Figure {}: </span>{caption}"#,
      n + 1
    );
    assert_eq!(body.matches(&shown).count(), 1, "{shown}: {body}");
  }
  assert_eq!(body.matches(">LATER<").count(), 2, "{body}");
}

/// Each condition of `picture_caption_hoist_is_safe` refused once, the caption a numbered panel in its box and the
/// picture whole with its `LATER`: text after the caption in the box (not captions only), the picture in a minipage
/// (the climb's home no float), the figure's own `\caption` first (the float holds a caption, its content two), a
/// `\captionof{table}` in a figure and a `\subcaption` (not the float's type). A distinct code path from the move.
#[test]
fn caption_in_a_picture_box_refusals() {
  let (log, xml) = convert_with(REFUSALS, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_eq!(xml.matches("<picture").count(), 5, "{xml}");
  assert_eq!(xml.matches(">LATER<").count(), 5, "{xml}");
  assert_element(
    &xml,
    "figure",
    &[r#"xml:id="fig1""#],
    r##"<figure panelcolumn="34.5" panelline="1" xml:id="fig1">
      <picture cssstyle="font-size:10pt;--svg-text-size:10pt" fill="none" height="5.0pt" panelwidth="0.029" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic1">
        <g innerdepth="12.9pt" innerheight="17.9pt" innerwidth="142.3pt" transform="translate(12.45,0)">
          <inline-logical-block class="ltx_minipage" vattach="middle" width="142.3pt" xml:id="pic1.1">
            <figure class="ltx_figure_panel" inlist="lof" xml:id="S0.F1">
              <tags>
                <tag>Figure 1</tag>
                <tag role="refnum">1</tag>
                <tag role="typerefnum">Figure 1</tag>
              </tags>
              <toccaption><tag close=" ">1</tag>Leading.</toccaption>
              <caption><tag close=": ">Figure 1</tag>Leading.</caption>
              <p xml:id="S0.F1.1">Text after the caption.</p>
            </figure>
          </inline-logical-block>
        </g>
        <g innerdepth="0.0pt" innerheight="6.8pt" innerwidth="34.3pt" transform="translate(1.38,1.38)">
          <text xml:id="pic1.2">LATER</text>
        </g>
      </picture>
    </figure>"##,
  );
  assert_element(
    &xml,
    "figure",
    &[r#"xml:id="fig2""#],
    r##"<figure panelcolumn="34.5" panelline="1" xml:id="fig2">
      <block class="ltx_minipage" panelwidth="0.495" vattach="middle" width="170.7pt" xml:id="fig2.1">
        <picture cssstyle="font-size:10pt;--svg-text-size:10pt" fill="none" height="5.0pt" panelwidth="0.029" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic2">
          <g innerdepth="6.9pt" innerheight="11.9pt" innerwidth="142.3pt" transform="translate(12.45,0)">
            <inline-logical-block class="ltx_minipage" vattach="middle" width="142.3pt" xml:id="pic2.1">
              <figure class="ltx_figure_panel" inlist="lof" xml:id="S0.F2">
                <tags>
                  <tag>Figure 2</tag>
                  <tag role="refnum">2</tag>
                  <tag role="typerefnum">Figure 2</tag>
                </tags>
                <toccaption><tag close=" ">2</tag>Nested.</toccaption>
                <caption><tag close=": ">Figure 2</tag>Nested.</caption>
              </figure>
            </inline-logical-block>
          </g>
          <g innerdepth="0.0pt" innerheight="6.8pt" innerwidth="34.3pt" transform="translate(1.38,1.38)">
            <text xml:id="pic2.2">LATER</text>
          </g>
        </picture>
      </block>
    </figure>"##,
  );
  assert_element(
    &xml,
    "figure",
    &[r#"xml:id="S0.F3""#],
    r##"<figure inlist="lof" panelcolumn="34.5" panelline="1" xml:id="S0.F3">
      <tags>
        <tag>Figure 3</tag>
        <tag role="refnum">3</tag>
        <tag role="typerefnum">Figure 3</tag>
      </tags>
      <toccaption><tag close=" ">3</tag>Own.</toccaption>
      <caption><tag close=": ">Figure 3</tag>Own.</caption>
      <picture cssstyle="font-size:10pt;--svg-text-size:10pt" fill="none" height="5.0pt" panelwidth="0.029" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="S0.F3.pic1">
        <g innerdepth="6.9pt" innerheight="11.9pt" innerwidth="142.3pt" transform="translate(12.45,0)">
          <inline-logical-block class="ltx_minipage" vattach="middle" width="142.3pt" xml:id="S0.F3.pic1.1">
            <figure class="ltx_figure_panel" inlist="lof" xml:id="S0.F4">
              <tags>
                <tag>Figure 4</tag>
                <tag role="refnum">4</tag>
                <tag role="typerefnum">Figure 4</tag>
              </tags>
              <toccaption><tag close=" ">4</tag>After own.</toccaption>
              <caption><tag close=": ">Figure 4</tag>After own.</caption>
            </figure>
          </inline-logical-block>
        </g>
        <g innerdepth="0.0pt" innerheight="6.8pt" innerwidth="34.3pt" transform="translate(1.38,1.38)">
          <text xml:id="S0.F3.pic1.2">LATER</text>
        </g>
      </picture>
    </figure>"##,
  );
  assert_element(
    &xml,
    "figure",
    &[r#"xml:id="fig3""#],
    r##"<figure panelcolumn="34.5" panelline="1" xml:id="fig3">
      <picture cssstyle="font-size:10pt;--svg-text-size:10pt" fill="none" height="5.0pt" panelwidth="0.029" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic3">
        <g innerdepth="6.9pt" innerheight="10.0pt" innerwidth="142.3pt" transform="translate(12.45,0)">
          <inline-logical-block class="ltx_minipage" vattach="middle" width="142.3pt" xml:id="pic3.1">
            <table inlist="lot" xml:id="S0.T1">
              <tags>
                <tag>Table 1</tag>
                <tag role="refnum">1</tag>
                <tag role="typerefnum">Table 1</tag>
              </tags>
              <toccaption><tag close=" ">1</tag>Mismatched.</toccaption>
              <caption><tag close=": ">Table 1</tag>Mismatched.</caption>
            </table>
          </inline-logical-block>
        </g>
        <g innerdepth="0.0pt" innerheight="6.8pt" innerwidth="34.3pt" transform="translate(1.38,1.38)">
          <text xml:id="pic3.2">LATER</text>
        </g>
      </picture>
    </figure>"##,
  );
  assert_element(
    &xml,
    "figure",
    &[r#"xml:id="fig4""#],
    r##"<figure panelcolumn="34.5" panelline="1" xml:id="fig4">
      <picture cssstyle="font-size:10pt;--svg-text-size:10pt" fill="none" height="5.0pt" panelwidth="0.029" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic4">
        <g innerdepth="5.0pt" innerheight="10.0pt" innerwidth="142.3pt" transform="translate(12.45,0)">
          <inline-logical-block class="ltx_minipage" vattach="middle" width="142.3pt" xml:id="pic4.1">
            <figure class="ltx_figure_panel" inlist="lof" xml:id="S0.F5.sf1">
              <tags>
                <tag><text fontsize="90%" xml:id="S0.F5.sf1.1">(a)</text></tag>
                <tag role="refnum">5a</tag>
              </tags>
              <toccaption><tag close=" ">a</tag>Sub.</toccaption>
              <caption><tag close=" "><text fontsize="90%" xml:id="S0.F5.sf1.2">(a)</text></tag><text fontsize="90%" xml:id="S0.F5.sf1.3">Sub.</text></caption>
            </figure>
          </inline-logical-block>
        </g>
        <g innerdepth="0.0pt" innerheight="6.8pt" innerwidth="34.3pt" transform="translate(1.38,1.38)">
          <text xml:id="pic4.2">LATER</text>
        </g>
      </picture>
    </figure>"##,
  );
}
