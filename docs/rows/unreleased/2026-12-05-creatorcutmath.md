## Rows

- v0.8.2:
  - FMSUBSCRIPTNAME (RED) — an acmart name ending on a formula holding a subscript and a superscript,
    `\author{Ann Able$^{1}_{a}$ \and Bob Baker$^{2}$}`, prints "Ann Able_a^1" (pdflatex 0 errors); ours writes
    `<personname>Ann Able</personname>` with both scripts gone, no Warning, and her affiliations unmatched (both
    INRIA and LSV); Bob gets an invented `<note mark="2" role="footnotemark"/>` and both affiliations too, where
    pdflatex matches his `$^2$` to LSV alone; `Bob Baker$_{b}^{2}$` reads as "Bakerb" (2 content-check Warnings).
    The `\(…\)` spelling alike (`creator_cut_name_ending_on_a_parenthesized_formula`). Same on MAINDEC07. No
    witness; 1
  - FMFNMARKSCRIPT — acmart `\author{Ann Able\footnotemark$^1$ \and Bob Baker$^2$}` gives `<note mark="1" …>` where
    pdflatex prints "∗1". Same on MAINDEC07. No witness; 1
  - FMMARKCHAIR — acmart `\author{Ann Able$^{1}$ (chair) \and Bob Baker$^{2}$}` keeps an italic `<sup>1</sup>` inside
    Ann's `<personname>`. Same on MAINDEC07. No witness; 1
  - LIPICSMULTIMARK — lipics-v2019's `\author{Fr\'ed\'eric Blanqui$^{1,2}$ \and …}{$^1$ INRIA \and $^2$ LSV …}{}{}{}`
    gives Blanqui only INRIA (pdflatex prints both marks); witness 1906.11649; 1

## Notes

- `\author{Ann Able$^{1}$\thanks{T} \and Bob Baker}` in acmart is not valid input: pdflatex stops on "TeX capacity
  exceeded" (acmart's `\thanks` inside `\author`), so it is no row.
- lipics-v2019 is not in TeX Live 2025: its five-argument `\author` form is covered by the witness 1906.11649 only
  (0 errors, byte-identical XML), no repro.

## Closes

- REGTAIL's `\lx@personname` entry for 1906.11649 (a name ending on a formula mark, `Hermant$^3$`, cut at `\and`):
  0 errors. 1207.5684's `\parbox{\textwidth}{\bc … \ec}` shape stays in REGTAIL.
