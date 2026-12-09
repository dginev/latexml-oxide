## Rows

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
