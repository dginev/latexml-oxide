//! Red/green guards for batch PICCAP: a `\caption` closing a minipage in a picture's `\put`, `\makebox(w,h)` or
//! `\framebox(w,h)` in a figure. The caption hoist (`insert_block_as`, `tail_home`) climbed out of the drawing to the
//! figure and left the insertion point there, while `\put`'s and `\makebox`'s `ltx:g` were still being built:
//! `Attempt to close </ltx:g>, which isn't open` per `\makebox`, and the next `\put` landed in a second picture after
//! the caption, silently. A caption hoist that `caption_hoist_is_safe` did not vet now never crosses a LaTeX
//! picture's `ltx:g` or `ltx:picture`; the caption stays in its box as a figure panel, Perl's place
//! (TeX_Box.pool.ltxml:477 `closeToNode($context, 1)`). A TikZ node's caption keeps its hoist
//! (`perfect_kernel_batch77s::captionof_subtype_is_refused`, 2008.05535). Repro `tools/perfect_kernel/repros/captions-floats/
//! caption_in_a_picture_box_stays_in_the_picture.tex`; witness 1007.1727. OXIDIZED_DESIGN_DIVERGENCES #529.
use latexml::util::test::assert_element;

use super::perfect_kernel_batch46::{convert_with, error_count, warning_count};

const REPRO: &str = include_str!(
  "../../../tools/perfect_kernel/repros/captions-floats/caption_in_a_picture_box_stays_in_the_picture.tex"
);

/// Each picture stays whole and each caption is a numbered figure panel in its own box, in source order: a
/// `\makebox(w,h)` with a `\label` (the `ltx:g` its constructor closes), a bare `\put` followed by another `\put`, the
/// `\framebox(w,h)` twin (its frame `ltx:rect` kept), and two captioned boxes in one picture (two numbers, never one
/// float). The HTML holds every caption's text. One guard for the mechanism; the box shapes share its code path.
#[test]
fn caption_in_a_picture_box_stays_in_the_picture() {
  let (log, xml) = convert_with(REPRO, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_eq!(xml.matches("<picture").count(), 4, "{xml}");
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="pic1""#],
    r##"<picture fill="none" height="5.0pt" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic1">
      <g innerdepth="1.9pt" innerheight="18.9pt" innerwidth="142.3pt" transform="translate(12.45,0)">
        <g class="makebox" innerdepth="1.9pt" innerheight="18.9pt" innerwidth="142.3pt" transform="translate(-94.97,0)">
          <inline-logical-block class="ltx_minipage" vattach="bottom" width="142.3pt" xml:id="pic1.1">
            <figure class="ltx_figure_panel" inlist="lof" labels="LABEL:f:boxed" xml:id="S0.F1">
              <tags>
                <tag>Figure 1</tag>
                <tag role="refnum">1</tag>
                <tag role="typerefnum">Figure 1</tag>
              </tags>
              <toccaption><tag close=" ">1</tag>Boxed.</toccaption>
              <caption><tag close=": ">Figure 1</tag>Boxed.</caption>
            </figure>
          </inline-logical-block>
        </g>
      </g>
    </picture>"##,
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="pic2""#],
    r##"<picture fill="none" height="5.0pt" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic2">
      <g innerdepth="7.9pt" innerheight="12.9pt" innerwidth="142.3pt" transform="translate(12.45,0)">
        <inline-logical-block class="ltx_minipage" vattach="middle" width="142.3pt" xml:id="pic2.1">
          <figure class="ltx_figure_panel" inlist="lof" xml:id="S0.F2">
            <tags>
              <tag>Figure 2</tag>
              <tag role="refnum">2</tag>
              <tag role="typerefnum">Figure 2</tag>
            </tags>
            <toccaption><tag close=" ">2</tag>Bare.</toccaption>
            <caption><tag close=": ">Figure 2</tag>Bare.</caption>
          </figure>
        </inline-logical-block>
      </g>
      <g innerdepth="0.0pt" innerheight="6.8pt" innerwidth="34.3pt" transform="translate(1.38,1.38)">
        <text xml:id="pic2.2">LATER</text>
      </g>
    </picture>"##,
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="pic3""#],
    r##"<picture fill="none" height="5.0pt" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic3">
      <g innerdepth="1.9pt" innerheight="18.9pt" innerwidth="142.3pt" transform="translate(12.45,0)">
        <rect fill="none" height="4.0pt" stroke="#000000" stroke-width="0.4" width="5.0pt" x="0" y="0"/>
        <g class="makebox" innerdepth="1.9pt" innerheight="18.9pt" innerwidth="142.3pt" transform="translate(-94.97,0)">
          <inline-logical-block class="ltx_minipage" vattach="bottom" width="142.3pt" xml:id="pic3.1">
            <figure class="ltx_figure_panel" inlist="lof" xml:id="S0.F3">
              <tags>
                <tag>Figure 3</tag>
                <tag role="refnum">3</tag>
                <tag role="typerefnum">Figure 3</tag>
              </tags>
              <toccaption><tag close=" ">3</tag>Framed.</toccaption>
              <caption><tag close=": ">Figure 3</tag>Framed.</caption>
            </figure>
          </inline-logical-block>
        </g>
      </g>
      <g innerdepth="0.0pt" innerheight="6.8pt" innerwidth="34.3pt" transform="translate(1.38,1.38)">
        <text xml:id="pic3.2">LATER</text>
      </g>
    </picture>"##,
  );
  assert_element(
    &xml,
    "picture",
    &[r#"xml:id="pic4""#],
    r##"<picture fill="none" height="5.0pt" stroke="none" unitlength="1.0pt" width="10.0pt" xml:id="pic4">
      <g innerdepth="1.9pt" innerheight="18.8pt" innerwidth="85.4pt" transform="translate(0,0)">
        <g class="makebox" innerdepth="1.9pt" innerheight="18.8pt" innerwidth="85.4pt" transform="translate(-55.6,0)">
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
      <g innerdepth="1.9pt" innerheight="18.9pt" innerwidth="85.4pt" transform="translate(6.92,0)">
        <g class="makebox" innerdepth="1.9pt" innerheight="18.9pt" innerwidth="85.4pt" transform="translate(-55.6,0)">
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
    </picture>"##,
  );
  let html = latexml::util::test::convert_to_html_page(REPRO).expect("HTML");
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
