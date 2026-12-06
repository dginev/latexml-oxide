//! Red/green guards for batch QA47A (BM Q3.3, "fire the kernel's hooks wherever LaTeX fires them"): `\begin{document}`
//! runs the kernel's `\@kernel@before@begindocument` / `\@kernel@after@begindocument` (latex.ltx:9511, :9513), so the
//! generic `cmd/<name>/<hook>` hooks patch TeX macros as pdflatex does, and a command LaTeXML binds takes the hook
//! with one counted Warning (an Info for a class's or package's own) instead of a false Error. A table of its own: no
//! hooks table exists yet, nor the shared Error-boundary table on this base. Each row's
//! oracle (pdflatex `!` count and text, Perl's) is in its repro header; the RED shapes stay catalog repros
//! (`command_hook_on_an_optional_argument_command_red`, `command_hook_on_a_tex_primitive_red`,
//! `command_hook_on_makecaption_caption_repeat_without_options_red`).
//! QA47B adds the kernel hooks LaTeX runs where LaTeXML's bindings stand in for its macros: `env/document/end` and the
//! late `enddocument/*` hooks, `env/verbatim/begin|end`, `label`, `\include`'s file hooks (RED catalog:
//! `enddocument_info_hook_red`, `label_hook_sets_the_reference_text_red`; QA47RA turned `currenvline_is_never_set_red`
//! and `environment_begin_hook_reads_its_environment_red` green, `perfect_kernel_batchqa47ra`). HOOKINIT: lthooks'
//! document mode from the first `\begin{document}` on (`\ShowHook`'s `\showstream`: `perfect_kernel_batchqa47rb`).
//! QAB2: the file hooks at every `\input` and ahead of `\AtEndOfPackage`, `env/abstract/begin|end`, `selectfont` (RED
//! catalog: `selectfont_hook_on_emph_red`).
//! QAB2b: the abstract's begin hook ahead of its name, its end hook once, a family register's font value (RED catalog:
//! `abstract_begin_hook_size_under_the_class_small_red`, `amsart_abstract_begin_hook_text_before_the_title_red`).
//! CURCTR: the `label` hook reads the `\@currentcounter` `\refstepcounter` sets (RED catalog:
//! `label_hook_currentcounter_stepped_after_the_body_red`).
use latexml::util::test::{
  RequirementTable, Requirements, assert_element, check_table, convert_with, current_test_name,
};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// One repro: its source, its exact (errors, warnings), whole diagnostic lines it prints, lines it must not print, and
/// whole elements `(tag, attributes, element)`.
struct Row {
  name:     &'static str,
  tex:      &'static str,
  counts:   (usize, usize),
  messages: &'static [&'static str],
  absent:   &'static [&'static str],
  elements: &'static [(&'static str, &'static str, &'static str)],
}

const ROWS: &[Row] = &[
  // A user macro and a kept kernel macro (`\refstepcounter`) take their hooks: before, after, both (red: "[]").
  Row {
    name:     "generic_command_hooks_run",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/generic_command_hooks_run.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[("p", "xml:id=\"p1.1\"", r#"<p xml:id="p1.1">X¡1¿[bar].</p>"#)],
  },
  // Every kind of TeX macro the kernel patches: robust, `\NewDocumentCommand` (its prefixes read under
  // `\escapechar` `/`), delimited, kept kernel macros, and a hook added in the body inside a group (red: "[]").
  Row {
    name:     "command_hooks_on_tex_macros",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hooks_on_tex_macros.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[
      (
        "p",
        "xml:id=\"p1.1\"",
        r#"<p xml:id="p1.1">Re Xf Dg <text font="typewriter" xml:id="p1.1.1">T</text> [rxdDt].</p>"#,
      ),
      (
        "p",
        "xml:id=\"A1.p1.1\"",
        r#"<p xml:id="A1.p1.1">[rxdDtp].</p>"#,
      ),
    ],
  },
  // The safe side of the Error boundary: pdflatex 0 `!`; a constructor, two locked macros, a macro reading
  // LaTeXML's argument types and a Rust-bodied one take no patch, one Warning each, the text kept (red: a false
  // Error on `\emph` once the kernel list ran; the lost "Before." uncounted before).
  Row {
    name:     "command_hook_on_a_binding_is_counted",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hook_on_a_binding_is_counted.tex"
    ),
    counts:   (0, 5),
    messages: &[
      r"Warning:hook:cmd/emph/before LaTeXML's binding of \emph takes no generic hook; its code does not run",
      r"Warning:hook:cmd/section/before LaTeXML's binding of \section takes no generic hook; its code does not run",
      r"Warning:hook:cmd/footnote/before LaTeXML's binding of \footnote takes no generic hook; its code does not run",
      r"Warning:hook:cmd/item/before LaTeXML's binding of \item takes no generic hook; its code does not run",
      r"Warning:hook:cmd/arabic/before LaTeXML's binding of \arabic takes no generic hook; its code does not run",
    ],
    absent:   &[],
    elements: &[
      (
        "p",
        "xml:id=\"S1.p1.1\"",
        r#"<p xml:id="S1.p1.1">A<note mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>N</note> <emph font="italic" xml:id="S1.p1.1.1">b</emph> c 1.</p>"#,
      ),
      (
        "p",
        "xml:id=\"S1.I1.i1.p1.1\"",
        r#"<p xml:id="S1.I1.i1.p1.1">Text.</p>"#,
      ),
    ],
  },
  // Who owns the code on a bound command's hook sets the severity: the document's (top level, its own label,
  // `\AddToHookNext`, the body, a `\newtheorem` command's hook, named without "LaTeXML's binding of") a Warning; a
  // package's alone an Info, as its redefinition of a locked command (red on QA47A r1: the package's a Warning, each
  // message repeating its hook name; on r2's first build `\AddToHookNext`'s an Info).
  Row {
    name:     "command_hook_owner_sets_its_severity",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hook_owner_sets_its_severity.tex"
    ),
    counts:   (0, 5),
    messages: &[
      r"Info:hook:cmd/section/before LaTeXML's binding of \section takes no generic hook; its code does not run",
      r"Warning:hook:cmd/emph/before LaTeXML's binding of \emph takes no generic hook; its code does not run",
      r"Warning:hook:cmd/arabic/before LaTeXML's binding of \arabic takes no generic hook; its code does not run",
      r"Warning:hook:cmd/item/before LaTeXML's binding of \item takes no generic hook; its code does not run",
      r"Warning:hook:cmd/thm/before \thm takes no generic hook; its code does not run",
      r"Warning:hook:cmd/footnote/before LaTeXML's binding of \footnote takes no generic hook; its code does not run",
    ],
    absent:   &[],
    elements: &[
      (
        "p",
        "xml:id=\"S1.p1.1\"",
        r#"<p xml:id="S1.p1.1">A<note mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>N</note> <emph font="italic" xml:id="S1.p1.1.1">b</emph> c 1.</p>"#,
      ),
      (
        "p",
        "xml:id=\"Thmthm1.p1.1\"",
        r#"<p xml:id="Thmthm1.p1.1"><text font="italic" xml:id="Thmthm1.p1.1.1">T.</text></p>"#,
      ),
    ],
  },
  // The Error side: a hook on a register (no command to patch) is the kernel's Error, as pdflatex's two `!` (Perl 0);
  // the text kept (red on QA47Abase: 0 errors, the hooks never applied; revQA47A S1).
  Row {
    name:     "command_hook_on_a_register_errs",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hook_on_a_register_errs.tex"
    ),
    counts:   (2, 0),
    messages: &[
      r"Error:errmessage:\errmessage LaTeX hooks Error: Generic hooks cannot be added to '\mylen'.",
      r"Error:errmessage:\errmessage LaTeX hooks Error: Generic hooks cannot be added to '\mycnt'.",
    ],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      r#"<p xml:id="p1.1">Text 0.0pt.</p>"#,
    )],
  },
  // caption.sty:270 lets `\@makecaption` to caption's, so a hook on it patches under babel-spanish's active `>` (red on
  // int163a: the kernel's body kept, 1 Error; 2401.04032's asmeconf.cls:598-604). CAP1.
  Row {
    name:     "command_hook_on_makecaption_under_caption",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hook_on_makecaption_under_caption.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[
      (
        "text",
        "xml:id=\"p1.1.1\"",
        r#"<text font="typewriter" xml:id="p1.1.1">\long macro:#1#2-&gt;\UseHookWithArguments {cmd/@makecaption/before}{2}{#1}{#2}\lx@caption@ORI@makecaption {#1}{#2}</text>"#,
      ),
      (
        "caption",
        "class=\"ltx_centering\"",
        r#"<caption class="ltx_centering"><tag close=": ">Figura 1</tag>Una figura.</caption>"#,
      ),
    ],
  },
  // The other route: caption's full load after its kernel alone (floatrow's caption3, then subcaption) lets it then,
  // `\lx@caption@full@load` (red on int163a: 1 Error). CAP1.
  Row {
    name:     "command_hook_on_makecaption_caption_after_caption3",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hook_on_makecaption_caption_after_caption3.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "caption",
      "class=\"ltx_centering\"",
      r#"<caption class="ltx_centering"><tag close=": ">Figura 1</tag>Una figura.</caption>"#,
    )],
  },
  // The Error side, as pdflatex's one `!`: the kernel's `\@makecaption` without caption, and with caption's kernel alone
  // (caption3 lets nothing; the binding's `\lx@caption@kernel@only` branch). CAP1.
  Row {
    name:     "command_hook_on_makecaption_kernel_errs",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hook_on_makecaption_kernel_errs.tex"
    ),
    counts:   (1, 0),
    messages: &[
      r"Error:errmessage:\errmessage LaTeX hooks Error: Generic hooks cannot be added to '\@makecaption'.",
    ],
    absent:   &[],
    elements: &[(
      "caption",
      "class=\"ltx_centering\"",
      r#"<caption class="ltx_centering"><tag close=": ">Figura 1</tag>Una figura.</caption>"#,
    )],
  },
  Row {
    name:     "command_hook_on_makecaption_caption3_alone_errs",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hook_on_makecaption_caption3_alone_errs.tex"
    ),
    counts:   (1, 0),
    messages: &[
      r"Error:errmessage:\errmessage LaTeX hooks Error: Generic hooks cannot be added to '\@makecaption'.",
    ],
    absent:   &[],
    elements: &[(
      "caption",
      "class=\"ltx_centering\"",
      r#"<caption class="ltx_centering"><tag close=": ">Figura 1</tag>Una figura.</caption>"#,
    )],
  },
  // `\document`'s other kernel hooks are one-time: code added to them in the body runs at once (a stale RED repro,
  // GREEN since int160a; QA46).
  Row {
    name:     "atbegindocument_in_the_body_runs_now",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/atbegindocument_in_the_body_runs_now.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      r#"<p xml:id="p1.1">A LateZ B EndZ C OtherZ</p>"#,
    )],
  },
  // `\meaning`'s prefixes print in `\escapechar`, as its body's names do (red: "\protected\long macro:…").
  Row {
    name:     "meaning_prefixes_follow_escapechar",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/meaning_prefixes_follow_escapechar.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "text",
      "xml:id=\"p1.1.1\"",
      r#"<text font="typewriter" xml:id="p1.1.1">/protected/long macro:#1-&gt;/relax #1|macro:-&gt;/relax </text>"#,
    )],
  },
  // A label naming a package the document only queried is the document's code: `\@ifpackagelater` leaves its `\ver@`
  // `\relax`, no load (`state::file_loaded`; red on int167a: `Info:hook:cmd/emph/before`, 2 warnings). F14.
  Row {
    name:     "command_hook_a_queried_package_label_is_the_documents",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hook_a_queried_package_label_is_the_documents.tex"
    ),
    counts:   (0, 3),
    messages: &[
      r"Warning:hook:cmd/emph/before LaTeXML's binding of \emph takes no generic hook; its code does not run",
      r"Warning:hook:cmd/arabic/before LaTeXML's binding of \arabic takes no generic hook; its code does not run",
      r"Warning:hook:cmd/footnote/before LaTeXML's binding of \footnote takes no generic hook; its code does not run",
    ],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      r#"<p xml:id="p1.1">A <emph font="italic" xml:id="p1.1.1">b</emph> 0<note mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>N</note>.</p>"#,
    )],
  },
  // A hook added from `begindocument/end` patches before its code is stored: each store decided by its owner at
  // lthooks' store step, a package's an Info, the document's (after a package's too) a Warning, on any TeX Live (red on
  // KOMA1's base: 3 warnings; KOMA-Script 3.49 scrartcl.cls:3306-3313 +1 Warning on every KOMA document).
  Row {
    name:     "command_hook_added_at_begindocument_end",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hook_added_at_begindocument_end.tex"
    ),
    counts:   (0, 2),
    messages: &[
      r"Info:hook:cmd/@startsection/before LaTeXML's binding of \@startsection takes no generic hook; its code does not run",
      r"Warning:hook:cmd/footnote/before LaTeXML's binding of \footnote takes no generic hook; its code does not run",
      r"Warning:hook:cmd/emph/before LaTeXML's binding of \emph takes no generic hook; its code does not run",
      r"Info:hook:cmd/footnote/before LaTeXML's binding of \footnote takes no generic hook; its code does not run",
    ],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"S1.p1.1\"",
      r#"<p xml:id="S1.p1.1">A<note mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>N</note> <emph font="italic" xml:id="S1.p1.1.1">b</emph> c.</p>"#,
    )],
  },
  // Code stored into a hook whose patch was already declined (the hook usable, no second patch, latex.ltx:5458-5466):
  // the document's body `\AddToHook` and `\AddToHookNext` a Warning each, the package's an Info (red on KOMA1: the
  // document's "Y" lost with only the package's Info; revKOMA1 p1).
  Row {
    name:     "command_hook_stored_after_its_patch",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hook_stored_after_its_patch.tex"
    ),
    counts:   (0, 2),
    messages: &[
      r"Info:hook:cmd/footnote/before LaTeXML's binding of \footnote takes no generic hook; its code does not run",
      r"Warning:hook:cmd/footnote/before LaTeXML's binding of \footnote takes no generic hook; its code does not run",
    ],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      r#"<p xml:id="p1.1">A<note mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>N</note> c.</p>"#,
    )],
  },
  // A package's hook first added in the body: the patch comes before the store, the label read at the store, an Info
  // (QAHK; red on KOMA1: a Warning; projlib-author.sty's `cmd/@author/…`).
  Row {
    name:     "command_hook_a_package_adds_in_the_body",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/command_hook_a_package_adds_in_the_body.tex"
    ),
    counts:   (0, 0),
    messages: &[
      r"Info:hook:cmd/emph/before LaTeXML's binding of \emph takes no generic hook; its code does not run",
    ],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      r#"<p xml:id="p1.1">A <emph font="italic" xml:id="p1.1.1">b</emph>.</p>"#,
    )],
  },
  // QA47B: `\end{document}` runs `env/document/end` before `\enddocument`, its text printed; the late hooks run for
  // their side effects only (red: "[DE]" lost, 0 warnings).
  Row {
    name:     "enddocument_hooks_run",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/enddocument_hooks_run.tex"
    ),
    counts:   (0, 3),
    messages: &[
      "Warning:latex:(qab) Package qab Warning: afterlastpage    ",
      "Warning:latex:(qab) Package qab Warning: afteraux    ",
      "Warning:latex:(qab) Package qab Warning: end    ",
    ],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      "<p xml:id=\"p1.1\">Text.\n[DE][AED]</p>",
    )],
  },
  // QA47B: etoolbox's and atveryend's commands onto those hooks, their own bindings (red: "[BCD]" lost, 0 warnings).
  Row {
    name:     "enddocument_hook_commands_run",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/enddocument_hook_commands_run.tex"
    ),
    counts:   (0, 4),
    messages: &[
      "Warning:latex:(qab) Package qab Warning: AfterLastShipout    ",
      "Warning:latex:(qab) Package qab Warning: AtVeryEndDocument    ",
      "Warning:latex:(qab) Package qab Warning: AtVeryVeryEnd    ",
      "Warning:latex:(qab) Package qab Warning: AfterEndDocument    ",
    ],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      "<p xml:id=\"p1.1\">Text.\n[BCD]</p>",
    )],
  },
  // QA47B: the verbatim constructor fires `env/verbatim[*]/begin|end`; etoolbox's code runs once (red: "[tt].").
  Row {
    name:     "verbatim_env_hooks_run",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/verbatim_env_hooks_run.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[("p", "xml:id=\"p1.3\"", r#"<p xml:id="p1.3">[bteBE].</p>"#)],
  },
  // QAB1c: the verbatim hooks read `\@currenvir` as `verbatim`/`verbatim*` (revQAB1 p/vb.tex; red: "[[quote]+quote+…").
  Row {
    name:     "verbatim_begin_hook_reads_its_environment",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/verbatim_begin_hook_reads_its_environment.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.2\"",
      r#"<p xml:id="p1.2">[[verbatim]+verbatim+(verbatim)[verbatim*]].</p>"#,
    )],
  },
  // QA47B: `\label`'s hook prints in place, its definitions local (red: "Text. OUT.", "Cap.").
  Row {
    name:     "label_hook_runs",
    tex:      include_str!("../../../tools/perfect_kernel/repros/macro-state/label_hook_runs.tex"),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[
      (
        "p",
        "xml:id=\"p1.1\"",
        r#"<p xml:id="p1.1">Text.[L:a] OUT.</p>"#,
      ),
      (
        "caption",
        "",
        r#"<caption><tag close=": ">Figure 1</tag>Cap.[L:fig:a]</caption>"#,
      ),
    ],
  },
  // QAB1b: a label hook that prints nothing leaves no box: 2501.00173's `\label{…}` + `\ ` before a list opens no paragraph
  // (red on QAB1: an empty `<p><text font="italic"></text></p>` before the itemize).
  Row {
    name:     "label_hook_opens_no_paragraph",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/label_hook_opens_no_paragraph.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "para",
      "xml:id=\"Thmremark1.p1\"",
      r#"<para xml:id="Thmremark1.p1"><itemize xml:id="S0.I1"><item xml:id="S0.I1.i1"><tags><tag>•</tag>
<tag role="typerefnum">1st item</tag></tags><para xml:id="S0.I1.i1.p1">
<p xml:id="S0.I1.i1.p1.1"><text font="italic" xml:id="S0.I1.i1.p1.1.1">a</text></p></para></item></itemize></para>"#,
    )],
  },
  // QAB1b: cleveref's binding does not register the kernel's first aid for the raw cleveref.sty (DG 2026-11-14), so the
  // `label` hook holds none of it; the document's own label code still runs (red on QAB1: "[code]").
  Row {
    name:     "cleveref_firstaid_not_registered",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/cleveref_firstaid_not_registered.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"S1.p1.1\"",
      r#"<p xml:id="S1.p1.1">[mine][L:s:a] See <ref labelref="LABEL:s:a" show="creftype~creflabel"/>.</p>"#,
    )],
  },
  // QAB1c: no first-aid chunk, nothing removed: lthooks' "Cannot remove chunk" (a pre-2023-06 kernel; red: that line).
  Row {
    name:     "cleveref_firstaid_absent_removes_nothing",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/cleveref_firstaid_absent_removes_nothing.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &["LaTeX hooks Warning: Cannot remove chunk"],
    elements: &[(
      "p",
      "xml:id=\"S1.p1.1\"",
      r#"<p xml:id="S1.p1.1">See <ref labelref="LABEL:s:a" show="creftype~creflabel"/>.</p>"#,
    )],
  },
  // CURCTR: `\refstepcounter` sets `\@currentcounter`, which the `label` hook reads (unbtex-example; red: "/0." each, 25
  // errors `You can't use } after \the`).
  Row {
    name:     "label_hook_reads_currentcounter",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/label_hook_reads_currentcounter.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[
      (
        "p",
        "xml:id=\"S1.p1.1\"",
        r#"<p xml:id="S1.p1.1">Section: section/1.</p>"#,
      ),
      (
        "p",
        "xml:id=\"S1.p1.2\"",
        r#"<p xml:id="S1.p1.2">Item: enumi/2.</p>"#,
      ),
      (
        "p",
        "xml:id=\"S1.p1.3\"",
        r#"<p xml:id="S1.p1.3">Equation: equation/1.</p>"#,
      ),
      (
        "p",
        "xml:id=\"S1.p1.4\"",
        r#"<p xml:id="S1.p1.4">Eqnarray: equation/2.</p>"#,
      ),
      (
        "p",
        "xml:id=\"S1.p2.1\"",
        r#"<p xml:id="S1.p2.1">Lemma: thm/1.</p>"#,
      ),
      (
        "p",
        "xml:id=\"S1.p3.1\"",
        "<p xml:id=\"S1.p3.1\">Figure: figure/1.\n\nGroup: section/1.</p>",
      ),
    ],
  },
  // QA47B: `\include`'s hooks around the file, and the excluded ones (red: "Text.\nChapter text.\nMore.").
  Row {
    name:     "include_hooks_run",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/include_hooks_run.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      "<p xml:id=\"p1.1\">Text.\n[EX][OX]\n[IB][ICB]Chapter text.\n[ICE][IE][ICA][IA]\nMore.</p>",
    )],
  },
  // HOOKINIT: the first `\begin{document}` runs `\@expl@@@initialize@all@@`, so a body `\UseHook` expands to its code
  // (red: "macro:-&gt;\hook_use:n {myhook}").
  Row {
    name:     "use_hook_expands_in_the_body",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/use_hook_expands_in_the_body.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      "<p xml:id=\"p1.1\">A[<text font=\"typewriter\" xml:id=\"p1.1.1\">macro:-&gt;XYZ</text>] [K] [B(late)]\n[<text \
       font=\"typewriter\" xml:id=\"p1.1.2\">macro:-&gt;KB(late)</text>]</p>",
    )],
  },
  // HOOKINIT: in lthooks' document mode a body add rebuilds its hook at once (`\__hook_update_hook_code:n`), a path the
  // preamble mode never ran (green on the base, whose `\UseHook` rebuilt at each use).
  Row {
    name:     "hook_code_added_in_the_body_runs",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/hook_code_added_in_the_body_runs.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      "<p xml:id=\"p1.1\">(begin)FxG\n\n(begin)(next)FyG\n(begin)FzG\nE\n\nN\n\n[BA]\n\n(now)\n[]</p>",
    )],
  },
  // HOOKINIT: a second `\begin{document}` (a renewed `\document`) does not initialize again on an lthooks whose
  // `\__hook_post_initialization_defs:` never ends as `\prg_do_nothing:` (pre-2023; red: "B2H").
  Row {
    name:     "hooks_initialize_once_on_an_older_lthooks",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/hooks_initialize_once_on_an_older_lthooks.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[("p", "xml:id=\"p1.1\"", "<p xml:id=\"p1.1\">A1H\n\nB1H</p>")],
  }, // QAB2: `file/<name>/before|after` are plain `\UseHook`s at every `\input` (red: "[fb]IN [fa][FA]IN [FA]
  // [fb2](add)IN [FA]").
  Row {
    name:     "file_hooks_run_at_every_input",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/file_hooks_run_at_every_input.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      "<p xml:id=\"p1.1\">[fb]IN\n[fa][FA][fb]IN\n[fa][FA]\n(add)[fb][fb2]IN\n[fa][FA]</p>",
    )],
  },
  // QAB2: a package load's file hooks end before its `\AtEndOfPackage` code (red: "…(in)[eop][fa][FA][pa][PA]").
  Row {
    name:     "file_hooks_order_around_a_package",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/file_hooks_order_around_a_package.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      "<p xml:id=\"p1.1\">[PB][pb][FB][fb](in)[fa][FA][eop][pa][PA]</p>",
    )],
  },
  // REGCDE: the document's first textcomp load runs its hooks though the format carries textcomp (biblatex-sbl; red on
  // MAIN882: 2 errors, undefined `\afterok` and `\fileb`, "loaded: yes/yes").
  Row {
    name:     "afterpackage_of_the_formats_textcomp",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/loader/afterpackage_of_the_formats_textcomp.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      "<p xml:id=\"p1.1\">after: OK; hook: HOOK; file: FB; loaded: no/yes; ½</p>",
    )],
  },
  // REGCDE3: a document's load after the format's runs textcomp.sty's options only, never the symbols again (revREGCDE2
  // E; red on aef337b2747: "A ½ °.").
  Row {
    name:     "textcomp_after_the_format_keeps_the_documents_symbols",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/loader/textcomp_after_the_format_keeps_the_documents_symbols.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[("p", "xml:id=\"p1.1\"", "<p xml:id=\"p1.1\">A HALF DEG.</p>")],
  },
  // QAB2: the kernel abstract, a binding macro, runs `env/abstract/begin|end` in its group (red: "Abstract text.").
  Row {
    name:     "abstract_env_hooks_run",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/abstract_env_hooks_run.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[
      (
        "p",
        "xml:id=\"abstract1.1\"",
        "<p xml:id=\"abstract1.1\">[bg]<text font=\"italic\" xml:id=\"abstract1.1.1\">Abstract text.\n[en]</text></p>",
      ),
      (
        "p",
        "xml:id=\"p2.1\"",
        "<p xml:id=\"p2.1\">[af]\nAfter.</p>",
      ),
    ],
  },
  // QAB2: `\selectfont` runs the `selectfont` hook (red: 1 `Error:undefined:\lastseries`, "(next)" lost).
  Row {
    name:     "selectfont_hook_runs",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/selectfont_hook_runs.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      "<p xml:id=\"p1.1\">A <text font=\"bold\" xml:id=\"p1.1.1\">B [bx] </text>C [m]\n<text font=\"bold\" \
       xml:id=\"p1.1.2\">D <text font=\"italic\" xml:id=\"p1.1.2.1\">(next)E </text>F</text></p>",
    )],
  },
  // QAB2b: a constructor abstract (the titlepage's) runs `env/abstract/end` once, from its constructor (red: "[en][en]").
  Row {
    name:     "abstract_end_hook_once_in_a_constructor_abstract",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/abstract_end_hook_once_in_a_constructor_abstract.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "abstract",
      "xml:id=\"abstract1\"",
      "<abstract inlist=\"toc\" xml:id=\"abstract1\"><p xml:id=\"abstract1.1\">Abstract text.\n[en]</p></abstract>",
    )],
  },
  // QAB2b: `env/abstract/begin` runs before the abstract's name is read (red: name="Abstract").
  Row {
    name:     "abstract_begin_hook_runs_before_the_name",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/macro-state/abstract_begin_hook_runs_before_the_name.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "abstract",
      "xml:id=\"abstract1\"",
      "<abstract inlist=\"toc\" name=\"Summary\" xml:id=\"abstract1\"><p xml:id=\"abstract1.1\">Abstract text.</p></abstract>",
    )],
  },
  // QAB2b: a family register's value is a family's font, tex.web §577 (red: "A1 [fontname not available] B2 …").
  Row {
    name:     "font_family_register_takes_a_family_font",
    tex:      include_str!(
      "../../../tools/perfect_kernel/repros/fonts-nfss/font_family_register_takes_a_family_font.tex"
    ),
    counts:   (0, 0),
    messages: &[],
    absent:   &[],
    elements: &[(
      "p",
      "xml:id=\"p1.1\"",
      "<p xml:id=\"p1.1\"><Math mode=\"inline\" tex=\"0\" text=\"0\" xml:id=\"p1.m1\"><XMath xml:id=\"p1.m1.1\"><XMTok \
       meaning=\"0\" role=\"NUMBER\">0</XMTok></XMath></Math> A[cmmi10] B[cmsy7] C[cmmi10] DE</p>",
    )],
  },
];

/// Every row converted once, in-process: exact counts, the whole diagnostic lines, the whole elements.
/// The rows' `requires` (Perl's per-test table): babel-spanish is texlive-lang-spanish's.
const REQUIRES: &RequirementTable = &[(
  "command_hook_on_makecaption_under_caption",
  Requirements::packages(&["spanish.ldf"]),
)];

#[test]
fn batchqa47a_command_hook_rows() {
  for row in ROWS {
    if !check_table(&current_test_name(), row.name, Some(REQUIRES)) {
      continue;
    }
    let (log, xml) = convert_with(row.tex, Some("ar5iv.sty"));
    let name = row.name;
    assert_eq!(error_count(&log), row.counts.0, "{name}: errors\n{log}");
    assert_eq!(warning_count(&log), row.counts.1, "{name}: warnings\n{log}");
    for message in row.messages {
      assert!(
        log.lines().any(|l| l == *message),
        "{name}: no line {message:?}\n{log}"
      );
    }
    for line in row.absent {
      assert!(
        !log.lines().any(|l| l.starts_with(line)),
        "{name}: a line {line:?}\n{log}"
      );
    }
    for (tag, attrs, element) in row.elements {
      assert_element(&xml, tag, &[attrs], element);
    }
  }
}

/// REGCDE: under the LuaTeX profile ctex's selectfont chunk (ctex-engine-luatex.def:1220, labelled by the package or
/// class that reads the .def) reads LuaTeX-ja's font tables at :1226's `\selectfont`; latexml.sty's shim voids it (red
/// on MAIN882: 1 error each, undefined `\LTJY3/song/m/n/10`; TL manuals inkpaper-en, caspervector-ay, codebox-doc-en).
#[test]
fn batchqa47a_ctex_luatex_selectfont_chunk_voided() {
  const ROWS: &[(&str, &str)] = &[
    (
      "ctex_selectfont_hook_voided",
      include_str!(
        "../../../tools/perfect_kernel/repros/luatex-profile/ctex_selectfont_hook_voided.tex"
      ),
    ),
    (
      "ctex_selectfont_hook_voided_package",
      include_str!(
        "../../../tools/perfect_kernel/repros/luatex-profile/ctex_selectfont_hook_voided_package.tex"
      ),
    ),
  ];
  const REQUIRES: &RequirementTable = &[
    (
      "ctex_selectfont_hook_voided",
      Requirements::packages(&["ctexart.cls", "luatexja.sty"]),
    ),
    (
      "ctex_selectfont_hook_voided_package",
      Requirements::packages(&["ctex.sty", "luatexja.sty"]),
    ),
  ];
  for (name, tex) in ROWS {
    if !check_table(&current_test_name(), name, Some(REQUIRES)) {
      continue;
    }
    let (log, xml) = convert_with(tex, Some("[rawstyles,rawclasses,luatex]latexml.sty"));
    assert_eq!(error_count(&log), 0, "{name}: errors\n{log}");
    assert_eq!(warning_count(&log), 0, "{name}: warnings\n{log}");
    assert_element(&xml, "p", &[], "<p>中文 text.</p>");
  }
}
