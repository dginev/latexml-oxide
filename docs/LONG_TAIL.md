# The arXiv long tail (v0.8.2 and later)

**What this is (DG 2026-11-23).** Work specific to the long tail of arXiv articles: every task here affects fewer than
200 arXiv articles (of ~2.8M) by its own evidence — a census count, a short witness list — or is synthetic-only (a
minimal repro, no corpus witness). It is out of scope for v0.8.0 and v0.8.1, whose work is
[`SYNC_STATUS.md`](SYNC_STATUS.md) row R ([`GOAL_v_0_8_1.md`](GOAL_v_0_8_1.md)).

Rules:

1. **Same format as row R:** one `  - ID — task; weight` bullet per task (weight: easy 1, medium 3, hard 5),
   continuation lines indented four spaces; an id is stable across both lists.
2. **What belongs here:** a task whose reach is shown under 200 articles, or which is synthetic-only. User-reported
   issues, tooling/CI/performance items and tasks with no reach evidence stay in row R until measured. A task whose
   reach turns out to be 200 or more (a census, a new witness cluster) moves back to row R with the evidence.
3. **New long-tail findings arrive as row fragments** ([`rows/unreleased/`](rows/unreleased/), SYNC_STATUS rule 3)
   under the admission bar of SYNC_STATUS rule 8; writers never edit this file.
4. **Closing:** a closed task is deleted; the pull request that closed it is its record.
5. **Parked work:** branch `pk/REGTAILD` (amsthm's `[\relax]` parent counter, sidecap's `SCfigure` running the
   class's `\figure`, mathtools' robust paired delimiters; REGTAIL papers 2208.14960, 2309.00854, 2409.18804,
   1510.03282, 1511.05217, 2006.04669, 2202.13838, 2408.12455) landed on main via PR #1044 `99fc7b7092d` (2026-11-28,
   reviewed, two review fix items folded in) — REGTAIL itself is back in row R; its record: origin
   `pk/REGTAILD` at `b0f34364ecb` (on `int/towards_v0_8_1` `35a85b96669`), gates green (8786 tests), A/B 502 papers:
   E 7031 → 5071, 11 changed, 0 worse; OD #1156 and KPE #1328 reserved; guards `perfect_kernel_batchregtaild::*`.

**The long-tail list** (counts are computed by `kit/rowcount.py` outside the repository and never kept here (DG 2026-12-04)):

  - ODR1 — OD #973's pgfmath residuals (moved from OD by the 2026-11-14 rationalization): string operands, units after array primaries, grouping, out-of-bounds indexing (repro `graphics-tikz/pgfmath_string_and_units_in_arithmetic_red`; every case's pgf-vs-ours values: OPEN_ROWS ODR1); 3
  - ODR2 — OD #976's tabularray `preto`/`appto` unwarned losses (inline expl key, the inner key's two-argument form, empty `preto`/`appto`, the `\SetTblrInner` order; repros `alignment-bindings/tblr_inline_expl_command_in_a_key_red`, `tblr_preto_in_a_two_argument_cell_key_red`; detail OPEN_ROWS ODR2); 1
  - ODR3 — OD #1019's mark-led names: REDs `article_mark_led_unanswered_trailing_mark_uncounted_red` and the two siblings; 1
  - ODR4 — OD #982: a top-level `\institute` after the author block is not cleared (revDEL3b R1, RED); 1
  - ODR5 — KPE #1267 (formerly OD #327) box sizes, K18 step 2: `\raisebox`'s `[height][depth]` with `\height` a 0pt stub, `\resizebox{1em}` 10.00002pt vs pdflatex 10.00081pt, makecell/diagbox string sizes (RED repro `boxes-groups/raisebox_optionals_measure_the_box`; detail OPEN_ROWS ODR5); 3
  - REGC — regression C (DG 2026-11-15, ruling (b)): GREEN since REGCDE r2 — at `\begin{document}` every `\@preamblecmds` command except Perl's 7 loaders is `\@notprerr` (latex.ltx:9521-9522; `loader/preamble_only_command_is_notprerr.tex`, OD #226). Left: two synthetic REDs, catalogue only by the pragmatic bar — `loader/loader_is_not_notprerr_red.tex` (the ruling's own cost: scrlttr2's `\ifx\RequirePackage\@notprerr` in the body) and `loader/declaremathoperator_is_preamble_only_red.tex` (amsopn's `\@onlypreamble\DeclareMathOperator`); 1
  - SR5 — SR5 (QA60 site 8): registers set only at \maketitle lose their notes uncounted (RED net_title_note_on_the_authors_set_at_maketitle_is_lost_red); 3
  - MATHR — The math silent-diagnostic RED row; 1
  - MTARGDELIM — (MTARG reviews, synthetic, no arXiv witness) residual shapes of an argument-taking class `\@maketitle`
    (OD #265), each losing title-page text that only an Info `frontmatter:class_text` counts, where the ruling wants a
    Warning: (a) a delimited `\@maketitle` (`\def\@maketitle#1.{…}`) whose replayed `\maketitle` is dropped for an
    error gets no deposit (repro `sectioning-frontmatter/maketitle_delimited_argument_class_keeps_its_text_red.tex`);
    (b) a class `\maketitle` that calls `\@maketitle` only when `\@title` is set replays on emptied fields, typesets
    nothing and is kept, so no deposit runs (fix: decide from the speculative run on the real fields,
    `note_title_page_print`, whether it called `\@maketitle`); (c) an `\@latex@error` inside `\@maketitle` on an empty
    title errs again in the fallback. Also: a second `\maketitle` prints nothing where pdflatex repeats the title page,
    and `\lx@saved@maketitle` stays defined after `\maketitle` (harmless). rc2 kept (a)-(c)'s text with the open-group
    Warning; 3
  - TBLR — tabularray first-token, \g__tblr_table_count_int, tblr-only \hline REDs; 1
  - QA11AR — QA11A's residuals (PR #872; QA11A, revQA11A): `\pgfmathsetlength{+…}`'s quick path `\unskip`s the space typeset before the call in pgf, ours and Perl keep it (RED `graphics-tikz/pgfmath_setlength_quick_path_unskips_red`); the same path skips spaces before putting back its leftover tokens, pgf the other way round, output identical (pgfmath_code_tex.rs:2783); `\pgfmathpostparse` not ported (the raw parse calls it before returning); a pgfmath primitive inside an `\edef` (`\edef\x{\pgfmathparse{1+2}}`) raises no Error where pdflatex errs and stops (Undefined + Incomplete `\iffalse`; base 1 E; RED `graphics-tikz/pgfmath_parse_in_edef_errs_red`; reach ≈ 0); 1
  - QA76AR — QA76A's review residuals (PR #871; revQA76A): apacite `\citeA`/`\citeNP`/`\citeyearNP`/`\shortcite*` defined in every citation mode where apacite.sty defines them in classic only (:258-584) — RED in QA76Ab; svmult v5.12 `\keywords{A \and B}` after `\maketitle`: pdflatex 19 `!` (kernel tabular `\and`), ours 0 E — RED; unchecked: svproc/webofc/wileymsp keyword `\and`, natbibemu mode; 1
  - QA90R — QA90's residuals (#867): latex.ltx's token preamble-only macros (`\makeindex`, `\makeglossary`, `\DeclareTextCommandDefault`, …) stay silent in the body (`loader/makeindex_in_the_body_red.tex`; the loader runs latex.ltx's filename-stack macros in the body; reach ~0), as do body token macros listed in `\@preamblecmds` (`\makeindex`, a document's `\@onlypreamble\myonly`: `loader/document_onlypreamble_macro_in_the_body_red.tex`); the walk's recovery (Perl's: Error, then run) is wrong for commands whose setting later commands read — `\includeonly` in the body drops `\include{cb}` where pdflatex ignores it and prints both (`loader/includeonly_in_the_body_red/`): (a) defer, (b) a small list of commands that only report the Error; 1
  - QA91R — QA91's and DEPN's residuals (#859): the wrap reads the title and author marks, one answer per block, so a class printing its own title store, or the title and the authors apart, is placed wrong (`sectioning-frontmatter/text_before_maketitle_where_a_class_prints_its_own_title_store_red`, `…_where_title_and_authors_print_apart_red`); `\date{Spring 2024}` printed twice in the deposit ("Spring 2024A=0", gullet.rs:2670 `unread(value)`); a float between the paragraphs before `\maketitle` splits them; `\maketitle` inside `{titlepage}` leaves the cover text after the title (base too); stray `*1`, `]`, `,` more visible at the top (QAB4b); 3
  - QA17 — `\iffontchar`/`\fontchar*` read `<font>` as a plain Token (etex.rs:620, :253; tex.web §577): `\textfont1 "80` typesets `”80`, `\nullfont` answers Y; the NFSS current font has no file, so the answer is always TRUE, and the identifier's file ignores the encoding (tex_fonts.rs:858; latex.ltx `\get@external@font`:12538 gives `ecrm1000`) — fix: a `FontToken` + `\nullfont` = empty (EASY) together with the identifier's file from `\get@external@font` in `pickup_font` (MED), since the first alone makes T1 wrong; limit: the font-package family stays CM (sect13.rs:907); RED `fonts-nfss/qa17_iffontchar_red.tex` (synthetic; pdflatex `[a:N][b:N][c:N][d:Y][e:cmbxti10]`); reach 0 author uses in 35,942 papers (12 bundled package copies); 3
  - QA58R — #858's residuals (QA24, QA58, QA64; QAB57): `\parbox[t][3cm]{4cm}{…}` and `minipage[t][2cm]` lose their height in the XML, Perl too (`block-model/parbox_and_minipage_height_dropped_red`); a framed box holding a `\section` draws its frame as an empty box above it (`block-model/framed_box_section_frame_collapses_red`; main too); a shipped `\usepackage{mydefs}` that defines `\email` still loses to OmniBus's guess; a document's hook definition refused under OmniBus (`singletons/omnibus_document_hook_definition_refused_red`); a latexml option in the document after `--preload=ar5iv.sty` (`backend-persona/latexml_option_after_ar5iv_preload_red`); 1
  - IEREG — IEEEtran `\IEEEauthorrefmark{1}\the\toks` / `\csname annmail\endcsname` address line: 1 Error, an invented e-mail "0", the address lost, counted (the token e-mail line reader; `ieeetran_authorblocka_register_address_line_red`; P6f); 1
  - BLET — beamer `\let\sep\and` inside the `\institute` list: 1 Error, a raw `\sep` left in the text, base and P6f2 alike (`beamer_institute_let_of_and_inside_the_list_red`; P6f2); 1
  - BAND — beamer's `\and` that pdflatex prints as a line break inside parentheses becomes the word "and", counted by its Warning (`\institute{\inst{1}Univ A (North \and South) …}`; revP6f p1); 1
  - ORCR — acmart `\orcid` between two `\author` calls ends P6e2's run of names, the shared block's first e-mail on the last name (`acmart_orcid_between_shared_names_email_on_last_red`; revP6e2 finding 1; no corpus witness); 1
  - ACOE — the content check's false "placed more often than printed" Warning for an address printed under two own calls (`acmart_own_email_call_stays_whatever_it_spells` pins W=1 on int168a, int169a, P6e2): a RED catalog repro; 1
  - MARKTXT — a mark's text kept in a name: PoS's first name (`pos_leading_mark_kept_in_the_first_name_red`), an unanswered trailing mark uncounted (`article_mark_led_unanswered_trailing_mark_uncounted_red`), nosuchclass "1 Ann Able", `$^1$Ann \and $^1$Bob`, an unanswered mark moved after its name (CL170 R2); 3
  - ISO — an unrequested isotope line loses its mark (`article_unrequested_isotope_line_loses_its_mark_red`; MLN1); 1
  - ROW1 — a mark-led second names row of one name read as an affiliation, a silent partial loss (`article_mark_led_second_row_of_one_name_read_as_affiliation_red`; revMLN1 2); 1
  - PTPM — ptptex `\author` marks after a comma consumed, uncounted (CL170 R1; probe `scratch_CL170/probes/ptp_a.tex`); 1
  - UNWE — D2's unwrapped e-mail command never runs its other effects (`raw_class_store_email_command_effects_lost_red`; revP23e 3); 1
  - XYZC — `\author{Ann\inst{1}, Bob\inst{2} \and the XYZ Collaboration}`: the institutes' e-mails on a nameless creator (`aa_comma_names_and_collaboration_emails_on_the_block_red`; revP23b 3); 1
  - LLCM — llncs's comma-parted marked list: the e-mail line the block's (`llncs_comma_parted_marked_list_email_line_is_the_blocks_red`; P23b); 3
  - SVMH — svjour3: a macro holding names and the separator, the e-mail line the block's (`svjour3_marked_list_macro_holding_names_and_separator_red`; P23b); 1
  - RAWL — a raw class's in-place `\email` label repeated per contact / its prose (`raw_class_in_place_email_label_under_numbered_institute_red`; revP23c S1); 1
  - AACM — aa `Bob\inst{2}$^{,}$\inst{1}` keeps the comma in the name (revP23c l4); 1
  - LLGL — llncs `\institute` legend line glued into the last institute (revP23c l5); 1
  - AFNR — two identical `\affiliation{…\footnote{…}}` write two pubnotes, no Warning (`aastex6_footnote_in_repeated_affiliation_doubled_red`; AAS1); 1
  - AAGR — AAS1's guard: a repeated affiliation content that must NOT be reused (`\stepcounter`/`\footnotemark`, A A B A) (revAAS1 NIT); 1
  - GTXT — GeneralText/XGeneralText arguments revert without braces (`\mark{x}` → `\mark xb`; Perl `\mark{x}`; RED `reversion/mark_general_text_reverts_without_braces_red`); 1
  - PGU — pgfmath unit conversion in scaled points (`2bp` 2.0075 vs 2.00749), pdfTeX's `px`/`nd`/`nc` and `mu` units (RED `pgfmath_units_as_tex_reads_them_red`); `08+1` octal (RED `pgfmath_octal_bad_digit_red`); 3
  - PGCNT — a count register then a dimension (`2\myc\mydim`: pdflatex 15.0; RED `pgfmath_count_then_dimension_drops_the_dimension_red`) (revPGR1); 1
  - QAHK — a `cmd/` hook's owner read from its label: a package's body hook a Warning, a document's hook labelled with a loaded package an Info (REDs `command_hook_a_package_adds_in_the_body_red`, `command_hook_a_document_label_names_a_package_red`; one fix: record `\@currname` when the code is stored) (revQA47Ab); 1
  - GPAR — group-paragraph geometry REDs: `\leavevmode{ \par}x` (P1), `\noindent{ }\par` (P2), a group's `\strut`/`\vspace`/leader or a blank piece after `\small` (P3, PE2), a glue-only formula (PE1), a forced break's last line (PE3) (RG1c, revRG1c); 3
  - PBXL — a marked list printed entirely inside one `\parbox` is one entry (`cut_list` splits at the top level only; RED `ieee_marked_list_inside_one_parbox_is_one_entry_red`) (revP4c S1); 1
  - CALCR — calc's `read_term` does not skip `\relax` before `*`/`/`: a stray "2+1" printed (`\setcounter{a}{\value{b}\relax*2+1}`; revGA1e S2); 1
  - FNMK — footnote marks: `[\relax 2]`/`[\value{nosuch}2]` read as digits, a braces-only tail silent (`footnotemark_relax_then_digits_reads_digits_red`), a blank `[]` (`footnotemark_blank_is_tex_zero_red`), `\ifnum` with a missing number (`ifnum_missing_number_inserts_equals_red`) (GA1f, revGA1f); 1
  - P4FR — P4f's residuals: llncs `\inst` names + `$^n$` institute, beamer, unmarked names + marked institute (REDs `llncs_inst_names_marked_institute_marks_hidden_red`, `beamer_marked_institute_marks_hidden_red`, `llncs_unmarked_names_marked_institute_marks_lost_red`) (P4f); 1
  - MHAF — REVTeX: an `\affiliation` whose marked lines a document macro holds (`\affiliation{\Insts}`) is one nameless creator, where the inline twin reads the lines under their names (`revtex_macro_held_affiliation_lines_nameless_red`; CST2); 1
  - CSNL — a mark macro built by `\csname…\endcsname` in a name (`A.~Smith\csname mA\endcsname`): 2 Errors on REVTeX, 1 on IEEEtran ("\let should not appear between \csname and \endcsname") and the marks lost; pdflatex 0 (`revtex_ieeetran_csname_built_mark_macro_errs_red`; revCST2); 1
  - TYST — a typed `*` beside `\,` / `\ ` in a name is read as a mark by the rehearsal the `\,` triggers (nameless creator), where the gate reads typed characters as text; option (a): the rehearsal reads them as text too (`revtex_typed_star_beside_thin_or_control_space_nameless_red`; CST2b); 1
  - IEFL — IEEEtran: `\IEEEauthorblockN{A. Smith*, B. Jones}` over `$^1$`/`$^2$` lines gives A line 1 only, where the PDF prints one block under both names (`ieeetran_typed_star_name_takes_first_line_only_red`; CST2b); 1
  - P4DEC — a macro of font declarations (`\newcommand\affilfont{\small\itshape}`) is carried to the first cut piece only (int165a carried it to all; restoring that brings back the printing-macro duplication, revP4b4a2 B1) (`llncs_institute_marks_macro_declarations_lead_not_carried_red`); `FONT_DECLARATIONS` repeats LAYOUT's head and LAYOUT lacks `\tt`/`\LARGE`/`\huge`/`\Huge`/`\normalcolor` (revP4b4f NIT); 1
  - P4IAL — IEEEtran's `\IEEEauthorblockA{\centering…}` first cut piece keeps the alignment (`ieeetran_authorblocka_centering_marks_first_entry_keeps_alignment_red`); 1
  - P4SET — the lead scan stops at `\setlength{…}{…}`, a later `\footnotesize` reaching no piece (`llncs_institute_setlength_lead_stops_carried_declarations_red`); 1
  - P4OWN — a minipage's one marked line kept whole on a nameless creator (`llncs_institute_minipage_one_line_marks_owners_red`); 1
  - ACMDUP — acmart `\country{$^1$…}` with an entry no author requests: the requester of the one before it holds both, twice (`acmart_country_unrequested_entry_duplicates_red`; revP4b4f); 1
  - IEADR — short marked e-mails kept one affiliation of the first name (`ieeetran_authorblocka_marked_short_email_list_whole_on_first_red`; P4b4f); 1
  - LGADR — a grouped marked address line `\{$^{1}$ann, $^{2}$bob\}@x` cut apart (`llncs_institute_grouped_marked_addresses_cut_apart_red`, int165a too); 1
  - MBAL — every multibib list holds every cited entry, each numbered from [1] (`index-bib/multibib_lists_hold_every_entry_red`); 1
  - IEGN — a grade inside a note, biography or the body dropped, as Perl (`check_binding_macro_drops_inside_an_entry_red`); 1
  - IEGW — a grade in a plain list's `\IEEEauthorblockA` raises 2 false content-check Warnings (`ieee_membership_grade_in_a_plain_affiliation_call_red`); 1
  - IEGF — a font-wrapped name and grade print the grade inside the name and keep the contact (`ieee_membership_grade_inside_a_font_wrapped_name_red`); 1
  - PSFM — a graphic measured in `\settowidth` then printed is counted twice (`reversion/psfrag_measured_graphic_counted_twice_red`); 1
  - P5BA — a bracketed collaboration call or column with its own affiliation: the affiliation a nameless creator or the first author's (3 REDs, synthetic; the "for the" form pre-existing; revP5b); 1
  - P6BF — an inline "… and Bob Baker for the X Collaboration" remark: the emitter's plain-text fallback, 2 counted Warnings, content right (`author_names_inline_remark_markup_fallback_red`; P6b); 1
  - P5SV — svjour3's `queued_author_name_prints`/`queued_author_names_spelled` read the names by tokens (`svjour_institute_piece_naming_a_macro_held_author_red`; P5c); 1
  - OSAN — OSA classes: an author name by `\csname` lost as "_" with a false Error; a name macro with arguments loses its space (`osa_author_name_by_csname_is_lost_red`, `osa_author_name_macro_with_arguments_loses_its_space_red`; P5c); 1
  - UNCR — a wordless `\thanks` written as its own binding command (REVTeX's after `\author`) goes the contact route and is lost uncounted (`revtex_wordless_thanks_after_author_uncounted_red`; revUNC); 1
  - UNCD — a wordless note counted twice when two readers meet it (`author_wordless_notes_counted_twice_red`; revUNC); 1
  - LOGOX — `\thanks{Hello \LaTeX}`: a false "excess" content-check Warning, the rehearsal's note text missing the logo (`author_thanks_logo_false_excess_warning_red`); 1
  - TP3H — a raw class's title page reading > 8 M tokens per run: a store only the run decides lost on the walk's fallback (the `\thanks` label), only the budget Warning naming it (`title_page_over_the_read_budget_loses_a_store_label_red`; revTP3); 1
  - AMSV — amsart-derived classes: `\@setcopyright` unbound in our amsart, the class's store ("Course: MATH 410") lost, counted (`ams_class_maketitle_with_unbound_internal_loses_store_red`; TP3, BM probe `ams`); 1
  - AUTP — a document macro WITH parameters holding names stays by text, counted (the end of its arguments unknown when the call ends the field) (`article_author_macro_with_parameters_holding_names_red`; AUT1); 1
  - AUTL — a leading mark after a comma (`, $^{1}$Bob`) lost, counted (`omnibus_author_leading_mark_after_a_comma_is_lost_red`; AUT1); 1
  - FNTN — `\fontname\font` under NFSS prints the CM name (Perl the same, `cmr10`); author reach 0 of 2,027 census papers; needs `.fd` → TFM in `\selectfont` (ROW0A, typog-example); 3
  - GINS — `\lx@Gin@include`/`\lx@Gin@setfile` local where `\includegraphics` is global (since batch 70a; graphicx loaded in the body or a group loses the graphic, Perl keeps it); EASY: `scope => Global` on both (ROW0A; the repro `gin_body` is not in the tree). Measured on rc2 2026-11-23: graphicx `\RequirePackage`d inside a body group — pdflatex itself stops ("Can be used only in preamble", an undefined control sequence) and we raise the same two Errors; `\AtBeginDocument{\RequirePackage{graphicx}}` converts clean. So no well-formed document loses its graphic: v0.8.1, low priority; 1
  - CTOV — CT1ar's count calls a space-separated repeat glued: `$^a$Dept of Physics $^a$Univ X` over-counted "a", XML right (`ctlabel_space_separated_repeat_over_counted_red`; DG accepted the over-count); 1
  - CTIC — an isotope after a comma (`, $^{3}$He Lab`) cut as a second entry of label 3, its "3" lost uncounted (`ctlabel_isotope_after_a_comma_uncounted_red`; revCT1ar); 1
  - CTSF — `$1$St Floor`: a math number leading a line read as a mark, its "1" lost uncounted (CT1a's St Floor repro; CT1ar); 1
  - P28G — guard rows for P28m2's generic take-back outside IEEEtran (an svjour3/kernel `\author` replaced: the nameless creator and its note dropped) and the `\let` copy defined only after `\author` (revP28m2's l1 probe); 1
  - P28C — `\ifblind Anonymous Authors\else <blocks>\fi` (literal or in a macro): a nameless creator with the words as its affiliation, where the base named it (`ieeetran_author_blind_conditional{,_in_a_macro}_red`; revP28m S2); 1
  - TABUN — tabu's private `|` let is inherited by a tabular nested in a tabu cell: `|[1pt]` accepted where TeX errs "Illegal pream-token" (`tabu_vline_style_in_a_nested_tabular_red`; revTABU2 N1); 1
  - TABUE — a `\tabularnewline` inside a list in a plain tabular cell: the recovery from the unbalanced group drops the table and every word after it (8 E, only "Before." kept; pdflatex errs but prints all) (`row_end_inside_a_list_in_a_cell_red`; revTABU2 N2); 3
  - TABUC — `{thebibliography}` in a p-column cell: `<ltx:bibliography> isn't allowed in <ltx:block>`, the content kept; pdflatex 0 errors (`block-model/bibliography_in_a_table_cell_red`; TABU2c); 1
  - TABUF — `{center}`/`{flushleft}` in a tabu cell keep their line breaks where TeX ends the row (tabu's `\centering` ends with `\arraybackslash`; pdflatex 104 `!`), 0 E (`tabu_center_env_backslash_red`; TABU2); 1
  - IEEO — IEEEtran preprocessing residuals (P4cR2): a refmark inside a font switch (`ieee_nested_block_bold_refmark_spliced_red`), a mark after a box (`ieee_nested_block_mark_after_box_spliced_red`), marks after `\\[2pt]`/`\newline` (`ieee_nested_block_after_spaced_break_spliced_red`) (revP4cR2b); an inner block inside a group stays nested (`ieee_nested_affiliation_block_in_group_red`); the ordinal content-check false pair (`ieee_ordinal_floor_line_names_unnumbered`, 2 W); the Cut gives an unmatched address in an inline marked list to the last entry's author; two sibling blocks after one names block reach the last author only (revP4cR2 q14); a block inside the outer's `\thanks` read as an affiliation (q1); 1
  - F2 — Small RED repros (`\vadjust` scope; OPEN_ROWS' RED catalogue); 1
  - MEMW — memoir: `\after<ext>title` text before the TOC title (RED `memoir_after_list_title_text_precedes_the_title_red`), `\cft<ext>beforelisthook` text after the list (RED `memoir_list_before_hook_text_red`), the `\newlistof` wrap not idempotent (an old ob-toclof), the chapter-style case not carried into list titles (MEM1; `2026-11-13_brief_revMEM1.md`); 1
  - LEGAB — author-block legend lines (`\textsuperscript{$^*$ prose}`, Perl the same: RED `author_line_superscript_wrapped_legend_lost_red`, 2502.05252) and a mark item's symbol tail not split before label matching (REDs `author_list_mixed_mark_note_becomes_nameless_creator_red`, `authblk_author_mark_list_mixed_symbol_note_becomes_nameless_creator_red`; 2509.15733, 2606.27251); reach 1 of 35,942, DG 2026-11-13 post-merge by reach (`2026-11-13_LEG0_report.md`); 2
  - BRKC — a breakable tcolorbox inside a minipage or float is not broken by TeX, yet its overflow is a Warning (REDs `tcolorbox_breakable_box_in_minipage_overflow_red`, `tcolorbox_breakable_box_in_float_overflow_red`; revSBX1); 1
  - FORC — article `\and for correspondence: …` read as both authors' affiliation, 0 E (revSBX1 probe n3; CAU1 too); 1
  - GATHER — linenoaa's `{gather}` on amsmath internals (RED `amsmath_start_gather_internals_red`; no sandbox witness; SBX1); 1
  - WRAPN — user wrappers around marked affiliation lines (`\inst`/`\myaff` around `$^n$` lines, `\textsc{\textsuperscript…}` in `\thanks`, `{array}` marks): lost, duplicated or misordered, counted (pre-existing; probes scratch_revSBX2F/p/u4_inst, x3_authblk, v8_tsup, t7_array, x2_myaffsuf; revSBX2F); 2
  - TKAR — `takes_arguments` reads "hands on an optional argument" from the spelling (RED `thanks_mark_list_parameterless_macro_ending_in_bracket_red`); FWEND — `Field::whole`'s `\end` spelling → the frames (SBX2F); 1
  - GRPRD — a call reading across `\and` moves words into the next name (RED `article_author_declaration_reading_across_and_moves_words_red`); a call defining then printing its argument leaves a later macro undefined (RED `article_author_call_defining_then_printing_its_argument_red`); `field_position_encloses` compares positions only (NIT) (revGRP1, `2026-11-13_brief_revGRP1.md`); 2
  - APCOL — `\author{X Project \and Ann Smith, Group}` makes Ann an affiliation (RED `author_project_column_takes_the_next_column_as_affiliation_red`; plain words on the base too); `\author{Ann \and Bob, \TeX\ Users Group \and Cat}` one creator (LOGO1, revLOGO1); 1
  - IFGEO — #845 (the upstream sync to `0db6f47e`) left as upstream ships it: `ifgeo10` also sizes some non-ifsym glyphs (wasysym `\CIRCLE`, marvosym `\SquareSteel`) at 1em (KPE #1245; RED `fonts-nfss/ifgeo_fallback_sizes_non_ifsym_glyphs_red`; a 20-paper census changed no output); 1
  - DELC — `\delcode` holds 24 bits: the delcode table as an integer table (the dump's DELCODE_TABLE, tex_math.rs:2336's −1 reading) (`macro-state/delcode_holds_24_bits_red`; #829, W3RB). INTWIDTH #1 (Gemini 2026-11-25, CONFIRMED,
    Rust-only) adds shapes: a char > 255 aliases a lower slot, `-1` reads back as 65535, `\delimiter\number\delcode`
    prints Φ…Ψ; 1
  - XYOPT — `\xyoption{<feature>}` without `[all]` loses one space mid-paragraph through `load_tex_definitions`; Perl keeps both (pre-existing; #843); 1
  - MODCV — moderncv 2.x: our binding, like Perl's, predates it — `\name` and `\makecvtitle` raise Errors, `\cventry` drops two fields (`class-bindings/moderncv_name_style_makecvtitle_red`; #844); 3
  - ARRF — arrow heads (#838, OD #81): an uncomposed head pair or a `\let` alias of a head reads as a list (`arrowfill/arrowfill_uncomposed_pair_red`); mathtools' `\xLongleftarrow` undefined (`arrowfill/mathtools_xLongleftarrow_red`, pre-existing); 1
  - ARCR — colortbl and rules (#835, OD #1025): a `!{}` rule's own colour (`alignment-bindings/arrayrulecolor_bang_rule_own_colour_red`); the error boundary of colortbl's `\noalign` test (`arrayrulecolor_mid_cell_misplaced_noalign_red`, `arrayrulecolor_noalign_and_before_multicolumn_red`); `\hhline` colour codes; the kernel template reader drops a `|` directly before `!{…}` (Perl too; `tabular_bar_then_bang_rule_between_columns_red`); a math array's `\multicolumn` `tex=` loses the template (`math_array_multicolumn_tex_keeps_the_template_red`); 3
  - RAWREF — a `\label` after a step whose algorithm2e line was dropped or never built lands on `<document>`, where pdflatex prints the line number (synthetic, `scratch_RAWREF/p/p1,p5,p7.tex`); settled: `raw_refstep_objects` (document.rs:235, :7867-7869, :8010) is no dangling path (revI790A's suspicion) — the stored `Node` is libxml's cached wrapper, nulled by `free_subtree`, and `document.rs:7871` filters a null parent (an LD_PRELOAD quarantine shim over 48 algorithm2e papers: 351 listingline frees, 0 moves); 1
  - LOSTA — revLOSTF: `classify/title_code.rs:252` `reads_arguments` decides by syntax — `\let\address\textsuperscript` stays undefined in the rehearsal though it reads an argument (probe `scratch_revLOSTF/p3/astlet.tex`; rule: run a definition whose definee's MEANING reads arguments, `get_num_args() > 0`); symbol-only `\thanks` notes (`\thanks{$\star$}`, `\thanks{\dag}`) dropped by `note_key`'s `retain` (`emitter/plan.rs:45`; counted; apply `symbol_key` in the note arm; probe `p2/symnote.tex`); two rehearsals without `author_markup_begin` (`separators.rs:211` `read_argument`, `emitter/emit.rs:2787` `rehearsed_with_expansions`) — prefix or justify; the astlb repro's two residuals (notes on the last name; the notes' italic lost) lack a `_red.tex`, and its `holds` should pin the notes' owner; 3
  - AMSRO — amsppt's `\roster` (#868; AMSPPTb, revAMSPPT): an unbraced nested roster gives the outer `\item` back where amsppt.sty:744 makes it plain's (invented "(3)"; `amstex/amsppt_unbraced_nested_roster_outer_item_red.tex`; synthetic); a `\runinitem` first item loses its run-in layout (no word lost); the `\endroster` inside an unclosed `{…}` (math0309287) is fixed (#963, OD #1117, guard `perfect_kernel_batchregfixp::endroster_ends_the_roster_inside_a_group`); 3
  - LOADFR — loader frames (revQAB3b): a non-Fatal `Err` mid-load (`load_tex_definitions(...)?`, `hook?` in content.rs) skips `pop_load_frame`, then `load_class` falls back to OmniBus with the frame still pushed (suspected; a drop-guard or a single exit); a package loaded ONLY in a subfiles sub-preamble loses its begin-document setup (synthetic: `\usepackage{cleveref,glossaries}` + `\newacronym` there); 1
  - NOTRES — NOTCANCEL's residuals (revNOTCANCEL; no witness, pre-existing): `Document::insert_math_token` returns the parent (`document.rs:3046`) where Perl returns the new token (`Document.pm:673`) — a `\not` carrying an `xml:id` would hand it to the cancel `XMApp` (census the 3 callers that use the value first: `tbox.rs:253`, `document.rs:1728/:1734`, `math_common.rs:686`); `sideset_wrap` (`amsmath_sty.rs:3777-3784`, Perl `appendChild`) and `base_xmath.rs:1783` (its comment says "Move" but it calls `append_tree`) copy where Perl moves; Replace never frees the node it discards (WISDOM #79 — a future free must skip nodes the callback re-attached, `rewrite.rs:694`); math RED rows (parked): `\not\left(x\right)` unparsed (Perl `delimited-(̸)`), `\overset{\not}{…}` / `\mathop{\not}…` leave `／` unrewritten, `\not\xhookrightarrow` keeps `font="italic"`; 3
  - ACHEMSO-ORDER — a waiting author's held pieces (alternative affiliation, e-mail) come before an affiliation given after the next `\author`, where the PDF lists the affiliation first (`\author{A}\altaffiliation{P}\author{B}\affiliation{X}`, revACHEMSO q14); order only; 1
  - ACHEMSO-BODY — achemso's `\author`/`\email`/`\phone`/`\fax` are `\@onlypreamble` (:346, :521, :530, :539): in the body pdflatex errs and prints the text inline; the binding attaches them at once with no Error, a phone even without an e-mail (revACHEMSOb h3/h6); whether to raise TeX's Error is a policy call; 1
  - SHIPOUTNOTE — (HYPERPROV final review; synthetic shapes, no corpus witness — 2309.06611, 2403.15239, 2302.00362 and
    1612.04433 are right) the page-notice note of `ar5iv_sty.rs` `\lx@arxiv@shipout@note`: (a) material with a picture
    (a tikz node) is noted from `ink_text_printed`'s font-encoded strings, so `\url{…_…~…}`, `\_`, `\textbackslash`, math
    and fonts garble — take the text nodes' digested boxes and route on the digested result, not the source test; (b) a
    picture-mode `\put(20,-30){\makebox(0,0)[l]{…}}` still notes a positioned picture; (c) material registered in the
    preamble is digested there, so `\AtBeginShipoutFirst{\parbox{12cm}{Pre one\par Pre two}}` reads "Pre onePre two"
    with a false `frontmatter:unclaimed` Warning (base glues too; registered in the body it is right) — digest at
    registration only to test for text, emit the tokens; (d) a notice behind a macro of the paper's inside the hook's
    argument (`\AtBeginShipout{\mynotice}`) is not seen by the token scan. Post-release; 3
  - ROBUSTIFYERR — (CLUSTFIX3 review, OD #1092; synthetic, no corpus witness) etoolbox's `\robustify` is a no-op where
    TeX errs "not a macro" on a LaTeX `\mathchardef` that is a `DefMath` here (`\usepackage{etoolbox}\robustify{\alpha}`;
    `\infty`, `\sum`/`\int` without amsmath) and on e-TeX's/pdfTeX's own primitives (`\middle`): pdflatex 1 Error, base 1,
    now 0, output unchanged. Fix: add pdflatex's e-TeX/pdfTeX primitive names to `LATEX_PRIMITIVE_COMMANDS`
    (`etoolbox_sty.rs`, `\meaning`-checked), and keep the Error for a `DefMath` whose LaTeX meaning is `\mathchar"…`
    (fontmath.ltx), unless amsmath made it a macro. Post-release; 1
  - TITLESECRED — (TITLESEC reviews, OD #1143) titlesec's hold on `\section`…`\subparagraph` misses: `\titleclass` after a
    release does not take the command back (titlesec.sty:133-139); a release inside a group outlives it (the lock's
    `\lx@dropped@<sec>` is global); only a body naming `\@startsection` releases (`\renewcommand\section{\mysection}`, a
    `\let` restore and `\secdef` bodies do not; pre-existing); a hand-written redefinition copying the claimed body with
    tokens added still counts as titlesec's (needs provenance from the lock, not token containment); and sectsty under a
    class whose binding loads article (amsart, acmart, IEEEtran, mnras, revtex4-2, emulateapj, asmejour, subfiles)
    releases where pdflatex errs. RED repros in sectioning-frontmatter/ (`titlesec_*_red`, `sectsty_under_amsart_keeps_titlesec_red`); 3
  - HYPERFAMILY — (INTERIM397g, OD #588) one family member's first use defines its whole family (`\phantomsection` then
    `\providecommand\nameref` is skipped) — arXiv's hyperref build behaves the same; the `ar5iv_sty.rs` comment "what
    pdflatex without the package sees" overclaims for the family's other names. Doc fix. With the provided anchor layer
    (#923, F1ANCHORTEST), a runtime `\@ifundefined{Hy@raisedlink}` / `\ifdefined\hyper@anchor` takes the hyperref branch
    in a paper without hyperref (suftesi.cls:3021 then skips its `\let\texorpdfstring\@firstoftwo`;
    interfaces-hypbmsec.sty:79), as arXiv's hyperref build does; 0 arXiv papers use them; a package testing
    `\@ifundefined{hyper@anchor}` in a later `\AtBeginDocument` hook sees hyperref loaded (no witness); 1
  - AAS5-HYPERREF — (LOOPFIX review, OD #1100) under AASTeX 5.x aas_support leaves hyperref marked loaded (as Perl), so
    after `aastex_cls.rs` restores the kernel's `\refstepcounter` a document's own `\usepackage{hyperref}` does not
    re-install the dispatch, and cleveref's hyperref branch (cleveref.sty:2044-2054) sets no `\cref@currentlabel`:
    `\documentclass{aastex}` + algorithm/algpseudocode + cleveref, `\label` in an `algorithmic` line, `\cref` → 2
    Errors (`\cref@currentprefix` expands into itself; base 0, pdflatex 0). aastex + cleveref in 0 of 35,942 census papers.
    Fix: `unmark_loaded("hyperref.sty")` for AASTeX 5.x after aas_support (A/B AASTeX 5 papers: `\@ifpackageloaded`
    turns false). Post-release; 3
  - PHYS-PROTECT — (LOOPFIX review) `\svmqty` (physics_sty.rs:1714, physics.sty:108) is a `\DeclareDocumentCommand`
    still unprotected here; no loop found (`\edef\x{\svmqty{a}}` clean). Protect it with the others (`\trace`/`\Trace`
    are physics.sty:269-270 `\DeclareMathOperator`s, `\tr`/`\Tr` protected: OD #1263). Post-release; 1
  - PHYS-COTH — physics.sty:346 redefines `\coth` as its other hyperbolic functions; doing so here moves the
    complex/physics golden (TRIGFUNCTION). Also undefined: `\homework`, `\braces`, `\argopen`, `\argclose`
    (`\fbraces`, `\opbraces`, `\trigbraces`: PHYSOPBRACES, OD #1258). Post-release; 1
  - FMTOWNEDIT — (LTXOWN review, OD #1142) a paper's copy of a format-owned module that is not byte-identical is
    replaced even when the author edited it on purpose: TL's babel.sty plus `\gdef\mybabelextra{EXTRA}` gives an
    undefined `\mybabelextra` (pdflatex prints EXTRA); a private `xparse.sty` defining `\authorsnote` loses it (2 E).
    Loud (the `shipped_copy` Warning and the Errors), accepted by the ruling; 0 of 207 reach papers. Option: skip only a
    copy older than the tree's (its `\Provides…` date); 1
  - PHANTOMLEX (after PHANTOM; synthetic, no corpus witness) — a dual over an `XMWrap` beside an edge phantom is lexed
    by its whole text, phantom glyph included (`get_token_meaning`, latexml_math_parser/src/data.rs:347), so rules keyed
    on lexeme text fail where base parses: `$\mbox{$|\phantom{x}$} x \mbox{$|\phantom{x}$} = 1$` (base
    `absolute-value@(x) = 1`), `\mathopen{\langle\vphantom{X}} a, b \mathclose{\rangle\vphantom{X}}`,
    `\mathopen{[\vphantom{X}} a, b \mathclose{)\vphantom{X}}`, `\int f \mbox{$d\phantom{x}$}x` — kludged, content
    kept. Fix: lex a phantom dual as its item (as `item_beside_phantoms` does for an XMArg), covering OPEN/CLOSE
    pairing, VERTBAR, XDIFF, EXPECTATION. Also: `op_base_is_mo` descends a single-child `<mrow>` with no phantom (Perl
    never descends an mrow); `\mathop{\vphantom{X}\nabla} f` gains an `lspace` TeX does not set and
    `\mathop{\vphantom{X}f}` renders `<mi>f</mi>⁡` (base `<mo>`); guard row for repro line B
    (`\mbox{$\to\vphantom{X}$}`). Probes `/home/deyan/.claude/jobs/356a0c47/tmp/rv5/`; 3
  - PICKILLGLUE — (PICNEST review, OD #47) in a picture the explicit-space keep (`document.rs` `open_text`) decides by
    the previous sibling, where TeX decides by the next item: a drawing object kills the glue before it (latex.ltx
    `\@killglue` :16785-16805, pstricks.tex:1564 `\pst@killglue`). So `\put(0,40){word\line(1,0){10}\ more}` drops the
    space TeX keeps, and `\rput(1,1){\psline(0,0)(1,1)}\ \rput(2,1){…}` keeps one TeX kills, nesting the next object
    (depth +2 per item, as on the base). Fix: drawing objects remove a trailing whitespace-only text before they insert
    (`\@killglue` in the bindings or at insertion), and the keep goes back to "always text"; RED repros for both
    shapes. No corpus witness in ~2,700 pstricks/tikz papers; 3
  - PDFLASTOBJ — (PDFPRIM review) `\pdflastobj`, `\pdflastannot` and `\pdflastlink` are constant 0 (`pdftex.rs` ~:378):
    `\pdfobj`/`\pdfannot`/`\pdfstartlink` never advance them, so `\immediate\pdfobj{…}\pdfdest struct \pdflastobj\space
    name{d} fit` raises "struct identifier must be positive" where pdflatex is clean. Fix: advance them as `\pdfximage`
    advances `\pdflastximage` (:445). No witness (hypdestopt keeps its own counters); 1
  - FIXFONTTEX — (PDFPRIM review) a font identifier reached through an alias reverts in `tex=` under its target's NFSS
    name: `\DeclareFixedFont{\bigf}{OT1}{cmr}{bx}{n}{14pt}` then `$\bigf w$` gives `tex="\OT1/cmr/bx/n/14w"` (base
    `w`); any `\let` alias of `\the\font` the same. Fix: revert by the invoking token (`sect08.rs` ~:1022-1040). 0 of
    27 sampled `\DeclareFixedFont` papers show it in HTML; 3
  - TEXTFONTUNSET — (PDFPRIM) `read_font_ident` on an unset `\textfont<n>` returns the `\textfont` token where TeX
    uses the null font; 1
  - FONTNAMENFSS — (PDFPRIM, pre-existing) `\fontname` reports the NFSS shape, not the TFM: `\bfseries\itshape`
    gives `OT1/cmr/bx/it/10` (pdflatex `cmbxti10`), no `.fd` size substitution (`cmbx14`, pdflatex `cmbx12 at
    14.4pt`), no " at <size>" for a non-design size (`phvbc7t at 11.0pt`), and no "Font shape … undefined" Warning; 3
  - PDFPRIMUNDEF — (PDFPRIM) `\pdffontexpand` and `\pdfnobuiltintounicode` are undefined (ours and Perl;
    pdftex.web :17651, :35413); LuaTeX's `\pdffeedback version` answers 0 where lualatex gives 140; 1
  - ONLINECITE — (LOOPFIX review) `revtex4_support_sty.rs:430` `\onlinecite` → `\citealp` by user-level name, where
    revtex4-2.cls:7069 `\let\onlinecite\rev@citealp` (the OD #1100 class; no loop witness yet). Post-release; 1
  - CYCLESTOMACHDRAIN (after CYCLEWIN; synthetic) — the stomach's cycle guard has no backlog gate (it passes 0 to
    `CycleGuard::push`), so a finite recursion printing a fixed string per pushed-back item into one long paragraph
    reads as a cycle: `\def\eat#1{\ifx#1\relax\else abcdefghijkl\expandafter\eat\fi}` over a 60,000-token `\edef`
    is `Fatal:Stomach:Recursion` window 12 (base clean at window 10; the 9-letter variant Fatals on base too); pdflatex
    clean. Repro `expansion-primitives/cycle_guard_box_drain_period_twelve.tex`. Fix: pass the gullet's pushback length
    as the stomach guard's backlog so the same span gate applies; 3
  - CYCLEREFILL2 (pre-existing, base fails the same) — at window 2 `span_checks`' one-check floor looks back 256 reads but
    only 200 are certified repetition, so a period-2 list refilled in chunks of 240+ tokens (`\def\x#1{}`, a chunk of
    150 `\x a`, loaded 3,000 times) is a false `Fatal:Timeout:Recursion` window 2 (pdflatex clean; window 3 is clean).
    Fix: `detect` requires `max(w·REPEAT, CHECK_EVERY + 1)` repeated items. Probes
    `/home/deyan/.claude/jobs/356a0c47/tmp/rv2/src/refill2.tex`; 1
  - REGNOARGS — (no witness) `state::lookup_dimension_cs` (a single token), `lookup_register_quiet` and Rhai's
    `LookupRegister` can still run a getter-with-parameters register (`\fontcharwd`) without its arguments, the class
    #917 fixed in the panel-width scan and pgfmath: make the `\fontchar*` getters total (as `\dimexpr`) or have
    `Register::value_of` decline when arguments are missing; 1
  - RESETLIST — counter reset lists (#925, OD #1090): `sync_reset_list_macro` (`counter/dialect.rs:130`) rebuilds
    `\cl@<ctr>` from LaTeXML's stored list after every change, so a document's `\def\cl@X{}` / `\let\cl@chapter\@empty`
    comes back at the next `\@addtoreset`/`\numberwithin`/`\newcounter{…}[X]` and `tex_reset_list` can raise a false
    cycle Error: `\@cons` onto the macro's current body (latex.ltx:10156) and filter it for `\@removefromreset`
    (CLRESYNC; synthetic); `\stepcounter` into a cycle reports both sect08's Error and the cascade's Warning
    (CYCLEONCE); `\lx@stepcounter@within` reads LaTeXML's list, not TeX's macro (STEPWITHIN-CL; not probed); the
    two-counter id cycle (`\numberwithin{section}{equation}` where the class nests equation ids in section's →
    Fatal:Timeout:PushbackLimit; IDCYCLE, loud, no witness): record each counter's id-within and walk it in
    `define_counter_ids`; 3
  - CLUST397T — run 397's next Error tier (CLUST397c; Perl-parity, pdflatex clean): `(LayAureo)` 47; dcolumn in a math
    `array` ~40; emulateapj's `\tabcaption` ~5; bisect `ltx:float` in `inline-block` (1110.3898) and
    `\lx@add@frontmatter@now` (astro-ph0010381); tabularht's `\endinput` after `\@array` (44, HARD); `(newunicodechar)`
    after CJKutf8 (40, HARD, defer); 3
  - CRASH397L — run-397 crashes left to root-cause (the same on every binary compared then; recheck on rc2): stack
    overflows 2209.08800, 2403.08513 (rc=134; since #924 an unbounded argument expansion is a Fatal); recursion
    2411.07443 (listings), 2411.07667 (`\collect@box`); math0012097's endless "Ignoring redefinition of \title" at
    CRclassif3.tex:40 (~3 GB stderr); 2101.07941's wall clock (LOOPFIX). rc2 2026-11-23: 2209.08800, 2403.08513 and math0012097 convert clean (math0012097 because `amsp2.sty` is now skipped as a missing file; recheck if raw loading under `\documentstyle` returns). 2411.07667 fixed on `int/towards_v0_8_1` by LISTINLINE (an inline listing runs `\lst@Init`/`\lst@DeInit`, OD #1139). Left: 2411.07443 (`\@listings@inline` nested 98 deep in the first `lstlisting`, Perl the same, unexplained), 2101.07941 (wall clock; deferred by difficulty, DG 2026-11-23); 3
  - LSTTEXRECON — (LISTINLINE review, pre-existing) an `\lstinline` in math reconstructs `tex=` from binding internals
    (`\mbox{\lstinline{{\lst@@@set@language…\@listingGroup{ltx_lst_identifier}…}}}`) where BM's rule is the author's
    user-level macros; 3
  - PLACEB4 — (PLACEFIX, OD #1099) a block-local reference list (elsarticle CPC program summary in the abstract
    2503.17910; IEEE CSM sidebars 2402.17043, 2502.16577; hep-ex0405026's minipage) stays in place as DG ruled but keeps
    its "`<ltx:bibliography>` isn't allowed" Error: the schema allows a `biblist` only in back matter. Ruled design
    (DG 2026-11-19 "keep in place as a plain list"): a non-sectional list whose items Scan registers as BIBLABEL targets so
    citations still resolve. ~22 so far; 3
  - PLACEG3 — a nomenclature inside an inline frontmatter container (`{IEEEkeywords}` 1606.00288; 2111.12783, 2402.06758)
    keeps its Error: a paragraph is not allowed there; ~8; 3
  - PLACEB1 — piparticle(-final).cls:648-666 `{theaffiliation}` does `\let\institution\bibitem` inside `\blfootnote`, so
    a whole `{thebibliography}` opens in the footnote (1001.2197, 1510.06283; 38 so far; Perl the same,
    latex_constructs.pool.ltxml:4116-4129). General fix: `\bibitem` in a `\list`-based environment other than
    thebibliography acts as `\item[\@biblabel{n}]` + anchor; keep astro-ph9806175, 2103.15495, 0801.2060.
    NOTEOPENSECTION (ADV_NEXTBATCH16 §5.3) is the same root (0911.3295: the `{theaffiliation}` bibliography in the
    footnotetext note): run 423's `<ltx:section>`/`<ltx:bibliography> isn't allowed in <ltx:note>` under a shipped
    piparticle-final.cls (0909.2244, 0911.3295; about 60 papers by sample); 3
  - PLACENEST — (PLACEFIX final review; synthetic, 0 of 86 witnesses) a theorem dissolved into an abstract splices every
    non-`ltx:para` child as it is, so a nested `{proof}`/`{lemma}` or a `{figure}` inside it lands directly in
    `ltx:abstract` (schema-invalid, no Error; base raised "isn't allowed"). Fix in `document.rs`
    `dissolve_theorem_in_abstract`: dissolve nested theorems/proofs first; if a remaining child cannot go in the target
    (`can_contain_qsym`), keep the theorem with base's Error. Probes: an abstract holding a theorem with a proof inside,
    and a theorem with a figure inside (both pdflatex-clean); 3
  - ABS-BLOCKPAR — (ABSFIX re-review; synthetic, no witness changed) a late-closed abstract's first paragraph is not
    ended by a block environment that follows without a blank line (`Short abstract text.` then `\begin{center}…`, or
    `\begin{theorem}` on the next line): the S1 display exemption narrowed `split_after_first_paragraph`'s `internal_par`
    arm to "followed by a vertical skip". Fix: an `internal_par` ends it unless it borders a display. Base is worse on
    all three probes (`\abstract`+center/theorem without a blank line, closed by the bibliography or the end); 3
  - ABS-SHORTFIRST — a short first line (a PACS line) set before the real abstract is kept as the whole abstract and the
    rest moved (`\abstract \noindent PACS: 11.15\par We show…`; no witness among the 33 swallows); 3
  - ABS-BIBFORMS — net A covers `\begin{thebibliography}`/`\bibliography` only: `\printbibliography`, a bare
    `\thebibliography`, `{references}` and a binding-constructor `thebibliography` do not end a command-opened abstract; 1
  - SVMULT-PAREND — modern svmult's `\abstract{` with its `}` lost: TeX errs "Paragraph ended before \@abstract was
    complete"; we give only the open-group Warning; 1
  - ABS-MOVECOUNT — the moved-words Warning glues words across block edges ("Body theorem." then "Text." counts 2); 1
  - BLOCKPLACE-ZONE — (DG 2026-11-17: general, DRY, reusable) the opt-in landed (`\lx@names@note`, OD #1074: a note moves under the names only where its binding declares it, so round 1's three `_zone=footer` declarations are gone); what remains is the engine rule for a names-declared command used inside an author's footnote (`\AUTHORS{Ann\footnote{Univ X \EMAIL{a@x}}}` shape): a note made while a name's note is digested is the footer's, as a contact inside a note already is (`frontmatter_api.rs`, the contact-in-note rule). No witness among the declared classes yet.
  - SPCONF-TYPEDNUM — a typed `2 Univ B` under a `$^2$` name continues the line above (synthetic only; probes `REVSPCONFb/{e,f,h}.tex`).
  - JHEP-ADDRLIST-ORDER — jheppub's `\lx@add@contact@list` order step leaves the unspelled third address of a 3-for-3 list unplaced (probe `\author{Ann Able,}\author{Bob Baker,}\author{Cy Coe}\emailAdd{ann.able@a.org, bb@b.org, zz@a.org}`); found by SPCONF round 1, whose nameless block creators SPCONFb removed.
  - ANDSTORE — `\author{\store}` with a store opening with `\and` (`\newcommand\toc@authors{\and Christian Elbracht}`, no copy) invents the word "and": one creator "and Christian Elbracht", 1 Warning, where pdflatex sets the name alone (an empty first column); main 8b298f9c0d6 the same; RED catalog `sectioning-frontmatter/and_store/direct_store.tex`; fix in the author split: a leading empty name before `\and` is no name; 2
  - MARKORDER — notes' document order differs from the PDF's mark order ("Ann Able † ∗" vs PDF "∗ †"; HTML NEITHER ×5): `elsarticle_fntext_shared_by_two_names_is_their_marked_note`, `author_thanks_shared_by_footnotemark_marks_kept`, `ne2c_mark_after_footnote_glued`, `ne2b_counter_moved_between_notes`, `ne2e_mark_past_spacing_is_its_names` (+ revPRESBXb S2 RED, the WRONGFIX folded ∗ vs PDF text * order swap); engine order; low priority.
  - TABCELLMARK — a prefix mark opening the next tabular cell is carried back across the cell to Ann, silently (FMRG suite).
  - SHGIVEN-TEXTSC — `\textsc` next name (probe s4): a spacing-separated mark is a counted loss instead of carried.
  - AUTHRESET — `article_replaced_author_steps`: ‡ § where pdflatex prints * † (pre-existing wrong glyphs the old model hid).
  - REGCDE-RES — loader residuals: (a) a package reloaded in the body with NEW options gets no reopen of the preamble commands; (b) a body `\DeclareUnicodeAccent` drops "TU" that lualatex prints; (c) RED `loader/loader_is_not_notprerr_red.tex` (Perl's 7 loaders Error-then-load, scrlttr2.cls:2313); amsmath never adds `\DeclareMathOperator` to `\@preamblecmds` (RED `loader/declaremathoperator_is_preamble_only_red.tex`, pdflatex 3 `!`, ours 0); an undefined command used twice gives 1 Error (pdflatex 1 per use); a sub-file with no `\begin{document}` keeps its text with 0 E (pdflatex 1 Error, drops it; census first); an unknown textcomp option is `Info:unexpected` (pdflatex Error).
  - REGABBOLD — a `$` nested in an `\hbox` does not inherit `\bm`/`\boldsymbol`'s bold (`\ext@arrow` inside `\bm` loses `font="bold"`; RED `arrowfill/bold_ext_arrow_in_hbox_red.tex`); NIT: make the `ext_arrow_hmode_fill` guard row whole-element.
  - LEADPANEL — a rule leader between two panels on one line splits the float's panel row (RED `leader_between_panels_one_row_red`; LEAD805 covers the other two REDs).
  - PHANTOM2 — a second `\phantomsubcaption`, or a `\subcaption` after one, in the same group (a minipage, or a figure with one image and (a)(b) labels) re-runs `\caption@subtypehook` where pdflatex runs it once (`\setcaptionsubtype*` sets `\@subcaptype` for the group, caption.sty:305-327; our gate reads `\@captype`, which `\phantomsubcaption` never sets) — fix: a group-local "sub-type entered" flag set by `\phantomsubcaption` and `\lx@subcaption@type`, read by `in_caption_subtype`, the `\phantomsubcaption` gate and `\subcaption` (not `\@captype`, which drives numbering), plus a two-`\phantomsubcaption` row in `subtype_hook_runs_once_per_sub_type` (revWINSUITEb, probes `/home/deyan/.claude/jobs/356a0c47/tmp/revWINSUITEb/p1.tex`, `p6.tex`); matters only for a non-idempotent hook (the first aid's `\let` and zref-clever's property are idempotent); `\subcaptionbox` runs it once where pdflatex runs it twice (its trial pass, caption.sty:465-489 — documented, not mirrored, OXIDIZED_DESIGN_DIVERGENCES #853); 1
  - MHCHEMPROT — REGCHEM's residual (revREGCHEM): a protected user macro hiding a math shift (`\NewDocumentCommand{\nd}{}{$\alpha$-\ce{SiC}}`, `\protected\def\pd{…}`, then `\ce{\nd}`) is not detected by `shifts_math` (`latexml_contrib/src/mhchem_sty.rs:~286` skips protected macros — load-bearing for `\ensuremath`), so it still errs "Missing $ inserted" (pdflatex 0); and the scan does not know the mode, so `$` inside `\ifmmode…\else$…$\fi` or a user `\mbox{$…$}` declines a formula that would have worked (content kept, 0 E); possible fix: follow protected macros taking only `\ifmmode`'s true branch (units are set in math) — probe `/home/deyan/.claude/jobs/356a0c47/tmp/revREGCHEM/p2/p.tex`; no witness yet; 1
  - ICMLCORR — revREGBINDb NIT (synthetic): a document `\gdef`ing `\icmlcorrespondingauthor@text` without calling
    `\icmlcorrespondingauthor` leaves `\lx@icml@corr@built` undefined, so the line becomes a pubnote without pdflatex's
    "Correspondence to: " (icml2026.sty:530; icml_support_sty.rs:167). Fix: an undefined built-macro means the document replaced it.
  - REHEARSEARG — revREGREHEARSEb (synthetic): a run-time-built definition a paper's macro passes as a title-code command's ARGUMENT
    (`\instref{#1}{\expandafter\gdef\csname aff#1\endcsname{#2}}`) reads as inside the command's run and is not the block's; the
    body's `\csname aff1\endcsname` is empty, no diagnostic (RED `sectioning-frontmatter/title_code_command_argument_building_a_definition_red.tex`;
    a kernel run's argument loses the same way on CUT999). Fix: a title-code run drops only the names its own body names.
  - COPYTHENREAL — (COPYROUTE residual, OD #1118) a deferred request of a form `loads_file` misses runs after rule W's
    scope, so the real file is never read: `\AtEndOfPackage{\RequirePackageWithOptions{csquotes}}` in a copy (26 Errors,
    base the same); a true copy followed by the real request leaves the real load a no-op (TeX reads the file over the
    copy). Fix: keep the request pending until `\begin{document}`; 3
  - COPYSMALL — (COPYROUTE residual, OD #1118) an author's file of four names or fewer passes on one shared name, so
    `\ProvidesPackage{tikz-cd}` with `\def\ar{…}`, or a `{tcolorbox}` file renewing `\arraystretch`, is read as the real
    file and the document's later real load is a no-op; the converse beside a binding: quant-ph0402145's 605-byte
    tcilatex.tex stub (`\def\stackunder#1#2{#2_{#1}}`, a side subscript in its PDF) is not read, so with amsmath first
    its `\stackunder` is undefined (1 Error, base the same); 3
  - NOLTAAUTHOR — nolta.cls's `\AUTHOR{…}` stores `\author{Name}{1}\orcid{…}` in `\@Mauthor`, run only by its
    `\@maketitle`; the lock refuses the class's `\author`, so there is no creator (the name a block note) and
    `Error:undefined:\current@author` (2404.06828, 2509.07487, 2604.20333, 2605.00366, 2605.05978; census reach ≈0): a
    thin binding, or a kernel rule that a raw class's stored `\author` calls printed by its title page are the creators;
    3
  - EXPANDCUT — a parameterless macro reading through its expansion in an author (`\def\contact{\xdef\@thefnmark{}
    \@footnotetext}`) is cut from its argument: 1909.05295 (svmult) a creator "and \@undefined", Stefan Bruckner lost,
    "footnote" in an e-mail; `\author{\textsc{Ann Bee}\contact{a@b.org}, Univ A\\ \textsc{Cy Dee}\contact{c@d.org}, Univ
    B}` merges Cy Dee into Ann Bee's affiliation; rims02e's `\affil` reroute swallows `\lx@author@markup@run`'s
    `\let\mail\@undefined` tail (math0408269). A whatsit made by a macro's expansion should cover the invoking token; 3
  - IEEEDVI — IEEEtran papers with `\includegraphics{x.eps}` throughout: the figure cue (converter.rs ~305
    `figure_output_cue`) picks DVI, `\ifCLASSINFOpdf` is false (ieeetran_cls.rs ~170) and graphicx never loads (3
    papers; 2112.07932 ships `-eps-converted-to.pdf`, so arXiv ran pdflatex): the cue should not pick DVI where the DVI
    branch cannot load graphicx; 3
  - CREFCAPS — (ruling pending; (a), build the capitalised name lazily on its first use, recommended) a cleveref
    capitalised name with a leading command (`\MakeUppercase{\color{black} Section}`) is typeset at every `\label`
    (cleveref_sty.rs ~913-1000, CREF_TAG_ROLES): "Can't find color BLACK" though `\Cref` is unused (2402.05459,
    2404.01185, 2605.26927, 2606.11815; 2212.00537 errs in pdflatex too); 3
  - NEURIPSACK — `\usepackage[preprint]{neurips_2025}` with `\begin{ack}Thanks $$x_i=1$$\end{ack}` (or `\ack` as a
    command) gives `_` in math mode, the TL file too and Perl's same `{ack}` (2510.08734): model environ's
    `\NewEnviron{ack}`; 3
  - TBLRADJ — a `tblr` inside `adjustbox` inside `table*` (2502.02871), untraced; 3
  - GATHERCAP — `\lx@ams@gather@close` scans 8 tokens, not items: `…\black@\totwidth@ \noalign{\vskip 4pt}\egroup $$`
    overflows into the raw cascade (6 Errors), `\iftag@\fi` before the `\egroup` gives a false Warning (synthetic; every
    TL and corpus form is `\math@cr \black@\totwidth@ \egroup`): scan balanced items, skip `\black@<arg>`, empty
    conditionals and `\relax` silently; 1
  - XARGSSPACE — an xargs later optional argument peeks past spaces and drops them where no `[` follows, which
    `\xargs@ifnextchar` (xargs.sty:64-87) puts back: `\ry{i} \ry{i}[j]` prints "SieSij", pdflatex "Sie Sij"; Perl the
    same (KNOWN_PERL_ERRORS #1304); 1
  - CAPTIONV1 — caption3 v1 residues (REGFIXR2 review): a consumed v1 option list applies `labelformat` only
    (`[subfloat]{labelformat={simple},labelsep=colon}` prints "a", pdflatex "a:"); a caption-less `\subfloat` under
    `[subfigure]` warns "Unused" (pdflatex not), and raw v1.8h errs on `\phantomcaption`; `\captionsetup[figure]`
    under raw floatrow warns "Unused"; a document's `\usepackage{caption3}` reaches the binding while a raw package's
    `\RequirePackage{caption3}` reads the shipped copy; 3
  - KERNELSMALL — kernel residuals found by this round's reviews: a `\let` copy of `\underline` prints as the primitive
    under `\meaning` (ULMEANING; pdflatex `macro:->\protect \underline  `; tex_debugging.rs ~286-290 keys on the token's
    name, so `\patchcmd\oldul` or `\ifdefmacro\oldul` misread a saved copy; fix: give `\@@underline`, latex_base.rs
    ~536, its own primitive stand-in); `\ignorespacesafterend` leaves the space after `\end{…}` (IGNSPACESEND:
    "AFTERTEXT  next."); a named-equation hack (`\eqname` through a patched `\maketag@@@`) prints nothing (EQNAMEHACK;
    pdflatex "NAMEA"); `\[…\]\noindent X` marks the whole paragraph `ltx_noindent`; a `\let` (or `\LetLtxMacro`) copy of
    an optional-argument command keeps the old body after the original's redefinition, where LaTeX's calls `\\cs` by
    name (TWOOPTLET: `\LetLtxMacro\twc\tw` then `\renewcommandtwoopt\tw`, pdflatex "Rpqr", ours "Tpqr"); the
    `if_next('[')` peeks other than `\@testopt`'s (`pdftex.rs:399`, `base_parameter_types.rs:2027` optional_key_vals) do
    not skip spaces (Perl-shaped, no witness); `\@testopt`, like `\@ifnextchar`'s closure, may not halve `##` in the
    chosen branch (suspected); 3
  - INPUTNAMEBYTE — `\input{x<0x81>y}` under latin1 is a missing file whose name holds `\protect\GenericError…`
    (pdflatex: a garbled name, then Fatal); revtex4-1 without hyperref defines `\ifpdf`/`\ifxetex` (undefined in TeX);
    emulateapj answers `\@ifpackageloaded{iftex}`/`{hyperref}` yes (pdflatex no); an undefined byte inside `{verbatim}`
    drops its Error (in one shape the line too); inputenc's Errors come twice in `\caption`, natbib's `\bibitem[…]`,
    `\texorpdfstring` and `\nameref`, where pdflatex's first run gives one; 1
  - TIKZCDARROWS — a file declaring `{tikz-cd}` that loads `\usetikzlibrary{arrows}` gives 14 Errors at
    pgflibraryarrows.code.tex:36 ("I did not find the pgf library 's'"), base too, 0 under its own name; pdflatex
    clean; 1
  - SAFEACTIVES — the URL readers (`\url`'s, `HyperVerbatim`) do not set babel's safe actives, as `\hyper@normalise`
    does (`\Hy@safe@activestrue`, hyperref.sty:4627, defined :362): ngerman `A\footnote{\href{http://x.org/"o}{s}}`
    gives href `http://x.org/ö`, pdflatex `http://x.org/"o`; main the same (int/regfix7 review); 1
  - C1UTF8 — after `[utf8]{inputenc}` a C1 control code point (U+0080-U+009F) read fresh is catcode other
    (`utf8_def.rs:243`) and prints silently, where pdflatex errs "Unicode character (U+0085) not set up for use with
    LaTeX"; main the same; 1
  - INPENCLOOP — `set_input_encoding`'s loop, like Perl's (inputenc.sty.ltxml:48-51), skips 0x1F and 0x7F, which
    inputenc.sty:83-84 covers (`\^^N\^^_`, `\^^?\^^ff`); 1
  - EQNUMTD (post-0.8.0; Perl too, KNOWN_PERL_ERRORS candidate) — `LaTeXML-block-xhtml.xsl:551/579` `eqnumtd` tests
    `ancestor-or-self::ltx:tr`, which also matches an enclosing tabular's row, so an `equation`+`aligned` in a tabular
    cell prints its tag on every row. Minimal: `\begin{tabular}{|p{3in}|}{\begin{equation}\begin{aligned} x &= 1\\
    y &= 2\end{aligned}\end{equation}}\\\end{tabular}`; test only for a row inside the equation's own MathFork; 1
  - TITLEPAGEUNWRAPIDS (synthetic) — unwrapping a stranded `{titlepage}` around a float (`field_ink.rs:22
    demote_stranded_titlepage`) drops the titlepage's own `xml:id`/`labels` (the plain demotion keeps them on the
    renamed paragraph); no construct seen that labels a titlepage (`\label` inside attaches to the document); 1
  - ANONSTR — the "at Anonymous String" `&`/`}` error classes are separate mechanisms (REGFIXK sample): 2512.14155 (a
    stray `&`), 2107.00457 (an extra alignment tab), 2003.01824 (`Extra }` with arydshln), 2207.06210 (unclassified):
    one root-causer each; 3
  - FMREPLAY — the class-setter replay's residuals (REGFIXG, REGFIXI): a replay drops its local change to an existing
    switch (REPLAYSWITCH; bullsrsl `\setboolean{BSRSL@affilsempty}`: "Affiliation is empty", 19 papers, 2309.01084,
    2411.00793; clashes with `perfect_kernel_batch56::class_maketitle_replay_that_errors_is_dropped`); a replay's
    records held in toks registers survive the deposit (REPLAYTOKS: a class helper appending authors to a toks its
    `\maketitle` prints prints each twice; synthetic,
    `\def\@author[#1]#2{\global\auth@toks\expandafter{\the\auth@toks\par AUTH: #2}}` + `\the\auth@toks` in `\maketitle`;
    fix in `note_replay_records`, sect05.rs ~3345); bullsrsl surnames read as affiliations (BSRSLSURNAME;
    `\lx@author@trailing@mand`, author_macros.rs ~148, since Oct 8) and its "Corresponding author(s):" label not kept
    (BSRSLCORRESP; now counted: 38 papers' unclaimed Warning; option: carry `\BSRSL@CorrespIntro` into the frontmatter);
    a delimited-argument kept call makes the block decline (RED
    `sectioning-frontmatter/author_delimited_argument_kept_call_declines_red`); a note-printing call's globals read
    outside the block are still lost (no witness); with authblk a `\footnotemark` inside a robust command drops its mark
    (counted); contacts on a `\\` line land in a nameless creator; a counted `\orcidlink` wrapper gives Count 1
    (pdflatex 2); JATS/TEI `[@class='ltx_phantom']` misses `ltx_align_left ltx_phantom`; 5
  - TITLEFIGTRUEFLOAT (after TITLEFIG) — one true float in the cover region blocks the whole move: `\maketitle`, two
    `\captionof{figure}` teasers in a `center`, a `\begin{figure}[t]…\end{figure}`, then `{abstract}` — the PDF prints
    both teasers before the abstract, ours leaves them after it (as base). Options: let a true float pass after the
    abstract as notes do, or keep the fail-safe (`cover_order.rs` refuses a region holding a float); 3
  - TITLEFIGHNOFLOAT (synthetic) — `is_in_place_float` reads `[H]` from `placement` even when float.sty is not loaded,
    where LaTeX errors and the float floats; 1
  - TITLEFIGSTREAM (suspected) — the acmart and vgtc close hooks look only at root children
    (`deposit_in_place_floats`, `place_teasers_after_head`); under `--streaming` with a small fragment budget a spilled
    deposit would leave the teaser after the abstract (base order). Confirm with a small-budget `--streaming` run; 1
  - FILENAMESPACE (after REGTAILB) — a leading space before a braced file name is not skipped, where `\@firstofone`
    skips it: `\IfFileExists{ {a}}{yes}{no}` gives "no" (pdflatex "yes"); `gullet.rs` `expand_as_file_name` and
    `sect11.rs` `strip_leading_group` (which also duplicates the token helper for `\includeonly`); 1
  - FNUMINDIRECT (after REGTAILB) — a list label that reaches its own `\fnum@<ctr>` indirectly still loops:
    `\item[\csname fnum@fc\endcsname]` → `Fatal:Timeout:Recursion` (`dialect.rs` `label_calls_fnum` matches tokens
    only); pre-existing; 1
  - SIXFONTLIST (after REGTAILA) — siunitx's `detect-*` font is not yet carried onto `\SIlist`/`\SIrange`/`\ang`
    numbers (pdflatex bolds every one under detect-weight), `\numlist`/`\numrange` (pdflatex bolds 1 and 3 of
    `\numlist{1;2;3}`, 4 of `\numrange{4}{5}`), or the unit of `\SI`/`\qty` under `mode=text` (pdflatex bolds the "m");
    `\boldmath \num{6.5}` is bold where `reset-math-version=true` sets it medium (siunitx.sty:5208-5226); the ± and
    parentheses of an uncertainty are not bolded (pdflatex SFBX/CMBSY). Probes `tmp/rev2REGTAILA/p/d2.tex`, `d3.tex`; 3
  - SIXFAMILYRESET (after REGTAILA, markup only) — with `detect-shape` but not `detect-family`, `\lx@six@font`'s shape
    branch keeps the text family that siunitx resets to `\familydefault` in text mode (siunitx.sty:5355-5370):
    `{\sffamily\itshape\num[detect-shape,mode=text]{8.5}}` is `sansserif italic` where pdflatex prints CMTI10. Take the
    family only under `'f'`; 1
  - ENDITEMIZEREDEF — `\def\enditemize{\par After list.}` silently drops "After list." (the locked itemize ignores the
    redefinition, Info only), against counting every lost word; 1
  - BOXSIZEPARBOX (after REGTAILC, pre-existing) — `\setbox0\hbox{\footnotesize\parbox{1cm}{aaa bbb ccc ddd eee}}\the\ht0`
    is 14.27777pt vs pdflatex 13.22223pt (interline glue at 8pt); also a space's width under `\Huge`, `\Big(` box size; 3
  - BACKMATTERRAW (after BACKMATTERPART) — memoir (its runtime binding reads memoir.cls raw) and scrbook keep their own
    `\backmatter`, so their back matter still nests inside the last `ltx:part`; a document's `\renewcommand\backmatter`
    loses the close too (as Perl). Trigger: `\documentclass{scrbook}\begin{document}\part{A}\chapter{x}\backmatter
    \chapter{B}\end{document}`. Fix: call `\lx@begin@backmatter` from those classes' `\backmatter`; 3
  - AMSBACKNAME (cosmetic) — amsbook's `\backmatter` does `\let\chaptername\relax`, so pdflatex prints "B Afterword"
    for an appendix after it; we print "Appendix B Afterword". Trigger: repro
    `sectioning-frontmatter/amsbook_backmatter_closes_the_appendix_and_part.tex`; 1
  - SCANINDEXXML (after 0.8.0, multi-document sites) — Rust's Scan parent fallback (`scan.rs` after `doc.parent_id`)
    lacks Perl's second guess, an `index.xml` in a containing directory (`Scan.pm:117-124`). Split's pages no longer
    use the fallback; 1
  - STREAMNODISPLAY (after 0.8.0, suspected) — `stream_split.rs` has no equivalent of `split.rs::get_pages`'s
    `ltx_nodisplay` filter, so a hidden bibliography (a `\fullcite`-only one under `--splitat`) may become a page only
    on the streamed path. Probe first; 1
  - LUAWINCOLON (after 0.8.0, Windows, suspected) — `lua_bridge.rs:200` `out_name_ok`: a `:` that is not a drive letter
    (`a:b`, an alternate data stream) gets lualatex's refusal values and a Warning; kpathsea's paranoid check rejects a
    `:` only in position 2, so lualatex probably writes it and the policy makes it an Error. Empty/NUL/non-string names
    get nil + Warning where lualatex returns fopen's 3 values or "bad argument". Needs a Windows lualatex; 1
  - LINENOAUTHORS (after 0.8.0, content) — lineno/lineno's two extra `\author` lines ("Uwe Lück", "Karl Wette") become
    affiliation contacts; pre-existing, separate from MANFM's `~` fix. Perl itself is not clean on this manual under the
    sweep preload (23 missing-argument Errors near the end); 1
  - AMSWRAPSETAUTHORS (after 0.8.0, synthetic only) — MANFM keeps the `\@setauthors` an amsart-based class ends its load
    with (`class/after`) and runs only what the document appends. A wrapper class that `\LoadClass{amsart}` and then
    appends to (`\g@addto@macro\@setauthors{\par Communicated by …}`) or redefines `\@setauthors` with extra text has
    that text dropped (pdflatex prints it; base kept it as a note). No TL or arXiv class seen (12 real-class papers: 8
    identical, 4 only lose a junk nameless creator). Route: keep the definition amsart's binding ends with (`\@empty`)
    and skip only a derived class's setter that fails a sanity check; 1
  - LUAFONTIDS (after 0.8.0) — the texlua `font` mirror holds one font (the current one, id 1): `font.id(<real font>)`
    answers -1 with a Warning where lualatex gives its id (e.g. 2 for `\tenln`); hand out mirror ids per named font; 1
  - LUALANG (after 0.8.0) — `lang.new()` succeeds in lualatex (polyglossia.lua:99, luababel.def:274) but is an engine-gap
    Warning plus a Lua error under texlua; a `lang` mirror is its own batch; 1
  - LUASPRINTSPACE (after 0.8.0) — a trailing space in what a chunk `tex.sprint`s is dropped: `\luaexec{tex.sprint("[c] ")}d`
    gives `[c]d`, lualatex `[c] d` (also `luacode*`); the bridge's tokenizing of chunk output; 1
  - NBSPREVERT (after 0.8.0) — Rust's `\lx@nobreakspace` box (`general.rs:118`) reverts to itself; Perl's
    (Base_Utility.pool.ltxml:53-55) reverts to `\nobreakspace`. Since MANFM2 the 28 default frontmatter labels end in it;
    no output showed the difference. Align with Perl; 1
  - FMTIESTILDE (after 0.8.0, suspected) — ties LaTeXML adds still use the document's `~`: `frontmatter_api/email_lines.rs:103`
    (`named_email_calls` pushes `T_ACTIVE('~')`), `defs/frontmatter_fields.rs` `\lx@row@email@named` (`name={#2~}`),
    `frontmatter_stores.rs:4219` (the off-table label); under `\def~{\verb~}` they would meet OD #1136's Error; not
    triggered by `Emails: …` lines. Spell them with `\lx@nobreakspace` with a RED repro first; 1
  - PDFEXTFONTID (after 0.8.0) — `\pdfextension fontattr`/`includechars` (and `\pdfincludechars`) read their font as one
    token, so a `\textfont1`-style font identifier leaks the "1"; add a font-identifier reader; 1
  - PDFCOLORSTACKNOACT (after 0.8.0) — `\pdfcolorstack<n>` with no action: TeX errors, we read nothing and say nothing;
    add the Error; 1
  - PDFFONTFEEDBACK (after 0.8.0) — pdfTeX's `\pdffontname`/`\pdffontobjnum`/`\pdffontsize` expand to nothing (as Perl,
    pdfTeX.pool:97-100), so `\count255=\pdffontobjnum\font\relax` gives "Missing number" where pdflatex gives a number;
    one shared answer for both these and `\pdffeedback fontname`/`fontobjnum`/`fontsize`, which answer 0 (lualatex
    typesets "10.0pt" for `fontsize`; a bare 0 is no dimension): an integer for name and objnum, the font's size with
    `pt` for size (pdftex.web:11359-11369). Reach: microtype-pdftex.def:254 if ever raw-loaded, pdfbase.sty:520-526; 1
  - PDFOPTSPACE (after 0.8.0, advisor 2026-11-22) — one optional-space helper (`skip_one_space(true)`, gullet.rs) at
    pdftex.web's four sites: obj `reserveobjnum` (:34321), annot `reserveobjnum` (:34900), dest, `newwindow`/`nonewwindow`
    (`A\pdf_object_new:n{foo}B` gives "A B", pdflatex "AB"; ordinary documents make 0 such calls, `\DocumentMetadata`
    tagging 23 in pdflatex, 0 here as our tagpdf stubs that path); `read_action_spec` (pdftex.rs) to `scan_action`
    (:34774: `struct`, page/name/num order) and `\pdfdest struct <n>`; `\pdffontattr` on the pdfTeX path (:35375); "Color
    stack action is missing" as an Error; `lastximagepages` before `lastximage`; a non-font operand of `read_font_ident`
    ("Missing font identifier" + back up, as TeX); 1
  - EMPTYBOXSPACE — (issue 991 review, pre-existing) an author space after an empty box that stays an empty `<m:mrow>`
    is lost: `$\mbox{}\,x$` (beside an invisible times) has no space where TeX sets the thin space, as the spacing walk
    skips an empty row's `_rpadding`. Beside a visible operator (`$\mbox{}\,=b$`, `$\mbox{}\,-b$`) the box is the
    absent operand's placeholder and keeps it (OD #1150). Also `$\mbox{}\,\mbox{}=b$` parses as an invisible times and
    the `\,` is lost; 1
  - BOXTEXTSPACELIKE — (issue 991 review, pre-existing) a box holding only space is a whitespace `<m:mtext>` and
    loses its width: `$\mbox{\hspace{1cm}}=b$` is `<m:mtext>&#xA0;</m:mtext>`, the 1cm gone. The operator after it
    keeps its spacing (MathJax 3.2.2 gives `mtext` the ordinary-atom class, `MmlNodes/mtext.js:35`; Chrome 158 sets
    `=`/`+` infix after a whitespace `mtext`). `$\mbox{ }=b$` stays an NBSP `mtext` while `$\mbox{ }+b$` becomes the
    placeholder; 1
  - TEXTPHANTOM — (issue 991 review, pre-existing) `$\text{\phantom{XX}}=b$` is `<m:mtext class="ltx_phantom">XX</m:mtext>`,
    which renders a visible "XX" where TeX leaves blank space; 1
  - CONTSIGNEDGE (after issue 991, synthetic) — the continuation-sign reading's edges: `&\left.{} + j\right)`,
    `&\left.\right. + c` and `&\left.\big. + c\right)` read unary where TeX sets the sign binary (`{}` leaves no node; an
    Inner atom; a `\big.` box after the fence); a left cell ending in prose counts as an operand (`f &= x &\text{if }&
    -1<x<0` reads `(absent − 1) < x < 0`); `B ={} & -C` may count as an empty left cell (suspected); the
    expectation-respelling retry may still see `CELLADDOP` (suspected); a leading `\quad`/`\hskip` before `\left.+`
    loses its lspace in the unary reading (2505.11002, 2012.13407; the row-edge rule); `&\left. + c \right|` warns
    (pre-existing). OD #1151 "Not covered"; 3
  - EMPTYBOXSTYLE — (issue 991 review, pre-existing) `$\textcolor{red}{\mbox{}}=b$` loses its colour `mstyle`;
    `$\colorbox{red}{}=b$` loses TeX's 6pt red box and its `tex=` reads `\hbox{\pagecolor{red}}`; `$\fbox{}=b$` is 0 wide
    where TeX's is 2\fboxsep + 2\fboxrule ≈ 6.8pt; 3
  - CELLLONESIGN — an amsmath cell that is only a sign (`&+ \\`) takes no grammar parse and stays a bare `<mo>`; 1
  - FIGLOCK (after REGTAILD, synthetic) — our kernel `{figure}`/`{table}` are not locked as Perl's are
    (latex_constructs.pool.ltxml:3409), so a binding macro that expands to `\figure[…]` runs a raw class's own
    `\figure` (`\def\figure{\@float{figure}\setbox0\vbox\bgroup}`); only sidecap did (fixed on `pk/REGTAILD`). Options:
    lock `\figure`/`\table` as Perl does (A/B over raw classes) or audit the bindings; 1
  - FNT1 — 2108.12618: each author split into two creators (nowfnt). Reach (census 2026-11-24): 1 of the 30k sample ≈ 93 papers; 3
  - PSTL — pstool's `\pstool{f}{\psfrag…}` fragment uncounted (1608.03745; `reversion/psfrag_pstool_fragment_uncounted_red`). Reach (census 2026-11-24): 2 of the 30k sample ≈ 186 papers; 1
  - P5BN — a framed collaboration call with its own note (`\fnref`/`\footnote`) a nameless creator or the collaboration's creator holding it (`elsarticle_author_framed_collaboration_with_a_note_red`; 2301.12970). Reach (census 2026-11-24): 2 of the 30k sample ≈ 186 papers; 1
  - AMSTEX-ENUM — (LOOPFIX) inlined-AmS-TeX papers past the `\sum@` loop hit `malformed:ltx:enumerate` (#PCDATA, Math
    and text in an `enumerate`) from amsppt `\roster`/`\item` (math0612243, math0112238, math0303294, math0404149,
    math0404221, math0404272, math0405116, math0406482 TooManyErrors; 0705.4126, math0112286, math0211398, math0405158,
    math0404207). Reach (census 2026-11-24): 1 of the 30k sample ≈ 93 papers; 3
  - L3EXP — (LTXOWN) a 2015 paper shipping l3experimental (l3regex.sty, l3str.sty, l3str-convert.sty,
    l3tl-analysis.sty) is Fatal (Timeout:Recursion or TooManyErrors in l3str*.sty): 1412.8552, 1503.01348, 1510.04725,
    1510.01841, 1511.02193 (all better after LTXOWN, e.g. 1412.8552 1001 → 69 Errors). Not format-held, so outside
    DG's closed set (OD #1142); the paper-era legacy dump is the tool. Reach (census 2026-11-24): 0 of the 30k sample ≈ 0 papers; 3
  - REALBOXBG — (LISTINLINE review) realboxes' `\Colorbox`/`\Fcolorbox` keep their text but lose the background colour:
    collectbox digests the box before `\colorbox` (bound as `\color@box`, color.sty:158) sets the colour, so
    `\Colorbox{yellow}{x}` gives a plain `<text>` (2411.07667's ~390 `\myinline` boxes); a constructor around the
    collected box would carry `backgroundcolor`. Silent (no Warning); guard comments name it. Reach (census 2026-11-24): 0 of the 30k sample ≈ 0 papers; 3
  - SPCONF-NAMEPLUS — spconf `\nameplus` leaves `<sup>1</sup>` in the affiliation; 1309.1501 (its doubled mark). Reach (census 2026-11-24): 0 of the 30k sample ≈ 0 papers.
  - SPCONF-EMAIL — spconf `\email` needs an after-authors `\maketitle` hook; 2405.13379's e-mails stay a note (the note now sits under the names, `\lx@names@note`, af9dc7b87af). Reach (census 2026-11-24): 2 of the 30k sample ≈ 186 papers.
  - NOMTHOOK — article with no `\maketitle`: we print † where pdflatex prints 2 (pre-existing; ≤ 56 papers); RED pinned. Reach (census 2026-11-24): 2 of the 30k sample ≈ 186 papers.
  - SUBCAPLIST — subcaption's `\subcaptionlistentry` and `\subcaptiontext` (subcaption.sty:253-254) are unbound (undefined control sequences; 2404.12080, 2503.09244 use the first): bind them faithfully — enter the sub-type (running `\caption@subtypehook`) and `\captionlistentry[sub\@captype]` / `\captiontext` under `\@captype` = `sub<type>` (WINSUITEb; minimal: `\begin{figure}\begin{minipage}{.3\textwidth}\subcaptionlistentry{x}\end{minipage}\caption{F}\end{figure}`). Reach (census 2026-11-24): 0 of the 30k sample ≈ 0 papers; 1
  - LMCSQED — the lmcs binding's `\qEd` is `\ensuremath{\square}` (`lmcs_cls.rs` ~149), where LMCS.cls:551-553 draws its own
    box: a paper that redefines `\square` (1305.0576's ldiagxy.tex:207, a delimited diagram macro) breaks every `\qEd`
    display (217 errors, more since `\[` is `{equation*}`; 0 with `\qEd` overridden). Give `\qEd` the class's box under
    an internal name; repro `tmp/END399/T3W/repros/1305.0576/qEd_square.tex` (tier 3 A/B, pre-existing; 1202.6352). Reach (census 2026-11-24): 1 of the 30k sample ≈ 93 papers; 1
  - TIKZCDHANG — a tikz-cd diagram whose cell has `\hspace{1em}\rar[mapsto]` loops under calc after an earlier cell's
    calc error (1611.01788 thesis.tex:5400/:5434; both the Nov 17 binary and the release candidate; pdflatex is fatal
    there too, 8 errors): find the loop site (`perf record` at 20 s), then end in a bounded Error. The wall-clock Fatal
    leaves no XML and no log, so the paper's 56k words are lost — a salvage question too. rc2 2026-11-23: still the wall clock at 180 s (59 Errors before it). Deferred, decided by difficulty (DG 2026-11-23). Reach (census 2026-11-24): 1 of the 30k sample ≈ 93 papers; 5
  - TITLEFIGPANELS (shape, pre-existing) — a teaser whose panels are `\subcaptionbox`es (2007.15591, vgtc) stays a
    paragraph of four figures (now inside the continued title page, as a `block`), not one panelled teaser figure; a
    subfigure.sty `\captionof{subfigure}` minipage then `\captionof{figure}` inside `\twocolumn[{\maketitle\begin{center}…}]`
    is not moved to the cover (base, TITLEFIG rounds 1 and 2 alike). Reach (census 2026-11-24): 1 of the 30k sample ≈ 93 papers; 3
  - IJMEMAILCOLON (after 0.8.0, nit) — an ijmart e-mail contact gets `name="e-mail:: "`: the class's `\emailaddrname`
    already ends in ":" and the binding appends ": ". Reach (census 2026-11-24): 1 of the 30k sample ≈ 93 papers; 1
  - AAAIAFFIL — (moved from row R 2026-11-26: 11 of 3000 aaai21+ papers, ≈ 60 corpus-wide) a `\thanks`/`\footnote`
    inside aaai's `\affiliations` loses its mark and its place: the deposit (`sect05.rs` `deposit_tokens_of`) leaves
    the kernel `\thanks` (= Perl `latex_constructs.pool.ltxml:1128`, a mark-less pubnote) where TeX prints
    `\footnotemark` at the call (latex.ltx:17213-17216); 0 Warnings (2110.07444, 2312.01324, 2502.18479, 2410.04191).
    PERL-ORIGIN inside the OD #265 surpass. P1 (a note made in place at the call, mark-less, plus an Info) is easy;
    P2 (the glyph from the counter state) is hard. RED
    `sectioning-frontmatter/aaaiaffil_note_in_affiliations_keeps_its_mark_red.tex`. Also: sect05.rs ~:4058-4061 says the
    deposits `\let\thanks\@gobble`; only the replay does; 3
  - DATEICML-TYPED — (moved from DATEICML 2026-11-26: one witness) a notice legend whose mark the name types
    itself (`\icmlauthor{Kai Wang$^\dag$}{a}`, no `\icmlsetsymbol` label) answers no recorded mark: the notice
    stays whole (RED `package-bindings/icml_notice_legend_of_a_mark_typed_in_the_name_red`; 2402.05011); 1
  - DATEICML-JOIN — (synthetic) a name showing two symbols under a whole notice gets one mark-only note
    `mark="*,†"` (insert.rs `settle_name_marks` joins with a comma; icml prints two superscripts, no comma; RED
    `package-bindings/icml_notice_whole_two_symbols_one_joined_mark_red`); 1
  - IOPEAD — (moved from row R 2026-11-26: the trigger, an `\ead` written before the last `\address`, is 30 of 30k
    papers and 28 of those already right, so 2 of 30k, ≈ 190 corpus-wide; Gemini IOPEAD.1, checked) old #808 kept as
    a target (DG 2026-11-15, ODDOC-D Q2): iopart's `\ead` goes to the author its `\address`'s mark names (RED
    `sectioning-frontmatter/iopart_ead_under_its_address_mark_red`; 2311.07087, 2407.14305; #805's chain); 3
  - SR4 — (moved from row R 2026-11-26: 0 of 30k sample papers write a `\titlenote` inside `\title` under a
    `\tntoks` class, and 0 of the census's 111 `\tntoks` users; the three witnesses come from OD #953's list) QA60
    site 8: a sig-alternate-family title note written in `\title` is handed on by the unclaimed-text net
    (frontmatter_stores.rs `net_note_calls`) as the note of a nameless author-block creator; Perl and OD #110 make it
    a title pubnote (1601.00073, 1805.02241, cs0405006; RED
    `sectioning-frontmatter/sr4_title_note_held_in_title_is_a_pubnote_red`). EASY: record each net candidate whose
    tokens are a run of `\@title`'s and emit `\lx@add@pubnote[role=note,name={}]`; for DG: keep the class's `∗` in
    the title (recommended) and `name={}` (recommended) or Perl's "Note: "; not blocked on QA22; 1
  - AMSPR — (moved from row R 2026-11-26: Gemini AMSPR.1 measured each shape over the 62 amsppt papers of the 30k
    sample, checked; 2 of 30k papers show any of them) amsppt's heads (#868; AMSPPT, revAMSPPT): a bare `\ref`
    invents a "References" title (0 of 30k; math0206022; RED `amstex/amsppt_bare_ref_invents_references_red`);
    a `\let` alias of `\proclaim`/`\endproclaim` is not read as its end (1403.0435's `\let\pro=\proclaim
    \let\endpro=\endproclaim` nests 18 theorems with 20 `expected:\endproclaim` Warnings): end by meaning, which
    needs `\endproclaim`/`\enddemo` to be their own definitions, not `\let` to `\relax` (KNOWN_PERL_ERRORS #1342);
    alg-geom9502009's 49 nested theorems are the source's (an unclosed `\demo`; Perl's 19 are #1342);
    `\proclaim\nofrills{}` titles "\nofrills" (math0210423; `amsppt_sty.rs` `\proclaim` reads no optional
    `\nofrills`); no `\add@missing` (amsppt.sty:574-576, :863; 0 of 30k): REDs
    `amstex/amsppt_roster_without_endroster_before_head_red.tex`, `amsppt_head_inside_proclaim_red.tex`; NIT: five
    theorem `DefConstructor!`s → one loop; 3
  - SPCONF-ISCLS — (moved from row R 2026-11-26: 0 of the 23 Interspeech papers in 30k show it; interspeech_cls.rs:119-162 already reads `\name[affiliation=…]`; Gemini REACH2, checked) Interspeech.cls does not share spconf's `\maketitle` address decision: key-marked names `\name[affiliation=1]` are unseen by the line reader.; Reach (census 2026-11-24): 23/30k ≈ 2139 papers; 1
  - GTPART — (moved from row R 2026-11-26: 2 of 30k, the papers that ship no gtpart.cls, 1108.0474 and 1512.00353; ≈ 190; Gemini REACH2) gtpart.cls `\urladdr`, `\subject` undefined (MTREDUCE residual; `\corresponding` bound).; Reach (census 2026-11-24): 9/30k ≈ 837 papers; 1
  - AMSTEXHATWARN — (AMSPPTMAT review) under `\input amstex` + amsppt, `\hat\bold x` gives a false "where TeX errs" Warning
    (`amsmath_sty.rs` ~:2765 ignores `lx@amstex@format`; AMS-TeX's `\hat` is an argument-less `\mathaccent`, amstex.tex:1533;
    pdftex 0 `!`, Perl W=0); the reading is right; 2 of 80 papers (popAMSPPTMATnp: a seeded 80 of the 2,602 amsppt papers that name
    `\documentstyle` and use the matrix family, AMSPPTMAT's A/B; 0709.1460, alg-geom9604016); 1
  - IEEEAPPXSPLIT — (IEEEAPPX review, pre-existing) `\appendix{` then `\section{Proof of Q}\label{a:q}` gives two appendices and
    `\ref` "B" where pdflatex gives one and "A"; also `\appendix{\section{T}}`; the look-ahead stops at a non-empty `{`
    (`ieeetran_cls.rs` ~:706-707); no corpus shape in 773 IEEEtran zips; 1
  - REGTAILD-RESIDUAL — (REGTAILD review) sidecap's environments copy sect09.rs's kernel float definitions (share one helper);
    the no-amsthm control pins 17 Errors where pdflatex gives 6; 1
  - MULTIND — (E2, math0608040) multind.sty (not in TL 2025) gives `\index` two arguments; our core `\index` takes one, so
    `{|S|_C@$…$}` lands in text (12 Errors; pdflatex Fatal on the missing file); 2 of 30k; a legacy-TL binding; 1
  - TP2 — (moved from row R 2026-11-28, DG; Gemini TP2PLAN.1 census, 15,000 zips: 369 papers use the 9 TP2 classes, 0 of them redefine or alias `\and`; the one user-visible case is synthetic, lipics `\renewcommand\and{ \& }`; plan in `GN_TP2PLAN_2026-11-28.md` §3) TP2: title_and for pasj00/interact/l_aa/jmlr; Reach (census 2026-11-24, pasj00/interact/l_aa/jmlr only): 36/30k ≈ 3348 papers, none affected; 3
  - PICCAPPARA — (PICCAP review, synthetic; 0 of 37 papers with a picture and a caption have the shape) `blocks.rs`
    `picture_caption_hoist_is_safe` does not refuse a climb that crosses a paragraph or a box that is not the caption's sole
    content (the non-picture rule does): `\begin{figure}Lead words \begin{picture}(10,5)\put(9,0){\begin{minipage}{5cm}
    \caption{InPara.}\end{minipage}}\put(1,1){LATER}\end{picture} trailing words.\end{figure}` puts the caption after the
    paragraph (pdflatex: inside the picture, before "trailing words"); `\resizebox` with text beside likewise. Fix: refuse as
    the non-picture rule does; siblings `\scalebox`, `\fbox` with text beside, a center holding picture and text; 1
  - PICCAPSETNODE — (PICCAP review, suspected, no case built) `block_insertion.rs` `leaves_drawing` is gated on
    `!hoist_vetted`, so a vetted hoist whose climb crosses a drawing would put the insertion point at the ancestor; choose
    `set_node` on `climb_crosses_drawing` alone (Perl always `closeToNode($context,1)`, `TeX_Box.pool.ltxml:477`); 1
  - LTEMPTYOPT — (LTBODYCAP review) longtable `\caption[]{c}` makes a toccaption, though longtable writes no List of Tables
    line for an empty optional (longtable.sty:463-469; Perl `\ifx.#1.#2\else#1\fi`, longtable.sty.ltxml:129, the same):
    `\begin{longtable}{c}\caption[]{c}\\ x\\ \endhead\end{longtable}` gives `<toccaption>1 c</toccaption>`. Fix:
    `\lx@longtable@caption@nostar` tells an explicit empty `[]` from none and passes an empty toc; 1
  - LTCAPTYPE — (LTBODYCAP, longtable manual §3, longtable ≥ 4.21) `\renewcommand\LTcaptype{figure}` is ignored: still "Table
    1" and an `ltx:table` in the List of Tables, where pdflatex prints "Figure 1" and lists it in the List of Figures; 2
  - LTCAPTYPE-EMPTY — (LTBODYCAP) `\renewcommand\LTcaptype{}`: pdflatex steps no counter, prints "No number" without a number
    and an empty List of Tables; ours "Table 1: No number" and a toccaption (`\renewcommand\LTcaptype{}
    \begin{longtable}{c}\caption{No number}\\ x\\ \endfirsthead y\\ \end{longtable}`); 1
  - NDDISS-SYMBOLS — (LTBODYCAP) nddiss2e.cls `{symbols}` (2304.12955, 05-symbols.tex:88) calls longtable internals
    (`\LT@save@row`, `\LT@start`, …) our binding lacks: 30 Errors, the longtable never closes and swallows the rest of the
    thesis (base the same); 2
  - LTKILLCAP — (LTBODYCAP reviews) `\caption{X}\kill` in a longtable: pdflatex drops the caption and its List of Tables line
    (`\kill` discards the row); ours keeps "X"; 1
  - LTLOT-NUANCES — (LTBODYCAP reviews) List of Tables lines: a hidden head's caption writes one per page it prints on;
    `\caption{}` with an empty mandatory argument writes none; caption's `list=no` and `\captionlistentry`; a shown head with
    no caption still gets "Table 1" tags and `inlist="lot"` where pdflatex prints no number and an empty List of Tables
    (reviewer u03/u06; base the same). Ours: one toccaption per non-starred caption; 1
  - TITLESECSPBRACE — (TITLESECSTAR round-2 review SF-A, synthetic; the round-0 census found no spaces around `=` and no
    `page=` key) a keyed `\titleformat` value braced with a space outside the braces (`page= { odd }`, `numberless= { false } `)
    keeps its inner spaces in keyval (keyval.sty `\KV@@sp@b`/`\KV@@sp@c`), so titlesec's suffix is `/ odd` and the call is
    dropped; `titlesec_sty.rs` trims every value after stripping its braces and defines the format (three titles differ from
    pdflatex). Fix: trim again only when the braces are the whole value; RED
    `sectioning-frontmatter/titlesec_keyed_spaced_brace_value_red.tex`; 1
  - TEXPARAMNUM — (TITLESECSTAR round-2 review P1; Perl the same, a KNOWN_PERL_ERRORS candidate) tex.web §479's "Illegal
    parameter number in definition" is never raised: `\def\y{#1}\edef\z{#1}` gives pdflatex 2 errors, ours and Perl 0
    (`latexml_core/src/binding/content.rs` ~:6880 `halve_param_tokens` keeps the token on purpose). titlesec without
    `explicit` meets it per title (`titlesec_format_parameter_without_explicit`, a partial pin at 2 of TeX's 5 errors). Fix in
    the macro-body scan, then raise that pin's count; census first; 1
  - INPUTCATCODE-BINDEXT — (SHARED with Perl, a TeX-fidelity gap; moved from v0.8.1 by the reach gate 2026-11-30) inside a raw
    package that changed `@`'s catcode, `\input{q.tex}` / `\input{p.sty}` still reads with `@` forced to letter: the
    binding-extension branch of `input()` (`latexml_core/src/binding/content.rs` ~:2335-2349, default `at_letter: true`; Perl
    Package.pm:2287-2288, :2346; TeX forces letter only for package loads, latex.ltx:18764). Census: 0 genuine witnesses in a
    10 % systematic sample (298,786 papers) and in popint125a_s10k (≤ ~30 corpus-wide at 95 %); flagged files set `@`
    themselves (cyracc.def, commands.tex), contain no `@` (axodraw's rotate.tex), are replaced by a binding (axodraw, epsf,
    amsgen), are read from a directory (already current catcodes), are input from a macro run in the body (jgdcode), or sit in
    a package the paper never loads (insdljs); an `\InputIfFileExists` variant found 0 in a subsample. Fix when demand appears (EASY): `at_letter: false` in that branch, binding dispatch and `\RequirePackage`/
    `\usepackage` unchanged; check the at-letter restore (mouth.rs ~:869) keeps a catcode the file sets. RED
    `loader/input_bindext_from_a_package_keeps_the_catcodes_red.tex`; 1
  - TRUEENDREADERS-FILE — (moved from v0.8.1 by the reach gate 2026-11-30; census REACH5: 0 in ~60k papers — of 820 `.tex` tails
    ending in a control word, 2 take an argument and both are `\let` targets) a constructor's read at the end of an `\input` file is
    neither abandoned nor reported: 0 Errors where pdflatex and Perl give 1 each, the text right; put constructor argument reads in
    TeX's "matching" scanner state, or report a `None` read at any file level; RED `required_reader_input_file_end_silent_red`; 1
  - TRUEENDREADERS-SCAN — (TRUEENDREADERS landed 2026-11-27: the required `read_arg` readers err at the true end through
    `gullet::read_required_arg`, OD #304; moved from v0.8.1 by the reach gate 2026-11-30; census REACH5: 54 `\scantokens` users in ~60k papers, the 3
    bodies ending in a control word end in `\noexpand`) a `\scantokens` pseudo-file's end stays quiet where TeX and Perl err
    (`\scantokens{\label}after`: 0 Errors, pdflatex and Perl 1 each; the text right); letting `note_missing_argument` err there changes
    the Until and token readers too (cprotect, `\everyeof` risk); RED `required_reader_scantokens_end_silent_red`; 1
  - CALCREALMISPLACED — (PGF1007 review, pre-existing on base; synthetic) `\setcounter{cc}{\real{2}}`, the braced
    `4pt*{\real{0.5}}` and `\def\half{\real{0.5}}` then `4pt*\half` are read silently ([2] [2.0pt] [2.0pt], 0 E) where calc errs
    twice on each ("Missing number", then "invalid at this point") and gives 0 (pdflatex 6 `!`); Perl [2] [0.0pt] [2.0pt], 1 W.
    `read_value` in calc_sty.rs takes `\real` at any operand; calc.sty:172-191 takes it only right after `*`/`/`, by name,
    unexpanded. RED `expansion-primitives/calc_real_misplaced_is_silent_red.tex`; 1
  - CALCGLUEREAL — (PGF1007 residual, pre-existing on base; synthetic) `\setlength{\parskip}{3pt plus 3pt * \real{1.5}}` gives
    `4.5pt plus 4.5pt` where TeX gives `4.5pt` (multiplying glue by a real drops its stretch; `apply_float_op` scales it); 1
  - CALCRATIODIGITS — (PGF1007 residual, pre-existing on base; synthetic) `\setlength{\x}{50pt*\ratio{\textwidth}{100pt}}` gives
    172.5pt where TeX gives 172.49985pt (calc's 6-digit ratio, calc.sty:208-234); 1
  - DEFERCAP — (DIGFATALMUTE review, pre-existing on base; synthetic) a held tag's deferred Error (an `\autoref` name's, cleveref's,
    glossaries') replays at its use after the build, so it never counts toward the error cap where TeX raises it, and replay drops
    it once the cap or a resource Fatal latched (`logger.rs` `DeferredDiagnostics::replay`): the guard repro's `\autoref` followed
    by 70 error lines gives F1 E101 `Fatal:TooManyErrors` with no `Error:undefined:\undefinedname` and no tally, where pdflatex
    reports it first and Perl digests the name eagerly (hyperref.sty.ltxml:373-387). RED
    `loader/deferred_error_before_cap_dropped_red.tex`; 1
  - RHAICAUGHTMUTE — (DIGFATALMUTE review N3; synthetic) a Fatal a Rhai script catches, whose key equals the document's own earlier
    Fatal, clears the document's Error mute (`unmute_errors_after_caught_fatal`); save and restore the mute around the Rhai call; 1
  - ALTKEYLOOP — (DIGFATALMUTE residual; Perl the same, Error.pm:362; synthetic) after a swallowed Fatal the Error count freezes, so
    an Error loop with alternating keys has no cap (only the `Error!` macro's consecutive-key branch breaks a loop); digestion ends
    at every top-level Fatal, so only a swallowed one reaches it; 1
  - OMLMATH127 — (ODTOOLS, OD #8) a math read of OML slot 127 (`$a\mathchar"117F b$`) gives the bare combining mark
    U+0361 where Perl gives NBSP + U+0361; the text reads (`\char127`, `\t{oo}`) match Perl. Other combining-mark slots
    (OT1 32) likely behave the same, not probed; decide against pdflatex's glyph; 1
  - XSLTFOREIGN — (INSERTXML review, pre-existing, Perl the same) foreign markup an `insertXML` chunk places loses its element
    in the HTML: `LaTeXML-picture-xhtml.xsl:185` (Perl `:186`) copies an `svg:svg` inside `ltx:rawhtml` without its root
    (a bare `<rect>`), and an `xhtml:span` directly in `ltx:p` keeps only its text (tag and class dropped); the XML is
    right. Trigger: a rhai `insertXML` of `<rawhtml><svg:svg><svg:rect/></svg:svg></rawhtml>` at a text point; fix the
    `copy-foreign` rule to copy the svg element itself; 3
  - MODELNSPREFIX — (INSERTXML) `model::get_namespace_prefix`'s non-probe branch (`model.rs` ~:646) inverts Model.pm:197-207
    and never warns; no caller today (the probe branch, which `append_tree` uses, follows Perl); 1
  - ROBUSTIFYOPT — (ROBUSTIFYCELL, Perl the same) `\newcommand\opt[2][o]{(#1,#2)}\robustify\opt` loses the optional
    argument: our `\newcommand` is a plain `macro:#1#2`, so etoolbox's meaning scan rebuilds a two-mandatory macro;
    pdflatex prints "(o,x)", ours "(x,…)". Synthetic; 1
  - IFPATCHABLEPAT — (ROBUSTIFYCELL, Perl the same) `\etb@ifpattern` is Perl's stub that always answers true
    (etoolbox.sty.ltxml:1181), so `\ifpatchable{\foo}{ZZZ}` takes the true branch where pdflatex (etoolbox.sty:1238-1246)
    takes the false one. Synthetic; 1
  - OD83 — OD #83 (DG 2026-11-15): keep digesting acmart's `\Description`, but report an error inside it as a Warning
    (acmart.cls:895 gobbles both arguments, so pdflatex never meets them; KNOWN_PERL_ERRORS #66 point 2). Census
    2026-11-30: 654 acmart papers mention `\Description`, 161 have it in a `.tex` file (1,045 occurrences, some in unused files or `\iffalse`); on main exactly
    1 Error is raised inside one (2607.21760's `\D1 … \D5`). RED repro `captions-floats/acmart_description_error_inside_is_a_warning_2607_21760_red.tex`
    (intended rows in its `% expect:`). Design ready (`~/data/pk_agents/main/agent_reports/2026-11-30_plan_OD83DESC.md` §5): demote only while the
    description constructor digests its arguments, make the error stub local there, or a later real use goes silent, and group the description's digestion
    so the stub ends with it (plan §5.3, probe p12); 1
  - DESCCAPBLOCK — (OD83DESC census) `\Description` in a minipage holding `\captionof{table}`, outside any float, warns
    "attached to the enclosing `<_CaptureBlock_>` … outside any figure or table", naming an internal element; the note is
    kept and referenced, nothing lost (2601.22440, 1 of 161 papers; RED repro
    `captions-floats/acmart_description_in_a_captionof_minipage_names_its_host_2601_22440_red.tex`); 1
  - PDFIMGRES-POST — (D4 UNITS) post's px hints read a raster stating no density at 72 dpi, not at the document's
    `\pdfimageresolution`, which the engine's box follows since D4 UNITS: `\pdfimageresolution=300` with a densityless
    200-pixel PNG boxes at 48.18pt as pdflatex, but the `<img>` gets 267 px where 64 is right. Needs the value carried
    per graphic (an attribute: a schema change); synthetic; 3
  - IMGREUSE — (D4 UNITS) pdfTeX reads an image file once and reuses its box; our sizer reads it at each inclusion under
    the `\pdfimageresolution` then in force: the same PNG under `=300` then `=96` gives pdflatex 48.18pt twice, ours
    48.18pt then 150.56pt. Since IMGONEDPI (#1113) the resolution Warning is read-once, keyed by the resolved path plus
    `decodearray` and `interpolate`, but the size is still recomputed per inclusion, and pdftex.def keys by the name as
    written: `{a.png}` then `{./a.png}` warns twice there, once here (`{a}` then `{a.png}` warns once in both);
    synthetic; 1
  - XIMAGEBBOX — (D4 UNITS) `\pdfximagebbox` of a raster is 0pt in pdfTeX (pdftex.web:11416-11426); ours is its pixel
    box at the resolution pdfTeX would size it at (`\pdfimageresolution` where the stated one is ignored; `pdftex.rs`
    `ximage_pages_and_box`); synthetic; 1
  - IMGREADONCE-GAPS — (IMGONEDPI review S2, suspected, and its delta's answer 4, by reading; unprobed) the sizer's
    read-once Warning would miss two shapes: a first inclusion
    inside a quietly printed piece (`print_quietly`, `rehearsal.rs` ~:470-509: a mark, an e-mail label) sets the read
    flag but drops the Warning, so the file is never warned about; a `\setkeys{Gin}{interpolate}` default set after a
    plain inclusion is not in the call's options, so the read key misses what pdftex.def's `\Gin@attr@hash` sees (one
    Warning where pdflatex gives two). The post test has no trim/clip case either (header-only PNG fixtures; the crop
    site measured right by the reviewer: 200x150 px, a 267x200 hint); synthetic; 1
  - CROPXDENSITY — (D4 UNITS review N5, pre-existing) `transform_raster_inplace` (latexml_post `graphics.rs`) crops at
    the x density on both axes, so a raster whose x and y densities differ is cropped wrongly on y; synthetic; 1
  - LOCALVSTREE — (D4 UNITS) `\includegraphics{example-image}` with only a local `example-image.png`: pdflatex takes the
    tree's `example-image.pdf`, since graphics.sty tries each extension across every path, the tree included, before
    the next (graphics.sty:206-208); we take the local PNG, asking kpathsea only when the source folder has nothing;
    synthetic; 1
  - EXIFNEG — (D4 UNITS advisor check) a JPEG whose Exif resolution is negative (numerator at or above 2^31) is a
    pdfTeX Fatal, "invalid image dimensions" (pdftex.web:34493); ours reads it as 72 dpi with no Error; synthetic; 1
  - PNGPHYSFAR — (D4 UNITS advisor check) `stated_raster_resolution` (`latexml_core/src/util/image.rs`) reads the first
    256 KiB and needs every chunk before `pHYs` inside it: a `pHYs` behind a 300 KB chunk is missed (pdflatex 144.54pt,
    ours 602.25pt and 800 px; base 433.62pt and 600 px). Fix: walk the chunks by seeking past their data; synthetic; 1
  - CONTENTROUTE — (D4 UNITS advisor check, pre-existing) post routes a graphic to its converter by extension, not by the
    content `graphic_content` reads: a PNG named `.pdf` goes through mutool to a 150x75 SVG where its box gives 267x133,
    and a PDF named `.png` is copied as is, a broken `<img>` counted by one Warning; synthetic; 3
  - D4FRAC-S2 — (D4FRACREL review S2; kept by the advisor and Gemini, `ADV_D4FRACREL_r2_2026-12-01.md`) batch 3a
    withholds every box a transform sets, size-preserving ones too: `\adjustbox{valign=t}{\includegraphics[width=
    0.45\linewidth]{a}}` twice, `\rotatebox{0}` and `\reflectbox` state nothing and are counted, where the base wrote a
    width; batch 3b's fold restores them; render-inert (no stylesheet reads `--ltx-panel-*` yet); synthetic; 1
  - D4FRAC-P1 — (D4FRACREL review P1, #887; base the same) `\subcaptionbox{a}{\scalebox{0.5}{\includegraphics[width=
    0.9\linewidth]{a}}}\hfill\subcaptionbox{b}{…0.45…}` sizes the panel before the scale (0.9) and sets two rows where
    TeX sets one; synthetic; 1
  - D4FRAC-P2 — (D4FRACREL review P2, batch 2a) `\subfloat`s of absolute `width=3cm` inside `$\begin{array}…$` get
    `panelline=1` (`figure_mixed_content` S0.F1's 0.247); synthetic; 1
  - D4FRAC-INLINE — (D4FRACREL advisor and round-3 report, Gemini D4FRACREL.6; the batch 3c gate) the inline test reads
    the whole paragraph, not the graphic's TeX line: `\textbf{(a)}\\ g\\ \textbf{(b)}\\ g` loses its line and
    `g\\ \textbf{(a)}\\ g\\ \textbf{(b)}` gives 0.8 then nothing (INLINE-LINE); `g[0.8\linewidth]\par Legend:
    \includegraphics[height=1em]{i} foo` makes its float inexact (INLINE-EXACT); `See \href{u}{\includegraphics[width=
    0.4\linewidth]{a}}` states 0.4 and a line (`ltx:ref` counts as a word, so it cannot simply be climbed), and the
    non-word wrappers `ltx:del` (`\cancel`, verified by the main session), `ltx:anchor` (`\hypertarget`) and
    `ltx:glossaryref` (`\glslink`) are not climbed (INLINE-HREF). INLINE-LINE and INLINE-EXACT drop values the base
    wrote; INLINE-HREF and the unclimbed wrappers write a 0.4 new in #1115; all render-inert (no stylesheet reads
    `--ltx-panel-*` yet); synthetic; 1
  - D4FRAC-FOLD — (D4FRACREL advisor; batch 3b) a stated `\resizebox` width should make its content stated (the fold),
    the mirror case `\reflectbox`; adjustbox's lost `width=` scale is its own row, ADJBOXWIDTH in v0.8.2; synthetic; 1
  - D4FRAC-DECLARED — (D4FRACREL advisor; before batch 5) `\resizebox{0.4\linewidth}{!}{tabular}` beside a graphic, and
    `subfigure{0.48\linewidth}`/`subtable{w}` of words or a tabular, state no fraction; synthetic; 1
  - D4FRAC-CSS — (D4FRACREL advisor; batch CSS) the sizing CSS's rule 3 must exclude `.ltx_transformed_outer`;
    synthetic; 1
  - D4FRAC-ROWS — (D4FRACREL review P3/P4, Gemini D4FRACREL.5 T6 and .6; pre-existing except the 0.6, new in #1115
    and render-inert) `\scalebox{0.5}{\begin{subfigure}
    {0.8\linewidth}…\end{subfigure}}` and `\resizebox{\linewidth}{!}{…}` of two `subfigure{0.6\linewidth}` split the
    sub-figures out of the transform when the DOM is built (the latter states 0.6 where TeX gives 0.5);
    `\makebox`/`\framebox`/`\mbox`/`\fbox` panels beside a graphic go to a second row (`panelcols=1`) where TeX sets one
    line, and `arrange_panels`' row `<p panelwidth>` keeps its width while only the grandchild is stripped;
    `\scalebox{-1}` writes a negative box width where TeX's is positive (likely Perl-origin, unchecked); synthetic; 1
  - CHARFFFE — (CHARNONBMP review) `\char"FFFE`/`"FFFF` raise the D-42 Warning "kept as U+FFFE" but the XML drops the
    character (not an XML character): treat them as surrogates are treated, or say "dropped"; synthetic; 1
  - CHARDOUBLEDIGEST — (CHARNONBMP review) the D-42 Warning counts digestions, not occurrences: a `\section` title is
    digested twice (2 Warnings where pdflatex has 1 error), tabularx's trial runs likewise; synthetic; 1
  - DELCODEREAD — (CHARNONBMP writer) ``\delcode`A="161301 \the\delcode`A`` gives 4865 here, 1446657 in pdflatex;
    synthetic; 1
  - CHARGUARDPIN — (CHARNONBMP review NIT) `cluster_fontmap`'s `char_font_decode` fixture now raises 2 Warnings by design;
    pin them (2 × `Warning:unexpected:\char`); synthetic; 1
  - CHARMARKSPLIT — (CHARNONBMP review, pre-existing) the frontmatter mark reader takes a `\char` number's trailing
    digits for an affiliation mark when the `\char` ends an `\author` argument: `\author{Au\char65}` gives
    `<personname>AuΣ</personname>` (base and head) with 2 frontmatter content Warnings, `\author{Au\char"2713}` gives
    `AuΓ` and no D-42 Warning; followed by a space the code is kept. Fix: the mark reader must not split a `\char`'s
    number; synthetic; 1
  - MATHCHARVANISH — (CHARNONBMP writer) `$\mathchar"20AC$` comes out as an empty `<p/>` with no message: the formula's
    math element is dropped. pdflatex has 0 errors and prints nothing either (cmr10 has no slot "AC: a "Missing
    character" log line), so no content is lost against TeX; keep the formula's (empty) math element; synthetic; 1
  - APAFIRSTFULL — (APAYEAR review) an old apacite or theapa first citation prints the short author list; pdflatex
    prints the full list at an entry's first citation (with natbib's longnamesfirst row); old apacite `.bbl`s are rare
    (0 of 15k sampled papers pair apacite with `\BCAY`); synthetic; 3
  - APABIBLABEL — (APAYEAR review) an old apacite `.bbl` reference list labels entries "Author (Year)" in bold where
    pdflatex prints no label (before APAYEAR it printed "(1)", also not pdflatex's); witness 1407.4240; 1
  - CITEPUNCTEMPTY — (APAYEAR review) theapa's `\citepunct` set empty or to a space falls back to "," (crossref.rs:2345);
    pdflatex prints "2001 Roe" or "2001Roe"; synthetic; 1
  - LETBCAYCITEAUTHORYEAR — (APAYEAR review, Rust-only) natbib with `\let\BCAY\citeauthoryear` prints
    "(1 Roe Roe Roe (Roe) 1999, )"; pdflatex and Perl print "(Roe, 1999)"; synthetic; 1
  - FULLCITEAAND — (APAYEAR review) theapa's `\fullciteA` prints "&" where pdflatex prints "and"; synthetic; 1
  - APACITEYEARPAREN — (APAYEAR review) apacite `[BCAY]`'s `\citeyear` prints "1999" where pdflatex prints "(1999)";
    synthetic; 1
  - APANOBCAYERR — (APAYEAR review, diagnostic) TeX Live's apacite without `[BCAY]` on an old `.bbl` errs 4 times in
    pdflatex; ours 0; synthetic; 1
  - NATUSERBCAY — (APAYEAR review, diagnostic) natbib alone with an author's three-argument `\BCAY`: pdflatex errs once,
    ours 0; synthetic; 1
  - TOCROBUSTCITE — (APAYEAR review r1, note) a table of contents placed before a `\citepunct` change shows the changed
    separator; TeX re-reads the robust `\cite` from the `.toc` with the default; synthetic; 1
  - LFNAME — (REG423B writer) `\includegraphics{a^^Jb.png}` looks for `ab.png`; pdflatex reads the name with its newline;
    synthetic; 1
  - FIFOHANG — (REG423B writer) a FIFO named as a graphic hangs post until the timeout (pdflatex blocks too);
    synthetic; 1
  - URLCHARS — (REG423B writer, Perl-shared) a `#` or `?` in an image name is not percent-encoded in the link, so the
    browser reads a fragment or a query (OD #1192 covers the `:` case only); synthetic; 1
  - PCTNAME — (REG423B review) a `%` in a figure name reaches ImageMagick and mutool, which read it as a printf-style
    output pattern (`.f%d.tmp` becomes `.f0.tmp`, confirmed for ImageMagick): a stray file is left and the converter's
    output check fails; the figure's loss is suspected, not yet shown end to end; synthetic; 1
  - GRAPHICSPATHDOLLAR — (REG423B review) an unconfined `\graphicspath{{$DIR/}}` is not expanded where pdflatex expands
    it through kpathsea; synthetic; 1
  - NATCITESTARCTRL — (REG423A) `\citet*` or longnamesfirst with a control character in a natbib label's full-author
    part: pdflatex 1 Error, ours 1 Warning (the character dropped); synthetic; 1
  - LATIN1LABEL — (REG423A) a latin1 raw byte 0x85 in a label's full-author part: pdflatex is silent under `\citet` (3
    Errors under `\citet*`), ours 1 Error (before REG423A too); widen the meaning test to inputenc's
    `\@inpenc@undefined`; synthetic; 1
  - PDFSTRSETTERS — (REG423A) other frontmatter setters in PDF strings (`pdfkeywords={\keywords}`) run inside the
    expansion the same way, and the expansion's own `\let\footnote\@gobble`/`\let\thanks\@gobble` hit the definition
    lock; no visible harm found yet; synthetic; 1
  - PDFAUTHORERRS — (REG423A, diagnostic) article with `pdfauthor={\author}` or `pdftitle={\title}`: pdflatex 15 Errors,
    ours 0 (Perl and v0.8.0 silent too); synthetic; 1
  - SIDEWAYSLINE — (D4 2a review) a `sidewaysfigure` states no `panelline` where TeX's line is 550/345 = 1.594, a true
    value the base wrote; FIGURE_MODEL's batch ROTATE plans the rotated page; synthetic; 1
  - WRAPINLIST — (D4 2a review) a wrap float inside an itemize states no line (TeX 0.464); synthetic; 1
  - NOTESLISTLINE — (D4 2a round 1) a list holding no panel (an itemize of notes after the panels) also withholds the
    float's true line (perfect-kernel figure_mixed_content S0.F3); option: mark the widths stated inside a moved list
    and withhold only those; synthetic; 1
  - DOCSTYLEGRAPHICX — (D4 LINE round 1, diagnostic) `\RequirePackage{graphicx}` before `\documentstyle`: pdflatex errs,
    ours converts with 0 errors; synthetic; 1
  - WRAPFLOATLINE — (D4 2a writer) `\begin{wrapfloat}{figure}{l}{0.5\textwidth}…` (and a `\newfloat` type's
    `wrap<type>`) states no `panelline`: its float begins in `after_digest_begin`, after the width is read, so no wrap
    tokens are kept (wrapfig_sty.rs `{wrapfloat}`); a cheap `declare_panel_width` sibling had no effect. Fix: read the
    type, then the width with the float begun between, or keep that argument's tokens unconditionally; synthetic; 1
  - WRAPSTUFFLINE — (D4 2a writer) wrapstuff's `\begin{wrapstuff}[type=figure,width=0.4\linewidth]` states no line: its
    width is a keyval, not a positional `declare_panel_width` argument, so no tokens are kept; synthetic; 1
  - ABSHEIGHTLINE — (D4 2a writer) a relative-width graphic beside an absolute `height=`
    (`width=0.5\linewidth,height=3cm`) states no line (conservative: the height is no multiple of the line), though
    TeX's line is 1; synthetic; 1
  - IFFILEPIPE — (NASTYFIND writer) latex.ltx answers `\IfFileExists{|x}` true for any `|`-led name (a `|` head is
    taken as an existing pipe without a test, `\IfFileExists@@`); we and Perl answer false
    (`\IfFileExists{|nosuch}{Y}{N}`: pdflatex `Y`, Perl and ours `N`, Perl re-run by the DOCS1201C reviewer); synthetic;
    1
  - UNREADABLEY — (NASTYFIND writer and review S4) an unreadable (mode 000) file answers `\IfFileExists` Y, where
    pdflatex answers N: `is_readable_file` tests existence only (any name, pre-existing); synthetic; 1
  - LSTNAMEOT1 — (NASTYFIND writer) `\lstinputlisting{a>b/l.txt}` prints the file name (`toccaption`/`dataname`) where
    pdflatex prints none, and prints it in OT1 (`a¿b/l.txt`); synthetic; 1
  - ATATINPUTQUOTE — (NASTYFIND round 1) plain `\@@input " x;y" `: pdflatex errs 3 times (file not found); we give 0
    errors and read nothing (the name stops at the blank inside the quotes, a lone `"`). Option: the reader carries a
    quoted name across blanks and warns on an empty name; synthetic; 1
  - RAISEDSCRIPT — (PHANTOMIDS writer) `\raise0.65pt\hbox{$…{}^{-}$}` loses its raise when the script is rebuilt (as
    v0.8.0; the dual kept it only by accident); 1712.07932's formula `$\raise 0.65pt\hbox{$\kern-2.0pt\phantom{.}{}^{-}$}
    \kern-2.0ptE$` (probe `scratch_PHANTOMIDS/probes/s01_raise.tex`); reach unknown; 1
  - PHANTOMSCRIPTNEIGHBOUR — (PHANTOMIDS review) a moved phantom whose other neighbour is the script itself becomes
    spacing (the grammar rebuilds the script); `\mathstrut` there leaves nothing; as v0.8.0; synthetic; 1
  - PHANTOMOPSCRIPT — (PHANTOMIDS review, since v0.8.0) `\operatorname`, `\mathop` or `\mathrel` around a boxed phantom
    and script draws the script small on the baseline, not raised, with a doubled invisible apply; synthetic; 1
  - CVPRCAPTIONOFCOVER — (VGTCTEASER writer) a CVPR `\captionof` inside a `{center}` that also holds text is not moved
    into the cover, so it stays after the abstract where the PDF prints it before; 0 errors either way; the CVPR
    `\twocolumn[{\maketitle\begin{center}…\captionof…}]` teaser idiom is common (2303.05007, 2312.02238): reach
    unknown, census before ranking; 1
  - VGTCSUBFIGS — (VGTCTEASER review, as v0.8.0) the 2006 vgtc teaser's sub-figures sit beside the teaser figure, not
    inside it, where the PDF prints them as parts of Figure 1 (1803.04612, 1311.6996; guard row
    `titlefig_vgtc2006_centred_subfigure_teaser`); 1
  - CREFMATHNAME — (run-423 mechanism study, Perl-shared, pdflatex clean) a cleveref name holding math errs
    (`\crefname{section}{$\S$}{…}`; repro `scratch_advRUN423MECH/min/t12.tex`); at most 17 papers; 1
  - LTCAPTOPRULE — (run-423 mechanism study, Rust-only: Perl and pdflatex clean) a longtable whose caption row is
    followed by `\toprule` under `>{\centering}m{…}` columns raises `\noalign cannot be used here`; one sampled paper;
    repro `scratch_advRUN423MECH/min/t7.tex`; 1
  - PREAMBLELOGO — (SALTA advisor; Perl the same, re-run by the DOCS1201C reviewer) a preamble `\def\LaTeX{MINE}` after
    `\documentclass` is refused by the lock, silently: we and Perl print the logo where pdflatex prints "MINE" (r12,
    `\def\LaTeX{\let\salta\relax}\LaTeX…\salta`, is the erring sibling: 1 Error, `\salta` undefined, as Perl). 16 of
    the 18 sampled after-class redefinitions of `\LaTeX`/`\LaTeXe` (10,547 papers) are kern logos the lock's logo
    improves; what the other 2 print is unchecked — if visible text other than the logo, a silent loss of a few hundred
    papers that belongs in v0.8.1; 1
  - PRECLASSLOCK-PRINTS — (SALTA2 residual h, Gemini SALTA2 edge B, review R2-N1; base the same) three shapes print
    the binding where pdflatex prints the definition the author made before the class: a global definition in a group
    (`\begingroup\gdef\LaTeX{X}\endgroup\documentclass{article}…\LaTeX`, pdflatex "X"); a `\let` then a definition
    (`\def\mytitle{X}\let\title\mytitle\def\title{On Widgets}\documentclass{article}…\title` prints "X", pdflatex "On
    Widgets"); a robust `\let` after a yield (`\let\LaTeX\fveLaTeX`: its wrapper goes through `install_definition`, not
    `let_i`'s plain path, so the binding comes back at the class); synthetic; 1
  - PLAINCUEPARS — (SALTA2 review, pre-existing) a plain paper routed to LaTeX by a bare cue runs its paragraphs
    together: `\iffalse\documentclass{article}\fi Para one.\par Para two.\bye` gives "Para one.Para two." in one `<p>`
    (pdftex: two paragraphs); NOPRELOADFORMAT's first step (the route test strips `\iffalse…\fi`) cures this shape;
    synthetic; 1
  - PDFHEADJUNK — (Gemini D4UNITS.3) pdflatex accepts a PDF whose `%PDF` header follows a newline (200.7495pt x
    100.37474pt, 0 errors); we do under a `.pdf` name, but `image::graphic_content` looks for `%PDF` at byte 0 only under
    any other name (a `\DeclareGraphicsRule` extension); synthetic; 1
  - AMSTEXVSPACE — (AMSTEXW batch) `\vspace{3truemm}` in an AmS-TeX `\pmatrix` row is undefined: amstex.tex:512's
    `\matrix` runs `\vspace@`, the amsmath-binding forms the pool uses do not. Minimal `\input amstex $$\pmatrix 1&0\\
    \vspace{2pt} 0&1\endpmatrix$$ \bye` (amstex 0 errors; ours 1 Error). Witness q-alg9501008; 1
  - AMSTEXHCORR — (AMSTEXW batch; Rust-only, Perl reads `{Dimension}`) the AmS-TeX pool reads `\hcorrection`,
    `\vcorrection`, `\pagewidth` and `\pageheight` with a bare `Dimension`, but amstex.tex:142-146 takes an undelimited
    `#1`: `\input amstex \hcorrection{36pt} x \bye` prints "36pt x" with a Warning, where pdftex prints "x"
    (gr-qc9311036). Fix: `{Dimension}`, as Perl; 1
  - THEAPAEMPTYNOTE — (THEAPAROBUST writer; cosmetic, record only) `\citeA[]{a}`: pdflatex prints "Smith et al. (2001,
    )" (theapa prints `\BBN` before an empty note), ours "(2001)"; probably keep ours; 1
  - NATBIBPUNCT — (THEAPAROBUST review P1; Perl the same by reading) natbib's `\bibpunct` is global in TeX
    (natbib.sty:292-294 `\gdef`) but local in ours (natbib_sty.rs:1212) and Perl's (natbib.sty.ltxml:410-421):
    `{\bibpunct{(}{)}{:}{a}{,}{,}[\x].}` then `R [\y]` prints ";" where pdflatex prints ":"; synthetic; 1
  - CITEALPCELL — (THEAPAROBUST review P2, confirmed by the DOCS1201E review; Perl 0.8.8 the same: a KNOWN_PERL_ERRORS
    entry to write with the fix; reach not measured) natbib's `\citealp` in a tabular cell loses the space after the
    author's comma: `\begin{tabular}{l}x \citealp{b}\end{tabular}` prints "Roe,1999" where pdflatex prints "Roe, 1999";
    outside a cell, and `\citep` in a cell, keep it; theapa's `\citeR` inherits it; 1
  - THEAPANOCITE — (THEAPAROBUST review P3, suspected) theapa's robust `\nocite` (theapa.sty:417) is the kernel's
    expandable macro here (latex_constructs/sect11.rs:1223): under `\protected@edef` the key is marked when the edef
    runs, even if the stored macro is never used; invisible with a hand-written `thebibliography`, so confirm with a
    `.bib` run; 1
  - THEAPAVERBATIM — (THEAPAROBUST review P4) theapa_sty.rs:99-101 calls its `\citepunct` one-liner verbatim, but
    theapa.sty:53-62 ends its lines without `%`, so pdflatex typesets spaces the one-liner drops (HTML collapses them,
    no visible difference); correct the comment; 1
  - JOVCITEHEADRES — (JOVCITEBCA reviews; OD #88's residual) a refused `\cite`'s label macro whose head is defined only
    after the first citation (`head_defined_after_first_cite`) or never (`head_never_defined`,
    `head_never_defined_after_empty_group`; RED repros in `tools/perfect_kernel/repros/index-bib/labelhead/`) is not
    run, silently, where pdflatex errs; a `\let` in the refused body ends the scan (Gemini JOVCITEBCA.2, pre-existing);
    the skip between definitions passes a space-meaning name (`\hook` let to `\@sptoken`) without the same-run check and
    does not end the run on it (rounds 3-4 review P1, suspected); and an `\edef`/`\xdef` label body, which TeX expands
    at the `\cite` (an undefined name errs there), is scanned raw (P3); synthetic; 3
  - INPUTIFEND — (INPUTHLINE review; base the same; re-measured by the main session) a file that ends inside an open
    conditional: with `ifend.tex` = `X\iffalse`, `C \input{ifend} no \else yes \fi D` gives pdflatex 3 errors (an
    incomplete `\iffalse` at the file's end, an extra `\else`, an extra `\fi`) and "C X no yes D", ours 1 Error and "C X
    no D"; synthetic; 1
  - FILEHOOKDEPRECATED — (INPUTHLINE review; base the same) lthooks' "Generic hook 'file/after/rows.tex' is deprecated"
    Warning is not emitted for the old generic hook name; 1
  - INPUTENDDIGEST — (INPUTHLINE review N3, not reproduced) `content::input_file_ended` digests the file-hook pop
    through `stomach::digest`, which drains queued comments into a list the caller drops: a `--comments` comment queued
    exactly at a file's end would be lost (a prefix pending there is cleared, as TL 2025 pdflatex clears it; Gemini
    INPUTHLINE.2); 1
  - INPUTHLINEPERL — (INPUTHLINE review; Perl-origin, a KNOWN_PERL_ERRORS entry once root-caused) after a file that ends
    a table row, Perl 0.8.8 raises 3 errors, with `border="l r tt"`, on `\input rows \hline` (TeX's `\input`; pdflatex 0
    in the TL 2025 and the 2020-02-02 kernels) and on `\input{rows}\hline` (TL 2025 pdflatex errs too, the pre-2020
    kernel does not); ours sets one row and the rule in both; 1
  - INPUTEVERYEOF — (INPUTHLINE review NIT 4; error-only path, no witness) `gullet::close_mouth`: when a marked `\input`
    mouth is closed, not forced, before it runs dry (the `\everyeof` insurance path), the digested file-hook pop runs
    before the `\everyeof` payload, where TeX reads the payload inside the file and then the pop; 1
  - JOVCITEBCA3 — (JOVDOC round 1, the JOVCITEAHANG sibling; a silent loss, no known paper: the census papers that
    load jovcite have no live `\citeA`) after a raw jovcite `\citeA{key}` leaves `\BCA` as `\relax`, a later locked
    `\cite` runs the refused label macro and the label loses its year, with no Warning; RED repro
    `index-bib/jovcite/jovcite_citea_then_cite_keeps_the_year_red.tex` (reduced model in
    `index-bib/jovcite/jovcite.sty`); witness 2202.08103's own jovcite.sty; not one seam in the cite binding; 1
  - DOCMUTEAPPEND — (JOVDOC round 2 row 22; the base drops the X too, and "After. ENDHOOK" with it) docmute plus a
    body `\g@addto@macro\document{X }` and a preamble `\enddocument` wrapper: pdflatex prints "Before. X Child text.
    After. ENDHOOK" (docmute's renewed `document` runs the appended text); we print no "X": our docmute binding skips
    the child's `\begin{document}` raw; synthetic; 1
  - HOISTRELIMITS — (#1117, OD #282's limits; Gemini HOISTRE.1, the HOISTRE report §7 question 1) a package LaTeXML
    loads on demand inside a group (an autoload, the late natbib load) acts as a top-level load, so (a) it overwrites
    an author's earlier global definition of a name it defines, where pdflatex has no such load (the author's preamble
    `\usepackage` keeps the definition; `\theoremstyle` without amsthm is undefined): kluwer `[numreferences]` with a
    global `\def\bibfont{OUTERFONT}` and a local `\def\bibfont{}` in `thebibliography` gives base "OUTERFONT", head
    ""; amsthm with a global `\def\proofname{OUTERPROOF}` and, in a group, a local `\def\proofname{Proof}` and
    `\theoremstyle{plain}` gives head "Proof" (amsthm's `\proofname` and natbib's `\bibfont` are unconditional in the
    bindings, so a level-0 load gives the same); and (b) values the load re-sets still pop with the group, since
    only meanings are hoisted; revisit with a level-0 load if a witness surfaces; synthetic; 1
  - IEEETECHNOTETWOCOL — (LTERRPRE review P1, invented content) IEEEtran `[technote]` with a redefined `\twocolumn`
    prints its block at `\maketitle`, where pdflatex prints none (IEEEtran.cls:4769-4770 calls no `\twocolumn` under
    technote); synthetic; 1
  - IEEEPEERPANEL — (LTERRPRE review P3) under `[peerreview]` the panel page stays one column after
    `\IEEEpeerreviewmaketitle`, where pdflatex goes two-column; layout only; 1
  - REVTEXNOLONGTABLE — (LTERRPRE review P4, Perl the same: revtex4_support.sty.ltxml:27 always loads longtable)
    REVTeX without `\usepackage{longtable}` converts a longtable where pdflatex errs (environment undefined); 1
  - DUMPNEWNONE — (WRCLINC #1125) a dump writes `V <key> N` for a key that was absent before the format load, where
    Perl writes nothing (TeX_Job.pool.ltxml:162); the reader never applies `N` (dump_reader.rs:374); 1
  - OPENOUT16 — (#1125 review, Perl the same) `\openout16` and `\openout-1` are "! Bad number" in pdflatex, the text
    going to the log; we and Perl write a virtual file; `\write18` lacks pdflatex's `runsystem(…)...disabled.` line; 1
  - OPTIONCLASH — (#1125 review) after an ar5iv/latexml.sty preload, a document's `\usepackage[localrawstyles]{latexml}`
    logs no "Option clash" Info, where Perl does; 1
  - RAWLOADERRRESTORE — (#1125 review, suspected, unprobed) the raw definitions load skips its restore of
    `INCLUDE_STYLES`/`INTERPRETING_DEFINITIONS` on an early error return (content.rs); if a caller swallows the error,
    raw loading stays on for the rest of the document; 1
  - KLUDGECOLOR — (#1127 review) `new_script_node` drops the colour from the script node, so tokens moved by the
    kludge emit their own `color="#000000"` where Perl keeps it on the script node; renders the same; 1
  - KLUDGEPHANTOM — (#1127 review, suspected) `parse_phantom` restores the unparsed flag, so a one-item failed argument
    inside a phantom is marked but never kludged; harmless; 1
  - MULTICOLHDR — (#1128 review, two SHOULD-FIX) `multicols` sets `\col@number` after its optional `[header]` is
    digested, so the header sees 1 where pdflatex sees N (a longtable in the header logs no Info where pdflatex errs),
    and multicol's column Warning and Error say "at Anonymous String" (multicol_sty.rs:72-81); run
    multicol.sty:145-159 as TeX at the start of `\begin{multicols}`; synthetic; 1
  - DOUBLECOLNUM — (#1128 review) `\doublecol@number` stays 0 inside multicols (multicol.sty:230-232 sets 2N plus
    `\mult@rightbox`); readers tcbbreakable.code.tex:282, footmisc.sty:324, multicol's nesting test :176; 1
  - REVTEXMULTICOL — (#1128 review) REVTeX with multicol stops pdflatex at `\begin{document}` with the class's own
    Error, "The multicol package cannot be used with revtex4-2" (`\incompatible@package{multicol}`: revtex4-2.cls:6455,
    revtex4-1.cls:6434, revtex4.cls:4257); ours is silent and now counts the columns; 1
  - MULTICOL0MARK — (#1128) `multicols{0}`'s pagination marker reads `start_0_columns` while the count is 2; 1
  - TWOCOLCOLNUM — (LTERRSEV round 1) `article[twocolumn]` leaves `\col@number` 1 where pdflatex gives 2, and
    multicol's "May not work with the twocolumn option" Warning is missing; 1
  - AAV8AFTERBIB — (#1130 review) aa v8.x `{longtab}` in a `onecolumn` or `referee` document: the class sets the
    tables at `\end{thebibliography}` (`\Finlongtab`, 1403.1122's aa.cls:1812) and then runs `\twocolumn`, so the text
    after the references is two-column in pdflatex (a longtable there errs); the binding sets each table in place and
    stays one-column — a missed true longtable message, and appendix figures laid out against a one-column page. Fix:
    once a `{longtab}` occurred, run the class's `\twocolumn` at `\end{thebibliography}`; 1
  - AAREFEREEPANEL — (#1130 review) the aa panel page ignores `referee` (`aa_cls.rs:58` reads only `onecolumn` and
    `twocolumn`): `\documentclass[referee]{aa}` with three 150pt subfigures in a figure gets a two-column page, one
    panel per row, where pdflatex is one-column, three across; 1
  - AAONETWOLAST — (#1130 review) aa v8.1/v9.1 given both `onecolumn` and `twocolumn` (in either order, also with
    `referee`) is two-column in pdflatex (`\ProcessOptions` runs in declaration order, and geometry inherits the global
    `twocolumn`); v6.1/v7.0 are one-column; our flag reads `\if@onecolumn` alone; 1
  - AASTEXBIBRESTORE — (#1130) AASTeX 5.x `preprint2`'s return to two columns at the bibliography after a one-column
    `\appendix` is not followed (aastex.cls 5.2:2057-2059, `\clear@thebibliography@page`): a longtable after the
    bibliography errs in pdflatex, ours logs nothing — a missed true message only; 1
  - AALONGTABN — (#1130) aa v5-v7 `\longtab{N}{…}` in place does not set the table counter to N (aa.cls v7.0 :962-963);
    Perl drops N too (aa_support.sty.ltxml:225); 1
  - EXTCONDCOUNT — (AALONGEXT review) the extension test's `\if…\fi` count (`content.rs` `conditional_steps`,
    `read_code_lines`, shared by `loads_itself` and `file_declarations`) counts any control word starting with `if` as
    an open: `\let\x\iftrue`, `\string\ifx` in a message, `\expandafter\let\csname ifmine\endcsname\iffalse`, or
    `\ifthenelse` keep it above zero, so a real top-level `\endinput` followed by a trailer `\fi` is read past and a
    load in the trailer makes a copy an extension. Also `\def\x{longtable}\RequirePackage{\x}` is not seen (a documented
    limit). No census paper of either shape; 1
  - AAV9BODYSCOPE — (AALONGEXT) aa.cls v9 runs the deferred `\longtab` bodies in turn in one `\AtEndDocument`, so an
    ungrouped declaration in one reaches the later ones (2001.05891's `\longtab[3]{\tiny{…}}`: tables 4-29 at `\tiny`
    in pdflatex, normal size here), and a `\gdef` or global step in a body reaches no text in the class but the text
    after it here, because the binding sets each body in place, grouped; 1
  - AAV7NUMGROUP — (AALONGEXT) aa.cls v7.0's in-place `\longtab{N}{…}` (`\onecolumn#2\twocolumn`, 1402.5526's :962-963)
    runs the body ungrouped, so its declarations hold for the rest of the document (pdflatex "After[def, size 9,
    flag]"); the binding's `\lx@aa@longtab@number` keeps them inside braces; 1
  - AALONGCAPTION — (AALONGEXT) A&A long-table captions read "Table 1:" where pdflatex prints "Table 1." (aa.cls
    `\aa@longtableheadcaptionfont#2.`, v9.4 :217-222; aalongtable.sty's `\LT@makecaption` likewise); no content lost; 1
  - AAFOOTNOTESIZE — (AALONGEXT) `\footnotesize` in an aa document reads `\f@size` 8 where pdflatex reads 9 (aa.cls
    v8.1, v9.4); 1
  - LTMISSEDINFO — (AALONGEXT review, base the same) a longtable in a two-column mnras (default) or elsarticle `[5p]`
    document logs no longtable message where pdflatex errs, and AASTeX 6/6.31 `[twocolumn]` reads `\if@twocolumn` "two"
    where pdflatex reads "one" — missed true messages, no false ones; 1
  - ROWCOLORLEAK — (issue 1131 review) a `\rowcolor` in a math `array` nested in a tabular cell leaks to the cells after
    it: `\begin{tabular}{cc} j & $\begin{array}{cc} x & y\\ \rowcolor{blue} u & v\end{array}$ & k\end{tabular}` gives
    "k" a blue text background, pdflatex none (colortbl.sty:119-128 `\CT@start`/`\CT@end` save and restore
    `\CT@row@color` around each table; ours saves only the rule colours, and a math array runs no
    `\@tabular@row@after`); base the same. Wider than a math array in a cell: in a plain text tabular,
    `\begin{tabular}{p{2cm}l} cellA & cellB \\ \rowcolor{red}cellC & cellD \\ cellE & cellF \\ \end{tabular}`
    gives the third row's cell contents (`cellE`'s `p{}` block, `cellF`) `backgroundcolor="#FF0000"`; pdflatex
    colours row 2 only; 1
  - ROWOVERCOL — (issue 1131, suspected) `\begin{tabular}{>{\columncolor{green}}cc} x & y\\ \rowcolor{blue} u & v`:
    pdflatex paints "u" blue (the row colour over the column's); ours puts green on the `td` and blue on the `tr`, so
    CSS shows green; 1
  - XMROWBG — (issue 1131) an `XMRow`'s `backgroundcolor` (`\rowcolor` in a math array) is kept in the XML but no
    `m:mtr` renders it (Perl's post neither); 1
  - ROWCOLORSARRAY — (issue 1131 round 2) `\rowcolors{1}{red}{blue}` around a math `array` holding a tabular: pdflatex
    cycles the array's own rows and not the tabular inside; ours leaves the array rows uncoloured and cycles the inner
    tabular (a math-array cell runs no `\@tabular@column@before`; the cycle hangs on `\@tabular@row@before`); base the
    same; 1
  - EULERFRAK — (issue 1136) `\usepackage{euler}\usepackage{cmll}` `$A\with B$`: `\with` is U+FFFD with "Symbol font
    EulerFraktur is not declared" — euler.sty's symbol font is missing from our euler binding; pdflatex 0 `!`; base the
    same; 1
  - CMLLNEG — (issue 1136) cmll's slot 14 (`\simbot`/`\simperp`) and slots 16-18 (the negated multimaps
    `\nmultimap`, `\nmultimapinv`, `\nmultimapboth`) stay U+FFFD under one Warning naming the slot: no single Unicode
    character draws them; the relation plus U+0338 (combining long solidus) needs a ruling and math decoding of a
    multi-character table entry; 1
  - TBLRMULTICOL — (issue 1131 review) `\multicolumn` inside a tabularray `tblr` errs in pdflatex ("\multicolumn is
    obsolete; use \SetCell instead"); ours converts it silently — an Error wherever TeX errs; base the same; 1
  - AAV8EDGES — (#1130) two aa v8.x edges, content first, no fix: a v8.x copy with the numbered `\longtab{N}{…}` (v8.x
    defines no `\longtab` command; pdflatex loses the rest of the document after `\maketitle` to answers' verbatim
    write) keeps the v5-v7 reading, and v8 `{longtab}` in a document without `\maketitle` (pdflatex swallows the rest or
    errs) converts whole; 1
  - LSTSTYLEOPT — (issue 1133) a style option on a string/comment key is not read: `morestring=[b][\itshape]"` leaves
    the string unread (pdflatex italicises `"b"`), `morecomment=[l][\itshape]{//}` is a comment without its style, and
    `deletestring=[b][\itshape]"` deletes nothing (`\lst@@deletestring [] Until:\end` has no slot for the style); Perl
    the same; 1
  - LSTMF — (issue 1133) `[mf]` (MetaPost's `morestring=[mf]{input\ }`, lstlang3.sty:715) is unbound: on `input foo;`
    pdflatex styles `foo` as a string, ours prints `input` as a keyword and no string; 1
  - LSTKWCLASS — (issue 1133, pre-existing) keyword classes 2 and up get no class and no style, where pdflatex applies
    `keywordstyle` to them: `morekeywords={[3]foo}`; the same gap leaves `[Visual]Basic`'s `Dim`/`REM`, F95's `NOT` and
    MetaPost's `draw` plain; 1
  - LSTXMLCOMMENT — (issue 1133, pre-existing) under `language=XML`/XSLT/Ant, `<!-- c -->` is a comment in pdflatex;
    ours has neither the comment nor the `xsl:template` keyword; 1
  - LSTESCLAYER — (issue 1133 round-2 review, pre-existing) an escape is not a layer over the delimiters (TeX's
    `\lst@DefEsc` runs after `\lst@DefDelims`, so the escape wins and the delimiter returns once it is cleared):
    `\lstset{escapeinside={(*}{*)}}` + `[language=Pascal]` prints `(*\textbf{Y}*)` raw as a comment where pdflatex
    prints `Y`; `escapechar=!` + `[language={[95]Fortran}]` likewise; clearing `escapechar` does not bring a `!` comment
    back; site `lst_set_defesc` (listings_sty.rs ~:877) and the shared `LST_DELIM@<char>` slot; 1
  - LSTILLEGALTYPE — (issue 1133 round-2 review, pre-existing) `deletestring=[l]` and other illegal types raise no Error
    where pdflatex stops with `Package Listings Error: Illegal type 'l'`; an illegal delimiter type (`[ib]`, `[si]`) is
    read silently, and `[im]`/`[idb]` are not invisible; 1
  - ISSUE1135-SAFARI — (issue 1135) the floats' `align-items: safe center` (OD #1199) is measured in Chrome and Firefox
    only; Safari/WebKit is untested (`\begin{figure}\begin{tabular}{l}<long line>\end{tabular}\end{figure}` at 375 px);
    an engine without `safe` keeps the `center` fallback, today's rendering; 1
  - ISSUE1135-WRAPCLEAR — (issue 1135 review) the base CSS floats lack ar5iv's `clear: both` (ar5iv.css, `.ltx_table`
    and `.ltx_figure` not `ltx_align_float*`), so a float after a `wrapfigure{r}` is laid out beside it, narrowed; with
    `safe center` a child too wide for the narrowed float overlaps the wrapfigure by its whole excess, where `center`
    split it (34 px against 13 px at 800 px: `wrapfigure{r}{0.4\textwidth}`, short text, then a `table` holding
    `\resizebox{\textwidth}{!}{…}`); nothing becomes unreachable; port the `clear` rule; 1
  - ISSUE1135-CONTAIN — (issue 1135, needs a ruling) an over-wide float now runs off the right and scrolls the whole
    page, as TeX's overfull box does; containing it in its own scroller (`overflow-x:auto` on the float) promotes
    `overflow-y` and nests scrollers, and capping the base `pre.ltx_verbatim`/`.ltx_listing` at `max-width:100%` in
    floats (ar5iv already caps listings) changes their layout (`\begin{figure}\begin{verbatim}<200-char
    line>\end{verbatim}\end{figure}`); 1
  - ISSUE1135-IMGCAP — (issue 1135 review; pre-existing) the base CSS lets a `\includegraphics[width=\textwidth]` image
    (about 460 px) overflow a phone screen, which ar5iv.css prevents by capping images at the column; under OD #1199 it
    is reachable but still wider than the screen; 1
  - VDOTSADOTS — (issue 1146 review) yhmath's `\adots` (`$\begin{pmatrix}\adots\end{pmatrix}$` with `\usepackage{yhmath}`)
    gives three raised periods and no Error where pdflatex sets ⋰; yhmath is neither bound nor read raw; Perl:
    `Error:undefined:\adots`; 1
  - DOTSEVERYPAR — (issue 1146 round 2; shared with Perl) text `\ldots` and amsmath's `\dots` start no paragraph, so
    `{\everypar{\textbf{R}}\ldots\par}` prints no R where pdflatex prints "R. . ." (`\lx@ldots`, `\lx@math@dots`); 1
  - PCELLSTRUT — (issue 1146 round 2; pre-existing) a `p{}` cell's `\@finalstrut` `\vrule` starts a paragraph in TeX, so
    `\begin{tabular}{p{2cm}}\everypar{\textbf{N}}\vdots\end{tabular}` prints N after the dots in pdflatex; ours prints
    none; 1
  - MOVELEFTEVERYPAR — (issue 1146 round 2; pre-existing) `\moveleft`/`\moveright` keep Perl's `enterHorizontal`, and ours
    runs `\everypar` there (OD #148): `{\everypar{\textbf{E}}\moveleft 1pt\hbox{a}\par}` gives a bold E where pdflatex
    prints `a`; the same cure as OD #1204's `\vdots` (TeX's box commands run no `\everypar` in vertical mode); 1
  - VDOTSVSKIP — (issue 1146 delta review; matches the output before the fix) after a text `\vdots` the engine is in
    vertical mode with the dots' `<p>` open, so `\vdots\vskip 3pt x` (or `\smallskip`) puts `x` in the dots' paragraph
    and drops the glue, where pdflatex starts a new paragraph after 3pt and Perl one without the glue (its `\vskip`
    below 4pt closes only the open `<p>`, TeX_Glue.pool.ltxml:95); OD #1204's Residual (a); 1
  - VMODECR — (issue 1146 delta review; shared with Perl) `\\` in vertical mode raises no "There's no line here to
    end" (`a\par\\ b`, a `\vdots\\` line), where pdflatex errs; 1
  - VDOTSSIZE — (issue 1146 review; needs a ruling) `\vdots`/`\dots` take the generic glyph size (7.5pt × 7.0pt +
    2.0pt, as Perl), where TeX's `\vdots` is 2.78pt × 15.06pt + 0 (fontmath.ltx:404), so `\phantom{\vdots}` is too
    wide; a TeX-shaped size would diverge from Perl; 1
  - HYCATCODES — (R423FIX residual) the hyperref binding's other raw-TeX blocks (about 20 `RawTeX!` sites, e.g.
    `\pdfmark`'s `\@ifnextchar[`) still read under the document's catcodes, where hyperref.sty:107 sets
    `\Hy@SetCatcodes` for the whole package and the packages it requires; only the two blocks spelling `<`, `>` or `-`
    are wrapped; no corpus witness beyond the fixed one; option: wrap hyperref's whole load; 1
  - APACITENAT — (R423FIX residual) the apacite binding loads natbib unconditionally (apacite_sty.rs:81), where
    apacite.sty:996-1002 loads it only under `natbibapa`, so a document's own `\newcommand{\citename}` is ignored and each
    `\citename{key}` errs (3 Errors on a probe, pdflatex 0); the theapa fix's shape, behind an apacite A/B; 1
  - THEAPACITE — (R423FIX residual) natbib's `\citep`/`\citet` stay defined under theapa, so a document's own
    `\newcommand{\citep}` is ignored; and with theapa loaded before natbib, natbib's three label macros stay undefined
    where real natbib defines them (no witness; content kept); 1
  - AMSCOMMENTEOF — (R423FIX residual; Perl the same) an AmS-TeX `\comment` with no `\endcomment` reads to the end of the
    file silently, where TeX reports "File ended while scanning use of `\comment@`"; 1
  - LSTINLINEESCAPE — [binding] `\lstinline[escapeinside={(*}{*)}]|mail (*\textbf{esc}*) x|` escapes here; pdflatex
    prints the delimiters and the TeX as code ("mail (*\textbf{esc}*) x"); 1
  - LSTKVSECONDEQUALS — [binding] an unbraced `\lstset{caption=A = B}` captions "A = B"; keyval.sty's `\KV@split` keeps
    the text between the first two `=` (pdflatex "Listing 1: A"); 1
  - IEEECAPTIONSOFF — [binding] IEEEtran's `captionsoff` option leaves `\ifCLASSOPTIONcaptionsoff` false (its
    `DeclareOption` is empty), so the class's captionsoff `\@makecaption` (IEEEtran.cls:2800-2807) is not installed and
    captions are kept (a patch of `\\` succeeds where pdflatex's fails); 1
  - IEEECOLORCOPYMAKECAPTION — [binding] a paper's own ieeecolor.cls (or IEEEtran.cls) copy keeps the binding's
    `\@makecaption` (the stand-in copy defines it for its own code only), so a patch searches IEEEtran's body, not
    ieeecolor.cls:2217's (`\fontencoding{T1}`, `\color{black}`, `\stupiddouble`); 2107.00296's `{\hbox}` patch is found
    in both (OD #1261); 1
  - CAPTIONDIRECTTYPE — [binding] with caption loaded, xtab's captions outside a float take caption's general separator:
    caption's xtab support types the caption `table` (caption.sty:1391-1411 `\caption@settype`), so
    `\captionsetup[table]{labelsep=period}` + `\topcaption{X}` is "TABLE I. X" in pdflatex, "TABLE I: X" ours; 1
  - CAPTIONCLASSDEFAULTSEP — [binding] caption's default separator is the class's (caption3.sty:1125-1171: KOMA
    `\captionformat`, memoir `\@contdelim`, beamer); ours is always ": ", so a KOMA/memoir paper with a custom delimiter
    gets ":" on `\caption`, `\captionof` and (since PATCHMAKECAPTION) a direct `\@makecaption`: pdflatex "Table 1 – X";
    RED repro `captions-floats/caption_direct_makecaption_takes_the_class_default_separator_red`; 1
  - CAPTIONDIRECTEMPTY — [binding] a direct `\@makecaption` under caption keeps the separator with an empty label or
    text (caption3.sty:1673-1683 drops it): ": Unlabelled", "Table 1: " (base the same); RED repro
    `captions-floats/caption_direct_makecaption_empty_label_or_text_drops_the_separator_red`; 1
  - WRAPABSPLACE — [schema] a wrap float in an `{abstract}` floats out after it (OD #1254): pdflatex keeps 2604.11706's
    revtex4-2 graphical abstract inside the abstract, its first lines wrapped around it; a frontmatter container takes
    no `ltx:inline-logical-block` (OD #689), so keeping it there needs a frontmatter ruling (asked). A wrap float in a
    `\footnote` of an abstract floats out of both (TeX: in the note). A `{wrapstuff}` in an abstract gives 1 Error and
    schema-invalid output (base the same; review r1 probe a09). Repro
    `captions-floats/wrapfigure_opening_a_revtex_abstract`; 1
  - THMHOOKORDER — [digestion] with `\endX` changed inside the theorem, `\AtEndEnvironment{X}{ AEE}` +
    `\pretocmd{\endX}{ PE}` print "PE AEE", pdflatex "AEE PE": the raw `\endX` runs before the `env/X/end` hook
    (sect01.rs `raw_env_end`; floats' `raw_float_end` alike, OD #1210); base the same; 1
  - PATCHMAKECAPTIONFMT — [binding] a patched `\@makecaption` (IEEEtran's `\\` → `.~`) does not reach `\caption`, which
    sets the class format through `\lx@makecaption`: pdflatex "TABLE I. T CAPTION" on one line, ours "TABLE I", a break,
    "T caption" (repro `class-bindings/ieeetran_patchcmd_makecaption_finds_the_class_text`); 2
  - LISTCMDOPEN-PROOF — [digestion] `\begin{proof}Start.\itemize\item Two.\end{proof} After.`: "After." stays inside
    `<ltx:proof>`, no diagnostic (main the same); pdflatex sets it after the proof. The macro-path `\endproof` runs
    before the `\endgroup` that ends the list, so `\end@proof` cannot close the proof (repro: review probe q03); 2
  - LISTCMDOPEN-BALHOOK — [digestion] `\AtBeginEnvironment{claim}{\itemize\item Pre.}` +
    `\AtEndEnvironment{claim}{\enditemize}`: 2 Errors, 1 Warning, the claim ("Body.") after the list; pdflatex clean,
    the claim in the item (main the same; QA47REC's family; review probe q18); 2
  - LISTCMDOPEN-AFTERGROUP — [digestion] `\AddToHook{env/quote/end}{Hooked.\aftergroup\foo}` with a bare `\itemize` open
    in the quote: `\foo`'s text lands inside the quote, after the list; pdflatex sets it after the quote. The hooks are
    read in the list's frame, whose end fires the `\aftergroup` and undoes the hook's local assignments (review probes
    c02, e02; main the same); 1
  - LISTCMDOPEN-GROUPEND — [digestion] `\begin{center}\begingroup\enumerate\item A.\endgroup\end{center}` with an
    `env/center/end` hook: "Hooked." after the list; pdflatex prints it in the item ("1. A. Hooked."): the `\endgroup`
    ends the list here (`close_environment_frame`), in TeX only its settings (review probe c11; main the same); 1
  - L3FPAMPWORD (P3, RUST-ONLY) — [expansion] in a TL 2025 tabular cell, `x\FT{\one\amp + 1}` (`\let\amp=&`, `\FT` =
    `[\fp_to_tl:n{#1}]`, repro `expl3/l3fp_tab_mark_siblings.tex` with its row swapped): pdflatex 17 `!` (the `\amp`
    read at `align_state` 0 ends the cell, tex.web §342, and is gone), "x[ +1@Γ]"; ours 4 Errors, "x[nan]": the raw run
    reads `\amp` on into l3fp's word name (`\__fp_parse_word:Nw`), whose `\ifcsname` now errs on it (it was skipped
    quietly: 3 Errors). Guard `perfect_kernel_batchp2::a_tab_mark_that_ends_a_cell_is_the_macros` pins 4; 1
  - CSNAMENOEXPUNDEF (P3, RUST-ONLY) — [expansion] after `[\undefinedzz]`, `\csname a\noexpand\undefinedzz\endcsname`
    discards the stub silently (pdflatex "Missing \endcsname" + "Undefined control sequence" + "Extra \endcsname" per
    use) and `\ifx\noexpand\undefinedzz\undefinedzz` is true (pdflatex false): the error stub is a defined
    non-expandable constructor, which `\noexpand` leaves plain. Repro
    `expansion-primitives/csname_noexpand_stub_second_use_red.tex` (pdflatex 7 `!`, ours 1 Error). Marking the stub in
    `state.rs` `is_dont_expandable` fixes the repro but moves l3fp's `\fp_to_tl:n{1 \undefinedzz 2}` from "0" to "nan"
    (pdflatex "12": TeX drops the undefined token, LaTeXML keeps it as its stub); options: mark the stub and accept the
    l3fp move, mark it only inside a name read, or leave it; 1
  - LSTALIAS — [binding] `\lstalias` is a no-op: `\lstalias{mypy}{Python}` with `language=mypy` styles no keyword and
    warns nothing (pdflatex styles `def`, `return`); 1
  - STYLEALIGNAMP — [alignment] the required `InScriptStyle` arguments (`\overset`/`\underset`, the amsmath and
    mathtools x-arrows' `{…}`, `\adjustlimits`) and the plain `{}` second argument of `\overset` are digested at the
    cell's alignment count, though TeX braces them (amsmath `\ext@arrow`, `\overset` → `\limits^{#1}`): `\begin{align} a
    \overset{\ifx&&x\fi}{=} b &= 0 \end{align}` 9 Errors (pdflatex 0, Perl 8), the same with `\xrightarrow{\ifx&&x\fi}`.
    Fix: OD #1266's `begin_style_argument` on those types; needs its own A/B (scripts). `OptionalInScriptStyle` stays as
    it is: a `]`-delimited argument is read at the cell's brace level, so TeX errs too (`\sqrt[\ifx&&3\fi]{x}`,
    `\xrightarrow[\ifx&&u\fi]{v}` in `align`: pdflatex 14); 1
  - PHYSNOTRIG — [binding] physics.sty:308-374: under `notrig` the trig family and `\exp`, `\log`, `\ln`, `\det`, `\Pr`
    stay the kernel's and `\sine` … are undefined; ours keeps physics' argument-reading forms (`\sin[2](x)` a power
    where pdflatex prints "sin[2](x)"). Only `\tr`, `\Tr`, `\Res` follow the option (OD #1263). The glyph options
    (`italicdiff`, `arrowdel`) are accepted and not switched; 1
  - PHYSDARGPAR — [expansion] physics' `d()`/`d||` arguments and `\qty[…]` have no `\par` bound: `A $\qty(a$ text.` +
    blank line reads past `\end{document}` (1 Error); pdflatex stops at the `\par`; 1
  - WRAPTEXERR — [diagnostics] TeX's own errors for a float where it cannot go are not emitted (Perl the same):
    `\@parmoderr` "Not in outer par mode" (latex.ltx:9010) for a kernel `{figure}` in an `l` cell (pdflatex 3 `!`, 0
    Errors) and "Float(s) lost" in a `\footnote` (note FIGINNOTELOST); a `{wrapfigure}` in an `l` cell (pdflatex 16 `!`;
    set in place, 0 Errors); floatflt's "Something's wrong--perhaps a missing \item" in a `{quote}` or an article
    `{abstract}` (floatflt.sty:178-180; pdflatex 2 and 1 `!`, 0 Errors). Fix: TeX's error at the source (the float's
    begin, in inner mode or a list), not a schema error as a stand-in. Probes FLOATINNOTE p04, p04c, p07, review s09; 1
  - FLOATUPSIBLINGS — [binding] algorithm2e's `{algorithm}` (algorithm2e_sty.rs ~406) and the aas plate floats
    (aas_support_sty.rs ~437, ~445) have no `^^` float-up marker: in a `{quote}` "`<ltx:float>` isn't allowed in
    `<ltx:quote>`" where pdflatex is clean (review probe t01: 0 `!`, 1 Error). Fix: the kernel floats' `^^` (OD #1254);
    1
  - WRAPLISTINBOX — [binding] a wrap float in a list inside a box (a `{quote}` in a `\parbox`, a `p{}` cell or a
    `\footnote`) is kept in the list; wrapfig tests the list first (`\WF@floathand`, wrapfig.sty:94-101: `\par` is not
    `\@@par`) and forces it to float out of the list, before `\ifinner` (pdflatex: after the quote; base as head).
    Review r1 probes a13, a14, writer q24; 1
  - MATCHABANDONTOKEN (P3, SHARED) — [expansion] a macro call whose leading delimiter is not next is abandoned in TeX
    with every token it read for the call, matched delimiter tokens included (tex.web §397-398, no `back_input`); ours
    puts them back as Perl's `readMatch` does (Gullet.pm:604, :619; gullet.rs `read_match`). `\def\z\foo{Z}`,
    `[\z\undefv] [\z]`: pdflatex 2 `!`, "[] ["; ours 3 Errors, "[\undefv] []"; Perl, which expands the macro too,
    "[Z\undefv] [Z]". `\def\z ab{Z}`, `[\z ac]`: pdflatex "[]"; ours "[ac]"; Perl "[Zac]". OD #295. Repros
    `expansion-primitives/macro_mismatch_consumes_the_token_red.tex`, `…_consumes_the_matched_delimiter_red.tex`,
    `expl3/use_c_name_with_noexpand_mismatch_consumes_the_token_red.tex`. Synthetic, no corpus witness; 1
  - CREFLABELPAGE — [binding] our `\label` under cleveref is the binding's (cleveref_sty.rs, as Perl
    cleveref.sty.ltxml:20-30), so cleveref's own (cleveref.sty:66-80), which recomputes `\cref@result` for `page`, never
    runs: in section 2, `\subsection{S}\label{s}\xdef\p{\cref@result}` gives `[2]`, pdflatex `[]` (repro
    `cleveref_prefix_article_sections_equation`, L); 1
  - REFSTEPARG — [xref] the kernel's steps pass the counter's name where latex.ltx passes the step's own argument, so
    cleveref's `\@tempa` (and `\cref@currentlabel`'s type) is `figure`, `enumii`, `thm` where pdflatex's
    `\meaning\@tempa` shows `\@captype`, `\@listctr`, `\@oparg{…}`; the prefixes agree (repros
    `cleveref_prefix_report_floats_theorem`, `cleveref_prefix_enumerate_levels`, `cleveref_prefix_subfigure`). Visible
    in the type: an aliascnt sibling (`\newaliascnt{lem}{thm}`) has `[lem]` in pdflatex, `[thm]` in ours (a
    `\newtheorem{prop}[thm]` is `[thm]` in both); base the same, and our `\cref` does not read it; 1
  - PHANTOMCOLLAPSE (P1, Perl-origin, KPE candidate) — [digestion] `A[\emph{\phantom{X}}]B` shows X: the phantom
    collapses into the `em`, which the phantom template (ltx:text only) misses; Perl and base the same; synthetic; 1
  - PHANTOMSUBLABEL — [xref] `\phantomsubcaption\label{sb}` in a figure: `\cref{sb}` gives "fig. 1", pdflatex "fig. 1b"
    (the label takes the figure, not the sub-float; base the same; repro `cleveref_prefix_phantomsubcaption`); 1
  - MRMABSLABEL — [xref] `\label{s:purp}` after an MRM abstract's `\section{Purpose}` shows `LABEL:s:purp` in the HTML
    and warns `expected:ids`; pdflatex's `\ref` prints nothing (base the same); 1
  - BAEVERYMATH — [binding] material `\everymath` adds (`\everymath{X}`) is not drawn beside a blkarray fence; pdflatex
    prints it there; 1
  - PHYSPVARG — [binding] `\pv(x)`, `\PV[a]` read an argument physics.sty:274-276 does not (`{…}` only); pdflatex "P(x)
    + P.V.[a]", ours principal-value applied; 1
  - ARABTEXRAW — arabtex without utf8 (`\setcode{arabtex}` transliteration, 8-bit scanners) still prints xnsh glyph
    slots in visual order; with ARABTEXTRANSUTF8 (`\transtrue`/`\arabfalse` and ASCII inside `\RL` under utf8,
    2212.06468) it needs a transliteration-to-Unicode table; 5
  - ACKENDPAR — [binding] after an early-closed aa/svjour3 acks, the text after `\end{acknowledgements}` joins the
    unit's last `<p>` ("Inner text.\n\nAfter acks."); pdflatex starts a new paragraph (aa.cls:945 `\endtrivlist`).
    acmart's `\specialcomment` end matches pdflatex. Synthetic only; 1
  - AMSTHMEMBEDPATCH-END — [expansion] the xpatch recipe that numbers every display
    (`\xpatchcmd{\[}{$$}{\begin{equation}}` + `\xpatchcmd{\]}{\dollardollar@end}{\end{equation}}`) leaves
    `\[ a+b \]` unnumbered with 0 Errors ("CLOSE FAILED"), where pdflatex prints "(1)": our `\]` is
    `\lx@end@display@math`, with no `\dollardollar@end` for the patch to find (latex.ltx's `\] ` ends in it);
    synthetic only, no census paper patches `\[`; repro
    `class-bindings/amsthm_inlined/display_numbered_by_a_patch.tex`; 3
  - GEOMPREAMBLE — [binding] `\geometry` in the body: geometry.sty:1117 `\@onlypreamble\geometry`, so pdflatex errs
    "Can be used only in preamble" (1 `!`), keeps the paper and prints the keys; ours sets the paper (body
    `\geometry{a5paper}` over `[a4paper]{article}`: 421.10078pt by 597.50787pt, 0 Errors; base kept letter, 0 Errors).
    Mechanism: geometry binding's `\geometry` not preamble-only; synthetic; 1
  - BEAMERPAPER — [binding] beamer_cls.rs:323 loads geometry without beamer.cls:343-350's
    `papersize={\beamer@paperwidth,\beamer@paperheight}`/`hmargin=1cm`: `[a4paper]{beamer}` `\paperwidth` 597.50787pt
    (base letter), pdflatex 364.19536pt by 273.14662pt. Needs its own A/B (every beamer picture sized by the page);
    synthetic; 1
  - CONTRIBGEOMOWN — [binding] contrib bindings whose real class loads geometry (achemso.cls:308, ejpecp.cls:100,
    ut-thesis.cls:98; sn-jnl, mdpi, bmvc2k, fairmeta, WileyMSP, bytedance_seed, PRIMEarxiv's arxiv.sty copy) do not
    record that load as the class's own, so a document's later geometry options apply: `{achemso}` +
    `[a4paper,margin=1in]{geometry}` gives A4, 0 Errors; pdflatex 1 `!` Option clash, letter. Fix:
    `record_load_as_the_files_own("geometry.sty")` gated by `shipped_class::shipped_copy_makes_load` (37 of 148 sn-jnl
    copies load no geometry). 0 of ~800 sampled papers. Mechanism: `_repeat_clash` adopters among the bindings; 1
  - CAPFRAMEEMPTY — [digestion] the move of a box's content to its float (`plan_placement`'s Home,
    block_insertion.rs) empties the frame around the box:
    `\begin{table}\fbox{\begin{minipage}{5cm}\caption{Framed.}\label{fb}\begin{tabular}{c}c\end{tabular}\par
    Note fb.\end{minipage}}\end{table}` (pdflatex 0 `!`, all framed) leaves `<text framed="rectangle"
    cssstyle="padding:3.0pt"/>` empty (a bordered square) and the content after it unframed, 0 Errors, on MAINDEC09d
    and CAPINBLOCK alike (also with no note, caption + tabular only). The `\noindent` shape keeps Perl's verdict (3
    Errors, content framed; guard `perfect_kernel_batchcapinblock::noindent_note_beside_a_caption_in_an_fbox_minipage`).
    Not v0.8.1: pre-existing, no words lost, synthetic only. Fix: carry the frame to the moved content, or the Panel
    route; 3
  - CAPTIKZLEAVE — [digestion] a TikZ node minipage that opens with its caption, `\node at (2,1)
    {\begin{minipage}{3cm}\caption{Cap q.}\label{fq}\par Inside text.\end{minipage}};` in a figure: "Inside text."
    moves out of the drawing to after the `ltx:picture`, 0 Errors, on MAINDEC09d and CAPINBLOCK alike
    (`climb_crosses_drawing` lets a pgf caption climb, 2008.05535). The `\noindent` shape keeps Perl's verdict (3
    Errors, the text in the node; guard
    `perfect_kernel_batchcapinblock::caption_first_noindent_text_in_a_tikz_node_minipage`). Not v0.8.1: pre-existing,
    no words lost, synthetic only. Fix: Home never moves non-caption content across a drawing; 3
  - CAPMIDORDER — [digestion] a caption in the middle of a boxed minipage moves after the box's trailing content:
    `\hbox to \hsize{\hss\begin{minipage}[t]{5cm}\noindent Before text.\caption{Cap mid.}\label{tm}\par\noindent More
    after.\end{minipage}\hss}` in a table gives "Before text. More after." then the caption (pdflatex: source order);
    MAINDEC09d and CAPINBLOCK alike, twin too. Not v0.8.1: pre-existing, no words lost, synthetic only (as
    CAPTIKZLEAVE); 3
  - CAPFLOATBLOCK — [digestion] a float holding an `ltx:block` of `Para.class` content beside its caption (the
    CAPINBLOCK census's cluster B, 51 papers: 2004.14960, 1811.08751, 1410.3314, 2310.12571, 2402.17043, 2005.13654,
    0707.2558; four unrelated shapes); 3
  - CAPSVGG — [digestion] a caption beside `svg:g` drawing content in one box (cluster C: 1703.06327, 253 Errors;
    2410.22798); the Home route does not cross the drawing; 3
  - CAPLISTINGLINE — [digestion] a caption in a box inside a `ltx:listingline` (`[break, para, caption]`; 4 papers:
    0812.4293, 2210.04312, 2506.04194, 2607.08677); 3
  - CAPNOCONTEXT — [diagnostics] the `malformed:_CaptureBlock_` warning of a caption box with no context in its
    message (12 papers: cond-mat0511175, 2006.04079, 1806.02704, 1904.12595); triage which box each is; 1
  - CAPINSECT — [digestion] inline sectioning beside a caption in a boxed minipage (1703.03459 `\paragraph`s,
    2609.22868 `\section`s; repro captions-floats/paragraph_beside_a_caption_in_an_hbox_minipage): E=4 in Perl and
    ours, the table should hold its caption and the `\paragraph` go after the box; 3
  - RAWCOPYK11 — [binding] a `.sty` binding that reads its own file raw (`InputDefinitions!` with `noltxml`) without
    `shipped_class::input_shipped_package` skips the loader's `\lx@package@loaded@raw` (content.rs), so the table and
    contact setters the file defines are not rerouted to the frontmatter: abntex2cite, aistats, AlegreyaSans,
    aliascnt, apxproof, arabtex, arxiv, bfhlayout, bussproofs, changepage, chemformula, chngpage, clefval, commath,
    crossreftools, curve2e, cuted, cvpr (`input_definitions`), datetime2, derivative, dhucs, directory, doclicense,
    fancyvrb-ex, figbib, fp, hepnames, hepparticles, hpstatement, iccv, ifoddpage, imakeidx, jurabib, keytheorems,
    kotexutf, letltxmacro, mhchem, multibib, needspace, nlctuserguide, nmbib, nomentbl, pb-diagram, phy-ab.braket,
    pinlabel, PRIMEarxiv, program, projlib-author, quotchap, rccol, refstyle, robustindex, rsphrase, schooldocs,
    scrbase, scrkbase, scrlayer, scrlayer-scrpage, scrlfile, scrlogo, semantic, sourcecodepro, spotcolor, svn-multi,
    tex-label, textpos, tgpagella, theoremref, tipa, tkz-euclide, tocbasic, tocloft, typearea, versonotes. Files that
    define such a setter: cvpr.sty and iccv.sty (`\affiliation`, a store: a probe's affiliation is lost under the
    binding, kept read as `cvprq.sty`), arxiv.sty and PRIMEarxiv.sty (`\keywords`, printed in place: the same output
    either way), bfhlayout.sty (`\department`, `\institute`), schooldocs.sty (`\institute`, `\subtitle`),
    projlib-author.sty (`\keywords`), program.sty (`\keyword`, its code-keyword font, not a field). No arXiv witness
    of lost content (150 cvpr/iccv papers: none calls `\affiliation`; bfhlayout, schooldocs, projlib-author: no
    census paper). A fix (a `binding_read_a_package` sibling of `binding_read_a_class`) needs an A/B over the users
    of every binding above whose file defines a table or contact setter; 3
  - IFSTUBSCANNER — [expansion] a name a scanner reads inside a balanced text (a number, an optional space,
    `\csname`, a conditional's test) takes the input's site, `StubSite::Input` (gullet.rs `read_x_token_undefined`),
    whose dry run has no brace limit: a closer past the text's brace closes it, and the skip reads on to the end of
    the document (`\edef\x{\number\ifXa 7} Mid \fi\x{} end words.` keeps only the text before it, "readBalanced ran
    out of input"; pdflatex "Mid 7 end words." and the rest, 2 `!`; `\csname rel\ifXb ax\endcsname} Mid \fi` alike;
    `\edef\x{\number\ifXa 7{\fi}x}` gives "x Mid 0 end words." and "Attempt to close a group", pdflatex "Mid 7x end
    words."; review probes a10, a11, a1). A scanner under `\expandafter` gets the stub token back unexpanded (Perl
    Gullet.pm:417-419, gullet.rs `read_x_token`), so the skip starts where the token is next read, past the held
    token (`\def\swap#1#2{#2#1}` … `\expandafter\swap\romannumeral-`0\ifXs\fi{A}{B} Rest words.` keeps only the text
    before it, with IFSTUBSELFCHECK's `Error:internal`; pdflatex "BA Rest words.", 2 `!`; a13); `\count255=\ifXt
    7\fi\relax` gives 0 with "Missing number", TeX 7 (a14), the same root. Options: a thread-local depth counter while
    `read_balanced` expands, passing `in_balanced_text` at the Input site (an RAII guard for unwinding; fixes a1, a10,
    a11); for a conditional stub, unread it and expand it in place in `read_x_token` (tex.web §367, §370 order;
    fixes a13, an OD since Perl returns the token); IFSTUBPERUSE. Synthetic only; 2
  - UNLESSNONCOND — [expansion] `\unless` before a token that is not an `\if…` conditional (an undefined `\ifX`; any
    other takes the same branch) makes a false conditional, whose skip reads to the end of the file (etex.rs
    `\unless`, as Perl eTeX.pool.ltxml:338-346): `\unless\ifXu Alpha words.` keeps nothing after it, with 2 Errors
    (Perl's "\unless should not be followed by …" and the skip's). TeX gives "You can't use `\unless' before …",
    backs the token up and keeps everything (pdftex.web:38660-38669, eTeX's "Negate a boolean conditional"; pdflatex
    "Alpha words. After words kept.", 2 `!`; review probe a15). Synthetic only; 1
  - IFSKIPCELLEND — [alignment] a false conditional's skip reads past the end of its cell: TeX's v-template ends with
    the outer `\endtemplate` (tex.web §780, §789), so a skip at align_state 0 never crosses a cell end (§342, §357,
    §336: the current v-part closes it, or "Incomplete \iffalse" and a frozen `\fi`); ours puts in the v-part, counts
    1000000 and reads on to the end of the file (`\begin{tabular}{cc} a\iffalse b & c \\ d & e \end{tabular}
    After words.` keeps nothing, 2 Errors 1 Warning; pdflatex keeps "a", "c", "d e" and "After words.", with
    "Incomplete \iffalse" and "Missing \endgroup inserted"); content loss, synthetic only, pre-existing; 3
  - IFSTUBELSEFI — [expansion] in a balanced text, a name whose dry run closes at an `\else` before another undefined
    `\if…` name keeps the `\iffalse` reading, and the other name's own closed skip then takes the `\fi` the first
    needs (`\edef\z{\ifXf a\else b\ifYf c\fi}`: "b", 2 Errors and the Warning "Attempt to end document with open
    groups, environments or conditionals"; pdflatex "abc", 4 `!`; round-6 review probe b6). Option: when the closer is
    an `\else`, run the dry run on to its `\fi` and apply `met_undefined` over that span. Second form, the other name
    already stubbed: `\edef\v{\ifYq q}\edef\z{\ifXq a\else b\ifYq c\fi}` gives "b", `\ifYq`'s ERROR, "c" (2 Errors, no
    Warning; pdflatex "abc", 5 `!`; round-7 review probe e8); the same option covers it. Synthetic only; 2
  - IFSTUBRETIRED — [expansion] a stubbed `\if…` name `\def`ed only inside a group loses `is_error_stub` for good:
    `install_definition` clears `<cs>:error@stub` at global scope even for a local `\def` (state.rs:1797-1801), so
    after the group the name has its `<ltx:ERROR/>` stub back but the dry run no longer counts it as undefined, and
    another name closes on its `\fi`: `\edef\v{\ifYq q}{\def\ifYq{Y}}\edef\z{\ifXq a\ifYq b\fi}` gives "Mid end."
    (pdflatex "Mid ab end.", 4 `!`); at the input site `{\def\ifYr{Y}}Body \ifXr a\ifYr b\fi c` gives "Body c"
    (pdflatex "Body abc"). Fix: clear the flag at the definition's own scope, after the `locked` refusal (a refused
    redefinition clears it today); leave `\let` alone (clearing it there sends `\let\ifYq\relax` back to the closed
    reading). Round-7 review probes e1, e4 (`scratch_revIFSTUBr7/tex/`). Synthetic only; 1
  - IFSTUBCLOSED — [expansion] (stub reading) an undefined `\ifX` its input closes keeps Perl's `\newif` reading
    (`\ifdraft A\else B\fi` gives "B" with 1 Error; TeX "A B" with 3), also where the closer belongs to other code,
    and in an `\edef`'s text (`\edef\v{\ifX A\else B\fi}` gives "B"; TeX "AB" with 3 `!`) (OD #1269). In a balanced
    text it stays only for an undefined `\if…` name whose closer comes before any other undefined `\if…` name: the
    innermost of a nest, `\edef\z{\ifX a\ifY b\fi\fi}` gives "a" with 3 Errors, `\ifY` closed by its own `\fi`
    skipping "b" (TeX "ab" with 4 `!`; round-5 probe r05, repro `undefined_if_closed_in_an_edef_beside_another` P6);
    `\edef\z{\ifX a\ifY b\ifZ c\fi\fi}` gives "ab" with 4 Errors, "c" lost to `\ifZ` (TeX "abc" with 5 `!`; r13); and
    each name of a sequence, `\edef\z{\ifX a\fi\ifY b\fi}` and `\edef\z{\ifX a\fi{\ifY b\fi}}` give no text with 2
    Errors (TeX "ab" with 4 `!`; round-6 review probes b5, b11). Synthetic only; 1
  - EXPLBODY — [expansion] `\ExplSyntaxOn` in the preamble does not reach the body (Rust-only):
    `\documentclass{article}\ExplSyntaxOn\begin{document}V~\c_sys_engine_version_str.\end{document}` gives 4 Errors
    and "V _̧sys_engine_version_str."; Perl 0 Errors "V 1.40.19."; pdflatex 0 `!` "V 1.40.28." Synthetic only; 1
  - ENDINPUTPUTBACK — [expansion] a delimited argument that runs off a package file's end is silent and the file's
    tail runs, `\endinput` in it included: a `.sty` holding `\long\def\x#1\stopmark{}` `\x Head` `\endinput`
    `\def\tailmacro{TAIL}`: ours 0 Errors, `\tailmacro` defined; Perl 1 Error ("Missing argument Until:\stopmark"),
    defined; pdflatex 1 `!` ("File ended while scanning use of \x"), undefined (the tail swallowed). Found through
    tabularht.sty's `\@array` patch (2009.06413, 2102.01824, 2205.06372 on base; clean since the tabularht
    binding); 1
  - COPERNAMERENEW — [binding] in an old copernicus.cls copy's caption block (babel `nil`), `\renewcommand`,
    `\newcommand`, `\providecommand` and `\DeclareRobustCommand` go around the name gate (copernicus_cls.rs): ours are
    primitives, not `\def`-callers, so inside the gate's group they define locally and are lost at `\endgroup`.
    `\addto\captionsenglish{\renewcommand\introductionname{Overview}}` keeps "Introduction" where the class's era of
    babel printed "Overview" and the `\def` spelling gives "Overview"; `\newcommand\myname{N}` there leaves `\myname`
    undefined (1 Error). Under pdflatex the gate prints the body as stray text (latex.ltx's `\renewcommand` runs
    `\def`). Fix: route a `\newcommand`-family definition of a name the block provides to the provider. No corpus
    witness (of 448 copernicus papers only one calls `\captionsenglish`, output unchanged); 1
  - NESTACCENTINNER — [digestion] (OD #1277's order residual; the OD took the name NESTACCENTORDER) a stacked
    accent's mark goes straight after the base character, before the marks already on it, so the marks come out
    innermost-last: kernel `\'{\=x}` gives x U+0301 U+0304 (the macron, the inner accent, should be nearest the
    letter), tipa's `\crtilde{\doubletilde{n}}` n U+034A U+034C where tipa stacks the outer mark on top (pdflatex
    `\showbox`), so Unicode wants n U+034C U+034A; `\crtilde{\bibridge{t}}` likewise. Fix: put the new mark after
    the first grapheme's existing same-side marks (tex_character.rs `apply_accent`; Perl TeX_Character.pool.ltxml:86
    the same); RED row: `\'{\=x}` → x U+0304 U+0301 (x U+0301 U+0304 today); the ruling's guard is row NESTACCENTGUARD;
    synthetic; 1
  - MAIKRTY — [binding] revtex4 with a `.rty` society file (maik.rty, YFepr.rty): `\sanitize` undefined (136 papers),
    paired with "Missing argument `Match:fnsymbol`"; witnesses physics0209035, 1406.6480, 2507.12817; not rooted; 1
  - BOXEDEPSPCT — [binding] a boxedeps trim by percentage (`\TrimLeft{10pct}\BoxedEPSF{f.eps}`, boxedeps.tex:552-561,
    :577-583: a share of the bounding box TeX reads from the file) is not applied: one Warning, the figure untrimmed
    (pdflatex 180.66pt of 200bp); repro `package-bindings/boxedeps_percentage_trim_warns.tex`. Fix: the bounding box
    `natural_display_size_pt_of_candidates` reads (as the slide's forced scale already does) converts it; synthetic: no
    paper of popBOXEDEPS (229, the CorTeX papers with `\BoxedEPSF` undefined, and controls) trims by `pct`; 1
  - BOXEDEPSGROUPNAME — [binding] `\BoxedEPSF{f.eps {scaled} 400}`: TeX's figure is `f.eps` at scale 1000 (traced
    `\EPSFSpec@`, the DVI special), with 5 errors from boxedeps's name reading (`\Trim@`, :193-200) and the stray text
    "400 23scaled@scaled 400"; we show the same figure (`graphic="f.eps scaled 400"`, which post resolves to `f`) with
    no diagnostic. `\BoxedEPSF{{f.eps scaled 400}}`: pdflatex 101 errors and a Fatal, we 0 Errors and `f.eps` at 100 %.
    Owed: a diagnostic for a name with an inner group or space (repro
    `package-bindings/boxedeps_delimiter_outside_a_group.tex`). Synthetic; 1
  - KAPPROCREST — [binding] kapproc.cls (latexml_contrib/src/kapproc_cls.rs) leaves these user forms undefined (an
    undefined Error each where used; class census of 32 users, 5 witnesses): the book layer (`\booktitle`, `\editor`,
    `\edaffil`, `\seriestitle`, `\seriespage`, `\titlepage`, `\halftitlepage`, `\preface`, `\foreword`,
    `\contributingauthors`, `\introduction`, `\dedication`, `\partwithtext`; 0 users), `\articletop` (2004 :1044),
    `\chaptersection` (2004 :1155; numbering by an article chapter the binding does not step), `{algorithm}`/
    `{codesamp}`/`\codebox` (2004 :2216-2270; astro-ph0306094, astro-ph0508552, astro-ph0508677), the index commands
    `\inx`/`\inxx`/`\anx`/`\anxx`/`\kluwerprintindex` (the same three papers, astro-ph0309439, astro-ph0501572),
    `{widefigure}`/`{widetable}`/`{landscapemode}` (astro-ph0410295), `\contcaption`/`\narrowcontcaption`/
    `\dblcaption`/`\lettereddblcaption`, `\mathletter`/`\spletter`, `{leftequation}`/`{lefteqnarray}`, `\fakesc`,
    `\draft`, `\startauthorindex` (astro-ph0305209, astro-ph0306265), the item bullet (`\labelitemi` a 4pt square rule,
    `\sqbullet`, 2004 :534-536; ours •), and the 2001/05/23 version's AASTeX block beyond the plots and `\la`/`\ga`
    (deluxetable, `\case`, its own `\caption`, which numbers no lettered captions and leaves appendix floats unlettered;
    astro-ph0209256, astro-ph0212395 ship that copy); the class's other `\font` switches (the book layer's,
    `\tocauthorfont`, `\chaptertitlefont`; the binding defines `\authorfont`, `\affilfont`, `\emailfont`); the class's
    `{theorem}`, `{definition}`, `{example}`, `{lemma}`, `{exercise}`, `{corollary}` (2004 :3533-3549; the binding
    leaves them to OmniBus's stubs) with `\thetheorem`'s appendix prefix, which the versions disagree on (2000/2001
    :3269 `\ifappendon\thechapter\fi\the\c@theorem`, "A1"; 2004 :3534 none); 1
  - KAPPROCNOTES — [binding] kapproc.cls makes `\footnote` an endnote (:2024-2029) that `\notes` (called by each
    bibliography) prints under "Notes"; the binding keeps footnotes as notes where they stand and `\notes` prints
    nothing. And the binding is the union of the versions, where they differ following 2000/2004 for a document's own
    names and 2004 for numbering: a document's `\newcommand` (preamble or text) or `\providecommand` of `\la`, `\ga`,
    `\plotone`, `\plottwo`, `\plotfiddle`, `\epsscale` wins over the 2001 version's, where pdflatex with that copy says
    "already defined" and keeps the class's (repro class-bindings/kapproc/kapproc_aastex_symbols.tex: 12 `!` with the
    2001 copy), and a document's conditional definition of one of those names sees ours as defined, so it keeps ours:
    `\@ifundefined{la}{\def\la{\langle}}{}` or `\ifx\ga\undefined \def\ga{\rangle}\fi` gives ≲/≳ where pdflatex with the
    2000/2004 copies gives ⟨/⟩ (likewise `\@ifundefined{ion}{\def\ion#1#2{#1-#2}}{}`: "H I" where pdflatex with the 2004
    copy prints "H-1"; base, through OmniBus's `\ion`, kept OmniBus's too), and `\renewcommand{\plotone}` (or `{\ga}`)
    passes silently where pdflatex says "Command \plotone undefined" (repro
    class-bindings/kapproc/kapproc_aastex_symbols_conditional.tex; none of the 195 class users does either; installing
    them at `\AtBeginDocument` instead would bring back the 2001 copy's `<∼` in astro-ph0212395); the lettered-caption
    series restarts at `a`/`A` as in 2004 (:1695-1702), where 2000/2001 restart only at a plain caption (2000: 3a, 3a,
    4b, 4A for 2004's 3a, 4a, 5b, 6A); the 2001 version's `\deg` (:3370 a degree sign) stays the math operator "deg" of
    2000/2004 and the kernel (no class user in the A/B writes `\deg` with that copy), and its journal abbreviations are
    OmniBus's ("Appl. Opt.", "Phys. Rev. Lett.", "Sol. Phys." where the copy prints "Appl.Optics", "Phys.Rev.Lett",
    "Solar Phys.", :3339-3366); `a4paper` is declared as in 2004 (2000 leaves it unused, LaTeX's "Unused global
    option"). Reach: 156 of popKAPPROC's 195 kapproc papers write `\footnote` (source scan, an upper bound), under 200,
    so LONG_TAIL (rule 2). Task: make `\footnote` an endnote and `\notes` its list, through the borrowed endnotes
    binding as `kluwer_cls.rs` does for klunote (:111, :128), and pin each version choice above with a guard row; 3
  - TCIALIGNVERB — [binding] a paper without its own tcilatex.tex: the file's verbatim stand-ins for `{align}`,
    `{gather}`, `{multiline}`, `{alignat}`, `{xalignat}`, `{arrax}`, `{tabulax}` (2.5 :994-1092; "You are using the
    "align" environment in a style in which it is not defined") and its `\tag`/`\@@eqncr`/`\endequation` patches
    (:1098-1152) are not defined: amsmath's, which the binding loads, stand instead, and `{multiline}`, `{arrax}`,
    `{tabulax}` are `Error:undefined`; with a paper's own copy (no AMS package first) those three are the copy's
    (`perfect_kernel_batchtcilatexams::tcilatex_shipped_copy_reads_to_its_end`), while `{align}`, `{gather}`,
    `{alignat}`, `{xalignat}`, `\tag` and `\endequation` keep amsmath's (`Info:provide`) where TeX prints the copy's
    note (Perl the same, tcilatex.tex.ltxml:667); 0 papers; 1
  - AMSBEYONDREST — [binding] AMS packages a binding loads where its original does not, still marked loaded:
    aa_support's amssymb, the class bindings' own amsthm loads (spie.cls loads no amsthm), sagej's amsbsy, arximspdf's
    amsopn (originals not read): `\documentclass{spie}\makeatletter\@ifpackageloaded{amsthm}{Y}{N}` pdflatex N, ours Y;
    route each through `amsmath_sty::require_ams_package_beyond_original` (amsmath's packages) or its like; synthetic:
    none of the 22 spie, sagej, aa or arximspdf papers in popTCIBEYOND (275) tests `\@ifpackageloaded` on these four; 1
  - TCIAAOLD — [binding] aa.cls without a paper's copy is assumed the old one (no amsmath, `aa_cls.rs`
    `shipped_class_loads_or("aa", "amsmath", false)`), so tcilatex.tex's AMS section is defined after it; today's aa.cls
    (v9.4 :205 `\RequirePackage[tbtags,fleqn]{amsmath}`) loads amsmath and TeX stops at the guard
    (`perfect_kernel_batchtcilatexams::tcilatex_old_aa_class_keeps_section` pins the old-aa reading); deciding needs the
    aa.cls version a copy-less paper was written for; synthetic: popTCILATEXAMS (460, the CorTeX papers with a tcilatex
    name undefined, and controls) holds no aa paper; 1
  - DS209RELAX — [binding] `\documentstyle[amstex]{article}\makeatletter\typeout{\meaning\ds@amstex}`: pdflatex `\relax`
    (2.09 compatibility), ours `undefined`; tcilatex's guard still stops through its `\@ifpackageloaded{amstex}` leg
    (`perfect_kernel_batchtcilatexams::tcilatex_guard_stops_ams_section`), no other reader known; synthetic: every
    `\ds@amstex` reader in popTCILATEXAMS and popTCISHIP (1,877 papers) is a tcilatex copy's guard; 1
  - AMSTHMCOPYSTY — [binding] amsthm inlined in a `.sty` the paper ships (ws-rv-thm.sty, slthm.sty, my_proof.sty; 80
    papers of run 423) is not routed to the binding (OD #1279 routes classes only); Perl's arXiv profile reads such a
    `.sty` raw too (shared), so its theorems are trivlists in both; 1
  - IOPINDENTED — [binding] under iopart, `\end{indented}` with a `tabular` inside errs "Can't close environment" (101
    run-423 papers; cond-mat0310185:205-225); the binding defines `{indented}` as `DefEnvironment!("{indented}",
    "#body")` (iopart_support_sty.rs:266) and, separately, the macros `\indented`/`\endindented` as
    `\itemize`/`\enditemize` (:557-558); not rooted; 1
  - BINDGAPS4 — [binding] package internals that papers' preambles name and the bindings leave undefined (Errors only;
    run-423 counts; Perl the same for wrapfig and footmisc): `\c@WF@wrappedlines` (wrapfig.sty:33 `\newcount`; the idiom
    `\ifnum\c@WF@wrappedlines>1 … \fi\WFclear`, 41 papers, all 2609-2611: 2611.12956, 2609.32791, 2610.24453,
    2609.34221; wrapfig_sty.rs, `\WFclear` at :99); `\ifFN@multiplefootnote`, `\FN@mf@prepare`, `\FN@mf@check`,
    `\ifFN@pp@towrite` (footmisc.sty:152, :232; LyX's `\ifFN@multiplefootnote\renewcommand*\@footnotemark{…}\fi`, 35:
    2102.09531, 1411.4285, 1902.11279, 2601.03876; footmisc_sty.rs, `\ifFN@robust` at :22 the model);
    `\tfn@tablefootnoteprintout` (tablefootnote.sty:296 `\newcommand{…}{\relax}`, called after a framed table, 29:
    1902.08695, 2602.14632, 2109.01623; tablefootnote_sty.rs); `\if@IEEEprevauthorblockincol` (IEEEtran.cls:4617
    `\newif`; a shipped iaria.cls over IEEEtran, 28: 2410.12804, 2607.00558, 2508.16856; ieeetran_cls.rs). Fix: each
    binding defines the name as its package does (the counter 0, as we wrap no lines; the footmisc conditional false
    unless `multiple`; the hook `\relax`; the IEEEtran conditional false), a guard per name with its idiom; 1
  - EACLAPCOLAPUNVERIFIED — [binding] eaclap.sty and colap.sty are bound as aclap.sty (no copy in the census; the papers
    read use the same acl.bst labels and `\cite`/`\shortcite`/`\newcite`): check the binding against an arXiv PDF of one
    eaclap and one colap paper (cmp-lg9502017, cmp-lg9608014); census: 4 of 35,942 papers name eaclap or colap (0 in its
    uniform 30k); 1
  - EPSFJP — [binding] a paper's shipped copy of a bound file that defines or `\input`s epsbox's `\epsfile` is passed
    over for the binding: the Japanese "ASCII" epsf.sty (jdvi2kps;
    `\def\epsfile{\@ifnextchar[{\@epsfile}{\@epsfile[]}}`, the keys of epsbox's `\epsfile`) shipped as `epsf.sty` loses
    to the epsf binding (TeX Live's epsf.sty, no `\epsfile`), and a one-line `psfig.sty` wrapper doing `\input
    epsbox.sty` loses to the psfig binding (cond-mat9903003: 1 Error, 2 of 4 figures lost), so the first `\epsfile` is 1
    Error (`undefined:\epsfile`, once per document) and every `\epsfile` figure is lost, its key list typeset
    (astro-ph0004139: 4 Errors, 1 `undefined:\epsfile` and 3 from an `_` in a typeset file name; cond-mat0202248). Fix
    shape: honour the wrapper's epsbox beside the binding (reading the wrapper instead loses `\psfig`'s figures), as
    `epsf_sty.rs:84-125` detects wrappers that load epsfig. 18 of popEPSBOX's papers ship such an epsf.sty
    (astro-ph0004139, astro-ph0108176, astro-ph9704140, astro-ph9711353); of popEPSBOX's 240 papers, 55 load no epsbox:
    this, `eclepsf.sty`, psbox.tex (PSBOXTEX) or a paper's own macro. For the Japanese epsf.sty the epsf binding gives
    `\epsfile` epsbox's reading where the shipped copy defines it; 3
  - PSBOXTEX — [binding] `\input psbox.tex` (Jean Orloff's psbox macros, `\psbox{file}`; not in TeX Live) unshipped:
    `\input psbox.tex` 1 Error (missing file), the first `\psbox` 1 Error (once per document), its offset registers
    undefined, every figure lost (astro-ph9505105: 4 Errors). Reach: 4 of the census's 9 `\psbox`-without-epsbox
    papers lack psbox.tex (astro-ph9505105, cond-mat0004318, cond-mat9811218, nucl-th9512010), 0 in its uniform 30k
    (the census: 35,942 papers; a paper's own `\psbox` among the 9); 1
  - EPSBOXNOFILE — [binding] `\epsfile{width=3cm}` without a `file` key is a `<graphics>` without a `graphic` attribute
    and no diagnostic at the XML stage (the HTML post warns "source was 'none'"); epsbox frames "EPS File .epsf not
    found" (epsbox.sty:174-178, :326-335, pdflatex 0 `!`). Synthetic; 1
  - PATHNONASCIIGUARD — [io] a guard (a test or a `% row:` repro) that writes `éfoo.sty` beside the document and expects
    `\IfFileExists{éfoo.sty}` and `{./éfoo.sty}` to say "yes" (KNOWN_PERL_ERRORS #1430's trigger: Perl "no", pdflatex
    "yes"); a file system that cannot hold the name skips it visibly; synthetic; 1
  - AGUPLUSTL2026 — [binding] aguplus.cls is in TL 2025 and missing from TL 2026's repository catalog (FORMER_TEX_LIVE
    since WINFIX081RC); the aguplus binding loads the raw class, so on a TL 2026 tree a paper with
    `\documentclass{aguplus}` that ships no aguplus.cls gets `missing_file:aguplus` and loses the class's frontmatter (2
    census papers, 0 in its uniform 30k; `who_uses.py --class aguplus --not shipped:aguplus.cls`). The fleet's TL 2026
    move is its own item; options: a legacy-TL tree for these papers, or a binding that stands without the raw class; 3
  - AMSLRDISPLAY — [digestion] amsmath's `\[` (`\begin{equation*}`, amsmath.sty:2950), `{displaymath}` (latex.ltx:15734
    `\def\displaymath{\[}`) and `{equation}` (`$$\refstepcounter{equation}`) begin a display in an `l`/`c`/`r` cell or
    an LR box, where TeX's `$$` is an empty formula and pdflatex errs: `\[[O iii] & 2 \\` under amsmath gives 3 `!`
    and keeps "[O iii]" (ours 8 Errors, the label lost); `\mbox{A \begin{displaymath}x\end{displaymath} B}` and
    `\mbox{C \begin{equation}y\end{equation} D}` give 2 `!`, "A xB", "C y(1)D" (ours two displays, 0 Errors). Repros
    `paragraph-mode/lr_display_amsmath_bracket_in_a_cell.tex`, `lr_display_environments_in_an_mbox.tex` (RED, no
    guard). Synthetic-only: of the 4 census papers (35,245 indexed) with the row-label idiom, the one loading amsmath
    (2010.08051) uses real displays; 3
  - MODELESSENVMODE — [digestion] a binding environment with no `mode` digests its body in restricted horizontal mode
    (Package.pm:1902, KNOWN_PERL_ERRORS #576) where TeX's body is in the mode it was begun in: since LRDISPLAY `\[` and
    `$$` read that mode (OD #1284), but `\par` and paragraph structure in the body still do not (141 such bindings, 5
    in the engine; setspace's bodies close their paragraph by hand, `body_closing_its_paragraph`). Fix: give each the
    mode its TeX macro pair has (the 64ra census lists 65); per-environment XML moves. The record copies the
    enclosing mode, so an environment whose TeX body is always a `\vbox` (beamer `{beamercolorbox}`, `{column}`,
    `{overlayarea}`; `{floatingfigure}`, `{floatingtable}`, `{wide}`) begun inside an LR box loses its `$$` display:
    `\mbox{\begin{beamercolorbox}[wd=4cm]{title} A $$ a_1 $$ B \end{beamercolorbox}}` pdflatex 0 `!` and a display,
    ours 1 Error and none (as before LRDISPLAY; beamerbasecolor.sty:149-183); each needs `mode => "internal_vertical"`.
    Unchecked LR candidates: `{psclip}` (pstricks' `\hbox`) and beamer `{columns}`; synthetic; 5
  - TWOCALLSAFFIL — [frontmatter] `\author{Ann Able}\author{Bob Baker}\affil{Univ X}` under kapproc/OmniBus gives Univ X
    to Bob Baker alone; kapproc.cls:905-933 prints both names, then the affiliation under both (pdflatex 0 `!`), and
    aastex's `annotate=run` already shares it (aas_support_sty.rs). Outside OD #1283's line (one call); fix shape:
    OmniBus's `\affil`/`\affiliation` text path declares `annotate=run` as the in-place setters do
    (frontmatter_stores.rs `IN_PLACE_CONTACT_SETTERS`), whose marked-line interplay needs its own rows (a leading-mark
    `\affil{$^1$…}` with `annotate=run` records a run that a later unmarked `\affil` continues over a mark-answered
    name). Synthetic-only (no corpus witness), so LONG_TAIL; 3
  - MARKEDHAND2 — [frontmatter] `lines_marked` (resolver/lines.rs) misses two hand-numbering shapes, so the entry is
    shared whole instead of kept: `\affil{1. Univ X\\ 2. Univ Y}` (a digits-only label and a period) and `\affil{(1)Univ
    X\\ (2)Univ Y}` (no space after the parenthesis) — kapproc probes n06 and n08 of the OMNIJOINTAUTHOR r1 review,
    pdflatex 0 `!`, the PDF printing each line for its mark. Fix: accept a digits-only label followed by `.` and a
    blank, and `(N)` with digits inside with or without a blank. Synthetic-only; 1
  - JOINTCURR — [frontmatter] amsart's `\curraddr` and `\urladdr` (and any other unlabelled contact role of the call)
    after `\author{Ann Able and Bob Baker}\address{Univ X}` stay Bob Baker's while OD #1283 gives the `\address` to
    both names; amsart prints all three lines as one block for the call (pdflatex 0 `!`; probe r13 of the
    OMNIJOINTAUTHOR review). Fix: share every unlabelled contact role of the call's block with the `\address`
    (`share_call_lines`' role filter). Synthetic-only; 1
  - PSFILEQUOTE — [digestion] a quoted `psfile=` name with a space is cut at the space: `\special{psfile="fig 1.eps"
    hscale=50}` gives `graphic="fig"` with no candidates and post's missing-source Warning, where dvips includes `fig
    1.eps` at 50 % (tex_file_io.rs:9 `PSFILE_REGEX` ends a value at `\s`; Perl TeX_FileIO.pool.ltxml:181 the same).
    Synthetic: no paper of the 328 census `psfile=` papers quotes a name with a space. Same reader:
    `\special{psfile="f.eps"hscale=50}` (no space after the closing quote) gives `graphic="f.eps&quot;hscale=50"`, where
    dvips ends the value at the quote and includes `f.eps` at `50 @hscale`; 1
  - PSFILEBBOX — [digestion] a `psfile=` special's `llx`/`lly`/`urx`/`ury`, `rwi`/`rhi` and `clip` (dvips `@llx` …
    `@rwi @clip`: the bounding box, the size in tenths of bp, the clip) are never read, so the figure keeps its file's
    own box and natural size (`SpecialPS` declares seven keys; Perl TeX_FileIO.pool.ltxml:197-203 the same). 1 of the
    328 census `psfile=` papers (astro-ph9712142: its 13 gnuplot `\special{psfile=cf.eps llx=0 lly=0 urx=864 ury=1008
    rwi=8640}` make 13 graphics with no options, 0 Errors); `PSfile=` (epsf's driver form) is row BOXEDEPSSPECIAL; 1
  - PSFRAGSPECIAL — [binding] a `\psfrag` fragment over a `\special{psfile=f.eps}` graphic is not counted: the kernel's
    `\lx@special@graphics` does not call `psfrag_sty::psfrag_graphic`, which `\includegraphics`, `\epsfbox` and
    `\psfig` do (PSF1b), so its lost tags carry no Warning. Synthetic; 1
  - PSFILEKEYREPEAT — [digestion] a repeated `psfile=` key keeps its first value (`\special{psfile=f.eps hscale=50
    hscale=30}` is `xscale=0.5`), where dvips takes the last (`50 @hscale 30 @hscale`, so 30); Perl the same as ours
    (tex_file_io.rs `PSFILE_PROP_REGEXES` take the first match). Synthetic: 0 repeated keys among those 161 papers; 1
  - MULTIPUTSEP — [binding] `\multiput(0,0),(10,0){3}{x}` (junk between `\multiput`'s pairs): latex.ltx:16793
    `\def\multiput(#1,#2)#3{…\@multiput(}` takes the comma as its undelimited `#3`, so pdflatex errs 3 times but still
    sets three "x"; ours errs once and prints "(" and "10,0)3x" as text (base and head alike: not QBEZIERSEP's
    delimited-parameter mechanism). Synthetic, no corpus witness; 1
  - PAIRNAN — [diagnostics] a `Pair` item that is no number reads 0 without a diagnostic: `\put(see 1,2){x}` gives 0
    errors where pdflatex errs twice ("Missing number"); likewise an adjacent `\qbezier(0,0)(see,1)(2,2)` (pdflatex 6
    `!`, ours 0, base and head alike). `read_pair` also reads 0 for coordinates TeX evaluates in `\dimexpr`
    (latex.ltx:16766-16767): `\dimexpr 2pt\relax` (TeX 2pt), `\unitlength` (TeX 1 unitlength), `-,5` (TeX -0.5);
    pdflatex draws them, ours draws the curve with wrong coordinates, 0 errors on both (REV_QBEZIERSEP r1 c12, c13).
    Pre-existing, synthetic; 1
  - PAIREMPTY — [binding] an empty pair item is valid under `\dimexpr` (`\dimexpr\unitlength` = 1 unitlength):
    `\qbezier(0,0),(,10),(40,0)` in `{picture}` gives pdflatex 0 errors and a curve; ours 2 Errors with the pairs as
    text (base alike). Taking it needs `read_pair` to read an empty item as 1, not only the gap scan to accept it
    (REV_QBEZIERSEP r1 c01). Synthetic; 1
  - MDWTABCR — [binding] mdwtab_sty.rs is a stub over our tabular, so under array + mdwtab a `>{\raggedright}` column
    keeps `\raggedright`'s `\let\\\@normalcr` (latex_constructs/sect06.rs:225) and `\\` breaks the line inside the
    p-box, where mdwtab's cell resets `\\` to `\tabularnewline` after the `>` text (mdwtab.sty:92-104 `\tab@commit`,
    :484 `\tab@midtext`, :855 `\tab@setcr`; `\tabularnewline` :498). Repro scratch_rcNOALIGN/probe/r1.tex: pdflatex 0
    `!`, Perl 0, ours 2 Errors (`\noalign cannot be used here`, then "Extra alignment tab") and the cells merged into
    one `<tr>`; 1906.06113 259 Errors (Perl 0: Rust-only; Perl's `\raggedright` never redefines `\\`). With array alone
    pdflatex errs too. Second gap: mdwtab alone provides `>`, `<`, `m`, `b` (mdwtab.sty:340-351) and marks array.sty
    loaded (`\xdef\ver@array.sty`); ours warns "Unrecognized tabular template `>`" and drops the `>` text. Fix: `>`/`<`
    as mdwtab's through `add_before_column`, `m`/`b` as array's, a later array load a no-op; keep
    `perfect_kernel_batch69b::mdwtab_array_in_text_is_a_formula`,
    `perfect_kernel_batch54::mdwtab_hlx_ends_the_row_and_rules`, witnesses 0910.3293, 1807.04837. Reach: 0 of the
    census's 37 mdwtab + array papers write the shape (1906.06113 is outside the census); 1
  - INTERACTRULES — [binding] interact_cls.rs (latexml_contrib) requires booktabs (:18) and copies the class's
    `\colrule` and `\botrule` (:181-183), but not interact.cls's redefinitions `\toprule` = `\\[-5.5pt]\hline\\[-5pt]`,
    `\midrule` = `\\[-7.5pt]\hline\\[-5pt]`, `\bottomrule` = `\\[-7.5pt]\hline` (v1.03 :509-511, v1.05 :643-645), so a
    cell opened before a rule (`\scriptsize` then `\midrule`) gets booktabs' `\noalign` inside it. Repro
    scratch_rcNOALIGN/probe4/u1.tex (the paper's interact.cls beside it): pdflatex 0 `!`, ours 1 Error; 2411.10184 1
    Error (Perl, with no interact binding, 101 Errors and a Fatal); plain booktabs errs in pdflatex too. Fix: the three
    `\renewcommand`s after booktabs, but not for a shipped copy that is really gNST2e v4.0 (1709.02637, `\colrule` only;
    the RawTeX block's `DefinitionOrigin::Fallback`). Risks: the border markup of 13 of the census's 40 interact papers
    that write these rules (1712.07848, 1903.06666, 2003.02200: booktabs `tt`/`bb` become `t`/`b`), and empty `XMRow`s
    in a math `matrix` (u4: 9 rows for 5); keep
    `perfect_kernel_batch65j::interact_bm_unpaired_left_right_at_the_outer_level`, witnesses 2112.10522, 2312.11500,
    1711.05866; 1
  - LISTINGBOX — [binding] (ALGMINIPAGE of ADV_NEXTBATCH16 §5.3 is this row) a box holding `\STATE` lines inside
    `{algorithmic}` (minipage, tcolorbox, mdframed, framed, `\colorbox{\parbox{…}}`): the line constructor
    (algorithmic_sty.rs:100, :111; Perl algorithmic.sty.ltxml:57-65, PERL-ORIGIN) opens `<ltx:listingline>` in the box's
    `ltx:_CaptureBlock_` (Model.pm:94-99), which errs (document.rs:4827), and the lines are hoisted to the outer listing
    (block_insertion.rs, the `tail_home` hoist): numbering right, the box's frame or colour lost; a tcolorbox nests the
    lines in its foreignObject `p/text`; algorithmic's `\hfill` (algorithmic_sty.rs:133, float:right text) after
    `\end{minipage}` lands in `ltx:listing` (about 21 of the 235 run-423 `<ltx:text> isn't allowed in <ltx:listing>`
    papers). Repros (RC_LISTINGBLOCK) scratch_rcLISTBLK/r/a1.tex (minipage; pdflatex 0 `!`, Rust 2, Perl 5), a3
    (tcolorbox; 0, 2, 3), a4 (colorbox + parbox; 0, 2, 5); witnesses 2505.12345, 2508.01587 (Rust 3, Perl 7), 1303.5692,
    2504.12742, 2509.22310, 2206.03271, 2401.07122 (6, 22), 1101.0428, 2501.19090 (the `\tcolorbox … \endtcolorbox`
    form). Reach: about 131 of run 423's 148 `<ltx:listingline> isn't allowed in <ltx:_CaptureBlock_>` papers (static;
    content kept, Error-only). Fix: both line constructors close an open line, open `<ltx:listing _autoclose=1>` when
    `ltx:listingline` is not openable (algorithm2e_sty.rs ~925-930), then the line; risk MED (about 130 papers go from
    flat lines to a box nesting a listing; check the CSS); 1
  - LISTINGAUTOOPEN — [binding] material before the first `\STATE` of an algorithmic body (words or math, or a body with
    no line command) or a rule there (`\hrule`, `\algrule`, `\lws`) goes straight into `ltx:listing` (model
    `listingline*`, LaTeXML-block.rnc:176): one Error per node and schema-invalid XML, the content kept (SHARED with
    Perl). TeX errs once for text ("Something's wrong--perhaps a missing \item", latex.ltx:9016-9018, from
    `\@trivlist`'s `\@setpar`, :15890-15897, or `\endtrivlist`, :15917-15921) and not for a rule. Repros
    (RC_LISTINGBLOCK) scratch_rcLISTBLK/r/b1.tex (pdflatex 1 `!`, Rust 3, Perl 3; 2012.07283, 2509.19947 Rust 24 vs Perl
    77, 2205.01556), b2 (algpseudocode, no `\State`; 2001.05033:282), c3 (`\algrule`; 0, 1, 1; 2108.05165, 2302.08993),
    c5 (`\hrule` first; 1211.4909; 1804.09646 Rust 1, Perl 3); a rule after a line is fine (c4); `\STATE` under
    algpseudocode (2603.01241) is undefined in TeX too. Reach: about 90 of run 423's 235 `<ltx:text> isn't allowed in
    <ltx:listing>` papers and about 82 of its 94 `<ltx:rule>` ones. Fix: `Tag!("ltx:listingline", auto_open => true)` in
    the algorithmic and algorithmicx bindings (Perl's `Tag('ltx:item', autoOpen => 1)`,
    latex_constructs.pool.ltxml:1284; the hint commented out at algorithm2e.sty.ltxml:225) and one "missing \item" Error
    when the auto-opened first line (Document.pm:986 `_autoopened`) holds inline content. Risks: typewriter spaces
    before the first `\item` (WileyNJDv5; 2608.15322, 2602.03247, 2607.19926; document.rs ~3466) must open no empty
    line, and algorithm2e's `auto_close` (algorithm2e_sty.rs:939) must not change; 3
  - TBLRINTARRAY — [expansion] tabularray errs "`\g__tblr_cell_N_intarray` is not a font": 2208.06445 (45 Errors),
    2606.23917 (618); fewer than 10 run-423 papers (ADV_NEXTBATCH16 §4); pdflatex not run, not rooted, the tag
    provisional; 3
  - JLCODECOLOR — [binding] jlcode's `jlrule` colour errs: 46 run-423 papers (2003.11952, 69 Errors; ADV_NEXTBATCH16
    §4); pdflatex not run, not rooted; 1
  - BEAMERMODEINFRAME — [binding] inside a frame, beamer's `\mode<spec>` for a mode the presentation does not match
    drops the material up to the next `\mode` (beamerbaseframe.sty:87 lets `\beamer@startcomment` be
    `\beamer@startcommentinframe`, which boxes it); the binding keeps it: `\begin{frame}One \mode<article> Two
    \mode<all> Three\end{frame}` reads "One Two Three", pdflatex 0 `!` "One Three" (repro
    beamer-modes/mode_article_in_frame_is_kept_red.tex; under `[handout]` the same with `\mode<beamer>`). Fix shape:
    the in-frame branch of `\lx@beamer@switchmode` drops the material up to the next `\mode`, which it now keeps; 3
  - BEAMERFRAMESPEC — [binding] `\begin{frame}<spec>` prints its specification as text ("¡beamer¿F2") and keeps a frame
    its mode hides (`<handout:0>` and `<beamer>` under `[handout]`); pdflatex 0 `!` prints neither. The binding's frame
    reads no overlay specification. The corpus uses (1105.6286, 1111.6823, 1307.1503) sit in `\AtBeginSection`, whose
    hook prints nothing here; 3
  - BEAMERUNCOVERMODE — [binding] `\uncover<spec>`, `\visible<spec>` and `\temporal<spec>` read their material
    whatever the spec's mode: under `[handout]`, `\uncover<beamer>{UB}` and `\visible<handout:0>{VH}` print, where
    pdflatex 0 `!` leaves both invisible, and `\temporal<beamer>{TB}{TD}{TA}` prints "TD", pdflatex "TA". Fix shape:
    `beamer_mode_spec_applies` as `\only`/`\alt` use it (OD #1286); 1
  - BEAMERSLIDEZERO — [binding] `beamer_mode_spec_applies` (beamer_cls.rs, OD #1286) hides only an overlay written
    exactly `0`; beamer hides any overlay that resolves to slide 0 alone: `\only<0-0>{Vv}` prints "Vv", pdflatex 0 `!`
    prints nothing (no option). `<.>` before any `+` and a `<+(-k)>` clamped to 0 are the same mechanism,
    unprobed. Fix shape: resolve the overlay to its slide set before comparing; 1
  - BEAMERMODESTAR — [binding] `\mode*` and the class option `ignorenonframetext` do nothing: text outside frames
    ("Outside one.") prints, where pdflatex prints only the frames; Perl has the same TODO
    (beamer.cls.ltxml `\beamer@modeoutsideframe`); 1
  - URLDOIPROVIDED — [binding] a `.bbl` whose `\doi` is `\textsf{…\begingroup\urlstyle{rm}\Url}` when `\urlstyle` is
    defined (2103.11008's bst preamble) takes that branch under the ar5iv preload, whose provide-only url defines
    `\urlstyle` (OD #588), where pdflatex without url takes the `\doi#1` branch: one Error per `\doi` (21 in 2103.11008)
    for a paper pdflatex builds clean, its DOIs kept as text outside the sans-serif font. With url or hyperref loaded
    pdflatex stops there ("File ended while scanning use of \@tempa"). No such paper among the census's 584 `\doi`
    users built on `\Url` (`\Url}}` shape, ENVTRK1 report). A `.bbl` with more than 100 such `\doi` ends in
    `Fatal:TooManyErrors`, the rest of the document lost past it, where main was silent (synthetic: E=101, F=1; census
    0). Options: leave `\urlstyle` to url.sty and hyperref loaded by the paper; or accept the Errors; 3
  - URLPARBLANK — [binding] a blank line inside a non-brace url, `\url|a b` blank line `c|`, gives the url "ab\parc"
    (text and `href`); pdflatex 0 `!` prints "abc" (url.sty:89 reads the url under `\obeylines`). Synthetic; 1
  - MNAFTERAMSSYMB — [binding] amssymb loaded after MnSymbol leaves `\eth`, `\Bbbk` (MnSymbol's `\Mn@Fake@Missing`
    names) undefined to `\ifdefined`, where amssymb redeclares them (pdflatex "DEF; DEF", ours "UNDEF; UNDEF";
    `\usepackage{MnSymbol}\usepackage{amssymb}` then `\ifdefined\eth DEF\else UNDEF\fi`), and a document's
    `\newcommand{\eth}` there is accepted where TeX errs. TeX itself errs on that load order ("\centerdot already
    defined"). Fix shape: a later amssymb load re-runs the provider for the faked names; 1
  - PFNESTED — [binding] a bare `\pf` never `\endpf`ed (2.09 amsart) keeps its `<proof>` open to the end of the
    section, so the next bare `\pf` nests in it (math9807091, math9512221: depth 2); TeX nests its trivlists the same
    way, with no difference on the page. Since ENVTRK2 no environment stays open (KNOWN_PERL_ERRORS #1435). Fix shape:
    none needed unless a reader asks for sibling proofs; 1
  - NEWMINTEDBEGINPOS — [binding] the content-first override of fvextra's `\FVExtraReadOArgBeforeVEnv@iii`
    (fvextra_sty.rs ~:101-105) tells the `\begin` line from the first body line by matching `\begin{<env>}` in the raw
    line, so it misfires: `\begin {pythoncode} junk` (a space) prints the `\begin` line as code; `\begin{pythoncode}
    junk %` drops "junk" under the commented-line Warning where fvextra Errors; a `%`-ended `\begin` line whose next
    line repeats `\begin{pythoncode}` drops that code line (base kept it). Synthetic. Fix shape: record the mouth's
    line number in `@i` (still on the `\begin` line) and take "first body line" in `@iii` only when the line advanced;
    guard the three shapes; 1
  - LSTENVNEXTLINEOPT — [binding] `\lstnewenvironment{code}[1][]{\lstset{#1}}{}` then `\begin{code}` with `[a, b] = 4`
    on the next line reads `[a, b]` as keys (two unknown-key Warnings + "Text dropped", the line lost); pdflatex
    prints "[a, b] = 4". The optional-argument probe crosses the line end (OD #162's mechanism). Pre-existing,
    synthetic; 1
  - SUBFILESTYPATHS — [binding] subfiles.sty:141-157 redefines `\bibliography` and (with graphics) `\graphicspath` to
    put each name through `\subfix`, so a subfile's `\bibliography{refs}` finds `sections/refs.bib`; the binding binds
    `\subfix` but not the two redefinitions; 1
  - SUBFILEENVDOC — [binding] a subfile with its own `\begin{document}` that leaves an environment open
    (`\begin{itemize}\item x` before its `\end{document}`): pdflatex stops with a Fatal (subfiles.sty's restored `\end`
    is undone by the `\endgroup` that ends the list, so the main `\end{document}` is an `\endinput`: "job aborted, no
    legal \end found"); ours 1 Error ("Attempt to close a group that switched to mode internal_vertical" at `\subfile`'s
    `\endgroup`), 0 on main. Not always invalid: nested in a body-only subfile (outer `\subfile{inner}`, inner =
    `\documentclass[../t.tex]{subfiles}\begin{document}\begin{itemize}\item Inner point.\end{document}`, writer probe
    p42) pdflatex gives 0 `!` and prints "Inner point."; ours 2 Errors / 1 Warning (main 0 E / 1 W), and "Inner point."
    is lost on main and here. Fix shape: the fake `\end{document}` leaves an open environment to the `\endgroup`, as
    TeX's `\endinput` does. Synthetic; 2
  - SUBFILEINPREAMBLE — [binding] a `\subfile` in the main preamble whose subfile has its own `\begin{document}` …
    `\end{document}` (`\subfile{sections/a}` before `\begin{document}`; review q2) empties the document: ours
    `<document/>`, pdflatex "Main: XCMDTEXT." (subfiles.sty skips the subfile's preamble and its `\end{document}` is an
    `\endinput`). The fake `\begin{document}`/`\end{document}` are armed only at the main `\begin{document}`
    (`\lx@subfiles@setup`), so the subfile's run the real ones; same on main; 2
  - SUBFILEPREDEF — [binding] what a subfile defines before its own `\documentclass` (`\providecommand{\subLocal}{…}`)
    is carried over the group's close for its preamble and outlives the subfile (`\ifdefined\subLocal` after it:
    defined; pdflatex: undefined, the definition ending with `\subfiles@subfile`'s group); same on main. The carry
    (`top_frame_new_meanings`) moves definitions only: a catcode change or register assignment before the subfile's
    `\documentclass` (`\makeatletter` there, then a preamble `\def\a@b{}`) is undone before its preamble runs, where
    main kept it (suspected, unprobed). Settles with SUBFILESPREAMBLE; 1
  - QCIRCLEGACY — [expansion] papers that ship an old Qcircuit.tex v1.x, whose `\Qcircuit` is `\xymatrix @*[o] @*=<#1>`,
    fail in pdflatex on TL 2025 too: with a zero divisor xy's `\quotient@` (xy.tex:242-252) leaves the dividend and the
    next `\multiply\A@\quotPTK@` overflows (0802.1207, a `\Qcircuit` in `align*`: ours 101 "Dimension too large" and
    `Fatal:TooManyErrors`, pdflatex 101 `!`; repro scratch_rcQCIRCUIT/r2/x2.tex). qcircuit.sty 2.6.0 dropped `@*[o]` for
    xy 3.8, so these papers likely built under xy 3.7. 112 papers of the 286-paper cluster (RC_QCIRCUITDIMEN). Legacy-TL
    track (an xy 3.7 tree), witness 0802.1207; 3
  - PICTEXDIMEN — [expansion] PiCTeX and other papers of the 286-paper "Dimension too large" cluster (RC_QCIRCUITDIMEN):
    16 papers (1306.1593, 1404.7265), and one modern qcircuit inside tikzcd (2203.10018); not rooted, the tag
    provisional; 3

## Notes (no weight; SYNC_STATUS rule 8)

Findings under the admission bar, one line each, folded from the pull requests' row fragments.

- EQDD-NESTED: a nested intertext (`\[ b $$ more $$ c \]` inside the outer one) overwrites the saved state: 1 Error and the next equation numbered (1) (pdflatex 0, (2)).
- EQDD-DISPLAYMATH: `{displaymath}` holding `$$ \[ a=b \]$$` under amsmath gives 1 Error (pdflatex 0), base the same.
- AMSPPTFORGEDMARK: a document that writes amsppt's version mark itself gets 1 Error where TeX gives 2 (TeX's second comes from amsppt.sty:63-66 expanding the forged string).
- AMSPPTVERSION: the binding's mark carries Perl's version 2.1h, TeX Live's file says 2.2; visible only in the mark's `\meaning`.
- AMSPPTMISMATCHMSG: the version-mismatch message keeps the source line break ("versions:⏎version 1.0") where TeX prints a space.
- RENAMEDCOPYWARN: a renamed copy of amsppt.sty first raises a `missing_file` Warning for its own name, then falls back to the amsppt binding (base the same).
- AMSTENRMFONT: `\font\tenrm=cmbx10` then `\tenpoint` is bold in TeX, roman here (the switches carry plain's specs).
- AMSSMCSERIES: `\tenpoint {\bf X {\smc caps}}` gives bold small caps; pdftex the medium CMCSC10.
- AMSDOCTENPOINT: amsppt.sty:549's `\document` runs `\tenpoint`, the binding's does not.
- AMSITEMMARK: label.def's `\itembox@` mark per roster item is never called by the binding's items (math0606311).
- AMSSTACKSTALE: the binding's `\demo`/`\remark`/`\proclaim`/`\roster` neither push nor pop `\envir@stack`.
- AMS67J-RECHECK: `\textonlyfont@` is now defined; recheck funct-an9706006 and math0002200 (67j residuals).
- BINDS3-NEWCMD: `\newcommand` over a binding's math symbol (or `\ordinal` after datetime) is ignored with an Info
  where LaTeX errs "already defined"; Perl the same (latex_constructs.pool.ltxml:2525-2531).
- BINDS3-PREFIXOP: `x_0 : \medcirc X` leaves one formula unparsed (2307.09497): TeX's rule that turns a binary operator
  into an ordinary symbol after a relation is missing for every operator (math parked).
- BINDS3-NATBIBTRUE: under `natbib=true`, a preamble `\providecommand{\Citep}` or `\newcommand{\Citet}` wins in ours
  where blx-natbib.def defines it at load time; base the same.
- ISSUE1134-STRIP: a cuted `{strip}` stacks its elements and takes the outer alignment (cuted: flush left), as on base.
- ISSUE1134-ANIMATE: `{animateinline}` is an `ltx:block` on its own line; TeX sets it in the line, as on base.
- ISSUE1134-HFILL: `\hfill` between two boxes of a line is a space; TeX pushes them to the margins.
- ISSUE1134-NEWLINE: `\newline` in a `{center}` stays in the line's `ltx:p` (cosmetic).
- ISSUE1134-FLOATMP: a `{center}` in a minipage in a float stays the float's.
- ISSUE1134-PICFLUSH: a lone `{picture}` set flush right stays at the left (its class is on an inner `svg`).
- ISSUE1134-DECLINDENT: `{\centering text\par}` puts the class on the paragraph container, so the line keeps its indent.
- ENVENDPAR: an environment's end (`\endtrivlist`: `{quote}`, `{verse}`, `{center}`, lists, minipage, footnote) does not run the document's own `\par`; a group-closing or counting `\par` is skipped (pdflatex runs it; base the same).
- ALGO2EPARBOX: inside algorithm2e's `\parbox`, a display no longer runs its `\par`, so the `<break/>` before it is gone, as in TeX.
- RUN423-VV: 1901.10094's `\[`/`\]` errors follow a refused `\newcommand{\vv}` (newtxmath defines it); pdflatex fails harder (67 errors); only RENEWUNDEF differs.
- TWOCLASSES: a second `\documentclass` in the preamble loads the class with 0 errors; pdflatex errs and loads
  nothing (latex.ltx:18615-18619); Perl the same.
- ETBDOCORDER / ETBPATCHDOC / ETBDOCCOPY: etoolbox on `\document` — `\apptocmd` code runs before the `\AtBeginDocument`
  hooks (TeX after), `\patchcmd{\document}` fails, `\apptocmd` on a `\let` copy fails; base the same.
- MEANINGDOC: `\meaning\document` prints `\protected macro:->\lx@begin@document` and `\ifdefprotected{\document}` is
  true (LaTeX false); `protected` keeps `\edef`/`\write` as base. No binding or TL 2025 file compares it.
- CMDDOCHOOK: `\AddToHook{cmd/document/...}` no longer warns "takes no generic hook"; the output was and is the same,
  and pdflatex is silent and runs no hook code either.
- ICMLSUPPAUTH: a supplement's repeated `{icmlauthorlist}` (1805.04591 l.541) is not printed under its heading, where pdflatex prints it; the names repeat the paper's authors.
- ICMLEMPTYLATER: an empty later `\icmltitle{}` gives `<section><title/>`; nothing is lost.
- NATBIBBORROWFAMILY: 36 bindings load natbib with `RequirePackage!` where the real file may not (cvpr, sv_support,
  aa, aipproc, …); each could borrow and claim as ijcai now does, after a census ranks them.
- IJCAIBIBNAME: `\newcommand{\bibname}` is refused on base and head alike, where pdflatex accepts it under article;
  pre-existing, not natbib's.
- IJCAINATBIBFLAG: `\@ifpackageloaded{natbib}` is now false for every ijcai paper, as with the real styles; raw
  multibib is byte-identical, apacite/theapa take their no-natbib branch.
- HYPERLINKDANGLE: a `\hyperlink` to a `\hypertarget` in a caption dangles: the core gives the id `tg` to the hidden list-entry copy and `tga` to the visible caption (base the same).
- LOFSIBLINGS: `anchor_handler` (scan.rs, Perl Scan.pm:353), `note_handler` and the declaration description still store flattened text where Perl stores the cleaned copy; not probed.
- LOFFOOTNOTE: a `\protect\footnote` in a caption is dropped from its list entry (Perl carries it); the core's list copy has no note.
- LOFSUBNUM: a subcaption list entry is numbered "a " where Perl prints "(a) " (core side).
- LOFFLOATLISTOF: float.sty's `\listof{algo}{…}` makes no list, in Perl either.
- NAMEREFDOT: a `\nameref` keeps the title's final period, which nameref.sty:69-76 strips; Perl the same.
- LSTLANGUNDEF: an undefined `language=` raises no Error (pdflatex errs); an unknown dialect falls back to the dialect-free language.
- LSTFIRSTLAST: `firstnumber=last` after a 3-line listing numbers from 3; pdflatex from 4.
- LSTHTMLKW: an HTML keyword is styled outside a tag; pdflatex styles it only inside one.
- VERBENDPAR: text, a fancyvrb `Verbatim`, text with no blank line runs on as one paragraph (pdflatex and Perl split it).
- VBOXPARA: a `<p>` opened by vertical-mode `\hbox`es outlives vertical mode (Perl the same).
- LTCHECKFREE-R13: a copy declared longtable under another name, then `\usepackage{longtable}`: pdflatex reloads it (3 errors), ours 0.
- LT-ENDORDER: a copy defining `\endlongtable` before `\longtable` pairs its `\longtable` with the binding's end.
- LT-MISSED-COLFLAG: mnras, elsarticle `[5p]`, ltablex and xltabular in two columns miss longtable's column Error.
- LT-PATCHCMD: a `\patchcmd` keyed on the tagging line of a stock `\longtable` fails, as on base.
- LT-GUARDSKIP: the stock-copy guard fails rather than skips on a TeX Live whose `\longtable` matches neither stock shape.
- FRAMEDSECTION: a `\paragraph` inside `{framed}` or a `\MakeFramed` environment puts the block's attributes on
  the sectional unit, and the text after the environment joins it (pdflatex: outside the frame); base the same for
  `{framed}`; no corpus witness.
- MAKEFRAMEDRENEW: a document's renewed `{framed}`/`{leftbar}` is ignored, the binding's wins; Perl the same
  (latex_constructs.pool.ltxml:2803-2810).
- MAKEFRAMEDTITLE: text `\FrameCommand` typesets (framed.sty's `\TitleBarFrame` title) is dropped; 0 users in 30k
  papers.
- MAKEFRAMEDNEST: a `\MakeFramed` holding only another becomes one classed paragraph where pdflatex draws two boxes;
  nothing is drawn, so nothing visible is lost.
- framed.sty:327 (`\textwidth\hsize \columnwidth\hsize` inside the box) is not mirrored; no visible effect.
- MPRUSERKEY: a document's own `\define@key{mpr}{k}` key is dropped silently under `\inferrule*` (pdflatex runs it); none outside mathpartir.sty copies in the A/B population.
- MPRNOVAL: `\inferrule*[right]` raises no Error (keyval errs: no value).
- MPRKVSPLIT: `right=a=b` prints `a=b` (keyval keeps `a`).
- MPRSTYLEDEF: `style=` prints a stray "def" in pdflatex (mathpartir.sty:348); we print nothing.
- MPRTIRSTYLE: the stub's `\RightTirName`/`\LeftTirName` hard-code `\textsc` and ignore a redefined `\TirNameStyle` (seen in 2411.02716).
- KVLONESPACE: a one-space keyval value is not trimmed (`tokens.rs:851`, Perl Tokens.pm:151), where keyval.sty trims it; a KNOWN_PERL_ERRORS candidate.
- MPRMISC: `\inferrule*` in text mode raises no PackageError; `vdots=` is dropped; `before=` is not run.
- NICEBLOCK-CTRL: `\Block[draw][fill=[RGB]{1,2,3}]{2-2}{A}` — pdflatex 3 errors (its second group stops at the first
  `]`); we mirror the cut and print "]2-2" with 0 errors.
- NICEARRAYOPTS: `\NiceArray[]{}`/`\NiceArrayWithDelims{}{}[]{}` still read `[]`; same fix if a paper shows it.
- NICECDOTSLABELS: `\Cdots_{a}^{b}`/`\Cdots:{c}` labels are left to `\cdots`'s sub/superscripts, not read as the
  line's labels.
- NOFILESK2PIN: the guard does not pin the uncited entry's own `<bibblock>`; a `has` row for it would catch an emptied entry.
- NOFILESAUXINPUT: `\input\jobname.aux` under `\nofiles` gives 0 errors in ours and Perl, 3 in pdflatex (unchanged).
- NOTEX-EXPL3STY: with no tree, `--preload=expl3.sty` still warns `missing_file:expl3` (on purpose, `expl3_sty.rs`; real LaTeX inputs the file too); belongs with SYNC_STATUS's existing `missing_file:expl3` note.
- NOTEX-CHANGESFOLD: `CHANGES_v0.8.1.md`'s sentence naming the old RED guard and the ungated no-TeX Warning is stale; the next changelog fold drops it.
- PICINSWIDTH0: a `\parpic` with no `(w,h)` (every corpus call) gets no figure `width`; picins.sty:136-137 makes it
  the object's natural width, so a long `\piccaption` wraps to the picture in pdflatex but spans the line here.
- PICINSSIDECAP: `\piccaptionside`/`\piccaptiontopside` (picins.sty:84-86) set the caption beside the picture; ours
  sets it below, and a nonzero `(w,h)` narrows it to the picture's width. No corpus user.
- PICINSINFIG: in `\begin{figure}\parpic{…}…\caption{…}\end{figure}` the outer figure takes `float="left"`; a nonzero
  width around a `minipage` holding a `{figure}[H]` comes out at the minipage's width; content kept.
- PICINSCOPYREFUSE: the loader refuses a shipped picins.sty that defines few of the binding's names; real v3.0 copies
  define all 23.
- PICINSMANUAL: the floatrow-rus manual loads picins; its manual-sweep result may move.
- ENDXREDEF-SVMONO: on a probe, raw svmono `\subfigures` numbering now matches pdflatex ("Figure 0c"; base "2c");
  none of the 8 svmono papers in the A/B changed.
- ENDXREDEF-RED: the RED repro keeps its `_red` name at status GREEN, as the old row cited it.
- TEXTSYMSHAPE-AA: `\AA`/`\aa` stay robust primitives where latex.ltx:564-565 defines macros (`\r A`): `\if\AA D` and `\protected@edef` differ from pdflatex; no witness.
- TEXTSYMSHAPE-IJ: on the no-dump branch only, `\i`/`\j` keep `\protect \i␣` (plain_base.rs), so `\if\i D` is true (pdflatex false).
- TEXTSYMSHAPE-OT1L: under OT1, `\L`/`\l` are `\DeclareTextCommand` composites (ot1enc.def:90-93); `\if\L D` differs from pdflatex.
- TEXTSYMSHAPE-STR: `\expandafter\string\o` prints `\@current@cmd` where pdflatex prints `\T1-cmd`; cosmetic.
- TEXTSYMSHAPE-OT1GLYPHS: under OT1, `\th`, `\TH`, `\dh`, `\ng`, `\dj` print where pdflatex errors (Perl the same).
- TEXTSYMSHAPE-NOEXPAND: `\MakeUppercase{\noexpand\o}` gives ø where pdflatex gives Ø (base the same).
- COVERTWONOTES: with two covers that each hold a `\thanks`, both notes go to the first cover; the XML does not say which cover owns which.
- PNOTEGUARDH1: the guard's `_continued`/`_before` loops check the note appears once; they could also check it sits inside the `<h1>`.
- ITEMBEFORELIST: a document's own `\item` set before an itemize, enumerate or description is still replaced; `\let\olditem\item\def\item#1,#2{\olditem #1 (#2)}` then `\begin{itemize}\item {X}, {x}` prints "X, x" (pdflatex "• X (x)").
- LETITEM: a document's `\let\item\mymacro` (a let, not a def) is still rebound by a trivlist, as before.
- AMSPPTADDTO: `\addto` is defined only when undefined, where amsppt.sty:87 redefines it; babel's `\addto` still feeds the size hooks either way (babel.def:1159).
- AMSPPTNOBREAK: amsppt's `\nobreak` (:558-560, swallows the next `\penalty@`) and `\eightsmc`'s load-time cmcsc8 (:152, :284) are not copied; neither changes the output on the witnesses.
- AMSPPTSPACING: the math parser classifies spacing by absolute font size, so one formula of math0206177 (l.406) parses at 8 pt but not at 10 pt (math parked).
- AMSREFSIFSTAR: the starred list's reader skips spaces before `*`, amsgen's `\@ifstar` does not: `[\resetbiblist{9}] *{prefix={B}}` is 1 error and "*prefix=B" in pdflatex, silent keys here.
- AMSREFSNOERR: a blank line before `*`, or an unbraced key value, gives 0 errors where pdflatex errs.
- LLNCSITEMLABEL: `\label` after `\item[tag]` refers to the tag text, not the number (as the kernel's `\@thm`).
- LLNCSHEADSTOP: llncs class theorem heads lack the full stop pdflatex prints.
- SPRINGERTHM: svjour3, svmult and svproc bindings lack the same `\@Thm`/`\@spthm` family (no witness found).
- BACMMLFENCE: under `--cmml` each fence cell is `cerror` `fragments` content inside a formula now counted parsed.
- BASPLITWARN: empty delimiters on a block split by a nested block warn once per spec; TeX warns once per section.
- BALOCATOR: the blkarray Missing-delimiter Warning says `at Anonymous String` (no source location).
- BANESTEMPTY: pdflatex draws an empty `(   )` section after a nested block that ends its fenced block; we draw none.
- BARULEORDER: HTML shows `2 | )` where pdflatex prints `2)|`; a fence cell's `text=` shows its first child only; the `tex=` reversion holds `\lx@intercol` (pre-existing).
- BOXRESIZESTARREVERT: `\resizebox*`'s reversion drops its star, so the reverted box scales the height alone (Perl the same).
- BOXADJUSTWIDTH: adjustbox ignores `width=2\width` (its binding's own gap).
- BOXFALLBACKREDEF: a Fallback or Borrowed name stays refused after a group-local redefinition (`{\def\abst{}}\newcommand{\abst}{A}` under OmniBus); this batch fixes the `Stub` case only.
- BOXRENEWUNDEF: `\renewcommand` of an undefined name never errs, and `\newcommand` of a defined one gives an Info where LaTeX errs; Perl the same.
- GSCALEDDROUND: `\Gscale@box@dd`/`@dddd` compute the scale from sizes rounded to 0.1pt (graphics_sty.rs:305-311, :325-333): `{2cm}{1cm}` gives 1.99649 for 2.
- CITEEMPTYBIBLATEX: biblatex's key-less `\textcite[a][b]{}` keeps its notes, "(a , b)", where pdflatex prints "<empty citation>" (the charter's keep-the-authored-text rule; OD-1216).
- CITEEMPTYNUMBERS: numbers-mode `\citet{}` prints nothing where pdflatex prints a stray "]".
- CITEEMPTYSUPER: super-mode `\citep[see][p.~2]{}` gives "see  p. 2" with two spaces (HTML collapses them).
- CITEEMPTYSTAR: `\citep[][*]{}` gives "(, *)" where pdflatex prints "(*)", as base.
- FAREGULAROUTLINE: `[regular]` takes FA4's `NAME-o` outline: wrong for `\faStarHalf[regular]` (⯪; pdflatex an outlined half), missed for `\faHandPointRight[regular]` (☛, not ☞); needs an FA5 table.
- FAFARCLASS: `[regular]` keeps class `fas` where FontAwesome 5 uses `far`.
- FA4's `tex=` shows `\faIconFromMacro{…}`; a measured-only icon (`\settowidth{\w}{\faTwitter}`) is still named in the Warning.
- ar5iv-css follow-up: `font-variant-emoji: text` on `.fa` and `.fas`.
- PRINTCONTENTSPAR: the `\par` before a partial table is unconditional, so an empty window still splits a paragraph (`A \printcontents[s]{}{2}[1]{} B`: pdflatex one line, ours two).
- TOCDEPTHEMPTY: `\setcounter{tocdepth}{-2}\tableofcontents` lists every unit where TeX prints none; lists of figures and tables and `\printlist` ignore a `tocdepth` below the figure level.
- TOCLISTCONV: subfigures join the list of figures, and a bibliography with no `\addcontentsline` the contents, where TeX lists neither; `\contentsuse{name}{ext}` lists are not probed.
- Partial lists follow document order; TeX lists floats in page order (a float that drifts past `\startlist`).
- SALVFRACSTYLE: a salvaged `\frac` in a display row is marked text style where pdflatex sets it display size.
- AMSREFSTHEBIB: under amsrefs, `{thebibliography}` is `\bibdiv\biblist` (amsrefs.sty:1269-1275), so a `\bib` inside it prints where it stands; ours sorts it, as base (repro `scratch_AMSREFSORDER/r3/m/m08_thebib.tex`). Fix: mark it too.
- AMSREFSCITESORT: amsrefs' default `sorted-cites`/`compressed-cites` (amsrefs.sty:1605-1663) are not honoured: `\cite{Zeta,Mu,Alpha}` gives `[1, 3, 2]` (PDF `[1–3]`).
- AMSREFSCITENOTE: `\cite{key}*{note}` renders `[2]*p. 3` (PDF `[2, p. 3]`); AMSREFSSTAR: `\bib*` stored entries (`\DefineJournal`) are not handled.
- ARABTEXARABMODE: `\begin{center}` or a nested `arabtext` inside `arabtext` is accepted where TeX errs.
- ARABTEXLT: a `<` inside a nested argument of `\RL`/`arabtext` (`\mbox{x<y>z}`) is still read as a Roman insertion.
- COLLCELLTEX: an `array`'s Math `tex` attribute shows the `\\` that collcell inserts before the end.
- CREFBOXREPLAY: a `\cref` measured in a box that never reaches the page (`\settowidth`, an unused `\sbox`) replays no held Error (pdflatex 2, ours 0); RED `cleveref_reference_in_an_unused_box_replays_red`.
- CREFREPLAYONCE: two references printing one erring held tag give 1 Error, pdflatex 2 (by design, ruling 7e).
- CREFSIBLINGLABEL: a label in a caption-less sibling minipage ties to the outer figure ("Figure 1"; pdflatex "??").
- CPAGEREFNAME: `\cpageref` prints the type name and number (Perl-shaped), cleveref "page 1"; its replay follows ours.
- CREFHANGU81: pdflatex hangs on `\Cref`/`\nameCref` derived from a `\crefname` holding U+0081; not an oracle there.
- FATALCAPOD: the Rust-only consecutive-error cap (500 same errors, then a Fatal, `error.rs:251`) has no OD entry.
- REQUIREBRACEMSG: `RequireBrace`'s message lacks Perl's "; Got <tok>" (Base_ParameterTypes.pool.ltxml:131).
- GROUPCAP: no grouping-level cap; TeX stops at 255 levels ("TeX capacity exceeded", tex.web §274).
- DELNULCAT: after `[utf8]{inputenc}` our `\catcode127` is 13 and `\catcode0` 12 (pdflatex 15 both): `{007F}` declares.
- UNIHEXLOWER: `\DeclareUnicodeCharacter{007a}{y}` is accepted; TeX's `"007a` stops at `a` and errs.
- NODUMPT1DECL: NODUMP, `\UseRawInputEncoding`, `[T1]{fontenc}`, `\DeclareUnicodeCharacter{2212}{-}`: 0 errors, "2212-" dropped (dump 1 Error, pdflatex 2); suspect t1enc_def.rs's `\providecommand`.
- NODUMPUNDEF: NODUMP leaves `\LoadFontDefinitionFile` and `\pickup@font` undefined (base the same).
- CAT15TEXT: catcode 15 reads as other (mouth.rs:1667, Perl Mouth.pm:282); pdflatex errs "invalid character", drops it.
- LATIN1DECL: under the UTF-8 mouth a top-level `{00E9}{Y}` is ignored (the Latin-1 invariant of sect08); pdflatex "AY".
- LSTINTERNALS: after LSTDEINIT, a copied `\lst@DeInit` lowers `\lst@newlines` by one per `\lstinline` (pdflatex 0; the binding runs neither InitVars hook, listings :701-702), `\lst@maxwidth` stays 0pt (pdflatex 5.2778pt), and `\lst@float` is `\relax` at top level (`\ifx\lst@float\relax` true; listings leaves it undefined) — revisit with LSTDISPLAYINIT, which lands after this.
- EXPANDLONG: `\ifx` equality of two macros ignores `\long` (`expandable.rs:212-215`); TeX's `call`/`long_call` differ.
- ENDLINECHAR-RANGE: `\endlinechar` past ±32767 wraps through `i16` (mouth.rs `value_of() as i16`; Perl is right), and `\endlinechar=0` counts as inactive (mouth.rs `eol > 0`, as Perl); TeX's test is `<0 or >255`.
- CYCLEOOMCAP: a loop the cycle guard cannot see ends in `Fatal:oom:alloc_failed` under `ulimit -v` alone, not the box cap (`--max-memory` gives `Stomach:MemoryBudget`).
- CHANGESDRAFT (DG 2026-12-05): the changes package's draft-mode `\deleted` text and `comment=` remarks stay dropped in the HTML; the row became CHANGESFINAL.
- EQDD-INNERNUM: an `{equation}` in a footnote inside the intertext gets (3) where pdflatex prints (4) (q07); `$$ \begin{eqnarray} … $$` (q10); the label half of the inner-counter quirk (`s09` H, `s04` b).
- EQDD-TAGKEEP: a `\tag*{S}`/`\tag{A}` before a text intertext is lost (q03, q11); EQDD-ALIGNSTAR, EQDD-NONUMBER as in the batch report; EQDD-DMRENEW: a document `\renewenvironment{displaymath}` still clears (r06, the binding is locked); EQDD-NESTGUARD: no guard row for a nested `{equation}` (`x = \parbox{3cm}{\begin{equation} a=b \end{equation}} c=d`).
- FONTENC12PT: under `[12pt]` the body font and size after fontenc (probe `scratch_revFONTENCPICK/q04_12pt.tex`).
- PICKUPSTANDINS: two other `pickup_font` stand-ins to audit against `\pickup@font`: `amsmath_sty.rs:2952`, `latex_constructs_rust_only.rs:1260`. KNOWN_PERL_ERRORS #477 could name fontenc.sty.ltxml's missing pickup too.
- IJCAILEFTCITE: `\leftcite x\rightcite` prints "[x]]" (TeX "[x]"): ijcai21.sty:284 defines `\leftcite` as a raised "[", the binding's `\let` to `\cite` is Perl's (`Let('\leftcite','\cite')`).
- IJCAINUMSEP: under IJCAI, numeric bibitems' `\cite{a,b}` prints "[1, 2]" where TeX prints "[1; 2]"; an empty note `\cite[]{a}` loses IJCAI's trailing ", ".
- LSTINLINEGAPS: inline widths the same on base and head but off from pdflatex: `showspaces` 15.0 vs 22.5pt (the visible-space glyph), escapechar content 32.6 vs 86.4pt, `\lstinline!x_1!\lstinline!x_2!` 35.56 vs 27.76pt, `\ttfamily\small` 61.08 vs 66.15pt; probes `scratch_revLSTSIZER/p/a1.tex`-`a3.tex`.
- XYTXTDEPTH: a multi-line `\txt` in an `\xymatrix` cell has too little depth (146.9 vs 211.7pt, 2410.03560's first diagram, base the same); probe `scratch_revLSTSIZER/wx/xy1.tex`.
- LSTKEYWORDCLASS: our `\@listingKeyword` lacks Perl's `class` property (listings.sty.ltxml:1502-1506); nothing emits the constructor. minted's frozen cache (`minted_frozencache.rs:351`) also emits `\@listingGroup` and now gets the `#2` sizer.
- XPATCHROBUST: `\xpatchcmd` on a robust binding (unhooked: an Info; after `\xpretocmd`: refused as unscanable) where TeX patches `\N␣`; `\pretocmd\label` fails where TeX succeeds (both pre-existing).
- MEANINGLETCOPY: after a hook, `\meaning` of an earlier `\let` copy and of `\csname N \endcsname` is the bare name.
- PATCHNATIVE: 18 of 34 kernel/package `\patchcmd` targets differ from pdflatex on base and head alike (native closures `\@maketitle`, `\thebibliography`, `\@footnotetext`, `\@startsection`; amsthm `\@begintheorem` the other way; `\newcommand[opt]` bodies). Probe `scratch_revMEANINGPROTECT3/t/q1.tex`.
- MEANINGPKGROBUST: a robust name a package redefines (amsmath's `\int`/`\qopname` operators, ulem's `\emph`) shows the kernel wrapper; `\expandafter\meaning\noexpand\hat` prints the wrapper (TeX `\relax`); macro-backed bindings (`\textbf`, `\underline`, `\pmod`) print our bodies (F3/QA53).
- AMSCOPYROUTE (DG ruling): route renamed amsmath copies (`amsmathred.sty`, `amsmath-modif.sty`) by content identity.
- SUBCAPTF: a sub-caption ignores its parent type's `textformat=` (`\captionsetup[figure]{textformat=period}`: pdflatex "(a) sub [.—]", ours no `.`); the `sub*` passthrough skips the text format. Pre-existing.
- TOCQUAD: `\section{Quad end\quad}` adds a `<toctitle>…Quad end&#x2003;</toctitle>` (the title drops the `\quad`); the `trim_end` comparison in sect04.rs sees only spaces. TeX's .toc keeps the `\quad` too; content equal.
- PGFRCSPLAIN: plain TeX `\input pgfrcs.tex` with a paper's own copy has no binding to take the old call forms.
- OPTARG395: `\newcommand\oc[2][d]{}` then `{\oc[a}]b}`: `read_optional_delimited` still takes the `}` TeX stops at.
- ISOARG395: constructor-isolated arguments never meet TeX's `}`: `\footnote` 0 Errors against pdflatex's 1, `\text` 0 vs 8, `\underline`/`\textsuperscript`/`\thanks` 0 vs 2, `\operatorname` 0 vs 7, `\hat` 0 vs 6. Content kept.
- AMSTHMNEWTHM: under cleveref a plain `\newtheorem` now raises the extra-`}` error at `\@nthm`/`\@ynthm` after an existing `\csname` error, where base let the argument run to the end of the file (a content gain).
- THANKSACCENTEND: `\thanks{Universit\'e}` (text ending in an accent, operand unbraced) is written as plain text with one Warning; text kept. Suspected FIELDCOVER's root.
- BLXMCDBBX: a `\multicitedelim` in a native `.bbx` or a replaced `.def`/`.sty` (rgk-*/rgzm-* `.bbx`, biblatex-ms.def, hgbbib.sty) is never read: only `.cbx` files are.
- BLXTEXTDELIMDOC: a document's own `\textcitedelim` is not read (its biblatex.def body names `\addsemicolon` and `\addcomma` under `\iftextcitepunct`). Not probed on the corpus.
- AR5IVOPEN-BLX: the "listofitems (365 Errors)" cluster is biblatex's `\true`/`\false` (OD #1231); 1811.01740 (ar5iv #38/#195): 36 Errors its source gives pdflatex too (`\StrChar`, no xstring).
- BLXBBLLVERB: biblatex.sty:9022-9023 names `\lverb`/`\endlverb` for the `.bbl` read; the binding defines neither. Not probed on the corpus.
- BLXALIASLOC: the "No alias for entry" Warning is located "at Anonymous String" (not `gullet::get_source_location`'s line) and ends in spaces, as every `\PackageWarning`.
- C1NOOPCATCODE: under `[utf8]` a no-op C1 catcode reassertion (`\catcode142=\the\catcode142`) owns the byte, so a stray `<8E>` errs and is dropped, as pdflatex.
- ACMTHANKSAUTHOR: acmart `\author{Ann Able$^{1}$\thanks{T} \and Bob Baker}` is invalid input (pdflatex "TeX capacity exceeded"), so no row.
- LIPICSNOTL: lipics-v2019 is not in TeX Live 2025; its five-argument `\author` is covered by witness 1906.11649 only (0 errors, byte-identical XML).
- GSCALEALIGN: 1908.02166 left REGTAIL's `\endgroup` list: graphics/scalerel box argument at the cell's count (KNOWN_PERL_ERRORS #931 addendum), 80 → 0 errors.
- GLSUNPRINTEDTITLE: a reference to a glossary entry no list prints carries the entry's description as its tooltip; Perl's `title` is empty. Kept.
- GLSIDALLLISTS: the `GLOSSARY:` object's `id` is set for one list only, where Perl's rescan sets every list's; no output depends on it.
- MKIDXIDSCAN: MakeIndex registers `ID:` only for the entries it lists, not by Perl's rescan (MakeIndex.pm:65, Scan.pm:427-445); the fields read match Perl.
- JAUMSRUNIN: a run-in setter printing `#1` and appending `\begin{tabular}#1` to a store is not rerouted; it stays the class's line, 0 errors. No witness.
- LSTBOXIF: the listings binding's `\lst@boxtrue` is a no-op, so `{\lst@boxtrue \lst@ifbox YES\else NO\fi}` prints NO where pdflatex prints YES.
- LSTENDIGNORE: a listing environment's end skips `\lst@doendpe\@ignoretrue` (listings.sty:2218-2219): `\end{x}` then `B` reads "] B", pdflatex "]B".
- LSTWFTEE: an `\lstinputlisting`/`\lstinline` inside an open `\lst@BeginWriteFile` is displayed and not written; pdflatex hides it and writes it.
- IFINNERPAR: `\ifinner` is true in horizontal mode in a `p{}` cell and a `\parbox`, where TeX says false (kernel, pre-existing).
- NOINDENTLIST: in a minipage a list's first two items carry `ltx_noindent`, the third not (tests/alignment/vmode.tex; tex_paragraph.rs `next_para_class`); renders the same.
- QA47RF: the verbatim constructor sets `\@currenvir`, not `\@currenvline`, so an `env/verbatim/begin` hook reads the enclosing line (Perl never sets it, KPE #1405).
- QA47RG: `\begin{foo}…\end{center}` (`foo` a `\newenvironment`) gives 2 Errors and 1 Warning where pdflatex has one `\@badend`; Perl the same.
- LTXGRIDVSPACE: `\usepackage{ltxgrid}` warns "Failed to recognize \@vspace" (ltxgrid.sty:2579); pdflatex does not: our `\@vspace` is not latex.ltx's.
- MODERNCVNAME: moderncv's `\name{A}{B}` (moderncv.cls:221) is undefined in the binding (Perl the same); 1 Error.
- STARTTOCTWICE: a second `\@starttoc{<ext>}` gives a second full list, pdflatex an empty one; amsart.cls:1162's `\let\tableofcontents\relax` unbound. Kept (OD #1241).
- NTHMPERIOD: under ntheorem a `\newtheorem{obs}{Observation}` head ends with "." where pdflatex prints "Observation 1" (thmtools or not). Pre-existing.
- VPAGEREFSTUB: `\vpageref` stays Perl's locked `\ref` stub ("1" where pdflatex prints "on this page"), not rerouted to `\@vpageref`.
- FIELDCOVER: `gullet::field_cover_of` ends a field macro's cover before the operands it reads (`B\a'e`: cover `\a'`); the emitter compensates (`past_what_it_set`). Refactor, own A/B.
- BLXALIASPUNCT: `natbib=true` `\citetalias[see][p.~2]{k}` prints "see Paper I, p. 2", pdflatex "seePaper I, p. 2" (blx-natbib.def:66-80); content equal.
- BLXMISSINGONCE: biblatex's `missing_entry` Warning comes once per `\printbibliography` (three lists, three Warnings); biblatex warns once.
- C1BYTEACTIVE-c: a `\catcode`\<8E>=13 \def <8E>{\'e}` before `\usepackage[utf8]{inputenc}` is overwritten by our utf8.def reload, which TeX skips (inputenc.sty:76). Unprobed.
- FMMARKCHAIR: acmart `\author{Ann Able$^{1}$ (chair) \and Bob Baker$^{2}$}` keeps an italic `<sup>1</sup>` inside Ann's `<personname>`. No witness.
- LABELCREFMIXED: `\labelcref{fig:a,tab:a}` prints "1 and 1" where cleveref prints "1 ??" and warns of mixed types (cleveref.sty:1027-1037); no Warning.
- CREFRANGEMIXED: `\crefrange{eq:a}{fig:a}` prints "eqs. (1) to 1" where cleveref prints "?? 1–1" and warns of mixed types (cleveref.sty:1110-1135); no Warning.
- CREFREVERSIONLX: `$\cref{eq:a,eq:b}$` reverts in `tex=` to its `\lx@cref{…}` internals, not to `\cref{eq:a,eq:b}`; base the same.
- SALVTRAILERFATAL: `salvaged_trailer` (constructor.rs) discards its `beforeAfterGroup` digestion: a second Fatal there is counted, its partial output dropped. Suspected.
- EMPHEQITX: `\intertext` in an `{empheq}` keeps its text with no diagnostic where empheq.sty:221-231 errs and gobbles it (pdflatex 2 `!`). Fix: an Error that keeps the text.
- EMPHEQNOALBR: an empheq body opening with `\noalign\bgroup` is read unexpanded, unlike TeX's `scan_left_brace` (§785): `left` stays in front, the `\omit` error stays.
- MULTLINEMC: `\begin{multline}\multicolumn{1}{l}{X}\\ a=b\end{multline}` gives 0 Errors, pdflatex 8 `!` (amsmath's leniency, with or without empheq).
- EMPHEQFORMS: empheq's `left` with arydshln's `\hdashline` leading the body, and `overload2`'s `\[…\]` with `left`: not probed.
- WRAPIMGCAP: a `width=\columnwidth` image in a wrap float (`panelwidth` 2.5) runs past the HTML page's edge; cap it in CSS (LaTeXML.css, ar5iv-css), clamp `--ltx-panel-width`.
- FOOTREFTEXREV: `$a\mbox{\footref{fa}}$`'s `tex=` is the expansion `a\mbox{\hbox{\@textsuperscript{\ref{fa}}}}`, not `\footref{fa}`; Perl the same.
- BRACELESSAMP: a cell-ending token where TeX's box reader errs is silent: `\text&` in `align` (pdflatex 12 `!`), `\text{b\\c}` (61), `\scalebox{0.8}{b\\c}` in a tabular (9); ours 0.
- RESIZEREV: `\resizebox{2cm}{!}{c}` reverts in `tex=` as `\resizebox{3729359}{}{c}` (scaled points, the `!` lost); `\resizebox*{2cm}{1cm}{y}` loses its star.
- GLSNOHYPER: `\gls*`, `\gls[hyper=false]`, `hyperfirst=false`, `\glsdisablehyper` link where pdflatex does not; `\glshyperlink` does not link. Perl the same.
- GLSIDUNIQUE: a glossary entry's id is not made unique (Perl `glo.main.ledgerb`): a user `\hypertarget{glo.main.ledger}` loses its registration, so its tooltip changes.
- GLSFIRSTCOPY: a glossary printed twice links its references to the last copy; pdfTeX keeps the first. Perl the same.
- ITEMLABELLOC: an Error in an item label's tag (`\item[a_b]`) is located "at Anonymous String." with no line, where pdflatex gives `l.N`.
- PGFEXPERRS: "Dimension too large" inside pgfmath's `exp` series: `exp(10)` pdflatex 4 `!`, ours 1; `tanh(10)` 8, ours 2; the values are equal.
- PGFDOMAIN: pgfmath domain errors are silent: `sqrt(-4)`, `ln(-1)`, `asin(1.002)` 0.0, no Error; `x/0`, `divide(x,0)` a Warning where pdflatex gives 2 `!`.
- PGFPRIMCLAMP: a pgfmath primitive's operand past `\maxdimen` (`\pgfmathadd@{20000}{1}`) is clamped with no Error; TeX errs "Dimension too large".
- PGFOVFMSG: pgfmath's overflow Error has two forms, with and without "Input was: …" (the parser's `+`/`-` lack it); make it one.
- PGFDIMENREG: `sqrt(\dimen0)`: pdflatex 3 `!` (reads `\dimen`, then `0`) and `0` with units; ours 0.00000 with units, no Error (base 0.0).
- PGFSCANALL: pgfmath scans a builtin's first two operands as `#1pt`: `ifthenelse(1,20000,3)` errs "Dimension too large" once, pdflatex 0 `!` (it returns the text).
- PGFUNITFLAGS: pgfmath's units flag: pdflatex declares units for `gcd`, not for `scalar(<dim>)`; ours the opposite (base too). Effect on drawn geometry unprobed.
- PGFPOSTUNIT: a unit after a pgfmath function call (`sqrt(2)cm`) gives a value and no Error; pdflatex 2 `!`.
- IEEEDESCFONT: `IEEEdescription`'s label is bold where pdflatex sets it in CMR10 (`ieeetrantools_sty.rs:921`); base the same.
- QA14K4-PBR: `\parindent` stays 15pt where TeX zeroes or sets it (float body, `\caption`, `\marginpar`, `\footnote` 1em, `\centering`, `\raggedright`, center). Own A/B.
- QA14K4-TABU: tabu's paragraph columns (`X`, `p`) not checked for `\parindent\z@`.
- QA14K4-FONTEM: an em at a size with no TFM is cmr10's (Font.pm:535-549, `Font::get_metric`): 14.4pt em 14.40004pt, pdflatex 14.09984pt (ot1cmr.fd's cmr12); extsizes `\parindent`s.
- XCPRELOADNAMES: six bindings (quantumarticle, aa, aas, moderncv, icml, mnras) preload xcolor `dvipsnames` that Perl and the class do not. Own A/B; keep 2509.13010's `ForestGreen`.
- VARIONOSPACE: `\usepackage[nospace]{varioref}` is ignored: `\ref{a}\@vpageref[here]{a}` reads "1 here", pdflatex "1here" (varioref.sty:799-800).
- THMTORIGLATE: thmtools+amsthm, then `\thmt@original@newtheorem{obs}{Obs}`: 0 errors, pdflatex aborts (amsthm.sty:93). RED `package-bindings/thmtools_original_newtheorem_after_late_amsthm_errs`.
- CRTHMCREFSPACE: create-theorem + cleveref: `creftype` tags carry a leading space (`<tag role="creftype"> theorem</tag>`), "See  theorem 1"; cause not traced.
- MERGEATTRQN: `merge_attributes` (document.rs ~3831) keys attributes by local name, so an `xml:lang` merges as `lang`; reachable only through DOM-level bindings.
- FLTWXFLOATCALLERS: `before_xfloat` callers not modelling `\@xfloat`: acmart teaser/margin floats (acmart.cls:991-1004, :2202), JHEP `@half@double*` and floatingfigure (revQA14Ab q1-q7).
- WRAPZEROWIDTH: `\begin{wrapfigure}{r}{0pt}` (natural width, wrapfig.sty:59-65): `\hsize` 345.0pt in the body, pdflatex 0.0pt; base the same.
- WRAPSTUFFWIDTH: `\begin{wrapstuff}[type=figure,width=0.4\textwidth,r]` warns "Missing number" (`\textwidth` 0pt inside, wrapstuff.sty:337-342; `set_wrap_width`).
- JAUMSINPLACELOCAL: in-place `\address` opening a store tabular: 2 errors, pdflatex 0 (no empty call, OD #1227). RED `sectioning-frontmatter/raw_class_address_printed_in_place_opening_a_store_red`.
- FLTWSUBCAPBOX: IEEEtran `\subcaptionbox{…}[0.48\columnwidth]` has no `panelwidth`; a graphic gets 0.491 (PDF 0.48). RED `captions-floats/ieeetran_subcaptionbox_panel_widths_red.tex`.
- FLOATFLTTABWIDTH: a floatingtable's `\hsize` (floatflt.sty:131-137 `\tabbredd`) is 52.3334pt for `{tabular}{cc}abc & def`, pdflatex 52.33344pt.
- STOREBRACKETSPELLING: `store_structure_setters` finds a store's opener by spelling (`STORE_BRACKETS`): a `\tabular` store or a `\let` copy of `\begin` keeps base's two errors.
- ITEMLABELAUTOREF: a labelled description item's `autoref` tag is `item <text/>`, empty (`footnote_in_an_item_label_is_made_once`); unconfirmed against pdflatex's `\autoref`.
- CREFPREFIX-SUBEQ: our amsmath locks `\subequations` (Perl amsmath.sty.ltxml:765-766): cleveref's (cleveref.sty:2921-2930) never runs; prefix `[]`, pdflatex `[2]` (`cleveref_prefix_subequations`).
- EMPHEQLEFTCR: a `\cr` in `left`/`right` (`left={\CR}`, `\CR` = `A \cr B`) is kept with no Error (pdflatex 2 `!`), as any `\cr` outside an alignment; Perl the same.
- EMPHEQTAB2X: a tab in `left` or `right` is 1 Error per display where pdflatex has 2 (empheq sets each twice).
- EMPHEQLBRW: `left=\empheqlbrace` gives 2 `unparsed_math` Warnings per display (OPEN with no CLOSE); the fence is not grown to the display's height.
- EMPHEQLSTYLE: `left` is set in the cell's display style where TeX uses text style (empheq.sty:149): a `\frac` in it is display-sized; in `{equation}` `\ifinner` there is false (pdflatex true).
- RHAILOCWALK+: a message's location walks past `digest()`'s mouth as Perl's `getLocator` (Gullet.pm:150-162; OD #1247); a `.bib` field's Error may now name the `\bibliography` line, not checked.
- AMPLOC: a stray tab's Error, raised as the document is built, says `at Anonymous String.` (`A & B` in a paragraph; base the same; Perl no `at` line); TeX gives the line.
- STRAYAMP2: a stray tab outside any alignment gives 1 Error per paragraph where Perl and pdflatex give one per tab (`Text A & B more \mbox{C & D}`: ours 1, Perl 2); the content is kept.
- EMPHEQEGROUP: a stray `\egroup` in `left`/`right` gives "Attempt to close boxing group" where TeX gives "Extra }, or forgotten $" twice; base the same.
- FA5FMWORDS: an icon's name and `[style]` count as printed words in the frontmatter checks (`\faHome \, \href…`: "home" missing; base too); a spurious Warning, no witness.
- FA5NOTESPACE: `\footnote{\faIcon*{file} x}` drops the space after an icon that starts a note (base too); pdflatex keeps it.
- FA5DICESPACE: `\faDiceD6 F` loses the space (Number parameter); pdflatex keeps it.
- FA5AUTHORICON: `\faIcon{github} \, \href…` written in an author line is still read as printed words (an affiliation "github https://…"), as on base; `\faXxx` macros get the icon reading.
- FA5STYLEWARN: `\faStyle{regular}\faAnchor` (no regular anchor) prints the solid glyph as pdflatex does, without its style-substitution Warning.
- FA5SELECT: `\faRepeat` is undefined; `\faWifi 2` and `\faDice…` ignore `\fa__select:nw`'s digit reading; `\faIcon{ file}` trims where pdflatex errs.
- FA5DELIMCALLERS: other `read_delimited_balanced` callers (base_parameter_types.rs:738, :767; nicematrix_sty.rs:1114) read past `\par` and `}` to the next `]`; only ltcmd's `o` stops.
- FA4WIDTH: FA4's `\faicon`/`\faIconFromMacro` boxes are as wide as their name text (`\faStar` 26.42pt, pdflatex 9.28pt); the TFM slot width is the fix.
- FA5FIXED: `\usepackage[fixed]{fontawesome5}` is ignored: `\faStar` keeps its glyph width (11.25pt) where pdflatex boxes it in `\makebox[1.5em][c]` (15pt), generic-helper.sty:49.
- FA5SKIPLOG: the contrib test `icon_table_is_the_mapping` skips with `eprintln!` only (as pathname.rs:1612), never reaching `test-skips.log`; move the skip-log writer into latexml_core.
- FA5DEFVER: the icon table and slots assume fontawesome5 5.15.4; on an older TL's mapping.def the test fails instead of skipping; gate on its `\ProvidesExplPackage` version.
- FA5MATH: `$x\faStar$` keeps the icon (11.25pt) where pdflatex sets the slot's mathcode char (`+`, 7.78pt): an undocumented beyond-TeX choice, needs an OD line or a ruling (FAICONMATH).
- FONTSIZEHUGE: `\Huge` is 29.86pt (Perl's size table) where article.cls gives 24.88pt (`\Huge M` 27.32pt vs 21.15pt), so text and icons under `\Huge` are about 1.2x wide.
- FONTIDERR: no "Missing font identifier" for `\textfont9=\csname nofont\endcsname` or `=\noexpand\textfont`; `\textfont9=\font` stores `\font`: route read_value(Token) via read_font_ident.
- SHOWACTIVE: `\show~` drops the `~=` prefix (pdflatex `> ~=\protected macro:`): tex.web §1294 prints the left-hand side whenever cs≠0, ours only for a catcode-CS token.
- SHOWPAR: `\show\par` gives `\par=\par`, where pdflatex shows LaTeX's `\protected\long macro`.
- MATHFAMFIRST: `{\textfont1=\x $a+b$}` sets a, b upright; pdflatex italic (LaTeX's `\check@mathfonts` resets the families at the first math).
- MATHFONTEARLY: math fonts exist before the first math: `\the\fontdimen6\textfont2` gives 10.00003pt (pdflatex 0.0pt), `\the\skewchar\textfont1` 127 (pdflatex -1).
- FDIMROUND: `\the\fontdimen2\font` of cmr10 gives 3.33334pt, pdflatex 3.33333pt (TFM scaling rounds differently).
- NULLSKEW: `\the\skewchar\nullfont` (after a Missing font identifier) gives 0, pdflatex -1.
- FDIMNULL: `\fontdimen22\textfont9=1pt` (the null font) is kept, `\the` gives 1.0pt; pdflatex errs "Font \nullfont has only 7 fontdimen parameters" and gives 0.0pt.
- UNDEFACTIVEFONT: `{\catcode`\?=13 \fontname?\x}`: "Missing font identifier: ?", then "nullfont?" and Undefined ?; pdflatex "cmr10" (Undefined, the `?` dropped before the font is read).
- FONTCHARIC: `\the\fontcharic\x`f` (`\font\x=cmr10`) gives 0.0pt, pdflatex 0.77779pt.
- UNDEFCOUNT: an undefined control sequence errs once per name: `A\undefa B\undefa C\undefa` gives 1 Error, pdflatex 3 (Undefined control sequence at each use); predates QA47RB.
- UNSETFAMCOPY: `\textfont9=\textfont13` (unset) stores the current font (`\fontname\textfont9` cmr10, pdflatex nullfont); gullet.rs read_value(Token) misses read_font_ident's null-font rule.
- NULLIFFONTCHAR: `\iffontchar\nullfont`A` is true while `\fontcharwd\nullfont`A` is 0.0pt; pdflatex false (etex.rs fontchar_coverage: no font = covered).
- FONTCHARMETRIC: `\fontcharwd` gives cmex10 `A` 7.50002pt (pdflatex 8.75002pt), cmsy10 `A` 7.50002pt (7.98471pt), `cmr10 scaled 1200` 8.80824pt (9.00002pt); predates QA47RB.
- PLAINFAMS: LaTeX documents start with plain's families 4-7: `\fontname\textfont5` gives cmsl10 (4 cmti10, 6 cmbx10, 7 cmtt10); pdflatex nullfont.
- FONTCHARGUARD: fontchar_reads_font_identifier row A uses `\x`=cmr10, the current font, so a fallback passes too; use cmbx10.
- QA47REB: a box environment in a begin hook (`\AtBeginEnvironment{thm}{\begin{minipage}{3cm}}` + its `\end` hook): 3 Errors, pdflatex 0, text kept, the box lost; base and Perl the same.
- QA47REB-SAMEPAGE: `\AtBeginEnvironment{onehalfspace}{\begin{samepage}}`: pdflatex 0 `!`, ours 1 Error and 1 Warning, base the same; a second QA47REB probe, its mechanism unchecked.
- QA47REC: an environment opened in a begin hook (`environment_begin_hook_holds_an_environment`): since #1237 `\begin{itemize}\item` there gives 0 Errors (base, Perl 3) but its item stays empty.
- NOPRELOADFORMAT: route test `has_latex_cue` (converter.rs `compile_route`): strip `\iffalse…\fi`, use `CLASS_IN_USE`, ignore a document's own `\def\include` (SALTA2.1 Q4; not re-checked).
- QA47REU: an unclosed begin-hook `\begingroup` gets a Warning at `\end{document}` where pdflatex's `\@badend` errs (Perl the same; RED `environment_begin_hook_unbalanced_group_red`).
- QA47RENEST: `environment_frame_under_hook_groups` (stomach.rs ~1506) searches from frame 1; a same-named outer frame could match once a `\par` closed the hook's groups (suspected, no repro).
- IEHREFXML: a marked `\href{mailto:}` e-mail is a plain e-mail contact in the XML, no `<ref href>` (`ieeetran_authorblocka_marked_href_emails_keep_links_red`); the HTML links it (2505.22454).
- GLSSPANHREF: `ltx:glossaryref` with `href` gives `<a href><span href …>` (Perl LaTeXML-inline-xhtml.xsl:157-180 copies `href` onto the inner span/abbr); invalid HTML; Perl-origin, KPE candidate.
- RESIZEOVERLAP: `\resizebox{0.6\textwidth}{!}{tabular}` scaled up overprints the line above under the default LaTeXML.css; under ar5iv.css no overlap (the table shown unscaled).
- SALVPENDING: other body-then-caption bindings may lose the caption on salvage, as subfig did.
- LIBXMLNOENT: post's entity walker stays (DG 2026-12-05): it never reads an external entity, which libxml2's own substitution cannot promise before 2.13; revisit when the crate can require 2.13.
- FAOFFLINEAR5IV (deploy gate): ar5iv and `--whatsout=fragment` hosts (ar5iv-editor) show a stand-in only once their CSS has LaTeXML.css's two `:where` rules; deploy no later than the binary.
- FAEPUBREMOTE: EPUB links no remote resource (RSC-006) and keeps the twin as text, math too; the two `:where` rules add 2 epubcheck CSS-008 (50 → 52 on a one-icon book).
- FAREMOTEUSER (DG ruling 2026-12-05): `--nodefaultresources` drops a document's remote resources (a script always), bar a compiled binding's remote style sheet; default mode links them, as Perl.
- FARESOURCECONSTRUCT: a construction-time `RequireResource` (no caller today) is queued, where Perl's `addResource` places it at once; digestion-time calls match Perl.
- FASTANDINTEXT: in html5 the twin is CSS-generated content, so copy-paste and find-in-page miss it (DG ruling 2026-12-05).
- FASTANDINSHEET: the html5 move is keyed on the sheet's name: a `--stylesheet` importing `LaTeXML-html5.xsl` keeps the twin beside the FA link (two glyphs online); key it on the output format.
- FATOCLABEL: an icon's TOC copy keeps `ltx_role_img` but no `aria-label`, and its text is empty: no accessible name.
- BOXEDNEST (Perl-origin, KPE candidate): `$\boxed{\boxed{x}}$` keeps one frame; Perl's one `enclose` the same.
- FARHAIFORGE: a runtime `.rhai` binding can write `ltx_binding_resource` and keep a remote style sheet under `--nodefaultresources`; cortex_worker forbids runtime bindings (SAFETY.md).
- FAHEADINGROLE (P2): an icon alone in `\title`/`\paragraph` collapses into the heading, so `h1`/`h3` gets `role="img"` and `aria-label`, hiding the heading from screen readers.
- FAPORT-SKIPLOG: the contrib test `regular_table_is_the_tfms` skips by `eprintln!` without the fa5 TFMs, so CI's skip summary never lists it (`check_requirements` is in latexml_oxide only).
- ITEMLABELSUBSCRIPT: `\item[a_b]` holds no command, keeps `\lx@make@tags` (`label_can_act`) and errs twice (pdflatex 4 `!`).
- ITEMLABELSTRINGFORM: a `\string` formatter's typerefnum keeps `<ERROR>` (now a counted Warning); a fix changes its fonts. Repro `index-bib/item_tag_makelabel_typerefnum` (RED).
- ITEMLABELFALLBACKSTEP: with no assignment journal (a kept title run) the copy still steps the counter: foo=2, pdflatex 1.
- ITEMLABELCOPYSTATE: `\item[\stepcounter{foo}\thefoo]` prints label 1 but typerefnum `item 2` (pdflatex 1): the copy reads the label's own step; base the same.
- LISTCMDOPEN-DIGEST: a `\end{Y}` met in `digest` of a token list (a constructor's argument) is not checked; only `digest_body` checks it, as for the `\left` and `$` recoveries.
- LISTCMDOPEN-ABSTRACT: `\begin{abstract}We show:\itemize\item One.\end{abstract}` gives 1 Warning naming `\lx@end@abstract` (main the same); pdflatex clean; XML right.
- TOCCAPID: `\caption{C \protect\hypertarget{tg}{T}}`: the hidden toccaption copy takes id `tg`, the caption `tga`, so `\hyperlink{tg}` reaches no HTML id (base too; also `\section[short]{…}`).
- ANCHORPERLXML: Perl's XML for `\hypertarget{x}{see \ref{y}}` (also `\cite`, `\textbf{…\ref}`) still gives `<a>` in `<a>`; an `ltx:anchor` descendant predicate fixes it at +0.25-0.29 %.
- CONTACTANCHORID: a `\hypertarget` in amsart's `\email`/`\urladdr` gets id `ma`/`ua`, so `\hyperlink{m}` leads nowhere (sibling of TOCCAPID).
- GLSINLINK: `\hyperlink{z}{to \gls{term}}` puts the glossary link's `<a>` inside the ref's `<a>` (base the same).
- HYPERLINKMISSINGWARN: `\hyperlink{s2}{…}` to a mere `\label{s2}` gives 0 warnings; pdflatex warns "name{s2} has been referenced but does not exist", Perl "Missing DB Entry for ID: s2".
- HYPERTARGETPOINT: hyperref (hyperref.sty:4805-4810) puts every `\hypertarget` as a point before its text; ours wraps text holding no link. Decide if all become points (keeping font and colour).
- ITEMHYPERTARGETSPACE: `\item {\small \hypertarget{l}{see \ref{y}}} rest` drops the space before "rest" (Perl and base the same; pdflatex keeps it).
- REFINMATHITALIC: `$x=\ref{y}$` sets the number italic; pdflatex sets the `\ref` digit upright (math parked).
- LTCAPBREAKEMU: emulateapj + longtable `\tablecaption` (deluxetable_sty.rs → `\lx@longtable@caption`) errs in pdflatex (15 `!`, with or without a `\\`), so the same path there has no oracle row.
- LTLOTCR: longtable writes a list entry with `\\` let to `\space` (longtable.sty:464; `\\[3pt]` prints "[3pt]"); ours keeps a `<break/>` in the `toccaption` (base the same).
- CREFRESULTHYPER: with hyperref, `\cref@result` read inside a theorem body is `[1]` in ours, `[]` in pdflatex (which overwrites it before that point); the aux prefixes agree.
- LISTCTRCAT: `\@listctr`/`\@enumctr` (dialect.rs `begin_itemize`) are other characters where latex.ltx:16048-16061 gives letters (`enum` plus a roman numeral); no `\ifx` reader found.
- REFSTEPAT: a counter name with `@` misses its `\cl@` list on a direct `\refstepcounter` from `\makeatletter` code: our items make `@` other, TeX keeps the typed catcode (base same).
- SHOWBOXSTREAM: `\showbox` and `\showlists` ignore an open `\showstream` (pdfTeX writes "> \box0=void" there); `\showbox` logs a debug line, `\showlists` nothing (tex_debugging.rs).
- SHOWTHEUNDEF: `x\showthe\undefinedfoo y`: 2 Errors, "xy"; pdflatex 2 `!` (the second on the letter y), "x": `the_toks` takes the undefined name as its operand.
- NTHMSEP: ntheorem's default style prints "Lemma 1." in ours, "Lemma 1" in pdflatex (no separator); base the same.
- THMNOCLOSEPAR: `\gdef\endlem{\par GX}` (never closes): GX kept, but in its own paragraph inside the theorem; pdflatex "GX Mid." as one.
- AGUSI2019: the agujournal2019 binding also serves agutexSI2019, whose class defines neither `{keypoints}` nor `\correspondingauthor` (2408.11032's copy): unchanged there.
- AGUNOMAKETITLE: agujournal2019 defines no `\maketitle` (pdflatex: undefined, 1 `!`); ours reads one silently (base the same).
- AGUCORRAUTHORS: `\correspondingauthors` (six arguments; 2512.09915's copy, :592) is unbound: from the copy it is a `footnotetext` note keeping its label and addresses (base the same).
- AGUCATT: `\correspondingauthor`'s address is not in typewriter as agujournal2019.cls:589-590 `{\tt #2}` prints it (base the same).
- AGUKPORDER: the key points follow `</abstract>`; the PDF prints them before it (the class's `\abstract` starts with `\newpage`), as elsarticle's highlights: order only, nothing lost.
- AGUDRAFTOPT: agujournal2019's draft and final options change only the line spacing (agujournal2019.cls:387-389, :404-488), not the key points' layout: no case of their own.
- FIGINNOTELOST: a kernel `{figure}` in a `\footnote` gives 0 Errors (floated out); pdflatex "Float(s) lost", Perl 1 Error.
- WRAPLISTHEAD: a wrap float before a list's first `\item` now goes after the list's paragraph, not in a phantom `ltx:item` (OD #1254).
- FLOATLATEINPARA: a `{figure}[h]` in a `{quote}` lands after the whole paragraph, past later quotes; TeX sets it in place.
- IFCSNAMELETCHAR: `\let\sp=a [\ifcsname\sp\endcsname T\else F\fi]`: pdflatex 1 `!`, "[F]"; ours 0, "[T]" (the reader's documented char substitution); Perl 1 Error, "[F]".
- UNLESSNUMSEV: `[\unless\ifnum 1=\fi 2 Y]`: pdflatex 1 `!` ("Missing number"), "[2 Y]"; ours "[2 Y]" (was "[Y]") with the missing number a Warning, not an Error; Perl 0 Errors, "[Y]".
- CURRENTOPTIONKEPT: after `\usepackage[english]{babel}`, `\meaning\CurrentOption` in the body: ours `macro:->english`, pdflatex `macro:->` (latex.ltx:18595 empties it). Pre-existing.
- LSTENVBODYCATCODES: `(*\lst@ifdisplaystyle D\else T\fi*)` escaped in a `lstlisting`: 3 Errors; pdflatex "D" (the env keeps `\lst@setcatcodes` to its `\end`, listings.sty:2206-2218).
- LSTNUMBERSTYLE: the binding applies no `numberstyle` (Perl neither): `numbers=left,numberstyle=\tiny` gives the line number at the text size; pdflatex tiny.
- TCBNEWLISTINGSTYLE: a `\newtcblisting` body gets no `listing style=tcblatex` default (`\ttfamily\small`): text size, not typewriter; `tcblisting` is right (base the same).
- MRMCORRESEMAIL: `\corres{Ann Able \email{ann@a.org}}` under MRM gives 1 Warning `unexpected:frontmatter` (the address counted against the author block; base the same).
- WILEYABSSECTION: a WileyNJD-v2 abstract holding `\section{…}` (no `\@abssection` there) still nests sections, 3 Errors (KNOWN_PERL_ERRORS #979's shape; base the same; no copy for pdflatex).
- MRMABSLETCOMMENT: a comment line inside a copy's `\let\section … \@abssection` is not read as the `\let` (3 Errors; pdflatex 0), nor `\let\section% …` + `\relax`; RED repro `mrm_let_comment_line/`.
- MRMABSUSETIME: under a refused copy the class's macros come at `\abstract`: a grouped redefinition leaves `\@@abssection`, no `\abstract` leaves `\abssection` undefined (1 Error each; pdflatex 0).
- PHYSEXPBRACKET: `\exp[2](x)` (`\det`, `\Pr`) reads `[2]` as a power, physics.sty:290 fences it ("exp[2](x)"); the power reverts as digested tokens (physics_sty.rs:804-815); nested form: PHYSEXPNEST.
- PHYSLPAREN: physics.sty:31-32 `\lparen`/`\rparen` undefined here: `\fbraces{\lparen}{\rparen}{f}{x}` 2 Errors, pdflatex 0.
- PSSPANLOOP: `\psspan` in a math array cell leaves an `XMApp` of the cell's letter and an empty or space `XMText` (the `\sp@n` text after the span), base the same for a raw `\sp@n`.
- PSSPAN209: `\documentclass{article}\newcount\mscount\usepackage{pst-node}`, then `a \psspan 2 & b & c\\` in a 4-column tabular: pdflatex loops to a Fatal, ours spans (OD #1256).
- SNJNLRAGGEDCENTER: sn-jnl keeps latex.ltx's `\centering`, so a `>{\centering}p{…}` last column errs in pdflatex and ours; CONTROL repro `class-bindings/snjnl_centering_last_cell_ends_no_row`.
- BAFENCEPARTIAL: a fence a `\BAmulticolumn` spans in some rows of its block starts at the first free row; pdflatex draws it over every row (repro `blkarray_spanned_fence_keeps_its_label`).
- BAENUMFENCE: in `\begin{block}{\BAenum!{.\quad}(cc)}` the number stands inside the block's fence ("( 2. c d )"); pdflatex sets it before the fence ("2. (c d)").
- BANOALIGNFENCE: a fence spans a `\BAnoalign{text}` (pdflatex breaks it; only `\BAnoalign*` spans), whose text is a math row, not a paragraph; base the same.
- BAMULTIROW: `\BAmultirow{20pt}{span}` (blkarray.sty:980, :2016) is undefined: 1 Error, its text kept (as math in a math blockarray, "20pt" shown); pdflatex 0.
- BATABLENOTES: `\BAtablenotesfalse`/`\BAtablenotestrue` are undefined, 1 Error each (pdflatex 0 for `false`; `true` with a `\footnote` overflows TeX's input stack in TL 2025).
- BAAMPCOL: blkarray's `&` preamble separator (`{c|c&|c}`, the manual's first example) warns "Unrecognized tabular template &", the rule kept; pdflatex 0.
- BALEADCOLTEX: a leading `!`/`@` column's text goes into the first cell's `tex` (`\hbox to20.00003pt{\hfil 1}.\quad\lx@intercol\hfil a`), as `{array}{@{…}cc}` does on the base.
- LIMITOPTPARSE: latexml.sty's `tokenlimit=1e9` (or `2.5e8`, and `iflimit`/`absorblimit` alike) parses as 0 and lifts the limit (`latexml_sty` `limit_of`); Perl's `int()` reads 1000000000.
- ENUMSTYLEKEYS: `\SetEnumitemKey{x}{style=nextline}` + `[x]`, `\SetEnumitemValue{style}{…}{…}`, `style=\macro`: no class (no-ops in enumitem_sty.rs; a macro value is unexpanded); layout only.
- ENUMSTYLEBAD: `[style=]` / `[style=foo]`: pdflatex 1 `!` "Unknown value … for key 'style'" (enumitem.sty:184-186), ours 0 Errors; waits on binding `\SetEnumitemValue`.
- ENUMDESCSTAR: `\begin{description*}[style=nextline]` (`inline`): pdflatex 4 `!` "Non standard \item", ours 0 Errors, no class (pre-existing).
- ENUMLABELWIDTH: nextline's own-line threshold is TeX's `\labelwidth` (`labelwidth=`, `widest`); the CSS uses the list's indent (OD #1264); no `--ltx-desc-labelwidth` yet.
- ENUMNARROW: `leftmargin=6cm` on a 375px viewport leaves the body a thin column: pre-existing for itemize, and now for a nextline/multiline description too.
- ENUMMLATOM: `[style=multiline]` `\item[$a_1+…+a_8$]` at 375px: an unbreakable label overlaps its body (no words lost); `overflow-x:auto` makes each math label a 1-3px scroll box.
- ENUMFLUSHNL: `\begin{description}[style=nextline,leftmargin=*]`: class `ltx_leftmargin_flush` is not read by LaTeXML.css; the indent stays 5em (enumitem: the widest label's width); layout only.
- ENUMINBOX: a nextline/multiline description in a minipage or a tabular `p{}` cell is a `span.ltx_description`, so the `dl.`-keyed layout rules do not apply; layout only.
- ENUMNLURL: a `style=nextline` label that cannot break (`\url{…}`) overflows a 375px page in Chrome (base too); `overflow-wrap:anywhere` on the nextline `dt` fits it; Firefox breaks it; layout only.
- ENUMSHRINK: a multiline description in an `{enumerate}` item: the item's inline-block para shrinks, so the label column is ~91px at 820px and splits a long word (base overlapped); layout only.
- FA5SPACEDNAME: `\faIcon{ star }` prints a star where pdflatex errs "icon  star  was not found" (the binding trims).
- FMCHECKICONWORD: the frontmatter content check reports an icon's name ("pencil") as missing printed words (a Warning the repro `fontawesome5_alt_only_name_errs.tex` pins).
- FRACBRACELESSAMP: `\begin{align} a\frac1&=2 \end{align}`, a brace-less `&` read as a `\frac` argument: 0 Errors, pdflatex 12 ("Argument of \frac has an extra }"), Perl 9.
- ACCENTSIALIGNAMP: accents.sty:131-135 sets an accent in an inner `\ialign`, so `\[ \underaccent{\ifx&&\bar\fi}{z} = w \]` errs in pdflatex (76), ours 0 (base and head).
- PHYSALIGNSPLIT: `b &= \operatorname{rank}[M & N]` (a bracket split by an `align` `&`) gives 3 `unparsed_math` Warnings (pdflatex 0 `!`); `(\rho &(F+G))` parses. Same with or without physics.
- PHYSMATHOPDEFINED: `\DeclareMathOperator{\rank}{rank}` after physics errs in pdflatex ("Command \rank already defined", amsopn.sty:50 `\@ifdefinable`); ours redefines it silently.
- MATHTEXTANCHORID: `$a\text{\hypertarget{hx}{X}}$` gives the anchor the math id `p1.m1.1`, so `\hyperlink{hx}` points to nothing (pdflatex 0 `!`; base the same).
- PHYSOPTMOUTHMSG: a physics `[…]` running away in an argument (`$\frac{\Pr[a[b]}{c}$`) says "File ended while scanning use of \opbraces", TeX "…has an extra }" (OD #1265).
- PHYSOPTREVBRACE: `$\Tr[{x]}]$` (pdflatex "Tr[x]]") reverts as `\Tr[x]]`, which reads back as `\Tr[x]` and a `]`: a stripped outer group holding a `]` reverts unbraced.
- PHYSDVBRACE: `$\sqrt{\dv[a]}{f}{x} + y$` (pdflatex 6 `!`): 0 Errors, the `}` read as an empty function, reverting `{\sqrt{\derivative[a]{}}{f}}{x}+y`.
- SPLITINALIGNEDREV: `{split}` inside `{aligned}` reverts with `\hfil\displaystyle` in its `tex=` (base the same).
- LSTWRITEFILEHOOK: a listing diverted to a file (`\lst@BeginWriteFile`, lstmisc.sty:44-62) runs `\lst@Init` without the DisplayStyle hook (listings.sty:2212-2221); no corpus paper.
- HFILEMPTYTEXT: `\setbox0\hbox{\footnotesize A}\hbox to\hsize{\footnotesize\box0\hfil}` leaves an empty `<text/>` (base the same; xtab's caption under IEEEtran).
- CAPTIONDIRECTFONT: a direct `\@makecaption` under caption ignores its fonts: `labelfont=bf` gives pdflatex's "TABLE I:" bold, ours upright (caption3.sty:1686 `\caption@applyfont`).
- CAPTIONCAPTCONTERR: with captcont, pdflatex errs "The captcont package is incompatible" (caption.sty:62-66 `\caption@setincompatible`), ours 0 Errors (base the same).
- IFINNERMODE: the kernel `\ifinner` is true in a footnote's paragraph (TeX: false) and false at the start of a `{minipage}` (TeX: true); review r1 probe b01.
- THMMEANING: `\meaning\lem` of a theorem gives `macro:->\lx@thm {lem}` (pdflatex `macro:->\@thm {lem}{Lemma}`), `\meaning\endlem` `\lx@env@bare@end@lem`; base `\lem`.
- ACKBODYSILENT: `#body` acks bindings (sagej, ejpecp, imsart, aipproc, …) pass silently when a `\section*` closed the element (replacement.rs's tolerant close); a Warning needs its own A/B.
- ACKCENTERLINE: `\centerline`/`\leftline` in `{acks}` opens `ltx:p` (tex_paragraph.rs `align_line`), which the model keeps out (OD #1275), so it closes the element and the end warns.
- ACKENDWARNNAME: the acks end's Warning names the closure's environment: revtex `\endacknowledgements` (a `Let`) says `acknowledgments`; aa's `\endacknowledgement` says `acknowledgements`.
- ACKINPARA: an acks opened inside a paragraph (revtex acks in `{abstract}`) is closed by its first block, as before; only the Warning now names that block.
- ACKPAGINATION: a `\newpage`/`\clearpage` in an ack holding no block now stays inside it (pagination admitted): the one change an A/B of block-less acks can show.
- ETBPATCHCAT: etoolbox's `\patchcmd` rescans under the internal catcodes (etoolbox_sty.rs:1633), so a patch pdflatex fails (`$` catcode 12) applies; same output on the probe; synthetic.
- TRIMREVERTBORROW: `tex_tables.rs` `trim_column_template(alignment_cell.borrow_mut(), p_revert(…))` reverts while the alignment is borrowed; no reversion reads it, nothing panics.
- AMSTHMEMBEDROBUST: our `\[`/`\]` test no mode: `$a \[ b \] c$`, `\mbox{In \[ a+b \] box.}`, `\begin{equation} a \]`, a `\halign` cell's `\[ c \]` pass where `\@badmath` errs; Errors only.
- AMSTHMPATCHDOLLARS: a patch removing `\[`'s `$$` (`\patchcmd{\[}{$$}{}`) applies and errs once at `\]`, as LaTeX 2004 (legacy-TL 1 `!`); TL 2025's etoolbox patch fails (0 `!`).
- AMSTHMGOBBLE: `\expandafter\@gobbletwo\[` leaves `$\lx@mathdisplay@hook`: 2 Errors (legacy-TL 3 `!`; TL 2025 0, its robust `\[` survives).
- DOCSTYLEPAPER: `\documentstyle{article}`: pdflatex's paper is 0pt (no paper option in compatibility mode), ours the kernel's letter (Perl's too).
- APPENDIXTWICE: two `\appendix` calls in article: pdflatex numbers both appendix sections "A", ours "A", "B" (pre-existing, with or without hyperref).
- AMSARTA4HEIGHT: amsart's `a4paper` also sets `\textheight 54.5pc` (amsart.cls:97-98); the binding sets only the paper.
- HYORGCOND: hyperref's conditional `\HyOrg@title`/`@author` (hyperref.sty:6209-6229), `\HyOrg@TX@endtabularx`, `\HyOrg@float@makebox`, `\HyOrg@make@df@tag@@`/`@@@` undefined; none in run 423.
- UNUSEDGLOBALOPT: LaTeX's "Unused global option(s)" Warning (`\documentclass[a3paper]{article}` + geometry) is not given; pre-existing.
- ACMARTMARGINS: acmart's format margins (acmart.cls:700-779) are not passed to geometry: they would size every measured picture by the page (`\Gm@tw`, OD #99).
- QARTICLEORACLE: quantumarticle on TL 2025 pdflatex stops at a too-late `begindocument` hook rule; its geometry blacklist is judged against quantumarticle.cls:256-286.
- QAGOBBLEINFO: quantumarticle's blacklisted geometry load still logs "Applying options … from a repeat load" though gobbled (quantumarticle_cls.rs:14-15, content.rs:768-777).
- GEOMOWNUNGATED: the acmart, beamer and elsarticle calls recording geometry as the class's own are not gated by a shipped copy, as natbib's are; every release loads geometry.
- CAPPANELEMPTY: an `\hbox`/adjustbox the Home route empties leaves an empty `figure_panel`, tagging the float `ltx_panels_gallery` (guard `…::noindent_note_beside_a_caption_in_an_hbox_minipage`).
- CAPQUOTE: a `{quote}` around a boxed captioned minipage loses its content to the float (the 62zd leak), twin and `\noindent` shape alike.
- CAPIDPREFIX: ids in an unwrapped note keep the removed para's prefix (`S0.T1.p1.m1` after `S0.T1.p1` is gone); no id is duplicated (KNOWN_PERL_ERRORS #553's unwrap).
- ECRCARTICLETYPE: under ecrc `\dochead` clears every `pubnote role=type`, `\articletype`'s too; elsarticle has no `\articletype` (pdflatex 1 `!`).
- ECRCARTICLE: `\documentclass{article}\usepackage{ecrc}` errs in pdflatex (`\jtype` undefined, ecrc.sty:7; `\lastpage`, :83); the binding runs clean.
- ECRCUNPRINTED: kept though pdflatex never prints it: `\dochead` after `\end{frontmatter}`, `\CopyrightLine` with no or after `{abstract}`; a later `\copyrightyear` rewrites the year.
- ECRCPREFIXITALIC: `\CopyrightLine[\textit{Crown} copyright]{…}{…}` keeps the prefix's words in the copyright date's `name` but not its italic (an attribute holds no markup).
- EQALIGNNOSHAPES: an empty `{eqalignno}` or a trailing `\\` row prints a lone number in pdflatex, none here; a third `&` errs "Too many columns in eqnarray environment".
- IFSTUBVPART: the dry run reads the skip's column end (`gullet::column_end_tokens`): the v-part, none if omitted (repros `undefined_if_unclosed_by_*`, `undefined_if_unclosed_in_a_multicolumn_cell`).
- IFSTUBCELLHEAD: a cell-head name decided at the `\omit` peek misses its v-part's closer: undefined as in pdflatex, rows' `\fi` stray (`{c<{\fi}c} \ifcelly a&b`; `undefined_if_unclosed_in_a_cell`).
- IFSTUBCOST: each unclosed name reads its input to the file's end once: 1000 in 1 MB cost 32.6 G instructions against 2.5 G; the dry run stops "open" at 4M tokens or the deadline.
- IFSTUBSELFCHECK: a predicted-closed skip that runs off raises `Error:internal:\ifX` (`…whose_skip_runs_off_is_an_internal_error`); IFSTUBSCANNER a13, `undefined_if_under_expandafter` P1.
- IFSKIPMOUTHS: the skip stops at the end of every mouth, a constructor argument's too (Perl parity), where TeX's `get_next` stops only at a file's end; the dry run stops there too.
- IFSTUBHELD: `StubSite::Held` (a held frontmatter name) is reached by no input found; every probe's stub is made at the Input site.
- IFSTUBSTOMACH: the Stomach's undefined `\if…` stub (`invoke_token_undefined`) shares the test, but no input found reaches it (`\noexpand\ifX` is `\relax`).
- IFSTUBABFATALS: TooManyErrors, kept text: 2302.00761 no versionPO.sty (`\ifnotes{…}{…}` loads packages in groups); 1511.02087, 1511.04790 no ametsoc2col.sty/ametsoc.sty (no natbib, amsmath, ifthen).
- IFSKIPEOF: a skip reaching its file's end: TeX "Incomplete \iffalse" and a frozen `\fi` (tex.web §336); ours "conditional fell off end", a later `\fi` closes it; 1 Error vs 2 `!`.
- IFSKIPEXTRAOR: a level-1 `\or` of an `\if` in skipped text: TeX "Extra \or" (tex.web §500); ours silent (`\iffalse a\or b\fi`); an Error count, synthetic.
- LTDELUXEEND: aastex701 `\tablecaption{…}\\` as a `{longtable}`'s last row prints no caption in pdflatex; ours its numbered caption (`\lx@deluxe@caption@inlongtable`), after the tabular.
- LTPOSAUTO: caption.sty `position=auto` in a longtable reads `rows().len() > 1` (longtable_sty.rs), counting rule rows and the caption's row; spacing side only.
- ISSUE1251MATHBB: a `{standalone}` sub-file's `$\mathbb{R}$` without amssymb is clean here, 1 `!` in pdflatex: the kernel defines `\mathbb` without amssymb.
- ISSUE1251NOSTANDALONE: `\input` of a standalone sub-file from a parent not loading standalone: pdflatex 6 `!`, ours 3 Errors, unchanged.
- FNSYMBOLASCII: `\fnsymbol` footnote 1 is "*" (ASCII) in the mark and in a `\ref` to it; pdflatex's `\textasteriskcentered` (latex.ltx:10225) prints "∗". Perl alike.
- NICESMALL: nicematrix's `small` key (nicematrix.sty:1105) gives no `ltx_scriptstyle_array` class: `\lx@nice@matrix@begin` (nicematrix_sty.rs) passes only `\lx@ams@matrix` keys; layout.
- SCRIPTARRAYWRAP: CSS keys on `mtable.ltx_scriptstyle_array`; a wrapped XMArray's class goes on its `<mstyle>`/`<mpadded>` (MathML.pm:350-352): browser padding; no binding gives one a `mathstyle`.
- PDFTEX125PRIMS: `\pdfomitinfodict`, `\pdfomitprocset` are undefined while `\pdftexrevision` says 28 (l3backend-testphase-pdftex.def:558, PDF/A-4 only); none seen.
- PDFTEXBANNERTEX: `\pdftexbanner` says TeX 3.141592653 on every tree; pdfTeX's said 3.14159265 for TL 2014-2020 and 3.1415926 before (pdftex/NEWS).
- COPERNICUSPREFIX: `copernicus2.cls` (23 run-423 papers: 1301.4032, 1512.04015, 1701.05118, 1804.10900, 2012.08209) binds by `Info:fallback`; `copernicus_discussions.cls` (1102.1343): `missing_file`.
- SVJOURRENAMED: svjour1.cls/svjour2.cls copies are svjour.cls renamed: physics0101008, hep-ph0310058, 0712.4224, 1301.5646, 1710.10527 each Error 1 → 0, words equal.
- SVJOURCLOCMD: svcmp.clo's `\invthanks`, `\switchtointtoc` and svepj.clo's `\epjabstract` stay unbound (census: 1, 1 and 0 uses outside shipped option files).
- SVJOURCLOSCOPE-NEST: the class-option flag stays set in a package a class loads from `\DeclareOption*`; TeX rejects that input, so no legal document reaches it (probe r2/p/nest).
- SVJOURCLOTWO: two journal options (`[epj,global]`) read both option files: pdflatex errs 8 times on their `\newcommand` sizes; the bindings declare none and convert clean.
- TIPAXMTEXTLANG: `$\text{\textipa{S}}$` loses `xml:lang="und-fonipa"` when the text merges into the math XMText (its class kept); PR 2896's golden keeps it.
- TEXTSYMREVERT: a text symbol reverts as its internal name (`\T3\textthorn` in `tex=`), as Perl's (CharDef.pm:65-73); fix: `alias` on `\DeclareTextSymbol`'s primitive (sect08.rs).
- TIPAMATH: `$\textipa{S}$` gives text ʃ (`ltx_markedasmath`); pdflatex prints math-italic S, the encoding switch not reaching math fonts; base gave a formula of ʃ.
- TIPAREVERT: `\textipa` reverts as its printed characters: `\textbf` inside is lost, a brace unescaped (`$x+\text{\textipa{a\textbraceleft b}}$` has `tex="x+\text{a{b}"`).
- TIPASUBDOUBLEBAR: `\subdoublebar` is U+0333 (xunicode.sty:581, PR 2896); Unicode's extIPA alveolar mark is U+0347, which xunicode.sty:582 left commented out.
- TIPANRSUPER: `\nrsuper{h}` keeps tipa.sty's lowered `\textsuperscript` (`yoffset="-3.4pt"`); PR 2896 has a plain `<sup>`.
- CITENAMEBBL: an Error cluster on `\citename` in `.bbl` files (202 papers); not rooted, no witness yet.
- CITEAUTHORYEARBBL: an Error cluster on `\citeauthoryear` in `.bbl` files (150 papers); not rooted, no witness yet.
- EPSFBOXNOEPSF: an Error cluster on `\epsfbox` without epsf (187 papers); not rooted, no witness yet.
- PLUSTABERR: an Error cluster on `\+` (131 papers); not rooted, no witness yet.
- BOXEDEPSLAYOUT: layout, dropped: `\ShowDisplacementBoxes`'s frames (boxedeps.sty `showboxes`), `\tBoxedEPSF`/`\bBoxedEPSF` vs `\BoxedEPSF`'s centring, `\hSlide`/`\vSlide` on an untrimmed figure.
- BOXEDEPSSLIDE: a slide moves a trimmed figure's crop window: guards `boxedeps_slide_moves_the_trim_window`, `perfect_kernel_batchboxedeps::a_boxedeps_slide_moves_a_forced_figures_trim_window`.
- BOXEDEPSARITH: boxedeps.tex's `\Scrunched`, `\Real`, `\Mult`, `\Rescale`, `\Scale` are defined only where the paper ships the file (its copy is read after the binding); none seen used.
- BOXEDEPSMATHREVERT: a boxedeps figure in math reverts in `tex=` to `\includegraphics[scale={0.1}]{X3.eps}`, not the author's `\BoxedEPSF{X3.eps scaled 100}` (plain TeX has no `\includegraphics`).
- BOXEDEPSOWNCOPYERR: astro-ph9707336's own 1991 BoxedEPSF.tex errs under TeX too (`\getpt@ks` at its :153, pdflatex 2 `!`): its 1 Error stays.
- KAPPROCNUMBERING: kapproc's numbering follows the 2004 class (2000 :1029-1076, :1345-1373, :1564-1586; 2004 :1088-1137, :1457-1493, :1686-1714).
- KAPPROCAPPENDON: a global `\ifappendon`, set by either appendix, cleared by a new article (`\@chapter`, :951), puts the appendix letter before equation, figure, table numbers (A.1, math0309216).
- KAPPROCFIGNAME: kapproc tags print "Figure 1"/"Table 1": each version's last `\fnum@figure` hard-codes the word, while its `\figurename` (what a document's own prints) is "Fig." (astro-ph0301448).
- KAPPROCLETTERED: lettered captions (`\letteredcaption{b}`: 1a 1b) follow 2004's one `\ifxfirsttime` for figures and tables: a plain caption, `a` or `A` starts a series; its first steps the counter.
- KAPPROCLETTEREDFLAG: kapproc sets the flag in its `\caption`; the binding keeps the kernel's: a plain caption since the last lettered one shows as moved float counters (not an appendix reset).
- KAPPROCTYPEREF: a kapproc figure's HTML tooltip reads "Fig. 1 ‣ …" (typerefnum from `\figurename`, Perl latex_constructs.pool.ltxml:1387) while its caption reads "Figure 1"; pdflatex prints none.
- KAPPROCACKS: kapproc's headings are its own ("Acknowledgments"; "Acknowledgment" for `\acknowledgment`, `{acknowledgment}`; astro-ph0209256); OmniBus's `\acknowledgements` gives the plural.
- KAPPROCION: kapproc's `\ion{H}{1}` is the 2001 version's "H I" (small roman, :3401; astro-ph0212395) over OmniBus's "H \textsc{1}"; a document's own `\ion` wins. Enumerate labels: no period.
- KAPPROCBRITACK: OmniBus's `\acknowledgements`, which no kapproc version defines, gives 0 Errors (pdflatex: "Undefined control sequence") and a heading the PDF lacks (0 papers in the A/B).
- KAPPROCACKRENAME: `\renewcommand{\acknowledgmentsname}{Thanks}` renames our kapproc heading; each version hard-codes `\section*{Acknowledgments}` (pdflatex: name undefined; 0 papers).
- KAPPROCACKEND: an early-closed kapproc `{acknowledgment}` warns as `\end{acknowledgments}` (`\endacknowledgment` is a Let of the plural, sect04.rs:796).
- TCISTACKUNDERREL: `\stackunder{a=1,2}{\sum}` (cond-mat0001144) is a `\mathrel` round the operator, as tcilatex defines it, so the parser reads `absent sum _ (…)`: the file's markup; math (parked).
- TCIAMSTEXSB: amstex.sty first: our binding defines `\Sb` (amstex_sty.rs, `define_multilimits(false)`); pdflatex with TL 2025's amstex.sty and tcilatex errs "Undefined control sequence" on `\Sb`.
- TCIAMSAFTER: amsmath after `\input{tcilatex}`: pdflatex errs 16 times ("Command \iint already defined"…, tcilatex's section first); ours none, the binding's amsmath being loaded already (Perl too).
- BINDGAPS4THMT: (BINDGAPS4's tier 2, root first) `\ifthmt@thisistheone` (thm-restate.sty:102) undefined in 34 run-423 papers: `thm_restate_sty.rs` names it, yet 2504.18385's `\IfRestatedTF` errs.
- BINDGAPS4NOMENCL: (BINDGAPS4's tier 2, root first) `\if@nomentbl` (nomencl.sty:41) undefined in 24 run-423 papers; witness 2505.11569.
- PIIEARC: `Expansion of '\pIIearc' has unbalanced {}` was a Fatal in 7 run-423 papers; 3 of 3 sampled now end in 3-4 Errors, no Fatal; not rooted, no witness named.
- SIUNITXFREE: 190 run-423 papers load siunitx and write a unit outside `\si` (`$30\arcsecond$`, `\num{99}{\percent}`): siunitx's own `\ERROR` trap (siunitx.sty:8369-8378); honest Errors.
- XETEXPRIMS: `\XeTeXlinebreaklocale`, `\XeTeXlinebreakskip` undefined, 2 Errors (29 run-423 papers, all 2026, growing); packages test XeTeX names to detect the engine; no witness named.
- USEVALUE: `\usevalue` "no value recorded" (xkeyval_sty.rs:1254) under annotate-equations: 28 run-423 papers, 33-44 Errors each; not rooted, no witness named.
- TIKZOLDCOPY: a shipped old `tikz.code.tex` against the tree's pgf (`\pgf@arrows@invertto` undefined): 26 run-423 papers, up to 248 Errors; not rooted, no witness named.
- ACLNEWCITELIST: `\newcite{a,b}`: pdflatex prints aclap.sty's unbalanced "Arnold et al. (1988; Chen and Lee (1994)" (aclap.sty:172 closes one parenthesis); ours natbib's `\citet`.
- ACLNAMECITE: `\documentstyle[aclap,fullname]`: pdflatex prints `\namecite{k}` as the key ("Chen:BagGen"; fullname.sty's `\@internalcite` is aclap's `\cite`), ours "Chen and Lee (1994)".
- ACLEMPTYNEWCITE: `\newcite{}` (its own `\@citexb`, aclap.sty:164) warns in neither; pdflatex prints ")", ours nothing.
- ACLEMPTYNOTE: with a note a blank key keeps its separator: `\cite[p.~3]{}`, `\shortcite[x]{ }` print "(, p. 3)", "(, x)", pdflatex "(?, p. 3)", "(?, x)" (the Warning counts it).
- ACLNATBIBAFTER: natbib loaded after colacl: pdflatex "A ?. B ?)." and 1 `!`, no target; natbib alone splits `\citename` at the first ", " ("(Marcus, Santorini)"), kept (`CITENAME_WHOLE`).
- ACLCITENAMEEDGE: `\citename{Smith, }1993` (aclap.sty:155) under colacl: pdflatex "(Smith, , 1993)", ours "(Smith,, 1993)"; yearless `\citename{Lee}` at `\newcite`: pdflatex "Lee ()", ours "Lee".
- ARABTEXEDMAC: with plain edmac.tex, aedpatch.sty:183-188 patches `\begin`; the ARABTEXBEGIN restore overwrites that patch. Not probed, no witness.
- EPSBOXPSDRAFT: epsbox's `\psdraft` boxes the file name (epsbox.sty:276-289); the binding shows the figure, as Perl's epsfig `\psdraft` is a no-op (epsfig.sty.ltxml:62, `epsfig_sty.rs:93`).
- EPSBOXASPECT: epsbox's `aspect` beside both `width` and `height` is ignored (:320), beside one fixes the other (:205-227), as in the binding.
- EPSBOXKEYSPACE: `\epsfile{file=f.eps, width=3cm}` (a key after a space) is no key to epsbox: TeX typesets "3cm" and a natural-size figure; the binding reads it; no popEPSBOX paper writes one.
- EPSBOXTRAILCOMMA: a final comma (`\epsfile{file=f.eps,}`, `\psbox[]{f}`) errs in TeX (4 `!`) and ours (`Missing argument Until:=`); repro `package-bindings/epsbox_trailing_comma_errs_as_tex.tex`.
- LRDISPLAYAUDIT: `$$`/`\[` at 34 kernel places and 37 package environments open a display where pdflatex does, but a short `\caption` and `\underline` (notes CAPTIONLRTRIAL, UNDERLINELRMODE).
- CAPTIONLRTRIAL: a short `\caption{cap \[ i=j \] tail}` is LR (`\@makecaption`'s `\sbox`): pdflatex 1 `!`, inline; ours a display, 0 Errors. Repro `paragraph-mode/lr_display_in_a_caption.tex`.
- UNDERLINELRMODE: `\underline{ul $$a=b$$ tail}` in text is LR in TeX (an `\hbox`), so `$$` is an empty formula, "a=b" text; ours a display (the `\[` form too, where pdflatex errs once).
- BRACKETINMATH: `$a \[ b \] c$`: pdflatex 2 `!` (latex.ltx:15708-15730 `\ifmmode\@badmath`), no display; ours 1 Error and a display (`\[`'s math path as before LRDISPLAY).
- ARRAYCELLBRACKET: `$\begin{array}{l}\[[x]\\y\end{array}$`: pdflatex 1 `!`, ours 0 Errors, "[x]" in the cell in both (the helper expands before the cell's math begins).
- LRDISPLAYLR: `{sideways}`, `{turn}`, `{rotate}`, `{Sbox}`, `{measuredfigure}`, `{rotatebox}` are LR, as in TeX; mn2e.cls, aastex62.cls, widetext.sty not in TL 2025 (`{widetext}` has no oracle).
- LRDISPLAYSPACE: a failed `\]` outside math keeps the space after it; latex.ltx:15730 ends `\]` with `\ignorespaces` (`\text{in \[ q \] out}`: ours "in  q  out", TeX "in␣[]␣q␣out").
- PICT2EBEZIER: pict2e redefines only `\@bezier` (pict2e.sty:581), so `\qbezier`/`\bezier` keep the kernel's reading under it.
- PICT2ECBEZIER: pict2e's `\cbezier` (pict2e.sty:791-794, `\pIIe@@cbezier#1)#2(#3)#4(#5)#6(`) discards between its pairs too (`perfect_kernel_batchqbeziersep::pict2e_cbezier_commas_between_pairs`).
- ACLAPCOPY: a shipped aclap.sty/colacl.sty is read after the binding (OD #731), its cites the binding's (`perfect_kernel_batchaclap::aclap_shipped_copy_yields_to_binding`; cs0102021).
- ACLEMPTYCITE: a blank `\cite{}`/`\shortcite{}`/`\namecite{}` warns "Citation undefined" as pdflatex (latex.ltx:17756-17760; `perfect_kernel_batchaclap::aclap_empty_cite_warns`); no "(?)" printed.
- LRDISPLAYDOLLARS: the primitive `$$` already followed `mode>0` (Perl TeX_Math.pool.ltxml:65 `BOUND_MODE`): `\mbox{A $$x$$ B}` and `$$x$$ y` at an `l` cell's start were right before LRDISPLAY.
- QBEZGAPEND: the `\qbezier` gap scan stops at an end it sees unexpanded: `perfect_kernel_batchqbeziersep::qbezier_missing_pair_stops_at_an_environment_end`, `…_stops_at_its_own_environment_end`.
- ENDBALANCED: the `\qbezier` gap scan pairs environment commands within one gap (OD #1285): `\qbezier(0,0)\begin{small}(20,10)\end{small}(40,0)` 2 Errors, pdflatex 0; text kept.
- RUN423CLEAN: run-423 clusters clean on 396c2bea29f by sample: `\noalign cannot be used here` 11/14, icmart-family `\@tempa` 3/4, caption in `ltx:block` 3/3, acknowledgements close 3/3.
- BINDCASEFOLD: `\IfFileExists{Keyval.sty}` finds keyval's binding, as Perl's `/i` fallback (Pathname.pm:373, :392); pdflatex "no" (texmf.cnf:789); row P of `perfect_kernel_batchfindfileutf8` pins it.
- RUN423LSTTEXT: listings-only `<ltx:text>` in `ltx:listing` (run 423): 12 of 13 sampled clean on 396c2bea29f (likely #1261); 2512.00123's `\ttfamily%\small` errs in pdflatex too.
- KEYVALCSKEY: keyval's `\setkeys{fam}{\macro,…}` reads the literal `\macro` (keyval.sty:36-39 expands it): beamerswitch.cls:272's `\handoutlayout` Warns "unknown KeyVals key"; pdflatex sets `a4paper`.
- BEAMERPAPERSIZE: under `[handout]`, beamerswitch's `\handoutlayout` runs pgfpages, which Warns "driver pgfsys-latexml.def does not support papersize"; pdflatex is silent. A Warning only.
- URLMOVINGARG: `\section{See \url{http://x.org} now}`: pdflatex 2 `!` "\url used in a moving argument" (url.sty:160-170 `\Url@movingtest`); ours 0 Errors, the url kept whole.
- MBOXARGTOKENIZE: `\mbox{\url|abc} after-box BETA| tail.` reads the url across the `}` (`\mbox` reads its argument from the source); pdflatex: "Argument of \@tempa has an extra }", as ours for `\fbox`.
- URLLETTERREVERT: `$\url http://x.org/a.html$`: `\lx@url@url@nolink`'s reversion `#1#2#4#3` gives `tex="\urlhttp://x.org/a.html"` for a letter delimiter; fix: a space after `#1` (pdflatex errs on it).
- SUBFILEBRACEEND: a subfile leaving a `{` open (`Before {\bfseries bold text not closed.`): 1 Error (stomach.rs), as pdflatex, but the bold runs past the subfile; fix: tex.web §1069 `off_save`.
- SUBFILEQUOTEMARGIN: a subfile in `quote` leaving an `itemize` open (probe p12): pdflatex sets "Closing text." at the quote's margin, ours after `\end{quote}` closes `<quote>`; no words lost.
- STANDALONEHOOKS: standalone `subpreambles=true`, a sub-preamble with glossaries, nomencl, endfloat: 11 Errors (`\@gls@doautomake`, `\processdelayedfloats`), pdflatex 0; #65's bracket ends the macros.
- APPXCHAPTERITEM: a book `\chapter` after `\appendix` in a list item (`sect/s5_book_chapter_item.tex`): 2 Errors, `<ltx:chapter>`/`<ltx:appendix>` not allowed in `<ltx:item>` (sect04.rs); pdflatex 0.
