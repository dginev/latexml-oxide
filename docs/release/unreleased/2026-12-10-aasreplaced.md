  - **AASTeX 6's `\added`, `\deleted`, `\replaced` and `\explain` print what the class prints**: `\replaced{old}{new}`
    gives the new text only, `\deleted` and `\explain` print nothing, and `\added` gives its text, each with its optional
    `[id]` read and not printed. A `\replaced` holding table rows in a deluxetable no longer errs "Missing } inserted"
    and keeps the new rows. An `\added` around whole sections keeps them. With the class option `trackchanges`, the marks
    are printed in aastex631.cls's wording ("(Added: …)", "(Deleted: …)" with the old text struck out, "(Replaced: …
    replaced with: …)", "[Explanation of change: …]"), and AASTeX 7's `\added` as its class prints it, the text in bold;
    the list of changes is not typeset. Under emulateapj and AASTeX 5, whose classes define none of these commands, a
    paper's own definitions of them are used.
