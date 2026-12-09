# expansion-primitives — NOTES (Wave 15, Checkpoint 1)

Binary: /home/deyan/data/pk_bin/latexml_oxide.b54r  | preload [rawstyles,rawclasses]latexml.sty
Residue: /home/deyan/data/pk_agents/w14/first_errors.tsv

## Scope decision
Core e-TeX/pdfTeX expansion primitives are HEALTHY (probe_primitives.tex, GREEN):
\numexpr \dimexpr \ifcsname \ifincsname \detokenize \unexpanded \pdfstrcmp
\currentgrouplevel \lastnodetype all evaluate correctly. No Rust-only primitive
DIVERGENCE found. The only undefined in that probe is \pdf@strcmp (pdftexcmds
package wrapper, not a primitive). => primitive-divergence hunt = DEAD END.

## Ranked (a)+(b) candidates that belong to this topic

R1  \pdfoutline  tools/tools-overview (1 err)  — pdfTeX primitive. SHARED. ROOT-CAUSED, has fix. LOW.
R2  \GenericError/\ifpdf  scanpages/scanpages-doc (1) — engine-identity. SHARED. Risk HIGH (policy).
R3  \GenericError  numspell/numspell (12) — xstring \fullexpandarg/\StrChar leading-space. Needs isolation; borders string-mouth.
    \GenericError  tidyres/tidyres-doc (1) — "Not in outer par mode" => boxes-groups topic, NOT mine.

## Report-only (never fix here)
\csstring        abntexto (11), abntexto-uece (2)  — PARKED engine-detection probe. lualatex oracle.
\epTeXinputencoding gckanbun/whole-vert (413), gckanbun/kanshi (395), kksymbols (392) — PARKED e-pTeX. Japanese.
\digitalasset    aastex/aastex701-sample (1) — aastex701.cls:13638 class internal (owner: sectioning-frontmatter).

## Not-mine primitives (hand to owner topic)
\luatexattributedef  bxcoloremoji-ja(100)/bxjscls(61)/bxcjkjatype(44x2)/bxjaprnind(44)/kanbun(39) — LuaTeX primitive (luatexja); owner luatex-profile.
\newXeTeXintercharclass  hang/sample(37), hang/hang(17) — XeTeX primitive (polyglossia); owner luatex-profile/babel.
\pdfmeta_xmp_xmlns_new:nn  zugferd x2 (4 each) — l3pdf/expl3 namespace, NOT a primitive; owner expl3.

## Root cause R1 — \pdfoutline  [repro: pdfoutline_tools-overview.tex, RED]
Mechanism: pdfTeX primitive `\pdfoutline <attr spec> <action spec> [count N] <general text>`
writes a PDF bookmark, zero typeset output. Undefined in the Rust engine.
Perl: pdfTeX.pool.ltxml:179-180 only COMMENTS `\pdfoutline`/`\pdfdest` (never DefPrimitive).
Rust mirrors that comment verbatim at latexml_engine/src/pdftex.rs:385-386 — so absent in both.
CLASSIFICATION: SHARED (Perl errors identically; both leave the arg spec as body junk).
pdflatex oracle = 0 errors. Surpass approved.
Extra symptom: a bare noop is NOT enough — repro shows `attr`/`user` leaked as body text,
so the fix MUST consume the outline spec.
FIX: latexml_engine/src/pdftex.rs, LoadDefinitions! block at line 385. Add a
DefParameterType!(OutlineSpecification, reader => …) mirroring OpenAnnotSpecification
(same file L412) that discards: optional `attr <GeneralText>`; an action spec
(`user <GeneralText>` | `goto` … `num/name/file/page` + optional GeneralText);
optional `count <Number>`; then the final `<GeneralText>` title. Then
`def_primitive_noop("\\pdfoutline OutlineSpecification")?;`. (Same one-liner also
covers `\pdfdest` if a witness appears; leave commented for now — no residue doc.)
GUARD: pdfoutline_tools-overview repro → 0 errors AND output contains "Body text."
and does NOT contain the literal "attr" or "user".
RISK: LOW.  CORPUS GAIN: 1 doc (tools-overview) to clean-first-error.

## Root cause R2 — scanpages \ifpdf  [repro: ifpdf_scanpages.tex, RED]
Mechanism: scanpages.sty:22-23 `\ifpdf\else \@latex@error{Must be processed with pdf[la]tex!}\@eha`.
`\ifpdf` (ifpdf → iftex) is FALSE in both engines. Perl: iftex.sty.ltxml:27
`DefConditional('\ifpdf')` (default false) and ifpdf.sty.ltxml:19 `\newif\ifpdf\pdffalse`.
CLASSIFICATION: SHARED (Perl fails identically). pdflatex oracle = 0 (real pdfTeX PDF mode).
This is an engine-IDENTITY policy: flipping \ifpdf true would flip \ifPDFTeX-consistent
DVI/PDF branches everywhere (\pdfliteral etc.). RISK HIGH — do NOT flip globally.
Deferred; owner = engine-identity policy decision, not a local fix.

## Root cause R3 — numspell \StrChar/\fullexpandarg  [repro: strchar_numspell.tex = narrowing probe]
Mechanism: numspell-magyar.sty:380 `\fullexpandarg \StrChar{\thenumspell}{1}[\numspell@firstletter]`.
Error "There is not ' ' in uppercase!" => firstletter = SPACE, systematically (all 12 numbers),
so `\thenumspell` gains a LEADING SPACE under Rust that pdflatex does not have.
strchar_numspell.tex proves the SIMPLE path (`\def\thenumspell{egy}`) is CLEAN in Rust
(first=[e] rest=[gy]) — so the bug is in the compound spelling chain
(numspell@num@spell@hu / \g@addto@macro accumulation / \fullexpandarg full-expansion of
`\'{a}`-accented fragments), NOT in bare \StrChar.
xstring has NO Perl or Rust binding (loads raw both sides) => if Perl converts clean, this is
RUST-ONLY full-expansion machinery; needs same-host Perl run to confirm + deeper isolation
(babel+magyar chain). BORDERS string-mouth topic. Not fixed this checkpoint.
DEAD END: minimal `\def\thenumspell{egy}` does NOT reproduce.

## cycle_guard_repeated_file_input (65f)
The gullet cycle guard fingerprinted the Mouth's own tokens; 700 × `\color{black}` read as one argument past the 20M
activation floor, with the pushback empty, was "a window of 7/8 token(s) repeated 100+ times" (1009.1698). RUST-ONLY.
GREEN since 65f (OD #538): a Mouth token's fingerprint carries its source position. Guard
`perfect_kernel_batch65f::repeated_file_text_is_no_expansion_loop`.

## input_self_recursion_text_input_levels (65f round 2)
`\def\x{\input loopf }\x` with loopf.tex = `\x` nested file mouths without end and never returned to a digestion loop,
so only the process watchdog ended it (`Fatal:timeout:wallclock` at `--timeout`, ~0.75 MB of log a second). RUST-ONLY.
GREEN since 65f r2 (OD #538): a sixteenth file level is pdftex's "TeX capacity exceeded, sorry [text input levels=15]"
(`gullet::mark_everyeof_mouth`, `MAX_IN_OPEN`), and the gullet checks the deadline every 65,536 reads. Guard
`perfect_kernel_batch65f::self_input_stops_at_the_text_input_level_limit`.

## patchcmd_replacement_rescans_a_control_word (78p)
etoolbox.sty:1358-1374 patches the `\meaning` and `\detokenize`d texts, a control word always followed by a space, and
rescans; etoolbox_sty.rs spliced `untex` strings, so `\patchcmd{\x}{|}{\mid}` on `o|s` gave `\mids`. PERL-ORIGIN
(KNOWN_PERL_ERRORS #1091). GREEN since 78p: `etb_patch_text` writes the three texts as TeX does. Guard
`perfect_kernel_batch78p::patchcmd_replacement_rescans_a_control_word`.

## meaning_of_a_robust_kernel_binding (MEANINGPROTECT)
latex.ltx makes `\hat` (13474-13477 `\MakeRobust`), `\frac`, `\emph`, `\mbox` … robust macros, so `\meaning\hat` is
`macro:->\protect \hat  `; the kernel binding displaces only the wrapper (the dump keeps the inner `\hat␣`), and
`\meaning` printed its bare name (Perl TeX_Debugging.pool.ltxml:97-169 too), so amsmath v2.13's `#1>` scan ran away to
the next `\par` (1306.1933, 1510.03229, 0906.5255). PERL-ORIGIN (KNOWN_PERL_ERRORS #1388). GREEN: `tex_debugging.rs`
`robust_wrapper_text` prints the wrapper text where `\N␣` is defined and not `\relax` (OD #1221). Guard
`perfect_kernel_batchmeaningprotect::meaning_of_a_robust_kernel_binding_is_the_wrapper_text`. etoolbox's hooks, which
then saw a macro and `\expandonce`d the binding into a self-call, first make it TeX's macro `\protect \N␣`:
`package-bindings/etoolbox_hooks_a_robust_kernel_binding.tex`, guard
`perfect_kernel_batchmeaningprotect::etoolbox_hooks_a_robust_kernel_binding_as_tex`. The hooked body holds
`\N␣`, which reads back as `\N`, so `\patchcmd`/`\ifpatchable` refuse it as etoolbox's `\etb@ifscanable` does:
`package-bindings/etoolbox_patches_a_hooked_robust_binding.tex`, guard
`perfect_kernel_batchmeaningprotect::etoolbox_patches_a_hooked_robust_binding_as_tex`.

## ifcsname_fi_in_the_name_ends_it, ifcsname_name_ends_at_a_non_character (IFCSNAMEEND)
e-TeX's `\ifcsname` reads its name as `\csname` does (pdftex.web:38691-38696): the first non-character token that is
not `\endcsname` ends it ("Missing \endcsname inserted") and is read again. Ours read it with a quiet variant that
skipped such tokens, so the `\relax` TeX puts before a `\fi` in the name (tex.web:9898) was skipped and the `\fi` came
back forever (`Fatal:Timeout:Recursion`; 1912.08447, 2008.11631, 2406.19914 via agn_authors.sty). PERL-ORIGIN for the
Errors (KNOWN_PERL_ERRORS #1414), RUST-ONLY for the loop. GREEN: `\ifcsname` takes the `CSName` reader, `\unless`
reads its test while the frame parses (OD #1260); guard rows in both files, `ifcsname_well_formed_names.tex` the
no-regression rows. Outside it: an implicit character (`\let\sp=a`) is still taken as its character (the reader's
documented substitution), where TeX ends the name.

## csname_noexpand_ends_the_name, unless_reads_its_test_inside_the_test, expl3_c_names_end_at_a_non_character
(IFCSNAMEEND round 1)
A `\noexpand`ed control sequence ends a `\csname`/`\ifcsname` name and is read again plain (tex.web §358, §372-373):
`\csname a\noexpand\foo b\endcsname` typesets "[TFb]", as pdflatex; an undefined one is "Missing \endcsname" and its
re-read the undefined report. `\unless` over `\ifnum`/`\ifdim` with a `\fi` in the test, and expl3's `c` names
(`\cs_if_exist:cTF`, `\use:c`) holding a `\relax`, read as pdflatex. RUST-ONLY. GREEN (OD #1260). The etoolbox
sibling is `package-bindings/etoolbox_csname_tests_of_odd_names.tex`.

## csname_noexpand_stub_second_use_red (CSNAMENOEXPUNDEF)
After its first use an undefined name is LaTeXML's error stub, so a later `\noexpand` leaves it plain: in a name it is
discarded silently, where TeX ends the name. RUST-ONLY. RED: marking the stub in `is_dont_expandable` fixes it but
moves l3fp's `\fp_to_tl:n{1 \undefinedzz 2}` from "0" to "nan" (pdflatex "12").

## isolated_argument_end_recursive_macro_red (ISOLATEDARGLOOP)
A self-recursive macro whose undelimited argument read meets an isolated argument's end gets an empty argument quietly
each round and loops (gullet.rs `note_missing_argument`, OD #304); pdflatex "Paragraph ended before \nm was complete"
and drops the call. SHARED (Perl 101 "Missing argument" + Fatal). RED.
