  - **Theorems and proofs in classes that carry their own copy of amsthm**: a class that inlines amsthm (icmart,
    emsprocart, irmaems, icm2010, ap-jnmp and the World Scientific classes) now loads the amsthm binding first, so its
    theorems and proofs are `ltx:theorem` and `ltx:proof`, numbered as in the PDF, and a `\ref` to a theorem prints
    the theorem's number instead of its section's.
