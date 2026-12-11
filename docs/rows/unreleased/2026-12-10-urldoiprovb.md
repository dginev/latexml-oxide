## Rows

v0.8.2:

  - URLEAGERPROVIDE — [binding] under the ar5iv preload `\url`/`\href` (and with them url.sty) are still defined at
    `\begin{document}` when undefined (OD #588), where every other preload family (`\texorpdfstring`, hyperref's user
    commands, atbegshi) is provided on first use; papers built since arXiv's Submission 1.5 (2025) had no hyperref and
    `\href` undefined. Witnesses: OD #588's elsarticle-num `.bbl` `\path` papers 2605.07373, 2605.08166, 2605.12003
    (harmless today). First use for url.sty's names alone was tried and parked (`pk/URLDOIPROV` `ac0d0d7784f`): 6 of
    200 sampled `\doi` papers lost 18-150 words, and a natbib `\doi` with `_` errs; 2
  - URLDRYREADCOST — [perf] OD #1287's `delimiter_ahead` (`gullet.rs:4556-4589`) dry-reads the rest of the input
    file for every never-closed url, now uncapped by the 100-Error stop: 1512.08409 5.25 G instructions:u against
    3.91 G with its `.bbl` forced to the plain branch (+34 %); remember "not found from here" per delimiter and
    input source; 2
  - URLSTANDINPROVENANCE — [binding] bindings that load url.sty where the original does not (`svmult_cls.rs:113`,
    from Perl `svmult.cls.ltxml:36`; `aa_support`, `apacite`) keep the Error on the Springer `.bbl` `\doi`
    runaway, where AutoTeX's rebuild without hyperref took the plain branch (suspected: no TL svmult.cls to check;
    confirm on an arXiv svmult paper shipping its class); 1

LONG_TAIL:

  - URLPRELOADHOOKORDER — [binding] without LaTeX's hook system (`LATEXML_NODUMP`, a kernel before 2020-10) the
    preload's begin-document step runs before a paper's `\AtBeginDocument{\usepackage{url}}` (or hyperref), so its
    url runaway is a Warning where pdflatex errs; every shipped format has the hook system. Repro: the TEXTSF
    `.bbl` plus `\AtBeginDocument{\usepackage{url}}` under `LATEXML_NODUMP=1` (E 0, W 4; pdflatex 3 `!`). Fix: a later
    request of url.sty clears `url.sty:supplied_by_preload`; 1

## Notes

  - URLDOIPROVB: the Warning covers every url.sty command the preload alone supplied, so `\path|abc` never closed in a
    paper loading neither url nor hyperref is a Warning, where the build without hyperref errs at the undefined
    `\path`. Synthetic.
  - URLDOIPROVB: a url never closed in braces (`\path{abc` to the end of the file) keeps its Error under the preload
    alone: the `read_balanced` arm, not OD #1287's. Synthetic.
  - URLDOIPROVB: 1512.08409 costs 5.25 G instructions:u where pre-ENVTRK1 main took 3.70 G: 156 never-closed `\Url`
    each dry-read the rest of the `.bbl` (OD #1287's cost).

## Closes

- URLDOIPROVIDED (a url.sty runaway where only the ar5iv preload supplied url.sty is a Warning, `url_sty.rs`
  `SUPPLIED_BY_PRELOAD`, OD #588; guards `perfect_kernel_batchurldoiprovb`,
  `perfect_kernel_batchenvtrk1::url_doi_bbl_without_a_delimiter`)
