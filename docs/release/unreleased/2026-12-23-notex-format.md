  - **Every pull request converts on a format without TeX Live**: the CI job `notex-format` hands the formats one job built to the binary another
    built without TeX, and fails on a Warning (`tools/artifact_check.sh … notex <dir>` with `ARTIFACT_CHECK_DEV_BINARY`). Only a release tried it before.
