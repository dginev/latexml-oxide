## Rows

- FMCUTREADER (P1, RUST-ONLY) — the frontmatter emitter writes back a cut of a recursive or delimited reader whose
  call ends the field: the call's cover stops at its own position (gullet.rs `field_cover_of`), so the name item
  (emit.rs `block_names`) and the declaration span (`declaration_cuts`) hold `\nm neff` without its `\empty`; the
  reader reads past the item's `}` (Fatal, then ISOLATEDARGLOOP) or reads the wrong name silently ("Patrizio Neffn").
  Witnesses 1912.08447, 2008.11631, 2406.19914 (agn_authors.sty `\knownauthors`); repros
  `sectioning-frontmatter/frontmatter_cut_recursive_reader_red.tex`, `frontmatter_cut_delimited_reader_red.tex`
  (pdflatex 0 `!`, "Patrizio Neff"). Fix plan in RC_AGNAUTHORS_2026-12-06 §A.
- ISOLATEDARGLOOP (P2, SHARED) — a self-recursive macro reading past an isolated argument's end
  (`A \footnote{\nm neff} B` with `\def\nm#1{\ifx#1\empty …\else\expandafter\nm\fi}`) gets an empty argument every
  round and loops to `Fatal:Timeout:Recursion`; Perl 101 Errors + Fatal; pdflatex 1 `!` ("Paragraph ended before \nm
  was complete"), the call dropped (tex.web §395-396). OD #304's repeat-miss rule covers only the end of all input.
  Repro `expansion-primitives/isolated_argument_end_recursive_macro_red.tex`; witnesses as FMCUTREADER.
- L3FPAMPWORD (P3, RUST-ONLY) — in a TL 2025 tabular cell, `x\FT{\one\amp + 1}` (`\let\amp=&`, `\FT` =
  `[\fp_to_tl:n{#1}]`, repro `expl3/l3fp_tab_mark_siblings.tex` with its row swapped): pdflatex 17 `!` (the `\amp`
  read at `align_state` 0 ends the cell, tex.web §342, and is gone), "x[ +1@Γ]"; ours 4 Errors, "x[nan]": the raw run
  reads `\amp` on into l3fp's word name (`\__fp_parse_word:Nw`), whose `\ifcsname` now errs on it (it was skipped
  quietly: 3 Errors). Guard `perfect_kernel_batchp2::a_tab_mark_that_ends_a_cell_is_the_macros` pins 4.
- CSNAMENOEXPUNDEF (P3, RUST-ONLY) — after `[\undefinedzz]`, `\csname a\noexpand\undefinedzz\endcsname` discards
  the stub silently (pdflatex "Missing \endcsname" + "Undefined control sequence" + "Extra \endcsname" per use) and
  `\ifx\noexpand\undefinedzz\undefinedzz` is true (pdflatex false): the error stub is a defined non-expandable
  constructor, which `\noexpand` leaves plain. Repro `expansion-primitives/csname_noexpand_stub_second_use_red.tex`
  (pdflatex 7 `!`, ours 1 Error). Marking the stub in `state.rs` `is_dont_expandable` fixes the repro but moves l3fp's
  `\fp_to_tl:n{1 \undefinedzz 2}` from "0" to "nan" (pdflatex "12": TeX drops the undefined token, LaTeXML keeps it
  as its stub); options: mark the stub and accept the l3fp move, mark it only inside a name read, or leave it.
- MATCHABANDONTOKEN (P3, SHARED) — a macro call whose leading delimiter is not next is abandoned in TeX with every
  token it read for the call, matched delimiter tokens included (tex.web §397-398, no `back_input`); ours puts them
  back as Perl's `readMatch` does (Gullet.pm:604, :619; gullet.rs `read_match`). `\def\z\foo{Z}`,
  `[\z\undefv] [\z]`: pdflatex 2 `!`, "[] ["; ours 3 Errors, "[\undefv] []"; Perl, which expands the macro too,
  "[Z\undefv] [Z]". `\def\z ab{Z}`, `[\z ac]`: pdflatex "[]"; ours "[ac]"; Perl "[Zac]". OD #295. Repros
  `expansion-primitives/macro_mismatch_consumes_the_token_red.tex`, `…_consumes_the_matched_delimiter_red.tex`,
  `expl3/use_c_name_with_noexpand_mismatch_consumes_the_token_red.tex`. Synthetic, no corpus witness.
- PGFKEYSNATIVENOEXP (P3, RUST-ONLY) — the native pgfkeys key names (pgfkeys_code_tex.rs `key_text(&Expand!(…))`)
  are not read by `\csname`'s reader, so `\pgfkeys{/u/k\noexpand\foo/.initial=W}` keeps `\foo` in the key and W is
  never found, silently: ours 0 Errors, "[V] [] [] []"; pdflatex 1 `!`, "[V] [W] [] [W]", as ours with
  `LATEXML_PGFKEYS_NATIVE=0` and Perl. Repro `tikz-pgf/pgfkeys_native_noexpand_in_a_key_name_red.tex`. Synthetic.

## Notes

- IFCSNAMELETCHAR — `\let\sp=a [\ifcsname\sp\endcsname T\else F\fi]`: pdflatex 1 `!`, "[F]"; ours 0, "[T]" (the
  reader's documented char substitution); Perl 1 Error, "[F]".
- UNLESSNUMSEV — `[\unless\ifnum 1=\fi 2 Y]`: pdflatex 1 `!` ("Missing number"), "[2 Y]"; ours "[2 Y]" (was "[Y]")
  with the missing number a Warning, not an Error; Perl 0 Errors, "[Y]".
- CURRENTOPTIONKEPT — after `\usepackage[english]{babel}`, `\meaning\CurrentOption` in the body: ours
  `macro:->english`, pdflatex `macro:->` (latex.ltx:18595 empties it). Pre-existing.

## Closes

- IFCSNAMEEND: `\ifcsname` ends its name at the first non-character token as e-TeX does, `\unless` reads its test
  inside the test (OD #1260, KPE #1414); guard rows `expansion-primitives/ifcsname_fi_in_the_name_ends_it.tex`,
  `ifcsname_name_ends_at_a_non_character.tex`, `ifcsname_well_formed_names.tex`, `csname_noexpand_ends_the_name.tex`,
  `unless_reads_its_test_inside_the_test.tex`, `expl3_c_names_end_at_a_non_character.tex`,
  `package-bindings/etoolbox_csname_tests_of_odd_names.tex`; the error classes:
  `perfect_kernel_batchifcsnameend::a_noexpanded_undefined_cs_ends_the_name_as_missing_endcsname`.
