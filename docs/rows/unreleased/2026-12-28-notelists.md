## Closes

  - NOTELISTS (Part 1 deduplicates `\cl@<outerusecounter>` in `begin_itemize`, KPE #1700; Part 2 indexes `ltx:note` on
    `Document` in `latexml_core/src/document/notes.rs` and matches in Rust in `footnote_relocation.rs`, KPE #1701; the
    section walk was dropped at <= 0.3 % on real papers)

## Notes

- NOTELISTS: `Document::record_note` / `retire_note` / `notes_by_mark` / `notes_by_value` / `pending_footnote_texts`
  live in `latexml_core/src/document/notes.rs`; `relocate_footnote` and `relocate_inner_footnotes` moved out of
  `latex_constructs/mod.rs` into `latexml_engine/src/latex_constructs/footnote_relocation.rs`.
