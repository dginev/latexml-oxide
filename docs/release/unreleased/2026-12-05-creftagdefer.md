  - **A cleveref type name (`\crefname`) raises its errors only where a reference prints it**, as pdflatex does, not
    at every labelled object or minipage panel; hyperref's `\autoref` name in a panel, once lost, now errs there too.
    Repros `cross-references/cleveref_type_name_errors_wait_for_a_reference` and its siblings.
