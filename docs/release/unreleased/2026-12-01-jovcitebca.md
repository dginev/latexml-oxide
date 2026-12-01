  - **A bibliography label whose macro hands off to its package's own citation code keeps its authors and year, without
    errors.** A class or package whose own `\cite` the kernel replaces no longer makes its bibliography labels raise
    "undefined" errors when its label macro hands off to the package's own citation code (jovcite, an apacite-derived
    package): the label holds every author and the year, though not the package's own "(Smith, 2000)" form. An entry
    cited inside a group or a footnote before the bibliography now takes its reference text from that citation's label
    form rather than the form in force at the bibliography.
