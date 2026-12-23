//! Red/green guards for batch ENVTRK2: three bindings that left an environment open to the end of the document, each
//! now reading as its package does. Repros under `tools/perfect_kernel/repros/{package-bindings,class-bindings,
//! listings-algorithms}/`.
use latexml::util::test::{assert_element, check_requirements, convert_with, element_count};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchminteddispatch::{MINTED_3_7, convert_beside},
};

fn convert(tex: &str) -> (String, String) { convert_with(tex, Some("ar5iv.sty")) }

/// MnSymbol.sty:66 `\let\eth\undefined` (`\Mn@Fake@Missing`): the document's `\newcommand{\eth}{\end{theorem}}`
/// defines it and closes the theorem (2311.17712). RED on MAIN1210: `Info:ignore:\eth`, "After the theorem." inside the
/// theorem, a warning for the environment open at `\end{document}`.
#[test]
fn mnsymbol_fake_missing_name_is_the_documents() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/mnsymbol_fake_missing_name_is_the_documents.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(!log.contains("Info:ignore:\\eth"), "{log}");
  assert_element(
    &xml,
    "theorem",
    &[],
    r##"<theorem class="ltx_theorem_theorem" inlist="thm theorem:theorem" xml:id="Thmtheorem1">
    <tags>
      <tag>Theorem 1</tag>
      <tag role="refnum">1</tag>
      <tag role="typerefnum">Theorem 1</tag>
    </tags>
    <title class="ltx_runin"><tag><text font="bold" xml:id="Thmtheorem1.1">Theorem 1</text></tag></title>
    <para xml:id="Thmtheorem1.p1">
      <p xml:id="Thmtheorem1.p1.1"><text font="italic" xml:id="Thmtheorem1.p1.1.1">Every finite group is finite.</text></p>
    </para>
  </theorem>"##,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r##"<p xml:id="p1.1">After the theorem.</p>"##,
  );
}

/// The other names `\Mn@Fake@Missing` undefines: undefined to `\ifdefined` and to the document's `\newcommand`,
/// `\providecommand` and `\def`; a use still finds amssymb's glyph (OXIDIZED_DESIGN_DIVERGENCES #545), and a
/// `\newcommand` after that use still defines the name. RED on MAIN1210: "DEF", ℧ and 𝕜 for the document's `\mho` and
/// `\Bbbk`, Ⅎ after the `\newcommand{\Finv}`.
#[test]
fn mnsymbol_fake_missing_names_undefined_until_used() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/mnsymbol_fake_missing_names_undefined_until_used.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r##"<p xml:id="p1.1">Before: UNDEF; MHO, BBBK, GAME; <Math mode="inline" tex="\eth" text="eth" xml:id="p1.m1">
        <XMath xml:id="p1.m1.1">
          <XMTok font="italic" name="eth" role="UNKNOWN">ð</XMTok>
        </XMath>
      </Math> and <Math mode="inline" tex="\Finv" text="Finv" xml:id="p1.m2">
        <XMath xml:id="p1.m2.1">
          <XMTok font="italic" name="Finv" role="UNKNOWN">Ⅎ</XMTok>
        </XMath>
      </Math>.

After: FINV.</p>"##,
  );
}

/// MnSymbol.sty:79 `retainmissing`: a name defined before MnSymbol keeps its meaning (amsfonts' `\mho`, the kernel's
/// `\mapstochar`); one MnSymbol's own loads never defined stays undefined (`\varkappa`, amssymb's). RED on MAIN1210:
/// "varkappa DEF" (the binding's amssymb).
#[test]
fn mnsymbol_retainmissing_keeps_defined_names() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/mnsymbol_retainmissing_keeps_defined_names.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">mho DEF, varkappa UNDEF,\nmapstochar DEF.</p>",
  );
}

/// amsart.cls:1921-1923: compat `pf` is `\@newpf[\proofname]` with no group, so a bare `\pf` never ended leaves no
/// environment open (math9807091, math9512221). RED on MAIN1210: "Env: @proof." and a warning for the open
/// environment at `\end{document}`.
#[test]
fn amsart_compat_bare_pf_leaves_no_environment_open() {
  if !check_requirements(&["amsart.cls"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/amsart_compat_bare_pf_leaves_no_environment_open.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "proof",
    &[],
    r##"<proof xml:id="S1.1">
      <title class="ltx_runin" font="italic">Proof.</title>
      <para xml:id="S1.p1">
        <p xml:id="S1.p1.1"><text xml:id="S1.p1.1.1">(1). The proof is standard.</text></p>
      </para>
      <para xml:id="S1.p2">
        <p xml:id="S1.p2.1"><text xml:id="S1.p2.1.1">More text after the proof.
Env: document.</text></p>
      </para>
    </proof>"##,
  );
}

/// amsart.cls:1922-1923: `\begin{pf}` passes `[\proofname]` itself, so a document's `[Sketch]` after it is text, and
/// `\begin{pf*}{Title}` titles the proof; both close their proof. RED on MAIN1210: the first proof titled "Sketch.".
#[test]
fn amsart_compat_pf_environments_read_as_amsart() {
  if !check_requirements(&["amsart.cls"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/amsart_compat_pf_environments_read_as_amsart.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(element_count(&xml, "proof", &[]), 2, "{xml}");
  assert_element(
    &xml,
    "proof",
    &["xml:id=\"id1\""],
    r##"<proof xml:id="id1">
    <title class="ltx_runin" font="italic">Proof.</title>
    <para xml:id="p1">
      <p xml:id="p1.1"><text xml:id="p1.1.1">[Sketch]
Body.
∎</text></p>
    </para>
  </proof>"##,
  );
  assert_element(
    &xml,
    "proof",
    &["xml:id=\"id2\""],
    r##"<proof xml:id="id2">
    <title class="ltx_runin" font="italic">Proof of the Lemma.</title>
    <para xml:id="p2">
      <p xml:id="p2.1"><text xml:id="p2.1.1">Starred body.
∎</text></p>
    </para>
  </proof>"##,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p3.1\""],
    r##"<p xml:id="p3.1">Text after.</p>"##,
  );
}

/// minted.sty:1849-1869 + fancyvrb.sty:295-297: a `\newminted` environment is `\VerbatimEnvironment` +
/// `\begin{minted}`, so a wrapper declaring `\VerbatimEnvironment` names the end (2104.01661). RED on MAIN1210: the
/// listing ran to the end of the file, "Text after the code." a code line.
/// RED on ENVTRK2 round 0: the listings lacked their `ltx_lst_language_<lexer>` class (and `cppcode*` its frame).
#[test]
fn newminted_wrapper_names_the_end() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/newminted_wrapper_names_the_end.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r##"<para xml:id="p1">
    <listing class="ltx_lst_language_cpp ltx_lstlisting" data="aW50IHggPSAxOw==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">int</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.3">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.6"> </text><text font="typewriter" xml:id="lstnumberx1.7">1;</text></listingline>
    </listing>
    <p xml:id="p1.2">Text after the code.</p>
  </para>"##,
  );
}

/// minted.sty:1855-1866: a `\newminted` environment reads an optional argument on its `\begin` line only
/// (`\FVExtraReadOArgBeforeVEnv`), after the `\newminted` options; a first code line opening with `[` is code; the
/// `*` form takes its options as an argument. RED on MAIN1210: "Text dropped after begin of listing" for
/// `[escapeinside=!!]`, its line's label never set.
/// RED on ENVTRK2 round 0: the listings lacked their `ltx_lst_language_<lexer>` class (and `cppcode*` its frame).
/// Beside minted 3.7.0's stand-in (`perfect_kernel_batchminteddispatch`): minted 3's behaviour, whatever the host's minted.
#[test]
fn newminted_reads_options_on_its_begin_line() {
  let Some((log, xml)) = convert_beside(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/newminted_reads_options_on_its_begin_line.tex"
    ),
    MINTED_3_7,
  ) else {
    return;
  };
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r##"<para xml:id="p1">
    <listing class="ltx_lst_language_python ltx_lstlisting" data="WzEsIDIsIDNdCnByaW50KHgp" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text font="typewriter" xml:id="lstnumberx1.1">[1,</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">2,</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">3]</text></listingline>
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_keyword" font="typewriter bold" xml:id="lstnumberx2.1">print</text><text font="typewriter" xml:id="lstnumberx2.2">(</text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.3">x</text><text font="typewriter" xml:id="lstnumberx2.4">)</text></listingline>
    </listing>
    <listing class="ltx_lst_language_cpp ltx_lstlisting" data="aW50IHkgPSAyOyAhXGxhYmVse2xuOnl9IQ==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline labels="LABEL:ln:y" xml:id="lstnumberx3"><tags>
          <tag role="refnum">1</tag>
          <tag role="typerefnum">line 1</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">int</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.3">y</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.6"> </text><text font="typewriter" xml:id="lstnumberx3.7">2;</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.8"> </text><text xml:id="lstnumberx3.9"/></listingline>
    </listing>
    <listing class="ltx_lst_language_cpp ltx_lstlisting" cssstyle="padding:3.0pt" data="aW50IHogPSAzOyB8XGxhYmVse2xuOnp9fA==" dataencoding="base64" datamimetype="text/plain" framecolor="#000000" framed="rectangle" xml:id="p1.3">
      <listingline labels="LABEL:ln:z" xml:id="lstnumberx4"><tags>
          <tag role="refnum">1</tag>
          <tag role="typerefnum">line 1</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx4.1">int</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx4.3">z</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.4"> </text><text font="typewriter" xml:id="lstnumberx4.5">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.6"> </text><text font="typewriter" xml:id="lstnumberx4.7">3;</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.8"> </text><text xml:id="lstnumberx4.9"/></listingline>
    </listing>
    <p xml:id="p1.4">Text after the code.</p>
  </para>"##,
  );
}

/// minted.sty:1897-1909: `\newmintedfile[name]{lexer}{opts}` defines `\name[opts]{file}` (default `\<lexer>file`) as
/// `\inputminted[<opts>,<its own>]{lexer}{file}`. RED on MAIN1210: 6 errors, `[pyf]` read as a control sequence ("yf"
/// printed) and the language dropped.
/// RED on ENVTRK2 round 0: the listings lacked their `ltx_lst_language_<lexer>` class (and `cppcode*` its frame).
#[test]
fn newmintedfile_defines_a_file_command() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/newmintedfile_defines_a_file_command.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r##"<para xml:id="p1">
    <listing class="ltx_lst_language_python ltx_lstlisting" data="eCA9IDE=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">1</text></listingline>
    </listing>
    <listing class="ltx_lst_language_python ltx_lstlisting" data="eCA9IDE=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text font="typewriter" xml:id="lstnumberx2.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.4"> </text><text font="typewriter" xml:id="lstnumberx2.5">1</text></listingline>
    </listing>
    <p xml:id="p1.3">Text after the code.</p>
  </para>"##,
  );
}

/// The `\begin{minted}` path, direct and through `\newminted`: the listing's group replays the lexer and options as
/// `{lstlisting}` does (listings_sty.rs `lst_group_opener`), so the `ltx_lst_language_<lexer>` class and the
/// `frame`/`numbers` hooks reach it (2104.01661's `ltx_lst_language_cpp`). RED on MAIN1210 and ENVTRK2 round 0: no
/// language class, no frame, no numbers.
/// Beside minted 3.7.0's stand-in (`perfect_kernel_batchminteddispatch`): minted 3's behaviour, whatever the host's minted.
#[test]
fn minted_listing_carries_its_language_and_options() {
  let Some((log, xml)) = convert_beside(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/minted_listing_carries_its_language_and_options.tex"
    ),
    MINTED_3_7,
  ) else {
    return;
  };
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r##"<para xml:id="p1">
    <p xml:id="p1.1">A</p>
    <listing class="ltx_lst_language_python ltx_lstlisting" data="cGxhaW4gPSAx" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">plain</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">1</text></listingline>
    </listing>
    <p xml:id="p1.3">B</p>
    <listing class="ltx_lst_language_c ltx_lstlisting" cssstyle="padding:3.0pt" data="aW50IGMgPSAyOw==" dataencoding="base64" datamimetype="text/plain" framecolor="#000000" framed="rectangle" xml:id="p1.4">
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_keyword" font="typewriter bold" xml:id="lstnumberx2.1">int</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.3">c</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.4"> </text><text font="typewriter" xml:id="lstnumberx2.5">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.6"> </text><text font="typewriter" xml:id="lstnumberx2.7">2;</text></listingline>
    </listing>
    <p xml:id="p1.5">C</p>
    <listing class="ltx_lst_language_python ltx_lstlisting" cssstyle="padding:3.0pt" data="bGluZXMgPSAz" dataencoding="base64" datamimetype="text/plain" framecolor="#000000" framed="topbottom" xml:id="p1.6">
      <listingline xml:id="lstnumberx3"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">lines</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">3</text></listingline>
    </listing>
    <p xml:id="p1.7">D</p>
    <listing class="ltx_lst_language_cpp ltx_lst_numbers_left ltx_lstlisting" data="aW50IG4gPSA0Ow==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.8">
      <listingline xml:id="lstnumberx4"><tags>
          <tag>1</tag>
          <tag role="refnum">1</tag>
          <tag role="typerefnum">line 1</tag>
        </tags><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx4.1">int</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx4.3">n</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.4"> </text><text font="typewriter" xml:id="lstnumberx4.5">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.6"> </text><text font="typewriter" xml:id="lstnumberx4.7">4;</text></listingline>
    </listing>
    <p xml:id="p1.9">E</p>
  </para>"##,
  );
}

/// The `\inputminted` path (and `\newmintedfile`, which calls it): the file is typeset as a `{minted}` body with its
/// lexer, so the language class and keywords appear. RED on MAIN1210 and ENVTRK2 round 0: no class, no keywords.
#[test]
fn inputminted_carries_its_language() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/inputminted_carries_its_language.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r##"<para xml:id="p1">
    <p xml:id="p1.1">A</p>
    <listing class="ltx_lst_language_python ltx_lstlisting" data="ZGVmIGYoeCk6CiAgICByZXR1cm4geA==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_keyword" font="typewriter bold" xml:id="lstnumberx1.1">def</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.3">f</text><text font="typewriter" xml:id="lstnumberx1.4">(</text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.5">x</text><text font="typewriter" xml:id="lstnumberx1.6">):</text></listingline>
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.1">    </text><text class="ltx_lst_keyword" font="typewriter bold" xml:id="lstnumberx2.2">return</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.3"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.4">x</text></listingline>
    </listing>
    <p xml:id="p1.3">B</p>
    <listing class="ltx_lst_language_python ltx_lstlisting" data="ZGVmIGYoeCk6CiAgICByZXR1cm4geA==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.4">
      <listingline xml:id="lstnumberx3"><text class="ltx_lst_keyword" font="typewriter bold" xml:id="lstnumberx3.1">def</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.3">f</text><text font="typewriter" xml:id="lstnumberx3.4">(</text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.5">x</text><text font="typewriter" xml:id="lstnumberx3.6">):</text></listingline>
      <listingline xml:id="lstnumberx4"><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.1">    </text><text class="ltx_lst_keyword" font="typewriter bold" xml:id="lstnumberx4.2">return</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx4.3"> </text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx4.4">x</text></listingline>
    </listing>
    <p xml:id="p1.5">C</p>
  </para>"##,
  );
}

/// fvextra.sty:512-519 discards, with an Error, the text it reads after a `\newminted` environment's optional argument
/// to the line's end: after a `\begin` line ending in `%` that is the body's first line, kept here with a Warning
/// (content first, OD #61 ex-#521); text on the `\begin` line itself keeps fvextra's Error. RED on ENVTRK2 round 0:
/// three Errors, "wrapped_after = 1" and "opts_after = 2" lost.
/// Beside minted 3.7.0's stand-in (`perfect_kernel_batchminteddispatch`): minted 3's behaviour, whatever the host's minted.
#[test]
fn newminted_commented_begin_line_keeps_the_next_line() {
  let Some((log, xml)) = convert_beside(
    include_str!(
      "../../../tools/perfect_kernel/repros/listings-algorithms/newminted_commented_begin_line_keeps_the_next_line.tex"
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
    <listing class="ltx_lst_language_python ltx_lstlisting" data="d3JhcHBlZF9hZnRlciA9IDE=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">wrapped_after</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text font="typewriter" xml:id="lstnumberx1.5">1</text></listingline>
    </listing>
    <p xml:id="p1.3">B</p>
    <listing class="ltx_lst_language_python ltx_lstlisting" data="b3B0c19hZnRlciA9IDI=" dataencoding="base64" datamimetype="text/plain" xml:id="p1.4">
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.1">opts_after</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text font="typewriter" xml:id="lstnumberx2.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.4"> </text><text font="typewriter" xml:id="lstnumberx2.5">2</text></listingline>
    </listing>
    <p xml:id="p1.5">C</p>
    <listing class="ltx_lst_language_python ltx_lstlisting" data="a2VwdF9saW5lID0gMw==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.6">
      <listingline xml:id="lstnumberx3"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">kept_line</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">3</text></listingline>
    </listing>
    <p xml:id="p1.7">D</p>
  </para>"##,
  );
}

/// The listings reader takes a pushback of line-end tokens as the `\begin` line read to its end only when they are
/// space tokens or active ends of line (char 13), with one of the latter: under `\obeyspaces` the `[1][]` probe of a
/// `\lstnewenvironment` unreads an active SPACE, the body's indentation. RED on ENVTRK2 round 0: an empty listing and
/// "Text dropped after begin of listing".
#[test]
fn lstnewenvironment_obeyspaces_keeps_the_first_line() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/lstnewenvironment_obeyspaces_keeps_the_first_line.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r##"<para xml:id="p1">
    <p xml:id="p1.1">A</p>
    <listing class="ltx_lstlisting" data="ICAgaW5kZW50ZWQgPSAx" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_space" xml:id="lstnumberx1.1">   </text><text class="ltx_lst_identifier" xml:id="lstnumberx1.2">indented</text><text class="ltx_lst_space" xml:id="lstnumberx1.3"> </text>=<text class="ltx_lst_space" xml:id="lstnumberx1.4"> </text>1</listingline>
    </listing>
    <p xml:id="p1.3">B</p>
  </para>"##,
  );
}

/// minted's only visible spaces are fancyvrb's `showspaces`/`showtabs` (minted.sty:976-977), none for strings alone:
/// a `{minted}` block's and a `\mintinline` snippet's strings print their spaces plain (2105.06361, 2401.13034,
/// 2405.21060), and a body's own `[showspaces]`, applied after the reset, makes every space a ␣. RED on ENVTRK2 round 1
/// and MAIN1210: ␣ inside every string.
#[test]
fn minted_strings_show_no_visible_spaces() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/minted_strings_show_no_visible_spaces.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="cHJpbnQoImEgYiBjIikKIiIiZG9jIHN0cmluZyIiIg==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_keyword" font="typewriter bold" xml:id="lstnumberx1.1">print</text><text font="typewriter" xml:id="lstnumberx1.2">(</text><text class="ltx_lst_string" font="typewriter" xml:id="lstnumberx1.3">"a<text class="ltx_lst_space" xml:id="lstnumberx1.3.1"> </text>b<text class="ltx_lst_space" xml:id="lstnumberx1.3.2"> </text>c"</text><text font="typewriter" xml:id="lstnumberx1.4">)</text></listingline>
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_string" font="typewriter" xml:id="lstnumberx2.1">""</text><text class="ltx_lst_string" font="typewriter" xml:id="lstnumberx2.2">"doc<text class="ltx_lst_space" xml:id="lstnumberx2.2.1"> </text>string"</text><text class="ltx_lst_string" font="typewriter" xml:id="lstnumberx2.3">""</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.3\""],
    r##"<p xml:id="p1.3">B <text class="ltx_lst_language_python ltx_lst_string ltx_lstlisting" font="typewriter" xml:id="p1.3.1">"a<text class="ltx_lst_space" xml:id="p1.3.1.1"> </text>b"</text> C</p>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.4\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="eCA9ICJwIHEi" dataencoding="base64" datamimetype="text/plain" xml:id="p1.4">
      <listingline xml:id="lstnumberx3"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx3.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2">␣</text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4">␣</text><text class="ltx_lst_string" font="typewriter" xml:id="lstnumberx3.5">"p<text class="ltx_lst_space" xml:id="lstnumberx3.5.1">␣</text>q"</text></listingline>
    </listing>"##,
  );
}

/// A document's `\lstset{showstringspaces=true,showspaces=true,numbers=left,frame=single}` for its `{lstlisting}`s does
/// not reach a minted body (minted's options are its own, minted.sty:976-977), while the `{lstlisting}` shows ␣ for its
/// spaces, a number and a frame. RED on ENVTRK2 round 1: ␣ in the minted string; on MAIN1353 (batch MINTEDKEYS, row
/// MINTEDSHOWSPACESLEAK): ␣ for every minted space, a number and a frame.
#[test]
fn minted_ignores_the_document_showstringspaces() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/minted_ignores_the_document_showstringspaces.tex"
  );
  let (log, xml) = convert(tex);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="cyA9ICJ1IHYi" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">s</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text class="ltx_lst_string" font="typewriter" xml:id="lstnumberx1.5">"u<text class="ltx_lst_space" xml:id="lstnumberx1.5.1"> </text>v"</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.4\""],
    r##"<listing class="ltx_lst_language_Python ltx_lst_numbers_left ltx_lstlisting" cssstyle="padding:3.0pt" data="dCA9ICJ3IHgi" dataencoding="base64" datamimetype="text/plain" framecolor="#000000" framed="rectangle" xml:id="p1.4">
      <listingline xml:id="lstnumberx2"><tags>
          <tag>1</tag>
          <tag role="refnum">1</tag>
          <tag role="typerefnum">line 1</tag>
        </tags><text class="ltx_lst_identifier" xml:id="lstnumberx2.1">t</text><text class="ltx_lst_space" xml:id="lstnumberx2.2">␣</text>=<text class="ltx_lst_space" xml:id="lstnumberx2.3">␣</text><text class="ltx_lst_string" xml:id="lstnumberx2.4">"w<text class="ltx_lst_space" xml:id="lstnumberx2.4.1">␣</text>x"</text></listingline>
    </listing>"##,
  );
}
