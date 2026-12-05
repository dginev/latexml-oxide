  - **An author name ending in an accent written with `\a` (`Ba\a`{u}`, `Berg\a'e`) keeps its accented letter**, as
    LaTeX's `\a'` is `\'`, written once with a footnote mark after it; it no longer raises three Errors. Guard rows
    `emit_tabacckludge_accent_keeps_its_operand`, `emit_tabacckludge_accent_before_a_mark_written_once`.
