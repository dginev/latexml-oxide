## Rows

- v0.8.2:
  - FATALSWALLOW-REST — an escalated Fatal is still dropped where the caller returns no `Result`: the register `From`
    impls (`register.rs:361/:385/:414`), `findnodes` (`xml.rs:343/:378`), `model.rs:622`, the `\wd` getter
    (`tex_box.rs:1714`), pgfmath (`pgfmath_code_tex.rs:290/:463/:885/:2194`), tcolorbox, xkeyval, xcolor and three
    `converter.rs` sites; an Error looped past the cap through `\pgfmathparse` or a register cast keeps running. Fix:
    a latched-Fatal re-raise at the next token read (`read_internal_token_checked`), outside speculative scopes; 1
  - WARNSTORM — a Warning in a loop has no cap: `\newcount\c \def\x{\c=\relax\x}\x` writes ~267k identical "Missing
    number, treated as zero" Warnings (over 50 MB) until the deadline, base and head alike; TeX counts it as an error
    and stops at 100; 1

## Notes

- FATALCAPOD: the Rust-only consecutive-error cap (500 same errors, then a Fatal, `error.rs:251`) has no OD entry.
- REQUIREBRACEMSG: `RequireBrace`'s message lacks Perl's "; Got <tok>" (Base_ParameterTypes.pool.ltxml:131).
- GROUPCAP: no grouping-level cap; TeX stops at 255 levels ("TeX capacity exceeded", tex.web §274).
