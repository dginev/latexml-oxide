## Rows

Filed by the OASICSAUTHOR batch (the lipics/oasics five-part `\author` with a comma list of names); each observed on its
branch.

LONG_TAIL:

  - LIPICSAUTHORAND — [frontmatter] lipics/oasics `\author{Fay Fox and Gil Gray}{Uni}{}{}{}` (no comma) and
    `\author{Ann Able, PhD, Bob Baker}{Uni}{}{}{}` (a degree between names) stay one creator with the honest
    `merged_creators` Error (pdflatex 0 `!`, one line); the comma-list split (`lipics_cls.rs` `name_list`) needs a
    comma and every piece one person. Fix shape: an " and " cut without a comma, a qualifier piece kept on the name
    before it; synthetic; 1
  - LIPICSLISTEMAIL — [frontmatter] in a lipics/oasics name list the email and ORCID go to the first name, also where
    the address spells a later one (`\author{Ann Able, Bob Baker}{Uni}{bbaker@x.org}{}{}` gives Ann Able the address;
    FIDELITY_CHARTER "An author's own call holding one address keeps it" moves an address that spells another author).
    Fix shape: the engine's spelling owner for the list's names; synthetic; 1

## Closes

  - LIPICSAUTHORLIST (docs/rows/unreleased/2026-12-17-lipicsccs.md): the comma list is one creator per name, the
    affiliation shared, the email and ORCID the first name's (1912.06300: 1 → 0 errors).
