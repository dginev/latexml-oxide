## Rows

v0.8.1:

  - CASELOCALEKEY — [expansion] `\MakeUppercase[locale=el]{άλφα}` (LaTeX's key, latex.ltx:22342-22366) ignores the key: since
    UNICHARPROTECT it prints `΄ΑΛΦΑ`, pdflatex and the build before `ΑΛΦΑ`; babel's Greek is right. `words=all` is ignored too. Fix:
    `sect13.rs`'s three `\lx@Make…case@robust` set `{__kernel}`'s keys and let `\BCPdata` answer them. No paper seen; 1

v0.8.2:

  - IFPROTECTEDMACRO — [expansion] `\if` and `\ifcat` do not expand a `\protected` macro (TeX does, tex.web §506; Perl does
    not, TeX_Logic.pool.ltxml:42-50): `\protected\def\p{C}\if\p C` is false, and since UNICHARPROTECT so is `\if ℂC` with `ℂ`
    declared as `C`. `ExpandedIfToken` (`tex_logic.rs`) reading with `Some(true)` cures it, but first every `\protected` body of
    ours must begin as LaTeX's: `\if\relax#1\relax` on `{\itshape see}` then prints "itsee" (`\not@math@alphabet` begins with
    `\relax`, latex.ltx:14076), `\if#1\empty` on `\textbf{x}` takes the other branch (`\hmode@bgroup`, :9914), and `\url` and
    `\enquote` err after `\if#1\relax`. No paper seen in 440; 2

LONG_TAIL:

  - CODEPOINTCASE — [kernel] what is left of l3text's case pipeline over code points: `\DeclareUppercaseMapping` and its
    siblings are no-ops (`sect08.rs`; `\DeclareUppercaseMapping{"01E5}{Q}` `\MakeUppercase{ǥ}` prints `G`, pdflatex `Q`); 1
  - DECLAREDLATIN1UTF8 — [expansion] after `[utf8]{inputenc}` a document's `\DeclareUnicodeCharacter{00E9}{E!}` is not used
    for the typed `é`, which stays catcode 12 (`sect08.rs`, the `native_utf8` test); pdflatex prints `E!`. 2112.05804
    declares `°` so (the same glyph); 1
  - CASETURKISHDUTCH — [expansion] under babel `\MakeUppercase{iı}` gives `II` in Turkish (pdflatex `İI`) and
    `\MakeTitlecase{ijs}` gives `Ijs` in Dutch (`IJs`); 1
  - STRCASENONASCII — [expansion] `\str_uppercase:n{я}` and `\str_lowercase:n{É}` err (6 Errors, `\__str_change_case_codepoint:nNNNNN`
    undefined, the text after it lost), ASCII is right; pdflatex 0. The format's l3str reads a character above U+007F as
    bytes, as l3text did before `latex_constructs_rust_only.rs`'s block; 1
  - NODUMPTEXTCASE — [expansion] without a format file (`LATEXML_NODUMP=1`) `\text_uppercase:n` leaves a declared character
    as it is: `sect08.rs` sets its rule before expl3 is read. Move the block into `latex_constructs_rust_only.rs`'s l3text
    block. TeX Live 2022 and 2023, whose l3text lacks `\__text_change_case_codepoint:nnnnn`, keep it with a format too; 1

## Notes

- UNICHARPROTECT: siunitx's own test of `\ohm` (siunitx.sty:8129) now answers as in pdflatex: `\mathrm{\Omega}` (2408.02293).
- UNICHARPROTECT dead end: the flag alone leaves every declared character's case unchanged (2102.07551's title).
- t1enc.dfu's `ł` is a catcode-12 character under `[T1]{fontenc}`: `\ifcat`, `\meaning`, a redefined `\l` differ; text right.
- `\MakeTitlecase{(hello)}` stays small: any character counts as the first letter; l3text skips a non-letter (expl3-code.tex:36852).
- `\MakeLowercase{ΛΟΓΟΣ}` ends in `σ`, pdflatex `ς` (expl3-code.tex:36812-36840); our raw `\text_lowercase:n` has the rule.
- mfirstuc's `\xmakefirstuc` and biblatex's `\MakeCapital` leave a Cyrillic first letter small; `\MakeSentenceCase` is undefined.
- `\Cref`'s derived capital name is all capitals for a Cyrillic name (`ФОРМУЛА`); pdflatex itself never ends there.
- etoolbox's `\patchcmd` fails on a macro holding a declared character (`\def\o{aяb}\patchcmd{\o}{b}{c}`); pdflatex patches it.
- `\newunicodechar{ŏ}{\u{o}}` (the package's Unicode-engine branch) keeps its case in `\MakeUppercase`, as before; pdflatex `Ŏ`.

- With a Greek babel under T1, `\MakeUppercase{the α decay}` drops the `α` without an Error; pdflatex drops it with "Command
  \textAlpha unavailable in encoding T1".

## Closes

- UNICHARPROTECT — a declared character is a `\protected` macro and its case is its code point's (2112.05804, 2112.05631,
  2601.02609, 2102.07551).
- DECLCHARPROT — the same defect (KNOWN_PERL_ERRORS 1451, its trigger).
