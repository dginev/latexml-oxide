  - **Bundled stylesheets and scripts refresh automatically on upgrade (OD #1165)**: `place_bundled` now compares
    existing destination bytes against the binary's embedded copy, refreshing stale `LaTeXML.css`/`ar5iv.css`/JS files
    in separate output directories while skipping identical copies; custom files next to `.tex` or on `--path` still win.
