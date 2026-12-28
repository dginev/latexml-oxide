//! Guards for batch SUBFILEGROUP: `\subfile` reads its file inside `\subfiles@subfile`'s `\begingroup … \endgroup`
//! (subfiles.sty:126-131), which Perl's binding does not take, the subfile's own preamble (which TeX skips and our
//! binding runs) outside it (OD #1288). Each guard converts its repro under
//! `tools/perfect_kernel/repros/loader/subfile_group/` and asserts the diagnostics by count and the elements whole.
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// The `\endgroup` meets the `itemize` the subfile left open and ends it (stomach.rs `close_environment_frame`), as
/// TeX's ends the list's group: `\@currenvir` is `document` again and "Closing text." follows the list, the subfile's
/// own group left open to `\end{document}` ("(\end occurred inside a group at level 1)"). Witness 2507.22160
/// (sections/8_appendix.tex:52). Red on main fbf55376966: "Closing text." was in the item.
#[test]
fn subfile_endgroup_ends_the_environment_it_left_open() {
  let (log, xml) = convert_files_with(
    repro!("loader/subfile_group/open_environment.tex"),
    &[(
      "sections/open_list.tex",
      repro!("loader/subfile_group/sections/open_list.tex"),
    )],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(
    log.contains("(\\end occurred inside a group at level 1)"),
    "{log}"
  );
  assert_element(
    &xml,
    "itemize",
    &["xml:id=\"S1.I1\""],
    r#"<itemize xml:id="S1.I1">
        <item xml:id="S1.I1.i1">
          <tags>
            <tag>•</tag>
            <tag role="typerefnum">1st item</tag>
          </tags>
          <para xml:id="S1.I1.i1.p1">
            <p xml:id="S1.I1.i1.p1.1">First point.</p>
          </para>
          <para xml:id="S1.I1.i1.p2">
            <p xml:id="S1.I1.i1.p2.1">Text after the unclosed list.</p>
          </para>
        </item>
      </itemize>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S1.p1.1\""],
    r#"<p xml:id="S1.p1.1">Closing text.</p>"#,
  );
}

/// No-regression guard (the brief's): a balanced subfile converts as before the group (byte-identical on the batch's
/// probes): its list ends with its own `\end`, its text and the caller's continue one paragraph.
#[test]
fn balanced_subfile_is_unchanged_by_the_group() {
  let (log, xml) = convert_files_with(
    repro!("loader/subfile_group/balanced.tex"),
    &[(
      "sections/balanced.tex",
      repro!("loader/subfile_group/sections/balanced.tex"),
    )],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"S1.p1\""],
    r#"<para xml:id="S1.p1">
      <itemize xml:id="S1.I1">
        <item xml:id="S1.I1.i1">
          <tags>
            <tag>•</tag>
            <tag role="typerefnum">1st item</tag>
          </tags>
          <para xml:id="S1.I1.i1.p1">
            <p xml:id="S1.I1.i1.p1.1">First point.</p>
          </para>
        </item>
      </itemize>
      <p xml:id="S1.p1.1">Sub text.
Closing text.</p>
    </para>"#,
  );
}

/// A `\newcommand` in a subfile is local to its group, through `\subfile` and `\subfileinclude` alike: used after it,
/// it is undefined, as pdflatex's two "Undefined control sequence". Red on main fbf55376966: 0 errors.
#[test]
fn subfile_local_definitions_end_with_its_group() {
  let (log, xml) = convert_files_with(
    repro!("loader/subfile_group/local_definitions.tex"),
    &[
      (
        "sections/local_def.tex",
        repro!("loader/subfile_group/sections/local_def.tex"),
      ),
      (
        "sections/local_def_include.tex",
        repro!("loader/subfile_group/sections/local_def_include.tex"),
      ),
    ],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (2, 0), "{log}");
  assert!(
    log.contains("Error:undefined:\\subMacro ") && log.contains("Error:undefined:\\subMacroB "),
    "{log}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r#"<p xml:id="p1.1">Main text.
Inside: SUBMACRO.
 Use: <ERROR class="undefined" xml:id="p1.1.1">\subMacro</ERROR>.
Included: SUBMACROB.
 Use: <ERROR class="undefined" xml:id="p1.1.2">\subMacroB</ERROR>.
Closing text.</p>"#,
  );
}

/// No-regression guard (the brief's): what a subfile defines globally outlives its group — `\gdef`, `\global\def`,
/// `\newcounter` and `\setcounter` (latex.ltx's `\@definecounter` is global), `\newtheorem`.
#[test]
fn subfile_global_definitions_outlive_its_group() {
  let (log, xml) = convert_files_with(
    repro!("loader/subfile_group/global_definitions.tex"),
    &[(
      "sections/global_defs.tex",
      repro!("loader/subfile_group/sections/global_defs.tex"),
    )],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r#"<p xml:id="p1.1">Main text.
Inside.
 Use: GDEFG, GLOBALH. Count: 5.</p>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"Thmthm1.p1.1\""],
    r#"<p xml:id="Thmthm1.p1.1"><text font="italic" xml:id="Thmthm1.p1.1.1">After theorem.</text></p>"#,
  );
}

/// A subfile whose `\begin{document}` has no `\end{document}` ends it where the subfile ends (`\lx@subfiles@end`),
/// before `\subfile`'s `\endgroup`: in subfiles.sty the file just ends. Red with the group alone: the `\endgroup` met
/// the subfile's document frame ("Attempt to close a group that switched to mode horizontal").
#[test]
fn subfile_without_end_document_ends_at_its_end() {
  let (log, xml) = convert_files_with(
    repro!("loader/subfile_group/no_end_document.tex"),
    &[(
      "sections/no_end.tex",
      repro!("loader/subfile_group/sections/no_end.tex"),
    )],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para xml:id="p1">
    <p xml:id="p1.1">Main text.</p>
    <p xml:id="p1.2">Sub text without end.
Closing text.</p>
  </para>"#,
  );
}

/// A package the subfile's preamble loads (subfiles.sty skips that preamble; our binding runs it) stays whole: the
/// preamble runs outside `\subfile`'s group, so the macro its `\AtEndDocument` calls and the `\newif` that reads are
/// both there at the document's end (review B1: glossaries, endfloat, nomencl). Red on round 0 (4522d4d047c, the
/// preamble inside the group): `undefined:\lx@sfdemo@fin`.
#[test]
fn subfile_preamble_package_stays_whole() {
  let (log, xml) = convert_files_with(
    repro!("loader/subfile_group/preamble_package.tex"),
    &[
      (
        "sections/pkg_preamble.tex",
        repro!("loader/subfile_group/sections/pkg_preamble.tex"),
      ),
      (
        "sections/lxsfdemo.sty",
        repro!("loader/subfile_group/sections/lxsfdemo.sty"),
      ),
    ],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para xml:id="p1">
    <p xml:id="p1.1">Main text.
Inside.
Closing text.</p>
  </para>"#,
  );
}

/// The same, with a real package whose `\AtEndDocument` calls its own macro (endfloat's `\processdelayedfloats`). A
/// distinct guard: the synthetic package above stands for the shape, this one for a package as TeX Live ships it.
/// Red on round 0 (4522d4d047c): `undefined:\processdelayedfloats`.
#[test]
fn subfile_preamble_endfloat_stays_whole() {
  if !latexml::util::test::check_requirements(&["endfloat.sty"]) {
    return;
  }
  let (log, xml) = convert_files_with(
    repro!("loader/subfile_group/preamble_endfloat.tex"),
    &[(
      "sections/endfloat_part.tex",
      repro!("loader/subfile_group/sections/endfloat_part.tex"),
    )],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "document",
    &[],
    r#"<document xmlns="http://dlmf.nist.gov/LaTeXML">
  <para xml:id="p1">
    <p xml:id="p1.1">Main text.
Inside.
Closing text.</p>
  </para>
</document>"#,
  );
}

/// Two subfiles load one package in their preambles: the first load defines it for the rest of the document, as
/// before the group (row SUBFILESPREAMBLE: pdflatex skips both preambles, 3 `!`). Red on round 0 (4522d4d047c): the
/// macros ended with A's group while the loaded flag stayed, so B's `\usepackage` was a no-op and its `\xcmd` lost
/// (review B2).
#[test]
fn second_subfile_preamble_package_still_defined() {
  let (log, xml) = convert_files_with(
    repro!("loader/subfile_group/two_subfiles_one_package.tex"),
    &[
      (
        "sections/xp_a.tex",
        repro!("loader/subfile_group/sections/xp_a.tex"),
      ),
      (
        "sections/xp_b.tex",
        repro!("loader/subfile_group/sections/xp_b.tex"),
      ),
      (
        "sections/lxsfxp.sty",
        repro!("loader/subfile_group/sections/lxsfxp.sty"),
      ),
    ],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para xml:id="p1">
    <p xml:id="p1.1">Main before.
In A: XCMDTEXT.
Main after: XCMDTEXT.</p>
    <p xml:id="p1.2">In B: XCMDTEXT.
End.</p>
  </para>"#,
  );
}

/// What a subfile defines before its `\documentclass` (subfiles' `\providecommand{\main}{..}` ahead of
/// `\documentclass[\main/main.tex]{subfiles}`) is carried over the group's close for its preamble, so its body still
/// has it, as in pdflatex. Red with the carry removed: `undefined:\subLocal` in the body.
#[test]
fn subfile_definition_before_documentclass_reaches_its_body() {
  let (log, xml) = convert_files_with(
    repro!("loader/subfile_group/defined_before_documentclass.tex"),
    &[(
      "sections/before_class.tex",
      repro!("loader/subfile_group/sections/before_class.tex"),
    )],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para xml:id="p1">
    <p xml:id="p1.1">Main text.</p>
    <p xml:id="p1.2">Inside: SUBLOCAL.</p>
  </para>"#,
  );
}

/// Only the subfile's own `\documentclass` closes its group: one in a file the subfile `\input`s is read a mouth deeper
/// and leaves the group open, so the subfile's `\newcommand` still ends with it, as pdflatex's "After: undefined". Red
/// with the mouth test removed: "After: defined" (with the carry above also removed, `undefined:\bodyA` after the
/// `\input`).
#[test]
fn documentclass_of_an_input_file_keeps_the_subfile_group() {
  let (log, xml) = convert_files_with(
    repro!("loader/subfile_group/input_preambled_file.tex"),
    &[
      (
        "sections/body_inputs.tex",
        repro!("loader/subfile_group/sections/body_inputs.tex"),
      ),
      (
        "sections/inputs_preambled.tex",
        repro!("loader/subfile_group/sections/inputs_preambled.tex"),
      ),
    ],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para xml:id="p1">
    <p xml:id="p1.1">Main text.
Body A: BODYA.</p>
    <p xml:id="p1.2">In B.
Again: BODYA.

After: undefined.</p>
  </para>"#,
  );
}

/// subfiles.sty:132 `\subfix{f}` is `\import@path f`: the subfile's directory before a name it hands to the caller's
/// lookups. Red on main fbf55376966: `undefined:\subfix` and a missing file.
#[test]
fn subfix_prefixes_the_subfile_directory() {
  let (log, xml) = convert_files_with(
    repro!("loader/subfile_group/subfix.tex"),
    &[
      (
        "sections/subfix_part.tex",
        repro!("loader/subfile_group/sections/subfix_part.tex"),
      ),
      (
        "sections/frag.tex",
        repro!("loader/subfile_group/sections/frag.tex"),
      ),
    ],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.2\""],
    r#"<p xml:id="p1.2">Path: [sections/img.png]. FRAGMENT TEXT.</p>"#,
  );
}

/// An appendix unit that lands in a list item's inline sectional block (OD #189) is a section of class
/// `ltx_appendix`, as one in a float body: the block holds sections, not appendices. 2507.22160's appendix subfile,
/// whose `\endgroup` now ends its unclosed list, has its last `\section` there. Red on main fbf55376966:
/// "malformed: <ltx:appendix> isn't allowed in <ltx:inline-sectional-block>".
#[test]
fn appendix_unit_in_a_list_item_block_is_an_appendix_section() {
  let (log, xml) = convert_files_with(
    repro!("list-structure/appendix_section_in_a_list_item.tex"),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "section",
    &["xml:id=\"A2\""],
    r#"<section class="ltx_appendix" inlist="toc" xml:id="A2">
                <tags>
                  <tag>Appendix B</tag>
                  <tag role="refnum">B</tag>
                  <tag role="typerefnum">Appendix B</tag>
                </tags>
                <title><tag close=" ">Appendix B</tag>Second</title>
                <toctitle><tag close=" ">B</tag>Second</toctitle>
                <para xml:id="A2.p1">
                  <p xml:id="A2.p1.1">Second text.</p>
                </para>
              </section>"#,
  );
}

/// SUBFILEINPREAMBLE: a `\subfile` called in the main preamble whose subfile carries its own
/// `\documentclass` and `\begin{document}`…`\end{document}` must not run the real `\begin{document}`
/// / `\end{document}`, `\@expl@@@initialize@all@@`, or `env/document/*` hooks (OD #1594, KPE #1702;
/// pdflatex keeps the main document and prints the definitions, with local body definitions scoped
/// to the subfile group and trailing tokens after `\end{document}` skipped via `\endinput`). Also
/// covers: `env/document/{begin,end}` firing once at the real boundaries, a nested `\subfile` inside
/// a subfile's preamble (preserving `lx@subpreamble@begindocument` so a following `\AtBeginDocument`
/// in the outer subfile preamble stays suppressed), a `\documentclass`-only nested `\subfile` inside
/// a subfile's body (restoring `lx@subpreamble@begindocument` so a following `\AtBeginDocument` in
/// the outer subfile body still runs), a nested preamble `\subfile` with no `\end{document}`, a
/// package loaded in the subfile's preamble, and a subsequent body `\subfile`.
#[test]
fn subfile_in_main_preamble_keeps_main_document_and_definitions() {
  let main_tex = r"\documentclass{article}
\usepackage{subfiles}
\newcounter{envdocbeg}\newcounter{envdocend}
\AddToHook{env/document/begin}{\stepcounter{envdocbeg}}
\AddToHook{env/document/end}{\stepcounter{envdocend}}
\subfile{sections/pre_sub}
\newcommand{\afterpre}{AFTER}
\AtBeginDocument{\gdef\hookran{HOOKOK}}
\begin{document}
Main: \xcmd, \bodyglobal, \nestedglobal, \afterpre, \hookran, \bodyhook, beg=\arabic{envdocbeg}, end=\arabic{envdocend}. Local: \ifdefined\bodylocal YES\else NO\fi. Leak: \ifdefined\preleak YES\else NO\fi.
\subfile{sections/body_sub}
\end{document}
";
  let pre_sub = r"\documentclass[../main.tex]{subfiles}
\usepackage{lxsfxp}
\subfile{in_sub_pre}
\AtBeginDocument{\gdef\preleak{LEAK}}
\begin{document}
\gdef\bodyglobal{BODYGLOBAL}
\newcommand{\bodylocal}{BODYLOCAL}
\subfile{nested_pre}
\subfile{dc_only}
\AtBeginDocument{\gdef\bodyhook{BODYHOOK}}
\end{document}
\undefinedTrailingAfterEndDocument
";
  let in_sub_pre = r"\documentclass[../main.tex]{subfiles}
\begin{document}
\end{document}
";
  let nested_pre = r"\documentclass[../main.tex]{subfiles}
\begin{document}
\gdef\nestedglobal{NESTEDGLOBAL}
";
  let dc_only = r"\documentclass[../main.tex]{subfiles}
";
  let body_sub = r"\documentclass[../main.tex]{subfiles}
\begin{document}
Body: \xcmd/\bodyglobal/\nestedglobal.
\end{document}
";
  let (log, xml) = convert_files_with(
    main_tex,
    &[
      ("sections/pre_sub.tex", pre_sub),
      ("sections/in_sub_pre.tex", in_sub_pre),
      ("sections/nested_pre.tex", nested_pre),
      ("sections/dc_only.tex", dc_only),
      ("sections/body_sub.tex", body_sub),
      (
        "sections/lxsfxp.sty",
        repro!("loader/subfile_group/sections/lxsfxp.sty"),
      ),
    ],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para xml:id="p1">
      <p xml:id="p1.1">Main: XCMDTEXT, BODYGLOBAL, NESTEDGLOBAL, AFTER, HOOKOK, BODYHOOK, beg=1, end=0. Local: NO. Leak: NO.</p>
      <p xml:id="p1.2">Body: XCMDTEXT/BODYGLOBAL/NESTEDGLOBAL.</p>
    </para>"#,
  );
}

/// A preamble `\subfile` must not invoke user/package-wrapped `\document` or `\enddocument` macros
/// (even when the subfile has no `\documentclass` or only `\enddocument` is wrapped), and the
/// wrappers must still fire once on the real main document (OD #1594).
#[test]
fn preamble_subfile_ignores_wrapped_document_and_enddocument() {
  let main_tex = r"\documentclass{article}
\usepackage{subfiles}
\let\origdoc\document
\def\document{BEGWRAP\origdoc}
\let\origenddoc\enddocument
\def\enddocument{ENDWRAP\origenddoc}
\subfile{sections/pre_wrap}
\subfile{sections/pre_wrap_nodc}
\begin{document}
Main: \wcmd/\wnodc.
\end{document}
";
  let pre_wrap = r"\documentclass[../main.tex]{subfiles}
\begin{document}
\gdef\wcmd{WRAPPEDOK}
\end{document}
";
  let pre_wrap_nodc = r"\begin{document}
\gdef\wnodc{NODCOK}
\end{document}
";
  let (log, xml) = convert_files_with(
    main_tex,
    &[
      ("sections/pre_wrap.tex", pre_wrap),
      ("sections/pre_wrap_nodc.tex", pre_wrap_nodc),
    ],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para xml:id="p1">
      <p xml:id="p1.1">BEGWRAP</p>
      <p xml:id="p1.2">Main: WRAPPEDOK/NODCOK.
ENDWRAP</p>
    </para>"#,
  );
}
