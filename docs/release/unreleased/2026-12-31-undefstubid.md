  - **A loop over undefined commands ends at once again**: a macro or `\loop` that repeats an undefined name without end
    is stopped as an endless loop in under a second, as in 0.8.0, instead of filling the memory limit or the log.
