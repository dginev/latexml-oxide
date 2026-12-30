  - **A box in a float whose width is that of a text (`\makebox[\widthof{…}]`) no longer loses the rest of the paper**:
    the stated width is read once, as TeX reads it; reading it again expanded the text without running it, which could
    leave a table cell open to the end of the document, run a counter three times or never end.
