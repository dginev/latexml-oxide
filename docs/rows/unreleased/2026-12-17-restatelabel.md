## Closes

  - RESTATELABEL (thmtools' `label=` theorem key read as cleveref's `\label[type]`: the theorem labelled `LABEL:`, every
    reference dangling; not the `restate=` path)

## Rows

v0.8.1:

  - LIPICSCLEVEREF — [binding] lipics_cls.rs loads cleveref unconditionally, where lipics-v2021.cls (1912.06110's copy
    :187, :1090-1091; the binding cites another version's :1113) loads it only under the `cleveref` class option:
    `\documentclass{lipics-v2021}` + `\cref{a}` is undefined in pdflatex, resolved by us (witness 2606.01187, the
    binding's comment, which keeps it because Perl gets cleveref from its dependency scan of the shipped class); 1
  - NAMEREFTHMNOTE — [binding] `\nameref` to a noted theorem prints the title's note with its parentheses and period:
    `\usepackage{amsthm,hyperref}\newtheorem{theorem}{Theorem}` … `\begin{theorem}[Main]\label{a}A.\end{theorem} See
    \nameref{a}.` — pdflatex "See Main.", ours "See (Main)..", same on MAIN1353; 1
  - CLEVEREFLABELSAVE — [binding] cleveref_sty.rs saves `\label` when the package loads (:14, :263-266) where
    cleveref.sty :66-67 saves it at `\begin{document}`, so a preamble `\renewcommand\label` after
    `\usepackage{cleveref}` is lost:
    `\usepackage{cleveref}\let\oldlabel\label\renewcommand\label[1]{\oldlabel{#1}[L:#1]}` … `\section{S}\label{a}` —
    pdflatex prints "[L:a]", ours drops it; Perl the same (cleveref.sty.ltxml:21, a KNOWN_PERL_ERRORS candidate); fix:
    save inside the begin-document `Let`; 1
