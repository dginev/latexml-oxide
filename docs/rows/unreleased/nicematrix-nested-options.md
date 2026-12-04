## Rows

- v0.8.2:
  - NICEBLOCK-SUBGRID — `\Block{3-3}{\begin{bmatrix}…\\…\end{bmatrix}…}` (2405.21060): the sub-grid test counts the
    `\\` inside the body's own `bmatrix` as block lines and wraps the body in a 1×1 `array`; content is right, with
    one extra Array level in `text=`. Fix: count only `\\` outside `\begin…\end`; 1
  - HDOTSFOR-OPTS — `\Hdotsfor[color=red]{2}` and `\Hdotsfor{2}[color=red]` put the option text into the matrix
    (pdflatex prints none): `\Hdotsfor`/`\Vdotsfor` read no option slot (nicematrix.sty:5148, :5233, argspec
    `m m O{} E{_^:}`). Fix: the same `OptionalBalanced` reader as `\Cdots`; 1

## Notes

- NICEBLOCK-CTRL: `\Block[draw][fill=[RGB]{1,2,3}]{2-2}{A}` — pdflatex 3 errors (its second group stops at the first
  `]`); we mirror the cut and print "]2-2" with 0 errors.
- NICEARRAYOPTS: `\NiceArray[]{}`/`\NiceArrayWithDelims{}{}[]{}` still read `[]`; same fix if a paper shows it.
- NICECDOTSLABELS: `\Cdots_{a}^{b}`/`\Cdots:{c}` labels are left to `\cdots`'s sub/superscripts, not read as the
  line's labels.

## Closes

- NICEBLOCK (AR5IVBUGS a; ar5iv 497, 516)
