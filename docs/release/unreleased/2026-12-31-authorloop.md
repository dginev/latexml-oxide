  - **Authors printed by a loop or a test keep their names again**: a name or an affiliation read by a test (`\ifnum`) or
    a counter in the author block was empty, with an Error, and from the fifth name on a macro that calls itself once
    per author made one author of the rest; each is an author with its text again, as in 0.8.0.
