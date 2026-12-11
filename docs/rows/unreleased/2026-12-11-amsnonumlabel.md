## Rows

Residuals found by AMSNONUMLABEL's probes; each is the same on main (MAIN1210T) unless the row says otherwise.

v0.8.2:

  - MULTILABELDISPLAY — [binding] amsmath's "Multiple \label's" is not raised in `{equation}`, `{gather}` or
    `{multline}` (two `\label`s before the display's tag: amsmath keeps the second, the first is `??`); ours keeps both,
    0 Errors. Repro: `\begin{equation} a \label{x}\label{y} \end{equation}\begin{gather} a \label{u}\label{v} \\ b
    \end{gather}\begin{multline} a \label{p} \\ b \label{q} \end{multline}` (pdflatex 3 `!`, x u p `??`); 1

LONG_TAIL:

  - EMPTYTAGROW — [binding] a row tagged `\tag*{}` (or `\tag{}`) takes its waiting label (AMSNONUMLABEL round 1), but
    `\ref` prints a number (the section's, "1") or "() ‣ 2" where pdflatex prints nothing: the empty `refnum` tag is
    dropped (`\lx@tag@intags`, `\lx@tags` remove empty elements, tags_refnums.rs), so the post falls back. Repros
    `cross-references/amsmath_align_empty_tag_*` (pdflatex "See [] and []."). A `\tag*{}` row followed by a trailing
    `\\` loses the label it takes: `\begin{align} a &= 1 \label{a}\nonumber \\ \tag*{}\\ \end{align}` — pdflatex prints
    an empty reference text, MAIN1211 "2" (S2.Ex1), AMSNONUMLABEL `LABEL:a` with 1 Warning (Missing Target); 1
  - MULTLINESTARLABEL — [binding] a `{multline*}`'s own `\label` is never made there (`\rendmultline@` skips
    `\make@display@tag` without `\iftag@`, amsmath.sty:2631-2648): it waits in `\df@label` for the next display's tag
    (`\begin{multline*} y \\ = 2 \label{b} \end{multline*}\begin{align} z &= 3 \end{align}`: pdflatex b = 1); ours
    labels the `{multline*}` (the section's number); 1
  - GATHERNNFIRST — [binding] a label carried into a `{gather}` whose first row is `\nonumber` (or a `{gather*}`) is made
    there with `\@currentlabel` the section's (pdflatex "2"); ours prints the next number ("5" for pdflatex's "2" after
    `\setcounter{equation}{4}`, as GATHERNNLABEL); 1
  - AUTOREFDELIMNAME — [binding] a document's `\def\equationautorefname~#1\@empty\@empty\null{(#1\@empty\@empty\null)}`
    (hyperref's `\autoref` passes `<name>~<number>\@empty\@empty\null`) prints "()4.2.5" for every equation `\autoref`
    (48 in 2208.01343), pdflatex "(4.2.5)"; 1
  - AMSEMPTYLASTROW — [binding] a trailing `\\` before `\end{align}` opens an empty row that pdflatex numbers (its
    number on an empty line), and a `\label` still waiting names it; normalization prunes that row with its number
    (Perl alike, Alignment.pm:730-799), so the label goes to the row above (AMSNONUMLABEL round 2) and `\ref` prints the
    section's number (past an `\intertext` or `\noalign` between them too, AMSNONUMLABEL round 3):
    `\section{One}\section{Two}\begin{align}\label{a} x &= 1, \nonumber \\ \end{align} See \ref{a}.`:
    pdflatex "See 1.", ours "See 2." (witnesses 2606.12409 eq:N3_pfaffian pdflatex 10, ours "A"; 1810.05854 Qeor3
    pdflatex 18, ours "IV B"; same on main). Also: inside `{subequations}` it prints the previous subnumber ("1a" where
    pdflatex prints "1b"), and the link lands on the last real row even when the `\label` sat on an earlier one (review
    probes scratch_revAMSNONUMLABEL3/p/x04, q27, x11); 1
  - LEADINTERTEXTNUM — [binding] a leading `\intertext` in an `{align}` uses up an equation number:
    `\begin{align} \intertext{w} \label{a} \end{align} \begin{align} e&=5\label{e}\end{align}` pdflatex prints (1), (2) with
    a=1 e=2, ours (2), (3) with a=2 e=3 (Perl prints only (3)); same on main (review probe x10); 1
  - GATHERINTERTEXTLABEL — [binding] `{gather}` with `\label{a}\nonumber \\ \intertext{w}`: pdflatex carries the label on to
    the next display's numbered row (a=2); ours links a's own row (the text "2" matches by coincidence); same on main
    (review probe x06); 1
  - NTHMTHMMARKSLABEL — [binding] ntheorem `[amsmath,thmmarks]`, a waiting label after a numbered row prints "1" where
    pdflatex prints the section's "2"; same on main (review probe y01); 1
  - GATHERNNLABEL — [binding] a `\label` on a `\nonumber` row of `{gather}` names the step current where the display
    started (the cell group restored `\@currentlabel`: the section's), ours prints the next row's number:
    `\section{One}\begin{gather} x = 1 \\ y = 2 \label{a5}\nonumber \\ z = 3 \end{gather} See \ref{a5}.`:
    pdflatex "See 1.", ours "See 2."; 1
  - CREFLABELALIGN — [binding] cleveref's `\label[equation]{b1}` in an `{align}` row warns "Unexpected text after the
    value in an argument of \lx@eqnarray@label ('equation')" and the label names the row; pdflatex prints `??` for
    `\ref{b1}` and `\cref{b1}`. Repro: `\usepackage{amsmath,hyperref,cleveref}` +
    `\begin{align} x &= 1 \label[equation]{b1}\nonumber \\ y &= 2 \end{align} \ref{b1}`; 1

## Closes

  - AMSTAGNONUMBER (`\tag{U}\nonumber` or `\tag{B}\notag` in an `{align}`, `{gather}`, `{multline}` or `{alignat}` row
    keeps the tag, as amsmath's `\nonumber` is only `\global\@eqnswfalse`; KNOWN_PERL_ERRORS #1441; guard
    `perfect_kernel_batchamsnonumlabel::align_tag_notag_row_takes_the_carried_label`, witness 1312.1622)

  - AMSNONUMLABEL (a `\label` on an align-family `\nonumber`/`\notag` row names the next tagged row; two labels before a
    tag err "Multiple \label's"; OXIDIZED_DESIGN_DIVERGENCES #813, KNOWN_PERL_ERRORS #1441; guards
    `perfect_kernel_batchamsnonumlabel`)
  - AMSLABELCARRY (a label no row of its display took goes to the next display's tag: align family, `{gather}`,
    `{multline}`; `{equation}`, `{equation*}`, `\[` empty it; ntheorem `[amsmath,thmmarks]` tags the last row; guards
    `perfect_kernel_batchamsnonumlabel::{align_star_label_*, carried_label_*, ntheorem_thmmarks_*}`)
