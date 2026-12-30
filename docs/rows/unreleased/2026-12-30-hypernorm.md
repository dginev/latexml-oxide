## Rows

v0.8.2:

  - TOKENPARAMBRACE — a DefMacro's `Token` parameter takes a `}` silently where TeX's undelimited parameter raises the
    §395 error and puts the brace back (`latexml_engine/src/base_parameter_types.rs:647-665`); with a later parameter one
    brace and the surrounding group are lost.
    Perl's `Token` reads the same way, so a design question, not a port fault. Minimal input:
    `\edef\b{B\unexpanded\expandafter{\X}}\def\after{ok}` with `DefMacro!("\\X Token {}", …)`
    (`scratch_RCFR_IOS/r/v_hypernormalise.tex` on a pre-HYPERNORM binary); needs an audit of the DefMacros with a
    `Token` parameter that rely on taking `}`; weight M

## Notes

  - `hyperref_sty.rs` internals whose parameter text differs from hyperref.sty's, not changed: `\hyper@@link{}{}{}` (sty: none, `\@ifnextchar[`), `\Hurl Semiverbatim` (sty: none, `\begingroup\Url`), `\Hy@raisedlink` = `\@empty` (sty: `#1`).

## Closes

  - HYPERNORM — `\hyper@normalise` is parameterless (`\begingroup\hyper@n@rmalise`) and `\hyper@n@rmalise` reads the
    command and the address and closes the group, as hyperref.sty:4604/4632; `\hyper@tilde` is defined (:6111);
    `\Hy@AtBeginDocument`/`\Hy@AtEndOfPackage` are parameterless (:237-242). A raw patch that expands the macro once
    (iosart2x.cls `\preto\hyper@normalise{…}`, a Fatal before) and a class's own outer macro
    both work. Guards: the `% row:` repros `package-bindings/hyper_normalise_*.tex`,
    `hy_atbegindocument_patched_by_preto.tex`.
