## Rows

v0.8.1:

  - PHYSOPTNEST — physics' ltcmd `o` arguments (`\opbraces`, `\trigbraces`, the `\dv`/`\pdv` degrees) pair nested
    brackets (ltcmd.dtx:3428-3434); `phys_read_optional` (physics_sty.rs:176) stops at the first `]`, as Perl's
    `readOptional` does (physics.sty.ltxml:283/374/407): `\Tr[\fat[\ell]{h}\,\phi]` mis-nests its fence silently
    (1810.05092, 2409.06317; 4 of 763 census physics papers). Fix: pair `[`/`]` at brace level 0; 1

v0.8.2:

  - PHYSNOTRIG — physics.sty:308-374: under `notrig` the trig family and `\exp`, `\log`, `\ln`, `\det`, `\Pr` stay the
    kernel's and `\sine` … are undefined; ours keeps physics' argument-reading forms (`\sin[2](x)` a power where
    pdflatex prints "sin[2](x)"). Only `\tr`, `\Tr`, `\Res` follow the option (OD #1263). The glyph options
    (`italicdiff`, `arrowdel`) are accepted and not switched; 1

## Notes

- PHYSALIGNSPLIT: `b &= \operatorname{rank}[M & N]` (a bracket split by an `align` `&`) gives 3 `unparsed_math`
  Warnings (pdflatex 0 `!`); `(\rho &(F+G))` parses. Same with or without physics.
- PHYSMATHOPDEFINED: `\DeclareMathOperator{\rank}{rank}` after physics errs in pdflatex ("Command \rank already
  defined", amsopn.sty:50 `\@ifdefinable`); ours redefines it silently.
- PHYSEXPBRACKET narrows to `\exp`, `\det`, `\Pr`: `\tr[2](x)`, `\Tr`, `\Res` fence `[2]` now.
- PHYS-PROTECT narrows to `\svmqty`: `\tr`/`\Tr` are `\protected` and `\trace`/`\Trace` `\DeclareMathOperator`s
  (physics.sty:269-270), not `\DeclareDocumentCommand`s as the row said.
- PHYSPVARG (v0.8.2): `\pv(x)`, `\PV[a]` read an argument physics.sty:274-276 does not (`{…}` only); pdflatex
  "P(x) + P.V.[a]", ours principal-value applied.

## Closes

- PHYSOPBARE: physics' `\trace`, `\Trace`, `\rank`, `\erf`, `\Residue` are `\DeclareMathOperator`s and `\tr`, `\Tr`,
  `\Res` `\opbraces` of them (physics_sty.rs, OD #1263); 2307.12529's `\trace(\rho &(F+G))` in an `align` reads no
  argument. Guards `perfect_kernel_batchphysopbare::*` (seven).
