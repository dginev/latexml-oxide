## Rows

v0.8.2:

  - AGUOLDKP — the unbound AGU classes read raw (agujournal, agujournal2018, agujournalarxiv, agujournal2025) set
    `{keypoints}` as a starred heading over a body `itemize` and `\correspondingauthor` as a footnote: words kept, no
    frontmatter note (agujournal2019's binding, AGUKEYPOINTS). 1802.08867 (agujournal), 1802.07556, 1807.03239,
    2002.03473 (agujournal2018), 1702.02881 (agujournalarxiv), 2604.13291 (agujournal2025); 2
  - AGUKPLATE — agujournal2019 `{keypoints}` after the body began (after a `\section`) goes to the frontmatter at the
    head, where pdflatex prints it in the body after the text before it (probe kp_after_section; base kept it in
    place as a `<classification>`); none of the census's 20 agujournal2019 keypoints papers places one there. Repro
    `class-bindings/agujournal2019_keypoints_after_the_body_began_red`; 1
  - AGUCATT — agujournal2019 `\correspondingauthor`'s address is not in typewriter, as agujournal2019.cls:589-590
    `{\tt #2}` prints it (base the same); 1

## Notes

- The agujournal2019 binding also serves agutexSI2019, whose class defines neither `{keypoints}` nor
  `\correspondingauthor` (2408.11032's copy): unchanged there.
- agujournal2019 defines no `\maketitle` (pdflatex: undefined, 1 `!`); ours reads one silently (base the same).
- agutex: the AGUTEX row, out of scope.
- `\correspondingauthors` (six arguments, "Corresponding authors: …"; 2512.09915's copy :592, the only copy of the 20
  census agujournal2019 copies defining it) is not bound: read from the paper's class copy it is a `footnotetext` note
  keeping its printed label and the typewriter addresses (base and head the same).
- The class's draft and final options change only the line spacing (agujournal2019.cls:387-389, :404-488), not the key
  points' layout: no case of its own.

## Closes

- AGUKEYPOINTS (AR5IVOPEN's ar5iv #636 item): agujournal2019's `{keypoints}` is a `<note role="highlights">` holding
  the class's heading `<text class="ltx_note_name">Key Points:</text>` and its `itemize`; `\correspondingauthor`'s note
  is led by `<text class="ltx_note_name">Corresponding author:</text>`. Guards
  `perfect_kernel_batchagukeypoints::{agu_keypoints_are_a_highlights_note_under_their_heading,
  agu_keypoints_ended_inside_a_group_keep_their_items, agu_keypoints_renewed_by_the_document_are_the_documents,
  agu_notes_keep_math_cite_url_and_links_in_html}`; guard rows `class-bindings/{agujournal2019_keypoints_items_hold_math_cite_url,
  agujournal2019_corresponding_author_twice_with_a_mailto_link, agujournal2019_keypoints_after_the_abstract,
  agujournal2019_plain_language_summary_and_acronyms_stay_sections}`.
