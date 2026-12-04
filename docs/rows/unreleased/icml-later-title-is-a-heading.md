## Rows

- v0.8.1:
  - ICMLTITLEAFTERMAKE — an `\icmltitle` that runs after `\maketitle` (whose cleanup lets `\title` to `\relax`,
    sect05.rs:1714) lands as a plain paragraph, not a heading; pdflatex prints both title blocks with 0 errors. The
    binding should also emit the heading once `\title` is no longer the kernel's. No witness (none of the 138 A/B
    papers has this order); probe `scratch_revICMLAPPTITLE/e/`; 1
  - SECTMINIPAGE — a `\section*` in a `minipage` begun in vertical mode becomes `<section class="ltx_minipage">` and
    swallows the text after it (no ICML needed; base the same). Probe `scratch_ICMLAPPTITLE/` k02; 1
- v0.8.2:
  - LETTITLEPRUNED — calling `\title` through a `\let` copy stamps `ltx_pruned_first` on the empty paragraph that
    `\twocolumn[…]` opens (`prune_empty_para`, helpers.rs:38; Perl TeX_Paragraph.pool.ltxml:170), where Perl and a
    by-name `\title` do not; inside a section it would mark the first paragraph. Probe `scratch_revICMLAPPTITLE/m/`; 1

## Notes

- ICMLSUPPAUTH: a supplement's repeated `{icmlauthorlist}` (1805.04591 l.541) is not printed under its heading, where pdflatex prints it; the names repeat the paper's authors.
- ICMLEMPTYLATER: an empty later `\icmltitle{}` gives `<section><title/>`; nothing is lost.

## Closes

- ICMLAPPTITLE
