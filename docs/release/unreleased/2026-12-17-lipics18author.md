  - **lipics-v2018 papers keep their authors' affiliations, emails, ORCIDs and funding in the title block.** A paper
    whose shipped class defines the five-part `\author{name}{affiliations}{email}{orcid}{funding}` (lipics-v2018 and
    its renamed copies, such as `lipics_arxiv` and `lipics-v2018-adapted`, and renamed lipics-v2019-style copies, such
    as `mylipics2019`) is read as lipics-v2019 and later are: each author with their affiliations, email and ORCID,
    where these ran together into the first paragraph. lipics-v2018's funding is the author's footnote, numbered from 1
    as in the PDF, and the body's footnotes go on from the last of them. A renamed copy that declares lipics-v2019's
    `anonymous` option honours it, as lipics-v2019 does: "Anonymous author", "Anonymous affiliation". Guards
    `perfect_kernel_batchlipics18author::{lipics_v2018_copy_author_reads_five_parts,
    lipics_v2019_style_copy_author_funding_note, lipics_v2019_style_copy_anonymous_option}`.
