//! Red/green guards for batch MINTEDCACHEV2: minted's cached Pygments colours are read from the cache directory, style
//! and layout a paper ships (minted 2's `_minted-<jobname>`, `<style>.pygstyle`, `*.pygtex`, its pre-2.6 `\PYG<style>`
//! prefix; minted 3 under `cachedir=`), not only minted 3's `_minted/default.style.minted` (OXIDIZED_DESIGN_DIVERGENCES
//! #157). Repros, each a directory with its hand-built cache, under
//! `tools/perfect_kernel/repros/listings-algorithms/minted_cache_layouts/`. A display whose cached body carries TeX
//! Pygments passed through declines the cache, one whose escape characters Pygments escaped keeps it; the match drops
//! `gobble`'s columns; a `\mintinline` reads an argument's end of line as a space and hands a miss to `\lstinline`.
use std::path::Path;

use latexml::util::test::{assert_element, check_requirements};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Copy `src` into `dst` recursively.
fn copy_dir(src: &Path, dst: &Path) {
  std::fs::create_dir_all(dst).expect("mkdir");
  for entry in std::fs::read_dir(src).expect("read repro dir").flatten() {
    let to = dst.join(entry.file_name());
    if entry.path().is_dir() {
      copy_dir(&entry.path(), &to);
    } else {
      std::fs::copy(entry.path(), &to).expect("copy");
    }
  }
}

/// Convert the repro `<case>/<case>.tex` beside its cache in a fresh directory; the log and the XML.
fn convert_case(case: &str) -> (String, String) {
  let src = Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("../tools/perfect_kernel/repros/listings-algorithms/minted_cache_layouts")
    .join(case);
  let dir = tempfile::tempdir().expect("tempdir");
  copy_dir(&src, dir.path());
  let out = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      &format!("{case}.tex"),
      "--dest",
      "out.xml",
      "--nocomments",
      "--preload=ar5iv.sty",
    ])
    .current_dir(dir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&out.stderr).to_string();
  let xml = std::fs::read_to_string(dir.path().join("out.xml")).unwrap_or_default();
  (log, xml)
}

/// A minted 2 cache under `cachedir=minted-cache` (`default.pygstyle` with `\expandafter\def\csname PYG@tok@…`,
/// `listing1.pygtex` a `Verbatim` body) colours the listing, and `linenos` keeps its numbers on the coloured lines
/// (2103.00587: `_minted-pycg/`, every listing numbered). RED on MAIN1368: no colour (only `_minted/default.style.minted`
/// was read).
#[test]
fn minted2_cache_in_its_cachedir_colours_the_listing() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let (log, xml) = convert_case("v2_cachedir");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lstlisting" data="ZGVmIGYoKToKICAgIHJldHVybiAx" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><tags>
          <tag>1</tag>
          <tag role="refnum">1</tag>
          <tag role="typerefnum">line 1</tag>
        </tags><text color="#008000" font="typewriter bold" xml:id="lstnumberx1.1">def<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx1.1.1"> </text></text><text color="#0000FF" font="typewriter" xml:id="lstnumberx1.2">f</text><text font="typewriter" xml:id="lstnumberx1.3">():</text></listingline>
      <listingline xml:id="lstnumberx2"><tags>
          <tag>2</tag>
          <tag role="refnum">2</tag>
          <tag role="typerefnum">line 2</tag>
        </tags><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.1">    </text><text color="#008000" font="typewriter bold" xml:id="lstnumberx2.2">return<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx2.2.1"> </text></text><text font="typewriter" xml:id="lstnumberx2.3">1</text></listingline>
    </listing>"##,
  );
}

/// `\usemintedstyle{trac}` colours from `trac.pygstyle` in minted 2's default directory `_minted-<jobname>`, and a
/// listing's own `style=default` from `default.pygstyle` beside it (2210.12375 `\usemintedstyle{trac}`, 2308.02944
/// `sas`). RED on MAIN1368: no colour.
#[test]
fn minted2_cache_colours_in_the_style_in_force() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let (log, xml) = convert_case("v2_style");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lstlisting" data="ZGVmIGYoKToKICAgIHJldHVybiAx" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text color="#990099" font="typewriter bold" xml:id="lstnumberx1.1">def<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx1.1.1"> </text></text><text color="#0000FF" font="typewriter" xml:id="lstnumberx1.2">f</text><text font="typewriter" xml:id="lstnumberx1.3">():</text></listingline>
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.1">    </text><text color="#990099" font="typewriter bold" xml:id="lstnumberx2.2">return<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx2.2.1"> </text></text><text font="typewriter" xml:id="lstnumberx2.3">1</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lstlisting" data="ZGVmIGcoKToKICAgIHJldHVybiAy" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx3"><text color="#008000" font="typewriter bold" xml:id="lstnumberx3.1">def<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx3.1.1"> </text></text><text color="#0000FF" font="typewriter" xml:id="lstnumberx3.2">g</text><text font="typewriter" xml:id="lstnumberx3.3">():</text></listingline>
      <listingline xml:id="lstnumberx4"><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.1">    </text><text color="#008000" font="typewriter bold" xml:id="lstnumberx4.2">return<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx4.2.1"> </text></text><text font="typewriter" xml:id="lstnumberx4.3">2</text></listingline>
    </listing>"##,
  );
}

/// A cache written before minted 2.6, its bodies and style under Pygments' `commandprefix=PYG<style>`
/// (`\PYGdefault{k}{def}`, `\PYGdefaultZus{}`, `\csname PYGdefault@tok@k\endcsname`), and named by MD5 (minted 2's
/// plain `cache`), colours the listing (1604.04591). RED on MAIN1368: no colour.
#[test]
fn minted2_pre_2_6_prefixed_cache_colours_the_listing() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let (log, xml) = convert_case("v2_prefix");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lstlisting" data="ZGVmIGZfMSgpOgogICAgcmV0dXJuIDE=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text color="#008000" font="typewriter bold" xml:id="lstnumberx1.1">def<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx1.1.1"> </text></text><text color="#0000FF" font="typewriter" xml:id="lstnumberx1.2">f_1</text><text font="typewriter" xml:id="lstnumberx1.3">():</text></listingline>
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.1">    </text><text color="#008000" font="typewriter bold" xml:id="lstnumberx2.2">return<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx2.2.1"> </text></text><text font="typewriter" xml:id="lstnumberx2.3">1</text></listingline>
    </listing>"##,
  );
}

/// A minted 3 cache under `cachedir=\jobname-cache` colours in the style `\setminted{style=friendly}` names, from
/// `friendly.style.minted`, not the `default.style.minted` beside it, the display and the `\mintinline` (2602.03777,
/// 2602.12973 `cachedir=\jobname-cache`). RED on MAIN1368: no colour.
#[test]
fn minted3_cache_in_its_cachedir_colours_in_its_style() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let (log, xml) = convert_case("v3_cachedir");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r##"<p xml:id="p1.1">Inline <text class="ltx_lstlisting" color="#05297D" font="typewriter" xml:id="p1.1.1">f<text color="#000000" xml:id="p1.1.1.1">(x_1)</text></text> here.</p>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lstlisting" data="ZGVmIGYoeF8xKToKICAgIHJldHVybiB4XzE=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><text color="#007021" font="typewriter bold" xml:id="lstnumberx1.1">def<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx1.1.1"> </text></text><text color="#05297D" font="typewriter" xml:id="lstnumberx1.2">f</text><text font="typewriter" xml:id="lstnumberx1.3">(x_1):</text></listingline>
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.1">    </text><text color="#007021" font="typewriter bold" xml:id="lstnumberx2.2">return<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx2.2.1"> </text></text><text font="typewriter" xml:id="lstnumberx2.3">x_1</text></listingline>
    </listing>"##,
  );
}

/// A listing under `mathescape` or `texcomments` whose cache body matches its code shows the escape's TeX typeset, as
/// pdflatex does, not as code: Pygments copies the escaped TeX into the body unchanged, so the cache path declines and
/// the listings path typesets it (2105.01632 `\setminted{mathescape=true}`, 2409.09376 `texcomments`). Under
/// `escapeinside`, Pygments drops the markers, so the body misses on its own (p1.3, no-regression); a body that passes
/// no TeX keeps its colours (p1.4 `escapeinside`, no-regression). RED on a73a3eae06a: p1.1 `# $\alpha$ value`, p1.2
/// `# the $\beta$ value` as coloured code.
#[test]
fn minted_cache_declines_a_listing_whose_escape_passes_tex() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let (log, xml) = convert_case("escapes_display");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="eCA9IDEgIyAkXGFscGhhJCB2YWx1ZQ==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">1</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.6"> </text><text class="ltx_lst_comment" font="typewriter italic" xml:id="lstnumberx1.7">#<text class="ltx_lst_space" xml:id="lstnumberx1.7.1"> </text><text xml:id="lstnumberx1.7.2"><Math mode="inline" tex="\alpha" text="alpha" xml:id="lstnumberx1.m1">
              <XMath xml:id="lstnumberx1.m1.1">
                <XMTok font="italic" name="alpha" role="UNKNOWN">α</XMTok>
              </XMath>
            </Math></text><text class="ltx_lst_space" xml:id="lstnumberx1.7.3"> </text>value</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="eSA9IDIgIyB0aGUgJFxiZXRhJCB2YWx1ZQ==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.1">y</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text font="typewriter" xml:id="lstnumberx2.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.4"> </text><text font="typewriter" xml:id="lstnumberx2.5">2</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.6"> </text><text class="ltx_lst_comment" font="typewriter italic" xml:id="lstnumberx2.7">#the <Math mode="inline" tex="\beta" text="beta" xml:id="lstnumberx2.m1">
            <XMath xml:id="lstnumberx2.m1.1">
              <XMTok font="italic" name="beta" role="UNKNOWN">β</XMTok>
            </XMath>
          </Math> value</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.3\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="eiA9IDMgIyB8JFxnYW1tYSR8" dataencoding="base64" datamimetype="text/plain" xml:id="p1.3">
      <listingline xml:id="lstnumberx3"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">z</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">3</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.6"> </text><text class="ltx_lst_comment" font="typewriter italic" xml:id="lstnumberx3.7">#<text class="ltx_lst_space" xml:id="lstnumberx3.7.1"> </text><text xml:id="lstnumberx3.7.2"><Math mode="inline" tex="\gamma" text="gamma" xml:id="lstnumberx3.m1">
              <XMath xml:id="lstnumberx3.m1.1">
                <XMTok font="italic" name="gamma" role="UNKNOWN">γ</XMTok>
              </XMath>
            </Math></text></text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.4\""],
    r##"<listing class="ltx_lstlisting" data="dyA9IDQgIyBwbGFpbg==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.4">
      <listingline xml:id="lstnumberx4"><text font="typewriter" xml:id="lstnumberx4.1">w</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.2"> </text><text font="typewriter" xml:id="lstnumberx4.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.4"> </text><text color="#666666" font="typewriter" xml:id="lstnumberx4.5">4<text class="ltx_lst_space" color="#000000" xml:id="lstnumberx4.5.1"> </text><text color="#408080" font="italic" xml:id="lstnumberx4.5.2">#<text class="ltx_lst_space" xml:id="lstnumberx4.5.2.1"> </text>plain</text></text></listingline>
    </listing>"##,
  );
}

/// `\mintinline` with a cache: an end of line in a macro's argument is the one space TeX's argument holds, so
/// `\coqin{def⏎  f}` matches the cached `def f` (1904.02809 `\coqin{rank⏎ true}`); under `escapeinside` or
/// `mathescape` the snippet goes to `\lstinline`, which typesets the escape (2105.01632); a miss hands the code read
/// back to `\lstinline` between its own delimiters (`{gone⏎ here}`, `|a}b|`), never a `\n` glyph. RED on a73a3eae06a:
/// `defΩf`, `|$\beta$| y`, a coloured `# $x^2$`, `goneΩhere`.
#[test]
fn mintinline_reads_an_argument_newline_as_a_space_and_hands_a_miss_to_lstinline() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let (log, xml) = convert_case("escapes_inline");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r##"<p xml:id="p1.1">A <text class="ltx_lstlisting" color="#008000" font="typewriter bold" xml:id="p1.1.1">def<text class="ltx_lst_space" color="#000000" font="medium" xml:id="p1.1.1.1"> </text><text color="#0000FF" font="medium" xml:id="p1.1.1.2">f</text></text> B <text class="ltx_lst_language_python ltx_lstlisting" xml:id="p1.1.2"><text font="typewriter" xml:id="p1.1.2.1"><Math mode="inline" tex="\beta" text="beta" xml:id="p1.m1">
            <XMath xml:id="p1.m1.1">
              <XMTok font="italic" name="beta" role="UNKNOWN">β</XMTok>
            </XMath>
          </Math></text><text class="ltx_lst_space" font="typewriter" xml:id="p1.1.2.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.1.2.3">y</text></text> C <text class="ltx_lst_comment ltx_lst_language_python ltx_lstlisting" font="typewriter italic" xml:id="p1.1.3">#<text class="ltx_lst_space" xml:id="p1.1.3.1"> </text><text xml:id="p1.1.3.2"><Math mode="inline" tex="x^{2}" text="x ^ 2" xml:id="p1.m2">
            <XMath xml:id="p1.m2.1">
              <XMApp xml:id="p1.m2.1.1">
                <XMTok role="SUPERSCRIPTOP" scriptpos="post1"/>
                <XMTok font="italic" role="UNKNOWN">x</XMTok>
                <XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok>
              </XMApp>
            </XMath>
          </Math></text></text> D <text class="ltx_lst_language_python ltx_lstlisting" xml:id="p1.1.4"><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.1.4.1">gone</text><text class="ltx_lst_space" font="typewriter" xml:id="p1.1.4.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.1.4.3">here</text></text> E <text class="ltx_lst_language_python ltx_lstlisting" xml:id="p1.1.5"><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.1.5.1">a</text><text font="typewriter" xml:id="p1.1.5.2">}<text class="ltx_lst_identifier" xml:id="p1.1.5.2.1">b</text></text></text> F.</p>"##,
  );
}

/// What Pygments escaped stays coloured code: a lone `escapeinside` character (`\PYG{err}{/}`: Pygments escapes only
/// between a pair, 2402.14485 `f1 /\ formula_eval`), a string `$` under `mathescape` (`\PYGZdl{}`, 2403.16341
/// `$(vals[1])`) and a `texcomments` comment with no TeX in it print as pdflatex prints them, from the cache. RED on
/// 30a94bb3e11: all three the uncoloured listings path, p1.1 `x = a \ b`, p1.3 `#plain words`.
#[test]
fn minted_cache_colours_an_escape_character_pygments_escaped() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let (log, xml) = convert_case("escapes_literal");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lstlisting" data="eCA9IGEgL1wgYg==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text font="typewriter" xml:id="lstnumberx1.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text color="#666666" font="typewriter" xml:id="lstnumberx1.3">=<text class="ltx_lst_space" color="#000000" xml:id="lstnumberx1.3.1"> </text></text><text font="typewriter" xml:id="lstnumberx1.4">a</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.5"> </text><text font="typewriter" xml:id="lstnumberx1.6">/</text><text color="#008000" font="typewriter" xml:id="lstnumberx1.7">\<text class="ltx_lst_space" color="#000000" xml:id="lstnumberx1.7.1"> </text></text><text font="typewriter" xml:id="lstnumberx1.8">b</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lstlisting" data="cyA9ICIkeCQiICMgY29zdA==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx2"><text font="typewriter" xml:id="lstnumberx2.1">s</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text color="#666666" font="typewriter" xml:id="lstnumberx2.3">=<text class="ltx_lst_space" color="#000000" xml:id="lstnumberx2.3.1"> </text><text color="#BA2121" xml:id="lstnumberx2.3.2">"$x$"<text class="ltx_lst_space" color="#000000" xml:id="lstnumberx2.3.2.1"> </text><text color="#3D7A7A" font="italic" xml:id="lstnumberx2.3.2.2">#<text class="ltx_lst_space" xml:id="lstnumberx2.3.2.2.1"> </text>cost</text></text></text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.3\""],
    r##"<listing class="ltx_lstlisting" data="dCA9IDEgIyBwbGFpbiB3b3Jkcw==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.3">
      <listingline xml:id="lstnumberx3"><text font="typewriter" xml:id="lstnumberx3.1">t</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text color="#666666" font="typewriter" xml:id="lstnumberx3.3">=<text class="ltx_lst_space" color="#000000" xml:id="lstnumberx3.3.1"> </text>1<text class="ltx_lst_space" color="#000000" xml:id="lstnumberx3.3.2"> </text><text color="#3D7A7A" font="italic" xml:id="lstnumberx3.3.3">#<text class="ltx_lst_space" xml:id="lstnumberx3.3.3.1"> </text>plain<text class="ltx_lst_space" xml:id="lstnumberx3.3.3.2"> </text>words</text></text></listingline>
    </listing>"##,
  );
}

/// The cache key drops the columns each minted dropped before Pygments lexed the code. minted 2's `gobble=2` on
/// `import os` is `port os` (pdflatex reads `listing1.pygtex`, not the stale un-gobbled `listing9.pygtex`), and an
/// indented listing matches its dedented body; under `escapeinside` Pygments bypasses minted 2's gobble filter, so
/// `x = 1` keeps its columns (1807.03757, 2109.12570; no-regression row p1.3). minted 3 gobbles in latexminted even
/// then, and a cache holding both layouts takes the body of the minted whose style file it holds (2403.16341: the
/// minted 3 `ing NonlinearSolve` beside minted 2's `using …`). RED on 30a94bb3e11: `gobble` p1.1 the stale `import
/// os`, p1.2 uncoloured; `gobble_layouts` `import os` from the minted 2 body.
#[test]
fn minted_cache_key_drops_the_gobbled_columns() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let (log, xml) = convert_case("gobble");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lstlisting" data="aW1wb3J0IG9z" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text color="#008000" font="typewriter bold" xml:id="lstnumberx1.1">port<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx1.1.1"> </text><text color="#0000FF" xml:id="lstnumberx1.1.2">os</text></text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lstlisting" data="ICBkZWYgZigpOgogICAgICByZXR1cm4gMQ==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx2"><text color="#008000" font="typewriter bold" xml:id="lstnumberx2.1">def<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx2.1.1"> </text></text><text color="#0000FF" font="typewriter" xml:id="lstnumberx2.2">f</text><text font="typewriter" xml:id="lstnumberx2.3">():</text></listingline>
      <listingline xml:id="lstnumberx3"><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.1">    </text><text color="#008000" font="typewriter bold" xml:id="lstnumberx3.2">return<text class="ltx_lst_space" color="#000000" font="medium" xml:id="lstnumberx3.2.1"> </text></text><text color="#666666" font="typewriter" xml:id="lstnumberx3.3">1</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.3\""],
    r##"<listing class="ltx_lstlisting" data="eCA9IDE=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.3">
      <listingline xml:id="lstnumberx4"><text font="typewriter" xml:id="lstnumberx4.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.2"> </text><text color="#666666" font="typewriter" xml:id="lstnumberx4.3">=<text class="ltx_lst_space" color="#000000" xml:id="lstnumberx4.3.1"> </text>1</text></listingline>
    </listing>"##,
  );
  let (log, layouts) = convert_case("gobble_layouts");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &layouts,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lstlisting" data="aW1wb3J0IG9z" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text font="typewriter" xml:id="lstnumberx1.1">port</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">os</text></listingline>
    </listing>"##,
  );
}
