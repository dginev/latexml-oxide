//! Red/green guards for batch MINTEDKEYS: minted's own keys (`linenos`, `bgcolor`, `fontsize`, …) map to the listings
//! substrate or are dropped, and reach every minted command (`\setminted`, `\inputminted`, `\mint`, `\mintinline`,
//! `\newmint`). Repros under `tools/perfect_kernel/repros/listings-algorithms/`; the document-`\lstset` reset is
//! guarded by `perfect_kernel_batchenvtrk2::minted_ignores_the_document_showstringspaces` and, for the layout keys,
//! `minted_ignores_the_document_listings_layout`.
use latexml::util::test::{assert_element, check_requirements, convert_with};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchminteddispatch::{MINTED_2_9, convert_beside},
};

fn convert(tex: &str) -> (String, String) { convert_with(tex, Some("ar5iv.sty")) }

/// minted's own keys reach the listing (rows MINTEDKEYSWARN, MINTEDLINENOS): `linenos` numbers the lines from
/// `firstnumber`, `bgcolor` and `rulecolor` colour it by name, `texcomments` sets the comment as TeX, `fontsize=\small`
/// sets it at 90 % (MINTEDTTFONT), and `style`, `autogobble` are dropped without a Warning;
/// `numbers=left,linenos=false` leaves the lines unnumbered (2112.05682, ar5iv issue 193; 2103.00587, 2111.00655). RED
/// on MAIN1353: 5 Warnings "unknown KeyVals key … 'LST'", no numbers, no background, a black rule.
#[test]
fn minted_own_keys_number_and_color_the_listing() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/minted_own_keys_number_and_color_the_listing.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing backgroundcolor="#F2F2F2" class="ltx_lst_language_python ltx_lst_numbers_left ltx_lstlisting" cssstyle="padding:3.0pt" data="YSA9IDEgIyAkeCQKYiA9IDI=" dataencoding="base64" datamimetype="text/plain" framecolor="#000000" framed="topbottom" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><tags>
          <tag>5</tag>
          <tag role="refnum">5</tag>
          <tag role="typerefnum">line 5</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" fontsize="90%" xml:id="lstnumberx1.1">a</text><text class="ltx_lst_space" font="typewriter" fontsize="90%" xml:id="lstnumberx1.2"> </text><text font="typewriter" fontsize="90%" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" fontsize="90%" xml:id="lstnumberx1.4"> </text><text font="typewriter" fontsize="90%" xml:id="lstnumberx1.5">1</text><text class="ltx_lst_space" font="typewriter" fontsize="90%" xml:id="lstnumberx1.6"> </text><text class="ltx_lst_comment" font="typewriter italic" fontsize="90%" xml:id="lstnumberx1.7">#<Math mode="inline" tex="x" text="x" xml:id="lstnumberx1.m1">
            <XMath xml:id="lstnumberx1.m1.1">
              <XMTok font="italic" role="UNKNOWN">x</XMTok>
            </XMath>
          </Math></text></listingline>
      <listingline xml:id="lstnumberx2"><tags>
          <tag>6</tag>
          <tag role="refnum">6</tag>
          <tag role="typerefnum">line 6</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" fontsize="90%" xml:id="lstnumberx2.1">b</text><text class="ltx_lst_space" font="typewriter" fontsize="90%" xml:id="lstnumberx2.2"> </text><text font="typewriter" fontsize="90%" xml:id="lstnumberx2.3">=</text><text class="ltx_lst_space" font="typewriter" fontsize="90%" xml:id="lstnumberx2.4"> </text><text font="typewriter" fontsize="90%" xml:id="lstnumberx2.5">2</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.4\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" cssstyle="padding:3.0pt" data="YyA9IDM=" dataencoding="base64" datamimetype="text/plain" framecolor="#FF0000" framed="rectangle" xml:id="p1.4">
      <listingline xml:id="lstnumberx3"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">c</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">3</text></listingline>
    </listing>"##,
  );
}

/// `\setminted`, `\setminted[<lexer>]` and `\setmintedinline` set the options of every later minted command in their
/// group, the lexer's over the global ones. RED on MAIN1353: they were no-ops, no numbers and a plain space.
#[test]
fn setminted_options_reach_every_listing() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/setminted_options_reach_every_listing.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lst_language_python ltx_lst_numbers_left ltx_lstlisting" data="YSA9IDE=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><tags>
          <tag>1</tag>
          <tag role="refnum">1</tag>
          <tag role="typerefnum">line 1</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">a</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">1</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.4\""],
    r##"<listing class="ltx_lst_language_c ltx_lstlisting" data="aW50IGI7" dataencoding="base64" datamimetype="text/plain" xml:id="p1.4">
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_keyword" font="typewriter bold" xml:id="lstnumberx2.1">int</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.3">b</text><text font="typewriter" xml:id="lstnumberx2.4">;</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.6\""],
    r##"<listing class="ltx_lst_language_python ltx_lst_numbers_left ltx_lstlisting" data="YyA9IDM=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.6">
      <listingline xml:id="lstnumberx3"><tags>
          <tag>1</tag>
          <tag role="refnum">1</tag>
          <tag role="typerefnum">line 1</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">c</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">3</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "text",
    &["xml:id=\"p1.7.1\""],
    r##"<text class="ltx_lst_language_python ltx_lst_numbers_left ltx_lstlisting" xml:id="p1.7.1"><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.7.1.1">d</text><text class="ltx_lst_space" font="typewriter" xml:id="p1.7.1.2">␣</text><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.7.1.3">e</text></text>"##,
  );
}

/// `\inputminted[opts]`, a `\newmintedfile` command and tcolorbox's minted engine (`\inputminted[<minted options>]`)
/// run under their options (row INPUTMINTEDOPTS): `firstline`/`lastline` cut the file, `linenos` numbers it,
/// tcolorbox's default `fontsize`/`autogobble` warn no more (here `minted options={linenos}` replaces tcolorbox's
/// defaults, tcbminted.code.tex:105-114, so no `fontsize`; its 90 % default is pinned in batch56). RED on MAIN1353: the
/// options dropped, all four lines unnumbered.
#[test]
fn inputminted_applies_its_options() {
  if !check_requirements(&["minted.sty", "fvextra.sty", "tcolorbox.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/inputminted_applies_its_options.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lst_language_python ltx_lst_numbers_left ltx_lstlisting" data="YSA9IDEKYiA9IDIKYyA9IDMKZCA9IDQ=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><tags>
          <tag>2</tag>
          <tag role="refnum">2</tag>
          <tag role="typerefnum">line 2</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">b</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">2</text></listingline>
      <listingline xml:id="lstnumberx2"><tags>
          <tag>3</tag>
          <tag role="refnum">3</tag>
          <tag role="typerefnum">line 3</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.1">c</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text font="typewriter" xml:id="lstnumberx2.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.4"> </text><text font="typewriter" xml:id="lstnumberx2.5">3</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.4\""],
    r##"<listing class="ltx_lst_language_python ltx_lst_numbers_left ltx_lstlisting" data="YSA9IDEKYiA9IDIKYyA9IDMKZCA9IDQ=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.4">
      <listingline xml:id="lstnumberx3"><tags>
          <tag>2</tag>
          <tag role="refnum">2</tag>
          <tag role="typerefnum">line 2</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">b</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">2</text></listingline>
      <listingline xml:id="lstnumberx4"><tags>
          <tag>3</tag>
          <tag role="refnum">3</tag>
          <tag role="typerefnum">line 3</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx4.1">c</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.2"> </text><text font="typewriter" xml:id="lstnumberx4.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.4"> </text><text font="typewriter" xml:id="lstnumberx4.5">3</text></listingline>
      <listingline xml:id="lstnumberx5"><tags>
          <tag>4</tag>
          <tag role="refnum">4</tag>
          <tag role="typerefnum">line 4</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx5.1">d</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.2"> </text><text font="typewriter" xml:id="lstnumberx5.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.4"> </text><text font="typewriter" xml:id="lstnumberx5.5">4</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p2.pic1.1.1\""],
    r##"<listing class="ltx_lst_language_python ltx_lst_numbers_left ltx_lstlisting" data="ZSA9IDU=" dataencoding="base64" datamimetype="text/plain" xml:id="p2.pic1.1.1">
                  <listingline xml:id="lstnumberx6"><tags>
                      <tag>1</tag>
                      <tag role="refnum">1</tag>
                      <tag role="typerefnum">line 1</tag>
                    </tags><text class="ltx_lst_identifier" color="#000000" font="typewriter" xml:id="lstnumberx6.1">e</text><text class="ltx_lst_space" color="#000000" font="typewriter" xml:id="lstnumberx6.2"> </text><text color="#000000" font="typewriter" xml:id="lstnumberx6.3">=</text><text class="ltx_lst_space" color="#000000" font="typewriter" xml:id="lstnumberx6.4"> </text><text color="#000000" font="typewriter" xml:id="lstnumberx6.5">5</text></listingline>
                </listing>"##,
  );
}

/// `\mint[opts]` and `\mintinline[opts]` run under their options (row MINTINLINEOPTS). RED on MAIN1353: plain spaces.
/// The strings print a straight `"`, as minted's typewriter font does (MINTEDTTFONT).
#[test]
fn mint_and_mintinline_apply_their_options() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/mint_and_mintinline_apply_their_options.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r##"<p xml:id="p1.1">A
<text class="ltx_lst_language_python ltx_lstlisting" xml:id="p1.1.1"><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.1.1.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="p1.1.1.2">␣</text><text font="typewriter" xml:id="p1.1.1.3">=<text class="ltx_lst_space" xml:id="p1.1.1.3.1">␣</text>1</text></text>
B <text class="ltx_lst_language_python ltx_lst_string ltx_lstlisting" font="typewriter" xml:id="p1.1.2">"a<text class="ltx_lst_space" xml:id="p1.1.2.1">␣</text>b"</text> C <text class="ltx_lst_language_python ltx_lst_string ltx_lstlisting" font="typewriter" xml:id="p1.1.3">"c<text class="ltx_lst_space" xml:id="p1.1.3.1"> </text>d"</text> D</p>"##,
  );
}

/// A `\newmint`/`\newmintinline` command reads `[opts]` before its code and runs under the definer's options, then its
/// own; an empty `[name]` is the default name (row NEWMINTOPTS). RED on MAIN1353: `[escapeinside=!!]` read as the
/// delimiter took the rest of the file as code, and `\newmint[]{pyth}` left `\pyth` undefined (1 Error).
#[test]
fn newmint_command_reads_its_options() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/newmint_command_reads_its_options.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r##"<p xml:id="p1.1">A
<text class="ltx_lst_language_python ltx_lstlisting" xml:id="p1.1.1"><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.1.1.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="p1.1.1.2"> </text><text font="typewriter" xml:id="p1.1.1.3">=<text class="ltx_lst_space" xml:id="p1.1.1.3.1"> </text><text xml:id="p1.1.1.3.2">1</text></text></text>
B
<text class="ltx_lst_language_python ltx_lstlisting" xml:id="p1.1.2"><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.1.2.1">y</text><text class="ltx_lst_space" font="typewriter" xml:id="p1.1.2.2">␣</text><text font="typewriter" xml:id="p1.1.2.3">=<text class="ltx_lst_space" xml:id="p1.1.2.3.1">␣</text>2</text></text>
C <text class="ltx_lst_language_python ltx_lstlisting" xml:id="p1.1.3"><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.1.3.1">c</text><text class="ltx_lst_space" font="typewriter" xml:id="p1.1.3.2">␣</text><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.1.3.3">d</text></text> D <text class="ltx_lst_language_python ltx_lstlisting" xml:id="p1.1.4"><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.1.4.1">e</text><text class="ltx_lst_space" font="typewriter" xml:id="p1.1.4.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.1.4.3">f</text></text> E
<text class="ltx_lst_identifier ltx_lst_language_pyth ltx_lstlisting" font="typewriter" xml:id="p1.1.5">z</text>
F and more text.</p>"##,
  );
}

/// An inline minted snippet's `bgcolor` stays with it: listings keeps a background in a global the next display listing
/// takes, so the snippet sets none (review B1; the snippet's own background is not drawn, row MINTINLINEBG). Covers
/// `\setmintedinline`, `\mintinline[…]` and `\mint[…]`, each before a display listing. RED on MINTEDKEYS r0: the
/// `{minted}` after the first snippet and the `{lstlisting}` after the second were `backgroundcolor="#FFFF00"`.
#[test]
fn minted_inline_background_stays_inline() {
  if !check_requirements(&["minted.sty", "fvextra.sty", "xcolor.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/minted_inline_background_stays_inline.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="YSA9IDE=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">a</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">1</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.4\""],
    r##"<listing class="ltx_lstlisting" data="cSA9IDA=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.4">
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_identifier" xml:id="lstnumberx2.1">q</text><text class="ltx_lst_space" xml:id="lstnumberx2.2"> </text>=<text class="ltx_lst_space" xml:id="lstnumberx2.3"> </text>0</listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.6\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="YiA9IDI=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.6">
      <listingline xml:id="lstnumberx3"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">b</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">2</text></listingline>
    </listing>"##,
  );
}

/// minted's `escapeinside` and `mathescape` read as Pygments reads them (`lx@pygments`): the escape outside strings and
/// comments, `$…$` only in a comment, where it takes the escape's place (2105.01632, a Haskell `$`). The strings print
/// a straight `"` (MINTEDTTFONT). RED on MINTEDKEYS r0: formulas "HOMEand" and "SRC", the
/// string's `|x|` an escape.
#[test]
fn minted_escapes_as_pygments_reads_them() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/minted_escapes_as_pygments_reads_them.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lst_language_bash ltx_lstlisting" data="ZWNobyAkSE9NRSBhbmQgJFBBVEggfCR5XzEkfCAifHh8IiAjIGNvc3QgJFxhbHBoYSQgfHp8" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_keyword" font="typewriter bold" xml:id="lstnumberx1.1">echo</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">$</text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.4">HOME</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.5"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.6">and</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.7"> </text><text font="typewriter" xml:id="lstnumberx1.8">$</text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.9">PATH</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.10"> </text><text font="typewriter" xml:id="lstnumberx1.11"><Math mode="inline" tex="y_{1}" text="y _ 1" xml:id="lstnumberx1.m1">
            <XMath xml:id="lstnumberx1.m1.1">
              <XMApp xml:id="lstnumberx1.m1.1.1">
                <XMTok role="SUBSCRIPTOP" scriptpos="post1"/>
                <XMTok font="italic" role="UNKNOWN">y</XMTok>
                <XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok>
              </XMApp>
            </XMath>
          </Math></text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.12"> </text><text class="ltx_lst_string" font="typewriter" xml:id="lstnumberx1.13">"|x|"</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.14"> </text><text class="ltx_lst_comment" font="typewriter italic" xml:id="lstnumberx1.15">#<text class="ltx_lst_space" xml:id="lstnumberx1.15.1"> </text>cost<text class="ltx_lst_space" xml:id="lstnumberx1.15.2"> </text><text xml:id="lstnumberx1.15.3"><Math mode="inline" tex="\alpha" text="alpha" xml:id="lstnumberx1.m2">
              <XMath xml:id="lstnumberx1.m2.1">
                <XMTok font="italic" name="alpha" role="UNKNOWN">α</XMTok>
              </XMath>
            </Math></text><text class="ltx_lst_space" xml:id="lstnumberx1.15.4"> </text>|z|</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.2\""],
    r##"<p xml:id="p1.2">Inline <text class="ltx_lst_language_bash ltx_lstlisting" xml:id="p1.2.1"><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.2.1.1">cp</text><text class="ltx_lst_space" font="typewriter" xml:id="p1.2.1.2"> </text><text font="typewriter" xml:id="p1.2.1.3">$<text class="ltx_lst_identifier" xml:id="p1.2.1.3.1">SRC</text><text class="ltx_lst_space" xml:id="p1.2.1.3.2"> </text>$<text class="ltx_lst_identifier" xml:id="p1.2.1.3.3">DST</text></text></text> done.</p>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.3\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="eCA9IDEgIyB8JHckfCBhbmQgJHYk" dataencoding="base64" datamimetype="text/plain" xml:id="p1.3">
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text font="typewriter" xml:id="lstnumberx2.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.4"> </text><text font="typewriter" xml:id="lstnumberx2.5">1</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.6"> </text><text class="ltx_lst_comment" font="typewriter italic" xml:id="lstnumberx2.7">#<text class="ltx_lst_space" xml:id="lstnumberx2.7.1"> </text><text xml:id="lstnumberx2.7.2"><Math mode="inline" tex="w" text="w" xml:id="lstnumberx2.m1">
              <XMath xml:id="lstnumberx2.m1.1">
                <XMTok font="italic" role="UNKNOWN">w</XMTok>
              </XMath>
            </Math></text><text class="ltx_lst_space" xml:id="lstnumberx2.7.3"> </text>and<text class="ltx_lst_space" xml:id="lstnumberx2.7.4"> </text>$v$</text></listingline>
    </listing>"##,
  );
}

/// An escape's TeX runs under minted's style macros, so pasted Pygments output in it typesets (2602.03777: 2 Errors
/// undefined `\PYG`, `\PYGZdq` on MINTEDKEYS r0). `\PYGZdq` prints a straight `"` (MINTEDTTFONT).
#[test]
fn minted_escape_runs_minted_style_macros() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/minted_escape_runs_minted_style_macros.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="eCA9IGBcUFlHe259e3l9IFxQWUd7bCtzfXtcUFlHWmRxe31hXFBZR1pkcXt9fWA=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">y "a"</text></listingline>
    </listing>"##,
  );
}

/// A document's `\lstset` layout keys stay out of its minted listings, which start from fancyvrb's defaults (review
/// S2). RED on MINTEDKEYS r0: the numbers '', 3, '' (`firstnumber=last,stepnumber=2`) and "= 2", "= 3" (`gobble=2`).
#[test]
fn minted_ignores_the_document_listings_layout() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/minted_ignores_the_document_listings_layout.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lst_language_python ltx_lst_numbers_left ltx_lstlisting" data="YSA9IDEKYiA9IDIKYyA9IDM=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx3"><tags>
          <tag>1</tag>
          <tag role="refnum">1</tag>
          <tag role="typerefnum">line 1</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">a</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">1</text></listingline>
      <listingline xml:id="lstnumberx4"><tags>
          <tag>2</tag>
          <tag role="refnum">2</tag>
          <tag role="typerefnum">line 2</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx4.1">b</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.2"> </text><text font="typewriter" xml:id="lstnumberx4.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.4"> </text><text font="typewriter" xml:id="lstnumberx4.5">2</text></listingline>
      <listingline xml:id="lstnumberx5"><tags>
          <tag>3</tag>
          <tag role="refnum">3</tag>
          <tag role="typerefnum">line 3</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx5.1">c</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.2"> </text><text font="typewriter" xml:id="lstnumberx5.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.4"> </text><text font="typewriter" xml:id="lstnumberx5.5">3</text></listingline>
    </listing>"##,
  );
}

/// `autogobble` strips the indent every non-blank line shares (`textwrap.dedent`), whether given to the listing or by
/// `\setminted`, and `autogobble=false` keeps it (review S3; tcolorbox's minted listings carry it by default). RED on
/// MINTEDKEYS r0: "    def f(x):", "        return x".
#[test]
fn minted_autogobble_strips_the_common_indent() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/minted_autogobble_strips_the_common_indent.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="ZGVmIGYoeCk6CiAgICByZXR1cm4geA==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_keyword" font="typewriter bold" xml:id="lstnumberx1.1">def</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.3">f</text><text font="typewriter" xml:id="lstnumberx1.4">(</text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.5">x</text><text font="typewriter" xml:id="lstnumberx1.6">):</text></listingline>
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.1">    </text><text class="ltx_lst_keyword" font="typewriter bold" xml:id="lstnumberx2.2">return</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.3"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.4">x</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="YSA9IDEKCmIgPSAy" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx3"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">a</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">1</text></listingline>
      <listingline xml:id="lstnumberx4"/>
      <listingline xml:id="lstnumberx5"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx5.1">b</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.2"> </text><text font="typewriter" xml:id="lstnumberx5.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.4"> </text><text font="typewriter" xml:id="lstnumberx5.5">2</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.3\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="ICBjID0gMw==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.3">
      <listingline xml:id="lstnumberx6"><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx6.1">  </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx6.2">c</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx6.3"> </text><text font="typewriter" xml:id="lstnumberx6.4">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx6.5"> </text><text font="typewriter" xml:id="lstnumberx6.6">3</text></listingline>
    </listing>"##,
  );
}

/// `autogobble` dedents the shown lines: those before `firstline`, the shown ones and those after `lastline` apart
/// as minted 2 does (minted2.sty:950-954; minted 3 dedents the whole body, row MINTEDAUTOGOBBLEV3), through
/// `\inputminted` and `{minted}` (review r1 S1, probe q3).
/// Distinct from `minted_autogobble_strips_the_common_indent`: the cut moves the margin. RED on MINTEDKEYS r1:
/// "        a = 1", "    a = 1", "    a = 1".
/// Beside minted 2.9's stand-in (`perfect_kernel_batchminteddispatch`): minted 2's rule, whatever the host's minted.
#[test]
fn minted_autogobble_dedents_the_shown_lines() {
  let Some((log, xml)) = convert_beside(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/minted_autogobble_dedents_the_shown_lines.tex"
    ),
    MINTED_2_9,
  ) else {
    return;
  };
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="Y2xhc3MgQToKICAgIGRlZiBnKHNlbGYpOgphID0gMQpiID0gMg==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">a</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">1</text></listingline>
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.1">b</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text font="typewriter" xml:id="lstnumberx2.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.4"> </text><text font="typewriter" xml:id="lstnumberx2.5">2</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="eCA9IDAKYSA9IDEKYiA9IDI=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx3"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">a</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">1</text></listingline>
      <listingline xml:id="lstnumberx4"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx4.1">b</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.2"> </text><text font="typewriter" xml:id="lstnumberx4.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.4"> </text><text font="typewriter" xml:id="lstnumberx4.5">2</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.3\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="YSA9IDEKYiA9IDIKeCA9IDA=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.3">
      <listingline xml:id="lstnumberx5"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx5.1">a</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.2"> </text><text font="typewriter" xml:id="lstnumberx5.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.4"> </text><text font="typewriter" xml:id="lstnumberx5.5">1</text></listingline>
      <listingline xml:id="lstnumberx6"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx6.1">b</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx6.2"> </text><text font="typewriter" xml:id="lstnumberx6.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx6.4"> </text><text font="typewriter" xml:id="lstnumberx6.5">2</text></listingline>
    </listing>"##,
  );
}

/// A `\newmint` command's unclosed `[` ends at the paragraph, as fvextra's non-`\long` `\FV@ReadOArgContinue` does:
/// one Error, the call dropped, the next paragraphs whole (review N1). RED on MINTEDKEYS r0: no Error, the code
/// "= 1[ B\parNe" and "t paragraph text.".
#[test]
fn newmint_unclosed_options_end_at_the_paragraph() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/newmint_unclosed_options_end_at_the_paragraph.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(
    log.contains("Paragraph ended before \\FV@ReadOArgContinue was complete"),
    "{log}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r##"<p xml:id="p1.1">A</p>"##,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p2.1\""],
    r##"<p xml:id="p2.1">Next paragraph text.</p>"##,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p3.1\""],
    r##"<p xml:id="p3.1">Last paragraph.</p>"##,
  );
}
