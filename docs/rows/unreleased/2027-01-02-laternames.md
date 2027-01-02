## Rows

v0.8.1:

  - LATERNAMEROBUST — [binding] (with TLYBINDINGREQUIRE, whose plan has the first) `\newrobustcmd` (`etoolbox_sty.rs` near :244),
    `\newcommandx` (`xargs_sty.rs:52`) and `\newcommandtwoopt` (`twoopt_sty.rs:15`) ask `is_definable`, so they refuse a name marked as
    a later release's (`\usepackage{siunitx,etoolbox}\newrobustcmd\unit[1]{U(#1)}`), which `\newcommand` takes. Cure:
    `is_definable_latex`; 1

v0.8.2:

  - HREFSYMBOLBORROWED — [engine] under a class whose binding loads hyperref for itself, a paper's `\newcommand{\href}{h}` in the body
    is refused (`elsarticle`, `$\href_1$`: 1 Error, 3 with more cells; `PoS`, `JHEP3`: no Error, the link takes the `_`), and so is
    `\newcommand{\path}{{\cal L}}` under `aastex` 5 (`aas_support_sty.rs:171`; 1202.5420: 17 Errors, 0.8.0 15). Only a name the
    preload marked yields (`sect08.rs`, `symbol`), and the class has made both before it; 1
  - HREFONEARGUMENT — [engine] the body's `\newcommand{\href}[1]{H(#1)}`, or `[2][z]{…}`, without hyperref keeps our link of two
    arguments, which takes the next token: `a=\href{x}; b.` prints "a=; b." (pdflatex "a=H(x); b."), 0.8.0 the same. No paper found: of the
    4,784 whose sources define `\href` two do it with one argument, 1705.06564 and 2404.08678, and neither meets it (0 Errors); 1
  - HREFOTHERDECLARATORS — [engine] without hyperref `\href` yields to `\newcommand` alone: `\NewDocumentCommand\href{}{h}$\href_2$ b.`
    gives 2 Errors and "A" (0.8.0 1 Error; pdflatex "A h₂ b."), `\newsavebox\href` 1 Error and the text lost, `\newenvironment{href}`
    loses its "(E)": `free_name` and `or_later_name` stop at `is_kept`. No paper known; 1
  - BBLPATHAFTEROWN — [binding] under the ar5iv preload, after a paper's own `\path` an elsarticle-num `.bbl` prints it before the doi
    ("π doi:10.1/x"): the `.bbl` defines `\path` only where `\href` is undefined, and ours is supplied. New with LATERNAMES (right before it, as in pdflatex: "doi:10.1/x"). No paper known; 1
  - SIUV2NUMINPOWER — [binding] `\usepackage{siunitx}[=v2]` and `\si{\kelvin\tothe{\num{2}}}`: 1 Error, `\lx` undefined (an internal
    name read where `@` is no letter), 0.8.0 the same; pdflatex 0 `!`. Version 3 is right. No paper known; 1

## Closes

- QTYBIDHOUR — the nine names siunitx 3 took yield to the paper's definition after the package (OXIDIZED_DESIGN_DIVERGENCES 1650). Guards
  `package-bindings/siunitx_later_names_*`.
- HREFRENEW — `\href` yields to a `\newcommand` without arguments, the paper's symbol; with arguments our link stays. Guard
  `package-bindings/ar5iv_supplied_url_names_are_the_papers.tex`.
- AR5IVURLYIELD — the same for `\path`, `\urlstyle`, `\urldef`, `\Url` that the preload supplies.
- SIUPERPOWER (HOSTILE_LATERNAMES, no row of its own) — a power under `\per` that is no number takes version 2's minus sign, a unit's
  name in it included, and brackets where a sign stands inside it. Guard `package-bindings/siunitx_power_that_is_no_number.tex`.
