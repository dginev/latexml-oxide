//! Red/green guards for batch TABBINGA: inside `tabbing`, `\\` is the kernel's `\@tabcr` (latex.ltx:16470), whose
//! `\@stopline`/`\@xtabcr` (:16465-16466) end our alignment row, so a document's copy or `\gdef` of `\@tabcr` holds;
//! and `\a` takes the tabbing accent redirect only while it is the kernel's `\@tabacckludge` (:10007; `\tabbing`,
//! :16468-16480, never rebinds it). Perl rebinds `\\` alone and `\a` always (latex_constructs.pool.ltxml:3574, :3581;
//! KNOWN_PERL_ERRORS #1355). Witness 2311.06609 (also 2209.14247, 2509.00495); repros
//! `tools/perfect_kernel/repros/kernel-alignment/tabbing_{saved_tabcr,redefined_tabcr,user_a_survives}.tex`
//! (pdflatex: 0 errors each).
use latexml::util::test::{assert_element, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// `tex` converted, free of errors and warnings; its XML.
fn clean(tex: &str) -> String {
  let (log, xml) = convert_with(tex, None);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  xml
}

/// The document's only tabbing, whole.
fn assert_tabbing(xml: &str, rows: &str) {
  assert_element(
    xml,
    "tabular",
    &[r#"class="ltx_tabbing""#],
    &format!(r#"<tabular class="ltx_tabbing">{rows}</tabular>"#),
  );
}

/// A saved copy of the kernel's `\@tabcr` ends the line (2311.06609's `\nonumberbreak`: 9 Errors from the kernel's
/// `\@stopline` and a `$` desync before), its `\hspace{3.5pt}` a space (U+2004) before the text; a `\gdef` of it
/// holds in every line, with TeX's reading of its tail (its `\@ifstar`/`\@ifnextchar[` peek at the added
/// `\stepcounter`, so pdflatex typesets the `[2pt]` and `*`); with the kernel's `\@tabcr`, `\\[skip]`, `\\*` and a
/// closing `\\` read as before.
#[test]
fn tabbing_line_end_is_the_kernels_tabcr() {
  let xml = clean(include_str!(
    "../../../tools/perfect_kernel/repros/kernel-alignment/tabbing_saved_tabcr.tex"
  ));
  assert_tabbing(
    &xml,
    r#"<tr cssstyle="visibility:collapse"><td class="ltx_nopad_l ltx_nopad_r" width="43.3pt"/></tr>
    <tr>
      <td align="left" class="ltx_nopad_l">Compute</td>
      <td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap"><Math mode="inline" tex="x" text="x" xml:id="p1.m1">
        <XMath><XMTok font="italic" role="UNKNOWN">x</XMTok></XMath>
      </Math></td>
    </tr>
    <tr><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap" colspan="2"> by substitutions.</td></tr>
    <tr>
      <td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap" colspan="2"><Math mode="inline" tex="c=1" text="c = 1" xml:id="p1.m2">
        <XMath><XMApp>
          <XMTok meaning="equals" role="RELOP">=</XMTok>
          <XMTok font="italic" role="UNKNOWN">c</XMTok>
          <XMTok meaning="1" role="NUMBER">1</XMTok>
        </XMApp></XMath>
      </Math></td>
    </tr>"#,
  );

  let xml = clean(include_str!(
    "../../../tools/perfect_kernel/repros/kernel-alignment/tabbing_redefined_tabcr.tex"
  ));
  assert_tabbing(
    &xml,
    r#"<tr cssstyle="visibility:collapse"><td class="ltx_nopad_l ltx_nopad_r" width="8.3pt"/></tr>
    <tr><td align="left" class="ltx_nopad_l">a</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">b</td></tr>
    <tr><td align="left" class="ltx_nopad_l">[1]
c</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">d</td></tr>
    <tr><td align="left" class="ltx_nopad_l">[2][2pt]
e</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">f</td></tr>
    <tr><td align="left" class="ltx_nopad_l">[3]*
g</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">h</td></tr>"#,
  );

  let xml = clean(
    r"\documentclass{article}
\begin{document}
\begin{tabbing}
a \= b\\[2pt]
c \> d\\*
e \> f\\
\end{tabbing}
\end{document}
",
  );
  assert_tabbing(
    &xml,
    r#"<tr cssstyle="visibility:collapse"><td class="ltx_nopad_l ltx_nopad_r" width="8.3pt"/></tr>
    <tr><td align="left" class="ltx_nopad_l">a</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">b</td></tr>
    <tr><td align="left" class="ltx_nopad_l">c</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">d</td></tr>
    <tr><td align="left" class="ltx_nopad_l">e</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">f</td></tr>"#,
  );

  // `\@xtabcr` peeks only at `[` (:16466): after `\@ifstar` took the one star, `\\**` prints the second, even
  // before a `[5pt]` (both lost in round 0 of this batch, our `\@xtabcr` reading a second star), and `\\ *` takes
  // the `*` as its star, `\@ifstar` skipping the space (Perl and the base printed it); pdflatex the same.
  let xml = clean(
    r"\documentclass{article}
\begin{document}
\begin{tabbing}
a \= b \\** note \> c \\** [5pt] h \> i\\
\> x \\**b\\
y \\ *star line
\end{tabbing}
\end{document}
",
  );
  assert_tabbing(
    &xml,
    r#"<tr cssstyle="visibility:collapse"><td class="ltx_nopad_l ltx_nopad_r" width="8.3pt"/></tr>
    <tr><td align="left" class="ltx_nopad_l">a</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">b</td></tr>
    <tr><td align="left" class="ltx_nopad_l">* note</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">c</td></tr>
    <tr><td align="left" class="ltx_nopad_l">* [5pt] h</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">i</td></tr>
    <tr><td class="ltx_nopad_l ltx_nopad_r"/><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">x</td></tr>
    <tr><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap" colspan="2">*b</td></tr>
    <tr><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap" colspan="2">y</td></tr>
    <tr><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap" colspan="2">star line</td></tr>"#,
  );
}

/// An author's `\def\a{\alpha}` holds inside tabbing (2311.06609: `$\a = 1$` became `\={1}`, α lost silently, and
/// `\a \b` erred); the kernel's `\a` still reaches the accents tabbing rebinds (also
/// `perfect_kernel_batch54::tabbing_accent_kludge_recovers_rebound_accents`).
#[test]
fn tabbing_keeps_an_authors_a() {
  let xml = clean(include_str!(
    "../../../tools/perfect_kernel/repros/kernel-alignment/tabbing_user_a_survives.tex"
  ));
  assert_tabbing(
    &xml,
    &r#"<tr cssstyle="visibility:collapse"><td class="ltx_nopad_l ltx_nopad_r" width="10.0pt"/></tr>
    <tr>
      <td align="left" class="ltx_nopad_l">If</td>
      <td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap"><Math mode="inline" tex="A" text="A" xml:id="p1.m1">
        <XMath><XMTok font="italic" role="UNKNOWN">A</XMTok></XMath>
      </Math> is known</td>
    </tr>
    <tr>
      <td class="ltx_nopad_l ltx_nopad_r"/>
      <td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap"><Math mode="inline" tex="\alpha=1" text="alpha = 1" xml:id="p1.m2">
        <XMath><XMApp>
          <XMTok meaning="equals" role="RELOP">=</XMTok>
          <XMTok font="italic" name="alpha" role="UNKNOWN">α</XMTok>
          <XMTok meaning="1" role="NUMBER">1</XMTok>
        </XMApp></XMath>
      </Math></td>
    </tr>
    <tr>
      <td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap" colspan="2"><Math mode="inline" tex="c=\alpha\beta" text="c = alpha * beta" xml:id="p1.m3">
        <XMath><XMApp>
          <XMTok meaning="equals" role="RELOP">=</XMTok>
          <XMTok font="italic" role="UNKNOWN">c</XMTok>
          <XMApp>
            <XMTok meaning="times" role="MULOP">&#8290;</XMTok>
            <XMTok font="italic" name="alpha" role="UNKNOWN">α</XMTok>
            <XMTok font="italic" name="beta" role="UNKNOWN">β</XMTok>
          </XMApp>
        </XMApp></XMath>
      </Math></td>
    </tr>"#
      .replace("&#8290;", "\u{2062}"),
  );

  let xml = clean(
    r"\documentclass{article}
\begin{document}
\begin{tabbing}
xxx \= yyy \\
\a=o \> \a'e \a`a \\
\end{tabbing}
\end{document}
",
  );
  assert_tabbing(
    &xml,
    r#"<tr cssstyle="visibility:collapse"><td class="ltx_nopad_l ltx_nopad_r" width="19.2pt"/></tr>
    <tr><td align="left" class="ltx_nopad_l">xxx</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">yyy</td></tr>
    <tr><td align="left" class="ltx_nopad_l">ō</td><td align="left" class="ltx_nopad_l ltx_nopad_r ltx_wrap">é à</td></tr>"#,
  );
}
