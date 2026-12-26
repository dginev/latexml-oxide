## Rows

v0.8.2:

  - EDEFKEEPSUNDEF — [expansion] `\edef\z{[\foo]}\newcommand\foo{F}\z` prints `[F]`, where pdflatex prints `[]`: TeX's `\edef` discards the undefined name (tex.web §370), ours keeps it for its mark. Synthetic (review probes g01, f02); 1
  - ADDTOUNDEF — [expansion] `\lst\g@addto@macro\lst{L}\lst` loses "L", which pdflatex prints; Perl alike. Synthetic (review probe a05); 1
  - ELSLATETITLE — [frontmatter] elsarticle prints `\title{T \foo}` with a `\foo` defined after `{frontmatter}` as "T F", pdflatex "T": the title is digested late. Synthetic (review probe c04); 1
  - DROPPEDGDEF — [frontmatter] `\def\@maketitle{\foo\gdef\foo{X}…}`: the title page's trial run is dropped with its Error, its `\gdef` stays, so the Error for the undefined `\foo` is never shown. Synthetic (review probe b01); 1
  - UNLESSNOTIF — [expansion] `\unless` before an undefined name that its input never closes (`\unless\ifzz` with no `\fi`, `\unless\undefinedname … \fi`) skips the text up to the next `\fi` or the end of the file; pdflatex says "You can't use \unless before …" and keeps it. As before this fix. Synthetic (review probes a02, a03); 1
  - TEMPLATEFIRSTIF — [alignment] an undefined `\ifX` first used in a column template is never named in an Error (two other Errors, both branches' columns; pdflatex says "Undefined control sequence"); first used as `\bar`'s argument under amsmath it takes the prose after the formula into it. As before this fix. Synthetic (review probes b08, d01); 1

## Closes

  - IFSTUBRETIRED (an undefined name is never assigned, so a `\def` in a group ends with the group; repro `parameter-conditional/und_local_def_keeps_it`)
