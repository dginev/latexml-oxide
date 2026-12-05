## Rows

- v0.8.1:
  - CHANGESDRAFT — (FAICONS review, confirmed) the changes binding drops all markup in `[draft]`, changes' default:
    pdflatex prints `\deleted` text, `\replaced`'s old text and the `\added[comment=…]`/`\replaced[comment=…]`
    remarks ("[ml 1] remark"); we drop them with 0 Warnings, in draft and final alike, and print `\comment`'s text in
    final, where pdflatex prints nothing. Perl's binding is the same (ar5iv-bindings `changes.sty.ltxml:24-28`).
    Minimal input: `\added[id=ml,comment={x}]{y}`; 2
