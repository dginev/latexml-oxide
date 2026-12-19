//! Red/green guards for batch MINTEDTTFONT: a minted listing is set in fancyvrb's font, typewriter with straight
//! quotes (fancyvrb.sty:466-476, :529; fvextra.sty:2228-2239), its own font keys and a document's `\fvset` applying.
//! Repro under `tools/perfect_kernel/repros/listings-algorithms/`.
use latexml::util::test::{assert_element, check_requirements, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// A minted display and `\mintinline` print `x = 'a'`, `` `q' ``, `"a b"` in typewriter with straight quotes;
/// `fontfamily=helvetica,fontsize=\small` sets the listing sans at 90 %, `curlyquotes` curls its quotes, a document's
/// `\fvset{curlyquotes=true,fontsize=\footnotesize}` reaches the next listing, and a `Verbatim` after the sans listing
/// stays typewriter (2105.06361, 2401.13034, 2405.21060; 2112.05682, ar5iv issue 193). RED on MAIN1362: no font
/// attribute (roman), `’a’`, `”a`, the user's font keys dropped.
#[test]
fn minted_sets_typewriter_with_straight_quotes() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/minted_sets_typewriter_with_straight_quotes.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.1\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="eCA9ICdhJwp5ID0gYHEnCnogPSAiYSBiIg==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.1">
      <listingline xml:id="lstnumberx1"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx1.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.2"> </text><text font="typewriter" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx1.4"> </text><text class="ltx_lst_string" font="typewriter" xml:id="lstnumberx1.5">'a'</text></listingline>
      <listingline xml:id="lstnumberx2"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.1">y</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.2"> </text><text font="typewriter" xml:id="lstnumberx2.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx2.4"> </text><text font="typewriter" xml:id="lstnumberx2.5">`</text><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx2.6">q</text><text class="ltx_lst_string" font="typewriter" xml:id="lstnumberx2.7">'</text></listingline>
      <listingline xml:id="lstnumberx3"><text font="typewriter" xml:id="lstnumberx3.1">z</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.2"> </text><text font="typewriter" xml:id="lstnumberx3.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.4"> </text><text font="typewriter" xml:id="lstnumberx3.5">"a</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx3.6"> </text><text font="typewriter" xml:id="lstnumberx3.7">b"</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "text",
    &["xml:id=\"p1.2.1\""],
    r##"<text class="ltx_lst_language_python ltx_lstlisting" xml:id="p1.2.1"><text class="ltx_lst_identifier" font="typewriter" xml:id="p1.2.1.1">x</text><text class="ltx_lst_space" font="typewriter" xml:id="p1.2.1.2"> </text><text font="typewriter" xml:id="p1.2.1.3">=<text class="ltx_lst_space" xml:id="p1.2.1.3.1"> </text><text class="ltx_lst_string" xml:id="p1.2.1.3.2">'a'</text><text class="ltx_lst_space" xml:id="p1.2.1.3.3"> </text>+<text class="ltx_lst_space" xml:id="p1.2.1.3.4"> </text><text class="ltx_lst_string" xml:id="p1.2.1.3.5">"b"</text></text></text>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.3\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="cyA9ICdjJw==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.3">
      <listingline xml:id="lstnumberx4"><text class="ltx_lst_identifier" font="sansserif" fontsize="90%" xml:id="lstnumberx4.1">s</text><text class="ltx_lst_space" font="sansserif" fontsize="90%" xml:id="lstnumberx4.2"> </text><text font="sansserif" fontsize="90%" xml:id="lstnumberx4.3">=</text><text class="ltx_lst_space" font="sansserif" fontsize="90%" xml:id="lstnumberx4.4"> </text><text class="ltx_lst_string" font="sansserif" fontsize="90%" xml:id="lstnumberx4.5">'c'</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.4\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="YyA9ICdkJw==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.4">
      <listingline xml:id="lstnumberx5"><text class="ltx_lst_identifier" font="typewriter" xml:id="lstnumberx5.1">c</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.2"> </text><text font="typewriter" xml:id="lstnumberx5.3">=</text><text class="ltx_lst_space" font="typewriter" xml:id="lstnumberx5.4"> </text><text class="ltx_lst_string" font="typewriter" xml:id="lstnumberx5.5">’d’</text></listingline>
    </listing>"##,
  );
  assert_element(
    &xml,
    "text",
    &["xml:id=\"p2.1.1\""],
    r##"<text class="ltx_verbatim" font="typewriter" width="345.0pt" xml:id="p2.1.1">v = 'e'</text>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p2.2\""],
    r##"<listing class="ltx_lst_language_python ltx_lstlisting" data="byA9ICd4Jw==" dataencoding="base64" datamimetype="text/plain" xml:id="p2.2">
      <listingline xml:id="lstnumberx6"><text class="ltx_lst_identifier" font="typewriter" fontsize="80%" xml:id="lstnumberx6.1">o</text><text class="ltx_lst_space" font="typewriter" fontsize="80%" xml:id="lstnumberx6.2"> </text><text font="typewriter" fontsize="80%" xml:id="lstnumberx6.3">=</text><text class="ltx_lst_space" font="typewriter" fontsize="80%" xml:id="lstnumberx6.4"> </text><text class="ltx_lst_string" font="typewriter" fontsize="80%" xml:id="lstnumberx6.5">’x’</text></listingline>
    </listing>"##,
  );
}

/// A listing drawn from a `_minted/` frozencache (Pygments' colours) takes the same font and quotes, and an inline
/// snippet's font stays in the snippet (2511.15479: `\setminted[text]{fontsize=\footnotesize}` and a cached
/// `\mintinline{text}` set the rest of the document, its frontmatter included, at 80 % typewriter). RED on MAIN1362:
/// no font, `’a’`.
#[test]
fn minted_frozencache_listing_sets_typewriter() {
  if !check_requirements(&["minted.sty", "fvextra.sty"]) {
    return;
  }
  const DOC: &str = "\\documentclass{article}\n\\usepackage[frozencache]{minted}\n\
                     \\setminted{fontsize=\\footnotesize}\n\\begin{document}\n\
                     Inline \\mintinline{python}{y = 'b'} after.\n\
                     \\begin{minted}{python}\nx = 'a'\n\\end{minted}\n\\end{document}\n";
  const STYLE: &str = "\\makeatletter\n\\@namedef{PYG@tok@s1}{\\def\\PYG@tc##1{\\textcolor[rgb]{0.73,0.13,0.13}{##1}}}\n\
                       \\makeatother\n";
  const BLOCK: &str = "\\begin{MintedVerbatim}[commandchars=\\\\\\{\\}]\n\
                       \\PYG{n}{x}\\PYG{+w}{ }\\PYG{o}{=}\\PYG{+w}{ }\\PYG{l+s+s1}{\\PYGZsq{}}\\PYG{l+s+s1}{a}\\PYG{l+s+s1}{\\PYGZsq{}}\n\
                       \\end{MintedVerbatim}\n";
  const INLINE: &str = "\\begin{MintedVerbatim}[commandchars=\\\\\\{\\}]\n\
                        \\PYG{n}{y}\\PYG{+w}{ }\\PYG{o}{=}\\PYG{+w}{ }\\PYG{l+s+s1}{\\PYGZsq{}}\\PYG{l+s+s1}{b}\\PYG{l+s+s1}{\\PYGZsq{}}\n\
                        \\end{MintedVerbatim}\n";
  let dir = tempfile::tempdir().expect("tempdir");
  std::fs::write(dir.path().join("main.tex"), DOC).expect("write tex");
  let mdir = dir.path().join("_minted");
  std::fs::create_dir(&mdir).expect("mkdir _minted");
  std::fs::write(mdir.join("default.style.minted"), STYLE).expect("write style");
  std::fs::write(mdir.join("AAAA.highlight.minted"), BLOCK).expect("write block");
  std::fs::write(mdir.join("BBBB.highlight.minted"), INLINE).expect("write inline");
  let out = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "main.tex",
      "--dest",
      "main.xml",
      "--nocomments",
      "--preload=ar5iv.sty",
    ])
    .current_dir(dir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&out.stderr).to_string();
  let xml = std::fs::read_to_string(dir.path().join("main.xml")).unwrap_or_default();
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r##"<p xml:id="p1.1">Inline <text class="ltx_lstlisting" font="typewriter" fontsize="80%" xml:id="p1.1.1">y<text class="ltx_lst_space" xml:id="p1.1.1.1"> </text>=<text class="ltx_lst_space" xml:id="p1.1.1.2"> </text><text color="#BA2121" xml:id="p1.1.1.3">'b'</text></text> after.</p>"##,
  );
  assert_element(
    &xml,
    "listing",
    &["xml:id=\"p1.2\""],
    r##"<listing class="ltx_lstlisting" data="eCA9ICdhJw==" dataencoding="base64" datamimetype="text/plain" xml:id="p1.2">
      <listingline xml:id="lstnumberx1"><text font="typewriter" fontsize="80%" xml:id="lstnumberx1.1">x</text><text class="ltx_lst_space" font="typewriter" fontsize="80%" xml:id="lstnumberx1.2"> </text><text font="typewriter" fontsize="80%" xml:id="lstnumberx1.3">=</text><text class="ltx_lst_space" font="typewriter" fontsize="80%" xml:id="lstnumberx1.4"> </text><text color="#BA2121" font="typewriter" fontsize="80%" xml:id="lstnumberx1.5">'a'</text></listingline>
    </listing>"##,
  );
}
