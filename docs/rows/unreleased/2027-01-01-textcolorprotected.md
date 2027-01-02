## Rows

v0.8.2:

  - PROTECTEDREADERS — [binding] three readers of ours still stop at a protected macro, where TeX typesets it: IEEEtran's author blocks
    (`ieeetran_cls.rs:1434`), elsarticle's `\end{keyword}` (`elsart_support_core_sty.rs:822`) and the formats of a class copy's hooks
    (`own_file.rs:676`); `xspace_sty.rs:17` is row XSPACEEXPAND. Cure: `gullet::expand_once` for `expand_once_partial`; no paper known; 1
  - PROTECTEDIF (replaces the row: `\if` and `\ifcat` open TeX's own protected macros) — [kernel] (a) a protected macro is not expanded where a
    keyword or the relation of an `\ifnum` is read (tex.web §407, §503; `base_parameter_types.rs:715`; Perl alike). (b) one of ours whose body
    does not begin with `\protect` is dropped by an `\if`, `\ifcat`: `\if\relax#1\relax` loses `\textdegree`, `\{`, `\vert`, `\sin`, the
    accent of `\c c` and `\'e`, the bold of `\bm`, `\boldsymbol` and `\vb`, the bar of `\overline`, the "d/d" of `\dv`, the link of `\href` and
    `\url` (`\resizebox` prints "1cm!"), and is F for `~`, pdflatex T; `\if#1a` is N for most of them, pdflatex Y. Cure: the body of each as TeX has it (`\protect` and an inner command; `\vert` a `\delimiter`), never the token put back (a
    walk `\if\relax#1` then has no end, and a test with it first reads it twice); no paper known; 2
  - ROBUSTATCELLHEAD — [binding] relsize's `\textsmaller`, `\textlarger`, `\textscale`, yfonts' `\textfrak`, `\textswab`, `\textgoth`, `\textinit` and
    biblatex's `\mkbibemph`, `\mkbibbold` are plain macros here, robust or protected in their packages: `\textsmaller &` at a cell's
    head gives 4 Errors. Cure: `robust => true` (biblatex: `protected => true`); of 129 papers that use one, none has it; 1

## Notes

- An address is read by opening each name at most 50 times (`bibtex/identifier.rs` `MAX_OPENINGS`): a macro of the paper's own that walks a longer
  address letter by letter (`\def\lo#1{\ifx\end#1\else#1\expandafter\lo\fi}`) leaves the `url` as spelled, as 0.8.0 did; no paper known.
- In an `\if` or `\ifcat` `\colorbox` leaves no "Ω" (the `\voidb@x` its `\leavevmode` drops into the text) where pdflatex prints one.
- A protected command around an address is opened only where all it can expand to is its arguments and text, in boxes, fonts
  and colours (`bibtex/identifier.rs` `only_expands`); behind any other (`\MakeLowercase`) the argument is read, `[]10.1000/…` in a `doi` as before.
- `\if\relax\op{x}\relax` with `\newcommand\op[2][z]{#2}` in the body is F here, garbage in pdflatex (`\@testopt`'s `\let` ends the test): no target.
- `\ndo[red]{10.1000/x}` with `\NewDocumentCommand\ndo{O{blue}m}` in a `doi` gives `[red]10.1000/x`: ltcmd's argument reading is not run; no paper.
