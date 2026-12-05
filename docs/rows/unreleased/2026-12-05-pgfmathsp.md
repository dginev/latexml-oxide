## Rows

- v0.8.2:
  - PGFLITTEXT — a literal's own text is not kept: `\pgfmathparse{(1.500)}` pdflatex 1.500, ours 1.5; `.5` .5, ours
    0.5; `frac(626.10)` 0.10, ours 0.1 (round.code.tex:83-105 splits the operand's text). `sqrt`, `pi`, `e`, `int`,
    `frac` and a declared function keep theirs; 6 of the oracle's 8 mismatches; 2
  - PGFLOGTINY — `ln`/`log2`/`log10` of an operand below 1sp: pgf errs and runs its series on 0
    (`log2(0.0000061)` pdflatex -15.7878), ours the f64 log (-17.32275), no Error; 2 of the oracle's 8; 1
  - PGFEXPERRS — the count of "Dimension too large" inside `exp`'s series: `exp(10)` pdflatex 4 `!`, ours 1;
    `tanh(10)` 8, ours 2; the values are equal; 1
  - PGFSETLEN — `\pgfmathsetlength{\dimen0}{…}` typesets the expression and sets another register (base too); 1
  - PGFTRIGRAD — `trig format=rad` is ignored by the natives: `sin(1)` pdflatex 0.84143, ours 0.01746; 1
  - PGFDOMAIN — domain errors are silent: `sqrt(-4)`, `ln(-1)`, `asin(1.002)` 0.0 with no Error; `x/0` and
    `divide(x,0)` a Warning where pdflatex gives 2 `!` (the PGF Math Error and "Arithmetic overflow"); 1
  - PGFVECLENOVF — `veclen(12000,12000)`: pdflatex 11.3136 with "Arithmetic overflow" (its `\multiply` wraps), ours
    16383.99998; 1
  - PGFPRIMCLAMP — a primitive's operand past `\maxdimen` (`\pgfmathadd@{20000}{1}`) is clamped with no Error, where
    TeX's scan errs "Dimension too large"; 1
  - PGFOVFMSG — the overflow Error has two forms, with and without "Input was: …" (the parser's `+`/`-` lack it);
    one form; 1
  - PGFDIMENREG — `sqrt(\dimen0)`: pdflatex 3 `!` (pgf reads `\dimen` then `0`) and `0` with units, ours 0.00000 with
    units and no Error (base 0.0); 1
  - PGFUSERUNITS — a declared function's body that parses a unit (`\pgfmathdeclarefunction{q}{1}{\pgfmathparse{
    sqrt(#1)}}`, `q(16pt)`) declares units for the outer parse (pdflatex 4.00000, ours 4.00000 with units, base the
    same); the body's group ends them in pgf, while pgfplots' bar width (2110.14597) relies on ours. Drawn geometry
    moves: `({q(16pt)},0)` is 113.81097pt in pdflatex, 4.0pt in ours; 2
  - PGFSCANALL — the parser scans a builtin's first two operands as `#1pt` whatever the function:
    `ifthenelse(1,20000,3)` errs "Dimension too large" once (pdflatex 0 `!`, it returns the text); `max(20000,1)` 2 and
    `isodd(20001)` 1 as pdflatex; 1
  - PGFUSEREMPTY — `g()` of a 0-argument declared function: pdflatex empty, ours its value (base too); 1
  - PGFRADIX — `hex`, `Hex`, `oct`, `bin` print the decimal: `hex(2150)` gives 2150.0, pdflatex 866 (base too); 1
  - PGFFACTOVF — `factorial(8)`: pdflatex 13440.0 (its own overflow wrap), ours 16383.99998 (base too); 1
  - PGFUNITFLAGS — the units flag: pdflatex declares units for `gcd` and not for `scalar(<dim>)`, ours the opposite
    (base too); 1
  - PGFPOSTUNIT — a unit after a function call (`sqrt(2)cm`) gives a value and no Error, pdflatex 2 `!`; 1

## Notes

- Guards `batchpgfmathsp_*` over five `graphics-tikz/pgfmath_*` repros; `pgfmath_written_text_kept` holds `int` of an
  all-zero text (`\in@` searches `+-+0-0#1`, so `00` is 0).

## Closes

- PGFPERF (review row 6): the primitives called pgf's functions through a name `match` per call (`set_pgfmath_fn_result`
  → `pgfmath_apply_fn` → `pgfmath_apply_sp`); each now calls its `PgfFn` directly. Instructions vs base
  (`kit/perf_ab_cycles.sh`, core 40, median of 5; unit_tests_by_silviu / 3d-cone / 2302.10473): round 1 +0.88 / +0.45 /
  +0.78 %, now +0.46 / +0.04 / +0.02 %, the XML of all three byte-identical to round 1's.
- PGFUSERTEXT (review row 2): a declared function's `\pgfmathresult` is kept as written and handed to another as its
  argument (`f(2)` 1.41421, `g` 3.141592654, `.5`), OD #1229.
- PGFOPERANDTEXT for `sqrt`/`pi`/`e` (review row 1, the part this branch introduced): `int`/`frac` split their
  operand's text (`frac(sqrt(3))` 0.73205, `frac(pi)` 0.141592654).
