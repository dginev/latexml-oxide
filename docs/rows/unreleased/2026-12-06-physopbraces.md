## Rows

- PHYSOPBRACES (v0.8.1; weight: 7 census papers, 1 Error and an `<ERROR>` per use each): physics' public `\opbraces`,
  `\trigbraces`, `\fbraces` undefined. Witnesses 1806.11511, 2001.00032, 2212.05351, 2408.08948, 2511.15350,
  2604.24399, 2607.27313. Fixed in physics_sty.rs (OD #1258); guard
  `perfect_kernel_batchphysopbraces::physics_opbraces_trigbraces_fbraces_apply_the_documents_operator`.

## Notes

- PHYSEXPBRACKET: `\exp[2](x)` (`\det`, `\Pr` alike; `\tr`, `\Tr`, `\Res` fenced since OD #1263) reads `[2]` as a power;
  physics.sty:290 fences it: pdflatex "exp[2](x)".
- PHYSLPAREN: physics.sty:31-32 `\lparen`/`\rparen` undefined here: `\fbraces{\lparen}{\rparen}{f}{x}` 2 Errors,
  pdflatex 0.

## Closes

- PHYSOPBRACES
