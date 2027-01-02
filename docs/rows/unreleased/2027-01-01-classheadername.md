## Rows

v0.8.2:

  - FUZZYINITIAL — [frontmatter] a contact that names its author by initial and surname (cimart's `\authorinfo[A. Wang]{…}{…}`, svjour3's
    `\institute{A. Wang \at …}`) is matched by the surname alone: with two authors Wang, or a surname with a braced accent
    (`Mu\~{n}oz`), it stands in a nameless creator after the authors, and the name it gave is not printed (nor is a stranger's). Fix:
    `relocate.rs` compares the initials as the note reading's `names_agree` does, accents folded first. RED
    `loader/cimart_authorinfo_names_still_missed_red.tex`; no paper seen; 1
  - CIMFIELDS — [frontmatter] cimart's `\contactinfo{…}` and `\editinfo{received}{accepted}{editor}` (cimart.cls:191, :255) print nothing
    and say nothing; pdflatex prints "Contact information: …", "Received: …", "Accepted: …", "Communicated by: …". The binding's
    `\EditInfo` is another command. Minimal: `\contactinfo{Write to Ann.}` in the preamble. Witness 2603.20302 (`\editinfo`); 1

## Notes

- RAWCLASSTITLE has a further witness, 2605.23799: its cimart.cls, read as itself, printed "Title of the paper". It is read as the
  copy it is now; an unknown class of the same shape still prints its placeholder.
