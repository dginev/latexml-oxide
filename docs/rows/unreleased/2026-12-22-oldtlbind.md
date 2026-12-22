## Closes

  - OLDTLSUITE's binding part: DOCUMENTMETADATA, ARRAYSOCKET, INFWARERR (KNOWN_PERL_ERRORS #1550), UNDERSCORE (#249), POLYGLOSSIA's
    fontspec half, BEAMERCOMPAT, CURVE2E, CODEHIGH, AUXHOOK, IFBLANK, FVEXTRA, ETOC, GLSADDX. Guard repros in
    `package-bindings/`: `documentmetadata_on_older_kernels`, `array_preamble_builder_on_older_kernels`,
    `pdftexcmds_loads_infwarerr_and_ltxcmds`, `underscore_in_an_input_file_name`, `fontspec_provides_what_older_polyglossia_reads`,
    `polyglossia_reads_fontspec_encoding_variable`, `beamer_old_template_setters`, `beamer_singapore_theme_on_older_beamer`,
    `curve2e_autogrid_of_older_releases`, `codehigh_module_prefix_of_older_releases`, `koma_reads_auxhook_after_hyperref`,
    `nomencl_blank_unit_without_ltcmd_ifblank`, `nomentbl_blank_unit_without_ltcmd_ifblank`,
    `fvextra_breaklines_switch_of_older_releases`, `etoc_style_switches_of_older_releases`,
    `glossaries_extra_glsadd_of_older_releases`

## Rows

v0.8.2:

  - BEAMERTMPLOPT — [binding] `\setbeamertemplate{footline}[frame number]` prints "frame number]" (every TeX Live, 0 errors):
    `def_macro_noop("\\setbeamertemplate{}{}")` (beamer_cls.rs) reads the `[` as its second argument, where
    beamerbasetemplates.sty:92-111 reads an option, then the arguments its `\defbeamertemplate` declares; the verbatim
    `\beamertemplate…` setters pass `[…]` too; 1

LONG_TAIL:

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
