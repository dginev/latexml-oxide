## Rows

- v0.8.2:
  - FIELDCOVER — `gullet::field_cover_of` ends a call's cover at the next field token still unread in the pushback,
    so the field tokens its expansion's commands read next stay outside it: in `B\a'e` the cover is `\a'`, the
    operand `e` outside every cover. The emitter makes up for it in two places (`past_what_it_set`, and `event_run_at`'s
    fourth value, which cuts a mark after such a name at the run's end); THANKSACCENTEND is the same gap on the note
    path. Fix (review revAUTHTABACC option (b)): extend a field macro's pending cover over the operands its expansion
    reads, then retire the emitter's compensations; broad output reach, its own A/B; 3
  - TABACCNEST — a nested `\a` accent, ``\a`{\a'{u}}``, renders "`ú" (a spacing grave) in body text and frontmatter
    alike, where ``\`{\'{u}}`` gives "ú̀"; engine-wide, not frontmatter; 2
  - FMSUPCOMMA — `\author{Gus Pe\~n$^,$\footnotemark[3]}` drops the superscript comma pdflatex prints ("Peñ,‡")
    with no Warning; same on base, plain accents too; 1
  - FMBOLDSUP — `\author{\textbf{$^2$Di Mu\"u}}` is read as an affiliation on an empty creator, not as the name; 1

## Notes

- THANKSACCENTEND: a `\thanks` whose text ends in an accent with an unbraced operand (`\thanks{Universit\'e}`,
  `\thanks{Universit\a'e}`) is written as plain text with one Warning ("note no argument"); text kept. Braced
  `\'{e}` and a mid-text accent are clean. Pre-existing on base, on the note path (not `past_what_it_set`);
  suspected to share FIELDCOVER's root (unverified).

## Closes

- AUTHTABACC (REGTAIL's "jcappub + translations `\spacefactor`" entry; witnesses 2008.10659, 2008.12721)
