## Notes

  - BIBLENIENT: the rc2 `.bib`-field regressions (OD 1335): 29 papers with 2 to 32 Errors from `$$` titles (since
    `display_bound_vertical`, OD #1284) and an extra `}` in a field (since OD #1219) convert with 0 Errors and keep every
    entry. No SYNC row is closed: the cluster was filed in RC_RC2ENV_2026-12-19, not in SYNC_STATUS.md.

## Rows

Residuals found by BIBLENIENT's probes; each is the same on main (MAIN1399).

LONG_TAIL:

  - BIBDELIMBRACE — [kernel] in a `.bib` field a `}` met while a DELIMITED argument is read is kept in the argument
    (gullet.rs delimited scans; Perl readUntil the same, OD 1335), so an unbalanced `}` can close the field's group
    early; the undelimited scan takes it with a Warning. Repro unmeasured on the corpus; 1
