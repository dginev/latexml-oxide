  - **A listings escape ends where TeX reads its close.** A `mathescape`, `escapechar` or `escapeinside` escape
    holding the close character in a control sequence or a `%` comment (`$\$$`, `|$\|v\|$|`, `$a\\$`) no longer
    ends there, which split the listing and left math or groups open with Errors.
