  - **amsmath's "Multiple \label's" errs only where TeX does**: a row head's `\label`s keep their source order, so a
    `\begin{align}\label{}\label{a}` no longer loses `a`; under autonum a second `\label` replaces the first quietly, as
    autonum's `\label` does; and a label left waiting at the end of a display empheq typesets (`{empheq}`, or an AMS
    environment under `[overload]`) is dropped there, as TeX drops it, instead of meeting the next display's `\label`.
    Guards in `perfect_kernel_batchamslabels`.
