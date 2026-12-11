  - **A bibliography's `\doi` no longer errs under the ar5iv preload when the paper never loaded the url package.**
    Some bibliography styles define `\doi` one way when the url package is loaded and another way when it is not. The
    ar5iv preload loads the url package to stand in for the hyperref package arXiv's build tried first, so each `\doi`
    took the url-package form, which cannot find the end of its DOI: one error per `\doi`, and past a hundred of them
    the rest of the document was lost. arXiv's build dropped hyperref on such an error and built the paper without it,
    so this is now a warning when the url package is only the preload's, and every entry is kept. When the paper loads
    the url package or hyperref itself, it stays an error, as in LaTeX. Guards: `perfect_kernel_batchurldoiprovb`.
