//! Red/green guards for batch MINTEDREP: fvextra's `\FVExtraReadOArgBeforeVEnv` tells a `\newminted` environment's
//! `\begin` line from its first body line by the input line. Repro under `tools/perfect_kernel/repros/listings-algorithms/`.
use latexml::util::test::assert_element;

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchminteddispatch::{MINTED_3_7, convert_beside},
};

/// fvextra.sty:496-519: after a `\begin` line ending in `%` the text read to the line's end is the body's first line
/// whatever it holds, kept with a Warning (OD #61 ex-#521), even when it names `\begin{pythoncode}`; text on the
/// `\begin` line itself, with no `%` after it, keeps fvextra's Error however the `\begin` is spelled
/// (`\begin {pythoncode}`). RED on MAIN1348:
/// 2 errors, 1 warning, the lines naming `\begin{pythoncode}` dropped, "\begin {pythoncode} junk" printed as code.
/// Beside minted 3.7.0's stand-in (`perfect_kernel_batchminteddispatch`): minted 3's behaviour, whatever the host's minted.
#[test]
fn newminted_begin_line_is_told_by_its_line() {
  let Some((log, xml)) = convert_beside(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/newminted_begin_line_is_told_by_its_line.tex"
    ),
    MINTED_3_7,
  ) else {
    return;
  };
  assert_eq!((error_count(&log), warning_count(&log)), (1, 2), "{log}");
  assert_eq!(
    log
      .matches("Package fvextra Error: Discarded invalid text")
      .count(),
    1,
    "{log}"
  );
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r##"<para xml:id="p1">
    <p xml:id="p1.1">A</p>
    <listing class="ltx_lst_language_python ltx_lstlisting" data="XGJlZ2lue3B5dGhvbmNvZGV9CnggPSAx" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><text font="typewriter" xml:id="lstnumberx1.1">\</text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.2">begin</text><text font="typewriter" xml:id="lstnumberx1.3">{</text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.4">pythoncode</text><text font="typewriter" xml:id="lstnumberx1.5">}</text></listingline>
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text font="typewriter" xml:id="lstnumberx2.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.4"> </text><text font="typewriter" xml:id="lstnumberx2.5">1</text></listingline>
    </listing>
    <p xml:id="p1.3">B</p>
    <listing class="ltx_lst_language_python ltx_lstlisting" data="IyBvcGVucyB3aXRoIFxiZWdpbntweXRob25jb2RlfQp5ID0gMg==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.4">
      <listingline xml:id="lstnumberx3"><text class="ltx_lst_comment" font="typewriter italic" xml:id="lstnumberx3.1">#<text class="ltx_lst_space" xml:id="lstnumberx3.1.1"> </text>opens<text class="ltx_lst_space" xml:id="lstnumberx3.1.2"> </text>with<text class="ltx_lst_space" xml:id="lstnumberx3.1.3"> </text>\begin{pythoncode}</text></listingline>
      <listingline xml:id="lstnumberx4"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx4.1">y</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.2"> </text><text font="typewriter" xml:id="lstnumberx4.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.4"> </text><text font="typewriter" xml:id="lstnumberx4.5">2</text></listingline>
    </listing>
    <p xml:id="p1.5">C</p>
    <listing class="ltx_lst_language_python ltx_lstlisting" data="a2VwdCA9IDM=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.6">
      <listingline xml:id="lstnumberx5"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx5.1">kept</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.2"> </text><text font="typewriter" xml:id="lstnumberx5.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.4"> </text><text font="typewriter" xml:id="lstnumberx5.5">3</text></listingline>
    </listing>
    <p xml:id="p1.7">D</p>
  </para>"##,
  );
}
