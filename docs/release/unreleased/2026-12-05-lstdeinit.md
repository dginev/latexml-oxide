  - **An `\lstinline` runs a document's copy of listings' `\lst@DeInit` cleanly**: the internals it calls are defined
    as the binding's model of listings makes them, and a display listing keeps its caption beside the new empty
    `\lst@MakeCaption`. Guards `guard_rows::package_bindings` (`listings_document_deinit_runs_the_listings_internals`).
