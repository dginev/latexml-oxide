  - **LIPIcs and OASIcs papers keep their ACM classification, related version and supplement as the class prints
    them.** Each `\ccsdesc` entry reads "Theory of computation → Logic" under the heading "2012 ACM Subject
    Classification", where the arrow was lost and the heading read "ccs"; a third level is kept. A lipics-v2018
    `\subjclass{\ccsdesc{…}}` is one classification with every level's arrow, no longer an empty "AMS" one beside it;
    lipics.cls and lipics-v2016 head theirs "1998 ACM Subject Classification". The keywords are labelled "Keywords and
    phrases". The related version, category and supplementary material are shown in plain view, labelled with the
    class's headings ("Related Version", "Category", "Supplementary Material"), instead of behind a dagger; under the
    `anonymous` option they read "Anonymous related version(s)" and "Anonymous supplementary material", as in the PDF.
    The OASIcs classes are read by the LIPIcs binding: their classification is no longer lost, and their named colours
    are defined. Displayed equations are flush left, as the classes set them, and in an English document under
    the `autoref` option `\autoref` reads "Section 1" and "Algorithm 1", as in the PDF, instead of "section 1" and "1".
