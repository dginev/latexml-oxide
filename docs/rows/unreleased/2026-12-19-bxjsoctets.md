## Closes

  - RC_EXTRABRACE M7 (no SYNC_STATUS row): bxjsarticle's octet macro `\!` (2605.05056, 2 Errors → 0; OD 1497);
    guards `perfect_kernel_batchbxjsoctets::*`.

## Rows

v0.8.2:

  - BXWAREKIOCTETS — [binding] bxwareki.sty:155, :193 build its era names from octets with `\lccode` and
    `\lowercase{\noexpand~}`, one octet a token, where we read a character as one: in a bxjs class `\Wareki\today`
    errs 9 times `Error:undefined: T_ACTIVE[ä]` and kin (pdflatex 5 `!`, its CJK fonts not set up), `\jayear` 5
    (pdflatex 2); the date's era branch in `\bxjs@today` is the same octets; no arXiv witness yet; 1
  - BXJSKANJICS — [catcode] after a bxjs class, `\西暦\today` (manual §7.2, the kanji name of `\Seireki`) errs
    `Error:undefined: T_CS[\西暦]`; pdflatex defines and reads it as `\^^e8` + octets (3 `!`, CJK fonts not set up);
    no arXiv witness yet; 1
  - OCTETARITY — [gullet] parked design row: pdfTeX reads a multi-byte character as several undelimited arguments
    (octets); we have no faithful continuation token (empty breaks `\csname u8:#1#2#3\endcsname`, an `\lx@` token
    leaks into `\meaning`); bxjs is handled by OD 1497; reopen only with a non-bxjs witness; 0
