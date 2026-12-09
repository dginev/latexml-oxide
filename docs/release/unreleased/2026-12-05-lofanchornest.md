  - **A link target inside a link no longer breaks the link.** A `\hypertarget` in a caption or section title, copied
    into the list of figures, the table of contents or a `\nameref`, or written inside a `\hyperlink`, a glossary link
    or an `\email`, is now a span, not a link inside a link, and keeps the id other links point
    to. A `\hypertarget` around a `\ref`, a citation, a glossary term or another target is now a point before its
    text, as in hyperref, and the text keeps its font and colour.
