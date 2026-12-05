## Rows

- v0.8.1:
  - DIGFATAL-CLOSE (narrowed by DIGFATALFLT; its "Left:" list becomes this one) — Left: with no hooked environment
    around the Fatal the build reads its leftover state; a `\label` in an unfinished non-float environment, or two
    `\subcaption`s in one minipage whose float caption is never reached, land on `<document>` (RED
    `rhai-bindings/digest_fatal_after_two_subcaptions_in_a_minipage_red`: the two labels name the float even without the
    Fatal, which numbers it only at its caption); a nested `table*` under a recursion Fatal keeps its outer floats
    untagged (2509.17030); suspected, unprobed: a second `Fatal:` after a streaming timeout, Rhai end hooks (and Rhai
    `after_digest_body` hooks, which now run on salvage too) reading the input left after the Fatal; the salvage-close
    hook has no Rhai setter; the salvaged text keeps the list entry's fonts (caption.sty `font=`, subcaption's size
    reach only the number); a `\label` inside the caption text, which `\@@@hack@caption@` moves after it, keeps the base
    path; a Fatal in a `[short]` shows no caption where TeX prints the long text; listings `caption={[Toc x]{}}` keeps
    the `[` in its counted text; a Fatal in an algorithm2e procedure name drops a word uncounted, and one in a longtable
    caption gives 2 Errors and an `ltx:tag` in `<td>`; a formula or a footnote inside an item label is flattened to text
    (`x+`, `Lafn`; base the same; REDs `digest_fatal_in_a_{formula,footnote}_in_an_item_label_red`); a closed
    `{array}`'s `tex=` loses its body; one paper gains an empty 73pt picture (dg-ga9409002); a Fatal in a section title
    or a `\thanks` (REDs `digest_fatal_in_a_{section_title,thanks}_red`); 2
- v0.8.2:
  - LABELSCOPE — a `\label` that lands on `<document>` without any Fatal: 2512.23008 (a `\label{eq:poisson_b}` inside
    inline `$…$`, main.tex:57) and 2604.25339 (`First`, `footnoteinfo`, in no `.tex` of the archive; their origin is
    unknown). Both were listed under DIGFATAL-CLOSE but reach no Fatal on main; 1
  - SALVCONTRIBUNREAD — the `equations` contributed binding's `after_digest_body` (latexml_contrib
    equations_sty.rs:28-31, :46-49) pushes `\@finish@alignment` back into the gullet, and now runs on salvage too;
    nothing reads it after the Fatal in the traced paths. Suspected, unprobed (runtime bindings + `equations` + a Fatal
    in its environment); 1
  - SALVTRAILERFATAL — `salvaged_trailer` (constructor.rs) discards the result of its `beforeAfterGroup` digestion: a
    second Fatal raised there is counted but its partial output dropped. Suspected, no witness; 1

## Notes

- DIGFATALFLT closed four "Left:" items: a salvaged environment now ends as its `\end` would (OD #1237: end hooks,
  mode end with `\centering`, `after_digest_body`), the `\label` after a caption the Fatal ended labels the float,
  and subfig's sub-float keeps its caption, number and label. A salvaged `{equation}` is now numbered (its
  `after_digest_body`), as `\begin{equation}` stepped its counter.
