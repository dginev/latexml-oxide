## Rows

LONG_TAIL:

  - TAILHOMECAPTURE — [kernel] `tail_home` (blocks.rs:736-840) hoists a misplaced tail past an enclosing open
    `_CaptureBlock_` (its only stops are a list, an alignment, a float, blocks.rs:821); the Home route's
    `document.set_node(&ancestor)` (block_insertion.rs:395) leaves the insertion point outside the outer box still
    being built, whose `close_node` then errs "Attempt to close ltx:_CaptureBlock_, which isn't open". Fix: stop at an
    enclosing capture (`document::is_capture_block`) and return `(anchor, that capture)`, so the box's own
    `insert_block_as` re-plans the tail; expected output identical minus the Error. Risk: it also stops picture
    captions (`leaves_drawing`, 1007.1727) in a minipage round the picture; guard with 1007.1727 and
    `perfect_kernel_batch61::appendix_in_a_minipage_stays_in_its_float`. After ALGBOXLIST no known trigger reaches it
    (nested minipages holding algorithmic `\STATE`s did); a non-algorithmic trigger is still to find. Root cause
    agent_reports/2026-12-16_rootcause_I694CAPTURE.md §6 "A"; 0

  - ALGQUOTELABEL — [binding] an algorithmic `\STATE` inside `{quote}`, `{quotation}`, `{verse}`, `{center}`,
    `{flushleft}` or `{flushright}` within `{algorithmic}` is tagged (`2:`) where TeX's trivlist prints no label (the
    counter still steps). Minimal: `\begin{algorithmic}[1] \STATE Before; \begin{quote}\STATE Inside;\end{quote}
    \STATE After; \end{algorithmic}`: pdflatex "1: Before; / Inside; / 3: After;"; ours `[2:]Inside;` (base tagged it
    too, with 2 Errors; `{center}` 1). Fix: an untagged line from `close_or_nest_algorithmic_line` where the host is no
    TeX box (the marker ALGXBOXNUM needs); guard `perfect_kernel_batchalgboxlist::algorithmic_state_in_a_quote` pins
    the `2:` and flips with the fix. Synthetic; 2
  - ALGXSTEPUNLABEL — [binding] algorithmicx steps `ALG@line` for a `\State` inside `{center}`, `{quote}` or `{verse}`
    within the listing although TeX's trivlist prints no label there, so the next line's number is one too high. Minimal:
    `\begin{algorithmic}[1] \State Before; \begin{center}\State Inside;\end{center} \State After; \end{algorithmic}`
    (algpseudocode): pdflatex "2: After;", ours "3: After" (main alike). Pre-existing, synthetic; 1

## Notes

  - ALGXBOXNUM stays open: nesting a numbered algorithmicx item at a `_CaptureBlock_` host numbers a `\State` in
    `{center}`/`{flushright}` that TeX leaves unlabelled (pdflatex "1: Before; / Centered; / 2: After;"; main a
    `<break/>`, correct). A fix nests only in a TeX box, not an aligning list environment's capture
    (block_insertion.rs:26/91-99 knows `boxed`; `_alignedlines` is not set inside panel floats, so it needs its own
    marker), and adds guard rows for `{center}`/`{flushright}` under algpseudocode beside the minipage row, keeping
    `perfect_kernel_batch54::statex_continues_the_open_line_box` green.
