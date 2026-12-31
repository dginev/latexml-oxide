## Rows

Under v0.8.1:

  - EMPHEQKEYVALERR — where TeX itself reads a formula's bracket as the option (`\usepackage[overload]{empheq}`,
    `\begin{equation}[a,b) \ni t`, and `\[[a,b)\ni t\]` under `overload2`) pdflatex stops with `! Package keyval Error: a
    undefined.`; ours says `Warning:undefined: … unknown KeyVals key 'a'` and loses the text up to the next `]` with 0
    Errors. An Error is due where keyval errs, in our keyval reader generally, not in empheq's binding; EASY.
  - EMPHEQOLDMULTLINE — `\usepackage[overload,oldmultline]{empheq}` without `overload2` leaves `multline` amsmath's own
    (empheq.sty:1044-1066); ours overloads it always (`empheq_sty.rs` `OVERLOADED`), so a direct `\begin{multline}[…]`
    reads an option there. No paper known; EASY.
  - EMPHEQAMSENV — the manual's originals `\begin{AmSalign}` … `\end{AmSalign}` (empheq.pdf §2.2.2: "These original
    versions with prefix AmS exist for all the environments") are not defined: `Error:undefined:{AmSalign}` and the rows
    set as text. No paper looked for; EASY (the saved `\lx@empheq@AmS@<env>` pairs are there).

## Notes

- An option written after a space or a line end (`\begin{align}⏎[left=\empheqlbrace]`) is formula text now, as pdflatex
  sets it (the literal `[left = {]a = b`, 0 errors); repro `empheq_overload_option_after_a_line_end_is_formula`.

## Closes

- EMPHEQOVLSPACE — under `\usepackage[overload]{empheq}` the option of an overloaded AMS display is read by amsmath_sty's
  `read_mh_optional` (mhsetup's no-space test, off under mathtools' `allowspaces`): a `[` after a space or a line end is
  the formula's first character; `alignat` looks after `{n}`; `\[` reads no option under `overload` and a direct one under
  `overload2` (`empheq_sty.rs` `\lx@empheq@peek`). Rust-only (Perl's binding has no `overload`). Witnesses 2205.00836,
  2210.00839, 2409.00939. Guards: the rows of `package-bindings/empheq_overload_*` and `empheq_overload2_*`.
