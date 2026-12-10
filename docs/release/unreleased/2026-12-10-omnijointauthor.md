  - **An affiliation under a line of several authors is each one's**: after one `\author{Ann Able, Bob Baker, and Cy
    Cole}` (or `Ann Able and Bob Baker`), the `\affil`, `\affiliation` or `\address` set under it belongs to every
    name on that line, as the PDF prints it, no longer to the last name alone (kapproc, the generic OmniBus class,
    amsart, iopart, IEEEtran). One that prints marks of its own on its lines stays with the last name. A list of one
    e-mail address per author under such a line, `\email{a@x.org, b@x.org}`, goes to the authors in order (kapproc,
    amsart, aastex, aastex6, `\authoremail`, revtex4-2, acmart); a single address still goes to the author it spells,
    else to the last name.
