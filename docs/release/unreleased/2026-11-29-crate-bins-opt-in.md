  - **`cargo install latexml` installs two binaries, `latexml_oxide` and `latexmlmath_oxide` (DG ruling D-36).**
    0.8.0 also installed `genschema_oxide`, and its crates.io page listed `ab_audit`, `binding_audit` and
    `cortex_worker` too (crates.io lists every `[[bin]]`, whatever its `required-features`). The four developer
    binaries are now left out of the published package and install from a checkout with the new `extended-install`
    feature (`test-utils` + `cortex`); `genschema_oxide` joins the audits behind `test-utils`, which the workspace's
    tests and clippy keep enabling, so CI still builds it (rustdoc, like the audits', no longer covers it).
