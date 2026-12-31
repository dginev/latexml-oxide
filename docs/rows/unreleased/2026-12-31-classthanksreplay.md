## Rows

v0.8.2:

  - CLASSNOTEROLE — [frontmatter] a class's own "* Corresponding author" note, alone in the emptied author cell of its title
    block, stands as a footnote below the title block, not on the creator it marks (Science China classes, 104 papers;
    2309.07117). Fix: a title-block note after `\@author` handed to `write_role_notes` (`frontmatter/insert.rs`), its creator
    found by the e-mail in it; 1
  - CLASSNOTEEMAILHELD — [frontmatter] the same note reads "(email: )", or is a bare "Email:" (2506.11521, 2303.11117), as
    the deposit holds `\@authoremail` empty; the e-mail is the creator's contact. As 0.8.0. A note of such a store alone
    (`\footnote{\@address}`) is a mark with no text (no paper seen). Fix: the label goes with the
    held store, or the note reads the store; 1
  - CLASSCONTRIBUTIONSHELD — [frontmatter] SCIS2025.cls:266, SCIS2019.cls:240 `\dag\@contributions` in that note is lost
    (`Warning:frontmatter:unclaimed_store`; pdflatex prints it, 0.8.0 lost it): the class's refused `\author` never sets
    its `\@onlyoneauthor`, so its title block takes the one-author branch; with it set, the sentence is there. Witness
    2303.11117. Fix: what the refused `\author` sets beside `\@author` is replayed (`frontmatter_stores.rs`); 1
  - MAKETITLEBODYNOTE — [frontmatter] a `\maketitle` that sets a note itself, beside its `\@maketitle` or with none, loses it:
    the replay gobbles `\thanks` and its copies there (`\let\footnote\thanks … \@author\footnote{…}\@thanks`; pdflatex
    prints it, 0.8.0 lost it), as does one whose `\@maketitle` takes an argument. Fix: a live `\thanks` in the whole replay,
    its doubles measured first (`title_cited_*`). Lost there too, the cause not found: `\footnote[0]{Communicated by …}`
    (amsa.cls:100, 1810.05437), `\footnotetext[0]` (ijimai_article.cls:239, 2412.10710); 1
  - BLOCKTHANKSTWICE — [frontmatter] a `\thanks` written out in the title block is a queued entry, not typeset there: with a
    store of the document in it (`\thanks{\@fund}`) the store is handed on again, and a block measured in a box first
    queues it twice; its text is read past the block, so a macro local to it is undefined (1 Error). pdflatex prints one;
    0.8.0 the same but for the measured one. No paper seen. Fix: set it in place, as a copy of it is; 1
  - STORETWICENOTE — [frontmatter] a class macro that stores a field and forwards it (`\def\TTL#1{\gdef\@TTL{#1}\title{#1}}`, epl2.cls,
    gsp.cls), with a note in it: the note is written twice, from the frontmatter and from the title block that prints the store
    (pdflatex once). A class that copies `\thanks` inside its `\@maketitle`, or not at all, did so before too. No paper seen.
    Fix: a store that equals a claimed field sets no note of its own in the block; 1
  - EMPTYFORMULAMARK — [notes] a `\thefootnote` that is an empty formula (`\ensuremath{\ifcase\value{footnote}\or *\fi}` at 0) is
    written `mark="$$"` and shown on the page (2312.11547); pdflatex prints no mark. Fix: an empty formula is no mark; 1

## Notes

- `\let\footnote\thanks` inside `\@maketitle` was never affected: `\thanks` is robust there and the lock on `\footnote`
  refuses the `\let` (OD 568), so the note is LaTeX's footnote; in the replay `\thanks` was `\@gobble`, whose `\let` it takes.
- Dead end: a note entry (`\lx@add@pubnote`) for the copies too: BLOCKTHANKSTWICE's three defects with it, and the notes of
  the names in 1712.07561 left the names.
- A class that defines a `\thanks` of its own in its `\maketitle` and then copies it loses the note, as before. No paper seen.

## Closes

- CLASSTHANKSREPLAY — the replay's `\thanks` is a macro of its own (`\lx@replay@thanks`, `cited_title.rs`), whose copies set
  the note where the title block runs and nothing beside it. Guards: rows
  `sectioning-frontmatter/title_block_note_through_a_copy_of_thanks`, `title_block_store_with_a_note_of_the_document`,
  `title_block_note_under_a_change_of_case`.
