# The arXiv long tail (v0.8.2 and later)

**What this is (DG 2026-11-23).** Work specific to the long tail of arXiv articles: every task here affects fewer than
200 arXiv articles (of ~2.8M) by its own evidence — a census count, a short witness list — or is synthetic-only (a
minimal repro, no corpus witness). It is out of scope for v0.8.0 and v0.8.1, whose work is
[`SYNC_STATUS.md`](SYNC_STATUS.md) row R ([`MASTER_PLAN.md`](MASTER_PLAN.md)).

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
  - DELC — `\delcode`'s 24 bits closed by XYSIZERS (`macro-state/delcode_holds_24_bits` GREEN, a negative code read
    back as -1; #829, W3RB); open: INTWIDTH #1's shapes (Gemini 2026-11-25, CONFIRMED, Rust-only; not rechecked since),
    a char > 255 aliases a lower slot, `\delimiter\number\delcode` prints Φ…Ψ; 1
  - XYOPT — `\xyoption{<feature>}` without `[all]` loses one space mid-paragraph through `load_tex_definitions`; Perl keeps both (pre-existing; #843); 1
  - MODCV — moderncv 2.x: our binding, like Perl's, predates it — `\name` and `\makecvtitle` raise Errors, `\cventry` drops two fields (`class-bindings/moderncv_name_style_makecvtitle_red`; #844); 3
  - ARRF — arrow heads (#838, OD #81): an uncomposed head pair or a `\let` alias of a head reads as a list (`arrowfill/arrowfill_uncomposed_pair_red`); mathtools' `\xLongleftarrow` undefined (`arrowfill/mathtools_xLongleftarrow_red`, pre-existing); 1
  - ARCR — colortbl and rules (#835, OD #1025): a `!{}` rule's own colour (`alignment-bindings/arrayrulecolor_bang_rule_own_colour_red`); the error boundary of colortbl's `\noalign` test (`arrayrulecolor_mid_cell_misplaced_noalign_red`, `arrayrulecolor_noalign_and_before_multicolumn_red`); `\hhline` colour codes; the kernel template reader drops a `|` directly before `!{…}` (Perl too; `tabular_bar_then_bang_rule_between_columns_red`); a math array's `\multicolumn` `tex=` loses the template (`math_array_multicolumn_tex_keeps_the_template_red`); 3
  - RAWREF — a `\label` after a step whose algorithm2e line was dropped or never built lands on `<document>`, where pdflatex prints the line number (synthetic, `scratch_RAWREF/p/p1,p5,p7.tex`); settled: `raw_refstep_objects` (document.rs:235, :7867-7869, :8010) is no dangling path (revI790A's suspicion) — the stored `Node` is libxml's cached wrapper, nulled by `free_subtree`, and `document.rs:7871` filters a null parent (an LD_PRELOAD quarantine shim over 48 algorithm2e papers: 351 listingline frees, 0 moves); 1
  - LOSTA — revLOSTF: `classify/title_code.rs:252` `reads_arguments` decides by syntax — `\let\address\textsuperscript` stays undefined in the rehearsal though it reads an argument (probe `scratch_revLOSTF/p3/astlet.tex`; rule: run a definition whose definee's MEANING reads arguments, `get_num_args() > 0`); symbol-only `\thanks` notes (`\thanks{$\star$}`, `\thanks{\dag}`) dropped by `note_key`'s `retain` (`emitter/plan.rs:45`; counted; apply `symbol_key` in the note arm; probe `p2/symnote.tex`); two rehearsals without `author_markup_begin` (`separators.rs:211` `read_argument`, `emitter/emit.rs:2787` `rehearsed_with_expansions`) — prefix or justify; the astlb repro's two residuals (notes on the last name; the notes' italic lost) lack a `_red.tex`, and its `holds` should pin the notes' owner; 3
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
    width; batch 3b's fold restores them; synthetic; 1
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
    wrote; INLINE-HREF and the unclimbed wrappers write a 0.4 new in #1115; synthetic; 1
  - D4FRAC-FOLD — (D4FRACREL advisor; batch 3b) a stated `\resizebox` width should make its content stated (the fold),
    the mirror case `\reflectbox`; adjustbox's lost `width=` scale is its own row, ADJBOXSIZE in v0.8.2; synthetic; 1
  - D4FRAC-DECLARED — (D4FRACREL advisor; before batch 5) `\resizebox{0.4\linewidth}{!}{tabular}` beside a graphic, and
    `subfigure{0.48\linewidth}`/`subtable{w}` of words or a tabular, state no fraction; synthetic; 1
  - D4FRAC-ROWS — (D4FRACREL review P3/P4, Gemini D4FRACREL.5 T6 and .6; pre-existing except the 0.6, new in #1115)
    `\scalebox{0.5}{\begin{subfigure}
    {0.8\linewidth}…\end{subfigure}}` and `\resizebox{\linewidth}{!}{…}` of two `subfigure{0.6\linewidth}` split the
    sub-figures out of the transform when the DOM is built (the latter states 0.6 where TeX gives 0.5);
    `\makebox`/`\framebox`/`\mbox`/`\fbox` panels beside a graphic go to a second row (`panelcols=1`) where TeX sets one
    line, and `arrange_panels`' row `<p panelwidth>` keeps its width while only the grandchild is stripped;
    `\scalebox{-1}` writes a negative box width where TeX's is positive (likely Perl-origin, unchecked); synthetic; 1
  - CHARFFFE — (CHARNONBMP review) `\char"FFFE`/`"FFFF` raise the D-42 Warning "kept as U+FFFE" but the XML drops the
    character (not an XML character): treat them as surrogates are treated, or say "dropped"; synthetic; 1
  - CHARDOUBLEDIGEST — (CHARNONBMP review) the D-42 Warning counts digestions, not occurrences: a `\section` title is
    digested twice (2 Warnings where pdflatex has 1 error), tabularx's trial runs likewise; synthetic; 1
  - DELCODEREAD — [kernel] a delimiter's code comes from a table of plain.tex's and fontmath.ltx's codes
    (`font/delimiter.rs` `delimiter_code`), not from `\delcode`: the gates' tests run on the base's dumps
    (`gates_pk.sh:21`), whose `\delcode`s are the old 16-bit ones (`\delcode`\(` 33536, TeX 164608), and the batch's own
    dumps are built after them (`:48-49`); read `\delcode` for a character once the base's dumps carry 24 bits; 0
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
    use) and `\ifx\noexpand\undefinedzz\undefinedzz` is true (pdflatex false): `\noexpand` leaves a
    name plain once its Error is raised (`state::is_dont_expandable`). Repro
    `expansion-primitives/csname_noexpand_stub_second_use_red.tex` (pdflatex 7 `!`, ours 1 Error). Marking it
    fixes the repro but moves l3fp's `\fp_to_tl:n{1 \undefinedzz 2}` from "0" to "nan" and `\fp_eval:n{3+\undefinedzz}` from
    "3" to "0" (pdflatex "12", "3": TeX drops the undefined token, LaTeXML keeps it for its mark); options: mark it and
    accept the l3fp move, mark it only inside a name read, or leave it; 1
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
  - AMSTHMEMBEDPATCH-END — [expansion] the xpatch recipe that numbers every display
    (`\xpatchcmd{\[}{$$}{\begin{equation}}` + `\xpatchcmd{\]}{\dollardollar@end}{\end{equation}}`) leaves
    `\[ a+b \]` unnumbered with 0 Errors ("CLOSE FAILED"), where pdflatex prints "(1)": our `\]` is
    `\lx@end@display@math`, with no `\dollardollar@end` for the patch to find (latex.ltx's `\] ` ends in it);
    synthetic only, no census paper patches `\[`; repro
    `class-bindings/amsthm_inlined/display_numbered_by_a_patch.tex`; 3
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
  - TBLRINTARRAY — [expansion] tabularray errs "`\g__tblr_cell_N_intarray` is not a font": 2208.06445 (45 Errors),
    2606.23917 (618); fewer than 10 run-423 papers (ADV_NEXTBATCH16 §4); pdflatex not run, not rooted, the tag
    provisional; 3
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
    track (an xy 3.7 tree), witness 0802.1207; the tag provisional; 3
  - AASTRACKSTYLE — [binding] under `trackchanges` the marks print in aastex631.cls's wording and fonts (bold, the old
    text of both `\replaced` forms struck out); the paper's own class copy decides in pdflatex: aastex62.cls and
    aastex63.cls strike no old text in `\replaced{old}{new}` without `[id]` (`%\sout` commented out, aastex63.cls:6022),
    aastex62.cls has no bold, aastex6.cls prints `\added[id]{t}` as "(Added: t)" without the id (1701.03034's copy
    :5080); aastex61.cls and aastex62.cls colour the marks red (`\providecolor{trackchange}{rgb}{1,0,0}`, 1903.10014's
    aastex61.cls:5514; aastex62.cls:5678) and set `\explain` in plain `\it` (aastex61.cls:5708-5711, aastex62.cls:5872);
    every copy strikes no text in the bibliography (`\ifbib\let\sout\relax\fi`, aastex63.cls:5919,
    aastex631.cls:6002); aastex63.cls swaps `\citep` & co. for `\specialcite…` in the deleted and replaced text
    (:5839-5841, :5920); under `trackchanges` an `\added` spanning sections leaves an empty `<text>` after its text (no
    visible effect); a 7.x class shipped under the name `aastex.cls` gets the 6.x wording (the version is read from the
    class name). AASTeX 7's `\added` is its own (aastex701.cls:12470-12517). Synthetic (no census paper writes the
    marks under `trackchanges`). Fix shape: read the shipped class copy's block (`shipped_class_text`), or one branch per
    version; 1
  - AASLISTOFCHANGES — [binding] under `trackchanges`, `\listofchanges` prints on a new page a numbered list of every
    mark with its page or line number (aastex63.cls:6055-6088, the marks' `\hypertarget{link<n>}` and `\label{<n>}`,
    :5862-5869); ours prints no list (`def_macro_noop`) and the marks carry no anchor. Synthetic; 3
  - AASCAPTIONEDIT — [binding] in a float caption that fits on one line, aastex63.cls:1866-1872 (`\@makecaption`;
    longtable's :1842-1851 alike) typesets the trial box with `\added`, `\deleted` and `\replaced` `\let` to `\relax`, so
    pdflatex prints the deleted text and both `\replaced` arguments ("Cap ADDCDELC." for `\caption{Cap
    \added{ADDC}\deleted{DELC}.}`); a caption longer than a line applies them, as ours always does. A class quirk
    (meant to stop a second count under `trackchanges`) that depends on the line width; DECLINE (writer and review
    REV_AASREPLACED agree); 1
  - AASEXPLAINPAR — [diagnostics] the class's `\yexplain` is not `\long` (aastex63.cls:6050): `\explain{one\n\ntwo}`
    gives pdflatex 2 `!` ("Paragraph ended before \yexplain was complete") and prints "two"; ours 0 Errors and prints
    nothing. A non-`\long` macro a binding's `RawTeX!` defines reads `\par` in its argument without the Error, where the
    same `\def` in a document errs. Synthetic; 1
  - AASCHANGESPKG — [diagnostics] `\usepackage{changes}` under aastex63 gives pdflatex 7 `!` ("Command \added already
    defined", the class's marks kept: "A ADDW OLDW B." for `\added{ADDW} \deleted{DELW} \replaced{NEWW}{OLDW}`); ours 0
    Errors, changes.sty's definitions win ("A ADDW NEWW B."). Same on main. Synthetic; 1
  - AASTEX7MARKS — [binding] aastex701.cls:12519-12527 and :12540 make `\deleted`, `\replaced` and `\listofchanges`
    an Error followed by `\stop` (`\documentclass[trackchanges]{aastex701}` + `A \deleted{DELW} B.`: pdflatex 2 `!`,
    the page ends at "A"); ours reads `\deleted` and `\replaced` as 6.x does, with 0 Errors (under `trackchanges` in
    aastex631.cls's wording, "(Deleted: DELW)"), and `\listofchanges` prints nothing. The non-tracking `\yadded` gives
    `{#1}`, a group (:12495-12517), ours the bare text. AASTeX 7's own `\added` under `trackchanges` (bold text,
    `[id] text`) is done. Synthetic; 1
  - URLPRELOADHOOKORDER — [binding] without LaTeX's hook system (`LATEXML_NODUMP`, a kernel before 2020-10) the
    preload's begin-document step runs before a paper's `\AtBeginDocument{\usepackage{url}}` (or hyperref), so its
    url runaway is a Warning where pdflatex errs; every shipped format has the hook system. Repro: the TEXTSF
    `.bbl` plus `\AtBeginDocument{\usepackage{url}}` under `LATEXML_NODUMP=1` (E 0, W 4; pdflatex 3 `!`). Fix: a later
    request of url.sty clears `url.sty:supplied_by_preload`; 1
  - OMNIBUSALIGNSTAR — [binding] under a class with no binding (OmniBus), `\begin{align*}` as the first amsmath
    environment is not autoloaded: OmniBus's triggers are `\align`, `\subequations`, `\split`, `\multline` (Perl
    OmniBus.cls.ltxml:279-290, the same list), so `\begin{align*}` errs twice ("The environment {align*} is not
    defined"); pdflatex with the real class (which loads amsmath) 0 errors. Repro: `\documentclass{zzunknownclass}`
    `\begin{document}\begin{align*} a &= b \end{align*}\end{document}`. Reach unmeasured; 1
  - OMNIBUSDELUXEBODYLOAD — [binding] OmniBus's `\deluxetable` autoload loads deluxetable in the body, so the binding's
    `at_begin_document` initialisation (deluxetable_sty.rs:440, `\let\tblnote@list\@empty`) never runs and the table's
    end errs "\tblnote@list is not defined" (1 Error, the table kept); article + `\usepackage{deluxetable}` 0 errors.
    Repro: `\documentclass{zzunknownclass}\begin{document}\begin{deluxetable}{cc}\tablehead{\colhead{A}&\colhead{B}}`
    `\startdata 1&2\\ \enddata\end{deluxetable}\end{document}`; 1
  - OMNIBUSTHEOREMSTUBHOOK — [binding] under a class with no binding (OmniBus), its theorem stubs
    (omnibus_cls.rs, the `\newtheorem` guesses) run a `{theorem}`'s before-hooks twice:
    `\BeforeBeginEnvironment{theorem}{BEFORE }\AddToHook{env/theorem/before}{HBEFORE }` gives "BEFORE HBEFORE BEFORE
    HBEFORE" (main the same), pdflatex with the real class once, Perl neither. Repro: `\documentclass{zzunknownclass}`
    `\BeforeBeginEnvironment{theorem}{BEFORE }\begin{document}\begin{theorem} Body. \end{theorem}\end{document}`
    (reviewer q02); option: the `\begin` pre-fire extended to `DefinitionOrigin::Stub` environments; 1
  - OMNIBUSLETENDTRIGGER — [binding] under a class with no binding (OmniBus), `\let\myalign\align
    \let\endmyalign\endalign` before amsmath loads copies the `\align` trigger but an undefined `\endalign`, so
    `\end{myalign}` leaves the alignment open: 5 errors, the rest of the document's words dropped (a Warning counts
    them); main the same, pdflatex (the class loading amsmath) 0, Perl 101 errors + Fatal. The same for `\split`:
    `\let\mysplit\split \let\endmysplit\endsplit`, an align, then `{mysplit}` in an equation gives 6 errors, 2 words
    dropped (main 2 errors, `{mysplit}` undefined, its text kept raw). Repro
    `tools/perfect_kernel/repros/loader/omnibus_let_copy_of_align_trigger_keeps_align.tex` (reviewer q11); options:
    OmniBus also triggers `\endalign`, `\endsubequations`, `\endsplit`, `\enddeluxetable` (a copy then re-reads the
    loaded `\endX`), or leave. Census: no paper reaches it (353 of 35,942 `\let`-copy these names, all inside a
    shipped class or style file read as-is, never under OmniBus; review 2026-12-11); 1
  - POOLAUTOLOADSTALE — [kernel] a TeX.pool or class autoload trigger (`def_autoload_with`, tex.rs:265-290;
    `def_autoload_file`) keeps `:autoload` true after it fires, so `is_definable_latex` (latex_constructs/mod.rs) and
    `\@ifundefined` (general.rs:47) read the loaded definition as undefined: `\NoBlackBoxes` used, then
    `\providecommand{\NoBlackBoxes}{NBB}` and `\@ifundefined{NoBlackBoxes}` give "NBB" and "UNDEF", Perl no "NBB" and
    "DEF". Fix: record the trigger definition as `mark_autoload_trigger` does and require the name to still hold it; 1
  - NEWCMDDEFINEDINFO — [kernel] `\newcommand` of a defined name is Perl's `Info:ignore`
    (latex_constructs.pool.ltxml:2528-2531), pdflatex's "LaTeX Error: Command \X already defined": now reached by
    `\newcommand{\split}` after amsmath under OmniBus, `\newcommand{\Bbb}` after amssymb, `\newcommand{\theoremstyle}`
    after amsthm (each 0 errors, pdflatex 1). Repro: `\documentclass{article}\usepackage{amssymb}`
    `\newcommand{\Bbb}{BBB}\begin{document}$\Bbb{R}$\end{document}`; 1
  - XYSTARMEASURE — [binding] `\[\xymatrix{*+{A}&*+{B}}\]` gives 4 "Missing number (Dimension)" Warnings: `\Wcol@N` is
    undefined in `\Wcol@in` (xymatrix.tex:216). pdflatex gives 0. The 3×3 of 1007.4105 gives 32, and the columns of
    `*`-object diagrams are set 0 wide (1007.4105 head pitch 41.5pt vs PDF 73.1pt); 2
  - VCENTERBINSPACE — [math] `$\vcenter{\hbox{x}}\otimes\vcenter{\hbox{x}}$` measures 18.33pt, pdflatex 22.78pt: there
    is no medium space around a binary operator between two `\vcenter` atoms; 1
  - RAISEVMODE — [kernel] `Para.\n\n\raise 2pt\hbox{up} after.`: pdflatex errs "You can't use `\raise' in vertical
    mode" (tex.web §1048 `vmode+vmove`); ours and Perl start a paragraph, 0 Errors. The same primitive shape as OD
    #1291, but it needs the same mode care: Error only where our mode is TeX's. Shared with Perl; 1
  - FOOTNOTEMODE — [kernel] `Text\footnote{\moveright 5pt\hbox{fn}}`: pdflatex gives 1 Error (footnote text is
    horizontal after `\@makefntext`'s mark), ours gives 0 (our footnote body is a vertical box), shared with Perl.
    Since MOVERIGHTVMODE the word after the box fuses with it too: `\footnote{\moveright 5pt\hbox{FN} more}` gives
    `FN</text>more`, main cbb4cba440f `FN</text> more`, pdflatex "5ptFN more" (one line, after its Error); the same in a
    minipage's footnote (VMOVENOLINE's mechanism); 1
  - INSERTMODE — [kernel] outside the title page, `\insert\footins{…}` reads its body as a group of the current
    paragraph. TeX reads it in internal vertical mode (tex.web §1099), so `\insert\footins{\moveright 5pt\hbox{IN}}`
    sets "IN" in the paragraph where TeX puts a box in the footnote insert. Guard
    `moveright_in_insert_is_set_in_place` pins the no-Error markup; 1
  - AFTERDISPLAYMODE — [kernel] after display math the paragraph resumes in TeX (`Text\[x\]\ifvmode V\else H\fi` →
    pdflatex "H"); ours and Perl say "V". So `Text\[x\]\moveright 5pt\hbox{AD}` gives pdflatex 1 Error and ours 0.
    Shared with Perl. Inside a vertical box the line splits too, since MOVERIGHTVMODE:
    `\vbox{\hsize=5cm Text\[x\]\moveright 5pt\hbox{AD} more}` gives pdflatex 1 Error and "5ptAD more" on one line, ours
    0 Errors and two `ltx:p` ("AD", then "more"; main cbb4cba440f one `ltx:p`, "AD</text> more"); 1
  - VMODEBOXFOLLOW — [kernel] `\hbox{ab} more text here.` in vertical mode: TeX sets the box as a line, then starts a
    new paragraph at "more". Ours (and Perl) put the text in the box's `ltx:p` with no space: "abmore text here." The
    words run together (review probe v01). The main-list `\moveright` keeps Perl's space only because it opens the
    paragraph; 2
  - VMOVENOLINE — [kernel] in a `\marginpar`, `\vadjust`, `\noalign` or footnote body our mode is a vertical box's, so
    OD #1291's vertical branch runs, but no `_CaptureBlock_` opens the line element: the word after the moved box
    joins it. `Text\marginpar{\moveright 5pt\hbox{MG} more} after.` gives `MG</text>more`, main cbb4cba440f `MG</text> more`;
    pdflatex sets "MG" and "more" on two lines (`\vadjust`: `VA</text>more`, `\noalign`: `NA</text>more`, 0 Errors
    everywhere). New with MOVERIGHTVMODE. Repro
    `tools/perfect_kernel/repros/boxes-groups/moveright_in_a_vertical_body_ends_its_line_red.tex`. Fix: end the line
    after a moved box set in vertical mode where no `_CaptureBlock_` exists (the next text a new `ltx:p`), or fall back
    to the paragraph path in those bodies. The space before the word is skipped at digestion, in vertical mode, before
    the document node exists, so the choice cannot wait for the node; 2
  - CAPTIONERRTWICE — [kernel] an Error inside `\caption` is reported twice:
    `\begin{figure}\caption{A \mbox{\moveright 5pt\hbox{CA}}}\end{figure}` gives ours 2 Errors and pdflatex 1 (latex.ltx
    `\@makecaption` reuses its `\sbox` when the caption fits). The caption text is digested twice. New with this batch's
    Error; the double digestion is pre-existing; 1
  - AUTOREFSELFOVER — [binding] the autoref name check declines a name that ends in pdflatex, printing " 1.1" and an
    Error:recursion where pdflatex prints "See Sub 1.1.": a self-mention in a macro-level conditional's branch
    (`\def\subsectionautorefname{\ifdefempty{\foo}{Sub}{\subsectionautorefname}}`, `\@ifundefined`, `\ifthenelse`;
    RED repro `cross-references/autoref_name_in_macro_conditional`), inside a `\def` body (`\gdef\y
    {\subsectionautorefname}Sub`) or as `\let`'s second operand (`\let\y\subsectionautorefname Sub`; review v11,
    `\def\subsectionautorefname{Sub\let\y\subsectionautorefname}`, pdflatex "See Sub 1.1.", main cbb4cba440f 0 E, ours 1 E
    " 1.1"), and suspected (review N1, contrived): `\noexpand\def\x` counts `\x`, the operand of the `\def` that
    `\noexpand` read. Fix shape: skip a
    `\def`/`\gdef` body and `\let`'s `=`-optional second operand in `names_unconditionally`; macro-level conditionals
    need expansion. Synthetic; 1
  - AUTOREFHELDROLELESS — [binding] for a self-named type every tag is held, and the role-less tag has no role, so
    `tie_held_tags` never ties it: another diagnostic inside it (an undefined macro in `\the<counter>`) is held for
    good where it used to be raised at the target; the caption usually raises it anyway. Suspected (review N1,
    unprobed). Synthetic; 1
  - AMSDOTSBNUMBER — [binding] after amsmath the 12 big operators and `\colon` keep the kernel number with no Error, an
    approved divergence (DG 2026-12-11; OXIDIZED_DESIGN_DIVERGENCES #1292): TeX makes them `\DOTSB\X@\slimits@` and
    robust macros (amsmath.sty:318-347, :409). `\usepackage{amsmath}` `S:\number\sum. P:\number\prod.
    C:\number\colon. B:\number\bigoplus.`: pdflatex 0 each with "Missing number", ours 4944, 4945, 24634, 4940;
    `$\mathchar\number\sum_{i} a_i$ and $\mathchar\number\bigcup_i A_i$`: pdflatex Γ∑ and Γ⋃, ours ∑ and ⋃;
    `\edef\sum{\mathchar\number\sum\noexpand\limits}$\sum_{i} a_i$`: pdflatex 1 error, Γ∑, ours ∑ with 0 errors
    (main: Fatal). Guard `perfect_kernel_batchnumbermathsym::amsmath_operators_keep_their_numbers` pins ours. Fix:
    amsmath's faithful macros, with the `\edef` idiom kept from re-looping (OD #1100); 3
  - MATHCHARDECODE — [math] `$\mathchar<n>$` decodes 12 kernel values to a different token from the named symbol, now
    reached through the `\edef` idiom: `\mid`, `\setminus`, `\perp`, `\bigsqcup`, `\triangleleft`/`\triangleright`,
    `\amalg`/`\triangle` (role), `\intop` (scriptpos); `$\mathchar267$` is an α with neither the `name="alpha"` nor the
    `role="UNKNOWN"` of `$\alpha$`. Markup only, synthetic; 3
  - DECLSLOTRANGE — [expansion] `\DeclareMathSymbol`'s number masks an out-of-range family or slot (sect08.rs
    `(family & 0xF)`, `(code & 0xFF)`), where TeX reads latex.ltx:13528's hex concatenation:
    `\DeclareMathSymbol{\x}{\mathrel}{symbols}{"1FF}` `N:\number\x. $a\x b$` gives pdflatex "N:815. a/b" (0
    errors), ours "N:13055." and U+FFFD with a missing_font_encoding Warning (main cbb4cba440f "N:0" + U+FFFD with 2
    Warnings); synthetic; 1
  - BLXAYSHORTHAND — [binding] under `style=authoryear` an entry's `shorthand` replaces the year in a citation
    (authoryear.cbx:11-19, :49-50 `cite:shorthand`): `\textcite{hott}` pdflatex "Univalent Foundations Program
    (HoTT)", ours "(2013)". Synthetic; 1
  - BLXAYCITEDELIM — [binding] under `style=authoryear`, `\cite{sh}` prints "Sterling and Harper, 2021a" where
    pdflatex prints "Sterling and Harper 2021a" (`nameyeardelim` a space), and `\textcite{sh,sh2}` merges into
    "Sterling and Harper (2021a, b)" where pdflatex prints "Sterling and Harper (2021a) and Sterling and Harper
    (2021b)". Synthetic; 1
  - EMPTYTAGROW — [binding] a row tagged `\tag*{}` (or `\tag{}`) takes its waiting label (AMSNONUMLABEL round 1), but
    `\ref` prints a number (the section's, "1") or "() ‣ 2" where pdflatex prints nothing: the empty `refnum` tag is
    dropped (`\lx@tag@intags`, `\lx@tags` remove empty elements, tags_refnums.rs), so the post falls back. Repros
    `cross-references/amsmath_align_empty_tag_*` (pdflatex "See [] and []."). A `\tag*{}` row followed by a trailing
    `\\` loses the label it takes: `\begin{align} a &= 1 \label{a}\nonumber \\ \tag*{}\\ \end{align}` — pdflatex prints
    an empty reference text, MAIN1211 "2" (S2.Ex1), AMSNONUMLABEL `LABEL:a` with 1 Warning (Missing Target); 1
  - MULTLINESTARLABEL — [binding] a `{multline*}`'s own `\label` is never made there (`\rendmultline@` skips
    `\make@display@tag` without `\iftag@`, amsmath.sty:2631-2648): it waits in `\df@label` for the next display's tag
    (`\begin{multline*} y \\ = 2 \label{b} \end{multline*}\begin{align} z &= 3 \end{align}`: pdflatex b = 1); ours
    labels the `{multline*}` (the section's number); 1
  - GATHERNNFIRST — [binding] a label carried into a `{gather}` whose first row is `\nonumber` (or a `{gather*}`) is made
    there with `\@currentlabel` the section's (pdflatex "2"); ours prints the next number ("5" for pdflatex's "2" after
    `\setcounter{equation}{4}`, as GATHERNNLABEL); 1
  - AUTOREFDELIMNAME — [binding] a document's `\def\equationautorefname~#1\@empty\@empty\null{(#1\@empty\@empty\null)}`
    (hyperref's `\autoref` passes `<name>~<number>\@empty\@empty\null`) prints "()4.2.5" for every equation `\autoref`
    (48 in 2208.01343), pdflatex "(4.2.5)"; 1
  - AMSEMPTYLASTROW — [binding] a trailing `\\` before `\end{align}` opens an empty row that pdflatex numbers (its
    number on an empty line), and a `\label` still waiting names it; normalization prunes that row with its number
    (Perl alike, Alignment.pm:730-799), so the label goes to the row above (AMSNONUMLABEL round 2) and `\ref` prints the
    section's number (past an `\intertext` or `\noalign` between them too, AMSNONUMLABEL round 3):
    `\section{One}\section{Two}\begin{align}\label{a} x &= 1, \nonumber \\ \end{align} See \ref{a}.`:
    pdflatex "See 1.", ours "See 2." (witnesses 2606.12409 eq:N3_pfaffian pdflatex 10, ours "A"; 1810.05854 Qeor3
    pdflatex 18, ours "IV B"; same on main). Also: inside `{subequations}` it prints the previous subnumber ("1a" where
    pdflatex prints "1b"), and the link lands on the last real row even when the `\label` sat on an earlier one (review
    probes scratch_revAMSNONUMLABEL3/p/x04, q27, x11); 1
  - LEADINTERTEXTNUM — [binding] a leading `\intertext` in an `{align}` uses up an equation number:
    `\begin{align} \intertext{w} \label{a} \end{align} \begin{align} e&=5\label{e}\end{align}` pdflatex prints (1), (2) with
    a=1 e=2, ours (2), (3) with a=2 e=3 (Perl prints only (3)); same on main (review probe x10); 1
  - GATHERINTERTEXTLABEL — [binding] `{gather}` with `\label{a}\nonumber \\ \intertext{w}`: pdflatex carries the label on to
    the next display's numbered row (a=2); ours links a's own row (the text "2" matches by coincidence); same on main
    (review probe x06); 1
  - NTHMTHMMARKSLABEL — [binding] ntheorem `[amsmath,thmmarks]`, a waiting label after a numbered row prints "1" where
    pdflatex prints the section's "2"; same on main (review probe y01); 1
  - GATHERNNLABEL — [binding] a `\label` on a `\nonumber` row of `{gather}` names the step current where the display
    started (the cell group restored `\@currentlabel`: the section's), ours prints the next row's number:
    `\section{One}\begin{gather} x = 1 \\ y = 2 \label{a5}\nonumber \\ z = 3 \end{gather} See \ref{a5}.`:
    pdflatex "See 1.", ours "See 2."; 1
  - CREFLABELALIGN — [binding] cleveref's `\label[equation]{b1}` in an `{align}` row warns "Unexpected text after the
    value in an argument of \lx@eqnarray@label ('equation')" and the label names the row; pdflatex prints `??` for
    `\ref{b1}` and `\cref{b1}`. Repro: `\usepackage{amsmath,hyperref,cleveref}` +
    `\begin{align} x &= 1 \label[equation]{b1}\nonumber \\ y &= 2 \end{align} \ref{b1}`; 1
  - TACCREFUNTYPED — [binding] `\cref{t}`/`\autoref{t}` on an untyped `\label{t}` in a tac theorem print the
    sectioning counter's name, pdflatex (hyperref + cleveref) "section 1.1", "subsection 1.1"; ours "theorem 1.1",
    "Theorem 1.1" (the label's type is the theorem's). `\label[definition]{d}` agrees ("Definition 1.1.2", 2202.12012);
    1
  - TACLEVELGROUP — [binding] a level switch inside a group (`{\thirdleveltheorems \begin{lemma}A\end{lemma}}
    \begin{theorem}B\end{theorem}` after `\section{One}`): pdflatex "1.0.1. Lemma.", "1.1. Theorem." (the switch's
    `\def\state` ends with the group); ours "Lemma 1.0.1", "Theorem 1.0.2" (the theorems are re-declared globally,
    the level macro is local); synthetic, no census paper; 1
  - TACFIRSTLEVELSECTION — [binding] `\firstleveltheorems` also restyles `\section` as a run-in small-caps heading
    (tac.cls:166-169), and since a theorem is then a `\section`, pdflatex's table of contents lists the theorems
    (tac.cls:33 `tocdepth` 1: "2 Theorem."); ours keeps the section's markup and lists none (presentation); 1
  - TACAMSTHMAFTER — [binding] tac's `\newtheorem` stays in force after a paper loads amsthm (our amsthm binding defines
    none; ntheorem_sty.rs:164 wraps the one in force): `\documentclass{tac}\usepackage{amsthm}\newtheorem{claim}{Claim}`
    then a theorem and a claim in `\section{One}`: pdflatex (2 `!`, the input clashes) "Claim 1" on amsthm's counter and
    the next subsection 1.2; ours "Claim 1.2" and subsection 1.3. Fix: hand `\newtheorem` back to the kernel's when
    amsthm/ntheorem/theorem.sty loads, keeping only the class's own theorems on `\state`. Repro
    `scratch_revTACTHMNUM/probe/p05_amsthm.tex`; no census paper loads them with tac; synthetic; 1
  - TACNEWTHEOREMSTAR — [diagnostics] tac.cls has no `\newtheorem*`: `\newtheorem*{mainthm}{Main Theorem}` gives
    pdflatex 3 `!` ("Missing \begin{document}", "Environment mainthm undefined"); ours declares amsthm's unnumbered
    theorem with 0 Errors; synthetic; 1
  - GUARDNBSPNORM — [tests] `normalize_markup` (`latexml_oxide/src/util/test.rs`, under `xml_elements` and
    `assert_element`) treats an NBSP as collapsible whitespace (Rust `char::is_whitespace`) and erases a whitespace run
    holding a newline at a tag boundary, so a whole-element guard cannot see an NBSP line ("\u{a0}\n"): minimal
    `normalize_markup("<a>\u{a0}\n<b/></a>") == "<a><b/></a>"`. Fix shape: collapse only ASCII whitespace; repins the
    guards that embed NBSPs. `perfect_kernel_batchinlinetikzbase` counts NBSP texts in the raw page meanwhile. 1
  - RAWMTEXTNBSP — [post] raw markup in an `m:mtext` (the `_` arm of post `mathml/mod.rs`, a `\raisebox`ed or
    `\fbox`ed `minipage` in a formula) turns an authored edge space of its texts into an NBSP
    (`rebuild_text_subtree_with_doc(node, true, …)`), where Perl clones it verbatim (Post/MathML.pm:1064-1073). No
    minimal input found yet (a one-paragraph `minipage` in a formula goes through `mpadded`/`pmml_text_aux`); a
    visible difference is unlikely (an NBSP for a space at a text edge). Synthetic; 1
  - PICFOLABELEVEN — [post] in a picture or boxed `minipage` inside a formula, an authored line end followed by an even
    number of spaces next to markup (`\fbox{t}<EOL>\ \ \fbox{u}`; `\obeyspaces` with two spaces at a line's start) has
    the core serializer's indentation shape ("\n" + 2k spaces), so `is_serializer_indentation` keeps it as whitespace
    where Perl `latexmlc` gives one NBSP (OXIDIZED_DESIGN_DIVERGENCES #1295). Renders the same between inline boxes;
    differs at a block edge. The cure is the handoff: give post the tree without indentation, as Perl's in-memory DOM.
    Repros `scratch_revPICFOLABEL1/p/ob.tex`, the m16 probe of the PICFOLABEL round-1 report. Synthetic; 1
  - PFLBINLSPACE — [post] after an atom rewrapped for negative space, a following Bin `<mo>` keeps its
    dictionary `lspace` though the mpadded's width already holds TeX's space before it (Perl adjust_pair,
    Post/MathML.pm:1256-1260, adds the space to the mpadded and leaves the mo): the 0.222em before `\otimes` counts
    twice, the operator 0.2em right of pdflatex's. Minimal: the KNOWN_PERL_ERRORS #1446 trigger (repro
    `graphics-tikz/picture_before_negative_space_in_formula_keeps_its_width`). Perl-origin; synthetic; 1
  - PFLRPAD — [core] eight `\!` in a formula give the XMath an `rpadding` of -13.6pt where TeX's eight -3mu are
    -13.33pt (each `\!` -1.7pt, rounded?): the mpadded after a picture is 0.03em narrower than pdflatex's box
    (1.862em vs 1.889em, same repro). Perl -13.3pt. Uninvestigated; synthetic; 1
  - FRAMEPAD — [post] the negative-space `m:mpadded` around a framed box (`\fbox{…}\!\!\!\!x`) leaves out the frame's
    `\fboxsep` and `\fboxrule` (presentation.rs `atom_box_parts` walks the frame's text and svg only): pdflatex 3.013em
    for a framed 2.333em picture, ours 2.320em; a text-only `\fbox{\textbf{ab}}` 1.211em, ours 0.278em (the same on the
    base). The following atom is drawn over the frame. Repros `scratch_revPICFOLABEL2/p/q12.tex`, `s06.tex`, `r02.tex`;
    synthetic; 1
  - NEGSPACEBOX — [post] negative space after an atom that is already an `m:mpadded` (`\scalebox`, `\resizebox`,
    `\raisebox`, `\makebox[w]`, a `minipage`) or an `m:mrow` (`\text{ab<picture>}`, `\mbox{P P}`) is dropped:
    adjust_pair rewraps atoms only (Perl compute_size the same). `\scalebox{2}{<picture>}\!\!x`: TeX box 53.33pt, ours
    an mpadded of 60.0pt with no reduction. Repros `scratch_revPICFOLABEL2/p/q01.tex`, `q04.tex`; Perl-origin; 1
  - XYSVGALTTEXT — [post] an xy diagram in a formula leaks the internal `\lx@xy@svg` into the formula's `alttext`
    (1611.07444) where a reversion should show the author's macros; 1
  - PARBOXDISPLAYNUM — [binding] a display inside a `\parbox` on an `{align}` row drops the number of the next row:
    `\documentclass{amsart}` + `\begin{align} a &= \parbox{3cm}{\begin{equation*} x \end{equation*}} \\ e &= 2
    \end{align}`: pdflatex numbers "e=2" (1), ours numbers neither row (pdflatex also leaves the parbox row unnumbered,
    as ours); 1
  - LEFTEQNTAG — [post] an `{eqnarray}` whose first row is `\lefteqn{…} \nonumber` becomes one tagged equation whose
    tag cell spans all three rows (`rowspan=3`, centred on them), where TeX sets (1) on row 2's baseline only:
    `\documentclass[leqno]{article}` + `\usepackage{amsmath}` + `\begin{eqnarray} \lefteqn{a+b+c+d} \nonumber \\
    &=& e \\ &=& f \nonumber \end{eqnarray}` (review probe q03); 1
  - EQNDUMMYCOLSPAN — [post] in a table that shows no tag, the dummy id row of a nested `ltx:equationgroup`
    (`inalignment`, `colspan` = ncolumns+3) is one column wider than its rows (ncolumns+2):
    `\begin{subequations}\begin{align*} a &= 1 \\ e &= 2 \end{align*}\end{subequations}` under amsart (guard table
    S0.E10, review probe q04); 1
  - LSTGROUPLINES — [binding] a listings class group across a line break keeps its class on the first line only: after
    `</ltx:listingline>` the continuation (`y">` of `<p "x` / `y">`, HTML with `stringstyle=\itshape`) is a bare
    `<text font="italic">y”</text>&gt;`, without `ltx_lst_string`/`ltx_lst_tag` (Perl listings.sty.ltxml:1508 "we'd
    have to maintain a stack"; Perl the same; under `--preload=ar5iv.sty` ours wraps `&gt;` in an attribute-less
    `<text>`); repro
    `package-bindings/listings_tag_group_after_string_across_lines_closes_nothing`; 1
  - APXBIBUNITEMPTY — [binding] apxproof's default `bibliography=separate` (apxproof.sty:69-71, :533-557) opens a
    `bibunit` around the appendix; an empty one prints an `ltx:bibliography` titled "References for the Appendix"
    (bibunits_sty.rs `\putbib` → `\lx@bibliography`), a heading the PDF lacks. Perl-origin (bibunits.sty.ltxml:78 the
    same); minimal: `apxproof_section_wrapper.tex` (repro package-bindings); 1
  - APXBIBWRAP — [binding] apxproof's `\bibliography` wrapper (apxproof.sty:518-523, `\defaultbibliography` then the
    kernel's) is refused by the kernel's lock: a citation made only in a deferred proof is listed in the main
    References, where pdflatex lists it under the appendix's own. Minimal: `\usepackage{apxproof}`
    `\newtheoremrep{theorem}{Theorem}`, `\cite{knuth}` in the body, `\cite{lamport}` in a `theoremrep`'s `proof`,
    `\bibliographystyle{plain}\bibliography{refs}`; 1
  - APXBYTEMATH — [mouth] under the pdfTeX byte mouth (CJKutf8) a declared character in apxproof's appendix math reads
    back as its first byte: `\usepackage{CJKutf8}\usepackage{amssymb}\DeclareUnicodeCharacter{1D54D}{\ensuremath{\mathbf{V}}}`
    `\usepackage{apxproof}`, then `\begin{toappendix}Appendix $(𝕍,a)$ and 𝕍 → x.\end{toappendix}` gives `(ð,a)` and a raw
    "𝕍", pdflatex "(V, a) and V → x" (0 `!`). MAIN1337, ISSUE1328 r1, r3 and the fix the same (the file's loop covers the
    bytes). RED repro package-bindings/apxproof_appendix_byte_mouth_math_red; 1
  - APXOWNAPPENDIX — [binding] a paper's own `\appendix` before apxproof's: pdflatex restarts the letters ("A Author
    appendix", then "A Proofs for Section 1 (Intro)": apxproof's `\appendix` at `\@enddocumenthook` resets the counter),
    ours continues them (B: the first `\appendix` lets `\@appendix` to `\relax`, latex_constructs.pool.ltxml:707). Minimal:
    `\section{Intro}` + a `lemmarep` with its proof + `\appendix\section{Author appendix}`. The restored headings are
    `ltx:section`s (`\axp@oldsection` holds the pre-`\appendix` binding), so after the author's `ltx:appendix` they open
    INSIDE it and render as `<h3>` subsections, where the PDF prints peers: 2502.18805's B-G "Proofs for Section N" sit
    under "Appendix A Related Work: Extended Discussion" (letters and titles as its PDF). MAIN1325 had no apxproof
    heading to letter or nest; 1
  - APXRESTATEPAREN — [binding] a restated theorem in the appendix reads "Theorem (1)." where pdflatex prints "Theorem
    1." (the `.axp`'s `\patchcmd{\thmhead}` is a no-op under amsthm_sty.rs); every guard of
    `perfect_kernel_batchissue1328` shows it; 1
  - APXSECREDEF — [kernel lock] a `\section` REPLACED after apxproof (the document's
    `\renewcommand\section{\@startsection{section}{1}{\z@}{-3ex}{2ex}{\normalfont\large\bfseries}}`, or
    `\usepackage{sectsty}\sectionfont{\large}`, sectsty.sty:310/:343) is refused by the kernel's lock, so the re-issued
    wrapper survives and the appendix gets a "Proofs for Section 1 (A section)" heading pdflatex does not print (TeX: the
    later definition wins, `\axp@sectitle` stays empty). A wrapping redefinition via `\let` passes (State.pm:380-384).
    0 of the 966 cortex papers loading apxproof replace `\section` after it (REV_ISSUE1328 census). Fix options: drop
    `\section`'s lock after the re-issue (an OD entry), or leave; 1
  - APXSTARLABEL — [post] a `\label` after `\section*` (the wrapper's `\label{axp@sii}`, apxproof.sty:487) names the
    unnumbered section, so "Proofs for Section Unnumbered (Unnumbered)" where pdflatex refers to the counter's last
    value, "Proofs for Section 1 (Unnumbered)" (MAIN1325 had no heading). Repro
    package-bindings/apxproof_section_wrapper_starred_short; 1
  - CODEPOINTCASE — [kernel] what is left of l3text's case pipeline over code points: `\DeclareUppercaseMapping` and its
    siblings are no-ops (`sect08.rs`; `\DeclareUppercaseMapping{"01E5}{Q}` `\MakeUppercase{ǥ}` prints `G`, pdflatex `Q`); 1
  - EIGHTBITLOOP — [kernel] a package's `\catcode 128..255 = 12` loop misses the native mouth's active characters
    above U+00FF, so its verbatim write expands them; apxproof_sty.rs compensates for apxproof alone (issue 1328). A
    kernel rule (the `\catcode` setter marks the UTF-8 lead bytes a file de-activates, as `utf8_c1_catcode_key`,
    tex_character.rs; the mouth consults the mark, under UTF-8 input only) would cover the 8 siblings: filecontentsdef,
    filecontents, tkzexample, pdfx, commedit, listout, dvdcoll, sesamanuel. Hot path on every active non-ASCII character:
    a perf check and a wide A/B; 1
  - SECWRAPLOCK — [kernel] packages that keep and wrap `\section` the way apxproof did (`\let\X\section`, then
    `\def\section{…\X…}`) are refused by the kernel's lock on `\section` while their file is read (Perl too): minitoc
    (80 census papers), hypbmsec (6), chet (2), accessibility (2), phfnote (1), not checked one by one. A rule over a
    file's wrapper that calls the binding it kept (rather than a binding each) would cover them; 1
  - TITLESEARCHLETTER — [kernel] `\MakeTitlecase`'s search ends at the first character, not at the first Unicode-L
    letter, and does not stop at the first space (`\text_titlecase_first:n`, expl3-code.tex:36842-36863, :36428-36429):
    `\MakeTitlecase{(abc) def}` "(abc) def" and `\MakeTitlecase{° abc}` "° Abc" (MAIN1337), pdflatex "(Abc) def" and
    "° abc" (0 `!`); `°abc def` is already right. Its own small PR (ISSUE1328 r3's letter test and space break); 1
  - TAILHOMECAPTURE — [kernel] `tail_home` (blocks.rs:736-840) hoists a misplaced tail past an enclosing open
    `_CaptureBlock_` (its only stops are a list, an alignment, a float, blocks.rs:821); the Home route's
    `document.set_node(&ancestor)` (block_insertion.rs:395) leaves the insertion point outside the outer box still
    being built, whose `close_node` then errs "Attempt to close ltx:_CaptureBlock_, which isn't open". Fix: stop at an
    enclosing capture (`document::is_capture_block`) and return `(anchor, that capture)`, so the box's own
    `insert_block_as` re-plans the tail; expected output identical minus the Error. Risk: it also stops picture
    captions (`leaves_drawing`, 1007.1727) in a minipage round the picture; guard with 1007.1727 and
    `perfect_kernel_batch61::appendix_in_a_minipage_stays_in_its_float`. After ALGBOXLIST no known trigger reaches it
    (nested minipages holding algorithmic `\STATE`s did); a non-algorithmic trigger is still to find. Root cause
    agent_reports/2026-12-16_rootcause_I694CAPTURE.md §6 "A"; 0
  - ALGQUOTELABEL — [binding] an algorithmic `\STATE` inside `{quote}`, `{quotation}`, `{verse}`, `{center}`,
    `{flushleft}` or `{flushright}` within `{algorithmic}` is tagged (`2:`) where TeX's trivlist prints no label (the
    counter still steps). Minimal: `\begin{algorithmic}[1] \STATE Before; \begin{quote}\STATE Inside;\end{quote}
    \STATE After; \end{algorithmic}`: pdflatex "1: Before; / Inside; / 3: After;"; ours `[2:]Inside;` (base tagged it
    too, with 2 Errors; `{center}` 1). Fix: an untagged line from `close_or_nest_algorithmic_line` where the host is no
    TeX box (the marker ALGXBOXNUM needs); guard `perfect_kernel_batchalgboxlist::algorithmic_state_in_a_quote` pins
    the `2:` and flips with the fix. Synthetic; 2
  - ALGXSTEPUNLABEL — [binding] algorithmicx steps `ALG@line` for a `\State` inside `{center}`, `{quote}` or `{verse}`
    within the listing although TeX's trivlist prints no label there, so the next line's number is one too high. Minimal:
    `\begin{algorithmic}[1] \State Before; \begin{center}\State Inside;\end{center} \State After; \end{algorithmic}`
    (algpseudocode): pdflatex "2: After;", ours "3: After" (main alike). Pre-existing, synthetic; 1
  - MAINANYNAMEPLAIN — [io] the any-name pass takes only a file with a `\documentclass` line: a plain-TeX or AMS-TeX
    source under a three-letter or odd extension, and a `.flt` beside `.tex` fragments or a `README.txt` (the first
    pass then is not empty: `Fatal:invalid:no_viable_tex`, base the same; running the pass whenever no candidate
    scores would also outrank a withdrawn or `%auto-ignore` source's own file), stay unfound; 0
  - MAINBBLINPUT — [io] among tied `.bbl`-backed candidates only a file's own `\begin{document}` counts (OD #1306's
    empirical tie-break, fitted to 2407.16897): a main whose `\begin{document}` sits in its `\input` file loses to a full
    template beside it with its own `.bbl`, where Perl and pdflatex take the main; repro
    main-file/bbl_tie_break_drops_an_input_main (RED); 0
  - HYPERBIBITEM — [binding] our hyperref keeps the kernel's `\@bibitem`/`\@lbibitem`, where hyperref.sty makes them
    `\@skiphyperreftrue\H@item…`; a `\xpatchcmd\@bibitem{\item}{…}` (2412.11450) succeeds for us and fails in TeX, and
    our success path runs `\@lbibitem` at the top level: 1 Error ("Missing argument Match:["), pdflatex 0; 1
  - PSTNODEKV — [binding] quant-ph0310101 (its own pst-3dplot.sty and pst-vue3d.sty): pst-node.tex errs from
    `\KV@undefined` on (then "keyval: [ undefined", 41 times) and runs past 100 Errors: 0 words, Fatal (TooManyErrors),
    as before FATALSOFT (where the cascade's `\next` was a ParamSpec Fatal); 3
  - EQSTARTEXTMATH — [digestion] 1711.06297 (IEEEtran) errs "Missing $ inserted" at
    `\begin{equation*}\text{Laser} \rightarrow \ellb …` (formulation.tex:15) and cascades past 1,000 Errors (Fatal
    TooManyErrors; 4,358 words, 2,533 before FATALSOFT ended the cascade's `\expandafter` ParamSpec Fatal); not rooted; 3
  - TUTEXTLEAK — [binding] under `[rawstyles,rawclasses,luatex]latexml.sty` with jlreq a stray "TU" (the encoding name)
    is typeset: `\documentclass[luatex]{jlreq}\begin{document}\section{A}x\end{document}` gives `<p>TU</p>` and the tag
    "TU1"; kksymbols-doc has "TU" before every `\texttt` (126 lines), the PDF none; 3
  - QMEANINGCATCODE — [cosmetic] a parameter token made by `\let` from a catcode-6 character other than `#` prints as
    `#`: `\catcode`\Q=6 \let\S=Q \def\ql\S1{[#1]}` pdflatex `\meaning\ql` `macro:Q1->[Q1]`, ours `macro:#1->[#1]`; 1
  - MATCHFAILDROP — [expansion] after "Use of \rd doesn't match its definition" TeX drops the mismatched token:
    `\def\Q{##}\def\rd\Q1{d}` then `D\rd1`, pdflatex 1 `!` and "D", ours 1 Error and "D1"; 1
  - XARGSILLEGALKEY — [binding] an xargs key outside `1`…`9`, `usedefault` and `addprefix` (`[1][10=b]`, `01=a`, `0=b`)
    is xargs's counted "Illegal key or argument label" Error (`\xargs@check@keys`, xargs.sty:144-155), ours the keyval
    `Warning:undefined` "Encountered unknown KeyVals key" (repro `xargs_count_read_as_a_number`, rows J-L); 1
  - AMSACCENTALIASLET — [binding] amsmath's `\Hat`…`\Vec` are `\let` copies of `\hat`…`\vec` (amsmath_sty.rs `Let!`, as
    Perl's amsmath.sty.ltxml:1312) where amsmath.sty:892-901 has `\def\Hat{\hat}`: `\ifx\Hat\hat` is true (pdflatex
    "differ") and `\meaning\Hat` is `macro:->\protect \Hat  ` (pdflatex `macro:->\hat `; main the binding's macro body).
    Minimal: `\usepackage{amsmath}` then `\ifx\Hat\hat same\else differ\fi`; 0
  - ACCENTSMISUSESILENT — [binding] accents.sty misuse converts with no diagnostic where pdflatex errs, under amsmath:
    `$\underaccent{\Tilde}{y}$` (pdflatex 101 `!`), `$\accentset{\hat}{w}$` (21 `!`), and `$\underaccent{\vv}{x}$` with
    `\DeclareRobustCommand\vv[1]{\mathbf{#1}}` (19 `!`; main the absent under-accent of x, EQUALHATAMS `\vv{x}`:
    `\lx@if@isaccent` reads a robust command's argument count, OXIDIZED_DESIGN_DIVERGENCES #1310); 0
  - EDEFHATMESSAGE — [diagnostics] `\usepackage{amsmath}` then `\edef\x{\hat}$\x{F}$`: 4 Errors as pdflatex's 4 `!`,
    but "Argument of \hat  has an extra }" (main `\hat`) where TeX names `\mathaccentV` (the binding's `\hat␣#1` reads
    the accentee, OXIDIZED_DESIGN_DIVERGENCES #721, #1310); 0
  - INCLUDEPREAMBLE — [engine] `\include{f}` before `\begin{document}` reads `f` as `\input` does (latex.ltx
    `\@include`'s `\@nodocument` branch, `\@input@{#1}`: `\include{body.inc}` opens `body.inc`, pdflatex 0 `!`); ours
    asks for `body.inc.tex` ("No file body.inc.tex.", Fatal `Document:Malformed` when that file holds the
    `\begin{document}`); `sect11.rs` `\include{}`; synthetic; 0
  - INPUTQUOTED — [engine] the primitive form `\input "my body" ` reads `my body.tex` in pdflatex (TeX Live's quoted
    file names); ours reads the name `my` (`Error:missing_file:my`); the braced `\input{"my body"}` reads
    it; synthetic; 0
  - INPUTBLANKGROUP — [engine] PARITY (KNOWN_PERL_ERRORS #1468): `\input{ {body}}` and `\InputIfFileExists{ {body}}`
    open `body.tex` in pdflatex (`\@firstofone` skips the blank before the group, tex.web §393); ours and Perl look up
    ` {body}`, `Error:missing_file`; the main-file follower reads it as pdflatex does, so a preamble beside a template
    that inputs its body so is now converted and fails (Fatal `Document:Malformed`) where the template was converted
    cleanly; `gullet.rs` `expand_as_file_name`; repro `loader/braced_file_name_after_a_blank`; synthetic; 0
  - FOLLOWINFOPATH — [io] on an archive input the follower's cap `Info:archive:input` names the candidate by its
    temporary unpack path (`/tmp/.tmpX/main.tex`), not its name in the archive; synthetic; 0
  - FOLLOWBUDGET — [perf] the follower's caps hold per candidate, not per detection: 40 tied candidates that each read
    one shared file of 65,000 names take ≈ 51 G instructions:u (≈ 20-30 s), linear in the candidates, so about 360
    reach the 180 s timeout; a per-detection cache of each file's names or a total budget closes it; synthetic; 0
  - FOLLOWIMPORTDIR — [io] the follower's visited set keys a file by its canonical path alone, so a file read in under
    two import folders (`\import{sub/}{x}` then `\input{sub/x}`, `x.tex` holding `\input{y}`: pdflatex opens `sub/y` and
    `./y`) resolves its names under the first folder only, unless met again shallower; a key of path plus canonical
    folder fixes it (keep the `\subimport{dNN/../}{x}` guard at `read: 2`); synthetic; 0
  - FOLLOWDEEPNAMES — [io] names collected at the follower's last depth count toward its 65,536-name cap though they
    are not followed: a preamble whose input four deep holds 70,000 `\input` lines (even under `\iffalse`) stays a
    candidate and, by its common name, beats a template; count them only when a re-visit follows them; synthetic; 0
  - ROUTEFOLLOW — [io] `converter.rs` `compile_route` and the figure-route follower resolve an `\input` name by their
    own rule (`name.tex`, then `name`, from the main's folder; quotes kept), not `main_tex.rs` `tex_input`'s pdflatex
    rule: `\input{"my preamble"}` or `\input{pre.sty}` beside a `pre.sty.tex` reads another file than pdflatex for the
    plain-vs-LaTeX and DVI tests; synthetic; 0
  - FNTEXTTHEFNMARK — [expansion] `\@footnotetext{…}` with no `[…]` marks its note by the footnote counter, not by the
    `\@thefnmark` its caller set (latex.ltx:17658-17672 prints `\@thefnmark`): `\begingroup\c@footnote 7\relax
    \protected@xdef\@thefnmark{\thefootnote}\endgroup\@footnotemark\@footnotetext{Seven.}` after one `\footnote` is
    marked 1 in the note, 7 in the text (pdflatex 0 `!`, 7 both). OD #1311 takes `\@thefnmark` only after a dropped class
    `[…]`: our locked `\footnote`/`\footnotemark` set no `\@thefnmark`, so it would go stale for a later bare call; 0
  - FNMARKMUSKIP — [expansion] `\number`/scan_int of a muskip register: TeX errs "Incompatible glue units" and reads its
    width (`\newmuskip\mymu \mymu=3mu`, `\number\mymu` → 196608); ours 2 Warnings ("Missing number", "Expecting mudimen")
    and 0, so `\footnotetext[\mymu]{Mu.}` loses its mark with a Warning (pdflatex 1 `!`, the note marked 196608); 0
  - ITEMTAGDESC — [css] a description label (`dl.ltx_description > dt`, a left float) sits at the top of its `dd`'s
    first line, so a site's `.ltx_p{line-height:2em}` raises it above the body text (Chrome 7 px; 1.5em: 3 px; a
    line-height on `.ltx_para` or the page: 0); a float cannot align to a sibling's baseline, and the multiline
    variant's grid (`align-items:baseline`) would drop the default style's run-in of a label wider than the indent;
    synthetic; 0
  - ITEMTAGBLOCKFIRST — [css] an item whose paragraph does not open with a line of text keeps its label at the top of
    the item's box (LaTeXML.css aligns by the first baseline only under a first `.ltx_p` that is non-empty and not an
    empty anchor alone before a display), where TeX sets it elsewhere: `\item \begin{tabular}{l} cell \end{tabular}
    after` (the tabular lifted out of the paragraph): Chrome -1.6 px with no site CSS, -8.3 px under
    `.ltx_p{line-height:2em}` (Firefox -2.2, -6.7). P1, `\item \includegraphics[height=1cm]{example-image} after` (the
    `<object>` before the `.ltx_p`): the label at the top (Chrome -24 px, Firefox -20), TeX on the image's bottom edge.
    P2, `\item \mbox{} \begin{itemize}\item nested\end{itemize}`: the label beside the nested list's first line, TeX a
    line above; under `.ltx_p{line-height:2em}` the nested line aligns by its baseline and the outer label rides 7 px
    above it (Firefox 4.5; 0 before ITEMTAGLINEHEIGHT). Anchor then text, `\item \hypertarget{x}{} Text \[ i = j \]`: no
    selector sees the text node after the empty anchor, so the rule that keeps `\item \hypertarget{x}{} \[…\]` at the
    top takes it too; under `.ltx_p{line-height:2em}` the label rides 7 px above its text (Firefox 4.5), as before
    ITEMTAGLINEHEIGHT (0 with no site CSS). P3, `\item \marginpar{note} \[ a = b \]` and `\item \footnotetext{ft} \[ c =
    d \]`: the label 6.3 px below its body's first baseline (Firefox 5.4), TeX 22 pt above the display; the same before
    ITEMTAGLINEHEIGHT; synthetic; 0
  - FMLEDMARKTEAM — [frontmatter] `\author{$^{1}$Gemini Team, $^{2}$Google}` gives a creator with no personname, both
    pieces as affiliations; the PDF prints "¹Gemini Team, ²Google". No witness; 1
  - FMTEAMORGMIDMARK — [frontmatter] `\author{Gemini Team, Google$^{1}$, Mountain View}` gives three creators, "Gemini
    Team", "Google" (mark 1) and "Mountain View"; the PDF prints one line. A mark on a piece before the line's last is a
    person cue (DG 2026-12-17 ruling 2, OXIDIZED_DESIGN_DIVERGENCES #1316), so the team rule does not take it. No
    witness; pending DG's look with the two-piece `Gemini Team, Ann Able$^{1}$` (read as team + affiliation); 1
  - FMEXTAFFILFONT — [frontmatter] an affiliation extended over comma pieces takes the first piece's font for all of
    them: `\author{Ann Able, \textit{University of X}, Germany}` gives `<text font="italic">University of X,
    Germany</text>`, where the PDF sets "Germany" upright; the team rule reaches it too (`Gemini Team, \textit{Google},
    Mountain View`); 1
  - FMEXTAFFILNOTEWARN — [frontmatter] a mark or footnote inside an extended affiliation writes it as plain text with a
    Warning ("span letters differ"): `\author{Ann Able, University of X\footnote{x}, Germany}` W=2; the team rule
    reaches it too (`Gemini Team, Google\footnote{x}, Mountain View`, W 0 → 1); 1
  - ASCEUNLABELLEDNOTE — [binding] ascelike (on authblk) prints authblk's counter label after each unlabelled `\author`
    (`\author{Ann Able}\author{Bob Baker}`: "Ann Able1 and Bob Baker1": `\AB@authlist` holds `\AB@authnote{\AB@note}`,
    the note `\AB@thenote`, authblk.sty:117/:141, and ascelike.cls:411 prints it), and " and " between labelled names;
    we show no mark and an em-space separator. No witness (0 ascelike papers); 1
  - LIPICSRVLAST — [binding] lipics-v2019/v2021's `\relatedversion`, `\category` and `\supplement` keep only the last
    call (`\def`, 1912.06110's copy :897, :902; lipics-v2021.cls v3.1.3:939), and `\relatedversiondetails` /
    `\supplementdetails` append to that text after `\\` under one heading (:912-917, :955-960); ours makes a pubnote per
    call, each with the heading, so `\relatedversion{A}\relatedversion{B}` shows A and B where pdflatex prints B, and
    `\supplement{X}\supplementdetails{Software}{url}` two "Supplementary Material" pubnotes where pdflatex prints one
    heading over both lines (2107.00761); `\supplement` after `\supplementdetails` keeps only its own text in pdflatex.
    No content lost; 1
  - AUTOREFLATE — [kernel] an autoref name defined after the `\label` it reads is ignored:
    `\section{A}\label{a}\def\sectionautorefname{Sec.}\autoref{a}` prints "section 1" where pdflatex prints "Sec. 1"
    (the tag is fixed when the label is set, not when `\autoref` reads it; a mid-document `\selectlanguage` the same).
    Pre-existing; synthetic; LONG_TAIL; 1
  - MINTEDESCVERBQUOTES — [binding] a minted escape sees csquotes' active `"` (`\MakeOuterQuote{"}`), which opens a
    quote group the escape never closes: "Unbalanced groups" and group-close Errors, and the escape's colour and
    font run on to the end of the document. In TeX the escape is read on fancyvrb's line, after `\@noligs`
    (fancyvrb.sty:379), to which csquotes appends `\@verbatimquotes` (csquotes.sty:2447; also `\FV@CatCodes`,
    :2451-2452), so `"` prints itself. Minimal: repro `minted_escape_open_quote_keeps_the_line_ends_red.tex`
    (pdflatex 0 errors beyond minted's own; ours 6 Errors). Options: run `\@noligs` in minted's listing group
    (faithful, but it also makes `` ` < > , ' - `` active in every minted escape, as TeX does: its own A/B), or
    leave it. listings is not affected the same way: csquotes adds nothing for it, and pdflatex errs on a `"` in an
    lstlisting escape. Witness 2303.07142 (16 Errors); 1
  - NEWENVREFUSEDEND — [kernel] a refused `\newenvironment` of a defined environment keeps its old end code, where
    LaTeX's `\@newenv` (latex.ltx) refuses only `\foo` and still defines `\endfoo`: `\newenvironment{foo}{[}{]}
    \newenvironment{foo}{(}{)}` then `A\begin{foo}x\end{foo}B` prints "A[x]B", pdflatex "A[x)B" with "Command \foo
    already defined"; under `\documentclass` and `\documentstyle` alike. Also over amsthm's `{proof}`:
    `\documentclass{article}\usepackage{amsthm}` (or `\documentstyle[amsthm]{article}`, since NEWENVCOMPAT)
    `\newenvironment{proof}{[}{]}` then `A\begin{proof}x\end{proof}B` prints "A Proof. x∎ B", pdflatex "A Proof. x]
    B". Porting `\@newenv`'s split (latex.ltx:1324-1331: `\new@command` refuses `\foo`, `\def\endfoo` regardless)
    is its own change with an A/B; synthetic, pre-existing; 1
  - COMPATLOOPARG — [kernel] the 2.09-compatibility loop test (OXIDIZED_DESIGN_DIVERGENCES #1319) follows heads only: a
    loop through an argument still ends in the Recursion Fatal: `\documentstyle{article}\def\foo{x}\def\app#1{#1}`
    `\newcommand{\foo}{\app{\foo}}` then `\foo` (pdflatex "already defined", "x"); synthetic, no witness; 1
  - BLXCITETITLEQUOTE — [binding] biblatex `\citetitle{k}` of an article prints its title bare where pdflatex quotes it,
    "“First Things”" (biblatex.def:2527 `\printfield[citetitle]{labeltitle}`, standard.bbx's `citetitle` format
    `\mkbibquote` for an article, `\mkbibemph` for a book); every style. Repro
    `index-bib/biblatex_citeyear_prints_the_year_numeric.tex` (third paragraph); 1
  - NATBIBCOLLAPSENOTE — [post] natbib's numeric collapse (OD #123 `force_numeric`, `crossref.rs` ~:2854-2880) drops a
    citation's postnote: `\citet[p.~3]{a}` of a plain `\bibitem{a}` prints "1", pdflatex "(author?) [1, p. 3]"
    (author-year mode: "[1]" vs "(author?) (1, p. 3)"); the collapse ignores the bibref's phrases, so the note's words
    are lost. Same on main; 3
  - BLXSUPERCITEFALLBACK — [binding] `\supercite` in a style that does not declare it falls back to `\cite` silently,
    where biblatex warns "'\supercite' not defined by citation style. Falling back to '\cite'" (biblatex.sty:1490-1494);
    `\supercites` there is a biblatex Error in pdflatex (25 `!`), ours the `\cite` fallback with no diagnostic; 1
  - BLXFIELDNAMELESS — [post] the field cites of an entry with no name or field outside the numeric path:
    `\citeauthor{web}` prints "3" (pdflatex nothing), an author-year `\citetitle{web}`/`\citeyear{web}` prints a bare
    "3" (pdflatex "Web Page"), and `\citeyearpar{web}` prints "(3)" (pdflatex "()"); repro the BLXCITEFORMS reviews'
    `e_authoryear`/`d_numeric`; 1
  - EMLINES — [post] emlines `em:` specials (`em:point`, `em:line`, `em:linewidth`, `em:moveto`/`em:lineto`) stay
    `Info:ignored:special`, so their drawings are lost; dvisvgm draws them. math0104090 (4,066 `em:point`, 2,033
    `em:line`); 2 papers in the census `all` sample. Minimal: `\special{em:point 1}\special{em:point 2}\special{em:line
    1,2}` between two `\put`s; 2
  - TPICTX — [post] tpic's `tx` (texture) stays an Info, and a level-less `sh` is always gray 0.5. dvips (-R2): `tx`
    sets the shade a following level-less `sh` fills with, gray 1 − set bits / total bits (`tx 0f0f0f0f` then `sh`:
    `0.500 setgray`), and a level-less `sh` otherwise reuses the last level (`sh 0.3`, then `sh`: `0.700 setgray`
    both); so eepic's `\texture{…}\shade\path…` is filled at the wrong gray. dvisvgm fills `tx` gray 0.5. Minimal: in a
    picture, `\special{sh 0.3}` + a closed `pa` path + `fp`, then `\special{sh}` + another (pdflatex 0 `!`); no
    witness yet; 0
  - EEPICDASHDOT — [post] eepic's `\@dashline` (its `\dashline[stretch]{len}[dotgap]`, its `\@drawline` with a
    negative stretch — `\drawline[-20]` is `\@dashline[60]{10pt}`, eepic.sty:213-226 — and epic's `{dashjoin}` through
    eepic's `\jput`, eepic.sty:96) is tpic's plain dashed line (`da len`, dash = gap): the stretch (dash count) and the
    dot gap (each dash dotted) are not drawn as eepic packs its dash boxes. dvips: `\drawline[-20](0,0)(200,50)` 17
    dashes of 9.4pt every 12.3pt, `\drawline[-50]` 11 every 19.7pt; ours both a 10pt dash and a 10pt gap. Minimal
    `\dashline{8}[2](0,90)(60,90)` (eepic draws dotted dashes); synthetic; 0
  - TPICMATH — [math] a tpic special in math (`$a\special{pa 0 0}\special{pa 100 0}\special{fp}b$`) is an Info, its
    drawing dropped, but the formula's `tex=` keeps the `\special{…}` (the constructor reverts to `\special`), where
    the base's `tex=` is `ab`; so does a state-only op (`$x\special{pn 8}y$`, base `xy`). Synthetic; 1
  - TPICOUTSIDE — [post] a tpic special outside any picture is an Info and draws nothing (as the base and Perl): in a
    paragraph, an `\fbox`, a footnote, a cell (`Before \special{pa 0 0}\special{pa 300 0}\special{fp}after.`), dvips
    draws the line from where the special stands. Unblocked by ZEROPICPAINT (#1369), which paints a zero-size
    picture: place it as `insert_drawing` does in a `\put` box (a zero-size
    picture closed at once, the text after it in place; nothing opened on a vertical list) and mind a special after
    `\leavevmode` before the paragraph's text, absorbed before our paragraph opens. Synthetic; 3
  - NOALIGNWHATSIT — [alignment] a `\noalign` holding only whatsits is dropped by the alignment: `\begin{tabular}{|c|}
    x\\ \noalign{\special{pa 0 0}\special{pa 3000 0}\special{fp}}\hline y\\ \end{tabular}` logs nothing, where the
    base gave 3 `Info:ignored:special` (its Info fired at digestion, the tpic constructor acts at absorption);
    `\noalign{\hbox{zzz}…}` is kept and drawn. Synthetic; 3
  - PICSTROKESCALE — [post] a picture's `stroke-width` is a number of points while its coordinates are px at 100 to
    the inch, so every picture stroke is drawn 72.27/100 of its width against its geometry (about 28 % thin):
    `\allinethickness{4pt}` over a 100pt `\path` is `stroke-width="3.975"` over 138.4 px (2.87 %), dvips `33
    setlinewidth` over 830.4 dots (3.97 %); the kernel's `\linethickness{4pt}` over a 72.27pt `\line` is
    `stroke-width="4"` over `points="0,0 100,0"`. Perl-origin: `ptValue(\@wholewidth)` beside px points
    (latex_constructs.pool.ltxml:4932, :5000), a KNOWN_PERL_ERRORS candidate; tpic follows the kernel, so one
    post-processing fix serves every picture. Synthetic; 2
  - PICRULEOFFSET — [post] a rule in a picture (latex.ltx's `\@hline`/`\@vline` behind a raw style's `\line`, a `\rule`
    in a `\put`) is an HTML rule in a `foreignObject` that does not sit where TeX sets it (eepic's `\@hline`: about 7 px
    high and 3.7 % short, CSS pt against picture px), so it does not meet the picture's lines. eepic's `\line` no longer
    makes one (eepic_sty.rs). Minimal: `\put(0,0){\line(1,1){50}}\put(0,0){\rule{100pt}{0.4pt}}\put(100,0){\rule{0.4pt}
    {50pt}}` in a 1pt-unit picture (pdflatex 0 `!`; the rules render as a stub and a thick bar off the line's ends);
    synthetic; 1
  - EPICMATRIXPUT — [picture] epic's `\matrixput` places each copy by `\raise\hbox to 0pt{\hskip…}`, which no element
    records, so 457 of 1005.2071's 690 circles sit in zero-size pictures at their box's origin, unpainted. Needs the
    `\raise`/`\hskip` offsets as a `transform` (or epic's grid as `\put`s). 1005.2071; 2
  - NEWENVPLAIN — [kernel] `\newenvironment` over a plain-defined name defines it, where Perl's `IsDefined`
    (Package.pm:330-336; latex_constructs.pool.ltxml:2793) refuses it with `Info:ignore` and LaTeX refuses its `\begin` code ("Command
    \cases already defined"): `\documentclass{article}\newenvironment{cases}{[}{]}` then `A\begin{cases}x\end{cases}B`
    prints "A[x]B" silently (pdflatex 3 "!", Perl `Info:ignore:cases`). `definable_latex`'s plain-origin admit
    (latex_constructs/mod.rs, meant for `\newcommand`'s siblings, Perl `isDefinableLaTeX`) reaches `\newenvironment`;
    names `\cases`, `\matrix`, `\pmatrix`, `\eqalign`. Options: refuse plain-origin names for `\newenvironment` (Perl
    parity), or record the admit as a divergence. Pre-existing under `\documentclass` and `\documentstyle`; 1
  - NEWENVLINEERRS — [kernel] `\newenvironment{line}{[}{]}` then `A\begin{line}x\end{line}B` (the refused name is a
    kernel command with a delimited parameter) gives 4 Errors and 2 Warnings ("Missing { inserted", a `\endgroup` mode
    error, the same `\hbox` "Attempt to end mode restricted_horizontal" twice; TeX's "Use of \line doesn't match its
    definition" as a Warning), not one per cause: pdflatex 2 "!" ("already defined", "doesn't match"), Perl 3. Text
    "AxB" (pdflatex "A]B"). Pre-existing under `\documentclass` (byte-identical on MAIN1375), reached under
    `\documentstyle` since NEWENVCOMPAT; 1
  - NEWENVINFOERR — [kernel] [DG ruling] a refused `\newenvironment` of a defined environment is `Info:ignore`, as in
    Perl (latex_constructs.pool.ltxml:2793), where LaTeX errs ("Command \proof already defined", latex.ltx:1330
    `\new@command`): `\documentclass{article}\usepackage{amsthm}\newenvironment{proof}{[}{]}` (pdflatex 1 "!", ours
    0/0/0). The standing rule (an Error where TeX or Perl errs) and Perl parity disagree. Options: keep Perl's Info;
    raise it to an Error as TeX. Pre-existing under `\documentclass`, reached under `\documentstyle` since
    NEWENVCOMPAT; 1
  - AMSADDRTHM — [binding] amsaddr loads amsthm and amsfonts through ams_support (Perl amsaddr.sty.ltxml
    `RequirePackage('ams_support')`), where amsaddr.sty loads neither: `\documentstyle[amsaddr]{article}` with a
    bare `\begin{proof}Body.\end{proof}` gives amsthm's proof, 0 errors, where pdflatex says "Environment proof
    undefined" (and "Command \email undefined"); the same under `\documentclass`. Options: an amsaddr binding
    porting only amsaddr.sty's own redefinitions (`\author`, `\email`, the address setting), or keep Perl's; 1
  - SIUNITV3BEHIND — [binding] siunitx v3: a unit command reached through another command in a unit body that is not
    only units (`\newcommand\myv[1][\metre]{#1}\DeclareSIUnit\ovu{\myv}`, hepunits `[sicmds]`'s `\eVc` → `\@eVoverc`
    → `\eV`) stays the document's `\ERROR`: 1 Error, the unit dropped, as pdflatex ("1 G/c"); the direct case keeps
    the unit, with no Error (OXIDIZED_DESIGN_DIVERGENCES #1325); keeping it here needs the v2 scope; 1
  - SIUNITFREEUNITERR — [binding] siunitx v3: a free unit command in a unit body that is not only units is kept as its
    unit with no Error, where pdflatex errs once per printed unit (`\DeclareSIUnit\cmw{\centi\metre\,\ce{H2O}}`,
    `\SIlist{1;2;3}{\cmw}`: 6; 1802.05913 86, 2003.10405 30, 2007.14701 62). An Error raised for each, as pdflatex,
    needs three traps handled: B1 siunitx's `\__siunitx_unit_if_symbolic` test on the body as written
    (siunitx.sty:6596-6612, :6672-6674), not on its resolution: `\DeclareSIUnit{\%}{\percent}` is symbolic, 0 errors
    (2305.00635: 19 false); B2 the arguments of `\unit`, `\si`, `\SI`, `\qty`, `\qtyrange`, `\SIrange`, `\SIlist`,
    `\qtylist`, `\ang` in a body skipped, where the units are parsed again
    (`\DeclareSIUnit\sqrthertz{\sqrt{\unit{\hertz}}}`, 2510.24199: 2 false); S1 a preamble use of a free `\per`
    (`\sbox0{\per}`) makes it LaTeXML's undefined-recovery `\ERROR`, which `six_symbolic_create` and
    `six_command_create` must count as free (1503.08089, atlaspackage.sty:175); the attempt of SIUNITPRESCAT r1-r2
    matched 1802.05913 (86 = 86), 2003.10405 (30 = 30), 2007.14701 (58 vs 62); 2
  - SIUNITCTRLSYMUNIT — [binding] siunitx: a unit named by a control symbol, `\DeclareSIUnit{\%}{\percent}` then
    `\SI{60}{\%}`, prints `\mathrm{\ERROR}` with 1 Error where pdflatex prints "60 %" with none (`\percent`'s
    presentation `\%` is the unit being resolved, kept as written); `\DeclareSIUnit{\pct}{\percent}` is right;
    2305.00635; same on MAIN1375; 1
  - SIUNITFREESTANDING — [binding] siunitx `free-standing-units`: a unit command used outside a unit argument
    (`\usepackage[free-standing-units]{siunitx}` then `\metre`) prints nothing (the empty `\lx@six@unitobject`
    primitive) where pdflatex prints "m"; and every prefix is made free-standing (`six_enable_unit_macros`), where
    siunitx v3 makes only the units, so `\DeclareSIUnit\cmw{\centi\metre\,\ce{H2O}}` reads "cm" for pdflatex's
    `\centi ->\ERROR` "m"; same on MAIN1375; 1
  - CAPTIONERRDOUBLE — [engine] an Error raised in a sectioning or caption argument is counted twice:
    `\caption{g $a^1^2$ \GenericError{}{boom}{}{}}` gives E=4 for pdflatex's 2, `\section{At $a^1^2$}` 2 for 1
    (`\caption{\SI{7}{\cmw}}` with a free `\centi`, 4 for 2; `\section{At \SI{5}{\cmw}}` 4 for 2); same on MAIN1375; 1
  - SIUNITCANCELFREE — [binding] siunitx v3 makes `\cancel` `\ERROR` at `\begin{document}` when the document loads no
    cancel package (siunitx.sty:6698-6700, :8369-8378); the binding loads cancel itself (2602.18218), so
    `\SI{1}{\per\cancel\metre}` and `\cancel{z}` print cancelled with 0 Errors where pdflatex errs twice; and a free
    unit inside `\cancel{…}` in a v3 unit body errs once here, 4 times in pdflatex with cancel loaded
    (`\DeclareSIUnit\cbar{\cancel{\metre}\,x}`, `\SI{2}{\cbar}`); following siunitx needs knowing whether the
    document loaded cancel after siunitx; 1
  - LEADINCOLUMNS — [css] two lead-ins in two `\and` columns (`\author{Ann Able \\ in collaboration with Bob Baker \and
    Cat Cole \\ with an appendix by Dan Dorn}`): on ar5iv the second column's first author (Cat Cole) lands in the first
    lead-in's group, as if a collaborator, because the `\and` separator in its `before` is hidden like ", " and CSS
    cannot tell a column start; still better than main, where both lead-ins vanish; fix: a column-start mark on the
    creator, or close the lead-in's group in the XML; synthetic (`fmw_leadin_class_twice`); 1
  - GUESSOPTPASS — [binding] under `--preload=ar5iv.sty`, `\PassOptionsToPackage{noguesstabularheaders}{latexml}`
    then `\usepackage{latexml}` (in the document or a class) keeps the guess: options passed after the preload's load
    are LaTeX's ignored ones, where the document's world (no preload) loads latexml.sty with them (pdflatex 0 errors,
    ours plain no thead). `\usepackage[noguesstabularheaders]{latexml}` works (OD 1334). Synthetic; 1
  - LATEXMLREPEATOPTS — [binding] latexml.sty's other per-use options on a repeat load after a preload
    (`mathparserspeculate`, `mathlexemes`, `authorsoneline`, …) are dropped with the option-clash Info, as in Perl;
    only the two tabular-header options got `\lx@repeat@latexml@<opt>` handlers (OD 1334). Synthetic; 1
  - REPEATCLASHSEVERITY — [kernel] a document's own classic package loaded twice with new options,
    `\usepackage{p}\usepackage[alpha]{p}`, is pdflatex's "Option clash" error; ours an Info, Perl silent
    (MAIN1394: "Applying option 'alpha'"), except for the packages that opt in to the Error (`<file>_repeat_clash`:
    natbib, geometry). Synthetic; 1
  - LATEXMLPRELOADOVERRIDE — [decision] `--preload=[noguesstabularheaders]latexml.sty` with the document's
    `\usepackage[guesstabularheaders]{latexml}` guesses (the document's option wins over the operator's; Perl and
    MAIN1394 keep the preload's). OD 1334; DG may revisit. Synthetic; 1
  - LATEXMLGLOBALOPT — [binding] under a latexml.sty preload (ar5iv.sty, `--preload=latexml.sty`),
    `\documentclass[noguesstabularheaders]{article}` with `\usepackage{latexml}` keeps the guess: the document's first
    seen load runs as a repeat and applies only its local options, reading neither `\@classoptionslist` nor
    `\opt@latexml.sty` (pdflatex applies the option, 0 errors; ours without a preload does too). Same mechanism as
    GUESSOPTPASS; fix both together. Synthetic; 1
  - AMSLABELONEDISPLAY — [binding] two `\label`s in one `{equation}`, one `{gather}` row or one `{multline}` raise no
    "Multiple \label's" (amsmath.sty:1230-1236), where pdflatex errs once and loses the first: only the align family
    and a label carried between displays reach `multiple_labels_error`. Minimal: `\begin{equation}\label{a}\label{b}
    x=1\end{equation}` pdflatex 1 `!` (a lost), ours 0 Errors, both keys on the equation. Pre-existing, synthetic; 1
  - NAMESETTERDEFAULT — [kernel] a heading whose name macro a class made a field setter (cimart.cls:133-143) gets no
    name from `digest_in_group` (the acknowledgements) and `\bibname` for `\refname`, not the binding's own default
    word; a `digest_in_group_or(token, default)` would give each binding's. Synthetic beyond 2606.20584. A name
    reading an undelimited argument after its optional ones (`\renewcommand\refname[1]{Refs#1}`,
    `\abstractname[2][Zf]{#1#2}`, `#1#{`) prints its own output in pdflatex ("Refs", "Sum", "Zf"); ours the default
    ("Bibliography", "Abstract"); review RC2REGR B S1; 1
  - AMSSHORTUPPER — [binding] amsart's `\maketitle` uppercases `\shorttitle` (amsart.cls:604
    `\uppercasenonmath`): pdflatex "[LONG TITLE]" after `\maketitle`, ours "[Long Title]" (review RC2REGR B N1); 1
  - ACKBODYABSORB — [binding] OmniBus `\acknowledgments{We thank X.}` under a cimart copy takes the following
    "Body." into `<acknowledgements>`; pdflatex sets it as body text (guard
    `perfect_kernel_batchebamsname::acknowledgments_name_setter_is_not_read` pins it). 2606.20584; 1
  - AMSNOTITLE — [binding] amsart without `\title` (or `\shorttitle` before it): pdflatex errs "Undefined control
    sequence" and "NO \title GIVEN", ours `\shorttitle` is `\@empty` and converts clean. Synthetic; 0
  - OPTBRACECOMMA — [kernel] a repeat load's option whose braced value holds a comma, geometry's manual example
    `\usepackage[hmargin={3cm,.8in}]{geometry}` loaded twice, is our "Option clash" Error: `apply_repeat_options`
    splits the stored lists at every comma, braces or not, where latex.ltx's `\@for` keeps a group whole (pdflatex:
    no clash). Same on MAIN1399. Synthetic; 1
  - MTARGARG — [kernel] the title-page deposit gives an argument-taking class `\@maketitle` an `{}` per argument;
    where the class's `\maketitle` supplies a meaningful one (psta.cls:985 `{\languagename}`) and its replay is
    dropped, the deposit errs and is dropped, so the title page's own words are lost (Warning
    `frontmatter:unclaimed`, 16 words of 2605.25168; silently in the class repro
    maketitle_argument_deposit_dropped_for_an_error_leaves_no_group_open.tex, whose subtitle pdflatex prints). Fix:
    take the arguments from the class's call site in `\lx@dropped@maketitle` (HARD); 1
  - PSTAAUTHORS — [class] psta.cls's `\author`/`\address`/`\email` (`\e@a@Tlc`, `\psta@sandbox@`) raise
    "\english-author.current should not appear between \csname" and "Different authors … same email" (5 in
    a 3-line repro, 18 in 2605.25168; pdflatex 0); they also make the class's `\maketitle` replay err; cause not
    established; 1
  - KLUDGEIDKEPT — [math] a kludged script whose content already has an xml:id still drops its own (OD 1493); no
    witness; 0
  - EMPHEQNOTAGLABEL — [binding] in `{empheq}`, an `[overload]` gather or a multline, a `\label` on a `\notag` row is lost
    in pdflatex (`\ref` gives `??`); ours keeps it on the row. Minimal: `\usepackage[overload]{empheq}`,
    `\begin{gather} x=1\label{a}\notag\end{gather}` then `\ref{a}`. Pre-existing, synthetic; 1
  - XCOLORRAWREPEAT — [kernel] a repeat load of a `\ProcessKeyOptions` package is given its options raw (`\@raw@opt@`,
    latex.ltx:18753-18760): `[dvipsnames]` then `[ table , dvips names]{xcolor}` errs "Unknown option 'dvips names'" in
    pdflatex; ours is silent. Pre-existing, synthetic; 1
  - COLLCELLINPUTTAIL — [binding] a collcell cell cut by an `\input` end collects, in pdflatex, the tail of `\input`'s
    file hooks (`\detokenize` shows `\@expl@@@filehook@file@pop@assign@@nnnn …`); ours collects none. Visible text is
    the same when the cell prints its argument. Synthetic; 1
  - INTERTEXTVSPACE — [binding] `\intertext{and\vspace{1pt} so}` prints "and" alone, "so" lost with 0 errors; pdflatex
    prints "and so" (Perl loses it with 1 error). Pre-existing, synthetic; 1
  - VSPACEHMODESPACE — [kernel] `\section{Sec\vspace{1pt} One}` titles "SecOne", pdflatex "Sec One": `\vspace` in
    horizontal mode ends the paragraph instead of latex.ltx's `\@vspace` `\vadjust`, dropping the space after it (Perl
    the same). Pre-existing, synthetic; 1
  - BIBDISPURL — [kernel] `bibtex.rs` `display_closes` does not skip the verbatim groups the field scanner copies
    (`\url`, `\href`, `\path`, `\doi`, `\nolinkurl`): a `.bib` title `$$x \url{a$$b} y$ end` errs once (as before the
    lenient field reading). Synthetic; 1
  - BIBVERBDOLLAR — [kernel] `\verb|…|` is not among the field scanner's verbatim commands, so a `$` inside it toggles
    math in a `.bib` field: `\verb|$$| x $y$ end` errs once (11 before the lenient field reading). Synthetic; 1
  - NAMESETTERXPARSE — [kernel] an xparse `\NewDocumentCommand\abstractname{m}{…}` setter has no TeX-level parameters,
    so `name_reads_arguments` does not see it as a setter and the heading reads its `}` (suspected, unprobed). Synthetic; 1
  - ABSOPTREPLAY — [frontmatter] a class `{abstract}` whose begin code takes an optional parameter is not replayed
    (OD #482: no parameters), so its effects are missing: `[1][Summary]{\gdef\absname{#1}…}` leaves `\absname`
    undefined, 1 Error where pdflatex prints "Summary" (repro
    `sectioning-frontmatter/abstract_class_begin_code_with_optional_parameter_stays_out.tex`, its `errors 1` row
    pins it). Fix shape: hand the call's `[opt]` (or the default) to the replay, as the proof's does (OD #596), with
    ABSGDEFSTORE; 2
  - REPLAYENDENV — [binding] a class proof whose begin code opens an environment its end code closes
    (`{\begin{center}…}{…\end{center}\gdef\pstate{closed}}`) has its end code undone (Info, 3 errors held): the
    reopened `\begingroup` has no `\@currenvir`, so `\end{center}` errs; pdflatex "After: closed", ours "open".
    Synthetic; 1
  - REPLAYENDTAIL — [binding] a class proof's end code ending in a parameterless macro (amsthm's own `\@endpefalse`, a
    `\newif` switch) is taken to read ahead and never replayed, with no Info: `{…\gdef\pstate{open}…}{\endtrivlist
    \gdef\pstate{closed}\@endpefalse}` prints "After: open" where pdflatex prints "closed" (review AMSTHMR2 S1,
    p/endpe.tex, p/vc.tex; `tail_reads_ahead`'s Expandable arm, sect05.rs). Fix shape: look through a parameterless
    tail's expansion (bounded), else an Info. 0 TL classes; synthetic content loss; 1
  - CLASSDOCPARA — [kernel] after a class `\document` whose `\endgroup` ends `\begin{document}`'s group (biometrika.cls
    :1720, 1904.09632), a blank line no longer ends the paragraph: `Hello.` + blank line + `Body.` is one `<p>` where
    pdflatex sets two (also 0.8.0; not root-caused; trigger: the ENDCURRENVIR repro plus a second
    paragraph); 2
  - CLASSDOCENDGROUP — [kernel] under a 2020+ kernel (no latexrelease) the same class `\document` is pdflatex's
    "Extra \endgroup" (latex.ltx `\@execute@begin@hook` already ended the group for `document`); ours reports none; 1
  - INTERTEXTMEASURELABEL — [binding] a numbered `{align}` holding a `\label` inside an `\intertext` of `{align}`:
    pdflatex errs "Multiple \label's: label 'in' will be lost" (the outer `\measure@` pass runs the inner label,
    amsmath.sty:1825, :1230-1236) and still numbers both; ours 0 errors, same numbers. Minimal:
    `\begin{align} a &= b \nonumber \intertext{N \begin{align} x = y \label{in} \end{align} T} &= e \label{h}
    \end{align}`. Synthetic; 0
  - LIPICSAUTHORAND — [frontmatter] lipics/oasics `\author{Fay Fox and Gil Gray}{Uni}{}{}{}` (no comma) and
    `\author{Ann Able, PhD, Bob Baker}{Uni}{}{}{}` (a degree between names) stay one creator with the honest
    `merged_creators` Error (pdflatex 0 `!`, one line); the comma-list split (`lipics_cls.rs` `name_list`) needs a
    comma and every piece one person. Fix shape: an " and " cut without a comma, a qualifier piece kept on the name
    before it; synthetic; 1
  - LIPICSLISTEMAIL — [frontmatter] in a lipics/oasics name list the email and ORCID go to the first name, also where
    the address spells a later one (`\author{Ann Able, Bob Baker}{Uni}{bbaker@x.org}{}{}` gives Ann Able the address;
    FIDELITY_CHARTER "An author's own call holding one address keeps it" moves an address that spells another author).
    Fix shape: the engine's spelling owner for the list's names; synthetic; 1
  - NATLABELDATA — [digestion] natbib's `\bibitem` digests its raw label as typeset text:
    `\bibitem[{M{\u}ller}(2016)]{x}` errs 4 times uncited (pdflatex 0) and 4 under `\citet` (pdflatex 2); the general
    reading is row LBIB; PASJ classes hand the label to natbib too (pasj01.cls:4344 hook; 10 of 65 PASJ papers load
    natbib: pdflatex 0 Errors, ours 4). Pre-existing; 2
  - PASJLABELGDEF — [digestion] a PASJ label's code runs at its `\bibitem` (`{\gdef\sent{NEW}Smith}`, a `\begingroup`, an
    `\egroup` or `\endgroup\endgroup`: pdflatex 0 Errors, ours 3-4); pdflatex never typesets it. Perl alike, synthetic; 1
  - HYPERREFIMPLIED — [binding] a binding that loads hyperref where its package does not (html_sty.rs:8; Perl
    html.sty.ltxml:18 alike) clears the PASJ untypeset-label flag (hyperref_sty.rs:172-176): pasj01 + a shipped
    `html.sty` without hyperref + `\bibitem[{M{\u}ller}(2016)]{a}` gives 2 Errors where pdflatex has 0 (review PASJR1
    t_html.tex). Synthetic; 1
  - OD1335LEN — `docs/parity/unreleased/OD-1335.md` is 43 lines against the 8-line fragment rule; trim to the rule,
    exceptions and guards; 1
  - IFPATCHPATTERN — [binding] etoolbox `\ifpatchable{\x}{Q}` is true for a pattern absent from the body: `\def\x{ A}\ifpatchable{\x}{Q}{T}{F}` takes T, pdflatex F.
    Perl-origin (etoolbox.sty.ltxml:1181). Synthetic; 1
  - NATAUTHDOUBLE — [binding] a natbib `\bibitem[{M{\u}ller(2016)}]` authors part cited with `\citet` gives 4 Errors where pdflatex gives 2 (digested twice).
    Pre-existing, synthetic; 1
  - PGFOPLEFTOVER — [binding] tokens left after a pgfmath `@`-function operand's dimension scan run outside pgf's function group:
    `\dimen@=4pt\pgfmathsqrt@{\dimen@\def\x{in}\small\flagtrue}` leaks the `\def`, the size and the flag (pdflatex scopes them). Misuse only, synthetic; 1
  - DIMENMISSUNIT — [kernel] `read_dimension` returns on "Missing number" without reading the unit (Perl Gullet.pm:971-972 alike): `\dimen0=pt`, or an
    empty pgf operand, gives 1 Warning where pdflatex gives 1 `!` and consumes the unit. Synthetic; 1
  - XPATCHROBUST — [macros] `\xpatchcmd`, `\xpretocmd` … on a `\DeclareRobustCommand` take the failure branch: pdflatex
    patches the inner `\cs␣`. 0.8.0 alike. Minimal input: `\usepackage{xpatch}\DeclareRobustCommand\x[1]{B:#1}
    \xpatchcmd\x{B}{C}{}{}\x{P}` prints "C:P". No paper seen; 1
  - NEWCMDLONG — [kernel] `\meaning` of a `\newcommand` macro lacks `\long` (`macro:#1->`, pdflatex `\long macro:#1->`). Pre-existing, synthetic; 1
  - PATCHNATIVEABS — [binding] `\patchcmd{\abstract}{12pt}{8pt}` takes the failure branch on the native `{abstract}` binding (no TeX body to patch); a paper's
    own `\GenericError` in the failure branch then errs (2105.06361 cvpr_2021.tex:153-154, its remaining 2 errors, = 0.8.0). Pre-existing; 1
  - NATFULLSTAR — [binding] a starred natbib citation (`\citet*{E}`) of an entry whose label's full-author part is
    malformed (`\bibitem[{X(2016){M{\u}ller}}]{E}`) gets no Error (the tag is digested leniently, OD 1335), where
    pdflatex errs twice ("Argument of \add@accent has an extra }"); the citation reads the tag in post. Synthetic; 0
  - PATCHCMDEMPTY — [binding] `\patchcmd{\x}{}{C}` with an empty search on `\def\x{AB}` gives "CAB" (etoolbox_sty.rs
    prepends); etoolbox's `\def\etb@resrvdb#1#2&` reads #1 as the body's first undelimited argument, pdflatex "ACB".
    Pre-existing (main alike), synthetic; 0
  - UMATHCHARDEFLOSS — [kernel] `\Umathchardef` defines an empty macro (latex_constructs_rust_only.rs
    `define_unicode_math_primitives`), so the character is lost with no Warning: unicode-math +
    `\Umathchardef\myalpha="7 "0 "03B1` then `$\myalpha + \mybeta$` gives xelatex "α +", ours `tex="+"`. Fix shape: as
    `\Udelimiter` (class → role, code → glyph); content loss (review RC2T3 C UMATHPDFTEX P1); 1
  - UMATHSIBLINGS — [kernel] `\Umathcharnum`, `\Udelcodenum`, `\Umathchar` are undefined, so a raw package's Unicode
    branch taken after fontspec errs where xelatex is clean: fontspec + amsmath + rmathbr gives xelatex 0 `!`, ours 15
    Errors (rmathbr.sty:172-206; spanish.ldf:399 the same class), base alike; 1
  - DISPLAYMATHINTERTEXT — [binding] a `{displaymath}` inside an amsmath `\intertext` leaves the next `align` row
    numbered: sect07.rs:268 never calls `prepare_equation_counter`, so in `a&=b\\ \intertext{x \begin{displaymath}
    u=v \end{displaymath} y} k&=l\label{k}` ours tags k (2) where pdflatex prints no tag (`k=??`), a later `{equation}`
    shifts by one, and the intertext's MathFork main keeps only `tex="y"` (`text="[x] * [=uv] * [y]"`; review RC2T3 K
    p7, C dmi.tex; a `$$…$$` there matches pdflatex); 1
  - NOTEHOVERWIDTH — [css] the hover box of a note is hard to read at some widths (DG 2026-12-19, cortex preview):
    ar5iv.css's box clips at the right edge near 1200px and is narrow on small screens; pre-existing hover layout,
    ar5iv-css side; 2
  - A11YPOPNOCSS — [xslt] with no author stylesheet (CSS off) a browser that supports popovers hides every closed
    note (UA `[popover]:not(:popover-open)`), where main read it inline; a browser without popover support reads it
    inline as before; 1
  - A11YPOPOUTERMARK — [digestion] a note takes its mark after its body, where `\footnote` steps and reads it first:
    `Delta\footnote{Outer.\footnote{Inner.}}` numbers the outer note 7 and the inner 6 where pdflatex has 6 and 7 (main
    alike), and `{\renewcommand\thefootnote{}\footnotetext{X\renewcommand\thefootnote{\arabic{footnote}}\footnote{Y}}}`
    gives the outer note `mark="1"` where pdflatex prints "X1" with no outer mark (review A11YPOP r5, outermark.tex);
    pre-existing; 2
  - A11YPOPUNMARKEDHOVER — [css] suspected: `.ltx_note:hover .ltx_note_content` (LaTeXML.css, main alike) shows a
    footnote's preview while the pointer is anywhere on the unmarked note holding it (its class is `ltx_note` too),
    not only on the footnote's mark; fix by leaving `.ltx_note_unmarked` out of the hover selector, and check
    ar5iv.css; 1
  - A11YPOPSCANESC — [xslt] intermittent, Edge + Narrator (PR 1354, contributor's retest): open a note with Enter,
    scan-mode Down Arrow into it, Esc, then Down: once Narrator read a hidden link and skipped the text after the mark,
    once it resumed correctly; no reliable trigger yet; 1
  - REFUSEDTHMRAN — [kernel] OD #647 searches a theorem's `\X` though it ran: `\newtheorem{thm}{Theorem}`
    `\let\oldthm\thm \def\thm{{\def\foo{TT}}\oldthm}` then `\begin{thm} got:\foo. \end{thm}`: pdflatex `!` Undefined
    control sequence, "got:."; ours "got:TT." and 0 Errors (base alike). sect01.rs runs `\thm` (`\lx@env@indirected`)
    but `begin_environment_by_macro` (mod.rs) pushes `thm` as searchable; fix: a name whose `\X` ran that way is
    searched only through `\lx@dropped@X`. Re-review XYREGR REFUSEDENVCURRENVIR r2 t1; 1
  - REFUSEDBEGINGATEDEAD — [kernel] OD #647's `\begin` gate counts a `\def\@currenvir` it reads by spelling, also inside
    `\iffalse…\fi` or in a helper a wrapper only `\let`s (no conditional skip; `handed_to` queues every CS a body names):
    a kernel-`\begin` wrapper with `\iffalse\def\@currenvir{#1}\fi`, then a hand-set `\@currenvir{thebibliography}`: pdflatex
    1 `!` "Text 7 end."; ours "Text V. 7. end.", 0 Errors (base 1). Re-review XYREGR REFUSEDENVCURRENVIR r3 a1, a2; 1
  - REFUSEDBEGINREACH — [kernel] the gate's walk misses a 2.09 `\begin` reached through `\@nameuse`, a `\csname` built from a
    macro, `\expandafter\def\csname @currenvir\endcsname`, or past its 64-macro cap: pdflatex "V. 134."; ours an undefined
    `\volume` Error (base alike). Re-review XYREGR REFUSEDENVCURRENVIR r3 a4, a5, a7, a8; 1
  - REFUSEDHANDSET209 — [kernel] under a real 2.09 `\begin`, a hand-set `\@currenvir` reads as an open environment: pdflatex 1 `!`
    "Text 7 end."; ours "Text V. 7. end.", 0 Errors (base 1). Re-review XYREGR REFUSEDENVCURRENVIR r3 a9; 1
  - NATACCENTLABEL — [binding] natbib (+ hyperref) with `\bibitem[K\c]{k}` and `\cite{k}` under `[numbers]`: pdflatex 2
    `!` per cite (`Argument of \OT1\c has an extra }`, natbib's link text has no trailing token), ours 0 Errors, base
    alike: sect11.rs `\lx@bibitem`'s `\NAT@ifcmd` branch digests the label once as the optional argument, so `\c`
    takes `]` (refnum `[K]̧`, number `K¸`). Review XYREGR p13; 0
  - XSPACEBUILTINS — [binding] xspace_sty.rs's own exception list is Perl's @XSPACES, which lacks xspace.sty:48-52's
    `\bgroup`, `\egroup`, `\footnote`, `\footnotemark`: `\newcommand\foo{Foo\xspace}` then `\foo\footnote{x}`:
    pdflatex "Foo1", ours "Foo 1" (base and Perl alike); `\xspaceremoveexception` is a no-op. The next token is
    read unexpanded (xspace.sty:108-109, :130 expand it and look again): `\newcommand\E{\@empty}`, `\A\E.` gives
    "Abc." in pdflatex, ours "Abc ."; the per-call `\scantokens` re-scan (:82-96) is not modelled. Review XYREGR
    r5, r2 n11; 1
  - BIBCITEATAUX — [binding] hyperref's cite-label end (`\Hy@xspace@end`) follows only hyperref's own `\bibcite`
    at `\begin{document}`; another `\bibcite` is taken to store the bare label: a wrapper (`\let\my@old\bibcite
    \def\bibcite#1#2{\my@old{#1}{#2}}`, huaz.sty:811-812) with `\bibitem[K\c]{k}`: pdflatex 0 `!` "[K¸]", ours 2
    Errors "K"; `\let\bibcite\@gobbletwo`: pdflatex "[?]" 0 `!`, ours 2 Errors "K". Review XYREGR r2 n06, n12; 1
  - XEQUALSLONG — [core] `x_equals` (`\ifx`) ignores `\long`/`\outer`/`\protected` (tex.web §507 compares them):
    `\long\def\a#1{x}\def\b#1{x}` then `\ifx\a\b`: pdflatex "N", ours and Perl "Y" (KNOWN_PERL_ERRORS 1503).
    Review XYREGR r2 n14; 1
  - CASXSPACE — [binding] cas-sc/cas-dc (omnibus_cls.rs) never load cas-common.sty, whose `\xspaceaddexceptions{]}`
    (:2629) is lost: `\usepackage{xspace}`, `[\A]` with `\A` = `Abc\xspace`: pdflatex "[Abc]", ours "[Abc ]"
    (base alike). Review XYREGR r2 n04; 1
  - REFUSEDIFDEFINED — [kernel] a command a refused class environment defines for its body (OD #647) reads undefined
    to `\ifdefined`/`\@ifundefined` until its first use makes it: rcdj-style bibliography under a 2.09 `\begin` with
    `pre:\ifdefined\volume D\else U\fi` before and after `\volume{1}`: pdflatex pre:D mid:D, ours U U (base alike).
    Review XYREGR REFUSEDENVCURRENVIR r6; 1
  - REFUSEDGROUPLOCAL — [kernel] OD #647's `nested_definition_of` ignores brace depth, so a group-local definition in
    the refused code is made: `\renewenvironment{thebibliography}[1]{…{\def\foo{GL}}\list…}` then `got:\foo.` in
    the body: pdflatex `!` Undefined control sequence, ours "got:GL." and 0 Errors (base alike). Review r2/r7; 1
  - SUBFILEBODYMODE — [binding] an included sub-file's fake `\begin{document}` starts its body in vertical mode:
    `\ifhmode H\else V\fi` first in the sub-file's body: pdflatex "H", ours "V" (base alike). The sub-file's preamble also
    leaves horizontal mode when a binding it loads runs RawTeX (graphicx, comment, enumitem: one `<p>`; xspace's definers:
    two; pdflatex one paragraph) — fold into SUBFILESPREAMBLE; the error_boundary subfile case pins the two-`<p>` form.
    Re-review XYREGR HYXSPACEEND r3 s_*, t_*; 1
  - USEPACKAGEBODY — [kernel] `\usepackage{graphicx}` in the body: pdflatex 2 `!`, the package not loaded, "graphicx" printed;
    ours 2 Errors, the package loaded, the word dropped (Perl 2 Errors, loaded). Re-review XYREGR HYXSPACEEND r3 u_body; 1
  - CITELABELERRCOUNT — [kernel] a bad `\bibitem` label (`[K\c]`, no hyperref) errs once at `\bibitem`; TeX errs at each
    `\cite` (two cites: pdflatex 4 `!`, ours 2). Re-review XYREGR HYXSPACEEND r3 m11; 1
  - CCICONS2026 — [fonts] TeX Live 2026's ccicons (rev 81610, installed by the Windows release runner; the local
    trees have v1.6, rev 77682) sets a license's icons with no `\kern0.1em` between them and loads no xkeyval; ours then
    prints them side by side. Check that spacing against pdflatex once a local tree has it; the guard
    `cluster_fontmap::dingbat_family_maps::ccicons_symbols_decode_through_their_family_map` reads the installed
    ccicons.sty for the kern; 1
  - BLXIMC — [binding] abnt.cbx:712-717 calls `\blx@imc@bibxstring`; biblatex.sty:1132-1162 `\blx@regimc(s)` makes
    `\blx@imc@<cmd>` the inner form of each registered command, latexml_contrib `biblatex_sty.rs` (:2758
    `\blx@regimcs` a no-op) defines none. Fix: `\let\blx@imc@<cmd>\<cmd>` for each command biblatex registers that
    the binding defines (a list from biblatex.sty's `\blx@regimcs` calls). TL manual biblatex-abnt; 1
  - PAIRUNIT — [kernel] an unbraced picture coordinate with a unit, `\put(1em,0)` or picture.sty's second `\multiput`
    pair `(.25em,0)`, reads the number only (Perl ReadFloat; the junk to `,` skipped), where latex.ltx's
    `\@defaultunitsset` (:16766-16767) reads `\dimexpr1em\unitlength\relax` = 1em. Since TLMANREG a braced item reaching
    the Pair reader is read as TeX (`\multiput`, the picture size and origin, `\qbezier`/`\cbezier`); `\put`'s `Until:`
    strips the braces (sect13.rs:287), so `\put({1cm},0)` is still the unbraced case, and `\multiput(0,{1em})` and
    `\multiput(0,1em)` now differ where TeX reads them alike. DG 2026-12-20: v0.8.2 — read an unbraced item with a unit
    or a macro as TeX does, plain numbers unchanged; measure reach first. Repro: `\unitlength=2pt
    \begin{picture}(50,20)\put(10pt,5){\line(1,0){5}}\end{picture}` (x 20pt, TeX 10pt). TL manual
    latex-refsheet/header-graph.tex (ticks 0.25pt apart, TeX 2.5pt); 1
  - XSTRINGACCENT — [kernel] xstring's `\StrChar` on `\'{e}`: the accent is unexpandable in both engines, so
    nodepthtext's "météo" reads "meteo". HARD; 4
  - MINTEDXETEXCHARCLASS — [binding] intexgral (minted + polyglossia french): `\XeTeXcharclass` leaks into the
    listings' text since MAIN1387. Canary; 1
  - FATALTWICE — [kernel] arabtex's arabdoc prints its one Fatal twice in the log (the counted-once rule). 1
  - MDFRAMEDMISSINGSTY — [loader] mdframed's examples go on past a missing `scrpage2.sty` where TeX stops. Canary; 1
  - TIMEOUTKEEPSNOTEXT — [kernel] a Timeout Fatal keeps no text (a 39-byte HTML) where a digestion Fatal now keeps
    the document converted so far: should the timeout keep it too? Question; 1
  - COMMENTCUTFILE — [binding] comment.sty:96-107's documented `\ProcessCutFile` idiom (`\specialcomment{mathexample
    withcode}{\begingroup\def\ProcessCutFile{}}{\verbatiminput{\CommentCutFile}\endgroup …\input{\CommentCutFile}…}`):
    the binding typesets the body in place and writes no cut file, so 2 "Script ^" errors and "Can't find TeX file
    comment.cut" (pdflatex 0). Fix: `\lx@comment@lines` (comment_sty.rs) takes the cut-file route also when
    `\ProcessCutFile` is not the default. Pre-existing (134f9007fed alike); 1
  - EMPTYINPUTPAR — [kernel] `\input` of an empty file adds no `\par`, where TeX reads it as one empty line, a `\par`
    (tex.web §538): `A\input{emptyf}B` pdflatex two paragraphs, ours and Perl `AB`. Seen through comment.sty's empty
    comment.cut: two `{counted}` in a row print "(1)(2)" in one paragraph, pdflatex "(1)" and "(2)" as two; the guard
    `comment_this_comment_gets_each_line.tex` pins p5 to today's one paragraph. 1
  - ACMCOMMENTENVS — [binding] acmart's `printonly`/`anonsuppress` always drop their body and `screenonly` always
    prints it, whatever the class options, and `acks` prints under `anonymous` where pdflatex drops it (Perl
    acmart.cls.ltxml:147-161, the HTML read as the screen version). Ruling question. 1
  - GEOMBODYPREAMBLE — [binding] `\geometry{margin=3cm}` after `\begin{document}`: pdflatex "Can be used only in
    preamble", ours 0 errors. 1
  - COMMENTNESTED — [binding] `\begin{comment}` inside `{comment}`: the inner `\end{comment}` ends it, the outer one
    unmatched; pdflatex "Extra \endgroup" + "\begin{document} ended by \end{comment}", ours 0 errors. 1
  - PICMISSINGNUM — [kernel] a non-numeric picture item, `\multiput({abc},0)(1,0){1}{x}`, `\vector({1},1){{5}}`:
    pdflatex "Missing number" + "Illegal unit of measure", ours a Warning. 1
  - AMSTHMDIRECTMARK — [binding] a signature-routed class (OD #1279) whose `{proof}` end code prints `\qedsymbol`
    itself, not through `\qed`, ends in the binding's ∎ (the proof end prints the pushed `\qed`, DG 2026-12-20) where
    pdflatex prints the class's mark: repro `class-bindings/amsthm_inlined/copy_proof_is_the_bindings.tex`
    (proofcopy.cls `\providecommand{\qedsymbol}{QED}`; guard `copy_proof_is_the_bindings` pins ∎). The real classes
    (asl, nyjm, univzil, icmart, ap-jnmp) go through `\qed`. Synthetic; 1
  - AMSTHMTEXTSQUARE — [binding] a routed class whose amsthm copy lacks `\textsquare` (asl.cls; amsthm.sty:427 has it):
    the document's `\newcommand{\textsquare}{TS}` is refused by the routed binding's `Let!(\textsquare, \qed)` where
    pdflatex prints "TS": `\documentclass{asl}` + that `\newcommand` + `\textsquare`. Synthetic; 1
  - AMSTHMMATHQED — [math] in a routed class (nyjm.cls:1665/1697, icmart.cls:1163/1195, univzil) a math `\qed` goes
    to the binding's `\mathqed` (∎) while the proof end prints the class's mark; admitting the class's `\mathqed`
    (`\quad\hbox{\qedsymbol}`) costs a math parse (a trailing `\quad\hbox{…}` → `fragments`, 1404.5236): needs the math
    parser to read a trailing spaced box mark as punctuation first (math parked). Repro
    `class-bindings/amsthm_inlined/copy_mathqed_is_the_bindings.tex` (pdflatex □ □; ours ∎ □). Likewise a class's text
    mark the document puts at a display's end (asl `\qedsymbol` = `\mbox{$\dashv$}` after `\hspace*`, 2108.03574
    oldchap4.tex:2917): ⊣ as in the PDF, but the formula goes unparsed where main's ∎ parsed (`\documentclass{asl}`
    `\[ a=b.\hspace*{.6cm}\qedsymbol \]`). 1410.0062, 1404.5236, 2108.03574; 2
  - LSTKVPAR — [expansion] a `\par` in a listings key list is skipped, as Perl's reader does (KeyVals.pm:281), where
    TeX's non-`\long` `\lstenv@testopt@`/`\lstset@` end the call ("Paragraph ended before … was complete", tex.web
    §396): `\begin{lstlisting}[caption=x,` + blank line + `More words.` last in an `\input` file gives 1 Error
    ("File ended …") and a Warning (unknown key `More words.`), and loses "More words.", which pdflatex (2 `!`)
    keeps. Inside a complete `\lstinline` too: `B \lstinline[language=C,` + blank line + `keywordstyle=\bfseries]|int| C.`
    gives pdflatex 3 `!` and prints "keywordstyle= i n t"; ours 0 errors, keys applied (main alike). Synthetic; 1
  - KVREADERCTOR — [expansion] a key list read by a constructor or primitive (`\hypersetup{colorlinks,`, enumitem's
    `\begin{itemize}[label=*,` last in an `\input` file) is not read as a call: one Error in Perl's words ("Fell off end
    expecting … while reading KeyVal key") where pdflatex says "File ended while scanning use of \kvsetkeys" /
    `\\itemize`; text kept, as pdflatex. A primitive's optional argument there is silent and leaks its tail as text
    (`\lstMakeShortInline[language=C,` prints "anguage=C,"; pdflatex 1 `!`, nothing printed; also on main). The
    constructor-read residual of OD #304. Synthetic; 1
  - LSTKVEOF-PKG — [expansion] a key list cut off by the end of a package file (`\lstset{language=C,` last in a
    `.sty`) ends with Perl's one Error ("Fell off end expecting } while reading KeyVal key") and the keys are applied,
    where pdflatex (1 `!`, "File ended while scanning use of \lstset@") drops the call: a package is read through
    `reading_from_mouth`, outside OD #304's runaway scope. Synthetic; 1
  - VERBREADFILELEAD — [binding] verbatim.sty's `\verbatim@readfile` under a user's own `\@verbatim` (outside
    `<ltx:verbatim>`) drops a line's leading spaces and tabs: `\begingroup\@verbatim\frenchspacing\@vobeyspaces
    \verbatim@readfile{f}\endgroup` with a line `<TAB>r`: pdflatex " r", ours "r" (a leading space alike, base alike;
    base printed `Ψr`). `\verbatiminput` alike drops the first line's leading spaces: a file `␣␣lead` / `<TAB>tab` gives
    `lead` where pdflatex keeps `  lead` (later lines and the starred form keep theirs; base alike): the first line's
    spaces reach vertical mode, where TeX's active `\@xobeysp` does `\leavevmode` first. Synthetic; 1
  - VERBREADFILEFOUND — [binding] a user's redefined `\verbatim@readfile` receives the name as typed (`[sub/f2.txt]`),
    where `\verbatiminput` passes `\@filef@und` (pdflatex `["sub/f2.txt" ]`, verbatim.sty:212-214); opening the file
    works either way (verbatim_sty.rs:254). Synthetic; 1
  - VERBTABKERNEL — [kernel] the kernel `\verb` drops a tab: `\verb|u<TAB>v|` → `uv`, `\verb*|p<TAB>q r|` → `pq␣r`;
    pdflatex and Perl `u v`, `p␣q␣r` (RUST-ONLY; base alike). Synthetic; 1
  - MOREVERBSPACE — [binding] moreverb's `{listing}`/`{verbatimtab}` drop a line's plain spaces
    (`\verbatim@tabexpand#1` skips the space tokens the binding reads, where TeX's are active): `x y<TAB>z` → `xy`+6
    U+00A0+`z`, pdflatex `x y      z`; `{verbatimtab}` without `[n]` adds a paragraph `'`, and each line is its own
    `<para>`; `{listing}` numbers an empty line 1 first. Perl: no moreverb binding, not run; base alike. Synthetic; 1
  - VERBSTARCOPYEND — [binding] a class's copy of verbatim.sty's `{verbatim*}` ending in `\endverbatim` raises
    `Error:malformed:ltx:verbatim` (`\lx@verbatim@` never opened); pdflatex clean; base alike (its `␣` is right).
    Synthetic; 1
  - VERBLTXMLRELOAD — [loader] a binding loads again on `\input{x.sty}` / `\InputIfFileExists{x.sty}{}{}` after
    `\usepackage{x}` (log "Loading x_sty.rs" twice); Perl skips a loaded binding (Package.pm:2328-2330 `_loaded`).
    Class risk for every binding that wraps a command through a saved `\let`: the reload saves its own wrapper, which
    then calls itself (verbatim_sty.rs now saves once; candidates glossaries_sty.rs:133/:191 `\@gls@link`/`\glsadd`,
    cleveref_sty.rs:15 `\label`, fvextra_sty.rs:45 `\FancyVerbFormatLine`, not probed). A reload also overwrites the
    user's changes made between the loads: `\usepackage{verbatim}\makeatletter\def\verbatim@font{\normalfont\sffamily}
    \every@verbatim={\small}\input{verbatim.sty}\makeatother` then `{verbatim}` gives typewriter where pdflatex sets 9pt
    sans (verbatim.sty:43 `\@ifundefined{verbatim@@@}{}{\endinput}` stops the reload; base alike). Fix options: the
    loader marks a binding loaded, as Perl; or a whole-binding load-once test modelled on verbatim.sty:43. Synthetic; 1
  - VERBSTARARG — [binding] `{verbatim*}` inside `\fbox{…}` (an argument) raises no Error and prints
    `Ωa␣bΩ\end{verbatim*}\lx@empty}␣B` plus the rest of the document into the framed verbatim; pdflatex 15 `!`
    ("Not allowed in LR mode", then a Fatal); base alike. Synthetic; 1
  - VERBSTYOLDFMT — [binding] (suspected) a format before LaTeX 2023-11 (no `\@vobeytabs`, tab catcode 10 outside
    `\dospecials`) is not reachable on this host's TeX Live; the tab path there (`explode_verbatim_line`'s fallback, a
    space) is unprobed against that era's pdflatex. Synthetic; 1
  - FCCASE — [kernel] the `filecontents` store looks a name up exactly (virtual_files.rs `vfs_read`/`vfs_exists`,
    :122/:130; content.rs :2994, :3007; tex_file_io.rs:122 `\openin`), where disk lookups fold case
    (pathname.rs:1218 = Perl Pathname.pm:359-392) and kpathsea finds the written file: `\begin{filecontents*}{ie.data.ppi}`
    … `\addplot table {ie.data.PPI}` reads nothing ("Could not read table file"; pdflatex 0 `!`). Perl shares it
    (Package.pm:2104). Fix: exact, then an ASCII-case-insensitive fallback in the store. SHARED, EASY; witness
    2010.06992 (LOOP423 C4's M2); 1
  - EGROUPARG — [kernel] an author's `}`/`\egroup` inside a bounded constructor's argument closes the constructor's
    frame and its reader drops the argument's tail: `A\emph{a\egroup b}E` — pdflatex 1 `!`, "AabE"; ours and Perl 1
    Error, "AaE". Fix: §1069 at a frame the reader did not open (`stomach::brace_meets_foreign_frame`, today only for
    a `}` an inserted one owes). SHARED, MODERATE; synthetic (LOOP423C4 review r2, P1); 0
  - ALIGNENDGROUP — [kernel] an author's extra `\endgroup` in an amsmath cell gets "Missing $ inserted" against the
    cell's math and the alignment falls apart: `\begin{align}x c\endgroup &= y\\ z&=w\end{align}` — pdflatex 47 `!`;
    main 14 Errors, "y" lost (the author's own `\endgroup`; LOOP423C4 inserts no `}` for a `\begingroup` inside math,
    `boxes-groups/endgroup_in_math_closes_its_begingroup`). A `\begingroup` in a box inside the cell still gets the `}`:
    `\begin{align} a &= \vbox{\begingroup{x\endgroup y}z\endgroup w} + q \\ b &= c \end{align}` (pdflatex 49 `!`;
    main 1 Error, both rows whole; LOOP423C4 15 Errors, "w + q" and row 2 as text, no word lost; inline and display give
    TeX's own split). Fix: no `}` for any math frame before the first frame the author's `}` cannot close. RUST-ONLY,
    MODERATE; synthetic (LOOP423C4 reviews r2 g01, r4 v02, c05, v08); 0
  - TEXTENDGROUPTEX — [math] `A $x\text{\begingroup{a\endgroup b}c\endgroup d}y$ F`: the `tex=` reconstruction puts
    `c` and `d` outside `\text` (`{x\text{{a}b}cd}y`; main `x\text{{ab}cd}y`), 3 Errors where main has 1; the XML
    text is main's. RUST-ONLY, LOW; synthetic (LOOP423C4 review r4 v05); 1
  - PSFILEWINDOWANGLE — [binding] a `psfile=` special whose `hsize`/`vsize` window cuts a figure turned by an `angle`
    not a multiple of 90 keeps the figure whole: the cut part is no axis-parallel rectangle, so no graphicx `viewport`
    says it. Minimal: `\special{psfile=sq.eps angle=45 hsize=50 vsize=50}` (a 100 bp square): dvips draws 0..50 x
    0..50, ours the whole turned square. Synthetic; 1
  - PSFILEANGLEORDER — [binding] a `psfile=` special scales after it turns (special.pro `@setspecial`: `hsc vsc scale
    ang rotate`), its graphicx options before (`xscale=…,angle=…`, Perl's order too): `\special{psfile=sq.eps
    hscale=50 angle=90}` (a 100 bp square) is 50 x 100 bp in dvips, 100 x 50 bp ours (HTML 134 x 67 px); `hscale=-50
    vscale=50 angle=90` likely reflects about the other axis (unchecked). Synthetic; 1
  - GRAPHICXNEGREFLECT — [post] a negative graphicx factor is shown at its size but never reflected (`physical_ops`,
    `latexml_post/src/graphics.rs`, keeps only crop and turn): `\special{psfile=stripe.eps hscale=-100 hoffset=100}` and
    `\includegraphics[scale=-1]{stripe.eps}` put dvips's ink on the right (or turned 180°), ours reuse the natural render
    with the ink on the left; both factors negative is a 180° turn, one needs a raster flip. Synthetic; 1
  - GRAPHICXNEGSIZE — [post] a negative `width`/`height` is still drawn 1 px wide (the magnitude is taken for `Scale`, not
    `ScaleTo`): `\includegraphics[width=-50bp]{f.eps}` 1×1, `[height=-50bp,width=50bp]` 67×1, where dvips draws 50×50
    reflected. Synthetic; 1
  - GRAPHICXNEGSVG — [post] (suspected) the vector path still clears its sizing for a negative factor
    (`graphics.rs` `size_svg` branch): `scale=-0.5` gives an `<img>` of 108×54 but an SVG root of its natural 216×108,
    full size under a stylesheet that sizes the object `auto`; its comment's "1x1" reason is stale. Synthetic; 1
  - INCLUDEPAR — [digestion] a document `\include` ends no paragraph: latex.ltx:9592,9615,9618 `\clearpage` before
    and after the file, ours (sect11.rs `\include`) and Perl's (`Input`) none. Minimal:
    `Before words.\include{bj}After words.` with `bj.tex` "Chapter words.": pdflatex three pages; ours
    `<p>Before words.Chapter words.` (words glued). SHARED; synthetic, corpus count not taken; 1
  - CBINCLUDE — [binding] chapterbib_sty.rs:32's own `\include` reads the name as written, past the kernel's
    braced/blank-padded name handling (KNOWN_PERL_ERRORS 1151): `\usepackage{chapterbib}` + `\include{{./chap}}` →
    `Error:missing_file:{./chap}`, the chapter dropped; pdflatex prints "Chapter words.". chapterbib.sty:27-29 wraps
    the kernel's (`\cb@include`), so its preamble branch (sect11.rs) is missed too; 1
  - IFPDFELSEOPEN — [expansion] `\begin{document}` in the open `\else` of an `\ifpdf` with no `\fi` (1204.1104,
    1311.5023, 1801.03637): arXiv built them with `latex` (DVI), pdflatex skips the document, our PDF default does
    too (Fatal); Perl converts them. DG 2026-12-20: no lexical DVI switch (arXiv's mode is not knowable in advance;
    normal documents must not break) until a reliable signal of arXiv's mode exists; 3
  - DOCINPKG — [digestion] the document body inside the paper's own `.sty`/`.cls` (2509.23811, 2607.25359; pdflatex 0
    `!`): Perl's `loadTeXDefinitions` drops what the load digests (Package.pm:2382-2390) and `\end{document}`'s
    gullet flush leaves "Mouth is unexpectedly already closed" (Gullet.pm:93-102); ours the same (content.rs
    `load_tex_definitions`, gullet.rs). SHARED, HARD; 2
  - DIAGEXPIRY — [expansion] an inlined copy of Paul Taylor's `diagrams` past its expiry date `\endinput`s the main
    file (1004.2278, 1808.04366, 2003.03619, alg-geom9606013); pdflatex today ends the same way, ours and Perl too.
    Faithful; an era emulation is out of scope (DG 2026-12-20, the IFPDFELSEOPEN ruling); 1
  - LEGACY209LONG — [expansion] an unclosed `\title{`/`\author{` with a blank line inside was recovered by LaTeX
    2.09's non-`\long` macros (hep-th9311135, hep-th9305103); today's `\long` `\title` (latex.ltx:17212) makes
    pdflatex stop too ("File ended while scanning use of \title"), ours the same. Faithful; an era emulation is out of
    scope (DG 2026-12-20, the IFPDFELSEOPEN ruling); 1
  - ENGINECOND — [expansion] an author's unclosed or engine conditional skips the document under our engine choice:
    2611.36393 (`\iflatexml…\else`, no `\fi`), 2605.19748 (`\ifXeTeX`, a xelatex paper), q-bio0602019 (fails under
    modern `latex` too); pdflatex ends the same way. Faithful; an arXiv-mode emulation is out of scope (DG 2026-12-20,
    the IFPDFELSEOPEN ruling); 1
  - NOROOTSINGLES — [expansion] unrooted "no root element" Fatals: hep-ph0211222 (raw pst-text/pst-3d, conditional
    imbalance in pgfmath), 2304.03810 (`\pgfsyssoftpath@coord` undefined), 2412.03588 (`\iffalse` from a `figure` and
    `\caption*` inside `\title`); provisional; 3
  - OUPKWHEAD — [post] a `scheme="keywords"` classification shows its heading from `@scheme`, lowercase "keywords"
    (LaTeXML-structure-xhtml.xsl:238-240), and its XML `name` is the generic "Classification: " (author_macros.rs:710),
    where the oup class prints "Keywords" (bare `\keywords` and `[Keywords]` alike; Perl the same);
    `class-bindings/oup_keywords_heading_option.tex`; 1
  - AUTHGDEFGLOBALS — [frontmatter] the hand-off reads the raw `\@author` apart from where the title page sets it, so
    the value's `\gdef`, `\global\…true` and `\stepcounter` are lost: `\gdef\@author{… \gdef\gflag{GSET}\stepcounter{mc}
    \global\myflagtrue}` prints "After: GSET, LOUT, 1, T" in pdflatex, "GOUT, LOUT, 0, F" here (the kernel `\author` on
    main "GSET, LOUT, 0, T": `\stepcounter` lost on both); `\f@size` read inside is 10, pdflatex's `\large` 12. Synthetic
    (review p4/sent.tex); 1
  - AUTHKERNPLUS — [frontmatter] the hand-off's gap reader (`horizontal_gap_end`, `glue_end`) reads `plus`/`minus`
    after `\kern` as glue, where TeX reads only a dimen (tex.web §1061):
    `\end{tabular}\kern 2pt plus 1pt\begin{tabular}` prints "plus 1pt" between the tabulars in pdflatex; here the
    `\and` lands after "plus 1pt" and the emitter writes one whole-block creator (both tabulars and "plus 1pt") with
    `Warning:unexpected:frontmatter` "can't cut an author block". Contrived, no witness; 1
  - AUTHSTARMARK — [frontmatter] author names marked with a leading `*` (`*Ann Able`) are read as affiliations; the
    kernel `\author` on main the same. 2307.12576; 1
  - AUTHPLACEHOLDERMAIL — [frontmatter] a placeholder address `\{firstname\}.\{lastname\}@ugent.be` becomes the e-mail
    `lastname@ugent.be` and a note "firstname". 2306.02344; 1
  - AUTHINITIALSMAIL — [frontmatter] an initials address (`s.e.dixon@qmul.ac.uk`) is not matched to its author (Simon
    Dixon) and stays on a nameless creator. 1604.08516; 1
  - CCCSELFEMAIL — [frontmatter] a class whose title-page macro defines its contact command itself before it prints a
    rerouted setter's store (`\def\maketitle{\def\saved@title{\def\email####1{\unskip\\E-mail: {####1}}…\the\@afflist}}`)
    is read by the title page's own e-mail reading (`own_email_properties`): `\affiliation{Univ A, Town\email{ann@a.org}}`
    gives affiliation "Univ A" and e-mail "Townann@a.org" (pdflatex: "Univ A, Town", "E-mail: ann@a.org"), 0 errors.
    Catalog repro `sectioning-frontmatter/contact_store_printer_defines_the_command.tex` (RED); no paper known; 1
  - KERNELANDCORP — [frontmatter] the kernel's author-list reader cuts an organisation or a firm at " and ": article
    `\author{The Climate and Energy Group}` gives creator "The Climate" + collaboration "Energy Group",
    `\author{Smith and Sons Ltd.}` creator "Smith" + affiliation "Sons Ltd."; pdflatex prints each as one line, 0 errors.
    acmart's `\author` gates "and" on the name reading (OD 1509); the kernel reader does not. Synthetic; 1
  - REPLAYDEFEARLY — [frontmatter] a locked class `\author` whose body defines a macro is replayed where `\author` is
    first set, so the definition exists before the document calls `\author`: class `\renewcommand\author[1]{\gdef
    \@author{#1}\let\@metaauthor\@author\def\authsent{S}}`, body `A:[\ifdefined\authsent D\else U\fi] \author{Ann Able}`
    prints "A:[D]"; pdflatex "A:[U]". Synthetic; 1
  - REPLAYSIZE — [frontmatter] the same replay's size switch does not reach the text after the call: a class `\author`
    body ending in `\small`, then `\author{Ann Able}[\f@size]` prints "[10]"; pdflatex "[9]". Synthetic; 1
  - REPLAYCSNEWIF — [frontmatter] a locked class `\author` body that makes its switch through `\csname`
    (`\expandafter\newif\csname ifsnap@x\endcsname\snap@xtrue`) is not replayed: a later `[\ifsnap@x X\else Y\fi]`
    gives Error:undefined:\ifsnap@x and "[Y]"; pdflatex 0 errors, "[X]". The literal `\newif\ifsnap@x` form is
    replayed (REGTAILFM). Synthetic; 1
  - REPLAYREPEAT — [frontmatter] two calls of a locked class `\author` that sets `\let\@metaauthor\@author`
    (`\author{Ann Able}\author{Bob Baker}`): ours 2 creators and `\@metaauthor` "Ann Able"; pdflatex prints only "Bob
    Baker" and `\@metaauthor` "Bob Baker", 0 errors both. Synthetic; 1
  - ACMARTAMPNAMES — [frontmatter] acmart `\author{Ann Able \& Bob Baker}` stays one creator with
    Error:frontmatter:merged_creators; pdflatex "Ann Able & Bob Baker", 0 errors. Option: `\&` between two names parts
    them as "and" does (OD 1509). Synthetic; 1
  - STOREPRINTERUNCALLED — [frontmatter] a contact store's printer that no class macro calls is taken as the
    document's call, called or not: cccconf-like class whose `\keywords` defines `\email` before `\saved@title`, plus
    an unused `\def\shorttitle{\saved@title}` → `\affiliation{Univ A, Town\email{ann@a.org}}` gives
    Error:undefined:\email; pdflatex 0 errors ("E-mail: ann@a.org"). Fail-safe (main the same); a fix needs the
    document's calls of the class's macros. Same shape: an ungrouped definition one printer makes stays in force for
    a later printer the document calls (`\keywords` then `\printaffs`): ours 1 Error, pdflatex 0. Synthetic; 1
  - STOREPRINTERGROUPS — [frontmatter] the store-printer search (`scoped_definition_of`, `store_printer_definition`)
    takes only brace groups as groups and checks scope once per macro: `\def\keywords#1{\begingroup\def\email##1{…}%
    \endgroup\saved@title …}` (or `\bgroup`…`\egroup`), and `\def\keywords#1{{\def\email##1{…}\the\@afflist}\printaff
    …}` with `\def\printaff{\the\@afflist}`, give 0 Errors and an "E-mail:" contact where pdflatex and main give
    `! Undefined control sequence` (1 Error). Fix: count `\begingroup`/`\endgroup` and `\bgroup`/`\egroup` by meaning;
    check every call site of a printer. Synthetic; 1
  - STOREPRINTERLET — [frontmatter] a printer that defines the command by `\let` (`{\global\let\email\kwemail}`) or
    under `\globaldefs=1` is not seen as defining it: ours 1 Error, pdflatex 0 (`is_definer` has no `\let`). Synthetic; 1
  - STOREPRINTERCOND — [frontmatter] a definition inside a true `\if` branch of a printer counts as absent (fail-safe by
    design): ours 1 Error, pdflatex 0. Synthetic; 1
  - A06MACRONAME — [frontmatter] acmart `\newcommand\bob{Bob Baker}\author{Ann Able and \bob}`: one creator and
    `Error:frontmatter:merged_creators` (main the same), pdflatex two names; the "and" gate reads the raw argument, so a
    macro name is not counted. Synthetic; 1
  - UMATHSYMALIAS — [binding] under unicode-math `\renewcommand{\mathbb}{\symbb}` (or `\mathfrak`/`\symfrak`), then
    `$\mathbb{R}$`, is Fatal:Timeout:Recursion where xelatex is clean: unicode_math_sty.rs:183-198 makes `\symbb` the
    `\mathbb` it reads, which now reads `\symbb`. Fix shape: `\sym…` its own constructor, as `\symbfit` is; synthetic
  - SYMBFITGREEK — [binding] `\symbfit{\Gamma}`, `\symbfit{\partial}`, `\symbfit{\nabla}` are bold upright, xelatex
    bold italic; `\symbfit{2}` and `\symbfit{\symup{d}}` are bold where xelatex sets them upright and plain (MAIN1417
    the same); synthetic
  - THESUBRENEWUNDEF — [kernel] `\renewcommand{\thesubequation}{X}` is pdflatex's "\thesubequation undefined" Error
    (latex.ltx has none), ours and Perl 0: the kernel's stub (sect07.rs, KNOWN_PERL_ERRORS 1511) counts as defined;
    synthetic
  - PDFSTRREFCITE — [binding] in a PDF string (`\pdfstringdef`, `pdftitle=`), `cite \cite{k}` is "cite [cite][k]" and
    `\ref{a}` is "a", where hyperref gives "cite k" and the label's number or "??" (`\HyPsd@ref`, hyperref.sty:519,
    :1202-1217; `\cite`'s `\@ifnextchar` dropped); synthetic
  - IEEESUBOUTSIDE — [binding] `\IEEEyessubnumber` in an `equation` or `eqnarray` (outside IEEEeqnarray) tags "(1a)",
    or the document's `\thesubequation` when it defines one, where pdflatex prints "(1)" (IEEEtrantools.sty:1410 `\@IEEEyessubnumber`
    "alter counters and label only inside an IEEEeqnarray"); ieeetrantools_sty.rs's branch "elsewhere, as Perl's
    binding"; synthetic
  - IEEETHESUBINROW — [binding] a document's `\thesubequation` read inside an IEEEeqnarray row prints the IEEE
    sub-number: `\newcommand{\thesubequation}{SUB}`, then `c &=& d \IEEEyessubnumber \mbox{[\thesubequation]}` is
    "[1a]", pdflatex "[SUB]" (ieeetrantools_sty.rs defines `\thesubequation` as `\theIEEEsubequation` for the
    environment, as the kernel's tags format through `\the<ctr>`). Fix shape: the IEEE formatter only where the binding
    steps and the kernel's `after_equation` tags a sub-number (a numbering key naming the formatter); synthetic
  - CLEVIEEESUB — [binding] raw cleveref's IEEEtrantools patch (cleveref.sty:3064-3099) meets the IEEEeqnarray binding:
    `\if@IEEEeqnarrayISinner` undefined (1 Error), the `\IEEEyessubnumber` override's `\fi` unexpected (4 Errors) and
    every `\ref`/`\cref` to a row empty, pdflatex "R[1][1a][1b][2a][2b] C[eq. (1)] [eq. (2)]"; LOOP423REST's
    `\c@IEEEsubequation` turns the patch to its `\ifnum\c@IEEEsubequation>0` branch (MAIN1417 the
    `\if@IEEEissubequation` one); 1907.09881, 2003.10007, 2306.15499 unchanged. Fix shape: the binding defines
    `\if@IEEEeqnarrayISinner` and the cleveref hooks it patches; synthetic
  - PDFSTRSPACES — [binding] a PDF string's spaces are collapsed and trimmed (`a\quad\quad b` "a b", `a\quad` "a"),
    where hyperref keeps "a  b" and "a " (`\pdfstringdef`; typeset, the same in HTML); synthetic
  - PERLONLYSTUBS — [kernel] other names Perl's kernel predefines that latex.ltx lacks (as `\thesubequation`, now a
    `DefinitionOrigin::Stub`) refuse a document's `\newcommand` the same way; a survey of latex_constructs.pool.ltxml
    against latex.ltx would list the candidates for the Stub origin (DG's call)
  - PDFSTRSKIPCTX — [binding] the argument of `\kern`/`\hskip`/`\penalty` in a PDF string is read after hyperref's group
    has closed (hyperref_sty.rs pdf_string_skip; hyperref.sty:1416-1437 reads it inside), so a `\protected` macro right
    after it expands with the document's meaning: `\protected\def\qux{\textbf{QUX}}` `\pdfstringdef\x{a\kern2pt\qux d}`
    adds a Warning (an open `\ifmmode`); text = pdflatex's "aQUXd". Fix shape: filter inside `\lx@pdfstringdef`'s group;
    synthetic
  - PDFSTRGLYPHOT1 — [binding] a typeset `\pdfstringdef` of `\{ \} \_` in OT1 prints "– ˝ ˙" (base "{ } _"; T1 right),
    and `\textbackslash`/`\textasciitilde` are dropped: `\pdfstringdef\x{a\textbackslash b\textasciitilde
    c\{d\}e\_f}[\x]` gives "[abc–d˝e˙f]", base "[a\b~c{d}e_f]"; the metadata half predates the batch (pdftitle
    "abc{d}e_f", pdflatex "a\b~c{d}e_f"). Fix shape: PDF_GLYPHS gains textbackslash → `\134` and textasciitilde → `~`;
    token mode keeps the special-glyph control sequences as tokens; 0 of 192 `\pdfstringdef`/accsupp papers reach it
  - KWPROTECTED — [kernel] a keyword scan does not expand a `\protected` macro, which TeX's scan_keyword does
    (get_x_token): `\protected\def\qux{plus 2pt}\skip0=1em \qux\relax S[\the\skip0]` gives "plus 2ptS[10.00002pt]",
    pdflatex "S[10.00002pt plus 2.0pt]"; in a PDF string `a\hskip 1em \qux d` loses "QUX"; synthetic
  - PDFSTRUNICHAR — [binding] `\unichar` is undefined in a PDF string (an Error), pdflatex prints its character;
    synthetic
  - SIZERCENSUS — [kernel] a heuristic census of Perl `sizer =>` lines finds 77 definitions with no Rust sizer (pgfsys
    ones are false positives); follow-ups named: `\textsuperscript`, `\lx@text@overline`, `\emph`, `\fcolorbox`,
    `\includegraphics`. XYSIZERS ported the fracSizer users, `\mathclap`'s
    family and `\hyperref`/`\hyperlink`; 0
  - BINOMWIDTH — [math] `\binom` (a `DefMath` over `\left(…\lx@generalized@over…\right)`, amsmath.sty.ltxml:1022)
    measures as that shape: `$\binom{abcdef}{b}$` 38.41357pt (main 51.31157pt), as pdflatex's
    `$\left({abcdef\atop b}\right)$`; amsmath's `\genfrac` gives TeX 33.23584pt, Perl 31.84692pt; 0
  - CFRACWIDTH — [math] `\cfrac` has no sizer: `$\cfrac{1}{1+\cfrac{1}{2}}$` at `\nulldelimiterspace=3pt` measures
    24.3056pt (main alike), TeX 28.22217pt; Perl not checked; 1
  - MATHMAKEBOX — [binding] `$\mathmakebox[1cm]{x}$` measures 5.72pt, Perl 23.82pt, TeX 28.45pt (Rust-only); 0
  - SPLITFRACHBOX — [binding] `\setbox0\hbox{$\splitfrac{abc}{d}$}` gives 3 Errors (Perl alike), pdflatex 0; 0
  - SUMCLAPSIZE — [math] `\hbox{$\displaystyle\sum_{\mathclap{1\le i\le n}} x$}` 17.94pt wide, 16.10pt deep (Perl
    18.44/10.00pt, TeX 21.83/14.26pt; predates XYSIZERS); 0
  - FRACNULLREG — [math] a fraction reads `\nulldelimiterspace` when its size is asked, after its formula's group:
    `$\nulldelimiterspace=0pt \frac{abcdef}{b}$` 26.46912pt, TeX 24.06912pt (a value set before the formula is read); 0
  - ACCENTWIDTH — [math] a math accent measures as its accent glyph, not its base: `$\dot{x}$` 2.78pt, `$\hat{xx}$`
    5.56pt, `$\vec{b}$` 6.54pt (main alike; TeX 5.72, 11.43, 4.29pt, §738 keeps the nucleus's width); with XYSIZERS'
    spacing between all atoms `$a+\hat{b}$` reads 23.06pt (main 20.84pt, TeX 21.80pt); so tikz-cd's arrows strike
    through `\overline` labels (LaTeXML issue 2853); 2
  - ARROWGLYPH — [kernel] a math `→` (`\rightarrow`, the x-arrows' arrow) measures 5pt, the width the `cmm` standard
    metric gives U+2192 (cmmi's `\vec` accent slot), where TeX sets cmsy's 10pt arrow: `$\rightarrow$` 5.0pt (main
    alike); with XYSIZERS' spacing (no thick space beside the lone arrow) an `\xymatrix` cell `\xrightarrow{}` reads
    11.00pt (MAIN1387 13.78pt, TeX 16.00pt), guard `perfect_kernel_batchxystacksizer`; 0
  - PXFONTSMETRICS — [kernel] math is measured with the Computer Modern metrics whatever the math fonts: 1410.3236
    (pxfonts) raises 2 more "Dimension too large" in `\xymatrix` (l.1396, l.1778) after XYSIZERS; a minimal repro gives
    pdflatex with CM 4 `!`, ours 4 (main 2), pdflatex with the paper's pxfonts 0; 1
  - MATHCLASSROLE — [math] an atom's class comes from Perl's role table (Font.pm:860), not TeX's math class: `$P(A|B)$`
    38.40pt (TeX 33.95pt, `|` an Ord), `$a/b$` 19.02pt (TeX 14.58pt), `$\neg a$` 13.62pt (TeX 11.95pt), `$\forall x\in
    A$` 32.66pt (TeX 30.99pt), `$a\not= b$` 30.41pt (TeX 22.91pt); a `\mathbin{\#}` 17.91pt (TeX 22.36pt),
    `\mathrel{\#}` 17.91pt (TeX 23.47pt), `\mathinner{b}` 13.91pt (TeX 17.24pt) and `\bigm|` 12.91pt (TeX 18.47pt) carry
    no class at all (main alike); 0
  - TEXTSUMLIMITS — [math] a large operator is centred on the axis (§749), but its scripts' shifts and the display
    style's larger glyph are not TeX's: `$\sum_{i=1}^n x_i$` 7.50/2.50pt high/deep (TeX 8.04/3.00pt),
    `$\displaystyle\sum$` 10.56pt wide (TeX 14.44pt), `$\displaystyle\sum_{i=1}^n x_i$` 7.13pt deep (TeX 12.80pt;
    main 14.63pt); 0
  - SUBITALIC — [math] a math character's italic correction (§752, §755-756): `$v_{1}:$` 15.25pt (TeX 14.89pt), the
    correction beside a subscript alone; `$\psi$` 6.51pt (TeX 6.87pt), so `$\left\langle\psi\middle|-H\middle|\phi
    \right\rangle$` reads 42.71pt (TeX 43.07pt); `$c(f)$` 18.86pt (TeX 18.08pt); main alike for the last three; 0
  - DOCPTSIZE — [kernel] under `\documentclass[12pt]` boxes are measured at 10pt: `\hbox{abc}` 15.28pt (TeX 17.95pt),
    `$a-b$` 21.80pt (TeX 25.83pt); a drawing's frame is then smaller than its text: 2507.21077's first box (the last line 33 px
    below the frame), hep-ph0308188 Fig. 1 (revtex4 floats are 9pt on 10.5pt, ours 10pt on 12pt: a parbox 116.9pt high, TeX 81.5pt); 0
  - SQRTWIDTH — [math] a radical's sign is not measured: `$\sqrt{x}$` 5.72pt (TeX 14.05pt, main alike); 0
  - DELIMSCAN — [binding] the primitive generalized fractions (`\atopwithdelims`, `\overwithdelims`,
    `\abovewithdelims`) take their delimiters as macro arguments, not by tex.web §1160's scan:
    `{a\atopwithdelims\relax.. b}` warns "Missing delimiter" (TeX silent; width right),
    `{a\atopwithdelims\delimiter0 . b}` gives 3 Warnings and 40.87pt (TeX 30.07pt); 0
  - MUSTYLEQUAD — [kernel] a raw `\mskip`/`\mkern` stores its mu glue and is converted at measure time in the
    measuring font (`mu_to_pt_value`, store.rs: em/18 of the text font), not in its own style's math unit (§716):
    `$\scriptstyle a\mskip18mu b$` 17.85406pt (TeX 16.04874pt), `$\scriptscriptstyle …$` 17.03857pt (TeX 14.39993pt);
    Perl alike (MuGlue spValue at measure time); `\mspace` is TeX's (OD 1512); also `$\scriptstyle a\nonscript\mskip18mu
    b$` 17.85pt (TeX 7.85pt), `\Large $a\mskip18mu b$` 23.79pt (TeX 27.80pt; `\mspace` there exact); 0
  - MSPACETEXT — [binding] text-mode `a\mspace{6mu}b here.`: TeX "Missing $ inserted" (2 !), ours 0 Errors and "b here."
    marked as math (`ltx_markedasmath`), Perl a malformed-`XMHint` Error; synthetic; 0
  - LINEPAGETEXTHEIGHT — [figure model] batch 2b leaves `\textheight` out of the declared page (FIGURE_MODEL.md rule
    16): a `height=0.3\textheight` panel and a sideways float's line still state nothing. Needs an additive declarer
    beside `declare_panel_page` and `evaluate_stated_length` reading a page height; 0
  - LINEPAGER6 — [figure model] R6 (`PANEL_WIDTH_DELTA`, `panel_width_delta`) is not retired by 2b: the page rule reads
    widths at TeX's registers, so the delta is now needed only off TeX's page. Retire it once 3b's fold lands; 0
  - LINEPAGEEM — [figure model] on a 9pt, 11pt or 12pt class an absolute width, a natural size and an `{adjustwidth}`
    line state nothing (the engine's `\normalsize` is 10pt, so an em-based width is not TeX's). Minimal:
    `\documentclass[12pt]{article}` + a `width=5cm` figure:
    withheld and counted (page_matrix row `article_12pt`). Fix: the class's body size in the gullet (the em of the
    class's `\normalsize`); 0
  - LINEPAGECLASSSIZE — [figure model] acmart, REVTeX, elsarticle, mnras and llncs state their body size for the column
    alone (`declare_panel_body_size`), so an absolute width in their floats still states nothing. Each binding to
    declare its `\normalsize` (`declare_class_normal_size`), which also moves the em of its pictures; 0
  - LINEPAGECOPY — [figure model] a class the paper ships its own copy of states no page unless the copy is
    byte-identical to the tree's (`binding_class_is_papers_copy`, the file the `\documentclass` argument names:
    `cls/mnras` too): 2107.09731's mnras.cls of 2015 is 504/240pt where TL's is 508/244pt. A copy that differs only in
    comments or dates still withholds; reading the copy's own `\textwidth`/`\columnsep` would state it; 0
  - ADJBOXEXPORT — [figure model] adjustbox's `export` keys on `\includegraphics` (`max width`, `min width`, …) are not
    applied by the image sizer (`graphicx_options_sized`): such a graphic is unmeasured and its float states nothing
    (pdflatex `width=\linewidth,max width=5cm` 0.412 of the line; repro `float_line_not_with_an_unapplied_graphic_key`).
    Applying the keys in `parse_graphicx_options` would state them; 0
  - ELS2CGEOM — [binding] elsarticle's two-column layouts now issue the class's own `\geometry{paperwidth=210mm,…}`
    (elsarticle.cls:1282-1296), so a document's `\geometry{margin=1in}` recomputes from A4 (pdflatex 452.968/217.484pt;
    repro `float_line_of_a_class_geometry_recomputed`). The binding's other keys (`headheight`, `footnotesep`) are
    ignored; page_matrix rows `els_geom`, `els5p_geomcmd`; 0
  - MNRASGEOM — [binding] mnras.cls loads geometry (mnras.cls:117 `\usepackage[a4paper]{geometry}`), the binding does not:
    it defines `\geometry`, `\newgeometry`, `\restoregeometry`, `\savegeometry`, `\loadgeometry` as marks of an unknown
    page (`\lx@page@unknown`), so `\documentclass{mnras}\geometry{margin=1in}` and a body `\newgeometry{margin=1in}` are
    clean as in pdflatex but state no line (TeX 452.968pt in two of 216.484pt, `figure*` 2.092). A page package's page
    after a declared page whose paper no binding stated is withheld (`declare_panel_paper`). Loading geometry with
    `a4paper` and mnras's paper would state them; page_matrix rows `mnras_geom`, `mnras_geomcmd`, `mnras_body_newgeom`;
    repro `float_line_after_an_mnras_newgeometry`; 0
  - LINEPAGEAASTEX2COL — [binding] aastex701 `[twocolumn]` is one column until the first `\section` in TeX
    (aastex701.cls `\twocolumngrid` at the section), two after; the binding marks the whole page unknown. A float's
    line before and after the switch needs the class's switch point; 0
  - LINEPAGEGEOMKEYS — [binding] geometry keys the binding does not compute (`total`, `body`, `text`, `hscale`,
    `hdivide`, `centering`, `includemp`, `layout*`), a width from the default ratio, `twocolumn`/`onecolumn` that turn
    the class's columns, `\restoregeometry`/`\loadgeometry` mark the page unknown (geometry_sty.rs). Computing them
    as geometry.sty does would state those pages. `\newgeometry` resets the earlier keys (geometry.sty:1130-1133) and
    marks a width left to the ratio or columns other than geometry's load's (:114); 0
  - GEOMNEWLEFTRATIO — [binding] a width geometry leaves to its ratio (`\Gm@detall`, geometry.sty:248-312) is not
    computed: `[textwidth=5in]{geometry}` + `\newgeometry{left=1in}` is 449.88pt in TeX (`hscale` 0.7 places the right
    margin), the binding keeps 361.35pt; in two columns the page is withheld (repro
    `float_line_after_a_newgeometry_without_a_width`), in one an SVG picture is 361.35pt wide. Computing the
    ratio cases would state them; 0
  - ERRRULENARROW — [figure model] any preamble Error withholds the page (`note_preamble_errors`), one about no page
    too: a LaTeX 2.09 document's `\usepackage` (latex209.def's Error, pdflatex's too) states no line where pdflatex's page
    is the class's (`perfect_kernel_batch64x`). Narrowing the rule to Errors a page command raised would state those; 0
  - NORMSIZEEXT — [figure model] `panelcolumn` is withheld where the document extended `\normalsize`
    (`\g@addto@macro\normalsize{\setlength\abovedisplayskip{3pt}}`, a common display-skip idiom) or `\let` it, or a
    package redefined it (scrextend's `fontsize=12pt`: page_matrix `art_scrextend12`, 28.75em in TeX), even where the
    size is known (`freeze_root_em_points` knows only the binding's own `\normalsize` and one renewed
    as `\fontsize{..}{..}\selectfont` alone; measured: the display-skip idiom,
    `\@setfontsize\normalsize\@ixpt\@xipt` and `\fontsize\@ixpt{11}\selectfont` withhold TeX's 22.95/25.5em). Reading
    the size the extension leaves would state them; 0
  - LINEPAGESAVETREES — [binding] savetrees `[tight margins]` withholds: the contrib binding never loads geometry
    (savetrees.sty:185-192 `lmargin=\st@margin@width`), so ours keeps the class's 345pt where pdflatex has 528.94pt.
    Loading geometry with savetrees' margins would state it; 0
  - LINEPAGEQUANT — [binding] quantumarticle errs under pdflatex on TL 2025 (the begindocument hook rule, TXWDQUANT),
    so it has no oracle and its page is withheld with the other no-oracle classes (aa, iopart, mn2e, ieeeconf,
    svjour3, aastex631, revtex 3, REVTeX's `galley`); each needs a TL pdflatex run to be stated; 0
  - LINEPAGELISTS — [figure model] a list's moved line is tracked only for changepage's `{adjustwidth}`
    (`list_sets_the_panel_line`); KOMA's `{addmargin}`, a raw `\list` and an itemize in a float leave it untracked
    and the float states nothing. Calling `list_sets_the_panel_line` from `\lx@list@margins` would state them; 0
  - LINEPAGEPAPER — [binding] a page package's page after a declared page is stated only where the class binding
    states its paper (`declare_panel_paper`: the standard classes, extsizes, IEEEtran, acmart, elsarticle); REVTeX,
    amsart, aa, mnras and the rest do not, so `\usepackage[margin=1in]{geometry}` under them withholds (page_matrix
    `rtx_geom` F2: pdflatex 2.080). Each binding to set `\paperwidth`/`\paperheight` from its paper options and declare
    it; 0
  - GEOMNEWVRATIO — [binding] a height geometry leaves to its ratio (`\Gm@detall`, geometry.sty:248-312) is not
    computed: `[margin=1in]{geometry}` + `\newgeometry{left=1in,right=1in}` is 556.48pt in TeX, the binding keeps
    650.43pt; a lone `top=2in` computes from the preamble's bottom margin (578.16pt, TeX 555.03pt), so `\newgeometry`
    keeps geometry's vertical flags where geometry.sty resets them. Computing the vertical ratio would state both; 0
  - GEOMNEWCOLS — [binding] a `\newgeometry` that changes the columns withholds the page but leaves the class's
    two columns in the registers: elsarticle `[5p]` + `\newgeometry{margin=1in}` has `\linewidth` 217.48pt where TeX
    has one column of 452.97pt; revtex4-1/4-2 `[twocolumn]` with geometry is one column in TeX (505.89pt), two in
    ours (243.94pt). Restoring geometry's load-time column flag as `\Gm@restore@org` does would state them; 1
  - EPSFNOEXT — [binding] `\epsfbox{t}` (no extension) finds `t.eps` and its box, where epsf.tex's `\openin` finds no
    file ("Could not open file", 1 `!`) and takes 72 72 540 720 (the hook's `#1` 468bp); TeX errs, so not chased; 1
  - EPSFSHIPPEDHOOK — [binding] a paper's own epsf.tex whose default hook is edited (`\def\epsfsize#1#2{0.5#1}` at its
    end) is answered by the binding with TL's default, so the scale is lost. Repro: that copy beside `\input epsf.tex
    \epsfbox{t.eps} \bye` (t.eps `%%BoundingBox: 0 0 100 50`): no width, pdftex 50.18692pt; minimal, no witness; 1
  - EPSFIGBBUNITS — [binding] epsfig's `\epsfbox[0 0 2in 1in]{t.eps}` (graphics.sty reads a box corner with a unit):
    `parse_bbox` takes numbers only, so the hook gets the file's own 100.375pt x 50.1875pt, latex 144.54pt x 72.27pt; 1
  - PGFBASETEXT — [binding] `hex(255)`, `Hex`, `bin`, `oct` give the decimal number (pgf `ff`, `FF`, `101`; arithmetic on
    the text then errs), Perl not checked; 0
  - PGFLITERAL — [binding] a literal alone in parens or a numeric `?:` branch loses its written form: `(2.50)` 2.5,
    `1>0?7.50:5` 7.5, `.5` 0.5, `fid(1.50)` 1.5 (pgf 2.50, 7.50, .5, 1.50); beside a string branch it is kept; 0
  - PGFHUGEWIDTH — [binding] `width("\Huge x")` 15.72784 (pdflatex 12.06033; main alike), not root-caused; 0
  - PGFREGRESULT — [binding] a function whose result is a register name, `\def\pgfmathresult{\TL}`: `reg(2)*2` 0.0 and 1
    Error (pgf 4.0); 0
  - PGFFNUM — [binding] `fnum()` and `fnum()+1`, a function without arguments called with parens, give 3 with no Error (pgf
    empty, and 1.0 with 1 error); 0
  - PGFROBUSTOP — [binding] a robust macro as an operand, `\rob+1`, is read as 0 with a Warning and no Error (pgf errs); 0
  - PGFLEFTLIST — [binding] a function without arguments that sets no result, after two or more list items or in an array:
    `max(1,2,f)` 2.0 with no Error (pgf errs), `{4,f}[1]` the previous formula's result (pgf 4); 0
  - PGFBACKSLASHCHAR — [binding] a string's characters made ordinary by `\string` or `\@backslashchar` are read as TeX's own:
    `{"a\bs","b"}[1]` with `\edef\bs{\@backslashchar}` never closes (`a,̈`, 1 Error; pgf `b`), `"1\string~2"` is a tie,
    `"1\string_2"` errs in text, `\@percentchar` drops the rest of a string with a letter or a tie; 0
  - PGFSHORTHAND — [binding] a babel shorthand in a string prints as a plain character: French `"1:2"` has no space before
    the `:` (pgf has), Turkish `"1!"` no thin space (main had it, and erred on Turkish `"red!50"` as a colour); 0
  - JHEPHREF — [binding] JHEP's `\href` text is read `Semiverbatim` (jhep_cls.rs, Perl JHEP.cls.ltxml:128): its math is
    raw characters, its macros' `\def`s unrun, as PoS's were (KNOWN_PERL_ERRORS #1519). JHEP3.cls v3.1.4:272 (v2.0.3 :247)
    typesets it, `\newcommand{\href}[2]{…\bgroup\let~\H@tilde…{#2}…\egroup…}`, PoS.cls:259's body. Held back:
    `cluster_jhep_href_semiverbatim` pins the `^` of `\am\mgr M^2S` (2602.22473) as text; pdflatex gives "Missing {
    inserted" there. Fix: `pos_cls.rs`'s `\href` moved to jhep_cls.rs, the fixture updated; 2
  - BYELATEX — [kernel] `\bye` ends a LaTeX document (Perl alike: the plain pool sits under LaTeX.pool), where latex.ltx
    leaves it undefined: `\documentclass{article}\begin{document}A \bye B\end{document}` gives "A", 0 errors; pdflatex
    1 `!` and "AB". A document's own `\newcommand{\bye}` works (KNOWN_PERL_ERRORS #1521). Synthetic; 1
  - FATALEMPTYXML — [kernel] a Fatal at a token limit writes an XML file holding only the `<?xml …?>` line; the text before
    the loop is lost (repro `expansion-primitives/edef_body_expanding_without_end_is_a_fatal`; the same at `PushbackLimit`).
    It is R35.A's rule (a resource Fatal keeps nothing), so the open point is writing the empty file at all; 1
  - LLNCSURLBABEL — [binding] llncs `\textbf{\url{http://a.b/c?d}}` (or `\texttt`) under French babel: the shorthands were
    made active by the outer argument, so the `href` is `http ://a.b/c ?d` (Rust-only; Perl links to `http://a.b/c?d`; a bare
    `\url` is right). Fix: the characters of a URL that sets characters alone become plain in the `href`. Synthetic; 1
  - FMCHECKURLCMD — [frontmatter] llncs `\institute{Uni Y \url{\emph{http://a.b/in}}}` warns that the word "emph" is missing
    from the frontmatter: the check reads the argument's command name as text. The placed text is complete. Synthetic; 1
  - LLNCSURLSPECIALS — [binding] llncs `\url{\emph{x} and $x^2$}` prints "$x^2$" and `\url{\begin{tabular}{ll}a & b…}` one
    cell "a & b" (Perl alike; KNOWN_PERL_ERRORS #1520): the argument is read as characters before it is known to be no
    link. pdflatex typesets the formula and two cells. Synthetic; 1
  - TABTITLE — [post] a document without a `<title>` (a cover page set by hand, its title among other lines) takes its first
    heading or caption for the browser tab: "References", "1Introduction" (the navigation's title, `crossref.rs`; Perl
    gives "References" too; hep-th9309126, 1402.2554); 1
  - COVERTITLEPAGE — [kernel] a hand-set title followed by `{titlepage}` puts the abstract above the whole cover
    (pdflatex: below it); before this change too; 1
  - ARRAYCRCR — [alignment] `\lx@alignment@newline` ignores a redefined `\cr` (since the fix for 2605.23849); Rust-only; 1
  - SEPDROP — [frontmatter] `|` or `$\cdot$` between author names vanishes (2401.17245); Rust-only; 1
  - CHARDEFNAMEENC — [fonts] a `\chardef` named `<encoding>\<cs>` prints that font map's glyph; no paper; 1
  - EMPTYSLOTBODY — [fonts] an empty slot of a mapped encoding falls through to the body font; 1
  - PDFROTATEBOX — [graphics] a PDF with `/Rotate 90` is measured unrotated (1402.2554); 1
  - CLIPBOXWD — [binding] about 20 of 35,942 sampled papers; plan: a trimclip binding with `\@cliptoboxdim` a no-op; 1
  - NODEPARHEAD — [picture] `\paragraph` in a TikZ node is a block, run-in in TeX (2012.05628); 1
  - GEOMREGS — [layout] our geometry binding does not write `\oddsidemargin`; 1
  - PDFTEXTENC — [binding] `\hypersetup{pdfauthor={Szcz\textpolhook{e}sniak},pdftitle={A \textesh}}` with tipa records
    the creator `SzczT312esniak` and drops the ʃ (pdflatex, 0 `!`: `Szczesniak`, "A ʃ"): `\lx@pdfstringdef` (hyperref_sty.rs)
    expands `\UseTextAccent{T3}` where hyperref reads the text in PU (hyperref.sty:386-560). The same before the batch; 2
  - DECLTEXTCMDCS — [kernel] `\expandafter\DeclareTextCommand\csname cmd1\endcsname{T1}{Q}` prints nothing, silently
    (pdflatex: Q): the encoding's own command is built from a name re-read as text. Before the batch too; no paper seen.
  - BLXNODATE — [binding] a biblatex author-year citation of an entry without a date prints an empty date,
    "(Foundation, )" and "Foundation " for `\parencite{f}` and `\textcite{f}`, where pdflatex prints "(Foundation n.d.)" and
    "Foundation (n.d.)" (authoryear.cbx, `nodate`); apacite's `.bib` route the same (`\bibnodate`); 1
  - NATNOTEONCE — [post] a textual natbib citation of several dated entries prints its postnote for each,
    `\citet[p.~2]{y,x}` "Smith [2001, p. 2]; Jones [1999, p. 2]", where natbib.sty prints it once, after the last; Perl
    does the same; 1
  - CITEWHOLE — [binding] aclap, fullname and kluwer print each entry of a citation whole, "(Smith, 2001; Smith, 2002)"
    (aclap.sty:146-158, kluwer.cls:2127); ours merges the dated entries of one author, "(Smith, 2001; 2002)"; 1
  - EMPTYDATEPARENS — [post] a textual citation that keeps the date's place prints no empty brackets, "Foundation" for "Foundation ()"
    (aclap, fullname, theapa, kluwer, nmbib's `\citeall`, abntex2cite; Perl's empty-bracket test, CrossRef.pm:594-603); 1
  - APANATBIB — [binding] `[natbibapa]{apacite}` prints "(Foundation, )" for `\citep` of a label without a year,
    `\bibitem[Foundation()]{f}`; pdflatex prints "(Foundation)", the commands there being natbib's own; 1
  - ACROCAPITAL — [binding] acronym's capital forms (`\Ac`, `\Acf`, `\Acp`, …) are let to the lower-case ones and lose the
    capital: `\Acp{CNN}` "conv nets (CNNs)", pdflatex "Conv nets (CNNs)" (acronym.sty:452, :598; KNOWN_PERL_ERRORS #490;
    2609.00863); needs a `show` that capitalizes in post; 2
  - ACROPENALTY — [binding] the optional line-break penalty of `\ac`, `\acf`, `\acp`, `\acfp`, `\acfi` is read as the key:
    `\ac[3]{CNN}` prints "[ ([)3]CNN", pdflatex "conv net (CNN)" (acronym.sty:600); 1
  - ACROFORMS — [binding] smaller acronym leftovers: the full form's leading space, "( federal bureau (FBI))" (`\@acf`);
    an `\acrodef` inside `{acronym}` is listed as an entry; `\acroplural{c1}{thirds}` without `[short]` prints the key "c1"
    for the short form "C1" (acronym.sty:401-406); `withpage` prints no page; an undefined key is not bold; 1
  - ACROTITLETEXT — [post] an acronym's text is missing from the HTML `<title>` and the contents: `\title{A \ac{T} title}` gives
    "A () title", `\section{\acf{T} head}` "1 () head" in the contents; 2
  - ACRONESTED — [binding] an acronym in another's long form loses its text: `\newacro{N}{nested \ac{A} thing}` prints
    "nested  thing (N)", pdflatex "nested A thing (N)"; and it counts as used from the definition on, so its first `\ac{A}`
    in the text prints the short form; 1
  - NEWACROBODY — [binding] a body `\newacro{D}{first \x}` reads `\x` at the definition, acronym.sty at each use (:228); 1
  - ACROIFUNDEF — [binding] `\@ifundefined{fn@A}` in the preamble answers "undefined" after `\newacro{A}{…}`, pdflatex "defined"
    (acronym.sty:225-229): the binding defines no `\fn@<key>`; 1
  - GLSTITLEPROMOTE — [frontmatter] a title page set by hand gives its `<title>` (`maybe_promote_leading_title`) only when no
    acronym or glossary definition stands ahead of it; with one it stays a `<titlepage>`, its words in place; 1
  - SPLITFRAC — [binding] `A $\splitfrac{a}{b}$ words after.` never closes its formula, so the rest of the document lands in
    its `tex=` (1 Warning; Perl 3 Errors, pdflatex 0), and its rows get an empty one between them (mathtools_sty.rs `\splitfrac`:
    `\\\\\\\\` is two `\\`, Perl's one, mathtools.sty.ltxml:833); beside SPLITFRACHBOX; 2
  - PSTERMINATORS — [post] svg.rs `with_arrowheads` draws one head per `<` or `>` end, as Perl. Not drawn: `|`, `*`, `o`,
    `[`, `(`, the second head of `>>`; a head's width is its length / 1.4, so `arrowlength=3` widens it too; the line is
    not cut back under the head, so a wide line's square end covers the tip. Repro:
    `\psline[linewidth=3pt]{->}(0,0)(2,0) \psline{|->>}(0,1)(2,1)`. `\psline[linestyle=none]{->}` loses its head
    with its line (dvips draws the head), and an uneven `arrowscale=1 3` widens as it lengthens. `\pscurve` (`ltx:curve`)
    draws nothing at all; 2
  - PICT2EARROWS — [binding] pict2e's `\ltxarrows`, `\pstarrows` (pict2e manual, section 2.3.2) are undefined: 2 Errors for
    `\ltxarrows\pstarrows`, pdflatex 0; the option `[pstarrows]` is accepted, its heads LaTeX's. No witness; 1
  - PICROTATE — [engine] `\rotatebox` and a turned `\rput` inside a picture draw their lines unrotated, 0 Errors
    (MAKEBOXROTLABEL is the label's case): `\put(10,30){\rotatebox{90}{\vector(1,0){20}}}`,
    `\rput{90}(3,3){\psline{->}(0,0)(1,0)}`; 2
  - PSTNODRAW — [binding] pst-node's connections (`\ncline`, `\ncarc`, `\nccurve`), the outlines of `\circlenode`, `\ovalnode`,
    `\dianode`, `\trinode` and of `{psmatrix}`'s `mnode=circle`, and `\pscustom` (a stub, pstricks_support_sty.rs) draw
    nothing, 0 Errors; what `\psaxes` and `\psplot` lack is row PSAXESRAW; 3
  - ESPCRCBAREMARK — [frontmatter] in an espcrc list without any key, a bare `\addressmark` (the last address's mark)
    links nothing: `\author{Ann\address{A}, Bob\addressmark}` leaves Bob without an address, as in Perl. 14 of 498 sampled
    espcrc papers (hep-lat0010004); `lift_addresses` answers it once its key test also counts a bare mark; 1
  - XYCRVEMPTY — [pictures] `**\crv{}` between two objects is dotted, as in Perl; pdflatex draws a solid line; 1
  - GLUETOMU — [registers] the e-TeX primitive `\gluetomu` is undefined; no paper known; 1
  - COLNEURIPS — [figure model] neurips and PRIMEarxiv styles state no column (2007.07368, 2110.13741, 2406.15102): a
    `\normalsize` renewed with `\@setfontsize` (row NORMSIZEEXT), and geometry's ratio mark at `\begin{document}`, which
    the style's own `\newgeometry{textwidth=…}` in that hook does not clear; 0
  - XYFOSTRUT — [css] what stands alone in a `foreignObject` and is shallower than the line's strut sits 2-6px low or high:
    `\xy (0,-8)*{};(0,8)*{}**@{-};(0,0)*{\bullet}\endxy`, the dots of 1008.0370's strands and 1512.07892's controls; a
    small picture nested in a formula; 2
  - TURNTEXTPLACE — [css] a turned or mirrored box that is a whole formula (`$\cev{v}$`) or stands in text is placed by its
    sizes in pt and its translations, so it stands too high and can overlap its neighbour, where one inside a formula is
    now centred on its place (LaTeXML.css `mtext .ltx_transformed_*`). 2006.01613; 2
  - CATCHFILEDEPS — [binding] `catchfile_sty.rs` loads infwarerr alone; catchfile.sty:157-158, :249 also loads ltxcmds and etexcmds
    (with iftex): `\usepackage{catchfile}` then `\ifluatex` is undefined; 1
  - BEAMERCOMPATREST — [binding] beamerbasecompatibility.sty's commands other than the template setters are undefined:
    `\newoverlaycommand`, `\newoverlayenvironment`, `\tableofcontentscurrent`, `\plainframe`, `\untitledsubsection`,
    `\noteitems`, `\beamerline`, `\colouredline`, `\tinyline`, `\insertvrule`, `\insertblockname`, `\insertnavigationsymbols`;
    synthetic; 1
  - POLYGSCRIPT — [binding] on TeX Live 2022 and 2023 polyglossia's font-script check still answers "does not contain the "Greek"
    script" (`\polyglossia@addfontfeature@script:nn`/`:nnn`): polyglossia_sty.rs replaces it in the newer
    `\__xpg_add_font_feature_script:nnn` alone. `\usepackage[default]{fontsetup}` with `\textgreek{…}`: lualatex 0 errors, ours
    one for the script; six more on TeX Live 2022 in 2606.12068, nine around `\textnormal{\bengali{…}}` in 2511.04560 (cause not
    traced); 2
  - ENDDOCPAGE — [engine] on TeX Live 2022 every document ends with an extra `<pagination role="newpage"/>` (2023 and later: none);
    turns `beamer_includegraphics_overlay` and `heading_inside_thebibliography` red there; 1
  - UNDERSCOREENV — [kernel] with underscore loaded, an environment or counter named with `_` in the body is not found:
    `\newcounter{my_count}\newenvironment{my_env}{(}{)}`, then `\begin{my_env}` is an Error and `\setcounter{my_count}{3}` prints
    0 with no message; pdflatex 2024 and 2025: 0 errors, 3. `\begin` and the counter commands expand the name with `\ifincsname`
    false; synthetic; 1
  - CONDSCALE — [math] `a\scalebox{1.3}{$\mid$}b` draws the bar unscaled: the "conditional" reading makes a new token
    without the old one's `cssstyle` (`\mathbin{…}` keeps it). Silent; Perl the same; 2205.00680's form is the kept one; 1
  - SMALLMATHSPACE — [engine] `\quad` in a formula in 7pt text is 5.7pt wide, TeX 8.2pt, as in a sized text already: the
    XML gives `\,` unscaled and `\quad` scaled by the font, so post cannot tell them apart; absolute `\hskip`/`\kern` lengths
    shrink too (2408.09583). Idea: `\,` `\:` `\;` never exceed 2.8pt, so post could divide a longer space by the text size,
    as a phantom's measured width; 2
  - BIGINSMALL — [engine] amsmath's `\bigl(` in `\scriptsize` is 1.2 of the text's 10pt, TeX's 1.2 of 7pt (amsmath.sty
    `\big@size`); plain LaTeX's `\big` is absolute, as ours; 1
  - AMSMODSPACE — [binding] amsmath's `\mod` (amsmath.sty:910) has 18mu/12mu before "mod" and 6mu after; ours sets none.
    Synthetic; 1
  - LLNCSIFAND — [binding] llncs's `\institute` is parted at its `\and`s before a conditional around them is taken:
    `\institute{\ifs Univ Y \and Univ Z \else Univ A \and Univ B \fi}` gives the first author "Univ Z" and one Error (pdflatex "Univ A").
    Fix: `list_branches_taken` before `\lx@llncs@institute@dispatch` parts the list. Synthetic; 2
  - IEEESWITCHLATE — [frontmatter] a marked list of affiliations is cut where its command stands (IEEEtran's `\author`, acmart's
    `\affiliation`: the API's `cut_list`), so a switch changed between it and `\maketitle` chooses the wrong branch, with an Error
    naming it (`check_cut_switches`). Fix: take the route again when a cut switch changed (`\lx@IEEE@author@reread`,
    ieeetran_cls.rs). Repro `class-bindings/ieeetran_switch_changed_after_author`; no paper of 22,076 does it; 1
  - IEEETHANKSIF — [binding] IEEEtran's `\thanks{ \iffalse Old text.\fi Ann Able and … are with …}` (a space, then the conditional)
    prints the skipped "Old text." and one Error (`\fi`): `route_note` (ieeetran_cls.rs) takes the note's sentences without its
    `\iffalse`; pdflatex prints none of it. Witness 2412.20920. Fix: route the note as its conditionals left it
    (`list_branches_taken`); 1
  - IEEETOGGLETAIL — [frontmatter] `$^2$Univ B, City B\\ \iftoggle{tg}{\{ann,bob\}@a.org}{no}` in IEEEtran prints the branch not taken
    ("City Bno"), with two Warnings; pdflatex prints none of it. Synthetic; 1
  - PARBOXCENTERTWO — [frontmatter] two `{center}`s in a `\parbox` in `\author`, the second `$^1${\sl Univ A}, City A\\ …`: "City A" becomes a
    creator and Univ A goes to the wrong author; pdflatex 0 errors. Synthetic; 1
  - ENVMATHPKG — [binding] envmath redefines `{equation}[label]`, `{MultiLine}`, `{System}`, `{EqSystem}`; 3 papers load it; 1
  - THMSWAPMACRO — [binding] `\def\thm@swap{S}`, smfthm's and cedram's `\SwapTheoremNumbers`, is ignored: "Théorème 0.1" for
    "0.1. Théorème"; no use in 18 papers that hold the name; 1
  - LOADCLASSOPTS — [binding] a class that declares `twocolumn` empty and then loads article still sets `\if@twocolumn`; 1
  - AMSFOOTQ — [binding] amsppt's `\footnote"*"{text}` prints its mark and the quotes as text (amsppt.sty:807-815); no paper found; 1
  - PGFMATHEDGE — [binding] pgfmath values that differ from pgf's, silently: `1+1` after a changed `add` (2.0, TeX 9), `max(,2)` (0.0, -16383.0),
    `round(1.5,2)` (2.0, 0.0), `.5e1` (5.0, 10.0001), `{1}{2}` (1, `{2}`), and `3e2pt`, where TeX errs; no paper known; 1
  - PATTERNOVERLAP — [pictures] a pattern whose bounding box is larger than its step (`north east lines`, `grid`) loses what stands
    over the tile's edge, as in pgf's own svg driver; PDF tiles overlap. It needs shifted copies in the tile; synthetic; 1
  - PATTERNNOPICTURE — [pictures] `a\pgfsetfillpattern{north east lines}{red}b` outside a picture gives three "isn't allowed"
    Errors; pdflatex 0; synthetic; 1
  - XARGSUSEDEFAULT — [binding] `\newcommandx{\m}[2][1=.5cm,usedefault=@]{[#1:#2]}`: `\m{a} \m[@]{b}` gives `[:a] [.5cm:b]`,
    silently; pdflatex `[.5cm:a] [@:b]` (`xargs_sty.rs` `xargs_optional_value`); 2205.06535; 1
  - CSSIMPORTLINK — [post] `--css=link/../mine.css` with `@import "part.css"`: `copy_css_imports` folds the `..` as text and
    warns that `part.css` is missing (`xslt.rs`); 1
  - HIRESBB — [figures] `\includegraphics[hiresbb]` ignores the `%%HiResBoundingBox` (TeX 100.9x50.7pt, ours 200x100); no
    paper found; 1
  - WINDOWMISS — [figures] a window that misses the page (`bb=100 150 150 200,clip` on a PDF of 200x100): the engine takes its
    size, post keeps the whole picture, which is squeezed into it; TeX shows an empty box; no paper found; 1
  - PSBLANK — [figures] an empty `.eps`, or one with only a header, gives a blank image without a message; 1
  - EMPHEQDISPLAYDIM — [binding] empheq's documented `\EmphEqdisplayheight` and `\EmphEqdisplaydepth` are undefined:
    `left={\parbox[c][\EmphEqdisplayheight+\EmphEqdisplaydepth][t]{4.5cm}{…}}` (manual §4.3) gives 3 Errors. Synthetic; 1
  - NTHEOREMHEADUP — [binding] ntheorem's `\theoremheaderfont{\bfseries\MakeUppercase}` swallows the title's opening
    brace (3 Errors), as amsthm's did; pdflatex prints the title as written ("Hhxy 1 (note)", 0 `!`). Synthetic; 1
  - ENUMBEFOREHASH — [binding] a macro with a parameter in a list's own keys (`[before=\def\z##1{(##1)}]`) gives 4 Errors,
    pdflatex none; the keys lose one level of `#`. Synthetic; 1
  - ENUMSTYLEMACRO — [binding] a description's `style=\macro` is unexpanded, so it gets no class; layout only; 1
  - ESPCRC2OPT — [binding] `espcrc2` as a `\documentstyle` option may be taken for article's page (hep-lat9709114; not rooted); 1
  - LUAIFABS — [engine] a compatibility line for LuaTeX (`\ifdefined\ifpdfabsnum\else\let\ifpdfabsnum\ifabsnum\fi` between fontspec
    and unicode-math) ends in a Fatal under our pdfTeX persona; no paper found; 1
  - RESIZENEG — [graphics] `\resizebox{!}{-1cm}{abc}` gives the wrong box; no paper found; 1
  - CHAPSTARTSECTION — [kernel] book with its own `\@mainmatterfalse` and a `\chapter` that is `\@startsection{chapter}…` or its own
    `\secdef` worker: the front chapter loses the number that TeX prints ("1 Pref"). Synthetic; of 899 papers with
    `\@mainmatterfalse` only `nowfnt.cls` has the shape, unharmed; 1
  - KOMAFLAG — [binding] scrbook with `\@mainmatterfalse` set by hand numbers its chapter where TeX does not. Synthetic; 1
  - MARGINPARRESET — [kernel] a `\marginpar` called in `{\small …}` keeps that size; latex.ltx:17608 `\@marginparreset` is
    `\reset@font\normalsize`. Synthetic; 1
  - TWOCOLREG — [figures] two-column widths missing from a class's registers: `\resizebox{0.99\columnwidth}` draws at about 0.73 of
    TeX's size (0810.3204, 1706.01300, q-bio0611062, 1604.00336), 1201.5141 too large; 1
  - EPSFNARROW — [figures] a sized, unclipped `\epsfbox` whose corners are much narrower than the drawing states a share of 0.04, so
    the whole file shrinks to about 40 px; latex lets it stick out. Shape of cond-mat0204571 (itself unharmed: its class
    states no share), the only one in 7,071 papers; 1
  - FCEPS — [figures] an EPS that a `filecontents` of the paper writes is not found by the image sizer: its box has no size (latex
    reads it); no paper found; 1
  - DIVZERO — [binding] `\resizebox{2cm}{!}{}` around a truly empty box: TeX's Error "Division by 0", ours and Perl silent; 1
  - THMPATCH — [binding] `\xpatchcmd{\@thm}{\thm@headpunct{.}}{\thm@headpunct{:}}` keeps "." silently (2308.06985, 2607.27600, 2101.02945,
    2305.15412): an ordinary theorem never calls `\@thm`. It takes amsthm's text as the body of `\@thm`, with its `\thm@headpunct` and
    `\thm@notefont`, and `define_new_theorem` reading those two from it when a theorem begins; 2
  - NTHMNONUM — [binding] ntheorem's `nonumberdefinition` and `nonumberremark` (ntheorem.sty:683-692) and `\theoremkeyword` are undefined; no
    paper found; 1
  - THMHEADFONT — [binding] a preamble's own `\thm@headfont{\scshape}` sets the head of a direct `\@thm{\th@plain}…` (amsthm.sty:130-150 leaves
    the register alone, and so do `\th@plain` and `\th@definition`, :216-227); ours prints it bold, since our `\theoremstyle` writes the style's
    registers in the scope it is called in and a direct call must not inherit them; no paper found; 1
  - THMKERNMACRO — [binding] `\def\ctr{theorem}\@thm{\ctr}{Mac}` (the kernel's call, its counter in a macro) under spie, jmlr or achemso,
    whose bindings load amsthm and whose classes do not, is read as amsthm's: 1 Error, a wrong head; no paper found; 1
  - THMCREFOPT — [binding] cleveref's `\@thm[lemma]{\th@plain}{thm}{Lemma}` prints "[]" and no title or number, silently; the census finds
    it only in copies of cleveref.sty; 1
  - NTHMNONUMNEST — [binding] a numbered ntheorem `\@thm` inside a `nonumberplain` one prints "Lemma 1.3" for "Lemma."; no paper found; 1
  - THMBARELOCAL — [binding] a `\def` or flag set in the body of a bare `\thm … \endthm` (no group) is undone at its end, where TeX keeps
    it; ordinary theorems too; no paper found; 1
  - LSTINLINEG — [binding] a document's copy of `\lstinline` that reads a braced argument by `\afterassignment\lst@InlineG`
    (listings.sty:1946-1947; xbang.sty's `\jq{…}`) gets nothing: the binding has `\lstinline@` but not `\lst@InlineG`. No paper found
    that uses the braced form; 1
  - LSTLINESTEP — [binding] a raw `\refstepcounter` in an escape after a `\label` on the same line, or on a line whose number is printed: the
    second label names the line, pdflatex's the step (an `ltx:listingline` carries one number). Synthetic; 2
  - BIBLABELERRS — [binding] an Error in a `\bibitem[…]` label is reported by each tag form that reads it, 2 to 5 times per entry: 63 of
    2108.03574's 76 Errors (asl.cls's `\guy`, "Missing argument Match"). `\lx@name@copy` would hold the copies' Errors, but a `\cite` prints
    those forms (OXIDIZED_DESIGN #1250), so which one reports must be settled first; 1
  - CAPNAMETWICE — [captions] `\figurename` that steps a counter runs twice in a caption longer than a line (article.cls:480):
    pdflatex 1, 3, 4, ours 1, 2, 3; no paper found; 1
  - CAPSETUPNAMETAG — [captions] `\captionsetup[table]{name=X}` leaves "Table 1" in the role-less and `typerefnum` tags; 1
  - ITEMTAGACTS — [structure] the hidden `typerefnum` of an `\item[…]` label runs an acting theorem name again; 1
  - SIDENOTESPKG — [binding] sidenotes.sty's `\sidenote` is a superscript and a margin note that prints the mark again, its
    `marginfigure` a box in a margin note; no paper of the census uses either. `margin_floats.rs` serves its floats; 0
  - TUFTEFULLWIDTH — [css] tufte's `fullwidth` block is 513pt wide where TeX's is 480 (1208.3870 class); no text is lost; 1
  - NESTEDNOTENUMBER — [digestion] `\footnote{Outer\footnote{Nested.} text.}`: ours numbers the nested note 1 and the outer 2, TeX the
    other way round (pdflatex "1 Outer2 text."): `\lx@note` digests its text before it steps the counter. Article class, and
    since TUFTE2 a tufte `\sidenote` or any `\@footnotemark\@footnotetext{…}` too; no paper known; 0
  - PAIRLETAWAY — [binding] under dblfnote (`\let\@footnotetext`) the text of a `\@footnotemark\@footnotetext` note is lost; no tufte
    paper loads it; 0
  - AMSPPTREFSHEAD — [binding] `\Refs\nofrills{Books}` prints "References" and makes "Books" an entry; no paper; 1
  - SAMEPARLOOP — [engine] 30,000 identical paragraphs are taken for an endless loop; synthetic; 1
  - LONGTABLEMEM — [reliability] two longtables with 85,000 formulas need about 13 GB (1009.2640); 1
  - ACCENTTWICE — [text] what stands in an accent's argument beside the letter: `\'{e\footnote{n}}` loses the note, and a
    `\stepcounter` in an argument with a box or formula runs three or four times, three more for each accent nested over
    it (`tex_character.rs` digests, then searches; TeX twice for each accent); so an argument that changes its own condition
    (`\iffoo\foofalse\mbox{e}\else\mbox{x}\fi`) gets the other branch's letter; no paper; 0
  - PARBOXHEIGHTREST — [boxes] what follows the length of a `\parbox`'s `[height]` is dropped (`[3cmx]` prints an x in TeX), and
    `[t][][b]` ignores its inner position (4.31+25.94pt, TeX 0+30.25; 2410.04179 writes the form); 0
  - AFTERPAGEERRCAP — [approximation] an `\afterpage` body that never ends and has an Error of ours on every page reaches the cap of 100 errors
    before page 400: a Fatal, the references lost (`\newcommand\Tick{\errmessage{Odd}\afterpage{\Tick}}`); 1
  - AFTERPAGERUNHEAD — [approximation] a numbered float that `\afterpage` repeats on every page is set at every heading: 20 sections on 4 pages
    give 21 tables, the PDF has 2; 1
  - AFTERPAGECLEAR — [approximation] a float held by `\afterpage` with only `\clearpage`, `\paragraph` or `\subsubsection` before the
    next float takes the later number (Own 1, Held 2; the PDF has the reverse); 1
  - AFTERPAGECOUPLED — [approximation] a body that waits for a counter another, endless body steps
    (`\ifnum\value{figure}<4 \afterpage{\Fin}\else` a figure) places nothing, without a Warning; the PDF has the figure; 1
  - AFTERPAGESIZE — [code] `afterpage_sty.rs` runs what waits twice, a trial that is undone and the real run; no paper needs the trial. One
    run of 400 pages that then drops an endless body's later text saves about 70 lines and leaves its counters stepped; 1
  - AFTERPAGEQUEUE400 — [approximation] a queue that places more than 400 floats by `\afterpage` keeps the first, with a Warning
    (`package-bindings/afterpage_queue_longer_than_the_last_page.tex`); 1
  - XMLENTITYCUT — [post] a user's own `.xml` whose entities expand past libxml2's limit loses everything after that point without a
    message (exit 0; the reader recovers); synthetic, no paper; 0
  - MATHCALCLASS7 — [math] `\mathcal{\G}` with `\mathchardef\G="7100` prints Γ; TeX reads slot 00 of cmsy, a minus. No paper found; an
    OMS rule must not turn `\mathcal{a}` into ⊣; 1
  - MATHBOLDGREEK — [math] `\mathbold{\T}` with `\mathchardef\T="7112` prints θ without the bold: `Font::specialize` drops an alphabet's
    series for lowercase Greek; no paper found; 1
  - MRWTWOCHAPTERS — [frontmatter] els-mrw: the title of a second `\chapter` after a `\maketitle` is lost without a Warning
    (synthetic); 1
  - GEOSYMMAIL — [frontmatter] an institute led by a symbol from `\footnotemark` or `\textsuperscript` gives an e-mail none of its authors spells to each of
    them (`owners::entry_address_owners`' "every symbol carrier"), under a number to none (2408.13578, 2405.05026); 1
  - SHAREDMAILOWNER — [frontmatter] an e-mail inside an address that two authors share, spelling neither, is a contact of an
    unnamed creator (`\lx@add@affiliation@shared[annotate=run]`; synthetic, memsait); 1
  - BULLSRSLOWNMT — [frontmatter] bullsrsl: a document that wraps `\maketitle` in its own gets the author notes twice, with a
    Warning (synthetic); 1
  - GEOSTARSTAR — [frontmatter] a name marked `**` with its own `\footnotetext` also gets the institute marked `*` (synthetic); 1
  - MEMSAITFOLDER — [frontmatter] `\documentstyle{sty/memsait}` with a `.cls` in that folder has no title page (synthetic); 1
  - SYMLETTERMARK — [frontmatter] a mark of a symbol and a letter (`\textsuperscript{†a}`) gives every institute to every author
    (synthetic); 1
  - GEOMARKMACRO — [frontmatter] geophysics: `\footnotemark[\Aff]` in an `\address` puts the institute under no author (synthetic); 1
  - JMLRMAILFIRST — [frontmatter] a jmlr2e author block that opens with `\email` or `\addr`; 1
  - JMLRGROUPED — [frontmatter] jmlr2e: `{\name A} … {\addr U}` in groups stays one author (synthetic); 1
  - ACMPANELTEXT — [digestion] under acmart, an `{adjustbox}` picture in a figure's `{minipage}` with `\captionof` stands in
    a `<text>` directly in its `<figure>`: schema-invalid, plain article is right (2206.04438, any TikZ picture); 1
  - TIKZMATHTEX — [math] a TikZ picture inside a formula fills `tex=` (so the MathML `alttext`) with pgf's internals:
    `$x=\begin{tikzpicture}\node{A};\end{tikzpicture}$` starts `x=\hbox to42.41pt{\vbox …\lxSVG@beginscope`; up to 13,997
    characters in 2305.14297, whose 111 trees stand in formulas; the user's own code belongs there; 2
  - OOALIGNFORMULAROW — [alignment] an `\ooalign` row that holds only a formula of a raw `\mathchar` is dropped:
    `\ooalign{\hfil R\hfil\crcr\mathhexbox20D}` prints R without its circle (pdflatex ®); 1
  - MATHRADICALDECL — [math] `\DeclareMathRadical{\Sqrt}{symbols}{"70}{largesymbols}{"70}` defines nothing: `$\Sqrt{x}$` is an undefined-command
    Error (pdflatex 0 errors, a root; fntguide); no paper found; 1
  - LETTERSLOTOFSIGNS — [math] the slot of an ASCII letter or digit in a font of signs without a map prints that letter, silently:
    `\mathchar"0\hexnumber@\symding 34` (`{U}{pzd}`) is 4 (pdflatex ✔), `{U}{psy}` "61 is a (pdflatex α); no paper found; 1
  - MDSYMBOLNAMES — [math] under mdsymbol the kernel's `\times`, `\cap`, `\pm`, `\cdot`, `\sum`, `\int`… are U+FFFD, where the
    binding's own signs would be right; no paper of 30,000 loads it; 1
  - GLOSSNESTEDLINK — [binding] a glossary field that holds `\gls{…}`, printed through a link of its own (`\glsd{b}` with `dimension={\gls{a}}`),
    gives `ltx:glossaryref` in `ltx:glossaryref` and so `<a>` in `<a>`, which HTML forbids; the inner link should win; synthetic; 1
  - GLOSSTAILLOOP — [binding] `symbol={\glsentrysymbol{w}}` in the entry `w` expands to itself without growing, so no limit stops the record
    before the document's time does (a Fatal after 180 s; pdflatex prints "Use W."); likewise a loop that holds a `\label` and
    `\index` (box limit) or stands in a subscript (100 Errors); synthetic; 1
  - GLOSSCURRLABEL — [binding] `\glscurrententrylabel` in a description is undefined when the entry is recorded: 1 Error, pdflatex prints the
    label; synthetic; 1
  - GLOSSLISTNUM — [binding] an equation, table, figure or note of a minipage in a glossary entry takes a number of the text where the entry
    is defined (a footnote no longer does), and one in a field that cites itself takes thousands: the counters of the dropped run stay
    ("(17756)" for "(1)"); synthetic; 1
  - GLOSSFRONT — [binding] a glossary printed before the text, or an acronym cited in descriptions only: the entry shows the short form
    "GPU" where the PDF has "graphics unit (GPU)", and the text's first `\gls` the long one; Perl is right here; no paper of 259 found; 1
  - GLOSSOWNRESET — [binding] a document's own `\glsreset` or `\glsunset` that prints something prints nothing in a glossary field; synthetic; 1
  - REREADDUAL — [kernel] the reference form of a label or theorem name holding `\binom` (`\item[$\binom{n}{k}$]`, `typerefnum`) has the
    `tex` of a later `\binom`: its boxes outlive the undone run that numbered the formula's parts (`\lx@xmarg`); hidden text; 1
  - SUPALPHABET — [math] `x$^{\mathbb{R}}$` becomes text whose blackboard, calligraphic or fraktur letter shows as a plain one (the stylesheets have no rule for these fonts); in none of 235 papers
  - SUPCOLOUR — [math] a script's own colour inside coloured text (`\textcolor{red}{x$^{\color{blue}2}$}`) is lost, as in Perl (`merge_node_font_rec`, rewrite.rs)
  - COVERNEWENV — [frontmatter] a raw class's `\newenvironment{titlepage}` is ignored (the kernel has one already, where
    LaTeX's kernel has none), so its header does not print; `\renewenvironment` and `\def\titlepage` do (OD #629).
    Most such definitions are article.cls's own, which the kernel's stands for: run only one that differs from it; 1
  - COVERSETNUMBER — [references] an untitled cover's `\author` that sets the footnote counter itself and holds a bare
    `\footnotemark`: the `\footnotetext` stays on the cover, the creator's mark without it; 1
  - COVERAFTERPAGE — [layout] `\afterpage{…}` on a cover prints inside the cover (TeX: after it); 1
  - COVERLET — [frontmatter] `\let\title\x` to a printing macro prints on a cover and makes no title (nor `\let\author\x` a
    creator); 1
  - SUBSCRIPTINSCRIPT — [engine] `\textsubscript` or `\textsuperscript` in a box of a script is drawn at 8.3pt, the browser's
    `<sub>` of the text's 10pt; TeX 7pt (`\fontsize\sf@size`); outside math the same 8.3 for 7 (2210.06162); 1
  - NFSSINFORMULA — [engine] `$\usefont{OT1}{cmss}{bx}{n}\mbox{a}$`, `\fontfamily{cmtt}\selectfont` and plain's `$\bf\hbox{a}$` in a formula do not
    change the box's family or weight; 1
  - THIRDLEVELSIZE — [post] `x_{\text{a$y_{\mbox{b$z_{\text{c}}$}}$}}` draws c at 3.75pt, TeX 5: no size is stated at the third level; 1
  - CFRACTEXT — [math] `\cfrac{\mbox{a}}{\text{b}}` draws b at 7pt, TeX 10; 1
  - ATGAPREST — [alignment] beside a column: a negative space is dropped, `w{c}{20pt}` measures its content, `||` has no
    `\doublerulesep`, `@{}S@{}` (siunitx) is too wide. Synthetic; 1
  - DOUBLERULESEP — [alignment] `||` counts its two rules and no `\doublerulesep`: `{l||l}` 34.6pt, TeX 36.6; 1
  - WCOLWIDTH — [alignment] array.sty's `w{c}{20pt}` and `W` columns measure their content; `{w{c}{20pt}l}` 35pt, TeX 50; 1
  - SCOLWIDTH — [alignment] a siunitx `S` column measures its number, not its `table-format`; `{@{}S@{}}` was 2.7pt too wide and is 3.3pt
    too narrow; 1
  - TEMPLATEHSKIP — [math] a glue of the template stands in each cell of an array's `tex` for `{>{\hspace{3pt}}l}` and
    `{l<{\hskip3pt}}` (`trim_column_template` matches `\hspace` after a cell only); Perl the first alike; 1
  - ATSMALLSPACE — [alignment] a space under 2pt is not shown: the texts of `{c@{\,}c}` touch, and in `{c|@{\hspace{1pt}}c}` the text
    stands on the rule, where the PDF has 1pt (2001.10150); before TABLEFTAT a centred cell had the page's padding there; 1
  - RULESPACEMIX — [alignment] the space after a rule is the next column's, so where only some rows have it (a `\multicolumn` over its
    column) it can count beside a wider cell: `{l|@{\hskip 9pt}l@{\hskip 9pt}l}` under a `\multicolumn{2}` 61pt, TeX 52. A header beside a
    `\multicolumn{1}{c}` stands up to that space left of its column, 8px for `{l@{\quad}|@{\quad}cc}`; no paper seen among 3,000; 1
  - RULEWRAP — [alignment] a cell after a rule's own space of an em or more has no padding: its later lines stand on the rule when it wraps
    (2402.16276 at 390px); 1
  - CELLFILLEND — [alignment] `a\quad\hfill&` measures 47.9pt, TeX 44.6; 1
  - RULETEXT — [alignment] a text after a rule hides the rule: `{l|@{:}c}` has no border and the `:` in its first cell, Perl's scan alike; 1
  - EMPTYTEXT — [alignment] some empty boxes at a cell's end now print as a bare `<text/>` (2112.12027: 30, 2605.11363: 12); nothing shows on
    the page; no small input found; 1
  - TABUMATHTO — [alignment] a `tabu` in math does not take its width: `$\begin{tabu} to 200pt {lXX}…$` measures 725pt, TeX 200; no
    paper seen; 1
  - COPYAPPENDIXSECTION — [binding] a copy's `\appendix` that gives `\section` a counter of its own (`\renewcommand\section{\refstepcounter{app}…}`)
    leaves the sections their arabic numbers, TeX letters them; synthetic, the papers with this shape are unchanged; 0
  - APPENDIXINGROUP — [numbering] `{\appendix}` or `\appendix` inside an environment gives B for TeX's A. Synthetic; 0
  - COPYAPPENDICES — [binding] `\appendix` inside `{appendices}` does not run the copy's: 2 for A1. Synthetic; 0
  - AASENVAFTER — [binding] a section after AASTeX's `{appendix}` is B, TeX 2. Synthetic; 0
  - APPENDIXATBEGIN — [binding] a copy's `\AtBeginDocument{\renewcommand\appendix…}` is not honoured. Synthetic; 0
  - SPIETHEOREMSECTION — [binding] spie.cls numbers theorems by section, ours through the paper; probe only; 0
  - ROMANTABLES — [binding] the epl and kluwer classes number tables II, III, ours 2, 3; probe only; 0
  - WSPROCSEMPTYAPPENDIX — [binding] a ws-procs9x6 `\appendix` without its title (`\appendix \section{…}`) reads the
    `\section` as the title in TeX; ours heads an untitled appendix; no paper known; 0
  - APPXCOPYSTARLABEL — [digestion] a `\label` after a copy's `\refstepcounter{app}\section*{Appendix A. …}` takes the
    unnumbered heading, ours has no number where TeX has A; probe only (ws-procs' own copies are served); 0
  - BIBEXTRACLOSER — [kernel] a closer in a `.bib` field of what the field did not open (`\end{center}`, `\endgroup`, `\fi`)
    keeps TeX's Error (1 to 3 each; the entries stay whole, pdflatex errs too). Synthetic; option: Warnings, as for a field
    left open (OD 1335); 1
  - BIBVERBNAME — [binding] `\verb` in a `.bib` title or name is one Error (`\verb illegal in argument`), its text kept
    with the delimiter (`a_b+`): those fields are tokenized before they are digested. pdflatex 0 `!`. Synthetic; 1
  - BIBKEYBACKSLASH — [binding] a key ending in `\` (`@article{key\,`) escapes the brace of `\ProcessBibTeXEntry{…}` and the
    rest of the list is lost (pdflatex 1 `!`). Synthetic; 1
  - BIBJOINSPACE — [port] `journal = aj # " Suppl"` prints "AJSuppl": Perl's parseString trims each piece, BibTeX joins them as
    they are. 2511.13605, 2511.09016; 2
  - PREVGRAFLIST — [digestion] `\prevgraf` read right after a list, `{center}` or a heading is 0 where TeX has the lines of its last paragraph,
    and right after a display it counts the lines before the display only; no paper known; 1
  - MATHOPBOX — [math] `\mathop{\mathchar"0350}` is measured off the axis (0pt high, 10pt deep; TeX 8pt and 2pt, tex.web §1186 takes the
    character out of its group before §749 centres it); no paper known; 1
  - PATCHMAKETITLE — [binding] `\patchcmd\maketitle{\@fnsymbol}…` and `\patchcmd\thebibliography{\section*{\refname}}…` run the failure
    branch, pdflatex applies both; 1
  - PTSIZE12 — [math] in a 12pt article a formula's box measures as in 10pt (`\mathchar"0016` 5.0pt, TeX 5.87); part of DOCPTSIZE (v0.8.2); 0
  - CAPTIONKOMA — [binding] under a KOMA class `\captionsetup{font}` is silent; caption reports through its own `\caption@KV@err`
    (caption3.sty:208), which KOMA does not silence; 1
  - OOALIGNTWOROWS — [alignment] wasysym's `\diameter` built with `\ooalign` (1312.3835) shows circle and slash as two rows, not one over the other,
    as `\bigcirc` over `/` always did; 1
  - BAREKEYS — [binding] a key without the value it needs is silent for the keys our own bindings declare: `\includegraphics[width]`, `[scale]`,
    `\lstset{language}`, `\hypersetup{pdftitle}`, `\usepackage[margin]{geometry}`, enumitem's `[label]` each err in pdflatex. The bindings'
    key declarations would have to record TeX's defaults first (`hidelinks`, `showframe` have one); 0
  - MATHSYMSIZES — [math] `\forall`, `\exists`, `\neg`, `\partial`, `\nabla`, `\surd`, `\|`, `\backslash` and `\setminus` between letters are measured with
    an operator's space around them, `\ldots`, `\to`, `\int`, `\mid` too narrow (38 of 148 widths of a probe differ from TeX's); `\not=` 30.4pt (TeX 22.9), `\sqrt{a/b}` 14.6pt (TeX 24.6); 1
  - CHARINMATH — [math] `\char'074` in a formula is the character of its mathcode in TeX (§1151), `<`; ours prints the text font's `¡`
    (1105.1960's `\simless`); 1
  - SEQSPLITWRAP — [post] a long `\seqsplit{…}` runs over the page's edge: the `\hspace{0pt plus 0.02em}` between two characters gives the
    browser no place to break, as before this batch; 1
  - URLFONT — [package] `\url{{\scriptsize http://…}}` under the ar5iv preload (hyperref loaded where the paper has none) prints the
    command's internal name, and a class whose `\scriptsize` is `\@setfontsize{\scriptsize}…` never ends (1210.6624, Fatal); hyperref
    itself loops on it. One of 5,000 papers with `\url` has a font command in an address; 1
  - UNDERLINEWRAP — [kernel] `\underline` added to or saved and called again errs "Argument of \underline has an extra }"; pdflatex
    clean; 1
  - ENUMRESUMEGROUP — [package] enumitem's `resume` goes on from a list inside a closed group: "3." where pdflatex prints "1."; 1
  - UNDERLINEWD — [math] a tikz-cd node with `\underline{(…)^{2g}}` is measured too narrow (2206.07470 S4.Ex4), and an
    underlined `\xymatrix` entry loses its size (math/0606318); 1
  - SCALERELNOTE — [boxes] two `\scalerel*` digits in a footnote draw at 0×0 (1911.08251); 1
  - BRACECOLOUR — [math] `\overbrace` over coloured groups starts after the first term (2004.05631 Ch3.S4.SS1.p2); 1
  - PACSLABEL — [frontmatter] "pacs42.50.Gy": the label is glued to its text (1111.6432); 1
  - LEGENDPAINT — [drawing] a legend's white ground covers an axis label drawn before it (2201.11903 S3.F5); a rule in a plot's
    title is 3.6 px for 28.5pt (2310.01693 S1.F1); 1
  - DBNSYMB — [fonts] dbnsymb's glyphs in a dedication are replacement characters (math/0606318); 1
  - WIGNERIFNUM — [parser] wigner.sty's `\ifnum \LIEALG@delsize{1}{2} = 0`: "Expected a relational token" (1211.3187); 1
  - BFFAM — [math] `{\bf Q}` prints Fraktur where the paper allocates math families itself (math0509604, math0105241, math0010014); 1
  - CALBBB — [math] `$(\Omega,\cal A,\mathbb P)$` prints a script P where pdflatex prints a blackboard one: `\cal` reaches into `\mathbb`
    (math0401336, alg-geom9304001); 1
  - EULERCOLON — [binding] euler.sty:76 and eulervm.sty:108 re-declare `:` as mathpazo does: after commath the colon stays active in ours (mathcode
    32768; pdflatex 13370, 12986). No census paper loads commath with either; 1
  - CAPTIONBOXSTAR — [binding] `\captionbox*{caption}{body}` (caption.sty:454-487) takes `*` as the caption, as `\subcaptionbox*` did (KPE #1616); 1
  - NOMENCASE — [post] a printed nomenclature orders `a` before `C`, makeindex (nomencl.ist) `C` before `a`: in 2202.05736 the author's `.nls` has the same
    67 entries, the upper-case ones first (keys that begin with a symbol compare by ASCII; `make_index.rs:767` lowercases); 1
  - NOMENSPACE — [binding] `\detokenize` puts a space after a command name in a nomenclature key, so `\barbelow` sorts after `\bar{` (1810.02013); 1
  - NOMENBANG — [post] makeindex rejects a key with one `!` too many; ours prints the entry (1710.08566, entry 39); 1
  - SUBFILEINLINE — [binding] `Word \subfile{b} follow` puts the subfile in a paragraph of its own; pdflatex prints one line; 1
  - BMARRAY — [math] a `\\` in a `\bmdefine` body starts no row (`\bmdefine{\M}{\begin{pmatrix}a\\b\end{pmatrix}}`); pdflatex
    gives 101 errors for it; 0
  - AIMSENDMAIL — [frontmatter] aims.cls: the authors' e-mails are contacts and stand again in the class's list at the document's
    end; with amsaddr (2004.10961) as without it; 1
  - TITLESELFSWALLOWED — [frontmatter] an `\@maketitle` whose text names itself or `\maketitle` but ends in TeX (the name
    swallowed by a macro after a group, or `\let\maketitle\relax\@maketitle` run once) is left out, noted only by
    `Info:frontmatter:class_text`. Synthetic, no paper found; 1
  - CMDPUBLICNAMES — [binding] 501 macros of our bindings call another public name of the same package, which a document may
    redefine over them; each loops only where the document's new meaning comes back to the caller; 0
  - ACCENTOPSPACE — [post] an operator's name under or over an accent (`\overline{\log}x`, `\hat{\log}x`) keeps a name's thin
    space; TeX sets the accented name as an ordinary symbol, without one (2501.01865; `\overbrace` keeps it there too); 1
  - CELLGROUPHEIGHT — [alignment] in a scaled table a `>{\Large}p{3cm}` cell whose last paragraph ends inside a group is one to
    three lines' stretch too low (`{\centering A\par}` three times: 37.4pt, TeX 49.4pt): the box reads `\baselineskip` after
    the cell's group (boxes_lists.rs:137-143), which would have to record it before; synthetic; 1
  - TABULARINPAR — [boxes] a `tabular` in the running text of a `\parbox` or `p` cell is measured as a row of its own width
    (`\parbox{3cm}{One two … \begin{tabular}{l}x\\y\end{tabular}}`: 427.8pt high, TeX 31.9pt); synthetic; 1
  - REFSTEPINTEXT — [references] a `\refstepcounter` in running text with a `\label` labels the enclosing section, so
    `\ref` prints the section's number for the constant's: `\newcounter{K}\renewcommand\theK{K_{\arabic{K}}}`
    `A\refstepcounter{K}$\theK$\label{a} … Constants \ref{a}` prints "Constants 1", pdflatex "Constants K_1". `ltx:para` and
    `ltx:p` hold no `ltx:tags` (OD #813's settled residual): it needs a labelled anchor in the schema or `\ref` reading
    `\@currentlabel`. The Errors of such a step are gone. Witnesses 1004.0035, 0909.0284, 2505.11952, 2008.12890; 4
  - NEWCOLSELFOPEN — [alignment] `\newcolumntype{p}[1]{>{\raggedright}p{#1}}` (no braces around the inner `p`) is a timeout
    Fatal; pdflatex never ends either, so an "infinite column type" Error at once would do; synthetic; 1
  - GERMANFOREIGN — [binding] german.sty beside babel: `\foreignlanguage{english}{M"uller}` prints "Müller", pdflatex
    `M"uller` (babel's hook `afterextras` makes `"` active there too); synthetic; 1
  - CELLCENTERING — [alignment] `\centering` in a table cell takes `ltx_centering` off the caption of the float around it
    and `align="center"` off its scaled table (`setup_aligning_context` keeps one `ALIGNING_NODE`, set again by the inner
    one and cleared at its end, latex_constructs mod.rs:3061-3137; the streaming spill reads it too); with array also off a
    caption above the table. The page looks the same. Witnesses 2309.05457, 2502.20330,
    2503.21384, 2506.20576; 2
  - HEADLLAP — [engine] `\llap{\thmnumber{#2}\ }` in an own `\thmhead` prints the number over the name; no paper known; 0
  - THMOWNTHM — [binding] a class file's own `\def\@thm` is refused (`\@thm:locked@files`, raw_theorem.rs), so the fonts and punctuation it
    sets are lost: 0906.3885's jfl.cls prints the note bold and no period, ours a medium note and a period; asl.cls (11 papers of the census,
    0705.0395) small capitals, ours bold. A document's own one counts. And a `\thm@headfont{…}` after a `\newtheorem` does not reach that theorem, as it does in TeX,
    nor does a `\th@<style>` redefined after it; 1
  - THMSTYLEKEYS — [binding] a key of `\declaretheorem` given in `\declaretheoremstyle` (`numberwithin=chapter`, `numbered=no`, `qed=`, `mdframed=`)
    counts for every theorem of that style (thm-kv.sty:299-305); ours drops it: "Remark 1" for "Remark 1.1"
    (2405.20211), and `qed=` (thm-amsthm.sty:137-148) prints no mark. Nor does `qed=` on `\declaretheorem` itself, where a
    `\qedhere` moves the mark (1809.03389, 1704.06431, 1505.04294; a source scan: 44 of 519 thmtools papers): `thmtools_sty.rs`
    knows no `qed` key. Fix: push and pop the mark as the proof does. Repro
    `package-bindings/theorem_end_mark_and_named_references_red`; 1
  - AMSSWAPDOT — [binding] amsart, amsbook and amsproc write a swapped head "1.1. Theorem" (amsart.cls:1542 `\@ifnotempty{#1}{.~}`); ours prints
    amsthm's "1.1 Theorem" (1409.2054, 1909.08324). The bindings need the class's `\swappedhead`, which is then printed as it is; 1
  - NTHPUNCT — [binding] ntheorem without its `amsthm` option prints a head with a note without a period, "Aa 1.1 (Nt)"; ours adds one.
    Style `empty` prints the note alone (ntheorem.sty:555-557), ours "Eee (Note)." (1206.4564's dissertation.sty:177); 0
  - SMFHEADNL — [binding] smfart's `\@thmheadnl` (smfart.cls:1157) ends a head with "—" ("1. Algo. —"); ours keeps "1. Algo."; 0
  - INLINETABLE — [post] a tabular in a heading or `\author`, an `\emph`, a link, a note, a `\textsuperscript`, an `\item[…]` or an
    `inparaenum` item stays spans, without spanning cells (2607.04939). Repro `alignment/table_in_inline_content_stays_inline`; 1
  - BLXRANGEDASH — [bibliography] `\bibrangedash` ignores the language: biblatex prints "3-5" in French and Spanish (`french.lbx`,
    `spanish.lbx`) and "3—5" in Russian and Ukrainian, ours "3–5" always; `\cite[3 \& 4]{x}` has "pp." in the PDF, ours no prefix; under
    `style=gost-numeric` a range has "p." (`english-gost.lbx`), under `gb7714-2015ay` `\cite`'s note none, ours "pp." and "p.";
    `page_notes.rs`; 0
  - BLXPAGINATION — [bibliography] a biblatex page note ignores the entry's `pagination = {section}` field, a format for one entry
    type (`\DeclareFieldFormat[book]{postnote}`), the option `citepagerange` ("123–9"), and the entry's own `langid` under
    `language=auto,autolang=other`: a citation is set before its entry is read. None of 725 census papers declares such a format; `page_notes.rs`; 0
  - ENCPDFTWIN — [post] an encrypted PDF whose page objects sit in object streams has no size we can read, so its twin (an eps) is
    shown, where pdfTeX draws the PDF; 1 of 65,986 PDFs is unreadable so (1903.06666), with no twin; 1
  - DVIPSEXT — [binding] `\Gin@extensions` is pdftex.def's list under any driver; the driver file read last decides: of 651 `[dvips]`
    papers in 28,439, 3 ship an eps beside a pdf or png of the name, and the one that TeX runs with `[dvips]` (1801.10243) takes its
    PDFs, since color loads pdftex.def after `[dvips]{graphics}`: seeding dvips.def's list from the option was tried and taken back; 1
  - PDFIMGRES-MID — [post] `\pdfimageresolution` set in the text also sizes the images placed before it on the page (box 200.75pt, 64 px
    for 267): post reads one value for the document; set in a group, neither size is right. No paper found, all set it in the preamble; 1
  - SVGEXTENSION — [binding] `\includesvg[svgextension=dia]{x}` (svg.sty; also `extension=`, `ext=`) is read as `x.svg`; no paper found; 1
  - SPBEGINTHEOREM — [theorem] a paper that redefines the Springer classes' `\@spbegintheorem` or `\@spopargbegintheorem` keeps the
    class's head (0903.3591); 1
  - MAKEBOXIMG — [boxes] the image of `\makebox[\linewidth][c]{\includegraphics…}` or a `\framebox` with a width stands at the
    left of its box (1808.06649 Figure 4.1; 2401.03693): ar5iv.css sets `.ltx_graphics` as a block. Fix: `ltx_centering` on it as the box is
    built (sect12.rs), as `\lx@adjbox@center@images` does for `adjustbox{center}`; 1
  - ALIGNGROUPEND — [boxes] `\centering` or `\raggedright` in a group that ends before its paragraph does nothing in TeX: `{\centering x}`
    alone in a minipage or a `text width` node stands at the left, `{\raggedright x}` in an `align=center` node is centred; we (and Perl)
    apply the switch; 1
  - CENTREDLIST — [boxes] `{center}` and `\centering` mark a list `ltx_centering`, so its items are centred in the page; TeX sets them at the
    left (latex.ltx:15888 `\@trivlist`). Perl the same; TikZ nodes do it right (`tikz_sty.rs` `centre_node_paragraphs`); 1
  - CENTRELOST — [boxes] an inner `{\raggedright …\par}` takes the centring of the whole box: in a minipage with `\centering aa … {\raggedright
    cc\par}dd` neither `aa` nor `dd` is centred (`apply_aligning_context`, latex_constructs/mod.rs, clears the one saved context); 1
  - LISTINGBLOCKFIRST — [binding] a list, a code listing or a float right in an `{algorithmic}`, in no line, errs once each (`<ltx:enumerate>`
    isn't allowed in `<ltx:listing>`; content kept): it needs a line and an inline-block, two steps the model cannot open (2508.07067, 1312.5555); 1
  - LISTINGPARBETWEEN — [binding] text after a blank line between two `\STATE`s joins the line above (`\STATE one`, blank line, `two`: a row of its own
    in the PDF); algorithm2e's `\par` ends the line, ours only the paragraphs before the first `\STATE`; synthetic, no paper known
  - CENTREDPICTURE — [css] a centred picture alone in a `p{}` cell, or two pictures on one centred line of a minipage, stand
    at the left under LaTeXML.css; a display formula in a `text width` node pushes the text below it out of the frame; 1
  - NATCITEXHOOK — [binding] code a document adds to `\NAT@citex` does not run at `\cite` or `\citet`, which do not call it:
    `\pretocmd{\NAT@citex}{\global\iclrhascitationstrue}{}{…}` (2609.40030's preamble.tex:57); 2
  - NATAUTHORPAR — [binding] an own command over `\NAT@citetp` with `\NAT@ctype` 1 and `\NAT@partrue` prints "(Knuth" for "(Knuth)"
    (acmart.cls:495's `\citeA`, 1607.03445; the acmart binding has its own); 1
  - SHORTCITEUNDEF — [binding] `\@ifundefined{shortcite}` under natbib finds our stand-in defined, where TeX finds none, so
    `\@ifundefined{shortcite}{\let\shortcite\citeyearpar}{}` keeps the textual form. Synthetic; `\newcommand`, `\providecommand`
    and `\NewDocumentCommand` take the name; 1
  - HYPERCITE — [post] a citation inside `\hyperlink{cite.k}{…}` loses its link to the list to the outer, dead one.
    Synthetic; 1
  - NATSUPERPRENOTE — [binding] in natbib's `super` mode `\citet[see][p. 3]{l}` prints "see Lamport et al. 2, p. 3" for
    pdflatex's "Lamport et al.see2, p. 3"; and `\@namedef{cite }{…}` has no effect. Synthetic; 1
  - PERPAGESTART — [binding] perpage.sty's start value (`\MakePerPage[2]{footnote}`, its manual's "start off with a dagger"),
    zref-perpage's (`\zmakeperpage[2]{footnote}`) and `\MakeSorted{figure}` (1 Warning; source order is right) are not read; no
    paper seen; 0
  - PTPTEXMARK — [binding] ptptex.cls steps a counter of its own (`f@@tn@te`) for its marks, ours prints ")" for "†)"
    (hep-th0502229, 1012.2667, nlin0606030); 1
  - TITLENOTECOUNT — [binding] cas-dc and cas-sc start the notes at 1 again after the title, ours count on from the title's; no paper
    traced; 0
  - CELLENDGLUE — [tables] glue at the end of a table cell (`\includegraphics{a}\qquad\qquad &`) is dropped, so an image's side labels
    stand on its neighbour; 1508.05445 Fig. 1; 1
  - TURNEDBRACE — [boxes] a turned `\underbrace{\phantom{…}}` in a picture stands far too high (1010.3051 Fig. 11, over
    Proposition 3.5), a turned formula about 5px (1010.6236 Fig. 4); 1
  - MULTIBIBUNITS — [binding] multibib's `\cite<suffix>` cites into the main list unit, so each list holds every work
    (`index-bib/bst_multibib_two_styles`); 3
  - ELSARTSEP — [binding] elsart, arximspdf, arxbj, pasj00, revtex4 and ifacconf papers type the same "," and "and" between their `\author`
    calls, still a stray paragraph: call `names_line::take_names_separator` there; 0705.1678, 0707.1142, 0805.3814, 0812.2506,
    0910.3821, 0809.4297, 1102.5241, 0705.3172, 1102.2108, 1701.08668; 1
  - IOPEADPLACE — [frontmatter] an iopart address no name spells, whose mark exactly one author bears (`\ead{$^*$anant@…}` with
    `$^{a,*}$` on one name), stays on a nameless creator; the mark could place it (`place.rs`, `resolver/post.rs`); 1202.5391; 1
  - IOPEADAT — [frontmatter] an iopart `\ead` list of addresses written without an `@` (`$^*$jz[at]cecs[dot]cl`) is not split, so an inner
    mark stays (`\lx@split@addresses`, `defs/general.rs`); hep-th0605186; 1
  - IOPEADUNDERLINE — [frontmatter] an underscore drawn as an underlined run of spaces (`j$\underline{\,\,\,}$inoue@…`) keeps its
    dollars in the address (`iopart_support_sty.rs` `\lx@address@printed`); physics0606068; 1
  - EXPLMSGCOUNT — [kernel] expl3's `\msg_warning:nn` and `\msg_info:nn` only write to the terminal: a package's own Warning is in no
    log line and not counted (siunitx's `\sisetup{abbreviations}`; its removed options and overwritten columns are sent through LaTeX
    by the hooks). The general cure is `\__msg_…` to our logger; it needs its own A/B, as every expl3 package's Warnings then count; 1
  - SIXOPTIMISE — [perf] reading siunitx.sty costs 1.3 G instructions a document that loads it and about 2.5 times the old binding's
    cost a number or quantity (whole papers: +5.8 % to +96 %, the most 2304.09409, 12.7 to 25.0 G; none without siunitx); both are
    TeX's own macros run by the gullet, none of the hooks'. READFAST took 7.7 % off a short siunitx
    document. A dump of the package read once would take the load away; 1
  - SIXUNITSINQTY — [binding] a `\unit{…}` inside `\qty`'s unit (`\qty{5}{\unit{\kilo\metre}\per\hour}`) keeps the ink and the outer
    unit's names, not the inner's `ltx_unit` (2311.08820, 3 of 41 names; 1411.1802, 2508.18204); 1
  - OPENBRACKETPAD — [post] a stretchy fence with a negative padding (`\left(\kern-14pt`, qbordermatrix,
    kbordermatrix) goes into an `<mpadded width="0em">`, whose `<mo>` no longer stretches with the matrix beside it:
    2110.03356 (8), 1110.5305 (3) show a small "(". Main alike for kbordermatrix (2101.09605); 3
  - PREVGRAFPEN — [kernel] a negative `\penalty` in a paragraph ends no line of the `\prevgraf` estimate, and
    `\lastpenalty` does not find it (OXIDIZED_DESIGN_DIVERGENCES #419): Paul Taylor's 1990 diagram macros mark an
    arrow's cell that way (0805.0686), so its arrows stand in their cells and do not reach the objects; 2
  - PEELDISPLAY — [kernel] a loop that peels a `\vbox` with `\lastbox` stops at a display: text, display, text are
    three boxes in TeX (tex.web §1205: the display's box, glue and penalties are items) and one here. v0.8.2; 2
  - NATALIASSORT — [bib] under natbib's `[sort]` the keys of `\citetalias{b,a}` stay as written: their numbers are known in the
    post stage, which sorts inside one `ltx:bibref` only (1609.08395, astro-ph0407559); 1
  - ACLLATERCITE — [binding] acl2010, acl2012 and naaclhlt2016 set "(A, 2008; B, 2011)" with their own `\@citex` and `\@cite`
    over the kernel's `\cite`, ours prints "[A, 2008, B, 2011]" (1506.04334, 1601.06068, 1706.00374); CITELEAF's option D; 2
  - KLUWERCITE — [binding] kluwer.cls's `\cite{b1,b2}` prints "(Brill, 1992; Brill, 1994)" (its :2127-2129), ours
    "(Brill, 1992, 1994)" with natbib's comma. Synthetic; no change in 30 census papers; 1
  - SUPERCITEPALIAS — [bib] under natbib's `super` style `\citepalias` is raised in pdflatex, ours stands on the line, and its
    note prints ", p. 2" for " p. 2". Synthetic; 1
  - ACRONYMOPTIONS — [binding] acronym's `nolist` still prints the list and `printonlyused` the unused entries. Synthetic; 1
  - OVERLAYACCENTS — [math] `\middlebar`, `\middleslash` and `\strokethrough` of fdsymbol and MnSymbol stand above their letter,
    in TeX they go through it. Perhaps the combining character in the letter's own token. Synthetic; 1
  - VERSEOPT — [binding] verse.sty's `\begin{verse}[5cm]` and `\\!` (LaTeXML issue 2647; one paper); 1
  - EXAMPOINTS — [binding] the exam class's "(5 points)" (LaTeXML issue 2703; no paper); 1
  - AUTHORFAMILYFIRST — [frontmatter] `\author{Smith, Joe \and …}` makes one person of family and given name (LaTeXML
    issues 1648, 2251); a judgement call; 1
  - SVGNESTCLONE — [post] the SVG step clones a picture's subtree for each picture inside a picture
    (`latexml_post/src/svg.rs:950`, `document.rs` `clone_subtree`), so nested pictures grow the page out of memory:
    1401.7561's core XML (47 MB, 88 pictures left to it) ends at 8 GB in `Fatal:oom:alloc_failed` and no page. Before
    LOSTDOC the paper aborted in the build. Fix: convert the inner pictures first, or move the subtree; 1
  - BOXNESTQUAD — [digestion] printing `n` boxes put back into one register is quadratic in the build: `\box1\kern0.001pt`
    nested 30,000 deep takes 24 s (its output is 412 bytes), and with a `\vbox` a level the hierarchical `xml:id`s make
    433 MB of XML at 12,000 and, at 30,000 under 8 GB, two `Fatal:` lines (`Timeout:MemoryBudget`, `oom:alloc_failed`),
    exit 137, no output and no log. Synthetic; 1
  - LIBMARPAABORT — [math] libmarpa calls `abort()` when it is given no memory: the process ends without a Fatal line;
    a fix is in the fork (an error code through marpa-asf); 1
  - LIBXMLNULL — [kernel] rust-libxml ignores the NULL of a failed attribute or text allocation (the node is written
    without it, no message), and `common/xml.rs:260` panics where no XPath context is given; a fix is in the crate; 1
  - CUTFILE — [post] a write that fails part-way leaves a cut file over the older one: 100 sections to `doc.xml` on a full
    disk (a 40 KB file limit) leave 40,960 bytes. Fix: write beside it, then rename (`latexml_post/src/writer.rs`); 1
  - LOGUNWRITABLE — [post] a `--log` that cannot be written (`--log=/proc/nolog/doc.log`) ends the run in a bare `Error:`
    line, exit 1, no `Fatal:` and no verdict (`bin/latexml_oxide.rs`, the `?` after `write_output_segments`); 1
  - SPILLTWICE — [kernel] a document whose spill failed, or whose last session ended in a Fatal, and whose page then
    cannot be written prints two `Fatal:` lines, and the verdict says "1 fatal error": the report holds one flag for a
    session; 1
  - TIMEOUTNOPAGE — [post] a document whose time runs out in the digestion (two sections, then an endless `\loop`, under
    `--timeout=4`) keeps none of its text: the XML is a bare header, the digested boxes not taken back
    (`digest_internal`, "not recovering"), and there is no HTML page, as post's first check of the same deadline stops it
    (`post.rs`, `run_phase`); the build before LOSTDOC wrote the bare core XML into the page. A joined submission whose
    last file loops loses the page of the others too. Fix: keep the digested boxes, and leave post a share of the
    time; 1
  - JOINXMLFIRST — [cli] `ok.xml s1.tex --dest=o.html` drops `s1.tex` without a word (exit 0): only a TeX main file is
    joined; 1
  - XMLNOTUTF8 — [post] a `.xml` source that is not UTF-8 prints U+FFFD in the page and says "No obvious problems" (to
    EPUB it is a Fatal); 1
  - MAINSESSIONLOG — [cli] a main or restarted session that cannot start exits 1 without writing the log
    (`bin/latexml_oxide.rs:1363`, `:1494`). By reading only; 1
  - UNTEXNOFATAL — [post] `--format=tex`: a digested list that cannot be written back is status 3 without a `Fatal:`
    line (`converter.rs`, the `OutputFormat::TeX` arm). By reading only; 1
  - ALTAFFILCOUNTER — [frontmatter] `\altaffiltext{\theaddress}{…}` is labelled by the macro's name, not the number it
    prints, so `\altaffilmark{3}` misses it (`aas_support_sty.rs` `altaffil_markup`); constructed, 1105.1960 has the
    note with `\ref` marks; 1
  - PASJOWNMARK — [frontmatter] papers whose own `\altaffilmark` is a superscript: their affiliations are not read;
    2302.04454, 2302.09782; 1
  - PASJMARKCOMMA — [frontmatter] pasj00: the name after `\altaffilmark{…}$^,$\altaffilmark{…}` on a line of its own
    becomes an affiliation; constructed; 1
  - REFKEYOUTSIDE — [frontmatter] `$^{\ref{1}}$` over hand-typed lines `$^1$Lab` in the author block, the `\label{1}`
    in the line or outside it: the number is known only in post, so the lab stays unpaired; constructed; 1
  - REFLABELROUTES — [frontmatter] authblk's `\author[\ref{a}]`, `\labelcref` as mark and label, pasj01's `\ref`
    marks: the affiliations go to nobody; `\altaffiltext`'s label argument is never run (a `\stepcounter` in it);
    constructed; 1
  - TITLEREFMARK — [frontmatter] `\title{T\altaffilmark{\ref{a}}}`: the note `\ref{a}` names goes to an author, not to
    the title, as `\altaffilmark{1}`'s does; constructed; 1
  - CALCELLFAM — [math] `{\cal\begin{array}{c}A\end{array}}` prints 𝒜 in the cell; TeX starts each cell with `\fam=-1`,
    an italic A; constructed; 1
  - CYRMATHALPH — [math] `\DeclareMathAlphabet{\mathcyr}{U}{cyr}{m}{n}` prints Latin letters: no glyph map for the `cyr`
    family (1208.5912); 1
  - INDEXMATHKEYWORD — [post] `\index{${\cal F}$-set}` gives the page's `keywords` "-set", without the formula; 1
  - TABBOXBRACE — [alignment] a box that a cell's `}` leaves open in `{tabular}` or `{longtable}` (`a } \hbox{x & b
    \\`; pdflatex 0 errors) gives 8 or 9 Errors and an empty document: alignment.rs `end_column` closes a `{` only,
    not a box; synthetic; 3
  - EQNTWOBRACES — [alignment] `1 }} & = & 2` in `{eqnarray}`: 10 Errors and an empty document; pdflatex 2 errors, all
    kept; synthetic; 3
  - TEMPLATEGROUPEND — [alignment] a cell's `}` that closes the template's `{` ends no font switch, `\over` or style
    (`u&=\bf a}b+w^{z` in `{aligned}` sets b and w bold, `u&=a\over b}+c{` is a/(b+c)); a cell that begins with the
    `}`, or `{aligned}` with such a cell in a `\frac` argument, gives 1 or 2 Errors, pdflatex 0; synthetic; 1
  - FRAMEPICBOX — [binding] `\frame` in a `\parbox` or minipage inside `{picture}` draws a nested picture over the
    words after it (`\put(0,0){\parbox{3cm}{one \frame{y} two}}`): text there is no longer the picture's; synthetic; 1
  - MAKEBOXPICSIZE — [binding] `\makebox(10,10){A}` outside a picture has its text's size, not 10 by 10 units, so in
    `\frame{…}` the "A" stands outside its frame; synthetic; 1
  - TEXTEGROUP — [engine] `\text` (or `\textrm` with amsmath) given an `\egroup` for its argument in a display takes
    in the rest of the document: `\[ g^\bgroup\prime\text\egroup{T} + h \]`, so `g'^\text{T}` too; pdflatex has 3
    errors and a whole page. No use in 20,000 papers; 1
  - ABLKGLUED — [binding] under authblk a star glued to a number, `\author[1$\star$]`, is not shown on the name, without a
    Warning; with a space, `[1 $\star$]`, a Warning (2601.15665, 2409.16655, 2510.22250; 2607.19812); 1
  - ABLKSUPKEY — [binding] authblk keys written as formulas, `\author[$^{1,2\star}$]` with `\affil[$^1$]`: the affiliations
    are the block's, no author's (2312.15860); 1
  - ABLKNAMES — [frontmatter] names on `\\` lines with `(1)` marks in the text are read as affiliations: one author gets all
    six institutes, the others rows of names (esapub.cls, astro-ph0404596); 2
  - ABLKBLANKAFF — [binding] authblk: `\affil[ ]{Equal work of all}`, which the PDF prints unmarked under the list, goes to
    the last author; 1
  - ABLKPREAMBLE — [binding] authblk's code pasted into the paper's own preamble loses every affiliation without a
    Warning; 1
  - DELETEDCWD — [cli] a run whose working directory was deleted ends in `Fatal:panic`, also when every path is absolute; 1
  - CSSNAMECHARS — [post] a `--css` name with `#`, `?` or `%41` gives a link that leads nowhere (Perl alike); 1
  - ROBUSTREST — [kernel] what LaTeX makes robust and ours does not (census `red_tests/ROBUSTCS/robust_census.py`: 114
    of 245 names are left, 173 on 75614ba91d6). Macros that show their body: `\title`, `\author`, `\date`
    (`red_tests/ROBUSTCS/sectioning-frontmatter/robust_title_and_date_kept_in_a_macro.tex` is red: 1 Error, the date
    is lost; 1202.4064, 2608.10722 and 2409.16981 redefine them), `\(`, `\)`, `\[`, `\]` (math0607389), the `\sin`
    family, `\dots`, `\cases`, `\matrix`, `\pmatrix`, `\AtBeginDocument`, `\AtEndDocument`, `\pushtabs`, `\poptabs`,
    `\kill`, `\oldstylenums`, `\dotfill`, `\hrulefill`, `\TextOrMath`, `\UseTextSymbol`, `\showhyphens`. 57 primitives
    and constructors (`\linebreak`, `\mbox`, `\frac`, `\hspace`, `\rule`, `\emph`, `\TeX`, …) print the robust
    `\meaning` but stay put under one `\expandafter`: only a package that wraps them by that step sees it (lineno's
    `\@LN@changevadjust`: a Fatal, pdflatex 0 `!`); a robust one also needs `alias =>` its outer name; 2
  - PRECLASSCOPY — [kernel] a copy made before `\documentclass` without a preload (`\let\x\!`) is plain TeX's command:
    `\ifx\x\!` is false after the class, true in pdflatex, whose format is LaTeX from the first line. No paper known;
    1
  - UNEXPHASH — [kernel] a name `\let` to `#` inside `\unexpanded` in an `\edef` becomes a parameter: `\let\h=#
    \edef\x{a\unexpanded{\h 1b}}` holds `a#1b`, pdflatex `a\h 1b` (`read_balanced_with_close` doubles only the explicit `#` of a
    `DEFERRED_COMMANDS` expansion before `pack_parameters`); no paper known; 1
  - SIXINTENT — [post] siunitx 3.6 hands `\MathMLintent{:unit}{…}` the ink of a whole unit, which a MathML `intent`
    could carry from our `ltx_unit` and its meaning (`5 * kilometer`); siunitx names no unit there, so the names must
    stay ours; 1
  - SIXSPANISHVALUE — [math] under babel's Spanish, whose math period prints a comma, the value of `\num{1.5}` is
    written `1,5` (`\lx@symbol`'s `meaning` is read as math; every siunitx, MAIN1586 too); 1
  - SIXRAWDOT — [math] under babel's German, `\num[parse-numbers=false]{1.5}` reads as the number 15: the period is
    taken for a separator of groups, also in the printed branch of a plain `\ang{12345.5}` (MAIN1586 too); 1
  - HOOKTITLELOOP — [frontmatter] a class whose `\@startsection@hook` runs `\maketitle` and whose own `\@maketitle`
    holds a `\section*` still ends in a Fatal (Stomach:Recursion): the refused `\maketitle` never disarms the hook
    (synthetic, no paper; pdflatex 0 `!`); 1
  - BIBINITEM — [bibliography] `\bibitem`s in an `{enumerate}` inside another list's `\item`, a heading between them:
    3 Errors, the bibliography stays in the item (synthetic; pdflatex 0 `!`); and a heading before the first
    `\bibitem` of an `{enumerate}`: 1 Error, the section in the list; 2
  - WLOGMUTE — [kernel] `\wlog{hello}` in LaTeX leaves no line in the log (`latex_constructs_rust_only.rs:864`, a no-op);
    pdflatex writes it, and `plain_base.rs:308` does for plain TeX (Perl plain_base.pool.ltxml:200); 0
  - NAMELF — [CLI] a main file whose name holds a line end is not found; synthetic; 0
  - FFSCRIPTFRAC — [css] in Firefox under LaTeXML.css a fraction inside an index, in `\scriptstyle` or in a small text
    keeps at least 10.67px (2006.06676 A2.F22, 7.8px in Chrome); 32 letters of 535,447 on 46 pages; 1
  - MEMSTOPTAIL — [robustness] after the memory stop a streaming run grew by another 520 MB before its partial file was
    written, and the hard limit ended it without output: once in six macOS runs of
    `115_streaming_cli::streaming_flag_is_byte_identical_and_fatal_contract_holds`, never on Linux; 1
  - MATHSIZEFAMFF — [html] Firefox drops a `mathsize` on a letter with its own font family (hep-th0407277); emit it on
    an `<mstyle>` around the letter; 1
  - FMCALLPLAIN — [frontmatter] an affiliation whose text holds a superscript after `\\` is written as plain text, its
    mark lost, with a Warning (2310.14601, 1 of 616 papers); 1
  - SIXTIGHT — [binding] `tight-spacing` sets no closer `×` and `±` (named by 21 of 1,872 siunitx papers); 1
  - SIXPOWERTWICE — [binding] `\abs{\num{-3.2e4}}` prints its power a second time, after the bar; 1
  - TABBINGCENTER — [alignment] a `{tabbing}` inside `\centering` or `{center}` is centred as a table; TeX's lines are
    `\linewidth` wide, so it stays at the left margin (36 of 162 papers with a tabbing have one of the two just before
    it); ours and Perl's; 1
  - TABBINGBOX — [css] a `{minipage}` narrower than its `{tabbing}` keeps its width and the tabbing scrolls in it; TeX's
    lines are boxes and widen the minipage with its frame (1608.02148 Algorithm 1, 1104.3947). At 390 px such a tabbing
    runs past the window in a table cell (1607.02238); 1
  - CAPOFSUBTYPE — [captions] `\captionof{table}` after `\captionsetup{subtype}` in a figure prints "Table 2: Odd" and the
    next figure is "Figure 5"; pdflatex errs and prints "(a) Odd", "Figure 4"; no paper seen; 1
  - BLXBYTEFIELD — [bibliography] under kotexutf or CJK an accented letter of a `.bib` field is read as a byte: `note={São note}` prints
    "S⮮ote", with or without biblatex; 1
  - BLXCONDDECL — [bibliography] a declaration inside a test in a style file is not seen: ieee-alphabetic.cbx sets
    `maxalphanames=4` in `\ifcsdef{blx@backend}` (2 labels of 2204.10708); 1
  - BLXHEADCITE — [bibliography] a work cited only by a `\fullcite` in a running head is not listed, as the head is never set
    (2109.08539); 1
  - BLXBCFREST — [bibliography] what no paper of 793 needs is not read: `\citecount`, xdata, `\DeclareUniquenameTemplate`, the
    padding, case, `varwidth` and `\namessep` of labels, `\DeclareSortTranslit`, a decade `date={193X}`;
    the order is Unicode's root one, not `sortlocale`'s; 1
  - BLXBIBERQUIRK — [bibliography] two readings of biber's we do not copy: `\^{\i}` keeps its dotless i and sorts apart from an i
    (2512.18230), and "yang, lin", all in lower case, has no family name and sorts by "lin" (2606.19883); 1
  - BLXPOSTONLY — [bibliography] a list made from a saved XML (`--whatsin=xml`) has Perl's order and `[1]`: the XML holds no
    record of the options; write them on `ltx:bibliography`; 1
  - BLXCITEREST — [bibliography] citations that no paper of 322 needs: the year of a label is ours (`date={2018-13}` is "n.d." in
    the PDF, `2019/2020` prints "2019c"), `shorthand={KIM}` in an author-year style, `\citeauthor{x}.` after "et al." prints two
    full stops, a `\cite` in `\foreignlanguage` takes that language's words (biblatex only follows `\selectlanguage`), a list
    in Greek babel under pdflatex reads element names as Greek letters (25 Errors, as before); 1
  - LABELOWNMACRO — [xref] a `\label` the document redefined is still taken for LaTeX's right after `\caption`, so a prefix
    it adds is lost there (none of 11 such papers is damaged). Running it loses 1602.03828's labels: up to TeX Live 2022
    hyperref put LaTeX's `\label` back at `\begin{document}` (nameref.sty:93-150); 1
  - BIBPREAMBLEHEADING — [bib] a heading in natbib's `\bibpreamble` gives two Errors and prints twice (synthetic); 0
  - OMITPEEK — [alignment] the search for `\omit` expands a cell's head before the cell's group is open (tex_tables.rs), so icomma's `\futurelet` acts outside it (2606.08359); 0
  - FORESTTIMES — [graphics] a forest tree that pdflatex draws in Times gives "Dimension too large", as it does with Computer Modern: our node sizes are Computer Modern's (2605.18623); 0
  - MULTLINEDSCALE — [math] `{multlined}` in a `\scalebox` inside a formula gets no formula of its own (mathtools_sty.rs; 2606.05820); 0
  - ELSEAFTERARG — [frontmatter] `\if…` whose true branch ends an argument of `\IEEEauthorblockA`: its `\else` and `\fi` arrive alone, two Errors (2606.17718); 0
  - IEEEPREVBLOCK — [frontmatter] `\if@IEEEprevauthorblockincol`, a switch of IEEEtran.cls that shipped classes read, is undefined (2606.21680, 2605.02553); 0
  - FIGINLINEPAIR — [css] two images of .4 set in a line of text stand one above the other on a phone, as before; 1809.05332 S1.F3; 1
  - FIGPICFOLD — [figures] a TikZ drawing in a `\resizebox`, in a box of its own, does not fold: under LaTeXML.css it keeps its
    pt size, stands up to 55px above its box (its transform is for TeX's 10pt, its `em` is 16px) and is wider than a phone;
    2110.02178 S1.F1, 1705.07115 S1.F2, S5.F5, 2406.02745 S4.F2; 1
  - LONGIFX — [expansion] `\ifx` of a `\long` macro and one that is not, with one text, says "same"; TeX compares the prefix too
    (tex.web §507); 1
  - PURIFYBYTES — [kernel] `\text_purify:n {\'a}` gives undefined active bytes: expl3's `\c__text_purify_…_tl`
    constants (expl3-code.tex:38834-38880) are made at format time by the 8-bit `\codepoint_generate:nn`, and
    `latex_constructs_rust_only.rs:1505-1580` replaces only the generator; `\DTLifAllUpperCase` and
    `\DTLGetInitialLetter` then loop (datatool's manual, examples 027 and 050; no arXiv paper); 2
  - DTLCURRSUM — [binding] `\DTLaddall` under a redefined `\DTLcurrCodeOrSymOrChar` prints `4.00 £` for `4.00 GBP`
    (datatool's manual, example 044); 1
  - BLXREADING — [binding] style `reading` loses the abstracts and the entry headings (biblatex's example 80); no
    paper; 1
  - NESTEDGROUPROWS — [figures] `{\centering{\centering A\hfil B}}` sets both images on one line in TeX, two rows here; the
    same for a group that ends in `\vspace` or `\medskip`; no paper; 1
  - OUTERALIGNLOST — [figures] TeX stacks the two images of `\centering {\centering A}\hfil B`, we set one row: the end
    of the inner group drops the outer alignment; no paper; 1
  - SUBDIRCLASS — [loader] `\documentclass{nmd/article}`: a class the paper ships in a folder of its own is taken for
    the standard class of that name, its own file unread (1904.04628: 402 Errors); 1
  - BYTETIE — [encoding] under CJKutf8 a capital with an accent, or `ß`, before `~`, `«` or `»` becomes one wrong
    character (`Strauß~\cite{a}`; `document.rs` `byte_mouth_pending_tail`; 0 of 233 CJK papers); 1
  - BIBINPUTENC — [bibliography] a `.bib` in the document's latin2, latin9 or cp1250 is read as latin1: `Łó` prints
    `£ó` in the list, right in the label (2609.34248; 1 of 5,000 papers with inputenc); 1
  - BYTEREADERS — [encoding] with CJK loaded, 8-bit input set up by something other than inputenc (`rtkinenc`, a
    document's own `\catcode` and `\def` of the bytes): text of ours read back (a bibliography label, `\scantokens`)
    prints `LÃ³p` for `Lóp` (`mouth.rs` `spell_as_bytes`; ask whether the byte's own definition still hands it on); 0 of
    36,000 papers load `rtkinenc`; 1
  - ACMCOPYKEYWORDSNAME — [binding] an acmart copy whose author changed `\keywordsname` keeps the class's word (1 of 130
    copies, 2512.08025); 0
  - IMSARTBAACKS — [binding] imsart's `ba` layout heads `{acks}` with `\acknowledgementsname` whatever the argument; ours
    prints the argument; no paper seen; 1
  - SVJOUREPJACK — [binding] svjour `[epj]` sets `\ackname` empty; ours keeps the class's word; 1
  - OMNIACKWORD — [binding] the contributed bindings over OmniBus that set no word of their own still print its
    "Acknowledgements"; each needs its class's (`word_of_class`); 2
  - AMSREFSBIBCASE — [bib] a `.bib` read through amsrefs with amsxport prints "Graphs and trees: A survey" in the PDF, ours as entered (`amsrefs_sty.rs` sets `asis`); no paper seen; 0
  - BABELBIBCASE — [bib] babelbib's 25 styles write an article's title twice, `\btxifchangecase{recased}{as entered}`, and the language's file chooses; ours takes the second, which apacite's `\APACrefatitle` typesets. None of 852 papers with a `.bib` and no `.bbl` uses one; 0
  - ENDXTWICECONSTR — [engine] an environment that is one constructor still ends its group at `\endX`: `\begin{quote} …
    \endquote\end{quote}` gives two Errors where TeX is silent (in 11,572 papers no `\endX\end{X}`), and a box a hook
    opens around it is lost (QA47REB); an `\endthm` before an open `{center}` hides that one's Error
    (environment_group.rs:207: end only what this `\endX` began); 2
  - THMHOOKTCB — [binding] `\AtBeginEnvironment{thm}{\begin{tcolorbox}}` with its end hook: 1 Error, pdflatex 0; 1
  - THMOPENATEOF — [engine] a file that stops inside a theorem gives no message, pdflatex 2 `!`; 1
  - EMPTYSIZESTREAM — [engine] 2510.26552 streamed and not differ by empty `fontsize="207%"` texts in table cells; 1
  - KEEPXMATHLINKS — with `--keepXMath` a `\ref` to an equation, item or row label in a box of a formula links to an id the
    page lacks (`$a\quad\parbox{6em}{\begin{equation}\label{e}c\end{equation}}$ \ref{e}` gives `#p1.m1.3`); S
  - CMMLPGFIDS — `--pmml --cmml` (and `--cmml`) repeats the pgf ids of a drawing in a formula, once per copy
    (`$\tikz{\shade[ball color=red](0,0)circle(.3);}$`: `pgfsh2` twice); S
  - TOCCAPTIONCITE — a citation in a formula of a caption is "Cited by" the formula of the caption's list-of-figures copy,
    which no page shows (`\caption{C $x_{\text{\cite{m}}}$}`: `#S0.F1.m1`; so on main before #1643); XS
  - DOCMUTEBEFORE — `env/document/before` does not run at a docmute file's `\begin{document}` (`docmute_sty.rs` skips the line); XS
  - WEBOFCMAIL — webofc prints an address's babel shorthand as typed, the binding typesets it; reading it as typed makes the
    frontmatter content check warn twice; XS
  - MAILLIGATURE — a class's e-mail address is typeset with ligatures and groups: acmart `\email{g--h@c.de}` prints
    `g–h@c.de` (the PDF `g--h@c.de`), `{e,f}@c.de` loses its braces, `~{}` prints `˜`; bmvc2k the same dash; XS
  - MAILSHORTHANDWARN — acmart under `[french,ngerman]{babel}` with shorthands in `\email{…}`: the text is right, but the
    frontmatter content check warns twice; XS
  - ENUMRESUMETHEOREM — enumitem's `[resume]` goes on from a list inside a theorem; S
  - STREAMNOTE — with `--streaming` a late `\footnotetext` can stand apart from a mark already written out; S
  - FOTALLBOX — a picture label whose box is taller than its text (`\ht` raised) is centred in it by the stylesheet, where TeX
    sets it from the top; XS
  - LOGSHARED — runs that share one explicit `--log` mirror into it together, as the lock's answer is not asked; their final
    logs could mix; XS
  - REFTITLEITEM — the link title of an item in an aligned row reads "item 1In 1 A", without a separator; XS
  - PREVGRAFSET — in a paragraph `\prevgraf=5 \the\prevgraf` gives 0 (tex.web §422), and a `\par` that ends an empty
    paragraph overwrites the value set; S
  - OOMTWOFATALS — an allocation failure during a claimed exit prints a second Fatal: `--max-memory=300` under
    `ulimit -v 1300000` on a doubling `\edef` gave `Fatal:oom:rss` then `Fatal:oom:alloc_failed` on stderr (1 run of 12; the
    log holds the first only). Both allocation hooks should wait (bounded) for a claim another thread holds before they
    print; touches `cortex_worker.rs`; S
  - STDERRSTUCK — a timed-out run whose stderr is a pipe nobody reads never ends, and its log lacks the Fatal (also before
    this branch): the watchdog's `write_stderr_unlocked` blocks in `write(2)` ahead of the log hook and the sweep, and no
    thread is parked to end it. Bound that write (poll the descriptor for at most `PRINT_GRACE`) or close the log first.
    A signal does end such a run (`a_signal_ends_a_run_whose_breach_is_stuck`); S
  - OOMLINEFIRST — both allocation hooks print their Fatal line before they claim the exit (`latexml_oxide.rs`
    `try_remove_registered_paths`), so a logging thread can print between the two; claim first. By reading, not seen in 11
    runs; XS
  - MIRRORSTALE — by design an archive run removes a file named `<archive>.latexml.log` that is neither the `--log` file,
    a link, nor a file with a second name, as a stopped run's mirror: `echo MINE > p.zip.latexml.log; latexml_oxide
    paper.tex --dest=p.zip --log=other.log` loses MINE. To keep a user's old log there, remove only a file that begins
    as our log does; XS
  - PICTEXDOTSPACE — [pictex] a raw-read PiCTeX picture inside `\hbox{\beginpicture … \endpicture}` has whitespace
    text between its dot boxes, a space between the spans in HTML; pdftex's `\showbox` has no glue among the repro's
    1,829 dots (1407.5206; repro `graphics-tikz/pictex_dots_apart_by_whitespace_in_an_hbox.tex`); 1
  - GLBFN-d — revtex4-1's APS table (aps4-1.rtx:71-90, `\else` for `\or`) prints junk past its eighth mark in the PDF, with 23 TeX errors a
    note; ours is one "Counter too large" a note and Perl's marks. A class built on the REVTeX binding (aastex) keeps the kernel's table; 1
  - GLBFN-e — the shared title notes of REVTeX take their marks from the kernel's nine (`frontmatter/shared_notes.rs`), not the society's
    table: a sixth shared note reads `‖` where the PDF has `∗∗` (not probed against a paper); 1
  - GLBFN-a — the REVTeX table is chosen by the document class's name: a class that loads REVTeX itself (a wrapper
    `\LoadClass{revtex4-2}`; emulateapj on revtex4-1; aastex 6.x and 7.x, whose own tables differ) keeps the kernel's nine; 1
  - GLBFN-b — past revtex4-1's eighth mark each note is one Error and takes the kernel's mark, which repeats an earlier one
    (note 9 reads as note 8, note 10 as note 6); the PDF prints the rest of the table at once, with 23 TeX errors a note; 1
  - GLBFN-c — `\the\every@math@size` is not run by `\glb@settings` (Perl's empty one neither), nor on a size change; its users are
    amsgen, exscale, mathpazo, mathptmx, eulervm, ccfonts, subdepth, delimset; 1
  - MATHSIZEGROUP (before this change too) — after `{\mathversion{bold}\large $a$}` the sizes `\tf@size, \sf@size, \ssf@size` and
    `\glb@currsize` read `12, 8, 6, [12]`; pdflatex restores `10, 7, 5, [10]` (latex.ltx:12629-12637 `\restglb@settings`); 1
  - HUGESIZE (before this change too) — `{\Huge\f@size}` in article reads `29.8` (`fontsize="298%"`); pdflatex `24.88`; 1
  - REVTEXTABLENOTEMARK (before this change too) — `\footnotemark[6]` in a REVTeX table float prints `f` in the PDF, `6` here; 1
  - LOOPFNSIZE2 — two papers keep `Fatal:Timeout:PushbackLimit` (2010.09712 at `independence.tex; line 112`,
    2012.04603 at `_main.tex; line 176`): the reader is our `\MakeLowercase` / `\MakeUppercase` on a raw size command
    that is not robust (aistats2021.sty:442-443 `\def\LARGE{\@setsize\LARGE…}`; titlesec's `\MakeUppercase` format over
    `\small{\texttt{…}}`). Minimal: `\def\LARGE{\@setfontsize\LARGE\@xviipt{20pt}}` +
    `{\Large \MakeLowercase{\LARGE\texttt{Independence:}} Fast Rank Tests\par}`. Today's pdflatex never ends on it either
    (the 2022+ case changer expands the size command); the pre-2022 kernel's `\protected@edef` changer is clean, and so
    is `\DeclareRobustCommand\LARGE`. Needs a legacy-TeX-Live ruling before a fix. Evidence
    `scratch_REVLOOPFN/t6/{lc,uc,parauc,lcrob}.tex`.
  - LOOPFNREADERS — other full expansions of a user-settable number text that are not read under `\protect` =
    `\@unexpandable@protect`; no failing input found, so not changed: `tcolorbox_sty.rs` `\lx@tcb@measure@ours`
    (`Expand!(\thetcolorboxnumber)`, a message's text only). `{numcases}` without sub-numbering is clean
    (`\documentclass{paper}\usepackage{cases}\renewcommand\theequation{\tiny\arabic{equation}}`, 0 errors before and after).
  - LOOPFNMPMARK — under a raw class a note's mark loses the size its number text sets, where the mark is not the page
    counter's own: a minipage note (`\documentclass{paper}\renewcommand\thempfootnote{\tiny\alph{mpfootnote}}` + a
    `\footnote` in a `{minipage}`: `<tag>a</tag>`, where the article binding gives `<text fontsize="50%">a</text>`) and an
    explicit number (`\renewcommand\thefootnote{\tiny\arabic{footnote}}` + `\footnotemark[7]`: `<tag>7</tag>`). Markup
    only, no text lost; older than this batch.
  - LOOPFNMARKRUNS — a note's mark is made once per tag we emit, so a mark with a side effect runs it five times per
    note where LaTeX makes the mark twice: a robust mark with `\stepcounter{seen}` on 11 notes prints `Seen 22` in
    pdflatex and `Seen 55` here. Older than LOOPFN (the look past the table adds none: it is undone). Open.
  - LOOPFNMARKGROUP — `\renewcommand\thefootnote{\fnsymbol{footnote}\egroup\bgroup}`: pdflatex is clean, we raise
    "Attempt to close a group that switched to mode restricted_horizontal" per tag. Synthetic; lowest priority.
  - FNUMSPACE — a theorem or caption name ending in an unterminated number or register index loses the space before its
    number: `\lx@@fnum@@` joins name and number with a space token, which the number scan takes, where LaTeX's
    `\@begintheorem` writes `\ `. `\newtheorem{thm}{Theorem\count1=5}`: ours and Perl `Theorem1`, pdflatex "Theorem 1".
    Older than this batch, Perl parity; the separator is in every tag, so a batch of its own with a comparison. Open.
  - COUNT255 — `\the\count255` in the body prints 255 where pdflatex prints 92 (the value, not its reader); Perl
    parity; low. Open.
  - PGFSETLENMACRO — `\def\L{\mylen}\pgfmathsetlength{\L}{4pt}`: pdflatex sets `\mylen` to 4pt; ours and Perl warn
    "not a register" and leave it, because one token that is no register still takes the native path
    (`pgfmath_code_tex.rs`, the single-token test); an undefined name warns where TeX errs. Fix: native only for a
    register without parameters. Older than this batch. Open.
  - PGFSETLENTYPE — the native path ignores the register's type: a `\newcount` name receives a dimension (`4.0pt` for
    pdflatex's 4) and a `\newmuskip` prints `3.0pt` for `3.0mu`. Fix: native only for dimension and glue registers.
    Older than this batch. Open.
  - LSTINLINEBRACES — [binding] `\lstinline{u{v}w}` in the text: pdflatex 1 error ("Too many }'s"), prints `u{vw`; ours
    balances the braces, 0 errors (listings_sty.rs `listings_read_raw_string`, the choice recorded there); 1
  - LSTINARGESCAPES — [binding] listings' manual, section 5.1: in an argument the characters `\{}%` and repeated spaces
    are written escaped, `\fbox{\lstinline!\\\{\}\%!}` prints `\{}%` and `\footnote{\lstinline!protected\ \ spaces!}`
    two spaces; ours prints the escapes as written (`\\\{\}\%`, `protected\ \ spaces`), 0 errors, before and after this
    batch (`listings_read_raw_string`, the control sequences set as text). Braces go the same way:
    `\footnote{\lstinline|e{3}|}` prints `e3` in pdflatex (the braces are tokens already), `e{3}` in ours; 1
  - LSTINLINETEXATTR — [binding] the `tex=` reversion of `$\text{\lstinline!h_1!}$` shows the internal
    `\@listingGroup{ltx_lst_identifier}…` where the source wrote `\lstinline!h_1!` (before this batch too); 1
  - LSTSHORTINARG — [binding] `\lstMakeShortInline\|` then `\emph{|u v|}`: pdflatex is fatal ("File ended while scanning
    use of \lst@temp"); ours sets the listing, 0 errors (`short_inline::is_made` keeps the character there); 1
  - FOOTMISCMULTIPLE — [binding] footmisc's `multiple` joins adjacent marks with `\multfootsep` (footmisc.sty:384-409:
    `a\footnote{x}\footnote{y}` prints "1,2"); ours sets them unjoined ("12"); `para`, `side`, `hang`, `bottom`, `stable`
    set their switches only; 1
  - IFNUMNOREL — [kernel] an `\ifnum` or `\ifdim` with no relation is false and takes the token; TeX inserts `=`
    (tex.web §503, "Missing = inserted for \ifnum") and reads on, so an `\input` file ending in `\ifnum` and a blank line
    keeps the main file in pdflatex (3 `!`, all text) and loses it with us (2 errors; the file `Inside.`, a blank line,
    `\ifnum`, a blank line; RED repro `parameter-conditional/ifnum_missing_number_inserts_equals_red`);
    Perl the same (`TeX_Logic.pool.ltxml:62-74`); 1
  - IFPARLIST — [kernel] in every `\list`/`\trivlist` environment (itemize, center, quote, flushleft, verse, abstract
    probed; theorem-like, proof, quotation by reading) LaTeX's `\par` is `\@setpar`'s macro
    (`\if@newlist … \else{\@@par}\fi`, latex.ltx:9031), so `\begin{itemize}\item Text \if\par T\else F\fi\end{itemize}`
    prints F in pdflatex; ours keeps the primitive there and prints T since OD #1603 (F before it, by the old
    comparison); 1
  - IFPARROLLBACK — [kernel] under `\RequirePackage[2020-02-02]{latexrelease}` `\par` is TeX's primitive again and the
    `\input` file ending in `\if` and a blank line is fatal in pdflatex; ours keeps `\para_end:` defined and reads the
    test as true (0 errors, text kept; 1 error and the tail lost before); 1
  - IFPARFOOTNOTE — [kernel] `\footnote{Note \if\par aa T\else F\fi{} next.}`: a true `\if\par` ends the paragraph in
    pdflatex ("Note" / "aa T next."); ours keeps one line. At the start of a `p{}` cell pdflatex prints `mT`, ours `aa mT`; 1
  - IFPARPRIMITIVE — [kernel] `\tex_par:D` has `\par`'s meaning in our dump, so `\if:w\tex_par:D aa T\else: F\fi:` is T
    with a paragraph end (pdflatex: F) and `\exp_not:N\tex_par:D` in text does not end the paragraph (OD #1603); 1
  - IFPAROBEYLINES — [kernel] under `\obeylines` the active `^^M` is `\let` to `\par`: `\if^^M aa T\else F\fi` is T with a
    paragraph end in pdflatex, F in ours (the test asks for a control sequence); before this batch too; 1
  - NOEXPANDSHOW — [kernel] `\expandafter\show\noexpand\par` logs `> \special_relax^^A\par=\relax` where pdflatex logs
    `> \par=\relax.`; 1
  - LSTGROWTH — an `lstlisting` of 2,000 → 4,000 lines costs 3.4x the time and 0.9 → 1.7 GB: something superlinear, not
    located; 2
  - BEGINRELAXINSIDE — inside `\begin{foo}…\end{foo}` of an `\foo` that is `\relax`, `\ifx\foo\relax` is false (the name is
    undefined there, to print the mark `{foo}`); TeX keeps it `\relax`; XS
  - EQNSPANGRID — [post] in the span form of an equation table (a display in a note or a caption) the number cell
    does not span its equation's rows and an `\intertext` or id row is a block, not a cell across the columns: CSS
    tables have no spanning; a grid (`grid-column: span N` from the `ltx_colspan_N` class XSLTVALID writes) would
    give both. Needs the page looked at in both browsers; 2
  - ROWSPAN1TD — [post] every numbered row's `td` says `rowspan="1"` (Perl's `eqnumtd`), valid and inert; dropping
    it moves every equation table's bytes and `LaTeXML.css`'s `:not([rowspan]:not([rowspan="1"]))`; 1
  - CLASSDUPGENERAL — [post] a class token is de-duplicated at its three known sources (`ltx:break`'s own class,
    `@font`, `@align`/`@vattach` against `@class`), not for every element in `add_attribute`: that general form cost
    4-9 % of the XSLT step on a listings-heavy page (1811.00890) against the 1 % bar. Not covered: `@role`, `@lists`,
    `@float`, `@framed` tokens repeated in `@class`, `extra_classes`, a `mode="classes"` override, an element whose
    class already holds its own `ltx_<name>` (only `ltx:break` is handled; hand XML `<listing class="ltx_listing">`);
    none seen; 1
  - EQGROUPANCHORCLASS — [validator] schema to learn: the anchor of an equation group with no row. Shapes, in block
    context `<div id="S0.E4" class="ltx_equationgroup">` holding nothing or only such `div`s, one per nested group
    (`<div id="S0.E4.1" class="ltx_equationgroup"></div>`, any depth); in inline context (a note, a caption) the
    same with `span`. `id` is absent when the group has none; other tokens of the group's own class may follow
    (cond-mat/0101378; today "Bad value ltx_equationgroup for attribute class on element div"); 1
  - AR5IVCSS-COLSPAN — [ar5iv-css] before a fleet or ar5iv run on a build with XSLTVALID, ar5iv.css needs
    `LaTeXML.css`'s three `span.ltx_eqn_table … :is([colspan], .ltx_colspan)` selectors: under the pinned 0.9.15 an
    `\intertext` or id row of a display in a note or `\parbox` wraps in the first column (no text lost); 1
  - CONTACTREFDEPTH — [post] a contact's note that holds a link is set after the contact's own link only as a
    child of the contact; one inside a font run of the address stays inside the link (a link in a link). Hand XML
    only: `<contact role="email"><text font="italic">a@b.org<note>see <ref href="…">e</ref></note></text></contact>`; 1
  - EQIDROWTBODY — [post] a tagged equation group with no row inside an unspanned equation table is written as a `tr`
    with its id beside `tbody` siblings: a content-model error in the xhtml and epub formats (the html parser repairs
    it); keep the `tbody` with the id and put the row inside. Hand XML only (no TeX input found); 1
  - CONTACTNOTEORDER — [post] a contact's link-bearing note that is not its last node is written behind the later text
    and notes (marks 3, 2, 4), `mailto:` is built from the first text node only (`ann[note]@b.org` → `mailto:ann`), and
    such a note in a contact outside a creator loses its popover button: put the link around the nodes before the first
    such note and write the rest after it in document order. Hand XML only; 1
  - TBODYNEST — [post] an id'd or tagged equation group holding a group with rows writes a `tbody` in a `tbody`
    (before this batch too). Hand XML only: nested `subequations` from TeX do not produce it; 1
  - ORCIDGUARDWARN — [frontmatter] the content check calls a word missing that the page prints inside a link in a
    superscript formula: `\author{A. Name$^{\href{https://orcid.org/0000-0002-4751-3925}{ID}}$}` (IEEEtran) warns
    "1 words … missing from the placed frontmatter: ID", also with `\textrm{ID}` (2201.07362); the check should
    count a formula's text; 1
  - ORCIDSUPLOST — [frontmatter] `\textsuperscript{\href{https://orcid.org/…}{ID}}` in an IEEEtran author: the
    contact's link is not in a `sup`, though the PDF raises it; 1
  - EMPTYALIGNNUM — [amsmath] `\begin{subequations}\label{o}\begin{align}\end{align}\end{subequations}`: pdflatex
    prints an empty row numbered (2a); we write no row and no number; 1
  - NESTEDSUBEQNUM — [amsmath] after a `subequations` nested in a `subequations` pdflatex's next number repeats the
    outer one (the inner `\end` overwrites `parentequation`: 3, 3b, then 3 again); we count on (4); 1
  - FCOLUMNRAW — `\usepackage{fcolumn}` (read raw) and a plain `array` give 20 errors ("Missing $ inserted", `ltx:tr` in
    `XMath`; 45 with a second array); pdflatex clean. Minimal: that line + `\[\begin{array}{cc} a&b \\ c&d \end{array}\]`. No paper seen; 1
  - ENVMATH — envmath's `System` and `MultiLine*` give 4 errors (`{MultiLine*}` and `align*` undefined, a stray `&`); pdflatex
    clean. Minimal: `\usepackage{envmath}` + `\begin{System} x&=1 \\ y&=2 \end{System}`,
    `\begin{MultiLine*} a = b \\ +c \end{MultiLine*}`. No paper seen; 1
  - ELSARTNOTEBIB — old elsart's `\note{…}` is an `ltx:note` (`elsart_support_sty.rs`); in elsart.cls v2.18 `\note` is
    `\item[]` of the bibliography, with no argument, and `\begin{note}` is its `\newtheorem{note}{Note}` (ours: an
    `ltx:note` that swallows the body's first letter); needs witnesses (`class-bindings/elsart_note_stays_a_note_CONTROL`); XS
  - ACKINBIB-OTHERS — acknowledgements written inside `{thebibliography}` end the bibliography only under REVTeX;
    acmart, quantumarticle, achemso and jmlr also begin theirs with a `\section*` (26 other bindings not surveyed: their
    classes are not on the host); XS
  - KEYWORDNOEND — elsarticle `\begin{keyword}` with no `\end{keyword}` (`…\begin{keyword}Category theory.\end{abstract}
    \end{frontmatter}\section{I}Body`): the reader stops at `\end{document}` with one Error, the body still lost (as before);
    a stop at the `\end` of an environment the keywords did not open would keep it; XS
  - ACKBEFOREBIBITEM — REVTeX `\acknowledgments` before the first `\bibitem` of `{thebibliography}` (pdflatex errs once)
    leaves an empty titled bibliography before the acknowledgements; XS
  - TEXTSYMMEANING — `\edef\Kept{\O}` then `\DeclareRobustCommand{\O}{…}` and `\expandafter\meaning\Kept`: ours prints
    `macro:->\protect \O ` (`robust_wrapper_text`, tex_debugging.rs, reads the private name as `\O`), pdflatex `\char"1F`. The glyph
    itself is typeset right; `\hbar`'s private name has the same property. The private name is reachable by `\csname`:
    `\ifcsname L\space\space\endcsname` is true and `\csname L\space\space\endcsname` prints the glyph (pdflatex: false, nothing);
    1
  - EASYTABLESEM — [binding] easytable's `{TAB}` and easybmat's `{BMAT}` rebuild their table from the cells they take
    off an `\halign`, so the output is boxes in lines, as TeX's, and no `<tabular>`: no rows or columns for a screen
    reader, columns that wander (main kept one table, its cells run together and rules through them, twice). A binding
    that reads `{columns}{rows}` and the body as an `array` gives the table and its rules. All seven of 35,942 census
    papers that use them: 0705.0608, 1312.5696, 1807.01378, 1902.04999, 1908.01030, 2110.15173, 2407.08218; 3
  - LRBOXPARSPACE — [digestion] a `\par` in an `lrbox` body leaves a space the PDF does not have (file `a11`);
    synthetic only; `PLAN_PICTUREPAR`; 1
  - SIUNITXUSERCOL — [binding] siunitx's documented user column, `\newcolumntype{Q}{>{\siunitx_cell_begin:w}c
    <{\siunitx_cell_end:}}`, is 7 Errors (10 under mdwtab), pdflatex 0: `\siunitx_cell_begin:w` is a delimited macro in
    `siunitx_sty/version3/tables.rs`. No census paper uses it; 2
  - ARTICLESTY209SIZE — [loader] a 2.09 `X.sty` that inputs `article.sty` keeps 10pt under `[12pt]`: the class is loaded
    before the style (`tex_job.rs`, the `.sty` branch), so the style's `\LoadClass{article}` reads no option; no text
    lost, 0.8.0 too; 2
  - BLXCSQUOTESTITLE — [binding] a biblatex article title with csquotes: pdflatex 2 errors, ours lenient;
    `PLAN_BLXFIELDTAIL`; 1
  - BLXJOURNALTITLETAIL — [binding] a `journaltitle` with a redeclared plain format keeps a false Error once the
    field tail is in; `PLAN_BLXFIELDTAIL`; 1
  - SPLITLASTROWCOPY — [perf] `split_last_row` (`alignment/halign.rs` ~:269-296) copies the rows before the last at
    each `\lastbox`: quadratic on an N-row peel (file `c/s23`); `PLAN_PARSCAN`; 1
  - PGFMATHLOOP16K — [perf] a pgfmath loop shows an unexplained 9x step at N = 16,000 (file `s17`); `PLAN_PARSCAN`; 1
  - EQGROUPAFTERTEXT — [math] `\begin{subequations}` with text directly before it in the paragraph, or with a list,
    float, section or theorem as the first thing in the group, keeps today's split group; `PLAN_EQNARRAYEMPTY`; 1
  - EQNARRAYPARSILENT — [diagnostics] a blank line inside an `eqnarray`: pdflatex 12-16 errors, ours 0 (files
    `e07`-`e10`); `PLAN_EQNARRAYEMPTY`; 1
  - FOOTMARKNOBRACKET — [diagnostics] `A\footnotemark[\end{document}` at the file's end: 0 Errors and a complete
    document where pdflatex stops (file `h/h6`); `PLAN_FOOTMARKSCAN`; 1
  - FOOTMARKUNDEFPAIR — [xref] `\footnotemark[\undefinedcs]`: mark and text get different marks (file `n33c`);
    `PLAN_FOOTMARKSCAN`; 1
  - EXPANDTHETOKS — [expansion] `Expand!` re-expands the result of `\the\toks@`, where TeX's `\edef` does not
    (tex.web §367; `gullet.rs` ~:3722-3740); `RC_EOFRUNAWAY`; 1
  - AATABLEFOOTMARKLONG — [binding] the aa binding's `\tablefootmark` is `\long` where aa.cls's is not
    (`aa_support_sty.rs:349`), so an unclosed one reads the rest of the document; `RC_EOFRUNAWAY`; 1
  - AMSREFSBIBSTAR — [binding] amsrefs `\bib*{key}{type}{…}` with `xref=`: the `*` is read as the key (Perl alike;
    0 census papers; file `a10`); `PLAN_CASCADE2`; 1
  - NESTEDMOUTHRUNAWAY — [expansion] a delimited argument meeting the end of a nested mouth is quiet and empty, so a
    line scanner re-asks for ever (`\scantokens{\begin{Verbatim} think}` loops on 0.8.0 too; TeX errs, tex.web
    §338-339); `RC_LOOPG`; 3
  - BRACEDEPTH200 — [digestion] 250 nested `{` (valid TeX) is `Fatal:Stomach:Recursion` at `MAXSTACK` 200, here and
    in Perl; `PLAN_GROUPDEPTHLIMIT`; 1
  - OOMSELFCALL — [digestion] an undefined command followed by a self-call ends in `Fatal:oom`, not at the Error cap
    (file `b13`); with GROUPDEPTHLIMIT; `PLAN_CASCADE2`; 1
  - FONTIDENT9410 — [binding] hep-th9410188: 4 `expected:font identifier` Errors that 0.8.0 did not have; cause not
    traced; `PLAN_CASCADE2`; 1
  - CYCLELONGPERIOD — [digestion] a real loop with a 303-token period (`lp_arg300`) runs to the time limit once the
    gullet guard's `need(w)` is right, as `lp_arg220` does already; `PLAN_CYCLEGUARDW2`; 1
  - LSTESCAPETYPEDCR — [binding] a typed `^^M` inside a listings escape loses the next word (file `a09`);
    `PLAN_LSTESCAPE`; 1
  - LSTESCAPEEOLERR — [diagnostics] an escape left open at the line's end is clean here where listings errs (files
    `a13`, `a32`); `PLAN_LSTESCAPE`; 1
  - PROOFROWOUTSIDE — [binding] in proof.sty's `\infer`, `\\` outside an alignment splits a premise; it should split
    only where it is the alignment's; `PLAN_SINGLES2`; 1
  - LFONTS209 — [io] LaTeX 2.09's size-and-font names (`\twlrm`, `\sevrm`, `\elvrm`, `\egtrm`, `\ninrm`) are
    undefined under `\documentstyle`, as in LaTeX 2e (its rawfonts.sty has them); arXiv ran 2.09 itself. 86 reports
    in the corpus, about 60 papers (funct-an9405004, funct-an9302003); 1
  - VERBATIMHUGE — [digestion] 20,000 lines of `{alltt}` or verbatim.sty end in a Fatal (0.8.0 too); 1
  - MINIMALTEXTWIDTH — [binding] minimal.cls's `\textwidth` (6.5in) is not set by its binding; 1
  - DUMPGATELOCAL — [io] the three `dump_gate_init` tests skip in a local build that embeds no dumps; 1
  - RAISEBOXBESIDE — [digestion] in a picture, text after a `\raisebox`, or a `\raisebox` in a `\parbox` or minipage,
    is printed over it (`pre\raisebox{5pt}{up}post`); no paper seen; 1
  - RPUTRAISEBOX — [binding] pspicture's `\rput{\raisebox…}` still draws its text in a 1pt box; no paper seen; 1
  - ABSTRACTTWICE — [frontmatter] `\begin{abstract}` inside `\abstract{}` prints a second, empty heading
    (2506.15211); 1
  - METALINETWO — [frontmatter] ragslab.sty's `\metadata` lines are pubnotes with the label in `name=`, fairmeta's
    family's are notes with the label in front (`\lx@metadata@line`): one of the two (2610.22523); 1
  - CENTERCOPY — [binding] `\newenvironment{C}{\center}{\endcenter}` (also `\flushright`) sets no centred line of its
    own (Perl the same); 1
  - BARELISTLEVEL — [binding] two bare `\itemize … \enditemize`, one in the other, print "•" twice (TeX "•", "–");
    `\renewcommand\itemize{\list{+}{}}` prints "•" for "+"; 1
  - FILSPACE — [expansion] the optional space after `fil` in a glue specification (tex.web §453) is kept as text,
    unless HSSBOX takes it; 1
  - PHYZZXNOTE — [binding] notes set with `\insert\footins` by phyzzx are printed in the line (hep-ph9205211); 1
  - LETROBUSTADD — [expansion] `{\let\emph\textbf \g@addto@macro\emph{?}}` then `\emph{b}`: italic "?" where TeX is
    bold; mechanism not derived; `RC_AUDIT_C6C8C9`; 1
  - BIBITEMIDCOUNTER — a `\bibitem` steps LaTeXML's `@bibitem` through the current `\refstepcounter`
    (`RefStepCounter!("@bibitem")`, `latex_constructs/sect11.rs:812`, `bibtex.rs:3126`), so a `{thebibliography}` in a
    floatrow box raises "No counter '@bibitem' defined" (0.8.0 does not). LaTeX steps `enumiv` there: step the id
    directly and send `enumiv` through the meaning. Minimal: `\ffigbox{\begin{thebibliography}{9}\bibitem{a} A.
    \end{thebibliography}}{\caption{C}}`; no paper seen; 1
  - ENCLOSINGCOUNTERLIST — a `\list` numbered by the counter of the list around it is read as an unnumbered list
    (`\lx@trivlist@setup`, sect06.rs, against an endless id expansion), so its items never step the counter:
    `\begin{enumerate}\item one \begin{list}{\theenumi.}{\usecounter{enumi}}\item x\item y\end{list}\end{enumerate}`
    prints "0. x 0. y" where pdflatex prints "1. x 2. y" (0.8.0 alike); no paper seen; 2
  - LATEUSECOUNTER — a `\usecounter` after the setup argument, `\begin{list}{(\thebar)}{}\usecounter{bar}\item x`,
    prints "(0) x": numbering is fixed when the list starts (`\lx@trivlist@setup`, sect06.rs), TeX tests `\if@nmbrlist` at each
    `\item` ("(1) x"); 0.8.0 alike; no paper looked for; 1
  - CLASSURLMATH — [binding] `\url{http://e.org/$\sim$me}` in llncs and svmult without url.sty shows and links the dollar
    signs, where pdflatex prints "∼me" (llncs before SINGLES1 too; 0 of 196 papers have a `$` there); 1
  - OVERLAYLEAK — [bindings] a small overlay of a base TeX Live lacks that redefines one of the binding's names among six
    of its own or more stays read as itself and errs: `\LoadClass{elsart}` + `\def\address#1{\real@refstepcounter{address}
    \beg@elem\proc@elem{address}{#1}}` + six `\newcommand`s, 3 Errors, no address (0.8.0: the address, the class's own
    commands undefined). "One name makes a copy" would re-route the 450 or so elsart3 and elsart4 papers. No paper seen; 1
  - OVERLAYKEPTNAMES — [diagnostics] the "keeps LaTeXML's definition" Info lists internal names, `\lx@raw@opt@arg` and
    `\default@ds`, for a copy with `\DeclareOption*` (`state.rs` `note_copy_provides_assignment`; 1412.3469, 1705.10699); 1
  - OVERLAYTREEBASE — [bindings] seven papers whose file loads a base TeX Live has are worse than on 0.8.0, causes not
    read: 1804.10527 (article_custom.cls, `\usetocstyle`), 2602.06348 (jmlrXiv.cls), 2607.03631 (llncsstandalone.cls),
    2611.19505 and 2611.21904 (natbib1.sty, `\NAT@@open`), 1104.2211 (mybeamer2.cls), 1102.4270 (aalongtable.sty); 7
  - DECLAREDLATIN1UTF8 — [expansion] after `[utf8]{inputenc}` a document's `\DeclareUnicodeCharacter{00E9}{E!}` is not used
    for the typed `é`, which stays catcode 12 (`sect08.rs`, the `native_utf8` test); pdflatex prints `E!`. 2112.05804
    declares `°` so (the same glyph); 1
  - CASETURKISHDUTCH — [expansion] under babel `\MakeUppercase{iı}` gives `II` in Turkish (pdflatex `İI`) and
    `\MakeTitlecase{ijs}` gives `Ijs` in Dutch (`IJs`); 1
  - STRCASENONASCII — [expansion] `\str_uppercase:n{я}` and `\str_lowercase:n{É}` err (6 Errors, `\__str_change_case_codepoint:nNNNNN`
    undefined, the text after it lost), ASCII is right; pdflatex 0. The format's l3str reads a character above U+007F as
    bytes, as l3text did before `latex_constructs_rust_only.rs`'s block; 1
  - NODUMPTEXTCASE — [expansion] without a format file (`LATEXML_NODUMP=1`) `\text_uppercase:n` leaves a declared character
    as it is: `sect08.rs` sets its rule before expl3 is read. Move the block into `latex_constructs_rust_only.rs`'s l3text
    block. TeX Live 2022 and 2023, whose l3text lacks `\__text_change_case_codepoint:nnnnn`, keep it with a format too.
    `PATCH_NODUMPTEXTCASE_2026-12-31`; 1
  - GREEKACCENTORDER — [encoding] Greek accents under fontspec on TeX Live 2022 and 2023, LuaTeX profile: the accent stands
    before its letter (`latexml_sty/mod.rs`); `RC_OLDTLGUARDS2` A11; 1
  - EMPTYCITEMARK — [refs] `\cite{ }` prints "[ ]" and says nothing; pdflatex "[?]" and a Warning; `RC_OLDTLGUARDS2`; 1
  - AUTHORLOOPARG — [frontmatter] an author loop whose macro takes an argument (`\whiledo`, `\forcsvlist`, `\@for`,
    `\foreach`) gives one creator with all names or loses the first; 0 of 32,550 papers; 3
  - AUTHORANDXSPACE — [frontmatter] `\ann\and` with xspace gives "Ann Able and" (Perl right); 1
  - AUTHBLKLAZY — [frontmatter] authblk expands `\author`'s text at the call, ours later; 1
  - SUBFLOATINCELL — [figures] a sub-float that shows something in a TikZ matrix cell: 2 Errors; in a plain node an emptied
    drawing (0.8.0 and Perl the same); 2
  - SCANTOKENSLINES — [expansion] `\scantokens` splits its text at every LF and CR, TeX at `\newlinechar` only (cprotect
    relies on the CR split); `\ifpatchable` on a body whose rescan never closes is a Fatal, TeX prints 3 errors;
    `HOSTILE_RESCANBODY` 3, 4; 2
  - BIBITEMCELOOP — [bibliography] `\bibitem[A(2001)$\ce${La}$ end]{k}` runs to the time limit (0.8.0 the same, TeX 0
    errors); 1
  - LINESPREADSELECT — [sizing] `\renewcommand{\baselinestretch}{1.5}\selectfont` gives 12pt for LaTeX's 18pt
    (latex.ltx:12555 compares `\f@linespread`); 1
  - CJKPREAMBLEENV — [encoding] `\begin{CJK}` opened in the preamble: 2 Errors, TeX 0; 1
  - NEWTXUSEOSF — [bindings] `\useosf` after newtxtext is undefined (TeX 0 errors); 1
  - AACALCNOCOPY — [bindings] aa without a class copy loads calc, which only aa.cls v8 and later does; 1
  - BLXCITEALTCOMMA — [bibliography] biblatex's `\citealt` (natbib module, `authoryear`) prints "Doe, 2001" for "Doe 2001";
    0.8.0 the same; 1
  - LTXEXAMPLEREADER — [listings] `\begin{LTXexample}` is a reader without a command `\LTXexample` (`showexpl_sty.rs`), as
    `lstlisting` was; 1
  - ANGLETWICE — [graphics] `angle` stated twice in `\includegraphics` turns once; 1
  - BABELPROVIDEMAINLANG — [bindings] `\babelprovide[import,main]{acadian}` (`ngerman` alike): the words are French, but
    the document says `xml:lang="en"` and each paragraph carries the language (0.8.0 the same); 1
  - IAFABSTRACTWORD — [bindings] iaf.cls:87 prints "Abstract" literally under `[frenchb]`, ours "Résumé" from
    `\abstractname`, as on 0.8.0, so an English abstract is headed "Résumé" (1209.5664, 1305.1060, 1401.4144); 3
  - PACKAGEBINDINGEXTRA — [bindings] a name the binding of a package the document loads adds does not yield to the document:
    `\usepackage[english,french]{babel}\providecommand{\xspace}{XS}` prints a space for pdflatex's "XS" (`french_ldf.rs`
    loads xspace.sty, french.ldf does not). From a class it is right (OD 1571 covers the class's bindings only). No
    paper seen; 1
  - CLASSNAMEINBRANCH — [loader] over elsarticle a document's `\newcommand{\volume}` is dropped in silence where a package its
    class names literally has `\volume` only in a false branch (TeX "ADDR(Rome)", ours and 0.8.0 "Rome"); and a raw package's own
    `\newcommand{\volume}` is refused by our lock (TeX "PKG(Rome)", ours "ADDR(Rome)"). No paper seen; 1
  - STACKORGNAME — [frontmatter] a `\shortstack` row in `\author` naming a company, a university or a town without an
    institution word is an author, silently: `\shortstack{Ann Able \\ Google DeepMind}`, `\\ IBM Almaden`, `\\ IST
    Austria`; `\\ Acme University \\ Berlin, Germany` gives two, "Berlin" and "Germany". 0.8.0 alike with spaces around
    the `\\`; from #1510 until STACKGAP the first was one creator and an Error. The reader has the row end as a gap
    (`observer/events/mod.rs`, `ends_a_line`), and a gap parts what looks like names. A fix is the reading's: a stack's
    row after an affiliation row goes on with it, and a row `holds_mixed_case_acronym` refuses as a person is an
    affiliation. "Supervisor", "Equal contribution", a street, a URL under a name are authors too. Repro
    `sectioning-frontmatter/author_name_over_acronym_institution_is_not_flagged` (RED). No paper seen; 2
  - ACMSTACKAUTHOR — [frontmatter] acmart's `\author{\shortstack{Ann Able \\ Bob Baker}}` stays one creator with
    `Error:frontmatter:merged_creators`, and `\shortstack{Ann Able \\ Acme University}` one name holding both, silently
    (0.8.0 alike): `acmart_cls.rs` ~:269 hands an argument to the author reader at a comma, a `\quad` or "and" only, not
    at a stack's row end. No paper seen; 1
  - STACKNAMEBREAK — [frontmatter] a name of three or more words broken over two rows of a stack is two authors,
    silently: `\shortstack{Juan Carlos\\ Santos}`, `{Maria de la\\ Cruz Santos}`, `{Jan van\\ der Berg}` (one on 0.8.0
    without spaces around the `\\`, and until STACKGAP). A row's gap would have to say that it is one, and not part
    before a row of one lone word or after a particle. No paper seen; 2
  - STACKMAILBRACE — [frontmatter] `\shortstack{Ann Able \quad Bob Baker\\ \{ann,\\ bob\}@x.org}`: both addresses are
    lost and two false authors made (right on 0.8.0 and until STACKGAP). A gap inside open printed braces should not
    part (`observer/events/lexer.rs` counts them, `gap_is_separator`), which would cure the same list typed with
    `\quad`. No paper seen; 1
  - ACRONYMGUARD — [tests] nothing guards `holds_mixed_case_acronym`, the exception of the merged-names check, since
    its repro parts: acmart's `\author{\shortstack{Ann Able\\ IST Austria}}` (0 Errors) beside `{Ann Able\\ Bob Baker}`
    (1); 1
  - CLASSCOPYHOOKTEXT — [bindings] a renamed copy's document hooks are found by the text of its file, not by running it: one in a
    branch the class does not take (`\ifsupcite\AtBeginDocument{\bibpunct{\unskip}{}{,}{s}{}{,}}\fi`) or after `\endinput` sets
    superscripts the PDF lacks; one set by a macro the class calls, in an option's code or in a file the hook inputs is not
    seen. Cure, with less code: note the hook's tokens where the run refuses them (`at_document_hook` in `sect02.rs`,
    `\lx@copy@provides@AddToHook`, `\g@addto@macro` in `sect05.rs`) and delete `begin_document_code`. No renamed copy of 15,118
    papers does this; 1
  - CLASSCOPYOWNPAGE — [bindings] a renamed class that sets its own title page is read as itself, so a REVTeX one keeps the raw
    reading's losses (m-elsarticle.cls, 0905.0819, loses its address), while a copy that declares the bound name loses the words its
    title page adds ("Journal of X", 0.8.0 the same). Fix: the copy route prints what the copy's `\@maketitle` adds; 1
  - AUTHORGROUPLOOP — [frontmatter] a group loop in `\author`, in a `\thanks` there, in amsart's `\address` or in revtex4-2's
    `\affiliation` runs to the time limit, here and before the group limit (`\title`, `\keywords` and the abstract do not):
    the observer's `GroupNotes::heard` (`observer/group_steps.rs`) compares every open frame at each token, each by a walk
    over the frames (`value_in_frame`), 2,900 groups in 12 s. No paper seen; 1
  - DOTSGROUPLOOP — [math] `$a\dots\x b$` with amsmath, `\def\x{\begingroup\x}`, still ends in `Fatal:oom:alloc_failed` with no
    document: the loop of `\lx@math@dots` that reads the following box (`amsmath_sty.rs`) needs `check_timeout_reading()?` as
    its first line, as `script_handler` and `\joinrel` have it. No paper seen; 1
  - TITLEPAGERUNAWAY — [frontmatter] a class `\title` that loops over groups inside `{titlepage}` runs to the memory limit
    (pdflatex stops at 255 groups): `TitleRunStart::ends` (`sect05.rs`) closes the open groups of a trial run only when the
    run returned an error, so the replay loops above the limit. Cure: close them whenever the run met a limit
    (`\renewcommand\title[1]{\gdef\@title{#1}\ifnum\c@page=99 \else\hbox{\loopy}\fi}`). No paper seen; 1
  - JATSFORKNOTE — [post] `LaTeXML-jats.xsl` drops the notes of an equation with two or more `MathFork`s, and a note in a
    cell of the display; 1
  - DOLLARINDISPLAYMATH — `$$ … $$` in a `{displaymath}`'s text under amsmath: 1 Error, pdflatex none; as before the batch. Input: `\begin{displaymath} a=1 $$ M $$ b=2 \end{displaymath}`; 1
  - LETROBUSTGROUP — [macros] `{\let\f\mathrm …}` whose copy leaves the group undefined: our `\let` of a robust command makes a
    new wrapper `\protect\f␣` (OD-315, 0810.0695), and `\f␣` dies with the group, where TeX and Perl share the source's. A cure
    must tell the commands LaTeX makes robust from those only our bindings do. Minimal input `c24b.tex` of
    HOSTILE_KERNGAPS. No paper seen; 3
  - MARKREVERT — [notes] a rule or a pdfTeX destination in a note's mark, which LaTeXML digests again from its source:
    `\renewcommand\thefootnote{Y\vrule width 2pt height 3pt }` prints "=2.0pt,height=3.0pt" (`RuleSpecification`,
    tex_box.rs, has no reversion; 0.8.0 alike), `W\pdfdest name{a} xyz\relax` and `\pdfstartlink goto name{a}` give 3
    Errors each (pdftex.rs's specification types; 0 on 0.8.0). No paper seen; 1
  - OPTARGMEANING — [macros] a command with an optional argument is one macro here and `\@protected@testopt\x\\x{d}` in
    LaTeX (latex.ltx:1245-1257): `\robustify\x` loses the default (`\newcommand\x[2][d]{B:#1#2.}`: "B:PQ" for "B:dPQ."),
    `\pretocmd`, `\apptocmd` decline where etoolbox adds (the addition is lost), `\patchcmd` patches where it declines,
    and a `cmd/x/before` hook does not run (a Warning). 0.8.0 alike. No paper seen; 2
  - FILECONTENTSNAME — [loader] `\begin{filecontents*}{k\_7.tex}` writes a file named `k\_7.tex` and `{k~6.tex}` one that
    `\input{k~6}` does not find (sect11.rs `cache_filecontents`; LaTeX: `k_7.tex`, `k~6.tex`, latex.ltx:19727-19747).
    0.8.0 alike. No paper seen; 1
  - STARINEXPANSION — a command that tests for a star (`\@ifstar`, `\futurelet`) inside `\num`, `\unit`, a `\bibitem` label, or
    `\MakeUppercase` under siunitx or after another use, loops and the page is lost; TeX stops as well (no PDF), 0.8.0 gave the
    page: `package-bindings/star_command_read_by_expansion_keeps_the_page.tex`. No paper seen; 2
  - SIINTEGERPART — a colour or a key set before the decimal marker of an unparsed `S` cell ends at the marker in the PDF
    (`\color{red}4.5`: only the 4 is red), ours goes on to the cell's end:
    `package-bindings/siunitx_unparsed_cell_integer_part_settings_outlive_the_marker.tex`. A group of its own inside the
    formula would end them too, but not where the author's `$` closes the formula (`$2.14$`, valid). No paper seen. Beside
    it: `\centering 15 \\` without a marker merges the next row (pdflatex: 101 errors, no PDF); 2
  - SIANGPRODUCT — `number-angle-product` prints nothing in `\ang` (pdflatex `1.5q°` for `q`; ours and 0.8.0 `1.5°`):
    `package-bindings/siunitx_ang_number_angle_product.tex`. No paper seen; 1
  - JFMGREEK — [binding] `JFM-FLM_Au.cls`:2243-2252 sets `\Delta`, `\Omega` and the other capitals slanted (`\varDelta`); our `jfm`
    binding leaves them upright (2505.15463); 1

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
- LSTKEYWORDCLASS: our `\@listingKeyword` lacks Perl's `class` property (listings.sty.ltxml:1502-1506); nothing emits the constructor. minted's frozen cache (`minted_frozencache.rs:583`) also emits `\@listingGroup` and now gets the `#2` sizer.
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
- QA47REB: a box environment in the begin hook of an environment that is one constructor (`\AtBeginEnvironment{itemize}{\begin{minipage}{3cm}}` + its `\end` hook): Errors, pdflatex 0, text kept, the box lost; Perl the same. A theorem's is right (OXIDIZED_DESIGN_DIVERGENCES #1251).
- QA47REB-SAMEPAGE: `\AtBeginEnvironment{onehalfspace}{\begin{samepage}}`: pdflatex 0 `!`, ours 1 Error and 1 Warning, base the same; a second QA47REB probe, its mechanism unchecked.
- QA47REC: an environment opened in a begin hook (`environment_begin_hook_holds_an_environment`): since #1237 `\begin{itemize}\item` there gives 0 Errors (base, Perl 3) but its item stays empty.
- NOPRELOADFORMAT: route test `has_latex_cue` (converter.rs `compile_route`): strip `\iffalse…\fi`, use `CLASS_IN_USE`, ignore a document's own `\def\include` (SALTA2.1 Q4; not re-checked).
- QA47REU: an unclosed begin-hook `\begingroup` gets a Warning at `\end{document}` where pdflatex's `\@badend` errs (Perl the same; RED `environment_begin_hook_unbalanced_group_red`).
- QA47RENEST: `environment_frame_under_hook_groups` (stomach/environment_group.rs) searches outward; a same-named outer frame could match once a `\par` closed the hook's groups (suspected, no repro).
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
- BEAMERPAPERSIZE: under `[handout]`, beamerswitch's `\handoutlayout` runs pgfpages: "driver pgfsys-latexml.def does not support papersize"; pgfsys-pdftex.def sets it. A Warning only.
- URLMOVINGARG: `\section{See \url{http://x.org} now}`: pdflatex 2 `!` "\url used in a moving argument" (url.sty:160-170 `\Url@movingtest`); ours 0 Errors, the url kept whole.
- MBOXARGTOKENIZE: `\mbox{\url|abc} after-box BETA| tail.` reads the url across the `}` (`\mbox` reads its argument from the source); pdflatex: "Argument of \@tempa has an extra }", as ours for `\fbox`.
- URLLETTERREVERT: `$\url http://x.org/a.html$`: `\lx@url@url@nolink`'s reversion `#1#2#4#3` gives `tex="\urlhttp://x.org/a.html"` for a letter delimiter; fix: a space after `#1` (pdflatex errs on it).
- SUBFILEBRACEEND: a subfile leaving a `{` open: 1 Error "Attempt to close non-boxing group" (stomach.rs), as pdflatex, but the bold runs past the subfile; fix: tex.web §1069 `off_save`.
- SUBFILEQUOTEMARGIN: a subfile in `quote` leaving an `itemize` open (probe p12): pdflatex sets "Closing text." at the quote's margin, ours after `\end{quote}` closes `<quote>`; no words lost.
- STANDALONEHOOKS: standalone `subpreambles=true`, a sub-preamble with glossaries, nomencl, endfloat: 11 Errors (`\@gls@doautomake`, `\processdelayedfloats`), pdflatex 0; #65's bracket ends the macros.
- APPXCHAPTERITEM: a book `\chapter` after `\appendix` in a list item (`sect/s5_book_chapter_item.tex`): 2 Errors, `<ltx:chapter>`/`<ltx:appendix>` not allowed in `<ltx:item>` (sect04.rs); pdflatex 0.
- URLDOIPROVB: the Warning covers every url.sty command the preload alone supplied, so `\path|abc` never closed in a paper loading neither url nor hyperref is a Warning, where the build without hyperref errs at the undefined `\path`. Synthetic.
- URLDOIPROVB: a url never closed in braces (`\path{abc` to the end of the file) keeps its Error under the preload alone: the `read_balanced` arm, not OD #1287's. Synthetic.
- URLDOIPROVB: 1512.08409 costs 5.25 G instructions:u where pre-ENVTRK1 main took 3.70 G: 156 never-closed `\Url` each dry-read the rest of the `.bbl` (OD #1287's cost).
- `\begin` fires an environment's unfired autoload trigger (`tex::fire_unfired_autoload`) before its hooks, which also changes the TeX.pool `\align` autoload of an article that never loads amsmath: an `\AtBeginEnvironment{align}{\text{…}}` there now finds `\text` (1 Error → 0; pdflatex errs on the align itself); OXIDIZED_DESIGN_DIVERGENCES #1290.
- PICSYMBASELINE is split by its root cause (`2026-12-11_rootcause_PICSYMBASELINE.md`): 2001.07488's circled actions (ar5iv issue 30) were the inline-picture baseline fixed by PR 1320 (their scaled labels are PICFOLABEL's, in its own pull request); 1505.02579 (ar5iv issue 29) sits on its baseline (a strict_render neighbour false positive in polytable rows, fixed in the kit) and its visible defect is `\not` as `menclose`, which Chrome does not draw (MENC, deferred). At the fold the open PICSYMBASELINE row keeps only its synthetic and moves to LONG_TAIL.
- TAGMINIPAGELABEL (ar5iv issue 410: 16 empty "Eq. " references) was already fixed on main by PR 1195; the served page predated it and has been regenerated. Its residuals are TAGMINIPAGEBOX, NESTEDEQNOAMS and MTEXTIDDROP above.
- BIBTEXTSCLEAK (ar5iv issue 573, `{\textbackslash}textsc\{…\}` in the bibliography) is source-side: 2511.18538's shipped `.bbl` escapes it, and pdflatex prints the same text. strict_scan now reports such author-escaped names as information (LEAKCS_SRC).
- Existing rows that gain an open ar5iv issue and so move to v0.8.1 (inflow rule): MULTIND (LONG_TAIL; issue 17, math/0608040: multind's two-argument `\index{not}{key@text}` leaks ~1,051 index keys into the body), VERBR (issue 32, 1405.2330: Verbatim `numbers=left` line numbers paint over each line's first character), AT (issue 267, 2209.14446: only MainText.tex converted), AR5IVBUGS (e) (issue 269, 2003.04755: the `formal` framed box lost), AR5IVOPEN (issues 183, 195), ISSUE670 (issue 193: minted listing uncoloured), AUTHGDEF (issues 201, 202), MLSYSNOCREATOR (issue 200), CITEWIDTH (issue 205, 2208.06064: a `\cite` in a tikz node is measured unresolved, 210.8 vs 98.6, so tree nodes overlap); from slices 5-6: I694 (issues 330, 362, 392, 432, 434: tcolorbox boxes clip text at the frame), R8b (issues 339, 382, 409: forest trees render as flat text), AR5IVBUGS (f) (issue 429: titletoc `\printcontents` prints nothing), GFXTRIM-RESIDUAL (issue 435; 1606.07792 Figs. 2-4), PSFR (issue 452: raw psfrag tags show), AR5IVOPEN E2 (issue 406: five invisible "Script _" Errors, same in Perl); from slices 7-8: TIKZFOFIT (issues 465, 493, 520), I694 (issues 467, 483, 515, 532, 536, 552, 565, 568, 587, 595), R8b (issue 476), ALGNOWRAP (issue 502: a long `\Comment` floated right overprints line 2), AR5IVWRAPCSS (issues 490, 539, 552, 569, 570; LSTLINEWS itself closed by OVERFLOWWRAP), PGFPLOTCOLOR (issues 493, 557), SCALEBOXTIKZCLIP (issue 557), SCALERELP (issue 508), CAPSEPMATH (issue 483), PSFR (issues 571, 572), IMGINTENT (issues 581, 592: ar5iv.css `width:auto` draws images at file size), AR5IVBUGS (c) (issue 637), AR5IVBUGS (d) (issue 638), AR5IVOPEN (issue 605).
- BLKFENCEUNK (ar5iv issue 473: a blockarray block inside `align` prints "UNKNOWN" after its closing fence since the BLKFENCE change) is a regression with its own pull request; its rows travel there.
- OVERPICSVGTEXT (ar5iv issues 28, 57, 98, 293, 307, 361, 560: a graphic inside a picture `\put` box becomes svg `<text>` → `<foreignObject>`, which browsers do not paint) is closed by its own pull request; its rows travel there.
- COLONEQ: colonequals.sty raw gives `:` + U+2063 + `=`; a binding to ≔ (U+2254) would improve semantics (2107.06363).
- GFXTRIM-RESIDUAL: ar5iv issue 144 (2204.10019) is a raster witness of its "`trim` without `clip`" clause — `x2.png` cropped to the trim box and shown at 85 px, where pdflatex draws the whole 151pt image.
- ALGOVINTAGE: ar5iv issue 156 (2101.08347) ships algorithm2e Release 2.0 (`\SetVline`, `\In`/`\Out`): Input and Output run together and the body sits off-page.
- ENDDOCOPENENV re-measured on main cbb4cba440f: the open-environment trio cleared 506 of 673; 167 still warn (166 error-free); making it an Error is not safe yet (≈1 in 15 true by pdflatex, 5 in 15 silenced by constants.sty).
- Centre/flushright/flushleft class-title families leave an environment open (1208.2244, 1901.09295, 2601.13033 pos.sty:502's commented `\fi`); not rooted.
- PAGEOVERFLOW: drop 227 (1403.1525) from the row's issue list (an untagged row of a leqno equation table keeps an empty tag cell: `doc_overflow_px` 29 → 0, OXIDIZED_DESIGN_DIVERGENCES #1297, guard `perfect_kernel_batchleqnocell::leqno_untagged_rows_keep_the_tag_column`); 2308.11188 also fixed (73 → 0). The row's other issues stay open.
- EQNSPANRESID: reword to the two shapes still open — in the span form a row under a tag's `rowspan` > 1 falls one column left (`\begin{minipage}{8cm}\begin{equation}\begin{aligned} a&=1\\&=2\end{aligned}\end{equation} \end{minipage}` under amsart: row 2), and an `\intertext` splits the column grid; the leqno minimal it names (`align` with `leqno` in a minipage) is fixed by #1297, which gives an untagged row its tag cell in the span form too.
- `ltx:constraint` rows (`aligned-constraints`, colspan ncolumns+2, +1 only for a tagged equation) would span one column short in a leqno table that shows a tag; neither Perl nor ours produces `ltx:constraint` from TeX input (only the schema and this XSLT name it), so it is left as Perl has it.
- ALGXBOXNUM stays open: nesting a numbered algorithmicx item at a `_CaptureBlock_` host numbers a `\State` in `{center}`/`{flushright}` that TeX leaves unlabelled (pdflatex "1: Before; / Centered; / 2: After;"; main a `<break/>`, correct). A fix nests only in a TeX box, not an aligning list environment's capture (block_insertion.rs:26/91-99 knows `boxed`; `_alignedlines` is not set inside panel floats, so it needs its own marker), and adds guard rows for `{center}`/`{flushright}` under algpseudocode beside the minipage row, keeping `perfect_kernel_batch54::statex_continues_the_open_line_box` green.
- TEXTSEPFONT: a separator `\textbf{:}`, `\textsc{x}` or `\textcolor{red}{:}` becomes a plain `close=` string and loses its font and colour (an `\emph{:}` keeps its italic, typeset in the tag by OD #1303).
- LXTAGSIZER: Perl's `\lx@tag` has `sizer => '#4'` (Base_Utility.pool.ltxml:997); the Rust constructor has none.
- MATHATTR: math in another attribute is written as its TeX source (Whatsit.pm:163-165, :217-223), e.g. a footnote mark `\ensuremath{\dagger}` → `mark="$\dagger$"` (Perl the same); the mark renders from its tag.
- MBOXLABELSEP: an empty `\mbox{}` label is zero-width in TeX (no separator, caption3.sty:1673-1675) but builds an empty `<text/>` here, so the separator shows (main shows its source `$|$`).
- BIBLISTRES (docs/SYNC_STATUS.md): AASTeX 7 sets emulateapj's `\def\@biblabel#1{\relax}` too (TL aastex701.cls:7947), and the label is now `(n)` since #1324 (1310.5776 emulateapj, astro-ph/0410239 aastex).
- OVERPICSCALE (2026-12-16-ar5ivchecks.md): under `[abs]`, `width=\linewidth` fills a 458-unit frame but `\put(385,…)` lands at 532.7 (×1.38) (2406.16860 S2.F2, ar5iv 560).
- SCALEBOXTIKZCLIP (2026-12-11-ar5ivaudit.md): also 2402.15332 S2.F1 (ar5iv 461): the box (51.6 px) is shorter than its picture (81.5 px), and ar5iv.css's `overflow:hidden` crops the bottom row.
- STAMPWORKTREE (tooling): a dev build's banner revision lags HEAD in any checkout (latexml_oxide/build.rs:36-45, no VCS rerun-if-changed by design); audits that compare builds set `LATEXML_GIT_SHA`.
- NEWMINTEDBEGINTAIL: `\begin{pythoncode} junk %` keeps the next line with the commented-line Warning and drops "junk" silently, where fvextra Errors (and drops both).
- NEWMINTEDNEXTLINEOPT: `\begin{pythoncode}%` then `[1, 2] = 13` reads `[1, 2]` as keys (2 Warnings) yet keeps the whole line as code; pdflatex takes the options, errs 3 times, prints no line. Same on MAIN1348.
- LSTREPEATBEGIN: after a `%`-ended `\begin{code}` (or tcolorbox listing), a line repeating the begin is dropped by the listings reader's text test, as pdflatex drops it, against our keep rule.
- TLY (note for the row; DG 2026-12-17: "we will not always have the TL information of the original source, so when we provide the capability to work on multiple versions, we should keep it") — hepunits (OD #1307) is a client: where a conversion's TeX Live year is known it may read 1.1.1 alone before TL 2020 and 2.0.0 alone after; the union reading and its two-shape `\unit` stay the fallback where the year is not known.
- AUTHBLKNOAFFILLAST — with no `\affil`, pdflatex prints only the last of several authblk `\author` calls (`\AB@author` is overwritten by each, authblk.sty:128 and :168); we and Perl keep every name, the better content. Proposal: a settled divergence, or leave it.
- LIPICS18NAMEFN: lipics-v2018 `\author{A\footnote{x}}{U}{}{}{G}` prints "A12"; ours a "Note:" contact and funding 1. Synthetic only.
- LIPICS18NOCOPY: `\documentclass{lipics-v2018}` with no shipped copy keeps LaTeX's `\author`. 0 of the census's 7.
- SIXEXPANDPARTIAL: siunitx's number readers expand partially where Perl's siunitx.sty.ltxml:406, :420 `Expand` in full (only the unit reader, :1132, is partial). Unprobed; no witness.
- LSTESCAPELEAK: an `\input` inside a listings escape now gives Perl's line ends ("x y"), pdflatex "xy": our catcode 5 for `^^M` where listings makes it active (13); pre-existing, shared with Perl (OXIDIZED_DESIGN_DIVERGENCES #1320).
- LOOP423: replace the row's text. Run 423's loop Fatals (`Timeout:PushbackLimit` 228, `Timeout:Recursion` 106): re-sampled 40 on MAIN1366 (agent_reports/2026-12-17_rootcause_LOOP423.md), 11 convert with no Fatal (fixed by later merges), 1 is now a Timeout:Convert (2006.08911), 28 still loop. C1 fixed by LOOP423C1 (OXIDIZED_DESIGN_DIVERGENCES #1319: under `\documentstyle` a redefinition that would expand into itself is dropped; math0403365, physics0403131, math0403213). Left: C2 the author's own `\def\label#1{\label{#1}…}` (2209.11428, 2003.02593; pdflatex fails too: not ours); C3 tikz/pgf parse cascades, mixed (2203.08441, 1712.00790, 2604.22009, 2507.02203, 1412.8411, 2607.00661); C4 pgfplots table-read failure leaves the axis open (2109.10302, 2010.06992, 1709.04302, 2410.06382, 2211.11156); C5 `\expandafter\def\expandafter\label…` over our constructor `\label` (1910.11719); 15 single papers (report §2), two of which keep a non-empty document after the Fatal (2507.15382, 2611.40339; R35.A); 3
- DTLX: its "nicefrac in xymatrix" mention (1103.1294) is rooted wider: `\nicefrac` in an `\xymatrix` cell errs 16 times (`\fi`, `\else`, `}`) even with no arrow, and the "Dimension too large" Errors are fallout. Perl errs the same way (SHARED). 0704.0778 (36 E), 1103.1294 (47 E), 2111.02490 (Fatal TooManyErrors; `\prodsum = \nicefrac{\prod}{\bigoplus}`, :476); pdflatex 0 `!` on all three. Fold into DTLX, no new row.
- QA14K3, more witnesses (RC_PGFDIMEN root A, pdflatex 0 `!` on each): 1506.02515 (cvpr in a minipage, 496.86 vs 237.14pt), 2112.06692 and 2602.19673 (501 Errors and a Fatal), 2604.14869 (IEEEtran with geometry: 501 Errors and a Fatal). The last is a second site: `geometry_sty.rs:95` `install_svg_page(…, true)` (`columns=true`) raises `\columnwidth`/`\linewidth` to `\Gm@tw` under `\if@twocolumn` (505.89pt inside a tikzpicture), where geometry.sty's `\Gm@changelayout` (geometry.sty:1122-1129) halves the column (pdflatex 246.945pt).
- PGFFIX: a top-level `,` is pgf's collect operator (`2*3 , 5` gives `{6.0}{5}`, 0 `!`); ours reads `6.0` and drops the rest silently: `\pgfmathparse{2*3 , 5}`.
- ARSCSSMINFONT and LISTINGFONTSIZE stay open until ar5iv-css ships the floor: the engine half is done, every relative size is also `--ltx-font-scale` (OD #1333). Measured with ar5iv-css 0.9.8 in Chrome at 800 and 1400 px: a floor of 0.6rem lifts the smallest text from 5.04 px (2203.07814) and 8 px (1611.02036) to 9.33 and 9.6 px; p-column cells sized by TeX for the small text then wrap (1611.02036 Table 3: 1 row at 0.6rem, 6 at 0.7rem, none at 0.55rem), and listings in side-by-side minipages scroll (2203.07814 A6.F14/F15: scrolled lines 106 → 147 at 0.55rem, 171 at 0.6rem, 182 at 0.7rem; all in `overflow-x:auto` listings, none lost).
- QBEZENDEXP, ENDDOCOPENENV (both stay open, a ruling and a corpus A/B of their own): as an Error naming the innermost environment (`\@checkend{document}`, latex.ltx:15394, `\@badend` :8984; a group or conditional left open alone stays the Warning, tex.web §1335) QBEZENDEXP gets 1 Error `\begin{picture} on input line 3 ended by \end{document}` (pdflatex 3 `!`; "B." is lost in TeX too, pdflatex prints only "A"); the change flips ~19 guards pinning the Warning (`batch65c` ×7, `batch54` ×3, `64y`, `65i`, `65n`, `74b`, `98d`, `regfixj`, `lstescapeleak` ×2, `minteddispatch`).
- BIBLENIENT: the rc2 `.bib`-field regressions (OD 1335): 29 papers with 2 to 32 Errors from `$$` titles (since `display_bound_vertical`, OD #1284) and an extra `}` in a field (since OD #1219) convert with 0 Errors and keep every entry. No SYNC row is closed: the cluster was filed in RC_RC2ENV_2026-12-19, not in SYNC_STATUS.md.
- BOX395 (fold): a kernel caption (no caption.sty) whose argument is a lone command, `\caption\textbf{…}`, is pdflatex's 2 `!` (`\textbf` takes `\sbox`'s `\color@endgroup`, latex.ltx `\@makecaption`); ours 0 now, text kept (MAIN1399 2, from the list copy). With `\listoftables` pdflatex errs 3 times reading the `.lot`; ours 0. A robust last command (`\DeclareRobustCommand\rob[1]`) in the list copy reads the stand-in, `()` in the toccaption. Named in OD-1219. BOX395's weight 2 → 3 with this fold.
- LUATEXPARAMS: `\mathnolimitsmode`, `\mathitalicsmode`, `\scantextokens` defined under pdfTeX (pdflatex none); move under `unicode_engine_profile()` with luatexbase_sty.rs:35's `\let`.
- A11YPOPFOCUSVIS: the Esc rule keys on :focus-visible; Firefox mouse-open + Esc, and re-click close everywhere, bring the hover preview back; Safari untested; :focus would lose hover until blur (DG).
- A11YPOPPRINT: a footnote prints in brackets after its mark; a note open while printing prints at the top of the page (the browser keeps it in the top layer); margin notes, `\thanks`, endnotes and a footnote whose mark is in a link (no popover) print no text (main alike).
- REFUSEDGROUPLOCAL (xyregr.md) also has a `\begingroup…\endgroup` form, which a brace-depth counter misses: `\renewenvironment{thebibliography}[1]{…\begingroup\def\foo{GL}\endgroup\list…}` then `got:\foo.` in the body: pdflatex `!` Undefined control sequence, ours "got:GL." (re-review XYREGR REFUSEDENVCURRENVIR r2 t2).
- PJABEGIN / BEGINONLYENV: rcdj's rcdcom.sty:289-295 (LaTeX 2.09's `\begin`) is the same family; adding `\lx@setcurrenvir{#1}` to it took nlin0503018 from 30 Errors to 1 (22 `\end{equation}`, 2 `\end{itemize}`, 5 undefined gone) and +22 words (RC_XYNLINVOL_2026-12-20). This branch fixes the 5 undefined (OD #647 also reads `\@currenvir`); the "Can't close environment" Errors remain (the RC's nlinvol_eq repro: 2, pdflatex 0).
- OD #647 limit: a `\@currenvir` changed inside the environment's own group (`\def\@currenvir{other}`, `\let\@currenvir\relax`) hides it under a 2.09 `\begin`: `\volume` stays undefined where pdflatex prints "V. 1. V. 2." (review XYREGR REFUSEDENVCURRENVIR r4; base alike).
- KNOWN_PERL_ERRORS #220 (xytree): the TL manual xytree-doc-en now gives 18 Errors and a Timeout (two broken `\xytree`); repro `/home/deyan/data/pk_wt/scratch_TLMANREG_T/rep/xyt4.tex`. To fold into the entry's text.
- LOOP423: C4 closed by LOOP423C4 (OXIDIZED_DESIGN_DIVERGENCES #195, `}` too): an `\endgroup` meeting a `{` group or a box its reader is reading gets "Missing } inserted" (tex.web §1064-1065), so pgfplots' empty legend `\matrix` no longer leaves the axis open to `Timeout:PushbackLimit`. 2109.10302 (0 → 9,358 words), 1709.04302 (0 → 6,176), 2010.06992 (0 → 11,575) convert with no Fatal; their table-read Errors stay (two are TL 2025's own, the third is FCCASE). Left: C2, C3, C5 and the single papers.
- Stage 3 sibling, open: `\begingroup\halign{#\cr a\endgroup\cr}` — pdflatex 4 `!` (TeX's `}` into the cell's `align_group`), ours 1 Error unchanged (repro `boxes-groups/endgroup_in_halign_cell_stage3`, K9 Stage 3).
- Kept at Perl's one Error, where TeX inserts `}`s: a frame a binding opened in the way (`\begingroup\parbox{2cm}{x \endgroup}`: our `\lx@hidden@bgroup` where latex.ltx has `\@begin@tempboxa`'s `\begingroup`; pdflatex 2 `!`), and no `\begingroup` below (`\hbox{a\endgroup}`: pdflatex 3 `!`, "Extra \endgroup"); unchanged from main (the `\parbox`: pdflatex "ACD", ours "AabCD").
- Kept at Perl's one Error, a math shift in the chain: `A\begingroup$x\hbox{a\endgroup b}y$C\endgroup D` — pdflatex 5 `!`, ours 1 Error, the same text (review row R1, r17).
- A binding's reader in the chain (a `\section` title's groups, `\caption`'s box argument) keeps Perl's one Error per digestion where TeX inserts `}`s: `\begingroup\section{a\endgroup b}C\endgroup D` pdflatex 3 `!`, a `\caption` 6; ours 1 per digestion (2 for a title digested twice), the same words (review row N2).
- LaTeX's box commands open `\color@begingroup` inside their `\hbox` (latex.ltx:16087, :16129, :16143); our `\raisebox`/`\sbox`/`\makebox`/`\fbox`/`\parbox` bindings digest the argument in a binding frame, so an `\endgroup` there gets no `}` from it: `A\begingroup\raisebox{1pt}{\hbox{a\endgroup b}c}C\endgroup D` pdflatex 3 `!`, "Ac CD", ours 5 Errors, "AabcCD" (main 1); `\sbox0` instead: pdflatex 3, "Ac CD E", ours 5, "AbcCDE" (main 1, "ACDE"). Marking the binding's frame a `\begingroup` target would let an `\endgroup` end a binding's argument (review S2).
- pgfplots `legend to name=L` with all plots empty: pdflatex 5 `!` (the same empty `\matrix`), ours 0 Errors on main and after LOOP423C4 (the named legend's matrix is never built); not this mechanism.
- PSFILEWINDOWEMPTY: a `psfile=` window or `clip` box that cuts all the ink draws nothing in dvips; ours keeps the figure whole.
- PSFILEHSIZEUNIT: `hsize=3in` is dvips's `3 @hsize` (a 3 bp window); ours keeps Perl's `width=3in`, per the brief.
- AUTHGDEFTEXT: `\end{tabular} and \begin{tabular}` (a word between two author tabulars) is no `\and`: one creator whose affiliation runs "Gamma University and Delta Writer Epsilon Institute" plus the emitter's "span no balanced run" Warning, as the kernel `\author` with the same value gives. Synthetic only.
- FM-14 (DEFERRED_FAMILIES.md:112, jfpc's `\@author` built from its stores) is stale: `hand_offtable_stores` hands it on (1503.05530, one creator on main).
- 1204.4734 (LaurentianThesis.cls) ships its sources as `.tex.cry` only: no main file to convert.
- REGTAIL: the `\@metaauthor` 5 (snapshotmfo.cls: 2404.01190, 2403.06344, 2407.16648, 2405.13709, 2408.09294) and `\email` 4 (cccconf.cls: 1504.04240, 1505.00430, 2506.09623, 1905.10118) clusters are fixed by REGTAILFM (each 1 → 0 errors), so 190 → 181 of the 192 still err; NOLTAAUTHOR stays open.
- LOOP423: the loop right at `\begin{document}` closed by LOOP423REST, one mechanism each: quant-ph0211014 (tabbing rows ended with the author's `\cr`), gr-qc0309110 (the kernel's `\thesubequation` a `Stub`, OXIDIZED_DESIGN_DIVERGENCES #408), 2611.18145 (`\pdfstringdef` is `\lx@pdfstringdef`, OXIDIZED_DESIGN_DIVERGENCES #824), 2508.18788 (booktabs rules through `\ltx@saved@hline`, KNOWN_PERL_ERRORS #39); and 2610.37668's appendix loop (unicode-math `\symbfit` its own constructor, not `\boldsymbol`). The amsart/amsbook pair is no Frontmatter matter: 1704.02889 joins LASTBOXROW (qbordermatrix.sty:100 `\lastbox` takes the whole alignment; RUST-ONLY, Perl survives by KNOWN_PERL_ERRORS #432), 1910.11719 stays C5 (a one-level `\expandafter` redefinition of the `\label` constructor; SHARED, Perl Fatal). Left: C2, C3, C5 and the single papers.
- SPANMATHCOLGROUP: a `\def` in a template (non-`\omit`) math `array` column survives a `\span`: `x & \def\x{B}a\span [\x]`, pdflatex "[A]" (the `$` group), ours "[B]" (base, Perl alike).
- SPANOMITTOMATH: in an `array`, `\omit a\def\x{B}\span b [\x]` (the span into a template math column) prints "[A]", pdflatex and Perl "[B]": the text box closes at the `\span` (base alike).
- SPANPASTROW: `x & y & \omit a\def\x{B}\span\omit b[\x]` past the last column of a `{ccc}` `array`: TeX changes the `\span` to `\cr` ("b[A]" starts a row, tex.web §792); ours keeps "a" and "b[A]" in a fallback column, 1 Error (base alike; guard `kernel-alignment/span_omit_past_the_preamble_end_takes_the_base_path.tex`).
- `\large` inside math rescales our math font (TeX keeps the formula's sizes): `$\large a\ b$` 15.08pt, pdflatex 13.49pt. Synthetic.
- An `\hbox` in a script takes the script size (Perl Stomach.pm:531-536), TeX the text size: `$x_{\hbox{$a\ b$}}$` 16.76pt, pdflatex 19.13pt. Synthetic.
- `$f(a,\ \ b)$`, `$\{a,\ \ b\}$` stay unparsed, as on main: the comma's Perl-weighed 10pt padding makes a WIDE_PUNCT, which no rule takes in a fence. Synthetic.
- TXTSYMUNAVAIL stays open: a text symbol neither its encoding nor a default defines (`\dj` under `[L7x]{fontenc}`) is dropped silently where pdflatex errs "unavailable in encoding".
- `\ref{\makecell{one \\ two}}` still loses the cell's words (a label is no text), as pdflatex's "??" does not: TeX prints them after "Missing \endcsname inserted". Each such argument is one Error and about 1.3 s (1904.06350).
- FMCUTREADER part 2 is v0.8.2: agn_authors.sty's recursive reader loses one author (1912.08447, 2008.11631, 2406.19914).
- CYCLEOOMCAP: the list that grows is a `\edef` body's token list, not the pushback; the oom Fatal's wording is wrong there.
- XYROWHEIGHT's Fatals (1312.7155, 1104.3607) come from measuring an 11pt or 12pt body at 10pt: DOCPTSIZE, v0.8.2.
- ARROWGLYPH also covers `\textrightarrow` (5.0pt, TeX 9.998pt) and `\mapsto` (0.00002pt, TeX 10.0pt).
- PAIRUNIT's measured reach is 14 papers (2305.11699, 2602.07369); site `read_pair_float` (base_parameter_types.rs).
- I802R left: about 25 frontmatter queries, make_index's placeholders, svg.rs:715; no arXiv reach.
- IMGINTENT inside floats is FIGURE_MODEL's; outside floats it is INTENT-TEXT, v0.8.2.
- MEMCHECKUNINIT: valgrind reports 32 uses of uninitialised values on main, no invalid read or write; not placed.
- GROUPDEPTH: a bare `\begingroup` loop runs to the memory fuse in 5 s; TeX stops at 255 levels.
- CITEKEYPRINT: 1803.09981's citations print the key where the PDF has [5]; not traced.
- ISSUE1134-AR5IVCSS: only half of it shipped in ar5iv-css 0.9.9; a lone box in `flushright` is on its main (#96).
- **A text command dispatches on the font encoding only while typesetting** (latex.ltx:9871-9888): in `\protected@edef`, `\typeout` and `\bibitem[…]` it stays one token. Guards `unicode-catcodes/*_waits_under_protect.tex`.
- With `\protect` left at `\string`, `\noexpand` or undefined, a declared text command prints nothing, as in pdflatex.
- `\UseTextSymbol{OT4}{\cs}` typed in a `\protected@edef` is stored expanded (robust in latex.ltx:9966); it prints alike.
- tipa's `\textipa{\|[t}` stored by a `\protected@edef` prints `∥[t`, pdflatex t̪: `\|` expands to our internal there. Before the batch too.
- SOLEFIG: FIGURE_MODEL.md 5.1 rule 3 halves the image of a figure that is a `{0.5\linewidth}` minipage (`f` is of the line, the box is half of it); SOLEFIG leaves such floats alone, batch 5 must size them.
- `docs/SYNC_STATUS.md:242` still names `dmtcs_two_authors_affiliation_lost_red`, now `dmtcs_two_authors_share_unmarked_affiliations`: drop it there.
- ifacconf: `\thanksref{First}` naming an address, and one `\thanks[k]` named by both `\author[k]` and `\thanksref{k}`, link only the `\thanksref{k}` names (0 of 600 papers).
- No column: iopart, svjour3, siamart, aastex (no TL class), acmart's one-column formats, compsoc, shipped class copies, a REVTeX substyle file of the paper's own (1406.1006), and a REVTeX page whose grid the engine does not track.
- `docs/SYNC_STATUS.md:450` (FMPOST8 ORCIDINNAME) says that MRM's `\orcid` keeps the raw TeX in its `href`: no more.
- OLDFONTROBUST is FATNEST1's item (1906.05984 and 2410.10464 too).
- LASTBOXROW: nine Fatal papers loop on `qbordermatrix.sty`'s `\lastbox` (1110.5305, 1704.02889, 1711.05309, 1912.08505, 2110.03356, 2308.12232, 2310.18618, 2501.01655, 2404.00655); Taylor's `diagrams` (0805.0686) reads cells the same way.
- BMMARGIN: `\afterpage` that re-arms itself ends 11 papers (2611.40339, 2611.01701, 2611.41502, 2610.39882, 2611.28697, 2611.22281, 1912.01249, 2611.15154, 2610.08444), not 2; some place a saved float only once the page number is reached.
- SCALEBOXMATH: about 510 of 35,942 sampled papers scale a box in math; the shrunken width is kept and the factor dropped, so the glyph overprints the next token. Cure: carry a uniform factor as `font-size` and drop the size; rotation and mirror later.
- SIFIGPAD: `round-mode` is not implemented at all, so numbers are not rounded either (98 papers).
- MINTEDESCAPEUNKNOWNLANG: `cpp`, `rust`, `julia`, `yaml`, `javascript` fail too; 9 of its 10 papers ship Pygments' own output.
- PSMATRIXFIGLOSS: the cause is pst-pdf's pdfTeX mode, which swallows every `psmatrix`; six figures of the paper; in batch PSTNODE.
- CITEWIDTH (v0.8.1) is wider than its row: a citation is measured by its keys, a `\ref` by its label's name (Perl alike). 18 of 60 sampled papers with `\resizebox`, `\cite` and a table scale one that holds a citation. It shows in TikZ nodes and under LaTeXML.css; ar5iv.css switches table scaling off. Cure: a sizer with stand-in labels.
- GFXSIZER has more witnesses: 0711.3416, 0712.0944, 0908.4117, 1012.5584, 1304.7309.
- PANELPARBOXIMG's stylesheet half is on ar5iv-css main; the converter half is batch BOXEDIMG.
- LINEPAGEPAPER's reach: amsart with geometry is 774 of 30,000 papers; their floats state neither line nor column.
- COLNEURIPS's reach: the 2020, 2022, 2023 and 2024 styles are 186 of 30,000 papers.
- 2407.16774 takes 128-179 s of CPU, near the fleet's 180 s limit, so it passes or fails by load.
- The math parser's time budget makes an output depend on load: 1001.0023 has one formula more or less parsed when eight conversions run side by side, and the same bytes when four run alone.
- Reach: PICLINEPAR 3 papers (a drawing over text), AAV8ORDER 3, ZEROPICBARE 2, CLIPBOXWD about 20 of 35,942 sampled; the others one paper or synthetic. PSJUNKHEAD is a v0.8.1 regression without a paper: all 23,332 PostScript files of 8,000 sampled papers start with `%!`.
- Single-paper rows that lose words or whole figures stay in v0.8.1: MAKEBOX0FIG, WRAPALGCLIP, PSMATRIXFIGLOSS, LSTLINEBGRD, FLOATROWBOX, PARPICFIG, TIKZMARK.
- BIBCITESTORE: overcite and cite.sty print a run of numbers one by one, "1), 2), 3)" for "1)-3)": the number is a link.
- BIBCITESTORE: a label whose command only the `.bbl` defines (alpha.bst's `\etalchar`; `\natexlab`, 1109.1172) keeps "?" (1 Info, no Error).
- BIBCITESTORE: the heads are read with the meanings of the first citation. A key keeps "?" (1 Info) where its heads disagree (a key repeated in one list too, where TeX prints the last), its label reads a counter, or its only head may not run (a switch's untaken branch, a conditional that is not known, a macro's dropped argument).
- BIBCITESTORE: a head TeX drops unseen by the scan prints its raw key, with 2 Warnings, where pdflatex prints "?": a macro's macro (`\def\drop{\dropit}\def\dropit#1{}`), a switch true at the citation and false at the list, `\ifthenelse{\boolean{long}}{\bibitem[C]{c} F.}{}`, a `\def` body never called; no arXiv witness.
- BIBCITESTORE: a label macro redefined between the citation and the list prints its earlier meaning, with 1 Warning.
- BIBCITESTORE: an unprotected `\citeauthoryear` label that the first citation's group redefines keeps "?" everywhere.
- `\let\bibitem\mybibitem` ends in a PushbackLimit Fatal, before and after BIBCITESTORE; pdflatex 0 errors; synthetic.
- RELWF: PR-1 (runtime) is done: the embedded formats serve only without a TeX tree or where it does not build one; the `cli` image has its own dumps (not built here: `docker.yml` runs its self-test). PR-2 to PR-6 stay open.
- DUMPTRIM: its "or on a tree whose … match its `# source` stamps" no longer holds; one embedded year is enough at run time.
- RELWF1: a `plain.tex` cut short without an error still makes a format (it has no `\dump` to miss); synthetic.
- RELWF1: a `TEXINPUTS` copy of `latex.ltx` turns kpathsea to its subprocess backend, which stamps the copy, reads the tree's.
- PSTNODELABELS's batch also takes PSMROWEND: a psmatrix row ended by `\\ ` with a space opens a cell too many (0704.1969).
- `\renewcommand{\align}[1]` and other redefined locked commands (2008.01252 keeps a fifth of its words; 1311.6759's `\bibliography`) wait for a ruling.
- LABELNUM1 left out, no witness: a negative listings `stepnumber` counts up; `showlines=true` prints no blank lines at a listing's end.
- subcaption defines a sub-type's environment for each `\DeclareCaptionSubType`, not for every type caption knows (`\subcaption@DeclareType`); no witness.
- A listing's id in a class with chapters follows its number: `LST2` is `Ch2.LST1`.
- `\begin{align} \intertext{Hi} a &= b \label{x}` numbers `a = b` 2 (TeX: 1): the first `\crcr` is no row after the preamble's `\cr` (tex.web §785); `digest_alignment_body` starts with `lastwascr` false. No witness.
- A declared character is the `\protected` `\lx@utfviii@defined<char>\u8:<char>` (`sect08.rs`, utf8.def:55-112), not `\ifincsname…\else\expandafter…\fi`: same output, +0.35 % instead of +1.7 % on a Cyrillic page.
- Under `[latin1]`, `\DeclareUnicodeCharacter{00E9}{NO}` changes the byte E9 (pdflatex prints é: utf8.def:207-221 defines only `\u8:…`); `sect08.rs`. Synthetic.
- A `\label` key with a declared `\ensuremath` character runs the replacement: `LABEL:sec:$\mathbb{C}$` and a Warning per use; TeX keeps the character. References resolve. Synthetic.
- No defect: an author's `$` straight in `\mathllap`, `\mathrlap`, `\mathclap` or `\cramped` (`$a\mathllap{u $y$ v}b$`) is invalid in TeX for each of the four; in an `\mbox` there it is clean.
- `\so{u $y$ v}` (soul) and `\accentset{u $y$ v}{b}` (accents) in a formula still err on the `$`; no arXiv witness.
- A binding whose real command sets an argument in an `\hbox` declares it by the parameter type (`HBoxArgContents` for text, `HBoxMathContents` for `\hbox{$…$}`) or digests stored list entries with `digest_stored_entry` (`latexml_engine/src/text_box_args.rs`).
- Two unequal positive factors (`\scalebox{0.5}[1]{$V$}`) in a formula are still unwrapped, as in Perl: the glyph is full-sized in the scaled width. No witness.
- `\mathsmaller`/`\mathlarger` are style steps in relsize.sty (b is 7pt in `$a \mathsmaller{b} d$`), ours 83% and 120%.
- A box in a `\scriptstyle`, a root's index or a part of `\choose` or `\over` keeps the script's size (TeX: 10pt).
- With amstext a box in a `\DeclareTextFontCommand` command in a script is set at 10pt, TeX's at 7 (its box is unmarked).
- A `\left(` round a scaled box keeps its text size in Chrome where TeX's grows with the box.
- `\vec` is measured by its accent (6.5pt), so a turned box round `\vec{AB}` states too small a width.
- `\rightarrow` and `\to` measure 5.00002pt by 7.14444pt, the size of `\vec`'s accent (cmmi "7E); TeX's 10.00002pt by 3.66875pt. `\longmapsto` measures 7.5pt, TeX's 16.11119pt.
- `\rotatebox[units=6.283185]{1.5708}{…}` turns by 1.5708 degrees: `units` (grfguide) is not read. scalerel's `\scaleto`, `\stretchto` and `\scaleleftright` keep the object's own size.
- NICESCOPE left as they are, print layout: `\cline`, `\multicolumn`, `\dotfill`, `\cellcolor` and `\rowcolor` in a body are the kernel's and colortbl's; `\OnlyMainNiceMatrix` shows its text in an exterior row or column too.
- A `\\` that a macro holds in a `\Block` of a column without a width (`\Block{1-1}{\two}` in a `c` column) still ends the row: the binding sees no `\\` to build the block's table for. No witness.
- Text after a `\Block` in a column with a width starts a new line (`\Block{1-1}{Beta} (note)`; TeX and MAIN1458: the same line). No paper of 131 shows it.
- A list with a `\\` in a `\Block` of an `X` column is an error in TeX itself (nicematrix.sty:7316).
- BMDOLLAR: `\bm{$x$\quad$y$}` keeps one Warning that pdflatex does not have; `\,`, `~`, `\hspace`, `\cite` and `\textcolor` between two formulas are errors in TeX too.
- BMDOLLAR: amsbsy's own `\boldsymbol` (amsmath without bm) errs in pdflatex on every shape (4 to 35 errors) and is unchanged.
- BMDOLLAR: a macro under `\bm` is looked into only while it holds a `$` outside braces, boxes and conditionals; `\bm{\m}` with `\def\m{\ifx…$x$\fi}` or an xparse command keeps the base's Warning (pdflatex 0), the formula is right and bold.
- RELWF: PR-1 (runtime) and PR-2 (one embedded year, the suite on it, the five-year gate, Windows with TeX) are done, with PR-6's RELEASING.md text for them; PR-3 to PR-5 and the Homebrew `test do` stay open.
- DUMPTRIM: one year is embedded; only its `LATEXML_NODUMP` measurement, needed before embedding none, is left.
- RELWF2: a dispatched CI.yml skips its Linux jobs (`paths` is empty there); release-dumps.yml with `rehearse` runs them.
- ALGNOWRAP, LSTLINEBGRD and WRAPALGCLIP share CODEBLOCK's files. WRAPALGCLIP needs a witness that may be used in tests.
- IMGCELL: images of one table drawn at different scales (1606.00144 figures 2-8, 1403.6193 Fig. 8, 2505.06393 Figs 5-6, 2509.22283). "No wider than the width attribute" is wrong: 1105.3736 and 2006.01873 fill the column in the PDF and today, and would shrink to 39 % and 78 %. PANELS settles it (FIGURE_MODEL §1); in cells outside figures 2 of 6 papers change by little.
- Settled, no row: `\afterpage` tables numbered in page order (2605.13555), a `\label` after `\section*` (TeX's stale number), 2202.12336's `fig:prd*` (its own `subfig` default), 2002.07641 (OD #793).
- A straight `\dir{-}` keeps the driver's common 1px stroke, as its slanted lines, curves and frames do; TeX's 0.4pt (0.55px) for the rules alone would print them grey beside those.
- A circle and the cross of its `\targ` share their centre now; the nested picture that holds them stands 0.9px (`\targ`) or 1.2-2.5px (`\controlo`) above its wire in Chrome with ar5iv.css, as before: XYFOSTRUT.
- OPENBOX, add: `\frame` outside a picture swallows the text after it (2402.13113; about 70 of 36,000 papers); `\dashbox{.40}` prints "40." (hep-ph0308188); `\hyperdef`'s raw text; `\mathop{` over a cell's end.
- FLOATCAPS, add: `\captionof{figure}` after sub-figures takes the number already stepped, so every later figure is one behind (2607.12114, 2512.24162); `{subfigure}` in a table counts by the figure; `\ffigbox`; an anchor in a caption goes to the list of figures' copy (1607.05979: 23 dead links); a `\label` after the table in a `\captionof` minipage (2403.06741); capt-of's table in a figure (2110.12052).
- NUMBERS, add: a raw class's `\newcommand\labelenumi` is ignored (jpconf); ieeeaccess's paragraph form.
- LABELWHERE, add: ntheorem's unnumbered theorems step their counter (0911.2023); a raw step beside a starred heading in any order.
- LISTCODE, add: `\begin{lstlisting} [options]` with a space drops the options, and with them its escaped labels (1805.00923).
- FIGROWS, add: `collapse_float` dissolves a minipage of sub-figures that stands beside another panel.
- PAGECOPIES, add: `\epsscale` and `\plottwo` are ignored (88 of 376 aastex papers); elsarticle's `times` drops the size option.
- OWNFILE, add: a file that loads its namesake (a declared copy that starts with `\LoadClass` or `\RequirePackage` of itself) is read as the author's; 1507.01872's own `units.sty` meets our binding (101 Errors and a Fatal).
- SECR splits: the forged log line and the Lua child's channel stay in v0.8.1; the orphaned texlua and LUAOSBOX go to v0.8.2.
- LINEPAGEEM: scaled figures of a 12pt class do not fold (1307.3809, 1607.07806, 1809.03266).
- TABLECOM-RESIDUAL: only FLOATFOOT is left of it.
- ntheorem prints a later `\theoremsymbol` after theorems declared before it was loaded, and gives a `nonumberplain` theorem's `\label` no number (TeX: its counter's); the Springer classes' theorems no longer, a paper's own `\newtheorem` in svmult v5.5 still. No witness.
- A paper that edits its svmult.cls `\maketitle` (1907.09236: `\setcounter{chapter}{3}`) is numbered as the published class: sections 1.2, TeX 3.2.
- svmult's `\title` sets the numbers again, so a `\numberwithin` before it is lost, as in TeX.
- The pseudocode bindings' own `algorithm` counter exists where TeX has none: `\newtheorem{algorithm}{…}[section]` after the package does not restart (TeX 2.1, ours 2.2; synthetic). A document's `\newcounter{algorithm}[section]` or `\newtheorem{algorithm}{…}[section]` before algorithm.sty loses the section (TeX 2.1, ours 1; float.sty:67-69 keeps it; 1808.09392, 2601.17318, both aamm.cls). As before this batch; batch NUMBERS.
- algorithm2e: `\nllabel` without `linesnumbered` under `algosection` gives the algorithm's number (TeX the line's). Synthetic, as before this batch.
- siamart loads cleveref with `capitalize` (siamart250211.cls:1377), our binding without: `\cref` prints "algorithm 1.1", TeX "Algorithm 1.1". As before this batch; no paper checked.
- RELWF: PR-3 is done: five build legs beside the suites, then `release` publishes their files and builds nothing; a dispatch of release.yml rehearses all of it but the publication. PR-4, PR-5 and the Homebrew `test do` stay open.
- PICDEPTH — the ar5iv.css edits, in the rule for `.ltx_inline-block.ltx_transformed_outer:not(.ltx_figure,.ltx_table, foreignObject *):has(.ltx_picture)…` (twice): `mtext *` in its first `:not()`, `vertical-align:baseline!important` in its first block; and `svg.ltx_picture{max-width:…}` becomes `svg.ltx_picture:not(mtext .ltx_transformed_inner *)`.
- SUBPREAMBLEGLOBAL: a pgf library a sub-file loads is global now; a package loaded in sub-preambles only (`\usepackage{tikz}` in two sub-files, none in the parent) still leaves the second without it (pdflatex 0 `!`, ours 3 Errors, main alike).
- `tools/old_texlive_names.txt` lists the kernel and expl3 names the 2022 or 2023 formats lack; regenerate it with `tools/old_texlive_names.py` when the newest TeX Live year changes (the guard `old_texlive_names` reads it).
- 2505.20064's 2 Errors stay: `\begingroup … \href{…}{Matteo Scandi\endgroup}` closes, inside `\href`'s argument, a group opened before it, which our `\href` digests in a box of its own; name, link, e-mail and affiliation are right.
- LOCKEDSECTREDEF: `\renewcommand\section{\setcounter{equation}{0}\oldsection}` is refused, so equations are not reset per section.
- LOCKEDSECTREDEF: a redefinition that only prints text loses the text (Perl too). Witnesses 0904.4611, 1606.06219.
- PERF: 0.8.0 to #1471, instructions of 11 whole papers: median +1.8 %, from -2.0 % (1903.08850) to +3.1 % (2112.05664, 2101.04560).
- PICRAISE: `\raisebox{0pt}[\height][\depth]` reads both as 0pt (`sect12.rs`).
- PICMATHLOW: `tabular` labels in a picture (Inkscape's text) sit a few px low too.
- INNERSTYLE: also `\boxed` in a script or label, `\sqrt[\textstyle p]{q}`, and `\sqrt[\mbox{q}]{x}` (drawn at 5pt, TeX 10pt).
- Firefox draws no script below 6.7pt, so a full-size box in a third-level script is 13.3pt there.
- `\raise` inside a `\vcenter` gives the same XML as one outside it (TeX: an inner 20pt leaves 10pt); no paper of 3,000.
- `\vcenter` outside math is silent; TeX: "Missing $ inserted"; Perl silent too.
- Limits under any `\mathop` sit 2.7pt too close.
- `\f@size` under `\Huge` is 29.8, TeX 24.88 (Perl's article binding too): with DOCPTSIZE.
- `{\fam2 E_{\rm eff}}` keeps the symbol font; no paper found.
- A loop that peels a vbox with `\lastbox` stops at a display: text, display, text is 3 boxes in TeX, 1 here.
- `\cref{m,l}` on two listings is not sorted; `linerange={3-3,1-1}` prints one range.
- thmtools' `headformat=` other than `swapnumber` turns `\swapnumbers` off.
- `@{}` on both sides of a column measures 6pt too wide.
- A refused `\newcommand` logs an Info where TeX errs.
- The windows-ci workflow has no summary job.
- PANEL, figure model 3c (inline images): parked. An em size for icons gave the panels of one row different scales (2104.02367).
- 3c again: icons in text, captions and cells were right in 684 papers; the figure half waits for ROWS (branch pk/FRACINLINE).
- A block's heading and body are set without their fonts (`\bf`, `\it`: the stylesheet's), so `{\rm (…)}` in a bold heading is not told apart.
- An AMS-TeX document's own `\section`, `\subsection`, `\subsubsection`, `\paragraph` and `\appendix` win over LaTeX's: label.def's papers get their numbers (0902.2281, 1306.2002, math0102077); one that defines `\section` by `\subhead` gets subsections (math9503224).
- The lock on the AmS-TeX pool's `\diagram`, a placeholder, is lifted for AMS-TeX documents (math0312174: 9 Errors to 0).
- PGFMATH: under the fpu, `\pgfsetdash{{3pt}{2pt}}{1pt}` keeps our values (`pgfsys_latexml_def.rs`), where TeX errs ("Illegal unit of measure", 3 `!`) and draws 1pt dashes. No paper seen.
- PGFMATH: `\pgfmathsetmacro\v{.5}` keeps `.5` in TeX, `0.5` here.
- PGFMATH: a function of one argument given a list, `f({1,2})`, gets `{{1}{2}}` in TeX and `{1}{2}` here. No paper seen.
- PGFMATH: tikz-cd's lines are `0.4pt`, TeX's 0.39998pt (its own `rule_thickness` runs now): `\fontdimen8\textfont3` is rounded, TeX truncates (`tex_fonts.rs`, tex.web §571-572).
- PGFMATH: `\pgfmathsetmacro` under the fpu runs pgf's own macros, 1.8 ms a call (54,000 calls: 99 s, pdflatex 14 s). No paper known.
- mdwtab's `{smarray}`, `\tabpause`, `\coldef`, `\collet`, `\colset`, `\colpush` and `\colpop` stay undefined (an Error each); none of the 57 census papers read that load mdwtab uses one.
- `before` that ends the paragraph (`\par`) splits the `ltx:para` that held the text and the list, as `\par` before the list does; `before` with no ink leaves the list where it stood.
- A `RGB` colour under `color` alone was read as `rgb` and turned white (2409.15259): fixed here, pdftex.def:50.
- 1007.0328 ships its main file encrypted (`thesis.tex.cry`): any pick is an appendix fragment, and the new one ends in a Fatal; left as it is
- OLDTLSUITE's CI part: `texlive-compat.yml` builds the test binaries once and runs them in each year's container, 3 shares a year; a new failure or a listed test that passes again turns the weekly run red.
- RELWF: PR-4 is done: CI.yml `notex-format`, required by `ci-success`, runs the release's no-TeX check on the formats of the `cortex` job.
- Row LISTCODE: the listing inside an argument, the escapes' ends and the options after a space are done; its named ranges (2203.00145) are the batch LISTSHOW's.
- A `text only` box of `\newtcblisting` prints its code before its text, where pdflatex sets the text alone; no paper looked for.
- The space after a `texcl` comment's `//` is lost (`//half`; Perl the same): an escape's text is read from a line's start.
- AASTeX 6.3 does not define `\plotthree` … `\ploteight`: a paper's copy may (one of 92 copies sampled), so the binding reads them from the copy (`aastex_cls.rs` `define_copys_plots`).
- UNCLIPPEDWINDOW: 9 of the 11 PDF figures of 1804.03292 are blank from it; also 0708.2995 and hep-th0310124.
- CLIPOSTDEF: `--mathtex` and `--keepXMath` alone do not start post-processing either.
- CLIFORMATS: `--embed` loses to `--whatsout` and to a `.zip` destination in any order.
- CLIPATHPI: the worker's `--path` never reaches post-processing.
- LSPOPTS: a `--server` conversion writes its images into the working directory.
- `[english,persian]` on TeX Live 2025 gives no `xml:lang`; `lscape` with scrhack warns falsely "Cannot patch \landscape".
- 1201.0490: one Error, `\@editor` undefined (jmlr2e).
- 2209.06877 ends in a Fatal (27 Errors); cause not known.
- `\cref` with `capitalize` in siamart: 2510.26465.
- AMS-TeX without amsppt: `\proclaim` is undefined in TeX, here it acts as plain TeX's.
- calc's `(\ifa 3pt\relax\else 4pt\fi)*2` and `\afterassignment` before `\setlength` differ from TeX; no paper found.
- SIZECLO's MPW and PAGEREGS: `\marginpar` now sets `\hsize` and `\linewidth` to `\marginparwidth` where that is above 0; the classes' own values (article 65pt at 10pt, 44pt at 12pt, 4pt in two columns, book 125pt) are set since #1599, and PAGEREGS reads them from the size file (`boxes-groups/marginpar_sets_its_own_line`).
- In sect04.rs `chapters_wait_for_main_matter` replaces book's `no_number_chapters`: the `\@chapter` in force decides (its `\if@mainmatter`, or a counter step without that test), then the class's binding.
- A batch's fragment closes the row that carries the batch's name, not only its parts: rows are counted by name.
- `$x=\lstinline|a b|$` under `basicstyle=\ttfamily` prints without pdflatex's "Command \ttfamily invalid in math mode". Synthetic.
- `showlines` keeps no blank line at the end of a listing (Perl too, listings.sty.ltxml:1330). Synthetic.
- An escape over two lines inside a delimited comment starts no new numbered line, where pdflatex's does. Synthetic.
- Row LISTCODE: its named ranges are done (2203.00145: the 178 excerpts, 1,445 lines, 29,513 words; the PDF has 29,186).
- `gobble` is not applied to a file read by `\lstinputlisting`, `tcblisting`'s among them: listings switches it off there (listings.sty:2119).
- `firstline=name`, `lastline=name` (1.3b's patch notes) stop pdflatex in listings 1.11a ("Incomplete \ifx"): nothing to port.
- A shipped `.def` that declares itself another one by `\ProvidesFile` (2004.05631's tufte-common-tai.def) is now routed as a `.sty` or `.cls` is (OD #1118); no other paper of the 210 converted took the route.
- `\footnote[2mm]{…}` in a tufte paper (1907.09966) prints "mm" in the PDF too: the first `[…]` is the number.
- An image wider than its note was cut by the note's scroll box: `LaTeXML.css`, the twin of ar5iv-css #105. One in a `\resizebox` or `\scalebox` keeps the size its box gives it.
- The 112 open v0.8.1 rows without a live batch were checked on main c2ba9f98044 on 2026-12-23, each on its papers.
- PHYSICSNAME (v0.8.2) also covers a paper's own `units.sty` that is another package: 1711.10439 1210.0342 1904.13344 2009.03633 math0107004.
- A `\scalebox{2}` around a TikZ picture is drawn unscaled with ar5iv.css (4 of 598 papers).
- OPTMISSING loses `--dbfile`, `--prescan` and `--scan`/`--noscan`; `--crossref` stays.
- A `\cite` inside another document's stored title resolves by the bibliography of the document that shows it (`site_db/view.rs` settles its `\ref`s only).
- `--dbfile` shows the errors of an index or nomenclature entry its own document never prints, as printing it does in pdflatex.
- A text-only `\paragraph` through `\ifthenelse`, `\IfEndWith` or `\tikz` gets a number under IEEEtran and mnras (synthetic).
- A raw class that leaves `\p@enumii` undefined has no prefix in TeX ("See 1"), ours article's ("See A1"). Synthetic.
- cimento: `\from{k}` without an `\inst{k}` leaves no mark and no message (LaTeX "(??)" and a Warning). Synthetic.
- `$\displaystyle\sum$` is sized as the text-style operator (7.5+2.5pt, TeX 10.5+5.5pt), so its array row stays 8pt short.
- An `\hbox` in script style is sized at script size (`$\scriptstyle\hbox{y}$` 3.01+1.36pt, TeX 4.31+1.94pt): a tikz-cd `align=` label stays short by that. The box's own size (tex_box.rs), no alignment row.
- TIKZNODETEXT part 1 (line distance in `align=` nodes, a negative `\\[-3pt]` included) is done with ALIGNLINEGLUE; repros `graphics-tikz/tikz_align_line_glue_*`. The centring and the no-wrap rule in LaTeXML.css stay open.
- `\mathop{…}\limits_{…}` is 2.67pt less deep than TeX's (8.17pt for 10.83pt; `\underset` is right): `tex_math::script_sizer` lacks §751's `big_op_spacing`. Pinned as a known gap in `perfect_kernel_batchxystacksizer`.
- An empty `\begin{tabular}{l}\end{tabular}` measures 8.5+3.5pt (TeX 2.5+0): the row begun and never filled has a strut.
- `\afterpage` steps at headings: in 2611.01701 three figures and in 2610.08444 two stand on the other side of a neighbour, so their numbers differ from the PDF's.
- Two captions in one `figure` (2611.41502, Figures 18 and 19): both print right, but a `\ref` to the first gives the second's number, as before.
- `\afterpage` with running text in mid-paragraph sets the text in that paragraph, as before; TeX sets it after the page.
- `$x\marginnote{n}$` shows `\@add@raggedright` and `\sloppy` in the formula's `tex=`, as before.
- An `\afterpage` body that never ends is tried on 400 pages: 60 formulas 0.6 s, a TikZ picture of 20 nodes 12 s. A `longtable` it places beside a text of its own is no float, so it is left out, with a Warning.
- XSLTDEPTH (row of 2026-12-23-rowcheck.md) now covers e-books too: past about 340 levels a page is a Fatal, no longer cut in silence.
- MATHTAIL — the retries for deeper bar fences judge one sample of trees (`semantics/bar_depth.rs`; the recognizer reads the tokens alone, so the depths sample the same trees), and the ASF forest is read after 200 rejected trees (`parser/forest.rs`), ending a sample it settles. Guards: `perfect_kernel_batchmathsample.rs`.
- AMSPPTRESRES's item "a bibitem tagged "0"" is cured: the repro is now `amstex/amsppt_ref_without_a_key_has_no_label` (KNOWN_PERL_ERRORS #1588). The empty bibitem of a blank line after `\ref` stays, untagged.
- FATALHARD: its forest paper 2405.15719 converts with 0 Errors (FOREST).
- ALGOVINTAGE: its last clause, prooftrees' `\forest … \endforest` stub, is cured (FOREST).
- DRAWTEXT witnesses: labels run below their boxes in 2401.08092 (89 of 186), 2403.14608 (34 of 38), 2408.15150.
- CITEWIDTH witness: 2109.12968, a tree 2,740 px wide, its nodes as wide as their citation keys.
- XSLTDEPTH witness: 2503.13751 as HTML with `--source-map` (nested `svg:g`).
- A tree is as wide as any TikZ drawing on a phone: 4 to 6 px text at 390 px for a survey's taxonomy.
- `\mathchar` and `\fam` with a slot the msbm map gives two characters print U+FFFD: a math character is one `char`.
- A symbol font without a bold version is bold under `\boldmath` (pdflatex: medium): `\boldmath` sets the series of the whole formula.
- `\DeclareMathOperator` does not read a redefined `\operator@font` (`\mathgroup\symsfoperators`, 2403.07862, 2312.10789): the name is upright serif.
- FATNEST2's macros in `\input@path` and glossary fields that cite themselves are done (2610.06827, 2006.02337), and babel no longer loads etoolbox (1709.00744); PKGKEY and MISSCLASSFATAL are OWNFILE's, ENUMAFTER FATLIST's, STARTHMSTEP was THMNAME's.
- `1ex` and `1em` in a script are measured in the script's math font; TeX reads `\font`, the text font: `x_{\rule{1ex}{1ex}}` is 3.0pt, TeX 4.3.
- Firefox draws no script below 6.7pt, so a text box in a third-level script, `x_{y_{z_{\mbox{q}}}}`, is 13.3pt there (Chrome 10).
- `\boxed`, `\tagform@` in a script are 7pt for 10; `\text{\cite{…}}` there 10 for 7 (the parts INNERSTYLE does not have).
- `x_{\small\text{b}}` is 9pt, TeX 7 (`\text` reads the math sizes of the formula's end); `$\footnotesize\mbox{b}x$` draws x at 8pt, TeX 10.
- `\scaleto{…}{5pt}` in a script is 7pt, TeX 5.7: the binding does not measure its object.
- With an `.aux` and no `--dbfile`, `\nameref{A-x}` is reported missing and `\hyperref[A-x]{…}` has no link: only `\ref`'s family reads xr's record.
- `\getpagerefnumber{page-LastPage}` (nowfnt.cls:1475) and `zref-xr` read `\r@…` during digestion, which no site database answers.
- An `.aux` whose document the site lacks, declared after one the site holds with the same label and prefix, wins in TeX; ours gives the site's.
- An `\externaldocument` in a box that is never used (`\sbox0{…}`) is lost to the site; TeX's is global.
- An archive is stored under its main file's name (`main`), so two archives of one name are not told apart by `\externaldocument{main}`.
- THMEXPNAME (1504.03674, 1605.09748) and ITEMBULLET (2601.06173) go with LABELWHERE; HYPERNORM (2209.06877) with LOOPENG.
- LOCKSIDEFX: also 2605.25168 (psta.cls). SBX419A-O2: also 2511.05248. ALGO2EBESIDE: `{algorithm2e}` and `{algorithm}` count apart.
- BEGINONLYENV: arabtex's `\begin` gives 70 to 96 Errors a paper (2609.01113 2608.02935 2608.21950 2604.16970); latex.ltx's `\@checkend` compares `\@currenvir`: accept that name.
- BEGINONLYENV: 2609.25833 2605.19628 2609.17235 have the same Error.
- SPILLSEG: ids follow the segment order; the padding of `\,` after a size switch differs (2302.04212, 2502.05244).
- LaTeXML.css sets one-line labels of drawings up to 1.7 px off TeX's baseline: take ar5iv.css 0.9.10's rule with DRAWTEXT.
- 2604.12783 has 413 Errors in its bibliography (elements named after characters); cause not found.
- TeX fails too, no row: 0904.0563, 1503.01348.
- `\hyperimage{url}{alt}` gives a `malformed` Error: its `<ltx:graphic>` stands bare in the paragraph (base alike; hyperref.sty:4803 sets the alt text).
- `\nolinkurl{a b}` keeps the space and the text font; hyperref's `\Hurl` drops the space and sets it in typewriter (base and Perl alike).
- `\Citeauthor{key}` prints the name as `\citeauthor` does, without natbib's capital (`\NAT@Up`); base and Perl alike.
- With LaTeXML.css an inline table in an indented paragraph hands its 32px `text-indent` to every cell (before TABLEFTAT too).
- A cell's `\quad` after an `@{…}` is shown (`Alignment::be_absorbed_mut`, `author_space`), where Perl shows a cell's own space from 1.5em on.
- A column is as wide as its widest cell, spaces included, no longer the sum of the widest space on each side and the widest content.
- A table without a row has no height (tex.web §774; `\begin{tabular}[b]{c}\end{tabular}` was 12pt high); `\xymatrix{}` is as wide as in TeX, 0pt.
- GA6: one of its five copies is gone (`template_has_fill`); `kernel-alignment/halign_hfil_template_pads_its_left_red` is GREEN.
- A copy's `\appendix` written with `\newcommand` is refused (the binding has the name), so its body is kept beside the refusal (`state::copy_own_appendix`); one written with `\def` or `\renewcommand` is in the copy's overlay.
- The IEEE classes keep their own appendix numbering (OD #793): `\lx@IEEE@appendix` calls `\@appendix`, not the copy's.
- A math character's atom type is its class digit's where that differs from its glyph's role (`"7218`, and `/`, `"013D`): sizes only, no markup.
- arcs.sty under a relsize newer than it prints "6.0pt" in the PDF (its `\@gobbletwo` takes two of `\rs@size@warning`'s three arguments); ours does not.
- `\seqsplit{\texttt{ab}}` prints roman letters, as pdflatex does: the group after a command is an argument of its own there.
- A walk of what a macro runs exists three times: `definition::native::runs`, `state::meaning_reaches` and `latex_constructs::{reaches_class_maketitle, reaches_the_fnmark}`. The last three can call the first.
- `cmd/X/before` hooks on a binding (`\AddToHook{cmd/quote/before}`) are still refused with a warning; with a private name for the native command (OD #1567) they could wrap it as LaTeX does.
- `\expandafter\def\expandafter\log\expandafter{\log}` still errs: `\log` (a macro) and `\alpha` (a `\mathchardef`) are both a MathPrimitive.
- pst-pdf with a pictures file: `{postscript}` bodies and the objects of raw files (`\pstree`) are its pages; what we draw ourselves (`{pspicture}`, `{psmatrix}`, `\psframebox`, `\psline`, …) keeps its text and steps the page counter once.
- ARSCSSMINFONT calls a 50 % `\tiny` faithful; A&A's is 8pt (aa.cls:481; 1611.02036). 46 bound classes differ: with DOCPTSIZE.
- IMPLAUSIBLEDPI: 1-dpi JPEGs are 19,296 px wide and cover the page (cond-mat/0201163). PICTEXDRAW: also cond-mat9712192.
- LABELANCHOR: also 1411.6363, 0903.4432. LABELWHERE: also 1110.1556 (56 references). BLSN: also 2511.20436.
- CITEWIDTH: also 2309.07864, 2107.13586, 2305.05665, 2412.06264 (`\eqref`). NODEALIGNCENTER: also 2309.07864, 2102.04360.
- DRAWTEXT: also 2301.00234, 2212.04612, 2211.09760, 2001.07488. FLOATCAPS: 2406.02507 Fig. 1. AR5IVPANELMIN: 2206.14176.
- CLIPBOXWD 2106.02636; OVERPICSCALE 2001.10058; LASYMAP 2112.02721; PICCAPSPILL 1007.1727; OVERPICLINEWIDTH 2406.16860.
- TCBLISTINGOPTS: `\newtcblisting` also drops the box (2507.00833). ADJBOXWIDTH: `center` leaves a wide table cut (2304.14646).
- BORDERFENCE also blkarray (1811.10792 A5.Ex17). RULEBOX math/0504396; CHESSMAP 1911.08265; XSTRINGBLX 1811.01740.
- UNDECL8BITENC 1412.6757; CITEACCESS 2201.07245; PICLINEPAR 0705.1033; TEXTOPCHROME 1602.02769; COPYREQUIREPKG 2604.16007.
- An underline, a strike-out and a centred drawing alone in its paragraph show in ar5iv.css; LaTeXML.css: with SPANTABLE.
- ALGMINIPAGE: also 2411.14879, 1912.01603.
- A paper's own class asked for through `../` keeps the binding, where TeX reads it: `papers_own_copy` looks in the document's folder only.
- PHYSICSNAME: the undeclared physics.sty of 1010.1213 1201.0008 astro-ph0403221 hep-ex0001016 hep-ex0009010 hep-ex0206052 hep-ex0210041 hep-ex0301027 hep-ex0603022 hep-ex9909044 is read since OWNNAMED (OD #1560); 1711.10439 1904.13344 2009.03633 were not checked.
- 2601.06173, 2608.08101 and 2105.04240 define their jmlr2e.sty names now and stay Fatal for other causes; next first Errors: `\tikz@save@last@fig@name` undefined (the first two), a `^` out of math (2105.04240).
- ALG2EKW — `\SetKwFunction{align}` errs because amsmath's `\align` is locked (`amsmath_sty.rs`; a plain `\gdef\align{Align}` fails alike): AUTHORLOCK's.
- The author's `\renewenvironment{subfigure}` is still not run by `\begin{subfigure}` (row RENEWQUOTE); only the numbers were wrong here.
- ENDCHECK — `\end{X}` after a `\begin` written again with LaTeX's old text runs `\endX`; 12 census papers load arabtex. Cured with this batch.
- TIKZMATHB — `\b`, `\d` are plain macros over a protected one, as `DefAccent!` makes the others; 2206.13919 ended Fatal since #1531.
- RULECOLOR — `\rule` carries its colour; ar5iv.css paints every rule in one colour until its next release.
- A native command standing over a macro of the format (`\models`, `\hbar`) has a private name, its own and two spaces, which written to a file reads back as `\models`; the public name is a macro over it, so `\edef` keeps what it meant. `\bmdefine` saves the commands of its body by the same rule (`private_name`, `math_common/robust.rs`).
- Our own bindings call their private second name (`\lx@begin@appendix`), never the package's public one.
- A class's `\@maketitle` is deposited unless its own text shows that it would never end. Whether the class's `\maketitle` runs it is not decidable from text (`\use:c`, `\InputIfFileExists`, a refused `\g@addto@macro` or `\patchcmd`, hooks).
- NEGFENCE — `\left(\frac ab\right)\!c` puts the `)` in a narrowed `<mpadded>`, where it does not stretch. Not new.
- PHANTOMSIZE — `\text{\vphantom{\Huge M}x}` prints the `x` at the phantom's size. Not new.
- PHANTOMINTEXT — a phantom inside `\text` of a formula is its box (2003.02320, 2004.03535, 1506.07222, 2203.05593). Cured here.
- PRESCRIPTSIGN — `\frac{{}_5\times b}{c}`, `({}_5\otimes S)`: no space beside the sign, TeX 0.222em. No paper met of 185.
- A tabular cell under the array package is `\begingroup … \endgroup` (array.sty `\d@llarbegin`), so a font switch inside `\multicolumn{1}{c}{\scriptsize x} \\[0.1ex]` no longer reaches the length (1908.05655).
- The German `"` is babel's own shorthand machinery (`german_shorthands.rs`: `\initiate@active@char`, `\declare@shorthand`); germanb.ldf and ngermanb.ldf are not loaded, and the Austrian and Swiss names have it too. german.sty and ngerman.sty have a table of their own (the consonants, no gender marks) and their `"` stays active in every language.
- An arrow over a formula is chosen from the three arguments of the fill's `\arrowfill@` (`amsmath_sty/arrow_fill.rs`): an end counts as line when it is empty, `\relbar`, `\Relbar` or the middle itself. A fill with no `\arrowfill@` keeps the plain right arrow.
- A document's `\swappedhead` is compared with amsthm's text under a private name, since classes copy theirs to `\swappedhead@plain`.
- `\newtheorem` runs its style anew over amsthm's defaults, in a group (`in_theorem_style`, raw_theorem.rs), as `\@thm` does at each theorem. A style's parameters are no longer stored under a theorem's name, and the style code is kept as `\theoremstyle` finds it, since `\th@<style>` may stand for something else later.
- A written head is never run to learn what it prints: `tagged_head` puts the tag into its text, and `\thmname`, `\thmnumber` stay the plain text a head may test. A style is kept anew for each `\newtheorem`, in its group.
- SIDEFLOATS: two `subtable`s side by side in one minipage stack: the XML keeps no width or `\hfill` to tell one line from two. `red_tests/SPANTABLE/alignment/attack_two_subtables_in_one_box`.
- EPUBPOPOVER: epubcheck refuses the note marks' `popover` and `popovertarget` in EPUB pages (RSC-005); any `\footnote`.
- UNDERLINESTUB: `$\underline{x+y}$`: Chrome draws the `munder`'s stretchy macron as a stub under the plus.
- LISTCITE (0.8.1) — a binding that overrides a package's user switch with a model of its own (a global flag, a locked macro) breaks every document that renews the package's internals; where the raw definitions run, only what needs our markup is overridden (algorithm2e: `\par`; biblatex: the citation, not its note's format). Where the binding stands in for the whole file, it reads the regions it needs from the installed one (`page_notes::REGIONS`): no copy, no licence question, the release's own code.
- RELWF: PR-6 is done: RELEASING.md names the tap's formula instead of repeating it, with a test that converts a document; the tap itself takes that test at the next final's bump. Left: PR-5 (the format's language files).
- HEALTHYAB: RELEASING.md asks for it before a candidate is tagged.
- PICTEXDRAW: also 1805.09284 (Fig. 13: 31,691 dots as text, a page of 9.9 MB).
- POSTIMG: `postscript_boxes_of_candidates` (epsf, `\special`) still asks for the first PostScript box among the candidates: a question about the box, not about the file that is shown.
- An SVG whose root size is a percentage gets no `viewBox` and keeps the `Couldn't get usable image size` Warning, as before.
- CLASSHEADS: `{theopargself}` sets a note as "Theorem 1 Paren." (llncs.cls `\@Opargbegintheorem`); ours prints "Theorem 1 (Paren)." (2102.03510).
- CLASSHEADS: ar5iv.css draws every theorem head bold, so an italic or small-capital head shows its font only with LaTeXML.css.
- CLASSHEADS: a caption that is a macro of a paper's copied class (`\def\hypcap{…}\spn@wtheorem{hyp}{\hypcap}`) is undefined: its `\def` is not read (synthetic).
- CLASSHEADS: a theorem a llncs, svjour3 or svmult copy declares with `\spnewtheorem{x}[theorem]{…}` or `\newtheorem` stays undefined (synthetic).
- CLASSHEADS: svjour.cls's "Claim." and "Proof." lack the stop where the class sets `\runinend` (0710.3184, 1011.2996, 1104.5632; none has a theorem).
- CLASSHEADS: svmult copies that redefine `{question}` as a framed box get the class's plain theorem, as before (2302.02384, 2605.10553).
- CLASSHEADS: svjour3 with `nospthms` prints `\newtheorem{x}{X}[section]` as "X 11" for "X 1.1"; babel's german does not rename `\examplename`.
- PICCSS: under LaTeXML.css a drawing in a `\resizebox` with `\centering` is up to 17 px wider than its panel (2507.01654)
- PICCSS: an image in a `\scalebox` or `\rotatebox` that is a whole node stands about 5 px above its place under LaTeXML.css
- FMTCACHEKEY-RESIDUAL: a format also reads `loadhyph-*.tex`, `texsys.cfg`, `fonttext.cfg` and a `hyphen.cfg` that `TEXINPUTS` puts first; none is stamped (rare).
- FMTCACHEKEY-RESIDUAL: (a)-(c) are accepted: two equal executables that cannot be read, or the same user's own FIFO.
- Under a default that reads `\Gin@nat@width`, `[scale=0.5]` or a size after `angle` is 10pt wide in pdflatex (graphics.sty:113); ours takes the image as scaled. Settled, not to be "fixed".
- `\epsfig{file=…,width=\maxwidth}` stays 0 wide (pdflatex 345x173): `\psfig` reads its keys by itself (epsfig_sty.rs). No paper met.
- `[width=5cm,angle=90,angle=90]` is 142x71 in pdflatex, 71x142 in ours: the converter applies one turn. Synthetic.
- A size of `\includegraphics` is walked over the key list in graphicx's order (`graphicx_sty/sizes.rs`); graphicx's nested boxes cannot be used as they are, for the converter reads one size and one turn.
- ar5iv.css stretches an `ltx_img_landscape` image alone in its row past its stated width (2307.09713 Figure 4 c, d, whose aspect ratio is now the PDF's).
- LWID has one more witness, 2108.07232: its 24 images in tabularx `X` cells (`\hsize`) go from 463 to 626 px until it lands.
- Synthetic and open, the converter's side: `[bb=0 0 300 300,clip,width=4cm]` on a PNG is 114x57 (pdflatex 114x114), the old form `[0,0][300,300]` 602x301 (301x301).
- `[width=]` says nothing; pdflatex reports "Missing number".
- adjustbox's `pagecenter`, `pageinner`, `pageouter` & co. (`\pagecenterbox`) state no alignment yet; as before.
- `adjustbox{right}` states `align="right"`, but an image in it stays at the left under ar5iv.css, and two images in a centred box stand one above the other (`.ltx_graphics` is a block there): the stylesheet's.
- `\vspace{1cm*2}` prints "*2" and `\vspace{1cm+2cm}` "+2cm": `\vspace` reads its length as `\vskip` does; latex.ltx:9361 has `\setlength` there. Synthetic.
- calc: `\setlength\Q{\R*\real{0.5}}` keeps the stretch of `\R`, which calc.sty:235 drops; `\let\LP=+ … 1cm\LP 2cm` is an Error. Synthetic.
- `\makebox[4cm]{\colorbox{yellow}{x}}` colours all 4cm, the PDF only the x: a lone inner text merged into its parent, as in Perl. Synthetic.
- `adjustbox{inner}` and `{outer}` under `twoside` go by our own page count, which can be a page off the PDF's.
- Two images in an `adjustbox{center}` in a figure are stretched by ar5iv.css to the figure's width, now that no box hides them. No paper met.
- calc: `/\real{0}` divides by 1 in silence; `4cm{{+1cm}}` is read as `4cm+1cm` where pdflatex reports the `+`.
- The primitives `\multiply` and `\divide` do not check TeX's range (numeric_ops.rs keeps headroom for pgf's intermediate values); calc's `*` and `/` do.
- A definition made in a group (`\newcommand{\AND}` inside `cases`, 1502.00944) holds in every later group too (OD #1571).
- `\ifx`, `\ifdefined` and `\ifcsname` still see a name only LaTeXML defines (`\ifdefined\volume` under elsarticle is true, in TeX false; OD #1571): our own bodies use them too.
- A name the class's code only mentions stays ours against the document's own definition, silently (OD #1571): `\AND` under acmart (ifthen's `\let\AND\and` in a macro body), `\mathindent` under article (fleqn.clo, read only under `fleqn`), `\triangleq`, `\lesssim`, `\gtrsim`, `\succsim`, `\precsim`, `\dddot` under revtex4-2 (revsymb4-2.sty:155-164, tests at the document's start; 2004.08399). Lists per class: `kit/class_names.py`.
- A document's own `\input` of a named pipe hangs, and of `/dev/zero` ends in an out-of-memory Fatal (synthetic; as before OD #1571, whose own reading of the class's files opens neither).
- 1512.03077: 1 Error, `ltx:glossary` not allowed in `ltx:p`, seen since the paper no longer ends in a Fatal.
- A document's `\newcommand` of a LaTeX accent or symbol (`\b`, `\P`, `\cases`) is refused, as in TeX; Perl's `isDefinableLaTeX` lets every plain.tex name go.
- AASTeX's 5.x `\subsubsubsection` and `\supportfrom` in a 6+ or emulateapj paper are the author's when defined (OD #1571).
- `\NewDocumentCommand{\kvsetkeys}` and nine more names of hyperref's helper packages under revtex4-2 (three under elsarticle) is an Error TeX lacks: the bindings load hyperref, the classes do not. As before OD #1571.
- The same with Errors: `\newcommand{\PACS}[1]{…}` under elsarticle (elsarticle.cls:745 defines it in `\keyword`'s body), 4 Errors, as before OD #1571.
- `\newcommand{\part}` in a `\subfile`'s preamble (subfiles) stays defined in the main document, as before OD #1571.
- A paper's class that defines `\bf` before its `\LoadClass{article}` keeps its own, where TeX's article (and we before) prints bold (synthetic).
- SVGSIZE: mutool multiplies a page by its `/UserUnit`, pdfTeX does not read it: one PDF in 4,513 papers states one (2212.04202), drawn as a PNG. Nothing done.
- A stated size is rounded up to the next px where an option scales it, as Perl's `ceil` does (`Util/Image.pm` L221-256).
- EMIMGPIC (2026-12-18-xfigcenterstack.md) is closed by BOXEDIMG (2026-12-24-boxedimg.md). Before it, since SVGSIZE, a redrawn PDF at its natural size in a `\put` had its slot at TeX's size (427 px, was 320) and was drawn 422 px wide under ar5iv.css, 514 (1.20 times) under LaTeXML.css.
- An include of many pages reads the PDF once a page for its box: `\includepdf[pages=2-59]` costs 3 M instructions a page (real papers +0.00 to +0.49 %). `page=9` of a five-page PDF draws the last page without a message.
- ar5iv.css drops the transform of a `\scalebox`, `\rotatebox` or `\reflectbox` round a picture; LaTeXML.css keeps it.
- TIKZNODETEXT: sseqdrawing, braids, witharrows and TikZ's graphdrawing run `\tikz@text@action` in node code of their own, where a centred `text width` is not marked.
- NODEBOXINMINI: an `\fbox`, `\mbox` or `\shortstack` inside a minipage in a drawing breaks its one line; `\multirow{2}{2cm}{…}` and `tblr` cells with a width in a node stay on one line (probes; both as before).
- 2604.03614: the lines of a small-font `\\` node stand too far apart and leave the box (as before).
- A centred picture alone in a `p{…}` cell (`\begin{tabular}{p{6cm}}\centering \tikz…`) stands at the left of the cell under LaTeXML.css, as before.
- Two pictures on one line of a centred minipage (`\tikz… \tikz…`) stay side by side but start at the left, as before.
- A display formula in a `text width` node pushes the text below it out of the frame, as before.
- `\newtheorem` saved before amsthm (`\let\ont\newtheorem\usepackage{amsthm}\ont{thm}{Theorem}`) works here and errs in pdflatex, whose saved macro calls amsthm's `\@ynthm`. Settled.
- `\@xnthm{env}{Name}[within]`, the kernel's form without amsthm, makes a trivlist, no `ltx:theorem`. No paper met.
- `label=$=$` or `label=\alph*=` of enumitem errs or loses its `=` now, as in pdflatex.
- `\num[output-decimal-marker=:=x]{1.5}`: siunitx says "Misplaced '='", we say nothing and print 1:5 for 1,5. No paper met.
- sn-jnl's `\href{one}{https://a.b/c\ d}`, an address with a space in it, keeps hyperref's order. No paper met.
- sn-jnl's `\href{\textbf{here}}{https://…}` keeps hyperref's order: a command may stand for an address. No paper met.
- sn-jnl's `\href{Code}{\myurl}`, the address a macro, keeps hyperref's order: the link is "Code", the text the address (the second argument is tested unexpanded). No paper met.
- No witness, so no row (RED `captions-floats/*_red`): floatrow's `capposition` (floatrow.sty:958-961) places the caption, not caption's `position`: "0a" for "1a".
- RED too: a `\caption` after a bare `\subcaption` in a box with `type=figure` loses its "(c)" and its number.
- RED too: `\captionof{table}` in a figure before its sub-figures (2604.24645, no reference prints them): 9a for 11a.
- As before: subfig's `\phantomcaption` undefined with a paper's own caption3 and `[caption=false]`; 2308.10122 has three labels 7 for 7a-7c.
- FLOATFOOT stays open: which floats letter their footnotes is the class's, so its binding must tell `begin_float`.
- CREFTWOCAP: a `\caption` and a `\captionof{table}` in one minipage keep their numbers (repro `captions-floats/caption_and_captionof_in_one_minipage`); two captions of ONE type there are CAPTWO.
- No arXiv witness, so no row: `\subcaptionbox` after a bare `\subcaption` prints a stray "0pt"; two `\subcaption` in one `{subfigure}`: the first label reads 1c for 1b (both on MAIN1541 too).
- 2406.03099 Figure 2: the two plots of a row stand further apart at 1280 px than in the PDF; their sizes are right.
- No arXiv witness, so no row: `\captionbox*{z}{C}` prints "Figure 3" with a star for its caption; subfig's `\hspace{3pt}\caption{…}\subfloat` reads 3a for 4a.
- No arXiv witness: a `\caption` in a box inside `\sbox`/`\usebox` leaves its label on the float (1 for 1a).
- ALGOPEN: TeX's "missing \item" is not raised where a table, a footnote, a minipage or an algorithm2e `\par` is in the first text, where a listing, a float or a rule precedes the first `\STATE`, or in a box inside a list item; it is raised once too often in a `\trivlist` or `\list` in no group and in `\abstract … \endabstract`, shapes no paper is known to have.
- ALGOPEN: a stray `\cellcolor` before an `{algorithmic}` tints its whole rows, where it tinted only their text before; the PDF shows no tint (2509.19947).
- ALGOPEN: two nested environments that save `\par` under one name (`\let\oldpar\par\def\par{\oldpar…}`), each round an `{algorithmic}` in an `{algorithmic}`, end in a Fatal as before; in TeX a list sets a `\par` of its own (latex.ltx:15892). Synthetic.
- ALGOPEN: ar5iv.css needs `.ltx_listing .ltx_listingline.ltx_listingline_paragraph{white-space:normal!important}` after its `.ltx_listing:not(.ltx_lstlisting) .ltx_listingline{white-space:nowrap!important}`, in the same layer, for the paragraphs to wrap there.
- ALGOPEN: lstlinebgrd paints an unset line white over a coloured box around the listing too (a tcolorbox); ours states white only over the listing's own `backgroundcolor` (synthetic). A wrapped line is coloured whole; TeX paints its first piece (2203.13474 Fig. 4).
- A Windows run installs the TeX Live of its day; three packages of December 2026 failed guards on every branch.
- memoir 3.9.2 + chngpage: pdflatex stops at the second `{adjustwidth}` (15 errors); ours still loads nothing there.
- `\renewenvironment{adjustwidth}` after changepage is ignored without a message (no paper of 311 does it).
- memoir: `\begin{verse}[3cm]` prints "[3cm]"; a `{sidecaption}` in a figure is numbered 1.2 for 1.1 (synthetic).
- changepage: `\strictpagecheck\checkoddpage` says even on page 1; `[strict]` under memoir raises no "Option clash".
- A note marked by `\fnsymbol` past the ninth is TeX's "Counter too large" (KPE 1630), one Error a note (pdflatex two); the marks go on as before.
- Classes whose title marks or own tables differ from the PDF's after a survey of 114 bound classes with eleven notes: aa.cls:354, the sv family, aipproc and spie under a document's `\fnsymbol`, ptephy (starts at 2).
- Synthetic only, no paper: `\def\end` with added code and `\edef\end` (4 and 2 Errors, pdflatex clean); amsrefs' `\bib` in a minipage (1); bigfoot's `\MakePerPage` on a `\DeclareNewFootnote` series (2); footmisc's `\DefineFNsymbols` and `\setfnsymbol` are not read; an entry in a float, a longtable or a note inside `{thebibliography}` keeps its Error (`<bibitem>` isn't allowed).
- A `\parbox` with an entry inside `\href` or `\hypertarget` keeps its Error; egpubl's mark `***` gives an "unparsed_math" Warning; jfm.cls under titlesec: "(1.2)" after a starred section as in the PDF, but "(2.1)" for its "(2.3)" after the next numbered one, as the binding resets the equations by section. Synthetic only, no paper.
- `llncs_cls.rs` repeats the kernel's `\fnsymbol` and can lose it.
- TITLESECLOADONLY: under titlesec's `loadonly` our `\titleformat` still formats the class's headings (synthetic).
- `\long\newcommand` is accepted silently; pdflatex errs, "You can't use `\long' … with `\let'" (synthetic).
- 2405.03767 and 2406.18920 keep their output: aastex631's binding does not ask for `revtex4-1.cls`.
- Two boxes of a float share an overfull line where TeX's list has no breakpoint between them (tex.web §866-§869, `latexml_core/src/line_breaks.rs`, stated on the first box as `_joinednext`; what the engine does not know is one), or where the line before it is too short to end: no fill glue, and a badness above 9999 with `\emergencystretch` 3em (§108; more than 0.37 of a 10pt `\textwidth` short; `RowLine::can_end`).
- The sub-floats of a `tabular`'s cells stand in its rows where each row holds as many (`settle_tabular_rows`). The rest are grouped by their widths: rows of unequal length (2206.10013 A6.F18, 2207.05520 Figs 7.27, 7.40), since ar5iv.css blows the image of a short row up to the whole line until it reads `panelwidth` (FIGURE_MODEL.md §7, batch 5); and those of a `tabular` in a cell of another (2110.01262). The emptied `tabular` keeps a line of its own: without it ar5iv.css sets a pair at half its size (2012.09112).
- An argument's digestion never repacks the enclosing list (`resume_bound_mode`, stomach.rs): the `c` of `\begin{minipage}[c]` closed the paragraph around the box, and the space before it was lost.
- A line TeX ends and the row does not, as before FIGROWS: the interword space between two boxes is not counted (`.5` ⏎ `.5`, centred), nor are the `\hspace`s in a `{\centering … \par}` group; images whose widths sum to exactly 1 are a few sp wider once TeX scales them. `\sloppy`, `\fussy` and `\emergencystretch` in a figure are not read (1 of 1,000 papers).
- Glue stated inside a minipage or `\parbox` is not counted in its rows (v0.8.2, 1; synthetic): two centred `.5` images with `\hspace{.3cm}` between share a row, which pdflatex breaks. 1704.06619 and 1703.08614 have the source shape and do not change.
- Minipages in a tcolorbox picture are stacked by ar5iv.css and overprint the text below (2208.04699 Figs 2-8, 2503.11722): the XML has TeX's row, the stylesheet has to honour `--ltx-box-width` in a `foreignObject`.
- Glue an empty box holds on its line is read only between boxes of one paragraph. Not read (synthetic; pdflatex ends a line, the row does not): between sub-floats (`S ⏎ {empty minipage}\hfill S`) and before the box (`A\hfill{empty minipage} ⏎ B`), both a row's end before FIGROWS; first on a stated line of a minipage; after `\mbox{}`, `\null` or `\phantom{x}`.
- A paragraph that opens with negative space after an empty box, or in its first `\mbox`, stays a paragraph as before FIGROWS: its rows would not count the space (`OPENS_BACK_ATTRIBUTE`; 2503.02336 Fig. 13: `\null\hskip-12mm\null` before two plots of .51 of the line). Not so after a `\llap{a}` that is a line of its own (synthetic): `\llap{a}\hspace{-12mm}A B` gives three rows, pdflatex two.
- `\captionof{…}`, a blank line, words and then `\label` in a box: the label is the section's, pdflatex's the figure's (synthetic; before FIGROWS too).
- Two `{subfigure}{\linewidth}` with a small image each share a row where pdflatex stacks them, as before FIGROWS (synthetic).
- OVERPICNEGPUT has pinlabel witnesses: low labels touch the caption (2006.16436 Fig. 7, 0907.3938 Figs. 6-7) or a table (1110.4996).
- The `\vskip3pc` between two pictures of a figure is lost, so their outer labels meet (0907.3938 Fig. 9).
- Two `\subfloat`s lose the space between them, so side labels meet (1010.6236 Fig. 6).
- In any picture, text before a `\put` takes in that `\put` and the words after the picture. Synthetic.
- A picture in `{center}` outside a figure stands at the left under ar5iv.css, an `overpic` too. Synthetic.
- pinlabel prints the value of an option it does not know (`angle=90`, `trim=10 10 10 10`); ours does not. Synthetic.
- A label list that is itself a TeX error (an unbraced `{minipage}` as a label) loses the image. Synthetic.
- `tex=` of a formula that holds a pinlabel figure gives the picture's size without its `\unitlength=1sp`.
- Plain TeX's `\input pinlabel.sty` ends in 16 Errors (`\@iden` undefined) and keeps the image without a drawing, as before.
- A list read from a `.bib` follows the paper's `.bst` (BSTRUN1). `DEFERRED_FAMILIES.md` no longer says "do not start".
- A style's fields and `MACRO`s (`bibtex.rs`, `pre_bibtex.rs`) come from `bibtex::bst::Style`, one reader.
- HARVARDCITE stays (`index-bib/bst_harvard_package`): harvard.sty's citations are not seen, so the whole `.bib` is listed, in the style's order, and they print "?".
- A `.bst` or `.bib` that is a FIFO holds the conversion until its timeout, and one linked to `/dev/zero` ends it out of memory (synthetic; the same before BSTRUN1). So does a `.bib` whose `@string`s double 40 times: `pre_bibtex.rs` builds the value, where `bibtex/bst` stops at its limit.
- A style whose TeX doubles a box 25 times (`\setbox0\hbox{\copy0\copy0}`) reads few tokens and builds 33 million boxes: a memory Fatal after a minute or two, both entries there (synthetic).
- Synthetic: what a style's TeX sets `\global` stays when its list is given up (`\global\let\begin\undefined`: 18 Errors; TeX breaks too).
- Synthetic, as before BSTRUN1: `@preamble{"\def\x{\iftrue\x}\x"}` is a Fatal; the entries' own reading has no `stomach::run_dispensable`.
- Synthetic, as before BSTRUN1: an underscore in `\begin{bibunit}[a_b]` is an Error "Script _ can only appear in math mode".
- natbib with a numeric style: `\citet` prints "[3]", `\citep` "(3)" (`natbib_numeric_crossref.tex`), and `\citet[p.~3]{k}` loses its note.
- The native `\DTLloaddb` does not see `\DTLsetup{io={keys=…, headers=…, expand=…}}` (0 census papers).
- `\DTLloaddb[noheader]` on 600 rows takes about 55 s (the package's own reader).
- A separator after a `\footnote{…}` or `\email{…}` between two imsart authors stays a paragraph (2101.11179, 2105.12035), as before.
- A mark inside `\mailto` leaves the address in `\eads` (cond-mat0210487, hep-th0512236, quant-ph0309118); in a plain `\ead{\mailto{$^1$a@x}}` it stays, as before (probe).
- `\eads` inside `\author{…}` is left to the author block's reader: a token of a field has a place (`prov` is not 0).
- Synthetic: `\eads{\q}` with the `\mailto`s in `\q` makes one contact of them; `\ead{a@x, b@y}` inside `\author` doubles the first, as before.
- Synthetic: `\dots`, `\cite` or `$^{\tt phone:123}$` between two addresses of `\eads` is dropped (`separators_and_marks_only`).
- babel-french's switches of the space before `;:!?` hold since FRENCHOFF (2106.14417 ended in a Fatal).
- `\frenchsetup{AutoSpacePunctuation=false}` is still read and dropped (in none of 70 French papers).
- A `\chardef` token, `\ldots`, `\_` and `\ding` start a paragraph since FRENCHOFF (KPE-1649).
- `\hspace`, `\phantom`, `\vphantom`, `\smash`, `\footnote`, `\-`, `\,` and `\^{}` still start no paragraph where TeX does.
- A semiverbatim argument is a key, an address or a file name, whose shorthands are characters, or `Semiverbatim:typeset`, an argument its command prints, whose shorthands keep their meaning (KPE #1646). A new reader of an e-mail or a name takes the second.
- `|` under `\MakeShortVerb{\|}` in a key inside an argument is an error in pdflatex, as is a shorthand in cleveref's `\cref` or, with babel loaded first, in natbib's keys: no row.
- math/0003013 keeps 12 dangling references: their labels are only in `\newlabel` lines of a shipped `yuri.aux` it `\input`s.
- Pages are looked at in Chrome and in Firefox: `<table>` in `<svg>` or `<math>` in a cell keeps Gecko's parser in that cell; the pass `close_cells_for_gecko` (`latexml_post/src/xslt.rs`) ends the cell with a `<template>`.
- The same parser fault is LaTeXML issue 2735 (Mozilla's ticket 1559616); its `\xymatrix` example gives no table here.
- A box of less than a pixel is painted by Firefox only where a pixel's middle falls on it: give a drawn line `min-height:1px`.
- SIURAW: siunitx's own Errors stand where versions 2 and 3 both refuse a number (`\num{1,234.5}`, `S` cells `--`, `1.2.3`), once, and the content prints. Version 2's binding printed most of such cells with no message.
- SIXFONTLIST (LONG_TAIL) is narrowed under version 3: the numbers of a list, a range and `\ang` carry the text's font; the unit under `mode=text`, the phrase between and `\boldmath \num{6.5}` (siunitx resets it to medium) do not follow it yet.
- SIUNITFREEUNITERR (2026-12-18-siunitprescat.md) holds under version 3 too: a free unit in a literal unit body prints with no Error.
- ESCAPECAT's `siunitx_sty.rs:488` is now `siunitx_sty/version2.rs`.
- siunitx's own `\num{1.5(12.3)}` "Invalid number" (until its 3.6.6) and `round-pad` for integers (`151669` → `151669.00`) are pdflatex's.
- LASTBOX residuals: `\lastpenalty` and `\lastnodetype` in horizontal mode and math do not see a `\penalty`, which is no item there (OXIDIZED_DESIGN_DIVERGENCES #419); the `\parskip` glue above a paragraph is no item; `\lastnodetype` is 1, not 10, after a `\parbox` and after `\label` or `\index`, not 9; `\lastbox` in an outer list takes a whole `{…}` group; no glue stands above an alignment's first row.
- LASTBOX: a paragraph that a `\parbox` or a `\vrule` begins in a box still puts it on a line of its own (28.3pt, TeX 16.3pt; main alike): both list their box before the mode changes, as `\#` does.
- MARKNODE: `\write` is no item of the list (main alike): `a \write1{x}\unskip b` prints "ab", TeX "a b", and `\lastnodetype` after it is -1, TeX 9; `\immediate` would have to tell its own. `\insert` gives 1, TeX 4; a ligature or `\-` 0, TeX 7 and 8.
- HIDEWIDTHSIZE: `\hidewidth` counts in a column's width: 33.9pt, TeX 10.0pt (main alike; no paper named).
- VALIGNSIZE, MATRIXSIZE: a `\valign` measures 240pt, TeX 120pt; `\matrix` 10.5pt, TeX 23.8pt; `\bordermatrix` 15.5pt, TeX 48.3pt (main alike; no paper named).
- HRULEWIDTH: a rule adds nothing to a vertical box's width: `\vbox{\hrule width80pt}` 0pt, TeX 80pt, in a `\noalign` too; text in a `\noalign` has its natural width, TeX's is `\hsize` (main alike; no paper named).
- MAINLASTBOX: `\unvbox1\setbox2\lastbox` on the main vertical list takes every box above, which TeX prints (main alike, OXIDIZED_DESIGN_DIVERGENCES #637; no paper named).
- VBOXLINES: a `\vbox` in a box of no width that holds more than paragraphs (`\hbox{a}\noindent text`, a list) states no width and prints one long line; TeX breaks it at `\hsize` (no paper named).
- PREVGRAFDISPLAY: `\prevgraf` read between a display and the next `\par` leaves out the display's three lines (main alike).
- ADJBOXWIDTH (v0.8.2): two `\subcaptionbox{…}{\adjustbox{width=.4\linewidth}{\includegraphics{…}}}` state the image's natural 0.931 as exact and stand in two rows, one in pdflatex.
- PHANTOMWIDTH, KERNLEAD (closed with PANELS, `captions-floats/a_kern_or_a_phantom_in_a_subcaptionbox_counts`): a `\phantom` or `\hphantom`, and a `\kern` that begins the body, count in a sub-float's width.
- MAKEBOXROW (closed with PANELS, `captions-floats/sub_floats_in_full_line_makeboxes_stand_one_per_line`): sub-floats in successive `\makebox[\textwidth]{…}` stand one per line.
- PARTLINEBOX: a `\makebox[.48\textwidth]` narrower than the line states no width for its sub-float, so four of them with small images stand 3 + 1 where TeX sets 2 + 2, and two `\makebox[.99\textwidth]` share a row (no paper found).
- JOINEDBOX: two `\makebox[\textwidth]` with nothing between them, or one followed at once by a `\llap`, a `\makebox[0pt]` or a negative `\hspace`, are one line in TeX, two rows here; a line-wide box saved with `\sbox` and used twice is two lines in TeX, one row here (no paper found).
- STACKINBOX: a `\vbox`, `\shortstack` or two-paragraph minipage in a `\makebox` stacks its sub-floats in TeX, one row here; a 2×2 table of `.6` images in a `\resizebox{\textwidth}{!}` is 2 + 2 in TeX, one per row here (no paper found).
- NARROWEDLINE: under `[margin=1in]{geometry}` a `\makebox` of an absolute width in a narrowed line (`\begin{minipage}{.5\textwidth}\makebox[6.3cm]{…}`, `{adjustwidth}`) is taken for a full line (no paper found).
- ROWCOLOREMPTY is cured (KNOWN_PERL_ERRORS #1654): 177 of 562 papers that colour cells or rows gain colours.
- THINROW: `\\[-6pt]` writes `padding-bottom:-6.0pt`, which CSS refuses, so a thin separator row is a full line high; in an array too (2410.08415).
- COVEREDCELLCOLOR: `\cellcolor` in a cell a `\multirow` covers paints half of the span in TeX; we leave it out.
- TBLRCOLOR: tabularray's `\SetRow`, `\SetCell{bg=…}`, `row{2}={…}` and `column{1}={…}` paint nothing.
- CODEBEFORE: nicematrix's `\CodeBefore\rowcolor{…}{2}` paints nothing.
- ONECOLSTRIPE: under `\rowcolors` a blank line of a one-column table is dropped, where TeX paints its stripe.
- Looks only, LaTeXML's tracker: `multline`'s number stands at the middle line (2840); the number of a row that joins an unnumbered one in `eqnarray` stands between the two (2394); REVTeX's section heads keep their case (2261); `align` with an empty column stands close together (2727); `$\mathcal{A}$` measures as `$A$` (2690).
- A number for a row of an aligned formula could be tied to it by `aria-labelledby` (LaTeXML issues 2050, 2627).
- A drawing could take `alt`, `actualtext` and `artifact` as `\includegraphics` does (LaTeXML issue 2809).
- TeX's default black alone should become `currentColor` (LaTeXML issues 1541, 2726, 2872).
- `doc-biblioref` on citations and self-links on headings are asked for in LaTeXML issues 2066, 2370, 2663.
- "Cited by" and "External Links" are fixed English (LaTeXML issues 803, 804).
- mcite.sty's `\cite{lesk,*adams}` drops the starred entry without an Error; no paper found yet.
- `\noalign{\centerline{x}}` measures 5.56pt, TeX 120pt.
- 2511.16727 loads `blocklatexml`, by which its author stops LaTeXML until 2027-01-01: our stop is right.
- 2611.28907's own `\iflatexml` branch has an unescaped `%`: the author's slip.
- A supplement ended by the watchdog (the memory ceiling, the timeout) still ends the run, and the main document with it: one process converts them all.
- The panics of a failed node creation are Errors on their way to the one Fatal now, by reading only: the names are fixed, so nothing but an exhausted memory makes one fail.
- CONFINE2: a script's place is the innermost root that holds it, every link followed: `--path` may name the source folder, one inside it or one above it. With a search path set in the environment (`TEXINPUTS`, …) a tree that holds the home directory is no root and its files are judged like any other name, as before.
- An outside `//` name is refused, existing or not (an Error for a read, a Warning for a test), as document Lua does.
- A `$^{\ref{one}}$` typed after a name pairs with its note, but the reference stays in the name (`pure_names.rs` `prints_later`: its text is known only in post); no census paper.
- Widths for GLYPHWIDTH: `{\cal A}` measures 7.50pt (TeX 7.98), `\boldsymbol{\cal M}` 9.17pt (TeX 13.78); `\mathcal` alike.
- VSPACECELLNODE: a TikZ node with a tabular whose cell holds a `\vspace` is as high as without it (42 px, TeX 67).
- `\vskip` in an `\hbox` is a TeX error we do not report.
- `\pdfprimitive` (2609.13328; OPEN_ROWS.md, digest KRN-45) is cured: KNOWN_PERL_ERRORS #1667.
- CIRCLEDSTEPS: only `\CircledParamOpts`, the package's one drawing command, is bound. In a formula each circle is an `inline-logical-block`: the math cleanup puts the frame of a box alone on the MathML element, square.
- LABELANCHOR has one form more: `\cstep\label{a}` in running text; `\ref{a}` prints the section's number, or "id1".
- `\colorbox{yellow}{\Circled{1}}` paints the circle, not the box round it: the ground travels with the font.
- KBORDERMATRIX: the binding answers with the paper's own copy, whose delimiters, styles and switches it reads (three versions: 2011, 2003 in 1205.0913, one with `(` in 1310.4787). `\kbcolsep` and `\kbrowsep` are not read. In Firefox the fences are shorter than their rows, as `\bordermatrix`'s are (row BORDERFENCE). Guards: the `% row:` lines of `alignment-bindings/kbordermatrix_*`.
- MPRSTUB: a side is empty when it holds no tokens at all (`\ifx\empty\@test`, mathpartir.sty:299, :302): `{ }`, `{~}` and `{{}}` keep their line. The other side alone is one atom (`\mathord`), the box mathpartir sets. Guards: the `% row:` lines of `package-bindings/mathpartir_empty_side_{is_one_atom,shapes}` and `mathpartir_row_break_spacing`.
- ETHIOPPRIME: the literal `\_` it named in a formula is TeX's too (latex.ltx:15699).
- ENDTWICE is cured with THMMACROPATH.
- LABELANCHOR: an item's own label after a labelled step inside it (`\item\begin{exer}A\label{a}\end{exer}\label{b}`) prints the step's number, TeX the item's; a second step in one item after its label prints the item's.
- LABELANCHOR: math-ph0209020's 28 theorem items set `\@currentlabel` themselves (`\def\@currentlabel{\mylabel}`), so no raw step names them; 2407.04428's two labels after a step stand in items whose own label keeps its number.
- Seen, as before the batch: `\ref` to a label in an itemize's item or a `\list` without a counter, with no step before it, prints the bullet and the section ("• ‣ 2"; pdflatex "2"); post's scan takes the item's printed tag for its number.
- AR5IVPANELMIN's converter half is `--ltx-panel-weight`; the stylesheet half is `flex: var(--ltx-panel-weight) 1 0` with no `min-width` (tried on 2010.00654 Fig. 16: 37x345 beside 345x345 px, was 333x832).
- Firefox leaves a gap as wide as the unscaled image after a `\resizebox` in a formula (`$x=\resizebox{4cm}{!}{…}+y$`).
- TURNEDTWIN: `\includegraphics{g}\rotatebox{90}{\includegraphics{g}}` draws 161 and 134 px under both stylesheets (TeX 134 both): em beside pt. No float of 724 papers mixes them.
- EMFONT: the em of a natural-size image is the body font's, not the local one's: in a 12pt article `{\Large\includegraphics{g}}` is drawn 231 px, in plain text 161 (TeX 134 both).
- `\author{A \resizebox{1cm}{!}{\includegraphics{f}}}` loses the box: the image becomes a note 463 px wide (TeX 38).
- RESPATH: a page's relative links compare its place and the site's as written. Where only the links show that the one lies in the other, the site is taken resolved and the folders below it as written (`post/site.rs` `through_links`): resolving them too breaks a site one of whose folders is a link. That also ends the Fatal "must be within the siteDirectory" for a page whose folder is a link out of a site named through a link.
- A robust `\,` ends `\lx@ignorehardspaces` at its `\protect`: a revtex4-2 section reference keeps the two thin spaces of its empty numbers, as pdflatex prints them (2507.15883).
- READFAST: the mouth reads a line and a character for less, etoolbox's lists are extended natively; numbers and what did not pay in PERFORMANCE.md's audit log. SIXOPTIMISE (2026-12-24-siuraw.md) keeps what is left of siunitx's cost.
- SIU36: the hooks of `siunitx_sty/version3/` are read against siunitx 3.6.8 (`READ_AGAINST`); `release_3_4.rs` and `release_3_3.rs` give an older release today's names. A newer siunitx they do not lie on is one red test, `perfect_kernel_batchsiuraw::the_installed_siunitx_is_known_to_the_layer`; the other guards are then skipped with the missing name (`% requires: siunitx.sty+layer`; `siunitx.sty:<code>` asks for a release by its text).
- By release, as pdflatex: 3.4.14 refuses `\num{1.5(12.3)}` and rounds 0.3096 to the three figures 0.31; 3.6.8 prints 1.5(123), 0.310.
- Synthetic, both older than this batch or without a paper: `uncertainty-descriptors` prints no descriptor (`±0.3 stat`); `\duration[separate-uncertainty]{1.2(3)}` prints `1.2 ± 0.3 h` where pdflatex prints `1.2 h`.
- Synthetic: a heading before the first entry of a `{minipage}` inside `{thebibliography}`: 4 Errors for 2, though the text after the list is no longer in its last entry (pdflatex 0 `!`).
- Synthetic, older: text after a `{quote}` of `\bibitem`s goes into the last entry: `\end{quote}` ends no bibliography.
- SECR: records start a line and a document's own lines never do, so every reader anchors at the line's start (WISDOM #85); `util::test::records` is the one counter for tests.
- A relative change of `\textwidth` (`\advance`, `\addtolength`, calc's) moves TeX's page and the flow by the same length; an absolute one sets TeX's page, unless it was computed from the flow's own page, which leaves the page unknown (GEOMRAW). Not seen: a length that goes through `\number`, arithmetic on written digits (`0.9\dimexpr\W pt`) or a box's `\wd`, digits written of the flow and given to `\newgeometry` (`\edef\W{\the\textwidth}\newgeometry{textwidth=\W}`).
- Nor seen: `\settowidth{\textwidth}{…}`, as `\wd`.
- A length read on one page and given back on another, or typed as the flow's own digits, leaves the page unknown: no share.
- `\setlength\columnsep{0.05\textwidth}` in one column reads the flow's width: after `\twocolumn` the column is 226.25pt, TeX's 223.13pt.
- `\baselineskip` is 12pt under `[11pt]` and `[12pt]` too, TeX's 13.6pt and 14.5pt.
- sn-jnl's `\restylefloat{table}` (float) puts the body's size back in TeX; the binding keeps 8bp. Its captions are 8bp in TeX, the body's size here.
- `\ifdim\textwidth>400pt` in the preamble after geometry reads the flow's value (345pt), not TeX's page; so it was before.
- sn-jnl's `\footnotesize` is 7pt and its `\scriptsize` 9pt, ours 8 and 7 (2607.10839); an `itemize` in its `{table}` goes back to 10pt in TeX, ours stays at 8bp. `read_copy_title_marks` could use `\AtBeginDocument[lx@title@copy]`, which has a fallback store.
- `\mag` other than 1000 states no line: TeX divides `true` lengths by it (tex.web §457), which the engine does not (2605.03285).
- The TeX tree's or the paper's own geometry.sty is read, v1 to v5 (math0102088, 1410.6885, 1907.04415, 2310.04553).
- With no MathML on the page (`--nopmml --mathtex`) a link to a target in a formula is `href="#A1"` with no such id.
- A target named as one of our own ids (`\hypertarget{S1.E1}`, `{bib}`) is renamed; its link reaches our element.
- mcite.sty's `\cite{lesk,*adams}` drops the starred entry from the list at 0 errors (no paper yet).
- `\rotatebox{45}{\llap{x}}` runs up and right from its point; TeX sets it down and left (HSSBOX: the side of a lap).
- `\noalign{\centerline{x}}` measures 5.56pt, TeX 120pt.
- "Cited by" names no place for `\bibentry` (48 of 30,000 papers).
- 2511.16727 loads `blocklatexml`: its author stops LaTeXML until 2027-01-01; our stop is right.
- 2611.28907's own `\iflatexml` branch holds an unescaped `%`: its Fatal is the paper's.
- COLNEURIPS: about 550 of 36,000 papers ship a NeurIPS style.
- PAGEOVERFLOW: mostly cured by ar5iv.css 0.9.13; left: long inline formulas (17 of 131 pages), `.ltx_flex_break`.
- Synthetic: `{\catcode`\^=12 ^^41}` prints `A`, pdflatex `^^41` (Perl alike).
- Synthetic: `\appto\textbf{}\textbf{y}` gives 2 Errors, pdflatex none.
- biblatex under our own markup needs a real `\spacefactor` first (tex.web section 1034).
- ENDBODY, add: a patch of the inner `\end ` (`\expandafter\patchcmd\csname end \endcsname…`) reports success and is dropped (`\lx@end@run`).
- MKTITLETWICE (synthetic): `\let\omt\maketitle\def\maketitle{\omt M2}` between two `\g@addto@macro\maketitle` (M1, M3) prints "M1M2M1M3"; TeX "M1M2M3".
- `\abstract{…\begingroup\section*{K}…\endgroup…}`: the heading ends the abstract (2 Errors; TeX keeps it); in a `\begin{abstract}` alone it stays. The same in ims_support's `{keyword}`, whose `\begin` sets no `\@currenvir` (3 Errors). No paper.
- `\abstract …` without braces, a heading in a `{center}` of it, then `\endabstract`, a `{…}` or a `{@twocolumnfalse}` around it: the heading ends the abstract (2 Errors, as before; TeX keeps it). The same where the abstract's `\end` stands in a second `\input` file.
- ABSTWOCMD, add: `\abstract{One}` and then `\begin{abstract}Two…`: the first text is lost here and in Perl; pdflatex prints both.
- `\begin{IEEEkeywords}\small one {\section*{K}two.} three\end{IEEEkeywords}`: 1 Error (a section in a `text`), as before; the words stay in order. A footnote mark whose script is in braces, `{^{a}}`, is still set in text (5 Errors). No paper for either.
- `\footnote{This is \thefootnote.}` prints "This is 0." (TeX 1; Perl 0 too): the note's text is read before its counter steps.
- Two of REGKERN's faults were cured on main before it: a theorem named by a macro (LABELWHERE, `theorem_name`), a longtable caption before a `>{\raggedright}` column (2603.15432, `\lx@longtable@caption@row`).
- FLOATROWSUBCAP needs no floatrow: in a figure, `\hbox` of a `\vtop` that ends in the caption and a `\vtop` of two captioned `\parbox`es gives the same 3 Errors. `block_insertion.rs` finds no home for a capture that holds a caption beside a `logical-block` of figures.
- SIUMANUAL: the 151 examples of siunitx's manual, one to a page, print LuaLaTeX's text; what still differs is a radical or a strike that MathML draws. 60 papers used in no earlier test and 85 chosen by shape were read beside their PDFs.
- Left as they are: a section title's digits are not bold (our titles state no font); a comparator without a number before it (`<10`) is spaced as a relation; a letter in an option's `$…$` takes the number's font, TeX's math italic.
- Also left: `\boldsymbol{\num{3.2}}` prints bold (PDF medium); a unit's `\text{foo}` stays medium under `detect-all` in bold; `range-phrase=-` in a formula prints a hyphen (TeX a spaced minus).
- TABSTOPS: `alignment/tab_stops.rs` keeps latex.ltx's registers while the lines are read and builds the table from them. Its first row is empty, `visibility:collapse`, and states the width of every column but the last (JATS and TEI show it as an empty row); a text cell keeps a small right padding unless its text ends at the next one's start in TeX's widths. A reader's font wider than TeX's can still move the stops after a text (2010.13717, 1708.05281).
- Memory: 4,000 lines that each set a stop of their own use 775 MB (285 MB before): a table of about 700 columns.
- TeX Live 2026 since 2026-03: picture.sty v2 disables itself with a Warning at `\begin{document}` unless `[=v1]` or `[calc]` is given; the Warning is the package's own. circledsteps v1.4 no longer loads it.
- aa without a copy stays withheld: its version is not known, and v4 to v7 have other columns than v8 on.
- svjour under `epj` states its page; `epjCONF` and `webconf` turn to two columns in their own `\maketitle` (0912.3665) and state none.
- A width that a macro or register holds, changed inside one figure (`\def\w{.3}…\def\w{.6}`), states no share: the float reads its widths again where it ends.
- mn2e, which sets no paper, states no page under geometry, nor where geometry's own text width would tell it (`total=`, 1210.3591; `totalwidth=`, 1903.10110).
- A copy of AASTeX 6 or later under the name `aastex.cls`, and one beside emulateapj, is not read: its page is the binding's.
- BLXBIBROUTE: scored against biber's own `.bbl`: the order is right in 363 of 369 study papers, 276 of 282 fresh ones and 76 of 76 drawn blind, the labels in 55 of 56 and 52 of 52 alphabetic lists. Papers with a `.bbl` that is read or without biblatex are unchanged.
- NAMELESSAY keeps its first half: the citation style is read wherever it is given (2605.21024 prints `[Lur18]`).
- KERNELSMALL: its part IGNSPACESEND (`\ignorespacesafterend` leaves the space after `\end{…}`) is fixed.
- EDGESPACE: `latexml_post/src/mathml/edges.rs` notes the space at the edges of each list on the walk, takes the dictionary's from an operator there, and `boxes::set_noted_spaces` writes the `<mspace>`s last. A nucleus under a mark and an `\operatorname`'s are walked as lists (`walk_nucleus`). An absorbed operator's two spaces go to the operands beside it (`latexml_math_parser/src/parser/absorbed.rs`).
- PAGEOVERFLOW (`2026-12-11-ar5ivaudit.md`), add 2211.15594 (5.2.33): a display's trailing blank ends at the column's edge in TeX, which repacks a display wider than the line to exactly the line (tex.web §1201).
- LABELSERIAL: counter steps, id steps and the begins of floats and notes share one serial (`binding/counter/refstep.rs`), and the element built for each is found by it (`document/step_objects.rs`, `Document::adopt_step`; RAWREF's `raw_refstep_objects` is that map now). Nothing reads the new events yet; before one does, test that a registered element reaches the root.
- A heading inside the bibliography's title is its text (`heading_in_title.rs`, KNOWN_PERL_ERRORS #1690).
- A balanced gallery grows its panels by the row's mean, and none beyond its cell: panels of .3 and .23 differ by up to 1.2 from the PDF's ratio on a phone (2006.06676 S2.F4; FIGURE_MODEL.md rule 17).
- Playwright's Firefox 151 cannot divide two lengths in CSS and keeps a gallery in one row; Firefox 161 balances.
- Under LaTeXML.css a kept transform wider than a phone runs out of its figure at the right only, where it can be reached, not half to the left (astro-ph0606403 A1.F1-F8, 1705.07115 S5.F5, 2110.02178 S1.F1); no page is wider for it.
- FATALHARD: 2409.05228's cause is `\ignorespacesafterend`, a no-op here, not amsmath's internals; 1701.04526's is the bodies of amsmath's displays, read with live catcodes.
- NATHBIND: 2511.15558 ends in its Fatal because our array cells ignore a redefined `\@arrayclassz`.
- CREFFLOATLABEL: a `\label` under another name behind `\caption`; the next token is then read as the literal `\label`.
- AMSMATCOLSEP: `smallmatrix` and `aligned` too (10pt after each pair, and the space before `&=`): 2003.02320 Fig. 4's labels leave their boxes. In drawings of 1 of 3,000 papers.
- FMFIELDEND: branch `fmfieldend-saved`, reviews `REV_FMFIELDEND*`; worse: macros without arguments (2609.00045, 1510.03162), names from a stored list (2311.11386), a link after an icon (2604.18394).
- COPYREQUIREPKG: 2606.02634 (87 Errors) too: its copy of llncs.cls loads tikz and five libraries.
- Checked and still open: A4PAGE (345pt for TeX's 424.6), RAISEWD (15.3pt for 50), FAIRMETALABEL, XARROWSTRETCH.
- A figure that holds a table of images scrolls in LaTeXML.css: of 210 such figures in 60 papers 154 ran out of their box at 390 px, now the 33 that hold a kept transform (FIGTRANSFORMABOVE).
- A stand-in's copy: article's counter forms, loaded by the binding, yield to it, a list's not (`binding_owns_of_counter`, OXIDIZED_DESIGN_DIVERGENCES #731).
- ACKSWORD: the heading is asked through `latexml_package::acknowledgements` (`headed_by`, `headed_by_argument`, `word_of_class`): the class's macro digested where the block opens, the literal in the copy the paper ships, or the binding's constant.
- acmart's `language=` loads babel as the class does. That showed a fault of our `french.ldf`: French as a second language set its dash labels on every list; it now asks `\ifFB@mainlanguage@FR` (french.ldf:632-648).
- A title of a list made from a `.bib` has the case its style prints it in (`bibtex/bst/titles.rs`, KNOWN_PERL_ERRORS #1692): of 4,203 titles found in the PDFs of 107 papers, 3,358 had the PDF's case before, 4,196 have it now; the other seven match words of the body, not the reference.
- The LONG_TAIL lines FA5SKIPLOG and FAPORT-SKIPLOG go with SKIPLOG.
- Three schema tests (`07_unit_relaxng_scan`) looked for a private path and never ran; they read the crate's schema now. The MathML Core one needs `LATEXML_MATHML_CORE_RNG`.
- LABELANCHOR: 204 changed papers beside pdflatex's `.aux`: of 19,917 labels 3,507 were wrong, 1,999 are; worse by one label each 2107.02579 and 2105.04240, whose theorem numbers run behind TeX's before the batch too (JMLRTHM).
- CREFDIEUDONNE: its ten references print their node's number now ("(1*5), (1*6), (1*7) and (1*8)"; pdflatex "(1*5) through (1*8)"); the missing spaces of its second half are open.
- PARENDENV: `{verbatim}`, `{alltt}` and amsthm's `{proof}` end the paragraph before them, as `\trivlist` does, and their lines are the box's; fancyvrb's, listings' and moreverb's did already. The spaces above and below them are row DISPLAYINBOX.
- GLYPHACCENT: accents.sty's `\accentset` measures the accent alone: `\accentset{\star}{M}` 4.10pt wide for 10.79. An `\underaccent{\tilde}{A}` has its accent's height above the letter: 9.21 + 0pt for 6.83 + 1.94 (synthetic).
- GLYPHACCENT: `\overdots`, `\loarrow`, `\roarrow` of revsymb, `\va` of physics (a long arrow where the package sets `\vec`) and `\smash{\bar X}` are 2 to 8pt too high (0 of 825 papers in a drawing).
- GLYPHACCENT: mathtools' `\overbracket` is 2.4pt too low, mathabx's and MnSymbol's own wide accents 0.2 to 4.3pt off in height; the widths are the letters' (synthetic).
- A `\underline` or `\underbar` in text has no 2pt of depth: `\underline{ab}` 0pt deep for 2pt (synthetic).
- A superscript or both scripts on a box stand too near it (tex.web 756, 759): `$\overline L_\nu^{\times}$` 8.83 + 1.50pt for 10.69 + 2.47 (2108.11862).
- PAGEREGS: a class that `\input`s its size file has it read whole in a group, its registers copied out (`latex_constructs/size_file.rs`); the size commands stay the binding's until DOCPTSIZE. It closes SIZECLO's MPW and the size half of its TXHT. `\textwidth` stays `declare_standard_class_page`'s, which the figure model and OD #99 read.
- A page package goes through `a4_sty::read_page_file`: its own file, on TeX's page, at the class's line distance.
- geometry's `lines=` and `heightrounded` still count 12pt lines at 11 and 12pt (12 of the 832 option lists of its manual): the body's `\baselineskip` is DOCPTSIZE's.
- A page's text is checked to end with its root's closing tag (1508.06294: 17 of 58 MB written, exit 0).
- NOTELISTS: `Document::record_note` / `retire_note` / `notes_by_mark` / `notes_by_value` / `pending_footnote_texts` live in `latexml_core/src/document/notes.rs`; `relocate_footnote` and `relocate_inner_footnotes` moved out of `latex_constructs/mod.rs` into `latexml_engine/src/latex_constructs/footnote_relocation.rs`.
- XSLTPANEL (follow-up to OD #1568, FIGURE_MODEL.md §7 row 4): a row of a box whose panels are tables. The tables are real `<table>`s, each in a panel's `ltx_flex_cell` with `--ltx-panel-width`; `LaTeXML.css` gives such a cell the flex basis `min-content` (the table's own floor, not its minipage's width), TeX's share as its grow factor and at most the box's width: the tables stand in a row where each fits whole and share what is left of it, else they wrap and stand whole (1509.02847 Table I, 1811.04248 Tables I and II: from a basis of 1px each cell scrolled its last column away); only a table wider than the whole box scrolls. From a basis of 0 the cells shared the line of a row break and were 0 px wide. Below 40rem each cell has a line of its own. Guards `perfect_kernel_batchspantable::a_box_row_of_tables_stands_in_cells`, `a_panel_minipage_holding_tables_keeps_its_flex_row`, `browser_render_box_tables::rows_of_tables_in_a_box_are_seen`, `tables_too_wide_for_their_row_stand_whole`, `a_table_wider_than_its_box_scrolls_in_its_cell`; repros `alignment/panel_box_row_of_tables_stands_in_cells.tex`, `panel_box_rows_of_tables_are_seen.tex`, `panel_box_table_rows_engine_break.tex`, `panel_box_tables_too_wide_stand_whole.tex`, `panel_box_table_wider_than_its_box_scrolls.tex`, `panel_minipage_holding_tables_keeps_flex_row.tex`. ar5iv-css carries the same rule from 0.9.15, in its own layer, where it also keeps a panel table at its own width (that sheet gives a minipage in a cell `width:100%`). Under 0.9.14 the new cells are drawn worse than the old tables (stretched, and cut off on a phone), so `tools/ar5iv-css.pin` moves to 0.9.15 with this change.
- The float model's own share rule (`LaTeXML.css`, "a row whose fill is not stated", basis 0) keeps its rows apart: its cells have the panel gap as padding, so a row break never shares their line.
- A float of tables whose own panels are tables (no box) keeps today's cells, which wrap when the tables with their margins fill the line (batch TABLES).
- `\vfil`, `\vfill`, `\vss`, `\vfilneg` in a box's own vertical list and in a float are the `\vskip` whatsit of their glue (tex.web §1060), reverting to the command written: `\unskip` removes it, `\lastbox` is void after it, `\lastnodetype` reads 11, and a `\vtop` that begins with one is 0pt high (§1087). On the page they are still dropped.
- What stands in a formula refers from an element every page holds: inside an `ltx:MathFork` from the row (the page shows one half, its cells without ids), inside a formula in a formula's text from the outermost one (`Scan::fork_depth`, `math_depth`; guard `perfect_kernel_batchgnflink::in_formula_links_reach_the_page`). A paragraph of a `\parbox` in an aligned row is cited by the row, no longer by the paragraph.
- A picture label is measured as drawn (`drawn_height_and_depth`, KNOWN_PERL_ERRORS #1704): `kit/letters.cjs` prints where a page's letters stand, to compare with `mutool draw -F stext` of the PDF.
- A claimed exit (`watchdog/ending.rs`): the thread that claimed it ends the process; every other thread parks at its next log line (`park_before_printing`, `printing`), so the line naming the reason is the process's last. A failed allocation or a panic during that exit still prints its own line (not changed here).
- `a_claimed_exit_sweeps_what_is_registered_after_a_pass` needs its thread to register within one 5 ms gap (three tries); if it flakes, let the sweep wait on a second counter rather than raise the tries.
- mimalloc 3.7.3 (MIMALLOC3) against 2.3.2, peak resident memory, one run each: with `MIMALLOC_ARENA_RESERVE=262144` 0.3 to 8.4 % higher on 9 papers; at the default reserve level on 3 papers (0 to +1 %) and 1 to 7 % lower on 3. It is mimalloc 3's use of huge pages: `MIMALLOC_ALLOW_THP=0` closes most of the gap and costs 4-5 % CPU, so it stays on.
- XSLTTEXTPRED: no `xsl:template` `match` ends in a predicate on a `text()` or `node()` step (libxslt tries it on every text node, quadratic in siblings); guard `integration::no_template_match_ends_in_a_predicate_on_text_or_node`.
- XSLTTEXTPRED: the seven XSLT-step papers of the 2026-12-30 study take 3-7x less user CPU (1407.5206, 1308.4031 re-run in review); the time limit under fleet load was not re-run.
- PICTEXDRAW: also math0111229 (46 s user, 4.7 GB, 32 MB page; not helped by XSLTTEXTPRED), 2601.13952 (28 s, 2.6 GB).
- Same-file check around Perl `latex_constructs.pool.ltxml:2753` (L2713-2793): every other name there is defined in the constructs phase (`latex_constructs/sect08.rs`); `latex_base.pool.ltxml:799`'s neighbours are base-only in Perl too (the dump replaces them).
- `define_footnote_symbols` reads the selection as `selected_journal` does; the letters are `\let\@fnsymbol\@alph` at aip4-2.rtx:222-223, aip4-1.rtx:145-146, sor4-2.rtx:185-186, aapm4-2.rtx:133-134.
- `hyperref_sty.rs` internals whose parameter text differs from hyperref.sty's, not changed: `\hyper@@link{}{}{}` (sty: none, `\@ifnextchar[`), `\Hurl Semiverbatim` (sty: none, `\begingroup\Url`), `\Hy@raisedlink` = `\@empty` (sty: `#1`).
- Cost of the look past the table: about 17 µs of user time per note for a plain mark and 53 µs for a boxed one, paid only where a page can restart the notes (a page reset, or a `\footnoterule` of the document's own); under 0.1 % on the witness papers, 7 % on a document of 3,000 notes and nothing else. Not measured in instructions.
- The reader was `note_step.rs` `step_page_note` (#1555): its look at `\thefootnote` for a mark past the table, taken only where the class has a `\footnoterule` of its own or `page` resets `footnote`. It now makes the mark as LaTeX typesets it (`\@makefnmark`, latex.ltx:17639) in a run that is undone (`digest_speculatively`), so a robust or `\protect`ed mark is seen too and a size command sets its `\@currsize`. Repros `boxes-groups/footnote_mark_size_command_*.tex`, `footnote_mark_robust_*.tex`, `footnote_mark_small_framebox_under_a_raw_class.tex`, `package-bindings/cases_subnumcases_*_in_the_number.tex`.
- `Fatal:Timeout:PushbackLimit` carries the `at <file>; line …` line of other diagnostics; its `LATEXML_DEBUG_FATAL` head starts a line of its own.
- The other loop Fatals (`Timeout:Recursion`, `TokenLimit`, "Token list limit", the Stomach's digestion loop) still print no source line.
- `\pgfmathsetlength` assigns natively only a single token that is not a register with parameters; any other first argument (`\dimen100`, `\global\len`, `\csname len\endcsname`) goes to pgf's own body, read as TeX reads it; OD #1602 (`graphics-tikz/pgfmath_setlength_register_with_an_index`).
- #1703, #1704, #1705 (untraced symptoms of the schema audit) get a comment when work passes nearby; no row until a cause is known.
- #1706: RDFa on `math`/`svg` and author-named classes are intended (DG 2026-12-30), so the schema widens; split and `--nopmml` output are open.
- The audit's fixes are checked with its own validator on the issue's page, then on two or three witness papers.
- OVLAMS: under amsmath `\overline` is amsmath.sty:398's one-argument macro, `\@@overline{#1}` (`amsmath_sty.rs`, after the `\@saveprimitive\overline\@@overline` block; locked and protected as the kernel's `\overline`, whose lock guard `perfect_kernel_batch64zb::robust_and_ltcmd_values_take_uses_without_an_argument` it keeps), so an unbraced operand macro is lined whole and never read by the primitive's field reader; Perl's kernel `\overline{}` reads so everywhere. Reached by amsmath, mathtools, the AMS classes (`ams_core`) and REVTeX's `amsmath` option. Without amsmath the kernel reading (tex.web §1151-1156) stands. Guards (`guard_rows`): `math-parse/overline_of_an_unbraced_macro_under_amsmath.tex`, `overline_operand_macros_under_amsmath.tex`, `overline_of_a_macro_in_contexts_under_amsmath.tex`; pins `overline_controls_under_amsmath.tex`, `overline_of_an_unbraced_macro_without_amsmath.tex`. Witness math-ph0109030.
- Unsupported shapes, one line each: `\si{\kilo\squared}` (a prefix alone with a power: prints `k²`, version 2 not checked); `\si{m^\frac{1}{2}s}` (version 2 itself errs); `\si[sticky-per]{\per\per\metre}` keeps "Duplicate \per" (version 2 errs too).
- `\si{\milli\kilo\metre}` keeps siunitx's "Duplicate prefix part" (`millimeter`); version 2 errs too ("Prefix with no unit", `m km`).
- The role of an angle's symbols stays `ID` with `class="ltx_unit"` (Perl: `UNKNOWN`).
- A `\lstinline` whose text runs over the end of its line now raises listings' "lstinline ended by EOL" (pdflatex: the same error, the listing ends there); it was read to the delimiter on a later line with no message.
- STATEDLENSCAN. TeX reads a stated length once (latex.ltx:16099-16102 `\@imakebox`; calc.sty:124-137 typesets the text of `\widthof` once, in a box it discards; Perl never reads a width again). The panel rule's second reading (`evaluate_stated_length`, `latex_constructs/mod.rs`) now scans the expression only (`stated_length_reads`): a brace group is passed over as written, an operator's lengths (`\maxof`, `\minof`, `\ratio`) are entered, and a text an operator measures (`\widthof`, `\heightof`, `\depthof`, `\totalheightof`) is neither expanded nor typeset: the length is `Unevaluable::Text`. calc's binding declares both kinds (`gullet::set_length_operators`); the engine names no package's command. The reading puts back the alignment's brace count and the open conditionals (`mark_align_group_count`, `StomachMark`); a scan that fails evaluates nothing. A wrap float whose width is a text's still states one (`own_width_stated`).
- What stands for a length that is not evaluated again: a text's natural width is no line's, so for a text ALONE (also a register alone that a `\setlength` measured one into) the width the glue or box was given is its width at both geometries (`Unevaluable::Text`); for a text and more (`\widthof{xx}+.1\linewidth`, `Unevaluable::TextAnd`) the scan keeps the expression with each text at 0pt, and the width on the real line is (given − that rest on our line) + the rest on the real one. Exact for sums, differences, parentheses and multiples by a number or `\real`; not under `\maxof`/`\minof` or with a `\ratio` (row STATEDLENREPLAY). `note_line_box` judges by the same two values.
- Before: the scan x-expanded the text without running it. xparse's argument grabber left the brace count above 0, so the cell's `\\` was a line break and, in a `p{}` or `X` cell, everything to `\end{document}` was dropped with a Warning only (2108.01744, 2501.05340); macros that end only when executed looped (1707.05350: the shipped mhchem's `\futurelet` loop; 2607.20734: acl.sty's `\def\scriptsize{\@setsize…}`; 1410.6759 ended after about 168 s with `Fatal:Document:Malformed`, no root element, not a time-limit Fatal); and the text was typeset twice more, its counters stepped three times.
- Guards (`guard_rows`, `captions-floats/`): `a_width_of_text_in_a_cell_is_read_once.tex`, `a_width_of_a_number_in_a_tabularx_cell_keeps_the_paper.tex`, `a_width_of_text_in_a_paragraph_cell_keeps_the_paper.tex`, `a_width_of_text_in_a_tabularx_cell_keeps_the_paper.tex`, `a_framebox_width_of_text_in_a_cell_is_read_once.tex`, `a_width_of_text_in_an_array_cell_is_read_once.tex`, `a_width_of_text_steps_its_counter_once.tex`, `a_width_of_text_its_macros_must_run_is_not_expanded.tex`, `a_width_of_text_with_a_size_macro_is_not_expanded.tex`, `a_width_of_text_under_an_operator_a_macro_or_a_sum_is_read_once.tex`, `a_wrap_floats_width_of_text_is_read_once.tex`, `a_makebox_as_wide_as_a_text_wider_than_the_line_leaves_no_room.tex` (no-regression: the rule's text arm); what stands for the length: `a_glue_as_wide_as_a_text_keeps_the_floats_panel_widths.tex`, `a_glue_register_set_to_a_texts_width_keeps_the_floats_panel_widths.tex`, `boxes_as_wide_as_a_text_keep_the_floats_rows.tex`, `a_glue_of_a_texts_width_and_a_part_of_the_line_scales_its_part.tex`, `a_makebox_of_a_texts_width_and_a_part_of_the_line_is_judged_on_the_real_line.tex`, `a_box_of_a_texts_width_and_a_part_of_the_line_through_a_frame_a_register_or_an_operator.tex`.
- The two loop repros end on the base binary after 7 s and 1.7 s with an open-conditional Warning (0.1 s after); the papers repeat them many times.
- Cured with it: the silent loss of the text after a `\makebox[\widthof{…}]` in a float's table cell (a regression of the panel rule's line boxes), and three papers' Fatals or loops in a measured text (1410.6759, 1707.05350, 2607.20734).
- CLEANCLASSNAMEUNIFY: two functions are named `clean_class_name`, `cleaners.rs` (ASCII, for `make_index.rs` and rhai `CleanClassName`) and a private Unicode one in `latex_constructs/mod.rs`; the latter should call `class_token`.
- CLASSTOKENMARKS: `class_token` drops combining marks that NFC cannot compose (the audit schema's token alphabet is letters, digits, `_.:-`); keeping them needs the owner's ruling and a wider schema.
- SCHEMADOCSCLASS: the schema-docs binding's `schema_*` classes (`latexmlman_sty.rs`, read by `schema_docs.rs` and its theme) are that generator's own vocabulary and never reach a conversion: recommended out of scope.
- The audit validator's schema lists the `ltx_` tokens it knows: it has to learn `ltx_makebox`, `ltx_cancel_down` and `ltx_cancel_up`, and the families `ltx_algpx_border_<colour>` and `ltx_algpx_<option>` (it accepts `ltx_bib_<scheme>` and `ltx_float_<type>` as families).
- algpseudocodex's box colour goes verbatim into `cssstyle` (`border: 3px solid red!50`), an xcolor expression CSS cannot read (repro `listings-algorithms/algpseudocodex_box_options_are_class_tokens.tex`).
- `\stop` after a `\ClassError` in a class read raw: `\@@end` does nothing while definitions are read, so the class reads on (the Error is reported; pdflatex ends the job with no page), where the old `\endinput` cut the file.
- A reference form of a label is a copy that holds no `id` (tags_refnums.rs `kept_in_copy_below`): a constructor reads its id with `prop_string!`, never by unwrapping, and leaves the copy's element without an `xml:id`.
- Not valid input, for the record: `\Set{{a|b} | x>0}` (pdflatex 2 `!`: braket.sty's math-active bar splits inside braces too, the binding keeps a braced bar) and `\Set{\sqrt[|a|]{x} | x>0}` (2 `!`, "Extra \middle").
- XSLTVALID item 1: `f:maxcolumns` returns a number (0 for no equation) and counts through `ltx:equationgroup`s at any depth (`f:grouprows`); an `ltx:equationgroup` with no row is an empty `div` carrying its id (1902.04813, cond-mat/0101378, quant-ph/0007111). "No row" is what the table's own selects find (`f:rowkids`, `f:shown-constraints`): a group holding only a shown constraint keeps its table. Every id below a group is on the page: the groups nested in an anchor are anchors inside it, and a tagged group with no row inside a table is an id row, not an empty `tbody`. Guards `cluster_xslt_split::html_validity::a_group_table_s_colspan_is_a_number`, `a_group_with_no_row_is_an_anchor`, `a_group_with_only_a_constraint_keeps_its_table`.
- Item 2: `rowspan`/`colspan` only on a `td`; a span cell gets `ltx_colspan ltx_colspan_N` and no rowspan mark; `LaTeXML.css`'s three `span.ltx_eqn_table` selectors read `:is([colspan], .ltx_colspan)` (ar5iv-css needs the same edit). Guard `a_span_cell_of_an_equation_table_has_no_span_attribute`. The constraint row's writer has the same change and no LaTeX input that reaches it in a note.
- Item 3: the `m:math`'s class is not copied over the `ltx:Math`'s; `ltx_lone_formula` is set on the `ltx:Math`. An unparsed formula's page class is now `ltx_Math ltx_math_unparsed`. Guards `a_formula_with_a_class_keeps_ltx_math`, `latexml_post` `lone_formula_mark_is_on_the_ltx_math`.
- Item 4: no `href` on a glossary reference's inner `abbr`/`span`. Guards `a_glossary_reference_s_inner_element_has_no_href`, `anchor_in_a_link::anchor_holding_a_link_is_a_point`, `perfect_kernel_batchissue1208`, `stream_a_recall` (moved).
- Item 5: an ORCID contact whose link is below a `sup` gets no second link (2201.07362, 2302.01163, 2208.08888). A link in a contact's note is not the contact's own (`f:contact-refs`): an email, url or orcid contact with such a note keeps its link, the note set after it. Guards `an_orcid_link_in_a_superscript_is_the_only_link`, `a_link_in_a_contact_s_note_is_not_the_contact_s_link`.
- Item 6: `ltx:listing`'s `mode="classes"` override is gone; `base-classes` skips a font or alignment token the element's class has (tokens split at a tab or newline too), `ltx:break` its own name's; `merge_class` joins by token. Guards `no_class_repeats_a_token`, `a_tab_separates_class_tokens`, `latexml_post` `merge_class_repeats_no_token`.
- `binding/additions.rs` `KEPT` rule: an addition is kept where the binding's definition is the element's printer and a paper's own can only store for a printer we refuse. Under the standard classes `\abstract` (book) is the only frontmatter name that is an addition: `\title`, `\author`, `\date`, `\thanks` are LaTeX's, the others undefined there.
- A stored abstract printed by the paper's chapter head is set with the state at the paper's printer, as in TeX: a macro redefined, a `\newif` flipped or a size given between `\abstract{…}` and `\maketitle` reads as pdflatex prints it, and a `\def` or flag set in the text does not leak. Only the printer's own size (`\small`) is not applied (CHAPTERHEADSTORE).
- An `\@arraycr` that is a full copy of latex.ltx's `\@tabularcr`, its `\noalign{\vskip #1}` included, is followed since the batch and gives one empty row after `\\[2pt]` (7 rows for pdflatex's 6; 0 errors, no text lost). No paper seen.
- An optional argument left open at the end of an `\input` file now ends there, as in TeX: "File ended while scanning use of" and its text dropped (tex.web §338), or "Paragraph ended before" at a `\par` before the end, the text from the `\par` on kept. It read on into the parent file to the first `]`.
- A theorem's `counter_for_type` entry is cleared by a declaration with its own counter only when the counter bears the theorem's name; a renamed counter (`main theorem` → `main.theorem`) keeps it, as Perl.
- REVTeX's `\acknowledgments` runs the kernel's heading-in-bibliography rule (OD #653) and closes the bibliography itself: the schema admits `ltx:acknowledgements` there, so nothing else would.
- The elsarticle keyword reader knows `\end` by meaning (`native::own_name`), and stops at `\end{document}` or the end of input with `Error:expected:\@keyword@cut`.
- A binding that means OUR environment `{X}` writes its two control sequences `\begin{X}` and `\end{X}` as single tokens (caption_sty.rs `own_environment`; the constructors Perl's caption.sty.ltxml:124-127 reaches, without `\begin`'s before/after hooks, as TeX), not `\begin{X}…\end{X}`: the environment is then ours whatever the document made of `\X`, and its end is its own. `\captionof` and `\captionof*` do.
- The definitional-idiom matrix (`kit/defmatrix.py`) for `env:verbatim`, `\caption`, `\captionof`, `\subfloat`, `env:aligned`, `env:split`: no cell equal to pdflatex on the base differs on this batch.
- A binding that must run at every `\input` says so with `<file>_unmarks_itself` (pgfutil-common.tex, witness 2102.05545): the once-only rule of PSTNODETWICE leaves it reloading (two `(Loading pgfutil-common.tex` after a package's own `\input pgfutil-common.tex`).
- `\input xylatexml.tex`, `\input diagrams.tex` (no such file in TeX Live) and `\input tcblistingscore.code.tex` (48 `!` in latex) twice from a package are not valid TeX input; ours 0 Errors, one binding run each since PSTNODETWICE.
- `\@ifdefinable` in the declarators (`current_ifdefinable`, sect08.rs): the kernel's test is the one `\@@ifdefinable` means (latex209.def's replacement included, which sets both); `\@rc@ifdefinable` grants and is consumed by `\new@command`, `\new@environment`, `\renew@environment`, `\renew@command`, `\provide@command`, `\declare@robustcommand` and `\newtheorem` (of a fresh name too); any other meaning is the document's macro, run with the name and `\lx@define@command` / `\lx@define@environment` (gzt.cls:21-28 records names so). For an environment the macro is asked about the begin code alone: the end code is defined after it, whatever it answers (`\lx@define@environment@end`; latex.ltx:1324-1331), and `\renew@environment` sets `\<name>` to `\relax` before asking (:1320), so a refusal there leaves the environment undefined, as in LaTeX (1 Error at its `\begin`; pdflatex 2 `!`). A kernel refusal is unchanged (row NEWENVREFUSEDEND). `\renewenvironment{quote}` over the binding's environment is unchanged (the binding's `{quote}` stays, with or without the grant). A locked environment (`abstract`, `thebibliography`) is not put to a document's own macro at all, where LaTeX asks it.
- makecmds.sty's `\makecommand` over a defined command was the same silent loss (`\makecommand\foo[1]{NEW #1}` printed the old `\foo`); it takes the same cure, as do isov2.cls `\make@command` and glossaries-extra-bib2gls.sty:151.
- babel catalan's `\l.l` prints as `l`, a raised `.`, `l` in three `ltx:text` (no word is split); not changed here.
- AMSTEXPRIMEHAT: `h'^2` in an AMS-TeX document is an error in AMS-TeX (amstex.tex:300); ours stays silent by ruling (DG 2026-12-30: a deliberate leniency, no Error); files `a02`, `a08`, `p2c` of `PLAN_SINGLES2`.
- Horizon: one binding language for Perl, compiled Rust and rhai.
- Horizon: fully idiomatic Rust, the parity ties broken (DG's call).
- CT1b: a row of the 2026-11 list with no text beyond its id.
- CT1d: a row of the 2026-11 list with no text beyond its id.
- DATELEG left the `\@date` store / date macros undone (DATEMACRO); no detail was recorded.
- DATELEG left AUTHORNLABEL undone; no detail was recorded beyond the id.
- INVDAG S3 named an authblk ink residual (AUTHBLKINK); no detail was recorded.
- Idea, not scheduled (DG 2026-11-16): auto-enrich URL markup that links to a DOI (`doi:` text, `https://doi.org/…`) into the DOI link a binding's `\doi` would make; witness 2606.22730 (imsart over OmniBus, whose body `\renewcommand{\doi}` keeps the text unlinked, as pdflatex prints it).
- Not a defect: a preamble `\renewcommand{\caption}` under caption.sty is undone at `\begin{document}` in TeX and here (caption.sty:258-269), so only a redefinition in the body reaches a sub-float.
- As TeX: a curved xy arrow that bulges past its matrix lies outside the box in the PDF too; our `viewBox` with `overflow="visible"` draws it whole. Reopen only for a `table` float or another scrolling container, where it would be cut.
- As TeX: `\newenvironment{code}{\verbatim}{\endverbatim}` never ends in pdflatex (latex.ltx:15438 is delimited by `\end{verbatim}`; 3 errors); ours 1 Error and the rest read as code.
- siunitx version 2, not fixed on purpose (unrealistic input): `\si{a_\protect\mathrm{x}{y}}` has an empty subscript (`\lxs_script_protected:NNN` counts the arguments of the wrong name); `\si{m_\rtwo{a}{b}c}` gives subscript `ab` (version 2 `a`, then `bc`).
- Deferred as invalid input: a zref-clever copy with an empty date (`\ProvidesExplPackage{zref-clever}{}{0.5.1}{…}`) gives 3 `!` in pdflatex, ours 1 Error from `\@ifpackagelater` and keeps the names.
- Parked design: pdfTeX reads a multi-byte character as several undelimited arguments (octets); we have no faithful continuation token (empty breaks `\csname u8:#1#2#3\endcsname`, an `\lx@` token leaks into `\meaning`); bxjs is handled by OD 1497; reopen only with a non-bxjs witness.
- Residuals of closed rows, pointers only: R1's clusters and witnesses, equation layout (#334), cropping (#337).
- Rulings pending (2026-11): `\obeylines` `^^M`, `{framed}` items, biblatex anchors, R7 port-or-drop.
- An option written after a space or a line end (`\begin{align}⏎[left=\empheqlbrace]`) is formula text now, as pdflatex sets it (the literal `[left = {]a = b`, 0 errors); repro `empheq_overload_option_after_a_line_end_is_formula`.
- SETLISTCLEVETHM is not a regression: its repros are red on 0.8.0 too, inherited from Perl (KNOWN_PERL_ERRORS #1721).
- 2311.18431 still ends in `Fatal:Timeout:PushbackLimit` (the text-symbol batch); its 90 `\setlist` Errors are gone.
- The thmtools binding now also loads for `\usepackage{thm-autoref}` (or `thm-patch`, `thm-kv`, `thm-listof`) alone, which defines more than TeX does there (`\declaretheorem`); pdflatex errs on each of the four alone.
- An `{acronym}` entry's `definition` phrase is trimmed of outer spaces as a paragraph is (`\acro{K}{ long}`).
- PLAINATBEGIN leaves one Error on its `\input plainenc` papers, `undefined:\bbl@opt@layout` at `txtbabel.def:40`: pdftex of TL 2025 stops at the same token of the same line, so it is TeX's own and is not suppressed.
- `latexml_post/src/bundled_history.rs` is generated from the release tags alone (46 digests); regenerate it when `python3 -I tools/bundled_hashes.py --check --before X.Y.Z` fails, and run that check BEFORE `git tag` (`release-prepare.yml` runs it too): it fails when an earlier tag's file is neither listed nor the tree's own.
- CELLRELAX and TABLENOTECR are regressions of pull request 1542 (the cell group, KNOWN_PERL_ERRORS 1605); Perl has no cell group and no such Errors.
- `tablenotetext_cr_in_a_multicolumn` was 0 Errors before with the note's break lost (on 0.8.0 too); it now has the break.
- `array_cell_end_relax_ifnextchar_macro_under_a_prefix` was red on 0.8.0 too (5 Errors).
- `kernel-alignment/pcol_prefix_argument_takes_relax` (the `\relax` after a p column's `>{…}`, array.sty:108) stays RED: another token of the same template, not in this batch.
- Measured: one more `\relax` per array.sty cell is +0.10 % (2505.08199) and +0.12 % (2001.07709) instructions:u; on documents that are only tables (30,000 cells, synthetic) +0.70 % and +1.72 %, above the 0.5 % limit: row RELAXDIGESTCOST.
- `kao.sty` is on `AUTHOR_FILE_STAND_INS` although the binding only wraps the paper's file: the list is what keeps `\IfFileExists{kao.sty}` answered by the disk, and `every_binding_outside_tex_live_is_listed` requires one of its lists.
- A `figure` inside a `figure` under kao.sty loops as it did in the paper's year (the inner `\let` copies kao's own ltcmd `\caption`): derived from the source, not run; none of the twelve witnesses does it.
- A document's own `\let\oldcaption\caption` + `\RenewDocumentCommand{\caption}` under a KOMA class, without kao.sty, still loops, as pdflatex does (no binding is involved; a general change to `\let` of an ltcmd wrapper was rejected).
- marginfix's `\blockmargin`, `\unblockmargin`, `\marginphantom`, `\extendmargin`, `\mparshift` stay the package's own: they raise nothing and print nothing without pages.
- Three shrink-only ratchets run in `tools/lint.sh` (step 1c'', self-tests 1i): `lint_thread_locals.py`, `lint_class_tokens.sh`, `lint_prop_unwrap.py`; each header gives its rule and its blind spots.
- Their baselines (`tools/lint_*_baseline.txt`) are the worklists. On a failure delete the STALE line and fix or tag the NEW one; `--bless` only seeds a baseline or serves a merge read by hand.
- TLTAGS: 378 per-thread cells untagged in `tools/lint_thread_locals_baseline.txt` (343 `thread_local!`, 35 `thread_static!`/`thread_root!`); `--list` shows the 115 a reset-path function names.
- PREDICTEDCLOSEDRESET: `PREDICTED_CLOSED` (`definition/conditional.rs:291`) keeps a token from `note_predicted_closed` to the next if-frame; no reset between conversions names it.
- INTARRAYSDEAD: `INTARRAYS` and its helpers (`latexml_package/src/package/expl3_lua.rs:12`) are dead code: every definition that used them is commented out.
- DEMOTEFATALSUNSET: `set_demote_fatals` (`latexml_core/src/common/error.rs:145`) has no caller in any crate's `src`, `bin` or tests, so `DEMOTE_FATALS` is always false.
- PROPDIGESTEDPANIC: `prop_digested!` panics on a string property (`binding/def/macros.rs:297`); `lint_prop_unwrap.py` does not see it.
- GETARGUNWRAP: 13 `.get_arg(N).unwrap()` / `.expect(` sites; a fourth ratchet beside `tools/lint_prop_unwrap.py` would list them.
- CLASSTOKENTYPE: 56 hand-built class tokens in `tools/lint_class_tokens_baseline.txt` (62 lines, 6 false positives); `class_token` strips non-alphanumerics, so moving a site to it is not mechanical.
- The literal-string sizer (`binding/def/traits.rs:214`) measures its text as a box of the default font; Perl sizes the string with the whatsit's font (`Whatsit.pm:261-264`).
- `lint_class_tokens.sh` does not see: a helper whose name ends in an exempt word (`do_replace("ltx_x_", v)`), and an XSLT text node split from its `xsl:value-of` by a line break, or followed by `xsl:copy-of` / `xsl:apply-templates`.
- AASOBJECTCATALOG changes the text of every paper that uses `\objectname` or `\object` under an AAS class: the bare form printed "name (catalog )" before. No output is byte-identical by design; ar5iv HTML gains `data-catalog`.
- AASOBJECTCATALOG, inputs not guarded: `\object[TAB&1]{X}` in an emulateapj tabular cell is invalid input (pdflatex 3 `!`: that class leaves `&` an alignment tab; ours 0 Errors, one id); `\objectname[50% CX]{…}`: the `%` starts a comment in TeX and in ours alike (a row of `aastex_objectname_catalog_id_in_a_table_cell`).
- ACRODEFSHORTYEAR: the short form is expanded as the package's write expands it and re-read in braces, not written unexpanded: unexpanded, `\def\s{A}\acrodef{X}[\s]{…}\def\s{B}` would print B where pdflatex prints A (the `\shortform` row of `acronym_acrodef_short_form_with_a_case_change`).
- TOCCOPYREFERRER (KNOWN_PERL_ERRORS 1734, OD 1629): the label and glossary callers of `referrer_place` change no output today: their `referrers` are read only as "referenced at all" (`site_db.rs` `ambiguous`, `make_index.rs` `get_glossary_entries`), and a reference only in a toc copy still notes its owner.
- pdflatex does not cite a key that is only in a caption's short form when no list of figures is printed; we and Perl list it in the bibliography, now "Cited by" its figure.
- The ids of glossary keys without whitespace are unchanged, except beside another element of the same id, where the entry's `fragid` and links now follow its unique `xml:id`.
- 2012.07498 returns to `paper.tex` with the wrapper and the certain-input rules together: its two 70-byte wrappers lose, and the four absent inputs of `sections/method.tex` stand inside a macro's argument.
- The certain-input count is lax on purpose: `{\small \input{tab}}` is not counted as missing though TeX reads it, so such a candidate stays, as in 0.8.0 (row MAINFILELAXINPUT). Neither count goes below 0, so an `\input` after a stray `}` or a `\fi` the scan met at top level (`\verb|\fi|`) is certain again.
- The file's `\end{document}` is one outside every brace, not printed by `\string`, `\verb` or `\lstinline`, nor inside a `verbatim` or `lstlisting`; where the brace count has drifted upward none is found, and the file is judged as before this batch.
- A binding a user supplies at run time (`.rhai`) is not asked by the chooser; only the compiled tables are.
- LOADCLASSCOMPUTED is a regression of pull request 1553 (OD 1571); 0.8.0 has no such Error.
- Reach, TeX Live 2025 `tex/latex` (655 classes): 23 classes now have a base class followed through a macro (emulateapj: revtex4-1 and revtex4; tufte-handout: article; tufte-book: book; nlctdoc: six; proposal and reporting: report and article); about 84 have a base class not known, by their own `\LoadClass` or that of a base they load (ctexbook, standalone, minimart, scrletter).
- Under emulateapj the names of revtex4-1 and revtex4 stop being LaTeXML's alone, as under a literal `\documentclass{revtex4-1}` (`kit/class_names.py emulateapj`: names pdflatex defines that `\@ifundefined` called undefined 377 -> 1; names of ours pdflatex lacks that yield to the document 1,465 -> 684): `\renewenvironment{quote}` keeps our `quote` element there too, and a `.bbl`'s `\providecommand\doibase` under a paper's emulateapj derivative keeps the binding's resolver (2411.07509).
- A `\LoadClass` only named is no load (`Structure::only_named`): the argument of `\string`, `\meaning` or `\show`, the name a `\newcommand`-like definer defines, the text of a message command or of `\DoNotIndex` (combine.cls:214, scrfontsizes.sty:96, koma-script-source-doc.cls), and a literal `\iffalse`'s branch that its own `\else` or `\fi` ends.
- An alternative base class holds its names too: with `\def\lxb{article}\DeclareOption{book}{\def\lxb{book}}` … `\LoadClass{\lxb}` and no option given, book's names are not LaTeXML's alone ("may read"), so a document's `\newcommand{\bibname}` is refused there (pdflatex takes it); the same for a value redefined before the load.
- Not seen by the scan: a base class named by `\csname`, by an argument or by an `\expandafter` chain, a value set by a setter that is no `\def`-like definer (`\tl_set:Nn`, `\define@cmdkey`), by a document or by a file not read: each is "not known". An `\input` by a macro is not followed; a package by a macro only where its load is recorded.
- The study's 129 pdflatex errors under tufte-handout did not reproduce: `mdwlist_compact_description_under_tufte_handout` is 0 `!` in TeX Live 2025.
- `\input file` without braces at a row head is headed by LaTeX's `\@ifnextchar\bgroup`, so a file that opens with `\hline` is now `Error:unexpected:\noalign`, as in pdflatex (Misplaced `\noalign`) and as `\input{file}` already was.
- LETPEEK: the alignment's cell-head look-ahead stops, unexpanded, at every expandable definition that peeks by `\futurelet` (`gullet::read_x_token_cell_head`; tex.web §785, latex.ltx:1756-1761); bindings TeX heads by `\noalign` peek with `\lx@noalign@ifnextchar` (booktabs `\cmidrule`, tabularray table commands, blkarray `\BAnoalign`), which lets nothing while the alignment has no cell open (TeX's `\noalign` group discards the let).
- Of the 50 regressed papers of the two groups it clears the 11 CELLHEADPEEK ones and none of the 39 STALELET ones (row STALELET stays open, with its cure).
- Dead end: applying the row-head exception to the `\@ifnextchar` closures too (a `\noalign{\@ifnextchar x…}` body then tested a stale `\@let@token`; TeX lets there).
- First bad merge: pull request 1611 (the title-page reading's wrapper and `\lx@title@block` made the name defined where 0.8.0's replay relaxed it). `title_block_newcommand_at_class_level` was lost on 0.8.0 too.
- Under a class whose base defines `\@maketitle` (article without its title page, amsart, memoir, scrreprt, elsarticle) pdflatex errs "already defined" and prints the base's page; ours refuses with Perl's Info and counts the class's stored words by `Warning:frontmatter:unclaimed_store`, as before (0.8.0 printed the class's page there).
- CYCLEMOUTHPOS (FINITEREPEAT): long equal runs of undefined names are stopped too, now that the stub is one box: from 2,500 turns of a sentence in one long paragraph (3,000 with `\hbox{a}` in it, before UNDEFSTUBID too), 14,000 `\item`s (20,000), 30,000 one-name paragraphs (40,000) and 3,700 paragraphs of 26 names. 0.8.0 is clean on the first and the last (its windows ended at 10 boxes, ours at 32). pdflatex stops at 100 errors only within one paragraph: it finishes the other three. No paper seen. The row's rule must still stop `\loop\input{row}\iftrue\repeat`, whose Mouth is a new one at each turn.
- CYCLEFATALTEXT: the words before a loop in the body are lost with the cycle Fatal (`cycle_guard_undefined_names_in_the_body`: 39 bytes of XML without "Text."), on 0.8.0 too; cause not looked for (SALVAGEFLOOR, v0.8.2).
- CYCLESTOMACHDRAIN (LONG_TAIL): 20,000 identical `\item`s held in a macro argument (`\wrap{…}`) stop as a loop too; passing the pushback length to `CycleGuard::push` is unsafe as written (`w` is in boxes, the pushback in tokens): it needs the lowest length per window.
- UNDEFSTUBID: an endless loop whose turns each digest one equal box (`\def\x{\undefinedA\x}\x`, `{\undefinedA}`, `\mbox{\undefinedA}`) is a uniform run, which the box guard exempts: it ends at the box, memory or time limit, on 0.8.0 too and with `\hbox{a}` for the undefined name.
- ITEMIDCOUNTER: an enumitem itemize with `resume=` inside a floatrow box: its item ids, and the "5th item" of a reference's hover title, skip the numbers floatrow's measuring pass stepped (i5, i6 for 0.8.0's i3, i4). Ids stay unique, the page prints the same. No other id gets worse.
- A generic engine rule is tested in a context grid before its review (DG 2026-12-31): MASTER_PLAN §4, step 6.
- As TeX, recorded without work: under revtex4-1 multibbl's two-argument `\bibliography` and `\nocite` meet the class's one-argument calls (pdflatex errs, ours ends clean); after `thm-kv` or `thm-patch` alone a document's own `\listoftheorems` or `\declaretheorem` is ignored without an Error (pdflatex errs on each sub-package alone).
- NICEMATRIXBRACKETROW, not covered: in a `{NiceTabular}` cell the `\\` of a `\parbox`, a `minipage` (`\lx@newline`) and a `\shortstack` (`\@shortstack@cr`) still skips the space, so `\\ [q] tail` loses its brackets: "q tail"; pdflatex prints "[q] tail" in all three. Not worse than before; no paper seen. A `\tabularnewline` followed by a new line and `[y]` errs in pdflatex (9 `!`), so the shape has no oracle.
- COLORTABROWS, approximations: `\AC{c}` colours the text of its own cell, where PSTricks' colour runs on through the next cells to `\EAC`; `\NAC{c}` colours the horizontal rules, not the text between; `\LColors` colours its column whether or not `!{\LC}` stands before it (the manual asks for one before every column); the lengths of `\LCz` do nothing. `\multicolumn` takes the colour of its first column, where TeX lays one rule under each.
- COLORTABROWS: `\input colortab` without pstricks.sty errs on TeX Live 2025 in pdflatex (21 `!`, `\ifpst@useCalc`).
- FCOLORBOXSIZER: `\colorbox` still measures its text alone (32.78pt where TeX has 38.78): the page prints it without its `\fboxsep` too, so a measure with the padding alone makes a label's place in a picture 6pt wider than its colour, the text at the left (`batchpiclabels::picture_decorated_label_is_one_foreign_object`). Both belong in one change; RED `boxes-groups/colour_boxes_measure_their_frame_red`. Row VWLD keeps `\colorbox` only.
- BOXEDSIZER: amsmath's `\boxed{x}` measures 5.72pt where pdflatex has 12.52pt (the frame and `\fboxsep` are not counted), and realboxes' `\Fbox{abc}` is 22.94pt high for 10.34pt; no paper seen.
- A table cell of no size is empty when no text, image, frame, line or sized box is found in it (`holds_ink`, `alignment/normalize.rs`). Perl's content predicate `isSkippable` in its place keeps 543 more blank rows on 120 census papers: dead end.
- Checked over about 1,700 small files (what a cell can hold, by column form, by place of the row, by environment), against pdflatex and the base: no cell worse.
- llncs `\url`, `\URL`, `\faicon` and `\attachfile` alone in a `@{}l@{}` row were kept already (probed).
- BEGINDOCLETTOKEN: `\begin{document}` re-lets `\@let@token` only through some packages' begin-document code.
- Dead end: letting the peeked token in the `\@star@or@long` closure sees the command being defined (`\let\amp=& \renewcommand\amp{\&}`: 8 Errors); row `kernel-alignment/definer_star_read_lets_nothing_over_the_command_CONTROL`.
- RAWCLASSTITLE has a further witness, 1905.02956: AEA.cls's page is now printed, with its "Your abstract here, please.", as with `\def\@maketitle` before.
- A class that `\newcommand`s `\@maketitle` before its `\LoadClass{article}` keeps its own page (article.cls:236 replaces it), as with `\def` before. No paper seen.
- TITLEPAGEDEPOSITNOTRUN: also a raw class whose `\maketitle` does not run its `\@maketitle`; its words are printed, with `\def` before and now with `\newcommand`.
- TITLEPAGEIFUNDEFINED: also in a class no binding serves: `\@ifundefined{@maketitle}{\newcommand…}{}` loses the class's line, as before.
- A `\marginpar` on a `tabbing` line is invalid (pdflatex "Not in outer par mode", 7 errors); ours sets the note, 0 Errors.
- `\thanks`, a deluxetable's note and a longtable's caption restore `\\` alone, not the accents.
- `\def\r*{\def\w#1{(#1)}}` in a body: pdflatex 2 errors, the `#1` kept; ours silent, the `#1` lost. Under amsmath a `##1` in an `\@ifstar`'s starred branch meets it now.
- A heading in a title without a `\titleformat` (`\section{A \subsection{B}}`) under titlesec is no "Nested titles" Error: the title is LaTeXML's own there. Its `ltx:toctitle` still begins the heading, formatted or not.
- Under the ar5iv preload `\urlstyle` is defined (OD 588), so spbasic's `\doi` takes url.sty's branch in svmult too.
- SNJNLTABLEFOOTNOTETEXT: in sn-jnl's tables a number keeps its counter value, `\footnotetext[2]` under `\fnsymbol` "†" as its `\footnotemark[2]`, where the class prints "2": printed as given, the text no longer finds its mark (0 of 164 census papers have the shape). A bare `\footnotemark` answered by `\footnotetext{…}` in such a table is a mark and an unmarked note, as printed (0 of 164).
- IOPARTFOOTNOTEOPT: `\footnote[*]{…}`, no number, prints as given and leaves the counter (pdflatex 1 `!`; OD 851).
- iopart: a `\footnote[3]` in `\author` sets the body's footnote count in TeX; ours is a contact and steps nothing.
- epsf: a plain `\epsfbox` leaves no corners for a later `\epsfllx` or `\epsfsetgraph` (epsf.tex sets them; 4 Errors, 6 before). `\epsfsetsize`, `\epsfstatus`, `\epsfspecial` and `\epsfgrab` are undefined; `\epsfysize` is not yet the scaled height between `\epsfgetbb` and `\epsfsetgraph` (epsf.tex:374, :512-585). No paper seen.
- An EPS written by `{filecontents*}` is on no disk here, so `\epsfgetbb`, `\epsfbox` and the post-processor miss it. No paper seen.
- SINGLES10: an `mn.cls` that only does `\LoadClass{mn2e}` keeps the symbols after the first section (pdflatex numbers): its text holds no `\fixfootnotes`, and the mn2e binding is not loaded for it. No such copy seen; arabic throughout before.
- KRN28: `$$ x \tag*%$*$` + newline + `$$` (math-ph0510013's shape) follows the rule's path (8 → 2 Errors, pdflatex 2); no repro of its own. `\[` under amsmath is `{equation*}` and under fleqn.clo an `\hbox{$…$}`: both keep "Ignoring".
- KRN28, the `\par` rule's edges, not reached (0 Errors, the display whole, as before; pdflatex errs on each): a blank line in a group (`$$ {a ⏎⏎ b} $$`), in an array row, an `\mbox` or a `\frac` argument (control row `display_par_nested_in_a_display_kept`), in `{equation}`, `align` or amsmath's `\[`, in a pictex picture in `$$` (1212.6151), in `{displaymath}` (pdflatex 3) and inside `\left(…\right)` (pdflatex 6). `$$ a = b \par c = d $$` reads as the blank line does (4 Errors, pdflatex 4). In a list (`\begin{center} $$ a = b ⏎⏎ c \end{center}`) ours gives the 2 Errors of the pair where pdflatex gives 4: latex.ltx's list `\par` is a macro whose `{\@@par}` group the inserted `$` meets; content is the same (repro `…_in_a_list`).
- KRN28 round 2: `$$\begin{equation} a = b \end{equation}$$` (pdflatex 8, 6 with amsmath) goes 1 → 4 Errors: the opener ends the empty display, the equation stands on its own, and the author's `$$` after it opens a display to the paragraph's end, "Next words." in math, as on pdflatex's page. The same with `{align}`, `{eqnarray}`, `{gather}` is unchanged; a `\begin{align}` after a stray `$$` stays in that display with the words after it, as TeX's. `\begin{center}$$a\end{center}$$ words` (and `{itemize}`) goes 1 → 4 for the same reason (pdflatex 5). `\end{abstract}` over a stray `$$` keeps its own Warning ("closing them") for the second pair: 2 Errors, 1 Warning, the abstract whole.
- KRN28: the `\end{X}` of a display environment ends whatever display is open by its own `$$`, so nothing is inserted before it (`$$a+b\]` under amsmath: 1 Error, as before; pdflatex 2). Guard `display_ended_by_a_display_environment_end`.
- KRN28: `bibtex.rs` pairs the `$` of a bibliography value by count, as the digester read them there, so the new end of a display does not apply in a `{bib@entry}` (`BIB_ENTRY`): with it a biber title `$$$\backslash$Lambda $$ Lattices` left its last `$` open and the entry lost its year. Teaching the scanner the rule failed two reviews (a formula in a box or an `{array}` of the display, a braced `$K$`, a digit): dead end. Guard `06_cluster_bibliography::displays_in_a_biber_bbl_leave_the_entry_whole`.
- OVERLAYBASE: first bad merge pull request 1491 (OD 1560), whose first test was "it loads the bound file".
- The two other elsart overlays counted worse than 0.8.0 are not: 1109.1007 (elsart4.cls) has 2,152 words against 92 and 0 Errors, 0909.3592 (elsart3.cls) differs by one word.
- "A year of it" is no verdict on a file that loads its base: `elsart41.cls` (44 papers) is a class of its own by its names, 4 of 37.
- A file that defines nothing is judged by the shipped files it loads, the base itself left out: `\LoadClass{elsart} \input{elsovl.sty}` with the restated commands in `elsovl.sty` is a copy (3 Errors before, 0 now).
- Matrix (6 ways to load x 5 bases x shipped or not x 5 additions x 4 declarations, and 18 cells of iccv.sty; 1,218 cells, pdflatex 0 `!` in all): cells with Errors 72 before, none now; bases TeX Live has: XML identical.
- COPYLISTLABELS has one more witness: cond-mat0702510 (`elsart5.cls:742` numbers (i), (ii); ours 1., 2., its text cites "Option iii)").
- An overlay over `IEEEconf` is judged by its names although TeX Live has `IEEEconf.cls`: the binding is `ieeeconf.cls` and `tree_file` asks for that spelling (read, not run). A one-line wrapper over an author-modified `elsart.cls` leaves that file's own commands undefined, before and after.
- The wrapper test is `latex_bootstrap.pool_loaded` (set as the LaTeX pool is entered), not `LaTeX.pool_loaded`, set after the pool's body has run: that one would take the wrapper from the pool's own 96 robust definitions.
- `\let\footnote\thanks` inside `\@maketitle` was never affected: `\thanks` is robust there and the lock on `\footnote` refuses the `\let` (OD 568), so the note is LaTeX's footnote; in the replay `\thanks` was `\@gobble`, whose `\let` it takes.
- Dead end: a note entry (`\lx@add@pubnote`) for the copies too: BLOCKTHANKSTWICE's three defects with it, and the notes of the names in 1712.07561 left the names.
- A class that defines a `\thanks` of its own in its `\maketitle` and then copies it loses the note, as before. No paper seen.
- AmSTeX: `Text\footnote{\roster\item one}` with no `\endroster` is 1 Error ("note" closed over an open "enumerate"), content kept; pdftex 0, 0.8.0 0, before LISTEND 1. The end of the footnote's argument does not end the roster; braces of its own around it do (0 Errors). Cause not traced. No paper seen.
- A list left open inside a box, a cell, a theorem, an abstract, a footnote or an outer item that itself ends keeps a heading printed after it in that same box, and the bibliography there is 2 Errors: kernel `{itemize}` and a class's `\list` alike, as before LISTEND. pdflatex 0. No paper seen (synthetic matrix).
- `{\itemize \item a}`: the group ends the list, so a heading inside the group stays in its item, as for a list with an end.
- UNICHARPROTECT: siunitx's own test of `\ohm` (siunitx.sty:8129) now answers as in pdflatex: `\mathrm{\Omega}` (2408.02293).
- UNICHARPROTECT dead end: the flag alone leaves every declared character's case unchanged (2102.07551's title).
- t1enc.dfu's `ł` is a catcode-12 character under `[T1]{fontenc}`: `\ifcat`, `\meaning`, a redefined `\l` differ; text right.
- `\MakeTitlecase{(hello)}` stays small: any character counts as the first letter; l3text skips a non-letter (expl3-code.tex:36852).
- `\MakeLowercase{ΛΟΓΟΣ}` ends in `σ`, pdflatex `ς` (expl3-code.tex:36812-36840); our raw `\text_lowercase:n` has the rule.
- mfirstuc's `\xmakefirstuc` and biblatex's `\MakeCapital` leave a Cyrillic first letter small; `\MakeSentenceCase` is undefined.
- `\Cref`'s derived capital name is all capitals for a Cyrillic name (`ФОРМУЛА`); pdflatex itself never ends there.
- etoolbox's `\patchcmd` fails on a macro holding a declared character (`\def\o{aяb}\patchcmd{\o}{b}{c}`); pdflatex patches it.
- `\newunicodechar{ŏ}{\u{o}}` (the package's Unicode-engine branch) keeps its case in `\MakeUppercase`, as before; pdflatex `Ŏ`.
- With a Greek babel under T1, `\MakeUppercase{the α decay}` drops the `α` without an Error; pdflatex drops it with "Command \textAlpha unavailable in encoding T1".
- BOX395, more text kept with no error where pdflatex has 2 or more: a kernel or amsart heading or caption ending in `\textcolor{black}` or `\textbf` (no hyperref), and a `\listoffigures` that reads such a copy.
- SUBCAPLIST395: its Errors are gone (guard `captions-floats/a_caption_with_no_list_entry`); the `<toccaption>` TeX never writes stays, for `list=no` and `\caption[]` too.
- TeX errs, ours silent as before (synthetic): a last macro inside another command's argument (`\caption{One \textbf{a \mm}}`); a run-in `\paragraph{Using \mm}`; a last macro that is or holds a `\def`; an author's own `\addcontentsline{toc}{section}{… \mm}`; a loop on `\advance`, endless in the write; `\section[One \MakeUppercase]`.
- `\RenewCommandCopy\subsection\S` and `\LetLtxMacro\subsection\S` still open false headings (0.8.0 and pdflatex print the sign): both define, and the lock refuses it. No paper known.
- After `\let\subsection\S`, a redefinition without a parameter that reaches no `\@startsection` still puts the heading back, a false one (0.8.0 right): `\renewcommand\subsection{\S~}`, `\DeclareRobustCommand\subsection{Sub.~}`, a package's `\let\old\paragraph \renewcommand\paragraph{\old\,}`. Fix: the lock takes it when the name is already given away. No paper known.
- `\DeclareRobustCommand\S{…}` by the document or a raw package, then `\let\paragraph\S`: a false heading, 0.8.0 too (the target is not LaTeXML's own). No paper known.
- `\let` of `\LaTeX`, `\footnote`, `\title` or `\maketitle` to `\S`, `\P` or `\textbf` is refused (0.8.0 took it). No paper known; the refusal keeps 1712.07561's `\let\footnote\thanks` notes.
- 2303.03297, 2308.12238: the paper's own error (`@` not a letter in `\tikzdeclarecoordinatesystem`; pdflatex 2025 stops too).
- SUBITALIC, another witness 1604.06411: `V_{n}` 13.50pt against TeX's 11.28, `T_{n}` 12.68 / 11.29, `P_{n}` 13.25 / 11.86.
- `convert` has a 60 s wall-clock limit: under a loaded host two PDF figures of 2307.00538 timed out (0 Errors when run again).
- A `\phantomcaption` of the figure's own type before its `\caption` (Figure 1, then 2 in the PDF): the label of the first prints 2, two main captions in one float (KNOWN_PERL_ERRORS #396).
- `\subref` prints "(1a)" for "(a)" in the drawings of 1701.04375 and 2002.00813: repro `captions-floats/subref_prints_the_letter`.
- floatrow's `{subfloatrow}` without subcaption: `\ref` to a panel prints the main counter (3 where the PDF has 1 and 2), as in 0.8.0.
- STALELETCOMMANDS covers a macro inside the command's argument too (`\section{\BM[x]}`, `\footnote`, `\parbox`, `\emph`): the argument's group ends the macro's let, and the command's own is missing.
- A macro body stored by one `\expandafter` step and run later peeks nothing here, as before; pdflatex peeks when it runs.
- What the peek saw is left as `\relax` where it is a column end (`&`, `\cr`, `\crcr`, `\span`): left as it is, it ends the cell where LaTeX's own next peek is one ours lacks (hyperref's `\subequations`; 2312.10816). So `align` or `split` directly in an environment that opened on a tab stays silent where pdflatex errs, as before.
- A conditional the peek saw is left as `\relax` too, for the same reason (`\x\fi`; tex.web §494). Guard: row `kernel-alignment/optional_argument_macro_before_a_conditional_CONTROL`.
- Dead end: letting before a macro's arguments once: twoopt's second `[` is peeked for too (twoopt.sty:92-98).
- LOADFILES: first bad merge pull request 1553 (OD 1571).
- The headings of `[english,frenchb]` are French, as on 0.8.0 and as `french_ldf.rs` says on purpose. TeX Live 2025 prints English ones: its `frenchb.ldf` (babel-french 3.7a, May 2025) no longer reads french.ldf. The papers' own PDFs are French: "Références" in 1107.1992, 1209.5664 and 1505.06324, "Résumé" in 0705.2938.
- If TeX Live drops `frenchb.ldf` (it warns that it may), no file defines `\l@frenchb` and the Error of a class's `[frenchb]` is back, as pdflatex will then have one.
- PATCHCMDCATCODE: the rescan is now `mouth::reread_at_letter`. More bodies of the row: active `|`, `:`; `^^M` active or other.
- xpatch: `\xpatchcmd` on the document's own `\DeclareRobustCommand` macro takes the failure branch; TeX patches `\cs␣`.
- `D{.}{,}{2}`: the cell 1.2 prints "1,2" and its number has `meaning="12"` (0.8.0 the same).
- Text of the document still read by `tokenize_internal`: tabularray_sty.rs, graphicx_sty.rs, standalone_sty.rs, enumitem_sty.rs, pgfmath_code_tex.rs, options (content.rs), `.aux` text (sect11.rs).
- The same through `raw_tex`: shipped lines in mn2e_cls.rs, icml_support_sty.rs. Wrong only for a literal `\@ifundefined` of a name only LaTeXML has.
- COLORTBLROWS: with colortbl alone, `\rowcolor{red!50}` and now `\rowcolors{1}{red!50}{}` paint xcolor's mix without an Error, where LaTeX says "Undefined color `red!50'": `lookup_color_obj` (`color_sty.rs`) reads the `!` for every package.
- XCOLORTABLE: `\rowcolors` now ends with `\ignorespaces` (colortbl.sty:260); what remains is that the command exists without the option `table`.
- LOOPEQ: `\begin{X}` running the document's `\X` (OD 1589) is ours only for pairs: a display `{X}` whose `\endX` states TeX's own end and never reaches an end of ours keeps our `\begin{X}` (`own_environment::tex_ends_our_display`). `{displaymath}` without amsmath is `\[`, which `$$` ends, so its additions are kept.
- titlesec's after-code starts a line of its own under the title in `hang`, `display`, `block` and `frame` (`\@@par\nobreak#5\@@par`); ours sets it in the title's line, against its last word (`[Z]`: "Intro wordsZ"), as 0.8.0.
- LSTCOMMAND: in listings.sty `\end<name>` of a renewed listing environment is redefined in its group (:2218), so the end code of `\renewenvironment{lstlisting}{\orig}{\endorig WORDS}` never runs, in TeX or here.
- STACKMARKROW: `\shortstack{A$^1$ \quad B$^2$ \\ C$^1$ \\ $^1$Univ X \quad $^2$Univ Y}` gives C both affiliations, and B in `A$^1$, B$^2$ \\ $^1$Univ X` shows `mark="2,1"`; 0.8.0 alike.
- STACKCELL: `\begin{tabular}{cc}\shortstack{A \\ Univ X} & \shortstack{B \\ Univ Y}\end{tabular}` in `\author` is one creator "A B" with both affiliations, 1 Warning; 0.8.0 alike.
- CLASSCOPY: 35,942 census papers ship 1,858 class files with no binding by name or declaration (581 more by one or the other); the headers of 41 name a class we bind, and 18 of them (4 jasatex.cls) are now read as that class. Counted against the raw reading over the 32 JASA papers and bioeng.cls's: as many "II.A" references (347); citations superscript (948 of 1,010; 58 are `\onlinecite`'s, on-line in the PDF too, and 4 endnotes, footnotes now); 88 affiliations and 42 e-mail addresses for 0 and 1; 0 Errors for 34. No placeholder copyright or code in 6 amsart copies. Header options (`classes.dtx (with options: `article')`) are no candidate: of 36 such files that share half their lines with article, report or book, 35 set a title page of their own.
- No line test where TeX Live lacks the named class (elsart, jfm, siamltex, lipics): its names decide (OD 1560), and an edit inside its `\@maketitle` goes unseen (matrix: 4 cells lose the class's own line).
- The words "Acknowledgments" and "List of Figures" that leave the jasatex pages are the heading of `<acknowledgements name=…>` and an empty list the class prints under `preprint`, which the PDF does not show.
- AUTHORLOOP: a name past the fourth level of a macro that calls itself (`UNFOLD_LEVELS`) is written as its text, one Warning each; its markup is lost.
- An IEEEtran `\thanks` whose text is a conditional stands on a creator without a name, not among the notes of the title (both builds, any spelling of the test). No paper seen.
- PATCHCMDCATCODE: `\ifpatchable`, `\pretocmd` and `\apptocmd` now say yes, as TeX, for a `^^M` or `^^J` whose category is the same at the definition and at the patch but not the usual one; the native `\patchcmd` still refuses it (it reads under the style-file table: now `mouth::rescan_at_letter`). A loop "patch while patchable" over such a body (a `^^J` of category 11, say) no longer ends: Fatal at the time limit, no page, where both said no before and pdflatex ends. No paper known; the cure is one category table for both.
- PATCHCMDOPTIONAL: holds for a body with a `^^J` too, which failed before by chance (11 of 2,387 matrix cells).
- IFPATCHABLEPERCENT: a body with a character 13 of category 5 would run into the same Fatal; `Mouth::pseudo_file` ends the line there and keeps the rest, so the answer is no, as TeX's.
- After AMSLABELRULE, ENVMATHSTUB keeps `{System}`, `{Equation}` and `{MultiLine}` (amsmath's `\equation`, so they empty the waiting label at both ends: `{System*}` `??` / 52), EMPHEQLEFTLABEL all of its row, CENTERINGSPLIT too (2104.08258, 2412.15658 unchanged).
- AMSLABELCURRENT has the cases that need a real `\df@label`: a document emptying it between two displays (1 Error, TeX 0), a patched `\math@cr@@@align` (2512.14374, 2609.40113), and `\label@in@display` redefined (2312.16377, 2503.18999).
- `\slabel` in `{multline}` prints 51 in TeX, 52 in ours; in a `\tag` row of `{align}` the next label is stepped (51 / 52). No paper seen.
- LSTINLINEEOLCOLLECTED: a line end is a space for `\lstinline` where TeX has read the text as an argument (amsmath, tabularx, tabulary, tabu, xltabular; `\mbox`, whose argument ours digests from the file; `{empheq}` and ltablex since LSTREST), and listings' Error where it reads the file (a paragraph, `\hbox`, `tabular`, `equation`, `aligned`). `listings_sty.rs` `lst_body_is_collected`. Left: EMPHEQOVERLOADEOL; a `%` in a listing in such a body is a comment to TeX (`\begin{align*}a &= \lstinline{b % c⏎d}\end{align*}`), code to ours; a file read by `\input` inside such a body prints its listing whole where TeX errs. No paper seen.
- `{lstinline}`: the first character after `\begin{lstinline}` is the delimiter, as in TeX: code typed on lines of its own gives an Error, or loses characters without a message (`qa qb qc` prints "ab qc"). No use in the 2,252 listings papers of the census.
- Keys listings pads (listings.sty:377-379, :386): `escapeinside` is the only one ours reads; `keywordcommentsemicolon`, `frameshape`, `basewidth` and `spread` are stored with no reader.
- `\loop\begingroup\iftrue\repeat` ends in `Fatal:Timeout:GroupLimit` with the text before it, where the cycle guard's `Fatal:Timeout:Recursion` kept nothing (read whole; streamed, it kept the text too); `\def\y{\begingroup a\par\y}` likewise, for the box guard's `Fatal:Stomach:Recursion`, with its 10,000 paragraphs.
- BRACEDEPTH200 (LONG_TAIL) stays: 250 nested `{` are still `Fatal:Stomach:Recursion` at `MAXSTACK`. So does OOMSELFCALL: its loop opens no groups.
- `boxes-groups/group_loop_of_ieeetran_latexdescription` pins the Fatal of a loop that is ours: SELFCALLENV turns its rows into a clean list.
- PROCESSOPTIONSXNAME: in a `\DeclareOptionX` key's code `\CurrentOption` is empty (0.8.0: `unknownkeyserror`); pdflatex has the key's name (xkeyval.sty:110-116). No paper seen.
- KEYOPTIONKEPT: after `[labelsep=period]{caption}`, `{subcaption}`, `{todonotes}` the macro holds the option until the next load; pdflatex has it empty. `ProcessKeyOptions!` follows the kernel's rule.
- CLASSOPTIONTWICE: `\ProcessOptions*` in a class runs each of its options twice (Perl too); latex.ltx:18573-18586 leaves the class list out when a class is read. No paper seen.
- CVPRCAPTIONGUESS: `cvpr_sty.rs` asks for caption and subcaption whether or not the paper's cvpr.sty does, so after `[caption=false]{subfig}` captions are caption's "Fig. 1:" (0.8.0 the same). No paper seen.
- BINDGAPS: tufte's `{@tufte@float}` stores the caption and prints it at the float's end, so a float a document builds on it keeps the class's `\@tufte@caption`. Our `\caption[short][offset]` (`\lx@tufte@set@caption`) is LaTeXML's own, for the floats our kernel begins (`{figure}`, `{table}`, margin, float.sty's and algorithm's): a float opened by `\@float` or `\@dblfloat`, and the floats in it, keep the `\caption` in force, which LaTeX's `\@float` does not touch (latex.ltx:17413-17421). The float's own frame says which began it (`opened_by_latex_float`); nothing global is set. Settled dead ends, each losing a caption in silence: to know the class's float by the name `\@tufte@orig@float`, which can be set again by a paper, or by the meaning of `\caption`, which a paper can replace or patch (the default offset).
- PSAXESRAW: under a paper's own pst-plot.tex of 1997 to v1.04 the axes themselves are PostScript too, so no line is drawn: math0107056, math0201306, quant-ph0203105, math0402430, 0804.3199.
- TeX Live's pst-plot97.tex errs in LaTeX with `axesstyle=frame` under today's pstricks; the papers' 1997 copies do not.
- FLOATWALKFOLD: a `\scalebox` image that folds makes its paragraph be read again: 800 in one `\mbox` cost 7.0 G instructions (11.0 G before; 0.8.0: 1.6 G). No paper seen.
- FLOATMBOXLINE: `\mbox{\I{.13}\\ Word}` in a float states 0.13 beside a word: our line ends at the `\\`, TeX's `\hbox` is one line (tex.web §649). Synthetic.
- An image that opens a line of words stands before the `ltx:p` and states a share (`FIGURE_MODEL.md` §7, FRACTION-INLINE): 84 cells of FLOATWALK's matrix, as before.
- XTABCAPTION: xtab is read raw, so its caption is a paragraph and the list of tables shows the section; no paper seen. Repro `captions-floats/xtab_caption_is_a_caption_red`; cure: supertabular's binding.
- QEDEMPHEQ: in `{empheq}{align}` a `\qedhere` row keeps its number and every later equation is one too high (`amsthm_sty.rs` reads `\@currenvir`, "empheq" there). None of the 10 papers that have both nests them.
- CREFCASE, a question for DG: `\cref` prints "Theorem 1" where cleveref prints "theorem 1" for a `\newtheorem` name (cleveref.sty:2986-3009); OD #131 states ours. 2101.03845.
- EQNOLABEL, a question for DG: `$$…\eqno(7)\label{h}$$` and `\ref{h}`: ours "(7)", TeX the section's number (`\eqno` sets no label). hep-th0012173 and hep-th9804008 write such labels, and refer to none.
- AUTHORCELL: a `\multicolumn` cell of an author line is known by the `\omit` the reading executed at the row's start, so a `\let` copy or a paper's macro counts. Where TeX refuses it (after text, in a group, a macro with an optional argument, two columns) the Error stays. Wherever nothing printed stands before it, in any class, it is read without one, as in 0.8.0: a font switch, a definition, a space, `\vspace`, a robust macro, a class whose author line is no table.
- Notes of a display: LaTeXML floats a note out of the formula to its equation (OXIDIZED_DESIGN_DIVERGENCES 272), so a group can hold one beside its rows; the page prints it by the row before it, else by the group's first (`f:note-row`).
- A first `key()` in a stylesheet builds every key of the sheet. Any note on a page already does (`LaTeXML-meta-xhtml.xsl:106`: +2.6 % instructions on a page of 3,000 displays, before the batch too), so `f:row-notes` spares only the pages without one. Without a key the cost is the same, and quadratic in the notes.
- `\ifx` of a `\long` macro and its short twin says "equal" (TeX no, tex.web §507): `Expandable::equals` leaves the flag out, as Perl's Expandable.pm:116-120. No paper seen.
- A `\newcommand` call without its `}` in an `\input` file now drops its text to the end of that file, as pdflatex does (tex.web §338-339); until KERNGAPS the text from the next blank line on was kept.
- `\providecommand{\zed\zap}{two}` with `\zed` defined prints "two": LaTeX drops the whole argument (latex.ltx:1343-1349), we do so only for a first character without a backslash, as what is "defined" of a command here has a binding's guesses in it. 0.8.0 alike. No paper seen.
- A parsed `S` cell (`parse-numbers = true`, the default) is still read by expansion, as siunitx does: an unbraced `\makecell`, `\thead` or star macro in it fails in pdflatex too.
- A cleveref format of the document's is raised for a label only from the nearest numbered node up: an `equation*` in an item is the item's for LaTeX too. Looking at the label's own node alone would lose that Error (`cleveref_item_format_printed_errs_CONTROL`).
