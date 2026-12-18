## Rows

v0.8.2:

  - SIUNITPRESCAT — [binding] a declared unit's presentation is stored as a string (`\DeclareSIUnit`'s `untex`,
    siunitx_sty.rs `decode_unit_defn_from_encoded_sym`, `resolve_unit_presentation_within`) and read again under the
    document's catcodes, so a command with `@` in its name, declared in a package, reads as `\@` and letters:
    hepunits' `\eVc` (body `\@eVoverc`, hepunits.sty:112-120) prints "GeVoverc" and `\MeVcsq` "MeVoverc[^2]" where
    pdflatex prints "GeV/c" and "MeV/c²" (2211.02491: 42 units; guard
    `perfect_kernel_batchsiunitdrc::batchsiunitdrc_hepunits_unit_optional_argument_command` pins it). Perl keeps the
    presentation as Tokens (siunitx.sty.ltxml:1347-1349); fix: keep the Tokens beside the string and resolve
    presentations as Tokens — together with SIUNITFALLBACKUNITS: `\@eVoverc`'s body calls the unit macro `\eV`
    (hepunits.sty:115), which the literal unit's fallback runs as `\ERROR`, so Tokens alone would print `G\ERROR/c`
    with an error (a letter-named copy under siunitx v2: pdflatex "1 GeV/c", ours `\mathrm{G\ERROR/c}`); 2

## Closes

- SIUNITDRC (a `\DeclareRobustCommand` command or a `\newcommand` with an optional argument in a `\DeclareSIUnit` body
  is kept for typesetting: the collapse lets `\protect` be `\@unexpandable@protect`, OXIDIZED_DESIGN_DIVERGENCES
  #1318, KNOWN_PERL_ERRORS #1475; guards `perfect_kernel_batchsiunitdrc`)
