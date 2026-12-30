## Rows

v0.8.2:

  - TOKENPARAMBRACE — a DefMacro's `Token` parameter takes a `}` silently where TeX's undelimited parameter raises the
    §395 error and puts the brace back (`latexml_engine/src/base_parameter_types.rs:647-665`); with a later parameter one
    brace and the surrounding group are lost.
    Perl's `Token` reads the same way, so a design question, not a port fault. Minimal input:
    `\edef\b{B\unexpanded\expandafter{\X}}\def\after{ok}` with `DefMacro!("\\X Token {}", …)`
    (red before HYPERNORM); needs an audit of the DefMacros with a
    `Token` parameter that rely on taking `}`; weight M
  - MULTICOLHASH — a `\multicolumn` cell holding `\def\x##1{…}` is right LaTeX (latex.ltx:16603-16605
    `\def\@sharp{#3}` halves the `##`); we and Perl splice the cell in-line (`latexml_engine/src/tex_tables.rs:780`,
    TeX_Tables.pool.ltxml:693-702) and keep `##`: 8 Errors, "X(#1,#2)Y" for pdflatex's "X(3,4)Y". Minimal input:
    `\begin{tabular}{cc}\multicolumn{2}{c}{\def\emline##1##2{(##1,##2)}X\emline{3}{4}Y}\\a&b\end{tabular}`.
    Witnesses hep-ph/9505259, hep-ph/9611416, hep-ph/9709421; weight S
  - HYPERURLDISPATCH — `\url`, `\href`, `\nolinkurl` read their address directly and take parameters, where hyperref's
    are parameterless dispatchers through `\hyper@normalise`: a document's own `\hyper@normalise` does not reach them
    and a `\preto\url` would meet HYPERNORM's fault. Minimal input: `\let\old\hyper@normalise
    \def\hyper@normalise#1#2{\old#1{#2/tail}}` then `\url{http://a.b/d~e}`: pdflatex links `http://a.b/d~e/tail`,
    we link `http://a.b/d~e`. No witness paper; weight S
  - HYPERACTIVEOUTER — a class's own outer `\hyper@normalise` that gives an active character a meaning before
    `\hyper@n@rmalise` (`\catcode`\|=\active \def|{PIPE}`): the address reader sets its own catcodes
    (`latexml_engine/src/hyper_url.rs`), so `a|b` stays where pdflatex prints "aPIPEb". No witness paper; weight S
  - HYLATEHOOK — `\Hy@AtBeginDocument{…}` after `\begin{document}` is silent where pdflatex errs once
    (`Undefined control sequence \Hy@AtBeginDocumentHook`); weight S
  - BLOCKARRAYGATHERED — `blockarray`/`block` inside `gathered` inside `equation*`: 8 Errors
    (`unexpected:\@end@gathered` in a `\vcenter`), seen once the class loads (2112.09933); not root-caused; weight S
  - IOSCOLOR — `Can't find color named '['`: 45 Errors in 2309.17333 once its class loads; not root-caused; weight S

## Notes

  - `hyperref_sty.rs` internals whose parameter text differs from hyperref.sty's, not changed: `\hyper@@link{}{}{}` (sty: none, `\@ifnextchar[`), `\Hurl Semiverbatim` (sty: none, `\begingroup\Url`), `\Hy@raisedlink` = `\@empty` (sty: `#1`).

## Closes

  - HYPERNORM — `\hyper@normalise` is parameterless (`\begingroup\hyper@n@rmalise`) and `\hyper@n@rmalise` reads the
    command and the address and closes the group, as hyperref.sty:4604/4632; `\hyper@tilde` is defined (:6111);
    `\Hy@AtBeginDocument`/`\Hy@AtEndOfPackage` are parameterless (:237-242). A raw patch that expands the macro once
    (iosart2x.cls `\preto\hyper@normalise{…}`, a Fatal before) and a class's own outer macro
    both work. Guards: the `% row:` repros `package-bindings/hyper_normalise_*.tex`,
    `hy_atbegindocument_patched_by_preto.tex`.
  - DATETIMEHASH — the datetime binding's `level`/`raise` option code and the OmniBus class's deferred `\dgr` are
    written with one `#`: a raw `\DeclareOption` or `\AtBeginDocument` keeps its code as written (Errors and a printed
    "31#1 August" before). Guards: `package-bindings/datetime_level_option.tex`,
    `datetime_raise_option.tex`, `omnibus_dgr_takes_its_argument.tex`.
