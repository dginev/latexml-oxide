## Rows

LONG_TAIL:

  - PICTEXDOTSPACE — [pictex] a raw-read PiCTeX picture inside `\hbox{\beginpicture … \endpicture}` has whitespace
    text between its dot boxes, a space between the spans in HTML; pdftex's `\showbox` has no glue among the repro's
    1,829 dots (1407.5206; repro `graphics-tikz/pictex_dots_apart_by_whitespace_in_an_hbox.tex`); 1

## Notes

- XSLTTEXTPRED: no `xsl:template` `match` ends in a predicate on a `text()` or `node()` step (libxslt tries it on every
  text node, quadratic in siblings); guard `integration::no_template_match_ends_in_a_predicate_on_text_or_node`.
- XSLTTEXTPRED: the seven XSLT-step papers of the 2026-12-30 study take 3-7x less user CPU (1407.5206, 1308.4031
  re-run in review); the time limit under fleet load was not re-run.
- PICTEXDRAW: also math0111229 (46 s user, 4.7 GB, 32 MB page; not helped by XSLTTEXTPRED), 2601.13952 (28 s, 2.6 GB).
