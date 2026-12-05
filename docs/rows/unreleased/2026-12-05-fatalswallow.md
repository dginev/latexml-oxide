## Rows

- v0.8.2:
  - FATALSWALLOW-REST — an escalated Fatal is still dropped where the caller returns no `Result`: the register `From`
    impls (`register.rs:361/:385/:414`), `findnodes` (`xml.rs:343/:378`), `model.rs:622`, the `\wd` getter
    (`tex_box.rs:1714`), pgfmath (`pgfmath_code_tex.rs:290/:463/:885/:2194`), tcolorbox, xkeyval, xcolor and three
    `converter.rs` sites; an Error looped past the cap through `\pgfmathparse` or a register cast keeps running. Fix:
    a latched-Fatal re-raise at the next token read (`read_internal_token_checked`), outside speculative scopes; 1
  - WARNSTORM — a Warning in a loop has no cap: `\newcount\c \def\x{\c=\relax\x}\x` writes about 3.2 million identical
    "Missing number, treated as zero" Warnings (a 603 MB log in 170 s) until the deadline, base and head alike; TeX counts it as an error
    and stops at 100; 1
  - IGNOREFATALKEY — (FATALSWALLOW delta review, suspected by reading) `log_fatal` records a Fatal's key as printed
    even inside a diagnostics-ignoring scope (`tex_math.rs:2504`, `latex_constructs/mod.rs:6277`, `:6341`,
    `expl3_sty.rs:153`), where nothing prints; a later identical real Fatal is then not printed and the status can
    read below 3. Fix: under `diagnostics_ignored()`, tally and return without recording (as `mute_errors_after_fatal`,
    `error.rs:773`); guard a unit test; 1

## Notes

- FATALCAPOD: the Rust-only consecutive-error cap (500 same errors, then a Fatal, `error.rs:251`) has no OD entry.
- REQUIREBRACEMSG: `RequireBrace`'s message lacks Perl's "; Got <tok>" (Base_ParameterTypes.pool.ltxml:131).
- GROUPCAP: no grouping-level cap; TeX stops at 255 levels ("TeX capacity exceeded", tex.web §274).
