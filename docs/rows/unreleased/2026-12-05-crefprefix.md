## Notes

- CREFPREFIX-SUBEQ: in amsmath `{subequations}` a direct `\cref@constructprefix{equation}` gives the subsection chain
  `[1,1]` where pdflatex gives `[1]`; base the same; not root-caused.
- IFXPROTECTED: `\ifx` ignores `\long` and `\protected` (`\def\a{x}\protected\def\c{x}` compare equal; pdflatex
  unequal); Perl `Expandable::equals` the same.
- CREFPREFIX-CAT: the kernel's `\refstepcounter` gives cleveref the name as catcode-12 characters, so
  `\cref@result`'s prefix is empty; nothing reads it (our `\cref` is Rust); base the same.

## Closes

- CREFPREFIX: `\cref@constructprefix` native where cleveref's macros are 0.21.4's own (OD #1243; guard
  `perfect_kernel_batchcrefprefix`).
