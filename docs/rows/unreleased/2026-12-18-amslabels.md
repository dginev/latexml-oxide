## Rows

LONG_TAIL:

  - AMSLABELONEDISPLAY — [binding] two `\label`s in one `{equation}`, one `{gather}` row or one `{multline}` raise no
    "Multiple \label's" (amsmath.sty:1230-1236), where pdflatex errs once and loses the first: only the align family
    and a label carried between displays reach `multiple_labels_error`. Minimal: `\begin{equation}\label{a}\label{b}
    x=1\end{equation}` pdflatex 1 `!` (a lost), ours 0 Errors, both keys on the equation. Pre-existing, synthetic; 1
