  - **A class whose `{abstract}` collects its text with environ or amsmath keeps its page** (a regression): the paper was
    lost with a Fatal when the abstract stood before `\begin{document}`; after it, the abstract and the body were lost.
